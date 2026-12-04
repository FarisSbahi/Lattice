# 03. Signatures: ML-DSA-65

Status: v1.0

Lattice uses **ML-DSA-65** as specified in NIST FIPS 204 (Module-Lattice-Based Digital Signature Standard, August 2024). This document summarizes the algorithm, fixes how Lattice calls it, and explains the effect of its sizes on transactions. Where this summary and FIPS 204 differ, FIPS 204 is authoritative.

## 3.1 Parameter set

| Symbol | Meaning | ML-DSA-65 value |
|---|---|---|
| n | Polynomial degree | 256 |
| q | Modulus | 8,380,417 = 2²³ − 2¹³ + 1 |
| d | Bits dropped from t | 13 |
| (k, l) | Matrix A has k rows, l columns of ring elements | (6, 5) |
| η | Bound on secret coefficients, s₁, s₂ ∈ [−η, η] | 4 |
| τ | Number of ±1 coefficients in challenge c | 49 |
| β | τ·η, bound on ‖c·sᵢ‖∞ | 196 |
| γ₁ | Range of the masking vector y | 2¹⁹ = 524,288 |
| γ₂ | Low-order rounding range, (q − 1)/32 | 261,888 |
| ω | Maximum number of 1s in the hint h | 55 |
| λ | Collision strength of c̃ (bits) | 192 |
| NIST category | | 3 |

Derived sizes:

| Object | Formula | Bytes |
|---|---|---|
| Public key pk = (ρ, t₁) | 32 + 32·k·(bitlen(q − 1) − d) = 32 + 32·6·10 | **1,952** |
| Secret key sk = (ρ, K, tr, s₁, s₂, t₀) | 32 + 32 + 64 + 32·(l + k)·bitlen(2η) + 32·d·k = 128 + 32·11·4 + 32·13·6 | **4,032** |
| Signature σ = (c̃, z, h) | λ/4 + l·32·(1 + bitlen(γ₁ − 1)) + ω + k = 48 + 5·32·20 + 55 + 6 | **3,309** |

Breakdown of the signature: c̃ is 48 bytes, z is 3,200 bytes (5 polynomials × 256 coefficients × 20 bits), h is 61 bytes.

## 3.2 Notation

* `R_q = ℤ_q[X]/(X²⁵⁶ + 1)`. Bold lowercase letters are vectors over `R_q`; `A` is a `k × l` matrix over `R_q`.
* `‖w‖∞` is the largest absolute coefficient of `w`, with coefficients taken in the centered range `(−q/2, q/2]`.
* `H(x, len)` is SHAKE256 with output length `len` bytes. `G` is SHAKE128 (used inside ExpandA).
* `Power2Round`, `HighBits`, `LowBits`, `MakeHint`, `UseHint`, `SampleInBall`, `ExpandA`, `ExpandS`, `ExpandMask` are as defined in FIPS 204.

## 3.3 Key generation

```
ML-DSA.KeyGen():
  ξ ← 32 random bytes
  (ρ, ρ', K) ← H(ξ ‖ k ‖ l, 128)          # 32, 64, 32 bytes
  Â ← ExpandA(ρ)                          # A in NTT form, k×l
  (s₁, s₂) ← ExpandS(ρ')                  # coefficients in [−4, 4]
  t ← A·s₁ + s₂
  (t₁, t₀) ← Power2Round(t, d = 13)       # t = t₁·2¹³ + t₀
  pk ← pkEncode(ρ, t₁)                    # 1,952 bytes
  tr ← H(pk, 64)
  sk ← skEncode(ρ, K, tr, s₁, s₂, t₀)     # 4,032 bytes
  return (pk, sk)
```

The 32-byte seed `ξ` determines the key pair. Lattice wallets SHOULD store `ξ` (or a value it is derived from) and regenerate `sk` when needed, rather than storing the 4,032-byte encoded key. Wallet seed derivation is out of scope for v1.0 (see [10](10-security.md)).

The public key reveals `t₁`, the high bits of `t = A·s₁ + s₂`. Under the MLWE assumption, `t` is indistinguishable from uniform, so `pk` gives no useful information about `s₁` or `s₂`.

## 3.4 Signing

Lattice uses the **pure** ML-DSA mode (not HashML-DSA), with a context string.

