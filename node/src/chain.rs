use std::{collections::HashMap, path::Path};

use anyhow::{bail, Context, Result};
use num_bigint::BigUint;

use crate::{
    block::{merkle_root, Block, Hash, Header},
    difficulty, genesis,
    params::{block_reward, COINBASE_MATURITY, DIFFICULTY_WINDOW, MAX_BLOCK_SIZE},
    pow, redeem,
    tx::{OutPoint, Output, Transaction},
};

pub struct Utxo {
    pub output: Output,
    pub height: u64,
    pub coinbase: bool,
}

/// The best chain, the UTXO set and the redeem ledger, kept in sled.
pub struct Chain {
    db: sled::Db,
    headers: Vec<Header>,
    utxos: HashMap<OutPoint, Utxo>,
    pub redeemed: redeem::Ledger,
    total_work: BigUint,
}

impl Chain {
    pub fn open(dir: &Path) -> Result<Chain> {
        std::fs::create_dir_all(dir)?;
        let db = sled::open(dir.join("chain")).context("open chain db")?;
        let mut chain = Chain { db, headers: vec![], utxos: HashMap::new(), redeemed: redeem::Ledger::default(), total_work: BigUint::from(0u8) };

        let mut height = 0u64;
        while let Some(raw) = chain.db.get(height.to_be_bytes())? {
            let block: Block = serde_json::from_slice(&raw)?;
            chain.apply(&block, height)?;
            height += 1;
        }
        if chain.headers.is_empty() {
            let g = genesis::block();
            chain.connect(g)?;
        }
        Ok(chain)
    }

    pub fn height(&self) -> u64 {
        self.headers.len() as u64 - 1
    }

    pub fn tip_hash(&self) -> Hash {
        self.headers.last().unwrap().hash()
    }

    pub fn next_bits(&self) -> u32 {
        let from = self.headers.len().saturating_sub(DIFFICULTY_WINDOW as usize);
        difficulty::next_bits(&self.headers[from..])
    }

    pub fn total_work(&self) -> &BigUint {
        &self.total_work
    }

    pub fn header(&self, height: u64) -> Option<&Header> {
        self.headers.get(height as usize)
    }

    pub fn block(&self, height: u64) -> Result<Option<Block>> {
        Ok(match self.db.get(height.to_be_bytes())? {
            Some(raw) => Some(serde_json::from_slice(&raw)?),
            None => None,
        })
    }

    /// Validate a block on top of the tip and store it.
    pub fn connect(&mut self, block: Block) -> Result<()> {
        let height = self.headers.len() as u64;
        self.validate(&block, height)?;
        self.db.insert(height.to_be_bytes(), serde_json::to_vec(&block)?)?;
        self.apply(&block, height)?;
        tracing::info!("block {height} {}", hex::encode(block.hash()));
        Ok(())
    }

    fn validate(&self, block: &Block, height: u64) -> Result<()> {
        let h = &block.header;
        if height == 0 {
            if hex::encode(block.hash()) != genesis::HASH {
                bail!("wrong genesis");
            }
            return Ok(());
        }
        if h.prev != self.tip_hash() {
            bail!("doesn't build on the tip");
        }
        if h.bits != self.next_bits() {
            bail!("wrong difficulty");
        }
        if !pow::check(h) {
            bail!("not enough work");
        }
        if block.size() > MAX_BLOCK_SIZE {
            bail!("block too big");
        }
        let ids: Vec<Hash> = block.txs.iter().map(|t| t.txid()).collect();
        if merkle_root(&ids) != h.merkle_root {
            bail!("bad merkle root");
        }

        let (coinbase, rest) = block.txs.split_first().context("empty block")?;
        if !coinbase.is_coinbase() {
            bail!("first tx must be the coinbase");
        }
        let mut fees = 0u64;
        for tx in rest {
            fees += self.check_tx(tx, height)?;
        }
        let paid: u64 = coinbase.outputs.iter().map(|o| o.value).sum();
        if paid > block_reward(height) + fees {
            bail!("coinbase pays too much");
        }
        Ok(())
    }

    /// Returns the fee. Redeem claims pay no fee and spend from the reserve.
    pub fn check_tx(&self, tx: &Transaction, height: u64) -> Result<u64> {
        if let Some(claim) = &tx.redeem {
            redeem::check_claim(self, tx, claim, height)?;
            return Ok(0);
        }
        tx.verify_signature()?;
        let sender = tx.sender_address()?;
        let mut input = 0u64;
        for op in &tx.inputs {
            let u = self.utxos.get(op).context("missing or spent input")?;
            if u.output.address != sender {
                bail!("input isn't owned by the signer");
            }
            if u.coinbase && height - u.height < COINBASE_MATURITY {
                bail!("coinbase not mature");
            }
            input += u.output.value;
        }
        let output: u64 = tx.outputs.iter().map(|o| o.value).sum();
        input.checked_sub(output).context("spends more than it has")
    }

    fn apply(&mut self, block: &Block, height: u64) -> Result<()> {
        for tx in &block.txs {
            for op in &tx.inputs {
                self.utxos.remove(op);
            }
            if let Some(claim) = &tx.redeem {
                self.redeemed.record(&claim.burn_signature, claim.amount);
            }
            let txid = hex::encode(tx.txid());
            for (i, out) in tx.outputs.iter().enumerate() {
                self.utxos.insert(OutPoint { txid: txid.clone(), vout: i as u32 }, Utxo { output: out.clone(), height, coinbase: tx.is_coinbase() });
            }
        }
        self.total_work += pow::work(block.header.bits);
        self.headers.push(block.header.clone());
        Ok(())
    }

    pub fn balance(&self, address: &str) -> u64 {
        self.utxos.values().filter(|u| u.output.address == address).map(|u| u.output.value).sum()
    }

    pub fn unspent(&self, address: &str) -> Vec<(OutPoint, u64)> {
        self.utxos.iter().filter(|(_, u)| u.output.address == address).map(|(op, u)| (op.clone(), u.output.value)).collect()
    }
}
