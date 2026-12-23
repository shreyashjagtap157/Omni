//! Minimal Omni Language Server (`omni-lsp`) over stdio.

use std::io::{self, BufRead, Write};

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines().map_while(Result::ok) {
        if line.contains("\"initialize\"") {
            let resp =
                r#"{"jsonrpc":"2.0","id":1,"result":{"capabilities":{"textDocumentSync":1}}}"#;
            let _ = write!(stdout, "Content-Length: {}\r\n\r\n{}", resp.len(), resp);
            let _ = stdout.flush();
        } else if line.contains("\"shutdown\"") {
            break;
        }
    }
}
