//! Escrow client implementation

use crate::error::{EscrowError, Result};
use crate::types::*;
use serde_json::{json, Value};
use stellar_strkey::Contract;

/// Configuration for the escrow client
#[derive(Debug, Clone)]
pub struct EscrowClientConfig {
    /// Soroban RPC endpoint URL
    pub rpc_url: String,
    /// Stellar network passphrase
    pub network_passphrase: String,
    /// Contract ID (C... address)
    pub contract_id: Option<String>,
}

/// Client for interacting with the escrow contract
#[derive(Debug, Clone)]
pub struct EscrowClient {
    config: EscrowClientConfig,
    #[cfg(feature = "native")]
    http_client: reqwest::Client,
}

impl EscrowClient {
    /// Create a new escrow client
    pub fn new(config: EscrowClientConfig) -> Result<Self> {
        // Validate contract ID if provided
        if let Some(ref contract_id) = config.contract_id {
            if !Self::is_valid_contract_id(contract_id) {
                return Err(EscrowError::InvalidContractId);
            }
        }

        Ok(Self {
            config,
            #[cfg(feature = "native")]
            http_client: reqwest::Client::new(),
        })
    }

    /// Set the contract ID
    pub fn set_contract_id(&mut self, contract_id: String) -> Result<()> {
        if !Self::is_valid_contract_id(&contract_id) {
            return Err(EscrowError::InvalidContractId);
        }
        self.config.contract_id = Some(contract_id);
        Ok(())
    }

    /// Validate a Stellar contract ID
    pub fn is_valid_contract_id(contract_id: &str) -> bool {
        Contract::from_string(contract_id).is_ok()
    }

    /// Get the current escrow state
    #[cfg(feature = "native")]
    pub async fn get_escrow(&self) -> Result<InvoiceEscrow> {
        let result = self.invoke("get_escrow", vec![]).await?;
        self.parse_result(result)
    }

    /// Initialize a new escrow
    #[cfg(feature = "native")]
    pub async fn init(&self, params: InitParams) -> Result<()> {
        // Validate invoice ID
        if params.invoice_id.is_empty() || params.invoice_id.len() > MAX_INVOICE_ID_STRING_LEN {
            return Err(EscrowError::validation(format!(
                "invoice_id must be 1-{} characters",
                MAX_INVOICE_ID_STRING_LEN
            )));
        }

        let args = vec![
            json!(params.invoice_id),
            json!(params.sme),
            json!(params.treasury),
            json!(params.admin),
            json!(params.funding_token),
            json!(params.target_amount),
            json!(params.maturity),
        ];

        self.invoke("init", args).await?;
        Ok(())
    }

    /// Fund the escrow
    #[cfg(feature = "native")]
    pub async fn fund(&self, investor: &str, amount: &str) -> Result<()> {
        let args = vec![json!(investor), json!(amount)];
        self.invoke("fund", args).await?;
        Ok(())
    }

    /// Settle the escrow (requires SME auth)
    #[cfg(feature = "native")]
    pub async fn settle(&self) -> Result<()> {
        self.invoke("settle", vec![]).await?;
        Ok(())
    }

    /// Withdraw funds (SME)
    #[cfg(feature = "native")]
    pub async fn withdraw(&self, amount: &str) -> Result<()> {
        let args = vec![json!(amount)];
        self.invoke("withdraw", args).await?;
        Ok(())
    }

    /// Claim investor payout after settlement
    #[cfg(feature = "native")]
    pub async fn claim_investor_payout(&self, investor: &str) -> Result<String> {
        let args = vec![json!(investor)];
        let result = self.invoke("claim_investor_payout", args).await?;
        self.parse_result(result)
    }

    /// Check escrow health
    #[cfg(feature = "native")]
    pub async fn check_escrow_health(&self) -> Result<CheckEscrowHealth> {
        let result = self.invoke("check_escrow_health", vec![]).await?;
        self.parse_result(result)
    }

