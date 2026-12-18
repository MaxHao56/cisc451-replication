"""P3 Topic screen: keep records about translating C into Rust.

Provisional method (milestone): a pattern matcher for C-to-Rust phrasings.
Every decision stores the exact text that matched, or a reason. Records that
mention Rust together with translation/migration words but no C phrasing are
marked "check" (near misses) for manual review.

The protocol's LLM screener replaces this matcher; its labels are compared
with the manual decisions in analysis/screening_accuracy.py.

Usage:
  python -m corpus.screen data/corpus/p4_unique.jsonl --out data/corpus/p3_screened.jsonl
"""
from __future__ import annotations

import argparse
import re
from collections import Counter
from pathlib import Path

from corpus.common import read_jsonl, write_jsonl, write_log

C = r"(?:C(?![+#A-Za-z])|ANSI C|legacy C)"
INCLUDE_PATTERNS = [
    rf"\b{C}\s*(?:-|to|→|->|2)\s*Rust\b",
    rf"\b{C}\s+(?:code|programs?|projects?|libraries?|codebases?)\s+(?:in)?to\s+(?:safe(?:r)?\s+)?Rust\b",
    rf"\b(?:translat|migrat|transpil|port|convert|rewrit)\w*\s+(?:\w+\s+){{0,4}}{C}\b(?:\s+\w+){{0,4}}\s+(?:in)?to\s+(?:\w+\s+){{0,2}}Rust\b",
    r"\bC2Rust\b",
    r"\bc2rust\b",
]
NEAR_MISS = r"\b(?:translat|migrat|transpil|port|convert)\w*\b"

INC = [re.compile(p, re.IGNORECASE if "C2Rust" in p or "c2rust" in p else 0) for p in INCLUDE_PATTERNS]
NEAR = re.compile(NEAR_MISS, re.IGNORECASE)


def screen(record: dict) -> tuple[str, str]:
    text = " ".join(filter(None, [record.get("title"), record.get("abstract")]))
    for pat in INC:
        m = pat.search(text)
        if m:
            return "include", m.group(0)
    if NEAR.search(text):
        return "check", "translation wording without a C-to-Rust phrase: " + NEAR.search(text).group(0)
    return "exclude", "no translation wording"


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("input", type=Path)
    ap.add_argument("--out", type=Path, required=True)
    a = ap.parse_args()
    recs = read_jsonl(a.input)
    for r in recs:
        r["p3_decision"], r["p3_evidence"] = screen(r)
    write_jsonl(a.out, recs)
    c = Counter(r["p3_decision"] for r in recs)
    write_log("p3_screen", {"records": len(recs), "include": c["include"],
                            "check": c["check"], "exclude": c["exclude"]})


if __name__ == "__main__":
    main()
