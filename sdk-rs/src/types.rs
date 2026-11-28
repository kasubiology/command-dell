//! Type definitions for the escrow contract

use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u32 = 8;
pub const CONTRACT_INTERFACE_VERSION: u32 = 1;
pub const MAX_INVOICE_ID_STRING_LEN: usize = 64;
pub const MAX_DUST_SWEEP_AMOUNT: i128 = 1_000_000; // 0.1 tokens (7 decimals)
pub const MAX_FUND_BATCH: usize = 20;

/// Status of an escrow
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u32)]
pub enum EscrowStatus {
    /// Escrow is awaiting funding
    Pending = 0,
    /// Escrow is fully funded
    Funded = 1,
    /// Invoice has been settled
    Settled = 2,
    /// Escrow has been cancelled
    Cancelled = 3,
}

impl EscrowStatus {
    pub fn label(&self) -> &'static str {
        match self {
            EscrowStatus::Pending => "Pending",
            EscrowStatus::Funded => "Funded",
            EscrowStatus::Settled => "Settled",
            EscrowStatus::Cancelled => "Cancelled",
        }
    }
}

/// Escrow error codes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum EscrowErrorCode {
    /// Unauthorized access
    Unauthorized = 1,
    /// Invalid state transition
    InvalidState = 2,
    /// Insufficient funds
    InsufficientFunds = 3,
    /// Contract not initialized
    NotInitialized = 4,
    /// Contract already initialized
    AlreadyInitialized = 5,
    /// Invalid parameter
    InvalidParameter = 6,
    /// Maturity not reached
    MaturityNotReached = 7,
    /// Schema version mismatch
    SchemaMismatch = 90,
    /// Migration not supported
    MigrationUnsupported = 91,
    /// Migration failed
    MigrationFailed = 92,
}

impl EscrowErrorCode {
    pub fn label(&self) -> &'static str {
        match self {
            EscrowErrorCode::Unauthorized => "Unauthorized",
            EscrowErrorCode::InvalidState => "Invalid State",
            EscrowErrorCode::InsufficientFunds => "Insufficient Funds",
            EscrowErrorCode::NotInitialized => "Not Initialized",
            EscrowErrorCode::AlreadyInitialized => "Already Initialized",
            EscrowErrorCode::InvalidParameter => "Invalid Parameter",
            EscrowErrorCode::MaturityNotReached => "Maturity Not Reached",
            EscrowErrorCode::SchemaMismatch => "Schema Mismatch",
            EscrowErrorCode::MigrationUnsupported => "Migration Unsupported",
            EscrowErrorCode::MigrationFailed => "Migration Failed",
        }
    }
}

/// Main escrow data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceEscrow {
    /// Unique invoice identifier
    pub invoice_id: String,
    /// SME (borrower) address
    pub sme: String,
    /// Treasury address
    pub treasury: String,
    /// Admin address
    pub admin: String,
    /// Funding token contract address
    pub funding_token: String,
    /// Target funding amount
    pub target_amount: String,
    /// Current funded amount
    pub funded_amount: String,
    /// Invoice maturity timestamp (Unix seconds)
    pub maturity: u64,
    /// Current escrow status
    pub status: EscrowStatus,
    /// Schema version
    pub schema_version: u32,
}

/// Yield tier for tiered investment returns
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YieldTier {
    /// Minimum lock period in seconds
    pub min_lock_seconds: u64,
    /// Annual percentage yield (basis points)
    pub yield_bps: u32,
}

/// Investor position snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestorPosition {
    /// Investor address
    pub investor: String,
    /// Principal amount invested
    pub principal: String,
    /// Effective yield (basis points)
    pub yield_bps: u32,
    /// Lock period end timestamp
    pub lock_until: Option<u64>,
}

/// Funding record for an investor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestorFundingRecord {
    /// Principal amount
    pub principal: String,
    /// Timestamp of investment
    pub funded_at: u64,
    /// Effective yield rate
    pub yield_bps: u32,
}

/// SME collateral commitment (metadata only)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmeCollateralCommitment {
    /// Collateral description
    pub description: String,
    /// Collateral value
    pub value: String,
    /// Timestamp of commitment
    pub committed_at: u64,
}

/// Escrow health check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckEscrowHealth {
    /// Warning type (0 = none)
    pub warning_type: u32,
    /// Funded ratio in basis points
    pub funded_ratio_bps: u32,
    /// Time remaining to maturity in seconds
    pub time_to_maturity_secs: i64,
}

/// Formatted escrow health summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscrowHealth {
    /// Warning label
    pub warning: String,
    /// Funded percentage
    pub funded_percentage: String,
    /// Recommendation text
    pub recommendation: String,
}

/// Escrow snapshot for disaster recovery
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscrowSnapshot {
    /// Schema version
    pub version: u32,
    /// Escrow data
    pub escrow: InvoiceEscrow,
    /// Investor positions
    pub investors: Vec<InvestorPosition>,
    /// Export timestamp
    pub exported_at: u64,
}

/// Initialization parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitParams {
    /// Invoice ID
    pub invoice_id: String,
    /// SME address
    pub sme: String,
    /// Treasury address
    pub treasury: String,
    /// Admin address
    pub admin: String,
    /// Funding token contract
    pub funding_token: String,
    /// Target amount
    pub target_amount: String,
    /// Maturity timestamp
    pub maturity: u64,
}

/// Validation error details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
}
