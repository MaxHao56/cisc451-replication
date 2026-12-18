"""Reproduce every RQ1 number in the report.

Inputs:  data/corpus/funnel.json, data/corpus/screening_validation.json,
         data/coding/coded_studies.csv (Table 2; skipped while empty),
         data/coding/agreement.csv (optional; kappa per field)
Outputs: results/rq1_numbers.json, results/table1_corpus.tex,
         results/table2_coding.tex (when coded studies exist)
"""
from __future__ import annotations

import csv
import json
from pathlib import Path

from analysis.stats import cohen_kappa, wilson

ROOT = Path(__file__).resolve().parents[1]
RES = ROOT / "results"


def corpus_numbers() -> dict:
    f = json.loads((ROOT / "data/corpus/funnel.json").read_text())
    s = json.loads((ROOT / "data/corpus/screening_validation.json").read_text())
    prof = f["profile"]
    harvested = sum(f["p1_harvested"].values())
    n = f["p3_topic"]["include"]
    recent = prof["year"]["2025"] + prof["year"]["2026"]
    peer = n - prof["venue_type"]["preprint"]
    out = {
        "harvested_total": harvested,
        "unique": f["p4_unique"],
        "included": n,
        "recent_2025_2026": [recent, n, *map(lambda x: round(x, 1), wilson(recent, n))],
        "screen_precision": [s["matcher_kept_correct"], s["matcher_kept"],
                             *map(lambda x: round(x, 1), wilson(s["matcher_kept_correct"], s["matcher_kept"]))],
        "screen_recall": [s["matcher_kept_correct"], s["relevant_total"],
                          *map(lambda x: round(x, 1), wilson(s["matcher_kept_correct"], s["relevant_total"]))],
        "screen_missed": s["relevant_total"] - s["matcher_kept_correct"],
        "peer_reviewed": peer,
        "top_tier_coverage": [prof["top_tier"], peer, *map(lambda x: round(x, 1), wilson(prof["top_tier"], peer))],
        "single_source": prof["n_sources"]["1"],
        "only_arxiv_or_acm": prof["only_arxiv"] + prof["only_acm"],
    }
    # consistency checks: the funnel must reconcile
    assert sum(prof["year"].values()) == n, "year profile does not sum to included studies"
    assert sum(prof["venue_type"].values()) == n, "venue types do not sum to included studies"
    assert sum(prof["n_sources"].values()) == n, "source counts do not sum to included studies"
    assert sum(prof["top_tier_breakdown"].values()) == prof["top_tier"], "top-tier breakdown mismatch"
    return out


def table1() -> str:
    f = json.loads((ROOT / "data/corpus/funnel.json").read_text())
    p, y = f["profile"], f["profile"]["year"]
    h, m = f["p1_harvested"], f["p4_merged"]
    rows = [
        ("P1 harvest: DBLP / ACM DL / arXiv", f"{h['dblp']} / {h['acm']} / {h['arxiv']}"),
        ("P4 unique after deduplication", f"{f['p4_unique']:,}"),
        ("\\quad merged by DOI / arXiv id / title", f"{m['doi']} / {m['arxiv']} / {m['title']}"),
        ("P3 C-to-Rust translation (include / check)", f"{f['p3_topic']['include']} / {f['p3_topic']['check']}"),
    ]
    prof = [
        ("2021 / 2022 / 2023 / 2024", f"{y['2021']} / {y['2022']} / {y['2023']} / {y['2024']}"),
        ("2025 / 2026", f"{y['2025']} / {y['2026']}"),
        ("Conference / journal / workshop / preprint", " / ".join(str(p["venue_type"][k]) for k in
                                                                ("conference", "journal", "workshop", "preprint"))),
        ("At a listed top-tier venue", str(p["top_tier"])),
        ("Found in 1 / 2 / 3 sources", " / ".join(str(p["n_sources"][k]) for k in ("1", "2", "3"))),
        ("No abstract available (DBLP only)", str(p["no_abstract"])),
    ]
    body = "\n".join(f"{a} & {b} \\\\" for a, b in rows)
    body2 = "\n".join(f"{a} & {b} \\\\" for a, b in prof)
    return ("\\begin{tabular}{@{}lr@{}}\n\\toprule\n\\textbf{Funnel} & \\textbf{Records} \\\\\n\\midrule\n"
            f"{body}\n\\midrule\n\\textbf{{Profile of the {f['p3_topic']['include']} studies}} & \\\\\n"
            f"\\midrule\n{body2}\n\\bottomrule\n\\end{{tabular}}\n")


