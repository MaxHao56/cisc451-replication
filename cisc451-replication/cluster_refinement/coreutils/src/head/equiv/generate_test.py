import re
from pathlib import Path
from collections import defaultdict

ROOT = Path(__file__).resolve().parent

# change these if your folders are elsewhere
ORACLE_ROOT = ROOT.parent / "rust" / "src"
CANDIDATE_ROOT = ROOT.parent / "rust_WIP" / "src"

GENERATED_DIR = ROOT / "generated"
SRC_DIR = ROOT / "src"
TESTS_DIR = ROOT / "tests"

CRATE_NAME = "equiv"   # change if your Cargo crate name is different



def clean_rust_text(text: str) -> str:
    
    text = re.sub(r'(?m)^[ \t]*#\[[^\]]*\][ \t]*\n?', '', text)

    
    text = re.sub(r'(?m)^[ \t]*#!\[[^\]]*\][ \t]*\n?', '', text)

    
    text = re.sub(r'\n{3,}', '\n\n', text)

    return text



def normalize_type(t: str) -> str:
    t = (t or "").strip()
    t = re.sub(r'\s+', ' ', t)

    replacements = {
        "::libc::c_int": "i32",
        "libc::c_int": "i32",
        "c_int": "i32",

        "::libc::c_uint": "u32",
        "libc::c_uint": "u32",
        "c_uint": "u32",

        "::libc::c_long": "i64",
        "libc::c_long": "i64",
        "c_long": "i64",

        "::libc::c_ulong": "u64",
        "libc::c_ulong": "u64",
        "c_ulong": "u64",

        "::libc::c_short": "i16",
        "libc::c_short": "i16",
        "c_short": "i16",

        "::libc::c_ushort": "u16",
        "libc::c_ushort": "u16",
        "c_ushort": "u16",

        "::libc::c_char": "i8",
        "libc::c_char": "i8",
        "c_char": "i8",

        "::libc::c_uchar": "u8",
        "libc::c_uchar": "u8",
        "c_uchar": "u8",

        "::libc::c_schar": "i8",
        "libc::c_schar": "i8",
        "c_schar": "i8",

        "::libc::c_float": "f32",
        "libc::c_float": "f32",
        "c_float": "f32",

        "::libc::c_double": "f64",
        "libc::c_double": "f64",
        "c_double": "f64",

        "::libc::c_void": "libc::c_void",
        "libc::c_void": "libc::c_void",
        "c_void": "libc::c_void",

        "size_t": "usize",
        "ssize_t": "isize",
        "idx_t": "i64",
        "wint_t": "i32",
        "nl_item": "i32",
    }

    for k, v in replacements.items():
        t = t.replace(k, v)

    t = re.sub(r'\s+', '', t)
    return t



def split_top_level_commas(text: str):
    parts = []
    cur = []
    depth = 0
    in_str = False
    i = 0

    while i < len(text):
        ch = text[i]

        if ch == '"' and (i == 0 or text[i - 1] != "\\"):
            in_str = not in_str
            cur.append(ch)
            i += 1
            continue

        if not in_str:
            if ch in "([{<":
                depth += 1
            elif ch in ")]}>":
                depth -= 1
            elif ch == "," and depth == 0:
                part = "".join(cur).strip()
                if part:
                    parts.append(part)
                cur = []
                i += 1
                continue

        cur.append(ch)
        i += 1

    tail = "".join(cur).strip()
    if tail:
        parts.append(tail)

    return parts


def parse_arg_type(arg: str) -> str:
    arg = arg.strip()

    if arg == "...":
        return "..."

    if ":" in arg:
        _, ty = arg.split(":", 1)
        return normalize_type(ty)

    return normalize_type(arg)


def is_pointer_like_type(t: str) -> bool:
    t = t.strip()
    return (
        "*" in t
        or "&" in t
        or t == "..."
        or "fn(" in t
        or 'extern"C"fn' in t
        or "[" in t
        or "]" in t
    )


def params_are_allowed(raw_args: str) -> bool:
    args = split_top_level_commas(raw_args.strip())
    for arg in args:
        ty = parse_arg_type(arg)
        if ty == "":
            return False
        if is_pointer_like_type(ty):
            return False
    return True


