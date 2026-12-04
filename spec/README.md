# Lattice Specification

**Status: v1.0.** This repository is the specification of the Lattice protocol. Lattice mainnet is open. Network details that are not design choices, such as the genesis block hash and timestamp, the $LATTICE mint address, and software downloads, are published in the release notes, not here.

Lattice is a proof-of-work blockchain whose wallets sign transactions with ML-DSA-65, the lattice-based signature scheme standardized by NIST in FIPS 204. The native coin is **LATTICE**. The goal is a payment chain whose ownership model does not depend on the hardness of discrete logarithms, which a large quantum computer running Shor's algorithm would break.

A separate token, **$LATTICE**, exists on Solana with a supply of 1,000,000,000. This specification defines how $LATTICE is redeemed one for one for LATTICE, paid from a Redeem Reserve of exactly 1,000,000,000 LATTICE created in the genesis block (see [docs/09-redeem.md](docs/09-redeem.md)).

## Core parameters

These values are fixed in v1.0. Changing any of them requires a Lattice Improvement Proposal (see [CONTRIBUTING.md](CONTRIBUTING.md)).

| Parameter | Value | Defined in |
|---|---|---|
| Consensus | Proof of work, most cumulative work wins | [04](docs/04-proof-of-work.md) |
| PoW hash | SHA3-256 | [04](docs/04-proof-of-work.md) |
| PoW condition | SHA3-256(header ‖ nonce) < T | [04](docs/04-proof-of-work.md) |
| Signature scheme | ML-DSA-65 (FIPS 204, NIST security category 3) | [03](docs/03-signatures.md) |
| Public key / signature / secret key size | 1,952 / 3,309 / 4,032 bytes | [03](docs/03-signatures.md) |
| Target block time | 150 seconds (2.5 minutes) | [05](docs/05-difficulty.md) |
| Difficulty adjustment | Every block, LWMA over N = 72 blocks | [05](docs/05-difficulty.md) |
| Initial block subsidy | 50 LATTICE | [06](docs/06-monetary-policy.md) |
| Halving interval | 840,000 blocks (about 4 years) | [06](docs/06-monetary-policy.md) |
| Mined supply cap | 84,000,000 LATTICE (exact issuance: 83,999,999.9076) | [06](docs/06-monetary-policy.md) |
| Redeem Reserve (genesis) | 1,000,000,000 LATTICE, held by consensus rule, released only by claims | [06](docs/06-monetary-policy.md), [09](docs/09-redeem.md) |
| Total maximum supply | 1,084,000,000 LATTICE (exact: 1,083,999,999.9076) | [06](docs/06-monetary-policy.md) |
| Smallest unit | 1 LATTICE = 10⁸ base units | [06](docs/06-monetary-policy.md) |
| Ledger model | UTXO | [07](docs/07-transactions.md) |
| Address | SHA3-256 hash (tagged) of the ML-DSA-65 public key, Bech32m with prefix `lat1` | [07](docs/07-transactions.md) |
| Block weight limit | 4,000,000 weight units | [08](docs/08-blocks-and-network.md) |
| Coinbase maturity | 100 blocks | [06](docs/06-monetary-policy.md) |
| $LATTICE redemption | Burn on Solana, claim on Lattice, 1:1 | [09](docs/09-redeem.md) |
| Claim window | 1,051,200 blocks from genesis (about 5 years); unclaimed reserve is then permanently unspendable | [09](docs/09-redeem.md) |

## Document index

| File | Contents |
|---|---|
| [docs/01-overview.md](docs/01-overview.md) | Motivation: Shor's algorithm against ECDSA and Ed25519, harvest now and decrypt later, exposed public keys |
| [docs/02-lattice-primer.md](docs/02-lattice-primer.md) | Lattices, bases, SVP and CVP, LWE, Module-LWE and Module-SIS, a worked 2D example |
| [docs/03-signatures.md](docs/03-signatures.md) | ML-DSA-65 key generation, signing, verification, rejection sampling, sizes |
| [docs/04-proof-of-work.md](docs/04-proof-of-work.md) | Block header byte layout, target encoding, chain selection, Grover analysis |
| [docs/05-difficulty.md](docs/05-difficulty.md) | Per-block LWMA difficulty algorithm, timestamp rules, worked examples |
| [docs/06-monetary-policy.md](docs/06-monetary-policy.md) | Subsidy formula, halving table, Redeem Reserve, total supply, integer units and rounding |
| [docs/07-transactions.md](docs/07-transactions.md) | UTXO model, transaction byte layout, signature hashing, addresses, fees |
| [docs/08-blocks-and-network.md](docs/08-blocks-and-network.md) | Block format, weight limit, propagation, peer-to-peer messages |
| [docs/09-redeem.md](docs/09-redeem.md) | $LATTICE (Solana) to LATTICE redemption: burn, bind, snapshot, claim, Redeem Reserve and claim window |
| [docs/10-security.md](docs/10-security.md) | Threat model, assumptions, out of scope items, known tradeoffs |
| [docs/glossary.md](docs/glossary.md) | Terms used in this specification |
| [lips/LIP-0001.md](lips/LIP-0001.md) | The Lattice Improvement Proposal process |
| [CHANGELOG.md](CHANGELOG.md) | Version history of this specification |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to propose changes |

## Conventions

* The key words MUST, MUST NOT, SHOULD, SHOULD NOT and MAY are used as described in RFC 2119.
* All integers are unsigned and little-endian on the wire unless stated otherwise.
* Hash outputs compared against a target are read as 256-bit big-endian integers.
* `‖` means byte concatenation. `⌊x⌋` means floor. `x >> k` means right shift by k bits.
* `H(x)` means SHA3-256(x) unless a document says otherwise.
* Amounts in consensus rules are always integers in base units.

## What this repository is not

* It is not software. Node and wallet software is published separately, with release notes.
* It does not list network endpoints, the genesis block hash, or the $LATTICE mint address. These are published in the release notes.
* It contains no measured performance results or network statistics. Where sizes and rates appear, they are computed from the parameters above.

## License

The documents in this repository are licensed under the Creative Commons Attribution 4.0 International License (CC BY 4.0). See [LICENSE](LICENSE).
