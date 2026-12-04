use num_bigint::BigUint;

use crate::block::{Hash, Header};

/// Expand compact bits (Bitcoin style) into a 256-bit target.
pub fn target_from_bits(bits: u32) -> BigUint {
    let exp = bits >> 24;
    let mant = BigUint::from(bits & 0x007f_ffff);
    if exp <= 3 {
        mant >> (8 * (3 - exp))
    } else {
        mant << (8 * (exp - 3))
    }
}

pub fn bits_from_target(target: &BigUint) -> u32 {
    let bytes = target.to_bytes_be();
    let mut size = bytes.len() as u32;
    let mut mant: u32 = if size <= 3 {
        let mut v = 0u32;
        for b in &bytes {
            v = (v << 8) | *b as u32;
        }
        v << (8 * (3 - size))
    } else {
        ((bytes[0] as u32) << 16) | ((bytes[1] as u32) << 8) | bytes[2] as u32
    };
    if mant & 0x0080_0000 != 0 {
        mant >>= 8;
        size += 1;
    }
    (size << 24) | mant
}

/// SHA3-256(header || nonce) read as a big-endian number must be under the target.
pub fn meets_target(hash: &Hash, bits: u32) -> bool {
    BigUint::from_bytes_be(hash) <= target_from_bits(bits)
}

pub fn check(header: &Header) -> bool {
    meets_target(&header.hash(), header.bits)
}

/// Work a block adds to the chain: 2^256 / (target + 1).
pub fn work(bits: u32) -> BigUint {
    (BigUint::from(1u8) << 256) / (target_from_bits(bits) + 1u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_round_trip() {
        let bits = crate::params::POW_LIMIT_BITS;
        assert_eq!(bits_from_target(&target_from_bits(bits)), bits);
    }
}
