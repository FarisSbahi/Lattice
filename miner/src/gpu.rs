//! OpenCL search. One work item per nonce, 2^24 nonces per launch.

use std::{
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

use anyhow::Result;
use num_bigint::BigUint;
use ocl::ProQue;

const KERNEL: &str = include_str!("sha3.cl");
const BATCH: usize = 1 << 24;

pub fn search(prefix: &[u8], target: &BigUint, stop: &Arc<AtomicBool>, hashes: &Arc<AtomicU64>, max: Duration) -> Result<Option<u64>> {
    let pq = ProQue::builder().src(KERNEL).dims(BATCH).build()?;
    let prefix_buf = pq.buffer_builder::<u8>().len(prefix.len()).copy_host_slice(prefix).build()?;
    let mut tgt = target.to_bytes_be();
    while tgt.len() < 32 {
        tgt.insert(0, 0);
    }
    let target_buf = pq.buffer_builder::<u8>().len(32).copy_host_slice(&tgt).build()?;
    let out = pq.buffer_builder::<u64>().len(1).fill_val(u64::MAX).build()?;

    let deadline = Instant::now() + max;
    let mut base = 0u64;
    while !stop.load(Ordering::Relaxed) && Instant::now() < deadline {
        let k = pq
            .kernel_builder("search")
            .arg(&prefix_buf)
            .arg(prefix.len() as u32)
            .arg(&target_buf)
            .arg(base)
            .arg(&out)
            .build()?;
        unsafe { k.enq()? };
        let mut res = [0u64];
        out.read(&mut res[..]).enq()?;
        hashes.fetch_add(BATCH as u64, Ordering::Relaxed);
        if res[0] != u64::MAX {
            return Ok(Some(res[0]));
        }
        base += BATCH as u64;
    }
    Ok(None)
}
