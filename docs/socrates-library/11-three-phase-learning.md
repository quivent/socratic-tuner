# 11 — Three-Phase Learning Model

Theoretical framework for how learning occurs during Socratic discourse. This connects the signal pipeline (02) to the training loop (03).

## The Three Phases

Each discourse turn passes through three sequential phases:

### Phase 1: Encoding

Input arrives and patterns form in the KV cache.

- **Active zones**: GLU (excitation), ACh (attention/retrieval), NE (focus)
- **Suppressed**: GABA (inhibition low — system is open to new input)
- **Weight state**: Plastic, ready to change

The model is taking in new information. The KV cache fills with patterns from the prompt. Analogous to waking attention in neuroscience.

### Phase 2: Evaluation

The model generates a response and the system evaluates quality.

- **Active zones**: DA (reward signal), NE (salience), 5-HT (stability)
- **Neutral**: GLU, GABA

The DA signal identifies *which* patterns led to improved predictions. The DA aggregate (`0.5*quality + 0.25*novelty + 0.25*coherence`) marks turns for retention.

Key insight: DA identifies **what** to remember, not **when** to remember it.

### Phase 3: Consolidation

Patterns freeze into weight updates (LoRA adapters).

- **Active zones**: GABA (clarity/consolidation state), 5-HT (stability)
- **Suppressed**: GLU (reduce intake of new input)

Consolidation proceeds only if GABA exceeds threshold (clarity achieved). DA-weighted patterns are projected into LoRA weight updates via the steering vector.

## GABA: State, Not Trigger

The GABA zone measures consolidation **readiness** (a state), not the consolidation **signal** (a trigger). This distinction resolves an apparent paradox:

- Benzodiazepines enhance GABA activity → produce amnesia
- If GABA *triggered* consolidation, enhancing it should *improve* memory
- Resolution: GABA measures clarity. Learning *during* high GABA = can't form new patterns (the system is closed to input). High GABA *after* encoding = consolidation can proceed because the signal is clear.

This maps to the observation that GABA zone deltas are **negative** during encoding (layers 10-20 show -2.5% delta). The system is actively suppressing inhibition to remain open.

## Phase Ordering Constraint

The phases must occur in sequence: Encode → Evaluate → Consolidate.

- GABA must be **low** during encoding (intake new patterns)
- GABA must be **high** during consolidation (freeze patterns)

This is why Socratic dialogue structure matters:
- Question from a mind = encoding phase (new input)
- LLM response = evaluation phase (generate + measure DA)
- Pause between turns = consolidation window

## Connection to Training Loop

When Phase 2 produces a DA aggregate above `min_weight_floor` (default 0.05), the turn becomes a `TrainingCandidate`. When enough candidates accumulate (`batch_size`), Phase 3 executes:

1. NeurotransmitterModel processes the batch → steering vector
2. Steering vector + training data → Socratic server
3. Server produces LoRA adapter
4. Adapter loaded → base model behavior shifts

See `03-training-loop.md` for implementation details.

## Status

This is a theoretical framework with positive experimental correlation but not a proven causal model. The zone-to-neurotransmitter mapping is analogical. See `02-signal-pipeline.md` Step 3 for the actual zone computations.
