#include <stddef.h>
#include <string.h>
// Header sph_* asli dari repo KUNODA
#include "sph_blake.h"
#include "sph_bmw.h"
#include "sph_groestl.h"
#include "sph_jh.h"
#include "sph_keccak.h"
#include "sph_skein.h"
#include "sph_luffa.h"
#include "sph_cubehash.h"
#include "sph_shavite.h"
#include "sph_simd.h"
#include "sph_echo.h"
#include "sph_hamsi.h"
#include "sph_fugue.h"
#include "sph_shabal.h"
#include "sph_whirlpool.h"
#include "sph_sha2.h"

// ALGO index SAMA kayak ALGO_MAP di hash_selection.rs
// 0 Blake, 1 Bmw, 2 Groestl, 3 Jh, 4 Keccak, 5 Skein, 6 Luffa, 7 Cubehash
// 8 Shavite, 9 Simd, 10 Echo, 11 Hamsi/Jamsi, 12 Fugue, 13 Shabal, 14 Whirlpool, 15 Sha512
// out selalu 64 byte
void kunoda_sph_hash(int algo, const unsigned char *in, size_t len, unsigned char *out) {
    switch (algo) {
        case 0: { sph_blake512_context c; sph_blake512_init(&c); sph_blake512(&c, in, len); sph_blake512_close(&c, out); break; }
        case 1: { sph_bmw512_context c; sph_bmw512_init(&c); sph_bmw512(&c, in, len); sph_bmw512_close(&c, out); break; }
        case 2: { sph_groestl512_context c; sph_groestl512_init(&c); sph_groestl512(&c, in, len); sph_groestl512_close(&c, out); break; }
        case 3: { sph_jh512_context c; sph_jh512_init(&c); sph_jh512(&c, in, len); sph_jh512_close(&c, out); break; }
        case 4: { sph_keccak512_context c; sph_keccak512_init(&c); sph_keccak512(&c, in, len); sph_keccak512_close(&c, out); break; }
        case 5: { sph_skein512_context c; sph_skein512_init(&c); sph_skein512(&c, in, len); sph_skein512_close(&c, out); break; }
        case 6: { sph_luffa512_context c; sph_luffa512_init(&c); sph_luffa512(&c, in, len); sph_luffa512_close(&c, out); break; }
        case 7: { sph_cubehash512_context c; sph_cubehash512_init(&c); sph_cubehash512(&c, in, len); sph_cubehash512_close(&c, out); break; }
        case 8: { sph_shavite512_context c; sph_shavite512_init(&c); sph_shavite512(&c, in, len); sph_shavite512_close(&c, out); break; }
        case 9: { sph_simd512_context c; sph_simd512_init(&c); sph_simd512(&c, in, len); sph_simd512_close(&c, out); break; }
        case 10: { sph_echo512_context c; sph_echo512_init(&c); sph_echo512(&c, in, len); sph_echo512_close(&c, out); break; }
        case 11: { sph_hamsi512_context c; sph_hamsi512_init(&c); sph_hamsi512(&c, in, len); sph_hamsi512_close(&c, out); break; }
        case 12: { sph_fugue512_context c; sph_fugue512_init(&c); sph_fugue512(&c, in, len); sph_fugue512_close(&c, out); break; }
        case 13: { sph_shabal512_context c; sph_shabal512_init(&c); sph_shabal512(&c, in, len); sph_shabal512_close(&c, out); break; }
        case 14: { sph_whirlpool_context c; sph_whirlpool_init(&c); sph_whirlpool(&c, in, len); sph_whirlpool_close(&c, out); break; }
        case 15: { sph_sha512_context c; sph_sha512_init(&c); sph_sha512(&c, in, len); sph_sha512_close(&c, out); break; }
        default: memset(out, 0, 64); break;
    }
}
