# Model Surgery — Consolidation & Redesign

Study → Research → Design → Build, applied to the Gemma Studio surgery/memory surface.
Author: Kiro. Companion working notes to `docs/IMPROVEMENT_LOOP_NOTEPAD.md`.

---

## 1. Study — what exists today

### Frontend (4 overlapping pages)
| Page | File | Backend | Persistence | Role |
|------|------|---------|-------------|------|
| **Model Surgery** (current) | `ModelSurgery.svelte` (52 KB, monolith) | `surgery_*` (33 cmds) | Plans on disk + append-only Log | Newest. Docstring says it *"Replaces GemmaSurgery / VmMapExplorer / GemmaStudio"*. Tabs: Conversation / Surgery(Chat+Plan matrix+Attachment). Baseline-aware idempotent injection. |
| **Surgery (old)** | `GemmaSurgery.svelte` (35 KB) | `surgery_*` | profiles + history | Older; uses `surgery_inject` directly + monitoring/trend. Superseded. |
| **Memory** | `VmMapExplorer.svelte` (12 KB, clean) | `vmmap_*` (parallel set) | tag JSON export/import | Scan IOAccelerator regions → tag to 180 weight slots. Well-built but on a *different* backend + tag store than surgery. |
| **Gemma Studio** | `GemmaStudio.svelte` (17 KB) | none (localStorage) | localStorage | Layer-multiplier matrix + gaussian/flat/gradient macros. Offline sandbox. |

### Backend (two parallel stacks — the core rot)
- `surgery_*` (`commands/vmmap_surgery.rs`, 33 cmds) backed by the **`model-surgery` crate** (`crates/model-surgery/src/lib.rs`): real Mach VM primitives (`task_for_pid`, `mach_vm_read/write`, `read_float/write_float`), `scan_vmmap`, plans, profiles, safety `validate`, `analyze`, `learn`, `get_trend`, `to_multiplier_map`, append-only log. **This is the good one — complete and powerful.**
- `vmmap_*` (`commands/vmmap.rs`) — a **second, overlapping** scan/tag implementation used only by the Memory page.

### Duplication (measured)
- Architecture constants (`TOTAL_LAYERS=60`, `COMPONENTS`, `FULL_ATTN_LAYERS`, `GEMMA_REF`, expected block sizes, `slotKey`/`parseSlot`) are copy-pasted in **GemmaStudio, VmMapExplorer, ModelSurgery** (and zone/layer logic again in LayerStrip).
- Application-function math (**gaussian / flat / gradient**) is hand-inlined in GemmaStudio and conceptually re-implemented in the backend profiles.

## 2. Research — grounding the surgery model
- **Steering ↔ weight-editing spectrum**: activation steering is temporary/inference-time; weight editing (ROME/MEMIT) is permanent. *Steer2Edit* (arXiv:2602.09870) bridges them — "translating steering signals into interpretable, training-free parameter updates." → The app's multiplier **Plan** is exactly a training-free parameter update; a live `write_float` injection is the weight edit. This validates the Plan(math) ⟷ Injection(weights) duality the user named ("save as weights or mathematics").
- **Component-level targeting**: MEGA (arXiv:2603.20795) does attention-residual interventions in *attribution-aligned regions*; steering methods operate at layer-hidden-state / attention-head granularity. → per-component (gate/up/down, later q/k/v/o) profiles are the right unit.
- **Concept cartography**: specialised **feature neurons** can be found via the LM-head/logit-lens and *clamped* to change a concept's output probability — "dog neuron", "California neuron" (arXiv:2501.02688); SAEs decompose activations into interpretable, steerable features (arXiv:2505.20063, 2602.10437). → the "cartograph of Gemma's neurons and concepts" and "identify/redirect patterns" phases have a concrete method: probe → attribute → clamp/amplify → verify.

## 3. Design — one workspace, one model

**Decision: `ModelSurgery` is the single surviving page.** Retire `GemmaSurgery` (old) and fold the
Memory scan + Gemma Studio macros into it. Backend consolidates on `surgery_*`; `vmmap_*` becomes a
thin alias/dedup later.

**The much-better construction = decompose the monolith around a shared domain model** (mirrors the
successful `neurotransmitters.js` extraction). Instead of one 52 KB file with four inlined copies of
the constants + math, introduce `src/lib/surgery/` as the single source of truth, then build the UI
as thin components over it.

### Domain model (`src/lib/surgery/`)
- `architecture.js` — Gemma constants, slot ↔ {layer,component} helpers, expected block sizes, ref card. One source of truth for all pages.
- `applicationFunctions.js` — **pure** profile generators: `flat, amplify, dampen, gaussian, gradient, sigmoidTaper, window`, plus `composeProfiles` and a baseline-aware `profileToMultiplierMap`. This is the mathematical heart of "apply gaussian or other application functions across the layer." Pure + tested → trivially reusable by GemmaStudio today and the unified editor next.

