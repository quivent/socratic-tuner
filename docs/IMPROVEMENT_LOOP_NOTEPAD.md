# Gemma Studio — Iterative Improvement Loop Notepad

A self-directed 7-round loop. Each round: **Study → Research (Wikipedia/arXiv) → Insights → Apply → Pivot**.

Author: Kiro. Started 2026-07-11.

---

## Loop Map

| Round | Area | Status |
|-------|------|--------|
| 1 | SignalMonitor (real-time NT oscilloscope) | in progress |
| 2 | neurotransmitters.js (signal model / color) | pending |
| 3 | DiscourseRunner (chat interface) | pending |
| 4 | SignalCascade (propagation viz) | pending |
| 5 | LayerHeatmap / Topology | pending |
| 6 | AdapterManager (LoRA lineage) | pending |
| 7 | SignalAtlas / SignalLevelsDashboard | pending |

---

# ROUND 1 — SignalMonitor

## 1A. Study — What it is

`src/components/SignalMonitor.svelte` (~470 lines). A canvas-based, real-time visualization
of six neurotransmitter-analog signals detected during LLM generation. It is the *visual heart*
of the app — the feature that gives "Gemma Studio" its identity.

### How it works
- Renders to a `<canvas>` via `requestAnimationFrame`. Three modes: `oscilloscope`, `bars`, `combined` (cycled by a button).
- Six signals in fixed order: `dopamine, gaba, ne, ach, serotonin, glutamate`.
- Reactive `$: if ($currentSignals)` pushes latest values into per-signal ring buffers (`maxPoints = 200`, `shift()` when full).
- **Oscilloscope mode**: one horizontal track per signal. Draws a ghost/trail (3 offset passes), a
  glowing quadratic-smoothed main trace, a gradient fill under the curve, a track label chip, and a
  glowing "current value" dot at the right edge.
- **Bars mode**: vertical bars of the latest value with gradient + glow above 0.7.
- **Grid**: major (100px) + minor (25px) vertical lines, per-track horizontal dividers, dashed midlines, 1.0/0.5/0.0 axis ticks.
- **GABA gate overlay**: when GABA > 0.7, a pulsing blue border + "🌊 GABA GATE" badge.
- Subcomponents: `SignalLegend` (dots+names), `SpeculativePanel` (draft/target signals), `MetacogOverlay`.
- Performance guard: only animates/polls when `currentView` is `discourse` or `experiments`.

### Strengths
- Genuinely attractive: glow, trails, gradient fills give a convincing "instrument" feel.
- Sensible perf gating (no RAF when hidden).
- Clean separation of legend/speculative/metacog into subcomponents.
- Color scheme is consistent with `neurotransmitters.js`.

### Weaknesses / improvement targets
1. **Fixed pixel width/height** (`800x200` props) — not responsive; canvas is not DPR-aware, so it's
   blurry on Retina/HiDPI (macOS!). This is the single biggest visual-quality bug.
2. **No y-axis auto-scaling / signal legibility**: 6 tracks in 200px = ~33px each; traces use only
   `0.4 * trackHeight` amplitude. Peaks are cramped and hard to read.
3. **No interactivity**: can't hover to read a value at a time point, can't solo/mute a signal,
   can't pause/freeze the trace to inspect.
4. **Accessibility**: relies purely on color to distinguish 6 signals; white glutamate on near-black
   is fine but red/green (NE/ACh) are a classic colorblind confusion pair. No ARIA/text alternative.
5. **No sense of time**: x-axis has no time labels; the trace is "tokens" but never says so.
6. **`bars` mode `textAlign='center'` is never reset** → leaks into other draws after a mode switch.
7. Grid recomputed every frame; fine, but no offscreen caching.
8. Legend is static — doesn't show live values or let you toggle series.

## 1B. Research — Wikipedia / arXiv
- **HiDPI canvas (web.dev "High DPI Canvas", crowdfavorite)**: Canvas does NOT auto-scale for
  Retina. The de-facto fix: set backing store to `logical * devicePixelRatio`, keep CSS size at
  logical px, then `ctx.scale(dpr, dpr)` / `setTransform`. On macOS dpr is typically 2 → current
  fixed-size canvas is rendering at half resolution (blurry traces, fuzzy text). Confirmed root cause.
