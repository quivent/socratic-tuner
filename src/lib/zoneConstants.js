/**
 * Shared zone constants — single source of truth.
 *
 * Zones are a hypothesis: transformer layer ranges mapped to neurotransmitter
 * analogs. These constants define the mapping; whether the mapping is
 * meaningful is an open research question.
 */

export const ZONE_COLORS = {
  GLU:  '#4ade80',
  GABA: '#60a5fa',
  ACh:  '#facc15',
  NE:   '#c084fc',
  DA:   '#f87171',
  '5-HT': '#fb923c',
};

export const ZONE_RANGES = [
  { name: 'GLU',  start: 0,  end: 10 },
  { name: 'GABA', start: 10, end: 20 },
  { name: 'ACh',  start: 20, end: 50 },
  { name: 'NE',   start: 50, end: 70 },
  { name: 'DA',   start: 70, end: 80 },
];

export const ZONE_ORDER = ['GLU', 'GABA', 'ACh', 'NE', 'DA'];

export function zoneForLayer(i) {
  if (i < 10) return 'GLU';
  if (i < 20) return 'GABA';
  if (i < 50) return 'ACh';
  if (i < 70) return 'NE';
  return 'DA';
}
