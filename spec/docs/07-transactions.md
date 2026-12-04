# 07. Transactions and Addresses

Status: v1.0

## 7.1 Ledger model

Lattice uses an unspent transaction output (UTXO) model.

* Every output has a value (in base units) and a lock: an address version and a 32-byte address hash.
* A transaction consumes existing unspent outputs (inputs) and creates new ones (outputs).
* To spend an output locked to address hash `A`, the input's witness must provide an ML-DSA-65 public key `pk` with `AddrHash(pk) = A` and a valid signature by that key.
* There is no scripting language in v1.0. Each output is locked to exactly one key. Multi-signature and time-locked outputs are left for future LIPs; the address version byte reserves room for them.

Because outputs store only a 33-byte lock, not a 1,952-byte public key, the UTXO set stays compact. An entry needs the outpoint (36 bytes), value (8), lock (33) and creation height with a coinbase flag (4), about 81 bytes before indexing overhead.

## 7.2 Encoding primitives

| Name | Encoding |
|---|---|
| u8, u32, u64 | Unsigned little-endian integers of 1, 4, 8 bytes |
| bytes32 | 32 raw bytes |
| varint | CompactSize: value < 0xFD as 1 byte; ≤ 0xFFFF as 0xFD then u16; ≤ 0xFFFFFFFF as 0xFE then u32; otherwise 0xFF then u64. MUST use the shortest form. |

### Tagged hashes

```
TaggedHash(tag, x) = SHA3-256( u8(len(tag)) ‖ tag ‖ x )
```

`tag` is an ASCII string. Tags used in this specification:

| Tag | Used for |
|---|---|
| `lattice/txid/v1` | Transaction ID |
| `lattice/wtxid/v1` | Witness transaction ID |
| `lattice/amounts/v1` | Commitment to spent amounts |
| `lattice/sighash/v1` | Message signed by each input |
| `lattice/addr/v1` | Address hash |
| `lattice/merkle/leaf`, `lattice/merkle/node` | Merkle trees ([08](08-blocks-and-network.md)) |
| `lattice/claim/leaf`, `lattice/claim/sighash/v1` | Redemption ([09](09-redeem.md)) |

Distinct tags guarantee that a hash computed for one purpose can never be valid for another.

## 7.3 Transaction format

A transaction has a **base** part and a **witness** part. The full serialization is `base ‖ witness`.

### Base part

| Field | Type | Size (bytes) | Notes |
|---|---|---|---|
| `version` | u32 | 4 | 1 = standard transaction, 2 = redemption claim ([09](09-redeem.md)) |
| `input_count` | varint | 1 to 9 | At least 1 for version 1 |
| `inputs` | Input[] | 40 each | See below |
| `output_count` | varint | 1 to 9 | At least 1 |
| `outputs` | Output[] | 41 each | See below |
| `locktime` | u32 | 4 | Minimum block height at which the transaction is valid. 0 = no lock. |

**Input** (40 bytes):

| Field | Type | Size | Notes |
|---|---|---|---|
| `prev_txid` | bytes32 | 32 | ID of the transaction being spent |
| `prev_index` | u32 | 4 | Output index in that transaction |
| `sequence` | u32 | 4 | Reserved for relative lock times in a future LIP. Ignored by v1.0 consensus. Policy: 0xFFFFFFFF. |

**Output** (41 bytes):

| Field | Type | Size | Notes |
|---|---|---|---|
| `value` | u64 | 8 | Base units, 0 < value ≤ MAX_MONEY |
| `addr_version` | u8 | 1 | 0x00 = single ML-DSA-65 key. Other values are invalid in v1.0 except 0xFF in the genesis coinbase ([06](06-monetary-policy.md) section 6.6). |
| `addr_hash` | bytes32 | 32 | `AddrHash(pk)` |

### Witness part

One witness item per input, in input order. Each starts with a type byte.

| `wtype` | Layout | Size | Meaning |
|---|---|---|---|
| 0x00 FULL | `pk` (1,952) ‖ `sig` (3,309) | 5,262 bytes incl. type | Public key and signature |
| 0x01 REF | `ref` (varint) ‖ `sig` (3,309) | 3,311 bytes incl. type for ref < 253 | Reuse the public key of input `ref`, which MUST be earlier in this transaction and of type FULL |
| 0x02 COINBASE | `len` (varint, 0 to 100) ‖ `data` | 2 to 102 bytes | Coinbase only. Arbitrary data, used as extra nonce. |

