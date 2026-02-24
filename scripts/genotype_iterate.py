#!/usr/bin/env python3
"""
Genotype Iterator: Replace low-discrimination and redundant features,
re-score only the replacements, patch into the G matrix, re-audit.
"""

import asyncio
import aiohttp
import json
import numpy as np
import time
import sys
from pathlib import Path

# ─── Config ───────────────────────────────────────────────────────────────────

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

# ─── Step 1: Identify features to replace ────────────────────────────────────

def identify_replacements(G, features):
    """Find low-discrimination and redundant features."""
    n_features = G.shape[0]
    disc = np.var(G, axis=1)

    # Low discrimination (var < 0.01)
    low_disc = set(i for i in range(n_features) if disc[i] < 0.01)

    # Near-duplicate pairs (|rho| > 0.90) — kill the worse discriminator
    C = np.corrcoef(G)
    np.fill_diagonal(C, 0)
    redundant = set()
    for i in range(n_features):
        if i in low_disc:
            continue  # already marked
        for j in range(i + 1, n_features):
            if j in low_disc or j in redundant:
                continue
            if abs(C[i, j]) > 0.90:
                # Kill whichever has lower discrimination
                if disc[i] < disc[j]:
                    redundant.add(i)
                else:
                    redundant.add(j)

    kill_set = low_disc | redundant
    print(f"Features to replace: {len(kill_set)}")
    print(f"  Low discrimination: {len(low_disc)}")
    print(f"  Redundant (from pairs): {len(redundant - low_disc)}")
    return sorted(kill_set)


# ─── Step 2: Generate targeted replacement features ──────────────────────────

