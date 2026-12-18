#!/usr/bin/env python3
"""
Cluster-based function translation (whole functions only) using the ORIGINAL “index/span update” approach:

Workflow (per translation unit / bundle):
1) Load slices.json (generated once at start by cargo slicer).
2) Pick a bundle of function defids (cluster grouping).
3) Ask LLM to translate ALL functions in the bundle (whole functions).
4) Replace the bundle’s function spans in the source files (using .old baselines for retries).
5) cargo build (+ optional tests).
6) If success:
   a) Update ALL spans inside slices.json via modify_span(...) (span shifting math).
   b) Run cargo slicer -Zdataflow-only to refresh derived fields (liveness, etc.) without re-slicing.
   c) Remove .old files and cleanup.
7) If failure after MAX_ATTEMPTS: rollback from .old and move on.

Notes:
- This script does NOT translate chunks/pieces. It translates whole functions only.
- It can optionally allow <IMPORTS> ... </IMPORTS> from the LLM and will insert that block once per touched file
  (after inner #![...] attributes). If you don’t want that, keep allow_imports=False in prompt and parsing.
"""

import re
import os
import json
import shutil
import random
import argparse
import subprocess
from pathlib import Path

import networkx as nx
from models import get_model_from_name, ModelException




# ----------------- Representation of workflow --------------#

import difflib
import hashlib
from datetime import datetime



from collections import defaultdict

def _sha1(s: str) -> str:
    return hashlib.sha1(s.encode("utf-8", errors="ignore")).hexdigest()

def _safe_name(path: str) -> str:
    return path.replace("/", "__").replace("\\", "__")

def artifact_dir(code_dir: str, bundle_idx: int, attempt: int) -> Path:
    d = Path(code_dir, "_artifacts", f"bundle_{bundle_idx:04d}", f"attempt_{attempt:02d}")
    d.mkdir(parents=True, exist_ok=True)
    (d / "files").mkdir(exist_ok=True)
    (d / "spans").mkdir(exist_ok=True)
    return d

def snapshot_before_replacement(
    code_dir: str,
    bundle_idx: int,
    attempt: int,
    spans: list[str],
    prompt: str,
    raw_response: str,
    func_trans_list: list[str],
    imports_block: str,
) -> Path:
    """
    Save prompt/response/parsed + baseline span texts before replacement runs.
    """
    outdir = artifact_dir(code_dir, bundle_idx, attempt)

    (outdir / "prompt.txt").write_text(prompt, encoding="utf-8", errors="ignore")
    (outdir / "response_raw.txt").write_text(raw_response, encoding="utf-8", errors="ignore")

    parsed = {
        "bundle": bundle_idx,
        "attempt": attempt,
        "timestamp": datetime.now().isoformat(),
        "imports_block": imports_block,
        "spans": spans,
        "func_blocks": func_trans_list,
        "counts": {
            "num_spans": len(spans),
            "num_func_blocks": len(func_trans_list),
            "imports_nonempty": bool(imports_block.strip()),
        },
    }
    (outdir / "parsed.json").write_text(json.dumps(parsed, indent=2), encoding="utf-8")

    # Dump baseline span texts from .old (or current if .old missing)
    spans_meta = []
    for i, sp in enumerate(spans, start=1):
        s = parse_span(sp)
        old_txt = span_to_text(code_dir, sp, old=True)
        if old_txt == "":
            # If .old doesn't exist yet, fall back to current file
            old_txt = span_to_text(code_dir, sp, old=False)

        (outdir / "spans" / f"span_{i:02d}.old.rs").write_text(old_txt, encoding="utf-8", errors="ignore")
        spans_meta.append({
            "index": i,
            "span": sp,
            "file": s["file_name"],
            "old_sha1": _sha1(old_txt),
            "old_len": len(old_txt),
        })

    (outdir / "spans" / "spans.json").write_text(json.dumps(spans_meta, indent=2), encoding="utf-8")
    return outdir

def snapshot_after_replacement(
    code_dir: str,
    outdir: Path,
    spans: list[str],
) -> None:
    """
    Save per-file before/after/diff (based on .old vs current), and also dump span texts after replacement.
    """
    # group by file
    touched_files = sorted({parse_span(sp)["file_name"] for sp in spans})

    for file_name in touched_files:
        orig = Path(code_dir, file_name)
        bak = backup_path(orig)

        before_text = bak.read_text(encoding="utf-8", errors="ignore") if bak.exists() else ""
        after_text = orig.read_text(encoding="utf-8", errors="ignore") if orig.exists() else ""

        before_path = outdir / "files" / f"{_safe_name(file_name)}.before.rs"
        after_path  = outdir / "files" / f"{_safe_name(file_name)}.after.rs"
        diff_path   = outdir / "files" / f"{_safe_name(file_name)}.diff"

        before_path.write_text(before_text, encoding="utf-8", errors="ignore")
        after_path.write_text(after_text, encoding="utf-8", errors="ignore")

        diff = difflib.unified_diff(
            before_text.splitlines(True),
            after_text.splitlines(True),
            fromfile=f"{file_name}.old",
            tofile=file_name,
        )
        diff_path.write_text("".join(diff), encoding="utf-8", errors="ignore")

    # dump "new" span texts by re-reading the same coordinates (useful even if drift happens)
    spans_new_meta = []
    for i, sp in enumerate(spans, start=1):
        new_txt = span_to_text(code_dir, sp, old=False)
        (outdir / "spans" / f"span_{i:02d}.new.rs").write_text(new_txt, encoding="utf-8", errors="ignore")
        spans_new_meta.append({
            "index": i,
            "span": sp,
            "new_sha1": _sha1(new_txt),
            "new_len": len(new_txt),
        })

    (outdir / "spans" / "spans_new.json").write_text(json.dumps(spans_new_meta, indent=2), encoding="utf-8")

def snapshot_compile_result(outdir: Path, ok: bool, message: str) -> None:
    p = outdir / ("compile_ok.txt" if ok else "compile_err.txt")
    p.write_text(message, encoding="utf-8", errors="ignore")

def snapshot_test_result(outdir: Path, ok: bool, message: str) -> None:
    p = outdir / ("tests_ok.txt" if ok else "tests_err.txt")
    p.write_text(message, encoding="utf-8", errors="ignore")

