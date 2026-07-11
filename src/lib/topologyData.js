/**
 * topologyData.js — Static architectural data for the Topology 3D view.
 *
 * Contains: 29 component nodes, edges (data flows), 5 building zones,
 * pipeline stages, signal compression tiers, and key file references.
 *
 * Zone colors imported from zoneConstants.js (single source of truth).
 */

import { ZONE_COLORS } from './zoneConstants.js';

// ── Building Zones ─────────────────────────────────────────────────────
// Spatial zones that group components by function.
// x: horizontal position range in 3D space, layer: backend tier (Y axis).
export const BUILDING_ZONES = [
  {
    id: 'threshold',
    name: 'Threshold',
    subtitle: 'Entry & Connection',
    color: ZONE_COLORS.GLU,
    xRange: [-18, -8],
    description: 'Where users and servers connect — session setup, model selection, server lifecycle.',
  },
  {
    id: 'hearth',
    name: 'Hearth',
    subtitle: 'Core Dialogue',
    color: ZONE_COLORS.GABA,
    xRange: [-6, 4],
    description: 'The center of discourse — chat turns, prompt engineering, mind routing.',
  },
  {
    id: 'observatory',
    name: 'Observatory',
    subtitle: 'Signal Observation',
    color: ZONE_COLORS.ACh,
    xRange: [6, 16],
    description: 'Where signals are watched — real-time layer data, zone gauges, signal history.',
  },
  {
    id: 'laboratory',
    name: 'Laboratory',
    subtitle: 'Research & Analysis',
    color: ZONE_COLORS.NE,
    xRange: [18, 28],
    description: 'Where experiments happen — DA formula, pipeline research, benchmarks.',
  },
  {
    id: 'archive',
    name: 'Archive',
    subtitle: 'Storage & Reference',
    color: ZONE_COLORS.DA,
    xRange: [30, 40],
    description: 'Persistent knowledge — adapters, reports, documents, encyclopedia.',
  },
];

// ── Backend Layers ─────────────────────────────────────────────────────
// Y positions for 4 architectural tiers.
export const BACKEND_LAYERS = [
  { id: 'servers',   name: 'Inference Servers', y: 0,  description: 'MLX / gemma.cpp' },
  { id: 'rust-core', name: 'Rust Core',         y: 4,  description: 'Tauri commands, signal processing' },
  { id: 'state',     name: 'State & DB',         y: 8,  description: 'SQLite, stores, training loop' },
  { id: 'ui',        name: 'Svelte UI',          y: 12, description: 'Components and views' },
];

