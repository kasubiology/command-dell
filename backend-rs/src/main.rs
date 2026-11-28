// Command-dell Backend (Rust)
// Indexer and HTTP API for Soroban escrow contracts

use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::{IntoResponse, Json},
    routing::get,
    Router,
};
use serde::{Deserialize, Serialize};
use std::{net::SocketAddr, sync::Arc};
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing::{error, info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod soroban;
mod types;

use types::*;

#[derive(Clone)]
struct AppState {
    rpc_url: String,
    network_passphrase: String,
    entrypoints: Vec<String>,
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "command_dell_backend=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    // Load environment variables
    dotenvy::dotenv().ok();

    let rpc_url = std::env::var("SOROBAN_RPC_URL")
        .unwrap_or_else(|_| "https://soroban-testnet.stellar.org".to_string());
    let network_passphrase = std::env::var("SOROBAN_NETWORK_PASSPHRASE")
        .unwrap_or_else(|_| "Test SDF Network ; September 2015".to_string());

    // Load entrypoints from spec
    let entrypoints = load_entrypoints().await;

    let state = Arc::new(AppState {
        rpc_url,
        network_passphrase,
        entrypoints,
    });

    // Configure CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(vec![header::CONTENT_TYPE]);

    // Build router
    let app = Router::new()
        .route("/api/health", get(health_handler))
        .route("/api/contract-summary", get(contract_summary_handler))
        .route(
            "/api/contracts/:contract_id/summary",
            get(escrow_summary_handler),
        )
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state);

    // Bind to address
    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "8000".to_string())
        .parse::<u16>()
        .expect("PORT must be a valid u16");

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    info!("Backend listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn load_entrypoints() -> Vec<String> {
    // Load from spec.json in sdk-ts directory
    let spec_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("sdk-ts")
        .join("spec.json");

    if let Ok(spec_content) = tokio::fs::read_to_string(&spec_path).await {
        if let Ok(spec) = serde_json::from_str::<ContractSpec>(&spec_content) {
            return spec
                .entrypoints
                .into_iter()
                .map(|e| e.name)
                .collect();
        }
    }

    // Fallback
    vec![
        "init".to_string(),
        "fund".to_string(),
        "settle".to_string(),
        "withdraw".to_string(),
    ]
}

// Health check endpoint
async fn health_handler() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        service: "Command-dell-backend".to_string(),
        contracts: vec!["escrow".to_string()],
    })
}

// Contract summary endpoint
async fn contract_summary_handler(State(state): State<Arc<AppState>>) -> Json<ContractSummary> {
    Json(ContractSummary {
        name: "Command-dell Escrow Contracts".to_string(),
        description: "Soroban smart contracts for invoice liquidity on Stellar.".to_string(),
        entrypoints: state.entrypoints.clone(),
    })
}

// Escrow summary endpoint
async fn escrow_summary_handler(
    State(state): State<Arc<AppState>>,
    Path(contract_id): Path<String>,
) -> Result<Json<EscrowSummaryResponse>, AppError> {
    // Validate contract ID
    if !is_valid_contract_id(&contract_id) {
        warn!(contract_id = %contract_id, "Invalid contract ID format");
        return Err(AppError::InvalidContractId);
    }

    // Query Soroban RPC
    match soroban::read_escrow_summary(
        &state.rpc_url,
        &state.network_passphrase,
        &contract_id,
    )
    .await
    {
        Ok(summary) => {
            info!(contract_id = %contract_id, "Successfully retrieved escrow summary");
            Ok(Json(EscrowSummaryResponse {
                contract_id,
                summary,
            }))
        }
        Err(e) if e.is_not_found() => {
            warn!(contract_id = %contract_id, "Contract not found");
            Err(AppError::ContractNotFound)
        }
        Err(e) => {
            error!(contract_id = %contract_id, error = %e, "Soroban RPC request failed");
            Err(AppError::SorobanRpcError)
        }
    }
}

fn is_valid_contract_id(contract_id: &str) -> bool {
    // Basic format check: starts with 'C' and is 56 characters
    if !contract_id.starts_with('C') || contract_id.len() != 56 {
        return false;
    }

    // Validate using stellar-strkey
    stellar_strkey::Contract::from_string(contract_id).is_ok()
}

// Error handling
#[derive(Debug)]
enum AppError {
    InvalidContractId,
    ContractNotFound,
    SorobanRpcError,
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            AppError::InvalidContractId => (StatusCode::BAD_REQUEST, "invalid contract ID"),
            AppError::ContractNotFound => (StatusCode::NOT_FOUND, "contract not found"),
            AppError::SorobanRpcError => {
                (StatusCode::BAD_GATEWAY, "Soroban RPC request failed")
            }
        };

        let body = Json(ErrorResponse {
            error: message.to_string(),
        });

        (status, body).into_response()
    }
}

#[derive(Deserialize)]
struct ContractSpec {
    entrypoints: Vec<Entrypoint>,
}

#[derive(Deserialize)]
struct Entrypoint {
    name: String,
}
