//! Omni test runner (`omni-test`).
//!
//! Compiles and executes `.omni` test files using `omni-compile --run`
//! when available, falling back to in-process compilation validation.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{self, Command};

fn find_omni_compile() -> Option<PathBuf> {
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join(if cfg!(windows) {
                "omni-compile.exe"
            } else {
                "omni-compile"
            });
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    None
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: omni-test <file.omni>...");
        process::exit(1);
    }

    let compiler_bin = find_omni_compile();
    let mut passed = 0usize;
    let mut failed = 0usize;

    for path in &args[1..] {
        if let Some(ref bin) = compiler_bin {
            match Command::new(bin).arg(path).arg("--run").output() {
                Ok(out) if out.status.success() => {
                    println!("PASS {path} (executed)");
                    passed += 1;
                }
                Ok(out) => {
                    let stderr = String::from_utf8_lossy(&out.stderr);
                    eprintln!("FAIL {path}: {}", stderr.trim());
                    failed += 1;
                }
                Err(e) => {
                    eprintln!("FAIL {path}: cannot launch {}: {e}", bin.display());
                    failed += 1;
                }
            }
            continue;
        }

        let src = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("FAIL {path}: cannot read: {e}");
                failed += 1;
                continue;
            }
        };
        match omni_compiler::compile(&src, None, true) {
            Ok(bytes) if !bytes.is_empty() => {
                println!("PASS {path} ({} bytes, compile-only)", bytes.len());
                passed += 1;
            }
            Ok(_) => {
                eprintln!("FAIL {path}: empty object output");
                failed += 1;
            }
            Err(e) => {
                eprintln!("FAIL {path}: {}", e.message);
                failed += 1;
            }
        }
    }

    println!("\nResults: {passed} passed, {failed} failed");
    if failed > 0 {
        process::exit(1);
    }
}
