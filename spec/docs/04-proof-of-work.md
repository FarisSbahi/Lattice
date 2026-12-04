# 04. Proof of Work

Status: v1.0

## 4.1 Summary

A block is valid only if the SHA3-256 hash of its header, read as a 256-bit big-endian integer, is below the block's target `T`:

```
SHA3-256(header ‖ nonce) < T
```

`header` is the first 84 bytes of the block header and `nonce` is the final 8 bytes. The same 32-byte value is the **block hash**, used as the block's identifier.

SHA3-256 is the fixed-length Keccak-based hash from FIPS 202. It is applied once (no double hashing). SHA3 is not vulnerable to length extension, so a single application is sufficient.

## 4.2 Block header layout

The header is exactly 92 bytes. All integers are little-endian.

| Offset | Size | Field | Type | Description |
|---|---|---|---|---|
| 0 | 4 | `version` | u32 | Header version. 1 in v1.0. |
| 4 | 32 | `prev_hash` | bytes32 | Block hash of the parent block. All zero bytes in the genesis block. |
| 36 | 32 | `tx_root` | bytes32 | Merkle root of the block's transactions ([08](08-blocks-and-network.md) section 8.2) |
| 68 | 8 | `timestamp` | u64 | Seconds since 1970-01-01 00:00:00 UTC |
| 76 | 4 | `bits` | u32 | Compact encoding of the target T (section 4.3) |
| 80 | 4 | `height` | u32 | Block height. Genesis is 0. |
| 84 | 8 | `nonce` | u64 | Free value varied by miners |

```
 0        4                                36                               68        76    80    84        92
 +--------+--------------------------------+--------------------------------+---------+-----+-----+---------+
 |version |           prev_hash            |            tx_root             |timestamp|bits |height|  nonce |
 +--------+--------------------------------+--------------------------------+---------+-----+-----+---------+
 |<------------------------------- header (84 bytes) ------------------------------------------>|<- 8 B ->|
```

Notes:

* `height` is in the header so that the difficulty rule and the subsidy rule can be checked from headers alone, and so that headers at different heights can never be identical.
* An 8-byte nonce gives 2⁶⁴ values per header. Miners who exhaust it change the timestamp or the coinbase extra nonce ([07](07-transactions.md) section 7.4), which changes `tx_root`.
* Header validity requires `height = parent.height + 1` and `bits = NextBits(parent)` as defined in [05](05-difficulty.md).

## 4.3 Target encoding

The target `T` is a 256-bit unsigned integer. It is stored in the 32-bit `bits` field using the same compact form as Bitcoin:

```
bits = E·2²⁴ + M         E: exponent byte (bits 24..31)
                         M: mantissa (bits 0..23)

T = M · 256^(E − 3)      if E ≥ 3
T = M >> (8·(3 − E))     if E < 3
```

Validity rules for `bits`:

1. Bit 23 of `M` (0x800000) MUST be 0. (In Bitcoin it is a sign bit; Lattice forbids it.)
2. `M` MUST be nonzero, so `T > 0`.
3. Encoding MUST be canonical: if `T` fits, the encoder chooses the smallest `E` such that `M ≤ 0x7FFFFF`. Equivalently, for `E > 3`, `M ≥ 0x008000`.
4. `T` MUST NOT exceed `T_max`.

To encode a computed target, the encoder takes the top bytes of `T` and truncates (rounds down). The difficulty algorithm in [05](05-difficulty.md) computes the next target as a full 256-bit integer, encodes it with this rule, and the block MUST carry exactly that encoding. Decoding the encoding gives the target used for the hash check.

### Maximum target

```
bits_max = 0x1F00FFFF
T_max    = 0x00FFFF · 256^(0x1F − 3) = 0xFFFF · 2²²⁴ ≈ 2²⁴⁰
```

At `T_max`, the expected number of hashes per block is

```
2²⁵⁶ / (T_max + 1) ≈ 2³² / 65,535 ≈ 65,537
```

This is the genesis target and the easiest target any block can have.

### Difficulty

For display, difficulty is `D = T_max / T`. Consensus does not use `D`.

### Hash comparison

The 32 bytes of SHA3-256 output `h₀ h₁ … h₃₁` are read as the integer `h₀·2²⁴⁸ + h₁·2²⁴⁰ + … + h₃₁`. Leading zero bytes therefore correspond to a smaller value. The comparison is strict: `hash < T`.

## 4.4 Work and chain selection

The work of a block is the expected number of hashes needed to find it:

```
work(T) = ⌊2²⁵⁶ / (T + 1)⌋
```

The **active chain** is the valid chain with the greatest total work, `Σ work(Tᵢ)` from genesis to tip. Ties are broken in favor of the chain whose tip was received first. Nodes MUST NOT use chain length or block count to choose between chains.

