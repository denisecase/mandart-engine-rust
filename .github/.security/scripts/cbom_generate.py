#!/usr/bin/env python3
"""Generate the CBOMs declared in .github/.security/cbom-generators.toml.

Commands: plan | generate ARTIFACT
REQ: Keep generator choices and commands in TOML.
WHY: Retain the exact plan, tool versions, outputs and failure evidence.
OBS: Python 3.11+ standard library; no project Python dependencies.
"""

import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

CONFIG = Path(".github/.security/cbom-generators.toml")
OUT = Path("cbom-generated")
PLAN = Path("cbom-plan")


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def config():
    data = tomllib.loads(CONFIG.read_text(encoding="utf-8"))
    generators, outputs = data["generator"], data["output"]
    seen = set()
    for name, gen in generators.items():
        if not re.fullmatch(r"[a-z0-9-]+", name):
            raise ValueError(f"Invalid generator name: {name}")
        if gen["install"] not in {"cargo", "npm"}:
            raise ValueError(f"Unsupported install method: {name}")
        if not re.fullmatch(r"\d+\.\d+\.\d+", gen["revision"]):
            raise ValueError(f"Exact version required: {name}")
        if not gen["scope"] or not gen["method"]:
            raise ValueError(f"Scope and method required: {name}")
    for out in outputs:
        name = out["artifact"]
        if out["generator"] not in generators or name != out["generator"] + ".cdx" or name in seen:
            raise ValueError(f"Invalid or duplicate artifact: {name}")
        if out["version"] not in {"1.6", "1.7"} or not out["args"]:
            raise ValueError(f"Invalid output declaration: {name}")
        seen.add(name)
    if not outputs:
        raise ValueError("No outputs declared")
    return data


# ============================================================
# === A) PLAN: determine applicable generators ===
# ============================================================


def plan():
    data = config()
    rows = []
    for out in data["output"]:
        gen = data["generator"][out["generator"]]
        patterns = gen.get("when", [])
        applies = not patterns or any(any(p.is_file() for p in Path.cwd().glob(pattern)) for pattern in patterns)
        rows.append({**out, "generator_config": gen, "applicable": applies})
    # WHY: Reports use the source run's configuration, not today's config.
    write_json(PLAN / "plan.json", {"commit": os.environ.get("GITHUB_SHA", "local"), "attempt": os.environ.get("GITHUB_RUN_ATTEMPT", "1"), "outputs": rows})
    shutil.copyfile(CONFIG, PLAN / CONFIG.name)
    matrix = {"include": [
        {
            "artifact": r["artifact"],
            "required": r["generator_config"].get("required", True) if isinstance(r["generator_config"], dict) else True,
            "node": r["generator_config"].get("node", "") if isinstance(r["generator_config"], dict) else "",
        }
        for r in rows if r["applicable"]
    ]}
    if os.environ.get("GITHUB_OUTPUT"):
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as handle:
            print(f"matrix={json.dumps(matrix, separators=(',', ':'))}", file=handle)
            print(f"has_jobs={'true' if matrix['include'] else 'false'}", file=handle)
    print(json.dumps(matrix))


# ============================================================
# === B) BUILD: install and execute one declared generator ===
# ============================================================


def run(command, log, **kwargs):
    subprocess.run(command, check=True, stdout=log, stderr=subprocess.STDOUT, **kwargs)


def install(gen, folder, log):
    # WHY: Keep scanner installation outside the scanned repository.
    if gen["install"] == "cargo":
        run(["cargo", "install", gen["package"], "--version", "=" + gen["revision"], "--locked", "--root", str(folder)], log)
        return ["env", f"PATH={folder / 'bin'}:{os.environ['PATH']}", "cargo"]
    run(["npm", "install", "--prefix", str(folder), "--ignore-scripts", "--no-audit", "--no-fund", gen["package"] + "@" + gen["revision"]], log)
    return [str(folder / "node_modules" / ".bin" / "cdxgen")]


def generate(artifact):
    data = config()
    out = next(r for r in data["output"] if r["artifact"] == artifact)
    gen = data["generator"][out["generator"]]
    folder = OUT / artifact
    folder.mkdir(parents=True, exist_ok=True)
    target = (folder / f"{artifact}.json").resolve()
    target.unlink(missing_ok=True)
    status = {"artifact": artifact, "status": "FAILED", "declared_revision": gen["revision"], "scope": gen["scope"]}
    try:
        with tempfile.TemporaryDirectory() as temp, (folder / "generator.log").open("w", encoding="utf-8") as log:
            command = install(gen, Path(temp), log)
            # OBS: The version command is evidence; the registry version is pinned.
            run(command + (["cbom", "--version"] if gen["install"] == "cargo" else ["--version"]), log)
            args = [a.format(path=str(Path.cwd()), output=str(target)) for a in out["args"]]
            run(command + args, log)
        document = json.loads(target.read_text(encoding="utf-8"))
        if document.get("bomFormat") != "CycloneDX" or document.get("specVersion") != out["version"]:
            raise ValueError("Unexpected CBOM format or specification version")
        # OBS: Header/JSON checks are not full CycloneDX schema validation.
        status.update(status="GENERATED", sha256=digest(target), spec_version=document["specVersion"])
    except Exception as error:
        status["error"] = str(error)
        raise
    finally:
        write_json(folder / "status.json", status)


def main():
    if sys.argv[1:] == ["plan"]:
        plan()
    elif len(sys.argv) == 3 and sys.argv[1] == "generate":
        generate(sys.argv[2])
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