def generate_replacements(kill_indices, features, G):
    """Generate replacement features that target known weaknesses."""
    n_replace = len(kill_indices)
    replacements = []

    # Strategy: Generate features that specifically separate clusters
    # that are currently too close together

    # Find the 20 closest mind pairs
    from scipy.spatial.distance import pdist, squareform
    dists = squareform(pdist(G.T))
    np.fill_diagonal(dists, np.inf)
    flat = dists.flatten()
    closest_flat = np.argsort(flat)
    seen_pairs = set()
    close_pairs = []
    for idx in closest_flat:
        i, j = idx // len(MINDS), idx % len(MINDS)
        if i >= j:
            continue
        pair = (min(i, j), max(i, j))
        if pair not in seen_pairs:
            seen_pairs.add(pair)
            close_pairs.append((MINDS[i], MINDS[j], dists[i, j]))
            if len(close_pairs) >= 20:
                break

    print(f"\nTop 20 closest mind pairs (need separation):")
    for a, b, d in close_pairs:
        print(f"  {d:.4f}  {a} ↔ {b}")

    # Generate features designed to separate specific pairs and clusters
    # These are more targeted than the original broad categories

    separator_features = []

    # ── Pair separators: features designed to distinguish close pairs ──
    pair_separators = [
        # Bengio ↔ Hinton separators
        ("SEP.THEORETICAL_ML_FRAMEWORK", "Developed foundational theoretical frameworks for machine learning (vs applied/empirical)"),
        ("SEP.ENERGY_BASED_MODELS", "Contributed to energy-based and Boltzmann machine approaches"),
        ("SEP.GENERATIVE_MODEL_PIONEER", "Pioneered generative modeling approaches (VAEs, GANs, flow models)"),
        ("SEP.BACKPROP_INVENTOR", "Directly involved in discovery/popularization of backpropagation"),
        ("SEP.REPRESENTATION_LEARNING", "Focused on learning representations vs learning algorithms"),
        ("SEP.NEURAL_NET_SKEPTIC_PERIOD", "Maintained neural net research during the AI winter"),
        ("SEP.AI_SAFETY_ADVOCATE", "Active advocate for AI safety and existential risk"),
        ("SEP.CANADIAN_AI_ECOSYSTEM", "Built institutional AI research ecosystem in Canada"),

        # Physics cluster separators (Einstein, Dirac, Bohr, Feynman, Oppenheimer)
        ("SEP.THOUGHT_EXPERIMENT_PRIMARY", "Uses thought experiments as primary discovery method"),
        ("SEP.MATHEMATICAL_BEAUTY_GUIDE", "Uses mathematical beauty as primary guide to truth"),
        ("SEP.COMPLEMENTARITY", "Embraces complementarity/duality as fundamental principle"),
        ("SEP.RENORMALIZATION", "Contributed to renormalization techniques"),
        ("SEP.SCIENCE_ADMINISTRATION", "Led large scientific organizations/projects"),
        ("SEP.RELATIVITY_TRADITION", "Works in relativistic/geometric physics tradition"),
        ("SEP.QUANTUM_FOUNDATIONS", "Works on quantum foundations/interpretation"),
        ("SEP.PARTICLE_COLLIDER_ERA", "Active during/influenced by particle collider era"),

        # CS systems cluster (Torvalds, Thompson, Pike, Gosling, Lattner, Carmack)
        ("SEP.KERNEL_DEVELOPMENT", "Directly involved in OS kernel development"),
        ("SEP.LANGUAGE_DESIGN", "Designed a widely-used programming language"),
        ("SEP.GAME_ENGINE", "Built real-time graphics/game engines"),
        ("SEP.UNIX_TRADITION", "Works directly in the Unix tradition"),
        ("SEP.OPEN_SOURCE_LEADER", "Led major open source projects"),
        ("SEP.COMPILER_INFRASTRUCTURE", "Built compiler infrastructure (LLVM, GCC, etc.)"),
        ("SEP.SYSTEMS_MINIMALISM", "Extreme minimalism in systems design"),
        ("SEP.PERFORMANCE_OBSESSED", "Performance optimization as primary design driver"),

        # Neuroscience cluster (Cajal, Kandel, Hebb, McCulloch, Sejnowski, Hasselmo, Dehaene)
        ("SEP.NEUROANATOMY_PRIMARY", "Primary contribution through neuroanatomy"),
        ("SEP.SYNAPTIC_PLASTICITY", "Primary contribution through synaptic plasticity research"),
        ("SEP.COMPUTATIONAL_NEURO", "Primary contribution through computational neuroscience"),
        ("SEP.CONSCIOUSNESS_RESEARCH", "Primary contribution to consciousness research"),
        ("SEP.MEMORY_SYSTEMS", "Primary contribution to memory systems research"),
        ("SEP.NEURAL_CODING", "Focused on neural coding and information in neurons"),
        ("SEP.BRAIN_IMAGING_ERA", "Active during/shaped by brain imaging revolution"),
        ("SEP.NEURON_DOCTRINE", "Contributed to or built upon neuron doctrine"),

        # Philosophy cluster (Socrates, Dennett, Hofstadter, Kuhn, Freire, Chomsky)
        ("SEP.DIALOGUE_AS_METHOD", "Uses dialogue/conversation as primary philosophical method"),
        ("SEP.CONSCIOUSNESS_PHILOSOPHY", "Works primarily on philosophy of consciousness"),
        ("SEP.SELF_REFERENCE", "Self-reference and recursion as central theme"),
        ("SEP.PARADIGM_THEORY", "Contributed to theory of scientific paradigms/revolutions"),
        ("SEP.LIBERATION_PEDAGOGY", "Education as tool for liberation/empowerment"),
        ("SEP.GENERATIVE_GRAMMAR", "Contributed to formal/generative grammar theory"),
        ("SEP.ANALYTIC_PHILOSOPHY", "Works in analytic philosophy tradition"),
        ("SEP.POLITICAL_ACTIVISM", "Intellectual work is inseparable from political activism"),

        # Math cluster (Godel, Erdos, von Neumann, Penrose, Nash)
        ("SEP.INCOMPLETENESS", "Contributed to incompleteness/undecidability results"),
        ("SEP.COMBINATORIAL_MATH", "Works primarily in combinatorial mathematics"),
        ("SEP.APPLIED_MATH_PIONEER", "Pioneered application of math to new domains"),
        ("SEP.GEOMETRY_AND_PHYSICS", "Connects geometry to fundamental physics"),
        ("SEP.EQUILIBRIUM_THEORY", "Contributed to equilibrium/game theory"),
        ("SEP.PROOF_STYLE_ELEGANT", "Known for exceptionally elegant proofs"),
        ("SEP.FOUNDATIONS_OF_MATH", "Works on foundations/metamathematics"),
        ("SEP.MATHEMATICAL_LOGIC", "Primary contribution through mathematical logic"),

        # AI/ML cluster (Karpathy, LeCun, Sutskever, Dean, Wolfram)
        ("SEP.ML_ENGINEERING", "Primary contribution through ML engineering/implementation"),
        ("SEP.CONVNET_PIONEER", "Pioneered convolutional neural networks"),
        ("SEP.SEQUENCE_MODELS", "Pioneered sequence-to-sequence/attention models"),
        ("SEP.LARGE_SCALE_SYSTEMS", "Built systems at unprecedented scale"),
        ("SEP.CELLULAR_AUTOMATA_THEORY", "Contributed to cellular automata / computational universe theory"),
        ("SEP.AI_EDUCATION_POPULARIZER", "Popularized AI/ML education for broader audience"),
        ("SEP.TRANSFORMER_ERA", "Key contributor during the transformer/LLM era"),
        ("SEP.SELF_SUPERVISED_LEARNING", "Pioneered self-supervised learning approaches"),

        # Engineering/design cluster (Alexander, Fuller, da Vinci, Tesla, Hopper)
        ("SEP.PATTERN_LANGUAGE", "Contributed to pattern language / design patterns"),
        ("SEP.GEODESIC_DESIGN", "Works with geodesic/tensegrity/structural design"),
        ("SEP.RENAISSANCE_POLYMATH", "Polymath spanning art, science, and engineering"),
        ("SEP.AC_DC_ELECTRICAL", "Contributed to electrical power systems"),
        ("SEP.EARLY_COMPUTING_PIONEER", "Pioneer in earliest days of electronic computing"),
        ("SEP.HUMAN_CENTERED_DESIGN", "Design centered on human experience/habitability"),
        ("SEP.INVENTION_DRIVEN", "Primary output is inventions/patents, not papers"),
        ("SEP.ARTISTIC_PRACTICE", "Maintains serious artistic practice alongside technical work"),
    ]

    # ── Discriminator features: traits that split the 64 minds broadly ──
    discriminators = [
        # Temporal precision
        ("DISC.BORN_BEFORE_1900", "This person was born before 1900"),
        ("DISC.BORN_BEFORE_1920", "This person was born before 1920"),
        ("DISC.BORN_BEFORE_1940", "This person was born before 1940"),
        ("DISC.BORN_BEFORE_1960", "This person was born before 1960"),
        ("DISC.BORN_BEFORE_1980", "This person was born before 1980"),
        ("DISC.ALIVE_2025", "This person is still alive as of 2025"),
        ("DISC.ACTIVE_AFTER_2000", "Produced significant work after 2000"),
        ("DISC.ACTIVE_AFTER_2010", "Produced significant work after 2010"),

        # Career structure
        ("DISC.PRIMARILY_ACADEMIC", "Spent majority of career in academia"),
        ("DISC.PRIMARILY_INDUSTRY", "Spent majority of career in industry"),
        ("DISC.PRIMARILY_INDEPENDENT", "Worked primarily independently/outside institutions"),
        ("DISC.WON_NOBEL_TURING_FIELDS", "Won Nobel Prize, Turing Award, or Fields Medal"),
        ("DISC.FOUNDED_COMPANY", "Founded a company or major organization"),
        ("DISC.LED_RESEARCH_LAB", "Led a major research lab or department"),
        ("DISC.WROTE_SEMINAL_TEXTBOOK", "Wrote a textbook that defined a field"),
        ("DISC.CREATED_OPEN_SOURCE", "Created widely-used open source software"),

        # Output characteristics
        ("DISC.FEWER_THAN_50_PAPERS", "Published fewer than 50 papers in career"),
        ("DISC.MORE_THAN_200_PAPERS", "Published more than 200 papers in career"),
        ("DISC.PRIMARY_OUTPUT_CODE", "Primary lasting output is source code"),
        ("DISC.PRIMARY_OUTPUT_THEORY", "Primary lasting output is theoretical results"),
        ("DISC.PRIMARY_OUTPUT_EXPERIMENT", "Primary lasting output is experimental results"),
        ("DISC.PRIMARY_OUTPUT_SYSTEM", "Primary lasting output is a working system"),
        ("DISC.PRIMARY_OUTPUT_FRAMEWORK", "Primary lasting output is a conceptual framework"),
        ("DISC.PRIMARY_OUTPUT_NOTATION", "Primary lasting output is a notation/formalism"),

        # Intellectual style (fine-grained)
        ("DISC.VISUAL_THINKER", "Thinks primarily in visual/spatial representations"),
        ("DISC.SYMBOLIC_THINKER", "Thinks primarily in symbolic/algebraic representations"),
        ("DISC.VERBAL_THINKER", "Thinks primarily in words and narratives"),
        ("DISC.NUMERICAL_THINKER", "Thinks primarily in numbers and quantities"),
        ("DISC.MECHANISTIC_THINKER", "Thinks primarily in mechanisms and processes"),
        ("DISC.RELATIONAL_THINKER", "Thinks primarily in relationships and connections"),
        ("DISC.STRUCTURAL_THINKER", "Thinks primarily in structures and patterns"),
        ("DISC.PROBABILISTIC_THINKER", "Thinks primarily in probabilities and distributions"),

        # Distinctive behaviors
        ("DISC.FAMOUS_FOR_PEDAGOGY", "Famous for exceptional teaching/explanation"),
        ("DISC.FAMOUS_FOR_DEBATES", "Famous for intellectual debates/arguments"),
        ("DISC.FAMOUS_FOR_WRITING_STYLE", "Famous for distinctive writing style"),
        ("DISC.FAMOUS_FOR_PERSONALITY", "Famous partly for distinctive personality"),
        ("DISC.CONTROVERSIAL_FIGURE", "Historically controversial figure"),
        ("DISC.TRAGIC_FIGURE", "Experienced significant tragedy that affected career"),
        ("DISC.RECOGNIZED_IN_LIFETIME", "Fully recognized during own lifetime"),
        ("DISC.POSTHUMOUS_RECOGNITION", "Major recognition came after death or late in life"),

        # Relationship to computation
        ("DISC.PRE_DIGITAL", "Did primary work before digital computers existed"),
        ("DISC.USED_COMPUTERS_AS_TOOL", "Used computers as tools but didn't build them"),
        ("DISC.BUILT_COMPUTERS", "Directly built or designed computer hardware"),
        ("DISC.BUILT_SOFTWARE_SYSTEMS", "Directly built major software systems"),
        ("DISC.THEORETICAL_CS", "Contributed to theoretical computer science"),
        ("DISC.INSPIRED_BY_BIOLOGY", "Work directly inspired by biological systems"),
        ("DISC.INSPIRED_BY_PHYSICS", "Work directly inspired by physics"),
        ("DISC.INSPIRED_BY_PHILOSOPHY", "Work directly inspired by philosophical questions"),

        # Scale of impact
        ("DISC.SINGLE_BREAKTHROUGH", "Career defined by one major breakthrough"),
        ("DISC.SUSTAINED_CONTRIBUTIONS", "Career defined by sustained stream of contributions"),
        ("DISC.FIELD_CREATOR", "Created an entire field that didn't exist before"),
        ("DISC.FIELD_CONNECTOR", "Connected two or more existing fields"),
        ("DISC.TOOL_CREATOR", "Created tools used by millions"),
        ("DISC.THEORY_CREATOR", "Created theory used across multiple fields"),
        ("DISC.METHOD_CREATOR", "Created a method/technique widely adopted"),
        ("DISC.INSTITUTION_CREATOR", "Created institutions that outlived them"),

        # Epistemological stance (fine-grained)
        ("DISC.PROOF_IS_UNDERSTANDING", "Believes proof = understanding"),
        ("DISC.BUILDING_IS_UNDERSTANDING", "Believes building/constructing = understanding"),
        ("DISC.TEACHING_IS_UNDERSTANDING", "Believes ability to teach = understanding"),
        ("DISC.PREDICTION_IS_UNDERSTANDING", "Believes prediction = understanding"),
        ("DISC.EXPLANATION_IS_UNDERSTANDING", "Believes causal explanation = understanding"),
        ("DISC.COMPRESSION_IS_UNDERSTANDING", "Believes compression/simplification = understanding"),
        ("DISC.MEASUREMENT_IS_UNDERSTANDING", "Believes quantification/measurement = understanding"),
        ("DISC.EXPERIENCE_IS_UNDERSTANDING", "Believes direct experience = understanding"),

        # Work habits (discriminating ones)
        ("DISC.PROLIFIC_COLLABORATOR", "Collaborated extensively with many people"),
        ("DISC.INTENSE_FEW_COLLABS", "Had few but extremely intense collaborations"),
        ("DISC.LONE_WOLF", "Primarily worked alone on key contributions"),
        ("DISC.MENTORED_MANY", "Mentored many who became notable themselves"),
        ("DISC.CHANGED_FIELDS_MIDCAREER", "Changed primary field significantly mid-career"),
        ("DISC.LIFELONG_SINGLE_FOCUS", "Maintained single research focus for entire career"),
        ("DISC.PLAYFUL_APPROACH", "Known for playful/recreational approach to serious work"),
        ("DISC.ASCETIC_APPROACH", "Known for austere/ascetic approach to intellectual work"),
    ]

    # ── Interaction features: how specific minds relate to specific ideas ──
    interactions = [
        ("INTER.REJECTS_STATISTICAL_THINKING", "Fundamentally suspicious of statistical/probabilistic reasoning"),
        ("INTER.REJECTS_REDUCTIONISM", "Rejects reductionist explanations as insufficient"),
        ("INTER.REJECTS_EMERGENCE", "Skeptical of emergentist/holistic claims"),
        ("INTER.REJECTS_COMPUTATION_AS_MIND", "Rejects computational theory of mind"),
        ("INTER.REJECTS_FORMAL_VERIFICATION", "Skeptical of formal verification as practical"),
        ("INTER.REJECTS_DEEP_LEARNING", "Skeptical of deep learning as path to intelligence"),
        ("INTER.REJECTS_SYMBOLIC_AI", "Rejects symbolic AI as path to intelligence"),
        ("INTER.REJECTS_BIOLOGICAL_PLAUSIBILITY", "Doesn't care about biological plausibility"),
        ("INTER.VALUES_MATHEMATICAL_RIGOR", "Demands mathematical rigor above all else"),
        ("INTER.VALUES_PRACTICAL_IMPACT", "Values practical impact above theoretical contribution"),
        ("INTER.VALUES_AESTHETIC_EXPERIENCE", "Values aesthetic/experiential quality of ideas"),
        ("INTER.VALUES_SOCIAL_JUSTICE", "Work motivated by social justice concerns"),
        ("INTER.VALUES_NATIONAL_DEFENSE", "Work motivated by national defense/security"),
        ("INTER.VALUES_COMMERCIAL_SUCCESS", "Values commercial success as validation"),
        ("INTER.VALUES_PEER_RESPECT", "Values respect from peers above popular recognition"),
        ("INTER.VALUES_STUDENT_SUCCESS", "Values student success as primary legacy"),
    ]

    # Combine all replacement features
    all_replacements = pair_separators + discriminators + interactions
    print(f"\nGenerated {len(all_replacements)} replacement candidates for {n_replace} slots")

    # Take exactly n_replace
    if len(all_replacements) < n_replace:
        # Pad with additional discriminators
        extra = [
            ("EXTRA.MATHEMATICAL_NOTATION_INVENTOR", "Invented mathematical notation still in use"),
            ("EXTRA.PROGRAMMING_LANGUAGE_INVENTOR", "Invented a programming language still in use"),
            ("EXTRA.ALGORITHM_NAMESAKE", "Has an algorithm named after them"),
            ("EXTRA.THEOREM_NAMESAKE", "Has a theorem named after them"),
            ("EXTRA.LAW_NAMESAKE", "Has a scientific law named after them"),
            ("EXTRA.EFFECT_NAMESAKE", "Has an effect/phenomenon named after them"),
            ("EXTRA.UNIT_NAMESAKE", "Has a unit of measurement named after them"),
            ("EXTRA.PRIZE_NAMESAKE", "Has a prize or award named after them"),
            ("EXTRA.INSTITUTION_NAMESAKE", "Has an institution named after them"),
            ("EXTRA.WORKED_AT_BELL_LABS", "Worked at Bell Labs"),
            ("EXTRA.WORKED_AT_MIT", "Worked at MIT"),
            ("EXTRA.WORKED_AT_STANFORD", "Worked at Stanford"),
            ("EXTRA.WORKED_AT_GOOGLE", "Worked at Google or a Google subsidiary"),
            ("EXTRA.WORKED_IN_GOVERNMENT", "Worked in government or military research"),
            ("EXTRA.EUROPEAN_TRADITION", "Rooted in European intellectual tradition"),
            ("EXTRA.AMERICAN_TRADITION", "Rooted in American pragmatic tradition"),
            ("EXTRA.EASTERN_INFLUENCE", "Influenced by Eastern philosophy or practice"),
            ("EXTRA.ANCIENT_FIGURE", "Lived in ancient world (before 1500 CE)"),
            ("EXTRA.SUFFERED_PERSECUTION", "Suffered persecution for beliefs or identity"),
            ("EXTRA.AUTODIDACT", "Substantially self-taught in primary field"),
            ("EXTRA.CHILD_PRODIGY", "Recognized as exceptional talent in childhood"),
            ("EXTRA.LATE_BLOOMER", "Major contributions came later in career"),
            ("EXTRA.INTERDISCIPLINARY_EDUCATION", "Formal education spanned multiple fields"),
            ("EXTRA.ENGINEERING_BACKGROUND", "Formal training in engineering"),
            ("EXTRA.PHYSICS_BACKGROUND", "Formal training in physics"),
            ("EXTRA.MATH_BACKGROUND", "Formal training in mathematics"),
            ("EXTRA.PHILOSOPHY_BACKGROUND", "Formal training in philosophy"),
            ("EXTRA.BIOLOGY_BACKGROUND", "Formal training in biology/medicine"),
            ("EXTRA.NO_PHD", "Did not complete a PhD"),
            ("EXTRA.DROPPED_OUT", "Dropped out of formal education at some point"),
        ]
        all_replacements.extend(extra)

    selected = all_replacements[:n_replace]
    return selected


