//! Antarmuka C: nama algoritma terpilih untuk satu hash blok sebelumnya (dipakai log penambang).

use crate::hash_selection::HashSelection;

/// prev_block_hash: 32 byte mentah (urutan memori uint256). out: buffer penerima, cap: ukurannya.
/// Menulis string berakhiran NUL. Return panjang string (tanpa NUL), atau -1 bila argumen tidak valid
/// atau buffer terlalu kecil.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kunoda_algos_string(prev_block_hash: *const u8, out: *mut u8, cap: usize) -> i32 {
    if prev_block_hash.is_null() || out.is_null() || cap == 0 {
        return -1;
    }
    let mut prev = [0u8; 32];
    unsafe { std::ptr::copy_nonoverlapping(prev_block_hash, prev.as_mut_ptr(), 32) };
    let hs = HashSelection::new(prev, (0..15).collect(), (0..6).collect());
    let s = hs.get_hash_selection_string();
    let b = s.as_bytes();
    if b.len() + 1 > cap {
        return -1;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(b.as_ptr(), out, b.len());
        *out.add(b.len()) = 0;
    }
    b.len() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_nol_urutan_asli() {
        let prev = [0u8; 32];
        let mut buf = [0u8; 256];
        let n = unsafe { kunoda_algos_string(prev.as_ptr(), buf.as_mut_ptr(), buf.len()) };
        assert!(n > 0);
        let s = std::str::from_utf8(&buf[..n as usize]).unwrap();
        assert_eq!(
            s,
            "BlakeBmwGroestlJhKeccakCNDarkSkeinLuffaCubehashShaviteSimdCNDarkliteEchoJamsiFugueShabalWhirlpoolCNFast"
        );
        assert_eq!(buf[n as usize], 0);
    }

    #[test]
    fn buffer_terlalu_kecil_dan_pointer_null() {
        let prev = [0u8; 32];
        let mut buf = [0u8; 8];
        assert_eq!(unsafe { kunoda_algos_string(prev.as_ptr(), buf.as_mut_ptr(), buf.len()) }, -1);
        assert_eq!(unsafe { kunoda_algos_string(std::ptr::null(), buf.as_mut_ptr(), buf.len()) }, -1);
    }
}
