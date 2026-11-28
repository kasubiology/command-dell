//! WASM bindings for browser usage

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
use crate::{EscrowClient, EscrowClientConfig, InitParams, InvoiceEscrow, CheckEscrowHealth};

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct WasmEscrowClient {
    inner: EscrowClient,
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl WasmEscrowClient {
    #[wasm_bindgen(constructor)]
    pub fn new(rpc_url: String, network_passphrase: String, contract_id: Option<String>) -> Result<WasmEscrowClient, JsValue> {
        let config = EscrowClientConfig {
            rpc_url,
            network_passphrase,
            contract_id,
        };

        let client = EscrowClient::new(config)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        Ok(WasmEscrowClient { inner: client })
    }

    #[wasm_bindgen(js_name = setContractId)]
    pub fn set_contract_id(&mut self, contract_id: String) -> Result<(), JsValue> {
        self.inner
            .set_contract_id(contract_id)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen(js_name = getEscrow)]
    pub async fn get_escrow(&self) -> Result<JsValue, JsValue> {
        let escrow = self.inner.get_escrow().await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        serde_wasm_bindgen::to_value(&escrow)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen(js_name = checkHealth)]
    pub async fn check_health(&self) -> Result<JsValue, JsValue> {
        let health = self.inner.check_escrow_health().await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        serde_wasm_bindgen::to_value(&health)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen(js_name = fund)]
    pub async fn fund(&self, investor: String, amount: String) -> Result<(), JsValue> {
        self.inner
            .fund(&investor, &amount)
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen(js_name = getVersion)]
    pub async fn get_version(&self) -> Result<u32, JsValue> {
        self.inner
            .get_version()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }
}

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_name = isValidContractId)]
pub fn is_valid_contract_id(contract_id: &str) -> bool {
    EscrowClient::is_valid_contract_id(contract_id)
}
