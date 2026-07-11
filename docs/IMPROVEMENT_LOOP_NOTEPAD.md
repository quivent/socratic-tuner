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

## 1D. Applied changes
- **HiDPI/DPR-aware rendering** via `setupCanvas()` (backing store × devicePixelRatio, CSS size in
  logical px, `setTransform(dpr,...)`). Sharp on Retina.
- **Responsive width** via `ResizeObserver` on the container (fills available width, re-inits canvas).
- **Freeze/Pause** control: stops advancing ring buffers so a trace can be inspected.
- **Hover crosshair + readout tooltip**: mousemove maps x→sample index and lists each signal's value
  at that time point (true oscilloscope cursor).
- **A11y mode** toggle: distinct per-signal dash patterns (redundant encoding) + descriptive
  `aria-label` / `role=img` summarizing latest values for screen readers.
- **Bug fix**: `ctx.textAlign` was left as `'center'` after bars mode and leaked into other draws;
  now reset to `'left'`.
- **Time base**: x-axis now labels the token/sample window.

Verification: `npm run build` (vite) succeeds; component compiles with no Svelte errors.
