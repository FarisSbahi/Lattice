# 06. Monetary Policy

Status: v1.0

## 6.1 Units

| Unit | Base units |
|---|---|
| 1 LATTICE | 100,000,000 (10⁸) |
| 1 base unit | 0.00000001 LATTICE |

All consensus amounts are unsigned 64-bit integers in base units. The largest possible total supply, 108,399,999,990,760,000 base units (section 6.8), is below 2⁶³ ≈ 9.22 × 10¹⁸, so no sum of valid amounts can overflow a signed or unsigned 64-bit integer. Implementations MUST still check every addition for overflow and reject any amount above `MAX_MONEY = 108,400,000,000,000,000` (1,084,000,000 LATTICE).

## 6.2 Block subsidy

The subsidy for the block at height `h` is

```
era(h)     = ⌊h / 840,000⌋
subsidy(h) = 5,000,000,000 >> era(h)     if era(h) < 64
subsidy(h) = 0                            otherwise
```

In LATTICE: `subsidy(h) = 50 · 2^(−era(h))`, rounded down to a whole number of base units.

The right shift rounds down. The first era where this matters is era 10, where `5,000,000,000 / 1,024 = 4,882,812.5` becomes 4,882,812.

The coinbase transaction of a block MAY claim up to `subsidy(h) + fees(block)`, where `fees(block)` is the sum of the fees of all other transactions in the block. Claiming less is allowed; the unclaimed amount is never issued.

## 6.3 Halving schedule

Each era lasts 840,000 blocks. At 150 seconds per block, that is 126,000,000 seconds, or about 1,458.3 days (about 3.99 years).

| Era | Heights | Subsidy (LATTICE) | Subsidy (base units) | Issued in era (LATTICE) | Cumulative (LATTICE) | Share of mined cap |
|---|---|---|---|---|---|---|
| 0 | 0 to 839,999 | 50 | 5,000,000,000 | 42,000,000 | 42,000,000 | 50.000% |
| 1 | 840,000 to 1,679,999 | 25 | 2,500,000,000 | 21,000,000 | 63,000,000 | 75.000% |
| 2 | 1,680,000 to 2,519,999 | 12.5 | 1,250,000,000 | 10,500,000 | 73,500,000 | 87.500% |
| 3 | 2,520,000 to 3,359,999 | 6.25 | 625,000,000 | 5,250,000 | 78,750,000 | 93.750% |
| 4 | 3,360,000 to 4,199,999 | 3.125 | 312,500,000 | 2,625,000 | 81,375,000 | 96.875% |
| 5 | 4,200,000 to 5,039,999 | 1.5625 | 156,250,000 | 1,312,500 | 82,687,500 | 98.438% |
| 6 | 5,040,000 to 5,879,999 | 0.78125 | 78,125,000 | 656,250 | 83,343,750 | 99.219% |
| 7 | 5,880,000 to 6,719,999 | 0.390625 | 39,062,500 | 328,125 | 83,671,875 | 99.609% |
| 8 | 6,720,000 to 7,559,999 | 0.1953125 | 19,531,250 | 164,062.5 | 83,835,937.5 | 99.805% |
| 9 | 7,560,000 to 8,399,999 | 0.09765625 | 9,765,625 | 82,031.25 | 83,917,968.75 | 99.902% |
| 10 | 8,400,000 to 9,239,999 | 0.04882812 | 4,882,812 | 41,015.6208 | 83,958,984.3708 | 99.951% |

Later eras continue to halve, with rounding down at each step. Era 32 (heights 26,880,000 to 27,719,999) has a subsidy of 1 base unit. From era 33 (height 27,720,000, roughly 131.8 years after genesis at target spacing) the subsidy is 0 and miners are paid by fees only.

## 6.4 Mined supply

Summing the rounded subsidies over all eras:

