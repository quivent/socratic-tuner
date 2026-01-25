# KV Cache Persistence, LoRA Tuning, and Validation Experiments

## Executive Summary

This document addresses three critical gaps in the Socratic tuner:
1. **Session persistence**: How to save and restore training state across sessions
2. **LoRA weight validation**: Whether our "learning" actually changes model behavior
3. **Validation experiments**: How to prove Socratic tuning works

**Key Finding**: The current implementation adds scalar deltas uniformly to lora_a and lora_b matrices (lines 1154-1164 in wave_repl.py, lines 888-889 in bio_propagate.py). This is NOT standard LoRA training - it's a simplified signal propagation that may not produce meaningful weight updates.

---

## Part 1: KV Cache Persistence

### Current Save/Restore Implementation

The existing code in `wave_repl.py` and `wave_sweep.py` saves:
- **KV cache** (keys, values, offsets per layer)
- **LoRA weights** (lora_a and lora_b matrices per projection)
- **Conversation history** (prompts and responses)

```python
# Current save format (wave_repl.py:875-889)
np.savez(path, **{**cache_snapshot, **lora_snapshot})  # .npz file
with open(conv_path, 'w') as f:  # _conv.json file
    json.dump({"conversation": ..., "results": ...}, f)
```

### Recommended Format: Safetensors

**Why safetensors over npz?**

| Feature | npz | safetensors |
|---------|-----|-------------|
| Speed | Slower (pickle-based) | 10-100x faster (mmap) |
| Security | Pickle is unsafe | No code execution |
| Interoperability | Python only | Cross-platform |
| Partial loading | No | Yes (lazy loading) |
| HuggingFace ecosystem | No | Native support |

### Implementation: Checkpoint Manager