def return_is_allowed(ret: str) -> bool:
    ret = (ret or "").strip()
    if ret in ("", "()"):
        return False
    if is_pointer_like_type(ret):
        return False
    return True



NAME_RE = re.compile(r'fn\s+([A-Za-z_]\w*)\s*$')


def extract_unsafe_functions(text: str):
    """
    Returns list of dicts:
    {
      "name": ...,
      "raw_args": ...,
      "args": [...],
      "ret": ...,
      "sig_text": ...
    }
    """
    out = []

    # remove comments to reduce confusion
    text_wo_comments = re.sub(r'//.*', '', text)
    text_wo_comments = re.sub(r'/\*.*?\*/', '', text_wo_comments, flags=re.S)

    idx = 0
    while True:
        m = re.search(r'\bunsafe\b', text_wo_comments[idx:])
        if not m:
            break
        start = idx + m.start()

        # find the next '{' after this unsafe fn signature
        fn_pos = text_wo_comments.find("fn", start)
        if fn_pos == -1:
            break

        brace_pos = text_wo_comments.find("{", fn_pos)
        semi_pos = text_wo_comments.find(";", fn_pos)

        if brace_pos == -1 and semi_pos == -1:
            break

        # if foreign declaration ends with ';' before '{', skip it
        if semi_pos != -1 and (brace_pos == -1 or semi_pos < brace_pos):
            idx = fn_pos + 2
            continue

        sig_text = text_wo_comments[start:brace_pos].strip()

        if "fn" not in sig_text:
            idx = brace_pos + 1
            continue

        # name
        before_paren = sig_text.split("(", 1)[0].strip()
        name_match = re.search(r'fn\s+([A-Za-z_]\w*)\s*$', before_paren)
        if not name_match:
            idx = brace_pos + 1
            continue
        name = name_match.group(1)

        # args: find matching ) for first (
        paren_start = sig_text.find("(")
        if paren_start == -1:
            idx = brace_pos + 1
            continue

        depth = 0
        paren_end = -1
        for i in range(paren_start, len(sig_text)):
            ch = sig_text[i]
            if ch == "(":
                depth += 1
            elif ch == ")":
                depth -= 1
                if depth == 0:
                    paren_end = i
                    break

        if paren_end == -1:
            idx = brace_pos + 1
            continue

        raw_args = sig_text[paren_start + 1:paren_end].strip()

        ret = ""
        after = sig_text[paren_end + 1:].strip()
        if after.startswith("->"):
            ret = normalize_type(after[2:].strip())

        args = [parse_arg_type(a) for a in split_top_level_commas(raw_args)] if raw_args else []

        out.append({
            "name": name,
            "raw_args": raw_args,
            "args": args,
            "ret": ret,
            "sig_text": sig_text,
        })

        idx = brace_pos + 1

    return out



def scan_dir(root: Path):
    funcs = {}
    per_file = defaultdict(list)

    for path in root.rglob("*.rs"):
        file_stem = path.stem
        text = path.read_text(errors="ignore")
        items = extract_unsafe_functions(text)

        for item in items:
            key = (file_stem, item["name"])
            funcs[key] = item
            per_file[file_stem].append(item["name"])

    return funcs, per_file



def write_generated_files():
    GENERATED_DIR.mkdir(exist_ok=True, parents=True)

    for f in GENERATED_DIR.glob("*.rs"):
        f.unlink()

    files = set()

    for path in ORACLE_ROOT.rglob("*.rs"):
        files.add(path.stem)
        text = clean_rust_text(path.read_text(errors="ignore"))
        (GENERATED_DIR / f"oracle_{path.stem}.rs").write_text(text)

    for path in CANDIDATE_ROOT.rglob("*.rs"):
        files.add(path.stem)
        text = clean_rust_text(path.read_text(errors="ignore"))
        (GENERATED_DIR / f"candidate_{path.stem}.rs").write_text(text)

    return files



