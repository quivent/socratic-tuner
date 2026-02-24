# Finetuning Test Guide

How to run the closed-loop finetuning pipeline end-to-end.

## What the pipeline does

```
Discourse turns → Real KV cache signals → DA scoring → Candidate queue
    → Batch (32 candidates) → Variance-weighted LoRA training
    → Adapter auto-loaded → Next turn uses finetuned model
```

Each turn also auto-applies a steering vector to shift the model's cognition zone emphasis (fire-and-forget, non-fatal on failure).

---

## Prerequisites

1. **MLX server running** on port 8081 (Socratic backend)
2. **Model loaded** — any Llama Instruct quantized model works. 3B is fastest for testing.
3. **Tauri dev server running** — `npm run tauri dev`

Start the server from the UI (ServerControl panel → Start → pick model → Socratic backend), or from the menu bar app, or manually:

```bash
cd ~/mlx-fork/mlx-lm
python3 socratic_server.py --model mlx-community/Llama-3.2-3B-Instruct-4bit --port 8081
```

Verify it's alive:

```bash
curl http://127.0.0.1:8081/v1/models
```

---

## Step 1: Run discourse to collect candidates

Open the app. Pick a mind (or let the router pick one). Send prompts that provoke substantive responses — the system scores each turn on:

- **Quality** (dopamine peak) — how rewarding was the response
- **Novelty** (ACh peak × 0.5) — how new was the information
- **Coherence** (serotonin score) — how stable was the output

The DA aggregate = `0.5 × quality + 0.25 × novelty + 0.25 × coherence`.

Every turn becomes a training candidate (continuous model — no binary gate). Weight = DA aggregate, floored at 0.05 so nothing is fully erased.

### What to watch in logs

```
[Signals] Fetched real signals: N tokens     ← real KV cache data (good)
[Signals] Failed to fetch real signals...    ← fell back to placeholders (bad — check server)
[Steering] Auto-applied: confidence=0.XXX    ← steering vector sent to server
```

If you only see placeholder warnings, the `/v1/generation_internals` endpoint isn't responding — check the server logs.

### How many turns?

Default batch size is **32**. You need 32 candidates before training will trigger. Each discourse turn = 1 candidate. So: run 32+ turns of discourse.

To check readiness from the JS console:

```js
await window.__TAURI__.invoke('training_loop_readiness')
// → { ready: true, candidates_pending: 35, batch_size: 32, ... }
```

Or check stats:

```js
await window.__TAURI__.invoke('training_loop_stats')
```

### Lowering batch size for quick testing

If you don't want to run 32 turns, lower it:

```js
await window.__TAURI__.invoke('training_loop_set_batch_size', { size: 4 })
```

Now 4 turns is enough.

---

## Step 2: Train

Once you have enough candidates, trigger LoRA training:

```js
await window.__TAURI__.invoke('training_loop_train_lora', {
  request: {
    output_path: '~/.socratic-tuner/adapters/test-run-1',
    base_adapter: null
  }
})
```

This POSTs to `/v1/train/socratic` on the MLX server. Takes 30-120 seconds depending on model size and iteration count.

### What happens

1. Rust collects the top `batch_size` candidates by DA score
2. Applies variance weighting: specialties where the model is weakest get higher weights
3. Sends turns + signals + steering vectors + full config to Python
4. Python builds a `SocraticDataset` with per-example weights from DA signals
5. If steering vectors are present, computes per-layer LoRA alpha scaling (zones that contributed more get higher learning rates)
6. Runs LoRA training: 100 iterations, rank 32, 16 layers, lr 1e-4
7. Saves `adapters.safetensors` + `adapter_config.json`
8. Returns before/after perplexity
9. Rust auto-loads the adapter on the server via `/v1/adapters/load`

### What to watch in logs

```
[Training] Auto-loaded adapter: /path/to/adapters.safetensors   ← success
[Training] Auto-load adapter failed (non-fatal): ...            ← server rejected it
```

### Expected result

```json
{
  "success": true,
  "adapter_path": "~/.socratic-tuner/adapters/test-run-1/adapters.safetensors",
  "before_perplexity": 3.45,
  "after_perplexity": 2.81,
  "improvement": 0.185,
  "turns_used": 32,
  "training_time_seconds": 67.3
}
```

Perplexity should decrease. If `before ≈ after`, the training data wasn't informative enough or the learning rate is too low.

---

## Step 3: Verify the adapter is active

```bash
curl http://127.0.0.1:8081/v1/adapters/current
```

Should return the path to your just-trained adapter. Now every subsequent generation uses the finetuned model.

---

## Step 4: Continue discourse

Send more prompts. The model is now running with the LoRA adapter applied. New turns generate new candidates. When you have another 32, train again — this time passing the previous adapter as `base_adapter` to chain them:

```js
await window.__TAURI__.invoke('training_loop_train_lora', {
  request: {
    output_path: '~/.socratic-tuner/adapters/test-run-2',
    base_adapter: '~/.socratic-tuner/adapters/test-run-1'
  }
})
```

This is the learning loop: discourse → measure → train → apply → discourse.

---

## Config the pipeline sends to Python

These values flow from Rust `ProjectionConfig` through `TrainingConfig` to the Python trainer:

| Parameter | Default | What it does |
|-----------|---------|-------------|
| `learning_rate` | 1e-4 | Gradient step size |
| `iterations` | 100 | Training steps |
| `lora_rank` | 32 | Rank of LoRA decomposition |
| `lora_alpha` | 64.0 | LoRA scaling (alpha/rank = effective scale) |
| `lora_layers` | 16 | Number of model layers that get LoRA |
| `batch_size` | 4 | Python-side training batch size |
| `weight_decay` | 0.9 | Regularization factor |
| `use_zone_scaling` | true | Per-layer LoRA alpha from neurotransmitter zones |
| `zone_scales` | GLU=0.8, GABA=0.6, ACh=1.0, NE=1.2, DA=1.5 | Static zone multipliers |

Zone scaling means DA-zone layers (70-79) get 1.5× the LoRA alpha of GABA-zone layers (10-19). If steering vectors are present in the training data, they further modulate this per-layer scaling.

---

## Quick test script (from terminal)

Skip the UI entirely. Requires the MLX server running.

```bash
# 1. Check server
curl -s http://127.0.0.1:8081/v1/models | python3 -m json.tool

# 2. Generate a response (creates KV cache signals)
curl -s http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{
    "messages": [{"role": "user", "content": "Explain entropy in information theory"}],
    "max_tokens": 200
  }' | python3 -m json.tool

# 3. Get the signals from that generation
curl -s -X POST http://127.0.0.1:8081/v1/generation_internals \
  -H "Content-Type: application/json" \
  -d '{}' | python3 -m json.tool

# 4. Train directly (bypass Rust, useful for debugging Python side)
curl -s http://127.0.0.1:8081/v1/train/socratic \
  -H "Content-Type: application/json" \
  -d '{
    "turns": [
      {
        "prompt": "Explain entropy in information theory",
        "response": "Entropy measures the average information content...",
        "signals": {"dopamine_peak": 0.7, "gaba_mean": 0.3, "ne_mean": 0.5, "total_delta": 0.1},
        "weight": 0.65
      }
    ],
    "output_path": "/tmp/test-adapter",
    "base_adapter": null,
    "config": {
      "learning_rate": 1e-4,
      "iterations": 10,
      "lora_rank": 8,
      "lora_layers": 4,
      "batch_size": 1
    }
  }' | python3 -m json.tool

# 5. Load the adapter
curl -s -X POST http://127.0.0.1:8081/v1/adapters/load \
  -H "Content-Type: application/json" \
  -d '{"adapter_path": "/tmp/test-adapter"}' | python3 -m json.tool

# 6. Generate again — now with adapter
curl -s http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{
    "messages": [{"role": "user", "content": "Explain entropy in information theory"}],
    "max_tokens": 200
  }' | python3 -m json.tool

# 7. Unload adapter (return to base model)
curl -s -X POST http://127.0.0.1:8081/v1/adapters/unload | python3 -m json.tool
```

Step 4 uses just 1 turn and 10 iterations — enough to verify the pipeline works without waiting. Check that `before_perplexity` and `after_perplexity` are both present and `after < before`.

---

## Troubleshooting

| Symptom | Cause | Fix |
|---------|-------|-----|
| "using placeholders" in logs | Server not returning internals | Check `/v1/generation_internals` manually |
| `before ≈ after` perplexity | Too few turns or uninformative data | More diverse discourse, or lower iterations to check it runs |
| Training timeout (300s) | Model too large for iteration count | Reduce `iterations` or `lora_layers` |
| "Consolidation already in progress" | Previous training didn't finish | Wait or restart server |
| Adapter load fails | Path doesn't exist or wrong format | Check `output_path` has `adapters.safetensors` |
| All weights are ~0.05 | Signals are flat (placeholders) | Real signals not flowing — check step 1 |
| Zone scaling has no effect | No steering vectors in candidates | Run more discourse with steering confidence > 0.1 |

---

## What "success" looks like

1. **Signals are real**: Log shows "Fetched real signals", not placeholders
2. **Candidates accumulate**: `training_loop_stats` shows growing `candidates_pending`
3. **Perplexity drops**: `after_perplexity < before_perplexity` after training
4. **Adapter auto-loads**: Log shows "Auto-loaded adapter"
5. **Steering flows**: Log shows "Auto-applied" with non-trivial confidence
6. **Chained training works**: Second training run with `base_adapter` set produces further improvement
