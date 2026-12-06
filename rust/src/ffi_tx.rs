//! Antarmuka C untuk pembaca transaksi dan blok (uji banding dan integrasi bayangan).

use crate::tx::{parse_block, parse_tx, Reader};

unsafe fn bytes<'a>(data: *const u8, len: usize) -> &'a [u8] {
    if len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(data, len) }
    }
}

/// Mengurai satu transaksi dari awal buffer.
/// Return 1 = berhasil (consumed diisi jumlah byte yang dibaca), 0 = ditolak, -1 = argumen tidak valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kunoda_parse_tx(data: *const u8, len: usize, consumed: *mut usize) -> i32 {
    if consumed.is_null() || (data.is_null() && len != 0) {
        return -1;
    }
    let buf = unsafe { bytes(data, len) };
    let mut r = Reader::new(buf);
    match parse_tx(&mut r) {
        Ok(_) => {
            unsafe { *consumed = r.pos() };
            1
        }
        Err(_) => 0,
    }
}

/// Mengurai satu blok (header dan semua transaksi); sisa byte setelahnya ditolak.
/// Return 1 = berhasil (tx_count diisi jumlah transaksi), 0 = ditolak, -1 = argumen tidak valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kunoda_parse_block(data: *const u8, len: usize, tx_count: *mut usize) -> i32 {
    if tx_count.is_null() || (data.is_null() && len != 0) {
        return -1;
    }
    let buf = unsafe { bytes(data, len) };
    match parse_block(buf) {
        Ok(b) => {
            unsafe { *tx_count = b.txs.len() };
            1
        }
        Err(_) => 0,
    }
}
