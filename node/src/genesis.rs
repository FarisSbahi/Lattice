use crate::{
    block::{merkle_root, Block, Header},
    params::{INITIAL_REWARD, POW_LIMIT_BITS, REDEEM_RESERVE},
    tx::{Output, Transaction},
};

pub const MESSAGE: &str = "Lattice 01/Dec/2026 Signatures that outlive Shor";
pub const TIME: u64 = 1_764_604_800; // 2026-12-01 16:00:00 UTC
pub const NONCE: u64 = 2_083_236_893;
pub const HASH: &str = "00000005e0953b843962b04a9e0e6e8aea89356853900563234a7f8bbb656df0";

/// Output 0 of the genesis coinbase is the redeem reserve. It has no key: only redeem claims spend it.
pub const RESERVE_SCRIPT: &str = "redeem-reserve";

pub fn block() -> Block {
    let coinbase = Transaction {
        version: 1,
        inputs: vec![],
        outputs: vec![
            Output { address: RESERVE_SCRIPT.into(), value: REDEEM_RESERVE },
            // the first block reward is unspendable, like Bitcoin's
            Output { address: "unspendable".into(), value: INITIAL_REWARD },
        ],
        pubkey: String::new(),
        signature: String::new(),
        memo: Some(MESSAGE.into()),
        redeem: None,
    };
    let header = Header {
        version: 1,
        prev: [0; 32],
        merkle_root: merkle_root(&[coinbase.txid()]),
        time: TIME,
        bits: POW_LIMIT_BITS,
        nonce: NONCE,
    };
    Block { header, txs: vec![coinbase] }
}
