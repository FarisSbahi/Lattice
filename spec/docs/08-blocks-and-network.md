# 08. Blocks and Network

Status: v1.0

## 8.1 Block format

| Field | Type | Size |
|---|---|---|
| `header` | Header | 92 bytes ([04](04-proof-of-work.md) section 4.2) |
| `tx_count` | varint | 1 to 9 bytes |
| `txs` | Transaction[] | Full serialization (base ‖ witness) of each transaction |

The first transaction MUST be the coinbase. No other transaction may be a coinbase.

## 8.2 Transaction Merkle root

```
leafᵢ = TaggedHash("lattice/merkle/leaf", wtxidᵢ)
node  = TaggedHash("lattice/merkle/node", left ‖ right)
```

Build the tree level by level from the leaves in block order. If a level has an odd number of nodes, the last node is **carried up unchanged** (it is not paired with itself). The single remaining value is `tx_root`. A block with one transaction has `tx_root = leaf₀`.

Using distinct leaf and node tags, and not duplicating odd nodes, avoids two known Merkle tree problems: an inner node being passed off as a leaf, and two different transaction lists producing the same root (the issue known from Bitcoin as CVE-2012-2459).

Because leaves are `wtxid`s, the proof of work commits to every signature and public key in the block.

## 8.3 Block validity

A block is valid if its header is valid ([04](04-proof-of-work.md) section 4.7) and:

1. It parses exactly with no trailing bytes.
2. `tx_root` matches the transactions.
3. The first transaction is a valid coinbase ([07](07-transactions.md) section 7.4) and no other is.
4. Every other transaction is valid ([07](07-transactions.md) section 7.7 and, for claims, [09](09-redeem.md)) against the UTXO set as updated by earlier transactions in the same block.
5. Block weight ≤ 4,000,000 WU (section 8.4).
6. Coinbase output total ≤ `subsidy(h) + fees`.

## 8.4 Block weight limit

```
weight(block) = 4 · (92 + |tx_count varint|) + Σ weight(tx)
MAX_BLOCK_WEIGHT = 4,000,000 WU
```

Since every byte costs at least 1 WU, a block can never exceed 4,000,000 bytes.

### Why 4,000,000

The limit has to balance two pressures. ML-DSA-65 signatures make transactions about 24 times larger than Bitcoin's, which pushes the limit up if the chain is to carry useful volume. Block storage, bandwidth and propagation time push it down.

All figures below are computed from the parameters, not measured. They assume blocks every 150 seconds (576 per day, 210,384 per year) and full blocks of 1-input, 2-output transactions (5,790 WU, 5,394 bytes).

| Limit (WU) | Payments per block | Payments per second | Bytes per block (full) | Storage per day (full) | Storage per year (full) |
|---|---|---|---|---|---|
| 2,000,000 | 345 | 2.3 | 1.86 MB | 1.07 GB | 392 GB |
| **4,000,000** | **690** | **4.6** | **3.72 MB** | **2.14 GB** | **783 GB** |
| 8,000,000 | 1,381 | 9.2 | 7.45 MB | 4.29 GB | 1,567 GB |

At 4,000,000 WU:

* Throughput is in the same range as Bitcoin's practical rate, despite the much larger signatures.
* Full-chain storage in the worst case (every block full, every year) is under 1 TB per year. About 97.5% of that is witness data (public keys and signatures), which pruned nodes MAY discard after validation, keeping only headers, base data and the UTXO set.
* The largest possible block (4,000,000 bytes, all witness) is small enough to relay quickly with compact block relay (section 8.6).

The limit can be revisited by LIP once real implementations exist and can be measured.

### Signature checks per block

Each signed input costs at least `160 + 3,311 = 3,471` WU (a REF input). So a block contains at most `⌊4,000,000 / 3,471⌋ = 1,152` signature verifications. No separate signature-operation limit is needed in v1.0.

## 8.5 Propagation and stale blocks

If a block takes `d` seconds to reach most of the hash power, other miners keep working on the old tip during that time. With exponentially distributed block times of mean `S = 150` seconds, the chance that a competing block is found during the delay is about

```
P_stale ≈ 1 − e^(−d/S)
```

| Propagation delay d | Stale rate (S = 150 s) | Stale rate (S = 600 s, for comparison) |
|---|---|---|
| 2 s | 1.3% | 0.33% |
| 10 s | 6.4% | 1.7% |
| 30 s | 18.1% | 4.9% |

A shorter block time makes propagation speed four times more important than in a 10 minute chain. High stale rates waste honest work and favor large miners, who never lose their own blocks to delay. This is why Lattice relies on compact block relay and on validating headers first.

## 8.6 Compact block relay

Most transactions in a new block are already in peers' mempools. Sending them again would waste bandwidth, which matters more here because transactions are large.

