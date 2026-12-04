# Mine LATTICE

You need a node (or a pool), the miner and a lat1 address to get paid.

## 1. Install the node

Download latticed from the Software section and unpack it.

## 2. Start the node and let it sync

The first start downloads the chain. Leave it running until it's synced.

```
./latticed -daemon
```

## 3. Check it's synced

The block count should match the latest block in the explorer.

```
./lattice-cli getblockcount
```

## 4. Install the miner

Download lattice-miner for your system and unpack it next to the node.

## 5. Start mining

Point the miner at your node's RPC port and give it your lat1 address. Add --gpu to mine on a graphics card.

```
./lattice-miner --rpc 127.0.0.1:9732 --address lat1... --threads 8
```

## 6. Watch for blocks

Each block you find pays 50 LATTICE to your address. Rewards can be spent after 100 confirmations.
