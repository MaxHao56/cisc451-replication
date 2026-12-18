"""Generate Bolero fuzz tests for every supported function of a Rust crate.

For each .rs file under src/, the script parses free-function signatures,
keeps functions whose parameters are all supported, and appends a
`#[cfg(test)]` module with one Bolero test per function to the same file.
Existing generated modules are replaced, so the script is idempotent.

Supported parameters:
  * primitive integers, bool, char, f32, f64
  * libc::c_* scalar types and local `type X = <scalar>;` aliases
  * at most one `*mut T` with T scalar ("mutable-pointer candidate"); the
    test allocates a T, passes its address and records T after the call
Excluded: variadic functions, generics, function pointers, references,
slices, structs, `*const`, and more than one raw pointer.

Each test records, per generated input, the input, the return value and the
pointee after the call, as one JSON line in $FUZZ_LOG. Inputs come from a
fixed seed, so the original and the translated crate see the same inputs.

Usage:
  python -m grader.fuzzgen path/to/crate [--iterations 1000] [--list out.json]
"""
from __future__ import annotations

import argparse
import json
import re
from pathlib import Path

PRIMS = {"i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64",
         "u128", "usize", "bool", "char", "f32", "f64"}
LIBC = {"c_char", "c_schar", "c_uchar", "c_short", "c_ushort", "c_int", "c_uint",
        "c_long", "c_ulong", "c_longlong", "c_ulonglong", "c_float", "c_double",
        "size_t", "ssize_t", "intmax_t", "uintmax_t", "ptrdiff_t", "off_t"}

BEGIN, END = "// >>> fuzzgen begin (generated, do not edit)", "// <<< fuzzgen end"

SIG = re.compile(
    r"^[ \t]*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?(?P<unsafe>unsafe\s+)?"
    r"(?:extern\s+\"C\"\s+)?fn\s+(?P<name>[A-Za-z_]\w*)\s*(?P<gen><[^>]*>)?\s*"
    r"\((?P<args>[^)]*)\)\s*(?:->\s*(?P<ret>[^{;]+?))?\s*(?:where[^{]*)?\{",
    re.MULTILINE | re.DOTALL)
ALIAS = re.compile(r"^\s*pub\s+type\s+(\w+)\s*=\s*([\w:]+)\s*;", re.MULTILINE)


def scalar(t: str, aliases: dict[str, str]) -> bool:
    t = t.strip()
    if not re.fullmatch(r"[A-Za-z_][\w:]*", t):
        return False
    base = t.split("::")[-1]
    if t in PRIMS or (base in LIBC and ("libc::" in t or "::" not in t)):
        return True
    if t in aliases:
        return scalar(aliases[t], aliases)
    return False


def split_args(args: str) -> list[tuple[str, str]] | None:
    out = []
    for part in [p.strip() for p in args.split(",") if p.strip()]:
        if part == "..." or ":" not in part:
            return None
        name, ty = part.split(":", 1)
        name = name.replace("mut ", "").strip()
        out.append((name, " ".join(ty.split())))
    return out


def classify(m: re.Match, aliases: dict[str, str]) -> dict | None:
    if m["gen"]:
        return None
    args = split_args(m["args"])
    if args is None or any(n == "self" or "self" in n for n, _ in args):
        return None
    params, ptr = [], None
    for name, ty in args:
        if scalar(ty, aliases):
            params.append(ty)
        elif ty.startswith("*mut ") and scalar(ty[5:], aliases) and ptr is None:
            ptr = (len(params), ty[5:].strip())
            params.append(ty)
        else:
            return None
    ret = (m["ret"] or "()").strip()
    if ret not in ("()", "!") and not scalar(ret, aliases):
        if ret != "()":
            return None
    if ret == "!":
        return None
    return {"name": m["name"], "params": params, "ptr": ptr, "ret": ret,
            "unsafe": bool(m["unsafe"])}


def render_test(fn: dict, iterations: int) -> str:
    name, params, ptr = fn["name"], fn["params"], fn["ptr"]
    gen_types = [p[5:].strip() if p.startswith("*mut ") else p for p in params]
    tup = "(" + "".join(f"{t}, " for t in gen_types) + ")"
    binds = "(" + "".join(f"a{i}, " for i in range(len(params))) + ")"
    call_args = []
    pre = ""
    for i, p in enumerate(params):
        if ptr and i == ptr[0]:
            pre = f"let mut cell{i}: {ptr[1]} = a{i}; "
            call_args.append(f"&mut cell{i} as *mut {ptr[1]}")
        else:
            call_args.append(f"a{i}")
    after = f"format!(\"{{:?}}\", cell{ptr[0]})" if ptr else "String::new()"
    return f"""
    #[test]
    fn fuzz_{name}() {{
        let log = std::env::var("FUZZ_LOG").ok();
        let mut rng = Lcg(0x5EED_u64 ^ {abs(hash_name(name))}u64);
        for _ in 0..{iterations} {{
            let input: {tup} = Arb::arb(&mut rng);
            let {binds} = input;
            {pre}#[allow(unused_unsafe, clippy::let_unit_value)]
            let ret = unsafe {{ {name}({", ".join(call_args)}) }};
            let after: String = {after};
            if let Some(path) = &log {{
                record(path, "{name}", &format!("{{:?}}", input), &format!("{{:?}}", ret), &after);
            }}
        }}
        // Robustness: Bolero drives additional inputs; panics fail the test.
        bolero::check!().with_type::<{tup}>().with_iterations({iterations}).cloned()
            .for_each(|{binds}| {{
                {pre}#[allow(unused_unsafe, clippy::let_unit_value)]
                let _ = unsafe {{ {name}({", ".join(call_args)}) }};
            }});
    }}"""


