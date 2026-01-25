/**
 * Experiment Runs API
 *
 * Definitions live in code (experiments.js).
 * Runs live in database (this file).
 *
 * This separation enables:
 * - Variant tracking: Fork F1 with different learning_rate
 * - Run history: Every execution is recorded
 * - Results storage: Outcomes linked to configs
 * - Queryability: "Show all 70B runs where p < 0.05"
 */

import { invoke } from '@tauri-apps/api/core';
import { getExperiment, FALSIFICATION_EXPERIMENTS, V7_EXPERIMENTS } from './experiments.js';

/**
 * Generate a unique run ID
 */
function generateRunId() {
  return `run-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`;
}

/**
 * Generate a unique comparison ID
 */
function generateComparisonId() {
  return `cmp-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`;
}

/**
 * Create a new experiment run from a definition
 *
 * @param {string} definitionId - F1, F2, iter1, etc.
 * @param {string} modelId - 1B, 3B, 70B
 * @param {string} condition - Which condition to run
 * @param {Object} parameterOverrides - Override default parameters
 * @param {string} parentRunId - If this is a variant of another run
 * @returns {Promise<Object>} The created run
 */
export async function createRun(definitionId, modelId, condition = null, parameterOverrides = {}, parentRunId = null) {
  const definition = getExperiment(definitionId);
  if (!definition) {
    throw new Error(`Unknown experiment definition: ${definitionId}`);
  }

  // Validate model is supported
  if (definition.models && !definition.models.includes(modelId)) {
    console.warn(`Model ${modelId} not in recommended models for ${definitionId}: ${definition.models.join(', ')}`);
  }

  const runId = generateRunId();
  const now = new Date().toISOString();

  // Create the run record
  await invoke('db_execute', {
    sql: `INSERT INTO experiment_runs
          (id, definition_id, name, status, model_id, condition, parent_run_id, created_at)
          VALUES (?, ?, ?, 'pending', ?, ?, ?, ?)`,
    params: [
      runId,
      definitionId,
      `${definitionId}-${modelId}${condition ? `-${condition}` : ''}`,
      modelId,
      condition,
      parentRunId,
      now
    ]
  });

  // Set default parameters from definition
  const defaultParams = extractDefaultParams(definition, condition);
  for (const [name, value] of Object.entries(defaultParams)) {
    const isOverridden = name in parameterOverrides;
    const finalValue = isOverridden ? parameterOverrides[name] : value;

    await invoke('db_execute', {
      sql: `INSERT INTO run_parameters (run_id, param_name, param_value, param_type, is_default)
            VALUES (?, ?, ?, ?, ?)`,
      params: [
        runId,
        name,
        JSON.stringify(finalValue),
        typeof finalValue,
        isOverridden ? 0 : 1
      ]
    });
  }

  // Add any additional override parameters not in defaults
  for (const [name, value] of Object.entries(parameterOverrides)) {
    if (!(name in defaultParams)) {
      await invoke('db_execute', {
        sql: `INSERT INTO run_parameters (run_id, param_name, param_value, param_type, is_default)
              VALUES (?, ?, ?, ?, 0)`,
        params: [runId, name, JSON.stringify(value), typeof value]
      });
    }
  }

  return {
    id: runId,
    definitionId,
    modelId,
    condition,
    status: 'pending',
    parameters: { ...defaultParams, ...parameterOverrides },
    createdAt: now
  };
}

/**
 * Extract default parameters from an experiment definition
 */
function extractDefaultParams(definition, condition) {
  const params = {
    learning_rate: 0.0001,
    consolidation_timing: 'end_only',
    gaba_threshold: 0.5,
    da_weighting: true,
    layer_zones: 'default'
  };

  // Add condition-specific params if applicable
  if (condition && definition.conditions) {
    const conditionDef = definition.conditions.find(c => c.name === condition);
    if (conditionDef) {
      params.condition_description = conditionDef.description;
    }
  }

  return params;
}

/**
 * Start a run (update status to running)
 */
export async function startRun(runId) {
  const now = new Date().toISOString();
  await invoke('db_execute', {
    sql: `UPDATE experiment_runs SET status = 'running', started_at = ? WHERE id = ?`,
    params: [now, runId]
  });
}

