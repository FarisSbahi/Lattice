# Glossary

Status: v1.0

| Term | Meaning |
|---|---|
| **Address** | Text form of an address hash: Bech32m with prefix `lat1` (mainnet) or `tlat1` (test). See [07](07-transactions.md). |
| **Address hash** | `TaggedHash("lattice/addr/v1", pk)`, the 32-byte value an output is locked to. |
| **Base part** | The part of a transaction without public keys and signatures. Hashed into the txid. Counts 4 weight units per byte. |
| **Base unit** | Smallest amount, 10⁻⁸ LATTICE. |
| **Babai rounding** | Approximate CVP method: write the target in basis coordinates and round. Works well only with a good basis. |
| **Basis** | A set of linearly independent vectors whose integer combinations form a lattice. |
| **Bech32m** | Checksummed address encoding from BIP 350. |
| **BKZ** | Block Korkine-Zolotarev, the standard lattice basis reduction algorithm used in attacks. |
| **bits** | 32-bit compact encoding of the target in the block header. |
| **Burn and bind** | Destroying $LATTICE on Solana in a transaction whose memo names a Lattice address. See [09](09-redeem.md). |
| **Claim window** | Heights 0 to 1,051,199 (`CLAIM_WINDOW = 1,051,200`, about 5 years). Claims are valid only inside it. See [09](09-redeem.md). |
| **Claimed set** | Chain state that records which redemption leaves have been paid. |
| **Coinbase** | The first transaction of a block, which pays the subsidy and fees to the miner. |
| **Compact block** | A block announcement that lists short IDs instead of full transactions. |
| **CVP** | Closest Vector Problem: find the lattice point nearest a target. |
| **Difficulty** | `T_max / T`, shown to users. Consensus uses the target directly. |
| **Epoch (redemption)** | A Solana slot range whose burns are committed together in one Merkle root. |
| **Epoch record** | Epoch number, slot range, leaf count, total amount, root and activation height. |
| **Era** | A run of 840,000 blocks with the same subsidy. |
| **FIPS 204** | NIST standard defining ML-DSA. |
| **Future time limit (FTL)** | A block's timestamp may be at most 900 seconds ahead of the node's clock. |
| **Grover's algorithm** | Quantum search algorithm with a quadratic speedup for unstructured search. |
| **Harvest now, decrypt later** | Recording data today to break it later with better tools. |
| **Hedged signing** | ML-DSA signing that mixes fresh randomness with the secret key. |
| **LATTICE** | The native coin of the Lattice chain. |
| **$LATTICE** | The SPL token on Solana, redeemable one for one for LATTICE. |
| **Lattice (math)** | The set of integer combinations of a basis. |
| **LIP** | Lattice Improvement Proposal. See [LIP-0001](../lips/LIP-0001.md). |
| **LWE** | Learning With Errors: recover `s` from noisy inner products `⟨a, s⟩ + e mod q`. |
| **LWMA** | Linearly Weighted Moving Average difficulty algorithm. See [05](05-difficulty.md). |
| **Median time past (MTP)** | Median timestamp of the previous 11 blocks. A new block's timestamp must exceed it. |
| **Merkle root** | Single hash committing to an ordered list of items. |
| **Mined supply cap** | 84,000,000 LATTICE, the upper bound on all block subsidies (exact: 83,999,999.9076). See [06](06-monetary-policy.md). |
| **ML-DSA-65** | The NIST category 3 parameter set of ML-DSA. Public key 1,952 bytes, signature 3,309 bytes, secret key 4,032 bytes. |
| **Module-LWE / Module-SIS** | Structured lattice problems over vectors of polynomials; the basis of ML-DSA's security. |
| **Network magic** | 4-byte value identifying the network in messages and signature hashes. |
| **Nonce** | 8-byte header field miners vary to search for a valid hash. |
| **Redeem Reserve** | Consensus-held balance of exactly 1,000,000,000 LATTICE created in the genesis block. No key controls it; only valid claims release it. What is unclaimed when the claim window closes is permanently unspendable. See [09](09-redeem.md). |
| **Rejection sampling** | Discarding and retrying signatures whose values might leak the secret key. |
| **Shor's algorithm** | Quantum algorithm that solves factoring and discrete logarithms in polynomial time. |
| **Short ID** | 6-byte transaction identifier used in compact block relay. |
| **Stale block** | A valid block that ends up outside the active chain. |
| **Subsidy** | Newly issued coins per block: 50 LATTICE, halving every 840,000 blocks. |
| **SVP** | Shortest Vector Problem: find the shortest nonzero lattice vector. |
| **Tagged hash** | `SHA3-256(len(tag) ‖ tag ‖ data)`, separating hashes by purpose. |
| **Target (T)** | 256-bit threshold; a block is valid if its hash is below it. |
| **Total maximum supply** | 1,084,000,000 LATTICE: the 84,000,000 mined cap plus the 1,000,000,000 Redeem Reserve. See [06](06-monetary-policy.md). |
| **txid / wtxid** | Hash of a transaction's base part / of the full transaction including witness. |
| **UTXO** | Unspent transaction output. |
| **Weight unit (WU)** | Size measure: 4 per base byte, 1 per witness byte. Block limit 4,000,000. |
| **Witness** | Public keys and signatures (or coinbase data) attached to inputs. |
