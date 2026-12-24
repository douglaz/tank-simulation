#!/bin/sh
set -eu

cargo build --release --locked --target wasm32-unknown-unknown -p tank_web
target_dir=${CARGO_TARGET_DIR:-target}
rm -rf dist
mkdir dist
wasm-bindgen --target web --no-typescript --out-dir dist \
    "$target_dir/wasm32-unknown-unknown/release/tank_web.wasm"
wasm-opt -Oz dist/tank_web_bg.wasm -o dist/tank_web_bg.wasm
cp -R crates/tank_web/www/. dist/