Public keys and signatures have fixed lengths, so no length prefixes are needed for them.

### Byte map of a one-input, two-output transaction

```
offset  size  field
0       4     version = 1
4       1     input_count = 1
5       32    inputs[0].prev_txid
37      4     inputs[0].prev_index
41      4     inputs[0].sequence
45      1     output_count = 2
46      8     outputs[0].value
54      1     outputs[0].addr_version = 0x00
55      32    outputs[0].addr_hash
87      8     outputs[1].value
95      1     outputs[1].addr_version = 0x00
96      32    outputs[1].addr_hash
128     4     locktime
---- base ends at 132 ----
132     1     witness[0].wtype = 0x00
133     1952  witness[0].pk
2085    3309  witness[0].sig
---- total 5,394 bytes ----
```

## 7.4 Coinbase transaction

The first transaction in every block, and only that one, is the coinbase:

* `version = 1`, exactly one input with `prev_txid = 0³²` and `prev_index = 0xFFFFFFFF`.
* Its witness item has `wtype = 0x02`.
* `locktime` MUST equal the block height. This makes every coinbase base serialization, and so every coinbase txid, unique.
* Total output value MUST NOT exceed `subsidy(h) + fees`.
* Coinbase outputs mature after 100 blocks ([06](06-monetary-policy.md) section 6.5).

## 7.5 Transaction IDs

```
txid  = TaggedHash("lattice/txid/v1",  base)
wtxid = TaggedHash("lattice/wtxid/v1", base ‖ witness)
```

Inputs reference outputs by `txid`. Because the txid excludes the witness, changing a signature (for example re-signing with hedged ML-DSA, which gives a different valid signature each time) never changes the txid. Chains of unconfirmed transactions are therefore safe to build.

The block's `tx_root` commits to `wtxid`s, so the full transaction including signatures is committed by proof of work ([08](08-blocks-and-network.md)).

## 7.6 Signature hash

For input `i` of a transaction with `n` inputs, the signer signs the 32-byte message:

```
amounts  = TaggedHash("lattice/amounts/v1", u64(v₀) ‖ u64(v₁) ‖ … ‖ u64(vₙ₋₁))
sighashᵢ = TaggedHash("lattice/sighash/v1",
                       network_magic (4 bytes)
                     ‖ txid (32)
                     ‖ u32(i)
                     ‖ amounts (32)
                     ‖ u8(spent_addr_version) ‖ spent_addr_hash (32))
```

where `vⱼ` is the value of the output spent by input `j`.

Then:

```
sigᵢ = ML-DSA-65.Sign(sk, sighashᵢ, ctx = "lattice/tx/v1")
```

What this commits to:

| Item | How |
|---|---|
| All inputs, outputs, version, locktime | Through `txid` |
| Which input is being signed | `i` |
| Values of all spent outputs | `amounts`, so an offline signer cannot be misled about the fee |
| The lock being satisfied | `spent_addr_version`, `spent_addr_hash` |
| The network | `network_magic`, so mainnet signatures are invalid on test networks |

