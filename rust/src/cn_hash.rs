use std::os::raw::{c_int, c_uint, c_void};

extern "C" {
    fn kunoda_cn_hash(input: *const c_void, output: *mut c_void, len: c_uint, selection: c_int);
}

/// Port 1:1 cnHash() dari hash_selection.cpp
/// Input: 64 byte (uint512), Output: 64 byte (uint512)
/// Tapi cn_slow_hash cuma nulis 32 byte pertama, sisanya 0 - sama kayak C++ asli
pub fn cn_hash(input_64: &[u8; 64], selection: i32) -> [u8; 64] {
    let mut out = [0u8; 64];
    unsafe {
        kunoda_cn_hash(
            input_64.as_ptr() as *const c_void,
            out.as_mut_ptr() as *mut c_void,
            64 as c_uint,
            selection as c_int,
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_6_cn_variants_run_no_crash() {
        let input = [0xAB_u8; 64];
        for sel in 0..6 {
            let out = cn_hash(&input, sel);
            // CN hash ga boleh nol semua
            assert!(out.iter().any(|&b| b != 0), "sel {} returned zero", sel);
        }
    }

    #[test]
    fn cn_hash_is_deterministic() {
        let input = [0x11_u8; 64];
        let a = cn_hash(&input, 0);
        let b = cn_hash(&input, 0);
        assert_eq!(a, b);
        // Beda varian harus beda hasil
        let c = cn_hash(&input, 4);
        assert_ne!(a, c);
    }
}