```
Σ (5,000,000,000 >> e)  for e = 0..32   = 9,999,999,989 base units (one block from each era)
Total = 840,000 · 9,999,999,989          = 8,399,999,990,760,000 base units
                                         = 83,999,999.9076 LATTICE
```

Without rounding, the geometric series would give exactly

```
50 · 840,000 · (1 + 1/2 + 1/4 + …) = 50 · 840,000 · 2 = 84,000,000 LATTICE
```

Rounding down in later eras removes 0.0924 LATTICE. The stated **mined supply cap of 84,000,000 LATTICE** is therefore an upper bound that the schedule approaches but never reaches. Actual mined issuance is lower still if any coinbase claims less than allowed, and the genesis subsidy is unspendable (section 6.6).

The mined supply is the only supply that grows over time. The Redeem Reserve (section 6.7) is a fixed amount created once, at genesis, and is not part of the mined cap.

## 6.5 Coinbase maturity

Outputs of a coinbase transaction MUST NOT be spent until the block containing them has at least **100** blocks built on top of it (spendable from height `h + 100`). At 150 seconds per block, this is about 4 hours 10 minutes. The rule protects receivers from coins that vanish in a chain reorganization.

## 6.6 Genesis subsidy

The genesis block (height 0) is part of era 0. Its coinbase output is locked to the **null address**: version byte 0xFF with an all-zero 32-byte hash. Version 0xFF is not a valid spendable address version ([07](07-transactions.md) section 7.8), so the output can never be spent. The 50 LATTICE it represents is counted in the cumulative table but will never circulate.

## 6.7 Redeem Reserve

The genesis block creates a **Redeem Reserve** of exactly 1,000,000,000 LATTICE (100,000,000,000,000,000 base units). This equals the 1,000,000,000 token supply of $LATTICE on Solana, so every $LATTICE token can be redeemed one for one.

* The reserve is a balance in consensus state, not a transaction output. No key controls it.
* It can only be reduced by valid claim transactions ([09](09-redeem.md) section 9.6). A claim reduces the reserve by its full `amount_lat`; the claim's outputs plus its fee add up to exactly that amount.
* Claims are accepted only at heights below `CLAIM_WINDOW = 1,051,200` (about 5 years after genesis). At that height, whatever is left in the reserve becomes permanently unspendable. The reasons for this rule are in [09](09-redeem.md) section 9.7.
* The reserve does not change `subsidy(h)`, the halving schedule, or the mined cap in section 6.4. Miners receive the full subsidy from the first block.

## 6.8 Total supply

| Source | LATTICE | Base units | Share of total |
|---|---|---|---|
| Mined (block subsidies, all eras, section 6.4) | 83,999,999.9076 | 8,399,999,990,760,000 | 7.75% |
| Redeem Reserve (genesis, section 6.7) | 1,000,000,000 | 100,000,000,000,000,000 | 92.25% |
| **Total maximum** | **1,083,999,999.9076** | **108,399,999,990,760,000** | 100% |

The stated **total maximum supply is 1,084,000,000 LATTICE**: the 84,000,000 mined cap plus the 1,000,000,000 reserve. Like the mined cap, it is an upper bound that is never reached exactly.

The amount that can ever circulate is lower:

```
circulating max = (mined issuance − 50 unspendable genesis LATTICE) + C
```

where `C` is the total amount claimed from the reserve before the claim window closes, `0 ≤ C ≤ 1,000,000,000` LATTICE. The unclaimed remainder `1,000,000,000 − C` never circulates.

## 6.9 Rounding rules summary

| Situation | Rule |
|---|---|
| Subsidy | Right shift, rounds toward zero |
| Fee | `fee = Σ inputs − Σ outputs`, exact integer, MUST be ≥ 0 |
| Claim ([09](09-redeem.md)) | `amount_lat = a · SCALE`, exact integer; claim fee is `amount_lat − Σ outputs` |
| Display | Wallets SHOULD show up to 8 decimal places and MUST NOT round amounts the user is about to send |
