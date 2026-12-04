# 09. Redeeming $LATTICE (Solana) for LATTICE

Status: v1.0

## 9.1 Summary

$LATTICE is an SPL token on Solana. LATTICE is the native coin of the Lattice chain. This document specifies a one-way, one-for-one path from the first to the second:

1. **Burn and bind (Solana).** The holder burns $LATTICE in a Solana transaction that also carries a memo naming their Lattice address. The holder's Solana key signs both together.
2. **Snapshot (epochs).** At the end of each claim epoch, the finalized burns are collected into a Merkle tree. The root and total are added to Lattice consensus.
3. **Claim (Lattice).** The holder submits a claim transaction on Lattice with a Merkle proof and an ML-DSA-65 signature from the bound address. The chain pays the burned amount from the Redeem Reserve created in the genesis block.

| Property | How it is achieved |
|---|---|
| 1:1 | Each burned unit maps to exactly one unit of LATTICE (after decimal scaling, section 9.3) |
| No double redemption | Tokens are destroyed on Solana; each burn can be claimed once on Lattice (claimed-leaf set) |
| Binding cannot be redirected | The Lattice address is fixed in a Solana transaction signed by the token owner, before the snapshot |
| Claims cannot be stolen in transit | A claim must be signed by the ML-DSA-65 key of the bound address |
| Fully funded from day one | The genesis Redeem Reserve holds 1,000,000,000 LATTICE, equal to the whole $LATTICE supply |
| Mining untouched | Claims never draw on the block subsidy; miners always receive the full subsidy |
| Bounded in time | Claims are accepted for 1,051,200 blocks (about 5 years); the unclaimed remainder is then permanently unspendable |

The path is one way. This specification does not define moving LATTICE back to Solana.

## 9.2 Why burn-and-claim, not a balance snapshot

A simpler design would read every $LATTICE balance at a single Solana slot and let each holder claim that amount. It was rejected:

| Issue | Balance snapshot | Burn-and-claim |
|---|---|---|
| Tokens keep trading on Solana after redemption | Yes, the same tokens exist twice | No, redeemed tokens are destroyed |
| Who chooses the Lattice address | The holder, at claim time, proving ownership with an Ed25519 signature | The holder, at burn time, inside the burn transaction |
| Needs Ed25519 verification on Lattice | Yes | No |
| Exposure to a future quantum attacker | A quantum attacker who can forge Ed25519 signatures could claim any unclaimed balance | The binding is fixed in Solana history before the snapshot; forging Ed25519 later cannot change it |
| Holders can redeem at different times | Only once | Every epoch |

The key point: Solana addresses are Ed25519 public keys, always visible. Any design that asks Lattice to trust an Ed25519 signature at claim time inherits Ed25519's quantum risk. Burn-and-claim moves the Ed25519 signature to Solana, before the snapshot, where it is ordered and finalized by Solana consensus.

## 9.3 Parameters

| Name | Meaning | Value |
|---|---|---|
| `MINT` | The $LATTICE SPL mint address | Published in the release notes |
| `MINT_SUPPLY` | Total token supply of `MINT` | 1,000,000,000 $LATTICE (pump.fun standard) |
| `d_sol` | Decimals of `MINT` | Read from the mint account. MUST be ≤ 8. |
| `SCALE` | `10^(8 − d_sol)` | Base units of LATTICE per smallest SPL unit |
| `NET` | Network label in memos | `main` for mainnet, `test` for test networks |
| `RESERVE_INITIAL` | Redeem Reserve balance at genesis | 1,000,000,000 LATTICE = 100,000,000,000,000,000 base units |
| `CLAIM_WINDOW` | First height at which claims are no longer valid | 1,051,200 (about 5 years at 150 s per block) |
| Max Merkle proof length | | 32 siblings |

If `d_sol = 6`, one smallest SPL unit (0.000001 $LATTICE) equals 100 base units (0.000001 LATTICE). The value is the same; only the precision differs.

Whatever `d_sol` is, the whole mint supply converts to exactly the reserve: `1,000,000,000 · 10^d_sol · SCALE = 1,000,000,000 · 10⁸ = RESERVE_INITIAL` base units.

## 9.4 Step 1: Burn and bind on Solana

The holder submits one Solana transaction containing:

1. A `BurnChecked` instruction of the SPL Token program (or Token-2022 if `MINT` uses it) that burns amount `a > 0` of `MINT` from a token account owned by the holder, with the holder as the burn authority.
2. A `Memo` instruction (SPL Memo program) whose data is exactly the ASCII string:

```
LATTICE-REDEEM:v1:<NET>:<address>
```

