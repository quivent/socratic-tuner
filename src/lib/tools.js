/**
 * Tool execution IPC wrappers for the llm-tools registry.
 *
 * Thin layer between the Svelte frontend and the Rust ToolRegistry.
 * All 18 tools (Hyena + Forge) go through a single Tauri command.
 */

import { invoke } from './invoke.js';

/** Maximum tool calling rounds per user message. */
export const MAX_TOOL_ROUNDS = 8;

/** Maximum chars for a single tool result before truncation. */
const TOOL_RESULT_MAX_CHARS = 8000;

/**
 * @typedef {{ id: string, type: 'function', function: { name: string, arguments: string } }} ToolCallInfo
 */

/**
 * Fetch all tool schemas from the llm-tools registry.
 * Returns OpenAI-compatible function schemas for all 18 tools.
 * @returns {Promise<object[]>}
 */
export async function getToolSchemas() {
  return invoke('list_tool_schemas');
}

/**
 * Fetch the category-grouped instructional system prompt for tools.
 * @returns {Promise<string>}
 */
export async function getToolSystemPrompt() {
  return invoke('get_tool_system_prompt');
}

/**
 * Fetch schemas for tools relevant to a user query (keyword-based).
 * @param {string} query
 * @returns {Promise<object[]>}
 */
export async function getSuggestedToolSchemas(query) {
  return invoke('suggest_tool_schemas', { query });
}

/**
 * Classify a tool result to detect errors and generate hints.
 * @param {string} name - Tool name
 * @param {any} result - Raw result from tool execution
 * @returns {Promise<{success: boolean, is_empty: boolean, is_error: boolean, char_count: number, hint: string|null}>}
 */
export async function classifyToolResult(name, result) {
  return invoke('classify_tool_result', { name, result });
}

/**
 * Execute a tool call via the unified llm-tools registry.
 * @param {ToolCallInfo} call - OpenAI-format tool call
 * @returns {Promise<string>}
 */
export async function executeToolCall(call) {
  let args;
  try {
    args = JSON.parse(call.function.arguments);
  } catch {
    return `Error: invalid arguments JSON: ${call.function.arguments}`;
  }

  try {
    const result = await invoke('execute_tool', {
      name: call.function.name,
      args,
    });
    if (typeof result === 'string') return result;
    return JSON.stringify(result, null, 2);
  } catch (e) {
    return `Error: ${e}`;
  }
}

/**
 * Format and truncate a tool result for context injection.
 * @param {string} toolName
 * @param {string} rawResult
 * @returns {string}
 */
export function formatToolResult(toolName, rawResult) {
  const prefix = `[Tool Result: ${toolName}]\n`;
  if (rawResult.length <= TOOL_RESULT_MAX_CHARS) {
    return prefix + rawResult;
  }
  return prefix + rawResult.slice(0, TOOL_RESULT_MAX_CHARS) + '\n[Output truncated...]';
}
