# 10. Security Considerations

Status: v1.0

This document collects the security assumptions, the threat model, what is out of scope, and the tradeoffs Lattice accepts. It is meant to be read critically. This document does not claim any external audit; audit reports, if any, are published separately from this specification.

## 10.1 Assumptions

The security of Lattice rests on these assumptions. If one fails, the listed property fails with it.

| # | Assumption | Property that depends on it |
|---|---|---|
| A1 | Module-LWE and SelfTargetMSIS are hard at ML-DSA-65 parameters, for classical and quantum attackers | Signatures cannot be forged; secret keys cannot be derived from public keys |
| A2 | SHAKE128/256 behave as random oracles inside ML-DSA (the standard proof model, including the quantum random oracle model analysis for ML-DSA) | ML-DSA security proof applies |
| A3 | SHA3-256 is preimage and collision resistant (128-bit collision resistance classically; about 128-bit preimage resistance against Grover) | Addresses, transaction IDs, Merkle roots, block hashes |
| A4 | SHA3-256 has no shortcut for finding outputs below a target other than evaluating it | Proof of work measures real work |
| A5 | Honest miners control a majority of effective hash power | Ledger consistency (no double spends after confirmation) |
| A6 | Nodes can reach at least one honest peer, and blocks propagate in a small fraction of 150 seconds | Low stale rate, fair mining |
| A7 | Implementations of ML-DSA used by wallets do not leak secrets through timing, power, faults, or bad randomness | Secret keys stay secret in practice |
| A8 | Epoch records for redemption are published correctly and checked by node operators | Correct redemption, and Redeem Reserve coins go only to the addresses bound in Solana history ([09](09-redeem.md)) |

## 10.2 Threat model

### Adversaries considered

| Adversary | Capabilities | Main defenses |
|---|---|---|
| Classical network attacker | Controls some peers, delays or drops messages, creates many identities | Most-work rule, header-first validation, peer diversity, DoS ordering ([08](08-blocks-and-network.md)) |
| Minority miner (classical) | Under 50% of hash power; can withhold blocks, manipulate timestamps within the rules | LWMA clamps, median time past, future time limit ([05](05-difficulty.md)); confirmation depth ([08](08-blocks-and-network.md) section 8.9) |
| Majority miner | Over 50% of hash power | None at the protocol level. Can reorder and reverse recent transactions. Cannot forge signatures, create coins beyond the subsidy, or release Redeem Reserve coins without a valid claim. |
| Future quantum attacker | Large fault-tolerant quantum computer running Shor and Grover | ML-DSA-65 for signatures; 256-bit hashes; see section 10.3 |
| Quantum miner | Uses Grover for proof of work | Difficulty adjustment; quadratic bound ([04](04-proof-of-work.md) section 4.6) |
| Wallet-level attacker | Malware, phishing, side channels on a user's device | Out of protocol scope; guidance in sections 10.5 and [09](09-redeem.md) section 9.10 |

### Quantum attacker: what they can and cannot do

| Action | Possible? | Reason |
|---|---|---|
| Recover an ML-DSA-65 secret key from a public key | Not with any known algorithm | Assumption A1 |
| Forge a transaction signature | Not with any known algorithm | Assumption A1 |
| Find a public key matching an address without having it | About 2¹²⁸ quantum work (Grover on SHA3-256), and the result would still need the secret key | A3, A1 |
| Mine faster than classical hardware of similar cost | Possibly, by up to a quadratic factor in query count, with large practical overheads | [04](04-proof-of-work.md) section 4.6 |
| Break Ed25519 keys on Solana | Yes, if the machine is large enough | Affects $LATTICE still held on Solana, and late bindings ([09](09-redeem.md) section 9.4) |
| Decrypt recorded peer traffic | There is no encryption to decrypt in v1.0; all chain data is public | [08](08-blocks-and-network.md) section 8.8 |

## 10.3 Signature scheme risks

