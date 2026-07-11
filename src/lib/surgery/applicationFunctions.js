/**
 * surgery/applicationFunctions.js — the mathematical heart of "apply gaussian
 * or other application functions across the layer."
 *
 * Every generator is a PURE function returning a *profile*: a length-N array of
 * per-layer multipliers where index i corresponds to layer (i+1). Profiles are
 * baseline-relative (1.0 = unchanged). They compose and are trivially testable,
 * so the same math powers the offline sandbox, the live Plan editor, and future
 * cartography sweeps.
 *
 * Formulas match the original inline GemmaStudio macros exactly (verified by a
 * node smoke test) so adopting this module is a behavior-preserving refactor.
 */

import { TOTAL_LAYERS } from './architecture.js';

/** Round to `p` decimal places (GemmaStudio used 4 for gaussian/gradient). */
export function round(v, p = 4) {
  const f = 10 ** p;
  return Math.round(v * f) / f;
}

/** Constant `value` on every layer. No rounding (matches applyFlat). */
export function flat(value, { n = TOTAL_LAYERS } = {}) {
  return new Array(n).fill(value);
}

/**
 * Bell curve centred on `peak` (1-indexed layer) rising to `intensity`, with
 * spread `sigma`, relaxing to `baseline` far from the peak.
 * val(layer) = baseline + (intensity - baseline) * exp(-((layer-peak)/sigma)^2)
 */
export function gaussian({ peak, intensity, sigma = 12, baseline = 1, n = TOTAL_LAYERS, precision = 4 } = {}) {
  const out = new Array(n);
  for (let i = 0; i < n; i++) {
    const layer = i + 1;
    const e = -(((layer - peak) / sigma) ** 2);
    out[i] = round(baseline + (intensity - baseline) * Math.exp(e), precision);
  }
  return out;
}

/** Linear ramp from `start` (layer 1) to `end` (layer N). */
export function gradient({ start, end, n = TOTAL_LAYERS, precision = 4 } = {}) {
  const out = new Array(n);
  for (let i = 0; i < n; i++) {
    const t = n > 1 ? i / (n - 1) : 0;
    out[i] = round(start + (end - start) * t, precision);
  }
  return out;
}

/**
 * Constant `value` inside [startLayer, endLayer] (1-indexed, inclusive),
 * `baseline` elsewhere. `amplify`/`dampen` are semantic wrappers (value >1 / <1).
 */
export function window({ value, startLayer = 1, endLayer = TOTAL_LAYERS, baseline = 1, n = TOTAL_LAYERS } = {}) {
  const out = new Array(n);
  for (let i = 0; i < n; i++) {
    const layer = i + 1;
    out[i] = layer >= startLayer && layer <= endLayer ? value : baseline;
  }
  return out;
}

export function amplify({ factor, startLayer, endLayer, baseline = 1, n = TOTAL_LAYERS } = {}) {
  return window({ value: Math.max(1, factor), startLayer, endLayer, baseline, n });
}

export function dampen({ factor, startLayer, endLayer, baseline = 1, n = TOTAL_LAYERS } = {}) {
  return window({ value: Math.min(1, factor), startLayer, endLayer, baseline, n });
}

/**
 * Smooth logistic edge from `baseline` to `value` centred at `midLayer` with
 * steepness `k` — a soft-edged window for gentle interventions.
 */
export function sigmoidTaper({ value, midLayer = TOTAL_LAYERS / 2, k = 1, baseline = 1, n = TOTAL_LAYERS, precision = 4 } = {}) {
  const out = new Array(n);
  for (let i = 0; i < n; i++) {
    const layer = i + 1;
    const s = 1 / (1 + Math.exp(-k * (layer - midLayer)));
    out[i] = round(baseline + (value - baseline) * s, precision);
  }
  return out;
}

/**
 * Combine profiles. mode 'multiply' (default) treats them as baseline-relative
 * gains that stack; 'max'/'min'/'last' also available for envelope-style edits.
 */
export function composeProfiles(profiles, { mode = 'multiply', n = TOTAL_LAYERS, precision = 4 } = {}) {
  const list = profiles.filter(Array.isArray);
  const out = new Array(n);
  for (let i = 0; i < n; i++) {
    let v = mode === 'multiply' ? 1 : (mode === 'min' ? Infinity : (mode === 'max' ? -Infinity : 1));
    for (const p of list) {
      const x = p[i] ?? 1;
      if (mode === 'multiply') v *= x;
      else if (mode === 'min') v = Math.min(v, x);
      else if (mode === 'max') v = Math.max(v, x);
      else v = x; // 'last'
    }
    if (!list.length) v = 1;
    out[i] = round(v, precision);
  }
  return out;
}

/**
 * Expand a per-layer profile into a { "layer_N": {gate,up,down} } multiplier
 * map, applying only to the targeted components ('all' or a specific one).
 * This is the bridge from the math to what the backend injects.
 */
export function profileToMultiplierMap(profile, { target = 'all', components = ['gate', 'up', 'down'], baseline = 1 } = {}) {
  const comps = target === 'all' ? components : [target];
  const map = {};
  for (let i = 0; i < profile.length; i++) {
    const key = `layer_${i + 1}`;
    const cell = {};
    for (const c of components) cell[c] = comps.includes(c) ? profile[i] : baseline;
    map[key] = cell;
  }
  return map;
}

/** Registry so a UI can enumerate available functions generically. */
export const APPLICATION_FUNCTIONS = {
  flat:        { label: 'Flat', fn: flat },
  gaussian:    { label: 'Gaussian bell', fn: gaussian },
  gradient:    { label: 'Gradient ramp', fn: gradient },
  window:      { label: 'Window', fn: window },
  amplify:     { label: 'Amplify (range)', fn: amplify },
  dampen:      { label: 'Dampen (range)', fn: dampen },
  sigmoidTaper:{ label: 'Sigmoid taper', fn: sigmoidTaper },
};
