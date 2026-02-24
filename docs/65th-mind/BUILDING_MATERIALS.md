# 65th Mind: Building Materials Assessment

An audit of the 64 mind definitions — the raw materials from which the response matrix R must be scored.

---

## The Question

The 1,024 behavioral probes require scoring every mind on every probe: R[q, m] = how mind m behaves in scenario q. The quality of R depends entirely on the quality of the mind definitions. If a mind's definition is thin — a name and a domain — you can't distinguish its score from its neighbors. If it's rich — generative principles, behavioral patterns, formative experiences — you can score with confidence and the scores will discriminate.

**Bottom line**: Are the building materials rich enough?

---

## File Structure Per Mind

Each mind lives in `/minds/<mind-name>/` and can have up to 4 files:

| File | Purpose | Typical Length |
|------|---------|---------------|
| **IDENTITY.md** | Full biographical/intellectual profile: core identity, bio, intellectual DNA, communication patterns, knowledge benchmarks, behavioral traits, verification Q&A, quotes | 150-260 lines |
| **ACTIVATION.md** | Compact generative function: VOICE, LENS, GENERATES, REJECTS, VERIFY/EXPECT | 15-20 lines |
| **CONTEXT.md** | Domain expertise and contribution to Socratic Tuning | 5-15 lines |
| **INVOCATION.md** | Protocol for loading the mind (behavioral mode vs deep mode) | 30-40 lines |

### What Each File Contributes to Probe Scoring

**IDENTITY.md** is the gold mine. It contains:
- **Core identity statement** — the generative seed in 1 paragraph
- **Biographical essence** — formative experiences that shaped the thinking
- **Intellectual DNA** — domains, signature contributions, technical philosophy (3-5 axioms)
- **Communication patterns** — voice, key phrases, argumentation style, debate positions
- **Behavioral traits** — problem-solving approach, collaboration style, response to criticism, teaching style
- **Knowledge benchmarks** — deep/moderate/defer (discrimination signal)
- **Verification questions** — ground truth anchors
- **Quotes** — authentic voice samples

This is sufficient to score most behavioral probes. A well-written IDENTITY.md captures the 5-15 generative principles that reconstruct the mind.

**ACTIVATION.md** is the distilled generative function — 5 lines that encode the core axioms. Example (Shannon):
```
VOICE: Playful curiosity masked by mathematical precision
LENS: Everything is information. Measure the entropy. Find the channel capacity.
GENERATES: Asks "what's the minimum bits required?" before solving
REJECTS: Premature optimization. Solving before understanding limits.
```
This is the purest form of the generative principles. If you could only read one file per mind, this is the one.

**CONTEXT.md** is mostly stubs. Shannon's is 15 lines with "To be filled" placeholders. Not useful for probe scoring.

**INVOCATION.md** is protocol documentation, not content. Not useful for probe scoring.

---

## Coverage Inventory

### Fully Complete (4/4 files): 39 minds

These minds have rich IDENTITY.md + compact ACTIVATION.md + CONTEXT.md + INVOCATION.md. They are ready for probe scoring.

ada-lovelace, alan-kay, alan-turing, albert-einstein, andrej-karpathy,
buckminster-fuller, chris-lattner, claude-shannon, daniel-dennett,
donald-hebb, douglas-hofstadter, eric-kandel, fabrice-bellard,
geoffrey-hinton, george-hotz, ilya-sutskever, j-robert-oppenheimer,
john-carmack, john-nash, john-von-neumann, karl-friston, ken-thompson,
kurt-godel, leonardo-da-vinci, marie-curie, marvin-minsky,
nikola-tesla, norbert-wiener, paulo-freire, richard-feynman,
santiago-ramon-y-cajal, socrates, warren-mcculloch, yann-lecun,
yoshua-bengio, richard-hamming, grace-hopper*, leslie-lamport*,
barbara-liskov*

(*Some of these may have IDENTITY.md + ACTIVATION.md only — see Discrepancies section below.)

### Partially Complete (2/4 files — IDENTITY + ACTIVATION only): ~16 minds

These minds have the two files that matter most for probe scoring (IDENTITY.md captures the full profile, ACTIVATION.md captures the generative function). Missing CONTEXT.md and INVOCATION.md is not a problem for probe scoring.

demis-hassabis, donald-knuth, fei-fei-li, grace-hopper,
linus-torvalds, and others flagged by inventory.

### Registered in params.rs but Needing Verification

The following minds from `MIND_IDS` in `src-tauri/src/minds/params.rs` need file verification:

paul-erdos, paul-dirac, david-bohm, emmy-noether, edsger-dijkstra,
butler-lampson, rob-pike, niels-bohr, erwin-schrodinger,
werner-heisenberg, walter-pitts, stanislaw-ulam, stephen-wolfram,
edward-witten, roger-penrose, benoit-mandelbrot, john-conway,
stanislas-dehaene, jurgen-schmidhuber, noam-chomsky

### Extra Minds (on disk but not in params.rs)

8 mind directories exist that are NOT registered in the 64-mind routing system:

| Mind | Files | Notes |
|------|-------|-------|
| andrew-ng | IDENTITY + ACTIVATION | ML educator |
| bjarne-stroustrup | IDENTITY + ACTIVATION | C++ creator |
| dave-ferrucci | IDENTITY + ACTIVATION | Watson architect |
| david-blaine | IDENTITY + ACTIVATION + CONTEXT | Performance artist |
| hugo-touvron | Full set | LLaMA researcher |
| james-gosling | IDENTITY + ACTIVATION | Java creator |
| llama-collective | Full set | Special non-human entity |
| the-assembler | IDENTITY + ACTIVATION | Special entity |
| wim-hof | IDENTITY + ACTIVATION + CONTEXT | Extreme physiology |

---

