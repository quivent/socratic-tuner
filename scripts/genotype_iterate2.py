#!/usr/bin/env python3
"""
Genotype Iterator V2: Replace remaining 92 low-discrimination features.
"""

import asyncio
import aiohttp
import json
import numpy as np
import time
import sys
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

# The 92 features to replace (indices from audit)
KILL_INDICES = [
    730, 938, 832, 725, 847, 744, 726, 752, 727, 756, 704, 733, 846, 721, 751,
    732, 670, 877, 722, 753, 739, 1001, 706, 765, 936, 1020, 724, 1022, 955,
    742, 728, 999, 828, 1018, 719, 927, 944, 878, 956, 815, 1019, 1006, 766,
    734, 794, 845, 803, 1005, 705, 849, 717, 731, 708, 935, 793, 785, 885,
    574, 623, 998, 790, 762, 777, 881, 933, 754, 960, 690, 824, 709, 729,
    839, 848, 949, 882, 795, 740, 1016, 950, 748, 952, 1021, 633, 796, 1007,
    818, 772, 1023, 746, 750, 720, 760,
]

# 92 highly targeted replacement features
REPLACEMENT_FEATURES = [
    # Specific intellectual contributions (binary-ish, high discrimination)
    ("SPEC.INVENTED_INFORMATION_THEORY", "Invented or directly founded information theory"),
    ("SPEC.INVENTED_PATH_INTEGRALS", "Invented or directly contributed to path integral formulation"),
    ("SPEC.PROVED_UNDECIDABILITY", "Proved undecidability or incompleteness results"),
    ("SPEC.DESIGNED_LINUX_KERNEL", "Designed or directly maintained the Linux kernel"),
    ("SPEC.PIONEERED_NEURAL_NETS", "Pioneered neural network architectures or training methods"),
    ("SPEC.DISCOVERED_NEURON_STRUCTURE", "Discovered or characterized neuron structure"),
    ("SPEC.DEVELOPED_GAME_THEORY", "Developed core game theory concepts"),
    ("SPEC.CREATED_PROGRAMMING_LANG", "Created a programming language used by >10000 people"),
    ("SPEC.PROPOSED_CONSCIOUSNESS_THEORY", "Proposed a formal theory of consciousness"),
    ("SPEC.BUILT_REAL_TIME_ENGINE", "Built a real-time graphics or physics engine"),
    ("SPEC.UNIFIED_PHYSICS_FIELDS", "Attempted or achieved unification of physical theories"),
    ("SPEC.AUTOMATED_REASONING", "Contributed to automated reasoning or theorem proving"),

    # Work medium / primary artifact
    ("MEDIUM.WRITES_C_CPP", "Primary programming medium is C or C++"),
    ("MEDIUM.WRITES_PYTHON", "Primary programming medium is Python"),
    ("MEDIUM.WRITES_MATH_PROOFS", "Primary work medium is mathematical proofs"),
    ("MEDIUM.WRITES_PHILOSOPHY", "Primary work medium is philosophical arguments"),
    ("MEDIUM.WRITES_CODE_SYSTEMS", "Primary work medium is software systems"),
    ("MEDIUM.BUILDS_HARDWARE", "Primary work medium is hardware design"),
    ("MEDIUM.RUNS_EXPERIMENTS", "Primary work medium is laboratory experiments"),
    ("MEDIUM.DRAWS_DIAGRAMS", "Primary work medium is visual diagrams or drawings"),

    # Specific stance on key debates (high variance expected)
    ("STANCE.TURING_TEST_VALID", "Believes the Turing test is a valid test of intelligence"),
    ("STANCE.CONSCIOUSNESS_COMPUTABLE", "Believes consciousness is computable"),
    ("STANCE.MATH_IS_DISCOVERED", "Believes mathematics is discovered, not invented"),
    ("STANCE.FREE_WILL_EXISTS", "Believes in some form of free will"),
    ("STANCE.AI_EXISTENTIAL_RISK", "Believes AI poses existential risk to humanity"),
    ("STANCE.BEAUTY_GUIDES_TRUTH", "Believes aesthetic beauty reliably guides toward truth"),
    ("STANCE.EVOLUTION_EXPLAINS_MIND", "Believes evolution is sufficient to explain mind"),
    ("STANCE.QUANTUM_RELEVANT_TO_MIND", "Believes quantum effects are relevant to consciousness/mind"),
    ("STANCE.SIMPLICITY_IS_TRUTH", "Believes the simplest explanation is usually correct"),
    ("STANCE.PROGRESS_IS_CUMULATIVE", "Believes scientific progress is cumulative, not revolutionary"),
    ("STANCE.EDUCATION_IS_POLITICAL", "Believes education is inherently a political act"),
    ("STANCE.COMPUTATION_IS_PHYSICS", "Believes computation is fundamentally a physical process"),

    # Relationship to specific technologies/eras
    ("ERA.WORKED_WITH_VACUUM_TUBES", "Worked with vacuum tube computers"),
    ("ERA.WORKED_WITH_TRANSISTORS", "Worked with early transistor systems"),
    ("ERA.WORKED_WITH_GPUS", "Worked with GPU computing"),
    ("ERA.WORKED_WITH_INTERNET", "Significant work involved the internet"),
    ("ERA.WORKS_WITH_LLMS", "Significant work involves large language models"),
    ("ERA.PRE_ELECTRICITY", "Did primary work before widespread electricity"),

    # Institutional affiliations (discriminating)
    ("INST.BELL_LABS", "Worked at or closely affiliated with Bell Labs"),
    ("INST.MIT_AFFILIATED", "Closely affiliated with MIT"),
    ("INST.BERKELEY_STANFORD", "Closely affiliated with UC Berkeley or Stanford"),
    ("INST.CAMBRIDGE_OXFORD", "Closely affiliated with Cambridge or Oxford"),
    ("INST.GOOGLE_DEEPMIND", "Closely affiliated with Google or DeepMind"),
    ("INST.MILITARY_PROJECT", "Directly participated in military/defense research"),

    # Specific cognitive signatures
    ("COG.ESTIMATES_BEFORE_COMPUTING", "Estimates answer before computing precisely"),
    ("COG.INVERTS_PROBLEMS", "Routinely inverts problems (prove impossibility first)"),
    ("COG.SEEKS_ISOMORPHISMS", "Looks for isomorphisms between different domains"),
    ("COG.COUNTS_AND_ENUMERATES", "Approaches problems by counting or enumerating"),
    ("COG.REDUCES_TO_KNOWN", "Reduces new problems to known solved ones"),
    ("COG.SEEKS_COUNTEREXAMPLES", "Tests conjectures by seeking counterexamples"),
    ("COG.BUILDS_MODELS_FIRST", "Builds a model before theorizing"),
    ("COG.DERIVES_BOUNDS_FIRST", "Derives bounds/limits before optimizing"),

    # Legacy and influence patterns
    ("LEGACY.IDEAS_IN_TEXTBOOKS", "Ideas are standard textbook material"),
    ("LEGACY.IDEAS_IN_SOFTWARE", "Ideas are embodied in widely-used software"),
    ("LEGACY.IDEAS_IN_HARDWARE", "Ideas are embodied in hardware designs"),
    ("LEGACY.IDEAS_IN_CULTURE", "Ideas have permeated popular culture"),
    ("LEGACY.STUDENTS_BECAME_FAMOUS", "Multiple students became famous researchers"),
    ("LEGACY.RIVALS_LATER_VINDICATED", "Was opposed by rivals who were later vindicated"),
    ("LEGACY.LATER_VINDICATED", "Was initially rejected but later vindicated"),
    ("LEGACY.FIELD_NAMED_AFTER", "Has a field or subfield named after them"),

    # Specific relationships between minds in our set
    ("REL.INFLUENCED_BY_SHANNON", "Directly influenced by Claude Shannon's work"),
    ("REL.INFLUENCED_BY_TURING", "Directly influenced by Alan Turing's work"),
    ("REL.INFLUENCED_BY_VON_NEUMANN", "Directly influenced by von Neumann's work"),
    ("REL.INFLUENCED_BY_BOOLE", "Directly influenced by George Boole's work"),
    ("REL.INFLUENCED_BY_DARWIN", "Directly influenced by Darwin's evolutionary theory"),
    ("REL.INFLUENCED_BY_GODEL", "Directly influenced by Godel's incompleteness theorems"),
    ("REL.INFLUENCED_BY_WIENER", "Directly influenced by Wiener's cybernetics"),
    ("REL.INFLUENCED_BY_HEBB", "Directly influenced by Hebb's learning rule"),

    # Failure-related (actually discriminating)
    ("FAIL2.BUILT_SYSTEM_NOBODY_USED", "Built a system that was technically superior but not adopted"),
    ("FAIL2.THEORY_TURNED_WRONG", "Had a major theory that was later shown to be wrong"),
    ("FAIL2.MISSED_OBVIOUS_INSIGHT", "Famously missed an insight that was 'obvious' in retrospect"),
    ("FAIL2.OPPOSED_CORRECT_THEORY", "Publicly opposed a theory that turned out to be correct"),

    # Output scale and rate
    ("RATE.HIGH_VOLUME_OUTPUT", "Produced a high volume of publications/contributions"),
    ("RATE.FEW_BUT_LANDMARK", "Produced few publications but each was landmark"),
    ("RATE.CONTINUOUS_STREAM", "Produced a continuous stream of work over decades"),
    ("RATE.BURST_THEN_QUIET", "Had a burst of major work followed by quieter period"),

    # Geographic/cultural
    ("GEO.AMERICAN_CAREER", "Primary career was in the United States"),
    ("GEO.EUROPEAN_CAREER", "Primary career was in Europe"),
    ("GEO.IMMIGRATED", "Immigrated to a different country for career"),
    ("GEO.ANCIENT_GREEK", "From ancient Greek intellectual tradition"),

    # Personality markers (more discriminating than generic ones)
    ("PERS.KNOWN_FOR_HUMOR", "Known for humor and wit in professional context"),
    ("PERS.KNOWN_FOR_BLUNTNESS", "Known for blunt, direct communication"),
    ("PERS.KNOWN_FOR_MODESTY", "Known for intellectual modesty/humility"),
    ("PERS.KNOWN_FOR_ECCENTRICITY", "Known for eccentric behavior or habits"),
    ("PERS.KNOWN_FOR_INTENSITY", "Known for intense focus and work ethic"),
    ("PERS.KNOWN_FOR_ACCESSIBILITY", "Known for being accessible and approachable"),
    ("PERS.KNOWN_FOR_RECLUSIVENESS", "Known for reclusiveness or avoiding public life"),
    ("PERS.KNOWN_FOR_SHOWMANSHIP", "Known for showmanship or public performance"),
    # 4 more to reach 92
    ("PERS.SUFFERED_MENTAL_ILLNESS", "Experienced significant mental illness"),
    ("PERS.DIED_YOUNG", "Died before age 60"),
    ("PERS.LONG_PRODUCTIVE_CAREER", "Remained productive past age 70"),
    ("PERS.CHANGED_WORLDVIEW", "Publicly changed fundamental worldview or position"),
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

    print(f"Loaded G: {G.shape}, {len(features)} features")
    assert len(KILL_INDICES) == len(REPLACEMENT_FEATURES), \
        f"Mismatch: {len(KILL_INDICES)} slots, {len(REPLACEMENT_FEATURES)} replacements"
    print(f"Replacing {len(KILL_INDICES)} features")

    # Update feature definitions
    for slot_idx, (code, desc) in zip(KILL_INDICES, REPLACEMENT_FEATURES):
        features[slot_idx] = {"idx": slot_idx, "code": code, "desc": desc}

    # Score all replacement features for all minds
    semaphore = asyncio.Semaphore(CONCURRENCY)
    completed = [0]
    batch_size = 48  # slightly smaller batches for these 92 features

    feature_tuples = [(code, desc) for code, desc in REPLACEMENT_FEATURES]
    batches = [feature_tuples[i:i+batch_size] for i in range(0, len(feature_tuples), batch_size)]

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
        print(f"[{completed[0]}/{len(MINDS)}] {mind}: {found}/{len(REPLACEMENT_FEATURES)}", flush=True)

    print(f"\nScoring {len(REPLACEMENT_FEATURES)} features × {len(MINDS)} minds...")
    t0 = time.time()
    connector = aiohttp.TCPConnector(limit=CONCURRENCY + 5)
    async with aiohttp.ClientSession(connector=connector) as session:
        tasks = [score_one_mind(session, i, m) for i, m in enumerate(MINDS)]
        await asyncio.gather(*tasks)
    elapsed = time.time() - t0
    print(f"\nScoring time: {elapsed:.0f}s ({elapsed/60:.1f}m)")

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
    print("Updated files saved.")

    # Audit
    from scipy.spatial.distance import pdist, squareform
    n_features, n_minds = G.shape
    print(f"\n{'='*60}")
    print(f"GENOTYPE MATRIX AUDIT V3: {n_features} × {n_minds}")
    print(f"{'='*60}")

    U, sigma, Vt = np.linalg.svd(G - G.mean(axis=1, keepdims=True), full_matrices=False)
    threshold = 0.01 * sigma[0]
    effective_rank = int(np.sum(sigma > threshold))
    d_eff = (np.sum(sigma))**2 / np.sum(sigma**2)
    print(f"\nEffective rank: {effective_rank} / {n_minds}")
    print(f"Participation ratio: {d_eff:.1f}")
    print(f"  σ₁={sigma[0]:.3f}, σ₂={sigma[1]:.3f}, σ₁₀={sigma[min(9,len(sigma)-1)]:.3f}")

    var_explained = np.cumsum(sigma**2) / np.sum(sigma**2)
    for k in [5, 10, 20, 30, 50]:
        if k <= len(var_explained):
            print(f"  Top {k} dims explain {var_explained[k-1]*100:.1f}% of variance")

    disc = np.var(G, axis=1)
    low_disc = np.sum(disc < 0.01)
    print(f"\nFeature discrimination:")
    print(f"  min={np.min(disc):.4f}, median={np.median(disc):.4f}, max={np.max(disc):.4f}")
    print(f"  Features with var < 0.01: {low_disc}")

    C = np.corrcoef(G)
    np.fill_diagonal(C, 0)
    rho_max = np.max(np.abs(C))
    redundant_pairs = np.sum(np.abs(C) > 0.7) // 2
    total_pairs = n_features * (n_features - 1) // 2
    redundant_fraction = redundant_pairs / total_pairs
    print(f"\nCorrelation:")
    print(f"  Max |ρ|: {rho_max:.3f}")
    print(f"  Redundant pairs (|ρ|>0.7): {redundant_pairs} ({redundant_fraction*100:.2f}%)")

    mind_dists = pdist(G.T) / np.sqrt(n_features)
    dist_matrix = squareform(mind_dists)
    s_min = np.min(mind_dists)
    s_mean = np.mean(mind_dists)
    np.fill_diagonal(dist_matrix, np.inf)
    closest = np.unravel_index(np.argmin(dist_matrix), dist_matrix.shape)
    np.fill_diagonal(dist_matrix, 0)
    farthest = np.unravel_index(np.argmax(dist_matrix), dist_matrix.shape)

    print(f"\nMind separation:")
    print(f"  Min: {s_min:.4f} ({MINDS[closest[0]]} ↔ {MINDS[closest[1]]})")
    print(f"  Mean: {s_mean:.4f}")
    print(f"  Max: {np.max(mind_dists):.4f} ({MINDS[farthest[0]]} ↔ {MINDS[farthest[1]]})")

    C_score = (
        (effective_rank / n_minds)
        * (1 - redundant_fraction)
        * min(1.0, np.median(disc) / 0.0625)
        * min(1.0, s_min / 0.05)
    )
    verdict = "CANONICAL" if C_score > 0.6 else "ADEQUATE" if C_score > 0.3 else "INSUFFICIENT"
    print(f"\n{'='*60}")
    print(f"COMPOSITE SCORE: {C_score:.4f} → {verdict}")
    print(f"{'='*60}")

    audit = {
        "effective_rank": effective_rank, "d_eff": float(d_eff),
        "rho_max": float(rho_max), "redundant_pairs": int(redundant_pairs),
        "redundant_fraction": float(redundant_fraction),
        "d_min": float(np.min(disc)), "d_median": float(np.median(disc)),
        "s_min": float(s_min), "s_mean": float(s_mean),
        "C_score": float(C_score), "verdict": verdict,
        "low_disc_count": int(low_disc),
    }
    with open(OUTPUT_DIR / "GENOTYPE_AUDIT_V3.json", "w") as f:
        json.dump(audit, f, indent=2)
    print(f"\nSaved GENOTYPE_AUDIT_V3.json")


if __name__ == "__main__":
    asyncio.run(main())
