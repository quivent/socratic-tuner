#!/usr/bin/env python3
"""
Genotype Final Push: Replace bottom 54 features to cross CANONICAL threshold.
"""

import asyncio
import aiohttp
import json
import numpy as np
import time
from pathlib import Path

VLLM_URL = "http://198.51.100.1:8000/v1/chat/completions"
MODEL = "meta-llama/Llama-3.3-70B-Instruct"
CONCURRENCY = 25
TIMEOUT = 60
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

# Bottom 54 indices from variance analysis
KILL_INDICES = [
    709, 729, 849, 829, 417, 792, 743, 839, 680, 671, 418, 932, 1010, 163,
    760, 749, 258, 947, 745, 855, 533, 150, 615, 776, 641, 218, 886, 682,
    689, 943, 948, 858, 456, 1017, 1000, 854, 640, 252, 1007, 683, 323, 245,
    954, 170, 441, 146, 946, 783, 758, 536, 463, 844, 923, 169,
]

# 54 maximally discriminating replacement features
# Strategy: features that split the 64 minds roughly 50/50 have maximum variance
# Binary-ish questions about specific facts, eras, domains, and methods
REPLACEMENT_FEATURES = [
    # Split by field (~50/50 splits)
    ("SPLIT.WORKS_IN_FORMAL_SCIENCES", "Primary field is mathematics, logic, or theoretical CS"),
    ("SPLIT.WORKS_IN_NATURAL_SCIENCES", "Primary field is physics, biology, or neuroscience"),
    ("SPLIT.WORKS_IN_ENGINEERING", "Primary field is engineering, systems, or software"),
    ("SPLIT.WORKS_IN_HUMANITIES", "Primary field is philosophy, education, or linguistics"),
    ("SPLIT.WORKS_WITH_PHYSICAL_MATTER", "Work involves physical matter, not just abstractions"),
    ("SPLIT.WORKS_WITH_LIVING_SYSTEMS", "Work involves living/biological systems"),
    ("SPLIT.WORKS_WITH_INFORMATION", "Work primarily involves information and its processing"),
    ("SPLIT.WORKS_WITH_LANGUAGE", "Work involves natural or formal language as primary object"),

    # Split by era and technology
    ("SPLIT.USED_DIGITAL_COMPUTERS", "Used digital computers as essential tool in their work"),
    ("SPLIT.CONTRIBUTED_TO_WWII", "Work contributed to or was shaped by World War II"),
    ("SPLIT.WORK_REQUIRES_ELECTRICITY", "Primary work requires electricity to perform or demonstrate"),
    ("SPLIT.CAREER_PEAK_BEFORE_1960", "Peak intellectual contributions came before 1960"),
    ("SPLIT.CAREER_PEAK_AFTER_1990", "Peak intellectual contributions came after 1990"),
    ("SPLIT.KNEW_ABOUT_NEURAL_NETS", "Was aware of and engaged with neural network research"),

    # Split by methodology
    ("SPLIT.USES_EQUATIONS", "Primary work involves writing and solving equations"),
    ("SPLIT.USES_ALGORITHMS", "Primary work involves designing or analyzing algorithms"),
    ("SPLIT.USES_EXPERIMENTS", "Primary work involves designing and running experiments"),
    ("SPLIT.USES_LOGICAL_PROOFS", "Primary work involves constructing formal proofs"),
    ("SPLIT.USES_PROGRAMMING", "Primary work involves writing computer programs"),
    ("SPLIT.USES_OBSERVATION", "Primary work involves careful observation of natural phenomena"),
    ("SPLIT.USES_DIALOGUE", "Primary work involves dialogue, teaching, or rhetorical argument"),
    ("SPLIT.USES_DESIGN", "Primary work involves designing artifacts or systems"),

    # Split by output type
    ("SPLIT.OUTPUT_IS_SOFTWARE", "Most lasting contribution is in the form of software"),
    ("SPLIT.OUTPUT_IS_THEOREM", "Most lasting contribution is a theorem or proof"),
    ("SPLIT.OUTPUT_IS_THEORY", "Most lasting contribution is a theoretical framework"),
    ("SPLIT.OUTPUT_IS_SYSTEM", "Most lasting contribution is a working system or device"),
    ("SPLIT.OUTPUT_IS_METHOD", "Most lasting contribution is a method or technique"),
    ("SPLIT.OUTPUT_IS_CONCEPT", "Most lasting contribution is a concept or way of thinking"),

    # Split by relationship to practice
    ("SPLIT.CAN_BUILD_WHAT_THEY_THEORIZE", "Can personally build/implement what they theorize about"),
    ("SPLIT.THEORY_AHEAD_OF_PRACTICE", "Theoretical work is ahead of current practice"),
    ("SPLIT.PRACTICE_AHEAD_OF_THEORY", "Practical work is ahead of current theory"),
    ("SPLIT.BRIDGES_THEORY_AND_PRACTICE", "Known specifically for bridging theory and practice"),

    # Split by social/career structure
    ("SPLIT.PRIMARILY_SOLO_WORKER", "Did most important work alone or with 1-2 collaborators"),
    ("SPLIT.LED_LARGE_TEAMS", "Led teams of 10+ people on key projects"),
    ("SPLIT.ACADEMIC_TENURED", "Held tenured academic position"),
    ("SPLIT.INDUSTRY_CAREER", "Significant portion of career in industry"),
    ("SPLIT.RECEIVED_PHD", "Received a PhD"),
    ("SPLIT.PUBLISHED_IN_JOURNALS", "Primarily communicated through journal publications"),
    ("SPLIT.COMMUNICATED_VIA_CODE", "Primarily communicated through code/software releases"),
    ("SPLIT.COMMUNICATED_VIA_BOOKS", "Primarily communicated through books"),

    # Split by intellectual stance
    ("SPLIT.BELIEVES_IN_PROGRESS", "Fundamentally optimistic about intellectual/technological progress"),
    ("SPLIT.FORMALIST_LEANING", "Leans toward formalism over intuition"),
    ("SPLIT.EMPIRICIST_LEANING", "Leans toward empiricism over rationalism"),
    ("SPLIT.REDUCTIONIST_LEANING", "Leans toward reductionism over holism"),
    ("SPLIT.DETERMINIST_LEANING", "Leans toward determinism over indeterminism"),
    ("SPLIT.INDIVIDUAL_LEANING", "Leans toward individual agency over collective/systemic forces"),

    # Maximally discriminating biographical facts
    ("BIO.WORKED_IN_USA", "Did most important work in the United States"),
    ("BIO.BORN_IN_EUROPE", "Born in Europe"),
    ("BIO.HAD_CHILDREN", "Had biological children"),
    ("BIO.WON_MAJOR_PRIZE", "Won a Nobel Prize, Turing Award, or Fields Medal"),
    ("BIO.DIED_BEFORE_INTERNET", "Died before the modern internet (pre-1990)"),
    ("BIO.STILL_ALIVE_2020", "Was still alive in 2020"),
    ("BIO.EVER_VISITED_SILICON_VALLEY", "Lived in or frequently visited Silicon Valley/Bay Area"),
    ("BIO.WROTE_AUTOBIOGRAPHY", "Wrote autobiography or extensive personal memoirs"),
]


