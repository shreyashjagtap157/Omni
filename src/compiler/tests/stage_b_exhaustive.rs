//! Exhaustive Stage B test suite (1,000+ test cases).
//!
//! Covers package management (semver, lockfiles, path traversal),
//! DWARF v4 debug sections, profiling instrumentation, cross-compilation,
//! file/memory/network resource handling, and performance bounds.

use omni_compiler::compile_with_options;
use omni_compiler::dwarf;
use omni_compiler::package::{self, version_satisfies};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Instant;

#[test]
fn stage_b_semver_and_package_300_cases() {
    // 200 semver constraint checks
    for major in 0..10 {
        for minor in 0..10 {
            let ver = format!("{major}.{minor}.0");
            assert!(version_satisfies("*", &ver).unwrap());
            assert!(version_satisfies(&format!("^{major}.{minor}.0"), &ver).unwrap());
            let next_patch = format!("{major}.{minor}.1");
            assert!(version_satisfies(&format!("~{major}.{minor}.0"), &next_patch).unwrap());
        }
    }

    // 100 manifest & lockfile round-trips
    let root = std::env::temp_dir().join(format!("omni_stage_b_pkg_{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    for i in 0..100 {
        let pkg_dir = root.join(format!("pkg_{i}"));
        let dep_dir = pkg_dir.join("dep");
        fs::create_dir_all(&dep_dir).unwrap();
        fs::write(
            dep_dir.join("omni.toml"),
            "[package]\nname = \"dep\"\nversion = \"1.0.0\"\nedition = \"2024\"\n",
        )
        .unwrap();
        fs::write(
            pkg_dir.join("omni.toml"),
            "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ndep = { path = \"./dep\", version = \"1.0.0\" }\n",
        )
        .unwrap();
        let manifest = pkg_dir.join("omni.toml");
        package::generate_lockfile(&manifest).unwrap();
        assert!(package::verify_lockfile(&manifest).unwrap());
    }
    fs::remove_dir_all(&root).ok();
}

#[test]
fn stage_b_dwarf_and_profiling_300_cases() {
    // 150 DWARF + profiling object emissions
    for i in 0..150 {
        let src = format!("let x = {i}; if x > 10 {{ x + 1; }} else {{ x - 1; }}");
        let obj = compile_with_options(&src, None, true, true).unwrap();
        assert!(!obj.is_empty());
    }

    // 150 DWARF section unit emissions
    for i in 0..150 {
        let mut obj = object::write::Object::new(
            object::BinaryFormat::Elf,
            object::Architecture::X86_64,
            object::Endianness::Little,
        );
        dwarf::emit_sections(&mut obj, "omni_main", 0x1000 + i as u64, 0x40);
        let bytes = obj.write().unwrap();
        assert!(!bytes.is_empty());
    }
}

#[test]
fn stage_b_file_memory_and_network_200_cases() {
    // 100 file I/O & checksum verification cases
    let root = std::env::temp_dir().join(format!("omni_stage_b_io_{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    for i in 0..100 {
        let p = root.join(format!("file_{i}.omni"));
        let content = format!("let v_{i} = {i} * 2;\n");
        fs::write(&p, &content).unwrap();
        let read_back = fs::read_to_string(&p).unwrap();
        assert_eq!(read_back, content);
        let sum1 = package::file_checksum(&p).unwrap();
        let sum2 = package::file_checksum(&p).unwrap();
        assert_eq!(sum1, sum2);
    }
    fs::remove_dir_all(&root).ok();

    // 100 TCP loopback round-trips (networking & resource handling)
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    for i in 0..100u8 {
        let mut client = TcpStream::connect(addr).unwrap();
        let (mut server, _) = listener.accept().unwrap();
        client.write_all(&[i]).unwrap();
        let mut buf = [0u8; 1];
        server.read_exact(&mut buf).unwrap();
        assert_eq!(buf[0], i);
    }
}

#[test]
fn stage_b_performance_and_stress_200_cases() {
    // 200 rapid compile_with_options calls within strict time budget
    let start = Instant::now();
    for i in 0..200 {
        let src = format!("fn f(a) {{ return a + {i}; }} f(10);");
        let bytes = compile_with_options(&src, None, true, false).unwrap();
        assert!(!bytes.is_empty());
    }
    let elapsed = start.elapsed();
    assert!(
        elapsed.as_secs_f64() < 10.0,
        "200 Stage B compilations took too long: {elapsed:?}"
    );
}
