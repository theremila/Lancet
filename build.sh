#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

echo "[1/3] Building Windows helper (x86_64-pc-windows-msvc)..."
cargo xwin build --release -p win-helper --target x86_64-pc-windows-msvc

echo "[2/3] Building Linux lancet..."
cargo build --release -p lancet

echo "[3/3] Building Windows lancet.exe (x86_64-pc-windows-msvc)..."
cargo xwin build --release -p lancet --target x86_64-pc-windows-msvc

echo "Done:"
echo "  Linux:   target/release/lancet"
echo "  Windows: target/x86_64-pc-windows-msvc/release/lancet.exe"
