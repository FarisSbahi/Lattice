use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};

use crate::keys::Wallet;

/// 1 LATTICE = 100,000,000 base units.
pub const COIN: u64 = 100_000_000;
pub const DEFAULT_FEE: u64 = 10_000;

#[derive(Deserialize, Clone)]
pub struct Utxo {
    pub txid: String,
    pub vout: u32,
    pub value: u64,
}

#[derive(Serialize)]
struct Input {
    txid: String,
    vout: u32,
}

#[derive(Serialize)]
struct Output {
    address: String,
    value: u64,
}

#[derive(Serialize)]
struct Tx {
    version: u32,
    inputs: Vec<Input>,
    outputs: Vec<Output>,
    pubkey: String,
    signature: String,
}

pub fn build_and_sign(w: &Wallet, utxos: &[Utxo], to: &str, value: u64, fee: u64) -> Result<String> {
    let need = value + fee;
    let mut picked = Vec::new();
    let mut total = 0u64;
    for u in utxos {
        if total >= need {
            break;
        }
        total += u.value;
        picked.push(u.clone());
    }
    if total < need {
        bail!("not enough LATTICE: have {}, need {}", format_amount(total), format_amount(need));
    }

    let mut outputs = vec![Output { address: to.to_string(), value }];
    let change = total - need;
    if change > 0 {
        outputs.push(Output { address: w.address(), value: change });
    }
    let inputs = picked.iter().map(|u| Input { txid: u.txid.clone(), vout: u.vout }).collect();

    let mut tx = Tx { version: 1, inputs, outputs, pubkey: hex::encode(w.verifying.encode()), signature: String::new() };
    let digest = Sha3_256::digest(serde_json::to_vec(&tx)?);
    tx.signature = hex::encode(w.sign(&digest));
    Ok(hex::encode(serde_json::to_vec(&tx)?))
}

pub fn parse_amount(s: &str) -> Result<u64> {
    let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
    if frac.len() > 8 {
        bail!("at most 8 decimals");
    }
    let whole: u64 = whole.parse()?;
    let frac: u64 = format!("{frac:0<8}").parse()?;
    Ok(whole * COIN + frac)
}

pub fn format_amount(v: u64) -> String {
    format!("{}.{:08}", v / COIN, v % COIN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts_round_trip() {
        assert_eq!(parse_amount("1.5").unwrap(), 150_000_000);
        assert_eq!(format_amount(150_000_000), "1.50000000");
    }
}
