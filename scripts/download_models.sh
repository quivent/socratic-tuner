#!/usr/bin/env bash
# Download GGUF models for the Socratic Tuner candle inference engine.
#
# Models are stored in the HuggingFace cache (~/.cache/huggingface/hub/).
# The candle engine resolves paths from there automatically.
#
# Usage:
#   ./scripts/download_models.sh          # Download 1B + 3B (recommended)
#   ./scripts/download_models.sh 1B       # Download specific model
#   ./scripts/download_models.sh all      # Download 1B + 3B + 70B

set -euo pipefail

# Model definitions: ID  REPO  FILENAME
MODELS=(
  "1B|bartowski/Llama-3.2-1B-Instruct-GGUF|Llama-3.2-1B-Instruct-Q4_K_M.gguf"
  "3B|bartowski/Llama-3.2-3B-Instruct-GGUF|Llama-3.2-3B-Instruct-Q4_K_M.gguf"
  "70B|bartowski/Llama-3.3-70B-Instruct-GGUF|Llama-3.3-70B-Instruct-Q4_K_M.gguf"
)

# Tokenizer repos (base instruct models with tokenizer.json)
TOKENIZER_REPOS=(
  "1B|meta-llama/Llama-3.2-1B-Instruct"
  "3B|meta-llama/Llama-3.2-3B-Instruct"
  "70B|meta-llama/Llama-3.3-70B-Instruct"
)

download_model() {
  local id="$1"
  for entry in "${MODELS[@]}"; do
    IFS='|' read -r mid repo filename <<< "$entry"
    if [[ "$mid" == "$id" ]]; then
      echo "==> Downloading $id model: $repo/$filename"
      huggingface-cli download "$repo" "$filename"

      # Also download tokenizer from base instruct repo
      for tentry in "${TOKENIZER_REPOS[@]}"; do
        IFS='|' read -r tid trepo <<< "$tentry"
        if [[ "$tid" == "$id" ]]; then
          echo "==> Downloading tokenizer: $trepo/tokenizer.json"
          huggingface-cli download "$trepo" tokenizer.json || \
            echo "    (tokenizer download failed — may need HuggingFace token for gated models)"
          break
        fi
      done
      return 0
    fi
  done
  echo "Unknown model ID: $id (valid: 1B, 3B, 70B)"
  return 1
}

# Check huggingface-cli is installed
if ! command -v huggingface-cli &>/dev/null; then
  echo "Error: huggingface-cli not found."
  echo "Install with:  pip install huggingface_hub"
  exit 1
fi

# Parse arguments
targets="${1:-default}"

case "$targets" in
  all)
    download_model 1B
    download_model 3B
    download_model 70B
    ;;
  default)
    download_model 1B
    download_model 3B
    ;;
  1B|3B|70B)
    download_model "$targets"
    ;;
  *)
    echo "Usage: $0 [1B|3B|70B|all]"
    echo "  (no args) = download 1B + 3B"
    exit 1
    ;;
esac

echo ""
echo "Done. Models are cached in ~/.cache/huggingface/hub/"
echo "The candle engine will resolve them automatically."
