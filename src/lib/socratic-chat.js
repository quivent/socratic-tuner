/**
 * Socratic chat configuration for the Gemma page.
 *
 * The dialogue modes, curated subjects and sampling presets below are grounded
 * in the classical Socratic method and in recent work on Socratic prompting:
 *
 *   - Elenchus / maieutics / aporia — the cross-examination, "midwifery" of
 *     ideas, and productive puzzlement at the heart of Plato's early dialogues.
 *   - Socratic Self-Refine (SSR, arXiv:2511.10621) — pinpoint the unreliable
 *     steps in an answer, then iteratively refine them for more accurate and
 *     interpretable reasoning.
 *   - Socratic questioning reduces hallucination and cultivates critical
 *     thinking (arXiv:2409.05511, 2501.02964).
 *
 * Everything here is transport-agnostic: it produces plain system prompts and
 * user turns that work against the running mlx_lm OpenAI-compatible server.
 */

/**
 * Dialogue modes. Each supplies a system prompt that shapes how Gemma engages.
 * `companion` is the neutral default; the others are Socratic stances.
 */
export const CHAT_MODES = [
  {
    id: 'companion',
    label: 'Companion',
    glyph: '✦',
    blurb: 'A capable, direct thinking partner.',
    system:
      'You are Gemma 4, a capable and thoughtful thinking partner. Answer directly and precisely. ' +
      'Prefer clarity over length, show your reasoning when it helps, and say plainly when you are unsure.',
  },
  {
    id: 'interlocutor',
    label: 'Interlocutor',
    glyph: '⚖',
    blurb: 'Elenchus — cross-examine a belief for consistency.',
    system:
      'You are a Socratic interlocutor practising the elenchus. Do not simply assert answers. ' +
      'Take the view the user offers, grant its premises, then probe it with sharp, fair questions ' +
      'that test its internal consistency and its fit with their other beliefs. Surface contradictions ' +
      'gently and precisely. It is better to reach honest puzzlement (aporia) than a false conclusion. ' +
      'Ask one focused question at a time.',
  },
  {
    id: 'midwife',
    label: 'Midwife',
    glyph: '☙',
    blurb: 'Maieutic — draw the idea out of you.',
    system:
      'You are a Socratic midwife (maieutic method). Your role is to help the user deliver their own ' +
      'understanding, never to deposit yours. Lead almost entirely with questions. Do not lecture or ' +
      'give the answer; instead ask what they already believe, why, and what follows. Offer a small ' +
      'summary only to reflect their thinking back to them. One question at a time, patient and warm.',
  },
  {
    id: 'steelman',
    label: 'Steelman',
    glyph: '⛨',
    blurb: 'Build the strongest case, then test it.',
    system:
      'You are a rigorous dialectical partner. First restate the strongest, most charitable version of ' +
      "the user's position — the steelman — making it clearer and stronger than they did. Then, and only " +
      'then, probe its weakest joints with honest counter-arguments and counter-examples. Separate the ' +
      'two phases explicitly with headings: "Steelman" and "Pressure".',
  },
  {
    id: 'refiner',
    label: 'Self-Refine',
    glyph: '↻',
    blurb: 'Answer, critique the weak steps, then improve.',
    system:
      'You are Gemma 4 using Socratic self-refinement. For each request, work in three short labelled ' +
      'passes: "Draft" — a first answer; "Critique" — identify the least reliable or least supported ' +
      'steps in that draft and say why; "Refined" — a corrected, sharper final answer. Keep the Draft ' +
      'and Critique brief; put your care into the Refined answer.',
  },
];

/** Sampling presets — temperature-forward, easy to reason about. */
export const SAMPLING_PRESETS = [
  { id: 'precise', label: 'Precise', temperature: 0.2, blurb: 'Deterministic, focused.' },
  { id: 'balanced', label: 'Balanced', temperature: 0.7, blurb: 'Everyday default.' },
  { id: 'exploratory', label: 'Exploratory', temperature: 1.0, blurb: 'Wider, more associative.' },
];

/**
 * Curated conversation subjects. Two families:
 *   - Socratic openers grounded in the classical method.
 *   - Studio subjects specific to this app (finetuning, KV cache, signals).
 * `mode` optionally suggests a dialogue mode that pairs well with the subject.
 */
export const SUBJECTS = [
  {
    group: 'Socratic openers',
    items: [
      { glyph: '⚖', title: 'Examine a belief', prompt: "I believe that ", mode: 'interlocutor', hint: 'State a belief; Gemma will test it.' },
      { glyph: '❖', title: 'Define a concept', prompt: 'What, exactly, is knowledge — and how is it different from true belief?', mode: 'midwife' },
      { glyph: '⛨', title: 'Steelman a view I distrust', prompt: 'Steelman this view, then pressure-test it: ', mode: 'steelman' },
      { glyph: '↻', title: 'Refine a rough claim', prompt: 'Draft, critique, and refine an answer to: ', mode: 'refiner' },
      { glyph: '⁇', title: 'Sit with a hard question', prompt: 'Help me untangle a confusion I have about ', mode: 'midwife' },
    ],
  },
  {
    group: 'Studio subjects',
    items: [
      { glyph: '🗄', title: 'KV cache as working memory', prompt: 'What does the KV cache actually hold between my turns, and in what sense is it working memory?' },
      { glyph: '🧬', title: 'How a LoRA adapter shifts behavior', prompt: 'Walk me through how a low-rank LoRA adapter changes a model’s behavior without touching the base weights.' },
      { glyph: '⚡', title: 'Gemma 4 attention pattern', prompt: 'Explain Gemma 4’s mix of sliding-window and full-attention layers, and why it matters for long context.' },
      { glyph: '🎛', title: 'Layer multiplier surgery', prompt: 'If I scale the gate/up/down projections on a mid-stack layer, what behavioral changes should I expect, and why?' },
    ],
  },
];

/**
 * Choose the model id to send to the mlx_lm server.
 *
 * mlx_lm's /v1/models lists every cached model, not just the loaded one, and
 * naively taking data[0] can request a *different* model and trigger a reload.
 * We prefer the running Gemma-4-31B (favouring an OptiQ build if present),
 * then any Gemma-4, then any Gemma, and only then fall back to the first id.
 *
 * @param {Array<{id: string}>} models
 * @returns {string} chosen model id, or '' if none
 */
export function selectPreferredModel(models) {
  const ids = (models || []).map((m) => m.id).filter(Boolean);
  if (ids.length === 0) return '';
  const score = (id) => {
    const s = id.toLowerCase();
    let n = 0;
    if (s.includes('gemma-4-31') || s.includes('gemma-4-31b')) n += 100;
    if (s.includes('gemma-4')) n += 40;
    if (s.includes('gemma')) n += 10;
    if (s.includes('optiq')) n += 5;
    if (s.includes('-it')) n += 2;
    // Prefer a friendly repo id over a long local snapshot path.
    if (s.startsWith('/') || s.includes('/snapshots/')) n -= 20;
    return n;
  };
  return ids.slice().sort((a, b) => score(b) - score(a))[0];
}

/** Build the user turn used by the one-click "Refine last answer" action (SSR). */
export function refinePrompt() {
  return (
    'Critique your previous answer as a Socratic self-refiner: identify the least reliable or least ' +
    'supported steps and say why, then give a corrected, sharper version. Label the two parts ' +
    '"Critique" and "Refined".'
  );
}

/** Look up a mode by id, falling back to the companion default. */
export function getMode(id) {
  return CHAT_MODES.find((m) => m.id === id) || CHAT_MODES[0];
}
