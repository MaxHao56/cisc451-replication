"""Compare fuzz reports of the original (C2Rust) and translated crates.

A function is "equivalent" when both runs have the same status and, for
every input seen by both runs, the same return value and the same pointee
value after the call. Otherwise it is classified as
  status_mismatch  - e.g. pass before, fail after
  output_mismatch  - same status, different values for some input
  missing_after    - tested before, not testable after (signature changed)
  missing_before   - only testable after
  both_fail        - fails or times out in both versions (not evidence of
                     equivalence; reported separately)

Usage:
  python -m grader.compare before.json after.json --out equivalence.json
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path


def load_log(path: str) -> dict[str, tuple[str, str]]:
    p = Path(path)
    if not p.exists():
        return {}
    out = {}
    for line in p.read_text(encoding="utf-8").splitlines():
        try:
            r = json.loads(line)
        except json.JSONDecodeError:
            continue
        out.setdefault(r["input"], (r["ret"], r["after"]))
    return out


def compare(before: dict, after: dict) -> dict:
    b = {r["function"]: r for r in before["results"]}
    a = {r["function"]: r for r in after["results"]}
    rows = []
    for fn in sorted(set(b) | set(a)):
        rb, ra = b.get(fn), a.get(fn)
        row = {"function": fn, "before": rb and rb["status"], "after": ra and ra["status"]}
        if rb is None or rb["status"] in ("missing", "build_error"):
            row["verdict"] = "missing_before"
        elif ra is None or ra["status"] in ("missing", "build_error"):
            row["verdict"] = "missing_after"
        elif rb["status"] != "pass" and ra["status"] != "pass" and rb["status"] == ra["status"]:
            row["verdict"] = "both_fail"
        elif rb["status"] != ra["status"]:
            row["verdict"] = "status_mismatch"
        else:
            lb, la = load_log(rb["log"]), load_log(ra["log"])
            common = set(lb) & set(la)
            diff = [i for i in common if lb[i] != la[i]]
            row.update({"inputs_compared": len(common), "inputs_differing": len(diff),
                        "example": diff[0] if diff else None})
            row["verdict"] = "output_mismatch" if diff else "equivalent"
        rows.append(row)
    summary: dict[str, int] = {}
    for r in rows:
        summary[r["verdict"]] = summary.get(r["verdict"], 0) + 1
    comparable = sum(v for k, v in summary.items() if k in ("equivalent", "output_mismatch", "status_mismatch"))
    summary["comparable"] = comparable
    summary["equivalence_rate"] = round(summary.get("equivalent", 0) / comparable, 4) if comparable else None
    return {"summary": summary, "functions": rows}


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("before", type=Path)
    ap.add_argument("after", type=Path)
    ap.add_argument("--out", type=Path, required=True)
    a = ap.parse_args()
    res = compare(json.loads(a.before.read_text()), json.loads(a.after.read_text()))
    a.out.write_text(json.dumps(res, indent=2))
    print(json.dumps(res["summary"]))


if __name__ == "__main__":
    main()
