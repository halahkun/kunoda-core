use crate::cn_hash::cn_hash;

/// KunodaHash final - port 1:1 dari hash.h
/// hash[0..17] = 18 langkah
/// i 0-4   : core[0..4]
/// i 5     : cn[0]
/// i 6-10  : core[5..9]
/// i 11    : cn[1]
/// i 12-16 : core[10..14]
/// i 17    : cn[2]
/// return hash[17].trim256() = 32 byte pertama dari hash[17]
pub fn kunoda_hash(
    input: &[u8],
    core_indexes: &[i32; 15],
    cn_indexes: &[i32; 3],
) -> [u8; 32] {
    let mut hashes: [[u8; 64]; 18] = [[0u8; 64]; 18];

    // hash[0] inputnya = input asli (biasanya block header 80 byte)
    // Untuk langkah selanjutnya, toHash = hash[i-1]
    // lenToHash di C++: pertama = len input, sisanya = 64
    // Kita sederhanakan: core_hash/cn_hash selalu baca 64 byte dari toHash,
    // kecuali i==0 yang baca input asli.
    // core_hash kita kemarin udah handle len variabel, jadi kita pass input asli untuk i==0.

    for i in 0..18 {
        let is_cn_step = i == 5 || i == 11 || i == 17;
        if is_cn_step {
            let cn_sel = match i {
                5 => cn_indexes[0],
                11 => cn_indexes[1],
                17 => cn_indexes[2],
                _ => unreachable!(),
            };
            let to_hash: [u8; 64] = if i == 0 {
                // ga akan kejadian, i==0 bukan CN
                [0u8; 64]
            } else {
                hashes[i - 1]
            };
            hashes[i] = cn_hash(&to_hash, cn_sel);
        } else {
            // core step
            let core_sel = if i < 5 {
                core_indexes[i]
            } else if i < 11 {
                core_indexes[i - 1]
            } else {
                // i 12..16
                core_indexes[i - 2]
            };
            if i == 0 {
                // first step: hash dari input asli
                // core_hash kita nerima &[u8], jadi pass input langsung
                // tapi core_hash return 64 byte, kita simpan
                hashes[i] = crate::core_hash::core_hash_bytes(input, core_sel);
            } else {
                hashes[i] = crate::core_hash::core_hash_bytes(&hashes[i - 1], core_sel);
            }
        }
    }

    // trim256: ambil 32 byte pertama dari hash[17]
    let mut out = [0u8; 32];
    out.copy_from_slice(&hashes[17][..32]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kunoda_hash_deterministic() {
        let input = [0x01_u8; 80];
        let core = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];
        let cn = [0, 2, 4];
        let a = kunoda_hash(&input, &core, &cn);
        let b = kunoda_hash(&input, &core, &cn);
        assert_eq!(a, b);
        assert!(a.iter().any(|&b| b != 0));
    }
}

#[cfg(test)]
mod pow_tests {
    use super::*;
    use crate::hash_selection::HashSelection;

    /// Header mentah dari `getblockheader HASH false` di console wallet.
    /// Tambahkan header blok lain di sini kalau mau bukti lebih kuat.
    const HEADERS: [&str; 7] = [
        "000000209c9bedff32b94092c78b174874315111da9b29c24fc8fdbaffdaca2bb0f92cc93c42fd2c708838a40034f0dabfcc509444f516521fdba3e09e89787be7f7554499abf76aa19e081fa0000300",
        "000000202fb615ddf740e848788b25c401419bf0771d4d49d3c46a74de580f766e3a95d0ac4128ae4f7a1ad45ce863c86b99a43af61533fd25a649400bb28df43b46d7d1a9abf76af2ad081f64000100",
        "000000206a62b2dfa7d8159c14ce695221b76d83866b5fb4da7eca7fe87818846ca6deb33b8cc347cdedb656b3288880322499af43c30b48784988fa70870492d8f30885bdabf76a469a081faa800000",
        "00000020d06639e4d7fd0ccfd8645886b8e5e67934e797ba4a596554894d0097d597ece98d35350d9c2dc5b79bf2b1603f2141c19420a7d068653a9b9cc3e83447e130c1f8abf76ad184081f07800200",

        "040000000000000000000000000000000000000000000000000000000000000000000000b8ac9b5b1e0abcf68c7e44549fb558179180e23d6e9a509dbd443728efb09e6b73003a67ff1f002021030000",
        "00000020e46acad0e7262c2f834abcd8ebec4e9bf3d6f3fba5ec0a7aa5aea19ceeafe06cfc79d2501e288fb9a7c18f3fd71d39c2aa52d6f12f3b265a207f1f044427437226613f67ff1f002030010000",
        "000000200fa4239af867868f8b9a2861e24d4f7f8f6aab2148491cea306bb434c00aea3099fc1d2dd9e05882852e1f22d557859c58dd9bdf06090800b86646761a740c042b613f67ff1f002011060000",
    ];

    fn gr_hash_of_header(header: &[u8]) -> [u8; 32] {
        let mut prev = [0u8; 32];
        prev.copy_from_slice(&header[4..36]);
        let hs = HashSelection::new(prev, (0..15).collect(), (0..6).collect());
        let algo = hs.get_algo_indexes();
        let cn = hs.get_cn_indexes();
        let core: [i32; 15] = algo[..15].try_into().unwrap();
        let cn3: [i32; 3] = cn[..3].try_into().unwrap();
        kunoda_hash(header, &core, &cn3)
    }

    /// Ubah nBits (format compact) jadi target 32 byte, urutan big-endian.
    fn target_from_bits(bits: u32) -> [u8; 32] {
        let exp = (bits >> 24) as isize;
        let mant = bits & 0x007f_ffff;
        let mut t = [0u8; 32];
        for k in 0..3isize {
            let byte = ((mant >> (8 * (2 - k))) & 0xff) as u8;
            let pos = 32 - exp + k;
            if (0..32).contains(&pos) {
                t[pos as usize] = byte;
            }
        }
        t
    }

    #[test]
    fn real_chain_blocks_meet_pow() {
        for hx in HEADERS {
            let h = hex::decode(hx).unwrap();
            assert_eq!(h.len(), 80);
            let mut shown = gr_hash_of_header(&h);
            shown.reverse(); // urutan tampilan seperti hex di wallet
            let bits = u32::from_le_bytes(h[72..76].try_into().unwrap());
            let target = target_from_bits(bits);
            println!("bits={:08x} powhash={}", bits, hex::encode(shown));
            assert!(shown <= target, "PoW TIDAK terpenuhi: {}", hex::encode(shown));
        }
    }
}
