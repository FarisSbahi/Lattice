mod cpu;
#[cfg(feature = "gpu")]
mod gpu;
mod node;
mod target;

use std::{
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

use anyhow::{bail, Result};
use clap::Parser;

#[derive(Parser)]
#[command(name = "lattice-miner", version, about = "SHA3-256 miner for Lattice")]
struct Args {
    /// Node RPC (host:port)
    #[arg(long, default_value = "127.0.0.1:9732")]
    rpc: String,
    /// lat1 address the block reward pays to
    #[arg(long)]
    address: String,
    /// CPU threads (default: all cores)
    #[arg(long)]
    threads: Option<usize>,
    /// Mine on the graphics card (OpenCL/CUDA build)
    #[arg(long)]
    gpu: bool,
    /// Ask the node for a fresh template this often
    #[arg(long, default_value_t = 15)]
    refresh: u64,
}

fn main() -> Result<()> {
    let args = Args::parse();
    if !args.address.starts_with("lat1") {
        bail!("--address must be a lat1 address");
    }
    let node = node::Node::new(&args.rpc);
    let threads = args.threads.unwrap_or_else(num_cpus::get);
    let hashes = Arc::new(AtomicU64::new(0));

    println!("lattice-miner 0.1.0 · {} · paying {}", if args.gpu { "gpu".to_string() } else { format!("{threads} threads") }, args.address);

    loop {
        let tpl = node.template(&args.address)?;
        let height = tpl["height"].as_u64().unwrap_or(0);
        let header = tpl["block"]["header"].clone();
        let bits = u32::from_str_radix(&format!("{:08x}", header["bits"].as_u64().unwrap_or(0)), 16)?;
        let prefix = target::header_prefix(&header)?;
        let goal = target::from_bits(bits);

        println!("block {height} · bits {bits:08x}");
        let stop = Arc::new(AtomicBool::new(false));
        let started = Instant::now();

        let found = if args.gpu {
            #[cfg(feature = "gpu")]
            {
                gpu::search(&prefix, &goal, &stop, &hashes, Duration::from_secs(args.refresh))?
            }
            #[cfg(not(feature = "gpu"))]
            bail!("this build has no GPU support; build with --features gpu")
        } else {
            cpu::search(&prefix, &goal, threads, &stop, &hashes, Duration::from_secs(args.refresh))
        };

        let secs = started.elapsed().as_secs_f64().max(0.001);
        let rate = hashes.swap(0, Ordering::Relaxed) as f64 / secs;
        println!("  {}", target::format_rate(rate));

        if let Some(nonce) = found {
            let mut block = tpl["block"].clone();
            block["header"]["nonce"] = nonce.into();
            match node.submit(&block) {
                Ok(hash) => println!("  found block {height}: {hash}"),
                Err(e) => println!("  rejected: {e}"),
            }
        }
    }
}
