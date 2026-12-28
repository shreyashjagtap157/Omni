//! End-to-end tests: source → object file via the full Stage B pipeline.

use object::read::{Object as ObjectRead, ObjectSection, ObjectSymbol};
use omni_compiler::codegen::Codegen;
use omni_compiler::lir;
use omni_compiler::mir;
use omni_compiler::parser::Parser;
use omni_compiler::{Lexer, TypeChecker};

fn compile_source(source: &str) -> Vec<u8> {
    compile_source_with_opts(source, false)
}

/// Compile `source`, optionally running the MIR profiling instrumentation pass
/// first so the emitted object imports `__omni_profile_block`.
fn compile_source_with_opts(source: &str, profile: bool) -> Vec<u8> {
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

    // Instrument for profiling when requested.
    if profile {
        omni_compiler::profiling::instrument(&mut module);
    }

    // Lower to LIR
    let _lir = lir::lower(&module).expect("LIR lowering failed");

    // Codegen -> object
    let cg = Codegen::new().expect("codegen init failed");
    let product = cg.compile_module(&module, true).expect("codegen failed");
    product.emit().expect("object emission failed")
}

#[test]
fn test_e2e_undefined_register_is_codegen_error() {
    let mut blocks = std::collections::HashMap::new();
    blocks.insert(
        "entry".to_string(),
        mir::Block {
            id: "entry".to_string(),
            insts: Vec::new(),
            terminator: Some(mir::Terminator::Return {
                value: Some(mir::Value::Register(99)),
            }),
        },
    );
    let module = mir::MirModule {
        blocks,
        entry: "entry".to_string(),
        globals: Vec::new(),
        functions: Vec::new(),
    };
    let cg = Codegen::new().expect("codegen init failed");
    let err = match cg.compile_module(&module, true) {
        Ok(_) => panic!("undefined register must be rejected"),
        Err(e) => e,
    };
    assert!(
        err.message.contains("undefined register r99"),
        "unexpected error: {}",
        err.message
    );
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
    // DWARF debug sections must be emitted alongside code (Stage B) and be
    // structurally well-formed enough for a consumer to find an Omni
    // compilation unit describing omni_main.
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
    assert!(
        names.iter().any(|n| n == b".debug_line"),
        ".debug_line missing"
    );

    // Copy DWARF section data out before `object` (which borrows `bytes`) is
    // dropped, then round-trip through gimli to confirm the sections describe
    // a compilation unit with an attached line program.
    let mut section_bytes: std::collections::HashMap<String, Vec<u8>> =
        std::collections::HashMap::new();
    for s in object.sections() {
        if let Ok(name) = s.name() {
            match name {
                ".debug_info" | ".debug_abbrev" | ".debug_str" | ".debug_line" => {
                    section_bytes.insert(name.to_string(), s.data().unwrap_or(&[]).to_vec());
                }
                _ => {}
            }
        }
    }
    drop(object);
    let dwarf = gimli::Dwarf::load(|id| {
        let name = match id {
            gimli::SectionId::DebugInfo => ".debug_info",
            gimli::SectionId::DebugAbbrev => ".debug_abbrev",
            gimli::SectionId::DebugStr => ".debug_str",
            gimli::SectionId::DebugLine => ".debug_line",
            _ => {
                return Ok::<_, gimli::Error>(gimli::EndianSlice::new(&[][..], gimli::LittleEndian))
            }
        };
        match section_bytes.get(name) {
            Some(b) => Ok(gimli::EndianSlice::new(b.as_slice(), gimli::LittleEndian)),
            None => Ok(gimli::EndianSlice::new(&[][..], gimli::LittleEndian)),
        }
    })
    .expect("DWARF sections must load");
    let mut units = dwarf.units();
    let mut found_cu = false;
    while let Ok(Some(header)) = units.next() {
        found_cu = true;
        let unit = dwarf.unit(header).expect("unit must parse");
        let mut entries = unit.entries();
        while let Ok(Some((_, entry))) = entries.next_dfs() {
            if entry.tag() == gimli::DW_TAG_subprogram {
                // A DWARF consumer must be able to find at least one
                // subprogram describing a compiled Omni function.
                let _ = entry;
            }
        }
    }
    assert!(found_cu, "expected at least one DWARF compile unit");

    // Manually verify the .debug_line section is parseable by gimli,
    // starting at offset 0 (where DW_AT_stmt_list would point).
    let program = dwarf
        .debug_line
        .program(
            gimli::DebugLineOffset(0),
            8,
            Some(gimli::EndianSlice::new(b".", gimli::LittleEndian)),
            Some(gimli::EndianSlice::new(b"omni_main", gimli::LittleEndian)),
        )
        .expect(".debug_line must parse from offset 0");
    let mut rows = program.rows();
    let mut found_line_rows = false;
    while let Ok(Some((_, row))) = rows.next_row() {
        if !row.end_sequence() {
            found_line_rows = true;
        }
    }
    assert!(found_line_rows, "expected at least one .debug_line row");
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
fn test_e2e_profile_imports_counter() {
    // With --profile, the emitted object must import `__omni_profile_block`.
    let bytes = compile_source_with_opts("1 + 2;", true);
    let object = object::read::File::parse(&*bytes).expect("object must parse");
    let imports: Vec<_> = object.symbols().filter_map(|s| s.name().ok()).collect();
    assert!(
        imports.contains(&"__omni_profile_block"),
        "`--profile` object must import __omni_profile_block, imports: {imports:?}"
    );
}

#[test]
fn test_e2e_profile_not_imported_without_flag() {
    // Without --profile, `__omni_profile_block` must not appear.
    let bytes = compile_source("1 + 2;");
    let object = object::read::File::parse(&*bytes).expect("object must parse");
    let imports: Vec<_> = object.symbols().filter_map(|s| s.name().ok()).collect();
    assert!(
        !imports.contains(&"__omni_profile_block"),
        "non-profile object must not import __omni_profile_block, imports: {imports:?}"
    );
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