    /// Get escrow health summary
    #[cfg(feature = "native")]
    pub async fn get_escrow_health(&self) -> Result<EscrowHealth> {
        let result = self.invoke("get_escrow_health", vec![]).await?;
        self.parse_result(result)
    }

    /// Export escrow state (admin only)
    #[cfg(feature = "native")]
    pub async fn export_state(&self) -> Result<EscrowSnapshot> {
        let result = self.invoke("export_state", vec![]).await?;
        self.parse_result(result)
    }

    /// Import escrow state (admin only, fresh instance)
    #[cfg(feature = "native")]
    pub async fn import_state(&self, snapshot: EscrowSnapshot) -> Result<()> {
        let args = vec![json!(snapshot)];
        self.invoke("import_state", args).await?;
        Ok(())
    }

    /// Get contract version
    #[cfg(feature = "native")]
    pub async fn get_version(&self) -> Result<u32> {
        let result = self.invoke("get_version", vec![]).await?;
        self.parse_result(result)
    }

    /// Invoke a contract method
    #[cfg(feature = "native")]
    async fn invoke(&self, method: &str, args: Vec<Value>) -> Result<Value> {
        let contract_id = self
            .config
            .contract_id
            .as_ref()
            .ok_or_else(|| EscrowError::Configuration("Contract ID not set".to_string()))?;

        // Build RPC request
        let request = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "simulateTransaction",
            "params": {
                "transaction": self.build_transaction(contract_id, method, args),
            }
        });

        // Send request
        let response = self
            .http_client
            .post(&self.config.rpc_url)
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(EscrowError::rpc(format!(
                "HTTP {} from Soroban RPC",
                response.status()
            )));
        }

        // Parse response
        let rpc_response: Value = response.json().await?;

        if let Some(error) = rpc_response.get("error") {
            let message = error
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("Unknown error");

            if Self::is_not_found_error(message) {
                return Err(EscrowError::ContractNotFound);
            }

            return Err(EscrowError::contract(message));
        }

        // Extract result
        rpc_response
            .get("result")
            .and_then(|r| r.get("results"))
            .and_then(|results| results.get(0))
            .and_then(|r| r.get("xdr"))
            .cloned()
            .ok_or_else(|| EscrowError::rpc("No result in response"))
    }

    /// Build a transaction for contract invocation
    fn build_transaction(&self, contract_id: &str, method: &str, args: Vec<Value>) -> Value {
        // This is a simplified transaction builder
        // In production, use stellar-sdk to build proper XDR
        json!({
            "source_account": "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
            "fee": "100",
            "seq_num": "1",
            "operations": [{
                "type": "invoke_contract",
                "contract_id": contract_id,
                "function": method,
                "args": args,
            }]
        })
    }

    /// Check if error message indicates contract not found
    fn is_not_found_error(message: &str) -> bool {
        let lower = message.to_lowercase();
        (lower.contains("contract")
            && (lower.contains("not found")
                || lower.contains("does not exist")
                || lower.contains("missing")))
            || lower.contains("missingvalue")
    }

    /// Parse a result value into a typed response
    fn parse_result<T: serde::de::DeserializeOwned>(&self, value: Value) -> Result<T> {
        serde_json::from_value(value).map_err(|e| EscrowError::Serialization(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_contract_id() {
        // Valid testnet contract ID format
        let valid_id = "CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABSC4";
        assert!(EscrowClient::is_valid_contract_id(valid_id));
    }

    #[test]
    fn test_invalid_contract_id() {
        assert!(!EscrowClient::is_valid_contract_id("invalid"));
        assert!(!EscrowClient::is_valid_contract_id("GAAAA..."));
        assert!(!EscrowClient::is_valid_contract_id(""));
    }

    #[test]
    fn test_config_validation() {
        let config = EscrowClientConfig {
            rpc_url: "https://soroban-testnet.stellar.org".to_string(),
            network_passphrase: "Test SDF Network ; September 2015".to_string(),
            contract_id: Some("invalid".to_string()),
        };

        assert!(EscrowClient::new(config).is_err());
    }
}