def snapshot_old_baselines(code_dir: str, outdir: Path, spans: list[str]) -> None:
    """
    Copy the exact .old baseline files (as used by replace_functions) into the artifacts folder,
    so you can inspect them later (even on failure).
    """

    touched_files = sorted({parse_span(sp)["file_name"] for sp in spans})
    meta = []

    for file_name in touched_files:
        orig = Path(code_dir, file_name)

        # IMPORTANT: match the current backup naming logic
        bak = backup_path(orig)  # if switch to .rs.old, change this too

        dst = outdir / "files" / f"{_safe_name(file_name)}.baseline.old"
        if bak.exists():
            shutil.copyfile(bak, dst)
            txt = bak.read_text(encoding="utf-8", errors="ignore")
            meta.append({
                "file": file_name,
                "baseline_path": str(bak),
                "copied_to": str(dst),
                "lines": txt.count("\n") + 1 if txt else 0,
                "sha1": _sha1(txt),
                "bytes": len(txt.encode("utf-8", errors="ignore")),
            })
        else:
            meta.append({
                "file": file_name,
                "baseline_path": str(bak),
                "missing": True,
            })

    (outdir / "baseline_old_meta.json").write_text(
        json.dumps(meta, indent=2),
        encoding="utf-8"
    )



def strip_leading_attrs(txt:str) -> str:
    lines = txt.splitlines(True)
    i = 0
    while i < len(lines) and lines[i].lstrip().startswith("#["):
        i += 1
        return "".join(lines[i:]).lstrip()



# -------------------- Pretty printing --------------------
def prRed(s): print(f"\033[91m {s}\033[00m")
def prGreen(s): print(f"\033[92m {s}\033[00m")
def prCyan(s): print(f"\033[96m {s}\033[00m")
def prYellow(s): print(f"\033[93m {s}\033[00m")
def prLightPurple(s): print(f"\033[94m {s}\033[00m")
def prLightGray(s): print(f"\033[97m {s}\033[00m")


# -------------------- Slicer / dataflow --------------------
def run_slicer(code_dir: str, ofile_name: str, max_lines: int = 100000) -> int:
    prCyan("Running slicer")
    cmd = f'cd "{code_dir}" && RUSTFLAGS="-Awarnings" cargo slicer -- -Zoutput-file={ofile_name} -Zmax-lines={max_lines}'
    rc = os.system(cmd)
    return os.WEXITSTATUS(rc)

def run_dataflow(code_dir: str, ofile_name: str) -> int:
    prCyan("Running dataflow analysis")
    cmd = f'cd "{code_dir}" && RUSTFLAGS="-Awarnings" cargo slicer -- -Zdataflow-only -Zinput-file={ofile_name} -Zoutput-file={ofile_name}'
    rc = os.system(cmd)
    return os.WEXITSTATUS(rc)

def refresh_slices(code_dir: str, max_lines: int) -> None:
    rc = run_slicer(code_dir, "slices.json", max_lines=max_lines)
    if rc != 0:
        raise RuntimeError("re-slicer failed")


# -------------------- Build / test helpers --------------------
class CompileException(Exception):
    pass

def compile_crate(code_dir: str, verbose: bool = False) -> None:
    cmd = f'cd "{code_dir}" && RUSTFLAGS="-Awarnings" cargo build'
    try:
        result = subprocess.run(
            cmd,
            shell=True,
            timeout=30,
            stderr=subprocess.STDOUT if verbose else subprocess.PIPE,
            stdout=None if verbose else subprocess.PIPE,
        )
        if result.returncode != 0:
            out = (result.stdout or b"") + (result.stderr or b"")
            raise CompileException(out.decode("utf-8", errors="ignore"))
    except (subprocess.TimeoutExpired, TimeoutError):
        raise CompileException("Timeout")

def run_cmd(command: str, timeout: int = 60) -> None:
    try:
        result = subprocess.run(
            command,
            shell=True,
            timeout=timeout,
            stderr=subprocess.PIPE,
            stdout=subprocess.PIPE,
        )
        if result.returncode != 0:
            err = result.stderr.decode("utf-8", errors="ignore").strip()
            if not err:
                err = result.stdout.decode("utf-8", errors="ignore").strip()
            raise RuntimeError(err or "Command failed")
    except subprocess.TimeoutExpired:
        raise RuntimeError("Timeout")

def cleanup_target(code_dir: str) -> None:
    # Similar idea to original; simple & safe
    try:
        run_cmd(f'cd "{code_dir}" && rm -rf target', timeout=60)
    except Exception as e:
        prYellow(f"Cleanup warning: {e}")

def select_tests(code_dir: str, test_dir: str):
    test_list = []
    if not test_dir:
        return test_list

    binary_path = os.path.join(code_dir, "target/debug")
    for test_name in os.listdir(test_dir):
        if not test_name.endswith(".sh"):
            continue
        cmd = f'"{os.path.join(test_dir, test_name)}" "{binary_path}"'
        try:
            run_cmd(cmd, timeout=60)
            prGreen(f"Test {test_name} passed")
            test_list.append(test_name)
        except RuntimeError:
            prRed(f"Test {test_name} failed")
    return test_list


# -------------------- Span parsing & text extraction --------------------
def parse_span(span: str):
    # "src/xmalloc.rs:116:1: 125:2 (#0)"
    parts = span.split(":")
    file_name = parts[0]
    start_line = int(parts[1])
    start_col = int(parts[2])
    end_line = int(parts[3].strip())
    end_col = int(parts[4].split()[0])

    tail = span.split(":")[4].split()
    appendage = tail[1] if len(tail) > 1 else ""

    return {
        "file_name": file_name,
        "start_line": start_line,
        "start_col": start_col,
        "end_line": end_line,
        "end_col": end_col,
        "appendage": appendage,
    }

def _linecol_to_abs(lines, line: int, col: int) -> int:
    # lines: list[str] with newlines preserved
    # if line < 1 or line > len(lines):
    #     raise ValueError("line out of range")
    # clamp col to [1, len(line)+1]
    c = max(1, min(col, len(lines[line - 1]) + 1))
    return sum(len(lines[i]) for i in range(line - 1)) + (c - 1)

