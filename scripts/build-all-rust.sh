#!/bin/bash
# Build all Rust components

set -e

echo "🦀 Building Command-dell (Rust stack)"
echo "================================"

# Build workspace
echo ""
echo "📦 Building workspace..."
cargo build --workspace --release

# Build WASM SDK
echo ""
echo "🌐 Building WASM SDK..."
cd sdk-rs
if command -v wasm-pack &> /dev/null; then
    wasm-pack build --target web --features wasm --release
    echo "✅ WASM SDK built: sdk-rs/pkg/"
else
    echo "⚠️  wasm-pack not found. Install with:"
    echo "    cargo install wasm-pack"
    echo "    Then run: cd sdk-rs && wasm-pack build --target web --features wasm"
fi
cd ..

# Run tests
echo ""
echo "🧪 Running tests..."
cargo test --workspace

echo ""
echo "✅ Build complete!"
echo ""
echo "Start the backend:"
echo "  cd backend-rs && cargo run --release"
echo ""
echo "WASM artifacts are in:"
echo "  sdk-rs/pkg/"
echo ""
echo "Copy to frontend:"
echo "  cp sdk-rs/pkg/* frontend/"
