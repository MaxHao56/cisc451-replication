import re
import os
from pathlib import Path
from collections import defaultdict

ROOT = Path("/home/jovyan/c2saferrust_referenced_from/coreutils/src")

FUNC_PATTERN = re.compile(
    r"(?:pub\s+)?unsafe\s+(?:extern\s+\"C\"\s+)?fn\s+(\w+)\s*\((.*?)\)\s*(?:->\s*([^ {]+))?",
    re.S
)

def classify_type(t):

    if t is None:
        return "void"

    t = t.strip()

    if "*" in t:
        return "pointer"

    if "c_char" in t or "str" in t:
        return "string"

    if "bool" in t:
        return "bool"

    if "f32" in t or "f64" in t:
        return "float"

    if "i" in t or "u" in t or "c_int" in t:
        return "integer"

    return "other"


def parse_functions(file_path):

    functions = []

    with open(file_path, "r", encoding="utf-8", errors="ignore") as f:
        text = f.read()

    matches = FUNC_PATTERN.findall(text)

    for name, args, ret in matches:

        arg_types = []

        if args.strip():

            parts = args.split(",")

            for p in parts:

                p = p.strip()

                if ":" in p:
                    _, arg_type = p.split(":", 1)
                    arg_types.append(arg_type.strip())

        functions.append({
            "name": name,
            "args": arg_types,
            "return": ret.strip() if ret else None,
            "file": str(file_path)
        })

    return functions


def analyze_io_coverage(functions):

    input_stats = defaultdict(int)

    for f in functions:

        has_pointer = any("*" in arg for arg in f["args"])

        if has_pointer:
            input_stats["pointer_function"] += 1
            continue

        for arg in f["args"]:
            category = classify_type(arg)
            input_stats[category] += 1

    return input_stats


def scan_repo():

    overall_functions = []

    for cmd in sorted(ROOT.iterdir()):

        rust_src = cmd / "rust" / "src"

        if not rust_src.exists():
            continue

        print(f"\n==============================")
        print(f"Folder: {cmd.name}")
        print(f"==============================")

        functions = []

        for root, _, files in os.walk(rust_src):

            for file in files:

                if file.endswith(".rs"):

                    path = Path(root) / file
                    funcs = parse_functions(path)

                    functions.extend(funcs)

        print("Total Functions:", len(functions))

        coverage = analyze_io_coverage(functions)

        print("\nINPUT TYPE COVERAGE:")

        for k, v in sorted(coverage.items()):
            print(f"{k}: {v}")

        overall_functions.extend(functions)

    return overall_functions


if __name__ == "__main__":

    all_funcs = scan_repo()

    print("\n\n===================================")
    print("OVERALL COVERAGE (ALL FOLDERS)")
    print("===================================")

    total_cov = analyze_io_coverage(all_funcs)

    print("Total Functions:", len(all_funcs))

    for k, v in sorted(total_cov.items()):
        print(f"{k}: {v}")