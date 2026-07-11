<script>
  /**
   * VmMapExplorer — "Memory Scan" page.
   *
   * Scan a live process's IOAccelerator (GPU) memory regions via the Rust
   * backend, then hand-map raw memory blocks to Gemma 4 weight slots
   * (60 layers × {gate, up, down} = 180 slots). Those tags drive the Layer
   * Multiplier surgery, so the mapping is expensive, hand-built work — it is
   * treated as first-class state here (visible coverage, a movable cursor,
   * per-slot untag, and export/import so a scan session survives a restart).
   *
   * Auto-scans on mount: the page's whole purpose is live memory data, so it
   * never opens empty. Find PID + Scan remain available for re-running after
   * the target restarts (new PID) or when filters change.
   *
   * Backend invoke contract (unchanged):
   *   vmmap_find_pid { port }
   *   vmmap_scan_regions { pid, filterLabel, minSizeMb } -> { regions, groups, total_mb }
   *   vmmap_tag_region { layer, component, address, sizeMb, label }
   *   vmmap_batch_tag { component, startLayer, addresses, sizeMb, label } -> count
   *   vmmap_untag_region { layer, component }
   *   vmmap_clear_tags
   *   vmmap_get_tags -> { "layer_N.comp": { address, size_mb, label } }
   */
  import { onMount } from 'svelte';
  import { invoke } from '../lib/invoke.js';

  // ─── Architecture constants ──────────────────────────────────────────
  const TOTAL_LAYERS = 60;
  const COMPONENTS = ['gate', 'up', 'down'];
  const TOTAL_SLOTS = TOTAL_LAYERS * COMPONENTS.length; // 180
  const FULL_ATTN_LAYERS = new Set([6, 12, 18, 24, 30, 36, 42, 48, 54, 60]);

  // Expected block sizes (MB) so the UI can flag which raw regions are the
  // taggable weight tensors instead of leaving it to eyeballing a text blob.
  const EXPECTED = [
    { key: 'mlp', mb: 324, label: 'MLP proj', tol: 0.18 },
    { key: 'attn', mb: 40, label: 'attn q/k/v/o', tol: 0.25 },
  ];

  const GEMMA_REF = `Gemma 4 31B — 60 Layers
10 Full Global Attention (every 6th)
50 Local/Sliding Window

Per-Layer MLP (GeGLU):
  gate_proj: 4608×36864 ≈ 324 MB
  up_proj:   4608×36864 ≈ 324 MB
  down_proj: 36864×4608 ≈ 324 MB

Per-Layer Attention:
  q/k/v/o:   4608×4608  ≈ 40 MB each

Expect: ~180 large blocks (gate+up+down × 60)
        ~240 medium blocks (q/k/v/o × 60)`;

  // ─── Scan state ──────────────────────────────────────────────────────
  let pid = '';
  let filterLabel = 'IOAccelerator';
  let minSizeMb = 0;
  let regions = [];
  let groups = [];
  let totalMb = 0;
  let tags = {};
  let scanning = false;
  let error = '';
  let lastScanAt = null;

  // ─── View state ──────────────────────────────────────────────────────
  let sortMode = 'size';          // 'size' | 'address'
  let query = '';                 // client-side search
  let tagFilter = 'all';          // 'all' | 'tagged' | 'untagged'
  let sizeFilter = 'all';         // 'all' | 'mlp' | 'attn'
  let refOpen = false;            // collapsible architecture reference
  let justTagged = '';            // transient feedback
  let copied = '';                // transient copy feedback

  // ─── Verification (read the actual float32 at an address) ────────────
  let readValues = {};            // slot -> f32, from Verify (vmmap_extract_tagged)
  let peekValues = {};            // address -> f32, from per-region peek
  let verifying = false;

  // ─── Workshop state ──────────────────────────────────────────────────
  let selected = new Set();       // addresses selected for batch ops
  let batchBusy = false;
  let activity = [];              // session log: { t, msg, kind }
  let logOpen = false;
  const PEEK_CAP = 96;            // bound bulk reads so the UI stays responsive

  // ─── Targeting: matching + confidence ────────────────────────────────
  let slotCost = {};              // slotKey -> match cost (lower = more confident)
  let matchInfo = null;           // { matched, slots, spare, lowConf, regular }

  // ─── Surgery plan (multiplier injection) ─────────────────────────────
  let plan = null;                // { edits:[{slot,layer,comp,address,mult,cur,next}], count, layers }
  let injecting = false;
  let injectResult = null;        // { success, failed, total }
  let confirmInject = false;
  let multipliers = {};           // synced copy of Gemma Studio matrix { layer_N:{gate,up,down} }
  let preInject = null;           // { snapshot:{slot:val}, at } — for landed-check + revert
  let landed = null;              // { checked, ok } — did the writes take?

  // ─── Captures: persisted verbatim snapshots of tagged weights ────────
  let captures = [];              // [{ id, name, at, count, values:{slot:val} }]

  // ─── Tag cursor (the "next slot to fill") ────────────────────────────
  let cursorLayer = 1;
  let cursorComp = 'gate';
  let autoAdvance = true;

  let importInput; // <input type=file>

  onMount(async () => {
    multipliers = loadMultipliers();
    captures = loadCaptures();
    await findPid();
    if (pid) await scan();
    else await refreshTags();
  });

  // ─── Backend calls ───────────────────────────────────────────────────
  async function findPid() {
    try {
      const found = await invoke('vmmap_find_pid', { port: 8000 });
      if (found) { pid = String(found); error = ''; }
      else error = 'No process found on port 8000';
    } catch (e) { error = String(e); }
  }

  async function scan() {
    if (!pid) { error = 'Enter a PID'; return; }
    scanning = true;
    error = '';
    try {
      const result = await invoke('vmmap_scan_regions', {
        pid: parseInt(pid),
        filterLabel,
        minSizeMb: parseFloat(minSizeMb) || 0,
      });
      regions = result.regions;
      groups = result.groups;
      totalMb = result.total_mb;
      lastScanAt = new Date();
      logEvent(`scanned ${regions.length} regions · ${totalMb} MB`, 'scan');
    } catch (e) {
      error = String(e);
      regions = [];
      groups = [];
    }
    scanning = false;
    await refreshTags();
  }

  async function refreshTags() {
    try { tags = await invoke('vmmap_get_tags'); }
    catch { tags = {}; }
  }

  // Read the float32 living at every tagged slot's address, so a tag can be
  // confirmed as pointing at real, plausible weight data rather than garbage.
  async function verifyTags() {
    if (!pid) { error = 'Scan or enter a PID first'; return; }
    if (tagCount === 0) return;
    verifying = true;
    error = '';
    try {
      readValues = await invoke('vmmap_extract_tagged', { pid: parseInt(pid) });
      // Feed the reads back to the matcher: known-bad addresses will be
      // penalised (and good ones trusted) the next time Match runs.
      const merged = { ...peekValues };
      for (const [slot, v] of Object.entries(readValues)) {
        const addr = tags[slot]?.address;
        if (addr) merged[addr] = v;
      }
      peekValues = merged;
      const ok = Object.entries(readValues).filter(([s, v]) => tags[s] && plausibleFloat(v)).length;
      logEvent(`verified ${ok}/${Object.keys(readValues).length} plausible`, ok === Object.keys(readValues).length ? 'ok' : 'warn');
      flashTagged(`verified ${ok}/${Object.keys(readValues).length} plausible`);
    } catch (e) { error = String(e); }
    verifying = false;
  }

  // Read the first float32 at a region before committing a tag.
  async function peekRegion(address) {
    if (!pid) { error = 'Scan or enter a PID first'; return; }
    try {
      const v = await invoke('vmmap_read_value', { pid: parseInt(pid), address });
      peekValues = { ...peekValues, [address]: v };
    } catch {
      peekValues = { ...peekValues, [address]: NaN };
    }
  }

  function plausibleFloat(v) {
    return typeof v === 'number' && Number.isFinite(v) && Math.abs(v) < 100;
  }
  function fmtFloat(v) {
    if (typeof v !== 'number' || Number.isNaN(v)) return 'NaN';
    if (!Number.isFinite(v)) return v > 0 ? '∞' : '-∞';
    if (v === 0) return '0';
    const a = Math.abs(v);
    return (a < 0.001 || a >= 10000) ? v.toExponential(2) : v.toFixed(4);
  }

  async function tagRegion(address, sizeMb, label) {
    try {
      await invoke('vmmap_tag_region', {
        layer: cursorLayer, component: cursorComp, address, sizeMb, label,
      });
      logEvent(`tag L${cursorLayer}·${cursorComp} ← 0x${address.slice(0, 10)}`, 'tag');
      flashTagged(`L${cursorLayer}·${cursorComp}`);
      if (autoAdvance) advanceCursor();
      await refreshTags();
    } catch (e) { error = String(e); }
  }

  async function batchTag(groupAddresses) {
    try {
      const count = await invoke('vmmap_batch_tag', {
        component: cursorComp,
        startLayer: cursorLayer,
        addresses: groupAddresses,
        sizeMb: 0,
        label: filterLabel,
      });
      flashTagged(`${count} slots from L${cursorLayer}·${cursorComp}`);
      cursorLayer = Math.min(cursorLayer + count, TOTAL_LAYERS);
      await refreshTags();
    } catch (e) { error = String(e); }
  }

  async function untagSlot(layer, component) {
    try {
      await invoke('vmmap_untag_region', { layer, component });
      logEvent(`untag L${layer}·${component}`, 'untag');
      await refreshTags();
    } catch (e) { error = String(e); }
  }

  async function untagRegion(address) {
    const slot = addrToSlot[address];
    if (!slot) return;
    const p = parseSlot(slot);
    if (p) await untagSlot(p.layer, p.comp);
  }

  async function clearTags() {
    try { await invoke('vmmap_clear_tags'); tags = {}; readValues = {}; slotCost = {}; matchInfo = null; plan = null; injectResult = null; logEvent('cleared all tags', 'untag'); }
    catch (e) { error = String(e); }
  }

  // ─── Cursor control ──────────────────────────────────────────────────
  function advanceCursor() {
    if (cursorComp === 'gate') cursorComp = 'up';
    else if (cursorComp === 'up') cursorComp = 'down';
    else { cursorComp = 'gate'; cursorLayer = Math.min(cursorLayer + 1, TOTAL_LAYERS); }
  }
  function setCursor(layer, comp) { cursorLayer = layer; cursorComp = comp; }
  function jumpNextEmpty() {
    for (let l = 1; l <= TOTAL_LAYERS; l++) {
      for (const c of COMPONENTS) {
        if (!tags[slotKey(l, c)]) { setCursor(l, c); return; }
      }
    }
  }

  // ─── Tag map export / import (survives backend restart) ──────────────
  function exportTags() {
    const stamp = new Date().toISOString().slice(0, 19).replace(/[:-]/g, '');
    const blob = new Blob([JSON.stringify(tags, null, 2)], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `vmmap_tags_${stamp}.json`;
    a.click();
    URL.revokeObjectURL(url);
  }
  async function importTags(event) {
    const file = event.target.files?.[0];
    if (!file) return;
    try {
      const data = JSON.parse(await file.text());
      let n = 0;
      for (const [slot, info] of Object.entries(data)) {
        const p = parseSlot(slot);
        if (!p || !info?.address) continue;
        await invoke('vmmap_tag_region', {
          layer: p.layer, component: p.comp,
          address: info.address, sizeMb: info.size_mb ?? 0, label: info.label ?? '',
        });
        n++;
      }
      logEvent(`imported ${n} tags`, 'tag');
      flashTagged(`imported ${n} tags`);
      await refreshTags();
    } catch (e) { error = `Import failed: ${e}`; }
    event.target.value = '';
  }

  // ─── Small helpers ───────────────────────────────────────────────────
  function slotKey(layer, comp) { return `layer_${layer}.${comp}`; }
  function parseSlot(slot) {
    const m = /^layer_(\d+)\.(\w+)$/.exec(slot);
    return m ? { layer: parseInt(m[1]), comp: m[2] } : null;
  }
  function matchExpected(mb) {
    for (const e of EXPECTED) {
      if (e.mb > 0 && Math.abs(mb - e.mb) / e.mb <= e.tol) return e;
    }
    return null;
  }
  function flashTagged(msg) {
    justTagged = msg;
    setTimeout(() => { if (justTagged === msg) justTagged = ''; }, 1400);
  }
  async function copyAddr(address) {
    try {
      await navigator.clipboard.writeText(`0x${address}`);
      copied = address;
      setTimeout(() => { if (copied === address) copied = ''; }, 1000);
    } catch { /* clipboard unavailable */ }
  }

  // ─── Workshop: activity log ──────────────────────────────────────────
  function logEvent(msg, kind = 'info') {
    activity = [{ t: new Date(), msg, kind }, ...activity].slice(0, 60);
  }

  // ─── Workshop: selection + batch ops ─────────────────────────────────
  function toggleSelect(address) {
    const next = new Set(selected);
    next.has(address) ? next.delete(address) : next.add(address);
    selected = next;
  }
  function selectAllVisible() {
    selected = new Set(visibleRegions.map((r) => r.address));
  }
  function clearSelection() { selected = new Set(); }
  function toggleSelectAll() { allVisibleSelected ? clearSelection() : selectAllVisible(); }

  async function tagSelected() {
    if (selected.size === 0) return;
    batchBusy = true;
    // tag in the order they appear in the table, advancing the cursor
    const ordered = visibleRegions.filter((r) => selected.has(r.address));
    const start = `L${cursorLayer}·${cursorComp}`;
    let n = 0;
    for (const r of ordered) {
      try {
        await invoke('vmmap_tag_region', {
          layer: cursorLayer, component: cursorComp,
          address: r.address, sizeMb: r.size_mb, label: r.label,
        });
        advanceCursor();
        n++;
      } catch (e) { error = String(e); break; }
    }
    await refreshTags();
    clearSelection();
    batchBusy = false;
    logEvent(`tagged ${n} regions from ${start}`, 'tag');
    flashTagged(`tagged ${n}`);
  }

  async function peekList(addresses) {
    batchBusy = true;
    const next = { ...peekValues };
    let n = 0;
    for (const address of addresses.slice(0, PEEK_CAP)) {
      try {
        next[address] = await invoke('vmmap_read_value', { pid: parseInt(pid), address });
      } catch { next[address] = NaN; }
      n++;
    }
    peekValues = next;
    batchBusy = false;
    logEvent(`peeked ${n} regions`, 'peek');
  }
  function peekSelected() {
    if (!pid) { error = 'Scan or enter a PID first'; return; }
    peekList([...selected]);
  }
  function peekVisible() {
    if (!pid) { error = 'Scan or enter a PID first'; return; }
    peekList(visibleRegions.map((r) => r.address));
  }

  // ─── Targeting: stable matching (marriage) of MLP regions ↔ slots ────
  // The three MLP matrices per layer (gate, up, down) are all ~324 MB, so
  // size can't tell them apart. We instead run Gale–Shapley: each ~324 MB
  // region proposes to the 180 MLP slots, both sides ranking by the same
  // multi-signal cost — address order (memory layout), size fidelity, and,
  // where peeked, read-value plausibility. This is robust when the scan
  // caught extra ~324 MB allocations that are not weights.
  function ordinalToSlot(p) { return { layer: Math.floor(p / 3) + 1, comp: COMPONENTS[p % 3] }; }
  function matchCost(cand, ri, p) {
    const r = cand[ri];
    let c = Math.abs(ri - p);                          // address-order vs slot-order
    c += (Math.abs(r.size_mb - 324) / 324) * 6;        // size fidelity
    const v = peekValues[r.address];
    if (v !== undefined && !plausibleFloat(v)) c += 50; // known-bad read = strong penalty
    return c;
  }
  function analyzeStride(sorted) {
    const starts = sorted.map((r) => parseInt(r.address, 16));
    const gaps = [];
    for (let i = 1; i < starts.length; i++) gaps.push(starts[i] - starts[i - 1]);
    if (!gaps.length) return { stride: 0, regular: 1 };
    const s = [...gaps].sort((a, b) => a - b);
    const median = s[Math.floor(s.length / 2)] || 1;
    const regular = gaps.filter((g) => Math.abs(g - median) <= Math.abs(median) * 0.15).length / gaps.length;
    return { stride: median, regular };
  }

  async function autoAssignMlp() {
    const cand = regions
      .filter((r) => matchExpected(r.size_mb)?.key === 'mlp')
      .sort((a, b) => parseInt(a.address, 16) - parseInt(b.address, 16));
    if (cand.length === 0) { error = 'No ~324 MB MLP blocks to match.'; return; }

    const N = TOTAL_SLOTS;
    const pref = cand.map((_, ri) =>
      Array.from({ length: N }, (_, p) => p).sort((a, b) => matchCost(cand, ri, a) - matchCost(cand, ri, b)));
    const nextProp = new Array(cand.length).fill(0);
    const holder = new Array(N).fill(-1);              // slot -> region index
    const free = cand.map((_, i) => i);
    while (free.length) {
      const ri = free.pop();
      if (nextProp[ri] >= pref[ri].length) continue;   // ran out of slots (more regions than slots)
      const p = pref[ri][nextProp[ri]++];
      if (holder[p] === -1) holder[p] = ri;
      else if (matchCost(cand, ri, p) < matchCost(cand, holder[p], p)) { free.push(holder[p]); holder[p] = ri; }
      else free.push(ri);
    }

    batchBusy = true; error = '';
    const cost = {};
    let n = 0, low = 0;
    for (let p = 0; p < N; p++) {
      const ri = holder[p];
      if (ri < 0) continue;
      const { layer, comp } = ordinalToSlot(p);
      const c = matchCost(cand, ri, p);
      cost[slotKey(layer, comp)] = c;
      if (c > 3) low++;
      try {
        await invoke('vmmap_tag_region', { layer, component: comp, address: cand[ri].address, sizeMb: cand[ri].size_mb, label: cand[ri].label });
        n++;
      } catch (e) { error = String(e); break; }
    }
    slotCost = cost;
    const stride = analyzeStride(cand);
    matchInfo = { matched: n, slots: N, spare: Math.max(0, cand.length - n), lowConf: low, regular: stride.regular };
    await refreshTags();
    batchBusy = false;
    jumpNextEmpty();
    logEvent(`married ${n}/${N} slots · ${cand.length} candidates · ${(stride.regular * 100).toFixed(0)}% regular stride${low ? ` · ${low} low-confidence` : ''}`, low ? 'warn' : 'ok');
    flashTagged(`matched ${n}/${N}`);
  }

  // ─── Surgery plan: pair the tagged map with the multiplier matrix ────
  // GemmaStudio persists the per-layer multipliers to localStorage in the
  // exact shape vmmap_inject expects: { layer_N: { gate, up, down } }.
  function loadMultipliers() {
    try {
      const s = JSON.parse(localStorage.getItem('gemma-studio-state') || '{}');
      return s.matrix || {};
    } catch { return {}; }
  }
  function syncMultipliers() {
    multipliers = loadMultipliers();
    logEvent(`synced multipliers · ${armedCount} slots armed across ${armedLayers} layers`, 'info');
  }
  function buildPlan() {
    multipliers = loadMultipliers();
    const edits = [];
    for (const [slot, info] of Object.entries(tags)) {
      const p = parseSlot(slot);
      if (!p) continue;
      const mult = multipliers?.[`layer_${p.layer}`]?.[p.comp] ?? 1.0;
      if (mult === 1.0) continue;
      const cur = readValues[slot];
      edits.push({
        slot, layer: p.layer, comp: p.comp, address: info.address, mult,
        cur: typeof cur === 'number' ? cur : null,
        next: (typeof cur === 'number' && Number.isFinite(cur)) ? cur * mult : null,
      });
    }
    edits.sort((a, b) => a.layer - b.layer || COMPONENTS.indexOf(a.comp) - COMPONENTS.indexOf(b.comp));
    plan = { edits, count: edits.length, layers: new Set(edits.map((e) => e.layer)).size };
    confirmInject = false;
    injectResult = null;
    landed = null;
    logEvent(`built plan: ${edits.length} edits across ${plan.layers} layers`, 'info');
  }
  async function injectPlan() {
    if (!pid || !plan?.count) return;
    injecting = true; error = '';
    try {
      const m = loadMultipliers();
      // capture BEFORE, cut, capture AFTER — prove the write landed.
      const pre = await invoke('vmmap_extract_tagged', { pid: parseInt(pid) });
      injectResult = await invoke('vmmap_inject', { pid: parseInt(pid), multipliers: m });
      const post = await invoke('vmmap_extract_tagged', { pid: parseInt(pid) });
      readValues = post;
      let checked = 0, ok = 0;
      for (const e of plan.edits) {
        const a = pre[e.slot], b = post[e.slot];
        if (typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b)) {
          checked++;
          const expected = a * e.mult;
          if (Math.abs(b - expected) <= Math.max(1e-6, Math.abs(expected) * 0.02)) ok++;
        }
      }
      landed = { checked, ok };
      preInject = { snapshot: pre, at: new Date() };
      // auto-save the pre-cut snapshot as a persisted, restorable baseline
      pushCapture(`pre-injection ${new Date().toLocaleTimeString()}`, pre);
      logEvent(`injected ${injectResult.success}/${injectResult.total} · landed ${ok}/${checked}`, ok < checked ? 'warn' : 'ok');
    } catch (e) { error = String(e); }
    injecting = false;
    confirmInject = false;
  }
  async function revertInjection() {
    if (!pid || !preInject) return;
    injecting = true; error = '';
    try {
      const r = await invoke('vmmap_restore_values', { pid: parseInt(pid), values: slotMapToAddr(preInject.snapshot) });
      readValues = await invoke('vmmap_extract_tagged', { pid: parseInt(pid) });
      logEvent(`reverted ${r.success}/${r.total} (verbatim restore)${r.failed ? ` · ${r.failed} failed` : ''}`, r.failed ? 'warn' : 'ok');
      preInject = null; landed = null; injectResult = null;
    } catch (e) { error = String(e); }
    injecting = false;
  }

  // ─── Captures: verbatim snapshot / restore (survives restart) ────────
  function loadCaptures() {
    try { return JSON.parse(localStorage.getItem('vmmap-captures') || '[]'); } catch { return []; }
  }
  function saveCaptures() {
    try { localStorage.setItem('vmmap-captures', JSON.stringify(captures.slice(0, 20))); } catch { /* quota */ }
  }
  function pushCapture(name, values) {
    const cap = { id: `${Date.now()}-${Math.random().toString(36).slice(2, 6)}`, name, at: new Date().toISOString(), count: Object.keys(values).length, values };
    captures = [cap, ...captures].slice(0, 20);
    saveCaptures();
    return cap;
  }
  // resolve a { slot: value } snapshot to { address: value } via current tags
  function slotMapToAddr(snapshot) {
    const byAddr = {};
    for (const [slot, val] of Object.entries(snapshot)) {
      const addr = tags[slot]?.address;
      if (addr) byAddr[addr] = val;
    }
    return byAddr;
  }
  async function captureNow() {
    if (!pid) { error = 'Scan or enter a PID first'; return; }
    if (tagCount === 0) { error = 'Tag slots before capturing'; return; }
    try {
      const values = await invoke('vmmap_extract_tagged', { pid: parseInt(pid) });
      const cap = pushCapture(`baseline ${new Date().toLocaleTimeString()}`, values);
      logEvent(`captured ${cap.count} slot values → "${cap.name}"`, 'ok');
      flashTagged(`captured ${cap.count}`);
    } catch (e) { error = String(e); }
  }
  async function restoreCapture(cap) {
    if (!pid) { error = 'Scan or enter a PID first'; return; }
    const byAddr = slotMapToAddr(cap.values);
    const missing = cap.count - Object.keys(byAddr).length;
    injecting = true; error = '';
    try {
      const r = await invoke('vmmap_restore_values', { pid: parseInt(pid), values: byAddr });
      readValues = await invoke('vmmap_extract_tagged', { pid: parseInt(pid) });
      logEvent(`restored ${r.success}/${r.total} from "${cap.name}"${r.failed ? ` · ${r.failed} failed` : ''}${missing ? ` · ${missing} untagged skipped` : ''}`, r.failed ? 'warn' : 'ok');
      preInject = null; landed = null; injectResult = null;
    } catch (e) { error = String(e); }
    injecting = false;
  }
  function deleteCapture(id) {
    captures = captures.filter((c) => c.id !== id);
    saveCaptures();
  }
  function exportCapture(cap) {
    const blob = new Blob([JSON.stringify(cap, null, 2)], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `vmmap_capture_${cap.name.replace(/[^a-z0-9]+/gi, '_')}.json`;
    a.click();
    URL.revokeObjectURL(url);
  }
  let captureImportInput;
  async function importCapture(event) {
    const file = event.target.files?.[0];
    if (!file) return;
    try {
      const cap = JSON.parse(await file.text());
      if (!cap?.values) throw new Error('not a capture file');
      pushCapture(cap.name || `imported ${new Date().toLocaleTimeString()}`, cap.values);
      logEvent(`imported capture "${cap.name}" (${Object.keys(cap.values).length} values)`, 'info');
    } catch (e) { error = `Capture import failed: ${e}`; }
    event.target.value = '';
  }

  // ─── Workshop: sorting ───────────────────────────────────────────────
  function setSort(key) { sortMode = key; }
  function sortArrow(key) {
    if (sortMode !== key) return '';
    return key === 'size' ? '↓' : '↑';
  }

  // ─── Derived data ────────────────────────────────────────────────────
  $: sortedRegions = (() => {
    const arr = [...regions];
    if (sortMode === 'size') arr.sort((a, b) => b.size_mb - a.size_mb);
    else if (sortMode === 'address') arr.sort((a, b) => parseInt(a.address, 16) - parseInt(b.address, 16));
    else if (sortMode === 'label') arr.sort((a, b) => a.label.localeCompare(b.label) || b.size_mb - a.size_mb);
    else if (sortMode === 'slot') arr.sort((a, b) => {
      const sa = addrToSlot[a.address], sb = addrToSlot[b.address];
      if (sa && sb) { const pa = parseSlot(sa), pb = parseSlot(sb); return (pa.layer - pb.layer) || (COMPONENTS.indexOf(pa.comp) - COMPONENTS.indexOf(pb.comp)); }
      if (sa) return -1;
      if (sb) return 1;
      return b.size_mb - a.size_mb;
    });
    return arr;
  })();

  // address → slot back-reference (which weight slot a region is tagged as)
  $: addrToSlot = (() => {
    const m = {};
    for (const [slot, info] of Object.entries(tags)) m[info.address] = slot;
    return m;
  })();

  $: visibleRegions = sortedRegions.filter((r) => {
    if (query) {
      const q = query.toLowerCase();
      if (!(`${r.label} ${r.address}`.toLowerCase().includes(q))) return false;
    }
    if (tagFilter === 'tagged' && !addrToSlot[r.address]) return false;
    if (tagFilter === 'untagged' && addrToSlot[r.address]) return false;
    if (sizeFilter !== 'all') {
      const m = matchExpected(r.size_mb);
      if (!m || m.key !== sizeFilter) return false;
    }
    return true;
  });

  $: allVisibleSelected = visibleRegions.length > 0 && visibleRegions.every((r) => selected.has(r.address));

  $: tagCount = Object.keys(tags).length;
  $: mlpSizedCount = regions.filter((r) => matchExpected(r.size_mb)?.key === 'mlp').length;
  $: compProgress = COMPONENTS.map((c) => ({
    comp: c,
    done: Array.from({ length: TOTAL_LAYERS }, (_, i) => i + 1).filter((l) => tags[slotKey(l, c)]).length,
  }));

  // numerically-ordered tag list (fixes lexicographic layer_1, layer_10, ...)
  $: tagEntries = Object.entries(tags)
    .map(([slot, info]) => {
      const p = parseSlot(slot);
      return { slot, layer: p?.layer ?? 0, comp: p?.comp ?? '', info };
    })
    .sort((a, b) => a.layer - b.layer || COMPONENTS.indexOf(a.comp) - COMPONENTS.indexOf(b.comp));

  $: cursorTaggedAddr = tags[slotKey(cursorLayer, cursorComp)]?.address ?? null;

  // verification rollup (only count reads for slots still tagged)
  $: verifiedCount = Object.keys(readValues).filter((s) => tags[s]).length;
  $: verifiedPlausible = Object.entries(readValues).filter(([s, v]) => tags[s] && plausibleFloat(v)).length;

  // ─── Aggregations (scan analysis) ────────────────────────────────────
  // Expected Gemma 4 census: 180 MLP proj blocks (~324MB), 240 attn (~40MB)
  $: mlpFound = regions.filter((r) => matchExpected(r.size_mb)?.key === 'mlp').length;
  $: attnFound = regions.filter((r) => matchExpected(r.size_mb)?.key === 'attn').length;
  $: taggedMb = regions.filter((r) => addrToSlot[r.address]).reduce((s, r) => s + r.size_mb, 0);
  $: largestMb = regions.reduce((m, r) => Math.max(m, r.size_mb), 0);

  const HISTO_BUCKETS = [
    { label: '<10', lo: 0, hi: 10 },
    { label: '10–50', lo: 10, hi: 50 },
    { label: '50–150', lo: 50, hi: 150 },
    { label: '150–300', lo: 150, hi: 300 },
    { label: '300–350', lo: 300, hi: 350, band: 'mlp' },
    { label: '≥350', lo: 350, hi: Infinity },
  ];
  $: histogram = HISTO_BUCKETS.map((b) => ({
    ...b,
    count: regions.filter((r) => r.size_mb >= b.lo && r.size_mb < b.hi).length,
  }));
  $: histoMax = Math.max(1, ...histogram.map((b) => b.count));

  // Combined read values (tagged verify + per-region peek) → live statistics
  $: allReads = (() => {
    const vals = [];
    for (const [slot, v] of Object.entries(readValues)) if (tags[slot]) vals.push(v);
    for (const v of Object.values(peekValues)) vals.push(v);
    return vals;
  })();
  $: readStats = (() => {
    const n = allReads.length;
    const good = allReads.filter(plausibleFloat);
    if (good.length === 0) return { n, ok: 0, min: null, max: null, mean: null };
    return {
      n, ok: good.length,
      min: Math.min(...good),
      max: Math.max(...good),
      mean: good.reduce((s, v) => s + v, 0) / good.length,
    };
  })();

  // Self-aware "what should I do next" — reads live state, proposes one action.
  $: suggestion = (() => {
    if (!pid) return { msg: 'No target process bound.', label: 'Find :8000', act: findPid, tone: 'warn' };
    if (scanning) return null;
    if (regions.length === 0) return { msg: 'Nothing scanned yet.', label: 'Scan', act: scan, tone: 'warn' };
    if (tagCount === 0 && mlpFound >= TOTAL_SLOTS)
      return { msg: `${mlpFound} MLP blocks (~324 MB) found — enough to fill all ${TOTAL_SLOTS} slots.`, label: `Auto-assign ${TOTAL_SLOTS}`, act: autoAssignMlp, tone: 'good' };
    if (tagCount === 0 && mlpFound > 0)
      return { msg: `Only ${mlpFound}/${TOTAL_SLOTS} MLP blocks found. Lower Min MB or widen the filter, then rescan.`, label: 'Rescan', act: scan, tone: 'warn' };
    if (tagCount > 0 && tagCount < TOTAL_SLOTS)
      return { msg: `${tagCount}/${TOTAL_SLOTS} slots tagged — auto-assign the ~324 MB blocks to finish.`, label: 'Auto-assign', act: autoAssignMlp, tone: 'info' };
    if (tagCount >= TOTAL_SLOTS && verifiedCount === 0)
      return { msg: `All ${TOTAL_SLOTS} slots tagged. Confirm they read plausible weights.`, label: 'Verify all', act: verifyTags, tone: 'good' };
    if (verifiedCount > 0 && verifiedPlausible < verifiedCount)
      return { msg: `${verifiedCount - verifiedPlausible} tagged slots read implausible values — recheck those addresses.`, label: 'Re-verify', act: verifyTags, tone: 'warn' };
    if (tagCount > 0 && verifiedCount > 0 && verifiedPlausible === verifiedCount)
      return { msg: 'Map complete and verified. Export it so the work survives a restart.', label: 'Export map', act: exportTags, tone: 'good' };
    return null;
  })();

  // Target integrity: a layer's gate/up/down leading weights should sit in the
  // same order of magnitude. A wild ratio means a slot is likely mis-mapped.
  $: layerFlags = (() => {
    const flags = [];
    for (let l = 1; l <= TOTAL_LAYERS; l++) {
      const mags = COMPONENTS
        .map((c) => readValues[slotKey(l, c)])
        .filter((v) => typeof v === 'number' && Number.isFinite(v) && v !== 0)
        .map(Math.abs);
      if (mags.length < 3) continue;
      const ratio = Math.max(...mags) / Math.min(...mags);
      if (ratio > 8) flags.push({ layer: l, ratio });
    }
    return flags;
  })();
  $: lowConfCount = Object.values(slotCost).filter((c) => c > 3).length;

  // Which slots Gemma Studio currently has armed (multiplier ≠ 1.0)
  $: armedSlots = (() => {
    const s = new Set();
    for (const [lk, comps] of Object.entries(multipliers || {})) {
      const p = /^layer_(\d+)$/.exec(lk);
      if (!p) continue;
      for (const c of COMPONENTS) {
        const v = comps?.[c];
        if (typeof v === 'number' && v !== 1.0) s.add(`${lk}.${c}`);
      }
    }
    return s;
  })();
  $: armedCount = armedSlots.size;
  $: armedLayers = new Set([...armedSlots].map((k) => k.split('.')[0])).size;
</script>

<div class="vm-container">
  <div class="vm-main">
    <!-- Header -->
    <header class="vm-header">
      <div class="vm-title">
        <span class="vm-icon">🧬</span>
        <div>
          <h2>Memory Scan</h2>
          <p class="vm-sub">Map live IOAccelerator regions → Gemma weight slots</p>
        </div>
      </div>
      <div class="vm-head-meta">
        {#if lastScanAt}<span class="vm-stamp">scanned {lastScanAt.toLocaleTimeString()}</span>{/if}
        {#if justTagged}<span class="vm-flash">✓ {justTagged}</span>{/if}
      </div>
    </header>

    <!-- Stat rollup -->
    <div class="vm-stats">
      <div class="stat-tile">
        <span class="stat-num">{regions.length}</span>
        <span class="stat-lbl">regions</span>
      </div>
      <div class="stat-tile">
        <span class="stat-num">{totalMb.toLocaleString()}</span>
        <span class="stat-lbl">MB total</span>
      </div>
      <div class="stat-tile">
        <span class="stat-num">{mlpSizedCount}</span>
        <span class="stat-lbl">≈324 MB blocks</span>
      </div>
      <div class="stat-tile stat-tile-progress">
        <span class="stat-num">{tagCount}<span class="stat-den">/{TOTAL_SLOTS}</span></span>
        <span class="stat-lbl">tagged</span>
        <div class="stat-bar"><div class="stat-bar-fill" style="width: {(tagCount / TOTAL_SLOTS) * 100}%"></div></div>
      </div>
      <div class="stat-tile stat-tile-cursor">
        <span class="stat-num">L{cursorLayer}<span class="stat-den">·{cursorComp}</span></span>
        <span class="stat-lbl">tag cursor {cursorTaggedAddr ? '· filled' : '· empty'}</span>
      </div>
    </div>

    <!-- Scan controls -->
    <div class="vm-controls">
      <div class="ctrl-group">
        <label class="ctrl">PID
          <input type="text" bind:value={pid} placeholder="pid" class="input-pid" />
        </label>
        <button on:click={findPid}>Find :8000</button>
        <button class="btn-primary" on:click={scan} disabled={scanning}>
          {scanning ? 'Scanning…' : 'Scan'}
        </button>
      </div>
      <div class="ctrl-group">
        <label class="ctrl">Label
          <input type="text" bind:value={filterLabel} placeholder="IOAccelerator" class="input-filter" />
        </label>
        <label class="ctrl">Min MB
          <input type="number" bind:value={minSizeMb} placeholder="0" class="input-min" />
        </label>
      </div>
    </div>

    <!-- Filters + sort -->
    <div class="vm-filters">
      <input type="text" bind:value={query} placeholder="Search label or address…" class="input-search" />
      <div class="seg">
        <button class:active={tagFilter==='all'} on:click={() => tagFilter='all'}>All</button>
        <button class:active={tagFilter==='untagged'} on:click={() => tagFilter='untagged'}>Untagged</button>
        <button class:active={tagFilter==='tagged'} on:click={() => tagFilter='tagged'}>Tagged</button>
      </div>
      <div class="seg">
        <button class:active={sizeFilter==='all'} on:click={() => sizeFilter='all'}>Any size</button>
        <button class:active={sizeFilter==='mlp'} on:click={() => sizeFilter='mlp'}>MLP ~324</button>
        <button class:active={sizeFilter==='attn'} on:click={() => sizeFilter='attn'}>Attn ~40</button>
      </div>
    </div>

    <!-- Batch / bulk-read toolbar -->
    <div class="vm-batch">
      <button class="btn-sm" on:click={peekVisible} disabled={batchBusy || regions.length === 0}>
        Peek visible ({Math.min(visibleRegions.length, PEEK_CAP)})
      </button>
      {#if selected.size}
        <span class="batch-count">{selected.size} selected</span>
        <button class="btn-sm btn-tag" on:click={tagSelected} disabled={batchBusy}>Tag {selected.size} → L{cursorLayer}·{cursorComp}</button>
        <button class="btn-sm" on:click={peekSelected} disabled={batchBusy}>Peek {selected.size}</button>
        <button class="btn-sm" on:click={clearSelection}>Clear</button>
      {/if}
      {#if batchBusy}<span class="batch-busy">working…</span>{/if}
    </div>

    {#if error}
      <div class="vm-error">{error}</div>
    {/if}

    <!-- Results table -->
    <div class="vm-table">
      <div class="vm-table-header">
        <span class="col-sel"><input type="checkbox" checked={allVisibleSelected} on:change={toggleSelectAll} title="Select all visible" /></span>
        <span class="col-idx">#</span>
        <span class="col-match">Match</span>
        <button class="col-addr th-sort" class:th-active={sortMode==='address'} on:click={() => setSort('address')}>Address range {sortArrow('address')}</button>
        <button class="col-size th-sort" class:th-active={sortMode==='size'} on:click={() => setSort('size')}>Size (MB) {sortArrow('size')}</button>
        <button class="col-action th-sort" class:th-active={sortMode==='slot'} on:click={() => setSort('slot')}>Slot / action {sortArrow('slot')}</button>
      </div>
      <div class="vm-table-body">
        {#if scanning}
          <div class="vm-empty">Scanning process memory…</div>
        {:else if regions.length === 0}
          <div class="vm-empty">No regions. Set a PID + label filter and press Scan.</div>
        {:else if visibleRegions.length === 0}
          <div class="vm-empty">No regions match the current filters.</div>
        {:else}
          {#each visibleRegions as region, idx (region.address)}
            {@const slot = addrToSlot[region.address]}
            {@const match = matchExpected(region.size_mb)}
            <div class="vm-row" class:vm-row-tagged={slot} class:vm-row-sel={selected.has(region.address)}>
              <span class="col-sel"><input type="checkbox" checked={selected.has(region.address)} on:change={() => toggleSelect(region.address)} /></span>
              <span class="col-idx">{idx + 1}</span>
              <span class="col-match">
                {#if match}<span class="badge badge-{match.key}" title="≈ expected {match.mb} MB ({match.label})">{match.label}</span>{:else}<span class="match-none">·</span>{/if}
              </span>
              <span class="col-addr">
                {#if region.label && region.label !== filterLabel}<span class="addr-lbl" title="Region label">{region.label}</span>{/if}
                <button class="addr-btn" title="Copy address" on:click={() => copyAddr(region.address)}>
                  0x{region.address}{#if region.end_address}–{region.end_address}{/if}
                  <span class="addr-copy">{copied === region.address ? '✓' : '⧉'}</span>
                </button>
              </span>
              <span class="col-size" class:size-large={region.size_mb >= 200} class:size-med={region.size_mb >= 100 && region.size_mb < 200}>
                {region.size_mb.toFixed(1)}
              </span>
              <span class="col-action">
                {#if slot}
                  {#if readValues[slot] !== undefined}
                    <span class="read-chip" class:bad={!plausibleFloat(readValues[slot])} title="float32 read at slot address">{fmtFloat(readValues[slot])}</span>
                  {/if}
                  <span class="slot-chip" title="Tagged as {slot}">{slot.replace('layer_', 'L').replace('.', '·')}</span>
                  <button class="btn-untag" on:click={() => untagRegion(region.address)}>Untag</button>
                {:else}
                  {#if peekValues[region.address] !== undefined}
                    <span class="read-chip" class:bad={!plausibleFloat(peekValues[region.address])} title="first float32 at this address">{fmtFloat(peekValues[region.address])}</span>
                  {:else}
                    <button class="btn-peek" title="Read first float32 at this address" on:click={() => peekRegion(region.address)}>peek</button>
                  {/if}
                  <button class="btn-tag" on:click={() => tagRegion(region.address, region.size_mb, region.label)}>
                    Tag → L{cursorLayer}·{cursorComp}
                  </button>
                {/if}
              </span>
            </div>
          {/each}
        {/if}
      </div>
    </div>
  </div>

  <!-- Sidebar -->
  <aside class="vm-sidebar">
    {#if suggestion}
      <div class="suggest suggest-{suggestion.tone}">
        <span class="suggest-dot"></span>
        <span class="suggest-msg">{suggestion.msg}</span>
        <button class="suggest-act" on:click={suggestion.act} disabled={batchBusy}>{suggestion.label}</button>
      </div>
    {/if}

    <!-- Cursor -->
    <section class="panel panel-cursor">
      <div class="panel-head">
        <h3>◆ Tag Cursor</h3>
        <label class="mini-toggle">
          <input type="checkbox" bind:checked={autoAdvance} /> auto-advance
        </label>
      </div>
      <div class="cursor-row">
        <label class="ctrl">Layer
          <input type="number" bind:value={cursorLayer} min="1" max="60" class="input-layer" />
        </label>
        <label class="ctrl">Comp
          <select bind:value={cursorComp}>
            {#each COMPONENTS as c}<option value={c}>{c}</option>{/each}
          </select>
        </label>
        <button class="btn-sm" on:click={jumpNextEmpty}>Next empty</button>
      </div>
      <div class="cursor-progress">
        {#each compProgress as p}
          <div class="cp-row">
            <span class="cp-lbl">{p.comp}</span>
            <div class="cp-bar"><div class="cp-fill cp-{p.comp}" style="width: {(p.done / TOTAL_LAYERS) * 100}%"></div></div>
            <span class="cp-num">{p.done}/{TOTAL_LAYERS}</span>
          </div>
        {/each}
      </div>
    </section>

    <!-- Scan analysis / aggregation -->
    <section class="panel">
      <div class="panel-head">
        <h3>∑ Scan Analysis</h3>
        <div class="panel-actions">
          <button class="btn-sm" title="Re-read the multiplier matrix from Gemma Studio" on:click={syncMultipliers}>Sync ✦</button>
          <button class="btn-sm" title="Stable-match the ~324 MB blocks to gate·up·down across all 60 layers (address order + size + read plausibility)" on:click={autoAssignMlp} disabled={batchBusy || mlpFound === 0}>⚭ Match</button>
        </div>
      </div>
      {#if armedCount}
        <div class="match-line armed-line" title="Slots Gemma Studio has a non-1.0 multiplier on">🎯 {armedCount} slots armed across {armedLayers} layer{armedLayers === 1 ? '' : 's'} · {[...armedSlots].filter((k) => tags[k]).length} tagged &amp; ready</div>
      {/if}
      <div class="census-note">
        Tag schema = <b>3 matrices/layer</b> (gate·up·down, all ≈324 MB) × 60 = <b>{TOTAL_SLOTS}</b>. Attention q/k/v/o (~40 MB) is context, not slotted.
      </div>
      <div class="recon">
        <div class="recon-tile" class:rc-good={mlpFound >= TOTAL_SLOTS} class:rc-warn={mlpFound > 0 && mlpFound < TOTAL_SLOTS}>
          <span class="rc-num">{mlpFound}<span class="rc-den">/{TOTAL_SLOTS}</span></span>
          <span class="rc-lbl">MLP gate·up·down</span>
        </div>
        <div class="recon-tile">
          <span class="rc-num">{attnFound}<span class="rc-den">/240</span></span>
          <span class="rc-lbl">attn q/k/v/o</span>
        </div>
        <div class="recon-tile">
          <span class="rc-num">{Math.round(taggedMb).toLocaleString()}</span>
          <span class="rc-lbl">MB tagged</span>
        </div>
        <div class="recon-tile">
          <span class="rc-num">{largestMb.toFixed(0)}</span>
          <span class="rc-lbl">largest MB</span>
        </div>
      </div>

      {#if matchInfo}
        <div class="match-line" class:match-warn={matchInfo.lowConf > 0}>
          ⚭ matched {matchInfo.matched}/{matchInfo.slots}
          · {(matchInfo.regular * 100).toFixed(0)}% regular stride
          {#if matchInfo.spare}· {matchInfo.spare} spare{/if}
          {#if matchInfo.lowConf}· {matchInfo.lowConf} low-confidence{/if}
        </div>
      {/if}
      {#if layerFlags.length}
        <div class="match-line match-warn" title="gate/up/down leading weights differ by >8× — likely mis-mapped">
          ⚠ {layerFlags.length} suspect layer{layerFlags.length === 1 ? '' : 's'}: {layerFlags.slice(0, 8).map((f) => `L${f.layer}`).join(', ')}{layerFlags.length > 8 ? '…' : ''}
        </div>
      {/if}

      <div class="histo">
        {#each histogram as b}
          <div class="histo-row" class:histo-band={b.band}>
            <span class="histo-lbl">{b.label}</span>
            <div class="histo-bar"><div class="histo-fill" class:histo-fill-band={b.band} style="width: {(b.count / histoMax) * 100}%"></div></div>
            <span class="histo-num">{b.count}</span>
          </div>
        {/each}
      </div>

      {#if readStats.n}
        <div class="vstats">
          <div class="vs-title">
            Read values <span class="ver-ok" class:ver-bad={readStats.ok < readStats.n}>{readStats.ok}/{readStats.n} plausible</span>
          </div>
          {#if readStats.mean !== null}
            <div class="vs-grid">
              <div class="vs-cell"><span class="vs-k">min</span><span class="vs-v">{fmtFloat(readStats.min)}</span></div>
              <div class="vs-cell"><span class="vs-k">mean</span><span class="vs-v">{fmtFloat(readStats.mean)}</span></div>
              <div class="vs-cell"><span class="vs-k">max</span><span class="vs-v">{fmtFloat(readStats.max)}</span></div>
            </div>
          {/if}
        </div>
      {/if}
    </section>

    <!-- Coverage map -->
    <section class="panel">
      <div class="panel-head">
        <h3>▦ Coverage — {tagCount}/{TOTAL_SLOTS}</h3>
        <span class="legend"><i class="lg lg-filled"></i>ok <i class="lg lg-low"></i>low-conf <i class="lg lg-armed"></i>armed</span>
      </div>
      <div class="cov-grid">
        {#each Array(TOTAL_LAYERS) as _, i}
          {@const layer = i + 1}
          <div class="cov-layer" class:cov-attn={FULL_ATTN_LAYERS.has(layer)}>
            <span class="cov-l">L{String(layer).padStart(2, '0')}</span>
            <span class="cov-cells">
              {#each COMPONENTS as c}
                {@const filled = !!tags[slotKey(layer, c)]}
                {@const isCursor = cursorLayer === layer && cursorComp === c}
                {@const lowConf = filled && slotCost[slotKey(layer, c)] > 3}
                {@const armed = armedSlots.has(slotKey(layer, c))}
                <button
                  class="cov-dot"
                  class:filled
                  class:lowconf={lowConf}
                  class:armed
                  class:cursor={isCursor}
                  title="L{layer} {c}{filled ? ' · tagged' : ''}{lowConf ? ' · low confidence' : ''}{armed ? ' · armed' : ''}"
                  on:click={() => setCursor(layer, c)}
                >{c[0]}</button>
              {/each}
            </span>
          </div>
        {/each}
      </div>
    </section>

    <!-- Size groups -->
    {#if groups.length > 0}
      <section class="panel">
        <div class="panel-head"><h3>⊞ Size Groups</h3></div>
        <div class="group-list">
          {#each groups as group}
            <div class="group-row">
              <div class="group-info">
                <span class="group-count">{group.count}×</span>
                <span class="group-size">{group.size_mb} MB</span>
                {#if matchExpected(group.size_mb)}<span class="badge badge-{matchExpected(group.size_mb).key}">{matchExpected(group.size_mb).label}</span>{/if}
                {#if group.hint}<span class="group-hint">{group.hint}</span>{/if}
              </div>
              <button class="btn-batch" title="Tag all {group.count} into {cursorComp} from L{cursorLayer}" on:click={() => batchTag(group.addresses)}>
                Batch → {cursorComp} L{cursorLayer}+
              </button>
            </div>
          {/each}
        </div>
      </section>
    {/if}

    <!-- Tagged list -->
    <section class="panel">
      <div class="panel-head">
        <h3>◉ Tagged ({tagCount}){#if verifiedCount} · <span class="ver-ok" class:ver-bad={verifiedPlausible < verifiedCount}>{verifiedPlausible}/{verifiedCount} ok</span>{/if}</h3>
        <div class="panel-actions">
          <button class="btn-sm" title="Read the float32 at every tagged address to confirm the mapping" on:click={verifyTags} disabled={tagCount === 0 || verifying}>{verifying ? '…' : 'Verify'}</button>
          <button class="btn-sm" on:click={exportTags} disabled={tagCount === 0}>Export</button>
          <button class="btn-sm" on:click={() => importInput.click()}>Import</button>
          <button class="btn-sm btn-clear" on:click={clearTags} disabled={tagCount === 0}>Clear</button>
          <input type="file" accept="application/json" bind:this={importInput} on:change={importTags} hidden />
        </div>
      </div>
      <div class="tag-list">
        {#if tagCount === 0}
          <div class="tag-empty">Nothing tagged yet. Tag regions from the table, or set the cursor and batch-tag a size group.</div>
        {:else}
          {#each tagEntries as t}
            <div class="tag-entry" class:tag-entry-cursor={t.layer === cursorLayer && t.comp === cursorComp}>
              <button class="tag-slot" title="Move cursor here" on:click={() => setCursor(t.layer, t.comp)}>L{t.layer}·{t.comp}</button>
              <span class="tag-addr">0x{t.info.address.slice(0, 12)}…</span>
              {#if readValues[t.slot] !== undefined}
                <span class="tag-read" class:bad={!plausibleFloat(readValues[t.slot])} title="float32 read at slot address">{fmtFloat(readValues[t.slot])}</span>
              {:else}
                <span class="tag-mb">{t.info.size_mb ? `${t.info.size_mb.toFixed?.(0) ?? t.info.size_mb}` : ''}</span>
              {/if}
              <button class="tag-x" title="Untag" on:click={() => untagSlot(t.layer, t.comp)}>×</button>
            </div>
          {/each}
        {/if}
      </div>
    </section>

    <!-- Surgery plan: multiplier injection -->
    <section class="panel panel-surgery">
      <div class="panel-head">
        <h3>⚕ Surgery Plan</h3>
        <button class="btn-sm" on:click={buildPlan} disabled={tagCount === 0}>Build plan</button>
      </div>
      {#if !plan}
        <div class="tag-empty">Pairs the tagged map with the Gemma Studio multiplier matrix. Build a plan to preview the live edits before committing.</div>
      {:else if plan.count === 0}
        <div class="tag-empty">No non-1.0 multipliers set on tagged slots. Set multipliers in Gemma Studio, then rebuild.</div>
      {:else}
        <div class="plan-summary">{plan.count} edits across {plan.layers} layer{plan.layers === 1 ? '' : 's'}</div>
        <div class="plan-list">
          {#each plan.edits.slice(0, 40) as e}
            <div class="plan-row">
              <span class="plan-slot">L{e.layer}·{e.comp}</span>
              <span class="plan-mult" class:mult-up={e.mult > 1} class:mult-down={e.mult < 1}>×{e.mult}</span>
              <span class="plan-vals">
                {#if e.cur !== null}{fmtFloat(e.cur)} → {fmtFloat(e.next)}{:else}<span class="plan-unk" title="peek or verify to preview values">? → ?</span>{/if}
              </span>
            </div>
          {/each}
          {#if plan.edits.length > 40}<div class="plan-more">+{plan.edits.length - 40} more…</div>{/if}
        </div>
        {#if injectResult}
          <div class="inject-result" class:bad={injectResult.failed || (landed && landed.ok < landed.checked)}>
            injected {injectResult.success}/{injectResult.total}{#if injectResult.failed} · {injectResult.failed} failed{/if}
            {#if landed}· landed {landed.ok}/{landed.checked} confirmed{/if}
          </div>
        {/if}
        {#if preInject}
          <button class="btn-revert" on:click={revertInjection} disabled={injecting} title="Write the captured pre-injection values back verbatim">
            {injecting ? 'Reverting…' : '↩ Revert (verbatim)'}
          </button>
        {:else if !confirmInject}
          <button class="btn-inject" on:click={() => confirmInject = true} disabled={injecting || !pid}>Inject {plan.count} live edits →</button>
        {:else}
          <div class="inject-confirm">
            <span class="inject-warn">Write to live process {pid}? This mutates running model weights in place.</span>
            <div class="inject-confirm-btns">
              <button class="btn-inject btn-danger" on:click={injectPlan} disabled={injecting}>{injecting ? 'Injecting…' : 'Confirm — cut'}</button>
              <button class="btn-sm" on:click={() => confirmInject = false}>Cancel</button>
            </div>
          </div>
        {/if}
      {/if}
    </section>

    <!-- Captures: pristine baselines you can always fall back to -->
    <section class="panel panel-capture">
      <div class="panel-head">
        <h3>⛨ Captures ({captures.length})</h3>
        <div class="panel-actions">
          <button class="btn-sm" title="Snapshot the current tagged weights so you can always restore them" on:click={captureNow} disabled={tagCount === 0 || injecting}>Capture now</button>
          <button class="btn-sm" on:click={() => captureImportInput.click()}>Import</button>
          <input type="file" accept="application/json" bind:this={captureImportInput} on:change={importCapture} hidden />
        </div>
      </div>
      {#if captures.length === 0}
        <div class="tag-empty">Capture a pristine baseline before any injection — then any cut is one click from being undone, even after a restart.</div>
      {:else}
        <div class="cap-list">
          {#each captures as cap (cap.id)}
            <div class="cap-row">
              <div class="cap-meta">
                <span class="cap-name">{cap.name}</span>
                <span class="cap-sub">{cap.count} values · {new Date(cap.at).toLocaleTimeString()}</span>
              </div>
              <div class="cap-actions">
                <button class="btn-sm btn-restore" on:click={() => restoreCapture(cap)} disabled={injecting || !pid} title="Write these values back verbatim">Restore</button>
                <button class="btn-sm" on:click={() => exportCapture(cap)} title="Save to disk">↧</button>
                <button class="tag-x" on:click={() => deleteCapture(cap.id)} title="Delete">×</button>
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </section>

    <!-- Architecture reference (collapsible) -->
    <section class="panel">
      <button class="panel-head panel-head-btn" on:click={() => refOpen = !refOpen}>
        <h3>{refOpen ? '▾' : '▸'} Architecture reference</h3>
      </button>
      {#if refOpen}
        <pre class="vm-ref">{GEMMA_REF}</pre>
      {/if}
    </section>

    <!-- Activity log (session provenance) -->
    <section class="panel">
      <button class="panel-head panel-head-btn" on:click={() => logOpen = !logOpen}>
        <h3>{logOpen ? '▾' : '▸'} Activity ({activity.length})</h3>
      </button>
      {#if logOpen}
        <div class="log-list">
          {#if activity.length === 0}
            <div class="tag-empty">No actions yet this session.</div>
          {:else}
            {#each activity as e}
              <div class="log-row log-{e.kind}">
                <span class="log-t">{e.t.toLocaleTimeString()}</span>
                <span class="log-msg">{e.msg}</span>
              </div>
            {/each}
          {/if}
        </div>
      {/if}
    </section>
  </aside>
</div>

<style>
  .vm-container {
    height: 100%;
    display: flex;
    background: var(--bg-primary, #08080c);
    color: var(--text-secondary, #ccc);
    font-family: 'JetBrains Mono', 'Fira Code', monospace;
    font-size: 12px;
  }

  .vm-main { flex: 1; min-width: 0; display: flex; flex-direction: column; overflow: hidden; }

  /* Header */
  .vm-header {
    display: flex; justify-content: space-between; align-items: center;
    padding: 12px 16px; background: var(--bg-secondary, #0d0d12);
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }
  .vm-title { display: flex; align-items: center; gap: 12px; }
  .vm-icon { font-size: 20px; }
  .vm-header h2 { margin: 0; font-size: 15px; color: var(--accent-primary, #4a9); }
  .vm-sub { margin: 2px 0 0; font-size: 10.5px; color: var(--text-disabled, #666); }
  .vm-head-meta { display: flex; align-items: center; gap: 10px; }
  .vm-stamp { font-size: 10px; color: var(--text-disabled, #666); }
  .vm-flash {
    font-size: 10px; color: var(--accent-success, #4CAF50);
    background: rgba(76, 175, 80, 0.12); padding: 2px 8px; border-radius: 10px;
  }

  /* Stat rollup */
  .vm-stats {
    display: grid; grid-template-columns: repeat(5, 1fr); gap: 8px;
    padding: 10px 16px; background: var(--bg-secondary, #0d0d12);
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }
  .stat-tile {
    background: var(--bg-tertiary, #1a1a24); border: 1px solid var(--border-secondary, #333);
    border-radius: 8px; padding: 8px 10px; display: flex; flex-direction: column; gap: 2px;
  }
  .stat-num { font-size: 18px; font-weight: 600; color: var(--text-primary, #fff); line-height: 1.1; }
  .stat-den { font-size: 12px; color: var(--text-disabled, #666); font-weight: 400; }
  .stat-lbl { font-size: 9.5px; text-transform: uppercase; letter-spacing: 0.4px; color: var(--text-muted, #888); }
  .stat-tile-cursor .stat-num { color: var(--accent-warning, #fa0); }
  .stat-bar { height: 3px; border-radius: 2px; background: var(--bg-primary, #08080c); overflow: hidden; margin-top: 4px; }
  .stat-bar-fill { height: 100%; background: var(--accent-primary, #4a9); transition: width 0.3s; }

  /* Controls */
  .vm-controls, .vm-filters {
    display: flex; align-items: flex-end; gap: 10px; flex-wrap: wrap;
    padding: 8px 16px; background: var(--bg-secondary, #0d0d12);
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }
  .vm-filters { align-items: center; background: var(--bg-tertiary, #1a1a24); }
  .ctrl-group { display: flex; align-items: flex-end; gap: 6px; }
  .ctrl { display: flex; flex-direction: column; gap: 3px; font-size: 9px; text-transform: uppercase; letter-spacing: 0.4px; color: var(--text-disabled, #666); }

  input, select {
    background: var(--bg-primary, #08080c); border: 1px solid var(--border-secondary, #333);
    border-radius: 4px; padding: 5px 8px; color: var(--text-primary, #fff);
    font-size: 11px; font-family: inherit;
  }
  input:focus, select:focus { outline: none; border-color: var(--accent-primary, #4a9); }
  .input-pid { width: 72px; }
  .input-filter { width: 128px; }
  .input-min { width: 64px; }
  .input-layer { width: 54px; }
  .input-search { flex: 1; min-width: 160px; }

  button {
    padding: 5px 10px; border-radius: 4px; cursor: pointer;
    font-size: 10px; font-weight: 600; border: 1px solid var(--border-secondary, #333);
    background: var(--bg-tertiary, #1a1a24); color: var(--text-muted, #888); transition: all 0.1s;
  }
  button:hover:not(:disabled) { background: var(--bg-hover, rgba(255,255,255,0.08)); color: var(--text-secondary, #ccc); }
  button.active { background: var(--accent-primary, #4a9); color: var(--bg-primary, #08080c); border-color: var(--accent-primary, #4a9); }
  button:disabled { opacity: 0.4; cursor: default; }
  .btn-primary { background: rgba(68, 170, 153, 0.15); color: var(--accent-primary, #4a9); border-color: var(--accent-primary, #4a9); }
  .btn-primary:hover:not(:disabled) { background: rgba(68, 170, 153, 0.28); }

  /* Segmented control */
  .seg { display: inline-flex; border: 1px solid var(--border-secondary, #333); border-radius: 5px; overflow: hidden; }
  .seg button { border: none; border-radius: 0; border-right: 1px solid var(--border-secondary, #333); }
  .seg button:last-child { border-right: none; }

  .vm-error { padding: 6px 16px; background: rgba(244, 68, 68, 0.08); color: var(--accent-error, #f44); font-size: 11px; }

  /* Table */
  .vm-table { flex: 1; display: flex; flex-direction: column; overflow: hidden; }
  .vm-table-header {
    display: flex; padding: 7px 16px; background: var(--bg-tertiary, #1a1a24);
    border-bottom: 1px solid var(--border-secondary, #333);
    font-size: 9.5px; color: var(--accent-primary, #4a9); font-weight: 700;
    text-transform: uppercase; letter-spacing: 0.5px;
  }
  .vm-table-body { overflow-y: auto; flex: 1; }
  .vm-empty { padding: 24px 16px; text-align: center; color: var(--text-disabled, #666); font-size: 11px; }
  .vm-row {
    display: flex; align-items: center; padding: 5px 16px;
    border-bottom: 1px solid var(--bg-secondary, #0d0d12);
    border-left: 2px solid transparent; transition: background 0.1s;
  }
  .vm-row:hover { background: var(--bg-tertiary, #1a1a24); }
  .vm-row-tagged { border-left-color: var(--accent-primary, #4a9); background: rgba(68, 170, 153, 0.04); }

  .col-idx { width: 30px; color: var(--text-disabled, #666); flex: none; }
  .col-match { width: 90px; flex: none; display: flex; align-items: center; }
  .match-none { color: var(--text-disabled, #555); }
  .col-addr { flex: 1; min-width: 0; display: flex; align-items: center; gap: 6px; }
  .addr-lbl { font-size: 8.5px; color: var(--text-disabled, #666); background: var(--bg-primary, #08080c); padding: 1px 4px; border-radius: 3px; white-space: nowrap; flex: none; }
  .col-size { width: 84px; flex: none; text-align: right; }
  .col-action { width: 244px; flex: none; display: flex; align-items: center; justify-content: flex-end; gap: 6px; }
  .size-large { color: var(--accent-success, #4CAF50); font-weight: 600; }
  .size-med { color: var(--accent-warning, #fa0); }

  .badge {
    font-size: 8.5px; padding: 1px 5px; border-radius: 8px; white-space: nowrap;
    border: 1px solid transparent; font-weight: 600;
  }
  .badge-mlp { color: var(--accent-success, #4CAF50); background: rgba(76,175,80,0.12); border-color: rgba(76,175,80,0.3); }
  .badge-attn { color: var(--accent-warning, #fa0); background: rgba(255,170,0,0.1); border-color: rgba(255,170,0,0.3); }

  .addr-btn {
    display: inline-flex; align-items: center; gap: 6px; padding: 2px 6px;
    background: transparent; border: 1px solid transparent; color: var(--text-disabled, #666);
    font-family: inherit; font-size: 10.5px; font-weight: 400; max-width: 100%;
  }
  .addr-btn:hover { border-color: var(--border-secondary, #333); color: var(--text-secondary, #ccc); background: var(--bg-primary, #08080c); }
  .addr-copy { color: var(--accent-primary, #4a9); font-size: 10px; }

  .slot-chip { font-size: 9.5px; color: var(--accent-primary, #4a9); background: rgba(68,170,153,0.12); padding: 2px 6px; border-radius: 4px; }
  .btn-tag { padding: 3px 8px; font-size: 9.5px; background: rgba(68,170,153,0.12); color: var(--accent-primary, #4a9); border-color: rgba(68,170,153,0.3); }
  .btn-untag { padding: 3px 8px; font-size: 9.5px; }
  .btn-untag:hover { color: var(--accent-error, #f44); border-color: var(--accent-error, #f44); }
  .btn-peek { padding: 3px 8px; font-size: 9.5px; }
  .read-chip {
    font-size: 9.5px; font-weight: 600; padding: 2px 6px; border-radius: 4px; white-space: nowrap;
    color: var(--accent-success, #4CAF50); background: rgba(76,175,80,0.12); border: 1px solid rgba(76,175,80,0.3);
  }
  .read-chip.bad { color: var(--accent-error, #f44); background: rgba(244,68,68,0.1); border-color: rgba(244,68,68,0.35); }

  /* Sidebar */
  .vm-sidebar {
    width: 340px; flex: none; background: var(--bg-secondary, #0d0d12);
    border-left: 1px solid var(--border-primary, #1a1a24);
    overflow-y: auto; padding: 12px; display: flex; flex-direction: column; gap: 10px;
  }
  .panel {
    background: var(--bg-tertiary, #1a1a24); border: 1px solid var(--border-secondary, #333);
    border-radius: 8px; padding: 10px;
  }
  .panel-cursor { border-color: var(--accent-warning, #fa0); }
  .panel-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-bottom: 8px; }
  .panel-head h3 { margin: 0; font-size: 11px; color: var(--text-muted, #888); font-weight: 600; }
  .ver-ok { color: var(--accent-success, #4CAF50); }
  .ver-bad { color: var(--accent-error, #f44); }
  .panel-head-btn { width: 100%; background: transparent; border: none; padding: 0; margin: 0; cursor: pointer; text-align: left; }
  .panel-head-btn:hover h3 { color: var(--text-secondary, #ccc); }
  .panel-actions { display: flex; gap: 4px; }

  .mini-toggle { display: flex; align-items: center; gap: 4px; font-size: 9.5px; color: var(--text-disabled, #666); cursor: pointer; }
  .mini-toggle input { width: auto; }

  .cursor-row { display: flex; align-items: flex-end; gap: 8px; margin-bottom: 10px; }
  .btn-sm { padding: 4px 8px; font-size: 9.5px; }
  .cursor-progress { display: flex; flex-direction: column; gap: 5px; }
  .cp-row { display: flex; align-items: center; gap: 8px; }
  .cp-lbl { width: 34px; font-size: 10px; color: var(--text-disabled, #666); }
  .cp-bar { flex: 1; height: 5px; border-radius: 3px; background: var(--bg-primary, #08080c); overflow: hidden; }
  .cp-fill { height: 100%; transition: width 0.3s; }
  .cp-gate { background: #4CAF50; }
  .cp-up { background: #4a9; }
  .cp-down { background: #60a5fa; }
  .cp-num { width: 42px; text-align: right; font-size: 9.5px; color: var(--text-muted, #888); }

  /* Coverage map */
  .legend { display: flex; align-items: center; gap: 6px; font-size: 8.5px; color: var(--text-disabled, #666); }
  .lg { display: inline-block; width: 8px; height: 8px; border-radius: 2px; margin-right: 2px; vertical-align: middle; }
  .lg-filled { background: var(--accent-primary, #4a9); }
  .lg-low { background: var(--accent-warning, #fa0); }
  .lg-armed { background: transparent; border-bottom: 2px solid #d08bff; }
  .lg-cursor { background: transparent; border: 1px solid var(--accent-warning, #fa0); box-shadow: 0 0 0 1px var(--accent-warning, #fa0); }
  .cov-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 3px; }
  .cov-layer {
    display: flex; align-items: center; gap: 4px; padding: 2px 3px; border-radius: 3px;
    border: 1px solid transparent;
  }
  .cov-attn { border-color: rgba(96, 165, 250, 0.4); }
  .cov-l { font-size: 8.5px; color: var(--text-disabled, #666); width: 22px; flex: none; }
  .cov-cells { display: flex; gap: 2px; }
  .cov-dot {
    width: 15px; height: 15px; padding: 0; border-radius: 3px; font-size: 8px; line-height: 1;
    display: flex; align-items: center; justify-content: center;
    background: var(--bg-primary, #08080c); border: 1px solid var(--border-secondary, #333); color: var(--text-disabled, #555);
  }
  .cov-dot.filled { background: var(--accent-primary, #4a9); color: var(--bg-primary, #08080c); border-color: var(--accent-primary, #4a9); }
  .cov-dot.filled.lowconf { background: var(--accent-warning, #fa0); border-color: var(--accent-warning, #fa0); }
  .cov-dot.armed { border-bottom: 2px solid #d08bff; }
  .cov-dot.cursor { border-color: var(--accent-warning, #fa0); box-shadow: 0 0 0 1px var(--accent-warning, #fa0); color: var(--accent-warning, #fa0); }
  .cov-dot.filled.cursor { color: var(--bg-primary, #08080c); }

  /* Groups */
  .group-list { display: flex; flex-direction: column; gap: 6px; }
  .group-row { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .group-info { display: flex; align-items: center; gap: 6px; min-width: 0; flex-wrap: wrap; }
  .group-count { color: var(--accent-warning, #fa0); font-weight: 600; font-size: 11px; }
  .group-size { color: var(--text-secondary, #ccc); font-size: 11px; }
  .group-hint { color: var(--text-disabled, #666); font-style: italic; font-size: 9.5px; }
  .btn-batch { padding: 3px 7px; font-size: 9px; background: rgba(76, 175, 80, 0.12); color: var(--accent-success, #4CAF50); border-color: rgba(76,175,80,0.3); white-space: nowrap; flex: none; }

  /* Tag list */
  .tag-list { max-height: 220px; overflow-y: auto; display: flex; flex-direction: column; gap: 1px; }
  .tag-empty { font-size: 10px; color: var(--text-disabled, #666); line-height: 1.5; padding: 4px 0; }
  .tag-entry { display: flex; align-items: center; gap: 8px; padding: 3px 4px; border-radius: 3px; font-size: 10px; }
  .tag-entry:hover { background: var(--bg-primary, #08080c); }
  .tag-entry-cursor { background: rgba(255, 170, 0, 0.08); }
  .tag-slot { padding: 1px 5px; font-size: 9.5px; background: rgba(68,170,153,0.12); color: var(--accent-primary, #4a9); border-color: transparent; }
  .tag-addr { flex: 1; color: var(--text-disabled, #666); }
  .tag-mb { color: var(--text-muted, #888); font-size: 9px; }
  .tag-read { font-size: 9px; font-weight: 600; color: var(--accent-success, #4CAF50); }
  .tag-read.bad { color: var(--accent-error, #f44); }
  .tag-x { padding: 0 6px; font-size: 12px; line-height: 1; color: var(--text-disabled, #666); border-color: transparent; background: transparent; }
  .tag-x:hover { color: var(--accent-error, #f44); background: transparent; }
  .btn-clear { border-color: rgba(244, 68, 68, 0.4); color: var(--accent-error, #f44); }
  .btn-clear:hover:not(:disabled) { background: rgba(244, 68, 68, 0.12); }

  .vm-ref { margin: 0; font-size: 9.5px; color: var(--text-disabled, #666); line-height: 1.4; white-space: pre-wrap; }

  /* Selection + sortable headers */
  .col-sel { width: 26px; flex: none; display: flex; align-items: center; }
  .col-sel input { width: auto; margin: 0; cursor: pointer; }
  .th-sort {
    background: transparent; border: none; border-radius: 0; padding: 0; margin: 0;
    font: inherit; font-size: 9.5px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.5px;
    color: var(--accent-primary, #4a9); text-align: left; cursor: pointer; opacity: 0.75;
  }
  .th-sort:hover { opacity: 1; background: transparent; color: var(--accent-primary, #4a9); }
  .th-active { opacity: 1; }
  .col-size.th-sort { text-align: right; }
  .col-action.th-sort { text-align: right; display: block; }
  .vm-row-sel { background: rgba(68, 170, 153, 0.09) !important; }

  /* Batch toolbar */
  .vm-batch {
    display: flex; align-items: center; gap: 8px; flex-wrap: wrap;
    padding: 6px 16px; background: var(--bg-tertiary, #1a1a24);
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }
  .batch-count { font-size: 10px; color: var(--accent-primary, #4a9); font-weight: 600; }
  .batch-busy { font-size: 10px; color: var(--accent-warning, #fa0); }

  /* Scan analysis */
  .suggest {
    display: flex; align-items: center; gap: 8px; padding: 8px 10px; border-radius: 8px;
    border: 1px solid var(--border-secondary, #333); background: var(--bg-tertiary, #1a1a24);
  }
  .suggest-good { border-color: rgba(76, 175, 80, 0.45); background: rgba(76, 175, 80, 0.08); }
  .suggest-warn { border-color: rgba(255, 170, 0, 0.45); background: rgba(255, 170, 0, 0.07); }
  .suggest-info { border-color: rgba(68, 170, 153, 0.45); background: rgba(68, 170, 153, 0.07); }
  .suggest-dot { width: 8px; height: 8px; border-radius: 50%; flex: none; background: currentColor; }
  .suggest-good .suggest-dot { color: var(--accent-success, #4CAF50); }
  .suggest-warn .suggest-dot { color: var(--accent-warning, #fa0); }
  .suggest-info .suggest-dot { color: var(--accent-primary, #4a9); }
  .suggest-msg { flex: 1; min-width: 0; font-size: 10.5px; line-height: 1.4; color: var(--text-secondary, #ccc); }
  .suggest-act { flex: none; padding: 5px 10px; font-size: 10px; background: var(--accent-primary, #4a9); color: var(--bg-primary, #08080c); border-color: var(--accent-primary, #4a9); }
  .suggest-act:hover:not(:disabled) { filter: brightness(1.1); background: var(--accent-primary, #4a9); color: var(--bg-primary, #08080c); }

  .census-note {
    font-size: 9.5px; line-height: 1.5; color: var(--text-disabled, #666);
    background: var(--bg-primary, #08080c); border-radius: 5px; padding: 6px 8px; margin-bottom: 8px;
  }
  .census-note b { color: var(--text-secondary, #ccc); font-weight: 600; }
  .recon { display: grid; grid-template-columns: repeat(2, 1fr); gap: 6px; margin-bottom: 10px; }
  .recon-tile {
    background: var(--bg-primary, #08080c); border: 1px solid var(--border-secondary, #333);
    border-radius: 6px; padding: 6px 8px; display: flex; flex-direction: column; gap: 1px;
  }
  .recon-tile.rc-good { border-color: rgba(76, 175, 80, 0.4); }
  .recon-tile.rc-warn { border-color: rgba(255, 170, 0, 0.4); }
  .rc-num { font-size: 15px; font-weight: 600; color: var(--text-primary, #fff); line-height: 1.1; }
  .rc-den { font-size: 10px; color: var(--text-disabled, #666); font-weight: 400; }
  .rc-lbl { font-size: 8.5px; text-transform: uppercase; letter-spacing: 0.3px; color: var(--text-muted, #888); }

  .histo { display: flex; flex-direction: column; gap: 3px; }
  .histo-row { display: flex; align-items: center; gap: 6px; }
  .histo-lbl { width: 52px; flex: none; font-size: 9px; color: var(--text-disabled, #666); text-align: right; }
  .histo-bar { flex: 1; height: 9px; background: var(--bg-primary, #08080c); border-radius: 3px; overflow: hidden; }
  .histo-fill { height: 100%; background: var(--text-muted, #666); transition: width 0.3s; }
  .histo-fill-band { background: var(--accent-success, #4CAF50); }
  .histo-num { width: 24px; flex: none; text-align: right; font-size: 9.5px; color: var(--text-secondary, #ccc); }
  .histo-band .histo-lbl { color: var(--accent-success, #4CAF50); }

  .vstats { margin-top: 10px; border-top: 1px solid var(--border-secondary, #333); padding-top: 8px; }
  .vs-title { font-size: 9.5px; color: var(--text-muted, #888); }

  .match-line { font-size: 9.5px; color: var(--accent-primary, #4a9); margin-top: 8px; line-height: 1.4; }
  .match-line.match-warn { color: var(--accent-warning, #fa0); }
  .armed-line { color: #d08bff; }

  /* Surgery plan */
  .panel-surgery { border-color: rgba(244, 68, 68, 0.35); }
  .plan-summary { font-size: 10px; color: var(--text-secondary, #ccc); margin-bottom: 6px; }
  .plan-list { max-height: 200px; overflow-y: auto; display: flex; flex-direction: column; gap: 1px; margin-bottom: 8px; }
  .plan-row { display: flex; align-items: center; gap: 8px; font-size: 10px; padding: 2px 3px; }
  .plan-slot { width: 58px; flex: none; color: var(--accent-primary, #4a9); }
  .plan-mult { width: 48px; flex: none; font-weight: 600; color: var(--text-muted, #888); }
  .plan-mult.mult-up { color: var(--accent-success, #4CAF50); }
  .plan-mult.mult-down { color: var(--accent-error, #f44); }
  .plan-vals { flex: 1; min-width: 0; color: var(--text-disabled, #666); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .plan-unk { color: var(--text-disabled, #555); }
  .plan-more { font-size: 9px; color: var(--text-disabled, #666); padding: 2px 3px; }
  .inject-result { font-size: 10px; color: var(--accent-success, #4CAF50); margin-bottom: 6px; }
  .inject-result.bad { color: var(--accent-warning, #fa0); }
  .btn-inject {
    width: 100%; padding: 7px; font-size: 11px; font-weight: 700;
    background: rgba(244, 68, 68, 0.14); color: var(--accent-error, #f44); border-color: rgba(244, 68, 68, 0.4);
  }
  .btn-inject:hover:not(:disabled) { background: rgba(244, 68, 68, 0.24); }
  .inject-confirm { display: flex; flex-direction: column; gap: 6px; }
  .inject-warn { font-size: 10px; color: var(--accent-warning, #fa0); line-height: 1.4; }
  .inject-confirm-btns { display: flex; gap: 6px; }
  .btn-danger { flex: 1; background: var(--accent-error, #f44); color: #fff; border-color: var(--accent-error, #f44); }
  .btn-danger:hover:not(:disabled) { filter: brightness(1.1); background: var(--accent-error, #f44); color: #fff; }
  .btn-revert {
    width: 100%; padding: 7px; font-size: 11px; font-weight: 600;
    background: rgba(68, 170, 153, 0.12); color: var(--accent-primary, #4a9); border-color: rgba(68, 170, 153, 0.4);
  }
  .btn-revert:hover:not(:disabled) { background: rgba(68, 170, 153, 0.22); }

  /* Captures */
  .panel-capture { border-color: rgba(96, 165, 250, 0.35); }
  .cap-list { display: flex; flex-direction: column; gap: 4px; max-height: 220px; overflow-y: auto; }
  .cap-row {
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    padding: 5px 6px; border-radius: 5px; background: var(--bg-primary, #08080c); border: 1px solid var(--border-secondary, #333);
  }
  .cap-meta { min-width: 0; display: flex; flex-direction: column; gap: 1px; }
  .cap-name { font-size: 10.5px; color: var(--text-secondary, #ccc); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .cap-sub { font-size: 8.5px; color: var(--text-disabled, #666); }
  .cap-actions { display: flex; align-items: center; gap: 4px; flex: none; }
  .btn-restore { background: rgba(96, 165, 250, 0.12); color: #60a5fa; border-color: rgba(96, 165, 250, 0.4); }
  .btn-restore:hover:not(:disabled) { background: rgba(96, 165, 250, 0.22); }
  .vs-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; margin-top: 6px; }
  .vs-cell {
    background: var(--bg-primary, #08080c); border: 1px solid var(--border-secondary, #333);
    border-radius: 5px; padding: 4px 6px; display: flex; flex-direction: column; gap: 1px;
  }
  .vs-k { font-size: 8px; text-transform: uppercase; color: var(--text-disabled, #666); }
  .vs-v { font-size: 11px; font-weight: 600; color: var(--accent-primary, #4a9); }

  /* Activity log */
  .log-list { display: flex; flex-direction: column; gap: 1px; max-height: 200px; overflow-y: auto; }
  .log-row { display: flex; gap: 8px; padding: 2px 3px; font-size: 10px; border-radius: 3px; }
  .log-t { color: var(--text-disabled, #555); flex: none; }
  .log-msg { color: var(--text-secondary, #ccc); min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .log-tag .log-msg { color: var(--accent-primary, #4a9); }
  .log-untag .log-msg { color: var(--accent-error, #f44); }
  .log-peek .log-msg { color: var(--text-muted, #888); }
  .log-ok .log-msg { color: var(--accent-success, #4CAF50); }
  .log-warn .log-msg { color: var(--accent-warning, #fa0); }
  .log-scan .log-msg { color: var(--text-secondary, #ccc); }
</style>
