#!/usr/bin/env bash
set -euo pipefail

MODEL="${1:-deepseek-v4-flash}"
CONFIG="${SPARKLLM_CONFIG:-configs/sparkllm.example.toml}"

cargo run -- benchmark "$MODEL" --config "$CONFIG"
