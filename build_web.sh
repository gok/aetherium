#!/usr/bin/env bash
set -euo pipefail

export PATH="/opt/homebrew/opt/rustup/bin:/opt/homebrew/bin:$PATH"

echo "Building AETHERIUM WASM core..."
cargo build --target wasm32-unknown-unknown --release --lib

echo "Generating wasm-bindgen bindings into ./pkg..."
rm -rf pkg
mkdir -p pkg
wasm-bindgen \
  --target web \
  --out-dir pkg \
  --no-typescript \
  target/wasm32-unknown-unknown/release/aetherium.wasm

ls -lh pkg/aetherium.js pkg/aetherium_bg.wasm
echo "Done! Serve the directory and open http://localhost:8123/"
