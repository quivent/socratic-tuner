<script>
  import { SPECULATIVE_SIGNALS } from '../../lib/neurotransmitters.js';

  export let speculativeSignals;
</script>

<div class="speculative-panel">
  <h4>Speculative Decoding Signals</h4>
  <div class="speculative-grid">
    <div class="spec-item">
      <span class="spec-icon">{SPECULATIVE_SIGNALS.kl_divergence.icon}</span>
      <div class="spec-info">
        <div class="spec-name">KL Divergence</div>
        <div class="spec-value" style="color: {SPECULATIVE_SIGNALS.kl_divergence.color}">
          {speculativeSignals.mean_kl_divergence.toFixed(4)}
        </div>
        <div class="spec-desc">Peak: {speculativeSignals.peak_kl_divergence.toFixed(4)}</div>
      </div>
    </div>

    <div class="spec-item">
      <span class="spec-icon">{SPECULATIVE_SIGNALS.rejection_rate.icon}</span>
      <div class="spec-info">
        <div class="spec-name">Rejection Rate</div>
        <div class="spec-value" style="color: {SPECULATIVE_SIGNALS.rejection_rate.color}">
          {(speculativeSignals.rejection_rate * 100).toFixed(1)}%
        </div>
        <div class="spec-desc">{SPECULATIVE_SIGNALS.rejection_rate.interpretation}</div>
      </div>
    </div>

    <div class="spec-item">
      <span class="spec-icon">{SPECULATIVE_SIGNALS.acceptance_streak.icon}</span>
      <div class="spec-info">
        <div class="spec-name">Acceptance Streak</div>
        <div class="spec-value" style="color: {SPECULATIVE_SIGNALS.acceptance_streak.color}">
          {speculativeSignals.max_acceptance_streak}
        </div>
        <div class="spec-desc">Mean: {speculativeSignals.mean_acceptance_streak.toFixed(1)}</div>
      </div>
    </div>

    <div class="spec-item">
      <span class="spec-icon">{SPECULATIVE_SIGNALS.confidence_delta.icon}</span>
      <div class="spec-info">
        <div class="spec-name">Confidence Delta</div>
        <div class="spec-value" style="color: {SPECULATIVE_SIGNALS.confidence_delta.color}">
          {speculativeSignals.confidence_delta >= 0 ? '+' : ''}{(speculativeSignals.confidence_delta * 100).toFixed(2)}%
        </div>
        <div class="spec-desc">{SPECULATIVE_SIGNALS.confidence_delta.interpretation}</div>
      </div>
    </div>
  </div>
</div>

<style>
  .speculative-panel {
    margin-top: 12px;
    padding: 12px;
    background: var(--bg-primary);
    border-radius: 6px;
    border: 1px solid #FFD700;
  }

  .speculative-panel h4 {
    margin: 0 0 10px 0;
    font-size: 12px;
    color: #FFD700;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .speculative-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 12px;
  }

  .spec-item {
    display: flex;
    gap: 8px;
    align-items: flex-start;
    padding: 8px;
    background: var(--bg-secondary);
    border-radius: 4px;
    border: 1px solid var(--border-primary);
  }

  .spec-icon {
    font-size: 20px;
    line-height: 1;
  }

  .spec-info { flex: 1; }

  .spec-name {
    font-size: 10px;
    color: var(--text-muted);
    text-transform: uppercase;
    margin-bottom: 4px;
  }

  .spec-value {
    font-size: 18px;
    font-weight: bold;
    font-family: 'Courier New', monospace;
    margin-bottom: 2px;
  }

  .spec-desc {
    font-size: 9px;
    color: var(--text-disabled);
    line-height: 1.3;
  }
</style>
