//! Omni Language Server (`omni-lsp`) over stdio with `Content-Length` framing.

use std::io::{self, BufRead, Read, Write};

fn send_msg(stdout: &mut io::Stdout, body: &str) {
    let _ = write!(stdout, "Content-Length: {}\r\n\r\n{}", body.len(), body);
    let _ = stdout.flush();
}

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut reader = io::BufReader::new(stdin.lock());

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
            send_msg(
                &mut stdout,
                r#"{"jsonrpc":"2.0","id":1,"result":{"capabilities":{"textDocumentSync":1}}}"#,
            );
        } else if msg.contains("\"textDocument/didOpen\"")
            || msg.contains("\"textDocument/didChange\"")
        {
            send_msg(
                &mut stdout,
                r#"{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"","diagnostics":[]}}"#,
            );
        } else if msg.contains("\"shutdown\"") {
            send_msg(&mut stdout, r#"{"jsonrpc":"2.0","id":2,"result":null}"#);
            break;
        }
    }
}
