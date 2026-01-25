# Session Context: Socratic Tuner Experiments

**Date:** 2026-01-24
**Purpose:** Context preservation before compaction

---

## What We Built Today

### The Problem We're Solving

Socratic learning WORKS during sessions - the model visibly changes behavior as dialogue progresses. But when the session ends, the KV cache is discarded and learning is lost.

**Goal:** Extract learning from KV cache → Convert to LoRA weight updates → Persist across sessions

### The Critical Bug We Found

The original `bio_propagate.py` did this:
```python
proj.lora_a = proj.lora_a + d  # d is a SCALAR
```

This adds the **same number** to every element - not targeted learning, just a uniform bias shift.

### Three Solutions Implemented

| File | Approach | Key Insight |
|------|----------|-------------|
| `kv_to_weights.py` | KV Delta → SVD → LoRA | Project cache changes into weight space |
| `distill_to_weights.py` | Gradient-based distillation | Train fresh model to match cached model |
| `hebbian_update.py` | K^T @ V co-activation | Strengthen connections that fired together |

All three produce **structured matrix updates**, not scalar shifts.

### Test Framework

`test_persistence.py` - 4-phase validation:
1. BASELINE: Fresh model responses
2. LEARN: Socratic dialogue + weight update
3. SAVE/LOAD: Persist and restore weights
4. VALIDATE: Compare to baseline

Pass criteria: >10% token change, <0.99 cosine similarity, >0.5% perplexity change

### Analysis Tools

`kv_analysis.py` - "KV archaeology":
- Snapshot cache statistics
- Compare before/after
- Identify which layers learned
- Cluster layers (validate zone assumptions)
- Visualize drift

---

## Key Discoveries

### 1. The Fixed Amplifier Problem

V6 biological propagation = 7.84× V1 linear, **regardless of content**.

**Cause:** Row normalization washes out connectivity parameter effects (α, β, γ, τ).

**Solution:** Adaptive gains based on signal variance → 3× more content-responsive

### 2. Zone Mapping is Unvalidated

The neurotransmitter zones (GLU=0-9, GABA=10-19, ACh=20-49, NE=50-69, DA=70-79) are **assumed**, not proven.

Created validation experiments in `docs/LAYER_ASSUMPTIONS.md`

### 3. Parameter Redundancy

- `max_fire` is redundant with `lr` (both scalar multipliers)
- `alpha/beta/gamma` meaningless under normalization
- Zone gains are the real control lever

---

## Files Created/Modified

### New Implementation
- `kv_to_weights.py` - Option A: KV delta projection
- `distill_to_weights.py` - Option C: Distillation training
- `hebbian_update.py` - Option B: Hebbian co-activation
- `test_persistence.py` - Validation framework
- `kv_analysis.py` - Cache analysis tools

### Documentation
- `docs/EXPERIMENT_FINDINGS.md` - Main findings (acronyms expanded)
- `docs/EXPERIMENT_GAPS.md` - What we didn't test
- `docs/LAYER_ASSUMPTIONS.md` - Zone mapping critique
- `docs/PARAMETER_DISSECTION.md` - First principles analysis
- `docs/PERSISTENCE_AND_VALIDATION.md` - Save/restore design
- `docs/ACTION_PLAN.md` - Prioritized next steps

### Modified
- `bio_propagate.py` - Added normalize_connectivity modes, adaptive_gains

---

## The Core Loop We're Building

```
SESSION START
     │
     ▼
┌─────────┐   Socratic    ┌─────────┐
│  Fresh  │───dialogue───▶│ Learned │  ← Learning happens HERE
│  Cache  │   (N turns)   │  Cache  │    (this works)
└─────────┘               └────┬────┘
                               │
                               ▼
                    ┌─────────────────┐
                    │  Extract Signal │  ← THREE OPTIONS NOW
                    │  (KV/Distill/   │
                    │   Hebbian)      │
                    └────────┬────────┘
                             │
                             ▼
                    ┌─────────────────┐
                    │  Update LoRA    │  ← STRUCTURED updates
                    │  (matrix, not   │    (fixed from scalar)
                    │   scalar)       │
                    └────────┬────────┘
                             │
                             ▼
                    ┌─────────────────┐
                    │  Save Weights   │  ← test_persistence.py
                    └────────┬────────┘    validates this
                             │
SESSION END ─────────────────┘

NEXT SESSION
     │
     ▼
┌─────────────────┐
│  Load Weights   │  ← Model starts with prior learning
│  + Fresh Cache  │
└─────────────────┘
```

---

## What's Running Now

Background experiment: `test_persistence.py --test-all`

Testing all three weight update methods to see which actually persists learning.

---

## User's Key Insight

> "I have evidence it learns at least during sessions, the tuning is where we need to aggressively find out if we can preserve. I had mentioned mapping it directly back to the model, this will be hard, but getting the KV cache and underlying implied weight changes would resemble learning via tuning"

The KV cache IS the learning. We need to extract it into weights.

---

## To Resume This Work

1. Read this file for context
2. Check experiment results in `experiments/results/`
3. The three approaches are in `kv_to_weights.py`, `distill_to_weights.py`, `hebbian_update.py`
4. Validation framework is `test_persistence.py`
5. Priority: Find which method actually persists learning
