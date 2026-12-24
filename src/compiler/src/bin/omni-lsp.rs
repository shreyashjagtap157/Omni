//! Omni Language Server (`omni-lsp`) over stdio with `Content-Length` framing.
//!
//! Supports `initialize`, `initialized`, `textDocument/didOpen`,
//! `textDocument/didChange`, `shutdown`, and `exit`, publishing real
//! `Lexer` + `Parser` + `TypeChecker` diagnostics.

use omni_compiler::{parser::Parser, Lexer, TypeChecker};
use std::collections::HashMap;
use std::io::{self, BufRead, Read, Write};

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
                    r#"{{"jsonrpc":"2.0","id":{id},"result":{{"capabilities":{{"textDocumentSync":1,"hoverProvider":true,"definitionProvider":true,"completionProvider":{{"triggerCharacters":[".",":"]}}}}}}}}"#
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
            let diag_count = documents
                .get(&uri)
                .map(|t| compute_diagnostics(t).len())
                .unwrap_or(0);
            let info = format!("Omni document ({diag_count} diagnostics)");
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
            send_msg(
                &mut stdout,
                &format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"result":{{"uri":"{}","range":{{"start":{{"line":0,"character":0}},"end":{{"line":0,"character":0}}}}}}}}"#,
                    escape_json(&uri)
                ),
            );
        } else if method == "textDocument/completion" {
            send_msg(
                &mut stdout,
                &format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"result":[{{"label":"print","kind":3}},{{"label":"len","kind":3}},{{"label":"type","kind":3}},{{"label":"str","kind":3}},{{"label":"int","kind":3}},{{"label":"float","kind":3}}]}}"#
                ),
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