def span_to_text(code_dir: str, span: str, old: bool = False) -> str:
    s = parse_span(span)
    fpath = Path(code_dir, s["file_name"])
    if old:
        fpath = backup_path(fpath)
    if not fpath.exists():
        return ""
    text = fpath.read_text()
    lines = text.splitlines(True)
    a = _linecol_to_abs(lines, s["start_line"], s["start_col"])
    b = _linecol_to_abs(lines, s["end_line"], s["end_col"])
    return text[a:b]

def span_in_range(code_dir: str, span: str) -> bool:
    s = parse_span(span)
    p = Path(code_dir, s["file_name"])
    if not p.exists():
        return False
    n = p.read_text(encoding="utf-8", errors="ignore").count("\n") + 1
    return 1 <= s["start_line"] <= n and 1 <= s["end_line"] <= n

# ------------------- Backsups----------------------------------------------

def backup_path(p: Path) -> Path:
    return Path(str(p) + ".old")   # foo.rs.old

def restore_from_old(code_dir: str, spans: list[str]) -> None:
    touched_files = sorted({parse_span(sp)["file_name"] for sp in spans})
    for file_name in touched_files:
        orig = Path(code_dir, file_name)
        bak = backup_path(orig)
        if bak.exists():
            shutil.copyfile(bak, orig)

# -------------------- Replacement (whole functions) + import insertion --------------------
def _insert_imports_after_inner_attrs(file_text: str, imports_block: str) -> str:
    """
    Insert imports_block after any inner attributes (#![...]) at the top of the file.
    """
    if not imports_block.strip():
        return file_text

    lines = file_text.split("\n")
    inside_attr = False
    insert_at = 0

    for i, line in enumerate(lines):
        if inside_attr:
            if "]" in line:
                inside_attr = False
            insert_at = i + 1
            continue

        if line.startswith("#!"):
            insert_at = i + 1
            if "]" not in line:
                inside_attr = True
            continue

        if line.strip() == "":
            insert_at = i + 1
            continue

        insert_at = i
        break

    lines.insert(insert_at, imports_block.rstrip("\n"))
    return "\n".join(lines)

def replace_functions(code_dir: str, spans: list, replacements: list, imports_block: str):


    """
    Apply all replacements “at once” per file, based on span absolute offsets.
    Uses .old as the stable baseline for retries:
      - If <file>.old does not exist, create it from the current file.
      - For replacement, always read from <file>.old if it exists.
      - Write the modified text to the original <file>.
    Also inserts imports_block once per touched file (if non-empty).
    """

    # if len(spans) != len(replacements):
    #     raise ValueError("spans/replacements length mismatch")

    prCyan("Replacing spans:")
    for sp in spans:
        print(sp)
    

    # This is in ['the spans_1','the spans_2']
    # print(replacements)
    
    per_file = {}
    for sp, rep in zip(spans, replacements):
        s = parse_span(sp)
        per_file.setdefault(s["file_name"], []).append((s, rep))

        # the sp is the file index cordinations of the original span and the replacement is the actual code that is about to replace 
        # print(sp)
        # print(rep)

    for file_name, items in per_file.items():

        'Base text is the entire file. first is before the modification and as soon as it gets backed then we would modify on the Base text'

        # This contains dictionary, with key and value, value is  a list that contains tuple for more than one replacement in one file. and tuple[0] = meta data and tuple[1] = code snippet 
        # print("===============PER FILE=================")
        # print(per_file)
        # print(per_file.items)

        original = Path(code_dir, file_name)
        backup = backup_path(original) 

        # ......../mbrtoc32.rs
        #........./mbrtoc32.rs.old
        # print("================ Original & Backups===============")
        # print(original)
        # print(backup)


        if not original.exists():
            raise FileNotFoundError(f"Missing source file: {original}")


        if not backup.exists():
            shutil.copyfile(original, backup)

        base_text = backup.read_text()
        lines = base_text.splitlines(True)

        # print("=============================== base_text & lines ================================")
        # This reads the .old as text and converts into list for lines of codes
        # print(base_text)
        # print(lines)

        edits = []
        for s, rep in items:
            a = _linecol_to_abs(lines, s["start_line"], s["start_col"])
            b = _linecol_to_abs(lines, s["end_line"], s["end_col"])

            # old_item = span_to_text(code_dir, base_text, old=True)
            # old_has_attr = old_item.lstrip().startswith("#[")

            # rep2 = rep
            # if not old_has_attr:
            #     rep2 = strip_leading_attrs(rep)


            # edits.append((a, b, rep2))
            edits.append((a, b, rep))
            print("========================= rep =========================")
            print(rep)

            # print("================= items and edits=================================")
            # print(items)
            # print(edits)

            print("====================== starting line abs & ending line abs =======================================")
            print(a)
            print(b)


        # This part is the topolgy of the replacements, so the topology is not only existing from the callgraph but also from file. 
        edits.sort(key=lambda x: x[0], reverse=True)
        print("====================== edits order =======================================")
        print(edits)


        # print("===================edited sorts====================================")
        # print(edits)
        

        new_text = base_text


        # print("==============================new and old text============================")
        # print(new_text)

        for a, b, rep in edits:
            new_text = new_text[:a] + rep + new_text[b:]
            # print("=============== new text================================================")
            # print(new_text)

        # Insert imports once per touched file, right now we dont need to worry about imports so temp getting rid of the codes for import insertion 
        # if imports_block.strip():
        #     new_text = _insert_imports_after_inner_attrs(new_text, imports_block)
        #     print("=====================new text after imports===============================")
        #     print(new_text)



        original.write_text(new_text)

        # print("===========================original============================")
        # print(original)

        # backup.write_text(base_text)


# -------------------- Prompt construction (clusters of whole functions) --------------------
def preprocess_func(func: dict) -> dict:
    # Remove recursive call entries like original
    func["calls"] = [c for c in func.get("calls", []) if c.get("caller") != func.get("func_defid")]
    return func

