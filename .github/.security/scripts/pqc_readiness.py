#!/usr/bin/env python3
"""Assess cryptographic inventory evidence against a versioned PQC policy.

Commands: download | report
REQ: Preserve findings separately by generator and document record.
WHY: An inventory is evidence about assets, not proof of runtime security.
OBS: Unknown or unavailable evidence never becomes a readiness pass.
"""

import csv
import re
import sys
import tomllib
from collections import Counter
from pathlib import Path

from cbom_generate import write_json
from cbom_generation_comparison import download, inspect, manifest, table

OUT = Path("pqc-readiness")
CONFIG = Path(".github/.security/pqc-readiness.toml")


# ============================================================
# === A) POLICY: classify explicit names, never infer usage ===
# ============================================================


def load_policy():
    data = tomllib.loads(CONFIG.read_text(encoding="utf-8"))
    rules = data["rule"]
    if not rules or len({r["id"] for r in rules}) != len(rules):
        raise ValueError("Missing or duplicate policy rules")
    for rule in rules:
        re.compile(rule["pattern"], re.IGNORECASE)
        if not rule["status"] or not rule["action"]:
            raise ValueError("Every rule requires a status and action")
    return data


def assess(record, rules):
    result = {**record, "status": "UNKNOWN", "rule_ids": [], "action": "Obtain explicit algorithm and usage evidence.", "usage": "UNVERIFIED", "control": "UNKNOWN"}
    if record["asset_type"] != "algorithm":
        result["action"] = "Inspect protocol, certificate, related material or other asset and its linked algorithms."
        return result
    name = record.get("name") or ""
    matches = [r for r in rules if re.fullmatch(r["pattern"], name.strip(), re.IGNORECASE)]
    result["rule_ids"] = [r["id"] for r in matches]
    if len(matches) == 1:
        result.update(status=matches[0]["status"], action=matches[0]["action"])
    elif len(matches) > 1:
        result.update(status="POLICY_CONFLICT", action="Resolve overlapping policy rules before classifying.")
    return result


# ============================================================
# === B) REPORT: distinguish exposure, coverage and next steps ===
# ============================================================


def report(out=OUT):
    data = load_policy()
    inventories = inspect(out)
    findings = [assess(record, data["rule"]) for inv in inventories for record in (inv["records"] or [])]
    counts = Counter(f["status"] for f in findings)
    # WHY: A zero-record scan or an incomplete scan cannot justify READY.
    #      A vulnerable algorithm report is not necessarily an active use.
    scopes = [{**scope, "status": "NOT_ESTABLISHED"} for scope in data["scope"]]
    assessment = {"policy": data["policy"], "conclusion": "READINESS_NOT_ESTABLISHED", "inventories": inventories, "findings": findings, "counts": dict(counts), "scope_questions": scopes}
    write_json(out / "assessment.json", assessment)
    columns = ["artifact", "pointer", "name", "asset_type", "primitive", "parameter_set", "status", "usage", "control", "action"]
    with (out / "assessment.csv").open("w", newline="", encoding="utf-8") as handle:
        writer = csv.DictWriter(handle, fieldnames=columns)
        writer.writeheader()
        for f in findings:
            # WHY: Prevent spreadsheet formula interpretation of untrusted BOM text.
            writer.writerow({key: ("'" + value if isinstance(value := f.get(key), str) and value.lstrip().startswith(("=", "+", "-", "@")) else value) for key in columns})
    lines = ["## Post-quantum readiness assessment", "", f"Policy: {data['policy']['id']} {data['policy']['revision']}", "", "**Readiness not established.** This report classifies recorded cryptographic assets; it does not certify the project, confirm active use, or test deployed protocols.", "", "### What was inspected?", ""]
    lines += table(["Generator artifact", "Status", "Records", "Scope"], [(i["artifact"], i["status"], len(i["records"]) if i["records"] is not None else None, i["scope"]) for i in inventories])
    lines += ["### What did the policy find?", "", "Counts are per-generator records. A single asset may be counted by multiple scanners.", ""]
    lines += table(["Classification", "Records"], sorted(counts.items())) if counts else ["No classifiable inventory records were available. This is not evidence of safety.", ""]
    lines += table(["Artifact", "Algorithm or asset", "Status", "Action"], [(f["artifact"], f["name"], f["status"], f["action"]) for f in findings]) if findings else []
    lines += ["### What remains to be established?", ""]
    lines += table(["Scope", "Question", "Status"], [(s["id"], s["question"], s["status"]) for s in scopes])
    lines += ["Use assessment.json for original evidence, policy matches and record pointers. Investigate vulnerable and unknown findings before prioritizing migration by data lifetime, actual usage, criticality, ownership and replacement availability.", ""]
    (out / "summary.md").write_text("\n".join(lines), encoding="utf-8")
    (out / CONFIG.name).write_bytes(CONFIG.read_bytes())
    manifest(out)


if __name__ == "__main__":
    if sys.argv[1:] == ["download"]:
        download(OUT)
    elif sys.argv[1:] == ["report"]:
        report()
    else:
        raise SystemExit(__doc__)
