use std::{
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

use num_bigint::BigUint;
use sha3::{Digest, Sha3_256};

/// Split the nonce space across threads. Each thread hashes prefix || nonce until one is under the
/// target, another thread wins, or the template is too old.
pub fn search(prefix: &[u8], target: &BigUint, threads: usize, stop: &Arc<AtomicBool>, hashes: &Arc<AtomicU64>, max: Duration) -> Option<u64> {
    let found = Arc::new(Mutex::new(None));
    let deadline = Instant::now() + max;
    let stride = u64::MAX / threads as u64;

    thread::scope(|s| {
        for t in 0..threads {
            let (stop, hashes, found) = (stop.clone(), hashes.clone(), found.clone());
            let prefix = prefix.to_vec();
            s.spawn(move || {
                let mut nonce = stride * t as u64;
                let mut buf = prefix.clone();
                buf.extend_from_slice(&[0u8; 8]);
                let n = prefix.len();
                let mut local = 0u64;
                while !stop.load(Ordering::Relaxed) {
                    buf[n..].copy_from_slice(&nonce.to_le_bytes());
                    let hash = Sha3_256::digest(&buf);
                    local += 1;
                    if BigUint::from_bytes_be(&hash) <= *target {
                        *found.lock().unwrap() = Some(nonce);
                        stop.store(true, Ordering::Relaxed);
                    }
                    if local % 65_536 == 0 {
                        hashes.fetch_add(65_536, Ordering::Relaxed);
                        if Instant::now() > deadline {
                            stop.store(true, Ordering::Relaxed);
                        }
                    }
                    nonce = nonce.wrapping_add(1);
                }
            });
        }
    });

    let nonce = *found.lock().unwrap();
    nonce
}
