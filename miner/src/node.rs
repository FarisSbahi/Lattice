use anyhow::{anyhow, Result};
use serde_json::{json, Value};

/// The two calls a miner needs: getblocktemplate and submitblock.
pub struct Node {
    url: String,
    http: reqwest::blocking::Client,
}

impl Node {
    pub fn new(rpc: &str) -> Self {
        let url = if rpc.starts_with("http") { rpc.to_string() } else { format!("http://{rpc}") };
        Node { url, http: reqwest::blocking::Client::new() }
    }

    fn call(&self, method: &str, params: Value) -> Result<Value> {
        let res: Value = self.http.post(&self.url).json(&json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })).send()?.json()?;
        if !res["error"].is_null() {
            return Err(anyhow!("{}", res["error"]["message"]));
        }
        Ok(res["result"].clone())
    }

    pub fn template(&self, pay_to: &str) -> Result<Value> {
        self.call("getblocktemplate", json!([pay_to]))
    }

    pub fn submit(&self, block: &Value) -> Result<String> {
        Ok(self.call("submitblock", json!([block]))?.as_str().unwrap_or_default().to_string())
    }
}
