use std::collections::HashMap;
use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_wasm_bindgen::{from_value, to_value};

#[wasm_bindgen]
#[derive(Default)]
pub struct DocStore {
    data: HashMap<u32, Value>,
    next_id: u32,
}

#[wasm_bindgen]
impl DocStore {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        DocStore::default()
    }

    pub fn insert_one(&mut self, document: JsValue) -> Result<u32, JsValue> {
        let value: Value = from_value(document).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let id = self.next_id;
        self.data.insert(id, value);
        self.next_id += 1;
        Ok(id)
    }

    pub fn insert_many(&mut self, documents: JsValue) -> Result<Vec<u32>, JsValue> {
        let values: Vec<Value> = from_value(documents).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let mut ids = Vec::new();
        for value in values {
            let id = self.next_id;
            self.data.insert(id, value);
            self.next_id += 1;
            ids.push(id);
        }
        Ok(ids)
    }

    pub fn get_one(&self, id: u32) -> Result<JsValue, JsValue> {
        self.data.get(&id)
            .ok_or_else(|| JsValue::from_str("Document not found"))
            .and_then(|v| to_value(v).map_err(|e| JsValue::from_str(&e.to_string())))
    }

    pub fn get_all(&self) -> Result<JsValue, JsValue> {
        let values: Vec<&Value> = self.data.values().collect();
        to_value(&values).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    pub fn search(&self, query: JsValue) -> Result<JsValue, JsValue> {
        let query: Value = from_value(query).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let query_map = query.as_object().ok_or_else(|| JsValue::from_str("Query must be an object"))?;

        let results: Vec<&Value> = self.data.values()
            .filter(|doc| {
                if let Some(doc_obj) = doc.as_object() {
                    query_map.iter().all(|(k, v)| doc_obj.get(k) == Some(v))
                } else {
                    false
                }
            })
            .collect();

        to_value(&results).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    pub fn update(&mut self, id: u32, update: JsValue) -> Result<(), JsValue> {
        let update: Value = from_value(update).map_err(|e| JsValue::from_str(&e.to_string()))?;
        self.data.get_mut(&id)
            .ok_or_else(|| JsValue::from_str("Document not found"))?
            .as_object_mut()
            .ok_or_else(|| JsValue::from_str("Document is not an object"))?
            .extend(update.as_object().ok_or_else(|| JsValue::from_str("Update must be an object"))?.clone());
        Ok(())
    }

    pub fn delete_one(&mut self, id: u32) -> Result<(), JsValue> {
        self.data.remove(&id)
            .map(|_| ())
            .ok_or_else(|| JsValue::from_str("Document not found"))
    }

    pub fn export(&self) -> Result<JsValue, JsValue> {
        let export = Export {
            next_id: self.next_id,
            data: self.data.iter().map(|(k, v)| (*k, v.clone())).collect(),
        };
        to_value(&export).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen(js_name = import)]
    pub fn import_js(exported: JsValue) -> Result<DocStore, JsValue> {
        let export: Export = from_value(exported).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let mut data = HashMap::new();
        for (id, value) in export.data {
            data.insert(id, value);
        }
        Ok(DocStore {
            data,
            next_id: export.next_id,
        })
    }
}

#[derive(Serialize, Deserialize)]
struct Export {
    next_id: u32,
    data: Vec<(u32, Value)>,
}