```
ML-DSA.Sign(sk, M, ctx):
  M' ← 0x00 ‖ len(ctx) ‖ ctx ‖ M
  rnd ← 32 random bytes                   # hedged; or 32 zero bytes for deterministic
  return Sign_internal(sk, M', rnd)

Sign_internal(sk, M', rnd):
  μ ← H(tr ‖ M', 64)
  ρ'' ← H(K ‖ rnd ‖ μ, 64)
  κ ← 0
  loop:
    y ← ExpandMask(ρ'', κ)                # coefficients in [−γ₁ + 1, γ₁]
    w ← A·y
    w₁ ← HighBits(w, 2γ₂)                  # each coefficient in [0, 15]
    c̃ ← H(μ ‖ w1Encode(w₁), 48)
    c ← SampleInBall(c̃)                   # 49 coefficients ±1, rest 0
    z ← y + c·s₁
    r₀ ← LowBits(w − c·s₂, 2γ₂)
    if ‖z‖∞ ≥ γ₁ − β or ‖r₀‖∞ ≥ γ₂ − β:  κ ← κ + l; continue
    h ← MakeHint(−c·t₀, w − c·s₂ + c·t₀, 2γ₂)
    if ‖c·t₀‖∞ ≥ γ₂ or (number of 1s in h) > ω:  κ ← κ + l; continue
    return σ = sigEncode(c̃, z mod± q, h)
```

### Rejection sampling

The response `z = y + c·s₁` depends on the secret `s₁`. If it were published without checks, many signatures would reveal `s₁` statistically.

Because `c` has exactly τ = 49 nonzero coefficients, each ±1, and every coefficient of `s₁` lies in `[−η, η]`, each coefficient of `c·s₁` is bounded:

```
‖c·s₁‖∞ ≤ τ·η = 49·4 = 196 = β
```

The signer only releases `z` when `‖z‖∞ < γ₁ − β`. For any `z` in that box, there is exactly one `y` in the masking range for each possible value of `c·s₁`, so every allowed `z` is equally likely no matter what `s₁` is. The published `z` is uniform on the box and independent of the secret. The same reasoning applies to `r₀` with `s₂` and bound `γ₂ − β`.

This is the "Fiat-Shamir with aborts" technique (Lyubashevsky). The cost is that signing loops.

### Expected number of iterations

Each coefficient check passes with probability close to `1 − β/γ`, so the two main checks pass with probability approximately:

```
P(z ok)  ≈ exp(−256·l·β/γ₁) = exp(−256·5·196/524,288) = exp(−0.4785) ≈ 0.620
P(r₀ ok) ≈ exp(−256·k·β/γ₂) = exp(−256·6·196/261,888) = exp(−1.1496) ≈ 0.317
P(both)  ≈ 0.196
Expected iterations ≈ 1/0.196 ≈ 5.1
```

This matches the value of 5.1 given in FIPS 204 for ML-DSA-65. The hint checks fail rarely and do not change this figure noticeably. Signing time is therefore variable; this is expected and leaks nothing about the secret because the rejected values are never released.

### Hedged vs deterministic signing

FIPS 204 allows `rnd` to be fresh randomness (hedged, the default) or 32 zero bytes (deterministic). Lattice wallets SHOULD use hedged signing. It keeps signatures safe if the random number generator is weak (the secret `K` still makes ρ'' unpredictable) and makes some fault and side-channel attacks harder.

Consequence for the ledger: the same transaction signed twice yields different valid signatures. Lattice transaction IDs exclude signatures (see [07](07-transactions.md)), so this does not create transaction ID malleability.

## 3.5 Verification

```
ML-DSA.Verify(pk, M, σ, ctx):
  M' ← 0x00 ‖ len(ctx) ‖ ctx ‖ M
  (ρ, t₁) ← pkDecode(pk)
  (c̃, z, h) ← sigDecode(σ)                # fails if h is malformed
  if h failed to decode: return false
  Â ← ExpandA(ρ)
  tr ← H(pk, 64)
  μ ← H(tr ‖ M', 64)
  c ← SampleInBall(c̃)
  w'₁ ← UseHint(h, A·z − c·t₁·2¹³, 2γ₂)
  c̃' ← H(μ ‖ w1Encode(w'₁), 48)
  return ‖z‖∞ < γ₁ − β  and  c̃ = c̃'
```

Why it works: `A·z − c·t₁·2ᵈ = A·y + c·(A·s₁ − t₁·2ᵈ) = A·y − c·s₂ + c·t₀ = w − c·s₂ + c·t₀`. The hint `h` lets the verifier correct for the missing `c·t₀` term and recover the same `w₁` the signer hashed.

