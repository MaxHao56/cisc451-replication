"""Run every generated fuzz test separately and write a JSON report.

Each test runs as its own `cargo test` process with a timeout, so a crash or
hang in one function does not affect the others. The report records, per
function: status (pass, fail, timeout, missing), exit code, duration, and
the path of its input/output log.

Usage:
  python -m grader.runfuzz path/to/crate --tests tests.json --out report.json
"""
from __future__ import annotations

import argparse
import json
import os
import subprocess
import time
from pathlib import Path


def run_one(crate: Path, name: str, log: Path, timeout: int) -> dict:
    env = {**os.environ, "FUZZ_LOG": str(log.resolve())}
    if log.exists():
        log.unlink()
    t0 = time.time()
    try:
        p = subprocess.run(["cargo", "test", "--quiet", "--color", "never",
                            f"fuzzgen_tests::fuzz_{name}", "--", "--exact", "--test-threads", "1"],
                           cwd=crate, env=env, capture_output=True, text=True, timeout=timeout)
        out = p.stdout + p.stderr
        ran = "running 1 test" in out
        if ran:
            status = "pass" if p.returncode == 0 else "fail"
        else:
            status = "missing" if p.returncode == 0 else "build_error"
        code = p.returncode
    except subprocess.TimeoutExpired:
        status, code, out = "timeout", None, ""
    return {"function": name, "status": status, "exit_code": code,
            "seconds": round(time.time() - t0, 2), "log": str(log),
            "tail": out[-1500:] if status == "fail" else ""}


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("crate", type=Path)
    ap.add_argument("--tests", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--timeout", type=int, default=120)
    a = ap.parse_args()
    tests = json.loads(a.tests.read_text())
    log_dir = a.out.parent / (a.out.stem + "_logs")
    log_dir.mkdir(parents=True, exist_ok=True)
    # Build once so per-test timings exclude compilation.
    subprocess.run(["cargo", "test", "--no-run", "--quiet"], cwd=a.crate, check=False)
    results = [run_one(a.crate, t["name"], log_dir / f"{t['name']}.jsonl", a.timeout) for t in tests]
    a.out.write_text(json.dumps({"crate": str(a.crate), "results": results}, indent=2))
    counts = {s: sum(r["status"] == s for r in results) for s in ("pass", "fail", "timeout", "missing", "build_error")}
    print(json.dumps(counts))


if __name__ == "__main__":
    main()