For example:

```
LATTICE-REDEEM:v1:main:lat1qq2qfwwad7kf4sg4f096ehwzkmecr6uhkrc4wrdqdsllz4ewr8c9q3key08
```

(The address above is the illustration from [07](07-transactions.md) section 7.8. No one holds its key. Never burn to it.)

The holder's Ed25519 key signs the Solana transaction message, which covers both instructions. This signed message is the binding: it says "these tokens are destroyed, and their LATTICE belongs to this Lattice address".

A burn record is **valid** if all of these hold:

* The transaction succeeded and its slot is finalized.
* It contains exactly one `BurnChecked` for `MINT` and exactly one memo matching the format above.
* The memo's `<NET>` matches the network, and `<address>` is a valid v0 Lattice address for that network (correct prefix, checksum, version and length).
* The burn authority is a signer of the transaction.

Wallets and redemption tools MUST validate the Lattice address (checksum and prefix) **before** asking the user to sign the burn. The burn cannot be undone.

### Burns without a valid binding

A burn of `MINT` that lacks a valid memo still destroys tokens. Such burns are listed as **unbound** in each epoch's published data (section 9.5). The owner can bind one later by signing, with the burn authority's Ed25519 key, the off-chain message:

```
LATTICE-BIND:v1:<NET>:<solana tx signature, base58>:<address>
```

A valid late binding is included in the next epoch's tree. Late binding relies on an Ed25519 signature made after the burn, so it carries the quantum risk described in section 9.2. It is a recovery path for mistakes, and it ends with the claim window (section 9.7) at the latest. It SHOULD be closed earlier by LIP if quantum attacks on Ed25519 come to be considered practical before then.

## 9.5 Step 2: Snapshot epochs

Claims are processed in **epochs**. Epoch `e` covers finalized Solana slots in the range `(start_e, end_e]`, with `start_{e+1} = end_e`.

After `end_e` is finalized, the epoch data is built:

1. Collect every valid burn record in the slot range, plus valid late bindings received for earlier unbound burns.
2. Sort by Solana slot, then by transaction position within the block.
3. For each record compute the leaf:

```
amount_lat = a · SCALE

leaf = TaggedHash("lattice/claim/leaf",
                  u16(e)
                ‖ solana_tx_signature (64 bytes)
                ‖ owner (32 bytes, the burn authority's public key)
                ‖ u64(amount_lat)
                ‖ u8(addr_version)
                ‖ addr_hash (32 bytes))
```

4. Build the Merkle root with the construction of [08](08-blocks-and-network.md) section 8.2 (leaf values above, node tag `lattice/merkle/node`, odd nodes carried up).
5. Publish the **epoch record** and the full list of leaves:

| Field | Type |
|---|---|
| `epoch` | u16 |
| `start_slot`, `end_slot` | u64, u64 |
| `leaf_count` | u32 |
| `total_amount` | u64, sum of `amount_lat` over all leaves |
| `root` | bytes32 |
| `activation_height` | u32, Lattice height from which claims against this root are valid |

Epoch records are added to Lattice consensus through a node software release that lists them. Each record is part of the consensus rules from its `activation_height` on.

A set of epoch records is valid only if:

* every record has `activation_height < CLAIM_WINDOW`, and
* the sum of `total_amount` over all records is at most `RESERVE_INITIAL`.

The second rule always holds for honest records, because no more than 1,000,000,000 $LATTICE exist to be burned. It is checked anyway, so that a faulty record can never promise more than the reserve holds.

### Verifiability

Every input to an epoch record is public Solana ledger data. Anyone can rebuild the leaves, root and total from a Solana archive node and compare. Node operators SHOULD do this before running a release that adds a new epoch record. A record that cannot be reproduced MUST be treated as invalid and reported.

## 9.6 Step 3: Claim on Lattice

A claim is a transaction with `version = 2`.

### Byte layout

**Base part:**

| Field | Type | Size |
|---|---|---|
| `version` | u32 | 4, value 2 |
| `epoch` | u16 | 2 |
| `leaf_index` | u32 | 4 |
| `solana_tx_signature` | bytes | 64 |
| `owner` | bytes32 | 32 |
| `amount_lat` | u64 | 8 |
| `addr_version` | u8 | 1 |
| `addr_hash` | bytes32 | 32 |
| `proof_count` | u8 | 1, at most 32 |
| `proof` | bytes32[] | 32 · `proof_count` |
| `output_count` | varint | 1 to 9 |
| `outputs` | Output[] | 41 each ([07](07-transactions.md) section 7.3) |
| `locktime` | u32 | 4 |

