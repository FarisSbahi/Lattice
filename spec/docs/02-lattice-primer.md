# 02. Lattice Primer

Status: v1.0

This document gives the background needed to read the signature specification. It is informative, not normative.

## 2.1 Lattices and bases

Let `b₁, …, bₙ` be linearly independent vectors in ℝᵐ. The **lattice** they generate is the set of all integer combinations:

```
L(B) = { a₁·b₁ + a₂·b₂ + … + aₙ·bₙ  :  aᵢ ∈ ℤ }
```

The matrix `B = [b₁ … bₙ]` is a **basis** of the lattice. A lattice has infinitely many bases. Two bases `B` and `B'` generate the same lattice exactly when `B' = B·U` for an integer matrix `U` with `det U = ±1` (a unimodular matrix).

The **determinant** (or covolume) `det L = |det B|` for a full-rank square basis is the same for every basis. It is the area (or volume) of one fundamental cell.

Some bases are short and nearly orthogonal (**good** bases). Others are long and nearly parallel (**bad** bases). Both describe the same lattice, but they differ greatly in how useful they are for solving problems.

## 2.2 Hard problems

**Shortest Vector Problem (SVP).** Given a basis, find a nonzero lattice vector `v` of minimum length `λ₁(L)`.

**Closest Vector Problem (CVP).** Given a basis and a target point `t`, find the lattice vector closest to `t`.

Approximate versions (find a vector within a factor `γ` of optimal) are what cryptography uses. In low dimension these problems are easy. In dimensions of several hundred, the best known algorithms (lattice sieving and enumeration, usually inside the BKZ reduction algorithm) take time exponential in the dimension.

## 2.3 Worked 2D example

### The lattice

Take the lattice

```
L = { (x, y) ∈ ℤ² : x ≡ 3y (mod 5) }
```

It has determinant 5. Two bases for it:

| | Vectors | Lengths | Angle between |
|---|---|---|---|
| Good basis G | g₁ = (1, 2), g₂ = (2, −1) | √5, √5 | 90° (g₁·g₂ = 0) |
| Bad basis B | b₁ = (15, 10), b₂ = (19, 13) | √325 ≈ 18.0, √530 ≈ 23.0 | about 0.7° (sin θ = 5 / (√325·√530) ≈ 0.012) |

Check that both are bases of the same lattice:

* det G = 1·(−1) − 2·2 = −5, and det B = 15·13 − 19·10 = 5. Same absolute value.
* b₁ = 7g₁ + 4g₂ = (7 + 8, 14 − 4) = (15, 10).
* b₂ = 9g₁ + 5g₂ = (9 + 10, 18 − 5) = (19, 13).
* The change of basis matrix `U = [[7, 9], [4, 5]]` has det U = 35 − 36 = −1, so it is unimodular.

### SVP in this lattice

Any lattice vector is `v = a·g₁ + b·g₂ = (a + 2b, 2a − b)`, with squared length

```
‖v‖² = (a + 2b)² + (2a − b)² = 5a² + 5b² = 5(a² + b²)
```

The minimum over nonzero `(a, b)` is 5, so `λ₁(L) = √5`, reached by ±g₁ and ±g₂. With the good basis, SVP is read off directly. With the bad basis, the shortest vector is hidden: you have to find the combination `5·b₁ − 4·b₂ = (75 − 76, 50 − 52) = (−1, −2) = −g₁`.

### CVP with Babai rounding

Babai's rounding method: write the target in basis coordinates, round each coordinate to the nearest integer, and map back.

Target `t = (5.2, 4.1)`.

**Using the good basis G.** Because G is orthogonal, the coordinates are projections:

```
a = (t·g₁)/‖g₁‖² = (5.2 + 8.2)/5 = 2.68   → 3
b = (t·g₂)/‖g₂‖² = (10.4 − 4.1)/5 = 1.26  → 1
v = 3·(1, 2) + 1·(2, −1) = (5, 5)
‖t − v‖ = ‖(0.2, −0.9)‖ = √0.85 ≈ 0.92
```

For an orthogonal basis, rounding gives the exact closest vector.

**Using the bad basis B.** Solve `a·b₁ + b·b₂ = t`:

```
a = (13·5.2 − 19·4.1)/5 = (67.6 − 77.9)/5 = −2.06   → −2
b = (−10·5.2 + 15·4.1)/5 = (−52 + 61.5)/5 =  1.90   →  2
v = −2·(15, 10) + 2·(19, 13) = (8, 6)
‖t − v‖ = ‖(−2.8, −1.9)‖ = √11.45 ≈ 3.38
```

The bad basis returns a lattice point more than three times farther away. In two dimensions this is easy to fix by reducing the basis (the Lagrange-Gauss algorithm). In dimension 1,000 or more, no known algorithm turns a bad basis into a good enough one in practical time. That gap is the basis of lattice cryptography: a short, secret structure makes a problem easy for the key holder and hard for everyone else.