/**
 * Complete a run (update status and completion time)
 */
export async function completeRun(runId, status = 'completed') {
  const now = new Date().toISOString();
  await invoke('db_execute', {
    sql: `UPDATE experiment_runs SET status = ?, completed_at = ? WHERE id = ?`,
    params: [status, now, runId]
  });
}

/**
 * Record a result metric for a run
 *
 * @param {string} runId - The run ID
 * @param {string} metricName - recall, p_value, correlation, etc.
 * @param {number|Object} value - The metric value
 * @param {Object} options - Additional options
 */
export async function recordResult(runId, metricName, value, options = {}) {
  const { condition = null, isPrimary = false } = options;
  const now = new Date().toISOString();

  const isNumeric = typeof value === 'number';

  await invoke('db_execute', {
    sql: `INSERT INTO run_results (run_id, metric_name, metric_value, metric_json, condition, is_primary, created_at)
          VALUES (?, ?, ?, ?, ?, ?, ?)`,
    params: [
      runId,
      metricName,
      isNumeric ? value : null,
      isNumeric ? null : JSON.stringify(value),
      condition,
      isPrimary ? 1 : 0,
      now
    ]
  });
}

/**
 * Get a run with its parameters and results
 */
export async function getRun(runId) {
  const run = await invoke('db_query_one', {
    sql: `SELECT * FROM experiment_runs WHERE id = ?`,
    params: [runId]
  });

  if (!run) return null;

  const parameters = await invoke('db_query', {
    sql: `SELECT param_name, param_value, param_type, is_default FROM run_parameters WHERE run_id = ?`,
    params: [runId]
  });

  const results = await invoke('db_query', {
    sql: `SELECT metric_name, metric_value, metric_json, condition, is_primary FROM run_results WHERE run_id = ?`,
    params: [runId]
  });

  return {
    ...run,
    parameters: parameters.reduce((acc, p) => {
      acc[p.param_name] = JSON.parse(p.param_value);
      return acc;
    }, {}),
    results: results.map(r => ({
      name: r.metric_name,
      value: r.metric_value ?? JSON.parse(r.metric_json),
      condition: r.condition,
      isPrimary: r.is_primary === 1
    }))
  };
}

/**
 * Query runs with filters
 *
 * @param {Object} filters - Query filters
 * @returns {Promise<Array>} Matching runs
 */
export async function queryRuns(filters = {}) {
  const {
    definitionId,
    modelId,
    status,
    condition,
    limit = 100,
    offset = 0
  } = filters;

  let sql = 'SELECT * FROM experiment_runs WHERE 1=1';
  const params = [];

  if (definitionId) {
    sql += ' AND definition_id = ?';
    params.push(definitionId);
  }
  if (modelId) {
    sql += ' AND model_id = ?';
    params.push(modelId);
  }
  if (status) {
    sql += ' AND status = ?';
    params.push(status);
  }
  if (condition) {
    sql += ' AND condition = ?';
    params.push(condition);
  }

  sql += ' ORDER BY created_at DESC LIMIT ? OFFSET ?';
  params.push(limit, offset);

  return invoke('db_query', { sql, params });
}

/**
 * Query runs by result metric
 *
 * Example: queryRunsByMetric('recall', '>', 0.8, { definitionId: 'F1' })
 */
export async function queryRunsByMetric(metricName, operator, value, filters = {}) {
  const { definitionId, modelId } = filters;

  let sql = `
    SELECT DISTINCT r.*
    FROM experiment_runs r
    JOIN run_results res ON r.id = res.run_id
    WHERE res.metric_name = ? AND res.metric_value ${operator} ?
  `;
  const params = [metricName, value];

  if (definitionId) {
    sql += ' AND r.definition_id = ?';
    params.push(definitionId);
  }
  if (modelId) {
    sql += ' AND r.model_id = ?';
    params.push(modelId);
  }

  sql += ' ORDER BY r.created_at DESC';

  return invoke('db_query', { sql, params });
}

/**
 * Create a comparison between runs
 */