def construct_prompt_for_cluster(funcs: list, allow_imports: bool = False) -> str:
    """
    funcs is list of func dicts. We require LLM output in <FUNC i>...</FUNC i> blocks.
    Optionally allow a single <IMPORTS> block (new imports only).
    """
    prompt = "Here are related functions from the codebase:\n\n"
    for i, func in enumerate(funcs, start=1):
        # Keep context light to avoid prompt explosion; you can expand if you want.
        globals_txt = ""
        if func.get("globals"):
            globals_txt = "Globals used:\n" + "\n".join([g["source"] for g in func["globals"]]) + "\n"

        imports_txt = ""
        if func.get("imports"):
            imports_txt = "Imports in file:\n" + "\n".join([imp["source"] for imp in func["imports"]]) + "\n"

        prompt += (
            f"<FUNC {i}>\n"
            f"{func['source']}\n"
            f"</FUNC {i}>\n\n"
        )

    prompt += (
        "Convert ALL of the above functions to idiomatic Rust, in the same order.\n"
        "Do not rename functions.\n"
        "Use cluster information to avoid using extern ABI.\n"
        "do not contain unsafe keyword in the function, avoid having Foreign Function Interface types.\n"
        "Each translation MUST be placed between the corresponding <FUNC i>...</FUNC i> tags.\n"
        "Any functions or variables without definitions are defined elsewhere in the code. Do not redefine them.\n"
        "DO NOT include markdown fences like ``` or ```rust.\n"
    )

#     prompt += (
#     "Convert ALL of the above functions to idiomatic Rust, in the same order.\n"
#     "Do not rename functions.\n"
#     "Do not contain unsafe keyword to wrapp the function\n"
#     "Use cluster information to avoid using extern ABI.\n"
#     "Avoid libc/FFI types in public signatures when possible.\n"
#     "Do not use unwrap/expect. Use checked conversions failure.\n"
#     "All size arithmetic must be overflow-safe\n"
#     "Each translation MUST be placed between the corresponding <FUNC i>...</FUNC i> tags.\n"
#     "Any functions or variables without definitions are defined elsewhere in the code. Do not redefine them.\n"
#     "DO NOT include markdown fences like ``` or ```rust.\n"
# )

    # prompt += (
    #     "Convert ALL of the above functions to idiomatic Rust, in the same order.\n"
    #     "Do not rename functions.\n"
    #     "\n"
    #     "UNSAFE MINIMIZATION GOAL:\n"
    #     "- You MAY use `unsafe`, but you MUST minimize it.\n"
    #     "- Do NOT mark the whole function as `unsafe fn` (do not put `unsafe` in the function signature) unless it is strictly required.\n"
    #     "- Each unsafe block must be tightly scoped\n"
    #     "\n"
    #     "CLUSTER RULE:\n"
    #     "- Use cluster information to reuse existing safe helpers/types in this codebase.\n"
    #     "- Prefer calling an existing safe wrapper instead of introducing new unsafe logic.\n"
    #     "\n"
    #     "FFI / ABI RULES:\n"
    #     "- Use cluster information to avoid using extern ABI when possible.\n"
    #     "- Avoid libc/FFI types in public signatures when possible.\n"
    #     "- If an ABI boundary is unavoidable, keep it only at the boundary and convert immediately to safe Rust types.\n"
    #     "\n"
    #     "CORRECTNESS + SAFETY RULES:\n"
    #     "- Preserve behavior identical.\n"
    #     "- check conversions \n"
    #     "- All size arithmetic must be overflow-safe.\n"
    #     "\n"
    #     "OUTPUT RULES:\n"
    #     "- Each translation MUST be placed between the corresponding <FUNC i>...</FUNC i> tags.\n"
    #     "- Any functions or variables without definitions are defined elsewhere in the code. Do not redefine them.\n"
    #     "- DO NOT include markdown fences like ``` or ```rust.\n"
    # )




    if allow_imports:
        prompt += (
            "If you need NEW imports for your changes, place ONLY the new import lines between <IMPORTS> and </IMPORTS>.\n"
            "Do NOT repeat existing imports.\n"
        )
    else:
        prompt += "Do NOT add or modify imports; assume required imports already exist.\n"

    return prompt