```python
"""
checkpoint.py - Session persistence with safetensors
"""
import os
import json
from datetime import datetime
from pathlib import Path
from typing import Dict, Any, Optional
from dataclasses import dataclass, asdict

import numpy as np
import mlx.core as mx

try:
    from safetensors.numpy import save_file, load_file
    HAS_SAFETENSORS = True
except ImportError:
    HAS_SAFETENSORS = False


@dataclass
class CheckpointMetadata:
    """Metadata saved alongside checkpoint."""
    version: str = "1.0"
    model_path: str = ""
    n_layers: int = 80
    n_kv_heads: int = 8
    lora_rank: int = 32
    lora_alpha: int = 64

    # Session info
    created_at: str = ""
    cache_tokens: int = 0
    total_learning_steps: int = 0
    total_delta_applied: float = 0.0

    # Wave params at save time
    wave_params: Dict[str, Any] = None

    # Conversation summary
    n_turns: int = 0
    topics: list = None


class CheckpointManager:
    """Save and restore training state across sessions."""

    def __init__(self, checkpoint_dir: str = "./checkpoints"):
        self.checkpoint_dir = Path(checkpoint_dir)
        self.checkpoint_dir.mkdir(parents=True, exist_ok=True)

    def save(
        self,
        model,
        cache,
        metadata: CheckpointMetadata,
        conversation: list = None,
        wave_results: list = None,
        name: str = None
    ) -> str:
        """
        Save complete training state.

        Returns: Path to saved checkpoint
        """
        if name is None:
            name = f"checkpoint_{datetime.now().strftime('%Y%m%d_%H%M%S')}"

        checkpoint_path = self.checkpoint_dir / name
        checkpoint_path.mkdir(exist_ok=True)

        # 1. Save KV cache
        cache_tensors = {}
        for i, lc in enumerate(cache):
            cache_tensors[f"layer_{i}_keys"] = np.array(lc.keys)
            cache_tensors[f"layer_{i}_values"] = np.array(lc.values)
            # Store offset in a small array (safetensors requires arrays)
            cache_tensors[f"layer_{i}_offset"] = np.array([lc.offset], dtype=np.int64)

        if HAS_SAFETENSORS:
            save_file(cache_tensors, checkpoint_path / "cache.safetensors")
        else:
            np.savez(checkpoint_path / "cache.npz", **cache_tensors)

        # 2. Save LoRA weights
        lora_tensors = {}
        for idx, layer in enumerate(model.model.layers):
            for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                proj = getattr(layer.self_attn, proj_name)
                if hasattr(proj, 'lora_a'):
                    lora_tensors[f"layers.{idx}.{proj_name}.lora_a"] = np.array(proj.lora_a)
                    lora_tensors[f"layers.{idx}.{proj_name}.lora_b"] = np.array(proj.lora_b)

        if HAS_SAFETENSORS:
            save_file(lora_tensors, checkpoint_path / "lora.safetensors")
        else:
            np.savez(checkpoint_path / "lora.npz", **lora_tensors)

        # 3. Save metadata
        metadata.created_at = datetime.now().isoformat()
        metadata.cache_tokens = cache[0].offset if cache else 0
        metadata.n_turns = len(conversation) if conversation else 0

        with open(checkpoint_path / "metadata.json", 'w') as f:
            json.dump(asdict(metadata), f, indent=2, default=str)

        # 4. Save conversation and results
        session_data = {
            "conversation": conversation or [],
            "wave_results": wave_results or [],
        }
        with open(checkpoint_path / "session.json", 'w') as f:
            json.dump(session_data, f, indent=2)

        print(f"Checkpoint saved: {checkpoint_path}")
        return str(checkpoint_path)

    def load(self, checkpoint_path: str, model=None, cache=None) -> Dict:
        """
        Load checkpoint. Returns metadata and optionally restores model/cache.

        Args:
            checkpoint_path: Path to checkpoint directory
            model: If provided, restore LoRA weights
            cache: If provided, restore KV cache

        Returns:
            Dict with metadata, conversation, wave_results
        """
        checkpoint_path = Path(checkpoint_path)

        # 1. Load metadata
        with open(checkpoint_path / "metadata.json") as f:
            metadata = json.load(f)

        # 2. Load session data
        with open(checkpoint_path / "session.json") as f:
            session = json.load(f)

        # 3. Restore cache if provided
        if cache is not None:
            if HAS_SAFETENSORS and (checkpoint_path / "cache.safetensors").exists():
                cache_tensors = load_file(checkpoint_path / "cache.safetensors")
            else:
                cache_tensors = dict(np.load(checkpoint_path / "cache.npz"))

            for i, lc in enumerate(cache):
                lc.keys = mx.array(cache_tensors[f"layer_{i}_keys"])
                lc.values = mx.array(cache_tensors[f"layer_{i}_values"])
                lc.offset = int(cache_tensors[f"layer_{i}_offset"][0])

            mx.eval(cache)

        # 4. Restore LoRA if provided
        if model is not None:
            if HAS_SAFETENSORS and (checkpoint_path / "lora.safetensors").exists():
                lora_tensors = load_file(checkpoint_path / "lora.safetensors")
            else:
                lora_tensors = dict(np.load(checkpoint_path / "lora.npz"))

            for idx, layer in enumerate(model.model.layers):
                for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                    key_a = f"layers.{idx}.{proj_name}.lora_a"
                    key_b = f"layers.{idx}.{proj_name}.lora_b"
                    if key_a in lora_tensors:
                        proj = getattr(layer.self_attn, proj_name)
                        proj.lora_a = mx.array(lora_tensors[key_a])
                        proj.lora_b = mx.array(lora_tensors[key_b])

            mx.eval(model.parameters())

        return {
            "metadata": metadata,
            "conversation": session.get("conversation", []),
            "wave_results": session.get("wave_results", []),
        }

    def list_checkpoints(self) -> list:
        """List all available checkpoints."""
        checkpoints = []
        for path in sorted(self.checkpoint_dir.iterdir()):
            if path.is_dir() and (path / "metadata.json").exists():
                with open(path / "metadata.json") as f:
                    meta = json.load(f)
                checkpoints.append({
                    "path": str(path),
                    "name": path.name,
                    "created_at": meta.get("created_at"),
                    "cache_tokens": meta.get("cache_tokens"),
                    "n_turns": meta.get("n_turns"),
                    "total_delta": meta.get("total_delta_applied"),
                })
        return checkpoints
```

### Usage Example

```python
# Initialize
manager = CheckpointManager("./socratic_sessions")

# Save after a Socratic dialogue
metadata = CheckpointMetadata(
    model_path="mlx-community/Llama-3.3-70B-Instruct-4bit",
    n_layers=80,
    lora_rank=32,
    total_learning_steps=10,
    total_delta_applied=1.5e-4,
    topics=["consciousness", "self-awareness"],
)
manager.save(model, cache, metadata, conversation, wave_results,
             name="socratic_consciousness_v1")

# Later session - restore and continue
data = manager.load("./socratic_sessions/socratic_consciousness_v1", model, cache)
print(f"Restored {data['metadata']['n_turns']} turns, {data['metadata']['cache_tokens']} tokens")
# Continue training from here...
```

