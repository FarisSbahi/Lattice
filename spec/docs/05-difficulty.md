# 05. Difficulty Adjustment

Status: v1.0

## 5.1 Summary

The target changes at **every block**. Lattice uses a Linearly Weighted Moving Average (LWMA) of recent solve times, in the form known as LWMA-1 (published by Zawy). Recent blocks get more weight, so the target follows hash rate changes within tens of blocks while staying stable under normal variance.

| Parameter | Symbol | Value |
|---|---|---|
| Target block time | `S` | 150 seconds |
| Averaging window | `N` | 72 blocks (3 hours at target) |
| Solve time clamp, upper | `6·S` | 900 seconds |
| Solve time clamp, lower | | 1 second (from monotonic timestamps) |
| Normalizer | `k = S·N·(N + 1)/2` | 150 · 72 · 73 / 2 = 394,200 |
| Maximum target | `T_max` | 0xFFFF · 2²²⁴ (`bits = 0x1F00FFFF`) |
| Median time past window | | 11 blocks |
| Future time limit | `FTL` | 900 seconds (6·S) |

### Choice of N

A larger window gives a more stable target but slower response. A smaller one responds fast but lets randomness move the target. With per-block updates and a 150 second target, N = 72 means the target reflects roughly the last 3 hours, with the most recent hour (24 blocks) carrying about 55% of the total weight. (Weights 49 to 72 sum to 1,452 of the total 2,628.)

## 5.2 Notation

For the block being built at height `h` (with parent at height `h − 1`):

* `ts[i]`: timestamp of the block at height `i`.
* `T[i]`: target of the block at height `i` (decoded from its `bits`).
* All arithmetic is on unsigned integers with at least 320 bits of precision. Division is floor division.

## 5.3 The algorithm

```
NextTarget(h):
  if h ≤ 1:
    return T_max

  n ← min(N, h − 1)                       # number of solve times available
  k_n ← S · n · (n + 1) / 2

  prev_ts ← ts[h − n − 1]
  sum_weighted ← 0
  sum_target ← 0

  for j in 1..n:
    i ← h − n − 1 + j                     # heights h−n .. h−1
    this_ts ← ts[i] if ts[i] > prev_ts else prev_ts + 1
    solve ← min(6·S, this_ts − prev_ts)    # in [1, 900]
    prev_ts ← this_ts
    sum_weighted ← sum_weighted + j · solve
    sum_target ← sum_target + T[i]

  next ← (sum_target · sum_weighted) / (n · k_n)
  if next > T_max: next ← T_max
  if next = 0:     next ← 1
  return Decode(Encode(next))             # truncated to compact form
```

The header at height `h` MUST carry `bits = Encode(NextTarget(h))`.

### Formula form

With `n = N` (steady state), solve times `stⱼ` (clamped) and targets `Tⱼ` for the last N blocks, oldest first:

```
           ( 1   N     )     Σⱼ₌₁ᴺ  j · stⱼ
T_next  =  ( ─   Σ  Tⱼ )  ·  ───────────────────
           ( N  j=1    )     S · N(N + 1)/2
```

The first factor is the average recent target. The second factor is the weighted average solve time divided by the desired solve time. If blocks arrive on schedule, the ratio is 1 and the target stays the same. If they arrive twice as fast, the ratio approaches 1/2 and the target halves (difficulty doubles).

### Integer precision

`sum_target < 72 · 2²⁵⁶ < 2²⁶³` and `sum_weighted ≤ 900 · 2,628 = 2,365,200 < 2²²`. Their product is below 2²⁸⁵, so a 320-bit intermediate is enough. The single division at the end keeps rounding error below one unit of the target. Every node MUST compute this exact integer result.

### Startup

* Heights 0 and 1 use `T_max`.
* From height 2 to height 72, the window grows: `n = h − 1`.
* From height 73 on, `n = N = 72`.

## 5.4 Clamps and why they are there

| Clamp | Rule | Purpose |
|---|---|---|
| Monotonic timestamps | Each timestamp is treated as at least `prev + 1` | Stops a miner from feeding negative solve times that would cancel out real ones |
| Upper solve time | At most `6·S = 900` seconds | Limits how much a single out-of-order or late timestamp can lower difficulty |
| Lower solve time | At least 1 second (follows from the monotonic rule) | Keeps every solve time positive, so no block's weight is zero or negative |
| Target ceiling | `next ≤ T_max` | Difficulty never goes below the genesis level |
| Target floor | `next ≥ 1` | Keeps the target valid |

