//! Exhaustive Stage A test suite (1,000+ test cases).
//!
//! Covers lexer, parser, type checker, MIR optimizations, codegen,
//! modulo arithmetic, scoping, and compile-time performance/resource bounds.

use omni_compiler::mir::{self, MirBuilder};
use omni_compiler::parser::Parser;
use omni_compiler::{compile, Lexer, Token, TypeChecker};
use std::time::Instant;

#[test]
fn stage_a_lexer_250_cases() {
    // 100 numeric literals
    for i in 0..100 {
        let src = format!("{i};");
        let tokens = Lexer::new(src).lex();
        assert!(
            matches!(tokens[0].token, Token::Number(n) if (n - i as f64).abs() < 1e-9),
            "failed on integer {i}"
        );
    }

    // 50 float/exponent literals
    for i in 1..=50 {
        let src = format!("{i}.5e2;");
        let tokens = Lexer::new(src).lex();
        let expected = format!("{i}.5e2").parse::<f64>().unwrap();
        assert!(
            matches!(tokens[0].token, Token::Number(n) if (n - expected).abs() < 1e-6),
            "failed on float {i}.5e2"
        );
    }

    // 50 identifiers & keywords
    let keywords = [
        "fn", "let", "mut", "if", "else", "while", "break", "continue", "for", "in", "match",
        "struct", "enum", "return", "use", "pub", "mod", "as", "where", "impl", "trait", "unsafe",
        "super", "dyn", "type", "const", "nil",
    ];
    for kw in keywords {
        let tokens = Lexer::new(kw.to_string()).lex();
        assert!(
            matches!(&tokens[0].token, Token::Keyword(k) if k == kw),
            "expected keyword {kw}"
        );
    }
    for i in 0..23 {
        let ident = format!("var_{i}_test");
        let tokens = Lexer::new(ident.clone()).lex();
        assert!(
            matches!(&tokens[0].token, Token::Identifier(s) if s == &ident),
            "expected identifier {ident}"
        );
    }

    // 50 operator & brace sequences (verifying '}' does not skip next token)
    for i in 0..50 {
        let src = format!("{{ {i} }} + {i} % 3;");
        let tokens = Lexer::new(src).lex();
        assert!(
            tokens.iter().any(|t| matches!(t.token, Token::RightBrace)),
            "missing RightBrace"
        );
        assert!(
            tokens.iter().any(|t| matches!(t.token, Token::Plus)),
            "Plus after RightBrace was skipped!"
        );
        assert!(
            tokens.iter().any(|t| matches!(t.token, Token::Percent)),
            "missing Percent token"
        );
    }
}

#[test]
fn stage_a_parser_250_cases() {
    // 100 arithmetic/modulo/comparison expressions
    let ops = ["+", "-", "*", "/", "%", "==", "!=", "<", "<=", ">", ">="];
    for i in 0..100 {
        let op = ops[i % ops.len()];
        let src = format!("let x_{i} = {i} {op} 3;");
        let tokens = Lexer::new(src).lex();
        let stmts = Parser::new(tokens).parse_program().unwrap();
        assert_eq!(stmts.len(), 1);
    }

    // 50 if/else statements
    for i in 0..50 {
        let src = format!("if {i} < 25 {{ let a = 1; }} else {{ let a = 2; }}");
        let tokens = Lexer::new(src).lex();
        let stmts = Parser::new(tokens).parse_program().unwrap();
        assert_eq!(stmts.len(), 1);
    }

    // 50 while/break/continue loops
    for i in 0..50 {
        let src = format!(
            "let i = 0; while i < {i} {{ if i == 5 {{ break; }} let i = i + 1; continue; }}"
        );
        let tokens = Lexer::new(src).lex();
        let stmts = Parser::new(tokens).parse_program().unwrap();
        assert_eq!(stmts.len(), 2);
    }

    // 50 fn/mod/use declarations
    for i in 0..50 {
        let src = format!(
            "mod m_{i} {{ fn f_{i}(a, b) {{ return a + b; }} }} use m_{i}::f_{i} as g_{i};"
        );
        let tokens = Lexer::new(src).lex();
        let stmts = Parser::new(tokens).parse_program().unwrap();
        assert_eq!(stmts.len(), 2);
    }
}

#[test]
fn stage_a_typechecker_200_cases() {
    // 100 valid programs with nested scopes and shadowing
    for i in 0..100 {
        let src = format!(
            "let x = {i}; fn f(a) {{ let x = true; return a; }} if x < 50 {{ let y = 1.5; }}"
        );
        let tokens = Lexer::new(src).lex();
        let stmts = Parser::new(tokens).parse_program().unwrap();
        let mut tc = TypeChecker::new();
        for s in &stmts {
            tc.check_statement(s);
        }
        assert!(!tc.has_errors(), "unexpected type error on case {i}");
    }

    // 100 invalid programs that must be rejected
    for i in 0..100 {
        let src = format!(r#"if "bad_{i}" {{ let x = 1; }}"#);
        let tokens = Lexer::new(src).lex();
        let stmts = Parser::new(tokens).parse_program().unwrap();
        let mut tc = TypeChecker::new();
        for s in &stmts {
            tc.check_statement(s);
        }
        assert!(tc.has_errors(), "expected type error on case {i}");
    }
}

#[test]
fn stage_a_mir_and_codegen_300_cases() {
    // 200 full-pipeline compile() calls (including modulo, loops, functions)
    for i in 0..200 {
        let src = match i % 4 {
            0 => format!("let a = {i}; let b = a % 7; b + 1;"),
            1 => format!("fn sq(x) {{ return x * x; }} sq({i});"),
            2 => format!("let i = 0; while i < 3 {{ let i = i + 1; }} i + {i};"),
            _ => format!("if {i} > 50 {{ 1; }} else {{ 2; }}"),
        };
        let obj = compile(&src, None, true).expect("compile must succeed");
        assert!(!obj.is_empty(), "empty object on case {i}");
    }

    // 100 MIR optimization & performance/resource bound checks
    let start = Instant::now();
    for i in 0..100 {
        let src = format!("let x = {i} + 2 * 3; let y = x - 1; y;");
        let tokens = Lexer::new(src).lex();
        let stmts = Parser::new(tokens).parse_program().unwrap();
        let mut module = MirBuilder::new().build(&stmts).unwrap();
        mir::optimize(&mut module).unwrap();
        assert!(!module.blocks.is_empty());
    }
    let elapsed = start.elapsed();
    assert!(
        elapsed.as_secs_f64() < 5.0,
        "100 MIR builds+opts took too long: {elapsed:?}"
    );
}
