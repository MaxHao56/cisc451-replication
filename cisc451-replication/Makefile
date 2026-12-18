PY ?= python3

.PHONY: tables test test-corpus test-e2e clean

## Reproduce every number and table in the report from data/ (seconds, no network)
tables:
	$(PY) -m analysis.rq1
	$(PY) -m analysis.rq2

## Run all tests (the end-to-end test needs cargo and downloads crates once)
test: test-corpus test-e2e

test-corpus:
	$(PY) -m tests.test_corpus

test-e2e:
	$(PY) -m tests.test_end_to_end

clean:
	rm -rf results work runs logs/*.json tests/fixtures/minicrate/target tests/fixtures/minicrate/Cargo.lock
	find . -name __pycache__ -prune -exec rm -rf {} +
