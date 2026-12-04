# Lattice Wallet

Desktop wallet for Windows, macOS and Linux. Makes ML-DSA-65 keys on your device, sends and receives LATTICE, and claims your $LATTICE redeem.

- 24-word recovery phrase, never leaves your device
- Addresses start with `lat1`
- Redeem: paste your Solana burn signature, the wallet sends the claim

## Build

```
cd wallet
cargo build --release
```

## Use

```
lattice-wallet new
lattice-wallet address
lattice-wallet balance
lattice-wallet send lat1... 2.5
lattice-wallet redeem <solana-burn-signature>
```

Talks to a local `latticed` on `127.0.0.1:9732`. Use `--rpc` to point it somewhere else.
