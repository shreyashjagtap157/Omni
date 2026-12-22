//! Omni compiler CLI entry point.
//!
//! Usage: omni-compile <input.omni> [output.o]

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{self, Command};
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};
use target_lexicon::Triple;

static LINK_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Compile an Omni source string to object file bytes using the full
/// pipeline (lex → parse → type check → MIR → optimize → codegen → emit).
/// `export_main` controls whether `omni_main` is emitted as an exported
/// module symbol (true for the main program, false for dependencies whose
/// `omni_main` must not collide at link time). `profile` enables MIR
/// instrumentation so the object imports `__omni_profile_block`.
fn compile_to_object(
    source: &str,
    export_main: bool,
    profile: bool,
    target: Option<Triple>,
) -> Vec<u8> {
    let mut lexer = omni_compiler::Lexer::new(source.to_string());
    let tokens = lexer.lex();

    let mut parser = omni_compiler::parser::Parser::new(tokens);
    let stmts = parser.parse_program().unwrap_or_else(|e| {
        eprintln!("error: parse failed: {e}");
        process::exit(1);
    });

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

    let builder = omni_compiler::mir::MirBuilder::new();
    let mut module = builder.build(&stmts).unwrap_or_else(|e| {
        eprintln!("error: MIR lowering failed: {e}");
        process::exit(1);
    });

    omni_compiler::mir::optimize(&mut module).unwrap();

    // Instrument MIR for profiling when requested.
    if profile {
        omni_compiler::profiling::instrument(&mut module);
    }

    let cg = match target {
        Some(triple) => omni_compiler::codegen::Codegen::new_for_target(triple),
        None => omni_compiler::codegen::Codegen::new(),
    }
    .unwrap_or_else(|e| {
        eprintln!("error: codegen init failed: {:?}", e);
        process::exit(1);
    });
    let product = cg.compile_module(&module, export_main).unwrap_or_else(|e| {
        eprintln!("error: codegen failed: {:?}", e);
        process::exit(1);
    });
    product.emit().unwrap_or_else(|e| {
        eprintln!("error: object emission failed: {e}");
        process::exit(1);
    })
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!(
            "Usage: omni-compile <input.omni> [output.o] [--profile] [--run] [--pkg <manifest>]"
        );
        process::exit(1);
    }

    let mut profile = false;
    let mut run = false;
    let mut pkg_manifest: Option<PathBuf> = None;
    let mut target: Option<Triple> = None;
    let mut input_path = None;
    let mut output_path = None;
    let mut args_iter = args[1..].iter().peekable();
    while let Some(arg) = args_iter.next() {
        match arg.as_str() {
            "--profile" => profile = true,
            "--run" => run = true,
            "--target" => {
                let next = args_iter.next().unwrap_or_else(|| {
                    eprintln!("error: --target requires a target triple");
                    process::exit(1);
                });
                target = Some(Triple::from_str(next).unwrap_or_else(|e| {
                    eprintln!("error: invalid target triple {next:?}: {e}");
                    process::exit(1);
                }));
            }
            "--pkg" => {
                pkg_manifest = args_iter
                    .next()
                    .map(PathBuf::from)
                    .or_else(|| Some(PathBuf::from(arg.trim_start_matches("--pkg="))));
                if pkg_manifest
                    .as_ref()
                    .map(|p| p.as_os_str().is_empty())
                    .unwrap_or(false)
                {
                    eprintln!("error: --pkg requires a manifest path");
                    process::exit(1);
                }
                // Handle `--pkg=path` form already consumed above; `--pkg path` form
                // consumed the next arg. If the value came from `=`, reset to None
                // so the branch below using the next arg isn't double-consumed.
                if arg.contains('=') {
                    pkg_manifest = Some(PathBuf::from(arg.trim_start_matches("--pkg=")));
                }
            }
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

    // Phase 2: package manifest support. When --pkg is given, load the
    // omni.toml manifest and resolve local path dependencies transitively
    // before compiling the main input.
    let mut resolved_deps: Vec<omni_compiler::package::ResolvedDep> = Vec::new();
    let manifest_path = if let Some(ref mp) = pkg_manifest {
        mp.clone()
    } else {
        // Auto-discover omni.toml walking up from the input file's directory.
        match omni_compiler::package::find_manifest(
            PathBuf::from(&input_path)
                .parent()
                .unwrap_or(std::env::current_dir().unwrap().as_path()),
        ) {
            Ok(p) => p,
            Err(_) => PathBuf::new(),
        }
    };
    if !manifest_path.as_os_str().is_empty() {
        match omni_compiler::package::resolve_transitive(&manifest_path, &mut HashMap::new()) {
            Ok(deps) => resolved_deps = deps,
            Err(e) => {
                eprintln!("error: package resolution failed: {}", e.message);
                process::exit(1);
            }
        }
    }

    let source = fs::read_to_string(&input_path).unwrap_or_else(|e| {
        eprintln!("error: cannot read {input_path}: {e}");
        process::exit(1);
    });

    // Lex
    let mut lexer = omni_compiler::Lexer::new(source.clone());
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
    let bytes = compile_to_object(&source, true, profile, target);

    // Always write the object file to disk so callers can use it even
    // without linking or --run.
    fs::write(&output_path, &bytes).unwrap_or_else(|e| {
        eprintln!("error: cannot write {output_path}: {e}");
        process::exit(1);
    });

    // Link stage: compile each resolved dependency to a cached object file
    // (`.omni/target/debug/<name>.o`) so the main program's `omni_main` calls
    // the dependency's symbols at link time. Compiled without exporting
    // `omni_main` to avoid duplicate-symbol errors when linking multiple deps.
    let mut dep_objs: Vec<PathBuf> = Vec::new();
    for dep in &resolved_deps {
        let manifest_path = match omni_compiler::package::find_manifest(dep.source_path.as_path()) {
            Ok(p) => p,
            Err(e) => {
                eprintln!(
                    "error: cannot find manifest for dep {}: {}",
                    dep.name, e.message
                );
                process::exit(1);
            }
        };
        let cache = match omni_compiler::package::cache_dir(&manifest_path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!(
                    "error: cannot compute cache dir for dep {}: {}",
                    dep.name, e.message
                );
                process::exit(1);
            }
        };
        let dep_obj = omni_compiler::package::artifact_path(&cache, &dep.name);

        // Reuse cached artifact if present and newer than the manifest.
        let needs_rebuild = match (fs::metadata(&dep_obj), fs::metadata(&manifest_path)) {
            (Ok(obj_meta), Ok(man_meta)) => obj_meta.modified().map_or(true, |obj_mod| {
                man_meta
                    .modified()
                    .map_or(true, |man_mod| man_mod > obj_mod)
            }),
            _ => true,
        };
        if needs_rebuild {
            fs::create_dir_all(&cache).unwrap_or_else(|e| {
                eprintln!("error: cannot create cache dir {cache:?}: {e}");
                process::exit(1);
            });
            // Read the dependency's main entry source: convention
            // `<dep source>/main.omni`.
            let dep_main = dep.source_path.join("main.omni");
            let dep_source = fs::read_to_string(&dep_main).unwrap_or_else(|e| {
                eprintln!("error: cannot read dep main {dep_main:?}: {e}");
                process::exit(1);
            });
            let dep_bytes = compile_to_object(&dep_source, false, false, None);
            fs::write(&dep_obj, &dep_bytes).unwrap_or_else(|e| {
                eprintln!("error: cannot write dep object {dep_obj:?}: {e}");
                process::exit(1);
            });
        }
        dep_objs.push(dep_obj);
    }

    // Compile the Omni runtime stubs to an object file and link it with the
    // emitted object (and all dependency objects) to produce an executable.
    // Without this step calls to builtin runtime symbols (omni_print,
    // omni_len, …) remain unresolved, which is a clear link error rather than
    // silently wrong `Const 0` results.
    let link_output = if run || output_path.ends_with(".exe") {
        let exe_path = if output_path.ends_with(".exe") {
            output_path.clone()
        } else {
            format!("{output_path}.exe")
        };
        let pid = std::process::id();
        let n = LINK_COUNTER.fetch_add(1, Ordering::Relaxed);
        let runtime_obj = env::temp_dir().join(format!("omni_runtime_{pid}_{n}.obj"));
        let runtime_src = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("src")
            .join("runtime")
            .join("runtime.rs");
        let rustc = Command::new("rustc")
            .arg("--crate-type=lib")
            .arg("--emit=obj")
            .arg("-o")
            .arg(&runtime_obj)
            .arg(&runtime_src)
            .output()
            .expect("failed to run rustc for runtime");
        if !rustc.status.success() {
            eprintln!(
                "error: failed to compile runtime: {}",
                String::from_utf8_lossy(&rustc.stderr)
            );
            process::exit(1);
        }

        // Use rustc as the linker driver so Rust std (used by the runtime's
        // println!) resolves correctly. rustc takes one positional input; use
        // a small wrapper source that calls the Omni omni_main entry point,
        // and pass the Omni object + runtime object as linker args.
        let wrapper = env::temp_dir().join(format!("omni_wrapper_{pid}_{n}.rs"));
        fs::write(
            &wrapper,
            "extern \"C\" { fn omni_main() -> i64; }\nfn main() {\n    unsafe { let _ = omni_main(); }\n}\n",
        )
        .expect("write wrapper");
        let mut link = Command::new("rustc");
        // When --run is used, write the object to a temp file to avoid
        // LNK1149 (output filename matches input filename on Windows).
        let main_obj = if run {
            env::temp_dir().join(format!("omni_compile_main_{pid}_{n}.o"))
        } else {
            PathBuf::from(&output_path)
        };
        // Write the object file
        fs::write(&main_obj, &bytes).unwrap_or_else(|e| {
            eprintln!("error: cannot write {main_obj:?}: {e}");
            process::exit(1);
        });
        link.arg(&wrapper)
            .arg("-Clink-arg=/SUBSYSTEM:CONSOLE")
            .arg(format!("-Clink-arg=/OUT:{}", exe_path))
            .arg(format!("-Clink-arg={}", main_obj.display()))
            .arg(format!("-Clink-arg={}", runtime_obj.display()));
        for dep_obj in &dep_objs {
            link.arg(format!("-Clink-arg={}", dep_obj.display()));
        }
        let link = link.output().expect("failed to run rustc linker");
        if !link.status.success() {
            eprintln!(
                "error: linking failed: {}",
                String::from_utf8_lossy(&link.stderr)
            );
            process::exit(1);
        }
        if run {
            let run_out = Command::new(&exe_path)
                .output()
                .expect("failed to run executable");
            print!("{}", String::from_utf8_lossy(&run_out.stdout));
            eprint!("{}", String::from_utf8_lossy(&run_out.stderr));
            process::exit(run_out.status.code().unwrap_or(1));
        }
        Some(exe_path)
    } else {
        None
    };

    println!(
        "compiled {input_path} -> {output_path} ({} bytes)",
        bytes.len()
    );
    if let Some(exe) = &link_output {
        println!("linked   {input_path} -> {exe}");
    }
    for dep in &resolved_deps {
        println!("  dependency: {} -> {:?}", dep.name, dep.source_path);
    }
}
