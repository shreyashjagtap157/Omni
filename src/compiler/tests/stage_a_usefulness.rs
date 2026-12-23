//! Usefulness tests for the Stage A Omni language:
//! compiles and executes a combined program in a single `omni-compile --run` invocation.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn compiler_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("target")
        .join("debug")
        .join("omni-compile.exe")
}

#[test]
fn test_usefulness_all_in_one() {
    let src = r#"
        fn square(x) { return x * x; }
        fn sum_of_squares(a, b) { return square(a) + square(b); }
        print(len("hello"));
        print(str(42));
        print(type("hi"));
        print(abs(-12));
        print(sum_of_squares(3, 4));
    "#;
    let src_path = env::temp_dir().join("omni_usefulness_combined.omni");
    let obj_path = env::temp_dir().join("omni_usefulness_combined.o");
    fs::write(&src_path, src).unwrap();

    let out = Command::new(compiler_path())
        .arg(&src_path)
        .arg(&obj_path)
        .arg("--run")
        .output()
        .expect("failed to run omni-compile");

    fs::remove_file(&src_path).ok();
    fs::remove_file(&obj_path).ok();

    assert!(
        out.status.success(),
        "compile/run failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let actual = String::from_utf8_lossy(&out.stdout)
        .replace("\r\n", "\n")
        .trim()
        .to_string();
    assert_eq!(actual, "5.0\n42.0\nstring\n12.0\n25.0");
}
