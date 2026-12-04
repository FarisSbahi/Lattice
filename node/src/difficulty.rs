//! Per-block difficulty: average the targets of the last DIFFICULTY_WINDOW blocks and scale by how
//! long they actually took against how long they should have taken. Clamped to 4x either way.

use num_bigint::BigUint;

use crate::{
    block::Header,
    params::{DIFFICULTY_WINDOW, POW_LIMIT_BITS, TARGET_SPACING},
    pow::{bits_from_target, target_from_bits},
};

pub fn next_bits(recent: &[Header]) -> u32 {
    if (recent.len() as u64) < DIFFICULTY_WINDOW {
        return POW_LIMIT_BITS;
    }
    let window = &recent[recent.len() - DIFFICULTY_WINDOW as usize..];

    let sum: BigUint = window.iter().map(|h| target_from_bits(h.bits)).sum();
    let avg = sum / BigUint::from(window.len());

    let expected = TARGET_SPACING * DIFFICULTY_WINDOW;
    let actual = window.last().unwrap().time.saturating_sub(window[0].time).clamp(expected / 4, expected * 4);

    let mut next = avg * BigUint::from(actual) / BigUint::from(expected);
    let limit = target_from_bits(POW_LIMIT_BITS);
    if next > limit {
        next = limit;
    }
    bits_from_target(&next)
}
