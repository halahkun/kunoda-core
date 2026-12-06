// HashSelection - CICILAN 3 - Port 1:1 dari src/hash_selection.cpp + src/uint256.h:129
pub const ALGO_MAP: [&str; 16] = [
    "Blake", "Bmw", "Groestl", "Jh", "Keccak", "Skein", "Luffa", "Cubehash",
    "Shavite", "Simd", "Echo", "Jamsi", "Fugue", "Shabal", "Whirlpool", "Sha512",
];
pub const CN_VARIANT_MAP: [&str; 6] = [
    "CNDark", "CNDarklite", "CNFast", "CNLite", "CNTurtle", "CNTurtlelite",
];
pub const GR_GROUP: [[i32; 5]; 3] = [[0,1,2,3,4],[5,6,7,8,9],[10,11,12,13,14]];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashSelection {
    pub prev_block_hash: [u8; 32],
    pub algo_indexes: Vec<i32>,
    pub cn_indexes: Vec<i32>,
}

impl HashSelection {
    pub fn new(prev_block_hash: [u8; 32], algo_indexes: Vec<i32>, cn_indexes: Vec<i32>) -> Self {
        let cn = Self::get_random_indexes(&prev_block_hash, cn_indexes);
        let algo = Self::get_random_indexes(&prev_block_hash, algo_indexes);
        Self { prev_block_hash, algo_indexes: algo, cn_indexes: cn }
    }
    /// Port 1:1 uint256::GetNibble() di src/uint256.h
    /// index = 63 - index; if(index%2==1) return(data[index/2]>>4); return(data[index/2]&0x0F);
    /// prev_block_hash urutannya SAMA kayak `data` di C++ (urutan byte kayak hex/RPC)
    pub fn get_nibble(prev_block_hash: &[u8; 32], i: usize) -> u32 {
        let j = 63 - i;
        let b = prev_block_hash[j / 2];
        if j % 2 == 1 { (b >> 4) as u32 } else { (b & 0x0F) as u32 }
    }
    /// Port 1:1 getRandomIndexes() di src/hash_selection.cpp
    pub fn get_random_indexes(prev_block_hash: &[u8; 32], mut indexes: Vec<i32>) -> Vec<i32> {
        let total = indexes.len() as u32;
        if total == 0 { return vec![]; }
        let mut group: Vec<i32> = Vec::with_capacity(indexes.len());
        let mut index_count = 0usize;
        let mut i: i32 = 63;
        while i >= 0 {
            let mut sel = Self::get_nibble(prev_block_hash, i as usize);
            if sel >= total { sel %= total; }
            let idx = indexes[sel as usize];
            if idx >= 0 {
                group.push(idx);
                indexes[sel as usize] = -1;
                index_count += 1;
            }
            if index_count == indexes.len() { break; }
            i -= 1;
        }
        if i < 0 && index_count < indexes.len() {
            for &v in indexes.iter() { if v >= 0 { group.push(v); } }
        }
        group
    }
    pub fn get_cn_indexes(&self) -> Vec<i32> { self.cn_indexes.clone() }
    pub fn get_algo_indexes(&self) -> Vec<i32> { self.algo_indexes.clone() }
    /// Port 1:1 getHashSelectionString(): 5 Algo + CN1 + 5 Algo + CN2 + 5 Algo + CN3
    pub fn get_hash_selection_string(&self) -> String {
        let mut s = String::new();
        for k in 0..5 { s.push_str(ALGO_MAP[self.algo_indexes[k] as usize]); }
        s.push_str(CN_VARIANT_MAP[self.cn_indexes[0] as usize]);
        for k in 5..10 { s.push_str(ALGO_MAP[self.algo_indexes[k] as usize]); }
        s.push_str(CN_VARIANT_MAP[self.cn_indexes[1] as usize]);
        for k in 10..15 { s.push_str(ALGO_MAP[self.algo_indexes[k] as usize]); }
        s.push_str(CN_VARIANT_MAP[self.cn_indexes[2] as usize]);
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_hash_keeps_order() {
        let h = [0u8; 32];
        let algo: Vec<i32> = (0..16).collect();
        assert_eq!(HashSelection::get_random_indexes(&h, algo.clone()), algo);
        let cn: Vec<i32> = (0..6).collect();
        assert_eq!(HashSelection::get_random_indexes(&h, cn.clone()), cn);
    }
    #[test]
    fn ff_hash_picks_15_first() {
        let h = [0xFFu8; 32];
        let algo: Vec<i32> = (0..16).collect();
        let mut expected = vec![15];
        expected.extend(0..15);
        assert_eq!(HashSelection::get_random_indexes(&h, algo), expected);
    }
    #[test]
    fn result_is_permutation_no_dup_no_loss() {
        let h = [0x12u8; 32];
        let mut h2 = [0u8; 32];
        for i in 0..32 { h2[i] = (i * 7 + 3) as u8; }
        for hash in [h, h2] {
            let algo: Vec<i32> = (0..16).collect();
            let mut out = HashSelection::get_random_indexes(&hash, algo);
            out.sort();
            assert_eq!(out, (0..16).collect::<Vec<i32>>());
            let cn: Vec<i32> = (0..6).collect();
            let mut out2 = HashSelection::get_random_indexes(&hash, cn);
            out2.sort();
            assert_eq!(out2, (0..6).collect::<Vec<i32>>());
        }
    }
    #[test]
    fn selection_string_format() {
        let h = [0u8; 32];
        let hs = HashSelection::new(h, (0..16).collect(), (0..6).collect());
        assert_eq!(hs.get_hash_selection_string(), "BlakeBmwGroestlJhKeccakCNDarkSkeinLuffaCubehashShaviteSimdCNDarkliteEchoJamsiFugueShabalWhirlpoolCNFast");
    }
    #[test]
    fn get_nibble_order() {
        // C++: GetNibble(63)=data[0]&0xF, GetNibble(62)=data[0]>>4, GetNibble(0)=data[31]>>4, GetNibble(1)=data[31]&0xF
        let mut h = [0u8; 32];
        h[0] = 0xAB;
        h[31] = 0x12;
        assert_eq!(HashSelection::get_nibble(&h, 63), 0xB);
        assert_eq!(HashSelection::get_nibble(&h, 62), 0xA);
        assert_eq!(HashSelection::get_nibble(&h, 0), 0x1);
        assert_eq!(HashSelection::get_nibble(&h, 1), 0x2);
    }
}
