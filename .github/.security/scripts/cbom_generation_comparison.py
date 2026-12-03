#!/usr/bin/env python3
"""Download and compare CBOMs from one finished generation run.

Commands: download | report
REQ: Compare the exact artifacts and plan of one generation attempt.
WHY: A missing document is not an empty inventory; an equal descriptor
     is not evidence that two records describe the same occurrence.
"""

import itertools
import json
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

from cbom_generate import digest, write_json

OUT = Path("cbom-comparison")
CONFIG = Path(".github/.security/cbom-correspondence.toml")


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


# ============================================================
# === A) DOWNLOAD: preserve source run and original artifacts ===
# ============================================================


def download(out=OUT):
    out.mkdir(parents=True, exist_ok=True)
    logs = out / "logs"
    logs.mkdir(exist_ok=True)
    run_id = os.environ.get("GENERATION_RUN_ID", "")
    if not re.fullmatch(r"[0-9]+", run_id):
        raise ValueError("A numeric generation run ID is required")
    source = read_json(out / "source-run.json")
    if str(source["id"]) != run_id or source["path"] != ".github/workflows/cbom-generation.yml" or source["head_branch"] != "main" or source["status"] != "completed":
        raise ValueError("Expected a completed CBOM generation run on main")
    attempt = str(source["run_attempt"])

    def fetch(name, destination):
        destination.mkdir(parents=True, exist_ok=True)
        with (logs / f"download-{name}.log").open("w", encoding="utf-8") as log:
            return subprocess.run(["gh", "run", "download", run_id, "--name", f"{name}-{attempt}", "--dir", str(destination)], stdout=log, stderr=subprocess.STDOUT, check=False).returncode == 0

    if not fetch("cbom-generation-plan", out / "plan"):
        raise ValueError("Generation plan unavailable; cannot establish source configuration")
    plan = read_json(out / "plan" / "plan.json")
    if plan["commit"] != source["head_sha"] or str(plan["attempt"]) != attempt:
        raise ValueError("Generation plan does not match selected run/attempt")
    downloads = {}
    for item in plan["outputs"]:
        name = item["artifact"]
        if not re.fullmatch(r"[a-z0-9-]+\.cdx", name) or name in downloads:
            raise ValueError(f"Invalid artifact declaration: {name}")
        downloads[name] = fetch(name, out / "originals" / name) if item["applicable"] else False
    write_json(out / "downloads.json", downloads)


# ============================================================
# === B) READ: retain document-local records and evidence ===
# ============================================================


def records(document, artifact):
    """Extract crypto records without treating a name or bom-ref as global identity."""
    pending = [(item, f"/components/{i}") for i, item in enumerate(document.get("components", []))]
    root = document.get("metadata", {}).get("component")
    if root:
        pending.append((root, "/metadata/component"))
    found = []
    while pending:
        item, pointer = pending.pop()
        pending.extend((child, f"{pointer}/components/{i}") for i, child in enumerate(item.get("components", [])))
        if item.get("type") != "cryptographic-asset":
            continue
        crypto = item.get("cryptoProperties") or {}
        algo = crypto.get("algorithmProperties") or {}
        ref = item.get("bom-ref")
        # OBS: Evidence and provider references remain claims of this generator.
        relations = [d for d in document.get("dependencies", []) if ref and (d.get("ref") == ref or ref in d.get("dependsOn", []) or ref in d.get("provides", []))]
        found.append({"artifact": artifact, "pointer": pointer, "bom_ref": ref, "name": item.get("name"), "asset_type": crypto.get("assetType"), "oid": crypto.get("oid"), "parameter_set": algo.get("parameterSetIdentifier"), "primitive": algo.get("primitive"), "crypto_functions": algo.get("cryptoFunctions", []), "crypto_properties": crypto, "evidence": item.get("evidence", {}), "properties": item.get("properties", []), "relationships": relations})
    return sorted(found, key=lambda r: str(r["pointer"]))


def inspect(out=OUT):
    plan = read_json(out / "plan" / "plan.json")
    downloads = read_json(out / "downloads.json")
    rows = []
    for item in plan["outputs"]:
        name = item["artifact"]
        row = {"artifact": name, "scope": item["generator_config"]["scope"], "revision": item["generator_config"]["revision"], "records": None, "status": "NOT_APPLICABLE" if not item["applicable"] else "UNAVAILABLE"}
        folder = out / "originals" / name
        if item["applicable"] and downloads.get(name):
            try:
                status = read_json(folder / "status.json")
                if status["status"] != "GENERATED":
                    row["status"] = "FAILED"
                    row["error"] = status.get("error", "No error recorded")
                else:
                    target = folder / f"{name}.json"
                    if digest(target) != status["sha256"]:
                        raise ValueError("Artifact digest mismatch")
                    doc = read_json(target)
                    if doc.get("bomFormat") != "CycloneDX" or doc.get("specVersion") != item["version"]:
                        raise ValueError("Unexpected document version or format")
                    row.update(status="GENERATED", records=records(doc, name))
            except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
                row.update(status="INVALID", error=str(error))
        rows.append(row)
    return rows


