# Running Signal Validation Experiments

## The Minimal Path

The Tauri app with 22 Svelte components is irrelevant. Here's what actually matters:

```
~/mlx-fork/mlx-lm/socratic_server.py   <- MLX server with KV cache extraction
~/.socratic-tuner/socratic_tuner.db    <- SQLite database (schema ready)
~/socratic-tuner/run_experiment.py     <- THIS IS ALL YOU NEED
```

## Quick Start

```bash
cd ~/socratic-tuner

# Option 1: Run everything at once
python run_experiment.py --model 3B --conversations 5 --turns 20

# Option 2: Manual control
python run_experiment.py --server-only --model 3B   # Start server
# ... do stuff ...
python run_experiment.py --stop-server              # Stop server
```

## What Happens

1. **Server starts**: Loads Llama model, exposes HTTP API on port 8080
2. **Conversations run**: Random Socratic prompts from math/reasoning/meta domains
3. **Signals captured**: Per-turn KV cache statistics mapped to neurotransmitter zones
4. **Database stores**: All turns with prompts, responses, signals
5. **Training runs**: Three conditions - uniform, DA-weighted, GABA-gated
6. **Perplexity compared**: Before/after for each condition

## Signal Extraction

The MLX server extracts these signals from KV cache during generation:

| Zone | Layers | Signal | What it means |
|------|--------|--------|---------------|
| GLU | 0-10 | Encoding strength | How strongly input is encoded |
| GABA | 10-20 | Consolidation gate | Negative delta = consolidation happening |
| ACh | 20-50 | Attention focus | Inverse of sparsity |
| NE | 50-70 | Amplification | Peak activation |
| DA | 70-80 | Improvement | Positive delta = model getting better |

## Training Modes

```python
# Uniform: Everyone gets weight 1.0
weight = 1.0

# DA-weighted: High dopamine turns matter more
weight = dopamine_peak if dopamine_peak >= 0.3 else 0.0

# GABA-gated: Exclude high-GABA turns (learning blocked)
weight = dopamine_peak if gaba_mean < 0.3 else 0.0
```

## Expected Results

If the signal hypothesis is correct:
- DA-weighted should outperform Uniform
- GABA-gated should outperform DA-weighted (or be comparable)
- Uniform is the baseline

"Outperform" means: lower perplexity after training

## Commands Reference

```bash
# Full experiment (recommended for first run)
python run_experiment.py --model 3B --conversations 5 --turns 20

# Larger experiment
python run_experiment.py --model 3B --conversations 50 --turns 30

# Use 70B model (requires ~50GB memory, slower)
python run_experiment.py --model 70B --conversations 5 --turns 20

# Keep server running after experiment
python run_experiment.py --model 3B --keep-server

# Train from existing conversation
python run_experiment.py --train-only --discourse-id <uuid>
```

## Checking Results

```bash
# List experiments
sqlite3 ~/.socratic-tuner/socratic_tuner.db "SELECT id, name, status FROM experiments"

# List discourses
sqlite3 ~/.socratic-tuner/socratic_tuner.db "SELECT id, name, total_turns, total_delta FROM discourses"

# Get signals for a discourse
sqlite3 ~/.socratic-tuner/socratic_tuner.db \
  "SELECT turn_idx, dopamine_peak, gaba_mean, delta FROM turns WHERE discourse_id='<uuid>'"
```

## Troubleshooting

### Server won't start
```bash
# Check the log
cat /tmp/mlx_server.log

# Kill zombie process
python run_experiment.py --stop-server
```

### Import errors
```bash
pip install mlx mlx-lm requests
```

### Out of memory
Use a smaller model:
```bash
python run_experiment.py --model 1B
```

## What This Skips

The Tauri app has:
- 22 Svelte components (visualization fluff)
- Complex Rust IPC layer
- Adapter management UI
- Steering vector UI
- Memory embedding UI

None of that is needed for the core experiment. This script goes direct:
```
Python -> HTTP -> MLX Server -> Model -> Signals -> Database
```

## Next Steps

After running experiments:

1. **Analyze signals**: Do high-DA turns correlate with breakthrough moments?
2. **Compare training**: Does DA-weighted consistently beat uniform?
3. **Validate hypothesis**: Is the effect size meaningful (Cohen's d > 0.5)?

See `EXPERIMENT_PROTOCOL.md` for the full scientific framework.
See `SIGNAL_VALIDATION_RESULTS.md` for preliminary findings.