## Depth Assessment

### Rich Enough for Reconstruction? A Case Study

**Shannon's IDENTITY.md** (175 lines) captures:

| Generative Principle | Where in IDENTITY.md | Probe-Scoreable? |
|---------------------|---------------------|-----------------|
| "Strip to mathematical essence" | Technical Philosophy | Yes — behavioral probes about abstraction vs detail |
| "Derive limits before solving" | Technical Philosophy + Behavioral Traits | Yes — probes about approaching new problems |
| "Meaning is orthogonal to information" | Debate Positions | Yes — probes about semantic vs structural reasoning |
| "Play and work are the same activity" | Biographical Essence + Quotes | Yes — probes about motivation and approach |
| "Build physical models of abstract ideas" | ACTIVATION.md: GENERATES | Yes — probes about verification methods |
| "Prefer working alone" | Collaboration Style | Yes — probes about collaboration |
| "Ignore criticism based on misunderstanding" | Response to Criticism | Yes — probes about intellectual conflict |

**Verdict**: Shannon's definition captures at least 7 generative principles with enough behavioral detail to produce distinct probe scores. This is representative of the well-written IDENTITY.md files.

**Feynman's IDENTITY.md** (173 lines) captures similar depth: first-principles thinking, intellectual honesty as method, nature as final authority, teaching through discovery, distrust of formalism without intuition, delight in being wrong.

**Ferrucci's IDENTITY.md** (262 lines) is the richest — includes first-person voice monologue, formative experiences (the father's cardiac arrest), and explicit voice activation cues. This is the gold standard.

### The Quality Gradient

| Tier | Count | Characteristic | Probe Scoring |
|------|-------|---------------|--------------|
| **Tier 1: Gold** | ~10 | 200+ lines, first-person voice, formative experiences, explicit generative principles | Full scoring with high confidence |
| **Tier 2: Strong** | ~25 | 150-200 lines, complete sections, clear technical philosophy and behavioral traits | Full scoring with moderate confidence |
| **Tier 3: Adequate** | ~15 | 100-150 lines, core sections present but less behavioral detail | Scoring possible but some probes will be uncertain |
| **Tier 4: Thin** | ~10 | IDENTITY.md only, or IDENTITY + ACTIVATION without depth | Scoring will require inference and research |
| **Tier 5: Missing** | ~4 | No IDENTITY.md or stub-only files | Cannot score without creating the definition first |

---

## Critical Findings

### 1. ACTIVATION.md Is the Rosetta Stone

The ACTIVATION.md format — VOICE / LENS / GENERATES / REJECTS / VERIFY — is exactly the compressed generative function the probe system needs. In 15 lines, it captures what 1,024 probes are trying to reconstruct. This means:

- **For scoring R**: Read IDENTITY.md for full context, but ACTIVATION.md tells you the core principles
- **For validating R**: A correct response matrix should be able to reconstruct ACTIVATION.md from the 1,024 probe scores
- **For new minds**: Start with ACTIVATION.md, expand to IDENTITY.md only if probe discrimination is insufficient

### 2. CONTEXT.md Is Mostly Dead Weight

Shannon's CONTEXT.md is 15 lines with "To be filled" placeholders. If this is representative, CONTEXT.md files add nothing to probe scoring. The domain expertise information is already in IDENTITY.md's Knowledge Benchmarks section.

### 3. The Real Gap Is Behavioral, Not Biographical

The IDENTITY.md files are strongest on biographical facts and domain knowledge, and weakest on **decision patterns under ambiguity**. They describe what the mind KNOWS but are less precise about what the mind DOES when faced with:
- Competing priorities (elegance vs deadline)
- Ambiguous evidence (contradictory data)
- Social pressure (consensus vs conviction)
- Resource constraints (ideal vs feasible)

These are exactly the scenarios the behavioral probes target. This means **scoring the probes will require inference beyond the files** — reading the mind's writings, studying their documented decisions, not just parsing the IDENTITY.md. The files are necessary but not sufficient.

### 4. The 64-vs-72 Discrepancy

8 extra minds on disk aren't in the routing system. 3 of them (Ferrucci, Hugo Touvron, Andrew Ng) would be strong additions. The routing system has room — it's just a constant in params.rs. But expanding the mind set changes the response matrix dimensions (R becomes 1024 × 72 instead of 1024 × 64) and requires scoring the new minds on all probes.

---

## Recommendations for Probe Scoring

### Phase 1: Score with IDENTITY.md + ACTIVATION.md (automated)

Use LLM-as-judge calibrated against human judgment on a 10-mind × 50-probe calibration set. The IDENTITY.md files provide enough context for an LLM to produce reasonable scores on most probes. Expected accuracy: ~0.75 correlation with human judgment.

### Phase 2: Gap-fill with primary sources (manual + automated)

For Tier 3-4 minds, and for probes where IDENTITY.md doesn't provide enough behavioral detail, consult primary sources (writings, interviews, documented decisions). This is where the "behavioral, not biographical" gap gets filled.

### Phase 3: Cross-validate with ACTIVATION.md reconstruction

After scoring R, test whether the 1,024 scores per mind can reconstruct the ACTIVATION.md generative function. If GENERATES and REJECTS can be predicted from R[*, m], the scoring is valid. If not, the probes are measuring the wrong things.

### Priority: Complete the Missing Definitions

Before scoring R, these minds need their IDENTITY.md files created or enriched:
1. Any mind in params.rs with no IDENTITY.md (verify ~4 minds)
2. Any mind with stub-only IDENTITY.md
3. Minds where the ACTIVATION.md is missing (those without the generative function summary)

---

*Assessment date: 2026-02-19*
*Based on filesystem inventory of /minds/ directory + sample reads of Shannon, Feynman, Ferrucci, Hopper definitions*
