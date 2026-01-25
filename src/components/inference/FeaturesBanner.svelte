<script>
  export let speculativeEnabled = false;
</script>

<div class="features-banner">
  <div class="feature">
    <span class="feature-icon">🧠</span>
    <span class="feature-text">KV Cache Extraction</span>
  </div>
  <div class="feature">
    <span class="feature-icon">📊</span>
    <span class="feature-text">5-Zone Neurotransmitter Mapping</span>
  </div>
  <div class="feature">
    <span class="feature-icon">⚡</span>
    <span class="feature-text">Per-Token Entropy & Confidence</span>
  </div>
  <div class="feature">
    <span class="feature-icon">🔬</span>
    <span class="feature-text">Layer-by-Layer Analysis</span>
  </div>
  {#if speculativeEnabled}
    <div class="feature speculative">
      <span class="feature-icon">🚀</span>
      <span class="feature-text">Speculative Decoding</span>
    </div>
  {/if}
</div>

<style>
  .features-banner {
    display: flex;
    gap: 1rem;
    flex-wrap: wrap;
    margin-bottom: 1.5rem;
    padding: 1rem;
    background: linear-gradient(135deg, rgba(33, 150, 243, 0.1), rgba(156, 39, 176, 0.1));
    border: 1px solid #333;
    border-radius: 12px;
  }

  .feature {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 1rem;
    background: rgba(255, 255, 255, 0.05);
    border-radius: 20px;
    font-size: 0.85rem;
  }

  .feature.speculative {
    background: rgba(156, 39, 176, 0.2);
    border: 1px solid #9C27B0;
  }

  .feature-icon { font-size: 1.1rem; }

  @media (max-width: 600px) {
    .features-banner { justify-content: center; }
  }
</style>