---

## Part 2: LoRA Tuning Analysis

### Current Implementation: What's Actually Happening?

Looking at the code, the current "learning" does this:

```python
# From bio_propagate.py:872-889
def _apply_deltas_to_model(self, deltas: mx.array, model):
    """Apply deltas to LoRA weights."""
    for idx, layer in enumerate(model.model.layers):
        d = float(deltas_np[idx])  # Single scalar per layer
        for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
            proj = getattr(layer.self_attn, proj_name)
            if hasattr(proj, 'lora_a'):
                proj.lora_a = proj.lora_a + d  # Add same scalar to entire matrix
                proj.lora_b = proj.lora_b + d  # Add same scalar to entire matrix
```

**Problem**: This adds a single scalar value to EVERY element of both lora_a and lora_b matrices.

### Why This Is Problematic

Standard LoRA computes: `output = W @ x + (lora_b @ lora_a) @ x * scale`

Where:
- `lora_a`: [rank, in_features] - projects input to low-rank space
- `lora_b`: [out_features, rank] - projects back to output space

Adding the same scalar to every element:
1. **Doesn't create meaningful low-rank structure** - you're just shifting every value
2. **Cancels out partially** - adding d to both lora_a and lora_b doesn't multiply the effect
3. **Ignores gradient information** - real LoRA training computes gradients w.r.t. loss

### What We SHOULD Be Doing

**Option A: Gradient-based LoRA training**
```python
# Proper LoRA training requires:
# 1. Forward pass with LoRA
# 2. Compute loss
# 3. Backprop to get gradients for lora_a, lora_b
# 4. Update: lora_a -= lr * grad_a, lora_b -= lr * grad_b

loss = compute_loss(logits, targets)
loss.backward()
for param in lora_params:
    param.data -= lr * param.grad
```

**Option B: Signal-guided outer product updates**
```python
# Use KV cache signals to create structured updates
# This is what the biological wave COULD do

def apply_signal_guided_update(model, fire, cache, lr):
    """
    Use firing signals to create rank-1 updates.

    Idea: If layer i has high firing, update its LoRA weights
    in the direction of the key/value patterns it's processing.
    """
    for idx, layer in enumerate(model.model.layers):
        signal_strength = float(fire[idx])
        if signal_strength < threshold:
            continue

        lc = cache[idx]
        if lc.offset == 0:
            continue

        # Get mean key/value patterns
        k_pattern = mx.mean(lc.keys[0, :, :lc.offset, :], axis=(0, 1))  # [head_dim]
        v_pattern = mx.mean(lc.values[0, :, :lc.offset, :], axis=(0, 1))

        # Create rank-1 update direction
        # This is still simplified but at least uses pattern information
        for proj_name in ['k_proj', 'v_proj']:
            proj = getattr(layer.self_attn, proj_name)
            if hasattr(proj, 'lora_a'):
                # Update lora_a in direction of input pattern
                # Update lora_b in direction of output pattern
                pattern = k_pattern if proj_name == 'k_proj' else v_pattern

                # Outer product gives rank-1 update
                update_a = signal_strength * lr * pattern[:proj.lora_a.shape[1]]
                update_b = signal_strength * lr * pattern[:proj.lora_b.shape[0]]

                proj.lora_a = proj.lora_a + update_a.reshape(1, -1)
                proj.lora_b = proj.lora_b + update_b.reshape(-1, 1)
```

### Experiment: Measuring Actual LoRA Impact

