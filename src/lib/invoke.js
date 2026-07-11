/**
 * Safe invoke wrapper — works inside Tauri and falls back to HTTP API in browser.
 *
 * Inside Tauri: uses native IPC (fast, same process).
 * In browser:  proxies to the Axum web server at /api/:cmd (Vite dev proxy).
 */

import { invoke as tauriInvoke } from '@tauri-apps/api/core';
import { listen as tauriListen } from '@tauri-apps/api/event';

const hasTauri = typeof window !== 'undefined' && !!window.__TAURI_INTERNALS__;

export function invoke(cmd, args) {
  if (!hasTauri) {
    // Web mode: POST to Axum server via Vite proxy
    return fetch(`/api/${cmd}`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(args || {}),
    })
      .then(r => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json();
      })
      .then(data => {
        if (data.error) throw new Error(data.error);
        return data.result;
      });
  }
  return tauriInvoke(cmd, args);
}

export function listen(event, handler) {
  if (!hasTauri) {
    // Web mode: no real-time events yet (could add SSE/WebSocket later)
    return Promise.resolve(() => {});
  }
  return tauriListen(event, handler);
}
