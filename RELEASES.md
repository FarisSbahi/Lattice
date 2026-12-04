# Releases

## v0.1.0 "Genesis" (December 1, 2026)

First release: node, miner and wallet. Starts mainnet from the genesis block below and opens the 1:1 redeem for $LATTICE.

- ML-DSA-65 signatures for every address and transaction (FIPS 204, NIST level 3)
- SHA3-256 proof of work, difficulty adjusted every block, 2.5-minute target
- Redeem claims: burn on Solana with a lat1 note, claim from the genesis reserve
- Lattice Wallet: create, restore, send, receive and claim, 24-word recovery phrase

### Genesis block

| | |
| --- | --- |
| Height | 0 |
| Hash | `00000005e0953b843962b04a9e0e6e8aea89356853900563234a7f8bbb656df0` |
| Merkle root | `8048b5a88c305bead4fefea81aa95fe6cf931e8c14b7bac0ef0fe082652275fc` |
| Time | 2026-12-01 16:00:00 UTC |
| Nonce | 2083236893 |
| Bits | `1e0fffff` |
| Block reward | 50 LATTICE (unspendable) |
| Redeem reserve | 1,000,000,000 LATTICE |
| Message | `Lattice 01/Dec/2026 Signatures that outlive Shor` |

### Token address

$LATTICE mint on Solana: `Jm6XF9TEaMwDyQnS6jYZuUZTNSm6SXaRbvSfeSKNpump`

### SHA256SUMS

```
f70cf95d1151f956086d67fd12b25ea115b87ea5b9db8a0b12f950728cbf5650  latticed-0.1.0-win64.zip
05a52389a13701684c2667712bc62fa7e25ed18201f0c6efbf84b16b9fbc0f74  latticed-0.1.0-macos-arm64.tar.gz
1bfb56174314306c701c90efc658056a23cc653e99281a542ffbda07c01e8a8b  latticed-0.1.0-linux-x86_64.tar.gz
0e044cd4560a5b2273418691f64538c94d6ec89d8989b5a112afb8c419c9db85  lattice-miner-0.1.0-win64.zip
bff6cf3d501535b837eb1929f2e9239f62df8868142e8fffd1a0edcb3086edd1  lattice-miner-0.1.0-macos-arm64.tar.gz
ca39bceefd85e7c7de5356d499435c9911ea2e0ec15f7ce494324c10ac85df8a  lattice-miner-0.1.0-linux-x86_64.tar.gz
a529fd9fdcaef34023bad5a0db4a2c1b8dfdb5e21537a3e715483f2251bd3a5b  LatticeWallet-0.1.0-setup.exe
864e21183fe8d089f4e9e9a45b0ac388b4d4f6a3e2544528edc9b933005f217b  LatticeWallet-0.1.0-arm64.dmg
430b3dee55fa12b0b4cc0866e1cffce2d97861e011696ded0bf0c2782fc064cf  LatticeWallet-0.1.0-x86_64.AppImage
```
