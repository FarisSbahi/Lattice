use anyhow::{Context, Result};
use num_bigint::BigUint;
use serde_json::Value;

pub fn from_bits(bits: u32) -> BigUint {
    let exp = bits >> 24;
    let mant = BigUint::from(bits & 0x007f_ffff);
    if exp <= 3 {
        mant >> (8 * (3 - exp))
    } else {
        mant << (8 * (exp - 3))
    }
}

/// The 80 header bytes before the nonce: version, prev, merkle root, time, bits (little endian).
pub fn header_prefix(h: &Value) -> Result<Vec<u8>> {
    let mut b = Vec::with_capacity(80);
    b.extend_from_slice(&(h["version"].as_u64().context("version")? as u32).to_le_bytes());
    b.extend_from_slice(&hash_field(&h["prev"])?);
    b.extend_from_slice(&hash_field(&h["merkle_root"])?);
    b.extend_from_slice(&h["time"].as_u64().context("time")?.to_le_bytes());
    b.extend_from_slice(&(h["bits"].as_u64().context("bits")? as u32).to_le_bytes());
    Ok(b)
}

fn hash_field(v: &Value) -> Result<[u8; 32]> {
    let bytes: Vec<u8> = v.as_array().context("hash")?.iter().map(|x| x.as_u64().unwrap_or(0) as u8).collect();
    bytes.try_into().map_err(|_| anyhow::anyhow!("hash must be 32 bytes"))
}

pub fn format_rate(h: f64) -> String {
    match h {
        h if h >= 1e9 => format!("{:.2} GH/s", h / 1e9),
        h if h >= 1e6 => format!("{:.2} MH/s", h / 1e6),
        h if h >= 1e3 => format!("{:.2} kH/s", h / 1e3),
        h => format!("{h:.0} H/s"),
    }
}
