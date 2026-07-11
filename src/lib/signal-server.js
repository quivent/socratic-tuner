/**
 * Client for the mlx signal server (mlx_signal_server.py).
 *
 * That server is stock mlx-lm plus an opt-in `signal_level` flag; when asked it
 * returns a `signals.token_internals` array alongside the normal OpenAI
 * completion. This client maps its response into the exact shape the Socratic
 * Instrument harness consumes: `{ text, token_internals, zone_summary }` — the
 * same shape as the in-app candle path — so either producer is interchangeable.
 */

export const DEFAULT_SIGNAL_SERVER = 'http://localhost:8000';

/** Probe the server's /health. Resolves with its status object or throws. */
export async function signalServerHealth(baseUrl = DEFAULT_SIGNAL_SERVER) {
  const res = await fetch(`${baseUrl.replace(/\/$/, '')}/health`, { signal: AbortSignal.timeout(2500) });
  if (!res.ok) throw new Error(`health ${res.status}`);
  return res.json();
}

/**
 * Generate a completion with per-token signals.
 *
 * @param {string} baseUrl
 * @param {Array<{role:string,content:string}>} messages
 * @param {{maxTokens?:number, temperature?:number, topP?:number, signalLevel?:string}} [opts]
 * @returns {Promise<{text:string, token_internals:object[], zone_summary:(object|null)}>}
 */
export async function signalServerGenerate(baseUrl, messages, opts = {}) {
  const { maxTokens = 160, temperature = 0.7, topP = 0.9, signalLevel = 'statistics' } = opts;
  const res = await fetch(`${baseUrl.replace(/\/$/, '')}/v1/chat/completions`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      messages,
      max_tokens: maxTokens,
      temperature,
      top_p: topP,
      signal_level: signalLevel,
    }),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}: ${await res.text()}`);
  const d = await res.json();
  return {
    text: d.choices?.[0]?.message?.content || '',
    token_internals: d.signals?.token_internals || [],
    zone_summary: d.signals?.zone_summary || null,
  };
}
