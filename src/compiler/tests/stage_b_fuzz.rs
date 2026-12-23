//! Stage B fuzzing and adversarial input test suite.
//!
//! Verifies that Lexer, Parser, TypeChecker, and compile() never panic on
//! malformed, deeply nested, or Unicode/i18n inputs.

use omni_compiler::{compile, format_source, lint_source, parser::Parser, Lexer, TypeChecker};

#[test]
fn stage_b_fuzz_malformed_inputs_no_panic() {
    let inputs = [
        "",
        "   \n\t\r\n  ",
        "\"unterminated string",
        "'",
        "'\\n'",
        "let = ;",
        "fn (",
        "if { } else",
        "while while while",
        "match { => }",
        "struct { : }",
        "enum { , , }",
        "((((((((((1))))))))))",
        "{{{{{{{{{{}}}}}}}}}}",
        "1 + * / - % == != < > <= >=",
        "\0\0\0",
    ];

    for input in inputs {
        let tokens = Lexer::new(input.to_string()).lex();
        let _ = Parser::new(tokens).parse_program();
        let _ = compile(input, None, true);
        let _ = format_source(input);
        let _ = lint_source(input);
    }
}

#[test]
fn stage_b_unicode_and_i18n_no_panic() {
    let unicode_inputs = [
        "let café = 42; café;",
        "let 变量 = 10; 变量 + 1;",
        "print(\"héllo 🌍\");",
        "fn αβγ(x) { return x + 1; } αβγ(5);",
    ];

    for input in unicode_inputs {
        let tokens = Lexer::new(input.to_string()).lex();
        let mut parser = Parser::new(tokens);
        if let Ok(stmts) = parser.parse_program() {
            let mut tc = TypeChecker::new();
            for s in &stmts {
                tc.check_statement(s);
            }
        }
        let _ = format_source(input);
        let _ = lint_source(input);
    }
}
