#!/usr/bin/env bash
set -euo pipefail

ROOT="${SPARKLLM_LLAMACPP_DIR:-$HOME/.sparkllm/llama.cpp}"

if [[ ! -d "$ROOT/.git" ]]; then
  git clone https://github.com/ggml-org/llama.cpp "$ROOT"
fi

cmake -S "$ROOT" -B "$ROOT/build" -DGGML_CUDA=ON -DCMAKE_BUILD_TYPE=Release
cmake --build "$ROOT/build" --config Release -j"$(nproc)"

echo "llama.cpp built under $ROOT/build"
