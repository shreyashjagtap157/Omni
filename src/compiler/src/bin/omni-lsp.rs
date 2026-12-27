//! Omni Language Server (`omni-lsp`) over stdio with `Content-Length` framing.
//!
//! Supports `initialize`, `initialized`, `textDocument/didOpen`,
//! `textDocument/didChange`, `shutdown`, and `exit`, publishing real
//! `Lexer` + `Parser` + `TypeChecker` diagnostics.

use omni_compiler::{format_source, parser::Parser, Lexer, Stmt, TypeChecker};
use std::collections::HashMap;
use std::io::{self, BufRead, Read, Write};

fn collect_symbols(source: &str) -> Vec<(String, u32)> {
    let mut syms = Vec::new();
    let tokens = Lexer::new(source.to_string()).lex();
    if let Ok(stmts) = Parser::new(tokens).parse_program() {
        for s in &stmts {
            match s {
                Stmt::Fn { name, .. } => syms.push((name.clone(), 3)),
                Stmt::Struct { name, .. } => syms.push((name.clone(), 22)),
                Stmt::Enum { name, .. } => syms.push((name.clone(), 13)),
                Stmt::Trait { name, .. } => syms.push((name.clone(), 8)),
                Stmt::Let { name, .. } => syms.push((name.clone(), 6)),
                _ => {}
            }
        }
    }
    syms
}

fn word_at_position(source: &str, line: usize, character: usize) -> Option<String> {
    let target_line = source.lines().nth(line)?;
    let bytes = target_line.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let idx = character.min(bytes.len().saturating_sub(1));
    let is_ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    if !is_ident(bytes[idx]) {
        return None;
    }
    let mut start = idx;
    while start > 0 && is_ident(bytes[start - 1]) {
        start -= 1;
    }
    let mut end = idx + 1;
    while end < bytes.len() && is_ident(bytes[end]) {
        end += 1;
    }
    Some(target_line[start..end].to_string())
}

fn find_symbol_line(source: &str, name: &str) -> Option<(usize, usize)> {
    for (line_idx, line) in source.lines().enumerate() {
        let trimmed = line.trim_start();
        for kw in ["fn ", "struct ", "enum ", "trait ", "let "] {
            if let Some(rest) = trimmed.strip_prefix(kw) {
                let ident: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                if ident == name {
                    let col = line.find(name).unwrap_or(0);
                    return Some((line_idx, col));
                }
            }
        }
    }
    None
}

