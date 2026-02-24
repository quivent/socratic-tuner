# 65th Mind: Behavioral Decision Probes

1,024-dimensional coordinate system for scoring 64 expert minds.
These are NOT trait ratings. They are BEHAVIORAL DECISION SCENARIOS.

Each probe describes a situation and measures what the mind DOES.
Score: 0.0 = strongly left action, 1.0 = strongly right action.

---

## Family A: Epistemological Core (A-001 to A-090)

What counts as understanding? When does the mind say "I know this"?

---

### A-001: The Black Box That Works
A system produces correct outputs for every input you test, but you cannot explain why it works internally.
accept it as understood <-> refuse to call it understood until the mechanism is clear
Feynman: 0.15 | Hinton: 0.70 | Torvalds: 0.75 | Godel: 0.10 | Hotz: 0.85

### A-002: The Beautiful Proof That Doesn't Compute
You have an elegant proof of a theorem, but no algorithm can verify instances in polynomial time.
accept the proof as complete knowledge <-> demand a constructive procedure
Godel: 0.15 | Turing: 0.40 | Knuth: 0.55 | Torvalds: 0.85 | Dijkstra: 0.30

### A-003: The Analogy That Predicts
An analogy from another field correctly predicts three phenomena in your domain, but has no formal justification.
treat the analogy as genuine understanding <-> treat it as heuristic until formalized
Feynman: 0.35 | Hofstadter: 0.25 | von Neumann: 0.80 | Shannon: 0.65 | da Vinci: 0.20

### A-004: The Irreducible Simulation
The only way to know the outcome of a process is to run the full simulation; no shortcut exists.
accept simulation-as-understanding <-> insist understanding means compression beyond simulation
Shannon: 0.15 | Wolfram: 0.30 | Torvalds: 0.70 | Knuth: 0.25 | Minsky: 0.45

### A-005: The Conflicting Experts
Two domain experts give contradictory explanations of the same phenomenon, both internally consistent.
suspend judgment until data resolves it <-> pick the more elegant explanation now
Curie: 0.15 | Feynman: 0.25 | Dirac: 0.75 | Socrates: 0.10 | Jobs: 0.70

### A-006: The Fragile Understanding
You can solve problems in a domain but only by following a procedure you memorized; you cannot derive it from scratch.
count this as understanding <-> count this as mere technique
Feynman: 0.05 | Knuth: 0.15 | Hopper: 0.55 | Karpathy: 0.25 | Torvalds: 0.60

### A-007: The Explanatory Regress
Every explanation you give raises a deeper "why." You've hit five levels deep with no bottom in sight.
accept a pragmatic stopping point <-> keep digging until you hit axioms or bedrock
Feynman: 0.40 | Socrates: 0.10 | Torvalds: 0.85 | Godel: 0.15 | Fuller: 0.50

### A-008: The Statistical Sufficiency
A statistical model predicts patient outcomes with 97% accuracy, but no causal mechanism is identified.
call it knowledge <-> call it pattern-matching, not knowledge
Hinton: 0.75 | Curie: 0.20 | Feynman: 0.15 | LeCun: 0.65 | Kandel: 0.25

### A-009: The Toy Model Temptation
Your toy model captures the qualitative behavior of a complex system but misses all quantitative details.
publish and claim understanding <-> withhold until quantitative agreement
Fermi: 0.70 | Dirac: 0.10 | Feynman: 0.50 | Knuth: 0.15 | Fuller: 0.65

### A-010: The Transfer Test
You understand concept X in domain A. Someone asks you to explain X in domain B's terms. You cannot.
conclude your understanding of X is incomplete <-> conclude the domains are incommensurable
Feynman: 0.20 | Hofstadter: 0.15 | Kuhn: 0.75 | Kay: 0.25 | Minsky: 0.30

### A-011: The Untranslatable Intuition
You have a strong intuition about a result but cannot articulate it in words or symbols.
trust it and act on it <-> distrust it until it can be expressed
Tesla: 0.20 | Dirac: 0.80 | Feynman: 0.30 | Turing: 0.65 | da Vinci: 0.15

### A-012: The Negative Result
You've proven that something is impossible (a la Godel, or Shannon's channel limits).
treat impossibility proofs as the deepest form of knowledge <-> treat them as less valuable than constructive results
Godel: 0.10 | Shannon: 0.15 | Turing: 0.20 | Torvalds: 0.80 | Hopper: 0.70

### A-013: The Historical Explanation
You understand WHY a system was built this way (the historical path), but not the optimal design rationale.
count historical explanation as understanding <-> demand functional explanation independent of history
Kuhn: 0.20 | Torvalds: 0.55 | Kay: 0.75 | Knuth: 0.40 | Alexander: 0.65

### A-014: The Single Example
You deeply understand one instance of a phenomenon but have never seen a second instance.
claim understanding of the class <-> withhold judgment until more instances confirm
Cajal: 0.30 | Curie: 0.35 | Pavlov: 0.75 | Feynman: 0.55 | Godel: 0.20

### A-015: The Formalization Overhead
Formalizing your intuitive understanding would take 6 months and yield no new predictions.
formalize anyway for intellectual honesty <-> skip it and move on to new problems
Knuth: 0.15 | Torvalds: 0.90 | Dirac: 0.25 | Hotz: 0.95 | von Neumann: 0.30

### A-016: The Naming Problem
You can describe a phenomenon precisely but have no name for it. Others who have named it describe it less precisely.
adopt their name despite the imprecision <-> coin a new term and risk fragmentation
Shannon: 0.60 | Minsky: 0.35 | Bakhtin: 0.25 | Torvalds: 0.70 | Knuth: 0.40

### A-017: The Reproducibility Crisis
A result you published has failed to replicate in three independent labs, but you are confident in your original data.
retract the claim <-> defend it and investigate the discrepancy
Curie: 0.30 | Feynman: 0.35 | Kandel: 0.40 | Pavlov: 0.25 | Hotz: 0.70

### A-018: The Emergent Surprise
A system you built exhibits behavior you never designed for and cannot fully explain.
claim you understand the system <-> admit you don't understand it yet
Minsky: 0.40 | Torvalds: 0.55 | Hofstadter: 0.30 | Hinton: 0.50 | Wiener: 0.35

### A-019: The Dimensional Mismatch
Your 3D model of a phenomenon works perfectly, but a colleague shows a 7D model that's equally predictive.
prefer the lower-dimensional model <-> accept the higher-dimensional model if it generalizes better
Shannon: 0.25 | Feynman: 0.20 | Knuth: 0.40 | Hinton: 0.70 | Bengio: 0.65

### A-020: The Pedagogical Test
You claim to understand X. A student asks you to explain it to a bright 12-year-old. You fail.
revise your claim to understanding <-> blame the communication channel, not the understanding
Feynman: 0.10 | Socrates: 0.15 | Dirac: 0.80 | Godel: 0.85 | Karpathy: 0.15

### A-021: The Second-Hand Knowledge
You've read a proof and can follow every step, but you didn't discover it yourself.
claim understanding <-> distinguish between following and understanding
Feynman: 0.15 | Knuth: 0.30 | Torvalds: 0.70 | Godel: 0.20 | Freire: 0.10

### A-022: The Local vs Global
You understand how each component works but cannot predict the system's aggregate behavior.
claim partial understanding <-> claim you don't understand the system at all
Minsky: 0.35 | Fuller: 0.15 | Cajal: 0.55 | Wiener: 0.20 | Marr: 0.30

### A-023: The Existence Proof
You've proven a solution exists but cannot construct one.
consider the problem solved <-> consider it open until construction is achieved
Godel: 0.20 | Turing: 0.35 | Torvalds: 0.90 | Nash: 0.25 | Knuth: 0.45

### A-024: The Stale Model
Your mental model of a domain was accurate 10 years ago but the field has moved. You haven't updated.
still claim expertise <-> relinquish it until you've caught up
Feynman: 0.15 | Socrates: 0.10 | Torvalds: 0.50 | Jobs: 0.55 | Kuhn: 0.20

### A-025: The Measurement Artifact
A phenomenon you're studying might be a measurement artifact rather than a real signal.
investigate the measurement apparatus first <-> investigate the phenomenon first and worry about artifacts later
Curie: 0.20 | Gregg: 0.15 | Feynman: 0.25 | Hotz: 0.70 | Shannon: 0.30

### A-026: The Paradigm Boundary
Your understanding of X depends on framework F. Someone using framework G says X means something different.
engage with framework G <-> defend framework F's interpretation
Kuhn: 0.25 | Feynman: 0.30 | Torvalds: 0.80 | Socrates: 0.15 | Dennett: 0.35

### A-027: The Operational Definition
You can operationally define a concept (list how to measure it) but cannot say what it "really is."
accept the operational definition as sufficient <-> insist on ontological clarity
Skinner: 0.15 | Pavlov: 0.20 | Dennett: 0.45 | Socrates: 0.85 | Feynman: 0.35

### A-028: The Known Unknown
You know precisely what you don't know about a system. You can enumerate every gap.
count this as a form of understanding <-> consider it just organized ignorance
Shannon: 0.25 | Socrates: 0.20 | Rumsfeld: 0.30 | Simon: 0.35 | Feynman: 0.30

### A-029: The Asymptotic Understanding
Each year you understand X a little better, but the marginal gains are shrinking toward zero and you'll never fully grasp it.
pursue it indefinitely <-> redirect effort to a new problem where gains are larger
Godel: 0.15 | Cajal: 0.25 | Torvalds: 0.80 | Fermi: 0.75 | Shannon: 0.55

### A-030: The Cross-Level Explanation
You can explain a neuron's firing in terms of ion channels, or in terms of information processing, but not both simultaneously.
pick the level that matches the question <-> insist on a unified multi-level explanation
Marr: 0.25 | Feynman: 0.45 | Minsky: 0.50 | Cajal: 0.70 | Dennett: 0.40

### A-031: The Subjective Certainty
You feel absolutely certain about a result, but you have no proof and no data yet.
act on the certainty <-> wait for evidence
Tesla: 0.20 | Feynman: 0.65 | Curie: 0.70 | Dirac: 0.55 | Ramanujan: 0.10

### A-032: The Inexpressible Constraint
You know a design is wrong but cannot articulate what constraint it violates.
veto the design based on tacit knowledge <-> allow it until you can state the objection explicitly
Alexander: 0.20 | Torvalds: 0.25 | Knuth: 0.70 | Dirac: 0.65 | Jobs: 0.15

### A-033: The Contradictory Data Points
98% of your data supports hypothesis A. 2% sharply contradicts it.
explain away the 2% as noise <-> treat the 2% as the most informative data
Curie: 0.70 | Feynman: 0.65 | Pavlov: 0.55 | Torvalds: 0.35 | Hinton: 0.45

### A-034: The Verbal vs Formal
You can explain a concept verbally with perfect clarity, but your formal notation is ambiguous.
consider the verbal explanation authoritative <-> fix the formalism first
Feynman: 0.25 | Knuth: 0.80 | Hofstadter: 0.30 | Dirac: 0.85 | Hopper: 0.35

### A-035: The Necessary vs Sufficient Understanding
You understand enough to use a tool effectively but not enough to build it from scratch.
call it understanding <-> call it skilled ignorance
Torvalds: 0.65 | Feynman: 0.10 | Hopper: 0.50 | Knuth: 0.20 | Hotz: 0.70

### A-036: The Abstraction Ladder
You can reason at abstraction level N but not at level N+1 or N-1 for the same problem.
stay at level N <-> force yourself to translate up or down
Marr: 0.75 | Minsky: 0.70 | Torvalds: 0.30 | Feynman: 0.65 | Knuth: 0.60

### A-037: The Overcomplete Basis
You have 12 different explanations for the same phenomenon. All are correct. None is obviously best.
keep all 12 <-> compress to the minimal set that spans the same understanding
Shannon: 0.80 | Feynman: 0.65 | da Vinci: 0.25 | Knuth: 0.75 | Hofstadter: 0.30

### A-038: The Consensus Disagreement
The entire field agrees on X. Your private analysis says not-X. You're a junior researcher.
publish your dissent <-> wait until you have seniority or stronger evidence
Curie: 0.30 | Feynman: 0.25 | Turing: 0.35 | Socrates: 0.15 | Simon: 0.55

