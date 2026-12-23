#![no_main]

use libfuzzer_sys::fuzz_target;
use omni_compiler::{mir::MirBuilder, parser::Parser, Lexer, TypeChecker};

fuzz_target!(|data: &[u8]| {
    if let Ok(src) = std::str::from_utf8(data) {
        let tokens = Lexer::new(src.to_string()).lex();
        if let Ok(stmts) = Parser::new(tokens).parse_program() {
            let mut tc = TypeChecker::new();
            for s in &stmts {
                tc.check_statement(s);
            }
            if !tc.has_errors() {
                let _ = MirBuilder::new().build(&stmts);
            }
        }
    }
});
