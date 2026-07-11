<script>
  /**
   * LayerGroups.svelte — progressive-disclosure per-layer editor.
   *
   * Early / Middle / Late collapsible groups (Nielsen: common first, detail on
   * demand), each layer a precise MultiplierSlider with semantic function label
   * + attention icon. Host-owned matrix: emits `set(layer, comp, value)` rather
   * than binding, so the parent Plan stays authoritative and injection is a
   * separate explicit act. Lifted from GemmaSurgery onto the shared model.
   */
  import { LAYER_GROUPS, getLayerInfo } from '../../lib/surgery/layerSemantics.js';
  import MultiplierSlider from './MultiplierSlider.svelte';

  export let values = [];           // per-layer multiplier for the active component (index = layer-1)
  export let comp = 'gate';         // active component being edited
  export let onSet = () => {};      // (layer, comp, value)
  export let search = '';

  let expanded = { early: false, middle: true, late: false };
  function toggle(name) { expanded = { ...expanded, [name]: !expanded[name] }; }

  function layersOf(group) {
    const all = [];
    for (let l = group.from; l <= group.to; l++) all.push(l);
    if (!search) return all;
    const q = search.toLowerCase();
    return all.filter((l) =>
      String(l).includes(q) || getLayerInfo(l).functionDesc.toLowerCase().includes(q)
    );
  }
</script>

<div class="lg">
  {#each LAYER_GROUPS as group}
    {@const layers = layersOf(group)}
    {#if layers.length}
      <div class="lg-group">
        <button class="lg-head" style="border-left-color: {group.color}" on:click={() => toggle(group.name)}>
          <span class="lg-toggle">{expanded[group.name] ? '▼' : '▶'}</span>
          <span class="lg-label">{group.label}</span>
          <span class="lg-count">{layers.length}</span>
        </button>
        {#if expanded[group.name]}
          <div class="lg-desc">{group.desc}</div>
          <div class="lg-rows">
            {#each layers as layer}
              {@const info = getLayerInfo(layer)}
              {@const val = values[layer - 1] ?? 1}
              <div class="lg-row" class:modified={val !== 1}>
                <span
                  class="lg-num"
                  class:local={info.attentionType === 'local'}
                  class:global-att={info.attentionType === 'global'}
                  title={`${info.functionDesc}\nAttention: ${info.attentionType} (${info.windowSize})`}
                >
                  <span class="lg-icon">{info.icon}</span>L{layer}
                </span>
                <MultiplierSlider value={val} onInput={(v) => onSet(layer, comp, v)} />
              </div>
            {/each}
          </div>
        {/if}
      </div>
    {/if}
  {/each}
</div>

<style>
  .lg { display: flex; flex-direction: column; gap: 8px; }
  .lg-group { border: 1px solid var(--border-primary, #1a1a24); border-radius: 6px; overflow: hidden; }
  .lg-head {
    display: flex; align-items: center; gap: 8px; width: 100%; text-align: left;
    padding: 8px 10px; background: var(--bg-tertiary, #1a1a24); cursor: pointer;
    border: none; border-left: 3px solid var(--accent-primary, #4a9); color: inherit;
  }
  .lg-head:hover { background: rgba(255,255,255,0.03); }
  .lg-toggle { font-size: 9px; color: var(--text-disabled, #666); width: 10px; }
  .lg-label { flex: 1; font-size: 11px; font-weight: 500; color: var(--text-primary, #fff); }
  .lg-count { font-size: 9px; color: var(--text-disabled, #666); background: var(--bg-primary, #08080c); padding: 2px 7px; border-radius: 9px; }
  .lg-desc { padding: 6px 10px; font-size: 9px; color: var(--text-disabled, #666); background: rgba(0,0,0,0.2); border-bottom: 1px solid var(--border-primary, #1a1a24); }
  .lg-rows { display: flex; flex-direction: column; }
  .lg-row { display: flex; align-items: center; gap: 8px; padding: 3px 10px; font-size: 10px; }
  .lg-row.modified { background: rgba(68,170,153,0.07); }
  .lg-num { width: 52px; flex: none; color: var(--text-disabled, #666); display: flex; align-items: center; gap: 3px; cursor: help; }
  .lg-num.local .lg-icon { color: var(--accent-warning, #facc15); }
  .lg-num.global-att .lg-icon { color: var(--accent-primary, #4a9); }
  .lg-icon { font-size: 9px; }
</style>
