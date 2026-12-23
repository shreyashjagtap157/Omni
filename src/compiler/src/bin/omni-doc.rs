//! Omni documentation generator (`omni-doc`).
//!
//! Extracts `///` doc comments and top-level declarations (`fn`, `struct`,
//! `enum`, `trait`) from `.omni` source files and emits Markdown.

use omni_compiler::{parser::Parser, Lexer, Stmt};
use std::env;
use std::fs;
use std::process;

/// Collect contiguous `///` doc comments immediately preceding each declaration
/// line in `src`.
fn extract_doc_comments(src: &str) -> Vec<(String, String)> {
    let mut docs = Vec::new();
    let mut pending = Vec::new();
    for line in src.lines() {
        let trimmed = line.trim();
        if let Some(comment) = trimmed.strip_prefix("///") {
            pending.push(comment.trim().to_string());
        } else if trimmed.starts_with("fn ")
            || trimmed.starts_with("struct ")
            || trimmed.starts_with("enum ")
            || trimmed.starts_with("trait ")
        {
            if !pending.is_empty() {
                let key = trimmed
                    .split(|c: char| c == '(' || c == '{' || c.is_whitespace())
                    .nth(1)
                    .unwrap_or("")
                    .to_string();
                docs.push((key, pending.join("\n")));
                pending.clear();
            }
        } else if !trimmed.is_empty() {
            pending.clear();
        }
    }
    docs
}

pub fn generate_markdown(input: &str, src: &str) -> Result<String, String> {
    let doc_comments = extract_doc_comments(src);
    let tokens = Lexer::new(src.to_string()).lex();
    let stmts = Parser::new(tokens)
        .parse_program()
        .map_err(|e| format!("parse failed: {e}"))?;

    let find_doc = |name: &str| -> Option<&str> {
        doc_comments
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    };

    let mut md = format!("# Documentation for `{input}`\n\n");
    for stmt in &stmts {
        match stmt {
            Stmt::Fn { name, params, .. } => {
                md.push_str(&format!("## `fn {name}({})`\n\n", params.join(", ")));
                if let Some(doc) = find_doc(name) {
                    md.push_str(&format!("{doc}\n\n"));
                }
            }
            Stmt::Struct { name, fields } => {
                md.push_str(&format!("## `struct {name}`\n\n"));
                if let Some(doc) = find_doc(name) {
                    md.push_str(&format!("{doc}\n\n"));
                }
                for (fname, fty) in fields {
                    md.push_str(&format!("- `{fname}: {fty:?}`\n"));
                }
                md.push('\n');
            }
            Stmt::Enum { name, variants } => {
                md.push_str(&format!("## `enum {name}`\n\n"));
                if let Some(doc) = find_doc(name) {
                    md.push_str(&format!("{doc}\n\n"));
                }
                for (v, payload) in variants {
                    if let Some(ty) = payload {
                        md.push_str(&format!("- `{v}({ty:?})`\n"));
                    } else {
                        md.push_str(&format!("- `{v}`\n"));
                    }
                }
                md.push('\n');
            }
            Stmt::Trait { name, methods } => {
                md.push_str(&format!("## `trait {name}`\n\n"));
                if let Some(doc) = find_doc(name) {
                    md.push_str(&format!("{doc}\n\n"));
                }
                for m in methods {
                    md.push_str(&format!("- `fn {m}()`\n"));
                }
                md.push('\n');
            }
            _ => {}
        }
    }
    Ok(md)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: omni-doc <file.omni> [output.md]");
        process::exit(1);
    }
    let input = &args[1];
    let src = fs::read_to_string(input).unwrap_or_else(|e| {
        eprintln!("error: cannot read {input}: {e}");
        process::exit(1);
    });

    let md = generate_markdown(input, &src).unwrap_or_else(|e| {
        eprintln!("error: {e}");
        process::exit(1);
    });

    if let Some(out_path) = args.get(2) {
        fs::write(out_path, md).unwrap_or_else(|e| {
            eprintln!("error: cannot write {out_path}: {e}");
            process::exit(1);
        });
    } else {
        print!("{md}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extracts_doc_comments() {
        let src = "/// Adds two numbers.\nfn add(a, b) { return a + b; }\n";
        let md = generate_markdown("math.omni", src).unwrap();
        assert!(md.contains("## `fn add(a, b)`"));
        assert!(md.contains("Adds two numbers."));
    }
}
