#!/usr/bin/env python3
"""
Genotype Scorer: Score 64 minds on 1024 DNA-like genotype features.

Uses B200 vLLM server with 20-30 concurrent runners.
Produces G matrix ∈ ℝ^{1024 × 64}, audits via SVD.
"""

import asyncio
import aiohttp
import json
import numpy as np
import time
import sys
import os
from pathlib import Path

# ─── Config ───────────────────────────────────────────────────────────────────

VLLM_URL = "http://198.51.100.1:8000/v1/chat/completions"
MODEL = "meta-llama/Llama-3.3-70B-Instruct"
CONCURRENCY = 25  # runners
TIMEOUT = 60  # seconds per request
OUTPUT_DIR = Path(__file__).parent.parent / "docs" / "65th-mind"

# ─── The 64 Minds ────────────────────────────────────────────────────────────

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

# ─── 1024 Genotype Features ──────────────────────────────────────────────────
# Compact DNA-like features. Each is a named axis scored [0.0, 1.0].
# Organized into 8 "chromosomes" of 128 features each.

def generate_features():
    """Generate 1024 genotype feature definitions."""
    features = []
    idx = 0

    # ═══ Chromosome 1: Intellectual Lineage (128) ═══
    # What traditions flow through this mind?
    lineage_traditions = [
        ("TRAD.ALGEBRAIC", "Algebraic/symbolic tradition (Boole, Galois, Noether)"),
        ("TRAD.GEOMETRIC", "Geometric/visual tradition (Euclid, Riemann, Thurston)"),
        ("TRAD.EMPIRICAL", "Empirical/experimental tradition (Bacon, Galileo, Curie)"),
        ("TRAD.LOGICAL", "Formal logic tradition (Frege, Russell, Godel)"),
        ("TRAD.MECHANICAL", "Mechanical/engineering tradition (Archimedes, Watt, Tesla)"),
        ("TRAD.STATISTICAL", "Statistical/probabilistic tradition (Gauss, Fisher, Bayes)"),
        ("TRAD.COMPUTATIONAL", "Computational tradition (Turing, Church, von Neumann)"),
        ("TRAD.BIOLOGICAL", "Biological/naturalist tradition (Darwin, Cajal, Hebb)"),
        ("TRAD.PHILOSOPHICAL", "Philosophical tradition (Socrates, Kant, Wittgenstein)"),
        ("TRAD.PRAGMATIC", "Pragmatic/engineering tradition (build first, theorize later)"),
        ("TRAD.AESTHETIC", "Aesthetic tradition (beauty as guide to truth)"),
        ("TRAD.DIALECTICAL", "Dialectical tradition (thesis-antithesis-synthesis)"),
        ("TRAD.REDUCTIONIST", "Reductionist tradition (understand parts to understand whole)"),
        ("TRAD.SYSTEMS", "Systems/holistic tradition (cybernetics, feedback, emergence)"),
        ("TRAD.INFORMATION", "Information-theoretic tradition (Shannon, Kolmogorov)"),
        ("TRAD.CONSTRUCTIVIST", "Constructivist tradition (knowledge is built, not found)"),
    ]

    lineage_sources = [
        ("SRC.MENTOR_DIRECT", "Learned from a direct personal mentor"),
        ("SRC.RIVAL", "Shaped by an intellectual rival/opponent"),
        ("SRC.READING", "Self-taught from reading primary sources"),
        ("SRC.CRISIS", "Learned by facing a crisis that demanded new tools"),
        ("SRC.CROSS_FIELD", "Imported frameworks from a different field"),
        ("SRC.REJECTION", "Defined by rejecting a predecessor's approach"),
        ("SRC.SYNTHESIS", "Combined multiple incompatible traditions"),
        ("SRC.INDEPENDENT", "Arrived independently at known results"),
    ]

    lineage_depth = [
        ("DEPTH.FOUNDER", "Founded a field or subfield"),
        ("DEPTH.EXTENDING", "Extended a founder's work significantly"),
        ("DEPTH.APPLYING", "Applied existing theory to new domains"),
        ("DEPTH.BRIDGING", "Bridged two or more separate fields"),
        ("DEPTH.TOOL_MAKING", "Created tools that enabled others' discoveries"),
        ("DEPTH.QUESTIONING", "Questioned foundations others took for granted"),
        ("DEPTH.FORMALIZING", "Formalized what was previously informal"),
        ("DEPTH.MATERIALIZING", "Made abstract ideas physically real"),
    ]

    lineage_transmission = [
        ("XMIT.WRITTEN", "Primary transmission through written works"),
        ("XMIT.ORAL", "Primary transmission through teaching/dialogue"),
        ("XMIT.ARTIFACT", "Primary transmission through built artifacts"),
        ("XMIT.CODE", "Primary transmission through software/code"),
        ("XMIT.NOTATION", "Invented notation that outlived the inventor"),
        ("XMIT.INSTITUTION", "Built institutions that carry the ideas"),
        ("XMIT.COUNTER_EXAMPLE", "Transmitted mainly through counterexamples"),
        ("XMIT.PROOF", "Transmitted mainly through formal proofs"),
    ]

    # Cross-product subsets for lineage
    for code, desc in lineage_traditions:
        features.append((idx, code, desc))
        idx += 1
    for code, desc in lineage_sources:
        features.append((idx, code, desc))
        idx += 1
    for code, desc in lineage_depth:
        features.append((idx, code, desc))
        idx += 1
    for code, desc in lineage_transmission:
        features.append((idx, code, desc))
        idx += 1

    # Specific intellectual ancestry probes
    ancestors = [
        "Plato", "Aristotle", "Euclid", "Archimedes", "Descartes", "Newton",
        "Leibniz", "Euler", "Gauss", "Boole", "Darwin", "Maxwell",
        "Boltzmann", "Cantor", "Hilbert", "Poincare", "Russell", "Godel_influence",
        "Turing_influence", "Shannon_influence", "von_Neumann_influence", "Wiener_influence",
        "Chomsky_influence", "Kolmogorov", "Church", "Brouwer", "Wittgenstein",
        "Hegel", "Marx", "Dewey", "Piaget", "Vygotsky",
        "Helmholtz", "Sherrington", "Pavlov_influence", "Skinner_influence",
        "Babbage", "Lovelace_influence", "Alonzo_Church", "Post",
        "Goedel_completeness", "Ramanujan_influence", "Hardy", "Littlewood",
        "Dirac_influence", "Heisenberg_influence", "Bohr_influence", "Schrodinger",
        "Feynman_influence", "Wheeler", "Born", "Pauli",
        "Minkowski", "Riemann_influence", "Klein", "Lie",
        "Noether_influence", "Galois_influence", "Abel", "Cauchy",
        "Weierstrass", "Dedekind", "Peano", "Frege",
        "Tarski", "Carnap", "Quine", "Popper",
        "Kuhn_influence", "Lakatos", "Feyerabend", "Hempel",
        "James_influence", "Peirce", "Mead", "Husserl",
        "Heidegger", "Sartre", "de_Beauvoir", "Arendt",
        "Freud", "Jung", "Luria", "Vygotsky_influence",
        "Piaget_influence", "Montessori", "Dewey_influence", "Freire_influence",
        "McLuhan", "Bateson", "Maturana", "Varela",
        "Ashby", "Beer", "Forrester", "Bertalanffy",
    ]
    for anc in ancestors[:88]:  # fill to 128
        features.append((idx, f"ANC.{anc.upper()}", f"Intellectual debt to {anc}"))
        idx += 1

    # ═══ Chromosome 2: Crisis Architecture (128) ═══
    crisis_types = [
        ("CRISIS.FRAMEWORK_FAIL", "Core framework produced wrong/impossible results"),
        ("CRISIS.TOOL_INADEQUACY", "Existing tools couldn't handle the problem"),
        ("CRISIS.PARADIGM_COLLAPSE", "The field's paradigm was overthrown"),
        ("CRISIS.SCALE_BREAK", "Approach worked at one scale, failed at another"),
        ("CRISIS.COMPLEXITY_WALL", "Problem was provably intractable with current methods"),
        ("CRISIS.CONTRADICTION", "Two trusted results contradicted each other"),
        ("CRISIS.IRRELEVANCE", "Life's work became obsolete or irrelevant"),
        ("CRISIS.PERSECUTION", "Persecution for intellectual position"),
        ("CRISIS.ISOLATION", "Intellectual isolation from peers/community"),
        ("CRISIS.RIVAL_VICTORY", "A rival solved the problem with a better approach"),
        ("CRISIS.MORAL", "Moral crisis about applications of own work"),
        ("CRISIS.FUNDING", "Loss of resources/funding/institutional support"),
        ("CRISIS.PERSONAL", "Personal tragedy that reshaped intellectual priorities"),
        ("CRISIS.RECOGNITION", "Lack of recognition for valid contributions"),
        ("CRISIS.OVERREACH", "Extended framework beyond its valid domain"),
        ("CRISIS.REPLICATION", "Own results failed to replicate"),
    ]

    crisis_responses = [
        ("RESP.INVENT_TOOL", "Invented a new tool/method to handle the crisis"),
        ("RESP.CHANGE_FIELD", "Moved to a different field entirely"),
        ("RESP.DEEPEN", "Went deeper into foundations of existing approach"),
        ("RESP.BRIDGE", "Bridged to another field for solutions"),
        ("RESP.FORMALIZE", "Formalized the crisis itself as a mathematical object"),
        ("RESP.BUILD", "Built a physical thing to resolve the impasse"),
        ("RESP.SIMPLIFY", "Stripped the problem to its simplest form"),
        ("RESP.GENERALIZE", "Generalized the problem until the crisis dissolved"),
        ("RESP.REJECT_PREMISE", "Rejected the premise that created the crisis"),
        ("RESP.COLLABORATE", "Sought collaborators with complementary expertise"),
        ("RESP.WAIT", "Waited for clarity rather than forcing a solution"),
        ("RESP.PUBLISH_NEGATIVE", "Published the failure as a result"),
        ("RESP.TEACH", "Resolved the crisis by trying to teach the problem"),
        ("RESP.PHYSICAL_MODEL", "Built a physical model to gain intuition"),
        ("RESP.AESTHETIC", "Let aesthetic judgment guide toward resolution"),
        ("RESP.BRUTE_FORCE", "Applied massive computational/experimental effort"),
    ]

    crisis_lessons = [
        ("LESSON.LIMITS_EXIST", "Learned that fundamental limits exist and matter"),
        ("LESSON.REPRESENTATION", "Learned that the right representation dissolves problems"),
        ("LESSON.MEASUREMENT", "Learned that measurement precedes understanding"),
        ("LESSON.SIMPLICITY", "Learned that the simplest model is usually right"),
        ("LESSON.EMERGENCE", "Learned that wholes exceed their parts"),
        ("LESSON.PATIENCE", "Learned that premature solutions are worse than no solution"),
        ("LESSON.HUMILITY", "Learned intellectual humility from failure"),
        ("LESSON.PERSISTENCE", "Learned that persistence through confusion works"),
        ("LESSON.LATERAL", "Learned to approach problems from unexpected angles"),
        ("LESSON.ABSTRACTION", "Learned that the right abstraction level matters"),
        ("LESSON.CONCRETENESS", "Learned that concrete examples beat abstract theory"),
        ("LESSON.COLLABORATION", "Learned that some problems require multiple minds"),
        ("LESSON.INDEPENDENCE", "Learned that some problems require solitary focus"),
        ("LESSON.FORMALISM", "Learned that formalism prevents self-deception"),
        ("LESSON.INTUITION", "Learned to trust intuition over formalism"),
        ("LESSON.PLAY", "Learned that play and serious work are the same"),
    ]

    crisis_severity = [
        ("SEV.EXISTENTIAL", "Crisis threatened the mind's entire intellectual identity"),
        ("SEV.MAJOR", "Crisis required fundamental rethinking of approach"),
        ("SEV.MODERATE", "Crisis required significant adaptation"),
        ("SEV.MINOR", "Crisis was a course correction, not a revolution"),
        ("SEV.GENERATIVE", "Crisis was the origin of the mind's best work"),
        ("SEV.CHRONIC", "Crisis was ongoing throughout career, never fully resolved"),
        ("SEV.ACUTE", "Crisis was a single event with permanent consequences"),
        ("SEV.INHERITED", "Crisis was inherited from a predecessor, not personally experienced"),
    ]

    for items in [crisis_types, crisis_responses, crisis_lessons, crisis_severity]:
        for code, desc in items:
            features.append((idx, code, desc))
            idx += 1

    # Fill to 256 total for chromosomes 1+2
    crisis_specific = [
        "CRISIS.INFINITY_IN_QED", "CRISIS.INCOMPLETENESS",
        "CRISIS.HALTING_PROBLEM", "CRISIS.RETICULAR_VS_NEURON",
        "CRISIS.ANALOG_VS_DIGITAL", "CRISIS.MIND_BODY",
        "CRISIS.CONSCIOUSNESS_HARD", "CRISIS.P_VS_NP",
        "CRISIS.MEASUREMENT_PROBLEM", "CRISIS.FREE_WILL",
        "CRISIS.INDUCTION_PROBLEM", "CRISIS.SCALING_LAWS",
        "CRISIS.ALIGNMENT", "CRISIS.COMPLEXITY_VS_ELEGANCE",
        "CRISIS.THEORY_VS_PRACTICE", "CRISIS.LOCAL_VS_GLOBAL",
        "CRISIS.DISCRETE_VS_CONTINUOUS", "CRISIS.DETERMINISM_VS_PROBABILITY",
        "CRISIS.REDUCTIONISM_VS_EMERGENCE", "CRISIS.SYNTAX_VS_SEMANTICS",
        "CRISIS.COMPUTATION_VS_COGNITION", "CRISIS.NATURE_VS_NURTURE",
        "CRISIS.INDIVIDUAL_VS_COLLECTIVE", "CRISIS.FORMAL_VS_INFORMAL",
        "CRISIS.STATIC_VS_DYNAMIC", "CRISIS.FINITE_VS_INFINITE",
        "CRISIS.EXACT_VS_APPROXIMATE", "CRISIS.ABSTRACT_VS_CONCRETE",
        "CRISIS.UNIVERSAL_VS_PARTICULAR", "CRISIS.NECESSARY_VS_CONTINGENT",
        "CRISIS.OPEN_VS_CLOSED", "CRISIS.LINEAR_VS_NONLINEAR",
        "CRISIS.SYNCHRONOUS_VS_ASYNC", "CRISIS.CENTRALIZED_VS_DISTRIBUTED",
        "CRISIS.TOP_DOWN_VS_BOTTOM_UP", "CRISIS.SHALLOW_VS_DEEP",
        "CRISIS.NARROW_VS_BROAD", "CRISIS.PURE_VS_APPLIED",
        "CRISIS.CONSTRUCTIVE_VS_NONCONSTRUCTIVE", "CRISIS.ANALYTIC_VS_SYNTHETIC",
        "CRISIS.A_PRIORI_VS_POSTERIORI", "CRISIS.INTERNAL_VS_EXTERNAL",
        "CRISIS.SUBJECTIVE_VS_OBJECTIVE", "CRISIS.QUALITATIVE_VS_QUANTITATIVE",
        "CRISIS.EXPRESSIVE_VS_RESTRICTIVE", "CRISIS.LAZY_VS_EAGER",
        "CRISIS.MUTABLE_VS_IMMUTABLE", "CRISIS.TYPED_VS_UNTYPED",
        "CRISIS.COMPILED_VS_INTERPRETED", "CRISIS.BATCH_VS_ONLINE",
        "CRISIS.SYMBOLIC_VS_CONNECTIONIST", "CRISIS.MODEL_VS_DATA",
        "CRISIS.SUPERVISED_VS_UNSUPERVISED", "CRISIS.EXPLORATION_VS_EXPLOITATION",
        "CRISIS.COMPRESSION_VS_EXPANSION", "CRISIS.NOISE_VS_SIGNAL",
        "CRISIS.MEMORY_VS_COMPUTATION", "CRISIS.LATENCY_VS_THROUGHPUT",
        "CRISIS.SAFETY_VS_CAPABILITY", "CRISIS.PRIVACY_VS_UTILITY",
        "CRISIS.FAIRNESS_VS_ACCURACY", "CRISIS.SIMPLICITY_VS_POWER",
        "CRISIS.BACKWARD_COMPAT_VS_PROGRESS", "CRISIS.CORRECTNESS_VS_SPEED",
    ]
    for code in crisis_specific:
        features.append((idx, code, f"Relevance of tension: {code.split('.')[1].lower().replace('_', ' ')}"))
        idx += 1

    # ═══ Chromosome 3: Paradigm Position (128) ═══
    paradigm_stance = [
        ("PARA.REVOLUTIONARY", "Overthrew an existing paradigm"),
        ("PARA.REFORMER", "Transformed a paradigm from within"),
        ("PARA.CONSERVATIVE", "Preserved and refined existing paradigm"),
        ("PARA.SYNTHESIZER", "Merged two or more competing paradigms"),
        ("PARA.OUTSIDER", "Worked outside all existing paradigms"),
        ("PARA.FOUNDER", "Created a paradigm where none existed"),
        ("PARA.TRANSLATOR", "Translated between paradigms without choosing"),
        ("PARA.CONTRARIAN", "Systematically opposed prevailing paradigm"),
    ]

    paradigm_authority = [
        ("AUTH.INSTITUTIONAL", "Worked within and used institutional authority"),
        ("AUTH.ANTI_INSTITUTIONAL", "Worked against or outside institutions"),
        ("AUTH.MERITOCRATIC", "Authority from demonstrated results only"),
        ("AUTH.CHARISMATIC", "Authority from personal charisma/communication"),
        ("AUTH.TECHNICAL", "Authority from deep technical mastery"),
        ("AUTH.MORAL", "Authority from moral/ethical standing"),
        ("AUTH.PEER", "Authority from peer recognition"),
        ("AUTH.AUTODIDACT", "Authority despite lack of formal credentials"),
    ]

    paradigm_conflict = [
        ("CONF.IGNORE", "Responds to paradigm conflict by ignoring opponents"),
        ("CONF.DEBATE", "Responds by engaging in direct debate"),
        ("CONF.BUILD", "Responds by building something that proves the point"),
        ("CONF.FORMALIZE", "Responds by formalizing the disagreement"),
        ("CONF.ABSORB", "Responds by absorbing valid parts of opposing view"),
        ("CONF.REFRAME", "Responds by reframing the conflict as a false dichotomy"),
        ("CONF.WAIT", "Responds by waiting for evidence to settle it"),
        ("CONF.RIDICULE", "Responds with dismissal or ridicule"),
    ]

    paradigm_domains = [
        "PARA.PHYSICS", "PARA.MATH", "PARA.CS", "PARA.NEURO",
        "PARA.PHILOSOPHY", "PARA.ENGINEERING", "PARA.AI_ML",
        "PARA.PSYCHOLOGY", "PARA.BIOLOGY", "PARA.EDUCATION",
        "PARA.LINGUISTICS", "PARA.DESIGN", "PARA.SYSTEMS",
        "PARA.LOGIC", "PARA.AESTHETICS", "PARA.ETHICS",
    ]

    for items in [paradigm_stance, paradigm_authority, paradigm_conflict]:
        for code, desc in items:
            features.append((idx, code, desc))
            idx += 1
    for code in paradigm_domains:
        features.append((idx, code, f"Paradigm impact in {code.split('.')[1].lower().replace('_', '/')}"))
        idx += 1

    # Orthodoxy positions (what was "everyone knew" that this mind challenged/accepted)
    orthodoxies = [
        ("ORTHO.CONTINUOUS_MATH", "Mathematics/nature is fundamentally continuous"),
        ("ORTHO.DETERMINISTIC", "The universe is deterministic"),
        ("ORTHO.REDUCTIONIST", "Understanding comes from reducing to parts"),
        ("ORTHO.FORMALIST", "Mathematics is a formal game with symbols"),
        ("ORTHO.BEHAVIORIST", "Behavior is all that matters, not internal states"),
        ("ORTHO.NATIVIST", "Core knowledge is innate, not learned"),
        ("ORTHO.EMPIRICIST", "All knowledge comes from sensory experience"),
        ("ORTHO.RATIONALIST", "Reason alone can discover truth"),
        ("ORTHO.MATERIALIST", "Only physical matter exists"),
        ("ORTHO.DUALIST", "Mind and body are separate substances"),
        ("ORTHO.POSITIVIST", "Only empirically verifiable claims are meaningful"),
        ("ORTHO.PRAGMATIST", "Truth is what works"),
        ("ORTHO.PLATONIC", "Mathematical objects have independent existence"),
        ("ORTHO.CONSTRUCTIVIST_MATH", "Mathematical objects must be constructible"),
        ("ORTHO.CHURCH_TURING", "All effectively computable = Turing computable"),
        ("ORTHO.STRONG_AI", "Machines can genuinely think"),
        ("ORTHO.CHINESE_ROOM", "Syntax is insufficient for semantics"),
        ("ORTHO.FREE_ENERGY", "Organisms minimize free energy/surprise"),
        ("ORTHO.BAYESIAN_BRAIN", "The brain performs approximate Bayesian inference"),
        ("ORTHO.CONNECTIONISM", "Intelligence emerges from simple connected units"),
        ("ORTHO.SYMBOLICISM", "Intelligence requires symbolic manipulation"),
        ("ORTHO.SCALING_HYPOTHESIS", "Scale is all you need for intelligence"),
        ("ORTHO.BITTER_LESSON", "General methods + compute beat hand-crafted features"),
        ("ORTHO.CATHEDRAL", "Software built by small expert teams is superior"),
        ("ORTHO.BAZAAR", "Software built by open communities is superior"),
        ("ORTHO.WORSE_IS_BETTER", "Simple, incomplete solutions beat complex, complete ones"),
        ("ORTHO.MIT_APPROACH", "Correct, complete solutions beat simple, incomplete ones"),
        ("ORTHO.WATERFALL", "Design fully before building"),
        ("ORTHO.AGILE", "Build incrementally, adapt continuously"),
        ("ORTHO.MONOLITH", "One coherent system beats distributed components"),
        ("ORTHO.MICROSERVICE", "Independent services beat monoliths"),
        ("ORTHO.OOP", "Object-oriented design is the right abstraction"),
        ("ORTHO.FUNCTIONAL", "Functional/immutable design is the right abstraction"),
        ("ORTHO.DOD", "Data-oriented design beats object-oriented"),
        ("ORTHO.TYPES_PREVENT_BUGS", "Strong types prevent bugs"),
        ("ORTHO.TYPES_SLOW_DOWN", "Strong types slow down development"),
        ("ORTHO.PREMATURE_OPT", "Premature optimization is the root of all evil"),
        ("ORTHO.PERF_FIRST", "Performance constraints should drive design from day one"),
        ("ORTHO.ABSTRACTION_GOOD", "More abstraction is generally better"),
        ("ORTHO.ABSTRACTION_BAD", "Abstraction hides important details"),
        ("ORTHO.PUBLISH_OR_PERISH", "Academic publishing system works"),
        ("ORTHO.OPEN_SCIENCE", "All research should be open/reproducible"),
        ("ORTHO.PEER_REVIEW", "Peer review is the gold standard for validation"),
        ("ORTHO.REPLICATION_CRISIS", "Most published results are probably wrong"),
    ]
    for code, desc in orthodoxies:
        features.append((idx, code, desc))
        idx += 1

    # ═══ Chromosome 4: Methodology (128) ═══
    methods = [
        ("METH.FORMAL_PROOF", "Works primarily through formal mathematical proof"),
        ("METH.EXPERIMENTAL", "Works primarily through controlled experiments"),
        ("METH.COMPUTATIONAL", "Works primarily through computation/simulation"),
        ("METH.BUILDING", "Works primarily through building artifacts"),
        ("METH.OBSERVATION", "Works primarily through careful observation"),
        ("METH.THOUGHT_EXPERIMENT", "Works primarily through thought experiments"),
        ("METH.DIALOGUE", "Works primarily through dialogue/debate"),
        ("METH.DRAWING", "Works primarily through drawing/visualization"),
        ("METH.NOTATION_DESIGN", "Invents notation as a primary method"),
        ("METH.TAXONOMY", "Classifies and categorizes as a primary method"),
        ("METH.ANALOGY", "Reasons primarily through analogy"),
        ("METH.REDUCTION", "Reduces problems to known solved problems"),
        ("METH.GENERALIZATION", "Generalizes from specific cases to universal principles"),
        ("METH.SPECIALIZATION", "Studies specific cases in extreme detail"),
        ("METH.ENUMERATION", "Exhaustively enumerates possibilities"),
        ("METH.PROBABILISTIC", "Works with probability distributions, not certainties"),
        ("METH.ADVERSARIAL", "Tests ideas by trying to break them"),
        ("METH.COLLABORATIVE", "Works best in dialogue with others"),
        ("METH.SOLITARY", "Works best alone, in isolation"),
        ("METH.PHYSICAL_MODEL", "Builds physical models of abstract ideas"),
        ("METH.DIMENSIONAL_ANALYSIS", "Uses dimensional analysis to constrain solutions"),
        ("METH.SYMMETRY", "Exploits symmetry as a primary tool"),
        ("METH.INVARIANT", "Searches for invariants under transformation"),
        ("METH.LIMIT_DERIVE", "Derives fundamental limits before optimizing"),
        ("METH.PROTOTYPE", "Builds quick prototypes to test ideas"),
        ("METH.ITERATE", "Iterates rapidly through many designs"),
        ("METH.REFACTOR", "Refactors existing work rather than starting fresh"),
        ("METH.FIRST_PRINCIPLES", "Reasons from first principles, ignoring convention"),
        ("METH.REVERSE_ENGINEER", "Takes apart existing systems to understand them"),
        ("METH.BENCHMARK", "Measures performance as the primary arbiter"),
        ("METH.PEER_REVIEW", "Submits to peer scrutiny before claiming results"),
        ("METH.TEACHING_AS_TEST", "Uses teaching ability as a test of understanding"),
    ]

    method_tools = [
        ("TOOL.MICROSCOPE", "Primary tool: instrument that reveals hidden structure"),
        ("TOOL.COMPILER", "Primary tool: translator between representations"),
        ("TOOL.OSCILLOSCOPE", "Primary tool: device that makes invisible signals visible"),
        ("TOOL.DEBUGGER", "Primary tool: systematic fault isolation"),
        ("TOOL.PROFILER", "Primary tool: performance measurement"),
        ("TOOL.REPL", "Primary tool: interactive exploration/REPL"),
        ("TOOL.WHITEBOARD", "Primary tool: whiteboard/paper for sketching"),
        ("TOOL.NOTEBOOK", "Primary tool: research notebook/journal"),
        ("TOOL.CALCULATOR", "Primary tool: numerical computation"),
        ("TOOL.TYPE_CHECKER", "Primary tool: formal type system/verifier"),
        ("TOOL.STATISTICS", "Primary tool: statistical analysis"),
        ("TOOL.VISUALIZATION", "Primary tool: data visualization"),
        ("TOOL.SIMULATION", "Primary tool: computer simulation"),
        ("TOOL.LIBRARY", "Primary tool: reading existing literature"),
        ("TOOL.HARDWARE", "Primary tool: custom hardware/electronics"),
        ("TOOL.LANGUAGE", "Primary tool: programming language design"),
    ]

    method_habits = [
        ("HABIT.MORNING", "Most productive in early morning"),
        ("HABIT.NIGHT", "Most productive at night"),
        ("HABIT.MARATHON", "Works in long sustained sessions"),
        ("HABIT.SPRINT", "Works in intense short bursts"),
        ("HABIT.WALKING", "Thinks best while walking/moving"),
        ("HABIT.SITTING", "Thinks best while sitting still"),
        ("HABIT.TALKING", "Thinks best while talking to others"),
        ("HABIT.WRITING", "Thinks best while writing/typing"),
        ("HABIT.READING", "Thinks best while reading others' work"),
        ("HABIT.BUILDING", "Thinks best while building/coding"),
        ("HABIT.MULTIPLE", "Works on many problems simultaneously"),
        ("HABIT.SINGLE", "Works on one problem at a time, completely"),
        ("HABIT.PLAN_FIRST", "Plans thoroughly before executing"),
        ("HABIT.DIVE_IN", "Starts building immediately, plans emerge"),
        ("HABIT.DOCUMENT", "Documents as a core part of the process"),
        ("HABIT.UNDOCUMENT", "Minimal documentation, code is the doc"),
    ]

    method_verification = [
        ("VERIFY.FORMAL_PROOF", "Verifies by formal proof"),
        ("VERIFY.TESTING", "Verifies by testing/experiment"),
        ("VERIFY.PEER", "Verifies by peer review"),
        ("VERIFY.REPRODUCTION", "Verifies by independent reproduction"),
        ("VERIFY.PREDICTION", "Verifies by novel prediction"),
        ("VERIFY.BEAUTY", "Verifies by aesthetic judgment ('too beautiful to be wrong')"),
        ("VERIFY.SIMPLICITY", "Verifies by simplicity ('too simple to be wrong')"),
        ("VERIFY.CONSENSUS", "Verifies by expert consensus"),
        ("VERIFY.CONSTRUCTION", "Verifies by constructing an example"),
        ("VERIFY.CONTRADICTION", "Verifies by showing alternatives lead to contradiction"),
        ("VERIFY.ROBUSTNESS", "Verifies by testing under perturbation"),
        ("VERIFY.SCALING", "Verifies by testing at different scales"),
        ("VERIFY.ADVERSARIAL", "Verifies by adversarial attack"),
        ("VERIFY.CROSS_DOMAIN", "Verifies by checking in a different domain"),
        ("VERIFY.STUDENT", "Verifies by explaining to a student"),
        ("VERIFY.IMPLEMENTATION", "Verifies by implementing from scratch"),
    ]

    for items in [methods, method_tools, method_habits, method_verification]:
        for code, desc in items:
            features.append((idx, code, desc))
            idx += 1

    # ═══ Chromosome 5: Rejection Architecture (128) ═══
    rejections = [
        ("REJ.FORMALISM_WITHOUT_INTUITION", "Rejects formal results without physical/intuitive understanding"),
        ("REJ.INTUITION_WITHOUT_FORMALISM", "Rejects intuitive claims without formal backing"),
        ("REJ.AUTHORITY_ARGUMENT", "Rejects arguments from authority"),
        ("REJ.CONSENSUS_ARGUMENT", "Rejects arguments from consensus"),
        ("REJ.COMPLEXITY", "Rejects unnecessarily complex solutions"),
        ("REJ.OVERSIMPLIFICATION", "Rejects oversimplified models"),
        ("REJ.PREMATURE_ABSTRACTION", "Rejects abstraction before concrete examples"),
        ("REJ.CONCRETE_ONLY", "Rejects purely concrete thinking without abstraction"),
        ("REJ.BLACK_BOX", "Rejects unexplainable black-box results"),
        ("REJ.HAND_WAVING", "Rejects hand-waving arguments"),
        ("REJ.JARGON", "Rejects unnecessary technical jargon"),
        ("REJ.PLAIN_LANGUAGE", "Rejects plain language when precision is needed"),
        ("REJ.INCREMENTAL", "Rejects incremental progress without vision"),
        ("REJ.MOONSHOT", "Rejects moonshot thinking without practical steps"),
        ("REJ.SPECIALIZATION", "Rejects narrow specialization"),
        ("REJ.DILETTANTISM", "Rejects broad but shallow knowledge"),
        ("REJ.PUBLISH_PRESSURE", "Rejects publishing for the sake of publishing"),
        ("REJ.SECRECY", "Rejects keeping results secret"),
        ("REJ.PROPRIETARY", "Rejects proprietary/closed approaches"),
        ("REJ.OPEN_WASHING", "Rejects false openness"),
        ("REJ.CREDENTIALS", "Rejects credentialism over competence"),
        ("REJ.ANTI_INTELLECTUALISM", "Rejects dismissal of theoretical work"),
        ("REJ.IVORY_TOWER", "Rejects theory disconnected from practice"),
        ("REJ.BRUTE_FORCE", "Rejects brute-force when elegant solutions exist"),
        ("REJ.ELEGANCE_OVER_FUNCTION", "Rejects elegance that sacrifices functionality"),
        ("REJ.BACKWARD_COMPAT", "Rejects backward compatibility over progress"),
        ("REJ.BREAKING_CHANGES", "Rejects breaking changes without migration path"),
        ("REJ.PREMATURE_OPTIMIZATION", "Rejects optimizing before understanding"),
        ("REJ.IGNORING_PERFORMANCE", "Rejects ignoring performance as an afterthought"),
        ("REJ.MEETINGS", "Rejects meetings/committees for decision-making"),
        ("REJ.UNILATERAL", "Rejects unilateral decisions without consultation"),
        ("REJ.DEMOCRACY", "Rejects design by democratic vote"),
    ]

    blind_spots = [
        ("BLIND.IMPLEMENTATION", "Blind to implementation cost/difficulty"),
        ("BLIND.HUMAN_FACTORS", "Blind to human factors/usability"),
        ("BLIND.SCALE", "Blind to problems at different scales"),
        ("BLIND.POLITICS", "Blind to political/social dimensions"),
        ("BLIND.HISTORY", "Blind to historical context"),
        ("BLIND.BIOLOGY", "Blind to biological constraints"),
        ("BLIND.PHYSICS", "Blind to physical constraints"),
        ("BLIND.ECONOMICS", "Blind to economic constraints"),
        ("BLIND.EMOTION", "Blind to emotional/aesthetic dimensions"),
        ("BLIND.CULTURE", "Blind to cultural variation"),
        ("BLIND.GENDER", "Blind to gender/diversity dimensions"),
        ("BLIND.CLASS", "Blind to class/economic privilege"),
        ("BLIND.FORMALISM_LIMITS", "Blind to limits of formal methods"),
        ("BLIND.EMPIRICISM_LIMITS", "Blind to limits of empirical methods"),
        ("BLIND.OWN_FRAMEWORK", "Blind to limitations of own framework"),
        ("BLIND.ADJACENT_FIELDS", "Blind to relevant adjacent fields"),
        ("BLIND.NOVICE_EXPERIENCE", "Blind to the novice's experience"),
        ("BLIND.EXPERT_CURSE", "Suffers from curse of expertise"),
        ("BLIND.CONFIRMATION", "Prone to confirmation bias"),
        ("BLIND.SURVIVORSHIP", "Prone to survivorship bias"),
        ("BLIND.ANCHORING", "Prone to anchoring on first solution"),
        ("BLIND.SUNK_COST", "Prone to sunk cost fallacy"),
        ("BLIND.NOT_INVENTED_HERE", "Rejects solutions not invented in-house"),
        ("BLIND.FASHION", "Follows intellectual fashion uncritically"),
        ("BLIND.CONTRARIAN", "Contrarian for its own sake"),
        ("BLIND.PERFECTIONISM", "Perfectionism prevents shipping"),
        ("BLIND.RUSHING", "Rushes to ship before quality is sufficient"),
        ("BLIND.LEGACY", "Can't let go of legacy approaches"),
        ("BLIND.NOVELTY", "Chases novelty over reliability"),
        ("BLIND.TOOL_ATTACHMENT", "Over-attached to specific tools/languages"),
        ("BLIND.METRIC_GAMING", "Optimizes metrics rather than actual goals"),
        ("BLIND.NARRATIVE", "Constructs post-hoc narratives for random events"),
    ]

    for items in [rejections, blind_spots]:
        for code, desc in items:
            features.append((idx, code, desc))
            idx += 1

    # Fill remaining to 128
    rej_extra = [
        "REJ.SIMULATION", "REJ.ANALYTIC_ONLY", "REJ.NUMERICAL_ONLY",
        "REJ.SINGLE_PARADIGM", "REJ.MULTI_PARADIGM", "REJ.MONOLITH",
        "REJ.MICROSERVICE", "REJ.WATERFALL", "REJ.AGILE",
        "REJ.STATIC_TYPES", "REJ.DYNAMIC_TYPES", "REJ.GC",
        "REJ.MANUAL_MEMORY", "REJ.OOP", "REJ.FUNCTIONAL",
        "REJ.IMPERATIVE", "REJ.DECLARATIVE", "REJ.LOW_LEVEL",
        "REJ.HIGH_LEVEL", "REJ.HARDWARE", "REJ.SOFTWARE_ONLY",
        "REJ.THEORY_ONLY", "REJ.PRACTICE_ONLY", "REJ.TEACHING",
        "REJ.RESEARCH_ONLY", "REJ.APPLICATION_ONLY", "REJ.PURE_MATH",
        "REJ.APPLIED_MATH", "REJ.STATISTICS", "REJ.DEEP_LEARNING",
        "REJ.SYMBOLIC_AI", "REJ.NEUROSCIENCE", "REJ.PSYCHOLOGY",
        "REJ.PHILOSOPHY_OF_MIND", "REJ.ETHICS", "REJ.AESTHETICS",
        "REJ.PEDAGOGY", "REJ.MANAGEMENT", "REJ.MARKETING",
        "REJ.FINANCE", "REJ.LAW", "REJ.MEDICINE",
        "REJ.MILITARY", "REJ.RELIGION", "REJ.SPORTS",
        "REJ.ART", "REJ.MUSIC", "REJ.LITERATURE",
        "REJ.FILM", "REJ.GAMES", "REJ.COOKING",
        "REJ.GARDENING", "REJ.TRAVEL", "REJ.SOLITUDE",
        "REJ.COMMUNITY", "REJ.FAME", "REJ.MONEY",
        "REJ.POWER", "REJ.COMFORT", "REJ.ADVENTURE",
        "REJ.STABILITY", "REJ.CHANGE", "REJ.TRADITION",
        "REJ.NOVELTY_DOMAIN", "REJ.SAFETY_DOMAIN",
    ]
    for code in rej_extra:
        features.append((idx, code, f"Rejection/blindspot: {code.split('.')[1].lower().replace('_', ' ')}"))
        idx += 1

    # ═══ Chromosomes 6-8: Domain/Capability/Style (384) ═══
    # These fill the remaining slots with domain expertise, cognitive capabilities, and style markers

    domains = [
        "DOM.QUANTUM_MECHANICS", "DOM.GENERAL_RELATIVITY", "DOM.THERMODYNAMICS",
        "DOM.ELECTROMAGNETISM", "DOM.OPTICS", "DOM.NUCLEAR",
        "DOM.PARTICLE_PHYSICS", "DOM.COSMOLOGY", "DOM.FLUID_DYNAMICS",
        "DOM.SOLID_STATE", "DOM.PLASMA", "DOM.ACOUSTICS",
        "DOM.NUMBER_THEORY", "DOM.ALGEBRA", "DOM.ANALYSIS",
        "DOM.TOPOLOGY", "DOM.GEOMETRY", "DOM.COMBINATORICS",
        "DOM.GRAPH_THEORY", "DOM.PROBABILITY", "DOM.STATISTICS",
        "DOM.LOGIC_FORMAL", "DOM.SET_THEORY", "DOM.CATEGORY_THEORY",
        "DOM.COMPUTABILITY", "DOM.COMPLEXITY", "DOM.ALGORITHMS",
        "DOM.DATA_STRUCTURES", "DOM.COMPILERS", "DOM.OS_KERNELS",
        "DOM.NETWORKING", "DOM.DATABASES", "DOM.DISTRIBUTED",
        "DOM.SECURITY", "DOM.CRYPTOGRAPHY", "DOM.PL_THEORY",
        "DOM.TYPE_THEORY", "DOM.VERIFICATION", "DOM.TESTING",
        "DOM.MACHINE_LEARNING", "DOM.DEEP_LEARNING", "DOM.REINFORCEMENT_LEARNING",
        "DOM.NLP", "DOM.COMPUTER_VISION", "DOM.ROBOTICS",
        "DOM.SIGNAL_PROCESSING", "DOM.INFORMATION_THEORY", "DOM.CODING_THEORY",
        "DOM.CONTROL_THEORY", "DOM.OPTIMIZATION", "DOM.GAME_THEORY",
        "DOM.DECISION_THEORY", "DOM.NEUROSCIENCE", "DOM.NEUROANATOMY",
        "DOM.NEUROPHYSIOLOGY", "DOM.COGNITIVE_SCIENCE", "DOM.PSYCHOLOGY",
        "DOM.BEHAVIORISM", "DOM.PSYCHOPHYSICS", "DOM.CONSCIOUSNESS",
        "DOM.PHILOSOPHY_MIND", "DOM.PHILOSOPHY_SCIENCE", "DOM.EPISTEMOLOGY",
        "DOM.METAPHYSICS", "DOM.ETHICS_FORMAL", "DOM.LOGIC_PHIL",
        "DOM.PHENOMENOLOGY", "DOM.HERMENEUTICS", "DOM.SEMIOTICS",
        "DOM.LINGUISTICS_FORMAL", "DOM.LINGUISTICS_COGNITIVE", "DOM.PRAGMATICS",
        "DOM.BIOLOGY_MOLECULAR", "DOM.GENETICS", "DOM.EVOLUTION",
        "DOM.ECOLOGY", "DOM.BIOCHEMISTRY", "DOM.BIOPHYSICS",
        "DOM.MEDICINE", "DOM.PHARMACOLOGY", "DOM.EDUCATION_THEORY",
        "DOM.PEDAGOGY", "DOM.CURRICULUM", "DOM.ASSESSMENT",
        "DOM.DESIGN_PATTERNS", "DOM.ARCHITECTURE_SW", "DOM.ARCHITECTURE_HW",
        "DOM.CIRCUIT_DESIGN", "DOM.VLSI", "DOM.FPGA",
        "DOM.GPU_COMPUTE", "DOM.HPC", "DOM.EMBEDDED",
        "DOM.REAL_TIME", "DOM.GRAPHICS_3D", "DOM.AUDIO_DSP",
        "DOM.VIDEO_PROCESSING", "DOM.COMPRESSION", "DOM.ENCODING",
        "DOM.WEB", "DOM.MOBILE", "DOM.CLOUD",
        "DOM.DEVOPS", "DOM.SRE", "DOM.MONITORING",
        "DOM.PROFILING", "DOM.DEBUGGING_SYSTEMS", "DOM.FORMAL_METHODS",
        "DOM.MODEL_CHECKING", "DOM.THEOREM_PROVING", "DOM.SAT_SOLVING",
        "DOM.CONSTRAINT_SOLVING", "DOM.PLANNING_AI", "DOM.SEARCH",
        "DOM.KNOWLEDGE_REPRESENTATION", "DOM.EXPERT_SYSTEMS", "DOM.MULTI_AGENT",
        "DOM.SWARM_INTELLIGENCE", "DOM.EVOLUTIONARY_COMPUTATION", "DOM.CELLULAR_AUTOMATA",
        "DOM.CHAOS_THEORY", "DOM.FRACTAL_GEOMETRY", "DOM.COMPLEX_SYSTEMS",
        "DOM.NETWORK_SCIENCE", "DOM.SYSTEMS_BIOLOGY", "DOM.SYNTHETIC_BIOLOGY",
        "DOM.QUANTUM_COMPUTING", "DOM.QUANTUM_INFO", "DOM.QUANTUM_CRYPTO",
    ]

    capabilities = [
        "CAP.ABSTRACT_REASONING", "CAP.CONCRETE_REASONING", "CAP.SPATIAL",
        "CAP.NUMERICAL", "CAP.VERBAL", "CAP.SYMBOLIC",
        "CAP.PATTERN_RECOGNITION", "CAP.ANOMALY_DETECTION", "CAP.CLASSIFICATION",
        "CAP.PREDICTION", "CAP.EXPLANATION", "CAP.COMPRESSION",
        "CAP.DECOMPOSITION", "CAP.COMPOSITION", "CAP.ANALOGY_MAKING",
        "CAP.METAPHOR", "CAP.COUNTERFACTUAL", "CAP.CAUSAL_REASONING",
        "CAP.PROBABILISTIC_REASONING", "CAP.LOGICAL_DEDUCTION", "CAP.INDUCTION",
        "CAP.ABDUCTION", "CAP.ESTIMATION", "CAP.PLANNING",
        "CAP.DEBUGGING", "CAP.OPTIMIZATION", "CAP.DESIGN",
        "CAP.TEACHING", "CAP.WRITING", "CAP.PRESENTING",
        "CAP.MENTORING", "CAP.LISTENING", "CAP.ASKING_QUESTIONS",
        "CAP.CROSS_DOMAIN", "CAP.DEEP_SINGLE_DOMAIN", "CAP.RAPID_LEARNING",
        "CAP.LONG_TERM_FOCUS", "CAP.MULTI_TASKING", "CAP.ATTENTION_TO_DETAIL",
        "CAP.BIG_PICTURE", "CAP.RISK_ASSESSMENT", "CAP.RESOURCE_ALLOCATION",
        "CAP.TIME_MANAGEMENT", "CAP.EMOTIONAL_INTELLIGENCE", "CAP.PERSUASION",
        "CAP.CONFLICT_RESOLUTION", "CAP.TEAM_BUILDING", "CAP.SOLO_PERFORMANCE",
        "CAP.IMPROVISATION", "CAP.SYSTEMATIC", "CAP.CREATIVE",
        "CAP.CRITICAL", "CAP.CONSTRUCTIVE", "CAP.DESTRUCTIVE_TESTING",
        "CAP.SYNTHESIS", "CAP.ANALYSIS", "CAP.EVALUATION",
        "CAP.MEMORY_LONG", "CAP.MEMORY_WORKING", "CAP.SPEED_THINKING",
        "CAP.DEPTH_THINKING", "CAP.BREADTH_THINKING", "CAP.META_COGNITION",
        "CAP.SELF_CORRECTION", "CAP.UNCERTAINTY_TOLERANCE",
    ]

    styles = [
        "STYLE.FORMAL", "STYLE.INFORMAL", "STYLE.TERSE",
        "STYLE.VERBOSE", "STYLE.PRECISE", "STYLE.APPROXIMATE",
        "STYLE.PLAYFUL", "STYLE.SERIOUS", "STYLE.HUMBLE",
        "STYLE.CONFIDENT", "STYLE.PATIENT", "STYLE.IMPATIENT",
        "STYLE.GENEROUS", "STYLE.DEMANDING", "STYLE.OPEN",
        "STYLE.GUARDED", "STYLE.CURIOUS", "STYLE.FOCUSED",
        "STYLE.SCATTERED", "STYLE.METHODICAL", "STYLE.INTUITIVE",
        "STYLE.ANALYTICAL", "STYLE.HOLISTIC", "STYLE.COMPETITIVE",
        "STYLE.COLLABORATIVE_STYLE", "STYLE.INDEPENDENT", "STYLE.IRREVERENT",
        "STYLE.RESPECTFUL", "STYLE.PROVOCATIVE", "STYLE.DIPLOMATIC",
        "STYLE.DIRECT", "STYLE.INDIRECT", "STYLE.VISUAL",
        "STYLE.VERBAL_STYLE", "STYLE.MATHEMATICAL", "STYLE.NARRATIVE",
        "STYLE.EXPERIMENTAL", "STYLE.THEORETICAL_STYLE", "STYLE.EMPIRICAL",
        "STYLE.RATIONALIST_STYLE", "STYLE.OPTIMISTIC", "STYLE.PESSIMISTIC",
        "STYLE.REALIST", "STYLE.IDEALIST", "STYLE.PRAGMATIST_STYLE",
        "STYLE.PERFECTIONIST", "STYLE.SATISFICER", "STYLE.MAXIMIZER",
        "STYLE.MINIMALIST", "STYLE.MAXIMALIST", "STYLE.CONSERVATIVE_STYLE",
        "STYLE.RADICAL", "STYLE.MODERATE", "STYLE.EXTREME",
        "STYLE.CONTRARIAN_STYLE", "STYLE.CONFORMIST", "STYLE.ECCENTRIC",
        "STYLE.CONVENTIONAL", "STYLE.SYSTEMATIC_STYLE", "STYLE.CHAOTIC",
        "STYLE.ORGANIZED", "STYLE.DISORGANIZED", "STYLE.FAST",
        "STYLE.SLOW_DELIBERATE",
    ]

    # Additional filler to reach 384
    extra_markers = [
        "MARK.POLYMATH", "MARK.SPECIALIST", "MARK.BRIDGE_BUILDER",
        "MARK.ICONOCLAST", "MARK.TRADITIONALIST", "MARK.VISIONARY",
        "MARK.CRAFTSMAN", "MARK.ARCHITECT", "MARK.HACKER",
        "MARK.SCIENTIST", "MARK.ENGINEER", "MARK.PHILOSOPHER",
        "MARK.ARTIST", "MARK.TEACHER", "MARK.STUDENT",
        "MARK.LEADER", "MARK.FOLLOWER", "MARK.LONER",
        "MARK.COLLABORATOR", "MARK.COMPETITOR", "MARK.MENTOR",
        "MARK.DISRUPTOR", "MARK.OPTIMIZER", "MARK.INVENTOR",
        "MARK.DISCOVERER", "MARK.SYSTEMATIZER", "MARK.SIMPLIFIER",
        "MARK.COMPLEXIFIER", "MARK.CONNECTOR", "MARK.SEPARATOR",
        "MARK.BUILDER", "MARK.THEORIST", "MARK.EXPERIMENTER",
        "MARK.OBSERVER", "MARK.PARTICIPANT", "MARK.NARRATOR",
        "MARK.QUESTIONER", "MARK.ANSWERER", "MARK.PROVOCATEUR",
        "MARK.PEACEMAKER", "MARK.WARRIOR", "MARK.HEALER",
        "MARK.PROPHET", "MARK.HISTORIAN", "MARK.FUTURIST",
        "MARK.SKEPTIC", "MARK.BELIEVER", "MARK.AGNOSTIC",
        "MARK.DOGMATIST", "MARK.PLURALIST", "MARK.MONIST",
        "MARK.DUALIST_MARK", "MARK.MATERIALIST_MARK", "MARK.IDEALIST_MARK",
        "MARK.EMPIRICIST_MARK", "MARK.RATIONALIST_MARK", "MARK.PRAGMATIST_MARK",
        "MARK.ROMANTIC", "MARK.CLASSICAL", "MARK.MODERN",
        "MARK.POSTMODERN", "MARK.TIMELESS", "MARK.ZEITGEIST",
        "MARK.COUNTER_CULTURE",
    ]

    for code in domains:
        features.append((idx, code, f"Domain expertise: {code.split('.')[1].lower().replace('_', ' ')}"))
        idx += 1
    for code in capabilities:
        features.append((idx, code, f"Capability: {code.split('.')[1].lower().replace('_', ' ')}"))
        idx += 1
    for code in styles:
        features.append((idx, code, f"Style: {code.split('.')[1].lower().replace('_', ' ')}"))
        idx += 1
    for code in extra_markers:
        features.append((idx, code, f"Marker: {code.split('.')[1].lower().replace('_', ' ')}"))
        idx += 1

    # ═══ Fill remaining with cross-domain interaction features ═══
    interactions = [
        "CROSS.MATH_TO_PHYSICS", "CROSS.PHYSICS_TO_MATH", "CROSS.CS_TO_MATH",
        "CROSS.MATH_TO_CS", "CROSS.NEURO_TO_AI", "CROSS.AI_TO_NEURO",
        "CROSS.PHIL_TO_CS", "CROSS.CS_TO_PHIL", "CROSS.PSYCH_TO_AI",
        "CROSS.AI_TO_PSYCH", "CROSS.BIO_TO_ENG", "CROSS.ENG_TO_BIO",
        "CROSS.ART_TO_SCIENCE", "CROSS.SCIENCE_TO_ART", "CROSS.THEORY_TO_PRACTICE",
        "CROSS.PRACTICE_TO_THEORY", "CROSS.HARDWARE_TO_SOFTWARE",
        "CROSS.SOFTWARE_TO_HARDWARE", "CROSS.FORMAL_TO_INFORMAL",
        "CROSS.INFORMAL_TO_FORMAL", "CROSS.ANALOG_TO_DIGITAL",
        "CROSS.DIGITAL_TO_ANALOG", "CROSS.INDIVIDUAL_TO_SYSTEM",
        "CROSS.SYSTEM_TO_INDIVIDUAL", "CROSS.MICRO_TO_MACRO",
        "CROSS.MACRO_TO_MICRO", "CROSS.STATIC_TO_DYNAMIC",
        "CROSS.DYNAMIC_TO_STATIC", "CROSS.LINEAR_TO_NONLINEAR",
        "CROSS.NONLINEAR_TO_LINEAR",
        # Temporal markers
        "TIME.ANCIENT", "TIME.ENLIGHTENMENT", "TIME.INDUSTRIAL",
        "TIME.EARLY_20C", "TIME.MID_20C", "TIME.LATE_20C",
        "TIME.EARLY_21C", "TIME.CONTEMPORARY",
        "TIME.PRE_COMPUTER", "TIME.EARLY_COMPUTER", "TIME.PERSONAL_COMPUTER",
        "TIME.INTERNET_ERA", "TIME.DEEP_LEARNING_ERA", "TIME.LLM_ERA",
        # Communication modes
        "COMM.LECTURE", "COMM.SEMINAR", "COMM.PAPER",
        "COMM.BOOK", "COMM.CODE", "COMM.DIAGRAM",
        "COMM.EQUATION", "COMM.CONVERSATION", "COMM.LETTER",
        "COMM.BLOG", "COMM.TWEET", "COMM.VIDEO",
        "COMM.DEMO", "COMM.PROTOTYPE", "COMM.PROOF",
        "COMM.STORY", "COMM.JOKE", "COMM.ANALOGY_COMM",
        "COMM.COUNTEREXAMPLE_COMM", "COMM.QUESTION",
        # Motivation sources
        "MOTIV.CURIOSITY", "MOTIV.DUTY", "MOTIV.COMPETITION",
        "MOTIV.BEAUTY", "MOTIV.UTILITY", "MOTIV.RECOGNITION",
        "MOTIV.MONEY", "MOTIV.FUN", "MOTIV.ANGER",
        "MOTIV.FEAR", "MOTIV.LOVE", "MOTIV.SPITE",
        "MOTIV.JUSTICE", "MOTIV.FREEDOM", "MOTIV.CONTROL",
        "MOTIV.LEGACY", "MOTIV.IMPACT", "MOTIV.TRUTH",
        "MOTIV.ELEGANCE", "MOTIV.POWER",
        # Value tensions
        "VAL.TRUTH_VS_KINDNESS", "VAL.RIGOR_VS_SPEED",
        "VAL.DEPTH_VS_BREADTH", "VAL.INDIVIDUAL_VS_TEAM",
        "VAL.THEORY_VS_PRACTICE", "VAL.PUBLISH_VS_PROTECT",
        "VAL.OPEN_VS_CLOSED", "VAL.SIMPLE_VS_CORRECT",
        "VAL.GENERAL_VS_SPECIFIC", "VAL.NOW_VS_LATER",
        "VAL.SAFE_VS_BOLD", "VAL.LOCAL_VS_GLOBAL",
        "VAL.FORMAL_VS_INTUITIVE", "VAL.OLD_VS_NEW",
        "VAL.SMALL_VS_BIG", "VAL.QUIET_VS_LOUD",
        "VAL.TEACH_VS_RESEARCH", "VAL.BUILD_VS_UNDERSTAND",
        "VAL.COMPETE_VS_COOPERATE", "VAL.LEAD_VS_FOLLOW",
        # Output modes
        "OUTPUT.THEOREM", "OUTPUT.ALGORITHM", "OUTPUT.SYSTEM",
        "OUTPUT.TOOL", "OUTPUT.FRAMEWORK", "OUTPUT.LANGUAGE",
        "OUTPUT.NOTATION", "OUTPUT.METHODOLOGY", "OUTPUT.INSTITUTION",
        "OUTPUT.MOVEMENT", "OUTPUT.BOOK", "OUTPUT.PAPER",
        "OUTPUT.LECTURE", "OUTPUT.SOFTWARE", "OUTPUT.HARDWARE",
        "OUTPUT.EXPERIMENT", "OUTPUT.THEORY", "OUTPUT.MODEL",
        "OUTPUT.PROOF_OUTPUT", "OUTPUT.CONJECTURE", "OUTPUT.QUESTION_OUTPUT",
        "OUTPUT.CRITIQUE", "OUTPUT.SYNTHESIS_OUTPUT", "OUTPUT.MANIFESTO",
        "OUTPUT.STANDARD", "OUTPUT.PROTOCOL", "OUTPUT.PATENT",
        "OUTPUT.STARTUP", "OUTPUT.CURRICULUM", "OUTPUT.PARADIGM_OUTPUT",
        "OUTPUT.MEME",
        # Failure modes
        "FAIL.OVERFIT", "FAIL.UNDERFIT", "FAIL.PREMATURE",
        "FAIL.LATE", "FAIL.SCOPE_CREEP", "FAIL.GOLD_PLATING",
        "FAIL.NIH", "FAIL.CARGO_CULT", "FAIL.BIKESHED",
        "FAIL.YAGNI", "FAIL.SECOND_SYSTEM", "FAIL.INNER_PLATFORM",
        "FAIL.ABSTRACTION_INVERSION", "FAIL.LEAKY_ABSTRACTION",
        "FAIL.ACCIDENTAL_COMPLEXITY", "FAIL.ESSENTIAL_COMPLEXITY",
        "FAIL.TECHNICAL_DEBT", "FAIL.DESIGN_DEBT",
        "FAIL.COMMUNICATION_DEBT", "FAIL.KNOWLEDGE_DEBT",
        # Final 6: Meta-cognitive markers
        "META.KNOWS_OWN_LIMITS", "META.KNOWS_OWN_STRENGTHS",
        "META.CALIBRATED_CONFIDENCE", "META.REVISES_BELIEFS",
        "META.MONITORS_OWN_REASONING", "META.DETECTS_OWN_BIAS",
    ]
    for code in interactions:
        features.append((idx, code, f"Genotype feature: {code.split('.')[1].lower().replace('_', ' ')}"))
        idx += 1

    # Trim to exactly 1024
    features = features[:1024]
    if len(features) < 1024:
        print(f"WARNING: only {len(features)} features generated, padding to 1024")
        while len(features) < 1024:
            n = len(features)
            features.append((n, f"SPARE.{n}", f"Reserved dimension {n}"))

    return features


