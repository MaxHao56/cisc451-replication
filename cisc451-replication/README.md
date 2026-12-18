# Replication package: *Do Passing Tests Mean a Safe Translation? Auditing C-to-Rust Evaluation and Applying It to Cluster-Based Refinement*

CISC 451/839 final project, Max Hao, Queen's University.

## What is here

| Path | Content | Report |
|---|---|---|
| `corpus/` | Literature pipeline P1–P4: harvest (DBLP, ACM DL, arXiv), venue normalisation, deduplication, topic screen; every step logs its counts to `logs/` | §3, §4.1 |
| `data/corpus/` | Funnel counts and screening validation counts from the step logs | Table 1, §5 |
| `data/coding/` | Codebook 
| `pipeline/` | Cluster-based refinement: MDG construction, MQ hill climbing, bundling, guided prompt, span-based replacement with rollback, compile-and-repair loop | §4.2 |
| `grader/` | Differential fuzzing grader: Bolero test generation, isolated test runs, before/after comparison | §4.3, §6 |
| `metrics/` | Syntax-level counter for the five safety metrics | §4.3 |
| `data/rq2/` | Per-program safety counts behind Table 3 | Table 3 |
| `analysis/` | Recomputes every number and table in the report (Wilson intervals, pooled and mean reductions, sign test, kappa) | all |
| `tests/` | Corpus unit test and an end-to-end test of the whole RQ2 pipeline on a small crate | n/a |
| `config/` | Venue rules, arXiv categories, pipeline settings | n/a |

## Requirements

* Python 3.10 or newer. Only the standard library is used.
* For RQ2: Rust stable with `cargo` (tests run with rustc 1.97.0), [C2Rust](https://github.com/immunant/c2rust), and the Rust slicer used by C2SaferRust (produces `slices.json`). `cargo-llvm-cov` is optional, for coverage.
* For new LLM runs: an API key in the environment variable named in `config/pipeline.json`. Without a key, set `"provider": "replay"` to replay the archived responses in `runs/archived_llm/`.

## 1. Reproduce the report's numbers (about 5 seconds, no network)

```bash
make tables          # or: python3 -m analysis.rq1 && python3 -m analysis.rq2
```

This writes `results/rq1_numbers.json`, `results/rq2_numbers.json` and the LaTeX tables `results/table1_corpus.tex` and `results/table3_safety.tex`. Once their inputs exist, it also writes `table2_coding.tex` and `table4_equivalence.tex`. Expected key values:

| Number in the report | Value |
|---|---|
| Harvested / unique / included records | 2,118 / 1,534 / 88 |
| Topic matcher precision | 85/88 = 96.6% (90.5–98.8) |
| Topic matcher recall | 85/91 = 93.4% (86.4–96.9) |
| Peer-reviewed studies at a top-tier venue | 27/59 = 45.8% (33.7–58.3) |
| Studies from 2025–2026 | 72/88 = 81.8% (72.5–88.5) |
| Pooled reduction vs C2SaferRust: unsafe lines / unsafe calls / raw-pointer derefs / raw-pointer decls | 28.3% / 17.1% / 9.5% / −0.2% |
| Mean of per-program reductions (same order) | 30.9% / 16.2% / 9.3% / −0.8% |
| Exact two-sided sign test, 5 of 5 programs reduced | p = 0.0625 |

`analysis/rq1.py` also checks that the corpus funnel reconciles (year, venue-type and source counts each sum to 88).

## 2. Check that the code works (about 2 minutes)

```bash
make test
```

`tests/test_corpus.py` runs P1–P4 on small DBLP and ACM fixtures. `tests/test_end_to_end.py` runs the whole RQ2 pipeline on `tests/fixtures/minicrate`, with a scripted stand-in for the LLM, so no key is needed. It checks clustering, the repair loop (the first answer does not compile), span shifting, metric counting, fuzz-test generation and the before/after comparison, including that the grader catches a deliberately wrong translation.

## 3. Rerun the literature pipeline (RQ1)

```bash
# P1 harvest
python3 -m corpus.harvest dblp  --xml dblp.xml.gz      --out data/corpus/p1_dblp.jsonl   # dump + dblp.dtd from https://dblp.org/xml/
python3 -m corpus.harvest acm   --bib acm_export.bib   --out data/corpus/p1_acm.jsonl    # ACM DL export of a title/abstract/keyword search for "Rust", 2019-2026
python3 -m corpus.harvest arxiv                        --out data/corpus/p1_arxiv.jsonl  # arXiv API, ~10 min with the polite 3 s delay
# P2 venue normalisation, P4 deduplication, P3 topic screen
python3 -m corpus.normalise data/corpus/p1_*.jsonl --out data/corpus/p2_normalised.jsonl
python3 -m corpus.dedup  data/corpus/p2_normalised.jsonl --out data/corpus/p4_unique.jsonl
python3 -m corpus.screen data/corpus/p4_unique.jsonl     --out data/corpus/p3_screened.jsonl
```

Counts go to `logs/p*.json`. Same-title records with different publisher DOIs are listed in `logs/p4_manual_review.json`. Database contents change over time, so a new harvest will not match the snapshot in `data/corpus/funnel.json` exactly. The snapshot is the basis of the report.

Full texts of the studies are not redistributed because of publisher licences. The coding sheet identifies each study by DOI or arXiv id.

## 4. Rerun the refinement and grader (RQ2)

**Preparing the inputs.** For each program (`pwd`, `uniq`, `head`, `tail`, `split` from GNU coreutils):

1. Build the C project with `bear` (or `intercept-build`) to get `compile_commands.json`, then run `c2rust transpile --emit-build-files compile_commands.json`. The result is a Cargo crate.
2. Run the slicer on the crate to get `slices.json`. `pipeline/slices.py` documents the accepted formats, including the compact `"location": "src/file.rs:36-42"` form.

**Run.**

```bash
./run_program.sh pwd path/to/pwd-c2rust-crate path/to/pwd/slices.json
```

This clusters the functions (`pipeline/cluster.py`), translates bundle by bundle (`pipeline/translate.py`; raw prompts and responses archived in `runs/pwd/llm/`, one log line per bundle in `runs/pwd/log.jsonl`), counts the safety metrics on both versions, generates and runs the fuzz tests on both versions, and writes `results/equivalence/pwd.json`. After all five programs, `make tables` produces Table 4.

**About the safety counts.** The counts in `data/rq2/safety_metrics.csv` (Table 3) come from the compiler-based metric tool of the C2SaferRust evaluation, applied to the C2SaferRust and cluster outputs. `metrics/count_unsafe.py` is a syntax-level counter that needs no nightly compiler. It applies one consistent rule to both versions of a crate, but its absolute numbers can differ from the compiler-based ones.

## Settings

All settings are in `config/pipeline.json`:

* edge weights for call, shared-global and same-file dependencies
* number of hill-climbing restarts and bundle size (at most 3 functions)
* maximum repair attempts
* LLM provider, model and temperature
* fuzz iterations and per-test timeout

Clustering uses a fixed random seed (`--seed`, default 0).

## Licence

Code: MIT. Data in `data/`: CC BY 4.0.
