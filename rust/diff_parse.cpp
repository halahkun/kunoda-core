#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <algorithm>
#include <random>
#include <string>
#include <vector>
#include <primitives/block.h>
#include <streams.h>
#include <version.h>
#include "../src/kunoda_rust.h"

static std::mt19937_64 rng(99);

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

static std::vector<std::vector<uint8_t>> load_blocks(const std::string& dir, size_t stride, size_t max_n) {
    std::vector<std::vector<uint8_t>> out;
    const uint8_t magic[4] = {0x24, 0x25, 0x26, 0x27};
    size_t idx = 0;
    for (int fi = 0; out.size() < max_n; fi++) {
        char name[1024];
        snprintf(name, sizeof name, "%s/blk%05d.dat", dir.c_str(), fi);
        std::vector<uint8_t> d;
        if (!read_file(name, d)) break;
        size_t pos = 0;
        while (pos + 8 <= d.size() && out.size() < max_n) {
            if (memcmp(&d[pos], magic, 4) != 0) {
                if (d[pos] == 0 && d[pos + 1] == 0 && d[pos + 2] == 0 && d[pos + 3] == 0) break;
                pos++;
                continue;
            }
            uint32_t sz;
            memcpy(&sz, &d[pos + 4], 4);
            if (sz < 80 || pos + 8 + (size_t)sz > d.size()) break;
            if (idx++ % stride == 0)
                out.emplace_back(d.begin() + pos + 8, d.begin() + pos + 8 + sz);
            pos += 8 + (size_t)sz;
        }
    }
    return out;
}

// C++: 1 = diterima tanpa sisa byte, 0 = ditolak (atau ada sisa byte)
static int cpp_block(const std::vector<uint8_t>& data, size_t& tx_count) {
    try {
        CDataStream ss(data, SER_NETWORK, PROTOCOL_VERSION);
        CBlock block;
        ss >> block;
        if (!ss.empty()) return 0;
        tx_count = block.vtx.size();
        return 1;
    } catch (const std::exception&) {
        return 0;
    }
}

// separuh kasus: dekat awal struktur (jumlah transaksi dan awal transaksi pertama)
static size_t pick_pos(size_t size) {
    if (rng() % 2 == 0 && size > 81) return std::min<size_t>(size - 1, 80 + rng() % 16);
    return rng() % size;
}

static std::vector<uint8_t> mutate(const std::vector<uint8_t>& in, int& kind) {
    std::vector<uint8_t> v = in;
    kind = (int)(rng() % 8);
    switch (kind) {
    case 0:
        break;
    case 1: {
        int n = 1 + (int)(rng() % 3);
        for (int i = 0; i < n; i++) v[pick_pos(v.size())] = (uint8_t)rng();
        break;
    }
    case 2:
        v.resize(rng() % v.size());
        break;
    case 3: {
        int n = 1 + (int)(rng() % 8);
        for (int i = 0; i < n; i++) v.push_back((uint8_t)rng());
        break;
    }
    case 4:
        v[pick_pos(v.size())] = (uint8_t)(0xfd + rng() % 3);
        break;
    case 5:
        v.erase(v.begin() + (long)pick_pos(v.size()));
        break;
    case 6: {
        size_t p = pick_pos(v.size());
        uint8_t x = v[p];
        v.insert(v.begin() + (long)p, x);
        break;
    }
    default: {
        size_t n = rng() % 300;
        v.resize(n);
        for (auto& b : v) b = (uint8_t)rng();
        break;
    }
    }
    return v;
}

int main(int argc, char** argv) {
    if (argc < 2) {
        fprintf(stderr, "pemakaian: %s FOLDER_BLOCKS [ITERASI] [STRIDE]\n", argv[0]);
        return 2;
    }
    long iterations = argc > 2 ? atol(argv[2]) : 2000000;
    size_t stride = argc > 3 ? (size_t)atol(argv[3]) : 100;
    auto blocks = load_blocks(argv[1], stride, 6000);
    if (blocks.empty()) {
        fprintf(stderr, "tidak ada blok terbaca\n");
        return 2;
    }
    fprintf(stderr, "%zu blok contoh dimuat\n", blocks.size());

    long total_kind[8] = {0}, acc_cpp[8] = {0}, mismatches = 0;
    for (long it = 0; it < iterations; it++) {
        const std::vector<uint8_t>& base = blocks[rng() % blocks.size()];
        int kind = 0;
        std::vector<uint8_t> v = mutate(base, kind);
        size_t cnt_cpp = 0, cnt_rs = 0;
        int a = cpp_block(v, cnt_cpp);
        int b = kunoda_parse_block(v.empty() ? nullptr : v.data(), v.size(), &cnt_rs);
        total_kind[kind]++;
        if (a == 1) acc_cpp[kind]++;
        if (b < 0 || a != b || (a == 1 && cnt_cpp != cnt_rs)) {
            mismatches++;
            if (mismatches <= 5) {
                char fname[64];
                snprintf(fname, sizeof fname, "/tmp/diff_parse_fail_%ld.bin", mismatches);
                FILE* f = fopen(fname, "wb");
                if (f) {
                    fwrite(v.data(), 1, v.size(), f);
                    fclose(f);
                }
                printf("BEDA (jenis %d, ukuran %zu): C++=%d Rust=%d | transaksi C++=%zu Rust=%zu | disimpan di %s\n",
                       kind, v.size(), a, b, cnt_cpp, cnt_rs, fname);
            }
        }
    }
    static const char* names[8] = {"tanpa perubahan", "ganti byte", "potong", "tambah sisa byte",
                                   "compact-size aneh", "hapus byte", "gandakan byte", "byte acak penuh"};
    for (int k = 0; k < 8; k++)
        printf("  %-18s: %8ld kasus, %8ld diterima C++\n", names[k], total_kind[k], acc_cpp[k]);
    printf("selesai: %ld kasus | %ld beda\n", iterations, mismatches);
    return mismatches ? 1 : 0;
}
