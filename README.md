<p align="center"><img src="header.png" alt="Lattice" width="100%"></p>

# Lattice

**A proof-of-work chain locked with lattice math, built for after quantum computers.**

Bitcoin, Solana and almost every other chain sign transactions with elliptic curves. A large enough quantum computer running Shor's algorithm can turn a public key back into a private key. Lattice signs with ML-DSA, a lattice scheme NIST standardised in 2024, built on problems no known quantum algorithm speeds up.

**1 $LATTICE = 1 LATTICE.** $LATTICE on Solana redeems one for one for the coin on the Lattice chain.

## The chain

| | |
| --- | --- |
| Consensus | Proof of work |
| Hash | SHA3-256 |
| Signatures | ML-DSA-65 (FIPS 204, NIST level 3) |
| Block time | 2.5 minutes |
| Block reward | 50 LATTICE, halving every 840,000 blocks |
| Mined supply | 84,000,000 LATTICE |
| Redeem reserve | 1,000,000,000 LATTICE (genesis) |
| Max supply | 1,084,000,000 LATTICE |
| Difficulty | Adjusts every block |

## The math, in four lines

```text
Lattice     L(B) = { z₁b₁ + … + zₙbₙ : zᵢ ∈ ℤ }
Key         t = A·s + e  (mod q)
Signature   z = y + c·s,   accept if ‖z‖∞ < γ₁ − β
Work        SHA3-256(header ‖ nonce) < T
```

## Repositories

| Repo | What's in it |
| --- | --- |
| [node](node) | latticed, the full node, and lattice-cli |
| [miner](miner) | lattice-miner: SHA3-256 mining on CPU, OpenCL and CUDA |
| [wallet](wallet) | Lattice Wallet, with ML-DSA-65 keys and the redeem claim built in |
| [spec](spec) | The protocol spec: lattice primer, signatures, proof of work, difficulty, supply, transactions, network, redeem, security |
| [brand](brand) | Logo, social images, colors and type |

## Release

Latest: **v0.1.0 "Genesis"** (December 1, 2026). Genesis block, token address, checksums: [RELEASES.md](RELEASES.md).

| Network | |
| --- | --- |
| P2P port | 9733 |
| RPC port | 9732 (local only by default) |
| Testnet P2P port | 19733 |
| Magic bytes | `4c 41 54 31` (LAT1) |
| Seed nodes | seed1.latticechain.org, seed2.latticechain.org |

## Guides

[Set up a wallet](docs/guides/set-up-a-wallet.md) · [Mine](docs/guides/mine.md) · [Redeem](docs/guides/redeem.md)

## Security

Report security bugs to security@latticechain.org, not in public issues. See [SECURITY.md](SECURITY.md).

## Links

[X](https://x.com/LatticeChain) · [Spec](spec) · Founder: [Faris Sbahi](https://x.com/FarisSbahi)

> Only trust the contract address on the official website. Never connect a wallet to a redeem link sent in a DM.