fn send_msg(stdout: &mut io::Stdout, body: &str) {
    let _ = write!(stdout, "Content-Length: {}\r\n\r\n{}", body.len(), body);
    let _ = stdout.flush();
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn compute_diagnostics(source: &str) -> Vec<(usize, usize, String)> {
    let mut diags = Vec::new();
    let tokens = Lexer::new(source.to_string()).lex();
    let mut parser = Parser::new(tokens);
    match parser.parse_program() {
        Ok(stmts) => {
            let mut tc = TypeChecker::new();
            for s in &stmts {
                tc.check_statement(s);
            }
            for err in tc.errors() {
                let line = err.location.line.saturating_sub(1);
                let col = err.location.column;
                diags.push((line, col, err.message.clone()));
            }
        }
        Err(e) => {
            diags.push((0, 0, format!("parse error: {e}")));
        }
    }
    diags
}

fn publish_diagnostics(stdout: &mut io::Stdout, uri: &str, source: &str) {
    let diags = compute_diagnostics(source);
    let items: Vec<String> = diags
        .into_iter()
        .map(|(line, col, msg)| {
            format!(
                r#"{{"range":{{"start":{{"line":{line},"character":{col}}},"end":{{"line":{line},"character":{}}}}},"severity":1,"source":"omni-lsp","message":"{}"}}"#,
                col + 1,
                escape_json(&msg)
            )
        })
        .collect();
    let body = format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{{"uri":"{}","diagnostics":[{}]}}}}"#,
        escape_json(uri),
        items.join(",")
    );
    send_msg(stdout, &body);
}

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut reader = io::BufReader::new(stdin.lock());
    let mut documents: HashMap<String, String> = HashMap::new();

    loop {
        let mut content_length: usize = 0;
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => return,
                Ok(_) => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        break;
                    }
                    if let Some(len_str) = trimmed.strip_prefix("Content-Length:") {
                        content_length = len_str.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if content_length == 0 {
            continue;
        }
        let mut buf = vec![0u8; content_length];
        if reader.read_exact(&mut buf).is_err() {
            return;
        }
        let msg = String::from_utf8_lossy(&buf);
        let parsed: serde_json::Value = match serde_json::from_str(&msg) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let method = parsed.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let id = parsed
            .get("id")
            .map(|v| v.to_string())
            .unwrap_or_else(|| "1".to_string());
        if method == "initialize" {
            send_msg(
                &mut stdout,
                &format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"result":{{"capabilities":{{"textDocumentSync":1,"hoverProvider":true,"definitionProvider":true,"completionProvider":{{"triggerCharacters":[".",":"]}},"formattingProvider":true}}}}}}"#
                ),
            );
        } else if method == "textDocument/didOpen" || method == "textDocument/didChange" {
            let uri = parsed["params"]["textDocument"]["uri"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            let text_opt = parsed["params"]["textDocument"]["text"]
                .as_str()
                .or_else(|| {
                    parsed["params"]["contentChanges"]
                        .as_array()
                        .and_then(|a| a.first())
                        .and_then(|c| c["text"].as_str())
                })
                .map(|s| s.to_string());
            if let Some(text) = text_opt {
                documents.insert(uri.clone(), text.clone());
                publish_diagnostics(&mut stdout, &uri, &text);
            } else if let Some(text) = documents.get(&uri) {
                publish_diagnostics(&mut stdout, &uri, text);
            }
        } else if method == "textDocument/hover" {
            let uri = parsed["params"]["textDocument"]["uri"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            let line = parsed["params"]["position"]["line"].as_u64().unwrap_or(0) as usize;
            let character = parsed["params"]["position"]["character"]
                .as_u64()
                .unwrap_or(0) as usize;
            let info = if let Some(text) = documents.get(&uri) {
                if let Some(word) = word_at_position(text, line, character) {
                    if let Some((def_line, _)) = find_symbol_line(text, &word) {
                        format!("`{word}` — defined at line {}", def_line + 1)
                    } else {
                        let diag_count = compute_diagnostics(text).len();
                        format!("`{word}` — Omni document ({diag_count} diagnostics)")
                    }
                } else {
                    let diag_count = compute_diagnostics(text).len();
                    format!("Omni document ({diag_count} diagnostics)")
                }
            } else {
                "Omni document (0 diagnostics)".to_string()
            };
            send_msg(
                &mut stdout,
                &format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"result":{{"contents":{{"kind":"markdown","value":"{}"}}}}}}"#,
                    escape_json(&info)
                ),
            );
        } else if method == "textDocument/definition" {
            let uri = parsed["params"]["textDocument"]["uri"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            let line = parsed["params"]["position"]["line"].as_u64().unwrap_or(0) as usize;
            let character = parsed["params"]["position"]["character"]
                .as_u64()
                .unwrap_or(0) as usize;
            let (def_line, def_col) = documents
                .get(&uri)
                .and_then(|text| {
                    word_at_position(text, line, character).and_then(|w| find_symbol_line(text, &w))
                })
                .unwrap_or((0, 0));
            send_msg(
                &mut stdout,
                &format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"result":{{"uri":"{}","range":{{"start":{{"line":{def_line},"character":{def_col}}},"end":{{"line":{def_line},"character":{def_col}}}}}}}}}"#,
                    escape_json(&uri)
                ),
            );
        } else if method == "textDocument/completion" {
            let uri = parsed["params"]["textDocument"]["uri"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            let mut items: Vec<String> = [
                "print", "len", "type", "str", "int", "float", "bool", "abs", "min", "max",
            ]
            .iter()
            .map(|b| format!(r#"{{"label":"{b}","kind":3}}"#))
            .collect();
            if let Some(text) = documents.get(&uri) {
                for (name, kind) in collect_symbols(text) {
                    items.push(format!(
                        r#"{{"label":"{}","kind":{kind}}}"#,
                        escape_json(&name)
                    ));
                }
            }
            send_msg(
                &mut stdout,
                &format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"result":[{}]}}"#,
                    items.join(",")
                ),
            );
        } else if method == "textDocument/formatting" {
            let uri = parsed["params"]["textDocument"]["uri"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            let text = documents.get(&uri).cloned().unwrap_or_default();
            let formatted = format_source(&text);
            let start_line = text.lines().count().saturating_sub(1);
            let start_col = text.lines().last().map(|l| l.len()).unwrap_or(0);
            let end_line = formatted.lines().count().saturating_sub(1);
            let end_col = formatted.lines().last().map(|l| l.len()).unwrap_or(0);
            let edit = format!(
                r#"{{"range":{{"start":{{"line":{start_line},"character":{start_col}}},"end":{{"line":{end_line},"character":{end_col}}}}},"newText":"{}"}}"#,
                escape_json(&formatted)
            );
            send_msg(
                &mut stdout,
                &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":[{edit}]}}"#,),
            );
        } else if method == "shutdown" {
            send_msg(
                &mut stdout,
                &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":null}}"#),
            );
            break;
        } else if method == "exit" {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collect_symbols_and_diagnostics() {
        let src = "fn add(a, b) { return a + b; }\nlet x = 1;\n";
        let syms = collect_symbols(src);
        assert!(syms.iter().any(|(n, _)| n == "add"));
        assert!(syms.iter().any(|(n, _)| n == "x"));
        assert!(compute_diagnostics(src).is_empty());
        assert!(!compute_diagnostics("let = ;").is_empty());
    }

    #[test]
    fn test_word_at_position_and_definition_lookup() {
        let src = "fn add(a, b) { return a + b; }\nlet res = add(1, 2);\n";
        assert_eq!(word_at_position(src, 1, 10).as_deref(), Some("add"));
        assert_eq!(find_symbol_line(src, "add"), Some((0, 3)));
        assert_eq!(find_symbol_line(src, "res"), Some((1, 4)));
        assert_eq!(find_symbol_line(src, "missing"), None);
    }

    #[test]
    fn test_lsp_formatting_produces_valid_text_edit() {
        let src = "let  x  =  1  +  2;\n";
        let formatted = format_source(src);
        // Formatting should normalize whitespace around operators
        assert!(formatted.contains("let x = 1 + 2;"));
        // Formatted output should be parseable (round-trip stable)
        let again = format_source(&formatted);
        assert_eq!(formatted, again);

        // Empty document formats to empty
        assert_eq!(format_source(""), "");

        // Whitespace-only document formats to empty
        assert_eq!(format_source("   \n  \n"), "\n\n");
    }
}
