import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent

ORACLE_ROOT = ROOT.parent / "rust" / "src"
CANDIDATE_ROOT = ROOT.parent / "rust_WIP_old" / "src"

GENERATED_DIR = ROOT / "generated"
TESTS_DIR = ROOT / "tests"
SRC_DIR = ROOT / "src"

# --------------------------------
# Regex: ONLY unsafe functions
# --------------------------------
FN_RE = re.compile(
    r'(?:pub\s+)?unsafe\s+(?:extern\s+"C"\s+)?fn\s+([A-Za-z_]\w*)\s*\(([^)]*)\)\s*(?:->\s*([^ {]+))?',
    re.MULTILINE,
)

# --------------------------------
# Normalize common C2Rust types
# --------------------------------
def normalize_type(t: str) -> str:
    t = (t or "").strip()

    replacements = {
        "libc::c_int": "i32",
        "::libc::c_int": "i32",
        "c_int": "i32",

        "libc::c_uint": "u32",
        "::libc::c_uint": "u32",
        "c_uint": "u32",

        "libc::c_long": "i64",
        "::libc::c_long": "i64",
        "c_long": "i64",

        "libc::c_ulong": "u64",
        "::libc::c_ulong": "u64",
        "c_ulong": "u64",

        "libc::c_short": "i16",
        "::libc::c_short": "i16",
        "c_short": "i16",

        "libc::c_ushort": "u16",
        "::libc::c_ushort": "u16",
        "c_ushort": "u16",

        "libc::c_char": "i8",
        "::libc::c_char": "i8",
        "c_char": "i8",

        "libc::c_uchar": "u8",
        "::libc::c_uchar": "u8",
        "c_uchar": "u8",

        "libc::c_schar": "i8",
        "::libc::c_schar": "i8",
        "c_schar": "i8",

        "libc::c_double": "f64",
        "::libc::c_double": "f64",
        "c_double": "f64",

        "libc::c_float": "f32",
        "::libc::c_float": "f32",
        "c_float": "f32",

        "libc::c_void": "libc::c_void",
        "::libc::c_void": "libc::c_void",
        "c_void": "libc::c_void",

        "size_t": "usize",
        "ssize_t": "isize",
        "idx_t": "i64",
        "wint_t": "i32",
        "nl_item": "i32",
    }

    for k, v in replacements.items():
        t = t.replace(k, v)

    return " ".join(t.split()).strip()


# --------------------------------
# Helpers
# --------------------------------
def split_args(args_text: str):
    if not args_text.strip():
        return []

    parts = []
    current = []
    depth = 0

    for ch in args_text:
        if ch in "(<[":
            depth += 1
        elif ch in ")>]":
            depth -= 1

        if ch == "," and depth == 0:
            part = "".join(current).strip()
            if part:
                parts.append(part)
            current = []
        else:
            current.append(ch)

    tail = "".join(current).strip()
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
        or "fn(" in t
        or 'extern "C" fn' in t
        or t == "..."
    )


def is_mutable_param(arg_text: str, ty: str) -> bool:
    return bool(re.search(r"\bmut\b", arg_text)) or bool(re.search(r"\bmut\b", ty))


def all_params_immutable_and_non_pointer(raw_args: str) -> bool:
    args = split_args(raw_args)

    for arg in args:
        ty = parse_arg_type(arg)

        if ty == "":
            return False
        if is_pointer_like_type(ty):
            return False
        if is_mutable_param(arg, ty):
            return False

    return True


def is_testable_return_type(ret: str) -> bool:
    ret = (ret or "").strip()

    if ret in ("", "()"):
        return False

    if is_pointer_like_type(ret):
        return False

    return True


# --------------------------------
# Parse unsafe functions only
# --------------------------------
def parse_functions(path: Path):
    text = path.read_text(errors="ignore")
    funcs = {}

    for name, raw_args, ret in FN_RE.findall(text):
        arg_types = [parse_arg_type(a) for a in split_args(raw_args)]
        ret = normalize_type(ret)

        funcs[name] = {
            "raw_args": raw_args,
            "args": arg_types,
            "ret": ret,
        }

    return funcs


def scan_dir(root: Path):
    funcs = {}

    for f in root.rglob("*.rs"):
        file_key = f.stem
        parsed = parse_functions(f)

        for name, meta in parsed.items():
            funcs[(file_key, name)] = meta

    return funcs


