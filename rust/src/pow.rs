use std::cmp::Ordering;

/// Setara arith_uint256::SetCompact. Angka 256-bit little-endian (urutan memori uint256 di C++).
/// Mengembalikan (target, negatif, meluap).
fn set_compact(n_compact: u32) -> ([u8; 32], bool, bool) {
    let n_size = (n_compact >> 24) as usize;
    let mut n_word = n_compact & 0x007f_ffff;
    let mut t = [0u8; 32];
    if n_size <= 3 {
        n_word >>= 8 * (3 - n_size);
        let b = n_word.to_le_bytes();
        t[0] = b[0];
        t[1] = b[1];
        t[2] = b[2];
    } else {
        let b = n_word.to_le_bytes();
        for k in 0..3 {
            let idx = n_size - 3 + k;
            if idx < 32 {
                t[idx] = b[k];
            }
        }
    }
    let negative = n_word != 0 && (n_compact & 0x0080_0000) != 0;
    let overflow = n_word != 0
        && (n_size > 34 || (n_word > 0xff && n_size > 33) || (n_word > 0xffff && n_size > 32));
    (t, negative, overflow)
}

fn cmp_le(a: &[u8; 32], b: &[u8; 32]) -> Ordering {
    for i in (0..32).rev() {
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}

/// Setara CheckProofOfWork() di src/pow.cpp.
pub fn check_pow(hash: &[u8; 32], n_bits: u32, pow_limit: &[u8; 32]) -> bool {
    let (target, negative, overflow) = set_compact(n_bits);
    if negative || overflow || target == [0u8; 32] || cmp_le(&target, pow_limit) == Ordering::Greater {
        return false;
    }
    cmp_le(hash, &target) != Ordering::Greater
}

/// hash dan pow_limit: 32 byte mentah (urutan memori uint256).
/// Return 1 = PoW valid, 0 = tidak valid, -1 = argumen tidak valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kunoda_check_pow(hash: *const u8, n_bits: u32, pow_limit: *const u8) -> i32 {
    if hash.is_null() || pow_limit.is_null() {
        return -1;
    }
    let mut h = [0u8; 32];
    let mut l = [0u8; 32];
    unsafe {
        std::ptr::copy_nonoverlapping(hash, h.as_mut_ptr(), 32);
        std::ptr::copy_nonoverlapping(pow_limit, l.as_mut_ptr(), 32);
    }
    if check_pow(&h, n_bits, &l) { 1 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn le(hex_be: &str) -> [u8; 32] {
        let mut v = hex::decode(hex_be).unwrap();
        v.reverse();
        v.try_into().unwrap()
    }
    fn z(prefix: &str) -> String {
        format!("{}{}", prefix, "0".repeat(64 - prefix.len()))
    }

    #[test]
    fn batas_target() {
        let limit = le(&z("00ffff"));
        let target_hex = z("001fff");
        assert!(check_pow(&le(&target_hex), 0x20001fff, &limit)); // sama dengan target
        assert!(check_pow(&[0u8; 32], 0x20001fff, &limit)); // nol
        let mut above = target_hex.clone();
        above.replace_range(63..64, "1"); // target + 1
        assert!(!check_pow(&le(&above), 0x20001fff, &limit));
    }

    #[test]
    fn nbits_tidak_valid() {
        let limit = le(&z("00ffff"));
        let h = [0u8; 32];
        assert!(!check_pow(&h, 0x20000000, &limit)); // target nol
        assert!(!check_pow(&h, 0x20801fff, &limit)); // negatif
        assert!(!check_pow(&h, 0xff00ffff, &limit)); // meluap
        assert!(!check_pow(&h, 0x21001fff, &limit)); // target melebihi powLimit
    }

    #[test]
    fn nbits_kecil() {
        let limit = le(&z("00ffff"));
        let mut h = [0u8; 32];
        h[0] = 0x12;
        assert!(check_pow(&h, 0x01120000, &limit));
        h[0] = 0x13;
        assert!(!check_pow(&h, 0x01120000, &limit));
    }

    #[test]
    fn blok_nyata_390297() {
        // nBits 0x1f089ea1; hash PoW blok 390297 dari uji sebelumnya (urutan tampilan)
        let limit = le(&z("00ffff"));
        let h = le("0001fdeefc9be55e3cfc008166c25cbc7f471757b91d5eb49a08a811c5656872");
        assert!(check_pow(&h, 0x1f089ea1, &limit));
    }
}
