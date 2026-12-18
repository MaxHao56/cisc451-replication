"""Count the five safety metrics in a Rust crate.

This is a lightweight, syntax-level counter so the package runs without a
nightly compiler. It approximates the compiler-based counts used in the
C2SaferRust evaluation; it does not resolve types or which callees are
`unsafe fn`. Use it to compare two versions of the same crate under one
consistent rule, not to reproduce absolute numbers from another tool.

  unsafe_lines   source lines inside an `unsafe { }` block or `unsafe fn` body
  unsafe_calls   call expressions inside those regions (excluding macros and
                 control-flow keywords)
  raw_ptr_decls  `*mut T` / `*const T` in type positions (not `as *mut T`)
  raw_ptr_derefs unary `*x` where x is a local or parameter declared with a
                 raw-pointer type in the same function, or `*x.offset(..)`/`*x.add(..)`
  unsafe_casts   `as` casts inside unsafe regions

Usage:
  python -m metrics.count_unsafe path/to/crate [--json out.json]
"""
from __future__ import annotations

import argparse
import json
import re
from pathlib import Path

KEYWORDS = {"if", "while", "for", "match", "return", "loop", "fn", "Some", "Ok", "Err",
            "None", "let", "in", "as", "move", "unsafe", "else", "Box", "Vec", "String"}


def strip_comments_strings(src: str) -> str:
    """Blank out comments, string and char literals, keeping newlines."""
    out, i, n = [], 0, len(src)
    while i < n:
        c = src[i]
        if src.startswith("//", i):
            j = src.find("\n", i)
            j = n if j < 0 else j
            out.append(" " * (j - i)); i = j
        elif src.startswith("/*", i):
            depth, j = 1, i + 2
            while j < n and depth:
                if src.startswith("/*", j): depth, j = depth + 1, j + 2
                elif src.startswith("*/", j): depth, j = depth - 1, j + 2
                else: j += 1
            out.append(re.sub(r"[^\n]", " ", src[i:j])); i = j
        elif c == "r" and re.match(r'r#*"', src[i:i + 10]):
            hashes = re.match(r'r(#*)"', src[i:]).group(1)
            end = src.find('"' + hashes, i + 2 + len(hashes))
            j = n if end < 0 else end + 1 + len(hashes)
            out.append(re.sub(r"[^\n]", " ", src[i:j])); i = j
        elif c == '"' or (c == "b" and i + 1 < n and src[i + 1] == '"'):
            j = i + (2 if c == "b" else 1)
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            j += 1
            out.append(re.sub(r"[^\n]", " ", src[i:j])); i = j
        elif c == "'":
            m = re.match(r"'(\\.|\\x[0-9a-fA-F]{2}|\\u\{[0-9a-fA-F]+\}|[^\\'])'", src[i:])
            if m:
                out.append(" " * m.end()); i += m.end()
            else:  # lifetime
                out.append(c); i += 1
        else:
            out.append(c); i += 1
    return "".join(out)


def match_brace(s: str, open_idx: int) -> int:
    depth = 0
    for j in range(open_idx, len(s)):
        if s[j] == "{":
            depth += 1
        elif s[j] == "}":
            depth -= 1
            if depth == 0:
                return j
    return len(s) - 1


UNSAFE_START = re.compile(r"\bunsafe\s*\{|\bunsafe\s+(?:extern\s+\"?C?\"?\s*)?fn\b[^{;]*\{")
FN_START = re.compile(r"\bfn\s+\w+[^{;]*\{")
CALL = re.compile(r"(?<![\w!.:])([A-Za-z_]\w*)\s*(?:::<[^>]*>)?\s*\(|\.([A-Za-z_]\w*)\s*\(")
RAW_TY = re.compile(r"(?<!as )\*\s*(?:mut|const)\s+[\w:<>\[\]]")
PTR_VAR = re.compile(r"\b(?:mut\s+)?([A-Za-z_]\w*)\s*:\s*\*\s*(?:mut|const)\b|"
                     r"\blet\s+(?:mut\s+)?([A-Za-z_]\w*)\s*=\s*[^;]*\bas\s+\*\s*(?:mut|const)\b")
CAST = re.compile(r"\bas\s+[\w*:<>\[\] ]")


def count_file(text: str) -> dict:
    s = strip_comments_strings(text)
    regions, i = [], 0
    while True:
        m = UNSAFE_START.search(s, i)
        if not m:
            break
        end = match_brace(s, m.end() - 1)
        regions.append((m.start(), end))
        i = end + 1
    lines = set()
    calls = casts = 0
    for a, b in regions:
        la, lb = s.count("\n", 0, a), s.count("\n", 0, b)
        lines.update(range(la, lb + 1))
        body = s[a:b]
        for m in CALL.finditer(body):
            name = m.group(1) or m.group(2)
            if name and name not in KEYWORDS:
                calls += 1
        casts += len(CAST.findall(body))
    decls = len(RAW_TY.findall(s))
    derefs = 0
    for m in FN_START.finditer(s):
        end = match_brace(s, m.end() - 1)
        fn = s[m.start():end]
        ptrs = {g for pair in PTR_VAR.findall(fn) for g in pair if g}
        for p in ptrs:
            derefs += len(re.findall(rf"(?:^|[^\w)\]\s]\s*|[=(,{{;]\s*)\*\s*{re.escape(p)}\b", fn, re.M))
        derefs += len(re.findall(r"\*\s*\(?\s*\w+\s*\.\s*(?:offset|add|sub|wrapping_add)\s*\(", fn))
    return {"raw_ptr_decls": decls, "raw_ptr_derefs": derefs, "unsafe_lines": len(lines),
            "unsafe_calls": calls, "unsafe_casts": casts}


def count_crate(crate: Path) -> dict:
    total = {"raw_ptr_decls": 0, "raw_ptr_derefs": 0, "unsafe_lines": 0,
             "unsafe_calls": 0, "unsafe_casts": 0}
    for rs in sorted((crate / "src").rglob("*.rs")) if (crate / "src").exists() else sorted(crate.rglob("*.rs")):
        text = rs.read_text(encoding="utf-8", errors="replace")
        text = re.sub(r"// >>> fuzzgen begin.*?// <<< fuzzgen end\n?", "", text, flags=re.S)
        for k, v in count_file(text).items():
            total[k] += v
    return total


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("crate", type=Path)
    ap.add_argument("--json", type=Path)
    a = ap.parse_args()
    res = count_crate(a.crate)
    print(json.dumps(res))
    if a.json:
        a.json.write_text(json.dumps(res, indent=2))


if __name__ == "__main__":
    main()