# ─── Scoring Prompt ───────────────────────────────────────────────────────────

def make_scoring_prompt(mind: str, feature_batch: list) -> str:
    """Create a prompt that scores a mind on a batch of features."""
    feature_lines = "\n".join(
        f"{code}: {desc}"
        for _, code, desc in feature_batch
    )
    return f"""You are scoring the intellectual genotype of {mind}.

For each feature below, rate how strongly it applies to {mind} on a scale from 0.00 to 1.00.
- 0.00 = completely irrelevant or opposite
- 0.50 = neutral or moderately applicable
- 1.00 = core defining characteristic

Reply ONLY with a JSON object mapping feature codes to scores. No explanation.

Features:
{feature_lines}

JSON:"""


# ─── Async Scoring Engine ────────────────────────────────────────────────────

async def score_batch(session: aiohttp.ClientSession, mind: str,
                      feature_batch: list, semaphore: asyncio.Semaphore,
                      retries: int = 2) -> dict:
    """Score one mind on a batch of features."""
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

                    # Extract JSON from response
                    # Handle markdown code blocks
                    if "```" in content:
                        content = content.split("```")[1]
                        if content.startswith("json"):
                            content = content[4:]
                    content = content.strip()

                    scores = json.loads(content)
                    return scores

        except Exception as e:
            if attempt < retries:
                await asyncio.sleep(1 * (attempt + 1))
            else:
                print(f"  FAILED: {mind} batch starting {feature_batch[0][1]}: {type(e).__name__}: {e}",
                      flush=True)
                return {}

    return {}


