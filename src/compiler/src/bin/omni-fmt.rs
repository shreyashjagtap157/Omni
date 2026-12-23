//! Omni code formatter CLI (`omni-fmt`).

use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: omni-fmt [--check] <file.omni>");
        process::exit(1);
    }
    let check_only = args.iter().any(|a| a == "--check");
    let path = args.iter().rfind(|a| !a.starts_with('-')).unwrap();
    let src = fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("error: cannot read {path}: {e}");
        process::exit(1);
    });
    let formatted = omni_compiler::format_source(&src);
    if check_only {
        if formatted != src {
            eprintln!("formatting diff in {path}");
            process::exit(1);
        }
    } else if formatted != src {
        fs::write(path, formatted).unwrap_or_else(|e| {
            eprintln!("error: cannot write {path}: {e}");
            process::exit(1);
        });
    }
}
