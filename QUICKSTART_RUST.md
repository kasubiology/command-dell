# 🦀 Command-dell Rust Quick Start

Get the new Rust backend and SDK running in 5 minutes.

## Prerequisites

1. **Rust toolchain** (if not already installed):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source $HOME/.cargo/env
   ```

2. **Verify installation**:
   ```bash
   cargo --version
   rustc --version
   ```

## Quick Start

### 1. Build Everything

```bash
# From the Command-dell directory
cargo build --workspace --release
```

This builds:
- ✅ Escrow contract
- ✅ REPL CLI
- ✅ **New Rust backend**
- ✅ **New Rust SDK**

### 2. Run the Backend

```bash
cd backend-rs
cargo run --release
```

The server starts on `http://127.0.0.1:8000`

### 3. Test the Backend

In another terminal:

```bash
# Health check
curl http://127.0.0.1:8000/api/health

# Expected response:
# {"status":"ok","service":"Command-dell-backend","contracts":["escrow"]}

# Contract summary
curl http://127.0.0.1:8000/api/contract-summary

# Expected response:
# {"name":"Command-dell Escrow Contracts","description":"...","entrypoints":[...]}
```

### 4. Use the Rust SDK (Native)

Create `examples/quick_test.rs`:

```rust
use command_dell_sdk::{EscrowClient, EscrowClientConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = EscrowClientConfig {
        rpc_url: "https://soroban-testnet.stellar.org".to_string(),
        network_passphrase: "Test SDF Network ; September 2015".to_string(),
        contract_id: Some("YOUR_CONTRACT_ID_HERE".to_string()),
    };

    let client = EscrowClient::new(config)?;
    
    // Query contract version
    match client.get_version().await {
        Ok(version) => println!("Contract version: {}", version),
        Err(e) => println!("Error: {}", e),
    }

    Ok(())
}
```

Run it:
```bash
cd sdk-rs
cargo run --example quick_test
```

### 5. Build WASM SDK (Optional)

For browser usage:

```bash
# Install wasm-pack (once)
cargo install wasm-pack

# Build WASM
cd sdk-rs
wasm-pack build --target web --features wasm --release
```

Artifacts are in `sdk-rs/pkg/`:
- `command_dell_sdk.js` - JavaScript bindings
- `command_dell_sdk_bg.wasm` - Compiled WASM
- `command_dell_sdk.d.ts` - TypeScript definitions

### 6. Use WASM in Browser

```html
<!DOCTYPE html>
<html>
<head>
    <title>Command-dell WASM Test</title>
</head>
<body>
    <h1>Escrow Client Test</h1>
    <div id="output"></div>

    <script type="module">
        import init, { WasmEscrowClient, isValidContractId } from './command_dell_sdk.js';

        async function main() {
            // Initialize WASM
            await init();

            // Test validation
            const valid = isValidContractId('CAAAA...');
            console.log('Valid contract ID:', valid);

            // Create client
            const client = new WasmEscrowClient(
                'https://soroban-testnet.stellar.org',
                'Test SDF Network ; September 2015',
                'YOUR_CONTRACT_ID_HERE'
            );

            try {
                const version = await client.getVersion();
                document.getElementById('output').textContent = 
                    `Contract version: ${version}`;
            } catch (error) {
                document.getElementById('output').textContent = 
                    `Error: ${error}`;
            }
        }

        main();
    </script>
</body>
</html>
```

## Common Commands

### Development

```bash
# Build in debug mode (faster compilation)
cargo build --workspace

# Run tests
cargo test --workspace

# Check without building
cargo check --workspace

# Format code
cargo fmt --workspace

# Lint
cargo clippy --workspace
```

### Backend

```bash
cd backend-rs

# Run with debug logging
RUST_LOG=debug cargo run

# Run with custom port
PORT=3000 cargo run

# Run with custom RPC URL
SOROBAN_RPC_URL=https://your-rpc.com cargo run
```

### SDK

```bash
cd sdk-rs

# Build native
cargo build --release

# Build WASM
wasm-pack build --target web --features wasm

# Test native
cargo test

# Test WASM (requires Node.js)
wasm-pack test --node
```

## Configuration

### Backend Environment Variables

Create a `.env` file in `backend-rs/`:

```env
HOST=127.0.0.1
PORT=8000
SOROBAN_RPC_URL=https://soroban-testnet.stellar.org
SOROBAN_NETWORK_PASSPHRASE=Test SDF Network ; September 2015
RUST_LOG=command_dell_backend=info,tower_http=debug
```

### SDK Configuration

```rust
use command_dell_sdk::EscrowClientConfig;

let config = EscrowClientConfig {
    rpc_url: "https://soroban-testnet.stellar.org".to_string(),
    network_passphrase: "Test SDF Network ; September 2015".to_string(),
    contract_id: Some("CAAAA...".to_string()),
};
```

## Troubleshooting

### "linker error" when building

Install build tools:

**macOS**:
```bash
xcode-select --install
```

**Linux (Ubuntu/Debian)**:
```bash
sudo apt-get install build-essential
```

**Windows**:
Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio-2022)

### "wasm-pack not found"

```bash
cargo install wasm-pack
```

### "failed to fetch RPC"

Check your RPC URL and network connection:
```bash
curl https://soroban-testnet.stellar.org
```

### "contract not found"

Ensure your contract ID is valid and deployed:
```bash
stellar contract invoke --id YOUR_CONTRACT_ID -- get_version
```

## Next Steps

1. **Read the docs**: See `RUST_MIGRATION.md` for detailed migration guide
2. **Explore the SDK**: Check `sdk-rs/README.md` for all available methods
3. **Review examples**: Look at `examples/basic_workflow.rs` (if exists)
4. **Understand benefits**: Read `docs/RUST_BENEFITS.md` for performance analysis

## Performance Tips

### Backend

- Always use `--release` for production
- Use connection pooling for database access
- Enable gzip compression in production
- Use `tower::limit` for rate limiting

### SDK

- Reuse the client instance (don't create new ones per request)
- Use batch operations when available
- Enable connection keep-alive
- Cache responses when appropriate

### WASM

- Minimize WASM bundle size with `wasm-opt`
- Use lazy loading for large WASM modules
- Cache compiled WASM in IndexedDB
- Use streaming compilation for large modules

## Resources

- [Rust Book](https://doc.rust-lang.org/book/) - Learn Rust
- [Axum Docs](https://docs.rs/axum) - Web framework
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial) - Async runtime
- [wasm-bindgen Guide](https://rustwasm.github.io/wasm-bindgen/) - WASM bindings
- [Stellar Docs](https://developers.stellar.org/docs) - Stellar development

## Support

- **Issues**: Open a GitHub issue
- **Discussions**: Use GitHub Discussions
- **Documentation**: See the `docs/` folder

---

**Happy coding!** 🦀