**Witness part:** exactly one item of type `0x00` FULL (public key and signature, 5,262 bytes).

For an epoch of up to 2²⁰ (about one million) leaves, the proof has at most 20 siblings. A claim with one output then has a base of `4 + 2 + 4 + 64 + 32 + 8 + 1 + 32 + 1 + 640 + 1 + 41 + 4 = 834` bytes and a weight of `4 · 834 + 5,262 = 8,598` WU.

### Signature

```
sighash = TaggedHash("lattice/claim/sighash/v1", network_magic ‖ txid)
sig     = ML-DSA-65.Sign(sk, sighash, ctx = "lattice/claim/v1")
```

`txid` is computed as for any transaction ([07](07-transactions.md) section 7.5), over the base part.

### Merkle proof verification

```
VerifyProof(leaf, index, count, proof):
  h ← leaf; i ← index; n ← count; p ← 0
  while n > 1:
    if i is even and i = n − 1:          # last node on an odd level: carried up
      (no sibling consumed)
    else if i is even:
      h ← TaggedHash("lattice/merkle/node", h ‖ proof[p]); p ← p + 1
    else:
      h ← TaggedHash("lattice/merkle/node", proof[p] ‖ h); p ← p + 1
    i ← ⌊i / 2⌋; n ← ⌈n / 2⌉
  return h = root and p = len(proof)
```

### Validity rules

A claim is valid in a block at height `h` only if:

1. An epoch record for `epoch` exists with `activation_height ≤ h`.
2. `leaf_index < leaf_count` of that record, and `VerifyProof` succeeds against its `root` and `leaf_count`.
3. The leaf hash is not in the **claimed set**. On inclusion, it is added. (The claimed set is part of the chain state, like the UTXO set, and is restored on reorganization.)
4. `addr_version = 0x00` and `TaggedHash("lattice/addr/v1", pk) = addr_hash`.
5. `ML-DSA-65.Verify(pk, sighash, sig, "lattice/claim/v1")` is true.
6. `output_count ≥ 1`, every output is valid ([07](07-transactions.md) section 7.7 rule 5), and `Σ outputs ≤ amount_lat`. The difference is the fee.
7. `h < CLAIM_WINDOW` (section 9.7).
8. `amount_lat ≤ B`, the reserve balance at that point in the block. After inclusion, `B` decreases by `amount_lat`.
9. `locktime ≤ h`, and weight ≤ 400,000 WU.

Only the holder of the bound address's ML-DSA key can sign the claim, so a copied proof is useless to anyone else. The signer chooses the outputs, so they can pay a fee and send the coins wherever they like in the same step.

## 9.7 The Redeem Reserve

### Creation

The genesis block creates the Redeem Reserve with balance `B = RESERVE_INITIAL = 1,000,000,000 LATTICE`. This matches the 1,000,000,000 $LATTICE supply one for one, so the reserve can pay every burn in full, at any time inside the claim window. There is no waiting for funding and no queue.

The reserve is a balance in consensus state, not a UTXO. Nobody holds a key to it. It is released only by claims that pass every rule in section 9.6. It is restored on reorganization, like the UTXO set and the claimed set.

### State

| Symbol | Meaning |
|---|---|
| `Claimed(h)` | Total `amount_lat` of claims included up to and including block `h` |
| `B(h)` | Reserve balance after block `h`: `RESERVE_INITIAL − Claimed(h)` while `h < CLAIM_WINDOW`, and 0 from `CLAIM_WINDOW` on |

Because epoch records may never total more than `RESERVE_INITIAL` (section 9.5), and each leaf can be claimed once, `Claimed(h) ≤ RESERVE_INITIAL` always holds and rule 8 of section 9.6 never rejects an honest claim.

### Claim window and the unclaimed remainder

Claims are valid only in blocks at heights `h < CLAIM_WINDOW = 1,051,200`. That is 1,051,200 blocks from genesis: `1,051,200 · 150 s = 157,680,000 s = 1,825 days`, which is 5 years of 365 days at the target spacing. Real time may differ a little, because actual block times vary around the target.

At height `CLAIM_WINDOW`, the remaining balance `RESERVE_INITIAL − Claimed(CLAIM_WINDOW − 1)` becomes permanently unspendable. Consensus sets `B` to 0, and no rule can ever release those coins again. They are burned by consensus: they count toward the 1,084,000,000 upper bound in [06](06-monetary-policy.md) section 6.8 but never circulate.

Why this rule:

