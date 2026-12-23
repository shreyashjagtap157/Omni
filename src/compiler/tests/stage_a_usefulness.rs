//! Usefulness tests for the Stage A Omni language:
//! compiles and executes real programs (iterative DP, math/modulo, strings, functions).

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn compiler_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("target")
        .join("debug")
        .join("omni-compile.exe")
}

fn run_omni(source: &str) -> String {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let src = env::temp_dir().join(format!("omni_usefulness_{n}.omni"));
    let obj = env::temp_dir().join(format!("omni_usefulness_{n}.o"));
    fs::write(&src, source).unwrap();

    let out = Command::new(compiler_path())
        .arg(&src)
        .arg(&obj)
        .arg("--run")
        .output()
        .expect("failed to run omni-compile");

    fs::remove_file(&src).ok();
    fs::remove_file(&obj).ok();

    assert!(
        out.status.success(),
        "compile/run failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .replace("\r\n", "\n")
        .trim()
        .to_string()
}

#[test]
fn test_usefulness_iterative_dp_fibonacci() {
    let src = r#"
        let a = 0;
        let b = 1;
        let i = 0;
        while i < 10 {
            let next = a + b;
            let a = b;
            let b = next;
            let i = i + 1;
        }
        print(a);
    "#;
    assert_eq!(run_omni(src), "55.0");
}

#[test]
fn test_usefulness_gcd_with_modulo() {
    let src = r#"
        let a = 48;
        let b = 18;
        while b != 0 {
            let t = b;
            let b = a % b;
            let a = t;
        }
        print(a);
    "#;
    assert_eq!(run_omni(src), "6.0");
}

#[test]
fn test_usefulness_strings_and_builtins() {
    let src = r#"
        print(len("hello"));
        print(str(42));
        print(type("hi"));
        print(abs(-12));
    "#;
    assert_eq!(run_omni(src), "5.0\n42.0\nstring\n12.0");
}

#[test]
fn test_usefulness_functions_composition() {
    let src = r#"
        fn square(x) { return x * x; }
        fn sum_of_squares(a, b) { return square(a) + square(b); }
        print(sum_of_squares(3, 4));
    "#;
    assert_eq!(run_omni(src), "25.0");
}

#[test]
fn test_usefulness_recursion_fib() {
    let src = r#"
        fn fib(n) {
            if n <= 1 { return n; }
            return fib(n - 1) + fib(n - 2);
        }
        print(fib(10));
    "#;
    assert_eq!(run_omni(src), "55.0");
}
