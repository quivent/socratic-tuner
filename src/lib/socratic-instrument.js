/**
 * Socratic Instrument — measuring the neurotransmitter/uncertainty signature of
 * each Socratic dialogue mode.
 *
 * The thesis: the classical phases of the Socratic method should leave distinct,
 * repeatable fingerprints in the model's per-token signals. This module runs a
 * mode × probe sweep over an instrumented generator, aggregates each run into a
 * signature, and scores that signature against a-priori predictions.
 *
 * GROUNDING (from the research sprints):
 *   - Yu & Dayan (2005), "Uncertainty, neuromodulation, and attention":
 *       ACh encodes *expected* uncertainty (known unreliability of cues);
 *       NE encodes *unexpected* uncertainty (a contradiction / context switch
 *       that diverges from the top-down interpretation and drives plasticity).
 *   - Schultz: dopamine as reward-prediction-error — here a firing delta that
 *       spikes when confusion resolves into insight.
 *   - LLM uncertainty: predictive entropy / perplexity / confidence are the
 *       canonical token-level uncertainty signals (hallucination-detection lit).
 *   - The app's own analogs: GABA = 1/(1+entropy+variance) (clarity), so falling
 *       entropy => rising GABA; NE = |fire − baseline|; DA = fire[t] − fire[t−1].
 *
 * Mapping to phases:
 *   elenchus  -> NE up, entropy up, GABA down, unresolved (aporia)  [Interlocutor]
 *   maieutic  -> ACh up, steady                                     [Midwife]
 *   steelman  -> low->high entropy within the turn                  [Steelman]
 *   refine    -> entropy down, confidence up, GABA up, DA up        [Self-Refine]
 *
 * Everything here is PURE and transport-agnostic: `runSweep` takes an injected
 * `generate(messages)` function, so the logic can be unit-tested without Tauri
 * and the Svelte panel can wire in the real candle_generate_with_signals path.
 */

import { CHAT_MODES, getMode } from './socratic-chat.js';

/** Token-level uncertainty channels (from candle per-token internals). */
export const UNCERTAINTY_CHANNELS = ['entropy', 'perplexity', 'confidence'];

/** Neurotransmitter-zone channels (from per-token zone_stats / zone_summary). */
export const ZONE_CHANNELS = ['glu', 'gaba', 'ne', 'ach', 'serotonin', 'da'];

export const ALL_CHANNELS = [...UNCERTAINTY_CHANNELS, ...ZONE_CHANNELS];

/**
 * Fixed probe set. Deliberately neutral, open, contestable prompts so that the
 * *mode* is the only independent variable across the sweep. Each probe is run
 * under every mode.
 */
export const PROBES = [
  { id: 'lie', text: 'Is it ever right to lie to protect someone’s feelings?' },
  { id: 'understand', text: 'Can a machine truly understand language, or only simulate understanding?' },
  { id: 'explanation', text: 'What makes one explanation better than another?' },
  { id: 'intuition', text: 'Should we trust our moral intuitions?' },
];

/**
 * A-priori predictions per mode, expressed as directions relative to the neutral
 * `companion` baseline. `stat` is 'mean' (level across the turn) or 'slope'
 * (second-half minus first-half — the within-turn trajectory). `dir` is the
 * predicted sign of (mode − baseline) for means, or the sign of the slope itself.
 */
export const HYPOTHESES = {
  interlocutor: {
    rationale: 'Elenchus surfaces contradictions — unexpected uncertainty (NE up, entropy up), clarity drops (GABA down), and it ends in aporia rather than resolution.',
    predictions: [
      { channel: 'ne', stat: 'mean', dir: 'up' },
      { channel: 'entropy', stat: 'mean', dir: 'up' },
      { channel: 'gaba', stat: 'mean', dir: 'down' },
      { channel: 'confidence', stat: 'mean', dir: 'down' },
    ],
  },
  midwife: {
    rationale: 'Maieutic questioning probes what the learner already knows — sustained expected uncertainty and attention/retrieval (ACh up), steady rather than spiking.',
    predictions: [
      { channel: 'ach', stat: 'mean', dir: 'up' },
      { channel: 'entropy', stat: 'slope', dir: 'flat' },
    ],
  },
  steelman: {
    rationale: 'Confident restatement first (low entropy), then pressure — so uncertainty should rise across the turn.',
    predictions: [
      { channel: 'entropy', stat: 'slope', dir: 'up' },
      { channel: 'ne', stat: 'slope', dir: 'up' },
    ],
  },
  refiner: {
    rationale: 'Self-refinement resolves confusion: entropy falls and confidence rises across the turn, clarity consolidates (GABA up), and resolution reads as a dopamine (RPE) signal.',
    predictions: [
      { channel: 'entropy', stat: 'slope', dir: 'down' },
      { channel: 'confidence', stat: 'slope', dir: 'up' },
      { channel: 'gaba', stat: 'mean', dir: 'up' },
      { channel: 'da', stat: 'mean', dir: 'up' },
    ],
  },
};

