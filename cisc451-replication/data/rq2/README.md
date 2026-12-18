`safety_metrics.csv` holds the five-program safety counts reported in Table 3:
`baseline_c2saferrust` is the C2SaferRust output and `cluster` is our output
for the same program, both measured with the same metric tool.

Unsafe type casts are not included: in the extracted source table the cast
counts were identical to the unsafe-line counts for every program, which
indicates a copy error, so they are excluded until recounted.

To recount from the outputs, run `python -m metrics.count_unsafe <crate>` on
each version (see the top-level README for how this counter relates to the
counts above).
