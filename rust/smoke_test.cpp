#include <cstdio>
#include <string>
#include <vector>
#include "../src/kunoda_rust.h"

static std::vector<uint8_t> from_hex(const std::string &s) {
    std::vector<uint8_t> v;
    for (size_t i = 0; i + 1 < s.size(); i += 2)
        v.push_back((uint8_t)std::stoi(s.substr(i, 2), nullptr, 16));
    return v;
}

int main() {
    // Header blok 390297 dari console wallet
    auto h = from_hex("000000209c9bedff32b94092c78b174874315111da9b29c24fc8fdbaffdaca2bb0f92cc93c42fd2c708838a40034f0dabfcc509444f516521fdba3e09e89787be7f7554499abf76aa19e081fa0000300");
    uint8_t out[32];
    int rc = kunoda_hash_c(h.data(), h.size(), h.data() + 4, out);
    printf("rc=%d\n", rc);
    printf("powhash=");
    for (int i = 31; i >= 0; i--) printf("%02x", out[i]);
    printf("\n");
    return rc;
}
