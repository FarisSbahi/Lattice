//! lattice-cli: send one RPC call to a running latticed and print the result.
//!
//!   lattice-cli getblockcount
//!   lattice-cli getbalance lat1...
//!   lattice-cli getblock 1728

use clap::Parser;
use serde_json::{json, Value};

#[derive(Parser)]
#[command(name = "lattice-cli", version, about = "Talk to a running latticed")]
struct Args {
    #[arg(long, default_value = "http://127.0.0.1:9732")]
    rpc: String,
    method: String,
    params: Vec<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let params: Vec<Value> = args
        .params
        .iter()
        .map(|p| p.parse::<u64>().map(Value::from).unwrap_or_else(|_| Value::from(p.as_str())))
        .collect();
    let body = json!({ "jsonrpc": "2.0", "id": 1, "method": args.method, "params": params });
    let res: Value = reqwest::Client::new().post(&args.rpc).json(&body).send().await?.json().await?;
    if !res["error"].is_null() {
        eprintln!("error: {}", res["error"]["message"]);
        std::process::exit(1);
    }
    println!("{}", serde_json::to_string_pretty(&res["result"])?);
    Ok(())
}
