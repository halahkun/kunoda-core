#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <random>
#include <arith_uint256.h>
#include <uint256.h>
#include "../src/kunoda_rust.h"

// Salinan isi CheckProofOfWork dari src/pow.cpp (logika tidak diubah).
static bool cpp_check(const uint256& hash, unsigned int nBits, const uint256& powLimit)
{
    bool fNegative;
    bool fOverflow;
    arith_uint256 bnTarget;
    bnTarget.SetCompact(nBits, &fNegative, &fOverflow);
    if (fNegative || bnTarget == 0 || fOverflow || bnTarget > UintToArith256(powLimit))
        return false;
    if (UintToArith256(hash) > bnTarget)
        return false;
    return true;
}

static std::mt19937_64 rng(2026);

static void random_hash(uint256& h) {
    for (int i = 0; i < 32; i++) h.begin()[i] = (uint8_t)rng();
    int zeros = (int)(rng() % 34); // nol di byte-byte tertinggi
    for (int i = 0; i < zeros && i < 32; i++) h.begin()[31 - i] = 0;
}

static uint32_t random_bits() {
    static const uint32_t words[] = {0, 1, 0xff, 0x100, 0xffff, 0x10000, 0x7fffff, 0x1fff, 0x089ea1};
    switch (rng() % 4) {
    case 0: return (uint32_t)rng();
    case 1: return (((uint32_t)(rng() % 41)) << 24) | (uint32_t)(rng() & 0x7fffff);
    case 2: return (((uint32_t)(rng() % 41)) << 24) | (uint32_t)(rng() & 0xffffff);
    default: return (((uint32_t)(28 + rng() % 8)) << 24) | words[rng() % 9];
    }
}

int main(int argc, char** argv) {
    long iterations = argc > 1 ? atol(argv[1]) : 2000000;
    long mismatches = 0, trues = 0;
    for (long i = 0; i < iterations; i++) {
        uint32_t bits = random_bits();
        arith_uint256 t;
        bool neg, ovf;
        t.SetCompact(bits, &neg, &ovf);

        uint256 limit, hash;
        switch (rng() % 6) {
        case 0: limit = ArithToUint256(t); break;
        case 1: limit = ArithToUint256(t + 1); break;
        case 2: limit = ArithToUint256(t > 0 ? t - 1 : t); break;
        default: random_hash(limit); break;
        }
        switch (rng() % 6) {
        case 0: hash = ArithToUint256(t); break;
        case 1: hash = ArithToUint256(t + 1); break;
        case 2: hash = ArithToUint256(t > 0 ? t - 1 : t); break;
        default: random_hash(hash); break;
        }

        bool want = cpp_check(hash, bits, limit);
        int rc = kunoda_check_pow(hash.begin(), bits, limit.begin());
        if (want) trues++;
        if (rc < 0 || (rc == 1) != want) {
            mismatches++;
            if (mismatches <= 10)
                printf("BEDA bits=%08x C++=%d Rust=%d\n  hash : %s\n  limit: %s\n", bits, (int)want, rc,
                       hash.ToString().c_str(), limit.ToString().c_str());
        }
    }
    printf("selesai: %ld input | %ld bernilai TRUE di C++ | %ld beda\n", iterations, trues, mismatches);
    return mismatches ? 1 : 0;
}
