use anyhow::{anyhow, Result};
use bip39::{Language, Mnemonic};
use ml_dsa::{KeyGen, MlDsa65, SigningKey, VerifyingKey};
use sha3::{Digest, Sha3_256};
use zeroize::Zeroize;

use crate::address;

/// A Lattice wallet: one ML-DSA-65 key pair derived from a 24-word phrase.
pub struct Wallet {
    pub seed: [u8; 32],
    pub signing: SigningKey<MlDsa65>,
    pub verifying: VerifyingKey<MlDsa65>,
}

impl Wallet {
    pub fn generate() -> Result<(String, Wallet)> {
        let mnemonic = Mnemonic::generate_in(Language::English, 24)?;
        let wallet = Self::from_mnemonic(&mnemonic)?;
        Ok((mnemonic.to_string(), wallet))
    }

    pub fn from_phrase(phrase: &str) -> Result<Wallet> {
        let mnemonic = Mnemonic::parse_in(Language::English, phrase.trim())
            .map_err(|e| anyhow!("bad recovery phrase: {e}"))?;
        Self::from_mnemonic(&mnemonic)
    }

    pub fn from_seed(seed: [u8; 32]) -> Wallet {
        let kp = MlDsa65::key_gen_internal(&seed.into());
        Wallet { seed, signing: kp.signing_key().clone(), verifying: kp.verifying_key().clone() }
    }

    fn from_mnemonic(m: &Mnemonic) -> Result<Wallet> {
        let mut full = m.to_seed("lattice");
        let mut h = Sha3_256::new();
        h.update(b"lattice/ml-dsa-65/0");
        h.update(full);
        let seed: [u8; 32] = h.finalize().into();
        full.zeroize();
        Ok(Self::from_seed(seed))
    }

    pub fn address(&self) -> String {
        address::from_pubkey(self.verifying.encode().as_slice())
    }

    pub fn sign(&self, msg: &[u8]) -> Vec<u8> {
        use ml_dsa::signature::Signer;
        self.signing.sign(msg).encode().to_vec()
    }
}

impl Drop for Wallet {
    fn drop(&mut self) {
        self.seed.zeroize();
    }
}
