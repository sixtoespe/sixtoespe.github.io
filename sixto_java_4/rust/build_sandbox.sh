#!/bin/sh
# Build WITHOUT the wasm32 standard library (used when there is no internet).
# Needs: rustc (any recent) + wasm-ld. Output: ../wasm/engine.wasm
set -e
cd "$(dirname "$0")"
mkdir -p ../wasm
RUSTC_BOOTSTRAP=1 rustc --target wasm32-unknown-unknown --edition 2021 --cfg sandbox \
  -C opt-level=3 -C panic=abort -C overflow-checks=off -C debug-assertions=off -C lto=fat \
  -C target-feature=+nontrapping-fptoint,+bulk-memory,+sign-ext -C linker=wasm-ld -C link-arg=--no-entry -C link-arg=--export-dynamic -C link-arg=--strip-all \
  --crate-type cdylib src/lib.rs -o ../wasm/engine.wasm
ls -la ../wasm/engine.wasm
