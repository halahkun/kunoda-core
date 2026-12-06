#![forbid(unsafe_code)]
//! Pembaca transaksi dan blok (format turunan Dash: jenis transaksi dan muatan tambahan).
//! Semua pembacaan diperiksa batasnya. Tidak ada unsafe, tidak ada panic pada data rusak.

use crate::merkle::merkle_root;
use sha2::{Digest, Sha256};

/// Sama dengan MAX_SIZE di serialize.h (batas ukuran satu bagian data).
pub const MAX_SIZE: u64 = 0x0200_0000;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ParseError {
    Eof,
    NonCanonical,
    TooLarge,
    Trailing,
}

pub fn sha256d(data: &[u8]) -> [u8; 32] {
    let d = Sha256::digest(Sha256::digest(data));
    let mut o = [0u8; 32];
    o.copy_from_slice(&d);
    o
}

pub struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Reader { buf, pos: 0 }
    }
    pub fn pos(&self) -> usize {
        self.pos
    }
    pub fn remaining(&self) -> usize {
        self.buf.len() - self.pos
    }
    pub fn slice(&self, start: usize, end: usize) -> Result<&'a [u8], ParseError> {
        let buf: &'a [u8] = self.buf;
        buf.get(start..end).ok_or(ParseError::Eof)
    }
    pub fn take(&mut self, n: usize) -> Result<&'a [u8], ParseError> {
        let end = self.pos.checked_add(n).ok_or(ParseError::Eof)?;
        let buf: &'a [u8] = self.buf;
        let s = buf.get(self.pos..end).ok_or(ParseError::Eof)?;
        self.pos = end;
        Ok(s)
    }
    pub fn u8(&mut self) -> Result<u8, ParseError> {
        self.take(1)?.first().copied().ok_or(ParseError::Eof)
    }
    pub fn u16(&mut self) -> Result<u16, ParseError> {
        let b: [u8; 2] = self.take(2)?.try_into().map_err(|_| ParseError::Eof)?;
        Ok(u16::from_le_bytes(b))
    }
    pub fn u32(&mut self) -> Result<u32, ParseError> {
        let b: [u8; 4] = self.take(4)?.try_into().map_err(|_| ParseError::Eof)?;
        Ok(u32::from_le_bytes(b))
    }
    pub fn u64(&mut self) -> Result<u64, ParseError> {
        let b: [u8; 8] = self.take(8)?.try_into().map_err(|_| ParseError::Eof)?;
        Ok(u64::from_le_bytes(b))
    }
    /// Setara ReadCompactSize: menolak penulisan tidak kanonik dan ukuran di atas MAX_SIZE.
    pub fn compact_size(&mut self) -> Result<u64, ParseError> {
        let first = self.u8()?;
        let n: u64 = match first {
            0..=252 => u64::from(first),
            253 => {
                let v = u64::from(self.u16()?);
                if v < 253 {
                    return Err(ParseError::NonCanonical);
                }
                v
            }
            254 => {
                let v = u64::from(self.u32()?);
                if v < 0x1_0000 {
                    return Err(ParseError::NonCanonical);
                }
                v
            }
            255 => {
                let v = self.u64()?;
                if v < 0x1_0000_0000 {
                    return Err(ParseError::NonCanonical);
                }
                v
            }
        };
        if n > MAX_SIZE {
            return Err(ParseError::TooLarge);
        }
        Ok(n)
    }
    pub fn var_bytes(&mut self) -> Result<&'a [u8], ParseError> {
        let n = self.compact_size()?;
        self.take(usize::try_from(n).map_err(|_| ParseError::TooLarge)?)
    }
}

#[derive(Debug, Clone)]
pub struct TxIn<'a> {
    pub prev_hash: [u8; 32],
    pub prev_n: u32,
    pub script_sig: &'a [u8],
    pub sequence: u32,
}

#[derive(Debug, Clone)]
pub struct TxOut<'a> {
    pub value: i64,
    pub script_pubkey: &'a [u8],
}

#[derive(Debug, Clone)]
pub struct Tx<'a> {
    pub version: i16,
    pub tx_type: i16,
    pub vin: Vec<TxIn<'a>>,
    pub vout: Vec<TxOut<'a>>,
    pub lock_time: u32,
    pub extra_payload: Option<&'a [u8]>,
    pub raw: &'a [u8],
}

fn put_compact_size(out: &mut Vec<u8>, n: u64) {
    if n < 253 {
        out.push(n as u8);
    } else if n <= 0xffff {
        out.push(253);
        out.extend_from_slice(&(n as u16).to_le_bytes());
    } else if n <= 0xffff_ffff {
        out.push(254);
        out.extend_from_slice(&(n as u32).to_le_bytes());
    } else {
        out.push(255);
        out.extend_from_slice(&n.to_le_bytes());
    }
}

