use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};

use crate::tx::Transaction;

pub type Hash = [u8; 32];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Header {
    pub version: u32,
    pub prev: Hash,
    pub merkle_root: Hash,
    pub time: u64,
    pub bits: u32,
    pub nonce: u64,
}

impl Header {
    /// 88 bytes, little endian, in field order.
    pub fn bytes(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(88);
        b.extend_from_slice(&self.version.to_le_bytes());
        b.extend_from_slice(&self.prev);
        b.extend_from_slice(&self.merkle_root);
        b.extend_from_slice(&self.time.to_le_bytes());
        b.extend_from_slice(&self.bits.to_le_bytes());
        b.extend_from_slice(&self.nonce.to_le_bytes());
        b
    }

    pub fn hash(&self) -> Hash {
        Sha3_256::digest(self.bytes()).into()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Block {
    pub header: Header,
    pub txs: Vec<Transaction>,
}

impl Block {
    pub fn hash(&self) -> Hash {
        self.header.hash()
    }

    pub fn size(&self) -> usize {
        serde_json::to_vec(self).map(|v| v.len()).unwrap_or(usize::MAX)
    }
}

/// Binary merkle tree of SHA3-256 txids. An odd node is paired with itself.
pub fn merkle_root(txids: &[Hash]) -> Hash {
    if txids.is_empty() {
        return [0; 32];
    }
    let mut level = txids.to_vec();
    while level.len() > 1 {
        level = level
            .chunks(2)
            .map(|pair| {
                let mut h = Sha3_256::new();
                h.update(pair[0]);
                h.update(pair.get(1).unwrap_or(&pair[0]));
                h.finalize().into()
            })
            .collect();
    }
    level[0]
}
