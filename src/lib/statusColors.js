/**
 * Unified status color mapping.
 *
 * Three contexts:
 *   - Server/connection status: getStatusColor(status, palette)
 *   - Task status (experiments, training runs): getTaskStatusColor(status)
 *   - Benchmark calibration status (object): getBenchmarkStatusColor(status)
 *
 * Palettes:
 *   - "css"  → returns CSS custom-property references (for App-level / themed usage)
 *   - "hex"  → returns raw hex colors (for inline styles in sub-components)
 */

// Server/connection status → color
const HEX = {
  ready:     '#4a9',
  running:   '#4CAF50',
  connected: '#4CAF50',
  completed: '#4a9',
  starting:  '#fa0',
  loading:   '#fa0',
  error:     '#f44',
  failed:    '#f44',
  stopped:   '#666',
  offline:   '#666',
  unknown:   '#888',
};

const CSS_VAR = {
  ready:     'var(--status-ready)',
  running:   'var(--status-running)',
  connected: 'var(--status-running)',
  completed: 'var(--status-ready)',
  starting:  'var(--status-starting)',
  loading:   'var(--status-starting)',
  error:     'var(--status-error)',
  failed:    'var(--status-error)',
  stopped:   'var(--status-stopped)',
  offline:   'var(--status-stopped)',
  unknown:   'var(--status-stopped)',
};

/**
 * Get a color for a server/connection status string.
 *
 * @param {string} status  - e.g. 'running', 'stopped', 'error', 'ready'
 * @param {'hex'|'css'}    [palette='hex'] - 'hex' for raw colors, 'css' for CSS vars
 * @returns {string}       color value
 */
export function getStatusColor(status, palette = 'hex') {
  const key = (status || '').toLowerCase();
  const map = palette === 'css' ? CSS_VAR : HEX;
  return map[key] || (palette === 'css' ? 'var(--status-stopped)' : '#888');
}

// Task status (experiments, training runs) → color
// Here "running" means in-progress (amber), not server-is-up (green)
const TASK_COLORS = {
  completed: '#4a9',
  running:   '#fa0',
  failed:    '#f44',
};

/**
 * Get a color for a task/process status (experiment, training run).
 * "running" = in-progress (amber), "completed" = success (green), "failed" = error (red).
 *
 * @param {string} status
 * @returns {string} hex color
 */
export function getTaskStatusColor(status) {
  return TASK_COLORS[(status || '').toLowerCase()] || '#888';
}

/**
 * Get a calibration-status color from a benchmark status object.
 * Used by BenchmarkPanel where status is { is_usable, status: { WeakSignal | Calibrated | ... } }.
 *
 * @param {object|null} status
 * @returns {string} hex color
 */
export function getBenchmarkStatusColor(status) {
  if (!status) return '#666';
  if (status.is_usable) return '#4a9';
  if (status.status?.WeakSignal) return '#fa0';
  return '#f44';
}
