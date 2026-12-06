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

static std::string rev_hex(const uint8_t* p) {
    static const char* hx = "0123456789abcdef";
    std::string s;
    for (int i = 31; i >= 0; i--) { s += hx[p[i] >> 4]; s += hx[p[i] & 15]; }
    return s;
}

int main(int argc, char** argv) {
    if (argc < 4) {
        fprintf(stderr, "pemakaian: %s CACHE_LAMA CACHE_BARU FOLDER_BLOCKS [SHARD JUMLAH_SHARD]\n", argv[0]);
        return 2;
    }
    std::string dir = argv[3];
    int shard = argc > 4 ? atoi(argv[4]) : 0;
    int nshards = argc > 5 ? atoi(argv[5]) : 1;

    Cache oldc, newc;
    if (!load_cache(argv[1], oldc) || !load_cache(argv[2], newc)) return 2;
    fprintf(stderr, "[shard %d/%d] cache dimuat: lama=%zu baru=%zu\n", shard, nshards, oldc.size(), newc.size());

    const uint8_t magic[4] = {0x24, 0x25, 0x26, 0x27};
    uint64_t idx = 0, total = 0, in_old = 0, in_new = 0, missing = 0, ok = 0, bad = 0;

    for (int fi = 0;; fi++) {
        char name[1024];
        snprintf(name, sizeof name, "%s/blk%05d.dat", dir.c_str(), fi);
        std::vector<uint8_t> d;
        if (!read_file(name, d)) break;
        size_t pos = 0;
        while (pos + 88 <= d.size()) {
            if (memcmp(&d[pos], magic, 4) != 0) {
                if (d[pos] == 0 && d[pos + 1] == 0 && d[pos + 2] == 0 && d[pos + 3] == 0) break;
                pos++;
                continue;
            }
            uint32_t sz;
            memcpy(&sz, &d[pos + 4], 4);
            if (sz < 80 || pos + 8 + sz > d.size()) break;
            const uint8_t* hdr = &d[pos + 8];
            pos += 8 + (size_t)sz;
            if ((idx++ % (uint64_t)nshards) != (uint64_t)shard) continue;

            total++;
            if (total % 20000 == 0)
                fprintf(stderr, "[shard %d/%d] %llu blok diperiksa, %llu cocok, %llu beda\n", shard, nshards,
                        (unsigned long long)total, (unsigned long long)ok, (unsigned long long)bad);

            uint8_t key[32], out[32];
            kunoda_double_sha256(hdr, 80, key);
            std::string k((const char*)key, 32);
            const std::string* ref = nullptr;
            auto it = oldc.find(k);
            if (it != oldc.end()) { ref = &it->second; in_old++; }
            else {
                auto jt = newc.find(k);
                if (jt != newc.end()) { ref = &jt->second; in_new++; }
            }
            if (!ref) { missing++; continue; }

            int rc = kunoda_hash_c(hdr, 80, hdr + 4, out);
            if (rc != 0 || memcmp(out, ref->data(), 32) != 0) {
                bad++;
                if (bad <= 10)
                    printf("BEDA blok %s\n  cache: %s\n  Rust : %s\n", rev_hex(key).c_str(),
                           rev_hex((const uint8_t*)ref->data()).c_str(), rev_hex(out).c_str());
            } else {
                ok++;
            }
        }
    }
    printf("[shard %d/%d] blok diperiksa: %llu | ada di cache lama: %llu | hanya di cache baru: %llu | tanpa cache: %llu\n",
           shard, nshards, (unsigned long long)total, (unsigned long long)in_old,
           (unsigned long long)in_new, (unsigned long long)missing);
    printf("[shard %d/%d] hash Rust COCOK: %llu | BEDA: %llu\n", shard, nshards,
           (unsigned long long)ok, (unsigned long long)bad);
    return bad ? 1 : 0;
}
