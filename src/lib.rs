// Cargo.toml dependencies:
// [dependencies]
// wasm-bindgen = "0.2"
// serde = { version = "1.0", features = ["derive"] }
// serde_json = "1.0"
// gloo-storage = "0.3"
// gloo-utils = "0.2"
// web-sys = { version = "0.3", features = ["Window", "Storage"] }

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsValue;
use serde::{Serialize, Deserialize};
use serde_json::Value;
use gloo_storage::{Storage, LocalStorage};
use gloo_utils::format::JsValueSerdeExt;
use web_sys::window;

#[derive(Serialize, Deserialize, Clone)]
pub struct Document {
    pub _id: String,
    pub data: Value,
}

#[wasm_bindgen]
pub struct Store {
    db_name: String,
}

#[wasm_bindgen]
impl Store {
    #[wasm_bindgen(constructor)]
    pub fn new(name: String) -> Store {
        Store { db_name: name }
    }

    #[wasm_bindgen]
    pub fn insert(&self, id: String, doc_json: String) -> Result<(), JsValue> {
        let parsed: Value = serde_json::from_str(&doc_json)
            .map_err(|e| JsValue::from_str(&format!("Parse error: {}", e)))?;
        let doc = Document { _id: id.clone(), data: parsed };
        let encoded = serde_json::to_string(&doc).unwrap();
        LocalStorage::set(&format!("{}_{}", self.db_name, id), encoded)
            .map_err(|e| JsValue::from_str(&format!("Storage error: {:?}", e)))?;
        Ok(())
    }

    #[wasm_bindgen]
    pub fn get(&self, id: String) -> Result<JsValue, JsValue> {
        let key = format!("{}_{}", self.db_name, id);
        let val: String = LocalStorage::get(&key)
            .map_err(|_| JsValue::from_str("Storage read error"))?;
        let doc: Document = serde_json::from_str(&val)
            .map_err(|e| JsValue::from_str(&format!("Deserialization error: {}", e)))?;
        JsValue::from_serde(&doc)
            .map_err(|e| JsValue::from_str(&format!("Serde error: {}", e)))
    }

    #[wasm_bindgen]
    pub fn delete(&self, id: String) {
        let key = format!("{}_{}", self.db_name, id);
        let _ = LocalStorage::delete(&key);
    }

    #[wasm_bindgen]
    pub fn find(&self, field: String, value: String) -> Result<JsValue, JsValue> {
        let storage = window()
            .and_then(|w| w.local_storage().ok())
            .flatten()
            .ok_or_else(|| JsValue::from_str("Unable to access localStorage"))?;
        let length = storage.length()
            .map_err(|e| JsValue::from_str(&format!("Error getting length: {:?}", e)))?;
        let mut result = Vec::new();
        for i in 0..length {
            if let Ok(Some(key)) = storage.key(i) {
                if key.starts_with(&self.db_name) {
                    if let Ok(Some(item)) = storage.get_item(&key) {
                        if let Ok(doc) = serde_json::from_str::<Document>(&item) {
                            if doc.data.get(&field).map(|v| v.to_string()) == Some(value.clone()) {
                                result.push(doc);
                            }
                        }
                    }
                }
            }
        }
        JsValue::from_serde(&result)
            .map_err(|e| JsValue::from_str(&format!("Serde error: {}", e)))
    }
}
