use anyhow::{bail, Result};
use serde_json::json;
use sha3::{Digest, Sha3_256};

use crate::{keys::Wallet, rpc::Client};

/// Claim LATTICE 1:1 for $LATTICE burned on Solana.
/// The node checks the burn on Solana and pays it from the genesis redeem reserve.
pub fn claim(node: &Client, w: &Wallet, burn_sig: &str) -> Result<String> {
    let sig = burn_sig.trim();
    if sig.len() < 64 || sig.len() > 90 || !sig.chars().all(|c| c.is_ascii_alphanumeric()) {
        bail!("that doesn't look like a Solana transaction signature");
    }

    let address = w.address();
    let msg = Sha3_256::digest(format!("lattice-redeem:{sig}:{address}").as_bytes());
    let claim = json!({
        "burn_signature": sig,
        "address": address,
        "pubkey": hex::encode(w.verifying.encode()),
        "signature": hex::encode(w.sign(&msg)),
    });
    node.submit_redeem(claim)
}
