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

## Revision 2026-12-27 (Current Tree)

- **Full Suite Command:** `cargo test --jobs 2 -- --test-threads=1`
- **Result:** 28 unit + 37 conformance + 20 e2e + 950 exhaustive + 4 stage_a_exhaustive + 1 stage_a_usefulness + 4 stage_b_exhaustive + 2 stage_b_fuzz passed, 0 failed. Includes new `test_differential_while_preserves_preloop_bindings` and `test_e2e_undefined_register_is_codegen_error` (undefined MIR register rejection, DEC-2026-12-27-009).
- **Formatting / Lints:** `cargo fmt --check` clean; `cargo clippy --all-targets -- -D warnings` clean.
- **Validation Suite:** `PASS=8 FAIL=0 TIMEOUT=0 SKIP=0` (includes `01_08_branching` and `01_10_recursion`).
- **Cross-block loop variables:** fixed via transitive codegen liveness (DEC-2026-12-27-006); `test_differential_nested_while` passes.
- **Fuzz Targets:** separate `fuzz_lexer`, `fuzz_parser`, and `fuzz_compiler` targets added; verified compile via `cargo check --manifest-path src/compiler/fuzz/Cargo.toml --bins`.

## Remote CI Verification (2026-12-27)

- **Commit:** `dd1db62f4fdc38e553ce5087634ff13fd57a81330077723490a30ac44f7c5749` (`chore/repo-reorganization`)
- **GitHub Actions Run:** `52126362738` — **success** (`build-test` windows-latest 2m5s; `fuzz-smoke` ubuntu-latest 3m31s).
- **CI fix:** repository uses sha256 object format; checkout steps now set `GIT_DEFAULT_HASH: sha256` so `actions/checkout` does not create a sha1 repo and fail with `mismatched algorithms`.
- **Fuzz-smoke results (20s each, no crashes):**
  - `fuzz_lexer`: `Done 925751 runs in 21 second(s)`
  - `fuzz_parser`: `Done 641669 runs in 21 second(s)`
  - `fuzz_compiler`: `Done 614884 runs in 21 second(s)`

## Not Run / Open Gaps

- **Local `cargo-fuzz` on Windows MSVC:** not installed/run locally; verified in remote Linux CI `fuzz-smoke` above.
- **Owner-reserved decisions awaiting selection:** target assurance standard (`DEC-2026-12-27-008`) and trust-root option (`DEC-2026-12-27-007`).
