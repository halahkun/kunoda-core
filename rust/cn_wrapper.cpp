#include <cryptonote/slow-hash.h>
#include <stdint.h>
#include <string.h>

// Expose ke Rust sebagai C murni
// selection: 0=Dark, 1=Darklite, 2=CNFast, 3=CNLite, 4=Turtle, 5=Turtlelite
// Sama persis kayak cnHash() di hash_selection.cpp line 196
extern "C" void kunoda_cn_hash(const void* input, void* output, uint32_t len, int selection) {
    const char* in = (const char*)input;
    char* out = (char*)output;
    switch (selection) {
        case 0: crypto::cryptonight_dark_hash(in, out, len, 1); break;
        case 1: crypto::cryptonight_darklite_hash(in, out, len, 1); break;
        case 2: crypto::cryptonight_cnfast_hash(in, out, len, 1); break;
        case 3: crypto::cryptonight_cnlite_hash(in, out, len, 1); break;
        case 4: crypto::cryptonight_turtle_hash(in, out, len, 1); break;
        case 5: crypto::cryptonight_turtlelite_hash(in, out, len, 1); break;
        default: crypto::cryptonight_dark_hash(in, out, len, 1); break;
    }
}
