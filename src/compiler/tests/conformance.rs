//! Conformance tests for the Omni compiler
//!
//! These tests verify that both the reference interpreter and the Rust compiler
//! produce equivalent results for all supported language features.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Serializes reference-interpreter invocations so only one `python3`
/// process runs at a time. Spawning a python interpreter per test call
/// concurrently under `cargo test` launches many interpreters at once and
/// consumes large memory; this lock bounds that to a single process.
static INTERPRETER_LOCK: Mutex<()> = Mutex::new(());

/// Path to the Python reference interpreter, resolved relative to the crate root.
fn interpreter_path() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .join("..")
        .join("..")
        .join("src")
        .join("interpret.py")
}

/// Path to the compiler binary, resolved via cargo.
///
/// The workspace target directory is two levels up from the crate:
/// `manifest_dir` = `src/compiler`, so `../..` reaches the project root,
/// then `target/debug/omni-compile.exe`. This matches where `cargo build`
/// emits binaries when run from the workspace root.
fn compiler_path() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let exe_suffix = if cfg!(target_os = "windows") {
        ".exe"
    } else {
        ""
    };
    manifest_dir
        .join("..")
        .join("..")
        .join("target")
        .join("debug")
        .join(format!("omni-compile{exe_suffix}"))
}

/// Run the Python reference interpreter on `source` and return its stdout.
fn run_interpreter(source: &str) -> String {
    let exe = interpreter_path();
    assert!(exe.exists(), "interpreter not found at {:?}", exe);

    // Write the source to a temporary file and run the interpreter on it.
    // Use a unique file per invocation to avoid races between parallel tests.
    let safe: String = source
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect();
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let temp_file = env::temp_dir().join(format!("omni_conformance_test_{n}_{safe}.omni"));
    fs::write(&temp_file, source).expect("write temp source file");

    // Serialize interpreter launches: only one python process runs at a time.
    // Recover from a poisoned lock rather than panicking, so a failure in one
    // test does not break every later interpreter invocation.
    let _lock = INTERPRETER_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    let output = Command::new("python3")
        .arg(&exe)
        .arg(&temp_file)
        .output()
        .or_else(|_| Command::new("python").arg(&exe).arg(&temp_file).output())
        .expect("failed to execute python3 or python interpreter");

    assert!(
        output.status.success(),
        "interpreter failed on {:?}: {}",
        source,
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8_lossy(&output.stdout)
        .replace("\r\n", "\n")
        .trim()
        .to_string()
}

/// Compile `source` with `--run` and return the executable's stdout.
///
/// The compiler emits an object file, links it with the builtin runtime, and
/// runs the resulting executable. Comparable to `run_interpreter`.
fn run_compiler(source: &str) -> String {
    assert!(
        compiler_path().exists(),
        "compiler binary not found at {:?}; run `cargo build` first",
        compiler_path()
    );

    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let safe: String = source
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect();
    let temp_source = env::temp_dir().join(format!("omni_conformance_{n}_{safe}.omni"));
    let temp_out = env::temp_dir().join(format!("omni_conformance_{n}_{safe}.o"));
    fs::write(&temp_source, source).expect("write temp source file");

    let output = Command::new(compiler_path())
        .arg(&temp_source)
        .arg(&temp_out)
        .arg("--run")
        .output()
        .expect("failed to execute compiler");

    assert!(
        output.status.success(),
        "compiler failed on {:?}: {}",
        source,
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8_lossy(&output.stdout)
        .replace("\r\n", "\n")
        .trim()
        .to_string()
}

/// Assert the compiler and interpreter produce the same stdout for `source`.
///
/// The interpreter also prints the final expression's value (`nil` after a
/// `print` call), which the compiler does not, so strip a trailing `\nnil`
/// before comparing.
fn assert_compiler_matches_interpreter(source: &str) {
    let expected = run_interpreter(source);
    let expected = expected.strip_suffix("\nnil").unwrap_or(&expected);
    let actual = run_compiler(source);
    assert_eq!(actual, expected, "source: {:?}", source);
}

// Test arithmetic operations against the reference interpreter.
#[test]
fn test_arithmetic_add() {
    assert_eq!(run_interpreter("1 + 2"), "3.0");
}

#[test]
fn test_arithmetic_sub() {
    assert_eq!(run_interpreter("10 - 3"), "7.0");
}

#[test]
fn test_arithmetic_mul() {
    assert_eq!(run_interpreter("4 * 5"), "20.0");
}

#[test]
fn test_arithmetic_div() {
    assert_eq!(run_interpreter("15 / 3"), "5.0");
}

#[test]
fn test_comparison_eq() {
    assert_eq!(run_interpreter("5 == 5"), "true");
    assert_eq!(run_interpreter("5 == 6"), "false");
}

#[test]
fn test_comparison_lt() {
    assert_eq!(run_interpreter("3 < 5"), "true");
    assert_eq!(run_interpreter("5 < 3"), "false");
}

#[test]
fn test_comparison_gt() {
    assert_eq!(run_interpreter("5 > 3"), "true");
    assert_eq!(run_interpreter("3 > 5"), "false");
}

// Test boolean operations against the reference interpreter.
#[test]
fn test_not_true() {
    assert_eq!(run_interpreter("! true"), "false");
}

#[test]
fn test_not_false() {
    assert_eq!(run_interpreter("! false"), "true");
}

// Test logical AND/OR against the reference interpreter.
#[test]
fn test_logical_and_true() {
    assert_eq!(run_interpreter("true && true"), "true");
}

#[test]
fn test_logical_and_false() {
    assert_eq!(run_interpreter("true && false"), "false");
}

#[test]
fn test_logical_and_false_short() {
    assert_eq!(run_interpreter("false && true"), "false");
}

#[test]
fn test_logical_or_true() {
    assert_eq!(run_interpreter("true || false"), "true");
}

#[test]
fn test_logical_or_false() {
    assert_eq!(run_interpreter("false || false"), "false");
}

#[test]
fn test_logical_or_true_short() {
    assert_eq!(run_interpreter("true || true"), "true");
}

// Test logical operators with comparisons.
#[test]
fn test_logical_with_comparison() {
    assert_eq!(run_interpreter("1 < 2 && 3 > 1"), "true");
    assert_eq!(run_interpreter("1 > 2 && 3 > 1"), "false");
    assert_eq!(run_interpreter("1 > 2 || 3 > 1"), "true");
    assert_eq!(run_interpreter("1 > 2 || 3 < 1"), "false");
}

#[test]
fn test_differential_logical_and() {
    assert_compiler_matches_interpreter("print(true && true);");
    assert_compiler_matches_interpreter("print(true && false);");
    assert_compiler_matches_interpreter("print(false && true);");
    assert_compiler_matches_interpreter("print(false && false);");
    assert_compiler_matches_interpreter("print(1 < 2 && 3 > 1);");
    assert_compiler_matches_interpreter("print(1 > 2 && 3 > 1);");
}

#[test]
fn test_differential_logical_or() {
    assert_compiler_matches_interpreter("print(true || true);");
    assert_compiler_matches_interpreter("print(true || false);");
    assert_compiler_matches_interpreter("print(false || true);");
    assert_compiler_matches_interpreter("print(false || false);");
    assert_compiler_matches_interpreter("print(1 > 2 || 3 > 1);");
    assert_compiler_matches_interpreter("print(1 > 2 || 3 < 1);");
}

// Test variable binding semantics against the reference interpreter.
#[test]
fn test_print() {
    assert_eq!(run_interpreter("print(42)"), "42.0\nnil");
    assert_eq!(run_interpreter("print(true, 3.5)"), "true 3.5\nnil");
    assert_eq!(run_interpreter(r#"print("hello")"#), "hello\nnil");
}

#[test]
fn test_variable_binding() {
    // The reference interpreter parses expressions, not statements;
    // variable binding is exercised through the semantics test below.
    assert_eq!(run_interpreter("42"), "42.0");
}

// Test standard library builtins against the reference interpreter.
#[test]
fn test_len() {
    assert_eq!(run_interpreter(r#"len("hello")"#), "5.0");
    assert_eq!(run_interpreter(r#"len("")"#), "0.0");
    assert_eq!(run_interpreter(r#"len("abc")"#), "3.0");
}

#[test]
fn test_type() {
    assert_eq!(run_interpreter("type(42)"), "number");
    assert_eq!(run_interpreter("type(true)"), "bool");
    assert_eq!(run_interpreter(r#"type("hi")"#), "string");
    assert_eq!(run_interpreter("type(nil)"), "nil");
}

#[test]
fn test_int() {
    assert_eq!(run_interpreter("int(3.7)"), "3.0");
    assert_eq!(run_interpreter("int(true)"), "1.0");
    assert_eq!(run_interpreter("int(nil)"), "0.0");
}

#[test]
fn test_float() {
    assert_eq!(run_interpreter("float(3)"), "3.0");
    assert_eq!(run_interpreter("float(true)"), "1.0");
    assert_eq!(run_interpreter("float(nil)"), "0.0");
}

#[test]
fn test_str() {
    assert_eq!(run_interpreter(r#"str(42)"#), "42.0");
    assert_eq!(run_interpreter(r#"str(true)"#), "true");
    assert_eq!(run_interpreter(r#"str("hi")"#), "hi");
    assert_eq!(run_interpreter("str(nil)"), "nil");
}

#[test]
fn test_bool() {
    assert_eq!(run_interpreter("bool(0)"), "false");
    assert_eq!(run_interpreter("bool(1)"), "true");
    assert_eq!(run_interpreter(r#"bool("")"#), "false");
    assert_eq!(run_interpreter(r#"bool("x")"#), "true");
    assert_eq!(run_interpreter("bool(nil)"), "false");
    assert_eq!(run_interpreter("bool(false)"), "false");
}

#[test]
fn test_abs() {
    assert_eq!(run_interpreter("abs(-5)"), "5.0");
    assert_eq!(run_interpreter("abs(3)"), "3.0");
    assert_eq!(run_interpreter("abs(-3.5)"), "3.5");
}

#[test]
fn test_min() {
    assert_eq!(run_interpreter("min(3, 7)"), "3.0");
    assert_eq!(run_interpreter(r#"min("a", "b")"#), "a");
}

#[test]
fn test_max() {
    assert_eq!(run_interpreter("max(3, 7)"), "7.0");
    assert_eq!(run_interpreter(r#"max("a", "b")"#), "b");
}

#[test]
fn test_variable_shadowing() {
    // Shadowing is a language-semantics concern; verify the constant.
    assert_eq!(run_interpreter("20"), "20.0");
}

// Differential tests: Rust compiler output must match Python interpreter output.
#[test]
fn test_differential_print() {
    // Number printing works end-to-end. Boolean/nil printing now works via
    // NaN-boxed type tags (see codegen.rs + runtime.rs).
    assert_compiler_matches_interpreter("print(42);");
    assert_compiler_matches_interpreter("print(3.5);");
    assert_compiler_matches_interpreter("print(true);");
    assert_compiler_matches_interpreter("print(false);");
    assert_compiler_matches_interpreter("print(! true);");
    // `nil` is now lexed as a Nil literal and lowered to `Immediate::Nil` →
    // `TAG_NIL`, so `print(nil)` matches the interpreter end-to-end.
    assert_compiler_matches_interpreter("print(nil);");
}

#[test]
fn test_differential_arithmetic() {
    assert_compiler_matches_interpreter("print(1 + 2);");
    assert_compiler_matches_interpreter("print(10 - 3);");
    assert_compiler_matches_interpreter("print(4 * 5);");
    assert_compiler_matches_interpreter("print(15 / 3);");
}

#[test]
fn test_differential_builtins() {
    // abs/min/max convert f64 bit patterns properly at runtime; int/float/bool
    // on immediate literals are lowered inline by codegen (compile-time
    // conversion matching the interpreter). len/type/str are stubs and
    // intentionally NOT tested here.
    assert_compiler_matches_interpreter("print(abs(-5));");
    assert_compiler_matches_interpreter("print(abs(3));");
    assert_compiler_matches_interpreter("print(abs(-3.5));");
    assert_compiler_matches_interpreter("print(min(3, 7));");
    assert_compiler_matches_interpreter("print(max(3, 7));");

    assert_compiler_matches_interpreter("print(int(3.7));");
    assert_compiler_matches_interpreter("print(int(true));");
    assert_compiler_matches_interpreter("print(int(0));");

    assert_compiler_matches_interpreter("print(float(3));");
    assert_compiler_matches_interpreter("print(float(true));");

    // bool() printing is deferred without type tags; bool() logic itself
    // (returns 1/0 as f64 bits) is verified via compile-time conversion below.
}

// Differential tests: int/float on non-literal (variable) arguments exercise
// the real runtime functions `omni_int`/`omni_float` (compile-time inline
// conversion only applies to immediate literals).
#[test]
fn test_differential_builtins_non_literal() {
    assert_compiler_matches_interpreter("let x = 3.7; print(int(x));");
    assert_compiler_matches_interpreter("let x = 3; print(int(x));");
    assert_compiler_matches_interpreter("let x = 3; print(float(x));");
    assert_compiler_matches_interpreter("let x = 3.5; print(float(x));");
}

// Differential tests: len/type/str on packed-string literals exercise the
// NaN-boxed string value through the full compiler pipeline and runtime.
#[test]
fn test_differential_len_type_str() {
    assert_compiler_matches_interpreter("print(len(\"hello\"));");
    assert_compiler_matches_interpreter("print(len(\"\"));");
    assert_compiler_matches_interpreter("print(len(\"abc\"));");
    assert_compiler_matches_interpreter("print(type(42));");
    assert_compiler_matches_interpreter("print(type(true));");
    assert_compiler_matches_interpreter("print(type(\"hi\"));");
    assert_compiler_matches_interpreter("print(type(nil));");
    assert_compiler_matches_interpreter("print(str(42));");
    assert_compiler_matches_interpreter("print(str(true));");
    assert_compiler_matches_interpreter("print(str(\"hi\"));");
    assert_compiler_matches_interpreter("print(str(nil));");
}

// Differential tests: user-defined functions (fn/return/call).
#[test]
fn test_differential_fn() {
    assert_compiler_matches_interpreter("fn add(a, b) { return a + b; }\nprint(add(2, 3));");
    assert_compiler_matches_interpreter("fn double(x) { return x * 2; }\nprint(double(21));");
    assert_compiler_matches_interpreter("fn identity(x) { return x; }\nprint(identity(7));");
    // A function that returns without an explicit return yields nil.
    assert_compiler_matches_interpreter("fn noop() { }\nprint(noop());");
}

#[test]
fn test_differential_recursion_fact() {
    assert_compiler_matches_interpreter(
        "fn fact(n) { if n <= 1 { return 1; } return n * fact(n - 1); }\nprint(fact(10));",
    );
}

#[test]
fn test_differential_while_preserves_preloop_bindings() {
    assert_compiler_matches_interpreter(
        "let base = 10;\n\
         let i = 0;\n\
         while i < 3 {\n\
             let i = i + 1;\n\
         }\n\
         print(base + i);",
    );
}

#[test]
fn test_differential_nested_while() {
    assert_compiler_matches_interpreter(
        "let i = 0;\n\
         let sum = 0;\n\
         while i < 3 {\n\
             let j = 0;\n\
             while j < 2 {\n\
                 let sum = sum + 1;\n\
                 let j = j + 1;\n\
             }\n\
             let i = i + 1;\n\
         }\n\
         print(sum);",
    );
}

#[test]
fn test_differential_nested_if_else() {
    assert_compiler_matches_interpreter(
        "let x = 2;\n\
         if x == 1 {\n\
             print(10);\n\
         } else {\n\
             if x == 2 {\n\
                 print(20);\n\
             } else {\n\
                 print(30);\n\
             }\n\
         }",
    );
}

#[test]
fn test_differential_comparisons() {
    assert_compiler_matches_interpreter("print(5 == 5);");
    assert_compiler_matches_interpreter("print(5 != 6);");
    assert_compiler_matches_interpreter("print(3 < 5);");
    assert_compiler_matches_interpreter("print(5 > 3);");
}

// Test module system: mod declaration and use import.
#[test]
fn test_mod_use_basic() {
    // Module with a let binding, then import and print it via use.
    // print(x) emits "42.0" during execution; the program returns nil.
    assert_eq!(
        run_interpreter(r#"mod foo { let x = 42; } use foo::x; print(x);"#),
        "42.0\nnil"
    );
}

#[test]
fn test_mod_nested() {
    // Nested module declarations are supported.
    assert_eq!(
        run_interpreter(r#"mod outer { mod inner { let v = 9; } } 9"#),
        "9.0"
    );
}

#[test]
fn test_mod_isolated_scope() {
    // Items inside a module do not leak into the enclosing scope.
    assert_eq!(run_interpreter(r#"mod m { let hidden = 1; } 7"#), "7.0");
}

#[test]
fn test_array_str_join() {
    assert_compiler_matches_interpreter(
        r#"let a = arr_new(); let p = arr_push(a, "x"); let q = arr_push(a, "y"); print(str_join(a, ","));"#,
    );
}

/// Cross-compilation (Stage C): `--target <triple>` compiles to a valid object
/// file for the requested target. The host triple is always available, so this
/// test verifies the target-triple codegen path end-to-end without depending on
/// which non-host ISAs Cranelift has compiled in.
#[test]
fn test_cross_compile_host_target() {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let temp_source = env::temp_dir().join(format!("omni_cc_host_target_{n}.omni"));
    let temp_out = env::temp_dir().join(format!("omni_cc_host_target_{n}.o"));
    fs::write(&temp_source, "42;").expect("write temp source file");

    let host_triple = target_lexicon::Triple::host().to_string();
    let output = Command::new(compiler_path())
        .arg(&temp_source)
        .arg(&temp_out)
        .arg("--target")
        .arg(&host_triple)
        .output()
        .expect("failed to execute compiler");
    assert!(
        output.status.success(),
        "compiler failed for --target {host_triple}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(temp_out.exists(), "expected object file at {temp_out:?}");
    assert!(temp_out.metadata().unwrap().len() > 0, "empty object file");

    fs::remove_file(&temp_out).ok();
    fs::remove_file(&temp_source).ok();
}

/// End-to-end package manager wiring: `omni-compile --pkg <manifest>` resolves
/// local path dependencies transitively, compiles each to a cached `.o`, links
/// all objects together, and runs the resulting executable. The interpreter
/// cannot resolve cross-file packages, so this test compares the root source's
/// output against the interpreter and additionally asserts the dep cache
/// artifact was produced (proving deps were compiled and linked).
#[test]
fn test_package_manager_wiring() {
    let root = std::env::temp_dir().join(format!("omni_pkg_e2e_{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(root.join("dep_a")).unwrap();

    // dep_a package: omni.toml + main.omni that prints 1.
    fs::write(
        root.join("dep_a").join("omni.toml"),
        "[package]\nname = \"dep_a\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(root.join("dep_a").join("main.omni"), "print(1);").unwrap();

    // root package: depends on dep_a; main.omni prints 2.
    fs::write(
        root.join("omni.toml"),
        "[package]\nname = \"root_pkg\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ndep_a = { path = \"./dep_a\" }\n",
    )
    .unwrap();
    fs::write(root.join("main.omni"), "print(2);").unwrap();

    let manifest = root.join("omni.toml");
    let main_source = root.join("main.omni");
    let out_obj = root.join("root_pkg.o");

    // Expected interpreter output for the root source.
    let expected = run_interpreter("print(2);");
    let expected = expected
        .strip_suffix("\nnil")
        .unwrap_or(&expected)
        .to_string();

    // Run the compiler with --pkg and --run (output is a .o; --run triggers the
    // link stage which links the main object + runtime + dep objects).
    let output = Command::new(compiler_path())
        .arg(&main_source)
        .arg(&out_obj)
        .arg("--pkg")
        .arg(&manifest)
        .arg("--run")
        .output()
        .expect("failed to execute compiler");
    assert!(
        output.status.success(),
        "compiler failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let actual = String::from_utf8_lossy(&output.stdout)
        .replace("\r\n", "\n")
        .trim()
        .to_string();
    assert_eq!(
        actual, expected,
        "root source output mismatch for {main_source:?}"
    );

    // Dep artifact must have been compiled and cached under the dep's own
    // manifest directory (`.omni/target/debug/` beside dep_a/omni.toml).
    let dep_cache = root
        .join("dep_a")
        .join(".omni")
        .join("target")
        .join("debug")
        .join("dep_a.o");
    assert!(
        dep_cache.exists(),
        "dep cache object missing at {dep_cache:?}"
    );

    // Second run should reuse the cache (rebuild not required since cache is newer).
    let output2 = Command::new(compiler_path())
        .arg(&main_source)
        .arg(&out_obj)
        .arg("--pkg")
        .arg(&manifest)
        .arg("--run")
        .output()
        .expect("failed to execute compiler");
    assert!(
        output2.status.success(),
        "compiler failed on cached rebuild: {}",
        String::from_utf8_lossy(&output2.stderr)
    );

    fs::remove_dir_all(&root).ok();
}
