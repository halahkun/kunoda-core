# Rust for Kunoda Core: GhostRider, Lightweight Consensus Checks, and Data Readers

A Rust static library (`libkunoda_rust.a`) called from the C++ wallet through a C ABI (`kunoda_rust.h`).

The core hashing primitives (15 SPH algorithms and CryptoNight) remain in the wallet's existing C code. Rust is responsible for algorithm selection, the 18-step GhostRider hashing chain, and several supporting functions.

## Exported Functions

| C Function | Used by Wallet? | Description |
|------------|----------------|-------------|
| `kunoda_hash_c` | yes | GhostRider PoW hash; the only path used in `CBlockHeader::ComputeHash()` |
| `kunoda_hash_batch` | yes | Parallel PoW hashing for multiple headers; used for prefetching in `ProcessNewBlockHeaders` |
| `kunoda_check_pow` | yes | Called by `CheckProofOfWork()` in `pow.cpp`. Rust is the authoritative implementation; the C++ version has been removed |
| `kunoda_merkle_root` | yes | Called by `ComputeMerkleRoot()` in `consensus/merkle.cpp`. Rust is the authoritative implementation; the C++ version has been removed |
| `kunoda_algos_string` | yes | Used for the `Algos:` log line in `miner.cpp` |
| `kunoda_cn_hash` | benchmarks and tests | Single-step CryptoNight hash (bridge to the C implementation) |
| `kunoda_parse_tx`, `kunoda_parse_block` | not yet | Memory-safe transaction and block readers; not yet connected |
| `kunoda_sha256`, `kunoda_double_sha256`, `kunoda_ripemd160`, `kunoda_hash160`, `kunoda_is_valid_hash_hex` | not used | Currently unused |

## Wallet Integration

- `primitives/block.cpp`: `ComputeHash()` calls `kunoda_hash_c`
- `pow.cpp`: `CheckProofOfWork()` calls `kunoda_check_pow`
- `consensus/merkle.cpp`: `ComputeMerkleRoot()` calls `kunoda_merkle_root`
- `validation.cpp`: parallel PoW prefetching per outer window of 128 headers in `ProcessNewBlockHeaders` (internally split into four 32-header sub-windows for Rust); disabled with `-rustprefetch=0`
- `miner.cpp`: the `Algos:` log output uses `kunoda_algos_string`
- `hash.h`, `hash_selection.*`: GhostRider C++ implementation removed (reference copies retained in `referensi_cpp/`)
- `KUNODA_RUST_LIBS` is linked into all binaries, tests, and benchmarks through `Makefile.am`

## Build

The wallet build already includes the Rust library. To build and test Rust independently:

```bash
cd rust
cargo test
cargo build --release
```

### Windows

Cross-compilation uses the same setup as the wallet build:

```bash
rustup target add x86_64-pc-windows-gnu
cd rust
cargo build --release --target x86_64-pc-windows-gnu
```
