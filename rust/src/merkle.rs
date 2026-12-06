use sha2::{Digest, Sha256};

/// Setara ComputeMerkleRoot() di src/consensus/merkle.cpp. Mengembalikan (akar, mutated).
pub fn merkle_root(mut hashes: Vec<[u8; 32]>) -> ([u8; 32], bool) {
    let mut mutation = false;
    while hashes.len() > 1 {
        // pasangan bersebelahan yang sama (dicek sebelum elemen ganjil diduplikasi)
        let mut pos = 0;
        while pos + 1 < hashes.len() {
            if hashes[pos] == hashes[pos + 1] {
                mutation = true;
            }
            pos += 2;
        }
        if hashes.len() & 1 == 1 {
            let last = hashes[hashes.len() - 1];
            hashes.push(last);
        }
        let mut next: Vec<[u8; 32]> = Vec::with_capacity(hashes.len() / 2);
        for pair in hashes.chunks(2) {
            let mut buf = [0u8; 64];
            buf[..32].copy_from_slice(&pair[0]);
            buf[32..].copy_from_slice(&pair[1]);
            let d = Sha256::digest(Sha256::digest(buf));
            let mut o = [0u8; 32];
            o.copy_from_slice(&d);
            next.push(o);
        }
        hashes = next;
    }
    match hashes.first() {
        Some(h) => (*h, mutation),
        None => ([0u8; 32], mutation),
    }
}

/// hashes: count x 32 byte berurutan (boleh null kalau count == 0). out: 32 byte.
/// mutated: boleh null; kalau tidak, diisi 1 bila mutasi terdeteksi, 0 bila tidak.
/// Return 0 = ok, -1 = argumen tidak valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kunoda_merkle_root(
    hashes: *const u8,
    count: usize,
    out: *mut u8,
    mutated: *mut i32,
) -> i32 {
    if out.is_null() || (hashes.is_null() && count != 0) || count > usize::MAX / 64 {
        return -1;
    }
    let mut v: Vec<[u8; 32]> = Vec::with_capacity(count);
    for i in 0..count {
        let mut h = [0u8; 32];
        unsafe { std::ptr::copy_nonoverlapping(hashes.add(i * 32), h.as_mut_ptr(), 32) };
        v.push(h);
    }
    let (root, m) = merkle_root(v);
    unsafe {
        std::ptr::copy_nonoverlapping(root.as_ptr(), out, 32);
        if !mutated.is_null() {
            *mutated = if m { 1 } else { 0 };
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(n: u8) -> [u8; 32] {
        [n; 32]
    }
    fn pair(a: &[u8; 32], b: &[u8; 32]) -> [u8; 32] {
        let mut buf = [0u8; 64];
        buf[..32].copy_from_slice(a);
        buf[32..].copy_from_slice(b);
        let d = Sha256::digest(Sha256::digest(buf));
        let mut o = [0u8; 32];
        o.copy_from_slice(&d);
        o
    }

    #[test]
    fn kosong_dan_satu() {
        assert_eq!(merkle_root(vec![]), ([0u8; 32], false));
        assert_eq!(merkle_root(vec![h(7)]), (h(7), false));
    }

    #[test]
    fn dua_hash() {
        let (r, m) = merkle_root(vec![h(1), h(2)]);
        assert_eq!(r, pair(&h(1), &h(2)));
        assert!(!m);
    }

    #[test]
    fn ganjil_menduplikasi_terakhir() {
        let (r3, m3) = merkle_root(vec![h(1), h(2), h(3)]);
        let (r4, m4) = merkle_root(vec![h(1), h(2), h(3), h(3)]);
        assert_eq!(r3, r4); // akar sama...
        assert!(!m3);
        assert!(m4); // ...tapi daftar kedua ditandai bermutasi
    }

    #[test]
    fn pasangan_sama() {
        let (r, m) = merkle_root(vec![h(5), h(5)]);
        assert_eq!(r, pair(&h(5), &h(5)));
        assert!(m);
    }
}