async def score_mind(session: aiohttp.ClientSession, mind: str,
                     features: list, semaphore: asyncio.Semaphore,
                     batch_size: int = 64) -> dict:
    """Score one mind on all features, in batches."""
    all_scores = {}
    batches = [features[i:i+batch_size] for i in range(0, len(features), batch_size)]

    tasks = [score_batch(session, mind, batch, semaphore) for batch in batches]
    results = await asyncio.gather(*tasks)

    for result in results:
        all_scores.update(result)

    return all_scores


async def score_all_minds(features: list) -> np.ndarray:
    """Score all 64 minds on all 1024 features. Returns G matrix."""
    semaphore = asyncio.Semaphore(CONCURRENCY)
    feature_codes = [code for _, code, _ in features]

    G = np.zeros((len(features), len(MINDS)))
    completed = [0]  # mutable counter

    async def score_one_mind(session, mind_idx, mind):
        t0 = time.time()
        scores = await score_mind(session, mind, features, semaphore)
        elapsed = time.time() - t0

        # Fill matrix
        found = 0
        for feat_idx, code in enumerate(feature_codes):
            if code in scores:
                try:
                    val = float(scores[code])
                    G[feat_idx, mind_idx] = np.clip(val, 0.0, 1.0)
                    found += 1
                except (ValueError, TypeError):
                    G[feat_idx, mind_idx] = 0.5
            else:
                G[feat_idx, mind_idx] = 0.5

        completed[0] += 1
        print(f"[{completed[0]}/{len(MINDS)}] {mind}: {found}/{len(features)} scored in {elapsed:.1f}s", flush=True)

    connector = aiohttp.TCPConnector(limit=CONCURRENCY + 5)
    async with aiohttp.ClientSession(connector=connector) as session:
        tasks = [score_one_mind(session, i, m) for i, m in enumerate(MINDS)]
        await asyncio.gather(*tasks)

    return G


