<script>
  /**
   * TurnChangeLedger.svelte — "what did each discourse turn change in Gemma?"
   *
   * Attributes injection-history records (each: slot, value_before, value_after,
   * multiplier, timestamp) to the discourse turn that was active when they were
   * applied, and summarises the weight change per turn: slots touched, mean
   * multiplier, peak slot, and net |Δ| of raw weight values. This closes the
   * tuning loop — talk to Gemma, alter, and see exactly what moved, per turn.
   *
   * Pure/props-only; fed by ModelSurgery's `injectionHistory` + `turns`.
   */
  export let injectionHistory = []; // InjectionRecord[]: {slot,value_before,value_after,multiplier,timestamp,undone}
  export let turns = [];            // [{ n, at (unix sec), prompt }]
  export let maxTurns = 8;

  // Bucket injections into [turn.at, nextTurn.at). Anything before the first
  // turn is "pre-turn" (n = 0). Newest turn first.
  $: buckets = (() => {
    const sorted = [...turns].sort((a, b) => a.at - b.at);
    const bounds = sorted.map((t, i) => ({
      n: t.n, prompt: t.prompt, from: t.at,
      to: i + 1 < sorted.length ? sorted[i + 1].at : Infinity,
    }));
    const rows = [{ n: 0, prompt: null, from: -Infinity, to: sorted.length ? sorted[0].at : Infinity, recs: [] }];
    for (const b of bounds) rows.push({ ...b, recs: [] });
    for (const r of injectionHistory) {
      if (r.undone) continue;
      const ts = r.timestamp ?? 0;
      // place in the last bucket whose window contains ts
      let target = rows[0];
      for (const row of rows) if (ts >= row.from && ts < row.to) target = row;
      target.recs.push(r);
    }
    return rows
      .filter(r => r.recs.length > 0 || r.n > 0)
      .map(summarize)
      .reverse()
      .slice(0, maxTurns);
  })();

  function summarize(row) {
    const recs = row.recs;
    const slots = new Set(recs.map(r => r.slot)).size;
    const mult = recs.length ? recs.reduce((s, r) => s + (r.multiplier || 1), 0) / recs.length : 1;
    let peak = null, peakDelta = 0, netDelta = 0;
    for (const r of recs) {
      const d = Math.abs((r.value_after ?? 0) - (r.value_before ?? 0));
      netDelta += d;
      if (d > peakDelta) { peakDelta = d; peak = r.slot; }
    }
    return { ...row, slots, mult, peak, peakDelta, netDelta, count: recs.length };
  }

  function fmtSlot(slot) {
    return slot ? slot.replace('layer_', 'L').replace('.', '·') : '—';
  }
</script>

<div class="tcl">
  <div class="tcl-head">
    <h3>📈 Change per turn</h3>
    <span class="tcl-sub">weight edits attributed to each exchange</span>
  </div>

  {#if buckets.length === 0}
    <div class="tcl-empty">No alterations yet. Apply a plan to the attachment to see per-turn change.</div>
  {:else}
    <div class="tcl-rows">
      {#each buckets as b}
        <div class="tcl-row">
          <div class="tcl-turn">{b.n === 0 ? 'pre' : `T${b.n}`}</div>
          <div class="tcl-body">
            {#if b.prompt}<div class="tcl-prompt" title={b.prompt}>{b.prompt}</div>{/if}
            <div class="tcl-metrics">
              <span class="m"><b>{b.slots}</b> slots</span>
              <span class="m">mean <b class:up={b.mult > 1} class:down={b.mult < 1}>×{b.mult.toFixed(3)}</b></span>
              <span class="m">peak <b>{fmtSlot(b.peak)}</b> Δ{b.peakDelta.toExponential(1)}</span>
              <span class="m">net Δ <b>{b.netDelta.toExponential(2)}</b></span>
            </div>
          </div>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .tcl {
    background: var(--bg-secondary, #0d0d12);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 8px;
    padding: 10px;
    font-family: 'JetBrains Mono', 'Fira Code', monospace;
  }
  .tcl-head { display: flex; align-items: baseline; justify-content: space-between; margin-bottom: 8px; }
  .tcl-head h3 { margin: 0; font-size: 12px; color: var(--accent-primary, #4a9); font-weight: 600; }
  .tcl-sub { font-size: 9px; color: var(--text-disabled, #666); text-transform: uppercase; letter-spacing: 0.4px; }
  .tcl-empty { font-size: 10.5px; color: var(--text-disabled, #666); line-height: 1.5; }
  .tcl-rows { display: flex; flex-direction: column; gap: 6px; }
  .tcl-row { display: flex; gap: 10px; align-items: flex-start; }
  .tcl-turn {
    flex: none; width: 34px; text-align: center; font-size: 11px; font-weight: 700;
    color: var(--accent-warning, #fa0); background: rgba(255,170,0,0.1);
    border-radius: 4px; padding: 3px 0;
  }
  .tcl-body { flex: 1; min-width: 0; }
  .tcl-prompt {
    font-size: 10.5px; color: var(--text-secondary, #ccc); overflow: hidden;
    text-overflow: ellipsis; white-space: nowrap; margin-bottom: 2px;
  }
  .tcl-metrics { display: flex; flex-wrap: wrap; gap: 10px; font-size: 10px; color: var(--text-disabled, #666); }
  .tcl-metrics b { color: var(--text-secondary, #ccc); font-weight: 600; }
  .tcl-metrics b.up { color: var(--accent-success, #4CAF50); }
  .tcl-metrics b.down { color: var(--accent-error, #f44); }
</style>
