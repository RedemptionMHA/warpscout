use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn main() {
    println!("cargo:rerun-if-env-changed=WARPSCOUT_CORE_BIN");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let exe_name = if target_os == "windows" {
        "warpscout.exe"
    } else {
        "warpscout"
    };

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let explicit = env::var_os("WARPSCOUT_CORE_BIN");
    let candidate = explicit.as_ref().map(PathBuf::from).unwrap_or_else(|| {
        manifest_dir
            .parent()
            .unwrap_or_else(|| Path::new(".."))
            .join(exe_name)
    });
    println!("cargo:rerun-if-changed={}", candidate.display());

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let dest = out_dir.join("warpscout-core");

    match fs::read(&candidate) {
        Ok(bytes) if !bytes.is_empty() => {
            let hash = fnv1a(&bytes);
            fs::write(&dest, &bytes).expect("failed to stage embedded core");
            println!("cargo:rustc-env=WARPSCOUT_EMBEDDED_CORE=1");
            println!("cargo:rustc-env=WARPSCOUT_CORE_HASH={:016x}", hash);
        }
        _ => {
            if explicit.is_some() {
                panic!(
                    "WARPSCOUT_CORE_BIN points to a missing or empty file: {}",
                    candidate.display()
                );
            }
            // Development build without a built core next to the crate: keep
            // compiling and let the app fall back to an external binary.
            fs::write(&dest, b"").expect("failed to stage empty core placeholder");
            println!("cargo:rustc-env=WARPSCOUT_EMBEDDED_CORE=0");
            println!("cargo:rustc-env=WARPSCOUT_CORE_HASH=0");
            println!(
                "cargo:warning=no warpscout core at {}; embedded core disabled for this build",
                candidate.display()
            );
        }
    }
}