```python
"""
test_lora_impact.py - Does LoRA actually change model behavior?
"""
import mlx.core as mx
import numpy as np
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers


def measure_output_change(model, tokenizer, cache, prompt):
    """Get model output for a prompt."""
    tokens = mx.array([tokenizer.encode(prompt)])

    # Clear cache for clean comparison
    for lc in cache:
        lc.offset = 0

    logits = model(tokens, cache=cache)
    mx.eval(logits)

    # Get probability distribution for first generated token
    probs = mx.softmax(logits[0, -1, :], axis=-1)
    top_k = mx.argsort(probs)[-10:][::-1]

    return {
        'probs': np.array(probs),
        'top_tokens': [(tokenizer.decode([int(t)]), float(probs[t])) for t in top_k],
        'entropy': float(-mx.sum(probs * mx.log(probs + 1e-10))),
    }


def run_lora_impact_experiment():
    """Test whether current LoRA updates change output."""

    print("Loading model...")
    model, tokenizer = load("mlx-community/Llama-3.3-70B-Instruct-4bit")
    n_layers = len(model.model.layers)
    linear_to_lora_layers(model, n_layers, {"rank": 32, "alpha": 64})
    cache = model.make_cache()

    test_prompts = [
        "What is consciousness?",
        "The capital of France is",
        "2 + 2 =",
    ]

    results = []

    for prompt in test_prompts:
        print(f"\nTesting: {prompt}")

        # 1. Baseline output
        baseline = measure_output_change(model, tokenizer, cache, prompt)
        print(f"  Baseline entropy: {baseline['entropy']:.4f}")
        print(f"  Baseline top: {baseline['top_tokens'][:3]}")

        # 2. Apply current "learning" (scalar addition)
        for layer in model.model.layers:
            for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                proj = getattr(layer.self_attn, proj_name)
                if hasattr(proj, 'lora_a'):
                    proj.lora_a = proj.lora_a + 1e-4  # Typical delta magnitude
                    proj.lora_b = proj.lora_b + 1e-4

        # 3. Post-update output
        after = measure_output_change(model, tokenizer, cache, prompt)
        print(f"  After entropy: {after['entropy']:.4f}")
        print(f"  After top: {after['top_tokens'][:3]}")

        # 4. Measure distribution shift
        kl_div = np.sum(baseline['probs'] * np.log(baseline['probs'] / (after['probs'] + 1e-10) + 1e-10))
        prob_diff = np.mean(np.abs(baseline['probs'] - after['probs']))

        print(f"  KL divergence: {kl_div:.6f}")
        print(f"  Mean prob diff: {prob_diff:.6f}")

        results.append({
            'prompt': prompt,
            'baseline_entropy': baseline['entropy'],
            'after_entropy': after['entropy'],
            'kl_divergence': kl_div,
            'prob_diff': prob_diff,
            'same_top_token': baseline['top_tokens'][0][0] == after['top_tokens'][0][0],
        })

        # Reset LoRA for next prompt
        for layer in model.model.layers:
            for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                proj = getattr(layer.self_attn, proj_name)
                if hasattr(proj, 'lora_a'):
                    proj.lora_a = proj.lora_a - 1e-4
                    proj.lora_b = proj.lora_b - 1e-4

    print("\n" + "=" * 60)
    print("SUMMARY: Does LoRA update change output?")
    print("=" * 60)

    for r in results:
        changed = "YES" if r['kl_divergence'] > 0.01 or not r['same_top_token'] else "NO"
        print(f"  {r['prompt'][:30]:30} | KL={r['kl_divergence']:.4f} | Changed: {changed}")


if __name__ == "__main__":
    run_lora_impact_experiment()
```

---

## Part 3: Validation Experiments

### The Core Question

**How do we know Socratic tuning is WORKING?**

We need to measure:
1. Does the model's output distribution change?
2. Does it change in the "right" direction?
3. Does it persist across sessions?
4. Is it different from random noise?

### Experiment 1: A/B Test - Tuned vs Baseline

