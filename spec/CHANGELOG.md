# Changelog

All notable changes to this specification are recorded here. Versions follow the form `vMAJOR.MINOR`, with "Draft" marking versions that are open for change.

## v1.0, 2026-12-04

Mainnet release of the specification.

* Status changed from Draft v0.1 to v1.0. Lattice mainnet is open. Text saying the specification is only a proposal, or that no network is running, is removed. Network details (genesis block hash and timestamp, `MINT` address, default port, security contact) are published in the release notes.
* Resolved open issue OI-1 (supply fit). The genesis block creates a Redeem Reserve of exactly 1,000,000,000 LATTICE, matching the 1,000,000,000 $LATTICE supply. It is held by consensus rule, not a key, and released only by valid claims ([docs/09-redeem.md](docs/09-redeem.md)).
* Removed the rule that paid half of each block's subsidy to the reserve. Miners receive the full subsidy plus fees from the first block. Coinbase limits in [docs/07-transactions.md](docs/07-transactions.md) and [docs/08-blocks-and-network.md](docs/08-blocks-and-network.md) updated.
* Added the claim window: claims are valid only below height `CLAIM_WINDOW = 1,051,200` (about 5 years). The unclaimed remainder is then permanently unspendable. Epoch records must activate before the window closes and may not total more than the reserve.
* Mining schedule unchanged: 50 LATTICE, halving every 840,000 blocks, mined supply cap 84,000,000 LATTICE (exact 83,999,999.9076). Total maximum supply is now 1,084,000,000 LATTICE. `MAX_MONEY` raised to 108,400,000,000,000,000 base units.
* Supply table with the reserve line added to [docs/06-monetary-policy.md](docs/06-monetary-policy.md). README parameters, security tradeoffs, glossary and security reporting updated. LIP-0001 moved to Final.

## v0.1 (Draft), 2026-12-04

First public draft.

* Core parameters: SHA3-256 proof of work, ML-DSA-65 signatures, 150 second blocks, 50 LATTICE initial subsidy halving every 840,000 blocks, 84,000,000 LATTICE maximum supply, per-block LWMA difficulty (N = 72).
* Documents 01 to 10, glossary, and the LIP process (LIP-0001).
* Redemption of $LATTICE (Solana) by burn-and-claim, funded by a reserve share of the block subsidy. Open issue OI-1 (supply fit) recorded in [docs/09-redeem.md](docs/09-redeem.md).
