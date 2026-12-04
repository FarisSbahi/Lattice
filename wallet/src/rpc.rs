use anyhow::{anyhow, Result};
use serde_json::{json, Value};

use crate::tx::Utxo;

/// JSON-RPC client for latticed.
pub struct Client {
    url: String,
    http: reqwest::blocking::Client,
}

impl Client {
    pub fn new(url: &str) -> Self {
        Client { url: url.to_string(), http: reqwest::blocking::Client::new() }
    }

    fn call(&self, method: &str, params: Value) -> Result<Value> {
        let body = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        let res: Value = self.http.post(&self.url).json(&body).send()?.json()?;
        if let Some(err) = res.get("error").filter(|e| !e.is_null()) {
            return Err(anyhow!("node error: {err}"));
        }
        Ok(res["result"].clone())
    }

    pub fn balance(&self, addr: &str) -> Result<u64> {
        Ok(self.call("getbalance", json!([addr]))?.as_u64().unwrap_or(0))
    }

    pub fn unspent(&self, addr: &str) -> Result<Vec<Utxo>> {
        Ok(serde_json::from_value(self.call("listunspent", json!([addr]))?)?)
    }

    pub fn send_raw(&self, hex_tx: &str) -> Result<String> {
        Ok(self.call("sendrawtransaction", json!([hex_tx]))?.as_str().unwrap_or_default().to_string())
    }

    pub fn submit_redeem(&self, claim: Value) -> Result<String> {
        Ok(self.call("submitredeem", json!([claim]))?.as_str().unwrap_or_default().to_string())
    }
}
