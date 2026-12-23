//! Omni linter CLI (`omni-lint`).

use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: omni-lint <file.omni>");
        process::exit(1);
    }
    let path = &args[1];
    let src = fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("error: cannot read {path}: {e}");
        process::exit(1);
    });
    let warnings = omni_compiler::lint_source(&src);
    for w in &warnings {
        eprintln!("{path}: {w}");
    }
    if !warnings.is_empty() {
        process::exit(1);
    }
}