Because difficulty changes every block, an attacker could try to build a chain with many easy blocks. Most-work selection and the timestamp rules in [05](05-difficulty.md) together prevent this from paying off: lowering the target requires slower apparent block times, which the future time limit bounds.

## 4.5 Genesis block

The genesis block has `height = 0`, `prev_hash = 0³²`, `bits = 0x1F00FFFF`, and a single coinbase transaction. Its subsidy output is locked to the provably unspendable address defined in [06](06-monetary-policy.md) section 6.6. The genesis block also creates the Redeem Reserve with a balance of exactly 1,000,000,000 LATTICE ([06](06-monetary-policy.md) section 6.7, [09](09-redeem.md) section 9.7). The reserve is consensus state, not a transaction output, so it does not appear in the genesis block's transactions.

The genesis timestamp, coinbase message, nonce and block hash are published in the release notes of the mainnet release. Nodes hard-code the genesis block hash.

## 4.6 Grover's algorithm and mining

### What Grover gives

Mining is an unstructured search: find a nonce whose hash falls below `T`. Let `N = 2²⁵⁶` be the output space and `p = (T + 1)/2²⁵⁶` the success probability per hash.

| Miner | Expected hash evaluations per block |
|---|---|
| Classical | `1/p` |
| Grover (single quantum device) | about `(π/4)·√(1/p)` quantum evaluations |

Grover's algorithm gives a **quadratic** speedup on this search and no more. It is proven optimal for unstructured search: no quantum algorithm can find a solution with fewer than order `√(1/p)` oracle queries.

### Worked numbers

Take a target such that classical mining needs 2⁷⁰ hashes per block on average (`p = 2⁻⁷⁰`).

* Classical: about 2⁷⁰ ≈ 1.18 × 10²¹ SHA3-256 evaluations.
* Grover: about `(π/4)·2³⁵ ≈ 2.7 × 10¹⁰` evaluations of SHA3-256 **as a reversible quantum circuit**.

The query count looks dramatically lower, but each quantum evaluation is far more expensive than a classical hash:

1. **Circuit cost.** SHA3-256 must run as a reversible circuit on error-corrected logical qubits. Each Keccak-f[1600] permutation becomes a deep circuit, and each Grover iteration needs the hash computed and uncomputed. Error correction multiplies the physical cost by a large factor.
2. **Serial depth.** Grover iterations must run one after another. The `2.7 × 10¹⁰` iterations above are sequential, and the whole run must finish within one block interval (150 seconds on average) to be useful.
3. **Poor parallelization.** Splitting the search across `P` quantum devices gives each one a space `P` times smaller. Each needs `√(1/(pP))` iterations, so the time drops by only `√P` while total work grows to `√(P/p)`. Classical mining, by contrast, scales linearly with hardware.
4. **No early stopping.** A Grover run succeeds with high probability only at its planned end. When another miner finds a block, the run in progress is wasted. Classical miners lose nothing when they switch to a new parent.

### Effect on the network

* Grover does not let anyone forge signatures, reverse transactions without majority work, or create coins. It only changes the cost of producing work.
* The difficulty algorithm responds to any miner's effective hash rate, quantum or not. If quantum miners join, the target falls until blocks again average 150 seconds.
* Because the speedup is quadratic, a quantum miner's relative advantage would **grow** as difficulty rises. In principle, a sufficiently fast quantum miner could gain a disproportionate share of blocks. This is a centralization risk, not a break of the chain, and it is listed in [10](10-security.md) as a known tradeoff.
* This specification does not claim the proof of work is "quantum-proof". It claims that Grover gives at most a quadratic speedup on the search, with the large practical overheads above.

### Hash function security margins

| Property of SHA3-256 | Classical cost | Best known quantum cost |
|---|---|---|
| Preimage | 2²⁵⁶ | about 2¹²⁸ (Grover) |
| Second preimage | 2²⁵⁶ | about 2¹²⁸ (Grover) |
| Collision | 2¹²⁸ (birthday) | 2⁸⁵·³ queries (Brassard-Høyer-Tapp) but with 2⁸⁵·³ quantum memory; with realistic memory, no better than classical |

These margins apply to block hashes, transaction IDs, Merkle roots and addresses.

## 4.7 Header validation checklist

A node accepts a header only if all of the following hold:

1. The header is 92 bytes and `version = 1`.
2. `prev_hash` refers to a known valid header.
3. `height = parent.height + 1`.
4. `bits` is canonical, decodes to `0 < T ≤ T_max`, and equals the value computed by the difficulty rule in [05](05-difficulty.md).
5. `SHA3-256(header[0..84] ‖ nonce) < T`.
6. The timestamp rules in [05](05-difficulty.md) section 5.6 hold.

Transaction-level checks happen when the full block is received ([08](08-blocks-and-network.md)).
