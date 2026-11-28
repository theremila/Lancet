#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

echo "[1/2] Building Windows helper (x86_64-pc-windows-msvc)..."
cargo xwin build --release -p win-helper --target x86_64-pc-windows-msvc

echo "[2/2] Building Linux lancet..."
cargo build --release -p lancet

echo "Done: target/release/lancet"
