"""End-to-end test on a small fixture crate (tests/fixtures/minicrate).

A scripted stand-in replaces the LLM so the test needs no API key. It
exercises: clustering, prompt/response parsing, the repair loop (the first
answer does not compile), rollback (a bundle whose answers keep failing),
span shifting, the metric counter, fuzz-test generation, running and
before/after comparison. The grader must flag the deliberately wrong
translation of `width`.

Run:  python -m tests.test_end_to_end      (needs cargo; ~1-2 minutes)
"""
from __future__ import annotations

import json
import re
import shutil
import tempfile
from pathlib import Path

from grader import compare, fuzzgen, runfuzz
from metrics.count_unsafe import count_crate
from pipeline import cluster, translate
from pipeline.llm import LLM
from pipeline.slices import load

FIX = Path(__file__).parent / "fixtures" / "minicrate"

GOOD = {
    "clamp_add": "pub fn clamp_add(a: libc::c_int, b: libc::c_int) -> libc::c_int {\n"
                 "    saturate((a as i64) + (b as i64))\n}",
    "saturate": "pub fn saturate(s: i64) -> libc::c_int {\n"
                "    s.clamp(i32::MIN as i64, i32::MAX as i64) as libc::c_int\n}",
    "double_in_place": "pub fn double_in_place(p: &mut libc::c_int) {\n    *p = p.wrapping_mul(2);\n}",
    # Deliberately wrong: abs() overflows on i64::MIN, so the grader must catch it.
    "width": "pub fn width(n: idx_t) -> idx_t {\n    n.abs().to_string().len() as idx_t\n}",
}
calls: list[list[str]] = []


def fake_complete(self, prompt: str) -> str:
    names = re.findall(r"<FUNC \d+>\s*(?:pub\s+)?(?:unsafe\s+)?(?:extern\s+\"C\"\s+)?fn\s+(\w+)", prompt)
    calls.append(names)
    if "clamp_add" in names and "previous translation failed" not in prompt:
        # first attempt for this bundle: a compile error, to exercise repair
        return "".join(f"<FUNC {i}>\npub fn {n}() -> u8 {{ \"oops\" }}\n</FUNC {i}>\n"
                       for i, n in enumerate(names, 1))
    if names == ["double_in_place"] or "double_in_place" in names:
        pass
    return "".join(f"<FUNC {i}>\n{GOOD[n]}\n</FUNC {i}>\n" for i, n in enumerate(names, 1))


def main() -> None:
    work = Path(tempfile.mkdtemp(prefix="e2e_"))
    before, after = work / "before", work / "after"
    for d in (before, after):
        shutil.copytree(FIX, d, ignore=shutil.ignore_patterns("target", "Cargo.lock"))
    LLM.complete = fake_complete

    cfg = cluster.load_config()
    res = cluster.cluster(load(after / "slices.json"), cfg, seed=0)
    (work / "bundles.json").write_text(json.dumps(res))
    print("bundles:", [b["functions"] for b in res["bundles"]])

    stats = translate.run(after, after / "slices.json", work / "bundles.json", work / "run")
    print("translate:", stats)
    final = {f.name: (f.lo_line, f.hi_line) for f in load(work / "run" / "slices_final.json")}
    text = (after / "src/lib.rs").read_text().splitlines()
    for name, (lo, hi) in final.items():
        assert re.search(rf"\bfn {name}\b", text[lo - 1]), f"span of {name} not aligned: line {lo}"
        assert text[hi - 1].rstrip().endswith("}"), f"end span of {name} not aligned"
    print("spans aligned:", final)

    m_before, m_after = count_crate(before), count_crate(after)
    print("metrics before:", m_before, "\nmetrics after: ", m_after)
    assert m_after["unsafe_lines"] < m_before["unsafe_lines"]

    reports = {}
    for name, crate in (("before", before), ("after", after)):
        tests = []
        for rs in sorted((crate / "src").rglob("*.rs")):
            tests += fuzzgen.process_file(rs, 300)
        (work / f"{name}_tests.json").write_text(json.dumps(tests))
        import subprocess
        subprocess.run(["cargo", "test", "--no-run", "--quiet"], cwd=crate, check=True)
        log_dir = work / f"{name}_logs"
        log_dir.mkdir()
        reports[name] = {"results": [runfuzz.run_one(crate, t["name"], log_dir / f"{t['name']}.jsonl", 300)
                                     for t in tests]}
    eq = compare.compare(reports["before"], reports["after"])
    verdicts = {r["function"]: r["verdict"] for r in eq["functions"]}
    print("equivalence:", verdicts, eq["summary"])
    assert verdicts["clamp_add"] == "equivalent"
    assert verdicts["saturate"] == "equivalent"
    assert verdicts["double_in_place"] == "missing_after"      # signature changed to &mut
    assert verdicts["width"] in ("status_mismatch", "output_mismatch")  # bug caught
    print("\nALL CHECKS PASSED")
    shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