def cell(value):
    return str(value if value is not None else "—").replace("&", "&amp;").replace("<", "&lt;").replace("|", "\\|").replace("\n", " ").replace("\r", " ")


def table(headers, rows):
    return ["| " + " | ".join(headers) + " |", "|" + "---|" * len(headers), *["| " + " | ".join(cell(v) for v in row) + " |" for row in rows], ""]


def manifest(out):
    path = out / "SHA256SUMS"
    path.write_text("".join(f"{digest(p)}  {p.relative_to(out).as_posix()}\n" for p in sorted(out.rglob("*")) if p.is_file() and p != path), encoding="utf-8")


# ============================================================
# === C) REPORT: descriptor overlap, not occurrence identity ===
# ============================================================


def index(items, fields):
    found = {}
    missing = []
    for item in items:
        if item["asset_type"] != "algorithm":
            continue
        key = tuple(item.get(f) for f in fields)
        if not all(isinstance(v, str) and v.strip() for v in key):
            missing.append(item["pointer"])
        else:
            found.setdefault(key, []).append(item["pointer"])
    return found, missing


def compare(rows, policies):
    result = []
    valid = [r for r in rows if r["records"] is not None]
    for policy in policies:
        for a, b in itertools.combinations(valid, 2):
            ia, ma = index(a["records"], policy["fields"])
            ib, mb = index(b["records"], policy["fields"])
            groups = []
            for key in sorted(ia.keys() | ib.keys()):
                groups.append({"descriptor": key, "a_records": ia.get(key, []), "b_records": ib.get(key, [])})
            result.append({"policy": policy["id"], "a": a["artifact"], "b": b["artifact"], "shared": len(ia.keys() & ib.keys()), "only_a": len(ia.keys() - ib.keys()), "only_b": len(ib.keys() - ia.keys()), "unanchorable_a": ma, "unanchorable_b": mb, "groups": groups})
    return result


def report(out=OUT):
    policy_data = tomllib.loads(CONFIG.read_text(encoding="utf-8"))
    policies = policy_data["policy"]
    allowed = {"name", "oid", "parameter_set", "primitive"}
    if not policies or len({p["id"] for p in policies}) != len(policies) or any(not p["fields"] or not set(p["fields"]) <= allowed for p in policies):
        raise ValueError("Invalid correspondence policies")
    rows = inspect(out)
    comparisons = compare(rows, policies)
    write_json(out / "comparison.json", {"inventories": rows, "comparisons": comparisons})
    lines = ["## CBOM generation comparison", "", "A CBOM lists reported cryptographic assets. Different scanners can inspect different scopes. Counts are records, not verified uses.", ""]
    lines += table(["Artifact", "Version", "Status", "Crypto records", "Scope"], [(r["artifact"], r["revision"], r["status"], len(r["records"]) if r["records"] is not None else None, r["scope"]) for r in rows])
    lines += ["### Do the generators report the same algorithm descriptors?", "", "Exact field equality only. A shared descriptor does not establish that two records refer to the same use site. Missing fields are counted separately.", ""]
    if comparisons:
        lines += table(["Policy", "A", "B", "Shared", "Only A", "Only B", "Unanchorable A / B"], [(c["policy"], c["a"], c["b"], c["shared"], c["only_a"], c["only_b"], f'{len(c["unanchorable_a"])} / {len(c["unanchorable_b"])}') for c in comparisons])
    else:
        lines += ["Fewer than two valid inventories; comparison unavailable.", ""]
    lines += ["See comparison.json for every descriptor, document-local record pointer, evidence and dependency relationship. Non-algorithm assets remain in the inventory but are not compared as algorithms.", ""]
    (out / "summary.md").write_text("\n".join(lines), encoding="utf-8")
    (out / CONFIG.name).write_bytes(CONFIG.read_bytes())
    manifest(out)


if __name__ == "__main__":
    if sys.argv[1:] == ["download"]:
        download()
    elif sys.argv[1:] == ["report"]:
        report()
    else:
        raise SystemExit(__doc__)
