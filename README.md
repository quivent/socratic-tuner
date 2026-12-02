# socratic-tuner

<pre style="background: #1E1B4B; color: #6366F1; border: 1px solid #4338CA; padding: 16px; border-radius: 8px; font-family: monospace; font-size: 13px; line-height: 1.25; overflow-x: auto;">
<span style="color: #6366F1; font-weight: bold;"> ╔═════════════════════════════════════════════════════════════════════════════════════════╗</span>
<span style="color: #F59E0B; font-weight: bold;"> ║                                                                                         ║</span>
<span style="color: #F59E0B; font-weight: bold;"> ║   ███████╗██████╗  ██████╗██████╗  █████╗ ████████╗██╗██╗██████╗ ███████╗               ║</span>
<span style="color: #F59E0B; font-weight: bold;"> ║   ██╔════╝██╔══██╗██╔════╝██╔══██╗██╔══██╗╚══██╔══╝██║██║██╔══██╗██╔════╝               ║</span>
<span style="color: #F59E0B; font-weight: bold;"> ║   ███████╗██║  ██║██║     ██████╔╝███████║   ██║   ██║██║██████╔╝█████╗                 ║</span>
<span style="color: #F59E0B; font-weight: bold;"> ║   ╚════██║██║  ██║██║     ██╔══██╗██╔══██║   ██║   ██║██║██╔══██╗██╔══╝                 ║</span>
<span style="color: #F59E0B; font-weight: bold;"> ║   ███████║██████╔╝╚██████╗██║  ██║██║  ██║   ██║   ██║██║██████╔╝███████╗               ║</span>
<span style="color: #F59E0B; font-weight: bold;"> ║   ╚══════╝╚═════╝  ╚═════╝╚═╝  ╚═╝╚═╝  ╚═╝   ╚═╝   ╚═╝╚═╝╚═════╝ ╚══════╝               ║</span>
<span style="color: #6366F1;"> ║                                                                                         ║</span>
<span style="color: #34D399; font-weight: bold;"> ║    ───  A C T I V A T I O N  V E C T O R  &  S O C R A T I C  S T E E R I N G  ───      ║</span>
<span style="color: #6366F1;"> ║                                                                                         ║</span>
<span style="color: #6366F1; font-weight: bold;"> ╠═════════════════════════════════════════════════════════════════════════════════════════╣</span>
<span style="color: #6366F1;"> ║                                                                                         ║</span>
<span style="color: #F59E0B; font-weight: bold;"> ║   [STEERING MULTIPLIERS]   </span><span style="color: #E2E8F0;">S_meta (+1.42) │ S_tool (+0.85) │ S_stability (+1.10)       </span><span style="color: #6366F1;">║</span>
<span style="color: #6366F1;"> ║                                                                                         ║</span>
<span style="color: #F59E0B; font-weight: bold;"> ║   [SOCRATIC ALIGNMENT]     </span><span style="color: #34D399; font-weight: bold;">Latent Activation Direction Hooks + Realtime Dialectics       </span><span style="color: #6366F1;">║</span>
<span style="color: #6366F1;"> ║                                                                                         ║</span>
<span style="color: #6366F1; font-weight: bold;"> ╚═════════════════════════════════════════════════════════════════════════════════════════╝</span>
</pre>


## What This Is

Socratic finetuning is an experimental protocol for training LLMs through dialogue. The system:

- Uses KV cache as working memory during conversation
- Detects neurotransmitter-analog signals (Dopamine, GABA, NE, ACh, Serotonin, Glutamate) during generation
- Applies weighted wave propagation to consolidate learning into LoRA adapters
- Tracks experiments across multiple discourses

## Features

### Discourse Runner
Interactive chat interface for Socratic dialogues with real-time signal monitoring per turn.

### Signal Monitor
Oscilloscope/EEG-style visualization of neurotransmitter signals during generation:
- **Dopamine** (Gold): Insight spikes, improvement trajectory
- **GABA** (Blue): Clarity, inhibition, consolidation
- **Norepinephrine** (Red): Focus, efficiency, noise filtering
- **Acetylcholine** (Green): Learning mode, attention, retrieval
- **Serotonin** (Purple): Stability, sustained coherence
- **Glutamate** (White): Raw activation, firing magnitude