// ── Component Nodes (29) ───────────────────────────────────────────────
// Each node represents a Svelte component or key Rust module.
// position: [x, y, z] in 3D space. zone: building zone id.
// lines: approximate line count (determines box size via log10).
// view: the currentView id to navigate to (null if no direct tab).
export const NODES = [
  // ── Threshold zone ──
  { id: 'servers',         name: 'Servers',          zone: 'threshold', layer: 'ui',        lines: 680,  view: 'servers',       position: [-16, 12, 3],  purpose: 'Server lifecycle management — start/stop MLX and gemma.cpp inference servers' },
  { id: 'deploy',          name: 'Deploy',           zone: 'threshold', layer: 'ui',        lines: 520,  view: 'deploy',        position: [-12, 12, -3], purpose: 'GH200 remote deployment — SSH, build, verify signal extraction' },
  { id: 'models',          name: 'Models',           zone: 'threshold', layer: 'ui',        lines: 340,  view: 'models',        position: [-14, 12, 6],  purpose: 'Model selection and architecture display' },
  { id: 'mlx-server',      name: 'MLX Server',       zone: 'threshold', layer: 'servers',   lines: 1200, view: null,            position: [-14, 0, 0],   purpose: 'Python inference server — 9 signal types, Metal acceleration' },
  { id: 'gemma-server',    name: 'gemma.cpp',        zone: 'threshold', layer: 'servers',   lines: 3500, view: null,            position: [-10, 0, -4],  purpose: 'C++ inference server — CUDA, KV cache signals, adapter lifecycle' },
  { id: 'mlx-rs',          name: 'mlx.rs',           zone: 'threshold', layer: 'rust-core', lines: 580,  view: null,            position: [-12, 4, 2],   purpose: 'Rust HTTP client — socratic_post/server_post, network constants' },

  // ── Hearth zone ──
  { id: 'torch-tuner',     name: 'Torch Tuner',      zone: 'hearth',    layer: 'ui',        lines: 890,  view: 'torch-tuner',   position: [-2, 12, 0],   purpose: 'Primary chat interface — session management, server selection, turns' },
  { id: 'chat-panel',      name: 'ChatPanel',         zone: 'hearth',    layer: 'ui',        lines: 520,  view: 'torch-tuner',   position: [0, 12, 4],    purpose: 'Turn display — ALL 5 zones, phase indicator, fmtSig()' },
  { id: 'discourse',       name: 'Discourse',         zone: 'hearth',    layer: 'ui',        lines: 750,  view: 'discourse',     position: [-4, 12, -3],  purpose: 'Multi-mind Socratic dialogue runner' },
  { id: 'control',         name: 'Control',           zone: 'hearth',    layer: 'ui',        lines: 410,  view: 'control',       position: [2, 12, -2],   purpose: 'System control panel — backend status, quick actions' },
  { id: 'torch-tuner-rs',  name: 'torch_tuner.rs',    zone: 'hearth',    layer: 'rust-core', lines: 980,  view: null,            position: [-1, 4, 0],    purpose: 'Core types — ZoneDef, TtLayerStat, TtTurnSignals, TtTurnData' },
  { id: 'commands',        name: 'commands/',          zone: 'hearth',    layer: 'rust-core', lines: 1400, view: null,            position: [2, 4, 3],     purpose: 'Tauri IPC layer — 30+ commands, thin wrappers with validation' },

  // ── Observatory zone ──
  { id: 'signal-atlas',    name: 'Signal Atlas',      zone: 'observatory', layer: 'ui',      lines: 680,  view: 'signal-atlas',  position: [10, 12, 0],   purpose: '3D transformer tower — 80 layers, zone-colored slabs, signal heatmap' },
  { id: 'signal-monitor',  name: 'Signal Monitor',    zone: 'observatory', layer: 'ui',      lines: 480,  view: null,            position: [8, 12, 4],    purpose: 'Real-time oscilloscope — signal waveforms in topbar' },
  { id: 'signal-explorer', name: 'Signal Explorer',   zone: 'observatory', layer: 'ui',      lines: 620,  view: 'torch-tuner',   position: [12, 12, 4],   purpose: 'SVG line charts — per-layer signal traces with zone bands' },
  { id: 'layer-report',    name: 'Layer Report',      zone: 'observatory', layer: 'ui',      lines: 440,  view: 'torch-tuner',   position: [14, 12, -2],  purpose: '80-layer table — zone summary with color coding' },
  { id: 'signal-history',  name: 'Signal History',    zone: 'observatory', layer: 'ui',      lines: 380,  view: 'torch-tuner',   position: [10, 12, -4],  purpose: 'Time-series chart — turn-over-turn signal evolution' },
  { id: 'signals-rs',      name: 'signals/',           zone: 'observatory', layer: 'rust-core', lines: 2890, view: null,          position: [11, 4, 0],    purpose: 'Signal processing pipeline — legacy + competition, zone aggregation' },
  { id: 'signal-tracker',  name: 'signal_tracker.rs',  zone: 'observatory', layer: 'rust-core', lines: 420, view: null,           position: [8, 4, -3],    purpose: 'Multi-turn signal tracking and delta computation' },

  // ── Laboratory zone ──
  { id: 'workbench',       name: 'Workbench',         zone: 'laboratory', layer: 'ui',       lines: 3018, view: 'workbench',     position: [22, 12, 0],   purpose: 'DA research lab — formula editor, pipeline view, training config' },
  { id: 'emergent-mind',   name: 'Emergent Mind',     zone: 'laboratory', layer: 'ui',       lines: 2844, view: 'emergent-mind', position: [26, 12, 3],   purpose: '65th Mind identity display — steering vectors, concept evolution' },
  { id: 'signal-cascade',  name: 'Signal Cascade',    zone: 'laboratory', layer: 'ui',       lines: 710,  view: 'signal-cascade', position: [20, 12, -3], purpose: 'Signal cascade extraction depth visualization' },
  { id: 'packets',         name: 'Packets',           zone: 'laboratory', layer: 'ui',       lines: 1450, view: 'packets',       position: [24, 12, -4],  purpose: '3D packet terrain — per-layer signal bars, zone terrain' },
  { id: 'training-loop',   name: 'training_loop.rs',  zone: 'laboratory', layer: 'rust-core', lines: 640, view: null,            position: [22, 4, 2],    purpose: 'DA aggregation, candidate queue, LoRA training trigger' },
  { id: 'eigen-pipeline',  name: 'eigen-pipeline',    zone: 'laboratory', layer: 'rust-core', lines: 1100, view: null,           position: [25, 4, -1],   purpose: 'observe_turn(), metrics computation, training batch management' },

  // ── Archive zone ──
  { id: 'adapters',        name: 'Adapters',          zone: 'archive',   layer: 'ui',        lines: 680,  view: 'adapters',      position: [34, 12, 2],   purpose: 'LoRA adapter lifecycle — load, unload, steer, export' },
  { id: 'reports',         name: 'Reports',           zone: 'archive',   layer: 'ui',        lines: 450,  view: 'reports',       position: [36, 12, -2],  purpose: 'Training reports and experiment summaries' },
  { id: 'encyclopedia',    name: 'Encyclopedia',      zone: 'archive',   layer: 'ui',        lines: 520,  view: 'encyclopedia',  position: [32, 12, -3],  purpose: '69 expert minds — biographical data, routing vectors' },
  { id: 'db-rs',           name: 'db/',               zone: 'archive',   layer: 'state',     lines: 780,  view: null,            position: [34, 8, 0],    purpose: 'SQLite persistence — experiments, discourses, turns, adapters' },
];

