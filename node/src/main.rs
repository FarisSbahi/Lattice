mod block;
mod chain;
mod difficulty;
mod genesis;
mod mempool;
mod p2p;
mod params;
mod pow;
mod redeem;
mod rpc;
mod tx;

use std::{net::SocketAddr, path::PathBuf, sync::Arc};

use anyhow::Result;
use clap::Parser;
use parking_lot::RwLock;

#[derive(Parser)]
#[command(name = "latticed", version, about = "Lattice full node")]
struct Args {
    /// Run in the background
    #[arg(long)]
    daemon: bool,
    /// Where the chain is kept
    #[arg(long, default_value = "~/.lattice")]
    datadir: String,
    /// P2P port
    #[arg(long, default_value_t = params::P2P_PORT)]
    port: u16,
    /// RPC address (local only by default)
    #[arg(long, default_value = "127.0.0.1:9732")]
    rpcbind: SocketAddr,
    /// Extra peers to connect to
    #[arg(long = "addnode")]
    peers: Vec<String>,
    /// Use testnet
    #[arg(long)]
    testnet: bool,
}

pub struct Node {
    pub chain: RwLock<chain::Chain>,
    pub mempool: RwLock<mempool::Mempool>,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().with_target(false).init();
    let args = Args::parse();

    let datadir = PathBuf::from(args.datadir.replace('~', &home()));
    let chain = chain::Chain::open(&datadir.join(if args.testnet { "testnet" } else { "mainnet" }))?;
    tracing::info!("chain loaded at height {} ({})", chain.height(), hex::encode(chain.tip_hash()));

    let node = Arc::new(Node { chain: RwLock::new(chain), mempool: RwLock::new(mempool::Mempool::default()) });

    let port = if args.testnet { params::TESTNET_P2P_PORT } else { args.port };
    let mut seeds: Vec<String> = params::SEEDS.iter().map(|s| format!("{s}:{port}")).collect();
    seeds.extend(args.peers);

    tokio::spawn(p2p::run(node.clone(), port, seeds));
    rpc::serve(node, args.rpcbind).await
}

fn home() -> String {
    std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_else(|_| ".".into())
}
