/**
 * Server utilities — normalize heterogeneous server data to a unified shape,
 * plus tiny helpers for status dots and badge labels.
 */

/**
 * @typedef {Object} UnifiedServer
 * @property {string}  id
 * @property {string}  name
 * @property {string}  type    - "mlx" | "ollama" | "vllm" | "remote"
 * @property {string}  host
 * @property {number}  port
 * @property {string}  status  - "online" | "offline" | "starting" | "unknown"
 * @property {string|null} model
 * @property {string|null} gpu
 * @property {string}  source  - "auto" | "lambda" | "manual" | "conduct" | "config"
 * @property {Object}  meta    - type-specific extras
 */

export function normalizeMLX(inferenceStatus) {
  const running = inferenceStatus?.server_status === 'running';
  const starting = inferenceStatus?.server_status === 'starting';
  return {
    id: 'local-mlx',
    name: 'MLX Socratic',
    type: 'mlx',
    host: '127.0.0.1',
    port: inferenceStatus?.server_port || 8741,
    status: running ? 'online' : starting ? 'starting' : 'offline',
    model: inferenceStatus?.loaded_model || null,
    gpu: 'Apple Silicon',
    source: 'auto',
    meta: {
      backend: inferenceStatus?.backend || 'socratic',
      speculative: inferenceStatus?.speculative_enabled || false,
    },
  };
}

export function normalizeOllama(models) {
  return {
    id: 'local-ollama',
    name: 'Ollama',
    type: 'ollama',
    host: '127.0.0.1',
    port: 11434,
    status: 'online',
    model: models?.[0]?.name || null,
    gpu: 'Apple Silicon',
    source: 'auto',
    meta: { modelCount: models?.length || 0, models: models || [] },
  };
}

export function normalizeVLLM(models) {
  return {
    id: 'local-vllm',
    name: 'vLLM',
    type: 'vllm',
    host: '127.0.0.1',
    port: 8000,
    status: 'online',
    model: models?.[0]?.id || null,
    gpu: null,
    source: 'auto',
    meta: { models: models || [] },
  };
}

export function normalizeFleetServer(s) {
  return {
    id: `remote-${s.host}`,
    name: s.name || s.host,
    type: 'remote',
    host: s.host,
    port: s.port || 8080,
    status: 'unknown',
    model: null,
    gpu: s.gpu || null,
    source: s.source || 'config',
    meta: { cost_per_hour: s.cost_per_hour || null },
  };
}

export function normalizeLambdaInstance(inst) {
  return {
    id: `lambda-${inst.id}`,
    name: inst.name || inst.id,
    type: 'remote',
    host: inst.ip,
    port: 8080,
    status: inst.ip ? 'unknown' : 'offline',
    model: null,
    gpu: inst.instance_type?.description || 'GPU',
    source: 'lambda',
    meta: {
      region: inst.region?.description || '',
      instanceType: inst.instance_type?.description || '',
      lambdaId: inst.id,
    },
  };
}

/** Status dot color. */
export function dotColor(status) {
  switch (status) {
    case 'online':   return '#4CAF50';
    case 'starting': return '#fa0';
    case 'offline':  return '#666';
    default:         return '#555';
  }
}

/** Badge label for the server type tag. */
export function badgeLabel(type) {
  switch (type) {
    case 'mlx':    return 'MLX';
    case 'ollama': return 'OLLAMA';
    case 'vllm':   return 'VLLM';
    case 'remote': return 'REMOTE';
    default:       return type?.toUpperCase() || '?';
  }
}
