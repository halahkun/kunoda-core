//! Hash PoW GhostRider untuk banyak header sekaligus, dibagi ke beberapa thread.
//! Dipakai untuk mempercepat sinkronisasi: hash dihitung paralel lalu dimasukkan ke PoW cache.

use crate::hash_selection::HashSelection;
use crate::kunoda_hash::kunoda_hash;
use std::sync::atomic::{AtomicBool, Ordering};

/// Hash PoW satu header (80 byte). None bila header terlalu pendek.
pub fn pow_hash(header: &[u8]) -> Option<[u8; 32]> {
    let prev: [u8; 32] = header.get(4..36)?.try_into().ok()?;
    let hs = HashSelection::new(prev, (0..15).collect(), (0..6).collect());
    let algo = hs.get_algo_indexes();
    let cn = hs.get_cn_indexes();
    let core: [i32; 15] = algo.get(..15)?.try_into().ok()?;
    let cn3: [i32; 3] = cn.get(..3)?.try_into().ok()?;
    Some(kunoda_hash(header, &core, &cn3))
}

/// headers: n x 80 byte berurutan; out: n x 32 byte. Mengembalikan false bila ada yang gagal.
pub fn pow_hash_batch(headers: &[u8], n: usize, threads: usize, out: &mut [u8]) -> bool {
    if n == 0 {
        return true;
    }
    if headers.len() != n * 80 || out.len() != n * 32 {
        return false;
    }
    let threads = threads.max(1).min(n);
    let per = (n + threads - 1) / threads;
    let ok = AtomicBool::new(true);
    std::thread::scope(|s| {
        for (hc, oc) in headers.chunks(per * 80).zip(out.chunks_mut(per * 32)) {
            let ok_ref = &ok;
            let spawned = std::thread::Builder::new()
                .stack_size(16 << 20)
                .spawn_scoped(s, move || {
                    for (h, o) in hc.chunks(80).zip(oc.chunks_mut(32)) {
                        match pow_hash(h) {
                            Some(r) => o.copy_from_slice(&r),
                            None => ok_ref.store(false, Ordering::Relaxed),
                        }
                    }
                });
            if spawned.is_err() {
                ok.store(false, Ordering::Relaxed);
            }
        }
    });
    ok.load(Ordering::Relaxed)
}

/// headers: n x 80 byte berurutan. out: n x 32 byte. threads: 0 = otomatis (jumlah inti).
/// Return 0 = ok, -1 = argumen tidak valid atau ada header yang gagal diproses.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kunoda_hash_batch(headers: *const u8, n: usize, threads: usize, out: *mut u8) -> i32 {
    if n == 0 {
        return 0;
    }
    if headers.is_null() || out.is_null() || n > usize::MAX / 80 {
        return -1;
    }
    let h = unsafe { std::slice::from_raw_parts(headers, n * 80) };
    let o = unsafe { std::slice::from_raw_parts_mut(out, n * 32) };
    let t = if threads == 0 {
        std::thread::available_parallelism().map(|v| v.get()).unwrap_or(1)
    } else {
        threads
    };
    if pow_hash_batch(h, n, t, o) {
        0
    } else {
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Header blok 390297 dan hash PoW-nya (urutan tampilan), dari uji sebelumnya.
    const HEADER: &str = "000000209c9bedff32b94092c78b174874315111da9b29c24fc8fdbaffdaca2bb0f92cc93c42fd2c708838a40034f0dabfcc509444f516521fdba3e09e89787be7f7554499abf76aa19e081fa0000300";
    const EXPECT: &str = "0001fdeefc9be55e3cfc008166c25cbc7f471757b91d5eb49a08a811c5656872";

    fn expected() -> [u8; 32] {
        let mut v = hex::decode(EXPECT).unwrap();
        v.reverse();
        v.try_into().unwrap()
    }

    #[test]
    fn satu_header_cocok() {
        let h = hex::decode(HEADER).unwrap();
        assert_eq!(pow_hash(&h), Some(expected()));
    }

    #[test]
    fn batch_sama_untuk_semua_jumlah_thread() {
        let h = hex::decode(HEADER).unwrap();
        let n = 5;
        let mut all = Vec::new();
        for _ in 0..n {
            all.extend_from_slice(&h);
        }
        let exp = expected();
        for t in 1..=4 {
            let mut out = vec![0u8; n * 32];
            assert!(pow_hash_batch(&all, n, t, &mut out));
            for i in 0..n {
                assert_eq!(&out[i * 32..(i + 1) * 32], &exp[..]);
            }
        }
    }

    #[test]
    fn batch_kosong_dan_salah_ukuran() {
        let mut out: Vec<u8> = vec![];
        assert!(pow_hash_batch(&[], 0, 2, &mut out));
        let mut out2 = vec![0u8; 32];
        assert!(!pow_hash_batch(&[0u8; 79], 1, 1, &mut out2));
    }
}