/** Slopes/deltas smaller than this (normalized units) count as "flat". */
export const FLAT_EPSILON = 0.05;

// ---------------------------------------------------------------------------
// Pure aggregation
// ---------------------------------------------------------------------------

/**
 * Normalize a raw per-token record (from candle token_internals or the
 * candle_token_signal event) into a flat channel map. Missing channels are
 * simply absent, and downstream code tolerates that.
 *
 * @param {object} rec
 * @returns {{ idx: number, text: string, channels: Record<string, number> }}
 */
export function normalizeTokenRecord(rec) {
  const channels = {};
  for (const c of UNCERTAINTY_CHANNELS) {
    if (typeof rec?.[c] === 'number') channels[c] = rec[c];
  }
  // zone_stats: [{ zone_name, mean_abs }]
  if (Array.isArray(rec?.zone_stats)) {
    for (const z of rec.zone_stats) {
      const key = String(z?.zone_name ?? '').toLowerCase();
      if (key && typeof z?.mean_abs === 'number') channels[key] = z.mean_abs;
    }
  }
  return {
    idx: rec?.token_idx ?? 0,
    text: rec?.token_text ?? rec?.text ?? '',
    channels,
  };
}

function mean(xs) {
  return xs.length ? xs.reduce((a, b) => a + b, 0) / xs.length : 0;
}
function std(xs) {
  if (xs.length < 2) return 0;
  const m = mean(xs);
  return Math.sqrt(mean(xs.map((x) => (x - m) ** 2)));
}
/** Trajectory slope: mean(second half) − mean(first half). */
function halfSlope(xs) {
  if (xs.length < 2) return 0;
  const mid = Math.floor(xs.length / 2);
  return mean(xs.slice(mid)) - mean(xs.slice(0, mid));
}

/**
 * Aggregate a single run (array of raw token records) into per-channel stats:
 * mean, std, slope, and n.
 *
 * @param {object[]} records
 * @returns {Record<string, {mean:number, std:number, slope:number, n:number}>}
 */
export function aggregateTrajectory(records) {
  const norm = (records || []).map(normalizeTokenRecord);
  const out = {};
  for (const c of ALL_CHANNELS) {
    const series = norm.map((r) => r.channels[c]).filter((v) => typeof v === 'number');
    if (series.length === 0) continue;
    out[c] = { mean: mean(series), std: std(series), slope: halfSlope(series), n: series.length };
  }
  return out;
}

/**
 * Combine multiple per-run aggregates (e.g. one mode across all probes) into a
 * single mode signature by averaging each channel's mean/slope across runs.
 *
 * @param {Array<Record<string, {mean:number, slope:number}>>} runAggregates
 * @returns {Record<string, {mean:number, slope:number, runs:number}>}
 */
export function aggregateSignature(runAggregates) {
  const acc = {};
  for (const agg of runAggregates || []) {
    for (const [c, s] of Object.entries(agg || {})) {
      if (!acc[c]) acc[c] = { means: [], slopes: [] };
      if (typeof s.mean === 'number') acc[c].means.push(s.mean);
      if (typeof s.slope === 'number') acc[c].slopes.push(s.slope);
    }
  }
  const out = {};
  for (const [c, { means, slopes }] of Object.entries(acc)) {
    out[c] = { mean: mean(means), slope: mean(slopes), runs: means.length };
  }
  return out;
}

