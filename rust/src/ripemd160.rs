// RIPEMD-160 + CHash160 - CICILAN 2 FIX
use sha2::{Sha256, Digest};
use ripemd::Ripemd160;

pub fn ripemd160_inner(data: &[u8]) -> [u8; 20] {
    let mut h = Ripemd160::new();
    h.update(data);
    let out = h.finalize();
    let mut r = [0u8; 20];
    r.copy_from_slice(&out);
    r
}

pub fn hash160_inner(data: &[u8]) -> [u8; 20] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let sha = hasher.finalize();
    ripemd160_inner(&sha)
}

#[no_mangle]
pub extern "C" fn kunoda_ripemd160(input: *const u8, len: usize, out: *mut u8) {
    if out.is_null() || (input.is_null() && len != 0) { return; }
    unsafe {
        let data: &[u8] = if len == 0 { &[] } else { std::slice::from_raw_parts(input, len) };
        let result = ripemd160_inner(data);
        std::ptr::copy_nonoverlapping(result.as_ptr(), out, 20);
    }
}

#[no_mangle]
pub extern "C" fn kunoda_hash160(input: *const u8, len: usize, out: *mut u8) {
    if out.is_null() || (input.is_null() && len != 0) { return; }
    unsafe {
        let data: &[u8] = if len == 0 { &[] } else { std::slice::from_raw_parts(input, len) };
        let result = hash160_inner(data);
        std::ptr::copy_nonoverlapping(result.as_ptr(), out, 20);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_ripemd160_empty() {
        assert_eq!(hex::encode(ripemd160_inner(b"")), "9c1185a5c5e9fc54612808977ee8f548b2258d31");
    }
    #[test]
    fn test_ripemd160_abc() {
        assert_eq!(hex::encode(ripemd160_inner(b"abc")), "8eb208f7e05d987a9b044a8e98c6b087f15a0bfc");
    }
    #[test]
    fn test_ripemd160_hello() {
        assert_eq!(hex::encode(ripemd160_inner(b"hello")), "108f07b8382412612c048d07d13f814118445acd");
    }
    #[test]
    fn test_hash160_empty() {
        assert_eq!(hex::encode(hash160_inner(b"")), "b472a266d0bd89c13706a4132ccfb16f7c3b9fcb");
    }
    #[test]
    fn test_hash160_hello() {
        // CHash160 harus = RIPEMD160(SHA256(hello)), ga perlu hafalin hex!
        let sha = Sha256::digest(b"hello");
        assert_eq!(hash160_inner(b"hello"), ripemd160_inner(&sha));
        assert_eq!(hash160_inner(b"hello").len(), 20);
    }
    #[test]
    fn test_ffi_hash160() {
        let mut out = [0u8; 20];
        let input = b"hello";
        kunoda_hash160(input.as_ptr(), input.len(), out.as_mut_ptr());
        // FFI harus sama kayak fungsi Rust-nya
        assert_eq!(out, hash160_inner(b"hello"));
    }
}