// ── Edges (Data Flows) ────────────────────────────────────────────────
// Each edge represents a data flow between nodes.
// type: 'signal' (measurement), 'data' (content), 'control' (commands).
export const EDGES = [
  // Inference pipeline
  { from: 'mlx-server',     to: 'mlx-rs',          type: 'signal',  label: 'HTTP + 9 signals' },
  { from: 'gemma-server',   to: 'mlx-rs',          type: 'signal',  label: 'HTTP + 9 signals' },
  { from: 'mlx-rs',         to: 'torch-tuner-rs',  type: 'data',    label: 'TtTurnData' },
  { from: 'mlx-rs',         to: 'commands',         type: 'data',    label: 'server_post()' },

  // Signal processing
  { from: 'torch-tuner-rs', to: 'signals-rs',       type: 'signal',  label: 'Layer stats merge' },
  { from: 'signals-rs',     to: 'signal-tracker',   type: 'signal',  label: 'Zone aggregation' },
  { from: 'signal-tracker', to: 'training-loop',    type: 'signal',  label: 'DA score' },

  // Commands to UI
  { from: 'commands',        to: 'torch-tuner',     type: 'control', label: 'Tauri IPC' },
  { from: 'commands',        to: 'workbench',       type: 'control', label: 'Tauri IPC' },
  { from: 'commands',        to: 'signal-atlas',    type: 'control', label: 'Tauri IPC' },

  // UI data flows
  { from: 'torch-tuner',    to: 'chat-panel',       type: 'data',    label: 'turns, zones' },
  { from: 'torch-tuner',    to: 'signal-explorer',  type: 'data',    label: 'layer_stats' },
  { from: 'torch-tuner',    to: 'layer-report',     type: 'data',    label: 'layer_stats' },
  { from: 'torch-tuner',    to: 'signal-history',   type: 'data',    label: 'turn history' },

  // Training path
  { from: 'training-loop',  to: 'eigen-pipeline',   type: 'data',    label: 'Training batch' },
  { from: 'eigen-pipeline', to: 'adapters',          type: 'data',    label: 'LoRA adapter' },

  // Persistence
  { from: 'training-loop',  to: 'db-rs',            type: 'data',    label: 'Turn records' },
  { from: 'adapters',       to: 'db-rs',            type: 'data',    label: 'Adapter metadata' },
  { from: 'db-rs',          to: 'reports',           type: 'data',    label: 'Experiment data' },
];

