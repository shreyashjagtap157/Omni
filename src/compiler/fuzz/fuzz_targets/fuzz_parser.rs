#![no_main]

use libfuzzer_sys::fuzz_target;
use omni_compiler::{parser::Parser, Lexer};

fuzz_target!(|data: &[u8]| {
    if let Ok(src) = std::str::from_utf8(data) {
        let tokens = Lexer::new(src.to_string()).lex();
        let _ = Parser::new(tokens).parse_program();
    }
});
