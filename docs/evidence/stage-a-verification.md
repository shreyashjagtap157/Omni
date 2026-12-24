# Stage A Verification Evidence Record (§8.1)

**Date:** 2026-12-24
**Environment:** Windows `x86_64-pc-windows-msvc` with MSVC `vcvars64.bat`

## Test Run Results

Command:
```
cargo test --manifest-path src/compiler/Cargo.toml --test conformance --test e2e --test stage_a_exhaustive --test stage_a_usefulness
```

| Suite | Passed | Failed | Scope |
|---|---|---|---|
| `conformance.rs` | 33 | 0 | Includes 7 differential tests (`test_differential_*`) comparing `src/interpret.py` vs native `omni-compile --run`, builtins, modules, cross-compile, package manager |
| `e2e.rs` | 19 | 0 | Object emission, DWARF round-trip (`gimli`), profiling imports, control flow |
| `stage_a_exhaustive.rs` | 4 | 0 | 1,000+ cases across lexer, parser, typechecker, MIR, codegen |
| `stage_a_usefulness.rs` | 1 | 0 | Combined multi-function & builtin execution |

## Differential Run (Primary Host Only)

- **Date:** 2026-12-24
- **Tested State:** Base commit `bfc213533e83373faed710a01bf7aee74f860bc0b6900444343fc46e0cc182f9` plus dirty-tree patch `docs/evidence/stage-a-dirty-diff.patch` (SHA-256: `11C0E8B12E019DD5DB6D2874422CE5DCF10F893092FB4E7B0268B21A3BD25B84`; file list in `docs/evidence/stage-a-dirty-status.txt`). **Provisional:** the differential result applies to base commit `bfc213533e83373faed710a01bf7aee74f860bc0b6900444343fc46e0cc182f9` plus this patch.
- **Toolchain / Host:** `x86_64-pc-windows-msvc` with MSVC `vcvars64.bat`
- **Command:** `cargo test --manifest-path src/compiler/Cargo.toml --test conformance differential`
- **Output:** `7 passed; 0 failed; 0 ignored; 0 measured; 26 filtered out; finished in 6.34s` (`test_differential_comparisons`, `test_differential_builtins_non_literal`, `test_differential_arithmetic`, `test_differential_fn`, `test_differential_print`, `test_differential_builtins`, `test_differential_len_type_str`)
- **Scope & Limitations:** Covers 7 differential test groups on the primary host only; does not cover cross-block `while`/`for` or recursive `if`-return, and a formal numeric conformance target for the Stage A subset is not yet defined.

## Not Run / Open Defects

- **`cargo-fuzz` (`src/compiler/fuzz/fuzz_targets/fuzz_compiler.rs`):** **Not run** (requires `libfuzzer-sys` / Linux; host is Windows MSVC).
- **Open Codegen Defects:** Cross-block `while`/`for` loop variables and recursive `if`-return in `codegen.rs` (`01_10_recursion` in `tests/validation/01_core/`).
