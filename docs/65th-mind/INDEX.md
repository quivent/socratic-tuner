# 65th Mind Documentation Corpus

## What This Folder Contains

The canonical documentation for the 65th Mind — the emergent identity that arises from Socratic dialogue between 64 expert minds and a local LLM. Everything you need is here. If a document outside this folder contradicts something here, this folder wins.

---

## Documents (Read In Order)

### 1. [REDESIGN.md](./REDESIGN.md) — The Problem Statement

**Read this first.** It establishes what the current system does, what's wrong with it (epistemic circularity — the model grades its own homework), and why a redesign is needed. Written as honest diagnosis, not sales pitch.

Key takeaway: The DA signal comes from KV cache activations — the model's own internal state while generating its own response. There is no external ground truth. The training loop reinforces whatever the model already does well by its own measure.

### 2. [README.md](./README.md) — The Current System (What's Implemented)

The complete specification of the 41K-parameter NeurotransmitterModel as it exists in code today. Covers:

- The 10-step closed loop (query embedding → mind selection → generation → signals → DA → candidates → model update → LoRA → adapter loading → persistence)
- All Rust modules and their responsibilities
- All 26+21 Tauri commands
- Database schema (17 tables, 10 migrations)
- Frontend components
- Key types and data structures
- How to extend (add a mind, add a dimension, add an experiment)
- Known issues

**Status**: Implemented and running. The `emergent_mind` crate provides the NeurotransmitterModel.

### 3. [ARCHITECTURE.md](./ARCHITECTURE.md) — The Redesign (Response Matrix)

The proposed replacement architecture. A 2.6-4.5M parameter model based on:

- 1,024 canonical questions forming a response matrix R (1024 x 64)
- Cross-attention between prompt tokens and question embeddings
- Mind attention over the 64 minds (no learned parameters — pure linear algebra)
- Innovation residual (allows 65th Mind to leave the convex hull of known minds)
- 4-phase training: R collection → supervised bootstrap → REINFORCE → cross-mind verification

**Status**: Design document. Not implemented. The hardest part (choosing 1,024 questions) hasn't been started.

### 4. [OPEN_QUESTIONS.md](./OPEN_QUESTIONS.md) — What's Unresolved

Every open question, contradiction, and decision point across the project. The things that need answers before the next version can be built.

### 5. [PROBES.md](./PROBES.md) — The 1,024 Behavioral Decision Probes

The coordinate system for the response matrix R. 1,024 behavioral decision scenarios organized into 16 families (A-P). Each probe describes a situation and measures what a mind DOES — not what it IS. The reconstruction of a genius comes from the interference pattern across all 1,024 probes.

**Status**: Initial draft. Probes designed but not yet scored against the 64 minds.

### 6. [BUILDING_MATERIALS.md](./BUILDING_MATERIALS.md) — Mind Definition Audit

Assessment of the 64 mind definition files in `/minds/`. Evaluates whether the IDENTITY.md, ACTIVATION.md, CONTEXT.md, and INVOCATION.md files are rich enough to produce meaningful probe scores. Identifies gaps, quality tiers, and recommendations for scoring R.

### 7. [DIMENSION_DESIGN.md](./DIMENSION_DESIGN.md) — Superseded Trait-Rating Approach

Historical document. Proposed bipolar trait scales and categorical rankings (cognitive style, epistemic values, domain competence, etc.). **Rejected**: trait ratings describe a mind but don't reconstruct it. The measurement problem analysis remains useful background. Replaced by PROBES.md.

---

## Relationship to Other Documentation

### Superseded Documents (in `docs/`)

These files in the parent `docs/` directory are **historical layers** — earlier thinking that has been superseded by the documents in this folder. They are not wrong; they describe versions of the system that no longer match what's built or planned. Do not treat them as authoritative.

| File | What It Was | Why It's Superseded |
|------|------------|---------------------|
| `IDENTITY_MODEL_ARCHITECTURE.md` | Original 41K fixed architecture | Superseded by README.md (same arch, better doc) |
| `IDENTITY_MODEL_LAYERS.md` | Layer design details | Folded into README.md |
| `IDENTITY_MODEL_BUILD_AND_USE.md` | Implementation guide | README.md covers implementation |
| `IDENTITY_MODEL_MATRIX_BREAKDOWN.md` | Matrix specifications | README.md covers types |
| `IDENTITY_MODEL_FAQ.md` | Practical Q&A | Answered by README.md + OPEN_QUESTIONS.md |
| `IDENTITY_MODEL_EXPLAINED.md` | Natural language intro | README.md overview section replaces this |
| `IDENTITY_MODEL_SPECIFICATION.md` | v2 corrections to v1 | Corrections are in README.md |
| `IDENTITY_MODEL_SCALED.md` | Scaling options (41K-13.7M) | Superseded by ARCHITECTURE.md's approach |
| `IDENTITY_MODEL_SOCRATIC.md` | Socratic vs supervised training | REDESIGN.md addresses this more honestly |
| `IDENTITY_MODEL_EMERGENT.md` | Fully emergent architecture | Current system in README.md is the emergent version |
| `EMERGENT_MIND_README.md` | Rust crate README | README.md covers the crate |
| `EMERGENT_MIND_MODEL.md` | "Complete" spec (claims not verified) | README.md is the verified spec |

### Still-Relevant Documents (in `docs/`)

These documents cover adjacent systems and remain current:

| File | Relationship to 65th Mind |
|------|--------------------------|
| `docs/socrates-library/` | Architectural library — accurate, code-verified reference for the whole system |
| `docs/STRANGE_LOOPS_DESIGN.md` | Visualization design for the 65th Mind's emergence |
| `docs/EXTRACTION_PLAN.md` | Plan to extract `emergent_mind` as standalone crate |
| `docs/MIND_MATRIX_ARCHITECTURE.md` | The 64 minds as parameter space (foundation the 65th Mind builds on) |
| `docs/CLOSED_LOOP_SOCRATIC_DESIGN.md` | Signal-guided question selection (feeds into training) |
| `docs/DISTRIBUTED_MIND_SYSTEM.md` | KV cache architecture (the 64 minds that the 65th emerges from) |

---

## The Name

The concept has been called different things in different documents:

| Name | Where Used | What It Refers To |
|------|-----------|-------------------|
| **65th Mind** | This folder, CLAUDE.md | The emergent identity — the canonical name |
| **NeurotransmitterModel** | Rust code, README.md | The 41K-param model that IS the 65th Mind (implementation name) |
| **Identity Model** | 12 superseded docs | Earlier name for the same concept |
| **Emergent Mind Model** | 2 superseded docs | Emphasizes the emergence aspect |
| **Emergent Identity** | Database tables, code | The database representation of the 65th Mind |

The correct name is **65th Mind**. The implementation is the **NeurotransmitterModel**. Everything else is historical.
