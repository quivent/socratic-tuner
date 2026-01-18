/**
 * Zone utility functions for neurotransmitter zone calculations
 *
 * Provides helpers for working with the 6-zone architecture:
 * - Glutamate (0-9)
 * - GABA (10-19)
 * - Norepinephrine (20-34)
 * - Acetylcholine (35-49)
 * - Serotonin (50-64)
 * - Dopamine (65-79)
 */

import { V8_ZONES, getZoneForLayer } from './neurotransmitters.js';

/**
 * Calculate total activation for a specific zone
 * @param {Array<number>} percentages - Array of 80 layer percentages
 * @param {string} zoneKey - Zone key (glu, gaba, ne, ach, serotonin, da)
 * @returns {number} Total activation percentage for the zone
 */
export function getZoneActivation(percentages, zoneKey) {
  if (!percentages || percentages.length !== 80) {
    console.warn('Invalid percentages array');
    return 0;
  }

  const zone = V8_ZONES[zoneKey];
  if (!zone) {
    console.warn(`Unknown zone: ${zoneKey}`);
    return 0;
  }

  const [start, end] = zone.layers;
  return percentages.slice(start, end).reduce((sum, pct) => sum + pct, 0);
}

/**
 * Get all zone activations
 * @param {Array<number>} percentages - Array of 80 layer percentages
 * @returns {Object} Map of zone keys to activation percentages
 */
export function getAllZoneActivations(percentages) {
  const zones = {};
  for (const [key] of Object.entries(V8_ZONES)) {
    zones[key] = getZoneActivation(percentages, key);
  }
  return zones;
}

/**
 * Find the most active zone
 * @param {Array<number>} percentages - Array of 80 layer percentages
 * @returns {Object} { zone: string, activation: number }
 */
export function getMostActiveZone(percentages) {
  const activations = getAllZoneActivations(percentages);
  let maxZone = 'glu';
  let maxActivation = 0;

  for (const [zone, activation] of Object.entries(activations)) {
    if (activation > maxActivation) {
      maxActivation = activation;
      maxZone = zone;
    }
  }

  return { zone: maxZone, activation: maxActivation };
}

/**
 * Check if GABA gate should be active
 * @param {Array<number>} percentages - Array of 80 layer percentages
 * @param {number} threshold - Activation threshold (default: 15)
 * @returns {boolean}
 */
export function isGabaGateActive(percentages, threshold = 15) {
  const gabaActivation = getZoneActivation(percentages, 'gaba');
  return gabaActivation > threshold;
}

/**
 * Get zone transition layers (boundaries)
 * @returns {Array<number>} Layer indices where zones transition
 */
export function getZoneBoundaries() {
  return [10, 20, 35, 50, 65];
}

/**
 * Check if a layer is at a zone boundary
 * @param {number} layer - Layer index (0-79)
 * @returns {boolean}
 */
export function isZoneBoundary(layer) {
  return getZoneBoundaries().includes(layer);
}

/**
 * Get zone info for a layer
 * @param {number} layer - Layer index (0-79)
 * @returns {Object} Zone info including name, color, icon, etc.
 */
export function getZoneInfo(layer) {
  const zoneKey = getZoneForLayer(layer);
  return V8_ZONES[zoneKey];
}

/**
 * Calculate zone balance score (how evenly distributed activation is)
 * @param {Array<number>} percentages - Array of 80 layer percentages
 * @returns {number} 0-1 score, where 1 is perfectly balanced
 */
export function getZoneBalanceScore(percentages) {
  const activations = Object.values(getAllZoneActivations(percentages));
  const mean = activations.reduce((sum, val) => sum + val, 0) / activations.length;

  if (mean === 0) return 0;

  const variance = activations.reduce((sum, val) => sum + Math.pow(val - mean, 2), 0) / activations.length;
  const cv = Math.sqrt(variance) / mean; // Coefficient of variation

  // Convert CV to 0-1 score (lower CV = more balanced)
  return Math.max(0, 1 - cv);
}

/**
 * Get dominant neurotransmitter system
 * @param {Array<number>} percentages - Array of 80 layer percentages
 * @returns {string} Description of dominant system
 */
export function getDominantSystem(percentages) {
  const { zone, activation } = getMostActiveZone(percentages);
  const zoneInfo = V8_ZONES[zone];

  if (activation < 5) {
    return 'Low activation across all zones';
  }

  return `${zoneInfo.name} dominant (${activation.toFixed(1)}%) - ${zoneInfo.system}`;
}

/**
 * Get zone-based insights
 * @param {Array<number>} percentages - Array of 80 layer percentages
 * @returns {Object} Analysis insights
 */
export function getZoneInsights(percentages) {
  const activations = getAllZoneActivations(percentages);
  const { zone: dominant, activation: maxActivation } = getMostActiveZone(percentages);
  const gabaGate = isGabaGateActive(percentages);
  const balance = getZoneBalanceScore(percentages);

  return {
    dominant: {
      zone: dominant,
      activation: maxActivation,
      info: V8_ZONES[dominant]
    },
    activations,
    gabaGate,
    balance,
    interpretation: getDominantSystem(percentages)
  };
}

/**
 * Format zone activation for display
 * @param {number} activation - Activation percentage
 * @param {number} decimals - Number of decimal places
 * @returns {string}
 */
export function formatZoneActivation(activation, decimals = 1) {
  return `${activation.toFixed(decimals)}%`;
}

/**
 * Get color gradient for zone activation
 * @param {string} zoneKey - Zone key
 * @param {number} activation - Activation value (0-100)
 * @returns {string} CSS color string
 */
export function getZoneActivationColor(zoneKey, activation) {
  const zone = V8_ZONES[zoneKey];
  if (!zone) return 'rgba(128, 128, 128, 0.5)';

  const baseColor = zone.color;
  const intensity = Math.min(1, activation / 100);

  // Parse hex color
  const r = parseInt(baseColor.slice(1, 3), 16);
  const g = parseInt(baseColor.slice(3, 5), 16);
  const b = parseInt(baseColor.slice(5, 7), 16);

  return `rgba(${r}, ${g}, ${b}, ${0.3 + intensity * 0.7})`;
}

/**
 * Validate layer percentages array
 * @param {Array<number>} percentages - Array to validate
 * @returns {Object} { valid: boolean, error: string|null }
 */
export function validateLayerPercentages(percentages) {
  if (!Array.isArray(percentages)) {
    return { valid: false, error: 'Not an array' };
  }

  if (percentages.length !== 80) {
    return { valid: false, error: `Expected 80 layers, got ${percentages.length}` };
  }

  const total = percentages.reduce((sum, val) => sum + val, 0);
  if (Math.abs(total - 100) > 0.1) {
    return { valid: false, error: `Total should be ~100%, got ${total.toFixed(2)}%` };
  }

  return { valid: true, error: null };
}
