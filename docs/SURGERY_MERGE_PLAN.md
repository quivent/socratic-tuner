# Surgery Merge Plan — GemmaSurgery UI × ModelSurgery Engine

The critical task: surgically mend the two surgery pages into one, keeping the best of each. Written
*before* touching the merge. Companion to `docs/SURGERY_REDESIGN.md`.

## A. What each page actually is (verified by reading both in full)

### ModelSurgery — strong ENGINE, weak UI
Engine (keep all of it):
- **Plan / Attachment / Log separation** — a process-independent multiplier Plan (disk-persisted),
  an ephemeral live Attachment (PID + scanned/tagged addresses), and a durable append-only Log.
- **Baseline-aware idempotent injection** (`surgery_apply_plan`): captures baseline once, computes
  `baseline × multiplier`, so re-applying converges instead of compounding. This is the correct model.
- Plans CRUD (`save/load/list/delete/new_from_preset/export`), **safety `validate`**, **Discover**
  (`get_suggestions`/`accept`), **`check_prior_injections`** warning, Log (`read_log`).
- Instant local drag (`setValueLive`) vs committed edit (`setValueCommit`) — no IPC on every tick.
UI (replace): dense plan matrix + stacked blind numeric macro panels, no semantic meaning, no overview.

### GemmaSurgery — strong UI, weak/älter engine
UI (adopt as the face):
- **Semantic layer meaning** (`getLayerInfo`): per-layer function label + attention type + icon.
- **Layer heatmap overview** (20×3 grid, boost/dampen color, local/global borders, legend).
- **Quick Actions** (Boost Reasoning / Dampen Attention / Enhance Coherence / Reset) — intents, not numbers.
- **Progressive disclosure**: Early/Middle/Late collapsible groups (Nielsen — novices learn, experts 1 click).
- Projection selector (gate/up/down), layer search, experiment note, history + monitor panels.
Engine (drop/replace): applies via raw `surgery_inject` (not baseline-aware → compounds), no Plans, no
durable Log, and a **correctness bug**: attention type = `layer % 2 === 0`, but Gemma 4 is global on
**every 6th** layer (`FULL_ATTN_LAYERS`). Monitoring via `surgery_get_monitoring`.

### Memory Scan (VmMapExplorer) — best-built; its design language is the polish target
Stat tiles, coverage grid, movable tag cursor, segmented controls, honest density.

## B. Decision (surgical, lowest-risk)
**Transplant GemmaSurgery's UI onto ModelSurgery's engine.** Rationale: the *engine* is the hard,
risky, already-working part (baseline-aware injection, plans, log) — porting it into GemmaSurgery would
re-implement all of that and risk correctness. The *UI* is presentational and portable. So we lift
GemmaSurgery's panels into reusable `src/components/surgery/*` components and mount them as the surgery
face, with every "apply" routed through the Plan model + `surgery_apply_plan`. Memory Scan supplies the
visual grammar (stat tiles, segmented controls, cursor). End state: one page; retire the other two mounts.

This is base-agnostic at the foundation layer, so if the base choice were flipped, the extracted
components + shared model are still exactly what's needed.

## C. UI/UX principles this merge must honor (from research)
1. **Progressive disclosure** (Nielsen): Quick Actions + heatmap overview on top; per-layer sliders and
   application-function math one level down; raw plan matrix / log / discover deferred to tabs.
2. **Direct manipulation** (Nielsen): visible objects (heatmap cells, sliders), incremental + reversible
   (undo), physical action not syntax (drag, not typing numbers), and **immediate visibility of results**
   — local matrix edits are instant (<150ms, no IPC), injection is one explicit reversible act, and the
   per-turn Change Ledger shows the result of that act.
3. **One consistent visual grammar**: adopt Memory Scan's stat tiles + segmented controls so the merged
   page reads as one tool, not two stitched together.

## D. The workflow this serves (what the user is doing)
Attach to live Gemma → (scan+tag memory once) → **discourse** → shape an alteration by intent
(quick action) / by region (heatmap + sliders) / by math (FunctionProfiler) → **apply** (baseline-aware
inject) → **watch change per turn** + monitor drift → undo / iterate → save as Plan (math) or materialize
(weights). Later: cartograph neurons/concepts, group/slice vocab, redirect patterns.

## E. Incremental build sequence (each step ends green + independently useful)
0. **[this pass] Shared semantic model** — `src/lib/surgery/layerSemantics.js`: `getLayerInfo`
   (attention type **corrected** to `FULL_ATTN_LAYERS`), `LAYER_GROUPS`, `QUICK_ACTIONS` (declarative).
   Pure, node-tested. Base-agnostic; fixes the known bug. ← smallest safe first cut.
