#!/usr/bin/env python3
"""
Incremental Genotype Audit — standalone tool for monitoring G matrix health.

Usage:
  python scripts/genotype_audit.py                     # Full audit
  python scripts/genotype_audit.py --quick             # Quick summary (no pairwise)
  python scripts/genotype_audit.py --diff V3           # Compare current vs V3 baseline
  python scripts/genotype_audit.py --feature IDX       # Audit single feature by index
  python scripts/genotype_audit.py --mind NAME         # Audit single mind by name
  python scripts/genotype_audit.py --worst N           # Show N worst features
  python scripts/genotype_audit.py --pairs             # Show top redundant pairs
  python scripts/genotype_audit.py --watch             # Re-audit every time .npy changes
"""

import argparse
import json
import sys
import time
import os
import numpy as np
from pathlib import Path

OUTPUT_DIR = Path(__file__).parent.parent / "docs" / "65th-mind"

MINDS = [
    "Claude Shannon", "Richard Feynman", "Alan Turing", "Linus Torvalds",
    "Kurt Godel", "Marie Curie", "Marvin Minsky", "Douglas Hofstadter",
    "John von Neumann", "John Carmack", "Edsger Dijkstra", "Donald Knuth",
    "Ken Thompson", "Grace Hopper", "Alan Kay", "George Hotz",
    "Santiago Ramon y Cajal", "Paul Dirac", "Socrates", "Fabrice Bellard",
    "Albert Einstein", "Chris Lattner", "J. Robert Oppenheimer", "Andrej Karpathy",
    "Paul Erdos", "Norbert Wiener", "John Nash", "Daniel Dennett",
    "Thomas Kuhn", "Paulo Freire", "Karl Friston", "Ivan Pavlov",
    "Buckminster Fuller", "Roger Penrose", "Yann LeCun", "Richard Hamming",
    "Eric Kandel", "Donald Hebb", "Christopher Alexander", "Stephen Wolfram",
    "B.F. Skinner", "David Marr", "Jeff Dean", "Seymour Cray",
    "Warren McCulloch", "Barbara Liskov", "Mikhail Bakhtin", "Terrence Sejnowski",
    "Yoshua Bengio", "Ilya Sutskever", "Geoffrey Hinton", "Leonardo da Vinci",
    "Nikola Tesla", "Herbert Simon", "Niels Bohr", "Noam Chomsky",
    "Rob Pike", "Walter Pitts", "Michael Hasselmo", "Stanislas Dehaene",
    "Ada Lovelace", "Casey Muratori", "Gordon Moore", "James Gosling",
]


def load_matrix():
    G = np.load(str(OUTPUT_DIR / "GENOTYPE_MATRIX.npy"))
    with open(OUTPUT_DIR / "GENOTYPE_FEATURES.json") as f:
        features = json.load(f)
    return G, features