# -------------------- Span shifting (index approach) --------------------
def modify_span(code_dir: str, span_text: str, old_spans: list, replacements: list, new_imports: str) -> str:
    """
    Shift span_text to new coordinates after applying replacements to old_spans.
    This is the original approach, adapted to accept code_dir explicitly.
    """
    assert len(old_spans) == len(replacements)
    span_to_modify = parse_span(span_text)

    # If imports inserted into this file (we insert into all touched files),
    # then spans in those files shift by +lines(imports)+1-ish depending on insertion.
    # In the original script it only inserted into file of spans[0];
    # here we insert into any touched file, so we shift if the file was touched.
    touched_files = set(parse_span(s)["file_name"] for s in old_spans)
    # if span_to_modify["file_name"] in touched_files and new_imports.strip():
    #     start_line_offset = new_imports.count("\n") + 1
    # else:
    start_line_offset = 0

    end_line_offset = 0
    start_col_offset = 0
    end_col_offset = 0

    old_spans_parsed = [parse_span(s) for s in old_spans]
    selected = [(s, r) for s, r in zip(old_spans_parsed, replacements) if s["file_name"] == span_to_modify["file_name"]]
    if len(selected) == 0:
        return span_text

    old_spans_parsed, replacements_sel = zip(*selected)
    old_spans_parsed, replacements_sel = zip(*sorted(zip(old_spans_parsed, replacements_sel),
                                                    key=lambda x: (x[0]["start_line"], x[0]["start_col"])))
    old_spans_parsed, replacements_sel = list(old_spans_parsed), list(replacements_sel)

    internal = False

    for old_span, replacement in zip(old_spans_parsed, replacements_sel):
        # old_span entirely before span_to_modify
        if (old_span["end_line"] < span_to_modify["start_line"]) or \
           (old_span["end_line"] == span_to_modify["start_line"] and old_span["end_col"] < span_to_modify["start_col"]):

            start_line_offset += replacement.count("\n") - (old_span["end_line"] - old_span["start_line"])
            if old_span["end_line"] == span_to_modify["start_line"]:
                start_col_offset += len(replacement.split("\n")[-1]) - old_span["end_col"]
                if span_to_modify["start_line"] == span_to_modify["end_line"]:
                    end_col_offset += len(replacement.split("\n")[-1]) - old_span["end_col"]

        # old_span fully inside span_to_modify
        elif ((old_span["start_line"] > span_to_modify["start_line"]) or
              (old_span["start_line"] == span_to_modify["start_line"] and old_span["start_col"] >= span_to_modify["start_col"])) and \
             ((old_span["end_line"] < span_to_modify["end_line"]) or
              (old_span["end_line"] == span_to_modify["end_line"] and old_span["end_col"] <= span_to_modify["end_col"])):

            internal = True
            end_line_offset += replacement.count("\n") - (old_span["end_line"] - old_span["start_line"])
            if old_span["end_line"] == span_to_modify["end_line"]:
                last_line = replacement.split("\n")[-1]
                if last_line == "":
                    # replacement ends with '\n'
                    end_col_offset += len(replacement.splitlines(True)[-1]) - old_span["end_col"]
                    end_line_offset -= 1
                else:
                    end_col_offset += len(last_line) - old_span["end_col"]

        else:
            # old_span after span_to_modify OR overlaps partially => not supported
            if not ((old_span["start_line"] > span_to_modify["end_line"]) or
                    (old_span["start_line"] == span_to_modify["end_line"] and old_span["start_col"] > span_to_modify["end_col"])):
                prRed(f"Failed to modify {span_text} because it overlaps a changed span.")
                return span_text

    new_start_line = span_to_modify["start_line"] + start_line_offset
    new_end_line = span_to_modify["end_line"] + start_line_offset + end_line_offset
    new_start_col = span_to_modify["start_col"] + start_col_offset
    new_end_col = span_to_modify["end_col"] + end_col_offset

    if span_to_modify in old_spans_parsed:
        idx = old_spans_parsed.index(span_to_modify)
        rep = replacements_sel[idx]

        # Start is already correct (includes shifts)
        ns_line = new_start_line
        ns_col  = new_start_col

        parts = rep.split("\n")
        nl = len(parts) - 1  # number of '\n' in rep

        if nl == 0:
            new_end_line = ns_line
            new_end_col  = ns_col + len(rep)
        else:
            new_end_line = ns_line + nl
            new_end_col  = 1 + len(parts[-1])  # col resets after newline

    if any(x <= 0 for x in [new_start_line, new_start_col, new_end_line, new_end_col]):
        prRed(f"Failed to modify {span_text}: got non-positive indices")
        return span_text

    

    new_span = f"{span_to_modify['file_name']}:{new_start_line}:{new_start_col}: {new_end_line}:{new_end_col} {span_to_modify['appendage']}"

    # Veri
    try:
        old_text = span_to_text(code_dir, span_text, old=True)
        new_text = span_to_text(code_dir, new_span, old=False)
        if not internal:
            if old_text != new_text:
                prYellow(f"Warning: span text mismatch for {span_text}")
        else:
            if span_to_modify in old_spans_parsed:
                ind = old_spans_parsed.index(span_to_modify)
                if new_text != replacements_sel[ind]:
                    prYellow(f"Warning: internal span mismatch for {span_text}")
    except Exception:
        pass

    return new_span


# -------------------- Graph / clusters --------------------
def build_call_graph(functions: list) -> nx.DiGraph:
    G = nx.DiGraph()
    for func in functions:
        fid = func["func_defid"]
        G.add_node(fid)
        for call in func.get("calls", []):
            caller = call.get("caller")
            if caller is None:
                continue
            # Edge: caller -> callee (this func)
            G.add_edge(caller, fid)
    return G


def build_file_map(functions: list) -> dict[str, str]:
    """defid -> file_name, from each function's 'span'."""
    m = {}
    for f in functions:
        try:
            m[f["func_defid"]] = parse_span(f["span"])["file_name"]
        except Exception:
            pass
    return m

# this maybe too expensive
# def build_mdg(functions: list) -> nx.Graph:
#     # defid -> function dict
#     by_id = {f["func_defid"]: f for f in functions}
#     file_of = build_file_map(functions)

#     # base directed call graph from your existing helper
#     Gd = build_call_graph(functions)

#     # weighted undirected MDG
#     M = nx.Graph()
#     for fid in by_id:
#         M.add_node(fid)

#     # precompute global sets
#     globals_of = {}
#     for fid, f in by_id.items():
#         gs = set()
#         for g in f.get("globals", []):
#             src = g.get("source", "").strip()
#             if src:
#                 gs.add(src)
#         globals_of[fid] = gs

#     # add weights from call edges
#     for u, v in Gd.edges():
#         if u not in by_id or v not in by_id:
#             continue
#         M.add_edge(u, v, weight=M.get_edge_data(u, v, {"weight": 0})["weight"] + 10)

#     # add weights from shared globals + same-file bonus
#     nodes = list(M.nodes())
#     for i in range(len(nodes)):
#         u = nodes[i]
#         for j in range(i + 1, len(nodes)):
#             v = nodes[j]

#             w = 0
#             # shared globals
#             w += 2 * len(globals_of[u] & globals_of[v])

#             # same file
#             if file_of.get(u) and file_of.get(u) == file_of.get(v):
#                 w += 5

#             if w > 0:
#                 M.add_edge(u, v, weight=M.get_edge_data(u, v, {"weight": 0})["weight"] + w)

#     return M

def build_mdg(functions: list) -> nx.Graph:
    by_id = {f["func_defid"]: f for f in functions}
    file_of = build_file_map(functions)
    Gd = build_call_graph(functions)

    M = nx.Graph()
    for fid in by_id:
        M.add_node(fid)

    def add_w(u, v, w):
        if u == v: 
            return
        if M.has_edge(u, v):
            M[u][v]["weight"] += w
        else:
            M.add_edge(u, v, weight=float(w))

    # 1) Call edges (sparse already)
    for u, v in Gd.edges():
        if u in by_id and v in by_id:
            add_w(u, v, 10)

    # 2) Same-file edges: connect within each file but keep it sparse by chaining
    per_file = defaultdict(list)
    for fid, fn in file_of.items():
        per_file[fn].append(fid)

    for fn, fids in per_file.items():
        # chain edges so file-members are connected without a clique
        fids = sorted(fids)
        for a, b in zip(fids, fids[1:]):
            add_w(a, b, 5)

    # 3) Shared globals via inverted index (connect only those that share a global)
    glob_to_fids = defaultdict(list)
    for fid, f in by_id.items():
        for g in f.get("globals", []):
            src = (g.get("source") or "").strip()
            if src:
                glob_to_fids[src].append(fid)

    for g, fids in glob_to_fids.items():
        if len(fids) < 2:
            continue
        fids = sorted(set(fids))
        # again: chain to avoid clique
        for a, b in zip(fids, fids[1:]):
            add_w(a, b, 2)

    return M



