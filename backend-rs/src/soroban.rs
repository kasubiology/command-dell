// Soroban RPC client for querying contract state

use anyhow::{anyhow, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug)]
pub struct SorobanError {
    message: String,
    is_not_found: bool,
}

impl SorobanError {
    pub fn is_not_found(&self) -> bool {
        self.is_not_found
    }
}

impl std::fmt::Display for SorobanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for SorobanError {}

pub async fn read_escrow_summary(
    rpc_url: &str,
    network_passphrase: &str,
    contract_id: &str,
) -> Result<Value, SorobanError> {
    let client = Client::new();

    // Create a temporary keypair for the source account
    let source = generate_random_public_key();

    // Build the Soroban RPC request
    let request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "simulateTransaction",
        "params": {
            "transaction": build_invoke_transaction(contract_id, "get_escrow", &source),
        }
    });

    let response = client
        .post(rpc_url)
        .json(&request)
        .send()
        .await
        .map_err(|e| SorobanError {
            message: format!("HTTP request failed: {}", e),
            is_not_found: false,
        })?;

    if !response.status().is_success() {
        return Err(SorobanError {
            message: format!("HTTP {} from Soroban RPC", response.status()),
            is_not_found: false,
        });
    }

    let rpc_response: RpcResponse = response.json().await.map_err(|e| SorobanError {
        message: format!("Failed to parse response: {}", e),
        is_not_found: false,
    })?;

    if let Some(error) = rpc_response.error {
        let is_not_found = is_contract_not_found_error(&error.message);
        return Err(SorobanError {
            message: error.message,
            is_not_found,
        });
    }

    // Extract result from simulation
    if let Some(result) = rpc_response.result {
        if let Some(results) = result.get("results") {
            if let Some(first_result) = results.get(0) {
                if let Some(xdr) = first_result.get("xdr") {
                    return Ok(xdr.clone());
                }
            }
        }
    }

    Err(SorobanError {
        message: "No result in simulation response".to_string(),
        is_not_found: false,
    })
}

fn is_contract_not_found_error(message: &str) -> bool {
    let lower = message.to_lowercase();
    lower.contains("contract")
        && (lower.contains("not found")
            || lower.contains("does not exist")
            || lower.contains("missing"))
        || lower.contains("missingvalue")
}

fn generate_random_public_key() -> String {
    // Generate a random ed25519 public key
    use stellar_strkey::ed25519::PublicKey;
    let random_bytes: [u8; 32] = rand::random();
    PublicKey(random_bytes).to_string()
}

fn build_invoke_transaction(contract_id: &str, function_name: &str, source: &str) -> Value {
    // Build a minimal transaction envelope for contract invocation
    // This is a simplified version - in production you'd use stellar-sdk
    json!({
        "source_account": source,
        "fee": "100",
        "seq_num": "1",
        "operations": [{
            "type": "invoke_contract",
            "contract_id": contract_id,
            "function": function_name,
            "args": []
        }]
    })
}

#[derive(Debug, Deserialize)]
struct RpcResponse {
    result: Option<Value>,
    error: Option<RpcError>,
}

#[derive(Debug, Deserialize)]
struct RpcError {
    message: String,
}

// Add rand dependency for random key generation
use rand::Rng;