def yes(v: str) -> bool:
    return str(v).strip().lower() in {"1", "y", "yes", "true"}


def coding_numbers() -> dict | None:
    path = ROOT / "data/coding/coded_studies.csv"
    rows = [r for r in csv.DictReader(open(path, encoding="utf-8")) if r.get("study_id")]
    rows = [r for r in rows if yes(r.get("repo_level", ""))]
    if not rows:
        return None
    n = len(rows)

    def share(k: int) -> list:
        return [k, n, *map(lambda x: round(x, 1), wilson(k, n))]

    ev = lambda e: sum(r["strongest_evidence"].strip().lower() == e for r in rows)
    validated = sum(yes(r["G2_tests_pass_on_C"]) and yes(r["G5_ffi_protected"]) and
                    (yes(r["G3_adequacy"]) or yes(r["G4_stability"])) for r in rows)
    out = {
        "repo_level_studies": n,
        "evidence_compiles": share(ev("compiles")),
        "evidence_tests": share(ev("tests")),
        "evidence_differential": share(ev("differential")),
        "evidence_formal": share(ev("formal")),
        "overclaim_H1": share(sum(yes(r["overclaim"]) for r in rows)),
        "G2": share(sum(yes(r["G2_tests_pass_on_C"]) for r in rows)),
        "G3_or_G4": share(sum(yes(r["G3_adequacy"]) or yes(r["G4_stability"]) for r in rows)),
        "G5": share(sum(yes(r["G5_ffi_protected"]) for r in rows)),
        "validated_grader_H2": share(validated),
    }
    agree = ROOT / "data/coding/agreement.csv"
    if agree.exists():
        a = list(csv.DictReader(open(agree, encoding="utf-8")))
        fields = sorted({r["field"] for r in a})
        out["kappa"] = {f: round(cohen_kappa([r["coder_a"] for r in a if r["field"] == f],
                                             [r["coder_b"] for r in a if r["field"] == f]), 3)
                        for f in fields}
    return out


def table2(c: dict) -> str:
    def cell(v):
        k, n, p, lo, hi = v
        return f"{k} ({p:.1f}; {lo:.1f}--{hi:.1f})"
    rows = [("Strongest evidence: compiles only", c["evidence_compiles"]),
            ("Strongest evidence: tests pass", c["evidence_tests"]),
            ("Strongest evidence: differential / fuzzing", c["evidence_differential"]),
            ("Strongest evidence: formal", c["evidence_formal"]),
            ("Coded \\emph{Overclaim} (H1)", c["overclaim_H1"]),
            ("Tests shown to pass on original C (G2)", c["G2"]),
            ("Adequacy (G3) or stability (G4) measured", c["G3_or_G4"]),
            ("Protected against FFI shortcuts (G5)", c["G5"]),
            ("Validated grader (H2)", c["validated_grader_H2"])]
    body = "\n".join(f"{a} & {cell(v)} \\\\" for a, v in rows)
    return ("\\begin{tabular}{@{}lr@{}}\n\\toprule\n\\textbf{Field} & \\textbf{Studies (\\%; 95\\% CI)} \\\\\n"
            f"\\midrule\nRepository-level studies & {c['repo_level_studies']} \\\\\n{body}\n"
            "\\bottomrule\n\\end{tabular}\n")


def main() -> None:
    RES.mkdir(exist_ok=True)
    nums = {"corpus": corpus_numbers()}
    (RES / "table1_corpus.tex").write_text(table1())
    c = coding_numbers()
    if c:
        nums["coding"] = c
        (RES / "table2_coding.tex").write_text(table2(c))
    else:
        print("data/coding/coded_studies.csv has no coded repository-level studies yet; Table 2 skipped.")
    (RES / "rq1_numbers.json").write_text(json.dumps(nums, indent=2))
    print(json.dumps(nums, indent=2))


if __name__ == "__main__":
    main()
