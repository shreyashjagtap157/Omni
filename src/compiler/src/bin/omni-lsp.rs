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

fn extract_json_string(msg: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{key}\":\"");
    let start = msg.find(&pattern)? + pattern.len();
    let rest = &msg[start..];
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => out.push(other),
                None => break,
            }
        } else if c == '"' {
            return Some(out);
        } else {
            out.push(c);
        }
    }
    None
}

fn extract_json_id(msg: &str) -> String {
    if let Some(pos) = msg.find("\"id\":") {
        let rest = msg[pos + 5..].trim_start();
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        if end > 0 {
            return rest[..end].to_string();
        }
    }
    "1".to_string()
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
        if msg.contains("\"initialize\"") {
            let id = extract_json_id(&msg);
            send_msg(
                &mut stdout,
                &format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"result":{{"capabilities":{{"textDocumentSync":1,"hoverProvider":true,"definitionProvider":true,"completionProvider":{{"triggerCharacters":[".",":"]}}}}}}}}"#
                ),
            );
        } else if msg.contains("\"textDocument/didOpen\"")
            || msg.contains("\"textDocument/didChange\"")
        {
            let uri = extract_json_string(&msg, "uri").unwrap_or_default();
            if let Some(text) = extract_json_string(&msg, "text") {
                documents.insert(uri.clone(), text.clone());
                publish_diagnostics(&mut stdout, &uri, &text);
            } else if let Some(text) = documents.get(&uri) {
                publish_diagnostics(&mut stdout, &uri, text);
            }
        } else if msg.contains("\"textDocument/hover\"") {
            let id = extract_json_id(&msg);
            let uri = extract_json_string(&msg, "uri").unwrap_or_default();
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
        } else if msg.contains("\"textDocument/definition\"") {
            let id = extract_json_id(&msg);
            let uri = extract_json_string(&msg, "uri").unwrap_or_default();
            send_msg(
                &mut stdout,
                &format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"result":{{"uri":"{}","range":{{"start":{{"line":0,"character":0}},"end":{{"line":0,"character":0}}}}}}}}"#,
                    escape_json(&uri)
                ),
            );
        } else if msg.contains("\"textDocument/completion\"") {
            let id = extract_json_id(&msg);
            send_msg(
                &mut stdout,
                &format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"result":[{{"label":"print","kind":3}},{{"label":"len","kind":3}},{{"label":"type","kind":3}},{{"label":"str","kind":3}},{{"label":"int","kind":3}},{{"label":"float","kind":3}}]}}"#
                ),
            );
        } else if msg.contains("\"shutdown\"") {
            let id = extract_json_id(&msg);
            send_msg(
                &mut stdout,
                &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":null}}"#),
            );
            break;
        } else if msg.contains("\"exit\"") {
            break;
        }
    }
}