Only one signature mode exists in v1.0 (equivalent to Bitcoin's SIGHASH_ALL). Partial-signing modes can be added by LIP.

## 7.7 Validation rules

A non-coinbase transaction with `version = 1` is valid in a block at height `h` only if:

1. It parses exactly, with no trailing bytes, and all varints are minimal.
2. `input_count ≥ 1` and `output_count ≥ 1`.
3. Every input refers to an unspent output in the UTXO set (or created earlier in the same block), and no output is spent twice within the block.
4. Coinbase outputs being spent have at least 100 confirmations.
5. Every output has `addr_version = 0x00` and `0 < value ≤ MAX_MONEY`; the sum of outputs is ≤ MAX_MONEY.
6. `Σ input values ≥ Σ output values`. The difference is the fee.
7. `locktime ≤ h`.
8. For each input `i`:
   * If `wtype = 0x00`: `TaggedHash("lattice/addr/v1", pk) = spent_addr_hash`.
   * If `wtype = 0x01`: `ref < i`, input `ref` has `wtype = 0x00`, and the referenced `pk` hashes to this input's `spent_addr_hash`.
   * `ML-DSA-65.Verify(pk, sighashᵢ, sigᵢ, "lattice/tx/v1")` returns true.
9. The transaction weight (section 7.9) is at most 400,000.

## 7.8 Addresses

### Address hash

```
AddrHash(pk) = TaggedHash("lattice/addr/v1", pk)       # pk is the 1,952-byte encoding
```

A 32-byte hash is used, not 20 bytes, for two reasons:

| Attack | 160-bit hash | 256-bit hash |
|---|---|---|
| Classical collision (relevant for addresses created by two parties) | 2⁸⁰ | 2¹²⁸ |
| Quantum preimage (Grover) | 2⁸⁰ | 2¹²⁸ |

### Text format

Addresses are written in Bech32m (BIP 350):

* Human-readable part: `lat` for mainnet, `tlat` for test networks.
* Separator: `1`.
* Data: one 5-bit value for `addr_version` (0 for v0), then the 32-byte hash converted from 8-bit to 5-bit groups (52 groups, last group zero-padded).
* Checksum: 6 characters, Bech32m constant `0x2bc830a3`.

A mainnet address is always `3 + 1 + 1 + 52 + 6 = 63` characters and begins with `lat1`. Because the version 0 is encoded as `q`, all v0 mainnet addresses begin with `lat1q`.

Example (computed from a public key of 1,952 zero bytes, for illustration only; no one holds a key for it):

```
addr_hash = 0280973badf5935822a979759bb856de703d72f61e2ae1b40d87fe2ae5c33e0a
mainnet   = lat1qq2qfwwad7kf4sg4f096ehwzkmecr6uhkrc4wrdqdsllz4ewr8c9q3key08
test      = tlat1qq2qfwwad7kf4sg4f096ehwzkmecr6uhkrc4wrdqdsllz4ewr8c9q6ea6sj
```

Checksum properties (from the Bech32 design): any error affecting up to 4 characters is always detected in strings of up to 89 characters, and the chance that a random error goes undetected is about 1 in 10⁹. Wallets MUST reject addresses with mixed case, a wrong prefix, a bad checksum, an unknown version, or a data length other than 32 bytes.

### Exposure of public keys

Until an address is spent from, only its hash is on chain. When it is spent from, the 1,952-byte public key becomes public. Unlike with elliptic curve keys, this exposure is not expected to help a quantum attacker, because recovering an ML-DSA secret key from its public key is an MLWE problem. Wallets SHOULD still use a fresh address for change and for each receipt, for privacy and to limit the damage if a future weakness is found in ML-DSA.

## 7.9 Weight and fees

### Weight

```
weight(tx) = 4 · |base| + |witness|
```

| Component | Bytes | Weight units (WU) |
|---|---|---|
| Fixed overhead (version, 2 counts, locktime) | 10 | 40 |
| Input outpoint and sequence | 40 | 160 |
| Witness FULL (type + pk + sig) | 5,262 | 5,262 |
| Witness REF (type + ref + sig) | 3,311 | 3,311 |
| Output | 41 | 164 |

Typical transactions:

| Shape | Size (bytes) | Weight (WU) |
|---|---|---|
| 1 input, 2 outputs | 5,394 | 5,790 |
| 2 inputs from different addresses, 2 outputs | 10,696 | 11,212 |
| 2 inputs from the same address, 2 outputs | 8,745 | 9,261 |

(For 2 inputs: base = 10 + 80 + 82 = 172 bytes, weight 688.)

Why the witness discount: inputs and outputs change the UTXO set, which every node keeps forever. Public keys and signatures are checked once and then only needed to re-validate history, so nodes may prune them. Counting witness bytes at 1 WU and base bytes at 4 WU steers fees toward the long-term cost each byte imposes.

### Fees

* `fee = Σ inputs − Σ outputs`.
* Fee rate is measured in base units per weight unit (`base/WU`).
* Miners choose transactions, typically by fee rate.
* **Policy** (not consensus) minimum relay fee: 1 base/WU. At that rate a 1-input, 2-output payment pays 5,790 base units (0.0000579 LATTICE).
* **Policy** dust limit: an output is non-standard if its value is below the cost of spending it at three times the minimum relay fee, `3 · (160 + 5,262) = 16,266` base units.

Policy values can change without a fork; consensus rules cannot.