impl<'a> Tx<'a> {
    pub fn txid(&self) -> [u8; 32] {
        sha256d(self.raw)
    }

    /// Menulis ulang transaksi dari field-fieldnya (untuk membuktikan pembacaan benar sampai tingkat field).
    pub fn serialize(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(self.raw.len());
        let n32 = (self.version as u16 as u32) | ((self.tx_type as u16 as u32) << 16);
        o.extend_from_slice(&n32.to_le_bytes());
        put_compact_size(&mut o, self.vin.len() as u64);
        for i in &self.vin {
            o.extend_from_slice(&i.prev_hash);
            o.extend_from_slice(&i.prev_n.to_le_bytes());
            put_compact_size(&mut o, i.script_sig.len() as u64);
            o.extend_from_slice(i.script_sig);
            o.extend_from_slice(&i.sequence.to_le_bytes());
        }
        put_compact_size(&mut o, self.vout.len() as u64);
        for t in &self.vout {
            o.extend_from_slice(&t.value.to_le_bytes());
            put_compact_size(&mut o, t.script_pubkey.len() as u64);
            o.extend_from_slice(t.script_pubkey);
        }
        o.extend_from_slice(&self.lock_time.to_le_bytes());
        if let Some(p) = self.extra_payload {
            put_compact_size(&mut o, p.len() as u64);
            o.extend_from_slice(p);
        }
        o
    }
}

pub fn parse_tx<'a>(r: &mut Reader<'a>) -> Result<Tx<'a>, ParseError> {
    let start = r.pos();
    let n32 = r.u32()? as i32;
    let version = (n32 & 0xffff) as i16;
    let tx_type = ((n32 >> 16) & 0xffff) as i16;

    let n_in = r.compact_size()?;
    let mut vin = Vec::with_capacity(core::cmp::min(n_in as usize, r.remaining() / 41));
    for _ in 0..n_in {
        let prev_hash: [u8; 32] = r.take(32)?.try_into().map_err(|_| ParseError::Eof)?;
        let prev_n = r.u32()?;
        let script_sig = r.var_bytes()?;
        let sequence = r.u32()?;
        vin.push(TxIn { prev_hash, prev_n, script_sig, sequence });
    }

    let n_out = r.compact_size()?;
    let mut vout = Vec::with_capacity(core::cmp::min(n_out as usize, r.remaining() / 9));
    for _ in 0..n_out {
        let value = r.u64()? as i64;
        let script_pubkey = r.var_bytes()?;
        vout.push(TxOut { value, script_pubkey });
    }

    let lock_time = r.u32()?;
    let extra_payload = if version == 3 && tx_type != 0 {
        Some(r.var_bytes()?)
    } else {
        None
    };
    let raw = r.slice(start, r.pos())?;
    Ok(Tx { version, tx_type, vin, vout, lock_time, extra_payload, raw })
}

#[derive(Debug, Clone)]
pub struct Block<'a> {
    pub header: &'a [u8],
    pub txs: Vec<Tx<'a>>,
}

pub fn parse_block<'a>(buf: &'a [u8]) -> Result<Block<'a>, ParseError> {
    let mut r = Reader::new(buf);
    let header = r.take(80)?;
    let n = r.compact_size()?;
    let mut txs = Vec::with_capacity(core::cmp::min(n as usize, r.remaining() / 10));
    for _ in 0..n {
        txs.push(parse_tx(&mut r)?);
    }
    if r.remaining() != 0 {
        return Err(ParseError::Trailing);
    }
    Ok(Block { header, txs })
}

