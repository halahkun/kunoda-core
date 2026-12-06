use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let target = env::var("TARGET").unwrap_or_default();
    let is_windows = target.contains("windows");
    // Header Boost versi Windows: hanya ada di folder depends
    let boost = "../depends/x86_64-w64-mingw32/include";

    // --- BLOK 1: kunoda_sph ---
    let crypto = "../src/crypto";
    let mut sph = cc::Build::new();
    sph.file(format!("{}/blake.c", crypto))
        .file(format!("{}/bmw.c", crypto))
        .file(format!("{}/groestl.c", crypto))
        .file(format!("{}/jh.c", crypto))
        .file(format!("{}/keccak.c", crypto))
        .file(format!("{}/skein.c", crypto))
        .file(format!("{}/luffa.c", crypto))
        .file(format!("{}/cubehash.c", crypto))
        .file(format!("{}/shavite.c", crypto))
        .file(format!("{}/simd.c", crypto))
        .file(format!("{}/echo.c", crypto))
        .file(format!("{}/sph_hamsi.c", crypto))
        .file(format!("{}/sph_hamsi_helper.c", crypto))
        .file(format!("{}/sph_fugue.c", crypto))
        .file(format!("{}/sph_shabal.c", crypto))
        .file(format!("{}/sph_whirlpool.c", crypto))
        .file(format!("{}/sph_sha2.c", crypto))
        .file(format!("{}/sph_sha512.c", crypto))
        .file("sph_wrapper.c")
        .include(crypto)
        .include("../src")
        .include(".")
        .opt_level(2);
    if is_windows {
        sph.include(boost);
    }
    sph.compile("kunoda_sph");
    println!("cargo:rerun-if-changed=sph_wrapper.c");

    // --- BLOK 2: kunoda_cn (C) ---
    let cn = "../src/cryptonote";
    let mut cnc = cc::Build::new();
    cnc.cpp(false)
        .file(format!("{}/slow-hash.c", cn))
        .file(format!("{}/hash-ops.c", cn))
        .file(format!("{}/aesb.c", cn))
        .file(format!("{}/oaes_lib.c", cn))
        .file(format!("{}/c_blake256.c", cn))
        .file(format!("{}/c_groestl.c", cn))
        .file(format!("{}/c_jh.c", cn))
        .file(format!("{}/c_keccak.c", cn))
        .file(format!("{}/c_skein.c", cn))
        .include(cn)
        .include("../src")
        .include(".")
        .opt_level(2);
    if is_windows {
        cnc.include(boost);
    }
    cnc.compile("kunoda_cn");

    // --- BLOK 3: kunoda_cn_cpp (C++) ---
    let mut cnp = cc::Build::new();
    cnp.cpp(true)
        .file(format!("{}/wild_keccak.cpp", cn))
        .file("cn_wrapper.cpp")
        .include(cn)
        .include("../src")
        .include(".")
        .opt_level(2);
    if is_windows {
        cnp.include(boost);
    }
    cnp.compile("kunoda_cn_cpp");
    println!("cargo:rerun-if-changed=cn_wrapper.cpp");

    // --- BLOK 4 (khusus Windows): perbaikan WaitOnAddress ---
    if is_windows {
        let out = PathBuf::from(env::var("OUT_DIR").unwrap());
        let lib = out.join("libsynch_fix.a");
        let dlltool = env::var("DLLTOOL").unwrap_or_else(|_| "x86_64-w64-mingw32-dlltool".to_string());
        let status = Command::new(&dlltool)
            .args(["-m", "i386:x86-64", "-d", "synch_fix.def", "-l"])
            .arg(&lib)
            .status()
            .expect("dlltool tidak ditemukan");
        assert!(status.success(), "dlltool gagal");
        println!("cargo:rustc-link-search=native={}", out.display());
        println!("cargo:rustc-link-lib=static=synch_fix");
        println!("cargo:rerun-if-changed=synch_fix.def");
    }

    println!("cargo:rerun-if-changed=build.rs");
}
