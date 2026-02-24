/**
 * SSE streaming parser with tool call accumulation.
 *
 * Async generator that streams chat completions from OpenAI-compatible
 * or Ollama APIs. Yields events: token, usage, tool_calls, done.
 *
 * Ported from Camel's streaming.ts for Socratic Tuner workbench.
 */

const DEFAULT_MAX_TOKENS = 4096;
const DEFAULT_TEMPERATURE = 0.7;

/**
 * @typedef {'token'|'usage'|'tool_calls'|'done'} StreamEventType
 * @typedef {{ type: 'token', content: string }} StreamToken
 * @typedef {{ type: 'usage', promptTokens: number, completionTokens: number, totalTokens: number, serverTps?: number }} StreamUsage
 * @typedef {{ type: 'tool_calls', calls: import('./tools.js').ToolCallInfo[] }} StreamToolCalls
 * @typedef {{ type: 'done' }} StreamDone
 * @typedef {StreamToken|StreamUsage|StreamToolCalls|StreamDone} StreamEvent
 */

/**
 * Stream chat completions from an OpenAI-compatible or Ollama endpoint.
 *
 * @param {Object} req
 * @param {string} req.serverUrl - Base URL of the inference server
 * @param {string} req.engine - 'ollama' | 'mlx' | 'vllm' | 'openai'
 * @param {string} req.model - Model name/ID
 * @param {Array<{role: string, content: string, tool_calls?: any[], tool_call_id?: string}>} req.messages
 * @param {number} [req.maxTokens]
 * @param {number} [req.temperature]
 * @param {AbortSignal} [req.signal]
 * @param {any[]} [req.tools] - OpenAI function schemas
 * @yields {StreamEvent}
 */
export async function* streamChat(req) {
  const endpoint = req.engine === 'ollama'
    ? `${req.serverUrl}/api/chat`
    : `${req.serverUrl}/v1/chat/completions`;

  const body = req.engine === 'ollama'
    ? {
        model: req.model,
        messages: req.messages,
        stream: true,
      }
    : {
        model: req.model,
        messages: req.messages,
        max_tokens: req.maxTokens ?? DEFAULT_MAX_TOKENS,
        temperature: req.temperature ?? DEFAULT_TEMPERATURE,
        stream: true,
      };

  // Add tools if provided (OpenAI-compatible only)
  if (req.tools?.length && req.engine !== 'ollama') {
    body.tools = req.tools;
  }

  const response = await fetch(endpoint, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
    signal: req.signal,
  });

  if (!response.ok) {
    throw new Error(`HTTP ${response.status}: ${response.statusText}`);
  }

  const reader = response.body?.getReader();
  if (!reader) throw new Error('No response body');

  const decoder = new TextDecoder();

  // Accumulate tool calls across chunks (keyed by index)
  const toolCallAcc = new Map();

  while (true) {
    const { done, value } = await reader.read();
    if (done) break;

    const chunk = decoder.decode(value, { stream: true });
    const lines = chunk.split('\n');

    for (const line of lines) {
      if (!line.trim()) continue;

      if (req.engine === 'ollama') {
        yield* parseOllamaLine(line);
      } else if (line.startsWith('data: ')) {
        const data = line.slice(6);
        if (data === '[DONE]') continue;

        try {
          const parsed = JSON.parse(data);
          const delta = parsed.choices?.[0]?.delta;

          // Text content
          if (delta?.content) {
            yield { type: 'token', content: delta.content };
          }

          // Streaming tool calls — accumulate by index
          if (delta?.tool_calls) {
            for (const tc of delta.tool_calls) {
              const idx = tc.index ?? 0;
              if (!toolCallAcc.has(idx)) {
                toolCallAcc.set(idx, { id: '', name: '', arguments: '' });
              }
              const acc = toolCallAcc.get(idx);
              if (tc.id) acc.id = tc.id;
              if (tc.function?.name) acc.name = tc.function.name;
              if (tc.function?.arguments) acc.arguments += tc.function.arguments;
            }
          }

          // Usage stats
          if (parsed.usage) {
            yield {
              type: 'usage',
              promptTokens: parsed.usage.prompt_tokens || 0,
              completionTokens: parsed.usage.completion_tokens || 0,
              totalTokens: parsed.usage.total_tokens || (
                (parsed.usage.prompt_tokens || 0) + (parsed.usage.completion_tokens || 0)
              ),
            };
          }
        } catch { /* malformed line, skip */ }
      }
    }
  }

  // Yield accumulated tool calls if any
  if (toolCallAcc.size > 0) {
    const calls = [];
    for (const [, acc] of toolCallAcc) {
      calls.push({
        id: acc.id || `call_${Math.random().toString(36).slice(2, 10)}`,
        type: 'function',
        function: { name: acc.name, arguments: acc.arguments },
      });
    }
    yield { type: 'tool_calls', calls };
  }

  yield { type: 'done' };
}

