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
- **Commit SHA:** `00998809deccf66b6886d748322a8f029923fbde45fb4a6f06d41214cfc30c68` (clean commit; `stage-a-run-0099880.txt` untracked)
- **Toolchain / Host:** `x86_64-pc-windows-msvc` with MSVC `vcvars64.bat`
- **Full Suite Command:** `cargo test --manifest-path src/compiler/Cargo.toml` — **1,044 passed, 0 failed**
- **Differential Command:** `cargo test --manifest-path src/compiler/Cargo.toml --test conformance differential`
- **Differential Output:** `7 passed; 0 failed; 0 ignored; 0 measured; 26 filtered out; finished in 6.37s` (`test_differential_comparisons`, `test_differential_builtins_non_literal`, `test_differential_arithmetic`, `test_differential_fn`, `test_differential_print`, `test_differential_builtins`, `test_differential_len_type_str`)
- **Defect Check (`01_10_recursion`):** `target\debug\omni-compile.exe tests/validation/01_core/01_10_recursion.omni target/rec_check.o --run` — **FAIL** (outputs `0.0` instead of `3628800.0`).
- **Scope & Limitations:** Covers 7 differential test groups on the primary host only; `01_10_recursion` fails on `0099880`, cross-block `while`/`for` is open, and a formal numeric conformance target for the Stage A subset is not yet defined.

## Not Run / Open Defects

- **`cargo-fuzz` (`src/compiler/fuzz/fuzz_targets/fuzz_compiler.rs`):** **Not run** (requires `libfuzzer-sys` / Linux; host is Windows MSVC).
- **Open Codegen Defects:** Cross-block `while`/`for` loop variables and recursive `if`-return in `codegen.rs` (`01_10_recursion` in `tests/validation/01_core/`).
