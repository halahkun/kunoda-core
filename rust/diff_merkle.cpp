#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <random>
#include <vector>
#include <uint256.h>
#include <crypto/sha256.h>
#include "../src/kunoda_rust.h"

// Salinan ComputeMerkleRoot dari src/consensus/merkle.cpp (logika tidak diubah).
static uint256 ComputeMerkleRoot(std::vector<uint256> hashes, bool* mutated) {
    bool mutation = false;
    while (hashes.size() > 1) {
        if (mutated) {
            for (size_t pos = 0; pos + 1 < hashes.size(); pos += 2) {
                if (hashes[pos] == hashes[pos + 1]) mutation = true;
            }
        }
        if (hashes.size() & 1) {
            hashes.push_back(hashes.back());
        }
        SHA256D64(hashes[0].begin(), hashes[0].begin(), hashes.size() / 2);
        hashes.resize(hashes.size() / 2);
    }
    if (mutated) *mutated = mutation;
    if (hashes.size() == 0) return uint256();
    return hashes[0];
}

int main(int argc, char** argv) {
    long iterations = argc > 1 ? atol(argv[1]) : 200000;
    std::mt19937_64 rng(4242);
    long mismatches = 0, mutated_count = 0;
    for (long it = 0; it < iterations; it++) {
        size_t n = (it < 300) ? (size_t)it : (size_t)(rng() % 400); // 0..299 satu per satu
        std::vector<uint256> v(n);
        for (auto& h : v)
            for (int i = 0; i < 32; i++) h.begin()[i] = (uint8_t)rng();
        // duplikat berdampingan, supaya flag mutated ikut teruji
        int dups = (int)(rng() % 4);
        for (int d = 0; d < dups && n >= 2; d++) {
            size_t p = rng() % (n - 1);
            v[p + 1] = v[p];
        }
        if (n >= 2 && rng() % 4 == 0) v[n - 1] = v[n - 2];

        bool m_cpp = false;
        uint256 want = ComputeMerkleRoot(v, &m_cpp);

        std::vector<uint8_t> flat(n * 32 + 1);
        for (size_t i = 0; i < n; i++) memcpy(&flat[i * 32], v[i].begin(), 32);
        uint8_t got[32];
        memset(got, 0xAA, 32);
        int32_t m_rs = -1;
        int rc = kunoda_merkle_root(n ? flat.data() : nullptr, n, got, &m_rs);

        if (m_cpp) mutated_count++;
        if (rc != 0 || memcmp(want.begin(), got, 32) != 0 || (m_rs != 0) != m_cpp) {
            mismatches++;
            if (mismatches <= 10)
                printf("BEDA n=%zu rc=%d mutated C++=%d Rust=%d\n", n, rc, (int)m_cpp, (int)m_rs);
        }
    }
    printf("selesai: %ld daftar | %ld bermutasi di C++ | %ld beda\n", iterations, mutated_count, mismatches);
    return mismatches ? 1 : 0;
}
