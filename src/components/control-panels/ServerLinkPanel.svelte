<script>
  import { createEventDispatcher } from 'svelte';
  import { pythonStatus } from '../../lib/stores.js';

  const dispatch = createEventDispatcher();
</script>

<section class="panel">
  <h3>
    <span class="icon">🖥️</span>
    Server Status
  </h3>

  <div class="content">
    <div class="status-mini" class:active={$pythonStatus === 'ready'}>
      <span class="status-dot"></span>
      <span class="status-text">{$pythonStatus === 'ready' ? 'Server Running' : 'Server Offline'}</span>
    </div>
    <p class="desc">
      Model loading, memory management, and speculative decoding configuration are managed in the Server tab.
    </p>
    <button class="link-btn" on:click={() => dispatch('goToServer')}>
      Go to Server →
    </button>
  </div>
</section>

<style>
  .panel {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
  }

  .panel h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 0 16px;
    font-size: 14px;
    color: #fff;
  }

  .icon { font-size: 16px; }

  .content {
    text-align: center;
    padding: 16px;
  }

  .status-mini {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 8px 16px;
    background: rgba(102, 102, 102, 0.1);
    border-radius: 20px;
    margin-bottom: 12px;
  }

  .status-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--status-stopped);
  }

  .status-mini.active .status-dot {
    background: var(--status-ready);
    box-shadow: 0 0 8px var(--status-ready);
  }

  .status-text {
    font-size: 13px;
    font-weight: bold;
    color: #888;
  }

  .status-mini.active .status-text {
    color: var(--status-ready);
  }

  .desc {
    font-size: 12px;
    color: #666;
    margin: 0 0 16px;
    line-height: 1.5;
  }

  .link-btn {
    padding: 10px 20px;
    background: linear-gradient(135deg, #4a9 0%, #2a8 100%);
    border: none;
    border-radius: 6px;
    color: #fff;
    font-size: 13px;
    font-weight: bold;
    cursor: pointer;
    transition: all 0.2s;
  }

  .link-btn:hover {
    transform: translateY(-1px);
    box-shadow: 0 4px 12px rgba(74, 153, 153, 0.3);
  }
</style>