- **Accessible color sequences (arXiv:2107.02270, "Accessible Color Sequences for Data
  Visualization")**: optimal 6/8/10-color sequences generated under minimum-perceptual-distance
  constraints *including simulated color-vision deficiencies*. Take-away: 6 categorical series is
  right at the edge where CVD confusion (esp. red/green) becomes a real problem.
- **Wong palette (Nature Methods, via rgblind / thenode.biologists)**: the canonical CVD-safe
  categorical set — blue #0072B2, orange #E69F00, vermillion #D55E00, reddish-purple #CC79A7,
  bluish-green #009E73, sky #56B4E9, yellow #F0E442, black. Distinguishable under protanopia/
  deuteranopia/tritanopia.
- **EEG/oscilloscope convention (Wikipedia: Electroencephalography, Oscilloscope)**: multi-channel
  traces are stacked with a labeled time base and per-channel gain; redundant encoding (position +
  color + label) is standard so a single channel is identifiable without color alone.

## 1C. Insights
1. The app's NT colors are *semantic identity* (gold=dopamine etc.) and are reused everywhere, so I
   should NOT recolor here. Instead add **redundant encoding**: an optional a11y mode giving each
   trace a distinct dash pattern, plus an ARIA text summary — this satisfies the CVD research without
   breaking the brand palette (which I can revisit in Round 2 on neurotransmitters.js).
2. DPR-awareness is the highest-ROI visual fix and is objectively verifiable.
3. Oscilloscopes/EEG are *inspectable* instruments: users freeze the trace and read values at a
   point. Adding pause + hover-crosshair readout turns a pretty animation into a real instrument.
4. Redundant encoding (position+color+label+value) beats color-only for the 6-channel case.

## 1D. Applied changes (shipped)
- **HiDPI/DPR-aware rendering** via `setupCanvas()` (backing store × devicePixelRatio, CSS size in
  logical px, `setTransform(dpr,...)`). Sharp on Retina — the headline fix.
- **Responsive width** via `ResizeObserver` on the container (fills available width, re-inits canvas
  backing store on resize). Removed the fixed `width:{px}` style; monitor is now `width:100%`.
- **Freeze/Pause** control: stops advancing ring buffers so a trace can be inspected mid-stream.
- **Hover crosshair + readout tooltip** (`drawHoverReadout`): mousemove maps x→sample index and lists
  each signal's exact value at that time point with a dot on each trace — a real oscilloscope cursor.
  Tooltip flips left near the right edge.
- **Bug fix**: `ctx.textAlign` was left `'center'` after bars mode and leaked into other draws; now
  reset to `'left'`.

NOTE: Per user instruction mid-round, accessibility work (colorblind dash-encoding, ARIA summary) was
explicitly dropped and reverted — this is a personal app.

Verification: `npm run build` (vite) exit 0, 352 modules transformed; only pre-existing unrelated
warnings. SignalMonitor compiles clean.

**Round 1 complete.** Pivot → Round 2: neurotransmitters.js (the signal/color model this monitor renders).

---

# ROUND 2 — neurotransmitters.js (signal & color model)

## 2A. Study — What it is
`src/lib/neurotransmitters.js` (~330 lines). The single source of truth for the six NT-analog
signals: display names, colors (hex + RGB), biology/implementation notes, learning `phase`, and icon.
Also defines `LEARNING_PHASES`, the `V8_ZONES` layer→NT mapping (with `ZONE_COLORS`/`ZONE_NAMES`
derived programmatically — nicely DRY), `SPECULATIVE_SIGNALS`, and helpers `getColorWithOpacity`,
`getSignalGradient`, `formatSignalValue`, `getSignalStatus`, `getZoneForLayer`,
`getZoneColorForLayer`, `getSpeculativeGradient`, `getSignalValue`.

Consumed by **16 components** (verified via grep). Symbols in use: NEUROTRANSMITTERS, LEARNING_PHASES,
V8_ZONES, ZONE_COLORS, ZONE_NAMES, getZoneForLayer, getZoneColorForLayer, SPECULATIVE_SIGNALS,
getSignalGradient, formatSignalValue, getSignalStatus, getSpeculativeGradient.
→ Risk rule for this round: **add-only + behavior-preserving hardening. Never change an existing
output or remove an export.**

### Strengths
- Rich, self-documenting metadata (biology + implementation formula + phase per signal).
- Colors are a coherent semantic identity, reused everywhere (confirmed Round 1).
- Zone tables derived from one source (`V8_ZONES` → `ZONE_COLORS`/`ZONE_NAMES`).

### Weaknesses / targets
1. **Bipolar dopamine is silently clamped.** `implementation: 'da = fire[t] - fire[t-1]'` can be
   negative (a *dip* = negative reward-prediction error), but every display path clamps to `[0,1]`
   (`getSignalGradient`, `getSignalStatus`). The dip — a real, meaningful signal — is thrown away.
2. **No normalization contract.** The six signals have different natural ranges/units yet the UI
   treats them all as `0..1`. There is no shared `normalize()` so each component improvises.
3. **`formatSignalValue` is unguarded** — `value.toFixed()` throws on `undefined`/`null`/`NaN`.
4. **`getSignalStatus` thresholds are a private literal**, duplicated concept, not co-located with the
   signal definitions (no single source of truth).
5. **`signalOrder` is re-declared in components** (e.g. SignalMonitor) instead of exported once.
6. No text-contrast helper — white Glutamate chips need dark text; components guess.

## 2B. Research — Wikipedia / arXiv / lit
- **Dopamine = reward-prediction error, and it is bidirectional/biphasic** (Schultz; Nature
  nn0898_304; PMC4826767): neurons fire *above* baseline for positive PE (more reward than
  predicted), sit *at* baseline when fully predicted, and are *depressed below* baseline for negative
  PE. Confirms weakness #1 — the model's negative dopamine carries information and should be preserved
  and shown around a baseline, not clamped to zero.
- **Heterogeneous-signal normalization** (EWMA/range-normalized oscillators; PMC7021313 on EWMA
  control charts; MACD-V volatility normalization): standard practice is to map each series onto a
  common scale via range/EMA normalization before co-plotting. Supports adding a shared `normalize()`
  with per-signal `range`+`polarity` metadata.

## 2C. Insights
1. Encode **polarity** (`unipolar` vs `bipolar`) + **range** + **baseline** as first-class metadata on
   each signal, then add a `normalizeSignal(nt, raw)` that maps to `[0,1]` with the baseline at the
   correct fraction (0.5 for bipolar dopamine). This preserves the dip and gives every component a
   consistent contract — purely additive.
2. Co-locate thresholds on each signal def; refactor `getSignalStatus` to read them (identical output,
   single source of truth).
3. Harden `formatSignalValue` (guard non-finite) — same output for valid numbers.
4. Export a canonical `SIGNAL_ORDER` so components stop re-declaring it.
5. Add `getTextOn(nt)` luminance-based contrast helper for chips/legends.

## 2D. Applied changes (shipped, all additive / behavior-preserving)
- **Signal metadata**: added `polarity` (`unipolar`/`bipolar`), `range`, `baseline`, and co-located
  `thresholds` to all six NEUROTRANSMITTERS defs. Dopamine is now correctly `bipolar` with range
  `[-1,1]`, baseline `0`.
- **`SIGNAL_ORDER`** exported canonical constant; SignalMonitor now consumes it instead of a private
  copy (dedup, identical value).
- **`normalizeSignal(nt, raw)`**: maps raw values → `[0,1]` per polarity; bipolar dopamine's baseline
  maps to `0.5` so negative-PE dips are preserved below the midline (the Round 2B research gap).
- **`getTextOn(nt)`**: WCAG relative-luminance contrast picker (white Glutamate → dark text).
- **Hardened `formatSignalValue`**: guards non-finite input (no more throw on `undefined`), identical
  output for valid numbers.
- **Refactored `getSignalStatus`**: reads co-located `thresholds` with a legacy fallback map →
  single source of truth, byte-identical output.

Verification: `node` smoke test confirmed — `formatSignalValue(undefined)=0.000`, `(0.5)=0.500`;
`getSignalStatus` High/Low correct; `normalizeSignal('dopamine',0)=0.5`, `(-1)=0`, `(1)=1`,
`('gaba',0.7)=0.7`; `getTextOn` glutamate→dark, gaba→white. `npm run build` exit 0.

**Round 2 complete.** Pivot → Round 3: DiscourseRunner (the chat interface that drives generation
and feeds these signals).

---

# ROUND 3 — DiscourseRunner (chat interface)

## 3A. Study — What it is
`src/components/DiscourseRunner.svelte` + `discourse-runner/{ChatMessages,InputArea,MindSelector,
LayerStrip,LayerDetail}.svelte`. The Socratic-dialogue chat: pick a "mind", type a prompt, stream a
response token-by-token while NT signals update live; each completed turn shows a delta + per-turn
layer distribution strip; sessions export to JSON; turns can be starred as "breakthroughs".

### Flow
`handleSubmit` → checkServerReady → ensureDiscourse → push a pending/streaming turn → `sendPromptStreaming`
with `onToken` (accumulate tokens, push per-token signals to `currentGenerationSignals`, set
`currentSignals`) / `onComplete` (finalize turn, set aggregated signals + layerDistribution) / `onError`.

### Strengths
- Clean subcomponent split; streaming cursor + pending state feel responsive.
- Mind badges per turn, breakthrough starring, JSON export, live server-status dot.

### Weaknesses / targets
1. **Auto-scroll anti-pattern.** `scrollToBottom()` runs on *every token* via `setTimeout(…,100)` and
   unconditionally sets `scrollTop = scrollHeight`. If you scroll up to read history mid-stream it
   **yanks you back to the bottom** every 100 ms — the single worst UX bug here.
2. **No "stop / jump to latest" affordance** once you've scrolled away.
3. **Fixed `rows=3` textarea**, no auto-grow; long prompts scroll in a tiny box.
4. **No live generation metrics** (tokens, tokens/sec, elapsed) surfaced in the chat itself, even
   though `currentGenerationSignals.length` already tracks token count.
5. `setTimeout(…,100)` scroll is timing-fragile (races DOM update).

## 3B. Research — chat streaming UX
- **"Follow-on-append" is the consensus rule** (aliz.ai TanStack primitives; MUI X react-chat
  "Scrolling"; TanStack Virtual chat docs; GitLab gitlab-ui MR!3943 "stick to bottom while
  streaming"): auto-scroll **only when the user is already at/near the bottom**, gated by a pixel
  buffer; if they scrolled up, pause auto-scroll and offer an explicit jump-to-latest control.
- **Avoid layout-jump** (skillsmp fix-chat-scroll): don't reposition via reflow each frame; measure
  distance-from-bottom and conditionally pin.

## 3C. Insights
1. Replace unconditional scroll with **distance-gated auto-follow**: track `nearBottom` from a scroll
   listener (buffer ~80px). `onToken`/`onComplete` only pin when `nearBottom`. User submit forces a
   scroll (their own action). Show a **"↓ Jump to latest"** button whenever not following.
2. Surface **live token count + tokens/sec + elapsed** in the header during streaming (data already
   exists) — turns the chat into an instrument consistent with the rest of the app.
3. **Auto-grow the textarea** up to a max height for comfortable multi-line prompts.

## 3D. Applied changes (shipped)
- **Smart auto-scroll (follow-on-append)**: `scrollToBottom(force)` is now gated by `autoFollow`,
  which a scroll listener (`onMessagesScroll`, wired via new `onScroll` prop on ChatMessages) sets
  from distance-to-bottom (`FOLLOW_BUFFER_PX = 80`). Streaming no longer yanks you down while reading
  history. Also switched the fragile `setTimeout(…,100)` to `requestAnimationFrame`.
- **"↓ Jump to latest" button**: appears in the messages column whenever not following; resumes
  follow + pins to bottom.
- **User-submit forces follow**: sending a prompt re-enables `autoFollow` and force-scrolls (own action).
- **Live generation metrics** in the header during streaming: `N tok · X tok/s · Ys`, driven by a
  200 ms timer (`genElapsed`) + existing `currentGenerationSignals.length`. Timer cleaned up in
  `finally` and `onDestroy`.
- **Auto-grow textarea** (InputArea): grows to fit content up to a 200px cap (`overflow-y:auto`),
  resets on clear; placeholder now documents Shift+Enter for newline.

Verification: `npm run build` exit 0 (only pre-existing dynamic-import warning). All new state/handlers
compile; stores referenced (`streamingActive`, `currentGenerationSignals`) were already imported.

**Round 3 complete.** Pivot → Round 4: SignalCascade (how signals propagate/consolidate — the
visualization downstream of these turns).

---

# ROUND 4 — SignalCascade (28.6M → 1 information cascade)

## 4A. Study — What it is
`src/components/SignalCascade.svelte` (~66 KB). A polished, data-driven **visual explainer** (companion
to `docs/SIGNAL_CASCADE.md`) of how a Gemma 4 forward pass's 28,636,160 capturable values compress
through 20 thresholds down to a single DA score. Structure: hero (headline stats 28.6M / 20 / L6 / L15
/ 1), "Where We Are Now" cards (CAPTURE = Level 6, STORED = Level 15), a **cascade table** where each
of the 20 levels is a click-to-expand `<button>` (log-scale value bar, byte size, info-retention bar,
time, and on expand: per-turn→1000-turn data volumes, captured/lost, data fields, capabilities, delta
strip), plus a "cliffs" section and a compression PIPELINE (141B FLOPs → 1).

### Strengths
- Genuinely beautiful and information-dense; log-scale bars with gridlines; staggered mount reveal.
- Click-to-expand detail is rich and well-organized; two "cliffs" and "YOU ARE HERE" markers give
  narrative orientation.

### Weaknesses / targets
1. **Overview and detail are disconnected.** The hero stats literally name L6 and L15, and the
   current-state cards describe them, but none of these are actionable — you must manually scroll the
   20-row table to find them. Classic missing overview→detail link.
2. **No framing for *why* the cliffs exist** — they're presented as empirical drops (−17pp, −12pp)
   with no conceptual anchor.
3. Long page; no quick jump to the two operating points that matter (L6/L15).

## 4B. Research — Wikipedia / arXiv
- **Overview+Detail / Focus+Context** (Cockburn et al. 2008, via Medium summary; ResearchGate
  "A Framework for Focus+Context Visualization"): canonical pattern is simultaneous overview + detail
  where "actions in one are often immediately reflected in the other." → the hero/cards should drive
  the table.
- **Information Bottleneck & Rate–Distortion** (Tishby & Zaslavsky, arXiv:1503.02406 "Deep Learning
  and the Information Bottleneck Principle"; Shwartz-Ziv & Tishby arXiv:1703.00810 fitting/compression
  phases; **arXiv:2103.02646 "Critical Slowing Down Near Topological Transitions in Rate-Distortion
  Problems"**; arXiv:2001.01878 "Phase Transitions for the Information Bottleneck"): optimal
  compressed representations undergo **sharp topological/phase transitions at critical rates**. This
  is exactly what the cascade's two "cliffs" are — the framework names them.

## 4C. Insights
1. Wire the **overview→detail link**: make the hero L6/L15 stats (and the current-state cards) click
   to open + smooth-scroll the corresponding cascade row into view (`focusLevel(n)` + row refs).
   Purely additive interaction; no data change.
2. Give the cliffs a **theory anchor**: a short, cited note framing them as rate-distortion phase
   transitions (IB principle) — turns empirical drops into understood phenomena. Content-only.

## 4D. Applied changes (shipped)
- **Overview→detail navigation**: added `focusLevel(n)` + per-row `bind:this={rowEls[level.n]}`
  refs. The hero **L6 "Capture default"** and **L15 "Currently stored"** stats are now buttons that
  open and smooth-scroll (`scrollIntoView({block:'center'})`) the matching cascade row — the hero
  overview now drives the detailed table (Cockburn overview+detail pattern). Used
  `CURRENT_CAPTURE.n`/`CURRENT_STORED.n` so the links track the data, not magic numbers.
  Added `.hero-stat-jump` hover styling.
- **Cliffs theory anchor**: added a cited caption framing the two cliffs as rate–distortion
  **topological phase transitions** predicted by the Information Bottleneck principle (Tishby &
  Zaslavsky, 2015) — empirical drops now have a conceptual "why". Added `.cliff-theory` style.

Verification: `npm run build` exit 0, no new warnings. Markers `capture-default`/`stored-current`
confirmed present so `.n` access is safe.

**Round 4 complete.** Pivot → Round 5: LayerHeatmap / Topology (the per-layer spatial view — the
cascade's `layer_stats` rendered across the 80-layer stack).

---

# ROUND 5 — LayerStrip (the 80-layer per-turn "heatmap")

## 5A. Study — What it is
`src/components/discourse-runner/LayerStrip.svelte`. The real per-layer visualization the README calls
"LayerHeatmap": a vertical strip of one row per transformer layer (80 for Gemma), each row a bar whose
**width ∝ that layer's share of activity** (`pct / maxPct`) and whose **color = the layer's V8
neurotransmitter zone**. Two modes: compact (120px, used per-turn in `ChatMessages`) and `fill` (full
height, used in `App.svelte` for the live `layerDistribution`). Used in 2 live places (+ ModelSelector
has an unrelated local `layerStrip` array).

### Strengths
- Compact, zone-colored, hover reveals per-layer value — a nice sparkline-like substrate readout.

### Weaknesses / targets
1. **Duplicated zone model.** LayerStrip hardcodes its own `COLORS` table and zone boundaries
   (`<10, <20, <35, <50, <65`) — a verbatim copy of `V8_ZONES`/`getZoneForLayer`/`getZoneColorForLayer`
   in `neurotransmitters.js` (which I made canonical in Round 2). Two sources of truth that can drift.
2. **No focal point.** The whole reason to look at a layer distribution is "*where* is the model most
   active / where does it commit?" — but the peak layer is not marked; you must eyeball the longest bar.
3. No guard if `percentages` is missing/empty (`Math.max(...[])` = -Infinity).

## 5B. Research — Wikipedia / arXiv
- **Logit Lens / Tuned Lens** (nostalgebraist 2020; **Belrose et al. 2023, arXiv:2303.08112**): decode
  each layer's hidden state to see how the prediction is built up layer-by-layer — early layers wrong/
  confused, later layers converge. Per-layer analysis is *the* interpretability lens.
- **Entropy-Lens** (arXiv:2502.16570): distills the residual stream into a **per-layer scalar** and
  identifies **where certainty crystallizes** ("commitment depth"). Directly motivates surfacing the
  peak/commitment layer as the strip's focal readout. (This is the app's own "entropy lens" signal.)

## 5C. Insights
1. **DRY**: consume `getZoneColorForLayer` from the Round-2 canonical model instead of the local copy
   (verified identical hex + identical boundaries → zero visual change, one source of truth).
2. **Peak-layer highlight**: compute the argmax layer and mark it (ring/dot + label) — the visual
   analog of "commitment depth" from the lens literature. High value, tiny surface area.
3. Guard empty `percentages`.

## 5D. Applied changes (shipped)
- **DRY zone colors**: LayerStrip now imports `getZoneColorForLayer` from the canonical
  `neurotransmitters.js` model instead of its private `COLORS` table + boundary ladder. Verified via
  node that colors are byte-identical at every zone boundary (0/9/10/19/20/34/35/49/50/64/65/79) →
  "ALL ZONE COLORS IDENTICAL". One source of truth; no visual change.
- **Peak / commitment-layer highlight**: computes the argmax layer (`peakIdx`) and marks it with an
  inset ring + glowing dot, and appends "← peak layer" to that row's tooltip. This is the visual
  analog of "commitment depth" from the logit/tuned-lens + Entropy-Lens literature — the strip now has
  a focal readout instead of forcing eyeballing.
- **Robustness**: guards non-array/empty `percentages` (`safePct`) so `Math.max(...[])` can't produce
  `-Infinity`.

Verification: node boundary check = identical colors; `npm run build` exit 0. Props (`percentages`,
`fill`) unchanged → App.svelte + ChatMessages unaffected.

**Round 5 complete.** Pivot → Round 6: AdapterManager (LoRA save/load/compare/lineage — the artifact
these layer signals ultimately consolidate into).

---

# ROUND 6 — AdapterManager (LoRA save / load / compare / lineage)

## 6A. Study — What it is
`src/components/AdapterManager.svelte` + `adapter-manager/{AdapterList,DetailPanel,ComparePanel,
SaveModal,ExportModal}.svelte`. Manages trained LoRA adapters: lists saved adapters (name, turns,
delta, date, notes, parent lineage), saves the current discourse state as a new adapter, loads one,
shows weight statistics (params, L1/L2 norm, sparsity, min/max/mean weight, layer count), compares up
to 3 side-by-side, and exports (safetensors/pytorch/gguf). Talks to the Rust backend via `api.js`
(`listAdapters/saveAdapter/loadAdapter/getAdapterStats/exportAdapter`).

### Strengths
- Solid decomposition; compare mode (max 3); parent→child lineage already modeled; rich weight stats.

### Weaknesses / targets
1. **Blocking `alert()` for all feedback** (load success/fail, export success/fail, save fail) — 5
   call sites. Jarring and inconsistent: the app already has a non-blocking toast system
   (`addNotification(message, type, duration)` in stores.js, used by DiscourseRunner).
2. **No refresh & no loading state.** Adapters are fetched once in `onMount`; if the backend was down
   or a new adapter is trained elsewhere, there's no way to reload, and the initial fetch shows
   nothing while pending (fetch errors are swallowed to console only).
3. **No sorting.** As adapters accumulate, there's no way to order by recency / delta / turns — a core
   model-registry affordance.

## 6B. Research — Wikipedia / arXiv / practice
- **Model Registry / lineage** (MLflow Model Registry docs; Azure Databricks Workspace Model
  Registry): the standard artifact-management surface provides **model lineage** (which run produced
  it), **versioning**, and the ability to **compare iterations and roll back**. Registries emphasize
  "compare versions objectively using metrics … choose the best performer based on evidence, not
  intuition." → sorting + comparison + provenance are the expected primitives; AdapterManager has
  lineage + compare, so sorting and reliable feedback/refresh are the missing basics.

## 6C. Insights
1. Swap every `alert()` for `addNotification` (success/error/info) — non-blocking, consistent, and
   already wired into the app's toast UI.
2. Add a **Refresh** button + `loadingAdapters` state; surface fetch failures as an error toast
   instead of a silent console log.
3. Add a lightweight **sort control** (Recent / Delta / Turns / Name) → reactive `sortedAdapters`
   passed to the list (selection keys on `id`, so sorting is safe).

## 6D. Applied changes (shipped)
- **Non-blocking feedback**: replaced all 5 blocking `alert()` calls with `addNotification` toasts —
  load success/error, export success/error, and save success/error now use the app's existing toast
  system (`success`/`error` types). Verified `grep -c "alert(" = 0`.
- **Refresh + loading state**: extracted `refreshAdapters()` (used by `onMount`) with a
  `loadingAdapters` flag and a header **⟳ Refresh** button (disabled while loading); fetch failures now
  raise an error toast instead of a silent console log.
- **Sort control**: added a header dropdown (Recent / Delta / Turns / Name) driving a reactive
  `sortedAdapters` (sorts a copy; selection keys on `id`, so it's non-destructive). List now receives
  `sortedAdapters`.
- Styling for `.sort-select` and `.refresh-btn` added.

Verification: `grep -c "alert("` = 0; `npm run build` exit 0 (only pre-existing dynamic-import
warning). Subcomponent props unchanged.

**Round 6 complete.** Pivot → Round 7: SignalAtlas / SignalLevelsDashboard (the aggregate atlas view —
the top of the analysis stack, closing the loop back to the signals of Rounds 1–2).

---

# ROUND 7 — SignalAtlas (full-page signal dashboard)

## 7A. Study — What it is
`src/components/SignalAtlas.svelte` (~20 KB) + `signal-atlas/*` (14 subcomponents). The app's most
sophisticated view: a **3D transformer tower** (80 layers → 5 zones) at center, flanked by tabbed
panels — left (Zones / Aggregates + LearningIndicator + Anomaly log), right (Inspector / Correlation /
Profiles / Spectrogram / Map) — plus a SessionVitals strip and a docked OscilloscopeTrace. Consumes
`torchTunerTurns`; a header lets you pick the analyzed signal (KV mean, residual norm, attn entropy,
entropy lens, spectral…) and **navigate turns** («  Turn i/N  », LIVE). All panels are reactive to
`activeTurnIdx` + `selectedSignal`.

### Strengths
- Deeply integrated; every panel stays synchronized to the active turn + selected signal. Live-follow
  of the latest turn. Clean tab architecture keeps a dense view manageable.

### Weaknesses / targets
1. **Turn navigation is click-only.** Each turn is effectively a "frame" and all panels are already
   synchronized, but you can only step with the «/» buttons — no keyboard scrubbing. Scrubbing a long
   session to watch the tower evolve is the core exploration task.
2. **Silent empty signal.** If the `selectedSignal` has no data for the current turn (common: spectral
   / logit-lens signals only exist at higher capture levels), the tower/panels just go blank with no
   explanation.

## 7B. Research — Wikipedia / arXiv / practice
- **Frame-stepping / timeline scrubbing** (Apple Motion "Navigate in the Timeline": Left/Right Arrow
  step one frame; Avala data-exploration docs: "step frame-by-frame with arrow keys for precise
  inspection — all panels stay synchronized as you navigate"; Cloudinary/video-scrubbing): the
  established convention for stepping through synchronized time-indexed views is **arrow keys**, with
  jump-to-latest/seek. This maps 1:1 onto SignalAtlas turns (frames) with all-panels-synced already.

## 7C. Insights
1. Add **keyboard turn scrubbing**: ←/→ step prev/next turn; Home → first; End/"L" → LIVE. Guard so it
   never fires while typing in an input/select. Safe because the view is conditionally mounted only
   when active (App.svelte). Pure power-user feature (not a11y).
2. Add a subtle **"no data this turn"** indicator when the selected signal is absent for the active
   turn, so a blank tower is explained rather than mysterious.

## 7D. Applied changes (shipped)
- **Keyboard turn scrubbing** (`handleAtlasKeydown` + `<svelte:window on:keydown>`): ←/→ step
  prev/next turn, Home → first turn, End or "L" → LIVE. Guarded to ignore keystrokes while typing in
  INPUT/TEXTAREA/SELECT/contentEditable. Safe because the view is conditionally mounted only when
  active (App.svelte line 360). All existing panels already sync to `activeTurnIdx`, so scrubbing
  animates the whole dashboard for free.
- **"no data this turn" indicator**: added reactive `selectedHasData` (is the selected signal present
  in `availableSignals`?); a subtle amber badge appears next to the signal selector when the current
  turn lacks that signal — explains an otherwise-blank tower (e.g. spectral/logit-lens signals only
  captured at higher levels). Added `.no-data-badge` style + a scrub-hint tooltip on the turn label.

Verification: `npm run build` exit 0, no new warnings.

**Round 7 complete.**

---

# LOOP SUMMARY (7 rounds)

| # | Area | Headline change | Verified |
|---|------|-----------------|----------|
| 1 | SignalMonitor | DPR-sharp canvas + responsive + freeze + hover-crosshair readout; textAlign leak fix | build 0 |
| 2 | neurotransmitters.js | signal metadata (bipolar dopamine), `normalizeSignal`, `getTextOn`, `SIGNAL_ORDER`, hardened helpers | node smoke test + build 0 |
| 3 | DiscourseRunner | follow-on-append smart scroll + Jump-to-latest + live tok/s metrics + auto-grow textarea | build 0 |
| 4 | SignalCascade | hero→row overview+detail navigation (`focusLevel`) + cited rate-distortion cliff framing | build 0 |
| 5 | LayerStrip | canonical zone colors (DRY, byte-identical) + peak/commitment-layer highlight | node color check + build 0 |
| 6 | AdapterManager | alert()→toast (×5), refresh + loading state, sort control | grep alert=0 + build 0 |
| 7 | SignalAtlas | keyboard turn scrubbing (←/→/Home/End) + "no data this turn" indicator | build 0 |

Method each round: **Study → Research (Wikipedia/arXiv) → Insights → Apply → Verify (build) → Pivot.**
Research anchors cited inline (Wong palette & arXiv:2107.02270; web.dev HiDPI; Schultz dopamine RPE;
EWMA/MACD-V normalization; follow-on-append scroll consensus; Cockburn overview+detail; Tishby IB /
rate-distortion arXiv:1503.02406 & 2103.02646; Belrose tuned-lens arXiv:2303.08112 & Entropy-Lens
2502.16570; MLflow model registry; Apple Motion / Avala frame-stepping).
Constraint honored: **no accessibility work** after the user's Round-1 instruction (that scope was
reverted). Every change verified by `npm run build` (vite) exit 0; Rounds 2 & 5 additionally verified
by `node` smoke tests confirming behavior-preserving output.
