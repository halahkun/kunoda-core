use kunoda_rust::tx::{parse_block, sha256d};
use std::time::Instant;

fn hex_rev(b: &[u8]) -> String {
    b.iter().rev().map(|x| format!("{:02x}", x)).collect()
}

fn main() {
    let dir = match std::env::args().nth(1) {
        Some(d) => d,
        None => {
            eprintln!("pemakaian: chain_scan FOLDER_BLOCKS");
            std::process::exit(2);
        }
    };
    let magic: [u8; 4] = [0x24, 0x25, 0x26, 0x27];
    let t0 = Instant::now();
    let (mut blocks, mut txs, mut special) = (0u64, 0u64, 0u64);
    let (mut bad_parse, mut bad_merkle, mut mutated, mut bad_roundtrip) = (0u64, 0u64, 0u64, 0u64);

    for fi in 0u32.. {
        let path = format!("{}/blk{:05}.dat", dir, fi);
        let data = match std::fs::read(&path) {
            Ok(d) => d,
            Err(_) => break,
        };
        let mut pos = 0usize;
        while pos + 8 <= data.len() {
            if data[pos..pos + 4] != magic[..] {
                if data[pos..pos + 4].iter().all(|&b| b == 0) {
                    break;
                }
                pos += 1;
                continue;
            }
            let size = u32::from_le_bytes([data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]]) as usize;
            if size < 80 || pos + 8 + size > data.len() {
                break;
            }
            let blk = &data[pos + 8..pos + 8 + size];
            pos += 8 + size;
            match parse_block(blk) {
                Ok(b) => {
                    blocks += 1;
                    txs += b.txs.len() as u64;
                    special += b.txs.iter().filter(|t| t.tx_type != 0).count() as u64;
                    for t in &b.txs {
                        if t.serialize() != t.raw {
                            bad_roundtrip += 1;
                        }
                    }
                    let (root, mutation) = b.merkle_root();
                    if mutation {
                        mutated += 1;
                    }
                    if b.header_merkle() != Some(root) {
                        bad_merkle += 1;
                        if bad_merkle <= 10 {
                            println!("MERKLE BEDA: blok {} (berkas {})", hex_rev(&sha256d(b.header)), fi);
                        }
                    }
                }
                Err(e) => {
                    bad_parse += 1;
                    if bad_parse <= 10 {
                        println!("GAGAL BACA: berkas {} offset akhir {}: {:?}", fi, pos, e);
                    }
                }
            }
        }
    }
    println!("selesai dalam {:.1} detik", t0.elapsed().as_secs_f64());
    println!("blok: {} | transaksi: {} | transaksi khusus (jenis bukan 0): {}", blocks, txs, special);
    println!(
        "gagal baca: {} | Merkle root salah: {} | serialisasi ulang beda: {} | bermutasi: {}",
        bad_parse, bad_merkle, bad_roundtrip, mutated
    );
}
