#!/usr/bin/env bash
set -euo pipefail

echo "=== Password Vault: Setup Script ==="

# System dependencies for Tauri v2 on Ubuntu/Debian
echo "=== Installing system dependencies ==="
sudo apt-get update
sudo apt-get install -y \
  libwebkit2gtk-4.1-dev \
  libgtk-3-dev \
  libsoup-3.0-dev \
  libjavascriptcoregtk-4.1-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  pkg-config \
  build-essential \
  libssl-dev \
  cmake

# Install npm dependencies
echo "=== Installing npm dependencies ==="
npm install

# Run full validation
echo "=== Running validation ==="
cd src-tauri
cargo fmt --check
cargo clippy -- -D warnings
cargo test
cd ..

npx tsc --noEmit
npm run lint
npm run build

echo ""
echo "=== Setup complete! ==="
echo "Run 'npm run tauri dev' to start the development server."
