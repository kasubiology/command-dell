//! Error types for the SDK

use thiserror::Error;

pub type Result<T> = std::result::Result<T, EscrowError>;

#[derive(Debug, Error)]
pub enum EscrowError {
    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Contract error: {0}")]
    Contract(String),

    #[error("RPC error: {0}")]
    Rpc(String),

    #[error("Network error: {0}")]
    Network(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Contract not found")]
    ContractNotFound,

    #[error("Invalid contract ID")]
    InvalidContractId,

    #[error("Configuration error: {0}")]
    Configuration(String),

    #[error("Not initialized")]
    NotInitialized,
}

impl EscrowError {
    pub fn validation(msg: impl Into<String>) -> Self {
        EscrowError::Validation(msg.into())
    }

    pub fn contract(msg: impl Into<String>) -> Self {
        EscrowError::Contract(msg.into())
    }

    pub fn rpc(msg: impl Into<String>) -> Self {
        EscrowError::Rpc(msg.into())
    }

    pub fn network(msg: impl Into<String>) -> Self {
        EscrowError::Network(msg.into())
    }

    pub fn is_not_found(&self) -> bool {
        matches!(self, EscrowError::ContractNotFound)
    }
}

#[cfg(feature = "native")]
impl From<reqwest::Error> for EscrowError {
    fn from(e: reqwest::Error) -> Self {
        EscrowError::Network(e.to_string())
    }
}

impl From<serde_json::Error> for EscrowError {
    fn from(e: serde_json::Error) -> Self {
        EscrowError::Serialization(e.to_string())
    }
}
