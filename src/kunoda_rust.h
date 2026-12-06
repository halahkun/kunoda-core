#ifndef KUNODA_RUST_H
#define KUNODA_RUST_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* SHA256 sekali. Return 0 = ok, -1 = argumen tidak valid. out minimal 32 byte. */
int32_t kunoda_sha256(const uint8_t *input, size_t len, uint8_t *out);

/* Double SHA256. Return 0 = ok, -1 = argumen tidak valid. out minimal 32 byte. */
int32_t kunoda_double_sha256(const uint8_t *input, size_t len, uint8_t *out);

/* 1 kalau string hex 64 karakter valid, 0 kalau tidak. */
uint8_t kunoda_is_valid_hash_hex(const uint8_t *s, size_t len);

/* RIPEMD160 dan HASH160 (= RIPEMD160(SHA256(x))). out minimal 20 byte. Tidak mengembalikan status. */
void kunoda_ripemd160(const uint8_t *input, size_t len, uint8_t *out);
void kunoda_hash160(const uint8_t *input, size_t len, uint8_t *out);

/* Setara CheckProofOfWork (src/pow.cpp). hash dan pow_limit: 32 byte mentah (urutan memori uint256).
 * Return 1 = PoW valid, 0 = tidak valid, -1 = argumen tidak valid. */
int32_t kunoda_check_pow(const uint8_t *hash, uint32_t n_bits, const uint8_t *pow_limit);

/* Setara ComputeMerkleRoot (src/consensus/merkle.cpp). hashes: count x 32 byte berurutan (boleh NULL bila count == 0).
 * out: 32 byte. mutated: boleh NULL; diisi 1 bila mutasi terdeteksi. Return 0 = ok, -1 = argumen tidak valid. */
int32_t kunoda_merkle_root(const uint8_t *hashes, size_t count, uint8_t *out, int32_t *mutated);

/* Pembaca transaksi dan blok yang memori-aman (src/tx.rs). Return 1 = berhasil, 0 = ditolak, -1 = argumen tidak valid.
 * kunoda_parse_tx: consumed diisi jumlah byte yang dibaca. kunoda_parse_block: menolak sisa byte; tx_count diisi jumlah transaksi. */
int32_t kunoda_parse_tx(const uint8_t *data, size_t len, size_t *consumed);
int32_t kunoda_parse_block(const uint8_t *data, size_t len, size_t *tx_count);

/* Hash PoW GhostRider untuk n header (80 byte, berurutan) sekaligus, dibagi ke beberapa thread.
 * out: n x 32 byte. threads: 0 = otomatis. Return 0 = ok, -1 = gagal. */
int32_t kunoda_hash_batch(const uint8_t *headers, size_t n, size_t threads, uint8_t *out);

/* Nama 15 algoritma dan 3 varian CryptoNight terpilih untuk satu hash blok sebelumnya (untuk log penambang).
 * Menulis string berakhiran NUL ke out (kapasitas cap). Return panjang string, atau -1 bila gagal. */
int32_t kunoda_algos_string(const uint8_t *prev_block_hash, uint8_t *out, size_t cap);

/* CryptoNight satu langkah (selection: 0=dark, 1=darklite, 2=cnfast, 3=cnlite, 4=turtle, 5=turtlelite).
 * input: len byte; output: 32 byte hasil. Dipakai oleh bench dan tes. */
void kunoda_cn_hash(const void *input, void *output, uint32_t len, int selection);

/* GhostRider, setara HashGR di C++.
 * input: header (biasanya 80 byte). prev_block_hash: 32 byte mentah (urutan memori uint256).
 * out: 32 byte hash PoW (urutan memori uint256). Return 0 = ok, -1 = argumen tidak valid. */
int32_t kunoda_hash_c(const uint8_t *input, size_t len,
                    const uint8_t *prev_block_hash, uint8_t *out);

#ifdef __cplusplus
}
#endif

#endif
