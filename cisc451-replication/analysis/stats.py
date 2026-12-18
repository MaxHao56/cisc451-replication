"""Statistics used in the report: Wilson intervals, exact sign test, Cohen's
kappa. Standard library only."""
from __future__ import annotations

from collections import Counter
from math import comb, sqrt

Z95 = 1.959963984540054


def wilson(k: int, n: int, z: float = Z95) -> tuple[float, float, float]:
    """Proportion k/n with its Wilson score interval, all in percent."""
    if n == 0:
        return float("nan"), float("nan"), float("nan")
    p = k / n
    d = 1 + z * z / n
    centre = (p + z * z / (2 * n)) / d
    half = z * sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return 100 * p, 100 * (centre - half), 100 * (centre + half)


def sign_test(positives: int, negatives: int) -> float:
    """Exact two-sided sign test (ties dropped)."""
    n = positives + negatives
    if n == 0:
        return 1.0
    k = min(positives, negatives)
    p = sum(comb(n, i) for i in range(0, k + 1)) / 2 ** n
    return min(1.0, 2 * p)


def cohen_kappa(a: list, b: list) -> float:
    assert len(a) == len(b) and a
    n = len(a)
    po = sum(x == y for x, y in zip(a, b)) / n
    ca, cb = Counter(a), Counter(b)
    pe = sum(ca[k] * cb[k] for k in set(ca) | set(cb)) / (n * n)
    return 1.0 if pe == 1 else (po - pe) / (1 - pe)


def fmt_ci(k: int, n: int) -> str:
    p, lo, hi = wilson(k, n)
    return f"{p:.1f}% (95% CI {lo:.1f}-{hi:.1f})"