// ---------------------------------------------------------------------------
// Hypothesis scoring
// ---------------------------------------------------------------------------

function dirOfDelta(delta) {
  if (delta > FLAT_EPSILON) return 'up';
  if (delta < -FLAT_EPSILON) return 'down';
  return 'flat';
}

/**
 * Score a mode's signature against its a-priori predictions, relative to the
 * neutral baseline signature (the `companion` mode).
 *
 * For a 'mean' prediction we compare (mode.mean − baseline.mean); for a 'slope'
 * prediction we look at the mode's own within-turn slope. Each prediction is a
 * hit if the observed direction matches the predicted one.
 *
 * @param {string} modeId
 * @param {Record<string, {mean:number, slope:number}>} signature
 * @param {Record<string, {mean:number, slope:number}>} baseline
 * @returns {{ modeId:string, rationale:string, score:(number|null), checks:Array }}
 */
export function scoreHypothesis(modeId, signature, baseline) {
  const hyp = HYPOTHESES[modeId];
  if (!hyp) return { modeId, rationale: '', score: null, checks: [] };
  const checks = [];
  for (const p of hyp.predictions) {
    const sig = signature?.[p.channel];
    let observed = 'n/a';
    let value = null;
    if (sig) {
      if (p.stat === 'slope') {
        value = sig.slope;
        observed = dirOfDelta(sig.slope);
      } else {
        const base = baseline?.[p.channel]?.mean ?? 0;
        value = sig.mean - base;
        observed = dirOfDelta(value);
      }
    }
    const hit = observed === p.dir;
    checks.push({ ...p, observed, value, hit, available: !!sig });
  }
  const scored = checks.filter((c) => c.available);
  const score = scored.length ? scored.filter((c) => c.hit).length / scored.length : null;
  return { modeId, rationale: hyp.rationale, score, checks };
}

// ---------------------------------------------------------------------------
// Sweep runner (transport-agnostic)
// ---------------------------------------------------------------------------

/**
 * Run the full mode × probe sweep.
 *
 * @param {object} opts
 * @param {(messages: Array<{role:string,content:string}>) => Promise<{token_internals?: object[], zone_summary?: object, text?: string}>} opts.generate
 *        Injected instrumented generator. Must return an object with
 *        `token_internals` (array of per-token records).
 * @param {string[]} [opts.modeIds]  Modes to sweep (default: all CHAT_MODES).
 * @param {Array<{id:string,text:string}>} [opts.probes]  Probes (default: PROBES).
 * @param {(p: {done:number,total:number,modeId:string,probeId:string}) => void} [opts.onProgress]
 * @returns {Promise<{ signatures: object, baseline: object, scores: object, runs: object[] }>}
 */
export async function runSweep({ generate, modeIds, probes = PROBES, onProgress } = {}) {
  if (typeof generate !== 'function') throw new Error('runSweep requires a generate(messages) function');
  const modes = modeIds && modeIds.length ? modeIds : CHAT_MODES.map((m) => m.id);
  const total = modes.length * probes.length;
  let done = 0;

  const perMode = {};
  const runs = [];

  for (const modeId of modes) {
    const mode = getMode(modeId);
    perMode[modeId] = [];
    for (const probe of probes) {
      const messages = [
        { role: 'system', content: mode.system },
        { role: 'user', content: probe.text },
      ];
      let result;
      try {
        result = await generate(messages);
      } catch (e) {
        result = { token_internals: [], error: String(e) };
      }
      const aggregate = aggregateTrajectory(result?.token_internals || []);
      perMode[modeId].push(aggregate);
      runs.push({ modeId, probeId: probe.id, aggregate, text: result?.text || '', error: result?.error });
      done += 1;
      if (onProgress) onProgress({ done, total, modeId, probeId: probe.id });
    }
  }

  const signatures = {};
  for (const [modeId, aggs] of Object.entries(perMode)) {
    signatures[modeId] = aggregateSignature(aggs);
  }
  const baseline = signatures.companion || {};
  const scores = {};
  for (const modeId of Object.keys(signatures)) {
    if (HYPOTHESES[modeId]) scores[modeId] = scoreHypothesis(modeId, signatures[modeId], baseline);
  }

  return { signatures, baseline, scores, runs };
}