| Option | Outcome |
|---|---|
| Claims open forever | Rejected. The supply would never be final, and a large unclaimed balance would stay exposed forever to the Ed25519 quantum risk of late bindings (section 9.4) and to any future fault in epoch records. |
| Give the remainder to miners or a fund | Rejected. It changes who receives coins after the fact, and someone would have to control or schedule the payout. |
| Fixed window from genesis, then burn the remainder | **Chosen.** The deadline is known to everyone from block 0, needs no extra trust, and leaves a final, predictable supply. |

The window is counted in blocks from genesis, not from the first epoch record, so the deadline does not depend on any release. Five years gives holders who are slow to act or keep tokens in cold storage ample time, and it puts a hard end on the late binding path and its Ed25519 exposure.

Requirements around the deadline:

* Wallets and redemption tools MUST show the claim deadline (height and estimated date) before asking the user to sign a burn, and MUST refuse to build a burn whose epoch cannot activate before `CLAIM_WINDOW`.
* The last epoch record SHOULD have an `activation_height` at least 34,560 blocks (about 60 days) before `CLAIM_WINDOW`, so holders in that epoch still have time to claim.
* A burn on Solana that is not claimed in time is lost. Tokens burned on Solana cannot be restored.

### Effect on miners

None. Miners receive `subsidy(h) + fees` from the first block, as in [06](06-monetary-policy.md). Claim fees are part of `fees(block)`, so claims add to miner income.

## 9.8 Resolved issue OI-1: supply fit

Draft v0.1 funded redemption from half of each block's subsidy and recorded open issue OI-1: if the $LATTICE supply was larger than about 42,000,000, full one-for-one redemption would not fit under the 84,000,000 cap.

v1.0 resolves OI-1. The $LATTICE supply is 1,000,000,000, so redemption is funded by a genesis Redeem Reserve of the same size (section 9.7). The reserve share of the block subsidy is removed. Total maximum supply is 1,084,000,000 LATTICE, and the mined cap is still 84,000,000 ([06](06-monetary-policy.md) section 6.8).

## 9.9 Security notes

1. **Trust in epoch records.** Lattice nodes cannot read Solana directly. Epoch records enter consensus through software releases. This is a trust point. It is limited by the fact that every record can be rebuilt from public Solana data (section 9.5), and by the rule that a claim can only pay the address bound in Solana history.
2. **Finality.** Only finalized Solana slots may be included. An epoch's `end_slot` SHOULD be at least several minutes older than the time the record is built.
3. **No double claims.** Tokens are destroyed on Solana, and each leaf can be claimed once on Lattice. Two burns are separate leaves even if they have the same amount and address, because the Solana transaction signature differs.
4. **Cross-network replay.** The memo names the network, addresses for mainnet and test networks have different prefixes, and the claim signature hash includes the network magic.
5. **Front-running.** A third party who sees a claim in the mempool cannot redirect it: changing the outputs changes the `txid`, which invalidates the ML-DSA signature.
6. **Mint supply changes.** The reserve matches a `MINT` supply of 1,000,000,000. If new tokens could be minted, they could be burned for claims and compete with existing holders for the reserve. Node operators SHOULD confirm from the mint account that the mint authority is disabled. Even if it were not, the epoch record rule caps total claims at `RESERVE_INITIAL`, so no claim can release LATTICE beyond the reserve.
7. **Deadline.** Claims at or after `CLAIM_WINDOW` are invalid, and the unclaimed reserve is gone. This is intentional (section 9.7).
8. **Lost bindings.** A burn bound to a valid address whose key the holder does not control cannot be recovered. The checksum catches typing errors but not a wrong, well-formed address.
9. **Quantum timing.** Before burning, $LATTICE held on Solana has Solana's exposure (Ed25519). After the burn is finalized and bound, the claim is protected by ML-DSA-65. Holders who want post-quantum protection should complete the burn while Ed25519 is still considered secure.

## 9.10 Phishing warning

Redemption is a target for scams. A genuine redemption flow, as specified here:

* **Never** asks for a Solana seed phrase, a Solana private key, or a Lattice seed or secret key.
* **Never** asks you to *send* $LATTICE to someone's wallet. Redemption is a **burn** from your own account, shown by your wallet as a burn instruction for the $LATTICE mint.
* **Always** puts your own `lat1…` address in the memo. Before signing, check that the memo shows the address your own Lattice wallet generated.
* **Never** charges a separate fee paid to a wallet address. The only costs are the Solana network fee for the burn and the Lattice fee you choose inside your own claim.
* Cannot speed up a claim for payment, and cannot extend the deadline. A claim is payable as soon as its epoch record is active, and the claim window is fixed by consensus (section 9.7).

If a site, message or person asks for any of the above, it is not following this specification.
