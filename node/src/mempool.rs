use std::collections::HashMap;

use crate::{block::Hash, tx::Transaction};

/// Transactions waiting for a block, highest fee per byte first.
#[derive(Default)]
pub struct Mempool {
    txs: HashMap<Hash, (Transaction, u64)>,
}

impl Mempool {
    pub fn add(&mut self, tx: Transaction, fee: u64) -> Hash {
        let id = tx.txid();
        self.txs.insert(id, (tx, fee));
        id
    }

    pub fn remove(&mut self, ids: &[Hash]) {
        for id in ids {
            self.txs.remove(id);
        }
    }

    pub fn len(&self) -> usize {
        self.txs.len()
    }

    /// Pick transactions for a block template until `max_bytes` is used.
    pub fn select(&self, max_bytes: usize) -> (Vec<Transaction>, u64) {
        let mut all: Vec<_> = self.txs.values().collect();
        all.sort_by_key(|(tx, fee)| std::cmp::Reverse(fee * 1000 / size(tx).max(1) as u64));
        let (mut picked, mut used, mut fees) = (vec![], 0, 0);
        for (tx, fee) in all {
            let s = size(tx);
            if used + s > max_bytes {
                continue;
            }
            used += s;
            fees += fee;
            picked.push(tx.clone());
        }
        (picked, fees)
    }
}

fn size(tx: &Transaction) -> usize {
    serde_json::to_vec(tx).map(|v| v.len()).unwrap_or(0)
}