1. Extract **`LayerHeatmap.svelte`** (overview grid) from GemmaSurgery onto the shared model.
2. Extract **`QuickActionsBar.svelte`** + **`LayerGroups.svelte`** (progressive disclosure + MultiplierSlider).
3. Assemble the **unified surgery panel** composing those + FunctionProfiler, driven by ModelSurgery's
   Plan matrix; route apply through `surgery_apply_plan`; keep the Change Ledger.
4. Adopt Memory-Scan grammar (stat tiles, segmented controls) across the panel; fold scan/tag as the
   Attachment sub-view.
5. Point the nav's "Model Surgery" at the unified page; retire GemmaSurgery + the redundant mounts.
6. Then the roadmap's "much more" (save-as-weights vs math, cartography, vocab slicing).

Verification gate each step: `npm run build` exit 0 + (for pure modules) a `node` behavior check.

## F. Applied this pass (Step 0 — shared semantic model)
- New **`src/lib/surgery/layerSemantics.js`**: `getLayerInfo` (attention type **corrected** to
  `FULL_ATTN_LAYERS` — global on every 6th layer), `layerFunction`, `LAYER_GROUPS` (Early/Middle/Late),
  `groupForLayer`, and declarative `QUICK_ACTIONS` (`writes(n) → [{layer,comp,value}]`) with
  "Dampen Attention" now correctly targeting local (non-full-attention) layers.
- Base-agnostic (needed whichever page becomes the shell) and fixes the known correctness bug.
- Verified via `node`: global layers = exactly `6,12,…,60`; L6 global/full-context, L7 local; L35 =
  "Reasoning, multi-hop"; boost_reasoning = 30 writes (L31–40 × 3), dampen_attention = 50 local layers,
  reset_all = 180. `npm run build` exit 0.

Nothing user-facing changed yet — this is the foundation the transplant (Steps 1–3) builds on.

### Next increment (Step 1)
Extract `LayerHeatmap.svelte` (the overview grid) onto this model, then `QuickActionsBar` +
`LayerGroups`, then assemble the unified panel on ModelSurgery's Plan engine. Pausing here so the base
decision (§B: GemmaSurgery UI → ModelSurgery engine) can be confirmed before the transplant proceeds.

## G. Merge executed (Steps 1–5, incremental, green each step)
Base confirmed: GemmaSurgery UI → ModelSurgery engine, one page. All shipped with `npm run build` exit 0.
- **Step 1 — `surgery/LayerHeatmap.svelte`**: the at-a-glance layer overview grid (boost/dampen color,
  corrected global/local borders), click-to-select. Wired into ModelSurgery ("▦ Layer Overview").
- **Step 2 — `surgery/QuickActionsBar.svelte`**: the semantic intent presets; wired via
  `applyQuickAction(key)` which stamps the declarative writes onto the Plan matrix ("⚡ Quick Actions").
- **Step 2b — `surgery/LayerGroups.svelte`**: progressive-disclosure Early/Middle/Late per-layer editor
  using the precise `MultiplierSlider` (bipolar fill, 0.01 step, dbl-click reset) + semantic labels +
  search. Host-owned matrix via `onSet` (instant local edit, no IPC); `MultiplierSlider` gained an
  `onInput` callback for host-owned use. Wired as "🎚 Per-Layer".
- **Result**: the unified **Model Surgery** page now carries GemmaSurgery's signature UI (heatmap +
  quick actions + grouped precise sliders + semantic layer meaning) **plus** FunctionProfiler, the dense
  plan matrix, Saved Plans/Presets, durable Log, chat, and the per-turn Change Ledger — all on the
  baseline-aware `surgery_apply_plan` engine.
- **Step 5 — one page**: removed the "Surgery (old)" (`gemma-surgery`) nav entry. Memory Scan (`vmmap`)
  kept — it's the best-built page and a distinct concern (fold as the Attachment sub-view later).

### Remaining
- Port GemmaSurgery's Monitor/drift panel (`surgery_get_monitoring`) into the unified page, then delete
  the dormant GemmaSurgery mount.
- Fold Memory Scan in as the Attachment sub-view (Step 4) with its stat-tile/segmented grammar.
- Roadmap "much more": save-as-weights vs math, cartography (logit-lens/SAE neuron map), vocab slicing.
