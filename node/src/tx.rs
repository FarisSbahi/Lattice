use anyhow::{bail, Result};
use ml_dsa::{EncodedVerifyingKey, MlDsa65, Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};

use crate::block::Hash;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct OutPoint {
    pub txid: String,
    pub vout: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Output {
    pub address: String,
    pub value: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RedeemClaim {
    pub burn_signature: String,
    pub amount: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transaction {
    pub version: u32,
    pub inputs: Vec<OutPoint>,
    pub outputs: Vec<Output>,
    /// ML-DSA-65 public key, hex. Sent once per address in a transaction.
    pub pubkey: String,
    /// ML-DSA-65 signature over the transaction with this field empty, hex (~3.3 KB).
    pub signature: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redeem: Option<RedeemClaim>,
}

impl Transaction {
    pub fn txid(&self) -> Hash {
        Sha3_256::digest(serde_json::to_vec(self).unwrap()).into()
    }

    pub fn is_coinbase(&self) -> bool {
        self.inputs.is_empty() && self.redeem.is_none()
    }

    fn sighash(&self) -> Hash {
        let mut unsigned = self.clone();
        unsigned.signature.clear();
        Sha3_256::digest(serde_json::to_vec(&unsigned).unwrap()).into()
    }

    /// Check the ML-DSA-65 signature against the attached public key.
    pub fn verify_signature(&self) -> Result<()> {
        use ml_dsa::signature::Verifier;
        let pk_bytes = hex::decode(&self.pubkey)?;
        let enc = EncodedVerifyingKey::<MlDsa65>::try_from(pk_bytes.as_slice())?;
        let pk = VerifyingKey::<MlDsa65>::decode(&enc);
        let sig_bytes = hex::decode(&self.signature)?;
        let Some(sig) = Signature::<MlDsa65>::decode(sig_bytes.as_slice().try_into()?) else {
            bail!("malformed signature");
        };
        pk.verify(&self.sighash(), &sig).map_err(|_| anyhow::anyhow!("bad signature"))
    }

    pub fn sender_address(&self) -> Result<String> {
        let pk = hex::decode(&self.pubkey)?;
        Ok(crate::p2p::address_from_pubkey(&pk))
    }
}
