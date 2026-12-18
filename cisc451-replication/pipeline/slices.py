"""Read the slicer's intermediate representation (slices.json).

Accepted shapes, so that outputs from different slicer versions work:

1. {"functions": [ {...}, ... ]}   or   a bare list [ {...}, ... ]
2. Each function record carries at least a name and a span, in either form
     {"func_defid": "...", "function": "name", "file": "src/a.rs",
      "lo_line": 36, "lo_col": 1, "hi_line": 42, "hi_col": 2, ...}
   or the compact form of the paper's Listing 2
     {"function": "mbszero", "location": "src/mbrtoc32.rs:36-42", "lines": 7}
   Lines are 1-based. Columns are 1-based; a missing column means "whole line".
3. Optional dependency fields: "callees" (list of func ids or names),
   "globals" (list of global names), "imports", "source".
"""
from __future__ import annotations

import json
import re
from dataclasses import dataclass, field
from pathlib import Path


@dataclass
class Func:
    fid: str
    name: str
    file: str
    lo_line: int
    hi_line: int
    lo_col: int | None = None
    hi_col: int | None = None
    callees: list[str] = field(default_factory=list)
    globals: list[str] = field(default_factory=list)
    imports: list[str] = field(default_factory=list)
    source: str | None = None

    def to_json(self) -> dict:
        return {"func_defid": self.fid, "function": self.name, "file": self.file,
                "lo_line": self.lo_line, "lo_col": self.lo_col,
                "hi_line": self.hi_line, "hi_col": self.hi_col,
                "callees": self.callees, "globals": self.globals,
                "imports": self.imports}


LOC = re.compile(r"^(?P<file>.+?):(?P<lo>\d+)(?::(?P<lc>\d+))?-(?P<hi>\d+)(?::(?P<hc>\d+))?$")


def parse_func(r: dict) -> Func:
    name = r.get("function") or r.get("name")
    fid = r.get("func_defid") or r.get("id") or name
    if "location" in r and "lo_line" not in r:
        m = LOC.match(r["location"])
        if not m:
            raise ValueError(f"bad location {r['location']!r}")
        file, lo, hi = m["file"], int(m["lo"]), int(m["hi"])
        lc = int(m["lc"]) if m["lc"] else None
        hc = int(m["hc"]) if m["hc"] else None
    else:
        file, lo, hi = r["file"], int(r["lo_line"]), int(r["hi_line"])
        lc, hc = r.get("lo_col"), r.get("hi_col")
    return Func(str(fid), name, file, lo, hi, lc, hc,
                [str(c) for c in r.get("callees", [])],
                list(r.get("globals", [])), list(r.get("imports", [])), r.get("source"))


def load(path: Path) -> list[Func]:
    data = json.loads(Path(path).read_text(encoding="utf-8"))
    items = data["functions"] if isinstance(data, dict) else data
    return [parse_func(r) for r in items]


def save(path: Path, funcs: list[Func]) -> None:
    Path(path).write_text(json.dumps({"functions": [f.to_json() for f in funcs]}, indent=2),
                          encoding="utf-8")