Lattice consensus rules MUST reject a signature if `sigDecode` fails, including when the hint encoding is not canonical (indices not strictly increasing, or more than ω ones). FIPS 204 verification already enforces this.

## 3.6 How Lattice uses ML-DSA-65

| Item | Rule |
|---|---|
| Mode | Pure ML-DSA-65. HashML-DSA MUST NOT be used. |
| Message M | The 32-byte signature hash defined in [07](07-transactions.md) section 7.6 |
| Context ctx | ASCII `lattice/tx/v1` (13 bytes) for transaction inputs. ASCII `lattice/claim/v1` (16 bytes) for redemption claims ([09](09-redeem.md)). |
| Public key encoding | The exact 1,952-byte `pkEncode` output |
| Signature encoding | The exact 3,309-byte `sigEncode` output |
| Address | SHA3-256 of a tagged public key ([07](07-transactions.md) section 7.8) |

The context string separates signatures made for different purposes, so a signature for a claim cannot be replayed as a transaction signature and the reverse.

## 3.7 Comparison with classical schemes

| Scheme | Public key (bytes) | Signature (bytes) | Secret key (bytes) | Classical security | Broken by Shor? |
|---|---|---|---|---|---|
| Ed25519 | 32 | 64 | 32 (seed) | about 128 bits | Yes |
| ECDSA secp256k1 | 33 (compressed) | 70 to 72 (DER), 64 (compact) | 32 | about 128 bits | Yes |
| Schnorr secp256k1 (BIP 340) | 32 (x-only) | 64 | 32 | about 128 bits | Yes |
| ML-DSA-44 | 1,312 | 2,420 | 2,560 | Category 2 | No known attack |
| **ML-DSA-65** | **1,952** | **3,309** | **4,032** | **Category 3** | **No known attack** |
| ML-DSA-87 | 2,592 | 4,627 | 4,896 | Category 5 | No known attack |
| SLH-DSA-SHA2-128s (FIPS 205) | 32 | 7,856 | 64 | Category 1 | No known attack |

### Why ML-DSA-65

* **Standardized.** ML-DSA is a final NIST standard (FIPS 204).
* **No floating point.** FN-DSA (Falcon) has smaller signatures but its signing uses Gaussian sampling over floating point values, which is hard to implement in constant time. It can be considered in a later LIP.
* **Smaller than SLH-DSA.** SLH-DSA (SPHINCS+) relies only on hash functions, a very conservative assumption, but its signatures are much larger: SLH-DSA-SHA2-128s (category 1) is already 7,856 bytes, 2.4 times ML-DSA-65, and the category 3 sets are 16,224 bytes or more, about 4.9 times. Signing is also slower.
* **Category 3 over 2.** Coins may sit unspent for decades. A margin above category 2 is worth the extra 640 public key bytes and 889 signature bytes compared with ML-DSA-44.

## 3.8 Impact on transaction size

A spend must reveal the public key (to check it against the address hash) and the signature. Per input:

| | Bitcoin P2WPKH | Lattice |
|---|---|---|
| Outpoint and sequence | 40 bytes | 40 bytes |
| Public key | 33 bytes | 1,952 bytes |
| Signature | about 72 bytes | 3,309 bytes |
| Witness framing | about 3 bytes | 1 byte |
| **Total per input** | **about 148 bytes** | **5,302 bytes** |

For a one-input, two-output payment:

| | Bitcoin P2WPKH | Lattice |
|---|---|---|
| Raw size | about 222 bytes | 5,394 bytes |
| Share taken by key and signature | about 47% | about 97.5% |

Two measures in [07](07-transactions.md) reduce the cost:

1. **Public key reuse within a transaction.** If several inputs spend coins locked to the same address, only the first carries the 1,952-byte public key. Later inputs reference it. Each extra input from the same address costs 40 + 1 + 1 + 3,309 = 3,351 bytes instead of 5,302.
2. **Witness discount.** Signature and public key bytes count 1 weight unit each, while other bytes count 4. This reflects that witness data is checked once and can be pruned afterward, while outputs stay in the UTXO set.

Even with these, Lattice transactions are about 20 to 25 times larger than Bitcoin transactions with the same shape. This is the main cost of post-quantum signatures, and it shapes the block limits in [08](08-blocks-and-network.md).
