#!/bin/sh
# Normal build (needs internet once, for the wasm target):
#   rustup target add wasm32-unknown-unknown
cd "$(dirname "$0")"
RUSTFLAGS="-C target-feature=+nontrapping-fptoint,+bulk-memory,+sign-ext" \
  cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/engine.wasm ../wasm/engine.wasm
# then regenerate js/engine/wasmData.js (see README) or serve the folder and load the .wasm with fetch()