def mq_score(M: nx.Graph, part: dict[str, int], k: int, eps: float = 1e-9) -> float:
    in_w = [0.0] * k
    out_w = [0.0] * k

    for u, v, data in M.edges(data=True):
        w = float(data.get("weight", 1.0))
        cu, cv = part[u], part[v]
        if cu == cv:
            in_w[cu] += w
        else:
            out_w[cu] += w
            out_w[cv] += w

    total = 0.0
    for c in range(k):
        denom = in_w[c] + out_w[c] + eps
        total += in_w[c] / denom
    return total

def hill_climb_bunch(M: nx.Graph, k: int, max_iters: int = 50, restarts: int = 10, seed: int = 0):
    rnd = random.Random(seed)
    nodes = list(M.nodes())
    best_part, best = None, float("-inf")

    for _ in range(restarts):
        part = {u: rnd.randrange(k) for u in nodes}
        cur = mq_score(M, part, k)

        improved = True
        it = 0
        while improved and it < max_iters:
            improved = False
            it += 1

            # try moving each node to a different cluster
            for u in nodes:
                cu = part[u]
                best_local = cur
                best_c = cu

                for c in range(k):
                    if c == cu:
                        continue
                    part[u] = c
                    s = mq_score(M, part, k)
                    if s > best_local:
                        best_local = s
                        best_c = c
                part[u] = best_c

                if best_local > cur:
                    cur = best_local
                    improved = True

        if cur > best:
            best = cur
            best_part = dict(part)

    # build clusters
    clusters = [[] for _ in range(k)]
    for u, c in best_part.items():
        clusters[c].append(u)

    # drop empties
    clusters = [c for c in clusters if c]
    return clusters, best

def best_triple(M: nx.Graph, nodes: list[str]) -> tuple[list[str], float]:
    # brute-force is OK if clusters are small/medium; otherwise use heuristics
    best = ([], float("-inf"))
    L = nodes
    for i in range(len(L)):
        for j in range(i+1, len(L)):
            for k in range(j+1, len(L)):
                a, b, c = L[i], L[j], L[k]
                w = 0.0
                for x, y in [(a,b),(a,c),(b,c)]:
                    if M.has_edge(x,y):
                        w += float(M[x][y].get("weight", 1.0))
                if w > best[1]:
                    best = ([a,b,c], w)
    return best


def cluster_to_triple_bundles(M: nx.Graph, cluster: list[str]) -> list[list[str]]:
    remaining = cluster[:]
    bundles = []
    while len(remaining) >= 3:
        tri, _ = best_triple(M, remaining)
        if not tri:
            break
        bundles.append(tri)
        rem_set = set(tri)
        remaining = [x for x in remaining if x not in rem_set]

    # leftovers (1-2) -> keep as small bundle, or merge into nearest triple later
    if remaining:
        bundles.append(remaining)
    return bundles

# def make_bundles_of_two(G: nx.DiGraph, functions: list, order: list[str]) -> list[list[str]]:
#     """
#     Return bundles of size 2 (or 1 if leftover), pairing each function with its
#     most 'related' remaining partner.

#     Relatedness score:
#       +10 if u calls v
#       +10 if v calls u
#       +2 per shared callee
#       +2 per shared caller
#       +5 if same file
#     """
#     file_of = build_file_map(functions)
#     idx = {d: i for i, d in enumerate(order)}  # stable tie-breaks

#     def score(u: str, v: str) -> int:
#         w = 0
#         if G.has_edge(u, v): w += 10
#         if G.has_edge(v, u): w += 10

#         su, sv = set(G.successors(u)), set(G.successors(v))
#         pu, pv = set(G.predecessors(u)), set(G.predecessors(v))
#         w += 2 * len(su & sv)
#         w += 2 * len(pu & pv)

#         if file_of.get(u) and file_of.get(u) == file_of.get(v):
#             w += 5
#         return w

#     used = set()
#     bundles = []

#     for u in order:
#         if u in used:
#             continue

#         # Prefer direct neighbors (calls or called-by)
#         neighbors = set(G.successors(u)) | set(G.predecessors(u))
#         candidates = [v for v in neighbors if v in idx and v not in used and v != u]

#         # Fallback: any remaining in order
#         if not candidates:
#             candidates = [v for v in order if v not in used and v != u]

#         if not candidates:
#             bundles.append([u])
#             used.add(u)
#             continue

#         # pick best candidate; tie-break by earlier appearance in `order`
#         v = max(candidates, key=lambda x: (score(u, x), -idx[x]))

#         bundles.append([u, v])
#         used.add(u)
#         used.add(v)

#     return bundles


def compute_scc_clusters(G: nx.DiGraph) -> list[list[str]]:
    """
    Return SCC-based clusters in a topological order over SCC condensation graph.
    Each cluster is a list of defids (order inside SCC is DFS postorder).
    """
    sccs = list(nx.strongly_connected_components(G))
    if not sccs:
        return []

    C = nx.condensation(G, sccs)
    clusters = []
    for scc_node in nx.topological_sort(C):
        members = list(C.nodes[scc_node]["members"])
        sub = G.subgraph(members)
        # deterministic-ish order inside SCC
        try:
            order = list(nx.dfs_postorder_nodes(sub, source=members[0]))
        except Exception:
            order = members
        clusters.append(order)
    return clusters

def chunk_list(lst: list, n: int) -> list[list]:
    return [lst[i:i+n] for i in range(0, len(lst), n)]





