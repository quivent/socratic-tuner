<script>
  // No props needed - static component
</script>

<div class="empty-state">
  <div class="empty-icon">🔍</div>
  <p>Generate text to see real-time internal state extraction</p>
  <ul class="feature-list">
    <li>Per-token entropy and confidence scores</li>
    <li>Neurotransmitter zone activations (GLU, GABA, ACh, NE, DA)</li>
    <li>KV cache statistics per layer</li>
    <li>Attention pattern analysis</li>
  </ul>
</div>

<style>
  .empty-state {
    text-align: center;
    padding: 3rem 2rem;
    color: #666;
  }

  .empty-icon {
    font-size: 3rem;
    margin-bottom: 1rem;
  }

  .feature-list {
    text-align: left;
    margin: 1.5rem auto;
    max-width: 300px;
    list-style: none;
    padding: 0;
  }

  .feature-list li {
    padding: 0.5rem 0;
    padding-left: 1.5rem;
    position: relative;
  }

  .feature-list li::before {
    content: '→';
    position: absolute;
    left: 0;
    color: #4CAF50;
  }
</style>
