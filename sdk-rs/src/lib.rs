//! Command-dell Escrow SDK (Rust)
//!
//! Typed client for invoking the Soroban escrow contract on Stellar.
//! Supports both native (tokio) and WASM (browser) environments.
//!
//! # Examples
//!
//! ```rust,no_run
//! use command_dell_sdk::{EscrowClient, EscrowClientConfig};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let config = EscrowClientConfig {
//!         rpc_url: "https://soroban-testnet.stellar.org".to_string(),
//!         network_passphrase: "Test SDF Network ; September 2015".to_string(),
//!         contract_id: Some("CAAAA...".to_string()),
//!     };
//!
//!     let client = EscrowClient::new(config)?;
//!     let escrow = client.get_escrow().await?;
//!     println!("Escrow status: {:?}", escrow.status);
//!
//!     Ok(())
//! }
//! ```

pub mod client;
pub mod error;
pub mod types;

pub use client::{EscrowClient, EscrowClientConfig};
pub use error::{EscrowError, Result};
pub use types::*;

// Re-export stellar types
pub use stellar_strkey;

// WASM bindings
#[cfg(feature = "wasm")]
pub mod wasm;

#[cfg(feature = "wasm")]
pub use wasm::*;
