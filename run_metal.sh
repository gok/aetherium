#!/usr/bin/env bash
set -euo pipefail

export PATH="/opt/homebrew/opt/rustup/bin:/opt/homebrew/bin:$PATH"

for arg in "$@"; do
  if [[ "$arg" == "--smoke-test" || "$arg" == "--bench" ]]; then
    exec cargo run --release --bin aetherium -- "$@"
  fi
done

cargo build --release --bin aetherium
mkdir -p Aetherium.app/Contents/MacOS
cp target/release/aetherium Aetherium.app/Contents/MacOS/aetherium
chmod +x Aetherium.app/Contents/MacOS/aetherium
exec ./Aetherium.app/Contents/MacOS/aetherium "$@"