1. The sender announces the block with `cmpctblock`: the 92-byte header, a random 8-byte `salt`, the full coinbase, and a 6-byte short ID for each other transaction.
2. `short_id = first 6 bytes of TaggedHash("lattice/shortid", block_hash ‖ salt ‖ wtxid)`.
3. The receiver rebuilds the block from its mempool. For any missing transactions, it sends `getblocktxn` with their indexes and receives them in `blocktxn`.

A full block of 690 transactions is announced in about `92 + 8 + ~100 + 690·6 ≈ 4.3 KB` instead of 3.72 MB. With a mempool of 50,000 transactions, the expected number of short ID collisions per block is about `690 · 50,000 / 2⁴⁸ ≈ 1.2 × 10⁻⁷`. A collision only causes a fallback to a full block request.

Nodes SHOULD relay a compact block after checking its header and proof of work, before full validation, to cut per-hop delay. They MUST fully validate before building on it.

## 8.7 Peer-to-peer messages

### Envelope

| Field | Size | Notes |
|---|---|---|
| `magic` | 4 | Mainnet `0x4C 0x41 0x54 0x4D` ("LATM"). Test networks `0x4C 0x41 0x54 0x54` ("LATT"). |
| `command` | 12 | ASCII, zero-padded |
| `length` | 4 | Payload length, u32, at most 8,388,608 (8 MiB) |
| `checksum` | 4 | First 4 bytes of SHA3-256(payload) |
| `payload` | `length` | |

The network magic is also the `network_magic` value in the signature hash ([07](07-transactions.md) section 7.6). The default port is published in the release notes.

### Message types

| Command | Direction | Purpose |
|---|---|---|
| `version` | Both | Protocol version, services, best height, user agent, random nonce (to detect self-connections) |
| `verack` | Both | Acknowledges `version`. No other messages before both sides exchange it. |
| `ping` / `pong` | Both | Liveness check with an 8-byte nonce |
| `getaddr` / `addr` | Both | Request and share known peer addresses (up to 1,000 per message) |
| `getheaders` | Request | Block locator (list of hashes) and stop hash |
| `headers` | Response | Up to 2,000 headers (92 bytes each) |
| `inv` | Announce | Inventory: block hashes or transaction `wtxid`s |
| `getdata` | Request | Request inventory items |
| `notfound` | Response | Requested items not available |
| `block` | Response | Full block |
| `tx` | Response | Full transaction |
| `sendcmpct` | Setup | Opt in to compact block announcements |
| `cmpctblock` | Announce | Compact block (section 8.6) |
| `getblocktxn` / `blocktxn` | Request / Response | Fetch missing transactions of a compact block |
| `feefilter` | Setup | Minimum fee rate (base/WU) for transaction announcements |

Transactions are announced and requested by `wtxid` only.

### Synchronization

New nodes download headers first, validate the proof of work and difficulty of each header, and choose the chain with the most work before fetching block bodies. Headers are cheap: 92 bytes × 210,384 blocks per year ≈ 19.4 MB per year of chain.

### Resource protection

Signature verification is the most expensive check per byte. Nodes SHOULD order checks so that cheap ones fail first:

1. Envelope, size and checksum.
2. For blocks: header proof of work and difficulty before downloading or checking the body.
3. For transactions: parsing, UTXO lookups, address hash checks and fee rate against the mempool minimum, before any ML-DSA verification.

Nodes SHOULD disconnect peers that send invalid blocks or transactions that fail a consensus check, and SHOULD cap mempool size by total weight, evicting the lowest fee rate first.

## 8.8 Transport encryption

v1.0 defines no transport encryption. Lattice blocks and transactions are public data, so the main benefit of encryption would be resisting passive monitoring of who relays what.

An encrypted transport based on elliptic curve key exchange (such as Bitcoin's BIP 324) would protect against observers today but could be decrypted later by a quantum attacker who recorded the traffic. A future LIP may specify a transport that uses ML-KEM-768 (FIPS 203) for key exchange.

## 8.9 Confirmations

The chance that an attacker with a fraction `q` of hash power reverses a payment after `z` confirmations depends on `q` and `z`, not on elapsed time (Nakamoto, section 11). Computed from that formula:

| Attacker share q | z = 6 | z = 12 | z = 24 |
|---|---|---|---|
| 10% | 2.4 × 10⁻⁴ | 9.0 × 10⁻⁸ | 1.3 × 10⁻¹⁴ |
| 25% | 5.0 × 10⁻² | 3.5 × 10⁻³ | 1.9 × 10⁻⁵ |
| 30% | 1.3 × 10⁻¹ | 2.4 × 10⁻² | 8.1 × 10⁻⁴ |

The formula ignores stale blocks, which effectively help the attacker slightly when honest propagation is slow (section 8.5). Services receiving large payments SHOULD wait for at least 24 confirmations (about 1 hour at target spacing).
