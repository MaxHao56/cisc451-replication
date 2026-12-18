"""Shared helpers for the corpus pipeline (P1-P4).

Every step reads and writes JSON Lines (one record per line) and writes a
small JSON log with its counts to logs/, so that the PRISMA funnel can be
reconciled from the logs alone.
"""
from __future__ import annotations

import json
import re
import unicodedata
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LOG_DIR = ROOT / "logs"

YEAR_MIN, YEAR_MAX = 2019, 2026

# Whole-word "Rust": matches "Rust", "Rust's", "C-to-Rust", not "trust"/"robust".
RUST_WORD = re.compile(r"(?<![A-Za-z])rust(?![A-Za-z])", re.IGNORECASE)


def has_rust_word(*texts: str | None) -> bool:
    return any(t and RUST_WORD.search(t) for t in texts)


def norm_title(title: str) -> str:
    """Lower-case, strip accents, punctuation and extra spaces."""
    t = unicodedata.normalize("NFKD", title or "")
    t = "".join(c for c in t if not unicodedata.combining(c))
    t = re.sub(r"[^a-z0-9 ]+", " ", t.lower())
    return re.sub(r"\s+", " ", t).strip()


def norm_doi(doi: str | None) -> str | None:
    if not doi:
        return None
    d = doi.strip().lower()
    d = re.sub(r"^https?://(dx\.)?doi\.org/", "", d)
    d = re.sub(r"^doi:\s*", "", d)
    return d or None


ARXIV_ID = re.compile(r"(\d{4}\.\d{4,5})(v\d+)?")


def norm_arxiv(value: str | None) -> str | None:
    if not value:
        return None
    m = ARXIV_ID.search(value)
    return m.group(1) if m else None


def read_jsonl(path: Path) -> list[dict]:
    with open(path, encoding="utf-8") as f:
        return [json.loads(line) for line in f if line.strip()]


def write_jsonl(path: Path, records: list[dict]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        for r in records:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")


def write_log(step: str, counts: dict) -> Path:
    LOG_DIR.mkdir(parents=True, exist_ok=True)
    path = LOG_DIR / f"{step}.json"
    payload = {
        "step": step,
        "written_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "counts": counts,
    }
    path.write_text(json.dumps(payload, indent=2), encoding="utf-8")
    print(f"[{step}] " + ", ".join(f"{k}={v}" for k, v in counts.items()))
    return path


def make_record(source: str, title: str, year: int | None, venue: str | None,
                abstract: str | None = None, doi: str | None = None,
                arxiv: str | None = None, authors: list[str] | None = None,
                source_key: str | None = None) -> dict:
    return {
        "source": source,
        "source_key": source_key,
        "title": (title or "").strip(),
        "year": year,
        "venue_raw": venue,
        "abstract": abstract,
        "doi": norm_doi(doi),
        "arxiv": norm_arxiv(arxiv),
        "authors": authors or [],
    }
