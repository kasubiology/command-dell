#!/bin/bash
# Start the Rust backend with local development configuration

set -e

# Load environment if it exists
if [ -f .env ]; then
    export $(cat .env | grep -v '^#' | xargs)
fi

# Set defaults
export SOROBAN_RPC_URL="${SOROBAN_RPC_URL:-https://soroban-testnet.stellar.org}"
export SOROBAN_NETWORK_PASSPHRASE="${SOROBAN_NETWORK_PASSPHRASE:-Test SDF Network ; September 2015}"
export HOST="${HOST:-127.0.0.1}"
export PORT="${PORT:-8000}"
export RUST_LOG="${RUST_LOG:-command_dell_backend=info,tower_http=debug}"

echo "🦀 Starting Command-dell Backend (Rust)"
echo "===================================="
echo ""
echo "Configuration:"
echo "  RPC URL: $SOROBAN_RPC_URL"
echo "  Network: $SOROBAN_NETWORK_PASSPHRASE"
echo "  Listen:  http://$HOST:$PORT"
echo ""

cd backend-rs
cargo run --release
