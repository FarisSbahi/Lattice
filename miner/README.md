# lattice-miner

SHA3-256 miner for CPUs and GPUs (OpenCL and CUDA). Mines against your own node or a pool and pays to your lat1 address.

```
./lattice-miner --rpc 127.0.0.1:9732 --address lat1... --threads 8
./lattice-miner --rpc 127.0.0.1:9732 --address lat1... --gpu
```

Each block pays 50 LATTICE. Rewards can be spent after 100 confirmations.
