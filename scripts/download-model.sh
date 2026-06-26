#!/usr/bin/env bash
set -euo pipefail

MODEL_REPO="${1:-deepseek-ai/DeepSeek-V4-Flash}"
TARGET="${2:-$HOME/.sparkllm/models/deepseek-v4-flash}"

if [[ -z "${HF_TOKEN:-}" ]]; then
  echo "HF_TOKEN is required for authenticated Hugging Face downloads."
  exit 1
fi

mkdir -p "$TARGET"
echo "Download policy: this script does not choose artifacts automatically for 284B MoE models."
echo "Repo: $MODEL_REPO"
echo "Target: $TARGET"
echo "Use huggingface-cli or hf_transfer to fetch a backend-compatible GGUF/safetensors set explicitly."
