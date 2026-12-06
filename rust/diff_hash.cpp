#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <random>
#include <vector>
#include "crypto/sha256.h"
#include "crypto/ripemd160.h"
#include "../src/kunoda_rust.h"

static int mismatches = 0;

static void show(const char* name, size_t len, const uint8_t* want, const uint8_t* got, size_t n) {
    mismatches++;
    if (mismatches > 8) return;
    printf("BEDA %s (panjang input %zu)\n  C++ : ", name, len);
    for (size_t i = 0; i < n; i++) printf("%02x", want[i]);
    printf("\n  Rust: ");
    for (size_t i = 0; i < n; i++) printf("%02x", got[i]);
    printf("\n");
}

int main(int argc, char** argv) {
    int iterations = argc > 1 ? atoi(argv[1]) : 20000;
    std::mt19937_64 rng(777);
    for (int i = 0; i < iterations; i++) {
        // 300 input pertama: panjang 0..299 (termasuk batas blok 55/56/63/64/119/120). Sisanya acak sampai 2000.
        size_t len = (i < 300) ? (size_t)i : (size_t)(rng() % 2000);
        std::vector<uint8_t> in(len + 1);
        for (auto& b : in) b = (uint8_t)rng();
        // panjang 0: pointer null, seperti vector kosong di C++
        const uint8_t* ptr = len ? in.data() : nullptr;

        uint8_t ref32[32], got32[32], tmp32[32], ref20[20], got20[20];
        int rc;

        // 1. SHA256
        CSHA256().Write(in.data(), len).Finalize(ref32);
        memset(got32, 0xAA, 32);
        rc = kunoda_sha256(ptr, len, got32);
        if (rc != 0 || memcmp(ref32, got32, 32)) show("sha256", len, ref32, got32, 32);

        // 2. double SHA256
        CSHA256().Write(in.data(), len).Finalize(tmp32);
        CSHA256().Write(tmp32, 32).Finalize(ref32);
        memset(got32, 0xAA, 32);
        rc = kunoda_double_sha256(ptr, len, got32);
        if (rc != 0 || memcmp(ref32, got32, 32)) show("double_sha256", len, ref32, got32, 32);

        // 3. RIPEMD160
        CRIPEMD160().Write(in.data(), len).Finalize(ref20);
        memset(got20, 0xAA, 20);
        kunoda_ripemd160(ptr, len, got20);
        if (memcmp(ref20, got20, 20)) show("ripemd160", len, ref20, got20, 20);

        // 4. HASH160
        CSHA256().Write(in.data(), len).Finalize(tmp32);
        CRIPEMD160().Write(tmp32, 32).Finalize(ref20);
        memset(got20, 0xAA, 20);
        kunoda_hash160(ptr, len, got20);
        if (memcmp(ref20, got20, 20)) show("hash160", len, ref20, got20, 20);
    }
    printf("selesai: %d input x 4 fungsi, %d beda\n", iterations, mismatches);
    return mismatches ? 1 : 0;
}