def hash_name(s: str) -> int:
    h = 1469598103934665603
    for c in s.encode():
        h = ((h ^ c) * 1099511628211) % (1 << 63)
    return h


SUPPORT = r"""
    #[allow(dead_code)]
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let mut x = self.0;
            x ^= x >> 33;
            x
        }
    }
    trait Arb { fn arb(r: &mut Lcg) -> Self; }
    macro_rules! arb_int { ($($t:ty),*) => { $(impl Arb for $t {
        fn arb(r: &mut Lcg) -> Self {
            // Mix boundary values with random ones.
            match r.next() % 8 { 0 => 0 as $t, 1 => <$t>::MAX, 2 => <$t>::MIN, 3 => 1 as $t,
                                 _ => r.next() as $t }
        } })* } }
    arb_int!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
    impl Arb for bool { fn arb(r: &mut Lcg) -> Self { r.next() & 1 == 1 } }
    impl Arb for char { fn arb(r: &mut Lcg) -> Self { char::from_u32((r.next() % 0x80) as u32).unwrap_or('a') } }
    impl Arb for f32 { fn arb(r: &mut Lcg) -> Self { (r.next() as i32) as f32 / 1024.0 } }
    impl Arb for f64 { fn arb(r: &mut Lcg) -> Self { (r.next() as i64) as f64 / 1024.0 } }
    impl Arb for () { fn arb(_: &mut Lcg) -> Self {} }
    macro_rules! arb_tuple { ($($n:ident),*) => {
        impl<$($n: Arb),*> Arb for ($($n,)*) { fn arb(r: &mut Lcg) -> Self { ($($n::arb(r),)*) } } } }
    arb_tuple!(A); arb_tuple!(A, B); arb_tuple!(A, B, C); arb_tuple!(A, B, C, D);
    arb_tuple!(A, B, C, D, E); arb_tuple!(A, B, C, D, E, F);
    fn record(path: &str, func: &str, input: &str, ret: &str, after: &str) {
        use std::io::Write;
        let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{{\"func\":\"{}\",\"input\":\"{}\",\"ret\":\"{}\",\"after\":\"{}\"}}",
                             esc(func), esc(input), esc(ret), esc(after));
        }
    }
"""


def strip_generated(text: str) -> str:
    return re.sub(re.escape(BEGIN) + r".*?" + re.escape(END) + r"\n?", "", text, flags=re.DOTALL)


def process_file(path: Path, iterations: int) -> list[dict]:
    text = strip_generated(path.read_text(encoding="utf-8"))
    aliases = dict(ALIAS.findall(text))
    # skip test modules and trait/impl blocks: only top-level (column 0) fns
    fns = []
    for m in SIG.finditer(text):
        line_start = text.rfind("\n", 0, m.start()) + 1
        indent = len(text[line_start:]) - len(text[line_start:].lstrip(" \t"))
        if indent:
            continue
        c = classify(m, aliases)
        if c:
            fns.append(c)
    if fns:
        body = "".join(render_test(f, iterations) for f in fns)
        module = (f"{BEGIN}\n#[cfg(test)]\n#[allow(non_snake_case, unused_variables)]\n"
                  f"mod fuzzgen_tests {{\n    use super::*;\n{SUPPORT}{body}\n}}\n{END}\n")
        text = text.rstrip("\n") + "\n\n" + module
    path.write_text(text, encoding="utf-8")
    return [{"file": str(path), **f} for f in fns]


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("crate", type=Path)
    ap.add_argument("--iterations", type=int, default=1000)
    ap.add_argument("--list", type=Path, help="write the list of generated tests here")
    a = ap.parse_args()
    found = []
    for rs in sorted((a.crate / "src").rglob("*.rs")):
        found += process_file(rs, a.iterations)
    for f in found:
        f["file"] = str(Path(f["file"]).relative_to(a.crate))
    if a.list:
        a.list.write_text(json.dumps(found, indent=2))
    print(f"generated {len(found)} fuzz tests")


if __name__ == "__main__":
    main()
