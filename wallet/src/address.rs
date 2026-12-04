use anyhow::{bail, Result};
use bech32::{Bech32m, Hrp};
use sha3::{Digest, Sha3_256};

const HRP: &str = "lat";

/// lat1 address = bech32m("lat", sha3-256(ml-dsa-65 public key)).
pub fn from_pubkey(pubkey: &[u8]) -> String {
    let hash = Sha3_256::digest(pubkey);
    bech32::encode::<Bech32m>(Hrp::parse_unchecked(HRP), &hash).expect("32 bytes always encodes")
}

pub fn validate(addr: &str) -> Result<[u8; 32]> {
    let (hrp, data) = bech32::decode(addr)?;
    if hrp.as_str() != HRP {
        bail!("not a Lattice address (expected lat1...)");
    }
    if data.len() != 32 {
        bail!("address has the wrong length");
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(&data);
    Ok(out)
}
