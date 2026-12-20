//! Omni compiler CLI entry point.
//!
//! Usage: omni-compile <input.omni> [output.o]

use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: omni-compile <input.omni> [output.o] [--profile]");
        process::exit(1);
    }

    let mut profile = false;
    let mut input_path = None;
    let mut output_path = None;

    for arg in &args[1..] {
        match arg.as_str() {
            "--profile" => profile = true,
            a if !a.starts_with('-') && input_path.is_none() => input_path = Some(a.to_string()),
            a if !a.starts_with('-') && output_path.is_none() => output_path = Some(a.to_string()),
            _ => {
                eprintln!("error: unknown argument: {arg}");
                process::exit(1);
            }
        }
    }

    let input_path = input_path.unwrap_or_else(|| {
        eprintln!("error: missing input file");
        process::exit(1);
    });
    let output_path = output_path.unwrap_or_else(|| "omni.o".to_string());

    let source = fs::read_to_string(&input_path).unwrap_or_else(|e| {
        eprintln!("error: cannot read {input_path}: {e}");
        process::exit(1);
    });

    // Lex
    let mut lexer = omni_compiler::Lexer::new(source);
    let tokens = lexer.lex();

    // Parse
    let mut parser = omni_compiler::parser::Parser::new(tokens);
    let stmts = parser.parse_program().unwrap_or_else(|e| {
        eprintln!("error: parse failed: {e}");
        process::exit(1);
    });

    // Type check
    let mut tc = omni_compiler::TypeChecker::new();
    for stmt in &stmts {
        tc.check_statement(stmt);
    }
    if tc.has_errors() {
        for err in tc.errors() {
            eprintln!("error: {}", err.message);
        }
        process::exit(1);
    }

    // Lower to MIR
    let builder = omni_compiler::mir::MirBuilder::new();
    let mut module = builder.build(&stmts).unwrap_or_else(|e| {
        eprintln!("error: MIR lowering failed: {e}");
        process::exit(1);
    });

    // Optimize
    omni_compiler::mir::optimize(&mut module).unwrap();

    // Instrument MIR for profiling when --profile is set.
    if profile {
        omni_compiler::profiling::instrument(&mut module);
    }

    // Codegen -> object file
    let cg = omni_compiler::codegen::Codegen::new().unwrap_or_else(|e| {
        eprintln!("error: codegen init failed: {:?}", e);
        process::exit(1);
    });
    let product = cg.compile_module(&module).unwrap_or_else(|e| {
        eprintln!("error: codegen failed: {:?}", e);
        process::exit(1);
    });

    let bytes = product.emit().unwrap_or_else(|e| {
        eprintln!("error: object emission failed: {e}");
        process::exit(1);
    });
    fs::write(&output_path, &bytes).unwrap_or_else(|e| {
        eprintln!("error: cannot write {output_path}: {e}");
        process::exit(1);
    });

    println!(
        "compiled {input_path} -> {output_path} ({} bytes)",
        bytes.len()
    );
}
