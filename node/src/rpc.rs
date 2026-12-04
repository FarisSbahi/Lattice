//! JSON-RPC for wallets, miners and lattice-cli. Bound to 127.0.0.1:9732 unless you change rpcbind.

use std::{net::SocketAddr, sync::Arc};

use anyhow::{anyhow, Result};
use axum::{extract::State, routing::post, Json, Router};
use serde_json::{json, Value};

use crate::{
    block::{merkle_root, Block, Header},
    params::{block_reward, MAX_BLOCK_SIZE},
    redeem,
    tx::{Output, RedeemClaim, Transaction},
    Node,
};

pub async fn serve(node: Arc<Node>, addr: SocketAddr) -> Result<()> {
    let app = Router::new().route("/", post(handle)).with_state(node);
    tracing::info!("rpc listening on {addr}");
    axum::serve(tokio::net::TcpListener::bind(addr).await?, app).await?;
    Ok(())
}

async fn handle(State(node): State<Arc<Node>>, Json(req): Json<Value>) -> Json<Value> {
    let id = req["id"].clone();
    let params = req["params"].as_array().cloned().unwrap_or_default();
    let out = match req["method"].as_str().unwrap_or("") {
        "getblockcount" => Ok(json!(node.chain.read().height())),
        "getbestblockhash" => Ok(json!(hex::encode(node.chain.read().tip_hash()))),
        "getblock" => get_block(&node, &params),
        "getbalance" => Ok(json!(node.chain.read().balance(str_param(&params, 0)))),
        "listunspent" => Ok(json!(node
            .chain
            .read()
            .unspent(str_param(&params, 0))
            .into_iter()
            .map(|(op, value)| json!({ "txid": op.txid, "vout": op.vout, "value": value }))
            .collect::<Vec<_>>())),
        "sendrawtransaction" => send_raw(&node, &params),
        "submitredeem" => submit_redeem(&node, &params).await,
        "getblocktemplate" => template(&node, &params),
        "submitblock" => submit_block(&node, &params),
        "getmininginfo" => {
            let c = node.chain.read();
            Ok(json!({ "blocks": c.height(), "bits": format!("{:08x}", c.next_bits()), "redeemed": c.redeemed.total, "mempool": node.mempool.read().len() }))
        }
        m => Err(anyhow!("unknown method {m}")),
    };
    Json(match out {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result, "error": null }),
        Err(e) => json!({ "jsonrpc": "2.0", "id": id, "result": null, "error": { "code": -1, "message": e.to_string() } }),
    })
}

fn str_param(p: &[Value], i: usize) -> &str {
    p.get(i).and_then(|v| v.as_str()).unwrap_or("")
}

fn get_block(node: &Node, p: &[Value]) -> Result<Value> {
    let h = p.first().and_then(|v| v.as_u64()).ok_or(anyhow!("height required"))?;
    Ok(serde_json::to_value(node.chain.read().block(h)?)?)
}

fn send_raw(node: &Node, p: &[Value]) -> Result<Value> {
    let tx: Transaction = serde_json::from_slice(&hex::decode(str_param(p, 0))?)?;
    let h = node.chain.read().height() + 1;
    let fee = node.chain.read().check_tx(&tx, h)?;
    Ok(json!(hex::encode(node.mempool.write().add(tx, fee))))
}

async fn submit_redeem(node: &Node, p: &[Value]) -> Result<Value> {
    let c = p.first().ok_or(anyhow!("claim required"))?;
    let burn = c["burn_signature"].as_str().unwrap_or_default().to_string();
    let address = c["address"].as_str().unwrap_or_default().to_string();
    let amount = redeem::lookup_burn(&burn, &address).await?;

    let tx = Transaction {
        version: 1,
        inputs: vec![],
        outputs: vec![Output { address, value: amount }],
        pubkey: c["pubkey"].as_str().unwrap_or_default().into(),
        signature: c["signature"].as_str().unwrap_or_default().into(),
        memo: None,
        redeem: Some(RedeemClaim { burn_signature: burn, amount }),
    };
    let h = node.chain.read().height() + 1;
    node.chain.read().check_tx(&tx, h)?;
    Ok(json!(hex::encode(node.mempool.write().add(tx, 0))))
}

fn template(node: &Node, p: &[Value]) -> Result<Value> {
    let pay_to = str_param(p, 0);
    if !pay_to.starts_with("lat1") {
        return Err(anyhow!("give a lat1 address to pay the reward to"));
    }
    let chain = node.chain.read();
    let height = chain.height() + 1;
    let (txs, fees) = node.mempool.read().select(MAX_BLOCK_SIZE - 10_000);
    let coinbase = Transaction {
        version: 1,
        inputs: vec![],
        outputs: vec![Output { address: pay_to.into(), value: block_reward(height) + fees }],
        pubkey: String::new(),
        signature: String::new(),
        memo: Some(format!("height {height}")),
        redeem: None,
    };
    let mut all = vec![coinbase];
    all.extend(txs);
    let ids: Vec<_> = all.iter().map(|t| t.txid()).collect();
    let header = Header {
        version: 1,
        prev: chain.tip_hash(),
        merkle_root: merkle_root(&ids),
        time: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs(),
        bits: chain.next_bits(),
        nonce: 0,
    };
    Ok(json!({ "height": height, "block": Block { header, txs: all } }))
}

fn submit_block(node: &Node, p: &[Value]) -> Result<Value> {
    let block: Block = serde_json::from_value(p.first().cloned().ok_or(anyhow!("block required"))?)?;
    let ids: Vec<_> = block.txs.iter().map(|t| t.txid()).collect();
    let hash = hex::encode(block.hash());
    node.chain.write().connect(block)?;
    node.mempool.write().remove(&ids);
    Ok(json!(hash))
}
