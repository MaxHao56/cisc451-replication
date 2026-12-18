"""P4 Deduplication: merge records by DOI, then arXiv identifier, then
normalised title. Same-title records with different publisher DOIs (for
example a conference paper and its journal extension) are kept apart and
listed for manual review. arXiv versions are merged into the published
version, which keeps the published venue.

Usage:
  python -m corpus.dedup data/corpus/p2_normalised.jsonl --out data/corpus/p4_unique.jsonl
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path

from corpus.common import ROOT, norm_title, read_jsonl, write_jsonl, write_log

TYPE_RANK = {"journal": 0, "conference": 1, "workshop": 2, "other": 3, "preprint": 4}


class UnionFind:
    def __init__(self, n: int):
        self.p = list(range(n))

    def find(self, x: int) -> int:
        while self.p[x] != x:
            self.p[x] = self.p[self.p[x]]
            x = self.p[x]
        return x

    def union(self, a: int, b: int) -> bool:
        ra, rb = self.find(a), self.find(b)
        if ra == rb:
            return False
        self.p[rb] = ra
        return True


def publisher_doi(r: dict) -> str | None:
    d = r.get("doi")
    return d if d and not d.startswith("10.48550/arxiv") else None


def dedup(records: list[dict]) -> tuple[list[dict], dict, list]:
    uf = UnionFind(len(records))
    merged = {"doi": 0, "arxiv": 0, "title": 0}
    for key, getter in (("doi", publisher_doi), ("arxiv", lambda r: r.get("arxiv"))):
        first: dict[str, int] = {}
        for i, r in enumerate(records):
            k = getter(r)
            if not k:
                continue
            if k in first:
                merged[key] += uf.union(first[k], i)
            else:
                first[k] = i
    # Title step: merge unless both groups carry different publisher DOIs.
    review, by_title = [], {}
    for i, r in enumerate(records):
        by_title.setdefault(norm_title(r["title"]), []).append(i)
    for t, idx in by_title.items():
        if not t:
            continue
        anchor = idx[0]
        for j in idx[1:]:
            ga = {publisher_doi(records[k]) for k in range(len(records)) if uf.find(k) == uf.find(anchor)} - {None}
            gb = {publisher_doi(records[k]) for k in range(len(records)) if uf.find(k) == uf.find(j)} - {None}
            if ga and gb and ga != gb:
                review.append({"title": records[j]["title"], "dois": sorted(ga | gb)})
                continue
            merged["title"] += uf.union(anchor, j)
    groups: dict[int, list[int]] = {}
    for i in range(len(records)):
        groups.setdefault(uf.find(i), []).append(i)
    out = []
    for members in groups.values():
        recs = [records[i] for i in members]
        best = min(recs, key=lambda r: (TYPE_RANK.get(r.get("venue_type", "other"), 3),
                                        -len(r.get("abstract") or "")))
        merged_rec = dict(best)
        merged_rec["sources"] = sorted({r["source"] for r in recs})
        merged_rec["abstract"] = max((r.get("abstract") or "" for r in recs), key=len) or None
        merged_rec["doi"] = best.get("doi") or next((r["doi"] for r in recs if r.get("doi")), None)
        merged_rec["arxiv"] = next((r["arxiv"] for r in recs if r.get("arxiv")), None)
        merged_rec["member_keys"] = [r.get("source_key") for r in recs]
        out.append(merged_rec)
    return out, merged, review


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("input", type=Path)
    ap.add_argument("--out", type=Path, required=True)
    a = ap.parse_args()
    recs = read_jsonl(a.input)
    out, merged, review = dedup(recs)
    write_jsonl(a.out, out)
    (ROOT / "logs").mkdir(exist_ok=True)
    (ROOT / "logs" / "p4_manual_review.json").write_text(json.dumps(review, indent=2))
    write_log("p4_dedup", {"input_records": len(recs), "unique": len(out),
                           "merged_by_doi": merged["doi"], "merged_by_arxiv": merged["arxiv"],
                           "merged_by_title": merged["title"], "same_title_kept_apart": len(review)})


if __name__ == "__main__":
    main()