### Target UI (unified Surgery workspace) — phased
```
┌ Discourse (always-on chat w/ Gemma) ┬ Alteration studio ┐
│  • talk, see change-per-turn        │  • Plan matrix (layer×comp)      │
│  • per-turn delta readout           │  • Application functions panel   │
├ Memory Map (folded-in scan)         │    (gaussian/dampen/amplify/…)   │
│  • find contiguous blocks           │  • baseline-aware inject/undo    │
│  • tag → slots (surgery_* store)    │  • save as Plan(math) | Weights  │
├ Cartograph (new)                    ┴ Log (durable injection history)  ┘
│  • neuron/concept map (logit-lens/SAE), pattern redirect
```

## 4. Roadmap (the "much more")
1. **[this pass] Foundation**: `src/lib/surgery/{architecture,applicationFunctions}.js` + tests; prove
   it by refactoring GemmaStudio's macros onto it (identical output).
2. Unify backends: route Memory scan through `surgery_*`; delete/alias `vmmap_*`. Retire GemmaSurgery.
3. Decompose ModelSurgery into `surgery/` components (Discourse, MemoryMap, PlanMatrix,
   FunctionsPanel, Log) all reading the shared model.
4. Per-turn change: diff readouts wired to `surgery_read_values` / `get_trend` around each discourse turn.
5. Cartograph: neuron/concept map (logit-lens probe → attribution → clamp), pattern grouping & redirect.
6. Vocabulary slicing/grouping; save configs as weights (materialize) or mathematics (Plan export).

## 5. Applied this pass (shipped)
- **Design/audit** (this doc): mapped the 4 pages + 2 backends, measured the duplication, decided
  `ModelSurgery` is the single surviving page, and laid out the unified-workspace architecture +
  6-step roadmap.
- **Foundation — `src/lib/surgery/architecture.js`**: canonical Gemma constants (`TOTAL_LAYERS`,
  `COMPONENTS`, `TOTAL_SLOTS`, `FULL_ATTN_LAYERS`, `EXPECTED_BLOCKS`, `GEMMA_REF`) + `slotKey`,
  `parseSlot`, `isFullAttention`, `classifyBlock`. One source of truth to replace the copies in
  GemmaStudio / VmMapExplorer / ModelSurgery.
- **Foundation — `src/lib/surgery/applicationFunctions.js`**: pure, composable profile generators —
  `flat, gaussian, gradient, window, amplify, dampen, sigmoidTaper`, plus `composeProfiles` and the
  baseline-aware `profileToMultiplierMap` (the math→injection bridge), and an `APPLICATION_FUNCTIONS`
  registry so a future UI can enumerate them generically. This is the reusable core of "apply gaussian
  or other application functions across the layer."
- **Proof of consumption**: refactored `GemmaStudio.svelte` to import the shared constants and drive
  its Gaussian/Flat/Gradient macros through the shared functions (removed the inlined math + local
  constant copies).

Verification: `node` equivalence test → "ALL APPLICATION FUNCTIONS MATCH GEMMASTUDIO" (gaussian &
gradient byte-identical to the old inline formulas across multiple inputs; flat identical);
`profileToMultiplierMap` spot-checked (gradient gate map layer_1={gate:1,…} → layer_60={gate:1.15,…}).
`npm run build` exit 0, "✓ built". (Pre-existing GemmaStudio a11y warnings on click-divs are unrelated
and left untouched per project scope.)

### Next concrete step (for the following pass)
Decompose `ModelSurgery` into `src/components/surgery/` components over this model (PlanMatrix +
FunctionsPanel first), fold the Memory scan onto `surgery_*`, retire `GemmaSurgery`, then wire
per-turn change readouts. See §4 roadmap.

## 6. Pass 2 — Function Profiler (shipped)
First component of the unified surgery UI: **`src/components/surgery/FunctionProfiler.svelte`** — a
visual designer for layer application functions. Pick a function (gaussian / gradient / flat / window
/ amplify / dampen / sigmoid taper), tweak params with sliders, and **see the resulting per-layer
multiplier curve live** (SVG: baseline at 1.0, full-attention layers ticked, peak marker, min/max/peak/
modified readouts) before committing. Emits the profile via `onApply(profile, meta)`; built entirely on
`src/lib/surgery`. This is the "much better construction" for "apply gaussian or other functions across
the layer" — you now see the curve instead of typing blind numbers.

Proved it by wiring it into `GemmaStudio`: the three blind numeric macro panels (Gaussian / Flat /
Gradient) were **replaced** by the single FunctionProfiler, whose `onApply` runs the existing
baseline-aware `writeProfile` (respecting the active target component). Net: fewer controls, more power,
one shared math core. Verification: `npm run build` exit 0 (only pre-existing matrix-cell a11y warnings).