## 2.4 Learning With Errors (LWE)

Fix a modulus `q`, a dimension `n`, and a secret `s ∈ ℤ_qⁿ`. An LWE sample is

```
(a, b = ⟨a, s⟩ + e mod q)
```

where `a` is uniform in `ℤ_qⁿ` and `e` is a small error. Two problems:

* **Search LWE:** given many samples, find `s`.
* **Decision LWE:** distinguish samples from uniformly random pairs `(a, b)`.

### Small example

`q = 17`, `n = 2`, secret `s = (2, 5)`.

| a | ⟨a, s⟩ mod 17 | error e | b |
|---|---|---|---|
| (4, 7) | 8 + 35 = 43 ≡ 9 | +1 | 10 |
| (1, 13) | 2 + 65 = 67 ≡ 16 | −1 | 15 |
| (9, 2) | 18 + 10 = 28 ≡ 11 | 0 | 11 |

Without errors, two samples and Gaussian elimination recover `s`. With errors, elimination amplifies the noise and fails. At this toy size, brute force over all 17² = 289 secrets finds `s` instantly. At cryptographic sizes, solving LWE is equivalent (by standard reductions) to solving approximate lattice problems in a related lattice of dimension about `n`, which is believed to be hard.

## 2.5 Structured variants: Ring and Module

Plain LWE needs an `m × n` matrix of uniform values, which makes keys large. Structured variants replace integers with polynomials.

Let

```
R_q = ℤ_q[X] / (X²⁵⁶ + 1)
```

Elements of `R_q` are polynomials of degree below 256 with coefficients modulo `q`. Multiplication wraps around with `X²⁵⁶ = −1`. ML-DSA uses `q = 8,380,417 = 2²³ − 2¹³ + 1`, a prime with `q ≡ 1 (mod 512)`, so `R_q` supports a fast Number Theoretic Transform (NTT) for multiplication.

**Module-LWE (MLWE).** The secret is a vector `s ∈ R_qˡ` with small coefficients, the public matrix is `A ∈ R_q^{k×l}`, and the public value is `t = A·s₁ + s₂` with small `s₂ ∈ R_qᵏ`. Decision MLWE says `(A, t)` looks uniformly random. A module of rank `l` over a ring of degree 256 corresponds to an integer lattice problem of dimension `256·l`.

**Module-SIS (MSIS).** Given uniform `A ∈ R_q^{k×l}`, find a short nonzero `z` with `[A | I]·z = 0`. MSIS is the "find a short solution" problem that makes signature forgery hard.

ML-DSA's security rests on:

* **MLWE:** public keys do not reveal the secret key.
* **SelfTargetMSIS** (a variant of MSIS combined with the hash function, modeled as a random oracle): producing a valid signature without the secret key is hard.

For ML-DSA-65, `(k, l) = (6, 5)`, so the underlying lattices have dimension on the order of `256·(k + l) = 2,816`.

## 2.6 Why quantum computers do not obviously help

Shor's algorithm works by finding the **period** of a function over an abelian group. Factoring and discrete logarithms reduce to such period finding, which is why RSA, ECDSA and Ed25519 fall.

Lattice problems do not have a known reduction to abelian period finding. The best known algorithms are:

| Approach | Asymptotic cost for BKZ block size β (commonly cited) |
|---|---|
| Classical sieving | about 2^(0.292·β) |
| Quantum sieving (Grover-style speedups inside the sieve) | about 2^(0.265·β) |

The quantum improvement is a constant factor in the exponent, not a change from exponential to polynomial. Parameter sets like ML-DSA-65 are chosen so that both estimates stay above their NIST security category. Category 3 means attacks should need at least as many resources as a key search on AES-192.

Notes on the state of research:

* Quantum algorithms for some lattice problems with special structure exist, but none apply to the parameters used by ML-DSA.
* In 2024 a preprint claimed a polynomial-time quantum algorithm for LWE with certain parameters. A bug was found and the claim was withdrawn. This shows the area is actively studied, and that the assumption is an assumption.

Lattice also uses SHA3-256 and SHAKE inside ML-DSA. Their quantum security is governed by Grover's algorithm (preimages) and by collision-finding algorithms, covered in [04](04-proof-of-work.md) and [10](10-security.md).

## 2.7 Summary

| Concept | Role in Lattice |
|---|---|
| Ring `R_q`, `q = 8,380,417`, degree 256 | Arithmetic for all ML-DSA objects |
| MLWE | Hides the secret key `(s₁, s₂)` inside the public key `t` |
| MSIS / SelfTargetMSIS | Makes forging signatures hard |
| Short secret vs. public matrix | The "good basis" knowledge only the key holder has |
| Rejection sampling | Keeps signatures from leaking the secret (see [03](03-signatures.md)) |