// ── Pipeline Stages ────────────────────────────────────────────────────
// The 6-stage DA pipeline: Inference → KV Cache → Zones → Sources → Normalize → DA
export const PIPELINE_STAGES = [
  { id: 'inference',  name: 'Inference',    y: 0,  description: 'Forward pass through LLM' },
  { id: 'kv-cache',   name: 'KV Cache',     y: 2,  description: 'Extract 9 signal arrays from KV cache + forward pass hooks' },
  { id: 'zones',      name: 'Zones',        y: 5,  description: 'Aggregate per-layer → 5 zone profiles' },
  { id: 'sources',    name: 'Sources',      y: 7,  description: 'Compute 9 DA sources from zone profiles' },
  { id: 'normalize',  name: 'Normalize',    y: 9,  description: 'Sigmoid normalization (k=20, m=0.05)' },
  { id: 'da',         name: 'DA Score',     y: 11, description: 'Final weighted aggregate: 0.5Q + 0.25N + 0.25C' },
];

// ── Signal Compression Tiers ───────────────────────────────────────────
// From raw GPU tensors down to 1 DA score.
export const COMPRESSION_TIERS = [
  { tier: 'A', name: 'GPU Read',        count: '28.6M', scalars: 28_636_160, description: '9 signal types read from 80 layers (~109 MB fp32)' },
  { tier: 'B', name: 'Layer Stats',     count: '2,000',  scalars: 2000,      description: '80 layers × 25 signal fields = 2,000 scalars' },
  { tier: 'C', name: 'Zone Profiles',   count: '180',    scalars: 180,       description: '18 signals × 5 zones × (mean, std) = 180' },
  { tier: 'D', name: 'Cross-Layer',     count: '16',     scalars: 16,        description: '16 cross-layer correlation profiles' },
  { tier: 'E', name: 'Composites',      count: '10',     scalars: 10,        description: '10 signal composites (drift, entropy slope, etc.)' },
  { tier: 'F', name: 'DA Sources',      count: '9',      scalars: 9,         description: '9 DA sources (kv_activity, novelty, coherence, ...)' },
  { tier: 'G', name: 'DA Score',        count: '1',      scalars: 1,         description: 'Single learning signal: did the model learn?' },
];

// ── Key Files ──────────────────────────────────────────────────────────
// Quick reference for developers navigating the codebase.
export const KEY_FILES = {
  'torch-tuner':    ['src/components/TorchTuner.svelte', 'src/components/torch-tuner/'],
  'workbench':      ['src/components/Workbench.svelte', 'src/components/workbench/'],
  'signal-atlas':   ['src/components/SignalAtlas.svelte', 'src/components/signal-atlas/'],
  'torch-tuner-rs': ['src-tauri/src/torch_tuner.rs'],
  'commands':       ['src-tauri/src/commands/'],
  'signals-rs':     ['src-tauri/src/signals/'],
  'mlx-rs':         ['src-tauri/src/mlx.rs'],
  'training-loop':  ['src-tauri/src/training_loop.rs'],
  'db-rs':          ['src-tauri/src/db/'],
  'mlx-server':     ['~/mlx-fork/mlx-lm/socratic_server.py'],
  'gemma-server':   ['~/gemma.cpp/tools/server/'],
  'eigen-pipeline': ['packages/eigen-pipeline/src/'],
};