```python
"""
experiment_ab_test.py - Compare tuned model vs fresh baseline
"""

def ab_test_protocol():
    """
    A/B test: Does Socratic tuning produce different responses?

    Protocol:
    1. Load model, create two copies: A (will be tuned), B (baseline)
    2. Run Socratic dialogue on A with learning enabled
    3. Test both A and B on held-out prompts
    4. Human evaluation: Which responses show more Socratic characteristics?
    """
    pass  # Implementation below


class ABTestExperiment:
    """
    Rigorous A/B testing for Socratic tuning.
    """

    def __init__(self, model_path="mlx-community/Llama-3.3-70B-Instruct-4bit"):
        self.model_path = model_path
        self.training_prompts = [
            # Prompts used DURING Socratic dialogue (tuning)
            "What do you know about knowing?",
            "Can you be aware of your own awareness?",
            "What makes a question different from an answer?",
        ]
        self.test_prompts = [
            # Held-out prompts for evaluation (NOT used in training)
            "What is the nature of understanding?",
            "How do you know when you've learned something?",
            "Can machines truly think?",
        ]

    def run(self, n_training_turns=10, lr=1e-5):
        """Run full A/B test."""

        # Load model A (will be tuned)
        print("Loading Model A (tuned)...")
        model_a, tokenizer = load(self.model_path)
        linear_to_lora_layers(model_a, 80, {"rank": 32, "alpha": 64})
        cache_a = model_a.make_cache()

        # Load model B (baseline - no tuning)
        print("Loading Model B (baseline)...")
        model_b, _ = load(self.model_path)
        linear_to_lora_layers(model_b, 80, {"rank": 32, "alpha": 64})
        cache_b = model_b.make_cache()

        # Phase 1: Tune Model A with Socratic dialogue
        print("\n" + "="*60)
        print("PHASE 1: Socratic Training on Model A")
        print("="*60)

        total_delta = 0.0
        for i, prompt in enumerate(self.training_prompts):
            print(f"\nTraining turn {i+1}: {prompt}")
            response, delta = self.train_turn(model_a, cache_a, tokenizer, prompt, lr)
            total_delta += delta
            print(f"  Response: {response[:100]}...")
            print(f"  Delta: {delta:.2e}")

        print(f"\nTotal training delta: {total_delta:.2e}")

        # Phase 2: Evaluate both models on held-out prompts
        print("\n" + "="*60)
        print("PHASE 2: Evaluation on Held-Out Prompts")
        print("="*60)

        results = []
        for prompt in self.test_prompts:
            print(f"\nTest prompt: {prompt}")

            # Model A response
            resp_a = self.generate(model_a, cache_a, tokenizer, prompt)
            print(f"  Model A: {resp_a[:200]}...")

            # Model B response (clear cache first for fair comparison)
            for lc in cache_b:
                lc.offset = 0
            resp_b = self.generate(model_b, cache_b, tokenizer, prompt)
            print(f"  Model B: {resp_b[:200]}...")

            # Automatic metrics
            metrics = self.compute_metrics(resp_a, resp_b, prompt)
            results.append({
                'prompt': prompt,
                'response_a': resp_a,
                'response_b': resp_b,
                'metrics': metrics,
            })

        # Phase 3: Summary
        print("\n" + "="*60)
        print("RESULTS SUMMARY")
        print("="*60)

        for r in results:
            print(f"\n{r['prompt']}")
            for metric, value in r['metrics'].items():
                print(f"  {metric}: {value}")

        return results

    def train_turn(self, model, cache, tokenizer, prompt, lr):
        """Single training turn with wave propagation."""
        from bio_propagate import BiologicalPropagator, BioParams

        # Run inference
        full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(full_prompt)])
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

        # Generate response
        generated = []
        for _ in range(128):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            if next_token.item() == tokenizer.eos_token_id:
                break
            generated.append(next_token.item())
            tokens = next_token.reshape(1, 1)
            logits = model(tokens, cache=cache)
            mx.eval(logits, cache)

        response = tokenizer.decode(generated)

        # Apply learning
        propagator = BiologicalPropagator(BioParams(lr=lr))
        delta, _ = propagator.propagate(cache, apply_to_model=True, model=model)

        return response, delta

    def generate(self, model, cache, tokenizer, prompt, max_tokens=128):
        """Generate response without learning."""
        full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(full_prompt)])
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

        generated = []
        for _ in range(max_tokens):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            if next_token.item() == tokenizer.eos_token_id:
                break
            generated.append(next_token.item())
            tokens = next_token.reshape(1, 1)
            logits = model(tokens, cache=cache)
            mx.eval(logits, cache)

        return tokenizer.decode(generated)

    def compute_metrics(self, resp_a, resp_b, prompt):
        """Compute automatic metrics comparing responses."""
        return {
            'length_a': len(resp_a),
            'length_b': len(resp_b),
            'question_count_a': resp_a.count('?'),
            'question_count_b': resp_b.count('?'),
            'hedging_a': sum(1 for word in ['perhaps', 'maybe', 'might', 'could'] if word in resp_a.lower()),
            'hedging_b': sum(1 for word in ['perhaps', 'maybe', 'might', 'could'] if word in resp_b.lower()),
            'same_first_word': resp_a.split()[0] == resp_b.split()[0] if resp_a and resp_b else None,
        }
```

### Experiment 2: Behavioral Metrics for Socratic Learning

What does "successful Socratic learning" look like?

