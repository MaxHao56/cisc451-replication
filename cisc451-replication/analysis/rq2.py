"""Reproduce every RQ2 number in the report.

Inputs:  data/rq2/safety_metrics.csv
         results/equivalence/<program>.json (optional; from grader.compare)
Outputs: results/rq2_numbers.json, results/table3_safety.tex,
         results/table4_equivalence.tex (when equivalence reports exist)

Reduction Delta = (baseline - cluster) / baseline, in percent; positive means
fewer unsafe constructs than C2SaferRust.
"""
from __future__ import annotations

import csv
import json
from collections import defaultdict
from pathlib import Path

from analysis.stats import sign_test, wilson

ROOT = Path(__file__).resolve().parents[1]
RES = ROOT / "results"
PROGRAMS = ["pwd", "uniq", "head", "tail", "split"]
METRICS = ["raw_ptr_decls", "raw_ptr_derefs", "unsafe_lines", "unsafe_calls"]


def load() -> dict:
    data: dict = defaultdict(dict)
    for r in csv.DictReader(open(ROOT / "data/rq2/safety_metrics.csv", encoding="utf-8")):
        data[r["metric"]][r["program"]] = (int(r["baseline_c2saferrust"]), int(r["cluster"]))
    return data


def safety_numbers(data: dict) -> dict:
    out = {}
    for m in METRICS:
        per = {p: round(100 * (b - c) / b, 1) for p, (b, c) in data[m].items()}
        tb = sum(b for b, _ in data[m].values())
        tc = sum(c for _, c in data[m].values())
        pos = sum(b > c for b, c in data[m].values())
        neg = sum(b < c for b, c in data[m].values())
        out[m] = {"per_program": per, "mean_delta": round(sum(per.values()) / len(per), 1),
                  "pooled_baseline": tb, "pooled_cluster": tc,
                  "pooled_delta": round(100 * (tb - tc) / tb, 1),
                  "programs_reduced": pos, "programs_increased": neg,
                  "sign_test_p": round(sign_test(pos, neg), 4)}
    return out


def num(x: int) -> str:
    return f"{x:,}"


def delta(x: float) -> str:
    return f"${x:.1f}$" if x < 0 else f"{x:.1f}"


def table3(data: dict, s: dict) -> str:
    rows = []
    for p in PROGRAMS:
        cells = []
        for m in METRICS:
            b, c = data[m][p]
            cells += [num(b), num(c), delta(s[m]["per_program"][p])]
        rows.append(f"{p:<5} & " + " & ".join(cells) + " \\\\")
    mean = " & ".join(f"& & {delta(s[m]['mean_delta'])}" for m in METRICS)
    pooled = " & ".join(f"{num(s[m]['pooled_baseline'])} & {num(s[m]['pooled_cluster'])} & "
                        f"{delta(s[m]['pooled_delta'])}" for m in METRICS)
    return ("\\begin{tabular}{@{}l rrr rrr rrr rrr@{}}\n\\toprule\n"
            "& \\multicolumn{3}{c}{Raw-pointer decls.} & \\multicolumn{3}{c}{Raw-pointer derefs.}\n"
            "& \\multicolumn{3}{c}{Unsafe lines} & \\multicolumn{3}{c}{Unsafe calls} \\\\\n"
            "\\cmidrule(lr){2-4}\\cmidrule(lr){5-7}\\cmidrule(lr){8-10}\\cmidrule(l){11-13}\n"
            "Program & Base & Ours & $\\Delta$ & Base & Ours & $\\Delta$ & Base & Ours & $\\Delta$ & Base & Ours & $\\Delta$ \\\\\n"
            "\\midrule\n" + "\n".join(rows) + "\n\\midrule\n"
            f"Mean of $\\Delta$ {mean} \\\\\nPooled & {pooled} \\\\\n\\bottomrule\n\\end{{tabular}}\n")


def equivalence() -> dict | None:
    d = ROOT / "results/equivalence"
    files = sorted(d.glob("*.json")) if d.exists() else []
    if not files:
        return None
    per, tot = {}, defaultdict(int)
    for f in files:
        s = json.loads(f.read_text())["summary"]
        per[f.stem] = s
        for k, v in s.items():
            if isinstance(v, int):
                tot[k] += v
    comp = tot["comparable"]
    rate = wilson(tot.get("equivalent", 0), comp) if comp else None
    return {"per_program": per, "total": dict(tot),
            "equivalence_rate": [tot.get("equivalent", 0), comp, *map(lambda x: round(x, 1), rate)] if rate else None}


def table4(e: dict) -> str:
    cols = ["equivalent", "output_mismatch", "status_mismatch", "both_fail", "missing_after"]
    head = "Program & Equiv. & Out. diff & Status diff & Both fail & Untestable after \\\\"
    rows = []
    for p in PROGRAMS:
        if p in e["per_program"]:
            s = e["per_program"][p]
            rows.append(f"{p} & " + " & ".join(str(s.get(c, 0)) for c in cols) + " \\\\")
    rows.append("Total & " + " & ".join(str(e["total"].get(c, 0)) for c in cols) + " \\\\")
    return ("\\begin{tabular}{@{}lrrrrr@{}}\n\\toprule\n" + head + "\n\\midrule\n" +
            "\n".join(rows[:-1]) + "\n\\midrule\n" + rows[-1] + "\n\\bottomrule\n\\end{tabular}\n")


def main() -> None:
    RES.mkdir(exist_ok=True)
    data = load()
    s = safety_numbers(data)
    nums = {"safety": s,
            "baseline_totals": {m: s[m]["pooled_baseline"] for m in METRICS}}
    (RES / "table3_safety.tex").write_text(table3(data, s))
    e = equivalence()
    if e:
        nums["equivalence"] = e
        (RES / "table4_equivalence.tex").write_text(table4(e))
    else:
        print("No results/equivalence/*.json yet; Table 4 skipped (run grader first).")
    (RES / "rq2_numbers.json").write_text(json.dumps(nums, indent=2))
    print(json.dumps(nums, indent=2))


if __name__ == "__main__":
    main()