impl<'a> Block<'a> {
    pub fn block_hash(&self) -> [u8; 32] {
        sha256d(self.header)
    }
    /// Merkle root dari txid semua transaksi, beserta flag mutasi.
    pub fn merkle_root(&self) -> ([u8; 32], bool) {
        let leaves: Vec<[u8; 32]> = self.txs.iter().map(|t| t.txid()).collect();
        merkle_root(leaves)
    }
    /// hashMerkleRoot yang tertulis di header (byte 36 sampai 67).
    pub fn header_merkle(&self) -> Option<[u8; 32]> {
        self.header.get(36..68).and_then(|s| <[u8; 32]>::try_from(s).ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simple_tx(version32: u32, extra: Option<&[u8]>) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(&version32.to_le_bytes());
        v.push(1); // satu input
        v.extend_from_slice(&[7u8; 32]);
        v.extend_from_slice(&5u32.to_le_bytes());
        v.push(2);
        v.extend_from_slice(&[0xaa, 0xbb]); // scriptSig 2 byte
        v.extend_from_slice(&0xffff_ffffu32.to_le_bytes());
        v.push(1); // satu output
        v.extend_from_slice(&1000i64.to_le_bytes());
        v.push(1);
        v.push(0x51); // scriptPubKey 1 byte
        v.extend_from_slice(&0u32.to_le_bytes());
        if let Some(p) = extra {
            v.push(p.len() as u8);
            v.extend_from_slice(p);
        }
        v
    }

    #[test]
    fn transaksi_biasa() {
        let bytes = simple_tx(1, None);
        let mut r = Reader::new(&bytes);
        let tx = parse_tx(&mut r).unwrap();
        assert_eq!(tx.version, 1);
        assert_eq!(tx.tx_type, 0);
        assert_eq!(tx.vin.len(), 1);
        assert_eq!(tx.vin[0].prev_n, 5);
        assert_eq!(tx.vin[0].script_sig, &[0xaa, 0xbb][..]);
        assert_eq!(tx.vout[0].value, 1000);
        assert_eq!(tx.vout[0].script_pubkey, &[0x51][..]);
        assert!(tx.extra_payload.is_none());
        assert_eq!(tx.raw, &bytes[..]);
        assert_eq!(tx.serialize(), bytes);
        assert_eq!(r.remaining(), 0);
    }

    #[test]
    fn transaksi_khusus_punya_muatan_tambahan() {
        let bytes = simple_tx(3 | (5 << 16), Some(&[1, 2, 3]));
        let mut r = Reader::new(&bytes);
        let tx = parse_tx(&mut r).unwrap();
        assert_eq!(tx.version, 3);
        assert_eq!(tx.tx_type, 5);
        assert_eq!(tx.extra_payload, Some(&[1u8, 2, 3][..]));
        assert_eq!(tx.serialize(), bytes);
        assert_eq!(r.remaining(), 0);
    }

    #[test]
    fn versi_3_jenis_0_tanpa_muatan() {
        let bytes = simple_tx(3, None);
        let mut r = Reader::new(&bytes);
        let tx = parse_tx(&mut r).unwrap();
        assert!(tx.extra_payload.is_none());
        assert_eq!(r.remaining(), 0);
    }

    #[test]
    fn data_terpotong_ditolak() {
        let bytes = simple_tx(1, None);
        for cut in 0..bytes.len() {
            let mut r = Reader::new(&bytes[..cut]);
            assert!(parse_tx(&mut r).is_err(), "terpotong di {}", cut);
        }
    }

    #[test]
    fn compact_size_tidak_kanonik_ditolak() {
        assert_eq!(Reader::new(&[0xfd, 0x10, 0x00]).compact_size(), Err(ParseError::NonCanonical));
        assert_eq!(
            Reader::new(&[0xfe, 0xff, 0xff, 0x00, 0x00]).compact_size(),
            Err(ParseError::NonCanonical)
        );
    }

    #[test]
    fn compact_size_terlalu_besar_ditolak() {
        assert_eq!(
            Reader::new(&[0xfe, 0x01, 0x00, 0x00, 0x04]).compact_size(),
            Err(ParseError::TooLarge)
        );
    }

    #[test]
    fn compact_size_normal() {
        assert_eq!(Reader::new(&[0xfc]).compact_size(), Ok(252));
        assert_eq!(Reader::new(&[0xfd, 0xfd, 0x00]).compact_size(), Ok(253));
        assert_eq!(Reader::new(&[0xfe, 0x00, 0x00, 0x01, 0x00]).compact_size(), Ok(65536));
    }

    #[test]
    fn blok_satu_transaksi_akar_sama_dengan_txid() {
        let tx = simple_tx(1, None);
        let mut blk = vec![0u8; 80];
        blk.push(1); // jumlah transaksi
        blk.extend_from_slice(&tx);
        let b = parse_block(&blk).unwrap();
        assert_eq!(b.txs.len(), 1);
        let (root, mutated) = b.merkle_root();
        assert_eq!(root, b.txs[0].txid());
        assert!(!mutated);
        blk.push(0); // sisa byte setelah transaksi terakhir harus ditolak
        assert_eq!(parse_block(&blk).unwrap_err(), ParseError::Trailing);
    }

    #[test]
    fn data_acak_tidak_pernah_panic() {
        let mut seed: u64 = 0x1234_5678_9abc_def0;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let base = simple_tx(3 | (5 << 16), Some(&[1, 2, 3]));
        for _ in 0..20000 {
            let mut buf = base.clone();
            let flips = (next() % 4) as usize + 1;
            for _ in 0..flips {
                let i = (next() as usize) % buf.len();
                buf[i] = next() as u8;
            }
            let cut = (next() as usize) % (buf.len() + 1);
            let mut r = Reader::new(&buf[..cut]);
            let _ = parse_tx(&mut r);
            let _ = parse_block(&buf[..cut]);
        }
        for _ in 0..20000 {
            let n = (next() % 300) as usize;
            let buf: Vec<u8> = (0..n).map(|_| next() as u8).collect();
            let _ = parse_block(&buf);
        }
    }
}