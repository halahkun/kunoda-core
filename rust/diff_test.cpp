#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <random>
#include <vector>
#include "referensi_cpp/hash_selection.h"
#include "../src/kunoda_rust.h"

// Salinan HashGR dari src/hash.h baris 291-330 (logika tidak diubah).
template <typename T1>
inline uint256 HashGR(const T1 pbegin, const T1 pend, const uint256 PrevBlockHash)
{
    static unsigned char pblank[1];

    uint512 hash[18];
    HashSelection hashSelection(PrevBlockHash, {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14}, {0, 1, 2, 3, 4, 5});
    std::vector<int> randomCNs(hashSelection.getCnIndexes());
    std::vector<int> coreHashIndexes(hashSelection.getAlgoIndexes());
    for (int i = 0; i < 18; ++i) {
        const void* toHash;
        int lenToHash;
        if (i == 0) {
            toHash = (pbegin == pend ? pblank : static_cast<const void*>(&pbegin[0]));
            lenToHash = (pend - pbegin) * sizeof(pbegin[0]);
        } else {
            toHash = static_cast<const void*>(&hash[i - 1]);
            lenToHash = 64;
        }
        int coreSelection = -1;
        int cnSelection   = -1;
        if (i < 5) {
            coreSelection = coreHashIndexes[i];
        } else if (i == 5) {
            cnSelection = randomCNs[0];
        } else if (i < 11) {
            coreSelection = coreHashIndexes[i - 1];
        } else if (i == 11) {
            cnSelection = randomCNs[1];
        } else if (i < 17) {
            coreSelection = coreHashIndexes[i - 2];
        } else if (i == 17) {
            cnSelection = randomCNs[2];
        }

        coreHash(toHash, &hash[i], lenToHash, coreSelection);
        cnHash(&hash[i - 1], &hash[i], lenToHash, cnSelection);
    }
    return hash[17].trim256();
}

static void print_hex(const char* label, const uint8_t* p, size_t n) {
    printf("%s", label);
    for (size_t i = 0; i < n; i++) printf("%02x", p[i]);
    printf("\n");
}

int main(int argc, char** argv) {
    int iterations = argc > 1 ? atoi(argv[1]) : 300;
    const size_t lens[] = {80, 80, 80, 0, 1, 64, 81, 200};
    std::mt19937_64 rng(12345);
    int mismatches = 0;

    for (int n = 0; n < iterations; n++) {
        size_t len = lens[n % 8];
        std::vector<uint8_t> hdr(len);
        for (auto& b : hdr) b = (uint8_t)rng();
        uint8_t prevbytes[32];
        for (auto& b : prevbytes) b = (uint8_t)rng();
        uint256 prev;
        memcpy(prev.begin(), prevbytes, 32);

        uint256 expected = HashGR(hdr.data(), hdr.data() + len, prev);

        uint8_t got[32];
        int rc = kunoda_hash_c(hdr.data(), len, prevbytes, got);
        if (rc != 0 || memcmp(expected.begin(), got, 32) != 0) {
            mismatches++;
            printf("BEDA pada percobaan %d (panjang input %zu, rc=%d)\n", n, len, rc);
            print_hex("  C++ : ", expected.begin(), 32);
            print_hex("  Rust: ", got, 32);
            if (mismatches >= 5) break;
        }
    }
    printf("selesai: %d percobaan, %d beda\n", iterations, mismatches);
    return mismatches ? 1 : 0;
}
