#!/usr/bin/env bash
# Run the full RQ2 pipeline for one program.
#
#   ./run_program.sh <name> <c2rust-crate-dir> <slices.json>
#
# <c2rust-crate-dir>  Cargo crate produced by C2Rust for the program
#                     (see README, "Preparing the inputs")
# <slices.json>       slicer output for that crate
#
# Results go to work/<name>/ and results/; the input directory is not modified.
set -euo pipefail
name="$1"; src="$2"; slices="$3"
here="$(cd "$(dirname "$0")" && pwd)"
cd "$here"
w="work/$name"
rm -rf "$w"; mkdir -p "$w" results/equivalence results/metrics

cp -r "$src" "$w/before"; cp -r "$src" "$w/after"
rm -rf "$w/before/target" "$w/after/target"
cp "$slices" "$w/slices.json"

echo "== clustering"
python3 -m pipeline.cluster "$w/slices.json" --out "$w/bundles.json"

echo "== translation (LLM, compile, test, repair, rollback)"
python3 -m pipeline.translate --repo "$w/after" --slices "$w/slices.json" \
        --bundles "$w/bundles.json" --run "runs/$name"

echo "== safety metrics (syntax-level counter)"
python3 -m metrics.count_unsafe "$w/before" --json "results/metrics/${name}_before.json"
python3 -m metrics.count_unsafe "$w/after"  --json "results/metrics/${name}_after.json"

echo "== differential fuzzing"
iters=$(python3 -c "import json;print(json.load(open('config/pipeline.json'))['fuzz']['iterations'])")
tmo=$(python3 -c "import json;print(json.load(open('config/pipeline.json'))['fuzz']['per_test_timeout_s'])")
for v in before after; do
  python3 -m grader.fuzzgen "$w/$v" --iterations "$iters" --list "$w/${v}_tests.json"
  python3 -m grader.runfuzz "$w/$v" --tests "$w/${v}_tests.json" --out "$w/${v}_fuzz.json" --timeout "$tmo"
done
python3 -m grader.compare "$w/before_fuzz.json" "$w/after_fuzz.json" --out "results/equivalence/$name.json"

echo "== coverage (optional; needs cargo-llvm-cov)"
if command -v cargo-llvm-cov >/dev/null 2>&1; then
  (cd "$w/after" && cargo llvm-cov --summary-only --json --output-path "../coverage.json" -- fuzzgen_tests) || true
fi
echo "done: results/equivalence/$name.json"
