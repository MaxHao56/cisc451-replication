"""Clustering unit: Module Dependency Graph (MDG), MQ hill climbing and
bundling.

MDG edges and default weights (config/pipeline.json):
  call   - a direct call between two functions (strongest signal)
  global - two functions use the same global variable
  file   - two functions live in the same source file (weakest signal)
Functions sharing a global or a file are linked as a sparse chain (in file
order) rather than a complete subgraph, so the graph grows linearly.

MQ follows Bunch's TurboMQ: MQ = sum_i CF_i with
  CF_i = 2*mu_i / (2*mu_i + eps_i)
where mu_i is the weight of edges inside cluster i and eps_i the weight of
edges with exactly one end in cluster i. Higher MQ means clusters that are
dense inside and loosely coupled to each other.

Usage:
  python -m pipeline.cluster slices.json --out bundles.json [--seed 0]
"""
from __future__ import annotations

import argparse
import json
import random
from collections import defaultdict
from itertools import combinations
from pathlib import Path

from pipeline.slices import Func, load

ROOT = Path(__file__).resolve().parents[1]


def load_config() -> dict:
    return json.loads((ROOT / "config" / "pipeline.json").read_text())


# ------------------------------------------------------------------- graph
def build_mdg(funcs: list[Func], weights: dict) -> dict[tuple[str, str], float]:
    """Undirected weighted graph as {(u, v): w} with u < v."""
    ids = {f.fid for f in funcs}
    by_name = {f.name: f.fid for f in funcs}
    w: dict[tuple[str, str], float] = defaultdict(float)

    def add(a: str, b: str, x: float) -> None:
        if a != b:
            w[(a, b) if a < b else (b, a)] += x

    for f in funcs:
        for c in f.callees:
            target = c if c in ids else by_name.get(c)
            if target:
                add(f.fid, target, weights["call"])
    for key, wt in (("globals", weights["global"]), ("file", weights["file"])):
        groups: dict[str, list[Func]] = defaultdict(list)
        for f in funcs:
            for g in (f.globals if key == "globals" else [f.file]):
                groups[g].append(f)
        for members in groups.values():
            members.sort(key=lambda f: (f.file, f.lo_line))
            for a, b in zip(members, members[1:]):
                add(a.fid, b.fid, wt)
    return dict(w)


def mq(assign: dict[str, int], edges: dict[tuple[str, str], float]) -> float:
    mu: dict[int, float] = defaultdict(float)
    eps: dict[int, float] = defaultdict(float)
    for (u, v), x in edges.items():
        cu, cv = assign[u], assign[v]
        if cu == cv:
            mu[cu] += x
        else:
            eps[cu] += x
            eps[cv] += x
    total = 0.0
    for c in set(assign.values()):
        if mu[c] > 0:
            total += 2 * mu[c] / (2 * mu[c] + eps[c])
    return total


def hill_climb(nodes: list[str], edges: dict, restarts: int, rng: random.Random,
               max_passes: int = 50) -> tuple[dict[str, int], float]:
    """First-improvement hill climbing with random restarts."""
    if not nodes:
        return {}, 0.0
    nbrs: dict[str, set[str]] = defaultdict(set)
    for u, v in edges:
        nbrs[u].add(v)
        nbrs[v].add(u)
    best_assign, best_score = {}, -1.0
    k0 = max(1, len(nodes) // 4)
    for _ in range(restarts):
        assign = {n: rng.randrange(k0) for n in nodes}
        score = mq(assign, edges)
        for _ in range(max_passes):
            improved = False
            order = nodes[:]
            rng.shuffle(order)
            for n in order:
                old = assign[n]
                # Candidate moves: neighbours' clusters, plus a fresh cluster.
                cands = {assign[m] for m in nbrs[n]} | {max(assign.values()) + 1}
                cands.discard(old)
                for c in cands:
                    assign[n] = c
                    s = mq(assign, edges)
                    if s > score + 1e-12:
                        score, old, improved = s, c, True
                    else:
                        assign[n] = old
                assign[n] = old
            if not improved:
                break
        if score > best_score:
            best_score, best_assign = score, dict(assign)
    # Renumber clusters 0..k-1
    remap = {c: i for i, c in enumerate(sorted(set(best_assign.values())))}
    return {n: remap[c] for n, c in best_assign.items()}, best_score


# ----------------------------------------------------------------- bundles
def make_bundles(members: list[str], edges: dict, size: int) -> list[list[str]]:
    """Split one cluster into bundles of at most `size` functions, greedily
    taking the group with the largest total pairwise edge weight first."""
    def wt(a: str, b: str) -> float:
        return edges.get((a, b) if a < b else (b, a), 0.0)

    left = set(members)
    bundles = []
    while len(left) > size:
        pool = sorted(left)
        # Restrict the search to strongly connected candidates to stay cheap.
        best, best_w = None, -1.0
        for combo in combinations(pool, size) if len(pool) <= 40 else _seeded(pool, edges, size):
            s = sum(wt(a, b) for a, b in combinations(combo, 2))
            if s > best_w:
                best, best_w = combo, s
        if best_w <= 0:
            break
        bundles.append(sorted(best))
        left -= set(best)
    # Remaining functions: pair up connected ones, otherwise singletons.
    rest = sorted(left)
    while rest:
        a = rest.pop(0)
        partner = max(rest, key=lambda b: wt(a, b), default=None)
        if partner and wt(a, partner) > 0 and size >= 2:
            rest.remove(partner)
            bundles.append([a, partner])
        else:
            bundles.append([a])
    return bundles


def _seeded(pool: list[str], edges: dict, size: int):
    """For large clusters: grow groups from each node along heaviest edges."""
    nbr: dict[str, list[tuple[float, str]]] = defaultdict(list)
    for (u, v), x in edges.items():
        if u in pool and v in pool:
            nbr[u].append((x, v))
            nbr[v].append((x, u))
    for n in pool:
        group = [n]
        while len(group) < size:
            cand = sorted(((x, m) for g in group for x, m in nbr[g] if m not in group), reverse=True)
            if not cand:
                break
            group.append(cand[0][1])
        if len(group) == size:
            yield tuple(sorted(group))


def cluster(funcs: list[Func], cfg: dict, seed: int = 0) -> dict:
    edges = build_mdg(funcs, cfg["edge_weights"])
    rng = random.Random(seed)
    nodes = sorted(f.fid for f in funcs)
    assign, score = hill_climb(nodes, edges, cfg["restarts"], rng)
    clusters: dict[int, list[str]] = defaultdict(list)
    for n, c in assign.items():
        clusters[c].append(n)
    bundles = []
    for c in sorted(clusters):
        for b in make_bundles(sorted(clusters[c]), edges, cfg["bundle_size"]):
            bundles.append({"cluster": c, "functions": b})
    # Translate callees before callers where possible (bundles with fewer
    # outgoing calls to untranslated bundles first).
    return {"mq": score, "n_functions": len(funcs), "n_edges": len(edges),
            "n_clusters": len(clusters), "n_bundles": len(bundles), "bundles": bundles}


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("slices", type=Path)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--seed", type=int, default=0)
    a = ap.parse_args()
    cfg = load_config()
    res = cluster(load(a.slices), cfg, a.seed)
    a.out.write_text(json.dumps(res, indent=2))
    print(f"functions={res['n_functions']} edges={res['n_edges']} clusters={res['n_clusters']} "
          f"bundles={res['n_bundles']} MQ={res['mq']:.3f}")


if __name__ == "__main__":
    main()