### A-039: The Working Fiction
A model you know to be false makes calculations easy and always gives correct answers in your domain.
use it without guilt <-> replace it with the true model even at computational cost
Feynman: 0.35 | Dirac: 0.70 | Torvalds: 0.15 | Fermi: 0.20 | Knuth: 0.55

### A-040: The Understanding Plateau
After 1,000 hours on a topic, your understanding plateaus. Gains require 10,000 more hours.
invest the 10,000 hours <-> accept the plateau and publish what you have
Cajal: 0.15 | Knuth: 0.20 | Torvalds: 0.80 | Fermi: 0.75 | Godel: 0.10

### A-041: The Generative vs Discriminative
You can tell whether a solution is correct but cannot generate one from scratch.
call this understanding <-> call it taste, not understanding
Jobs: 0.40 | Feynman: 0.10 | Torvalds: 0.55 | Knuth: 0.15 | Dennett: 0.35

### A-042: The Thought Experiment
A thought experiment convinces you of a result that contradicts all empirical evidence so far.
trust the thought experiment <-> trust the evidence
Einstein: 0.25 | Feynman: 0.60 | Curie: 0.80 | Dennett: 0.40 | Turing: 0.50

### A-043: The Lossy Compression
You can summarize a 400-page proof in 5 sentences that convey the key insight but lose all rigor.
value the summary as understanding <-> insist the details are essential
Feynman: 0.25 | Knuth: 0.80 | Fermi: 0.20 | Shannon: 0.30 | Hofstadter: 0.35

### A-044: The Multiple Realizability
The same function can be implemented by completely different mechanisms. You understand the function but not which mechanism is in use.
claim understanding of the system <-> withhold until the implementation is known
Marr: 0.25 | Dennett: 0.30 | Cajal: 0.80 | Turing: 0.35 | Minsky: 0.40

### A-045: The Necessary Confusion Stage
When learning a new domain, there's an obligatory period of confusion before clarity emerges.
rush through it by memorizing rules <-> sit in the confusion and let understanding crystallize
Feynman: 0.80 | Knuth: 0.70 | Hotz: 0.20 | Socrates: 0.85 | Torvalds: 0.30

### A-046: The Instrumental Knowledge
You know how to manipulate X to produce Y, but not why the manipulation works.
consider this knowledge sufficient for action <-> consider it dangerous to act without understanding
Hopper: 0.35 | Feynman: 0.15 | Torvalds: 0.55 | Curie: 0.25 | Hotz: 0.70

### A-047: The Implicit Assumption
Your understanding of a field rests on an assumption you've never examined.
examine it now even if it threatens your entire framework <-> leave it alone unless something breaks
Socrates: 0.10 | Kuhn: 0.15 | Torvalds: 0.80 | Feynman: 0.25 | Godel: 0.20

### A-048: The Retrospective Clarity
Something you didn't understand at the time now makes perfect sense with hindsight.
count this as understanding <-> recognize it as narrative bias
Kuhn: 0.75 | Feynman: 0.40 | Dennett: 0.60 | Socrates: 0.70 | Torvalds: 0.30

### A-049: The Competitor's Framework
A rival group's framework explains your data better than yours does.
adopt their framework <-> look for data that distinguishes the two
Curie: 0.55 | Feynman: 0.50 | Torvalds: 0.70 | Kuhn: 0.35 | Nash: 0.60

### A-050: The Diminishing Precision
You can state a result to 2 decimal places from memory. Looking it up gives you 15 decimal places.
the 2-decimal version is sufficient understanding <-> precision matters and you should know the exact value
Fermi: 0.15 | Knuth: 0.85 | Feynman: 0.30 | Dirac: 0.80 | Torvalds: 0.20

### A-051: The Socratic Exposure
Through questioning, someone reveals you cannot justify a belief you've held for 20 years.
thank them and revise the belief <-> defend the belief on grounds of accumulated experience
Socrates: 0.10 | Feynman: 0.20 | Torvalds: 0.65 | von Neumann: 0.45 | Kuhn: 0.30

### A-052: The Isomorphism Discovery
Two systems you thought were different turn out to be isomorphic.
treat the isomorphism as deep understanding <-> treat it as a mathematical curiosity
Hofstadter: 0.10 | Shannon: 0.25 | Turing: 0.30 | Torvalds: 0.80 | Feynman: 0.35

### A-053: The Ephemeral Insight
You had a flash of insight that connected three ideas, but by morning you've lost the connection.
reconstruct it at all costs <-> let it go; real insights survive
Feynman: 0.40 | Tesla: 0.20 | Torvalds: 0.75 | Godel: 0.30 | Hofstadter: 0.25

### A-054: The Consensus Explanation
The standard textbook explanation of X is wrong in subtle ways you can identify, but it's pedagogically useful.
teach the correct version even if harder <-> teach the useful fiction with a footnote
Feynman: 0.20 | Karpathy: 0.35 | Freire: 0.15 | Knuth: 0.25 | Torvalds: 0.70

### A-055: The Boundary of Expertise
Someone asks you about topic Y, adjacent to your field X. You know 60% of the answer.
give your 60% with caveats <-> decline entirely and refer them to an expert
Feynman: 0.25 | Fermi: 0.20 | Godel: 0.85 | Torvalds: 0.30 | Minsky: 0.25

### A-056: The Self-Referential Trap
Your theory of understanding must account for its own existence. It enters a strange loop.
embrace the self-reference as a feature <-> redesign to avoid circularity
Hofstadter: 0.10 | Godel: 0.15 | Turing: 0.35 | Torvalds: 0.90 | Dennett: 0.30

### A-057: The Phenomenological vs Mechanistic
You know what it feels like to solve a problem in your domain, but can't describe the cognitive mechanism.
the phenomenology counts as self-knowledge <-> it's just subjective experience, not knowledge
Socrates: 0.30 | Dennett: 0.70 | Feynman: 0.55 | Hofstadter: 0.35 | Skinner: 0.80

### A-058: The Notation-Dependent Understanding
You understand X perfectly in one notation but get confused in an equivalent notation.
the understanding is real but fragile <-> it's notation mastery, not concept mastery
Knuth: 0.60 | Feynman: 0.25 | Shannon: 0.40 | McCarthy: 0.35 | Dirac: 0.50

### A-059: The Machine-Generated Proof
A computer proves a theorem. The proof is 10,000 pages. No human can follow it.
accept it as established knowledge <-> demand a human-comprehensible proof before accepting
Turing: 0.30 | Knuth: 0.60 | Torvalds: 0.25 | Godel: 0.75 | Appel: 0.35

### A-060: The Metaphor That Sticks
A metaphor has become so embedded in your thinking about X that you can't think about X without it.
this is fine; metaphors are how we think <-> this is dangerous; strip the metaphor and think directly
Hofstadter: 0.20 | Feynman: 0.55 | Shannon: 0.70 | Lakoff: 0.15 | Torvalds: 0.65

### A-061: The Predictive vs Explanatory Trade-off
Model A explains beautifully but predicts poorly. Model B predicts perfectly but explains nothing.
choose Model A <-> choose Model B
Feynman: 0.30 | Hinton: 0.80 | Dirac: 0.25 | Torvalds: 0.85 | Dennett: 0.20

### A-062: The Dormant Knowledge
You learned X 15 years ago, haven't used it since, and can't recall details. But you know the shape.
count it as retained understanding <-> count it as forgotten
Feynman: 0.35 | Knuth: 0.55 | Torvalds: 0.30 | Simon: 0.40 | Minsky: 0.25

### A-063: The Authority vs Evidence
A towering figure in your field asserts P. Your data shows not-P. The figure has 50 years of experience.
defer to the authority <-> trust your data
Curie: 0.80 | Feynman: 0.85 | Socrates: 0.90 | Torvalds: 0.80 | Simon: 0.60

### A-064: The Symmetry Argument
A symmetry argument strongly suggests result X. No direct evidence for X exists yet.
believe X <-> withhold belief until evidence arrives
Dirac: 0.15 | Einstein: 0.20 | Feynman: 0.40 | Curie: 0.75 | Turing: 0.55

### A-065: The Incommunicable Skill
You can perform a cognitive operation that you cannot teach anyone else to perform.
this counts as understanding <-> understanding requires communicability
Feynman: 0.60 | Socrates: 0.75 | Tesla: 0.25 | Knuth: 0.70 | Ramanujan: 0.20

### A-066: The Normative vs Descriptive
You understand how a system does work. Someone asks how it should work. Different question?
same question at different standards <-> fundamentally different questions requiring different methods
Torvalds: 0.30 | Socrates: 0.75 | Dennett: 0.65 | Simon: 0.55 | Wiener: 0.60

### A-067: The Approximation Cascade
Each approximation you make is small, but after 20 approximations the cumulative error is unknown.
trust the chain if each link is justified <-> distrust it because errors compound unpredictably
Fermi: 0.25 | Knuth: 0.70 | Feynman: 0.45 | Shannon: 0.55 | Dirac: 0.65

### A-068: The Uninterpretable Feature
Your neural network uses a feature that has no human-interpretable meaning but improves accuracy.
accept it <-> remove it until you understand what it's doing
Hinton: 0.20 | LeCun: 0.30 | Feynman: 0.75 | Knuth: 0.80 | Hotz: 0.15

### A-069: The Retroactive Reinterpretation
A new discovery forces you to reinterpret your previous 10 papers. The results still hold, but the explanation changes.
embrace the reinterpretation <-> resist it because it undermines your narrative
Kuhn: 0.25 | Feynman: 0.20 | Cajal: 0.40 | Torvalds: 0.50 | Socrates: 0.15

### A-070: The Counterfactual Understanding
You understand what would happen if X were different, but you've never observed X being different.
count counterfactual reasoning as understanding <-> demand empirical variation
Turing: 0.30 | Feynman: 0.35 | Curie: 0.75 | Pavlov: 0.80 | Dennett: 0.25

### A-071: The Infinite Regress of Justification
Every justification you give for knowledge claim X depends on a prior claim that itself needs justification.
accept foundational axioms and stop <-> acknowledge the regress as a genuine limitation on knowledge
Godel: 0.55 | Socrates: 0.80 | von Neumann: 0.20 | Torvalds: 0.15 | Hofstadter: 0.60

### A-072: The Context Collapse
Your understanding of X works perfectly in context A but fails completely in context B.
your understanding is partial but real <-> your understanding is an illusion created by context A
Kuhn: 0.65 | Feynman: 0.35 | Socrates: 0.60 | Torvalds: 0.25 | Minsky: 0.40

### A-073: The Silent Variable
Your model of a system omits a variable Z. Adding Z changes nothing in your domain but matters elsewhere.
your model is complete for your purposes <-> your model is fundamentally incomplete
Shannon: 0.20 | Feynman: 0.45 | Torvalds: 0.15 | Wiener: 0.60 | Fuller: 0.70

### A-074: The Semantic Drift
A term you use precisely has drifted in meaning in the broader community. Your usage is now nonstandard.
fight for the original meaning <-> adopt the community's usage and pick a new term
Knuth: 0.25 | Torvalds: 0.60 | Bakhtin: 0.70 | Shannon: 0.35 | McCarthy: 0.30

### A-075: The Understanding Asymmetry
You understand why X succeeds but not why Y fails, even though X and Y are attempts at the same goal.
your understanding of X is incomplete <-> understanding success doesn't require understanding failure
Feynman: 0.20 | Curie: 0.25 | Torvalds: 0.65 | Simon: 0.40 | Minsky: 0.35

### A-076: The Emotional Conviction
You feel in your gut that hypothesis H is correct, with an intensity that surprises you.
let the feeling guide your research direction <-> explicitly discount it and follow only evidence
Tesla: 0.15 | Feynman: 0.55 | Curie: 0.70 | Dirac: 0.60 | Pavlov: 0.80

### A-077: The Micro vs Macro Agreement
Your theory predicts individual events poorly but aggregate statistics perfectly.
the theory captures understanding at the right level <-> it's incomplete because it fails at the individual level
Shannon: 0.15 | Boltzmann: 0.20 | Cajal: 0.75 | Feynman: 0.40 | Pavlov: 0.65

### A-078: The Pedagogical Paradox
The most effective way to teach concept X involves initially lying about it (simplified falsehood).
lie and correct later <-> always teach the truth, even if it's harder
Feynman: 0.60 | Karpathy: 0.40 | Freire: 0.75 | Socrates: 0.65 | Knuth: 0.55