# ─── Scoring (reused from genotype_scorer.py) ────────────────────────────────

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
                print(f"  FAILED: {mind} batch: {type(e).__name__}: {e}", flush=True)
                return {}
    return {}


async def score_replacements(replacement_features, G, kill_indices):
    """Score only the replacement features for all minds."""
    semaphore = asyncio.Semaphore(CONCURRENCY)
    completed = [0]

    # Build batches of replacement features (code, desc) tuples
    feature_tuples = [(code, desc) for code, desc in replacement_features]
    batch_size = 64
    batches = [feature_tuples[i:i+batch_size] for i in range(0, len(feature_tuples), batch_size)]

    async def score_one_mind(session, mind_idx, mind):
        all_scores = {}
        tasks = [score_batch(session, mind, batch, semaphore) for batch in batches]
        results = await asyncio.gather(*tasks)
        for result in results:
            all_scores.update(result)

        # Fill into G at kill_indices positions
        found = 0
        for slot_idx, (code, desc) in zip(kill_indices, replacement_features):
            if code in all_scores:
                try:
                    G[slot_idx, mind_idx] = np.clip(float(all_scores[code]), 0.0, 1.0)
                    found += 1
                except (ValueError, TypeError):
                    G[slot_idx, mind_idx] = 0.5
            else:
                G[slot_idx, mind_idx] = 0.5

        completed[0] += 1
        print(f"[{completed[0]}/{len(MINDS)}] {mind}: {found}/{len(replacement_features)} replacement scores", flush=True)

    connector = aiohttp.TCPConnector(limit=CONCURRENCY + 5)
    async with aiohttp.ClientSession(connector=connector) as session:
        tasks = [score_one_mind(session, i, m) for i, m in enumerate(MINDS)]
        await asyncio.gather(*tasks)

    return G


