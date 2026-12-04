# latticed

The Lattice full node and `lattice-cli`. Downloads and checks every block, keeps the chain, relays transactions and serves the RPC that wallets and miners use.

## Build

```
cargo build --release
```

## Run

```
./latticed -daemon
./lattice-cli getblockcount
```

P2P on 9733, RPC on 9732 (bound to 127.0.0.1 unless you change `rpcbind`).