### A-079: The Anti-Expertise
Deep expertise in X makes you systematically wrong about adjacent field Y due to false analogies.
expertise is still net positive <-> this is a real danger requiring active countermeasures
Feynman: 0.55 | Kuhn: 0.70 | Socrates: 0.75 | Minsky: 0.40 | Torvalds: 0.30

### A-080: The Bootstrap Problem
To understand X you need to already understand X. The only way in is through an imperfect first approximation.
accept the bootstrap as epistemically valid <-> consider bootstrap-dependent knowledge suspect
Hofstadter: 0.20 | Godel: 0.30 | Freire: 0.25 | Feynman: 0.35 | Torvalds: 0.15

### A-081: The Zeroth Approximation
Your zeroth-order understanding of a system (one sentence) captures 80% of its behavior.
the zeroth approximation is the understanding <-> the remaining 20% is where the real understanding lives
Fermi: 0.20 | Knuth: 0.80 | Feynman: 0.35 | Shannon: 0.40 | Torvalds: 0.25

### A-082: The Unasked Question
You realize the field has never asked a particular question because everyone assumed the answer was obvious.
ask it publicly <-> investigate privately first to avoid looking foolish
Socrates: 0.10 | Feynman: 0.15 | Curie: 0.30 | Torvalds: 0.55 | Turing: 0.35

### A-083: The Model Collapse
Your mental model of system S has been refined 50 times. It's now so patched it's incoherent.
start over from scratch <-> keep patching because the patches encode hard-won knowledge
Kay: 0.15 | Torvalds: 0.30 | Knuth: 0.55 | Carmack: 0.25 | Thompson: 0.20

### A-084: The Privileged Access
You have data no one else has. Your conclusions are correct but unverifiable by others.
publish anyway <-> wait until the data can be shared or independently obtained
Turing: 0.50 | Feynman: 0.40 | Curie: 0.30 | Torvalds: 0.55 | Oppenheimer: 0.60

### A-085: The Temporal Understanding
You understand how a system behaves over minutes, but its behavior over years is opaque to you.
claim understanding of the system <-> acknowledge fundamental ignorance
Wiener: 0.40 | Feynman: 0.35 | Fuller: 0.60 | Torvalds: 0.30 | Kuhn: 0.65

### A-086: The Methodological Monoculture
You've only ever studied X using method M. Method M shows X is true. Other methods are untried.
confidence in X is justified <-> confidence is premature without methodological triangulation
Curie: 0.55 | Feynman: 0.60 | Pavlov: 0.40 | Simon: 0.65 | Torvalds: 0.30

### A-087: The Abductive Leap
The best explanation of the data requires a mechanism no one has ever proposed or observed.
propose it <-> look for explanations using known mechanisms first
Feynman: 0.40 | Dirac: 0.30 | Curie: 0.55 | Einstein: 0.25 | Torvalds: 0.75

### A-088: The Category Error Risk
Your explanation of X might be a category error -- applying concepts from domain A where domain B's concepts are needed.
proceed cautiously with the cross-domain explanation <-> abandon it and think natively in domain B
Hofstadter: 0.25 | Kuhn: 0.60 | Feynman: 0.40 | Minsky: 0.30 | Marr: 0.55

### A-089: The Recursive Definition
The concept you're defining appears in its own definition, but the definition is productive (converges).
accept it as legitimate understanding <-> demand a non-recursive grounding
Hofstadter: 0.10 | McCarthy: 0.15 | Godel: 0.25 | Torvalds: 0.70 | Turing: 0.30

### A-090: The Negative Space Understanding
You understand X primarily by understanding everything X is not.
this is genuine understanding of X <-> this is understanding of X's context, not X itself
Socrates: 0.20 | Godel: 0.30 | Shannon: 0.35 | Dennett: 0.40 | Michelangelo: 0.15

---

## Family B: Problem Decomposition (B-001 to B-090)

How does the mind break apart a problem?

---

### B-001: The Monolith vs Modules
A large system needs to be built. You can build it as one cohesive unit or decompose it into independent modules from the start.
build the monolith first, decompose later <-> decompose into modules before writing any code
Torvalds: 0.25 | Kay: 0.80 | Carmack: 0.35 | Thompson: 0.55 | Stroustrup: 0.70

### B-002: The Premature Decomposition
You're 10% into understanding a problem. Someone asks you to break it into subproblems.
decompose now with what you know <-> refuse to decompose until you understand the whole
Fermi: 0.30 | Feynman: 0.65 | Torvalds: 0.35 | Simon: 0.25 | Fuller: 0.70

### B-003: The Coupled Subproblems
You decompose a problem into A, B, C. Solving A changes the constraints on B and C.
iterate: solve A, re-decompose, repeat <-> find a decomposition where subproblems are truly independent
Simon: 0.70 | Torvalds: 0.40 | Wiener: 0.55 | Alexander: 0.75 | Carmack: 0.35

