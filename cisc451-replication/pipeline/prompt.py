"""Guided prompt construction and response parsing (paper Listing 3)."""
from __future__ import annotations

import re

INSTRUCTIONS = """\
Convert ALL of the above functions to idiomatic Rust, in the same order.
Do not rename functions. Keep each function's signature compatible with its callers.
Use the cluster information to avoid using the extern ABI.
Do not use the `unsafe` keyword in any function, and avoid foreign function interfaces.
Each translation MUST be placed between the corresponding <FUNC i> ... </FUNC i> tags.
Any functions or variables without definitions are defined elsewhere in the project.
DO NOT include markdown fences like ``` or ```rust.
Do NOT add or modify imports; assume required imports already exist.
"""


def build_prompt(funcs_code: list[tuple[str, str]], context: str = "",
                 feedback: str | None = None) -> str:
    """funcs_code: list of (function name, current source)."""
    parts = []
    if context:
        parts.append("Read-only context (do not translate):\n" + context.strip() + "\n")
    for i, (name, code) in enumerate(funcs_code, 1):
        parts.append(f"<FUNC {i}>\n{code.strip()}\n</FUNC {i}>")
    parts.append(INSTRUCTIONS)
    if feedback:
        parts.append("Your previous translation failed with the errors below. "
                     "Fix them and return all functions again in the same format.\n"
                     + feedback.strip()[:6000])
    return "\n\n".join(parts)


TAG = re.compile(r"<FUNC\s+(\d+)>\s*(.*?)\s*</FUNC\s+\1>", re.DOTALL)
FENCE = re.compile(r"^```[a-zA-Z]*\s*|\s*```$")


def parse_response(text: str, n: int) -> list[str] | None:
    """Return the n translated functions in order, or None if any is missing."""
    found = {int(i): FENCE.sub("", body).strip() for i, body in TAG.findall(text)}
    if any(i not in found or not found[i] for i in range(1, n + 1)):
        return None
    return [found[i] for i in range(1, n + 1)]


def violates_constraints(code: str) -> str | None:
    """Cheap checks applied before compiling."""
    if re.search(r"\bunsafe\b", code):
        return "output contains the `unsafe` keyword"
    if re.search(r'\bextern\s+"C"', code):
        return 'output contains an extern "C" declaration'
    return None