def main():
    parser = argparse.ArgumentParser(description="Translate clusters of whole functions to idiomatic Rust (span-index approach).")
    parser.add_argument("--code_dir", type=str, required=True, help="Root directory of the code to translate")
    parser.add_argument("--test_dir", type=str, default="", help="Directory containing .sh tests")
    parser.add_argument("--randomize", action="store_true", help="Randomize cluster order")
    parser.add_argument("--max_funcs_per_bundle", type=int, default=3, help="Split large clusters into bundles of this size")
    parser.add_argument("--max_lines", type=int, default=100000, help="Slicer -Zmax-lines for initial slicing")
    parser.add_argument("--allow_imports", action="store_true", help="Allow model to output <IMPORTS> and insert into touched files")

    # This is for manaual testing... 
    parser.add_argument("--compile_only", action="store_true", help="Only compile current code_dir and exit")

    args = parser.parse_args()

    code_dir = args.code_dir.rstrip("/")

    if args.compile_only:
        prCyan("Compile-only mode: compiling current code...")
        outdir = Path(code_dir, "_manual_compile")
        outdir.mkdir(parents=True, exist_ok=True)

        try:
            compile_crate(code_dir)
            snapshot_compile_result(outdir, ok=True, message="Compilation OK\n")
            prGreen("Compilation OK")
        except CompileException as e:
            snapshot_compile_result(outdir, ok=False, message=str(e) + "\n")
            prRed("Compilation failed.")
            print(str(e))
        return

    prCyan(f"Translating code in directory: {code_dir}")
    compile_crate(code_dir)

    selected_tests = select_tests(code_dir, args.test_dir)
    prCyan(f"Selected tests: {selected_tests}")

    # Create WIP dir
    prCyan("Creating a WIP directory which is a copy of the original")
    new_dirname = code_dir + "_WIP"
    if os.path.exists(new_dirname):
        shutil.move(new_dirname, new_dirname + "_old")
    shutil.copytree(code_dir, new_dirname)
    code_dir = new_dirname
    prCyan(f"Now working in {code_dir}")

    model = get_model_from_name("gemini")

    # Initial slicer
    rc = run_slicer(code_dir, "slices.json", max_lines=args.max_lines)
    if rc != 0:
        raise RuntimeError("Initial slicer failed")

    functions = json.loads(Path(code_dir, "slices.json").read_text())
    M = build_mdg(functions)
    print("this is checkpoint 1")
    n = M.number_of_nodes()
    k = max(1, round(n / 10))  
    clusters, best_mq = hill_climb_bunch(M, k=k, max_iters=30, restarts=8, seed=0)

    print("this is checkpoint 2")

    bundles = []
    for cl in clusters:
        bundles.extend(cluster_to_triple_bundles(M, cl))
    # print("this is checkpoint 3")

    # Build graph + clusters ONCE (index approach expects defids stable)
    # call_graph = build_call_graph(functions)
    # clusters = compute_scc_clusters(call_graph)


    # if args.randomize:
    #     random.shuffle(clusters)

    # # Split large SCC clusters into smaller bundles for prompt size
    # bundles = []
    # # for cl in clusters:
    # #     bundles.extend(chunk_list(cl, max(1, args.max_funcs_per_bundle)))
    # order = [fid for cl in clusters for fid in cl] 
    # bundles = chunk_list(order, 2)

    prCyan(f"Total bundles: {len(bundles)}")

    log_file = Path(code_dir, "log.txt")
    prompt_file = Path(code_dir, "prompts.txt")

    MAX_ATTEMPTS = 5

    for bundle_idx, bundle_defids in enumerate(bundles, start=1):
        prLightPurple(f"\n=== Bundle {bundle_idx}/{len(bundles)}: {len(bundle_defids)} function(s) ===")

        # Always reload latest slices.json (with updated spans) before each unit
        functions = json.loads(Path(code_dir, "slices.json").read_text())

        bundle_funcs = []
        missing = []
        for d in bundle_defids:
            match = next((f for f in functions if f["func_defid"] == d), None)
            if match is None:
                missing.append(d)
            else:
                bundle_funcs.append(preprocess_func(match))

        if missing:
            prYellow(f"Skipping bundle; missing defids in slices.json: {missing}")
            continue

        prompt = construct_prompt_for_cluster(bundle_funcs, allow_imports=args.allow_imports)
        prLightGray(prompt)

        with open(prompt_file, "a", encoding="utf-8") as f:
            f.write(f"\nBUNDLE {bundle_idx}\n")
            f.write("\n".join(bundle_defids) + "\n")
            f.write(prompt)
            f.write("\n" + "-" * 80 + "\n")

        conversation = [
            {"role": "system", "content": "You are an intelligent code assistant."},
            {"role": "user", "content": prompt.strip()},
        ]

        success = False
        spans_used = []
        replacements_used = []
        imports_used = ""

        for attempt in range(1, MAX_ATTEMPTS + 1):
            prCyan(f"Attempt {attempt} of {MAX_ATTEMPTS}")

            try:
                response = model.gen(conversation)[0]
            except ModelException as e:
                prRed(f"Model exception: {e}. Retrying...")
                continue

            # Record response
            with open(Path(code_dir, "responses.txt"), "a", encoding="utf-8") as f_resp:
                f_resp.write(f"BUNDLE {bundle_idx} Attempt {attempt}\n")
                f_resp.write("Defids:\n" + "\n".join(bundle_defids) + "\n")
                f_resp.write("Response:\n")
                f_resp.write(response)
                f_resp.write("\n" + "-" * 80 + "\n")

            # Parse IMPORTS
            imports_block = ""
            if args.allow_imports and "<IMPORTS>" in response and "</IMPORTS>" in response:
                try:
                    imports_block = response.split("<IMPORTS>")[1].split("</IMPORTS>")[0].strip("\n")
                except Exception:
                    imports_block = ""

            # Parse FUNC blocks
            pat = re.compile(r"<\s*FUNC\s*(\d+)\s*>\s*(.*?)\s*</\s*FUNC\s*\1\s*>", re.DOTALL)
            blocks = [(int(m.group(1)), m.group(2).strip()) for m in pat.finditer(response)]
            blocks.sort(key=lambda x: x[0])
            func_trans_list = [txt for _, txt in blocks]

            if len(func_trans_list) != len(bundle_funcs):
                prRed(f"Expected {len(bundle_funcs)} <FUNC i> blocks, got {len(func_trans_list)}. Retrying...")
                conversation += [{"role": "assistant", "content": response}]
                conversation += [{"role": "user", "content": "You must output one <FUNC i>...</FUNC i> block for each input function, in order."}]
                continue

            # Collect spans for the whole functions (not chunks/pieces)
            spans = [f["span"] for f in bundle_funcs]

            restore_from_old(code_dir, spans)

            # ---- INSERT HERE ----
            if any(not span_in_range(code_dir, sp) for sp in spans):
                prYellow("Detected out-of-range spans; re-slicing to refresh slices.json")
                refresh_slices(code_dir, args.max_lines)
                functions = json.loads(Path(code_dir, "slices.json").read_text())

                # rebuild bundle_funcs from defids again
                bundle_funcs = []
                for d in bundle_defids:
                    match = next((f for f in functions if f["func_defid"] == d), None)
                    if match:
                        bundle_funcs.append(preprocess_func(match))

                spans = [f["span"] for f in bundle_funcs]
            # ---- END INSERT ----

            # --- ARTIFACTS: save prompt/response/parsed + baseline span texts ---
            outdir = snapshot_before_replacement(
                code_dir=code_dir,
                bundle_idx=bundle_idx,
                attempt=attempt,
                spans=spans,
                prompt=prompt,
                raw_response=response,
                func_trans_list=func_trans_list,
                imports_block=imports_block,
            )
            snapshot_old_baselines(code_dir, outdir, spans)  

            restore_from_old(code_dir, spans)

            # Apply replacement
            try:
                replace_functions(code_dir, spans, func_trans_list, imports_block)
                # snapshot_old_baselines(code_dir, outdir, spans)
                # snapshot_after_replacement(code_dir, outdir, spans)
            except Exception as e:
                prRed(f"Replacement failed: {e}. Retrying...")

                snapshot_old_baselines(code_dir, outdir, spans)  # <--- add this too
                snapshot_compile_result(outdir, ok=False, message=f"Replacement failed before compile:\n{e}\n")

                conversation += [{"role": "assistant", "content": response}]
                conversation += [{"role": "user", "content": "Your output caused a replacement failure. Regenerate the translations cleanly in <FUNC i> blocks only."}]
                continue

            # Compile
            prCyan("Attempting to compile the new code")
            try:
                compile_crate(code_dir)

                snapshot_compile_result(outdir, ok=True, message="Compilation OK\n")
            except CompileException as e:
                prRed("Compilation failed.")
                err_msg = str(e)

                snapshot_compile_result(outdir, ok=False, message=err_msg + "\n")

                if "Timeout" in err_msg:
                    prRed("Timeout. Retrying...")
                    continue

                feedback = (
                    "The translation generated the following compile error:\n"
                    f"{err_msg}\n\n"
                    "Please regenerate ALL functions in the same format:\n"
                    "<FUNC i>...</FUNC i>\n"
                    + ("Optionally <IMPORTS>...</IMPORTS>\n" if args.allow_imports else "")
                    + "DO NOT include markdown code fences like ```.\n"
                )



                prLightGray(feedback)
                conversation += [{"role": "assistant", "content": response}]
                conversation += [{"role": "user", "content": feedback.strip()}]
                continue

            # Tests (optional)
            if selected_tests:
                prCyan("Running tests")
                binary_path = os.path.join(code_dir, "target/debug")
                cmd = " && ".join(f'"{os.path.join(args.test_dir, t)}" "{binary_path}"' for t in selected_tests)
                try:
                    run_cmd(cmd, timeout=120)

                    snapshot_test_result(outdir, ok=True, message="Tests OK\n")
                except RuntimeError as e:
                    prRed(f"Tests failed: {e}")

                    snapshot_test_result(outdir, ok=False, message=str(e) + "\n")

                    # maybe we could reinforce the constraints again, as the input token is too large 
                    # so it forgets the conditions in the prevous prompts. 
                    # more techinical into what safe codes

                    # by looking at the simplier cases. (just to see the context usefulness)
                    # orders matters or not? 
                    feedback = (
                        "The translated code compiled but failed tests.\n"
                        "Please regenerate ALL functions in the same format:\n"
                        "<FUNC i>...</FUNC i>\n"
                        + "DO NOT include markdown code fences.\n"
                    )
                    prLightGray(feedback)
                    conversation += [{"role": "assistant", "content": response}]
                    conversation += [{"role": "user", "content": feedback.strip()}]
                    continue

            # Success for this bundle
            success = True
            spans_used = spans
            replacements_used = func_trans_list
            imports_used = imports_block
            prGreen("Bundle compiled (and tests passed if enabled).")
            break

        if success:
            # Update spans in slices.json using the index approach
            prCyan("Updating spans in slices.json (index approach)")
            functions = json.loads(Path(code_dir, "slices.json").read_text())

            for f_num, f in enumerate(functions):
                functions[f_num]["span"] = modify_span(code_dir, f["span"], spans_used, replacements_used, imports_used)

                # Keep the rest consistent too (even if we no longer use chunking)
                for i, sp in enumerate(f.get("pieces", [])):
                    functions[f_num]["pieces"][i] = modify_span(code_dir, sp, spans_used, replacements_used, imports_used)
                for i, ch in enumerate(f.get("chunks", [])):
                    functions[f_num]["chunks"][i]["span"] = modify_span(code_dir, ch["span"], spans_used, replacements_used, imports_used)
                    for j, sp in enumerate(ch.get("pieces", [])):
                        functions[f_num]["chunks"][i]["pieces"][j] = modify_span(code_dir, sp, spans_used, replacements_used, imports_used)

            Path(code_dir, "slices.json").write_text(json.dumps(functions, indent=2))

            # Refresh dataflow facts against new code
            rc = run_dataflow(code_dir, "slices.json")
            if rc != 0:
                prRed("Dataflow analysis failed after success; you may want to inspect slices.json")
                # We still proceed; spans are already updated.

            # Remove .old baselines ONLY after everything is stable
            for file in Path(code_dir).rglob("*.old"):
                try:
                    file.unlink()
                except Exception:
                    pass

            cleanup_target(code_dir)

            with open(log_file, "a", encoding="utf-8") as f:
                f.write(f"Bundle {bundle_idx} Success (n={len(bundle_defids)})\n")

        else:
            # Rollback changes for this bundle
            prRed("Rolling back changes for bundle (all touched files)")
            touched_files = set(parse_span(sp)["file_name"] for sp in (spans_used or [f["span"] for f in bundle_funcs]))
            for rel in touched_files:
                orig = Path(code_dir, rel)
                bak = backup_path(orig)
                if bak.exists():
                    shutil.copyfile(bak, orig)
                    try:
                        bak.unlink()
                    except Exception:
                        pass

            cleanup_target(code_dir)

            with open(log_file, "a", encoding="utf-8") as f:
                f.write(f"Bundle {bundle_idx} Failure (n={len(bundle_defids)})\n")

    prGreen("Done.")


if __name__ == "__main__":
    main()
