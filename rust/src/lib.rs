pub mod ripemd160;
pub mod cn_hash;
pub mod kunoda_hash;
pub mod hash_selection;
pub mod core_hash;
pub mod pow;
pub mod merkle;
pub mod tx;
pub mod ffi_tx;
pub mod batch;
pub mod ffi_algos;

use sha2::{Digest, Sha256};
use std::slice;

/// Panjang 0 selalu dianggap input kosong (pointer boleh null).
/// Selain itu pointer wajib tidak null.
unsafe fn input_slice<'a>(p: *const u8, len: usize) -> Option<&'a [u8]> {
    if len == 0 {
        return Some(&[]);
    }
    if p.is_null() {
        return None;
    }
    Some(unsafe { slice::from_raw_parts(p, len) })
}

/// SHA256 sekali. Return 0 = ok, -1 = argumen tidak valid.
/// `out` harus menunjuk ke buffer minimal 32 byte.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kunoda_sha256(input: *const u8, len: usize, out: *mut u8) -> i32 {
    if out.is_null() {
        return -1;
    }
    let Some(data) = (unsafe { input_slice(input, len) }) else {
        return -1;
    };
    let digest = Sha256::digest(data);
    unsafe { std::ptr::copy_nonoverlapping(digest.as_ptr(), out, 32) };
    0
}

/// Double SHA256 (block hash Kunoda). Return 0 = ok, -1 = argumen tidak valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kunoda_double_sha256(input: *const u8, len: usize, out: *mut u8) -> i32 {
    if out.is_null() {
        return -1;
    }
    let Some(data) = (unsafe { input_slice(input, len) }) else {
        return -1;
    };
    let digest = Sha256::digest(Sha256::digest(data));
    unsafe { std::ptr::copy_nonoverlapping(digest.as_ptr(), out, 32) };
    0
}

/// 1 kalau string hex 64 karakter valid, 0 kalau tidak.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kunoda_is_valid_hash_hex(s: *const u8, len: usize) -> u8 {
    let Some(data) = (unsafe { input_slice(s, len) }) else {
        return 0;
    };
    (data.len() == 64 && data.iter().all(|b| b.is_ascii_hexdigit())) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY_DOUBLE_SHA: &str =
        "5df6e0e2761359d30a8275058e299fcc0381534545f55cf43e41983f5d4c9456";

    #[test]
    fn test_double_sha256_empty() {
        let mut out = [0u8; 32];
        let rc = unsafe { kunoda_double_sha256(b"".as_ptr(), 0, out.as_mut_ptr()) };
        assert_eq!(rc, 0);
        assert_eq!(hex::encode(out), EMPTY_DOUBLE_SHA);
    }

    #[test]
    fn test_sha256_hello() {
        let mut out = [0u8; 32];
        let input = b"hello";
        let rc = unsafe { kunoda_sha256(input.as_ptr(), input.len(), out.as_mut_ptr()) };
        assert_eq!(rc, 0);
        assert_eq!(
            hex::encode(out),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }

    #[test]
    fn test_is_valid_hash_hex() {
        let valid = b"5df6e0e2761359d30a8275058e299fcc0381534545f55cf43e41983f5d4c9456";
        assert_eq!(unsafe { kunoda_is_valid_hash_hex(valid.as_ptr(), valid.len()) }, 1);
        let invalid = b"zzzz";
        assert_eq!(unsafe { kunoda_is_valid_hash_hex(invalid.as_ptr(), invalid.len()) }, 0);
    }

    #[test]
    fn null_ptr_with_zero_len_is_empty_input() {
        let mut out = [0u8; 32];
        let rc = unsafe { kunoda_double_sha256(std::ptr::null(), 0, out.as_mut_ptr()) };
        assert_eq!(rc, 0);
        assert_eq!(hex::encode(out), EMPTY_DOUBLE_SHA);
    }

    #[test]
    fn null_ptr_with_len_is_error() {
        let mut out = [0u8; 32];
        assert_eq!(unsafe { kunoda_sha256(std::ptr::null(), 5, out.as_mut_ptr()) }, -1);
    }
}

/// GhostRider (sama seperti HashGR di C++).
/// input: header (biasanya 80 byte). prev_block_hash: 32 byte mentah (urutan memori uint256).
/// out: 32 byte hash PoW (urutan memori uint256, sama seperti hasil HashGR di C++).
/// Return 0 = ok, -1 = argumen tidak valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kunoda_hash_c(
    input: *const u8,
    len: usize,
    prev_block_hash: *const u8,
    out: *mut u8,
) -> i32 {
    if prev_block_hash.is_null() || out.is_null() {
        return -1;
    }
    let Some(data) = (unsafe { input_slice(input, len) }) else {
        return -1;
    };
    let mut prev = [0u8; 32];
    unsafe { std::ptr::copy_nonoverlapping(prev_block_hash, prev.as_mut_ptr(), 32) };

    let hs = crate::hash_selection::HashSelection::new(prev, (0..15).collect(), (0..6).collect());
    let algo = hs.get_algo_indexes();
    let cn = hs.get_cn_indexes();
    if algo.len() < 15 || cn.len() < 3 {
        return -1;
    }
    let core: [i32; 15] = algo[..15].try_into().unwrap();
    let cn3: [i32; 3] = cn[..3].try_into().unwrap();

    let result = crate::kunoda_hash::kunoda_hash(data, &core, &cn3);
    unsafe { std::ptr::copy_nonoverlapping(result.as_ptr(), out, 32) };
    0
}

#[cfg(test)]
mod wrapper_tests {
    use super::*;

    // Header blok 390297 dari console wallet
    const HEADER: &str = "000000209c9bedff32b94092c78b174874315111da9b29c24fc8fdbaffdaca2bb0f92cc93c42fd2c708838a40034f0dabfcc509444f516521fdba3e09e89787be7f7554499abf76aa19e081fa0000300";

    #[test]
    fn kunoda_hash_c_matches_direct_call() {
        let h = hex::decode(HEADER).unwrap();
        let prev: [u8; 32] = h[4..36].try_into().unwrap();

        let mut out = [0u8; 32];
        let rc = unsafe { kunoda_hash_c(h.as_ptr(), h.len(), prev.as_ptr(), out.as_mut_ptr()) };
        assert_eq!(rc, 0);

        // Pembanding: hitung lewat jalur Rust langsung
        let hs = crate::hash_selection::HashSelection::new(prev, (0..15).collect(), (0..6).collect());
        let core: [i32; 15] = hs.get_algo_indexes()[..15].try_into().unwrap();
        let cn3: [i32; 3] = hs.get_cn_indexes()[..3].try_into().unwrap();
        let expected = crate::kunoda_hash::kunoda_hash(&h, &core, &cn3);
        assert_eq!(out, expected);

        // Hash blok nyata ini harus berawalan nol (memenuhi PoW)
        let mut shown = out;
        shown.reverse();
        assert!(hex::encode(shown).starts_with("000"));
    }

    #[test]
    fn kunoda_hash_c_rejects_null_pointers() {
        let mut out = [0u8; 32];
        let prev = [0u8; 32];
        assert_eq!(unsafe { kunoda_hash_c(std::ptr::null(), 80, prev.as_ptr(), out.as_mut_ptr()) }, -1);
        assert_eq!(unsafe { kunoda_hash_c(prev.as_ptr(), 32, std::ptr::null(), out.as_mut_ptr()) }, -1);
        assert_eq!(unsafe { kunoda_hash_c(prev.as_ptr(), 32, prev.as_ptr(), std::ptr::null_mut()) }, -1);
    }
}