# ─── Audit (reused from genotype_scorer.py) ──────────────────────────────────

def audit_matrix(G, features, minds):
    from scipy.spatial.distance import pdist, squareform
    n_features, n_minds = G.shape
    print(f"\n{'='*60}")
    print(f"GENOTYPE MATRIX AUDIT (ITERATION): {n_features} features × {n_minds} minds")
    print(f"{'='*60}")

    U, sigma, Vt = np.linalg.svd(G - G.mean(axis=1, keepdims=True), full_matrices=False)
    threshold = 0.01 * sigma[0]
    effective_rank = int(np.sum(sigma > threshold))
    print(f"\nEffective rank: {effective_rank} / {n_minds}")
    print(f"  σ₁={sigma[0]:.3f}, σ₂={sigma[1]:.3f}, σ₁₀={sigma[min(9,len(sigma)-1)]:.3f}")

    d_eff = (np.sum(sigma))**2 / np.sum(sigma**2)
    print(f"Participation ratio: {d_eff:.1f}")

    var_explained = np.cumsum(sigma**2) / np.sum(sigma**2)
    for k in [5, 10, 20, 30, 50]:
        if k <= len(var_explained):
            print(f"  Top {k} dims explain {var_explained[k-1]*100:.1f}% of variance")

    discrimination = np.var(G, axis=1)
    low_disc = np.sum(discrimination < 0.01)
    print(f"\nFeature discrimination:")
    print(f"  min={np.min(discrimination):.4f}, median={np.median(discrimination):.4f}, max={np.max(discrimination):.4f}")
    print(f"  Features with var < 0.01: {low_disc}")

    C = np.corrcoef(G)
    np.fill_diagonal(C, 0)
    rho_max = np.max(np.abs(C))
    redundant_pairs = np.sum(np.abs(C) > 0.7) // 2
    total_pairs = n_features * (n_features - 1) // 2
    redundant_fraction = redundant_pairs / total_pairs
    print(f"\nCorrelation analysis:")
    print(f"  Max |correlation|: {rho_max:.3f}")
    print(f"  Redundant pairs (|ρ|>0.7): {redundant_pairs} ({redundant_fraction*100:.2f}%)")

    mind_dists = pdist(G.T) / np.sqrt(n_features)
    dist_matrix = squareform(mind_dists)
    np.fill_diagonal(dist_matrix, np.inf)
    closest = np.unravel_index(np.argmin(dist_matrix), dist_matrix.shape)
    s_min = np.min(mind_dists)
    s_mean = np.mean(mind_dists)
    print(f"\nMind separation:")
    print(f"  Min distance: {s_min:.4f} ({minds[closest[0]]} ↔ {minds[closest[1]]})")
    print(f"  Mean distance: {s_mean:.4f}")
    np.fill_diagonal(dist_matrix, 0)
    farthest = np.unravel_index(np.argmax(dist_matrix), dist_matrix.shape)
    print(f"  Max distance: {np.max(mind_dists):.4f} ({minds[farthest[0]]} ↔ {minds[farthest[1]]})")

    C_score = (
        (effective_rank / n_minds)
        * (1 - redundant_fraction)
        * min(1.0, np.median(discrimination) / 0.0625)
        * min(1.0, s_min / 0.05)
    )
    verdict = "CANONICAL" if C_score > 0.6 else "ADEQUATE" if C_score > 0.3 else "INSUFFICIENT"
    print(f"\n{'='*60}")
    print(f"COMPOSITE SCORE: {C_score:.4f} → {verdict}")
    print(f"{'='*60}")

    return {
        "effective_rank": effective_rank,
        "d_eff": float(d_eff),
        "sigma": sigma.tolist(),
        "rho_max": float(rho_max),
        "redundant_pairs": int(redundant_pairs),
        "redundant_fraction": float(redundant_fraction),
        "d_min": float(np.min(discrimination)),
        "d_median": float(np.median(discrimination)),
        "s_min": float(s_min),
        "s_mean": float(s_mean),
        "C_score": float(C_score),
        "verdict": verdict,
        "low_disc_count": int(low_disc),
    }