# --------------------------------
# Copy files used by include!
# --------------------------------
def write_generated_files():
    GENERATED_DIR.mkdir(exist_ok=True, parents=True)

    for f in GENERATED_DIR.glob("*.rs"):
        f.unlink()

    files = set()

    for f in ORACLE_ROOT.rglob("*.rs"):
        files.add(f.stem)
        dst = GENERATED_DIR / f"oracle_{f.stem}.rs"
        dst.write_text(f.read_text(errors="ignore"))

    for f in CANDIDATE_ROOT.rglob("*.rs"):
        files.add(f.stem)
        dst = GENERATED_DIR / f"candidate_{f.stem}.rs"
        dst.write_text(f.read_text(errors="ignore"))

    return files


# --------------------------------
# Main
# --------------------------------
def main():
    files = write_generated_files()

    oracle = scan_dir(ORACLE_ROOT)
    candidate = scan_dir(CANDIDATE_ROOT)

    common = sorted(set(oracle) & set(candidate))
    valid = []

    SKIP_FUNCTIONS = {
        "exit", "_exit", "abort",
        "malloc", "calloc", "free",
        "__errno_location", "__ctype_b_loc",
    }

    for key in common:
        file_name, fn_name = key

        if fn_name in SKIP_FUNCTIONS:
            print(f"SKIP {file_name}::{fn_name} -> skip list")
            continue

        o = oracle[key]
        c = candidate[key]

        if o["args"] != c["args"]:
            print(f"SKIP {file_name}::{fn_name} -> arg mismatch {o['args']} vs {c['args']}")
            continue

        if o["ret"] != c["ret"]:
            print(f"SKIP {file_name}::{fn_name} -> ret mismatch {o['ret']} vs {c['ret']}")
            continue

        if not all_params_immutable_and_non_pointer(o["raw_args"]):
            print(f"SKIP {file_name}::{fn_name} -> bad params: {o['raw_args']}")
            continue

        if not is_testable_return_type(o["ret"]):
            print(f"SKIP {file_name}::{fn_name} -> bad return: {o['ret']}")
            continue

        print(f"KEEP {file_name}::{fn_name} -> {o['raw_args']} -> {o['ret']}")
        valid.append((file_name, fn_name, o))

    print(f"Valid functions: {len(valid)}")
    print(f"Files detected: {len(files)}")

    # ---------------------------
    # Write src/lib.rs
    # ---------------------------
    lib_lines = []
    lib_lines.append("#![allow(unexpected_cfgs)]")
    lib_lines.append("")

    lib_lines.append("pub mod oracle {")
    for file in sorted(files):
        lib_lines.append(f"    pub mod {file} {{")
        lib_lines.append(f'        include!("../generated/oracle_{file}.rs");')
        lib_lines.append("    }")
    lib_lines.append("}")
    lib_lines.append("")

    lib_lines.append("pub mod candidate {")
    for file in sorted(files):
        lib_lines.append(f"    pub mod {file} {{")
        lib_lines.append(f'        include!("../generated/candidate_{file}.rs");')
        lib_lines.append("    }")
    lib_lines.append("}")
    lib_lines.append("")

    SRC_DIR.mkdir(exist_ok=True, parents=True)
    (SRC_DIR / "lib.rs").write_text("\n".join(lib_lines))

    # ---------------------------
    # Write tests/auto_equiv.rs
    # ---------------------------
    fuzz_lines = []
    fuzz_lines.append("// AUTO GENERATED")
    fuzz_lines.append("use bolero::check;")
    fuzz_lines.append("use head_equiv::{oracle, candidate};")
    fuzz_lines.append("")

    for file_name, fn_name, f in valid:
        args = f["args"]
        params = ", ".join(f"a{i}" for i in range(len(args)))

        fuzz_lines.append("#[test]")
        fuzz_lines.append(f"fn fuzz_{file_name}_{fn_name}() {{")

        if len(args) == 0:
            fuzz_lines.append("    check!().for_each(|| {")
        elif len(args) == 1:
            fuzz_lines.append(f"    check!().for_each(|a0: {args[0]}| {{")
        else:
            typed_args = ", ".join(f"a{i}: {t}" for i, t in enumerate(args))
            fuzz_lines.append(f"    check!().for_each(|({typed_args})| {{")

        fuzz_lines.append("        unsafe {")
        fuzz_lines.append(
            f"            assert_eq!(oracle::{file_name}::{fn_name}({params}), candidate::{file_name}::{fn_name}({params}));"
        )
        fuzz_lines.append("        }")
        fuzz_lines.append("    });")
        fuzz_lines.append("}")
        fuzz_lines.append("")

    TESTS_DIR.mkdir(exist_ok=True, parents=True)
    (TESTS_DIR / "auto_equiv.rs").write_text("\n".join(fuzz_lines))

    print("Generated:")
    print(" - src/lib.rs")
    print(" - tests/auto_equiv.rs")


if __name__ == "__main__":
    main()