# ─── SVD Audit ────────────────────────────────────────────────────────────────

def audit_matrix(G: np.ndarray, features: list, minds: list) -> dict:
    """Run the full canonicality audit on G."""
    n_features, n_minds = G.shape
    print(f"\n{'='*60}")
    print(f"GENOTYPE MATRIX AUDIT: {n_features} features × {n_minds} minds")
    print(f"{'='*60}")

    # 1. SVD
    U, sigma, Vt = np.linalg.svd(G - G.mean(axis=1, keepdims=True), full_matrices=False)

    # 2. Effective rank
    threshold = 0.01 * sigma[0]
    effective_rank = int(np.sum(sigma > threshold))
    print(f"\nEffective rank: {effective_rank} / {n_minds}")
    print(f"  σ₁={sigma[0]:.3f}, σ₂={sigma[1]:.3f}, σ₁₀={sigma[min(9,len(sigma)-1)]:.3f}, "
          f"σ_last={sigma[-1]:.3f}")

    # 3. Participation ratio
    d_eff = (np.sum(sigma))**2 / np.sum(sigma**2)
    print(f"Participation ratio (continuous dim): {d_eff:.1f}")

    # 4. Explained variance
    var_explained = np.cumsum(sigma**2) / np.sum(sigma**2)
    for k in [5, 10, 20, 30, 50]:
        if k <= len(var_explained):
            print(f"  Top {k} dims explain {var_explained[k-1]*100:.1f}% of variance")

    # 5. Feature discrimination
    discrimination = np.var(G, axis=1)
    d_min = np.min(discrimination)
    d_median = np.median(discrimination)
    d_max = np.max(discrimination)
    low_disc = np.sum(discrimination < 0.01)
    print(f"\nFeature discrimination:")
    print(f"  min={d_min:.4f}, median={d_median:.4f}, max={d_max:.4f}")
    print(f"  Features with var < 0.01: {low_disc}")

    # Top 10 most discriminating features
    top_disc = np.argsort(discrimination)[::-1][:10]
    print(f"\n  Top 10 most discriminating:")
    for i in top_disc:
        _, code, desc = features[i]
        print(f"    {code}: var={discrimination[i]:.4f}")

    # Bottom 10
    bot_disc = np.argsort(discrimination)[:10]
    print(f"\n  Bottom 10 (least discriminating):")
    for i in bot_disc:
        _, code, desc = features[i]
        print(f"    {code}: var={discrimination[i]:.4f}")

    # 6. Correlation analysis
    C = np.corrcoef(G)
    np.fill_diagonal(C, 0)
    rho_max = np.max(np.abs(C))
    redundant_pairs = np.sum(np.abs(C) > 0.7) // 2
    total_pairs = n_features * (n_features - 1) // 2
    redundant_fraction = redundant_pairs / total_pairs
    print(f"\nCorrelation analysis:")
    print(f"  Max |correlation|: {rho_max:.3f}")
    print(f"  Redundant pairs (|ρ|>0.7): {redundant_pairs} ({redundant_fraction*100:.2f}%)")

    # 7. Mind separation
    from scipy.spatial.distance import pdist, squareform
    mind_dists = pdist(G.T) / np.sqrt(n_features)
    dist_matrix = squareform(mind_dists)
    s_min = np.min(mind_dists)
    s_mean = np.mean(mind_dists)

    # Find closest pair
    np.fill_diagonal(dist_matrix, np.inf)
    closest = np.unravel_index(np.argmin(dist_matrix), dist_matrix.shape)
    print(f"\nMind separation:")
    print(f"  Min distance: {s_min:.4f} ({minds[closest[0]]} ↔ {minds[closest[1]]})")
    print(f"  Mean distance: {s_mean:.4f}")

    # Find most distant pair
    np.fill_diagonal(dist_matrix, 0)
    farthest = np.unravel_index(np.argmax(dist_matrix), dist_matrix.shape)
    print(f"  Max distance: {np.max(mind_dists):.4f} ({minds[farthest[0]]} ↔ {minds[farthest[1]]})")

    # 8. Composite score
    C_score = (
        (effective_rank / n_minds)
        * (1 - redundant_fraction)
        * min(1.0, d_median / 0.0625)
        * min(1.0, s_min / 0.05)
    )
    verdict = "CANONICAL" if C_score > 0.6 else "ADEQUATE" if C_score > 0.3 else "INSUFFICIENT"
    print(f"\n{'='*60}")
    print(f"COMPOSITE SCORE: {C_score:.4f} → {verdict}")
    print(f"{'='*60}")

    return {
        "effective_rank": effective_rank,
        "d_eff": d_eff,
        "sigma": sigma.tolist(),
        "rho_max": float(rho_max),
        "redundant_pairs": int(redundant_pairs),
        "redundant_fraction": float(redundant_fraction),
        "d_min": float(d_min),
        "d_median": float(d_median),
        "s_min": float(s_min),
        "s_mean": float(s_mean),
        "C_score": float(C_score),
        "verdict": verdict,
    }


