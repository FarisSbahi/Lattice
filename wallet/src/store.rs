use std::{fs, path::PathBuf};

use anyhow::{Context, Result};

use crate::keys::Wallet;

fn path() -> PathBuf {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).unwrap_or_default();
    PathBuf::from(home).join(".lattice").join("wallet.key")
}

pub fn save(w: &Wallet) -> Result<()> {
    let p = path();
    fs::create_dir_all(p.parent().unwrap())?;
    fs::write(&p, hex::encode(w.seed))?;
    Ok(())
}

pub fn load() -> Result<Wallet> {
    let raw = fs::read_to_string(path()).context("no wallet yet, run: lattice-wallet new")?;
    let bytes = hex::decode(raw.trim())?;
    let mut seed = [0u8; 32];
    seed.copy_from_slice(&bytes);
    Ok(Wallet::from_seed(seed))
}