def write_lib_rs(files):
    SRC_DIR.mkdir(exist_ok=True, parents=True)

    lines = [
        "#![allow(warnings)]",
        "#![allow(unexpected_cfgs)]",
        "",
        "pub mod oracle {",
    ]

    for file in sorted(files):
        lines.append(f'    pub mod {file} {{ include!("../generated/oracle_{file}.rs"); }}')

    lines += [
        "}",
        "",
        "pub mod candidate {",
    ]

    for file in sorted(files):
        lines.append(f'    pub mod {file} {{ include!("../generated/candidate_{file}.rs"); }}')

    lines += [
        "}",
        "",
    ]

    (SRC_DIR / "lib.rs").write_text("\n".join(lines))



def rust_tuple_type(types):
    if len(types) == 1:
        return types[0]
    return "(" + ", ".join(types) + ")"


def write_tests(matches):
    TESTS_DIR.mkdir(exist_ok=True, parents=True)

    lines = [
        "// AUTO GENERATED",
        "use bolero::check;",
        f"use {CRATE_NAME}::{{oracle, candidate}};",
        "",
    ]

    for file_name, fn_name, meta in matches:
        args = meta["args"]

        lines.append("#[test]")
        lines.append(f"fn fuzz_{file_name}_{fn_name}() {{")

        if len(args) == 0:
            lines.append("    check!().for_each(|_| {")
            lines.append(f"        let o = unsafe {{ oracle::{file_name}::{fn_name}() }};")
            lines.append(f"        let c = unsafe {{ candidate::{file_name}::{fn_name}() }};")
        elif len(args) == 1:
            lines.append(f"    check!().with_type::<{args[0]}>().for_each(|arg| {{")
            lines.append("        let a0 = *arg;")
            lines.append(f"        let o = unsafe {{ oracle::{file_name}::{fn_name}(a0) }};")
            lines.append(f"        let c = unsafe {{ candidate::{file_name}::{fn_name}(a0) }};")
        else:
            tuple_ty = rust_tuple_type(args)
            lines.append(f"    check!().with_type::<{tuple_ty}>().for_each(|args| {{")
            lines.append("        let args = *args;")
            for i in range(len(args)):
                lines.append(f"        let a{i} = args.{i};")
            params = ", ".join(f"a{i}" for i in range(len(args)))
            lines.append(f"        let o = unsafe {{ oracle::{file_name}::{fn_name}({params}) }};")
            lines.append(f"        let c = unsafe {{ candidate::{file_name}::{fn_name}({params}) }};")

        lines.append("        assert_eq!(o, c);")
        lines.append("    });")
        lines.append("}")
        lines.append("")

    (TESTS_DIR / "auto_equiv.rs").write_text("\n".join(lines))



def main():
    print(f"Oracle path   : {ORACLE_ROOT}")
    print(f"Candidate path: {CANDIDATE_ROOT}")

    files = write_generated_files()

    oracle, oracle_per_file = scan_dir(ORACLE_ROOT)
    candidate, candidate_per_file = scan_dir(CANDIDATE_ROOT)

    SKIP_FUNCTIONS = {
        "exit", "_exit", "abort",
        "malloc", "calloc", "free",
        "__errno_location", "__ctype_b_loc",
    }

    print("\nParsed function counts:")
    all_seen_files = sorted(set(oracle_per_file) | set(candidate_per_file))
    for f in all_seen_files:
        print(
            f"  {f}: oracle={len(oracle_per_file.get(f, []))}, "
            f"candidate={len(candidate_per_file.get(f, []))}"
        )

    matches = []

    print("\nOracle-only filtering:")
    for (file_name, fn_name), o in sorted(oracle.items()):
        if fn_name in SKIP_FUNCTIONS:
            print(f"SKIP {file_name}::{fn_name} -> skip list")
            continue

        if not params_are_allowed(o["raw_args"]):
            print(f"SKIP {file_name}::{fn_name} -> bad params: {o['raw_args']}")
            continue

        if not return_is_allowed(o["ret"]):
            print(f"SKIP {file_name}::{fn_name} -> bad return: {o['ret']}")
            continue

        print(f"KEEP {file_name}::{fn_name} -> {o['raw_args']} -> {o['ret']}")
        matches.append((file_name, fn_name, o))

    print(f"\nValid functions: {len(matches)}")
    print(f"Files detected: {len(files)}")

    write_lib_rs(files)
    write_tests(matches)

    print("\nGenerated:")
    print(" - src/lib.rs")
    print(" - tests/auto_equiv.rs")


if __name__ == "__main__":
    main()