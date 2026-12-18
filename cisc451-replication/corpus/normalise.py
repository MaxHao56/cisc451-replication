"""P2 Venue normalisation: map each source's venue string to one label and a
venue type (conference, journal, workshop, preprint, other), and flag
whether the label is on the top-tier list (kept for the sensitivity analysis).

Usage:
  python -m corpus.normalise data/corpus/p1_*.jsonl --out data/corpus/p2_normalised.jsonl
"""
from __future__ import annotations

import argparse
import json
import re
from collections import Counter
from pathlib import Path

from corpus.common import ROOT, read_jsonl, write_jsonl, write_log


def load_rules() -> tuple[list[tuple[re.Pattern, str, str]], set[str]]:
    cfg = json.loads((ROOT / "config" / "venues.json").read_text())
    rules = [(re.compile(r["pattern"], re.IGNORECASE), r["label"], r["type"]) for r in cfg["rules"]]
    return rules, set(cfg["top_tier"])


def normalise_venue(raw: str | None, source: str, rules, ) -> tuple[str, str]:
    if not raw or (source == "arxiv" and raw.strip().lower() == "arxiv"):
        return "arXiv", "preprint"
    for pat, label, vtype in rules:
        if pat.search(raw):
            return label, vtype
    if re.search(r"\bworkshop\b", raw, re.IGNORECASE):
        return raw.strip(), "workshop"
    if re.search(r"journal|transactions|magazine|letters", raw, re.IGNORECASE):
        return raw.strip(), "journal"
    if re.search(r"proceedings|conference|symposium|\bconf\b", raw, re.IGNORECASE):
        return raw.strip(), "conference"
    if re.search(r"corr|arxiv", raw, re.IGNORECASE):
        return "arXiv", "preprint"
    return raw.strip(), "other"


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("inputs", nargs="+", type=Path)
    ap.add_argument("--out", type=Path, required=True)
    a = ap.parse_args()
    rules, top = load_rules()
    out, unmatched = [], Counter()
    for path in a.inputs:
        for r in read_jsonl(path):
            label, vtype = normalise_venue(r.get("venue_raw"), r["source"], rules)
            r["venue"], r["venue_type"], r["top_tier"] = label, vtype, label in top
            if vtype == "other":
                unmatched[label] += 1
            out.append(r)
    write_jsonl(a.out, out)
    counts = Counter(r["venue_type"] for r in out)
    write_log("p2_normalise", {"records": len(out), **{f"type_{k}": v for k, v in counts.items()},
                               "distinct_unmatched_venues": len(unmatched)})


if __name__ == "__main__":
    main()
