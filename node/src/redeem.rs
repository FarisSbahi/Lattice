//! The 1:1 redeem. A holder burns $LATTICE on Solana with a memo naming their lat1 address, then sends
//! a claim here. The node looks the burn up on Solana and, if it's final and unclaimed, pays the
//! same amount from the genesis reserve.

use std::collections::HashMap;

use anyhow::{bail, Context, Result};
use serde_json::{json, Value};

use crate::{
    chain::Chain,
    params::{REDEEM_RESERVE, REDEEM_WINDOW},
    tx::{RedeemClaim, Transaction},
};

pub const SOLANA_RPC: &str = "https://api.mainnet-beta.solana.com";
/// $LATTICE has 6 decimals on Solana, LATTICE has 8 here.
const DECIMALS_SCALE: u64 = 100;

#[derive(Default)]
pub struct Ledger {
    claimed: HashMap<String, u64>,
    pub total: u64,
}

impl Ledger {
    pub fn record(&mut self, burn: &str, amount: u64) {
        self.claimed.insert(burn.to_string(), amount);
        self.total += amount;
    }

    pub fn is_claimed(&self, burn: &str) -> bool {
        self.claimed.contains_key(burn)
    }
}

pub fn check_claim(chain: &Chain, tx: &Transaction, claim: &RedeemClaim, height: u64) -> Result<()> {
    if height > REDEEM_WINDOW {
        bail!("the redeem window has closed");
    }
    if chain.redeemed.is_claimed(&claim.burn_signature) {
        bail!("this burn was already claimed");
    }
    if chain.redeemed.total + claim.amount > REDEEM_RESERVE {
        bail!("reserve exhausted");
    }
    tx.verify_signature()?;
    let to = tx.sender_address()?;
    if tx.outputs.len() != 1 || tx.outputs[0].address != to || tx.outputs[0].value != claim.amount {
        bail!("a claim pays exactly the burned amount to the claimer");
    }
    Ok(())
}

/// Fetch a burn from Solana and check it names `address`. Returns the amount in LATTICE base units.
pub async fn lookup_burn(signature: &str, address: &str) -> Result<u64> {
    let body = json!({
        "jsonrpc": "2.0", "id": 1, "method": "getTransaction",
        "params": [signature, { "encoding": "jsonParsed", "commitment": "finalized", "maxSupportedTransactionVersion": 0 }]
    });
    let res: Value = reqwest::Client::new().post(SOLANA_RPC).json(&body).send().await?.json().await?;
    let ixs = res["result"]["transaction"]["message"]["instructions"].as_array().context("burn not found or not final")?;

    let mut amount = None;
    let mut memo_ok = false;
    for ix in ixs {
        match ix["program"].as_str() {
            Some("spl-token") if ix["parsed"]["type"] == "burnChecked" || ix["parsed"]["type"] == "burn" => {
                let raw = ix["parsed"]["info"]["tokenAmount"]["amount"].as_str().or(ix["parsed"]["info"]["amount"].as_str());
                amount = raw.and_then(|a| a.parse::<u64>().ok());
            }
            Some("spl-memo") => memo_ok = ix["parsed"].as_str() == Some(&format!("lattice:{address}")),
            _ => {}
        }
    }
    if !memo_ok {
        bail!("burn memo doesn't name {address}");
    }
    Ok(amount.context("no burn in that transaction")? * DECIMALS_SCALE)
}