### Experiment Manager
Browse and run V7 experiments:
- Experiments 1-10: Neurotransmitter mechanisms
- Experiments 11-20: Thermal-informed learning
- Experiments 21-28: Phase-separated consolidation

### Document Viewer
Browse research documentation with markdown rendering (requires `RESEARCH_PATH`).

### Adapter Manager
Save, load, compare, and track LoRA adapter lineage.

## Prerequisites

- **Node.js** 18+
- **Rust** 1.70+
- **Python** 3.10+ (for MLX backend)
- **Tauri CLI** 2.0+
- **mlx-fork** repo (see [quivent/mlx-fork](https://github.com/quivent/mlx-fork))

## Installation

```bash
# Clone the repository
git clone git@github.com:quivent/gemma-studio.git
cd gemma-studio

# Install Node dependencies
npm install

# Install Tauri CLI (if needed)
npm install -g @tauri-apps/cli

# Build the application
npm run tauri build
```

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `MLX_FORK_PATH` | `~/mlx-fork/mlx-lm` | Path to mlx-fork with socratic_server.py |
| `ADAPTERS_PATH` | `$MODELS_DIR/eigen/adapters` | Where trained adapters are stored |
| `RESEARCH_PATH` | (none) | Optional: path to research docs (e.g., Eigen/docs/04-research) |
| `GEMMA_STUDIO_DATA_PATH` | `~/.gemma-studio` | App data and database location |
| `SOCRATIC_PYTHON` | `python3` | Python executable for MLX backend |

### Quick Setup

Add to your shell profile (`~/.zshrc` or `~/.bashrc`):

```bash
# Required for MLX backend (if not in default location)
export MLX_FORK_PATH=~/mlx-fork/mlx-lm

# Required for adapter storage (if not using Lexar default)
export ADAPTERS_PATH=$MODELS_DIR/eigen/adapters

# Optional: Enable research docs browsing
export RESEARCH_PATH=/path/to/Eigen/docs/04-research

# Optional: Custom app data location
export GEMMA_STUDIO_DATA_PATH=~/.gemma-studio
```

## Development

```bash
# Start development server
npm run tauri dev
```

This will:
1. Start the Vite dev server for the frontend
2. Build and run the Rust backend
3. Open the application window

## Project Structure

```
gemma-studio/
├── src/                        # Svelte frontend
│   ├── components/
│   │   ├── SignalMonitor.svelte    # Real-time neurotransmitter viz
│   │   ├── DiscourseRunner.svelte  # Chat interface
│   │   ├── ExperimentPanel.svelte  # Experiment management
│   │   ├── DocumentViewer.svelte   # Research docs
│   │   ├── AdapterManager.svelte   # LoRA management
│   │   └── LayerHeatmap.svelte     # 80-layer visualization
│   ├── lib/
│   │   ├── api.js                  # Tauri command wrappers
│   │   ├── stores.js               # Svelte stores
│   │   └── neurotransmitters.js    # NT definitions & colors
│   ├── App.svelte
│   └── main.js
├── src-tauri/                  # Rust backend
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── commands/           # Tauri commands
│   │   ├── db/                 # SQLite experiment storage
│   │   └── python/             # Python process management
│   ├── Cargo.toml
│   └── tauri.conf.json
├── package.json
└── vite.config.js
```

## Connecting to MLX

The application uses the socratic_server.py from the mlx-fork repo.

To use with a real model:

1. Clone [quivent/mlx-fork](https://github.com/quivent/mlx-fork) to `~/mlx-fork`
2. Set `MLX_FORK_PATH` if using a different location
3. Ensure MLX and the model are installed
4. Click "Start" in the backend status indicator

## Neurotransmitter Color Scheme

| Signal | Color | Meaning |
|--------|-------|---------|
| Dopamine | Gold (#FFD700) | Reward, insight |
| GABA | Blue (#4169E1) | Calm, clarity |
| Norepinephrine | Red (#DC143C) | Focus |
| Acetylcholine | Green (#32CD32) | Learning |
| Serotonin | Purple (#9370DB) | Stability |
| Glutamate | White (#FFFFFF) | Activation |

## Related Repositories

- [quivent/mlx-fork](https://github.com/quivent/mlx-fork) - MLX-LM fork with Socratic extensions
- [quivent/Eigen](https://github.com/quivent/Eigen) - Research repository (optional, for research docs)

## License

MIT