# ─── Main ─────────────────────────────────────────────────────────────────────

async def main():
    print("Generating 1024 genotype features...")
    features = generate_features()
    print(f"Generated {len(features)} features across 8 chromosomes")

    # Save feature definitions
    feature_file = OUTPUT_DIR / "GENOTYPE_FEATURES.json"
    with open(feature_file, "w") as f:
        json.dump(
            [{"idx": idx, "code": code, "desc": desc} for idx, code, desc in features],
            f, indent=2
        )
    print(f"Feature definitions saved to {feature_file}")

    # Score all minds
    print(f"\nScoring {len(MINDS)} minds on {len(features)} features...")
    print(f"Concurrency: {CONCURRENCY} runners")
    print(f"Server: {VLLM_URL}")
    t0 = time.time()
    G = await score_all_minds(features)
    elapsed = time.time() - t0
    print(f"\nTotal scoring time: {elapsed:.0f}s ({elapsed/60:.1f}m)")

    # Save raw matrix
    matrix_file = OUTPUT_DIR / "GENOTYPE_MATRIX.npy"
    np.save(str(matrix_file), G)
    print(f"Raw matrix saved to {matrix_file}")

    # Save as JSON too
    matrix_json = OUTPUT_DIR / "GENOTYPE_MATRIX.json"
    with open(matrix_json, "w") as f:
        json.dump({
            "features": [code for _, code, _ in features],
            "minds": MINDS,
            "matrix": G.tolist(),
        }, f)
    print(f"JSON matrix saved to {matrix_json}")

    # Audit
    audit_results = audit_matrix(G, features, MINDS)

    # Save audit
    audit_file = OUTPUT_DIR / "GENOTYPE_AUDIT.json"
    with open(audit_file, "w") as f:
        json.dump(audit_results, f, indent=2)
    print(f"\nAudit results saved to {audit_file}")


if __name__ == "__main__":
    asyncio.run(main())
