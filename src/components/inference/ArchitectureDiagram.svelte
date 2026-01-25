<script>
  export let modelName = 'Not loaded';
  export let modelLoaded = false;
  export let draftModelName = null;
  export let speculativeEnabled = false;
  export let numDraftTokens = 4;
</script>

<section class="architecture-section">
  <h2>Server Architecture</h2>
  <div class="architecture-diagram">
    <div class="arch-node input">
      <span class="node-label">Prompt</span>
    </div>
    <div class="arch-arrow">→</div>
    <div class="arch-node model">
      <span class="node-label">{modelName}</span>
      <span class="node-sublabel">{modelLoaded ? 'Loaded' : 'Not loaded'}</span>
    </div>
    <div class="arch-arrow">→</div>
    <div class="arch-node extractor">
      <span class="node-label">InternalsExtractor</span>
      <span class="node-sublabel">token_callback</span>
    </div>
    <div class="arch-arrow">→</div>
    <div class="arch-outputs">
      <div class="arch-output">Tokens</div>
      <div class="arch-output">KV Cache Stats</div>
      <div class="arch-output">Zone Activations</div>
      <div class="arch-output">Entropy/Confidence</div>
    </div>
  </div>
  {#if speculativeEnabled}
    <div class="speculative-diagram">
      <div class="spec-label">Speculative Decoding Path</div>
      <div class="spec-flow">
        <div class="arch-node draft">
          <span class="node-label">{draftModelName}</span>
          <span class="node-sublabel">Draft Model</span>
        </div>
        <div class="arch-arrow">→ {numDraftTokens} tokens →</div>
        <div class="arch-node model">
          <span class="node-label">Verify</span>
        </div>
        <div class="arch-arrow">→</div>
        <div class="arch-node output">
          <span class="node-label">Accept/Reject</span>
        </div>
      </div>
    </div>
  {/if}
</section>

<style>
  .architecture-section {
    background: #1e1e1e;
    border: 1px solid #333;
    border-radius: 12px;
    padding: 1.5rem;
  }

  h2 {
    margin: 0 0 1rem;
    font-size: 1.1rem;
    font-weight: 600;
    color: #aaa;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .architecture-diagram {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 1rem;
    flex-wrap: wrap;
    padding: 1.5rem;
    background: #252525;
    border-radius: 8px;
    margin-bottom: 1rem;
  }

  .arch-node {
    padding: 1rem 1.5rem;
    border-radius: 8px;
    text-align: center;
  }

  .arch-node.input {
    background: #333;
    border: 1px solid #444;
  }

  .arch-node.model {
    background: linear-gradient(135deg, #1976D2, #1565C0);
    border: 1px solid #2196F3;
  }

  .arch-node.extractor {
    background: linear-gradient(135deg, #388E3C, #2E7D32);
    border: 1px solid #4CAF50;
  }

  .arch-node.draft {
    background: linear-gradient(135deg, #7B1FA2, #6A1B9A);
    border: 1px solid #9C27B0;
  }

  .arch-node.output {
    background: #333;
    border: 1px solid #4CAF50;
  }

  .node-label {
    display: block;
    font-weight: 600;
    font-size: 0.9rem;
  }

  .node-sublabel {
    display: block;
    font-size: 0.75rem;
    opacity: 0.7;
    margin-top: 0.25rem;
  }

  .arch-arrow {
    color: #666;
    font-size: 1.5rem;
  }

  .arch-outputs {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .arch-output {
    padding: 0.5rem 1rem;
    background: rgba(76, 175, 80, 0.2);
    border: 1px solid #4CAF50;
    border-radius: 6px;
    font-size: 0.8rem;
  }

  .speculative-diagram {
    padding: 1rem;
    background: rgba(156, 39, 176, 0.1);
    border: 1px solid #9C27B0;
    border-radius: 8px;
  }

  .spec-label {
    font-size: 0.85rem;
    color: #9C27B0;
    margin-bottom: 1rem;
    font-weight: 600;
  }

  .spec-flow {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 1rem;
  }
</style>
