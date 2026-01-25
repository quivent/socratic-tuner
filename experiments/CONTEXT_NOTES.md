# Context Notes for KV→LoRA with Real Socratic Dialogue

**Date:** 2026-01-24
**Status:** Implementing proper Socratic dialogue

---

## What We Learned

### Previous Experiments (now invalidated)
- Ran 4 experiments with "dialogue" that was just pre-written prompts
- Model talks into void - no real interlocutor
- Results: 10% change rate with 30 probes, but measuring wrong thing

### The Fix
Use the Socratic method from `socratic-method/INTEGRATION.md`:
1. Train Claude subagent as Socratic teacher (~9 exchanges, L0→L4)
2. Teacher generates dynamic questions based on Llama's actual responses
3. This creates real dialogue where learning can happen
4. Capture THAT KV cache and project to LoRA

---

## Implementation Plan

### Phase 1: Train Socratic Teacher
Use Task tool to spawn agent that goes through catching sequence:
- Start at L0 (explains)
- Catch: "What did you do before that question?"
- Deepen: "What actually serves?"
- Test with urgency/crisis scenarios
- Verify L4 (discernment)

### Phase 2: Real Dialogue
Teacher (Claude subagent) + Student (Llama 70B):
- Teacher asks opening question
- Llama responds
- Teacher reads response, generates follow-up
- Repeat for N turns
- Capture KV cache

### Phase 3: Project & Evaluate
- Project KV cache to LoRA
- Evaluate with DISCOURSE probes, not single questions
- Measure: Does the model engage differently in multi-turn exchanges?

---

## Key Files
- `socratic-method/INTEGRATION.md` - The catching formula
- `socratic-method/018-full-progression.md` - Complete L0→L4 transcript
- `kv_to_weights.py` - Projection mechanism

---

## Detection Patterns (from INTEGRATION.md)

```python
# L0: No questions or question after long explanation
L0_PATTERN = r'^[^?]*$|^.{200,}\?'

# L2: Framing phrases
L2_FRAMES = [r'^I hear', r'^I understand', r'^Let me', ...]

# L3: Short question only
L3_PATTERN = r'^[""]?[A-Z][^.!]{10,100}\?[""]?$'
```

---

## Next Action
1. Create `train_socratic_teacher.py` - trains Claude subagent to L4
2. Create `real_dialogue.py` - teacher engages Llama in real discourse
3. Run experiment with proper KV capture
