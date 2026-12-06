// coreHash - CICILAN 4a - Port dispatcher dari src/hash.cpp
// Hash beneran dihitung pake sph_* C asli via sph_wrapper.c, jadi 100% sama.
use crate::hash_selection::HashSelection;

extern "C" { fn kunoda_sph_hash(algo: i32, input: *const u8, len: usize, out: *mut u8); }

/// Satu langkah sph: input -> 64 byte output
pub fn sph_hash(algo: i32, input: &[u8]) -> [u8; 64] {
    let mut out = [0u8; 64];
    unsafe { kunoda_sph_hash(algo, input.as_ptr(), input.len(), out.as_mut_ptr()); }
    out
}

/// Port 1:1 coreHash() di C++: jalankan 16 algo berurutan sesuai HashSelection.
/// Tiap langkah: input = output 64 byte dari langkah sebelumnya, kecuali langkah pertama pake block header.
/// Di C++ aslinya: coreHash(block_header, hash_selection) -> 64 byte final
pub fn core_hash(input: &[u8], sel: &HashSelection) -> [u8; 64] {
    let mut cur: Vec<u8> = input.to_vec();
    for &algo in sel.get_algo_indexes().iter() {
        let out = sph_hash(algo, &cur);
        cur = out.to_vec();
    }
    let mut final_out = [0u8; 64];
    final_out.copy_from_slice(&cur);
    final_out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash_selection::HashSelection as HS;

    #[test]
    fn sha512_known_vector() {
        // sph_sha512("abc") harus sama kayak sha512 standar
        let out = sph_hash(15, b"abc");
        assert_eq!(hex::encode(out), "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f");
    }
    #[test]
    fn blake512_not_zero_and_deterministic() {
        let a = sph_hash(0, b"hello");
        let b = sph_hash(0, b"hello");
        let c = sph_hash(0, b"hellx");
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_ne!(a, [0u8; 64]);
    }
    #[test]
    fn all_16_algos_run_no_crash() {
        for algo in 0..16 {
            let out = sph_hash(algo, b"test");
            assert_ne!(out, [0u8; 64], "algo {} returned zero!", algo);
        }
    }
    #[test]
    fn core_hash_chain_is_deterministic() {
        let h = [0u8; 32];
        let sel = HS::new(h, (0..16).collect(), (0..6).collect());
        let a = core_hash(b"blockheader", &sel);
        let b = core_hash(b"blockheader", &sel);
        assert_eq!(a, b);
        assert_ne!(a, [0u8; 64]);
    }
}

// Helper buat langkah pertama kunoda_hash: input bisa 80 byte, bukan 64
pub fn core_hash_bytes(input: &[u8], selection: i32) -> [u8; 64] { sph_hash(selection, input) }
