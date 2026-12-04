//! Peer to peer: length-prefixed JSON messages over TCP, each starting with the LAT1 magic.

use std::sync::Arc;

use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

use crate::{block::Block, params::{MAGIC, PROTOCOL_VERSION}, tx::Transaction, Node};

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Msg {
    Version { version: u32, height: u64 },
    GetBlocks { from: u64 },
    Block { block: Block },
    Tx { tx: Transaction },
}

pub async fn run(node: Arc<Node>, port: u16, seeds: Vec<String>) {
    for seed in seeds {
        let node = node.clone();
        tokio::spawn(async move {
            match TcpStream::connect(&seed).await {
                Ok(s) => {
                    tracing::info!("connected to {seed}");
                    let _ = handle(node, s).await;
                }
                Err(e) => tracing::debug!("{seed}: {e}"),
            }
        });
    }

    let listener = match TcpListener::bind(("0.0.0.0", port)).await {
        Ok(l) => l,
        Err(e) => return tracing::error!("p2p port {port}: {e}"),
    };
    tracing::info!("p2p listening on {port}");
    while let Ok((s, addr)) = listener.accept().await {
        tracing::info!("peer {addr}");
        tokio::spawn(handle(node.clone(), s));
    }
}

async fn handle(node: Arc<Node>, mut s: TcpStream) -> Result<()> {
    let height = node.chain.read().height();
    send(&mut s, &Msg::Version { version: PROTOCOL_VERSION, height }).await?;

    loop {
        match recv(&mut s).await? {
            Msg::Version { height: theirs, .. } if theirs > height => {
                send(&mut s, &Msg::GetBlocks { from: node.chain.read().height() + 1 }).await?;
            }
            Msg::Version { .. } => {}
            Msg::GetBlocks { from } => {
                let tip = node.chain.read().height();
                for h in from..=tip.min(from + 500) {
                    let block = node.chain.read().block(h)?;
                    if let Some(block) = block {
                        send(&mut s, &Msg::Block { block }).await?;
                    }
                }
            }
            Msg::Block { block } => {
                let ids: Vec<_> = block.txs.iter().map(|t| t.txid()).collect();
                if node.chain.write().connect(block).is_ok() {
                    node.mempool.write().remove(&ids);
                }
            }
            Msg::Tx { tx } => {
                let h = node.chain.read().height() + 1;
                let fee = node.chain.read().check_tx(&tx, h);
                if let Ok(fee) = fee {
                    node.mempool.write().add(tx, fee);
                }
            }
        }
    }
}

async fn send(s: &mut TcpStream, msg: &Msg) -> Result<()> {
    let body = serde_json::to_vec(msg)?;
    s.write_all(&MAGIC).await?;
    s.write_u32_le(body.len() as u32).await?;
    s.write_all(&body).await?;
    Ok(())
}

async fn recv(s: &mut TcpStream) -> Result<Msg> {
    let mut magic = [0u8; 4];
    s.read_exact(&mut magic).await?;
    if magic != MAGIC {
        bail!("wrong network");
    }
    let len = s.read_u32_le().await? as usize;
    if len > 8_000_000 {
        bail!("message too big");
    }
    let mut body = vec![0; len];
    s.read_exact(&mut body).await?;
    Ok(serde_json::from_slice(&body)?)
}

/// lat1 address from an ML-DSA-65 public key (same rule as the wallet).
pub fn address_from_pubkey(pk: &[u8]) -> String {
    let hash = Sha3_256::digest(pk);
    bech32::encode::<bech32::Bech32m>(bech32::Hrp::parse_unchecked("lat"), &hash).expect("32 bytes always encodes")
}