* **Maturity.** Lattice cryptography is younger than elliptic curve cryptography. ML-DSA went through several years of public analysis in the NIST process, but new attacks are possible. The address version byte and LIP process allow adding another scheme (for example SLH-DSA, which relies only on hash functions) if needed. Migration would require holders to move coins, as with any scheme change.
* **Implementation bugs.** ML-DSA is more complex than Ed25519. Consensus-critical verification code must match FIPS 204 exactly, including rejection of malformed hints and out-of-range `z`. Two implementations that disagree on one signature would split the chain. Test vectors from NIST's Known Answer Tests SHOULD be part of any implementation's test suite.
* **Side channels in signing.** Signing loops a variable number of times (about 5.1 on average, [03](03-signatures.md) section 3.4). The number of iterations does not depend on secret data in a way known to leak keys, but the arithmetic inside each iteration must be constant time. Hedged signing is recommended to resist fault attacks.
* **Key material size.** Wallets should store the 32-byte seed rather than the 4,032-byte secret key. A wallet seed format (mnemonic and hierarchical derivation) is not specified in v1.0. Note that elliptic curve style public derivation (deriving child public keys without secret keys) does not carry over directly to ML-DSA.

## 10.4 Consensus and mining risks

* **Majority attacks.** As in every proof-of-work chain, an attacker with most of the hash power can reverse recent transactions. A new chain with low total hash power is especially exposed, and hash power rented from other SHA3-256 users could be pointed at it.
* **Timestamp manipulation.** Bounded by the median time past and a 900 second future time limit, and by the solve time clamps in LWMA. A miner with a large share can still nudge difficulty by a few percent over a window. See [05](05-difficulty.md) section 5.6.
* **Selfish mining.** Withholding blocks can give a miner more than its fair share of rewards above some hash power threshold. The shorter block time and larger blocks may lower that threshold if propagation is slow. Compact block relay is the main mitigation.
* **Stale blocks.** The 150 second target makes propagation delay matter four times more than in a 600 second chain ([08](08-blocks-and-network.md) section 8.5).

## 10.5 Out of scope for v1.0

* Wallet software, key backup formats, hardware wallet integration.
* Smart contracts, multi-signature, time-locked outputs, and any scripting.
* Privacy (amounts and addresses are public).
* Encrypted or authenticated peer transport.
* Security of the Solana network, the SPL Token and Memo programs, and the $LATTICE mint configuration.
* Exchange, custody, and market behavior of LATTICE or $LATTICE.
* The governance process for releasing epoch records, beyond the verifiability rule in [09](09-redeem.md) section 9.5.

## 10.6 Known tradeoffs

| Tradeoff | Cost | Why it is accepted |
|---|---|---|
| Large signatures and public keys | About 5.4 KB per simple payment, roughly 24 times Bitcoin | Required for post-quantum signatures with a standardized scheme |
| 4,000,000 WU block limit | Up to about 783 GB per year of full-block data | Keeps throughput useful; witness data is prunable |
| Per-block difficulty | More dependence on honest timestamps | Faster response to hash rate swings on a young chain |
| 150 second blocks | Higher stale rate for the same propagation delay | Faster first confirmation; compact relay reduces delay |
| Grover advantage in mining | A future quantum miner could gain an outsized share of blocks | Cannot be avoided by any hash-based proof of work; does not affect signature safety |
| Public key revealed at spend | 1,952 bytes on chain per new address spent | Not a known quantum risk for ML-DSA; saves space for unspent outputs |
| Genesis Redeem Reserve | 1,000,000,000 of the 1,084,000,000 total maximum supply (92.25%) exists at genesis outside mining, released only by claims | Lets every $LATTICE token be redeemed one for one from the first block, with no key holder and no cut to miner rewards |
| Claim window of 1,051,200 blocks | Holders who do not claim in about 5 years lose the claim; the unclaimed remainder is burned by consensus | Gives a final, predictable supply and ends the Ed25519 exposure of late bindings ([09](09-redeem.md) section 9.7) |
| Epoch records via software release | A trust point for redemption: a faulty record could pay reserve coins to the wrong address | Every record is reproducible from public Solana data, and total claims are capped at the reserve |
| No transport encryption | Peers' relay patterns are visible | Classical key exchange would be harvestable; a post-quantum transport is left for a LIP |

## 10.7 Reporting issues

Lattice mainnet is open, so a vulnerability can put real funds at risk. Do not disclose an exploitable problem in a public issue. Report it privately through the security contact published in the release notes, as described in [CONTRIBUTING.md](../CONTRIBUTING.md). Problems that cannot be exploited, such as unclear wording, can be discussed in public.