These clamps bound how far the target can move in one block. With `n = N`, if all 72 clamped solve times were 1 second, the ratio would be `2,628 / 394,200 = 1/150`. If all were 900 seconds, it would be 6. Normal operation stays very close to 1 per block; the bounds matter only under manipulation or sudden hash rate collapse.

### Why not a simple moving average

A simple moving average (SMA) gives every block in the window equal weight. After a hash rate jump, it responds at the same rate throughout the window, then overshoots when the old blocks fall out. LWMA weights recent blocks more, so it responds faster to real changes with less oscillation. Bitcoin-style fixed epochs (one adjustment per 2,016 blocks) are much slower still and are vulnerable to large hash rate swings on a smaller chain.

## 5.5 Worked examples

### Example A: small window, to show the arithmetic

For readability, use `N = 4` (not the consensus value). Then `k = 150 · 4 · 5 / 2 = 1,500`. Suppose the last four targets are all `T₀` and the solve times, oldest first, are 150, 150, 75, 75 seconds (hash rate doubled two blocks ago).

| j | solve time | j · solve |
|---|---|---|
| 1 | 150 | 150 |
| 2 | 150 | 300 |
| 3 | 75 | 225 |
| 4 | 75 | 300 |
| **Sum** | | **975** |

```
T_next = T₀ · 975 / 1,500 = 0.65 · T₀      (difficulty × 1.538)
```

A simple average of the same solve times is 112.5 seconds, which would give `0.75 · T₀`. LWMA moves further because the two fast blocks are the most recent.

### Example B: consensus window, sudden doubling

`N = 72`, `k = 394,200`. The chain has been stable: every target is `T₀` and every solve time is 150 seconds. Hash rate then doubles, and the newest block takes 75 seconds (its expected time at the new rate).

```
sum_weighted = 150 · (1 + 2 + … + 71) + 72 · 75
             = 150 · 2,556 + 5,400
             = 383,400 + 5,400 = 388,800

T_next = T₀ · 388,800 / 394,200 = 0.98630 · T₀
```

One block at the new rate raises difficulty by about 1.4%. If every following block also takes 75 seconds, the target keeps falling. The target converges toward `T₀/2`, which restores 150 second blocks. In a simple deterministic model where every block takes exactly its expected time at the doubled hash rate (`150 · T₀ / (2·T)` seconds), iterating the formula gives:

| Blocks mined at the new rate | Next target (× T₀) | Share of the move from T₀ to T₀/2 |
|---|---|---|
| 1 | 0.986 | 3% |
| 10 | 0.873 | 25% |
| 30 | 0.696 | 61% |
| 72 | 0.561 | 88% |
| 150 | 0.507 | 99% |

This is a model, not a measurement. Real solve times are random (exponentially distributed), so a live chain would follow this path with noise around it.

### Example C: steady state

All solve times equal 150 and all targets equal `T₀`:

```
sum_weighted = 150 · 2,628 = 394,200 = k
T_next = T₀ · 394,200 / 394,200 = T₀
```

The target is unchanged, as required.

## 5.6 Timestamp rules

A per-block algorithm is only as sound as the timestamps it reads. A block's timestamp MUST satisfy both:

1. **Median time past.** `timestamp > median(ts[h − 11], …, ts[h − 1])`. For heights below 11, the median is over all available ancestors.
2. **Future time limit.** `timestamp ≤ local_time + 900` at the moment the block is received. A block that fails only this rule is not invalid; the node MUST hold it and re-check when its clock catches up.

Nodes SHOULD keep their system clock synchronized (for example with NTP). Nodes MUST NOT adjust their notion of time from peer-reported times, because that gives peers a way to shift a node's clock.

### Timestamp manipulation

* **Forward timestamps** (claiming a later time to lower difficulty) are bounded by the FTL. A miner who sets a timestamp 900 seconds ahead creates one long solve time, which is clamped to at most 900 seconds and carries at most weight 72 of 2,628. The next honest block has a short or even "negative" solve time, which the monotonic rule converts to 1 second, largely cancelling the effect.
* **Backward timestamps** are bounded by median time past.
* The FTL is set to `6·S`, matching the upper solve time clamp, so that the largest timestamp lie allowed by the network equals the largest solve time the algorithm will accept.

## 5.7 Interaction with chain selection

Each block's work is computed from its own target ([04](04-proof-of-work.md) section 4.4). Since the target depends on the timestamps of the chain it is built on, two competing chains can have different targets at the same height. The chain with the most total work wins, regardless of length. This prevents an attacker from winning with many cheap blocks produced by faking slow timestamps; doing so lowers their per-block work by the same factor it raises their block count.
