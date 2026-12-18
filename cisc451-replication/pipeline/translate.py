"""Translation unit: rewrite each bundle with the LLM, apply it at its spans,
validate with Cargo, repair from compiler/test feedback, and roll back if
every attempt fails.

Usage:
  python -m pipeline.translate --repo work/pwd --slices work/pwd/slices.json \
      --bundles work/pwd/bundles.json --run runs/pwd
Outputs in runs/<name>/: log.jsonl (one line per bundle), llm/ (raw
prompts and responses), slices_final.json (shifted spans).
"""
from __future__ import annotations

import argparse
import json
import subprocess
import time
from pathlib import Path

from pipeline.cluster import load_config
from pipeline.llm import LLM
from pipeline.prompt import build_prompt, parse_response, violates_constraints
from pipeline.slices import load, save
from pipeline.spans import Transaction, apply_replacements, extract, restore_spans


def cargo(repo: Path, args: list[str], timeout: int) -> tuple[bool, str]:
    try:
        p = subprocess.run(["cargo", *args, "--quiet", "--color", "never"], cwd=repo,
                           capture_output=True, text=True, timeout=timeout)
        return p.returncode == 0, (p.stderr + p.stdout)[-8000:]
    except subprocess.TimeoutExpired:
        return False, f"cargo {' '.join(args)} timed out after {timeout}s"


def validate(repo: Path, cfg: dict) -> tuple[bool, str]:
    ok, out = cargo(repo, ["build"], cfg["build_timeout_s"])
    if not ok:
        return False, "BUILD FAILED\n" + out
    if cfg.get("run_tests", True):
        ok, out = cargo(repo, ["test"], cfg["test_timeout_s"])
        if not ok:
            return False, "TESTS FAILED\n" + out
    return True, ""


def run(repo: Path, slices_path: Path, bundles_path: Path, run_dir: Path) -> dict:
    cfg = load_config()
    funcs = load(slices_path)
    by_id = {f.fid: f for f in funcs}
    bundles = json.loads(bundles_path.read_text())["bundles"]
    llm = LLM(cfg["llm"], run_dir / "llm")
    run_dir.mkdir(parents=True, exist_ok=True)
    log = open(run_dir / "log.jsonl", "w", encoding="utf-8")
    ok_base, msg = validate(repo, cfg)
    if not ok_base:
        raise SystemExit("The input repository does not build/test cleanly:\n" + msg)
    stats = {"bundles": len(bundles), "accepted": 0, "rolled_back": 0, "attempts": 0}
    for bi, b in enumerate(bundles):
        members = [by_id[fid] for fid in b["functions"] if fid in by_id]
        files = {f.file for f in members}
        feedback, accepted, attempts = None, False, 0
        t0 = time.time()
        with Transaction(repo, files, run_dir / "backup") as tx:
            for attempt in range(1, cfg["max_attempts"] + 1):
                attempts = attempt
                current = [(f.name, extract(repo, f)) for f in members]
                prompt = build_prompt(current, feedback=feedback)
                outs = parse_response(llm.complete(prompt), len(members))
                if outs is None:
                    feedback = "The response did not contain every <FUNC i> block."
                    continue
                bad = next((v for v in map(violates_constraints, outs) if v), None)
                if bad:
                    feedback = f"Constraint violated: {bad}."
                    continue
                saved = apply_replacements(repo, list(zip(members, outs)), funcs)
                ok, feedback = validate(repo, cfg)
                if ok:
                    accepted = True
                    break
                tx.rollback()
                restore_spans(saved)
        stats["attempts"] += attempts
        stats["accepted" if accepted else "rolled_back"] += 1
        log.write(json.dumps({"bundle": bi, "cluster": b.get("cluster"), "functions": b["functions"],
                              "accepted": accepted, "attempts": attempts,
                              "seconds": round(time.time() - t0, 1),
                              "last_error": None if accepted else (feedback or "")[-2000:]}) + "\n")
        log.flush()
        save(run_dir / "slices_final.json", funcs)
    log.close()
    (run_dir / "summary.json").write_text(json.dumps(stats, indent=2))
    print(json.dumps(stats))
    return stats


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", type=Path, required=True)
    ap.add_argument("--slices", type=Path, required=True)
    ap.add_argument("--bundles", type=Path, required=True)
    ap.add_argument("--run", type=Path, required=True)
    a = ap.parse_args()
    run(a.repo, a.slices, a.bundles, a.run)


if __name__ == "__main__":
    main()
