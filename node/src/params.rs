//! Consensus constants. Changing any of these is a hard fork and needs a LIP.

/// 1 LATTICE = 100,000,000 base units.
pub const COIN: u64 = 100_000_000;

/// Target time between blocks: 2.5 minutes.
pub const TARGET_SPACING: u64 = 150;

/// Starting block reward and halving interval.
pub const INITIAL_REWARD: u64 = 50 * COIN;
pub const HALVING_INTERVAL: u64 = 840_000;

/// Mined coins can be spent after this many confirmations.
pub const COINBASE_MATURITY: u64 = 100;

/// Coins set aside in genesis for the 1:1 $LATTICE redeem.
pub const REDEEM_RESERVE: u64 = 1_000_000_000 * COIN;
/// Claims stay open this many blocks (about five years).
pub const REDEEM_WINDOW: u64 = 1_051_200;

/// Blocks are sized for ~3.3 KB ML-DSA-65 signatures.
pub const MAX_BLOCK_SIZE: usize = 4_000_000;

/// Difficulty is retargeted every block over this many past blocks.
pub const DIFFICULTY_WINDOW: u64 = 72;

pub const MAGIC: [u8; 4] = *b"LAT1";
pub const PROTOCOL_VERSION: u32 = 70001;
pub const P2P_PORT: u16 = 9733;
pub const TESTNET_P2P_PORT: u16 = 19733;
pub const SEEDS: &[&str] = &["seed1.latticechain.org", "seed2.latticechain.org"];

/// Easiest allowed target (bits 1e0fffff).
pub const POW_LIMIT_BITS: u32 = 0x1e0f_ffff;

pub fn block_reward(height: u64) -> u64 {
    let halvings = height / HALVING_INTERVAL;
    if halvings >= 64 {
        return 0;
    }
    INITIAL_REWARD >> halvings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mined_supply_is_84m() {
        let total: u64 = (0..64).map(|e| block_reward(e * HALVING_INTERVAL) * HALVING_INTERVAL).sum();
        assert!(total <= 84_000_000 * COIN);
        assert!(total > 83_999_990 * COIN);
    }
}
