"""Deterministic span-based replacement, backups/rollback and span shifting.

A function's span (1-based lines, optional 1-based columns, inclusive end)
is converted to absolute character offsets. Edits in one file are applied
from the last span to the first, so earlier offsets stay valid. After a
successful edit, every span in the edited files is shifted by the change in
line count, so slices.json stays aligned without re-running the slicer.
"""
from __future__ import annotations

import shutil
from pathlib import Path

from pipeline.slices import Func


def span_offsets(text: str, f: Func) -> tuple[int, int]:
    lines = text.splitlines(keepends=True)
    starts = [0]
    for ln in lines:
        starts.append(starts[-1] + len(ln))
    lo = starts[f.lo_line - 1] + ((f.lo_col - 1) if f.lo_col else 0)
    if f.hi_col:
        hi = starts[f.hi_line - 1] + f.hi_col  # inclusive column -> exclusive offset
    else:
        hi = starts[f.hi_line]
        if text[lo:hi].endswith("\n"):
            hi -= 1
    return lo, hi


def extract(repo: Path, f: Func) -> str:
    text = (repo / f.file).read_text(encoding="utf-8")
    lo, hi = span_offsets(text, f)
    return text[lo:hi]


class Transaction:
    """Back up every file a bundle touches; `rollback()` restores them all."""

    def __init__(self, repo: Path, files: set[str], backup_dir: Path):
        self.repo, self.files, self.backup_dir = repo, sorted(files), backup_dir

    def __enter__(self) -> "Transaction":
        self.backup_dir.mkdir(parents=True, exist_ok=True)
        for rel in self.files:
            dst = self.backup_dir / rel
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(self.repo / rel, dst)
        return self

    def rollback(self) -> None:
        for rel in self.files:
            shutil.copy2(self.backup_dir / rel, self.repo / rel)

    def __exit__(self, *exc) -> None:
        shutil.rmtree(self.backup_dir, ignore_errors=True)


def apply_replacements(repo: Path, edits: list[tuple[Func, str]],
                       all_funcs: list[Func]) -> list[tuple[Func, Func]]:
    """Replace each edited function's span with new code and shift the spans
    of every function in the edited files.

    Returns (function, span-before) pairs so a caller can undo the span
    update together with a file rollback.
    """
    by_file: dict[str, list[tuple[Func, str]]] = {}
    for f, code in edits:
        by_file.setdefault(f.file, []).append((f, code))
    saved = [(f, Func(**{k: getattr(f, k) for k in f.__dataclass_fields__})) for f in all_funcs
             if f.file in by_file]
    for rel, items in by_file.items():
        path = repo / rel
        text = path.read_text(encoding="utf-8")
        deltas: dict[str, tuple[int, int, int]] = {}  # fid -> (orig_lo, orig_hi, delta)
        for f, code in sorted(items, key=lambda fc: (fc[0].lo_line, fc[0].lo_col or 0), reverse=True):
            lo, hi = span_offsets(text, f)
            new = code.strip("\n")
            delta = new.count("\n") - text[lo:hi].count("\n")
            text = text[:lo] + new + text[hi:]
            deltas[f.fid] = (f.lo_line, f.hi_line, delta)
        path.write_text(text, encoding="utf-8")
        for g in all_funcs:
            if g.file != rel:
                continue
            shift = sum(d for (olo, ohi, d) in deltas.values() if ohi < g.lo_line)
            if g.fid in deltas:
                olo, ohi, d = deltas[g.fid]
                g.lo_line, g.hi_line = olo + shift, ohi + shift + d
                g.lo_col, g.hi_col = (g.lo_col, None)
            else:
                g.lo_line += shift
                g.hi_line += shift
    return saved


def restore_spans(saved: list[tuple[Func, Func]]) -> None:
    for f, old in saved:
        for k in f.__dataclass_fields__:
            setattr(f, k, getattr(old, k))
