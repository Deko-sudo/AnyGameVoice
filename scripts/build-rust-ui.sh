#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

if [ "$(rustc --version | cut -d ' ' -f 2)" != '1.99.0' ]; then
  printf '%s\n' 'Reproducible UI assets require Rust 1.99.0.' >&2
  exit 1
fi
if ! command -v wasm-bindgen >/dev/null 2>&1; then
  printf '%s\n' 'Install wasm-bindgen-cli 0.2.125 to build the Rust UI.' >&2
  exit 1
fi
if [ "$(wasm-bindgen --version)" != 'wasm-bindgen 0.2.125' ]; then
  printf '%s\n' 'The Rust UI requires wasm-bindgen-cli 0.2.125.' >&2
  exit 1
fi
# Remove machine-specific registry/source paths from panic locations in WASM.
# Cargo's encoded flag format preserves paths that contain spaces.
agv_cargo_root=${CARGO_HOME:-"$HOME/.cargo"}
agv_source_root=$(pwd -P)
agv_build_flags=$(printf '%s\037%s' "--remap-path-prefix=$agv_cargo_root=/cargo" "--remap-path-prefix=$agv_source_root=/anygamevoice")
CARGO_ENCODED_RUSTFLAGS="$agv_build_flags" cargo build --lib --locked --manifest-path ui-rust/Cargo.toml --target wasm32-unknown-unknown --release
wasm-bindgen --target web --no-typescript --out-dir ui/rust-ui --out-name anygamevoice_ui \
  ui-rust/target/wasm32-unknown-unknown/release/anygamevoice_ui.wasm
cargo run --quiet --locked --release --manifest-path ui-rust/Cargo.toml --bin studio-styles -- ui/rust-ui/dialogue.css
cargo run --quiet --locked --release --manifest-path ui-rust/Cargo.toml --bin build-ui -- ui
