//! Tool execution commands — thin wrappers around the llm-tools registry.
//!
//! Exposes 18 hardened tools (Hyena + Forge) to the Svelte frontend
//! via Tauri IPC. All execution, concurrency, and security handled by the crate.

use std::sync::Arc;
use tauri::State;

use llm_tools::ToolRegistry;

#[tauri::command]
pub async fn execute_tool(
    registry: State<'_, Arc<ToolRegistry>>,
    name: String,
    args: serde_json::Value,
) -> Result<serde_json::Value, String> {
    registry
        .execute_async(&name, args)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_tool_schemas(registry: State<'_, Arc<ToolRegistry>>) -> Vec<serde_json::Value> {
    registry.schemas()
}

#[tauri::command]
pub fn get_tool_system_prompt(registry: State<'_, Arc<ToolRegistry>>) -> String {
    registry.tool_system_prompt()
}

#[tauri::command]
pub fn suggest_tool_schemas(
    registry: State<'_, Arc<ToolRegistry>>,
    query: String,
) -> Vec<serde_json::Value> {
    registry.schemas_for_query(&query)
}

#[tauri::command]
pub fn classify_tool_result(
    name: String,
    result: serde_json::Value,
) -> llm_tools::ToolResultMeta {
    llm_tools::helpers::classify_result(&name, &result)
}
