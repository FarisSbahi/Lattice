# 01. Overview and Motivation

Status: v1.0

## 1.1 Summary

Lattice is a proof-of-work blockchain with a UTXO ledger, in the same family as Bitcoin. It differs in one central choice: every spend is authorized by an **ML-DSA-65** signature (FIPS 204) instead of an elliptic curve signature. ML-DSA is built on lattice problems (Module-LWE and Module-SIS) for which no efficient quantum algorithm is known.

The rest of the design is deliberately conservative:

* SHA3-256 for proof of work, transaction IDs, Merkle trees and addresses.
* A fixed mining schedule: 50 LATTICE per block, halving every 840,000 blocks, with a mined supply cap of 84,000,000 LATTICE.
* A genesis Redeem Reserve of exactly 1,000,000,000 LATTICE, released only by redemption claims for burned $LATTICE. Total maximum supply is 1,084,000,000 LATTICE ([06](06-monetary-policy.md)).
* A 150 second target block time with a per-block difficulty adjustment (LWMA).
* Addresses that are hashes of public keys, so a public key is revealed only when its coins are spent.

## 1.2 The problem: Shor's algorithm and elliptic curves

Most deployed blockchains authorize spends with one of:

| Scheme | Used by (examples) | Hard problem |
|---|---|---|
| ECDSA over secp256k1 | Bitcoin, Ethereum | Elliptic curve discrete logarithm (ECDLP) |
| Schnorr over secp256k1 (BIP 340) | Bitcoin Taproot | ECDLP |
| Ed25519 | Solana, many others | ECDLP on Curve25519 |

Given a public key `P = x·G` on an elliptic curve group of prime order `n`, recovering the secret `x` is the ECDLP. The best known classical attacks (Pollard's rho) take about `√n` group operations, roughly 2¹²⁸ for 256-bit curves.

Shor's algorithm solves discrete logarithms in any finite abelian group in time polynomial in `log n` on a fault-tolerant quantum computer. For a 256-bit curve, published resource estimates are on the order of a few thousand **logical** qubits (for example, Roetteler, Naehrig, Svore and Lauter, 2017, give `9n + 2⌈log₂ n⌉ + 10 ≈ 2,330` logical qubits for `n = 256`), plus large error-correction overhead to build those logical qubits from physical ones. No machine of that size exists today. Estimates of when one might exist vary widely, and this specification does not depend on any particular date.

The consequence is simple: **once a large enough quantum computer exists, anyone who can see an elliptic curve public key can compute its secret key and spend its coins.**

## 1.3 Which public keys are exposed

A chain is exposed in proportion to how many of its coins sit behind visible public keys.

| Situation | Public key visible on chain? |
|---|---|
| Pay-to-public-key outputs (early Bitcoin) | Yes, in the output itself |
| Taproot outputs (BIP 341) | Yes, the output key is the tweaked public key |
| Account chains (Ethereum, Solana) after the first outgoing transaction | Yes, recoverable from any signature or stored as the account ID |
| Solana accounts | Yes, the address *is* the Ed25519 public key |
| Hashed outputs (P2PKH, P2WPKH) never spent from | No, only a hash |
| Hashed outputs that were spent from, then reused | Yes, the key was revealed at the first spend |

Hashing a public key into an address only delays exposure until the first spend. In an elliptic curve system, even a single spend creates a window: between broadcast and confirmation, the public key is public while the coins are not yet moved. A fast enough quantum attacker could derive the key and race a conflicting transaction.

## 1.4 Harvest now, decrypt later

"Harvest now, decrypt later" describes an attacker who records data today and breaks it once better tools exist. For encrypted traffic the harm is loss of confidentiality. For a blockchain the analogue is worse, because the data is already public and permanent:

1. Every exposed public key is stored forever in the chain history.
2. No collection effort is needed. Anyone with a copy of the chain has the full set.
3. The attacker does not need to break anything today. They only need the coins to still be there when the machine is ready.

A signature scheme cannot be swapped quietly later. Migration requires every holder to move coins to new keys, and coins whose owners are absent (lost keys, inactive holders) cannot be moved at all. Lattice avoids this by using a post-quantum scheme from the first block.

## 1.5 What Lattice changes, and what it does not

| Component | Classical chains | Lattice | Quantum impact |
|---|---|---|---|
| Spend authorization | ECDSA / Schnorr / Ed25519 | ML-DSA-65 | Shor breaks ECDLP; no known efficient quantum attack on ML-DSA |
| Proof of work | SHA-256d, others | SHA3-256 | Grover gives at most a quadratic speedup on search (see [04](04-proof-of-work.md)) |
| Addresses | 160-bit or 256-bit hashes | 256-bit SHA3-256 hash | Grover reduces preimage cost from 2²⁵⁶ to about 2¹²⁸ |
| Transaction and block IDs | SHA-256d | SHA3-256 | Same as above |

Lattice does **not** claim to be immune to quantum computers. It claims something narrower: its signature scheme rests on problems where the best known quantum algorithms give no large advantage, and its hash-based components keep large security margins under Grover's algorithm. Section [10](10-security.md) lists the assumptions in full.

## 1.6 Costs of the choice

Post-quantum signatures are much larger than elliptic curve signatures.

| | Ed25519 | ML-DSA-65 | Ratio |
|---|---|---|---|
| Public key | 32 bytes | 1,952 bytes | 61× |
| Signature | 64 bytes | 3,309 bytes | about 51.7× |

A typical one-input, two-output Lattice transaction is about 5,394 bytes, compared with about 222 bytes for a similar Bitcoin P2WPKH transaction. The block weight limit, fee model and relay design in documents [07](07-transactions.md) and [08](08-blocks-and-network.md) are sized around this fact.

## 1.7 Relationship to $LATTICE on Solana

$LATTICE is an SPL token on Solana. Solana accounts are Ed25519 public keys, so they share the exposure described in section 1.3. Document [09](09-redeem.md) specifies a one-way path: holders burn $LATTICE on Solana, bind the burn to a Lattice address, and claim the same amount of LATTICE on the Lattice chain, where the coins are then protected by ML-DSA-65. Claims are paid from the Redeem Reserve created in the genesis block, which matches the 1,000,000,000 $LATTICE supply one for one. Claims are accepted for 1,051,200 blocks (about 5 years) after genesis.

## 1.8 Design goals and non-goals

Goals:

* Spend authorization that does not rely on discrete logarithm or factoring problems.
* A simple, auditable UTXO ledger with fixed issuance.
* Fast, stable block times through per-block difficulty adjustment.
* Clear, deterministic consensus rules that can be implemented from this text.

Non-goals for v1.0:

* Smart contracts or a general scripting language. Outputs are locked to a single address hash.
* Privacy features.
* Encrypted peer transport (see [08](08-blocks-and-network.md) section 8.8).
* Signature aggregation.