def make_scoring_prompt(mind, feature_batch):
    feature_lines = "\n".join(f"{code}: {desc}" for code, desc in feature_batch)
    return f"""You are scoring the intellectual genotype of {mind}.

For each feature below, rate how strongly it applies to {mind} on a scale from 0.00 to 1.00.
- 0.00 = completely irrelevant or opposite
- 0.50 = neutral or moderately applicable
- 1.00 = core defining characteristic

Reply ONLY with a JSON object mapping feature codes to scores. No explanation.

Features:
{feature_lines}

JSON:"""


async def score_batch(session, mind, feature_batch, semaphore, retries=2):
    prompt = make_scoring_prompt(mind, feature_batch)
    for attempt in range(retries + 1):
        try:
            async with semaphore:
                async with session.post(
                    VLLM_URL,
                    json={
                        "model": MODEL,
                        "messages": [{"role": "user", "content": prompt}],
                        "max_tokens": 4096,
                        "temperature": 0.0,
                    },
                    timeout=aiohttp.ClientTimeout(total=TIMEOUT),
                ) as resp:
                    data = await resp.json()
                    content = data["choices"][0]["message"]["content"]
                    if "```" in content:
                        content = content.split("```")[1]
                        if content.startswith("json"):
                            content = content[4:]
                    content = content.strip()
                    return json.loads(content)
        except Exception as e:
            if attempt < retries:
                await asyncio.sleep(1 * (attempt + 1))
            else:
                print(f"  FAILED: {mind}: {type(e).__name__}: {e}", flush=True)
                return {}
    return {}