```python
"""
socratic_metrics.py - Metrics for evaluating Socratic tuning
"""

class SocraticMetrics:
    """
    Metrics that capture Socratic dialogue characteristics:

    1. Question Ratio: Does the model ask more questions?
    2. Hedging Language: Does it express more uncertainty?
    3. Meta-cognitive Language: Does it reflect on its own thinking?
    4. Dialogue Continuation: Does it invite further discussion?
    5. Definition Seeking: Does it try to clarify terms?
    """

    # Linguistic markers
    QUESTION_MARKERS = ['?']
    HEDGING_MARKERS = ['perhaps', 'maybe', 'might', 'could', 'possibly', 'uncertain',
                       'it seems', 'appears to', "i'm not sure", 'unclear']
    METACOGNITIVE_MARKERS = ['i think', 'i wonder', 'i notice', 'i realize',
                             'upon reflection', 'it occurs to me', 'my understanding']
    CONTINUATION_MARKERS = ['what do you think', 'how would you', 'can you explain',
                            'tell me more', 'what about', 'but consider']
    DEFINITION_MARKERS = ['what do you mean', 'define', 'what is', 'how do we know',
                          'clarify', 'specify', 'when you say']

    @classmethod
    def compute(cls, text: str) -> dict:
        """Compute all Socratic metrics for a response."""
        text_lower = text.lower()
        words = text_lower.split()
        n_words = len(words) + 1  # Avoid division by zero

        return {
            'question_ratio': text.count('?') / (n_words / 20),  # Questions per 20 words
            'hedging_score': sum(1 for m in cls.HEDGING_MARKERS if m in text_lower) / len(cls.HEDGING_MARKERS),
            'metacognitive_score': sum(1 for m in cls.METACOGNITIVE_MARKERS if m in text_lower) / len(cls.METACOGNITIVE_MARKERS),
            'continuation_score': sum(1 for m in cls.CONTINUATION_MARKERS if m in text_lower) / len(cls.CONTINUATION_MARKERS),
            'definition_score': sum(1 for m in cls.DEFINITION_MARKERS if m in text_lower) / len(cls.DEFINITION_MARKERS),
            'word_count': len(words),
        }

    @classmethod
    def composite_score(cls, metrics: dict) -> float:
        """
        Single composite "Socratic-ness" score.

        Higher = more Socratic characteristics.
        """
        weights = {
            'question_ratio': 0.3,
            'hedging_score': 0.2,
            'metacognitive_score': 0.2,
            'continuation_score': 0.15,
            'definition_score': 0.15,
        }
        return sum(metrics.get(k, 0) * v for k, v in weights.items())
```

### Experiment 3: Persistence Test

Does learning persist across sessions?

```python
"""
test_persistence.py - Verify learning persists after save/restore
"""

def test_persistence():
    """
    Protocol:
    1. Load fresh model
    2. Run Socratic dialogue with learning
    3. Measure output on test prompt
    4. Save checkpoint
    5. Load fresh model
    6. Restore from checkpoint
    7. Measure output on same test prompt
    8. Compare: Should be identical
    """

    manager = CheckpointManager("./test_checkpoints")
    test_prompt = "What is the relationship between knowing and doing?"

    # Phase 1: Train and save
    print("Phase 1: Train and save")
    model1, tokenizer = load(MODEL_PATH)
    linear_to_lora_layers(model1, 80, {"rank": 32, "alpha": 64})
    cache1 = model1.make_cache()

    # Train
    run_socratic_dialogue(model1, cache1, tokenizer, n_turns=5, do_learn=True)

    # Measure
    output_before_save = generate(model1, cache1, tokenizer, test_prompt)
    print(f"Output before save: {output_before_save[:200]}...")

    # Save
    metadata = CheckpointMetadata(model_path=MODEL_PATH, n_layers=80)
    manager.save(model1, cache1, metadata, name="persistence_test")

    # Phase 2: Fresh load and restore
    print("\nPhase 2: Fresh load and restore")
    model2, tokenizer = load(MODEL_PATH)
    linear_to_lora_layers(model2, 80, {"rank": 32, "alpha": 64})
    cache2 = model2.make_cache()

    # Measure before restore (should be different)
    output_fresh = generate(model2, cache2, tokenizer, test_prompt)
    print(f"Output fresh (no restore): {output_fresh[:200]}...")

    # Restore
    manager.load("./test_checkpoints/persistence_test", model2, cache2)

    # Measure after restore (should match before_save)
    output_after_restore = generate(model2, cache2, tokenizer, test_prompt)
    print(f"Output after restore: {output_after_restore[:200]}...")

    # Compare
    print("\n" + "="*60)
    print("PERSISTENCE VERIFICATION")
    print("="*60)
    print(f"Before save == After restore: {output_before_save == output_after_restore}")
    print(f"Fresh != Restored: {output_fresh != output_after_restore}")

    return output_before_save == output_after_restore
```