export async function createComparison(name, definitionId, baselineRunId, treatmentRunIds, comparisonType = 'a_b') {
  const comparisonId = generateComparisonId();
  const now = new Date().toISOString();

  await invoke('db_execute', {
    sql: `INSERT INTO run_comparisons
          (id, name, comparison_type, definition_id, baseline_run_id, treatment_run_ids, created_at)
          VALUES (?, ?, ?, ?, ?, ?, ?)`,
    params: [
      comparisonId,
      name,
      comparisonType,
      definitionId,
      baselineRunId,
      JSON.stringify(treatmentRunIds),
      now
    ]
  });

  return { id: comparisonId };
}

/**
 * Record comparison conclusion
 */
export async function concludeComparison(comparisonId, conclusion, notes = null) {
  await invoke('db_execute', {
    sql: `UPDATE run_comparisons SET conclusion = ?, notes = ? WHERE id = ?`,
    params: [conclusion, notes, comparisonId]
  });
}

/**
 * Get comparison with all runs
 */
export async function getComparison(comparisonId) {
  const comparison = await invoke('db_query_one', {
    sql: `SELECT * FROM run_comparisons WHERE id = ?`,
    params: [comparisonId]
  });

  if (!comparison) return null;

  const baselineRun = await getRun(comparison.baseline_run_id);
  const treatmentIds = JSON.parse(comparison.treatment_run_ids);
  const treatmentRuns = await Promise.all(treatmentIds.map(id => getRun(id)));

  return {
    ...comparison,
    baseline: baselineRun,
    treatments: treatmentRuns
  };
}

/**
 * Fork a run to create a variant
 *
 * @param {string} parentRunId - The run to fork
 * @param {Object} parameterOverrides - Parameters to change
 * @returns {Promise<Object>} The new variant run
 */
export async function forkRun(parentRunId, parameterOverrides) {
  const parent = await getRun(parentRunId);
  if (!parent) {
    throw new Error(`Run not found: ${parentRunId}`);
  }

  return createRun(
    parent.definition_id,
    parent.model_id,
    parent.condition,
    { ...parent.parameters, ...parameterOverrides },
    parentRunId
  );
}

/**
 * Get variant lineage for a run
 */
export async function getRunLineage(runId) {
  const lineage = [];
  let currentId = runId;

  while (currentId) {
    const run = await invoke('db_query_one', {
      sql: `SELECT id, definition_id, parent_run_id, created_at FROM experiment_runs WHERE id = ?`,
      params: [currentId]
    });

    if (!run) break;

    lineage.unshift(run);
    currentId = run.parent_run_id;
  }

  return lineage;
}

/**
 * Get all variants of a run
 */
export async function getRunVariants(runId) {
  return invoke('db_query', {
    sql: `SELECT * FROM experiment_runs WHERE parent_run_id = ? ORDER BY created_at DESC`,
    params: [runId]
  });
}

/**
 * Summary statistics for an experiment definition
 */
export async function getDefinitionStats(definitionId) {
  const stats = await invoke('db_query_one', {
    sql: `
      SELECT
        COUNT(*) as total_runs,
        SUM(CASE WHEN status = 'completed' THEN 1 ELSE 0 END) as completed,
        SUM(CASE WHEN status = 'failed' THEN 1 ELSE 0 END) as failed,
        MIN(created_at) as first_run,
        MAX(created_at) as last_run
      FROM experiment_runs
      WHERE definition_id = ?
    `,
    params: [definitionId]
  });

  const primaryResults = await invoke('db_query', {
    sql: `
      SELECT
        res.metric_name,
        AVG(res.metric_value) as avg_value,
        MIN(res.metric_value) as min_value,
        MAX(res.metric_value) as max_value,
        COUNT(*) as count
      FROM run_results res
      JOIN experiment_runs r ON res.run_id = r.id
      WHERE r.definition_id = ? AND res.is_primary = 1 AND res.metric_value IS NOT NULL
      GROUP BY res.metric_name
    `,
    params: [definitionId]
  });

  return {
    definitionId,
    ...stats,
    primaryMetrics: primaryResults
  };
}

export default {
  createRun,
  startRun,
  completeRun,
  recordResult,
  getRun,
  queryRuns,
  queryRunsByMetric,
  createComparison,
  concludeComparison,
  getComparison,
  forkRun,
  getRunLineage,
  getRunVariants,
  getDefinitionStats
};