/**
 * Parse Llama-native tool call formats from raw model output.
 * Supports:
 *   - Llama 3.1: <function=name>{"key":"value"}</function>
 *   - Llama 3.2/3.3: [tool_name(key="value", key2="value2")]
 *   - Raw JSON: {"name": "tool_name", "parameters": {...}}
 *
 * @param {string} response - Raw model output text
 * @param {Set<string>} [knownToolNames] - Valid tool names for JSON validation
 * @returns {import('./tools.js').ToolCallInfo[]}
 */
export function parseLlamaToolCalls(response, knownToolNames) {
  const calls = [];

  // Llama 3.1 format: <function=name>{...}</function>
  const fnRegex = /<function=(\w+)>([\s\S]*?)<\/function>/g;
  let match;
  while ((match = fnRegex.exec(response)) !== null) {
    const name = match[1];
    let args = match[2].trim();
    try { JSON.parse(args); } catch { args = JSON.stringify(parseKvArgs(args)); }
    calls.push({
      id: `call_${Math.random().toString(36).slice(2, 10)}`,
      type: 'function',
      function: { name, arguments: args },
    });
  }
  if (calls.length > 0) return calls;

  // Llama 3.2/3.3 fallback: [tool_name(key="value")]
  const bracketRegex = /\[(\w+)\(([^)]*)\)\]/g;
  while ((match = bracketRegex.exec(response)) !== null) {
    const name = match[1];
    const args = JSON.stringify(parseKvArgs(match[2]));
    calls.push({
      id: `call_${Math.random().toString(36).slice(2, 10)}`,
      type: 'function',
      function: { name, arguments: args },
    });
  }
  if (calls.length > 0) return calls;

  // Raw JSON fallback (only with known tool name validation)
  if (knownToolNames?.size > 0) {
    const jsonRegex = /\{[^{}]*"name"\s*:\s*"(\w+)"[^{}]*"parameters"\s*:\s*(\{[^}]*\})[^{}]*\}/g;
    while ((match = jsonRegex.exec(response)) !== null) {
      const name = match[1];
      if (!knownToolNames.has(name)) continue;
      let args = match[2].trim();
      try { JSON.parse(args); } catch { args = JSON.stringify(parseKvArgs(args)); }
      calls.push({
        id: `call_${Math.random().toString(36).slice(2, 10)}`,
        type: 'function',
        function: { name, arguments: args },
      });
    }
  }

  return calls;
}

/** Parse key="value" pairs into an object. */
export function parseKvArgs(str) {
  const result = {};
  const kvRegex = /(\w+)\s*=\s*"([^"]*)"/g;
  let match;
  while ((match = kvRegex.exec(str)) !== null) {
    result[match[1]] = match[2];
  }
  if (Object.keys(result).length === 0) {
    const unquoted = /(\w+)\s*=\s*([^,\s]+)/g;
    while ((match = unquoted.exec(str)) !== null) {
      result[match[1]] = match[2];
    }
  }
  return result;
}

function* parseOllamaLine(line) {
  try {
    const data = JSON.parse(line);
    if (data.message?.content) {
      yield { type: 'token', content: data.message.content };
    }
    if (data.done) {
      const promptTokens = data.prompt_eval_count || 0;
      const completionTokens = data.eval_count || 0;
      const serverTps = (data.eval_count && data.eval_duration)
        ? data.eval_count / (data.eval_duration / 1e9)
        : undefined;
      yield {
        type: 'usage',
        promptTokens,
        completionTokens,
        totalTokens: promptTokens + completionTokens,
        serverTps,
      };
    }
  } catch { /* malformed line, skip */ }
}
