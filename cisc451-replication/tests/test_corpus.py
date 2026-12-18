"""Unit test for the corpus pipeline on small fixtures (no network).

Run:  python -m tests.test_corpus
"""
from pathlib import Path

from corpus import dedup, harvest, normalise, screen

FX = Path(__file__).parent / "fixtures"


def main() -> None:
    d = harvest.harvest_dblp(FX / "dblp_sample.xml")
    a = harvest.harvest_acm(FX / "acm_sample.bib")
    # whole-word match: "Trust and robust systems" and the 2018 record are dropped
    assert [r["title"] for r in d] == ["Translating C to Safe Rust with LLMs.",
                                      "Ownership Inference for Rust.",
                                      "C2Rust Considered Harmful."]
    assert d[1]["authors"] == ["C. M\u00f6ller"]  # DTD entity resolved
    assert len(a) == 2
    rules, _ = normalise.load_rules()
    for r in d + a:
        r["venue"], r["venue_type"] = normalise.normalise_venue(r["venue_raw"], r["source"], rules)
    assert [r["venue"] for r in d + a] == ["ICSE", "FSE", "arXiv", "ICSE", "TOSEM"]
    unique, merged, _ = dedup.dedup(d + a)
    assert len(unique) == 4 and merged["doi"] == 1  # DBLP and ACM copies merged by DOI
    decisions = {r["title"]: screen.screen(r)[0] for r in unique}
    assert decisions["C2Rust Considered Harmful."] == "include"
    assert decisions["Ownership Inference for Rust."] == "exclude"
    print("CORPUS TESTS PASSED")


if __name__ == "__main__":
    main()