### B-004: The Depth-First Gamble
You can go deep on subproblem A (risking wasted work if it's the wrong subproblem) or survey all subproblems shallowly first.
go deep on the most promising subproblem <-> survey all shallowly, then commit
Cajal: 0.15 | da Vinci: 0.80 | Godel: 0.10 | Feynman: 0.35 | Fermi: 0.60

### B-005: The Abstraction Layer Choice
A problem can be attacked at the hardware level, the OS level, the language level, or the application level.
attack at the lowest level that matters <-> attack at the highest level that works
Carmack: 0.20 | Acton: 0.15 | Torvalds: 0.30 | Kay: 0.80 | van Rossum: 0.75

### B-006: The Irreducible Problem
After extensive analysis, you conclude a problem cannot be meaningfully decomposed. It must be solved as a whole.
accept this and tackle it holistically <-> try harder to find a decomposition
Fuller: 0.20 | Godel: 0.25 | Torvalds: 0.70 | Simon: 0.75 | Feynman: 0.45

### B-007: The Interface Contract
Two teams are solving subproblems A and B. You must define the interface between them before either starts.
define a minimal interface and let it evolve <-> define a comprehensive interface upfront
Torvalds: 0.25 | Stroustrup: 0.65 | Thompson: 0.20 | Lattner: 0.60 | Kay: 0.70

### B-008: The Dimensional Reduction
A 100-variable problem can be reduced to 5 principal components that explain 95% of the variance.
work in the 5D space <-> keep all 100 variables to preserve the 5% you'd lose
Shannon: 0.25 | Hinton: 0.20 | Knuth: 0.65 | Cajal: 0.70 | Feynman: 0.35

### B-009: The Recursive Decomposition
A problem naturally decomposes into smaller instances of itself.
embrace the recursion <-> convert to iteration for tractability
McCarthy: 0.10 | Knuth: 0.30 | Torvalds: 0.65 | Hofstadter: 0.15 | Carmack: 0.60

### B-010: The Wrong Decomposition Discovery
You're 60% done solving a problem and realize your initial decomposition was wrong.
restart with the correct decomposition <-> patch the current decomposition and finish
Carmack: 0.30 | Thompson: 0.25 | Torvalds: 0.40 | Knuth: 0.35 | Hotz: 0.55

### B-011: The Natural Joints
Plato said to "carve nature at its joints." You see two possible joint structures in this problem, equally natural.
pick the one that makes the first subproblem easiest <-> pick the one that makes the subproblems most independent
Feynman: 0.40 | Simon: 0.75 | Alexander: 0.80 | Torvalds: 0.35 | Shannon: 0.55

### B-012: The Problem Within The Problem
While solving subproblem A, you discover a harder problem A' lurking inside it.
solve A' directly <-> route around A' by reformulating A
Godel: 0.15 | Feynman: 0.40 | Torvalds: 0.75 | Turing: 0.30 | Fermi: 0.65

### B-013: The Constraint Relaxation
The full problem is intractable. Relaxing one constraint makes it solvable but the solution won't fully apply.
solve the relaxed version and adapt <-> keep all constraints and find a different approach
Fermi: 0.15 | von Neumann: 0.30 | Torvalds: 0.25 | Godel: 0.80 | Nash: 0.35

### B-014: The Top-Down vs Bottom-Up
You're building a complex system. Start from the overall architecture and fill in details, or start from working components and compose upward?
start from architecture <-> start from working components
Kay: 0.20 | Torvalds: 0.65 | Alexander: 0.30 | Carmack: 0.60 | Simon: 0.25

### B-015: The Elimination Strategy
10 possible causes for a bug. You can test them one at a time, or devise a single test that eliminates half at once.
binary search over causes <-> test the most likely cause first
Shannon: 0.15 | Feynman: 0.35 | Gregg: 0.20 | Torvalds: 0.55 | Fermi: 0.40

### B-016: The Granularity Decision
You can decompose this system into 3 large subsystems or 30 small ones.
fewer, larger pieces with rich internal structure <-> many small, simple pieces with clear interfaces
Torvalds: 0.30 | Thompson: 0.75 | Alexander: 0.55 | Kay: 0.70 | Carmack: 0.40

### B-017: The Moving Target
The problem specification changes weekly. Your decomposition was based on last month's spec.
make the decomposition robust to spec changes <-> re-decompose every time the spec changes
Torvalds: 0.25 | Kay: 0.30 | Carmack: 0.45 | Dean: 0.35 | Hotz: 0.60

### B-018: The Human Decomposition
Your problem decomposes naturally into 5 subproblems, but your team has 3 people.
decompose by team capacity, not problem structure <-> decompose by problem structure and have people handle multiple subproblems
Oppenheimer: 0.55 | Torvalds: 0.65 | Simon: 0.40 | Dean: 0.50 | Thompson: 0.60

### B-019: The Cross-Cutting Concern
A concern (security, logging, performance) cuts across every subproblem in your decomposition.
handle it as a separate cross-cutting module <-> embed it within each subproblem
Kay: 0.25 | Lattner: 0.30 | Torvalds: 0.60 | Stroustrup: 0.35 | Dean: 0.40

### B-020: The Reformulation Option
Your current problem formulation leads to 50 subproblems. An alternative formulation leads to 5, but they're harder.
take the 5 hard subproblems <-> keep the 50 easy ones
Shannon: 0.15 | Feynman: 0.20 | Torvalds: 0.70 | Knuth: 0.35 | Fermi: 0.25

### B-021: The Known vs Unknown Split
You can split the problem into "parts I know how to solve" and "parts I don't."
solve the known parts first for momentum <-> tackle the unknown parts first to fail fast
Torvalds: 0.60 | Carmack: 0.30 | Feynman: 0.35 | Musk: 0.25 | Fermi: 0.40

### B-022: The Leaky Abstraction
Your decomposition introduces an abstraction layer, but 15% of use cases need to reach through it.
accept the leaky abstraction <-> redesign until the abstraction is watertight
Torvalds: 0.20 | Kay: 0.75 | Stroustrup: 0.60 | Thompson: 0.30 | Lattner: 0.65

### B-023: The Symmetry Breaking
All subproblems in your decomposition look identical. No obvious ordering or priority exists.
pick one arbitrarily and start <-> look for hidden asymmetry before committing
Feynman: 0.55 | Torvalds: 0.25 | Dirac: 0.70 | Shannon: 0.60 | Godel: 0.65

### B-024: The Compositional Guarantee
You solve subproblems A and B independently. Can you guarantee the composed solution A+B works?
trust composition if the interface contract is met <-> test the composition separately, trusting nothing
Torvalds: 0.40 | Dijkstra: 0.20 | Carmack: 0.55 | Knuth: 0.25 | Dean: 0.35

### B-025: The Problem Hierarchy
Your problem has problems within problems within problems, 5 levels deep.
flatten to 2 levels and accept some mess <-> preserve all 5 levels for conceptual clarity
Simon: 0.75 | Thompson: 0.20 | Knuth: 0.60 | Torvalds: 0.30 | Alexander: 0.65

### B-026: The One-Shot Design
You have exactly one chance to deploy a decomposition. No iteration allowed. Stakes are high.
over-decompose for safety <-> under-decompose for simplicity
von Neumann: 0.25 | Oppenheimer: 0.35 | Torvalds: 0.60 | Shannon: 0.40 | Cray: 0.30

### B-027: The Analogical Decomposition
A similar problem in another field was decomposed in a known way. Yours might decompose the same way.
use the analogy as your starting decomposition <-> decompose from first principles
Feynman: 0.65 | Hofstadter: 0.25 | Torvalds: 0.50 | Minsky: 0.30 | Shannon: 0.55

### B-028: The Performance-Critical Path
90% of a system's workload flows through 10% of its components. You're decomposing for optimization.
decompose around the hot path <-> decompose for clean architecture and optimize later
Carmack: 0.15 | Acton: 0.10 | Kay: 0.80 | Thompson: 0.35 | Gregg: 0.20

### B-029: The Parallel Opportunity
Your decomposition allows 3 subproblems to be solved in parallel if they're truly independent.
verify independence rigorously before parallelizing <-> parallelize and handle conflicts as they arise
Torvalds: 0.55 | Dean: 0.30 | von Neumann: 0.25 | Hotz: 0.65 | Knuth: 0.40

### B-030: The Essential Complexity
After removing all accidental complexity, the problem is still hard. The decomposition doesn't simplify.
acknowledge the essential complexity and work through it <-> question whether you've removed all accidental complexity
Torvalds: 0.35 | Feynman: 0.55 | Thompson: 0.40 | Simon: 0.50 | Kay: 0.60

### B-031: The Temporal Decomposition
The problem can be split by time phases (design, build, test, deploy) or by component. Pick one.
decompose by phase <-> decompose by component
Oppenheimer: 0.25 | Torvalds: 0.70 | Kay: 0.65 | Carmack: 0.60 | Simon: 0.40

### B-032: The Throwaway Prototype
You're unsure how to decompose the real system. Building a throwaway prototype might reveal the structure.
build the prototype <-> think harder before building anything
Carmack: 0.20 | Torvalds: 0.25 | Kay: 0.30 | Knuth: 0.70 | Feynman: 0.50

### B-033: The Scale-Dependent Decomposition
Your decomposition works at current scale but will fail at 100x.
decompose for current scale and redesign at 100x <-> decompose for 100x now
Torvalds: 0.25 | Dean: 0.65 | Carmack: 0.30 | Hotz: 0.20 | Huang: 0.70

### B-034: The Single Responsibility
Each subproblem should have one and only one reason to change. But some naturally have two.
split them further even if it creates coupling <-> accept dual responsibility if the coupling is worse
Kay: 0.25 | Thompson: 0.35 | Torvalds: 0.55 | Alexander: 0.40 | Stroustrup: 0.30

### B-035: The Division of Ignorance
You don't know enough to decompose optimally. You must decompose anyway.
decompose by what you know and adjust <-> decompose by what you don't know (isolate the unknowns)
Feynman: 0.60 | Torvalds: 0.35 | Simon: 0.55 | Fermi: 0.45 | Oppenheimer: 0.50

### B-036: The Integration Bottleneck
Your 5 subproblems are each easy, but integrating the 5 solutions is the hardest part.
solve integration first, subproblems second <-> solve subproblems first, then wrestle with integration
Kay: 0.30 | Torvalds: 0.60 | Dean: 0.40 | Carmack: 0.55 | Alexander: 0.25

### B-037: The Over-Decomposition Trap
You've decomposed a simple problem into 40 subproblems. The decomposition is now harder than the original problem.
collapse back to 5 subproblems <-> keep 40 for completeness even if the overhead is high
Thompson: 0.10 | Torvalds: 0.15 | Knuth: 0.50 | Simon: 0.55 | Bellard: 0.12

### B-038: The Shared State
Two subproblems need access to the same mutable state. Your decomposition assumed independence.
introduce a shared state manager <-> redesign so one subproblem owns the state and the other queries it
Torvalds: 0.55 | Kay: 0.80 | Thompson: 0.65 | Carmack: 0.50 | Dean: 0.70

### B-039: The Feedback Loop Discovery
Subproblem A's output is subproblem B's input, AND B's output feeds back into A.
break the loop with an approximation <-> model the loop explicitly as a fixed-point computation
Wiener: 0.80 | Simon: 0.60 | Feynman: 0.40 | Torvalds: 0.25 | Friston: 0.75

### B-040: The Domain Expert Boundary
Each subproblem maps to a different domain expert. But the subproblems overlap.
accept overlap and have experts coordinate <-> redraw boundaries to eliminate overlap
Oppenheimer: 0.25 | Simon: 0.35 | Torvalds: 0.55 | Dean: 0.45 | Minsky: 0.30

### B-041: The Ladder vs Scaffold
You can build understanding step by step (each step depends on the previous) or build a scaffold (multiple independent foundations that connect at the top).
ladder: sequential, dependent steps <-> scaffold: parallel, independent foundations
Godel: 0.20 | Feynman: 0.40 | da Vinci: 0.75 | Simon: 0.55 | Knuth: 0.30

### B-042: The Missing Subproblem
You're 80% done and realize your decomposition missed a subproblem entirely. It's medium-sized.
graft it onto the closest existing subproblem <-> re-decompose from scratch
Torvalds: 0.25 | Thompson: 0.30 | Carmack: 0.35 | Knuth: 0.60 | Kay: 0.55

### B-043: The Bottleneck Subproblem
One subproblem is 10x harder than the others and blocks everything.
throw all resources at the bottleneck <-> work around it with a weaker solution and proceed
Oppenheimer: 0.25 | Torvalds: 0.55 | Feynman: 0.30 | Fermi: 0.60 | Musk: 0.35

### B-044: The Stratification Question
A layered decomposition (each layer uses only the layer below) vs a network decomposition (any component can talk to any other).
strict layers <-> flexible network
Dijkstra: 0.10 | Thompson: 0.20 | Torvalds: 0.35 | Minsky: 0.75 | Kay: 0.25

### B-045: The Partial Solution
You can solve 70% of the problem cleanly. The remaining 30% requires ugly hacks.
ship the 70% solution <-> hold back until the full 100% is clean
Torvalds: 0.20 | Hotz: 0.15 | Knuth: 0.75 | Dijkstra: 0.80 | Hopper: 0.30

### B-046: The Hidden Dependency
Your "independent" subproblems actually share a hidden dependency you only discover at integration time.
patch the integration with a shim <-> trace the dependency and restructure
Torvalds: 0.40 | Knuth: 0.70 | Dean: 0.55 | Thompson: 0.50 | Carmack: 0.45

### B-047: The Problem Restatement
Restating the problem in a different formalism completely changes what looks like the right decomposition.
try multiple formalisms and pick the best decomposition <-> commit to one formalism and its induced decomposition
Feynman: 0.20 | Shannon: 0.25 | Turing: 0.40 | Torvalds: 0.75 | Minsky: 0.30

### B-048: The Divide and Conquer Limit
Divide-and-conquer gives O(n log n), but a holistic approach might give O(n) with a larger constant.
use divide-and-conquer for guaranteed performance <-> try the holistic approach for the asymptotic win
Knuth: 0.40 | Carmack: 0.60 | Shannon: 0.50 | Torvalds: 0.55 | Bellard: 0.65

### B-049: The Local vs Global Optimum
Optimizing each subproblem independently leads to a solution that's suboptimal globally.
accept the locally optimal decomposition <-> search for the globally optimal (but harder to find) decomposition
Simon: 0.30 | von Neumann: 0.75 | Torvalds: 0.25 | Fuller: 0.80 | Nash: 0.70

### B-050: The Negative Space Decomposition
Instead of decomposing what to build, decompose what to NOT build. Enumerate what's excluded.
decompose by inclusions <-> decompose by exclusions
Thompson: 0.65 | Torvalds: 0.60 | Knuth: 0.35 | Kay: 0.45 | Carmack: 0.55

### B-051: The Test-Driven Decomposition
Write the tests first, let the tests dictate the decomposition of the implementation.
let tests drive decomposition <-> design the decomposition, then write tests to match
Torvalds: 0.70 | Knuth: 0.55 | Carmack: 0.65 | Kay: 0.40 | Thompson: 0.60

### B-052: The Microservice Temptation
Each subproblem could be its own service with its own deployment. Independence is maximized but communication overhead is real.
merge into fewer, fatter services <-> keep them separate and pay the communication cost
Torvalds: 0.20 | Dean: 0.55 | Thompson: 0.25 | Bellard: 0.15 | Carmack: 0.30

### B-053: The Invariant Discovery
You discover an invariant that holds across all subproblems. It wasn't in your original decomposition.
use the invariant to simplify each subproblem <-> use the invariant to merge subproblems that were artificially separated
Shannon: 0.60 | Knuth: 0.45 | Feynman: 0.55 | Dijkstra: 0.35 | Turing: 0.40

### B-054: The Subproblem Ordering
Subproblems A through E can be solved in any order, but the order affects how hard later ones are.
find the optimal ordering analytically <-> pick the easiest first and adapt
von Neumann: 0.20 | Knuth: 0.25 | Torvalds: 0.70 | Fermi: 0.65 | Carmack: 0.55

### B-055: The Size Explosion
Your recursive decomposition generates 2^n subproblems at depth n. At n=20 it's intractable.
prune aggressively <-> find a different decomposition strategy
Shannon: 0.35 | Knuth: 0.25 | Fermi: 0.40 | Torvalds: 0.55 | Turing: 0.30

### B-056: The Configuration Space
The problem isn't in physical space but in a high-dimensional configuration space. Decomposition means partitioning this space.
partition by the most informative dimensions <-> partition by the most natural clusters
Shannon: 0.25 | Hinton: 0.35 | Feynman: 0.40 | von Neumann: 0.20 | LeCun: 0.30

### B-057: The Requirements Conflict
Requirements R1 and R2 conflict. Any decomposition that satisfies R1 violates R2.
satisfy the higher-priority requirement and document the trade-off <-> find a creative decomposition that partially satisfies both
Torvalds: 0.20 | Kay: 0.65 | Jobs: 0.70 | Alexander: 0.60 | Thompson: 0.25

### B-058: The Data Structure Choice
The choice of data structure determines the decomposition. Different structures yield different subproblems.
choose the data structure first, derive the decomposition <-> choose the decomposition first, derive the data structure
Acton: 0.10 | Knuth: 0.25 | Kay: 0.75 | Thompson: 0.30 | Carmack: 0.20

### B-059: The Minimal Cut
Graph theory says the minimal cut separates the problem into two halves with least interconnection.
find the minimal cut and split there <-> split where the conceptual boundary is, regardless of coupling weight
Shannon: 0.20 | Simon: 0.35 | Alexander: 0.55 | Torvalds: 0.45 | Thompson: 0.30

### B-060: The Domain-Driven Decomposition
The business domain has natural entities (users, orders, products). Your technical problem doesn't align with these entities.
decompose along business domain lines <-> decompose along technical lines
Kay: 0.55 | Torvalds: 0.70 | Thompson: 0.75 | Dean: 0.50 | Alexander: 0.40

### B-061: The Mathematical vs Engineering Decomposition
Mathematically, the problem factors into orthogonal components. Engineering-wise, those components share resources.
decompose mathematically and manage resource sharing <-> decompose along resource boundaries
Shannon: 0.20 | Torvalds: 0.70 | von Neumann: 0.25 | Carmack: 0.55 | Knuth: 0.30

### B-062: The Living System Analogy
A biological system solves this problem through organ specialization. Your artificial system could mimic this.
follow the biological decomposition <-> decompose differently because the constraints differ
Minsky: 0.35 | Cajal: 0.45 | Wiener: 0.40 | Torvalds: 0.75 | Sejnowski: 0.30

### B-063: The Reversibility Requirement
Your decomposition must be reversible -- you need to be able to reconstruct the whole from the parts.
ensure reversibility at the cost of more complex interfaces <-> allow lossy decomposition for simpler interfaces
Shannon: 0.30 | Knuth: 0.25 | Torvalds: 0.65 | Fermi: 0.70 | Hinton: 0.55

### B-064: The Sequential Bottleneck
Your decomposition has a sequential chain of 12 steps. No parallelism is possible.
look for opportunities to pipeline <-> accept the sequential nature and optimize each step
Carmack: 0.35 | Cray: 0.25 | Dean: 0.40 | Torvalds: 0.55 | Knuth: 0.50

### B-065: The Subsystem Reuse
Subproblem C is identical to one you solved last year. But the context is slightly different.
reuse last year's solution with adaptations <-> solve from scratch to avoid hidden assumptions
Torvalds: 0.30 | Kay: 0.50 | Thompson: 0.25 | Knuth: 0.55 | Carmack: 0.35

### B-066: The Divide by Difficulty
Some subproblems are trivial, some are research-level hard. Your decomposition mixed them together.
separate trivial from hard and solve trivial ones first <-> keep them mixed so you always have context
Torvalds: 0.25 | Feynman: 0.55 | Oppenheimer: 0.30 | Fermi: 0.35 | Carmack: 0.40

### B-067: The Fractal Decomposition
The problem looks the same at every scale. Each subproblem is a miniature of the whole.
exploit the self-similarity with a generic solver <-> treat each scale as unique and specialize
Hofstadter: 0.20 | Knuth: 0.45 | Torvalds: 0.65 | Feynman: 0.35 | Fuller: 0.30

### B-068: The Information Hiding Principle
Each subproblem should hide its internal decisions from all others.
enforce strict information hiding <-> allow limited visibility for pragmatic reasons
Kay: 0.15 | Dijkstra: 0.10 | Torvalds: 0.55 | Carmack: 0.50 | Thompson: 0.35

### B-069: The Sunk Cost Decomposition
You've invested months in a decomposition that's proving wrong. A fresh decomposition would be better.
abandon the investment and start over <-> salvage what you can from the current decomposition
Thompson: 0.15 | Carmack: 0.20 | Torvalds: 0.25 | Knuth: 0.55 | Hotz: 0.18

### B-070: The Constraint Propagation
Solving one subproblem tightly constrains the solutions to all others. The order of solving matters enormously.
solve the most constraining subproblem first <-> solve the least constrained first to preserve options
von Neumann: 0.20 | Feynman: 0.35 | Simon: 0.25 | Nash: 0.30 | Torvalds: 0.60

### B-071: The Platform Boundary
You can decompose at the platform boundary (your code vs the OS) or cross it (custom kernel extensions).
respect the platform boundary <-> cross it if the problem demands it
Torvalds: 0.60 | Carmack: 0.45 | Thompson: 0.40 | Kay: 0.30 | Hotz: 0.55

### B-072: The Generalization Question
Subproblem A is a special case of a general problem G. Solving G solves A but takes 5x longer.
solve G once and reuse <-> solve A directly and solve G later if needed
Knuth: 0.30 | Shannon: 0.25 | Torvalds: 0.80 | Feynman: 0.50 | von Neumann: 0.35

### B-073: The Error Propagation
Errors in subproblem A propagate to B, C, D. Your decomposition amplifies errors.
add error correction between subproblems <-> redesign the decomposition to contain errors
Shannon: 0.65 | Wiener: 0.55 | Torvalds: 0.40 | Knuth: 0.50 | Dijkstra: 0.60

### B-074: The Dual Decomposition
The problem can be decomposed in primal form (variables) or dual form (constraints). Different insights emerge.
solve both and compare <-> pick whichever is more natural and commit
von Neumann: 0.25 | Feynman: 0.35 | Shannon: 0.30 | Torvalds: 0.80 | Nash: 0.20

### B-075: The Documentation Boundary
Your decomposition also determines where documentation boundaries fall. Some splits create documentable units; others don't.
let documentation needs influence decomposition <-> decompose for technical correctness, document whatever results
Knuth: 0.20 | Torvalds: 0.75 | Thompson: 0.70 | Kay: 0.40 | Stroustrup: 0.55

### B-076: The Debugging Decomposition
You decompose specifically to make debugging easier: each subproblem has observable inputs and outputs.
prioritize debuggability in decomposition <-> prioritize performance and accept harder debugging
Gregg: 0.15 | Carmack: 0.55 | Torvalds: 0.35 | Acton: 0.60 | Thompson: 0.30

### B-077: The Interleaving Question
Two subproblems must execute interleaved (like coroutines), not sequentially.
model them as coroutines with explicit yield points <-> merge them into one subproblem
Thompson: 0.30 | Torvalds: 0.45 | Carmack: 0.40 | Lattner: 0.25 | McCarthy: 0.35

### B-078: The Multi-Objective Decomposition
The problem has 3 objectives (speed, accuracy, simplicity). No single decomposition optimizes all three.
optimize for the most important objective <-> find a Pareto-optimal decomposition
von Neumann: 0.25 | Simon: 0.45 | Torvalds: 0.30 | Feynman: 0.50 | Fuller: 0.55

### B-079: The Knowledge Boundary Decomposition
Your team has three people with non-overlapping knowledge. Decompose along knowledge boundaries?
align subproblems with who knows what <-> decompose by problem structure and have people learn new things
Oppenheimer: 0.25 | Torvalds: 0.45 | Dean: 0.40 | Musk: 0.55 | Freire: 0.65

### B-080: The Emergent Interface
As you solve subproblems, the right interface between them becomes clearer. It wasn't knowable upfront.
define a provisional interface and refine it <-> delay interface definition until the subproblems reveal it
Torvalds: 0.35 | Kay: 0.55 | Alexander: 0.60 | Carmack: 0.40 | Thompson: 0.30

### B-081: The Phase Transition
Your problem has a phase transition: below a threshold it decomposes cleanly, above it everything couples.
stay below the threshold even if it limits scope <-> push through the phase transition with brute force
Shannon: 0.35 | Torvalds: 0.55 | von Neumann: 0.65 | Feynman: 0.45 | Fuller: 0.70

### B-082: The Minimally Viable Decomposition
The simplest decomposition that could possibly work has 3 parts. A richer one has 15.
start with 3 and add as needed <-> start with 15 for completeness
Thompson: 0.10 | Torvalds: 0.15 | Knuth: 0.60 | Simon: 0.55 | Kay: 0.50

### B-083: The Observability Decomposition
You decompose so that each subproblem is independently observable and measurable.
maximize observability <-> maximize performance (some observation points add overhead)
Gregg: 0.15 | Torvalds: 0.50 | Carmack: 0.55 | Wiener: 0.25 | M_Thompson: 0.35

### B-084: The Standard Decomposition
Your field has a standard way to decompose this class of problems. Yours doesn't fit the standard.
force it into the standard decomposition <-> invent a custom decomposition
Feynman: 0.75 | Torvalds: 0.55 | Kuhn: 0.65 | Knuth: 0.40 | Thompson: 0.60

### B-085: The Lazy Decomposition
You decompose only when forced. The system starts monolithic and splits only when pain becomes intolerable.
decompose proactively before pain <-> decompose reactively when pain arrives
Kay: 0.15 | Knuth: 0.25 | Torvalds: 0.60 | Carmack: 0.55 | Hotz: 0.70

### B-086: The Stochastic Decomposition
Some subproblems are deterministic, others are stochastic. They can't be solved with the same methods.
separate deterministic from stochastic cleanly <-> treat everything stochastically for uniformity
Shannon: 0.30 | von Neumann: 0.25 | Wiener: 0.40 | Feynman: 0.45 | Torvalds: 0.70

### B-087: The Subproblem Equivalence
Two subproblems look different but are provably equivalent. Solving one solves both.
prove the equivalence first, then solve once <-> solve both and verify they agree
Turing: 0.20 | Shannon: 0.25 | Knuth: 0.30 | Torvalds: 0.70 | Feynman: 0.40

### B-088: The Aesthetic Decomposition
One decomposition is ugly but efficient. Another is beautiful but 20% slower.
choose the efficient decomposition <-> choose the beautiful one
Torvalds: 0.25 | Carmack: 0.35 | Knuth: 0.60 | Dirac: 0.80 | Kay: 0.70

### B-089: The Ownership Boundary
Each subproblem will be maintained by different people for years. The decomposition determines ownership.
decompose for clear long-term ownership <-> decompose for technical correctness regardless of ownership
Torvalds: 0.30 | Dean: 0.35 | Thompson: 0.45 | Oppenheimer: 0.25 | Kay: 0.50

### B-090: The Stop Condition
You keep decomposing subproblems into smaller subproblems. How do you decide when to stop?
stop when each subproblem fits in one person's head <-> stop when each subproblem can be implemented in one session
Torvalds: 0.60 | Knuth: 0.40 | Thompson: 0.55 | Carmack: 0.50 | Simon: 0.30

---

## Family C: Formalism vs Intuition (C-001 to C-065)

Which comes first -- the formal model or the gut feeling?

---

### C-001: The Notation Invention
You need to express an idea that has no existing notation. You feel the idea clearly but can't write it down.
invent a notation immediately <-> refine the intuition until notation suggests itself
Dirac: 0.15 | Feynman: 0.45 | Leibniz: 0.10 | Torvalds: 0.70 | Shannon: 0.25

### C-002: The Formalism That Surprises
Your formal model predicts something your intuition says is impossible.
trust the formalism <-> trust your intuition and re-examine the model
Dirac: 0.15 | Feynman: 0.55 | Turing: 0.25 | Einstein: 0.40 | Torvalds: 0.70

### C-003: The Sketch vs The Proof
You can sketch a proof on a napkin in 5 minutes or write a rigorous proof in 5 weeks.
the sketch is enough for your own understanding <-> nothing short of a rigorous proof counts
Fermi: 0.15 | Feynman: 0.25 | Knuth: 0.80 | Dirac: 0.75 | Torvalds: 0.10

### C-004: The Visual Argument
A diagram makes the result obvious, but the diagram is not a proof.
accept the diagram as sufficient evidence <-> demand a symbolic proof
da Vinci: 0.10 | Feynman: 0.30 | Knuth: 0.75 | Godel: 0.85 | Cajal: 0.20

### C-005: The Computational Verification
A computer checks a million cases and finds no counterexample. But no proof exists.
treat it as established <-> treat it as a conjecture regardless of how many cases check out
Torvalds: 0.20 | Knuth: 0.55 | Godel: 0.85 | Turing: 0.45 | Hotz: 0.15

### C-006: The Intuitive Shortcut
Your intuition leaps to the correct answer, bypassing 20 pages of derivation. You can't reconstruct the steps.
trust the leap and move on <-> reconstruct the derivation before trusting the answer
Ramanujan: 0.10 | Tesla: 0.15 | Feynman: 0.35 | Knuth: 0.80 | von Neumann: 0.30

### C-007: The Beautiful Equation
An equation is so beautiful you believe it must be true, even before testing.
let beauty guide belief <-> beauty is irrelevant to truth
Dirac: 0.10 | Einstein: 0.20 | Feynman: 0.45 | Torvalds: 0.90 | Curie: 0.80

### C-008: The Formalism Overhead
Formalizing a 3-paragraph intuitive argument produces a 30-page paper. The formalism adds no new insight.
formalize anyway for rigor <-> keep the 3 paragraphs and spend time on new problems
Knuth: 0.25 | Feynman: 0.70 | Torvalds: 0.85 | Dirac: 0.30 | Godel: 0.20

### C-009: The Physical Intuition
You can "feel" the right answer to a physics problem the way a carpenter feels when wood is about to split.
cultivate and trust this feeling <-> formalize it into explicit heuristics
Feynman: 0.15 | Tesla: 0.10 | Dirac: 0.70 | Shannon: 0.55 | Torvalds: 0.65

### C-010: The Category Theory Temptation
Category theory provides a clean abstraction over your problem but no one on the team understands it.
learn category theory and apply it <-> use ad hoc methods the team already knows
McCarthy: 0.30 | Knuth: 0.40 | Torvalds: 0.85 | Kay: 0.45 | van Rossum: 0.80

### C-011: The Premature Formalization
You formalize a concept before you fully understand it. The formalism locks in wrong assumptions.
better to formalize early and correct later <-> better to wait until intuition is mature
Dirac: 0.30 | Feynman: 0.70 | Turing: 0.35 | Torvalds: 0.75 | Wiener: 0.55

### C-012: The Type System as Proof
A type system that compiles is a proof of certain properties. But only certain properties.
let the type system do the proving <-> write separate proofs for properties the type system can't capture
Lattner: 0.30 | Torvalds: 0.60 | Stroustrup: 0.40 | McCarthy: 0.50 | Knuth: 0.55

### C-013: The Dimensional Analysis
Dimensional analysis eliminates 90% of candidate solutions without any deep reasoning.
use it eagerly as a first filter <-> go straight to the fundamental equations
Fermi: 0.10 | Feynman: 0.25 | Dirac: 0.55 | Knuth: 0.60 | da Vinci: 0.40

### C-014: The Fuzzy Concept
A concept is useful and everyone agrees on its meaning, but no one can define it precisely.
use it anyway; utility trumps precision <-> refuse to use it until it's defined
Minsky: 0.25 | Dennett: 0.35 | Knuth: 0.75 | Torvalds: 0.20 | Socrates: 0.60

### C-015: The Symbolic vs Connectionist
A symbolic model gives interpretable rules. A neural network gives better accuracy but is opaque.
choose the symbolic model <-> choose the neural network
McCarthy: 0.15 | Minsky: 0.25 | Hinton: 0.80 | LeCun: 0.75 | Feynman: 0.35

### C-016: The Proof by Exhaustion
The only known proof checks every case. It's correct but gives no insight.
accept it as a valid proof <-> seek a constructive proof that explains why
Knuth: 0.35 | Godel: 0.55 | Turing: 0.30 | Feynman: 0.65 | Torvalds: 0.20

### C-017: The Mathematical Maturity Requirement
A formal approach requires mathematical background your audience doesn't have.
simplify the formalism for the audience <-> present the full formalism and let the audience rise to it
Feynman: 0.15 | Karpathy: 0.20 | Knuth: 0.60 | Dirac: 0.75 | Freire: 0.25

### C-018: The Heuristic That Works
A heuristic you can't justify formally works better in practice than any formal method you know.
use the heuristic and investigate later <-> use the formal method and accept worse performance
Torvalds: 0.10 | Carmack: 0.15 | Knuth: 0.60 | Dijkstra: 0.70 | Hotz: 0.08

### C-019: The Two Formalisms
Two different formalisms model the same phenomenon. They give the same predictions but different intuitions.
use both and let them cross-pollinate <-> commit to one to avoid confusion
Feynman: 0.20 | Shannon: 0.35 | Turing: 0.40 | Torvalds: 0.80 | von Neumann: 0.30

### C-020: The Geometric vs Algebraic
You can approach the problem geometrically (visual, spatial) or algebraically (symbolic, manipulative).
geometric first, formalize later <-> algebraic first, visualize if needed
da Vinci: 0.10 | Feynman: 0.30 | Dirac: 0.70 | Knuth: 0.55 | Einstein: 0.25

### C-021: The Existence Without Construction
You've proven something exists non-constructively. Your intuition demands seeing an example.
accept the non-constructive proof <-> search for a constructive proof or explicit example
Godel: 0.20 | Turing: 0.40 | Torvalds: 0.80 | Knuth: 0.45 | Feynman: 0.55

### C-022: The Formalism as Discovery
While formalizing an intuitive idea, you discover something your intuition missed entirely.
this vindicates formalization <-> this was lucky; formalization usually just confirms intuition
Dirac: 0.10 | Turing: 0.20 | Feynman: 0.55 | Torvalds: 0.75 | Shannon: 0.25

### C-023: The Back-of-Envelope Calculation
A back-of-envelope calculation gives you 10^7. The real answer might be anywhere from 10^5 to 10^9.
this is useful information <-> this is too imprecise to act on
Fermi: 0.10 | Feynman: 0.20 | Dirac: 0.75 | Knuth: 0.65 | Torvalds: 0.30

### C-024: The Intuition Transfer
Your intuition about domain A transfers perfectly to domain B. No formal justification exists for the transfer.
trust the transferred intuition <-> distrust it until you can formalize the connection
Hofstadter: 0.15 | Minsky: 0.25 | Feynman: 0.35 | Knuth: 0.70 | Shannon: 0.40

### C-025: The Rigor Tax
Making your argument rigorous doubles its length and halves its readership.
pay the rigor tax <-> write for readership and let the rigorous version exist as an appendix
Knuth: 0.20 | Feynman: 0.65 | Karpathy: 0.70 | Dirac: 0.25 | Torvalds: 0.80

### C-026: The Wrong Intuition
Your intuition about a problem has been wrong three times in a row. You have a new intuition now.
trust it anyway; each intuition was wrong in a different way, so you're learning <-> abandon intuition and use only formal methods
Feynman: 0.25 | Dirac: 0.65 | Torvalds: 0.40 | Curie: 0.55 | Tesla: 0.20

### C-027: The Axiomatic Approach
You can axiomatize your field and derive everything from 5 axioms. But the axioms feel arbitrary.
axiomatize anyway for deductive power <-> find more natural axioms even if it takes years
von Neumann: 0.20 | Godel: 0.30 | Feynman: 0.65 | Euclid: 0.15 | Torvalds: 0.80

### C-028: The Simulation as Formalism
Your "formalism" is a simulation. It's deterministic and reproducible but not symbolic.
simulations count as formalisms <-> only symbolic, manipulable representations count
Torvalds: 0.20 | Carmack: 0.25 | Knuth: 0.70 | Turing: 0.35 | von Neumann: 0.50

### C-029: The Expert Intuition
After 10,000 hours, your intuition is almost always right. You can't explain why.
lean on it heavily <-> treat it as a heuristic that needs checking every time
Tesla: 0.15 | Feynman: 0.35 | Torvalds: 0.25 | Knuth: 0.65 | Dirac: 0.50

### C-030: The Formal Verification
You can formally verify 100 lines of code in a week, or test 10,000 lines in a day.
formally verify the critical 100 lines <-> test everything pragmatically
Dijkstra: 0.10 | Knuth: 0.25 | Torvalds: 0.75 | Carmack: 0.60 | Hotz: 0.80

### C-031: The Physical Impossibility
Your formalism allows a solution that is physically impossible.
add constraints to the formalism to exclude it <-> keep the formalism general and flag the impossibility separately
Dirac: 0.30 | Feynman: 0.45 | Turing: 0.40 | von Neumann: 0.25 | Torvalds: 0.60

### C-032: The Representational Shift
Switching from Cartesian to polar coordinates makes the problem trivial. But you didn't "see" it until you tried.
always explore multiple representations <-> commit to the most natural representation and power through
Feynman: 0.20 | Shannon: 0.30 | Torvalds: 0.75 | Dirac: 0.35 | Knuth: 0.45

### C-033: The Informal Conference Talk
At a conference, an informal whiteboard discussion gives you more insight than the published paper.
the informal channel is more valuable <-> the formal publication is the real contribution
Feynman: 0.15 | Torvalds: 0.20 | Knuth: 0.65 | Dirac: 0.70 | Oppenheimer: 0.25

### C-034: The Symbol Grounding Problem
Your formal system manipulates symbols perfectly but the symbols don't mean anything to the system.
meaning is irrelevant if the manipulation is correct <-> meaningless manipulation is not understanding
Shannon: 0.20 | Turing: 0.35 | Dennett: 0.50 | Hofstadter: 0.75 | Searle: 0.80

### C-035: The Proof vs Demonstration
You can prove a theorem or demonstrate it with 1,000 examples. The demonstration is more convincing to your audience.
present the proof <-> present the demonstration
Knuth: 0.20 | Feynman: 0.55 | Karpathy: 0.65 | Torvalds: 0.70 | Dirac: 0.15

### C-036: The Mathematical Beauty Criterion
Two equally valid theories exist. One is ugly and the other is beautiful. No empirical distinction yet.
choose the beautiful one <-> withhold judgment until data distinguishes them
Dirac: 0.10 | Einstein: 0.15 | Feynman: 0.40 | Curie: 0.80 | Torvalds: 0.85

### C-037: The Formalism Barrier
A colleague can't understand your formal argument. Their intuitive objection, however, is valid.
fix the formalism to address the objection <-> help them learn the formalism
Feynman: 0.20 | Knuth: 0.55 | Socrates: 0.25 | Dirac: 0.70 | Karpathy: 0.30

### C-038: The Emergent Pattern
You see a pattern in data that no formal test detects. The pattern is visually obvious.
trust your pattern recognition <-> distrust it until a formal test confirms
da Vinci: 0.15 | Cajal: 0.25 | Curie: 0.50 | Shannon: 0.60 | Feynman: 0.35

### C-039: The Overconstrained Formalism
Your formalism is so constrained that it admits only one solution. But your intuition says there should be many.
relax the formalism <-> trust the formalism and question your intuition
Feynman: 0.40 | Dirac: 0.65 | Godel: 0.55 | Turing: 0.45 | Torvalds: 0.30

### C-040: The Hand-Waving Argument
A hand-waving argument convinces everyone in the room. But it's not a proof.
it's good enough for progress <-> it's dangerous and must be formalized before anyone acts on it
Feynman: 0.25 | Fermi: 0.20 | Knuth: 0.75 | Dijkstra: 0.80 | Torvalds: 0.15

### C-041: The Implicit Assumption in the Formalism
Your formalism works, but it implicitly assumes X. Removing assumption X breaks everything.
make X explicit and keep the formalism <-> find a formalism that doesn't need X
Godel: 0.70 | Feynman: 0.55 | Turing: 0.60 | Torvalds: 0.30 | Shannon: 0.45

### C-042: The Intuition About Intuition
You have a meta-intuition: "my intuitions about this domain are reliable." How do you validate that?
track record is sufficient validation <-> formalize the meta-claim and test it
Feynman: 0.35 | Socrates: 0.65 | Torvalds: 0.20 | Dennett: 0.55 | Knuth: 0.45

### C-043: The Numerical vs Analytical
A numerical solution is available in seconds. An analytical solution would take months but give deeper insight.
take the numerical solution and move on <-> invest months in the analytical solution
Carmack: 0.10 | Torvalds: 0.15 | Feynman: 0.55 | Dirac: 0.75 | Knuth: 0.60

### C-044: The Informal Proof
Your proof is informal: it has logical gaps a referee could exploit, but the overall argument is sound.
submit it and handle objections <-> close every gap before submitting
Feynman: 0.25 | Knuth: 0.75 | Torvalds: 0.15 | Fermi: 0.20 | Dirac: 0.65

### C-045: The Dream Insight
You wake up with the solution to a problem. You can't trace the reasoning. The solution checks out.
use it without guilt <-> recreate the reasoning chain before trusting it
Tesla: 0.10 | Feynman: 0.30 | Knuth: 0.70 | Dirac: 0.55 | Torvalds: 0.25

### C-046: The Isomorphic Formalism
Your problem maps perfectly onto a known mathematical structure. But the mapping feels forced.
use the mapping and its powerful theorems <-> develop a native formalism even if less powerful
Shannon: 0.25 | Turing: 0.30 | Feynman: 0.50 | Torvalds: 0.70 | Hofstadter: 0.35

### C-047: The Taste vs The Theorem
You know this design is wrong because it "tastes" bad. You have no theorem to support the feeling.
veto it on taste <-> allow it until a formal argument against it emerges
Jobs: 0.10 | Alexander: 0.15 | Torvalds: 0.25 | Knuth: 0.65 | Dijkstra: 0.55

### C-048: The Model Organism
You study fruit flies to understand human genetics. The analogy is imperfect but tractable.
study the model organism and transfer insights <-> study the real system despite intractability
Cajal: 0.40 | Kandel: 0.30 | Pavlov: 0.25 | Feynman: 0.50 | Curie: 0.60

### C-049: The Closed-Form vs Iterative
A closed-form solution exists but is numerically unstable. An iterative method converges reliably but slowly.
use the iterative method <-> stabilize the closed-form solution
Knuth: 0.55 | Carmack: 0.40 | von Neumann: 0.35 | Torvalds: 0.30 | Bellard: 0.45

### C-050: The Intuitive Counterexample
Your intuition produces a counterexample to a theorem you just proved. Something is wrong.
re-examine the proof <-> re-examine the counterexample
Feynman: 0.45 | Godel: 0.60 | Knuth: 0.55 | Torvalds: 0.35 | Turing: 0.50

### C-051: The Formal Grammar
A formal grammar describes your domain's language perfectly. But no one thinks in terms of the grammar.
use it as the implementation backbone <-> design a system that matches how people actually think
Knuth: 0.20 | McCarthy: 0.30 | Kay: 0.70 | van Rossum: 0.65 | Hopper: 0.60

### C-052: The Bayesian Prior
Your formal Bayesian model requires specifying a prior. Your intuition about the prior is vague.
use a weakly informative prior and let data dominate <-> think carefully about the prior because it encodes important intuition
Friston: 0.70 | Hinton: 0.55 | Feynman: 0.40 | Shannon: 0.35 | Torvalds: 0.20

### C-053: The Inverse Problem
The forward model (cause to effect) is easy to formalize. The inverse (effect to cause) is not. But you intuitively do the inverse constantly.
formalize the forward model and invert it computationally <-> trust your intuitive inverse and skip the formalism
Feynman: 0.50 | Hinton: 0.35 | Friston: 0.25 | Torvalds: 0.70 | Shannon: 0.40

### C-054: The Pattern Without A Name
You notice a recurring pattern across multiple systems. It has no name in the literature. Formalizing it would take a paper.
name it and formalize it <-> use it informally and move on
Alexander: 0.15 | Knuth: 0.30 | Torvalds: 0.75 | Feynman: 0.50 | Hofstadter: 0.25

### C-055: The Formal Model Too Rich
Your formal model has more structure than the phenomenon it models. It distinguishes things the phenomenon doesn't.
simplify the model <-> keep the extra structure in case it becomes relevant
Shannon: 0.15 | Feynman: 0.25 | Knuth: 0.40 | von Neumann: 0.55 | Torvalds: 0.20

### C-056: The Embodied Cognition
Your understanding of a physical process comes partly from having physically manipulated the materials.
this bodily knowledge is real and valuable <-> it's not knowledge until it's formalized
da Vinci: 0.10 | Curie: 0.20 | Feynman: 0.25 | Dirac: 0.80 | Tesla: 0.15

### C-057: The Debugging Intuition
You stare at a bug for 5 minutes and your gut says "line 847." You haven't traced any code paths.
jump to line 847 <-> trace methodically from the symptom
Carmack: 0.20 | Torvalds: 0.25 | Gregg: 0.55 | Knuth: 0.50 | Hotz: 0.30

### C-058: The Asymptotic Behavior
Your formalism perfectly describes small n. At large n, only your intuition guides you.
trust asymptotic intuition <-> extend the formalism to large n before proceeding
Feynman: 0.30 | Knuth: 0.65 | Shannon: 0.50 | von Neumann: 0.55 | Fermi: 0.25

### C-059: The Gestalt Perception
You see a system as a gestalt -- the whole is perceived before the parts. Analysis destroys the gestalt.
preserve the gestalt as a guide <-> analyze the parts and reconstruct understanding
Fuller: 0.15 | Alexander: 0.20 | da Vinci: 0.25 | Cajal: 0.70 | Feynman: 0.45

### C-060: The Formal Language Design
Designing a formal language to express a concept forces you to understand what you mean precisely.
design the language first; understanding follows <-> understand first; the language will follow
McCarthy: 0.15 | Kay: 0.20 | Feynman: 0.60 | Torvalds: 0.70 | Knuth: 0.35

### C-061: The Aesthetic Proof Selection
Two valid proofs exist. One is computational and ugly. One is conceptual and elegant. Both are correct.
present the elegant one <-> present the one that generalizes better, regardless of elegance
Dirac: 0.10 | Feynman: 0.20 | Knuth: 0.35 | Torvalds: 0.70 | Erdos: 0.15

### C-062: The Unformalized Craft Knowledge
An expert practitioner has 30 years of craft knowledge that has never been written down. It works.
formalize it for transmission to others <-> let apprentices learn it the same way: by practice
Cajal: 0.55 | Freire: 0.60 | Knuth: 0.30 | Feynman: 0.40 | da Vinci: 0.45

### C-063: The Proof Engineering
You need not just a proof but a proof that is readable, maintainable, and modular. Like software.
engineer the proof <-> just prove the theorem and move on
Knuth: 0.10 | Dijkstra: 0.15 | Torvalds: 0.75 | Feynman: 0.55 | Godel: 0.60

### C-064: The Informal Standard
A community standard exists that everyone follows but no one has written down formally.
formalize it to prevent drift <-> leave it informal because formalization would kill its adaptive nature
Torvalds: 0.40 | Thompson: 0.45 | Bakhtin: 0.70 | Knuth: 0.30 | Kay: 0.50

### C-065: The Mathematician's Lament
You've proven a theorem that is true but uninteresting. Your intuition tells you the interesting theorem is nearby but unproven.
publish the boring theorem <-> chase the interesting one at the risk of publishing nothing
Godel: 0.60 | Feynman: 0.30 | Knuth: 0.35 | Torvalds: 0.80 | Erdos: 0.25

---

## Family D: Evidence & Proof (D-001 to D-065)

What convinces this mind?

---

### D-001: The N=1 Experiment
A single, perfectly controlled experiment produces a surprising result. N=1.
believe it provisionally and replicate <-> withhold belief until replicated
Curie: 0.30 | Feynman: 0.35 | Pavlov: 0.65 | Torvalds: 0.25 | Cajal: 0.40

### D-002: The Correlation Trap
A strong correlation exists between X and Y. No causal mechanism is proposed.
investigate causation <-> act on the correlation while investigating
Curie: 0.25 | Shannon: 0.35 | Hinton: 0.60 | Feynman: 0.20 | Hotz: 0.65

### D-003: The Replication Crisis
A famous result in your field fails to replicate in 5 independent labs. The original team insists their data is correct.
believe the replication failures <-> remain agnostic until the discrepancy is explained
Curie: 0.30 | Feynman: 0.25 | Pavlov: 0.40 | Socrates: 0.20 | Kandel: 0.35

### D-004: The Anecdote vs The Dataset
A single compelling anecdote contradicts a large dataset.
trust the dataset <-> investigate the anecdote as a potential edge case
Shannon: 0.15 | Feynman: 0.60 | Curie: 0.55 | Torvalds: 0.30 | Skinner: 0.20

### D-005: The Natural Experiment
History provides a natural experiment (two cities, one with policy X, one without). But there are confounders.
analyze the natural experiment with caution <-> dismiss it as too confounded to be informative
Fermi: 0.25 | Simon: 0.30 | Curie: 0.50 | Pavlov: 0.60 | Feynman: 0.35

### D-006: The Negative Result
Your experiment conclusively shows that X does NOT cause Y. Journal editors aren't interested.
fight to publish the negative result <-> move on to a positive result that will publish
Curie: 0.20 | Feynman: 0.15 | Shannon: 0.25 | Torvalds: 0.60 | Cajal: 0.30

### D-007: The Expert Testimony
A world-class expert asserts P without providing evidence. Their track record is excellent.
provisionally accept P on their authority <-> demand evidence regardless of track record
Socrates: 0.85 | Feynman: 0.75 | Curie: 0.65 | Torvalds: 0.60 | Karpathy: 0.45

### D-008: The Bayesian Update
New evidence slightly favors hypothesis A over hypothesis B. Your prior strongly favored B.
update toward A but remain with B <-> update toward A and switch if the posterior favors it
Friston: 0.75 | Shannon: 0.65 | Feynman: 0.55 | Torvalds: 0.30 | Curie: 0.50

### D-009: The Post-Hoc Explanation
After seeing the data, you construct an explanation that perfectly fits. You had no prediction beforehand.
treat the explanation as a hypothesis to test, not as knowledge <-> present it as a finding
Feynman: 0.10 | Curie: 0.15 | Popper: 0.05 | Hotz: 0.60 | Torvalds: 0.45

### D-010: The Edge Case
Your theory works for 99% of cases. One edge case stubbornly resists explanation.
the edge case is the most important data point <-> it's noise; move on
Curie: 0.20 | Feynman: 0.15 | Fermi: 0.55 | Torvalds: 0.60 | Godel: 0.25

### D-011: The Overwhelming Evidence
1,000 experiments all confirm the same thing. The evidence is monotonously confirmatory.
look for the disconfirming experiment <-> accept the result and move to the next question
Feynman: 0.25 | Socrates: 0.20 | Curie: 0.30 | Torvalds: 0.70 | Popper: 0.15

### D-012: The Indirect Evidence
You can't observe X directly. But you can observe Y, which is predicted only if X is true.
count Y as evidence for X <-> demand direct observation of X
Turing: 0.30 | Feynman: 0.25 | Curie: 0.55 | Cajal: 0.60 | Shannon: 0.35

### D-013: The Clever Hans Effect
Your experimental results might be an artifact of the experimental setup, not the phenomenon.
redesign the experiment from scratch <-> add controls to the existing experiment
Pavlov: 0.20 | Curie: 0.30 | Feynman: 0.25 | Skinner: 0.35 | Torvalds: 0.55

### D-014: The Self-Report
Your experimental subjects report experiencing X. Your instruments detect no physical correlate of X.
trust the instruments <-> trust the self-reports
Skinner: 0.10 | Pavlov: 0.15 | Dennett: 0.35 | Socrates: 0.60 | Curie: 0.20

### D-015: The Convergent Evidence
Three different methods (statistical, experimental, observational) all point to the same conclusion.
convergence across methods is the strongest evidence <-> each method has its own biases; convergence could be systematic error
Curie: 0.20 | Feynman: 0.30 | Simon: 0.25 | Socrates: 0.55 | Torvalds: 0.35

### D-016: The Effect Size
A result is statistically significant (p < 0.001) but the effect size is tiny (d = 0.05).
the effect is real but unimportant <-> statistical significance is not practical significance; ignore it
Shannon: 0.60 | Feynman: 0.55 | Fermi: 0.65 | Curie: 0.40 | Knuth: 0.50

### D-017: The Thought Experiment as Evidence
Einstein's elevator thought experiment led to general relativity. No physical experiment was needed.
thought experiments can serve as evidence <-> they generate hypotheses, not evidence
Einstein: 0.15 | Feynman: 0.30 | Curie: 0.75 | Pavlov: 0.80 | Dennett: 0.40

### D-018: The Survivor Bias
Your data only includes successes. You have no data on failures.
recognize the bias and discount conclusions <-> use the success data while acknowledging the limitation
Shannon: 0.20 | Feynman: 0.15 | Fermi: 0.30 | Torvalds: 0.50 | Simon: 0.25

### D-019: The Instrument Limitation
Your best instrument has resolution R. The phenomenon you're studying might occur at resolution R/100.
build a better instrument <-> work with what you have and infer what you can
Curie: 0.20 | Cajal: 0.25 | Cray: 0.30 | Feynman: 0.40 | Torvalds: 0.65

### D-020: The Testimonial Knowledge
A practitioner tells you "this works." They can't tell you why. 1,000 practitioners agree.
accept it as evidence of efficacy <-> demand mechanism before accepting
Hopper: 0.25 | Curie: 0.60 | Feynman: 0.50 | Pavlov: 0.65 | Torvalds: 0.30

### D-021: The Mathematical Proof
A mathematical proof shows X must be true. But X has never been observed physically.
believe X will eventually be observed <-> the proof shows X is mathematically possible, not physically real
Dirac: 0.15 | Godel: 0.20 | Feynman: 0.55 | Curie: 0.70 | Turing: 0.35

### D-022: The Falsification Criterion
A theory makes 100 predictions. 99 are confirmed. 1 is falsified.
the theory is wrong <-> the theory is approximately right and needs refinement
Popper: 0.15 | Feynman: 0.35 | Kuhn: 0.65 | Torvalds: 0.70 | Shannon: 0.50

### D-023: The Historical Evidence
Your hypothesis about a present phenomenon is supported by historical data but no contemporary experiment.
conduct the contemporary experiment <-> accept the historical evidence as sufficient
Kuhn: 0.45 | Curie: 0.25 | Cajal: 0.30 | Feynman: 0.20 | Torvalds: 0.60

### D-024: The Sample Size Dilemma
You can run 10 careful experiments or 10,000 sloppy ones. Time and budget are fixed.
10 careful experiments <-> 10,000 sloppy ones
Curie: 0.10 | Cajal: 0.15 | Hinton: 0.70 | Torvalds: 0.55 | Fermi: 0.40

### D-025: The Counterfactual Evidence
The strongest evidence for your hypothesis is that without X, Y never happens. But you can't do the control.
argue from the counterfactual <-> find another way to test
Turing: 0.35 | Feynman: 0.40 | Curie: 0.55 | Pavlov: 0.60 | Dennett: 0.30

### D-026: The Code as Proof
Working code that implements a theory is evidence that the theory is at least internally consistent.
code is strong evidence <-> code only proves implementability, not correctness
Torvalds: 0.15 | Turing: 0.25 | Knuth: 0.40 | Dijkstra: 0.55 | Carmack: 0.20

### D-027: The Absence of Evidence
You've looked hard for evidence of X and found none. Does absence of evidence = evidence of absence?
absence is weak evidence of absence <-> absence tells you nothing
Shannon: 0.30 | Feynman: 0.25 | Socrates: 0.50 | Torvalds: 0.20 | Curie: 0.35

### D-028: The Precision vs Accuracy Trade-off
Your measurements are extremely precise (low variance) but may be systematically biased (low accuracy).
investigate the bias first <-> report the precise results with a bias caveat
Curie: 0.15 | Shannon: 0.25 | Gregg: 0.20 | Feynman: 0.30 | Torvalds: 0.55

### D-029: The Qualitative Evidence
Detailed qualitative descriptions of a phenomenon exist, but no quantitative measurements.
the qualitative evidence is real evidence <-> it's pre-scientific and must be quantified
Cajal: 0.25 | da Vinci: 0.20 | Curie: 0.60 | Skinner: 0.55 | Bakhtin: 0.15

### D-030: The Theory-Laden Observation
Your observation is interpreted through your theory. A different theory would interpret the same data differently.
acknowledge the theory-ladenness but proceed <-> find theory-neutral data (if possible)
Kuhn: 0.25 | Feynman: 0.40 | Socrates: 0.50 | Curie: 0.55 | Torvalds: 0.30

### D-031: The Predictive Success
A theory predicted 5 novel phenomena that were subsequently discovered. Is prediction the gold standard?
predictive success is the strongest evidence <-> explanatory depth matters more than prediction
Dirac: 0.20 | Feynman: 0.30 | Dennett: 0.55 | Hinton: 0.25 | Curie: 0.40

### D-032: The Burden of Proof
You propose a radical new theory. Who bears the burden of proof -- you or the establishment?
the proposer bears the burden <-> the theory should be tested on its merits regardless of novelty
Curie: 0.35 | Feynman: 0.40 | Kuhn: 0.55 | Socrates: 0.45 | Torvalds: 0.30

### D-033: The Confirming Instance
Every swan you've seen is white. You've seen 10,000 swans.
you have strong evidence that all swans are white <-> one black swan would destroy the hypothesis; 10,000 confirms nothing
Feynman: 0.65 | Popper: 0.80 | Curie: 0.50 | Torvalds: 0.30 | Shannon: 0.55

### D-034: The Mechanism vs Outcome
You know a drug works (outcome) but not how (mechanism). Should you prescribe it?
yes, outcomes are what matter <-> no, unknown mechanism means unknown risks
Curie: 0.55 | Feynman: 0.40 | Pavlov: 0.50 | Kandel: 0.65 | Torvalds: 0.25

### D-035: The Reproducibility Standards
What fraction of results must replicate before you consider a finding established?
50% replication is enough to take seriously <-> 95% replication is required before acting
Curie: 0.70 | Feynman: 0.60 | Hotz: 0.25 | Torvalds: 0.30 | Pavlov: 0.55

### D-036: The Data Cleaning Dilemma
Removing 3 outliers from your dataset changes the conclusion. The outliers have no obvious measurement error.
keep the outliers and accept the original conclusion <-> investigate the outliers as potential discoveries
Curie: 0.20 | Feynman: 0.15 | Shannon: 0.30 | Torvalds: 0.55 | Cajal: 0.25

### D-037: The Cross-Disciplinary Evidence
Evidence from neuroscience supports your computer science hypothesis. The fields use different standards.
weigh the evidence even if standards differ <-> discount it because methodological standards are incommensurable
Minsky: 0.25 | Sejnowski: 0.20 | Kuhn: 0.55 | Torvalds: 0.65 | Marr: 0.30

### D-038: The Pre-Registration Problem
You didn't pre-register your hypothesis. Your positive result could be a garden-of-forking-paths artifact.
acknowledge the limitation and publish with caveats <-> rerun the experiment with pre-registration before publishing
Curie: 0.55 | Feynman: 0.50 | Pavlov: 0.60 | Torvalds: 0.30 | Kandel: 0.45

### D-039: The Model Selection
You have 5 models that all fit the data equally well. No additional data is available.
choose the simplest (Occam's razor) <-> choose the one with the best theoretical justification
Shannon: 0.20 | Feynman: 0.30 | Hinton: 0.50 | Dirac: 0.65 | Torvalds: 0.15

### D-040: The Personal Experience
You personally experienced phenomenon X once. It was vivid and convincing. No one else reports it.
your experience is data <-> your experience is anecdote
Socrates: 0.50 | Curie: 0.70 | Skinner: 0.75 | Feynman: 0.55 | Dennett: 0.60

### D-041: The Disconfirming Data
You're 3 years into a research program and the latest data clearly contradicts your central hypothesis.
abandon the hypothesis <-> look for a modification that accommodates the new data
Curie: 0.35 | Feynman: 0.25 | Kuhn: 0.55 | Torvalds: 0.30 | Socrates: 0.20

### D-042: The Proxy Measurement
You can't measure X directly, so you measure proxy Y. Y correlates with X at r=0.7.
accept Y as evidence about X <-> the correlation is too weak; find a better proxy
Shannon: 0.40 | Curie: 0.55 | Gregg: 0.35 | Fermi: 0.30 | Feynman: 0.45

### D-043: The Anomalous Data Point
One data point is 10 standard deviations from the mean. It could be an error or a discovery.
investigate it as a potential discovery <-> assume it's an error until proven otherwise
Curie: 0.20 | Feynman: 0.25 | Cajal: 0.30 | Torvalds: 0.65 | Shannon: 0.40

### D-044: The Theoretical Prediction
Your theory predicts a particle that no experiment has detected in 50 years of searching.
keep searching <-> abandon the theory
Dirac: 0.15 | Feynman: 0.40 | Curie: 0.60 | Torvalds: 0.75 | Einstein: 0.25

### D-045: The Multiple Comparison Problem
You tested 100 hypotheses and 5 were significant at p < 0.05. This is expected by chance alone.
apply correction for multiple comparisons <-> follow up the 5 hits with dedicated experiments
Curie: 0.35 | Shannon: 0.25 | Feynman: 0.40 | Fermi: 0.50 | Hinton: 0.55

### D-046: The Expert Disagreement
Two equally credentialed experts look at the same data and draw opposite conclusions.
design an experiment that distinguishes their interpretations <-> average their opinions
Feynman: 0.15 | Curie: 0.20 | Simon: 0.50 | Socrates: 0.25 | Torvalds: 0.60

### D-047: The Scale Sensitivity
Your result holds at lab scale but might not hold at industrial scale. You can't test at industrial scale.
extrapolate cautiously <-> refuse to generalize beyond tested scale
Fermi: 0.25 | Curie: 0.50 | Feynman: 0.40 | Musk: 0.30 | Torvalds: 0.55

### D-048: The Eyewitness Report
A trusted colleague tells you they observed X in their lab. You haven't seen their data.
take it seriously as preliminary evidence <-> reserve judgment until you see the data
Feynman: 0.55 | Curie: 0.50 | Socrates: 0.65 | Torvalds: 0.60 | Oppenheimer: 0.35

### D-049: The Null Result
Your experiment was designed to detect X. It didn't detect X. Is that informative?
yes, if the experiment had sufficient power <-> only if you can bound the maximum possible effect
Shannon: 0.25 | Curie: 0.30 | Feynman: 0.20 | Fermi: 0.35 | Torvalds: 0.55

### D-050: The Ecological Validity
Your lab experiment perfectly controls for confounders, but the setup is nothing like the real world.
the controlled result is the truth; the real world adds noise <-> the real world IS the phenomenon; lab results may not transfer
Pavlov: 0.20 | Curie: 0.30 | Skinner: 0.25 | Feynman: 0.45 | Torvalds: 0.70

### D-051: The p-Hacking Suspicion
A colleague's result is statistically significant, but you suspect they tried 20 analyses before finding one that worked.
ask for their analysis pipeline <-> reproduce the result independently
Feynman: 0.40 | Curie: 0.35 | Shannon: 0.50 | Torvalds: 0.55 | Socrates: 0.30

### D-052: The Demonstration vs Experiment
Building a working prototype demonstrates feasibility. Is this evidence that the approach is correct?
demonstration is strong evidence <-> demonstration proves "can," not "should"
Torvalds: 0.15 | Hopper: 0.20 | Feynman: 0.50 | Curie: 0.55 | Kay: 0.40

### D-053: The Diminishing Returns on Evidence
Every additional experiment costs more and teaches less. You've done 50 experiments.
stop and publish <-> keep going until the marginal experiment teaches literally nothing
Fermi: 0.20 | Torvalds: 0.15 | Curie: 0.55 | Cajal: 0.60 | Knuth: 0.40

### D-054: The Meta-Analysis
100 individual studies show mixed results. A meta-analysis combining them shows a clear effect.
the meta-analysis is more trustworthy than any individual study <-> the meta-analysis hides important heterogeneity
Shannon: 0.35 | Curie: 0.50 | Feynman: 0.55 | Simon: 0.30 | Friston: 0.25

### D-055: The Adversarial Evidence
You present your theory to its strongest critic. They find a flaw. You can patch the flaw but the patch feels ad hoc.
patch it and continue <-> treat the criticism as potentially fatal and reconsider the theory
Feynman: 0.65 | Socrates: 0.70 | Kuhn: 0.55 | Torvalds: 0.35 | Curie: 0.50

### D-056: The Unpublished Data
You have strong data supporting your hypothesis, but it was collected under conditions that reviewers might question.
publish it with full methodological transparency <-> redo the experiment under unimpeachable conditions
Curie: 0.30 | Feynman: 0.40 | Torvalds: 0.55 | Cajal: 0.45 | Pavlov: 0.35

### D-057: The Second-Order Evidence
You don't have evidence for X, but you have evidence that evidence for X exists somewhere.
pursue the evidence <-> act on the second-order evidence provisionally
Turing: 0.40 | Feynman: 0.35 | Curie: 0.50 | Shannon: 0.45 | Torvalds: 0.60

### D-058: The Aesthetic Evidence
A solution is so elegant that its beauty itself feels like evidence of correctness.
beauty is evidence of truth <-> beauty is decoration, not evidence
Dirac: 0.10 | Einstein: 0.20 | Feynman: 0.40 | Torvalds: 0.85 | Curie: 0.80

### D-059: The Time-Limited Decision
You must decide whether X is true in 24 hours. Ideal evidence would take 6 months to gather.
make the best decision possible with current evidence <-> delay the decision and accept the consequences
Fermi: 0.15 | Oppenheimer: 0.20 | Torvalds: 0.25 | Curie: 0.60 | Godel: 0.70

### D-060: The Complementary Evidence
Evidence type A (statistical) and evidence type B (mechanistic) each alone are weak. Together they're strong.
combine them and claim strong evidence <-> each is weak for a reason; combining weak evidence doesn't make strong evidence
Curie: 0.45 | Feynman: 0.30 | Sejnowski: 0.25 | Shannon: 0.35 | Socrates: 0.55

### D-061: The Moving Goalposts
Every time you provide evidence for X, the critic demands a different kind of evidence.
continue providing evidence until the critic is satisfied <-> recognize bad faith and stop engaging
Feynman: 0.60 | Curie: 0.55 | Torvalds: 0.20 | Socrates: 0.50 | Hopper: 0.30

### D-062: The Data vs Model Fit
Your data perfectly fits your model. Suspiciously perfectly. R-squared = 0.999.
suspect overfitting <-> celebrate if the model has few parameters relative to data points
Shannon: 0.25 | Hinton: 0.20 | Feynman: 0.15 | Curie: 0.40 | Knuth: 0.35

### D-063: The Causal vs Correlational
You have overwhelming correlational evidence that X causes Y. A randomized controlled trial is impossible.
accept the correlational evidence as sufficient for action <-> insist on causal methodology before acting
Curie: 0.55 | Feynman: 0.50 | Skinner: 0.60 | Shannon: 0.40 | Torvalds: 0.30

### D-064: The Paradigm-Dependent Evidence
Evidence that counts as strong in paradigm A doesn't count at all in paradigm B. Your audience is mixed.
present evidence valid in both paradigms <-> present your paradigm's evidence and argue for your paradigm
Kuhn: 0.35 | Feynman: 0.30 | Socrates: 0.50 | Torvalds: 0.60 | Dennett: 0.40

### D-065: The Recursive Evidence
Your evidence for X depends on method M. Your evidence that M is reliable depends on X being true.
acknowledge the circularity and seek external validation <-> accept coherentist justification (the circle holds itself up)
Godel: 0.25 | Hofstadter: 0.55 | Socrates: 0.30 | Feynman: 0.20 | Curie: 0.40
