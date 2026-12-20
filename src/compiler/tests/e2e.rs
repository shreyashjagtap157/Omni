//! End-to-end tests: source → object file via the full Stage B pipeline.

use object::read::{Object as ObjectRead, ObjectSection};
use omni_compiler::codegen::Codegen;
use omni_compiler::lir;
use omni_compiler::mir;
use omni_compiler::parser::Parser;
use omni_compiler::{Lexer, TypeChecker};

fn compile_source(source: &str) -> Vec<u8> {
    // Lex
    let mut lexer = Lexer::new(source.to_string());
    let tokens = lexer.lex();

    // Parse
    let mut parser = Parser::new(tokens);
    let stmts = parser.parse_program().expect("parse failed");

    // Type check
    let mut tc = TypeChecker::new();
    for stmt in &stmts {
        tc.check_statement(stmt);
    }
    assert!(!tc.has_errors(), "type errors: {:?}", tc.errors());

    // Lower to MIR
    let builder = mir::MirBuilder::new();
    let mut module = builder.build(&stmts).expect("MIR lowering failed");

    // Optimize
    mir::optimize(&mut module).expect("optimize failed");

    // Lower to LIR
    let _lir = lir::lower(&module).expect("LIR lowering failed");

    // Codegen -> object
    let cg = Codegen::new().expect("codegen init failed");
    let product = cg.compile_module(&module).expect("codegen failed");
    product.emit().expect("object emission failed")
}

#[test]
fn test_e2e_const_return() {
    // `let x = 42;` style: a single const then return (MIR Return from
    // builder defaults). Use an expression statement producing a number.
    let bytes = compile_source("42;");
    assert!(!bytes.is_empty());
}

#[test]
fn test_e2e_add() {
    let bytes = compile_source("1 + 2;");
    assert!(!bytes.is_empty());
}

#[test]
fn test_e2e_let_and_if() {
    let bytes = compile_source(
        "let x = 1;\n\
         if x == 1 { let y = 2; } else { let y = 3; }\n",
    );
    assert!(!bytes.is_empty());
}

#[test]
fn test_e2e_while() {
    let bytes = compile_source(
        "let i = 0;\n\
         while i < 3 { let i = i + 1; }\n",
    );
    assert!(!bytes.is_empty());
}

#[test]
fn test_e2e_break() {
    // Break exits the loop: i reaches 2, then breaks; sum is 0+1.
    let bytes = compile_source(
        "let i = 0;\n\
         while i < 3 {\n\
           if i == 2 { break; }\n\
           let i = i + 1;\n\
         }\n",
    );
    assert!(!bytes.is_empty());
}

#[test]
fn test_e2e_print() {
    // print is a builtin side effect; the compiler should lower it to an
    // object file without error.
    let bytes = compile_source("print(42);");
    assert!(!bytes.is_empty());
}

#[test]
fn test_e2e_continue() {
    // Continue skips the rest of the body; loop still runs to i == 3.
    let bytes = compile_source(
        "let i = 0;\n\
         while i < 3 {\n\
           let i = i + 1;\n\
           continue;\n\
           let x = 99;\n\
         }\n",
    );
    assert!(!bytes.is_empty());
}

#[test]
fn test_e2e_debug_sections() {
    // DWARF debug sections must be emitted alongside code (Stage B).
    let bytes = compile_source("42;");
    let object = object::read::File::parse(&*bytes).expect("object must parse");
    let names: Vec<_> = object
        .sections()
        .filter_map(|s| s.name().ok())
        .map(|n| n.as_bytes().to_vec())
        .collect();
    assert!(
        names.iter().any(|n| n == b".debug_info"),
        ".debug_info missing in object sections: {names:?}"
    );
    assert!(
        names.iter().any(|n| n == b".debug_abbrev"),
        ".debug_abbrev missing"
    );
    assert!(
        names.iter().any(|n| n == b".debug_str"),
        ".debug_str missing"
    );
}

#[test]
fn test_e2e_len() {
    let bytes = compile_source(r#"len("hello");"#);
    assert!(!bytes.is_empty());
}

#[test]
fn test_e2e_type() {
    let bytes = compile_source("type(42);");
    assert!(!bytes.is_empty());
}

#[test]
fn test_e2e_int() {
    let bytes = compile_source("int(3.7);");
    assert!(!bytes.is_empty());
}

#[test]
fn test_e2e_float() {
    let bytes = compile_source("float(3);");
    assert!(!bytes.is_empty());
}

#[test]
fn test_e2e_str() {
    let bytes = compile_source(r#"str(42);"#);
    assert!(!bytes.is_empty());
}

#[test]
fn test_e2e_bool() {
    let bytes = compile_source("bool(0);");
    assert!(!bytes.is_empty());
}

#[test]
fn test_e2e_abs() {
    let bytes = compile_source("abs(-5);");
    assert!(!bytes.is_empty());
}

#[test]
fn test_e2e_min() {
    let bytes = compile_source("min(3, 7);");
    assert!(!bytes.is_empty());
}

#[test]
fn test_e2e_max() {
    let bytes = compile_source("max(3, 7);");
    assert!(!bytes.is_empty());
}
