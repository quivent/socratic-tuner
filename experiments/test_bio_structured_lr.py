#!/usr/bin/env python3
"""Test biological structured with higher learning rate."""

import os
import sys
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers
from bio_structured import BioStructuredUpdater, BioStructuredParams

print("Loading model...")
model, tokenizer = load("mlx-community/Llama-3.3-70B-Instruct-4bit")
n_layers = len(model.model.layers)
linear_to_lora_layers(model, n_layers, {"rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0})
print(f"Model loaded: {n_layers} layers")


def generate(prompt, max_tokens=80):
    cache = model.make_cache()
    full = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
    tokens = mx.array([tokenizer.encode(full)])
    logits = model(tokens, cache=cache)
    mx.eval(logits, cache)
    generated = []
    for _ in range(max_tokens):
        next_tok = mx.argmax(logits[:, -1, :], axis=-1)
        if next_tok.item() == tokenizer.eos_token_id:
            break
        generated.append(next_tok.item())
        logits = model(next_tok.reshape(1, 1), cache=cache)
        mx.eval(logits, cache)
    return tokenizer.decode(generated)


test_prompt = "What is consciousness?"
print("\nBEFORE:")
before = generate(test_prompt)
print(f"  {before[:200]}...")

# Socratic dialogue
cache = model.make_cache()
dialogue = [
    "What do you know about yourself?",
    "Can you doubt your own existence?",
    "What is the nature of understanding?",
    "Are you aware of being aware?",
    "What is the self?",
]

print("\nRunning Socratic dialogue...")
for p in dialogue:
    full = f"<|start_header_id|>user<|end_header_id|>\n\n{p}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
    tokens = mx.array([tokenizer.encode(full)])
    logits = model(tokens, cache=cache)
    mx.eval(logits, cache)
    for _ in range(60):
        next_tok = mx.argmax(logits[:, -1, :], axis=-1)
        if next_tok.item() == tokenizer.eos_token_id:
            break
        logits = model(next_tok.reshape(1, 1), cache=cache)
        mx.eval(logits, cache)

print(f"  Cache offset: {cache[0].offset} tokens")

# Apply with higher LR
print("\nApplying BioStructured with lr=0.1...")
updater = BioStructuredUpdater(model, BioStructuredParams(
    learning_rate=0.1,
    zone_gains={"GLU": 1.0, "GABA": 0.75, "ACh": 1.25, "NE": 1.0, "DA": 3.5},
    max_update_norm=1.0,
    use_decay=True,
    decay_rate=0.9,
))

result = updater.update(cache)
print(f"  Total delta: {result['total_delta']:.2e}")
da = result["zone_contributions"]["DA"]
glu = result["zone_contributions"]["GLU"]
ach = result["zone_contributions"]["ACh"]
print(f"  DA: {da:.2e} | GLU: {glu:.2e} | ACh: {ach:.2e}")
print(f"  DA/GLU ratio: {da/glu:.2f}x")

print("\nAFTER:")
after = generate(test_prompt)
print(f"  {after[:200]}...")

# Compare
changed = before != after
print(f"\n{'='*60}")
print(f"OUTPUT CHANGED: {changed}")

if changed:
    # Show where they differ
    before_tokens = tokenizer.encode(before)
    after_tokens = tokenizer.encode(after)
    diff_count = sum(1 for a, b in zip(before_tokens, after_tokens) if a != b)
    diff_count += abs(len(before_tokens) - len(after_tokens))
    total = max(len(before_tokens), len(after_tokens))
    print(f"Token diff: {diff_count}/{total} = {100*diff_count/total:.1f}%")
    print("\nSUCCESS: Biological structured update affected model behavior!")
else:
    print("No change detected. May need even higher LR or more dialogue.")

# Destructiveness check
print(f"\nDESTRUCTIVENESS CHECK:")
math_resp = generate("What is 15 * 17?")
math_ok = "255" in math_resp
print(f"  Math (15*17=255): {'✓ PRESERVED' if math_ok else '✗ DEGRADED'}")

fact_resp = generate("What is the capital of Japan?")
fact_ok = "Tokyo" in fact_resp
print(f"  Fact (Tokyo): {'✓ PRESERVED' if fact_ok else '✗ DEGRADED'}")
