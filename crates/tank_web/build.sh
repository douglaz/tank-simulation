#!/bin/sh
set -eu

# The content policy names the import map by its hash. With another one nothing starts.
page=crates/tank_web/www/index.html
hash=$(sed -n '/<script type="importmap">/,/<\/script>/{s/.*<script type="importmap">//;s/<\/script>.*//;p}' $page |
    head -c -1 | sha256sum | cut -c 1-64 | tr a-f A-F | basenc --base16 -d | base64)
# Of two rules for scripts a browser takes the first.
sed -n '/content="default-src/{s/script-src[[:blank:]]/\n/;s/.*\n\([^;"]*\).*/\1/p}' $page | grep -qF "'sha256-$hash'" || { echo "$page: the hash of the import map is sha256-$hash" >&2; exit 1; }

cargo build --profile web --locked --target wasm32-unknown-unknown -p tank_web
target_dir=${CARGO_TARGET_DIR:-target}
rm -rf dist
mkdir dist
wasm-bindgen --target web --no-typescript --out-dir dist \
    "$target_dir/wasm32-unknown-unknown/web/tank_web.wasm"
wasm-opt -Oz dist/tank_web_bg.wasm -o dist/tank_web_bg.wasm
cp -R crates/tank_web/www/. dist/
