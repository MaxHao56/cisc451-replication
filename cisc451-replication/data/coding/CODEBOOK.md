# Codebook for RQ1 (step P8)

Each repository-level study is coded from its full text. Every label must
cite the quote it rests on (`*_quote` columns); a label without a quote is
not reported. One row per study in `coded_studies.csv`. Boolean fields take
`yes` / `no` / `unclear` (`unclear` counts as `no` in the shares).

| Column | Meaning |
|---|---|
| `study_id` | Corpus identifier (DOI, arXiv id or DBLP key) |
| `repo_level` | `yes` if the study translates at least one multi-file C code base with a build system (P5/P6) |
| `headline_claim` | The study's main claim about its tool, paraphrased |
| `headline_quote` | Verbatim sentence containing the claim and its readiness wording (e.g. "correct", "safe", "migration-ready") |
| `strongest_evidence` | `compiles`, `tests`, `differential` (differential testing or fuzzing against the original), or `formal` |
| `evidence_quote` | Quote showing that evidence |
| `success_unit` | What the success rate counts: `repository`, `module`, `file`, `function`, `test_case` |
| `unsafe_measured` | `yes` if the study measures unsafe code in its output |
| `overclaim` | **H1.** `yes` if the study (a) claims correct or equivalent translation on compile or test evidence alone, (b) claims safety without measuring unsafe code, or (c) claims repository-level results while counting functions or test cases |
| `G2_tests_pass_on_C` | Tests were shown to pass on the original C program |
| `G3_adequacy` | Test adequacy measured (coverage, mutation score) |
| `G4_stability` | Test stability measured (reruns, flakiness) |
| `G5_ffi_protected` | The grader rejects FFI shortcuts into the original C |
| `G6_rust_tests_validated` | If tests were rewritten in Rust, they were validated against the C behaviour (`n/a` otherwise) |
| `grader_quote` | Quote(s) supporting G2-G6 |
| `coder` | `llm`, `human_a`, `human_b` or `adjudicated` |

**Validated grader (H2):** G2 = yes AND G5 = yes AND (G3 = yes OR G4 = yes).

**Agreement.** For the 15 studies recoded blind, put one row per (study,
field) in `agreement.csv` with columns `study_id,field,coder_a,coder_b`.
`analysis/rq1.py` reports Cohen's kappa per field; fields with kappa < 0.6
are recoded by hand.
