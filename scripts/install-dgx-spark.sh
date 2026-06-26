#!/usr/bin/env bash
set -euo pipefail

echo "sparkllm DGX Spark installer"

OS="$(uname -s)"
ARCH="$(uname -m)"

if [[ "$OS" != "Linux" ]]; then
  echo "warning: DGX OS is Ubuntu-based Linux; current OS is $OS"
fi

if [[ "$ARCH" != "aarch64" && "$ARCH" != "arm64" ]]; then
  echo "warning: DGX Spark target is ARM64; current architecture is $ARCH"
fi

mkdir -p "$HOME/.sparkllm/models" "$HOME/.sparkllm/cache" "$HOME/.sparkllm/offload" "$HOME/.sparkllm/logs"

if command -v apt-get >/dev/null 2>&1; then
  sudo apt-get update
  sudo apt-get install -y build-essential git curl ca-certificates pkg-config libssl-dev cmake
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust/Cargo not found. Install with rustup: https://rustup.rs/"
  exit 1
fi

cargo build --release

INSTALL_DIR="${SPARKLLM_INSTALL_DIR:-$HOME/.local/bin}"
mkdir -p "$INSTALL_DIR"
cp target/release/sparkllm "$INSTALL_DIR/sparkllm"
echo "installed $INSTALL_DIR/sparkllm"

if [[ "${SPARKLLM_BUILD_LLAMACPP:-0}" == "1" ]]; then
  scripts/build-llamacpp.sh
fi