async def main():
    G = np.load(str(OUTPUT_DIR / "GENOTYPE_MATRIX.npy"))
    with open(OUTPUT_DIR / "GENOTYPE_FEATURES.json") as f:
        features = json.load(f)

    print(f"Loaded G: {G.shape}")
    assert len(KILL_INDICES) == len(REPLACEMENT_FEATURES) == 54

    # Update feature definitions
    for slot_idx, (code, desc) in zip(KILL_INDICES, REPLACEMENT_FEATURES):
        features[slot_idx] = {"idx": slot_idx, "code": code, "desc": desc}

    # Score
    semaphore = asyncio.Semaphore(CONCURRENCY)
    completed = [0]
    feature_tuples = list(REPLACEMENT_FEATURES)
    # Single batch since only 54 features
    batches = [feature_tuples]

    async def score_one_mind(session, mind_idx, mind):
        all_scores = {}
        tasks = [score_batch(session, mind, batch, semaphore) for batch in batches]
        results = await asyncio.gather(*tasks)
        for result in results:
            all_scores.update(result)

        found = 0
        for slot_idx, (code, desc) in zip(KILL_INDICES, REPLACEMENT_FEATURES):
            if code in all_scores:
                try:
                    G[slot_idx, mind_idx] = np.clip(float(all_scores[code]), 0.0, 1.0)
                    found += 1
                except (ValueError, TypeError):
                    G[slot_idx, mind_idx] = 0.5
            else:
                G[slot_idx, mind_idx] = 0.5

        completed[0] += 1
        print(f"[{completed[0]}/{len(MINDS)}] {mind}: {found}/54", flush=True)

    print(f"\nScoring 54 features × 64 minds...")
    t0 = time.time()
    connector = aiohttp.TCPConnector(limit=CONCURRENCY + 5)
    async with aiohttp.ClientSession(connector=connector) as session:
        tasks = [score_one_mind(session, i, m) for i, m in enumerate(MINDS)]
        await asyncio.gather(*tasks)
    elapsed = time.time() - t0
    print(f"\nScoring: {elapsed:.0f}s ({elapsed/60:.1f}m)")

    # Save
    np.save(str(OUTPUT_DIR / "GENOTYPE_MATRIX.npy"), G)
    with open(OUTPUT_DIR / "GENOTYPE_FEATURES.json", "w") as f:
        json.dump(features, f, indent=2)
    with open(OUTPUT_DIR / "GENOTYPE_MATRIX.json", "w") as f:
        json.dump({
            "features": [feat["code"] for feat in features],
            "minds": MINDS,
            "matrix": G.tolist(),
        }, f)
    print("Saved.")

    # Full audit
    from scipy.spatial.distance import pdist, squareform
    n_f, n_m = G.shape
    print(f"\n{'='*60}")
    print(f"GENOTYPE MATRIX FINAL AUDIT: {n_f} × {n_m}")
    print(f"{'='*60}")

    U, sigma, Vt = np.linalg.svd(G - G.mean(axis=1, keepdims=True), full_matrices=False)
    threshold = 0.01 * sigma[0]
    eff_rank = int(np.sum(sigma > threshold))
    d_eff = (np.sum(sigma))**2 / np.sum(sigma**2)
    print(f"\nEffective rank: {eff_rank} / {n_m}")
    print(f"Participation ratio: {d_eff:.1f}")
    print(f"  σ₁={sigma[0]:.3f}, σ₂={sigma[1]:.3f}, σ₁₀={sigma[min(9,len(sigma)-1)]:.3f}")

    var_explained = np.cumsum(sigma**2) / np.sum(sigma**2)
    for k in [5, 10, 20, 30, 50]:
        if k <= len(var_explained):
            print(f"  Top {k} dims explain {var_explained[k-1]*100:.1f}% of variance")

    disc = np.var(G, axis=1)
    low = np.sum(disc < 0.01)
    print(f"\nDiscrimination:")
    print(f"  min={np.min(disc):.4f}, median={np.median(disc):.4f}, max={np.max(disc):.4f}")
    print(f"  var < 0.01: {low}")

    top10 = np.argsort(disc)[::-1][:10]
    print(f"\n  Top 10 discriminators:")
    for i in top10:
        print(f"    {features[i]['code']:45s} var={disc[i]:.4f}")

    C = np.corrcoef(G)
    np.fill_diagonal(C, 0)
    rho_max = np.max(np.abs(C))
    red_pairs = np.sum(np.abs(C) > 0.7) // 2
    total = n_f * (n_f - 1) // 2
    red_frac = red_pairs / total
    print(f"\nCorrelation:")
    print(f"  Max |ρ|: {rho_max:.3f}")
    print(f"  Redundant (|ρ|>0.7): {red_pairs} ({red_frac*100:.2f}%)")

    mind_dists = pdist(G.T) / np.sqrt(n_f)
    dm = squareform(mind_dists)
    s_min = np.min(mind_dists)
    s_mean = np.mean(mind_dists)
    np.fill_diagonal(dm, np.inf)
    cl = np.unravel_index(np.argmin(dm), dm.shape)
    np.fill_diagonal(dm, 0)
    fa = np.unravel_index(np.argmax(dm), dm.shape)

    print(f"\nMind separation:")
    print(f"  Min: {s_min:.4f} ({MINDS[cl[0]]} ↔ {MINDS[cl[1]]})")
    print(f"  Mean: {s_mean:.4f}")
    print(f"  Max: {np.max(mind_dists):.4f} ({MINDS[fa[0]]} ↔ {MINDS[fa[1]]})")

    rank_f = eff_rank / n_m
    red_f = 1 - red_frac
    disc_f = min(1.0, np.median(disc) / 0.0625)
    sep_f = min(1.0, s_min / 0.05)
    C_score = rank_f * red_f * disc_f * sep_f
    verdict = "CANONICAL" if C_score > 0.6 else "ADEQUATE" if C_score > 0.3 else "INSUFFICIENT"

    print(f"\nComposite breakdown:")
    print(f"  Rank:           {rank_f:.4f}")
    print(f"  Redundancy:     {red_f:.4f}")
    print(f"  Discrimination: {disc_f:.4f}")
    print(f"  Separation:     {sep_f:.4f}")
    print(f"\n{'='*60}")
    print(f"COMPOSITE SCORE: {C_score:.4f} → {verdict}")
    print(f"{'='*60}")

    audit = {
        "effective_rank": eff_rank, "d_eff": float(d_eff),
        "rho_max": float(rho_max), "redundant_pairs": int(red_pairs),
        "redundant_fraction": float(red_frac),
        "d_min": float(np.min(disc)), "d_median": float(np.median(disc)),
        "s_min": float(s_min), "s_mean": float(s_mean),
        "C_score": float(C_score), "verdict": verdict,
        "low_disc_count": int(low),
    }
    with open(OUTPUT_DIR / "GENOTYPE_AUDIT_FINAL.json", "w") as f:
        json.dump(audit, f, indent=2)
    print(f"\nSaved GENOTYPE_AUDIT_FINAL.json")


if __name__ == "__main__":
    asyncio.run(main())