# ─── Main ─────────────────────────────────────────────────────────────────────

async def main():
    # Load existing matrix and features
    G = np.load(str(OUTPUT_DIR / "GENOTYPE_MATRIX.npy"))
    with open(OUTPUT_DIR / "GENOTYPE_FEATURES.json") as f:
        features = json.load(f)

    print(f"Loaded G matrix: {G.shape}")
    print(f"Loaded {len(features)} features")

    # Step 1: Identify what to replace
    kill_indices = identify_replacements(G, features)

    # Step 2: Generate replacements
    replacement_features = generate_replacements(kill_indices, features, G)
    print(f"Using {len(replacement_features)} replacement features")

    # Update feature definitions
    for slot_idx, (code, desc) in zip(kill_indices, replacement_features):
        features[slot_idx] = {"idx": slot_idx, "code": code, "desc": desc}

    # Step 3: Score replacements on B200s
    print(f"\nScoring {len(replacement_features)} replacement features × {len(MINDS)} minds...")
    t0 = time.time()
    G = await score_replacements(replacement_features, G, kill_indices)
    elapsed = time.time() - t0
    print(f"\nReplacement scoring time: {elapsed:.0f}s ({elapsed/60:.1f}m)")

    # Step 4: Save
    np.save(str(OUTPUT_DIR / "GENOTYPE_MATRIX.npy"), G)
    with open(OUTPUT_DIR / "GENOTYPE_FEATURES.json", "w") as f:
        json.dump(features, f, indent=2)
    with open(OUTPUT_DIR / "GENOTYPE_MATRIX.json", "w") as f:
        json.dump({
            "features": [feat["code"] for feat in features],
            "minds": MINDS,
            "matrix": G.tolist(),
        }, f)
    print("Updated matrix and features saved.")

    # Step 5: Re-audit
    feature_list = [(f["idx"], f["code"], f["desc"]) for f in features]
    audit_results = audit_matrix(G, feature_list, MINDS)

    with open(OUTPUT_DIR / "GENOTYPE_AUDIT_V2.json", "w") as f:
        json.dump(audit_results, f, indent=2)
    print(f"\nIteration audit saved to GENOTYPE_AUDIT_V2.json")


if __name__ == "__main__":
    asyncio.run(main())