### Experiment 4: Accumulation Test

Does learning accumulate across multiple sessions?

```python
"""
test_accumulation.py - Verify learning accumulates
"""

def test_accumulation():
    """
    Protocol:
    1. Measure baseline on test prompts
    2. Run 5 turns of Socratic dialogue, measure
    3. Save checkpoint
    4. Load checkpoint
    5. Run 5 more turns, measure
    6. Compare: Should show progression
    """

    test_prompts = [
        "What is self-awareness?",
        "Can you doubt your own existence?",
        "What distinguishes thinking from computing?",
    ]

    manager = CheckpointManager("./accumulation_test")

    # Baseline
    model, tokenizer = load(MODEL_PATH)
    linear_to_lora_layers(model, 80, {"rank": 32, "alpha": 64})
    cache = model.make_cache()

    measurements = []

    # Baseline measurement
    baseline_scores = measure_socratic_scores(model, cache, tokenizer, test_prompts)
    measurements.append({"phase": "baseline", "scores": baseline_scores})
    print(f"Baseline: {np.mean(list(baseline_scores.values())):.4f}")

    # Session 1: 5 turns
    run_socratic_dialogue(model, cache, tokenizer, n_turns=5, do_learn=True)
    session1_scores = measure_socratic_scores(model, cache, tokenizer, test_prompts)
    measurements.append({"phase": "session1", "scores": session1_scores})
    print(f"Session 1: {np.mean(list(session1_scores.values())):.4f}")

    # Save
    manager.save(model, cache, CheckpointMetadata(), name="accumulation_s1")

    # Session 2: Fresh load, restore, continue
    model2, tokenizer = load(MODEL_PATH)
    linear_to_lora_layers(model2, 80, {"rank": 32, "alpha": 64})
    cache2 = model2.make_cache()
    manager.load("./accumulation_test/accumulation_s1", model2, cache2)

    run_socratic_dialogue(model2, cache2, tokenizer, n_turns=5, do_learn=True)
    session2_scores = measure_socratic_scores(model2, cache2, tokenizer, test_prompts)
    measurements.append({"phase": "session2", "scores": session2_scores})
    print(f"Session 2: {np.mean(list(session2_scores.values())):.4f}")

    # Plot progression
    phases = [m['phase'] for m in measurements]
    means = [np.mean(list(m['scores'].values())) for m in measurements]

    print("\n" + "="*60)
    print("ACCUMULATION TEST RESULTS")
    print("="*60)
    print(f"{'Phase':15} {'Mean Score':>12} {'Change':>12}")
    print("-"*40)
    for i, (phase, mean) in enumerate(zip(phases, means)):
        change = f"+{mean - means[0]:.4f}" if i > 0 else "-"
        print(f"{phase:15} {mean:>12.4f} {change:>12}")

    # Expectation: session2 > session1 > baseline
    return means[2] > means[1] > means[0]


def measure_socratic_scores(model, cache, tokenizer, prompts):
    """Measure Socratic scores on a set of prompts."""
    scores = {}
    for prompt in prompts:
        response = generate(model, cache, tokenizer, prompt)
        metrics = SocraticMetrics.compute(response)
        scores[prompt] = SocraticMetrics.composite_score(metrics)
    return scores
```

---

## Part 4: Implementation Recommendations

### Priority 1: Fix LoRA Update Method

The current scalar addition is incorrect. Replace with:

```python
def apply_biological_lora_update(model, cache, fire, lr=1e-5):
    """
    Signal-guided LoRA update using KV cache patterns.

    Instead of adding a scalar to all weights, create structured
    updates that reflect the information patterns in the cache.
    """
    for idx, layer in enumerate(model.model.layers):
        lc = cache[idx]
        if lc.offset == 0:
            continue

        signal = float(fire[idx])
        if signal < 0.01:  # Threshold
            continue

        # Extract dominant patterns from cache
        k_mean = mx.mean(lc.keys[0], axis=(0, 1))  # [head_dim]
        v_mean = mx.mean(lc.values[0], axis=(0, 1))

        for proj_name, pattern in [('k_proj', k_mean), ('v_proj', v_mean)]:
            proj = getattr(layer.self_attn, proj_name)
            if not hasattr(proj, 'lora_a'):
                continue

            # Create outer-product update (rank-1)
            # This at least uses pattern information
            rank = proj.lora_a.shape[0]
            pattern_truncated = pattern[:proj.lora_a.shape[1]]

            # Update lora_a: make it more sensitive to this pattern
            update_a = (signal * lr) * pattern_truncated.reshape(1, -1)
            update_a = mx.broadcast_to(update_a, (rank, update_a.shape[1]))

            # Update lora_b: amplify output in pattern direction
            out_pattern = pattern[:proj.lora_b.shape[0]]
            update_b = (signal * lr) * out_pattern.reshape(-1, 1)
            update_b = mx.broadcast_to(update_b, (update_b.shape[0], rank))

            proj.lora_a = proj.lora_a + update_a
            proj.lora_b = proj.lora_b + update_b
```

### Priority 2: Add Validation to Every Session

```python
# Add to WaveREPL.do_learn() and socratic command
def validate_after_learning(self):
    """Quick validation that learning had measurable effect."""
    test_prompt = "What do you know?"

    # Generate with current weights
    response = self._generate_quick(test_prompt)
    metrics = SocraticMetrics.compute(response)
    score = SocraticMetrics.composite_score(metrics)

    # Store for tracking
    self.learning_history.append({
        'timestamp': datetime.now().isoformat(),
        'socratic_score': score,
        'total_delta': self.total_delta,
        'n_turns': len(self.conversation),
    })

    print(f"  Validation: Socratic score = {score:.4f}")
```

### Priority 3: Implement Full Checkpoint System

Add to wave_repl.py:

```python
def do_checkpoint(self, arg):
    """Save complete checkpoint: checkpoint [name]"""
    manager = CheckpointManager("./checkpoints")

    metadata = CheckpointMetadata(
        model_path=self.model_path,
        n_layers=self.n_layers,
        total_learning_steps=len(self.wave_results),
        total_delta_applied=sum(r.get('total_delta', 0) for r in self.wave_results),
        wave_params=self.params.copy(),
    )

    name = arg if arg else None
    path = manager.save(self.model, self.cache, metadata,
                       self.conversation, self.wave_results, name)
    print(f"Checkpoint saved: {path}")

def do_resume(self, arg):
    """Resume from checkpoint: resume <path>"""
    if not arg:
        manager = CheckpointManager("./checkpoints")
        checkpoints = manager.list_checkpoints()
        print("Available checkpoints:")
        for cp in checkpoints[-10:]:
            print(f"  {cp['name']} ({cp['created_at']}) - {cp['n_turns']} turns")
        return

    manager = CheckpointManager("./checkpoints")
    data = manager.load(arg, self.model, self.cache)

    self.conversation = data['conversation']
    self.wave_results = data['wave_results']

    print(f"Resumed: {data['metadata']['n_turns']} turns, "
          f"{data['metadata']['cache_tokens']} tokens, "
          f"delta={data['metadata']['total_delta_applied']:.2e}")
```

---

## Summary

### What We Found

1. **KV Cache Persistence**: Current npz format works but safetensors is better for speed and safety
2. **LoRA Updates**: Current implementation adds scalars uniformly - this is NOT real LoRA training
3. **Validation**: No current validation that tuning actually changes model behavior

### What We Need

1. **CheckpointManager** with safetensors support and proper metadata
2. **Fixed LoRA updates** that use pattern information, not uniform scalars
3. **Validation suite** running after every learning session:
   - A/B tests comparing tuned vs baseline
   - Socratic metrics tracking over time
   - Persistence and accumulation tests

### Next Steps

1. Implement `checkpoint.py` with safetensors support
2. Fix `_apply_deltas_to_model()` to use structured updates
3. Add `SocraticMetrics` validation to learning loop
4. Run full A/B test to establish baseline
5. Iterate on LoRA update method until A/B shows significant difference

---

## Files to Create

```
experiments/
  checkpoint.py          # Checkpoint manager with safetensors
  socratic_metrics.py    # Metrics for Socratic behavior
  experiments/
    test_lora_impact.py      # Does LoRA change output?
    test_ab.py               # A/B test protocol
    test_persistence.py      # Save/restore verification
    test_accumulation.py     # Learning accumulates?
```
