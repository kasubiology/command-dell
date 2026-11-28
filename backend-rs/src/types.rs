// Type definitions for the backend API

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub contracts: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ContractSummary {
    pub name: String,
    pub description: String,
    pub entrypoints: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct EscrowSummaryResponse {
    #[serde(rename = "contractId")]
    pub contract_id: String,
    pub summary: serde_json::Value,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}
