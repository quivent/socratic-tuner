<script>
  import { isGenerating } from '../../lib/stores.js';

  export let inputText;
  export let onSubmit;

  let textareaEl;

  function handleKeyDown(event) {
    if (event.key === 'Enter' && !event.shiftKey) {
      event.preventDefault();
      onSubmit();
    }
  }

  // Auto-grow the textarea to fit content, capped so it never eats the chat.
  function autoGrow() {
    if (!textareaEl) return;
    textareaEl.style.height = 'auto';
    textareaEl.style.height = Math.min(textareaEl.scrollHeight, 200) + 'px';
  }

  // Reset height when the prompt is cleared (after send).
  $: if (inputText === '' && textareaEl) {
    textareaEl.style.height = 'auto';
  }
</script>

<div class="input-area">
  <textarea
    bind:this={textareaEl}
    bind:value={inputText}
    on:keydown={handleKeyDown}
    on:input={autoGrow}
    placeholder={$isGenerating ? 'Generating...' : 'Ask a question... (Enter to send, Shift+Enter for newline)'}
    disabled={$isGenerating}
    rows="3"
  ></textarea>
  <button
    class="send-btn"
    on:click={onSubmit}
    disabled={$isGenerating || !inputText.trim()}
  >
    {$isGenerating ? '...' : 'Send'}
  </button>
</div>

<style>
  .input-area {
    display: flex;
    gap: 12px;
    padding: 16px;
    border-top: 1px solid #1a1a24;
  }

  textarea {
    flex: 1;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 8px;
    padding: 12px;
    color: #fff;
    font-size: 14px;
    resize: none;
    max-height: 200px;
    overflow-y: auto;
    font-family: inherit;
  }

  textarea:focus {
    outline: none;
    border-color: #4a9;
  }

  textarea:disabled { opacity: 0.5; }

  .send-btn {
    padding: 12px 24px;
    background: linear-gradient(135deg, #4a9 0%, #2a8 100%);
    border: none;
    border-radius: 8px;
    color: #fff;
    font-weight: bold;
    cursor: pointer;
    transition: transform 0.1s;
  }

  .send-btn:hover:not(:disabled) { transform: scale(1.02); }

  .send-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>