The component is host-agnostic and drops directly into the unified Model Surgery workspace's Alteration
studio next — where `onApply` will target a live Plan + `surgery_apply_plan` instead of the sandbox.

## 7. Pass 3 — ModelSurgery decomposition (#1) + per-turn change (#3)

### #1 Decompose over the shared model
- `ModelSurgery` now imports from `src/lib/surgery` and **hosts `FunctionProfiler`** in its Surgery
  view: the three blind numeric macro panels (Gaussian / Flat / Gradient) were replaced by the single
  visual profiler. Its `onApply` runs a new baseline-aware `writeProfile` → `applyProfile`
  (pushPlanUndo + write targeted components via `profileToMultiplierMap`).
- Deleted the **third copy** of the gaussian/flat/gradient math (the inline `applyGaussian/applyFlat/
  applyGradient` + their form-state vars) — verified `none remaining`. All application-function math now
  lives once, in `src/lib/surgery/applicationFunctions.js`, consumed by GemmaStudio + ModelSurgery +
  FunctionProfiler.
- This is the first real slice of the monolith into `src/components/surgery/*` components over the
  shared model. Remaining slices (PlanMatrix, Log, MemoryMap) follow the same pattern.

### #3 Per-turn change readout
- New **`src/components/surgery/TurnChangeLedger.svelte`**: attributes injection-history records
  (`slot, value_before, value_after, multiplier, timestamp`) to the discourse turn active when they
  were applied, and summarises per turn — slots touched, mean multiplier (green >1 / red <1), peak
  slot + Δ, and net |Δ| of raw weights. Closes the talk→alter→see-what-moved loop.
- `ModelSurgery` records a turn marker (`{n, at, prompt}`) at each `sendMessage`, and renders the
  ledger in the Conversation view above the input. Injections (which already reload `injectionHistory`)
  bucket into the turn whose time window contains their timestamp.

Verification: `npm run build` exit 0, "✓ built"; grep confirms all inline macro symbols removed. Data is
sourced entirely from the existing `surgery_get_history` contract (`InjectionRecord`) — no backend
change required.

### Still ahead (roadmap §4)
Fold Memory scan onto `surgery_*` + retire `GemmaSurgery` (#2); extract PlanMatrix/Log components;
materialize "save as weights vs mathematics"; cartography (logit-lens/SAE neuron map + pattern redirect).

## 8. Pass 4 — DESIGN CORRECTION (user feedback)

I over-trusted ModelSurgery's docstring ("replaces the others") and optimized *architecture* (dedup,
shared model) without a *visual/interaction* audit. Corrected after actually reading all three pages
as a user:

- **Memory Scan (VmMapExplorer)** is the best-designed page — stat tiles, coverage grid, movable tag
  cursor, segmented filters, honest density. It is the **design language the whole surgery surface
  should inherit**, not something to fold away.
- **Surgery (old) / GemmaSurgery right panel is excellent** and was wrongly slated for demolition:
  semantic per-layer function labels, a layer **heatmap overview**, human **Quick Actions**, and
  progressive Early/Middle/Late disclosure. ModelSurgery has none of this.
- **ModelSurgery's right panel is the weakest** (dense plan matrix + blind macro stacks). Its value is
  the **engine** (disk Plans, idempotent baseline-aware injection, durable Log), not the UI.
- **Slider critique (correct)**: GemmaSurgery's layer sliders were `step=0.1`, thin, `accent-color`
  only (no bipolar sense of above/below 1.0), 1-decimal.
- **Correctness bug found**: GemmaSurgery types attention as `layer % 2 === 0` (even=local); Gemma 4 is
  actually **every 6th layer** global (`FULL_ATTN_LAYERS`) — the centralized constant is right.

### Revised consolidation decision
Build the unified interface on **GemmaSurgery's right-panel UX + Memory Scan's polish**, sitting on
**ModelSurgery's engine**. (Previously inverted.) The FunctionProfiler complements — not replaces —
the semantic heatmap/quick-action controls.

### Applied this pass
- New **`src/components/surgery/MultiplierSlider.svelte`** — precision multiplier slider: 0.01 step,
  **bipolar fill anchored at the 1.0 baseline** (green amplify / red dampen), taller hit-target,
  2-decimal + %Δ readout, double-click to reset to baseline. Two-way bindable.
- Wired it into **GemmaSurgery's** layer rows (the panel the user actually values), replacing the
  coarse inline range + value + delta spans.
- Verification: `npm run build` exit 0, "✓ built".

### Next (revised)
Port the semantic layer heatmap + Quick Actions from GemmaSurgery and the stat-tile/segmented-control
polish from Memory Scan into the unified surgery panel over the shared model; fix the attention-type
logic to use `FULL_ATTN_LAYERS`.
