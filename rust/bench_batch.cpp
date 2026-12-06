#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <unordered_map>
#include <vector>
#include "../src/kunoda_rust.h"

typedef std::unordered_map<std::string, std::string> Cache;

static bool read_file(const std::string& path, std::vector<uint8_t>& out) {
    FILE* f = fopen(path.c_str(), "rb");
    if (!f) return false;
    fseek(f, 0, SEEK_END);
    long n = ftell(f);
    fseek(f, 0, SEEK_SET);
    if (n < 0) { fclose(f); return false; }
    out.resize((size_t)n);
    size_t got = n ? fread(out.data(), 1, (size_t)n, f) : 0;
    fclose(f);
    return got == (size_t)n;
}

// Format powcache.dat: [len][nama] [4 byte magic] [versi uint32] [compactsize jumlah] [jumlah x (32 kunci + 32 nilai)] [32 checksum]
static bool load_cache(const std::string& path, Cache& c) {
    std::vector<uint8_t> d;
    if (!read_file(path, d) || d.size() < 22) {
        fprintf(stderr, "tidak bisa membaca cache: %s\n", path.c_str());
        return false;
    }
    size_t pos = 0;
    size_t n = d[pos++];
    pos += n + 4 + 4;
    if (pos >= d.size()) return false;
    uint64_t count = 0;
    uint8_t cs = d[pos++];
    if (cs < 253) count = cs;
    else if (cs == 253) { count = (uint64_t)d[pos] | ((uint64_t)d[pos + 1] << 8); pos += 2; }
    else if (cs == 254) { uint32_t v; memcpy(&v, &d[pos], 4); count = v; pos += 4; }
    else { memcpy(&count, &d[pos], 8); pos += 8; }
    if (pos + count * 64 + 32 != d.size()) {
        fprintf(stderr, "ukuran cache tidak cocok: %s\n", path.c_str());
        return false;
    }
    c.reserve((size_t)count);
    for (uint64_t i = 0; i < count; i++) {
        c.emplace(std::string((const char*)&d[pos], 32), std::string((const char*)&d[pos + 32], 32));
        pos += 64;
    }
    return true;
}

int main(int argc, char** argv) {
    if (argc < 3) {
        fprintf(stderr, "pemakaian: %s CACHE_LAMA FOLDER_BLOCKS [JUMLAH_HEADER]\n", argv[0]);
        return 2;
    }
    size_t want = argc > 3 ? (size_t)atol(argv[3]) : 1200;
    Cache cache;
    if (!load_cache(argv[1], cache)) return 2;

    // kumpulkan semua header (80 byte pertama tiap blok)
    std::vector<uint8_t> all;
    const uint8_t magic[4] = {0x24, 0x25, 0x26, 0x27};
    for (int fi = 0;; fi++) {
        char name[1024];
        snprintf(name, sizeof name, "%s/blk%05d.dat", argv[2], fi);
        std::vector<uint8_t> d;
        if (!read_file(name, d)) break;
        size_t pos = 0;
        while (pos + 8 <= d.size()) {
            if (memcmp(&d[pos], magic, 4) != 0) {
                if (d[pos] == 0 && d[pos + 1] == 0 && d[pos + 2] == 0 && d[pos + 3] == 0) break;
                pos++;
                continue;
            }
            uint32_t sz;
            memcpy(&sz, &d[pos + 4], 4);
            if (sz < 80 || pos + 8 + (size_t)sz > d.size()) break;
            all.insert(all.end(), d.begin() + pos + 8, d.begin() + pos + 8 + 80);
            pos += 8 + (size_t)sz;
        }
    }
    size_t total = all.size() / 80;
    if (total == 0) {
        fprintf(stderr, "tidak ada header terbaca\n");
        return 2;
    }
    size_t n = want < total ? want : total;
    std::vector<uint8_t> sel(n * 80);
    for (size_t i = 0; i < n; i++) memcpy(&sel[i * 80], &all[(i * total / n) * 80], 80);

    std::vector<uint8_t> expect(n * 32);
    std::vector<char> have(n, 0);
    size_t known = 0;
    for (size_t i = 0; i < n; i++) {
        uint8_t key[32];
        kunoda_double_sha256(&sel[i * 80], 80, key);
        auto it = cache.find(std::string((const char*)key, 32));
        if (it != cache.end()) {
            memcpy(&expect[i * 32], it->second.data(), 32);
            have[i] = 1;
            known++;
        }
    }
    printf("%zu header dipilih (merata di seluruh rantai), %zu punya pembanding di cache lama\n", n, known);

    const size_t thread_counts[3] = {1, 2, 4};
    int problems = 0;
    size_t only = argc > 4 ? (size_t)atol(argv[4]) : 0;
    for (size_t t : thread_counts) {
        if (only && t != only) continue;
        std::vector<uint8_t> out(n * 32);
        auto t0 = std::chrono::steady_clock::now();
        int rc = kunoda_hash_batch(sel.data(), n, t, out.data());
        auto t1 = std::chrono::steady_clock::now();
        double sec = std::chrono::duration<double>(t1 - t0).count();
        size_t bad = 0;
        for (size_t i = 0; i < n; i++)
            if (have[i] && memcmp(&out[i * 32], &expect[i * 32], 32) != 0) bad++;
        printf("thread=%zu | rc=%d | %.1f detik | %.1f hash/detik | beda dari cache: %zu\n", t, rc, sec, (double)n / sec, bad);
        problems += (int)bad + (rc != 0);
    }
    return problems ? 1 : 0;
}
