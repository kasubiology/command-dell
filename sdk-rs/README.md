# Command-dell SDK (Rust)

Typed Rust SDK for the Command-dell Escrow Soroban contract on Stellar.

## Features

- **Type-safe** contract interactions
- **Native** (tokio) and **WASM** (browser) support
- Comprehensive error handling
- Full contract API coverage
- Zero-copy deserialization

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
Command-dell-sdk = { path = "../sdk-rs" }
```

For WASM/browser usage:

```toml
[dependencies]
Command-dell-sdk = { path = "../sdk-rs", features = ["wasm"] }
```

## Usage (Native)

```rust
use command_dell_sdk::{EscrowClient, EscrowClientConfig, InitParams};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = EscrowClientConfig {
        rpc_url: "https://soroban-testnet.stellar.org".to_string(),
        network_passphrase: "Test SDF Network ; September 2015".to_string(),
        contract_id: Some("CAAAA...".to_string()),
    };

    let client = EscrowClient::new(config)?;

    // Query escrow state
    let escrow = client.get_escrow().await?;
    println!("Status: {:?}", escrow.status);

    // Fund the escrow
    client.fund("GABC...", "1000000000").await?;

    // Check health
    let health = client.check_escrow_health().await?;
    println!("Health: {:?}", health);

    Ok(())
}
```

## Usage (WASM/Browser)

Build for WASM:

```bash
wasm-pack build --target web --features wasm
```

Use in JavaScript:

```javascript
import init, { WasmEscrowClient } from './pkg/command_dell_sdk.js';

await init();

const client = new WasmEscrowClient(
    'https://soroban-testnet.stellar.org',
    'Test SDF Network ; September 2015',
    'CAAAA...'
);

const escrow = await client.getEscrow();
console.log('Escrow:', escrow);
```

## API

### Client Methods

- `new(config)` - Create client
- `get_escrow()` - Get escrow state
- `init(params)` - Initialize escrow
- `fund(investor, amount)` - Fund escrow
- `settle()` - Settle invoice
- `withdraw(amount)` - Withdraw funds (SME)
- `claim_investor_payout(investor)` - Claim payout
- `check_escrow_health()` - Health check
- `get_escrow_health()` - Health summary
- `export_state()` - Export snapshot (admin)
- `import_state(snapshot)` - Import snapshot (admin)
- `get_version()` - Get schema version

### Types

All contract types are strongly typed:

- `InvoiceEscrow` - Main escrow data
- `EscrowStatus` - Status enum
- `YieldTier` - Yield configuration
- `InvestorPosition` - Investor data
- `CheckEscrowHealth` - Health metrics
- `EscrowSnapshot` - State snapshot

## Migration from TypeScript SDK

This Rust SDK provides the same functionality as `sdk-ts` with:

- **Compile-time type checking** (no runtime surprises)
- **Better performance** (native code)
- **WASM support** (use in browser with near-native speed)
- **Smaller bundle size** (when compiled to WASM)

The API is intentionally similar to ease migration.

## Development

```bash
# Run tests
cargo test

# Build for native
cargo build --release

# Build for WASM
wasm-pack build --target web --features wasm

# Format code
cargo fmt

# Lint
cargo clippy
```

## License

MIT