def compute_metrics(G):
    """Compute all audit metrics from G matrix. Returns dict."""
    n_f, n_m = G.shape

    # SVD
    U, sigma, Vt = np.linalg.svd(G - G.mean(axis=1, keepdims=True), full_matrices=False)
    threshold = 0.01 * sigma[0]
    eff_rank = int(np.sum(sigma > threshold))
    d_eff = (np.sum(sigma))**2 / np.sum(sigma**2)

    # Variance explained
    var_explained = np.cumsum(sigma**2) / np.sum(sigma**2)

    # Discrimination
    disc = np.var(G, axis=1)
    low_disc = int(np.sum(disc < 0.01))

    # Correlation
    C = np.corrcoef(G)
    np.fill_diagonal(C, 0)
    rho_max = float(np.max(np.abs(C)))
    red_pairs = int(np.sum(np.abs(C) > 0.7) // 2)
    total_pairs = n_f * (n_f - 1) // 2
    red_frac = red_pairs / total_pairs

    # Mind separation
    from scipy.spatial.distance import pdist, squareform
    mind_dists = pdist(G.T) / np.sqrt(n_f)
    dm = squareform(mind_dists)
    np.fill_diagonal(dm, np.inf)
    closest = np.unravel_index(np.argmin(dm), dm.shape)
    np.fill_diagonal(dm, 0)
    farthest = np.unravel_index(np.argmax(dm), dm.shape)

    # Composite
    rank_f = eff_rank / n_m
    red_f = 1 - red_frac
    disc_f = min(1.0, float(np.median(disc)) / 0.0625)
    sep_f = min(1.0, float(np.min(mind_dists)) / 0.05)
    C_score = rank_f * red_f * disc_f * sep_f
    verdict = "CANONICAL" if C_score > 0.6 else "ADEQUATE" if C_score > 0.3 else "INSUFFICIENT"

    return {
        "n_features": n_f,
        "n_minds": n_m,
        "effective_rank": eff_rank,
        "d_eff": float(d_eff),
        "sigma": sigma,
        "var_explained": var_explained,
        "disc": disc,
        "low_disc_count": low_disc,
        "d_min": float(np.min(disc)),
        "d_median": float(np.median(disc)),
        "d_max": float(np.max(disc)),
        "corr_matrix": C,
        "rho_max": rho_max,
        "redundant_pairs": red_pairs,
        "redundant_fraction": red_frac,
        "mind_dists": mind_dists,
        "s_min": float(np.min(mind_dists)),
        "s_mean": float(np.mean(mind_dists)),
        "s_max": float(np.max(mind_dists)),
        "closest_pair": closest,
        "farthest_pair": farthest,
        "rank_factor": rank_f,
        "redundancy_factor": red_f,
        "discrimination_factor": disc_f,
        "separation_factor": sep_f,
        "C_score": C_score,
        "verdict": verdict,
    }


def print_full_audit(m):
    print(f"\n{'='*60}")
    print(f"GENOTYPE MATRIX AUDIT: {m['n_features']} × {m['n_minds']}")
    print(f"{'='*60}")

    print(f"\nEffective rank: {m['effective_rank']} / {m['n_minds']}")
    print(f"Participation ratio: {m['d_eff']:.1f}")
    s = m["sigma"]
    print(f"  σ₁={s[0]:.3f}, σ₂={s[1]:.3f}, σ₁₀={s[min(9,len(s)-1)]:.3f}")

    ve = m["var_explained"]
    for k in [5, 10, 20, 30, 50]:
        if k <= len(ve):
            print(f"  Top {k} dims explain {ve[k-1]*100:.1f}% of variance")

    print(f"\nDiscrimination:")
    print(f"  min={m['d_min']:.4f}, median={m['d_median']:.4f}, max={m['d_max']:.4f}")
    print(f"  var < 0.01: {m['low_disc_count']}")

    print(f"\nCorrelation:")
    print(f"  Max |ρ|: {m['rho_max']:.3f}")
    print(f"  Redundant (|ρ|>0.7): {m['redundant_pairs']} ({m['redundant_fraction']*100:.2f}%)")

    cl = m["closest_pair"]
    fa = m["farthest_pair"]
    print(f"\nMind separation:")
    print(f"  Min: {m['s_min']:.4f} ({MINDS[cl[0]]} ↔ {MINDS[cl[1]]})")
    print(f"  Mean: {m['s_mean']:.4f}")
    print(f"  Max: {m['s_max']:.4f} ({MINDS[fa[0]]} ↔ {MINDS[fa[1]]})")

    print(f"\nComposite breakdown:")
    print(f"  Rank:           {m['rank_factor']:.4f}")
    print(f"  Redundancy:     {m['redundancy_factor']:.4f}")
    print(f"  Discrimination: {m['discrimination_factor']:.4f}")
    print(f"  Separation:     {m['separation_factor']:.4f}")
    print(f"\n{'='*60}")
    print(f"COMPOSITE SCORE: {m['C_score']:.4f} → {m['verdict']}")
    print(f"{'='*60}")


def print_quick(m):
    print(f"G: {m['n_features']}×{m['n_minds']}  "
          f"rank={m['effective_rank']}  "
          f"low_disc={m['low_disc_count']}  "
          f"red={m['redundant_pairs']}({m['redundant_fraction']*100:.2f}%)  "
          f"sep_min={m['s_min']:.4f}  "
          f"C={m['C_score']:.4f} {m['verdict']}")


def print_diff(m, baseline_name):
    """Compare current metrics against a saved baseline."""
    baseline_map = {
        "V1": "GENOTYPE_AUDIT.json",
        "V2": "GENOTYPE_AUDIT_V2.json",
        "V3": "GENOTYPE_AUDIT_V3.json",
        "FINAL": "GENOTYPE_AUDIT_FINAL.json",
    }
    fname = baseline_map.get(baseline_name.upper())
    if not fname:
        print(f"Unknown baseline: {baseline_name}. Options: {list(baseline_map.keys())}")
        return

    path = OUTPUT_DIR / fname
    if not path.exists():
        print(f"Baseline not found: {path}")
        return

    with open(path) as f:
        base = json.load(f)

    def delta(key, current, fmt=".4f"):
        old = base.get(key, 0)
        diff = current - old
        arrow = "↑" if diff > 0 else "↓" if diff < 0 else "="
        return f"{current:{fmt}} ({arrow}{abs(diff):{fmt}} vs {baseline_name})"

    print(f"\n{'='*60}")
    print(f"DIFF vs {baseline_name}")
    print(f"{'='*60}")
    print(f"  C_score:      {delta('C_score', m['C_score'])}")
    print(f"  Verdict:      {m['verdict']} (was {base.get('verdict', '?')})")
    print(f"  Low disc:     {delta('low_disc_count', m['low_disc_count'], 'd')}")
    print(f"  Red pairs:    {delta('redundant_pairs', m['redundant_pairs'], 'd')}")
    print(f"  d_median:     {delta('d_median', m['d_median'])}")
    print(f"  s_min:        {delta('s_min', m['s_min'])}")
    print(f"  eff_rank:     {delta('effective_rank', m['effective_rank'], 'd')}")


def print_feature(m, features, idx):
    """Deep audit of a single feature."""
    idx = int(idx)
    G, _ = load_matrix()
    feat = features[idx]
    row = G[idx, :]
    disc = m["disc"]
    C_abs = np.abs(m["corr_matrix"])

    print(f"\nFeature #{idx}: {feat['code']}")
    print(f"  Description: {feat.get('desc', 'N/A')}")
    print(f"  Variance: {disc[idx]:.6f} (rank {np.sum(disc < disc[idx]) + 1}/{len(disc)})")
    print(f"  Range: [{row.min():.3f}, {row.max():.3f}]")
    print(f"  Mean: {row.mean():.3f}, Std: {row.std():.4f}")

    # Top correlates
    corrs = C_abs[idx, :]
    top_corr_idx = np.argsort(corrs)[::-1][:5]
    print(f"\n  Top 5 correlates:")
    for ci in top_corr_idx:
        if corrs[ci] > 0:
            print(f"    {features[ci]['code']:45s} |ρ|={corrs[ci]:.4f}")

    # Mind scores
    sorted_minds = np.argsort(row)
    print(f"\n  Lowest 5 minds:")
    for mi in sorted_minds[:5]:
        print(f"    {MINDS[mi]:30s} = {row[mi]:.3f}")
    print(f"  Highest 5 minds:")
    for mi in sorted_minds[-5:][::-1]:
        print(f"    {MINDS[mi]:30s} = {row[mi]:.3f}")


def print_mind(m, features, name):
    """Deep audit of a single mind."""
    G, _ = load_matrix()
    # Find mind index
    matches = [i for i, mn in enumerate(MINDS) if name.lower() in mn.lower()]
    if not matches:
        print(f"No mind matching '{name}'. Available: {', '.join(MINDS)}")
        return
    mi = matches[0]
    col = G[:, mi]

    print(f"\nMind: {MINDS[mi]} (index {mi})")
    print(f"  Mean score: {col.mean():.3f}")
    print(f"  Std: {col.std():.4f}")

    # Nearest neighbors
    from scipy.spatial.distance import pdist, squareform
    dists = squareform(pdist(G.T) / np.sqrt(G.shape[0]))
    dists[mi, mi] = np.inf
    nearest = np.argsort(dists[mi, :])[:5]
    dists[mi, mi] = 0
    farthest = np.argsort(dists[mi, :])[::-1][:5]

    print(f"\n  5 nearest neighbors:")
    for ni in nearest:
        print(f"    {MINDS[ni]:30s} d={dists[mi, ni]:.4f}")
    print(f"  5 farthest:")
    for fi in farthest:
        print(f"    {MINDS[fi]:30s} d={dists[mi, fi]:.4f}")

    # Most distinctive features (highest and lowest)
    mean_per_feature = G.mean(axis=1)
    deviation = col - mean_per_feature
    top_high = np.argsort(deviation)[::-1][:10]
    top_low = np.argsort(deviation)[:10]

    print(f"\n  Most distinctive HIGH features:")
    for fi in top_high:
        print(f"    {features[fi]['code']:45s} = {col[fi]:.3f} (avg {mean_per_feature[fi]:.3f}, Δ={deviation[fi]:+.3f})")
    print(f"  Most distinctive LOW features:")
    for fi in top_low:
        print(f"    {features[fi]['code']:45s} = {col[fi]:.3f} (avg {mean_per_feature[fi]:.3f}, Δ={deviation[fi]:+.3f})")


def print_worst(m, features, n):
    """Show N worst features by discrimination."""
    disc = m["disc"]
    worst = np.argsort(disc)[:n]
    print(f"\n{n} worst features by discrimination:")
    for i, fi in enumerate(worst):
        print(f"  {i+1:3d}. [{fi:4d}] {features[fi]['code']:45s} var={disc[fi]:.6f}")


def print_pairs(m, features, n=20):
    """Show top redundant feature pairs."""
    C = m["corr_matrix"]
    n_f = C.shape[0]
    pairs = []
    for i in range(n_f):
        for j in range(i+1, n_f):
            if abs(C[i, j]) > 0.7:
                pairs.append((abs(C[i, j]), i, j))
    pairs.sort(reverse=True)

    print(f"\nTop {min(n, len(pairs))} redundant pairs (|ρ|>0.7, total={len(pairs)}):")
    for rho, i, j in pairs[:n]:
        print(f"  |ρ|={rho:.4f}  {features[i]['code']:40s} ↔ {features[j]['code']}")


def watch_mode(args):
    """Re-audit whenever the .npy file changes."""
    npy_path = OUTPUT_DIR / "GENOTYPE_MATRIX.npy"
    last_mtime = 0
    print(f"Watching {npy_path} for changes... (Ctrl+C to stop)")
    while True:
        try:
            mtime = os.path.getmtime(npy_path)
            if mtime != last_mtime:
                last_mtime = mtime
                G, features = load_matrix()
                m = compute_metrics(G)
                ts = time.strftime("%H:%M:%S")
                print(f"\n[{ts}] ", end="")
                print_quick(m)
            time.sleep(2)
        except KeyboardInterrupt:
            print("\nStopped.")
            break


def main():
    parser = argparse.ArgumentParser(description="Incremental Genotype Matrix Audit")
    parser.add_argument("--quick", action="store_true", help="Quick one-line summary")
    parser.add_argument("--diff", metavar="VER", help="Compare vs baseline (V1/V2/V3/FINAL)")
    parser.add_argument("--feature", metavar="IDX", help="Deep audit of feature by index")
    parser.add_argument("--mind", metavar="NAME", help="Deep audit of mind by name (partial match)")
    parser.add_argument("--worst", metavar="N", type=int, help="Show N worst features")
    parser.add_argument("--pairs", action="store_true", help="Show top redundant pairs")
    parser.add_argument("--watch", action="store_true", help="Re-audit on file change")
    parser.add_argument("--save", metavar="NAME", help="Save audit as GENOTYPE_AUDIT_<NAME>.json")
    args = parser.parse_args()

    if args.watch:
        watch_mode(args)
        return

    G, features = load_matrix()
    m = compute_metrics(G)

    if args.quick:
        print_quick(m)
    elif args.diff:
        print_quick(m)
        print_diff(m, args.diff)
    elif args.feature is not None:
        print_feature(m, features, args.feature)
    elif args.mind:
        print_mind(m, features, args.mind)
    elif args.worst:
        print_worst(m, features, args.worst)
    elif args.pairs:
        print_pairs(m, features)
    else:
        print_full_audit(m)

    if args.save:
        audit = {
            "effective_rank": m["effective_rank"],
            "d_eff": m["d_eff"],
            "rho_max": m["rho_max"],
            "redundant_pairs": m["redundant_pairs"],
            "redundant_fraction": m["redundant_fraction"],
            "d_min": m["d_min"],
            "d_median": m["d_median"],
            "s_min": m["s_min"],
            "s_mean": m["s_mean"],
            "C_score": m["C_score"],
            "verdict": m["verdict"],
            "low_disc_count": m["low_disc_count"],
        }
        path = OUTPUT_DIR / f"GENOTYPE_AUDIT_{args.save.upper()}.json"
        with open(path, "w") as f:
            json.dump(audit, f, indent=2)
        print(f"\nSaved → {path}")


if __name__ == "__main__":
    main()
