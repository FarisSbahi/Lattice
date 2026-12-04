mod address;
mod keys;
mod redeem;
mod rpc;
mod store;
mod tx;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "lattice-wallet", version, about = "Lattice Wallet")]
struct Cli {
    /// Node RPC endpoint
    #[arg(long, default_value = "http://127.0.0.1:9734")]
    rpc: String,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Make a new wallet and print its 24-word recovery phrase
    New,
    /// Restore a wallet from a recovery phrase
    Restore { phrase: String },
    /// Show the wallet's lat1 address
    Address,
    /// Show the confirmed balance
    Balance,
    /// Send LATTICE to a lat1 address
    Send { to: String, amount: String },
    /// Claim your $LATTICE redeem with a Solana burn signature
    Redeem { burn_sig: String },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let node = rpc::Client::new(&cli.rpc);

    match cli.cmd {
        Cmd::New => {
            let (phrase, wallet) = keys::Wallet::generate()?;
            store::save(&wallet)?;
            println!("Write these 24 words down. They are the only way back into this wallet.\n");
            println!("{phrase}\n");
            println!("address: {}", wallet.address());
        }
        Cmd::Restore { phrase } => {
            let wallet = keys::Wallet::from_phrase(&phrase)?;
            store::save(&wallet)?;
            println!("restored {}", wallet.address());
        }
        Cmd::Address => println!("{}", store::load()?.address()),
        Cmd::Balance => {
            let w = store::load()?;
            let bal = node.balance(&w.address())?;
            println!("{} LATTICE", tx::format_amount(bal));
        }
        Cmd::Send { to, amount } => {
            let w = store::load()?;
            address::validate(&to)?;
            let value = tx::parse_amount(&amount)?;
            let utxos = node.unspent(&w.address())?;
            let signed = tx::build_and_sign(&w, &utxos, &to, value, tx::DEFAULT_FEE)?;
            let txid = node.send_raw(&signed)?;
            println!("sent {} LATTICE to {to}\ntxid {txid}", tx::format_amount(value));
        }
        Cmd::Redeem { burn_sig } => {
            let w = store::load()?;
            let txid = redeem::claim(&node, &w, &burn_sig)?;
            println!("redeem claim sent\ntxid {txid}");
        }
    }
    Ok(())
}
