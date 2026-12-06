# KUNODA Core

KUNODA Core is the reference wallet and node software for the KUNODA network. It is a fork of [Raptoreum Core](https://github.com/Raptor3um/raptoreum), which itself descends from [Dash Core](https://github.com/dashpay/dash) and [Bitcoin Core](https://github.com/bitcoin/bitcoin).

The main difference from upstream is that consensus-critical hashing and block checks have been moved from C++ to Rust. The rest of the node (networking, wallet, Qt GUI, smartnodes, LLMQ, governance) is inherited from upstream with KUNODA branding and network parameters.

> **Status: experimental.** This project has not been audited and the chain parameters are not final. Do not use it with funds you cannot afford to lose.

## What is implemented in Rust

The Rust crate lives in [`rust/`](rust/) and is linked into the C++ node as a static library through a small C interface ([`src/kunoda_rust.h`](src/kunoda_rust.h)).

| Area | Rust module | Replaces (C++) |
|------|-------------|----------------|
| GhostRider proof-of-work hash (15 core algorithms and 3 CryptoNight variants) | `core_hash.rs`, `cn_hash.rs`, `kunoda_hash.rs` | `HashGR` in `hash.h` |
| Per-block algorithm selection from the previous block hash | `hash_selection.rs`, `ffi_algos.rs` | `HashSelection` class |
| Proof-of-work target check | `pow.rs` | body of `CheckProofOfWork` |
| Merkle root and CVE-2012-2459 mutation flag | `merkle.rs` | `ComputeMerkleRoot` |
| Parallel hashing of header batches during sync | `batch.rs` | sequential hashing |
| Transaction parsing helpers | `tx.rs`, `ffi_tx.rs` | |

The original C++ implementation of the algorithm selection and `HashGR` is kept for reference only in [`rust/referensi_cpp/`](rust/referensi_cpp/). It is not compiled into the node.

The Rust results are authoritative. If the Rust library reports an error, the node does not fall back to C++ and rejects or aborts instead of guessing.

## Building

KUNODA Core uses the same autotools build as Dash and Bitcoin Core, plus a Cargo build for the Rust library. The Rust library must be built before `make`.

The Windows cross-compile below has been tested. The Linux native build is wired up in `src/Makefile.am` (it links `rust/target/release/libkunoda_rust.a`) but has not been verified yet.

### Requirements

- A Linux environment (Ubuntu or WSL2 on Windows)
- Standard Dash/Bitcoin build tools: `build-essential`, `libtool`, `autotools-dev`, `automake`, `pkg-config`, `python3`
- `g++-mingw-w64-x86-64` for the Windows cross-compile
- A recent stable Rust toolchain ([rustup](https://rustup.rs)) with the Windows target:
  ```bash
  rustup target add x86_64-pc-windows-gnu
  ```

See [`doc/build-cross.md`](doc/build-cross.md) and [`doc/build-windows.md`](doc/build-windows.md) for the full list of packages and notes inherited from upstream.

### Windows (cross-compile from Linux)

```bash
git clone https://github.com/halahkun/kunoda-core.git
cd kunoda-core

# 1. Build the dependencies (Boost, Qt, OpenSSL, ...). This takes a long time.
make -C depends HOST=x86_64-w64-mingw32 -j2

# 2. Generate the build system
./autogen.sh

# 3. Build the Rust library
(cd rust && cargo build --release --target x86_64-pc-windows-gnu)

# 4. Configure and build the node and wallet
CONFIG_SITE=$PWD/depends/x86_64-w64-mingw32/share/config.site ./configure \
  --prefix=$PWD/depends/x86_64-w64-mingw32 \
  --host=x86_64-w64-mingw32 \
  --disable-tests --disable-bench --disable-gui-tests --with-gui
make -j2
```

The binaries are `kunodad.exe`, `kunoda-cli.exe`, `kunoda-tx.exe` and `kunoda-qt.exe` (in `src/` and `src/qt/`).

### Linux (native, untested)

The Windows steps apply with the dependencies installed from your distribution (or built with `make -C depends`), `cargo build --release` instead of the Windows target, and `./configure` without `--host`.

## Testing the Rust library

```bash
cd rust
cargo test
```

The `rust/` folder also contains small C++ programs (`diff_hash.cpp`, `diff_merkle.cpp`, `diff_pow.cpp`, `diff_parse.cpp`, `diff_test.cpp`, `smoke_test.cpp`) that compare the Rust results against the reference implementation. See [`rust/README.md`](rust/README.md) for how to build and run them.

## Repository layout

| Path | Contents |
|------|----------|
| `src/` | Node, wallet and Qt GUI (C++) |
| `rust/` | Rust library: hashing, PoW check, Merkle root |
| `depends/` | Reproducible dependency builds for cross-compiling |
| `doc/` | Documentation inherited from upstream, plus KUNODA release notes |
| `contrib/` | Helper scripts, init files, packaging |
| `test/` | Functional and lint tests inherited from upstream |

## Security notes

- Never commit private keys, `wallet.dat`, or RPC passwords. The `.gitignore` excludes common cases, but check `git status` before every commit.
- Keys used for network alerts and sporks must be generated for this network and kept out of the repository.
- Report security issues privately to the maintainer instead of opening a public issue.

## License

KUNODA Core is released under the MIT License. See [`COPYING`](COPYING).

The copyright notices of the Raptoreum, Dash and Bitcoin Core developers are kept in the source files and must be kept in any redistribution. Bundled third-party code (leveldb, secp256k1, univalue, immer, ctaes, Montserrat font) keeps its own license in its folder.

## Credits

- Bitcoin Core developers
- Dash Core developers
- Raptoreum Core developers, including the GhostRider algorithm design this project builds on