/**
 * Safe invoke wrapper — works inside Tauri and gracefully fails in browser.
 *
 * The static import resolves at build time (Vite bundles it).
 * Inside Tauri, invoke() works normally.
 * Outside Tauri, invoke() throws — we catch and return a clear error.
 */

import { invoke as tauriInvoke } from '@tauri-apps/api/core';
import { listen as tauriListen } from '@tauri-apps/api/event';

const hasTauri = typeof window !== 'undefined' && !!window.__TAURI_INTERNALS__;

export function invoke(cmd, args) {
  if (!hasTauri) {
    return Promise.reject(new Error(`Tauri IPC unavailable (command: ${cmd}). Open via "npm run tauri dev".`));
  }
  return tauriInvoke(cmd, args);
}

export function listen(event, handler) {
  if (!hasTauri) {
    return Promise.resolve(() => {});
  }
  return tauriListen(event, handler);
}
