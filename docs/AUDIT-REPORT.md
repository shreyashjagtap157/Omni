# Omni Codebase Audit Report

**Audit Date:** 2026-12-23  
**Governing Specification:** `docs/omni-perpetual-goal.md` (v2.2.0)  
**Scope:** Full source, test, and tooling audit of `src/` and `.github/workflows/`, verified directly against source files and `cargo` tool output without trusting prior status documents.

---

## 1. Executive Summary

| Milestone | Goal Status | Actual Codebase Status | Key Gaps |
| :--- | :--- | :--- | :--- |
| **Project Genesis** | Required Gate | **In Progress** | Governance/decision/threat docs exist, but prior `docs/status.md` falsely claimed Stage B was Accepted with 0 clippy warnings. |
| **Stage A (Working Core)** | Prerequisite | **Partial** | Core pipeline compiles to object files, but `lir::lower()` is discarded (`_lir`), `main.rs` compiles source twice, and 8 link-dependent tests fail in this environment (`link.exe` not found). |
| **Stage B (Production Platform)** | Production Gate | **Incomplete** | `omni-doc` ignores `///` doc comments; `omni-test` only compiles without running tests; `cargo clippy` and `cargo fmt --check` both fail. |
| **Stage C (Self-Hosting & Trust)** | Self-Hosting Gate | **Not Started** | Zero Omni-written compiler source; no Stage 1/2/3 bootstrap chain; no DDC. |

---

## 2. Granular Component Audit

### 2.1 Compiler Front End & Pipeline (`src/compiler/src/lib.rs`, `main.rs`, `parser.rs`)
- **Pipeline (`lib.rs`, `main.rs`)**:
  - `compile_with_options()` runs `Lexer` -> `Parser` -> `TypeChecker` -> `MirBuilder` -> `mir::optimize` -> optional `profiling::instrument` -> `lir::lower` -> `Codegen::compile_module`.
  - **Gap:** `let _lir = lir::lower(&module)...` discards the LIR module; `Codegen` lowers directly from `MirModule`.
  - **Gap:** `main.rs` lexes, parses, typechecks, lowers to MIR, optimizes, and instruments `source`, and then calls `compile_to_object(&source, ...)` which repeats the entire pipeline a second time.
- **Tooling helpers (`lib.rs`)**:
  - `format_source()`: Brace-depth indentation formatter.
  - `lint_source()`: Runs `Lexer`, `Parser`, `TypeChecker`, and checks for unreachable statements after `return`/`break`/`continue`.

### 2.2 Middle End & Debug Info (`src/compiler/src/mir.rs`, `lir.rs`, `profiling.rs`, `dwarf.rs`)
- **LIR (`lir.rs`)**: Defines `LInst`, `LBlock`, `LModule`, and `lower()`, but is not consumed by `Codegen`.
- **Profiling (`profiling.rs`)**: `instrument()` inserts `Inst::Call` to `__omni_profile_block` with an FNV-1a 64-bit block ID hash at the start of each block.
- **DWARF (`dwarf.rs`)**: Hand-writes minimal `.debug_info`, `.debug_abbrev`, `.debug_str`, and `.debug_line` header sections for `omni_main`.

### 2.3 Back End & Runtime (`src/compiler/src/codegen.rs`, `src/runtime/runtime.rs`)
- **Codegen (`codegen.rs`)**: Uses `cranelift-object` 0.110 with NaN-boxing (`0x7FF0...` for bool/nil/4-char packed strings, `0x7FF1...` for heap arrays, `0x7FF2...` for heap strings).
- **Runtime (`src/runtime/runtime.rs`)**: Compiled on-the-fly by `omni-compile` via `rustc` when `--run` or `.exe` output is used. Implements `omni_print`, `omni_len`, `omni_type`, `omni_int`, `omni_float`, `omni_str`, `omni_bool`, `omni_abs`, `omni_min`, `omni_max`, `omni_str_concat`, `omni_arr_new`, `omni_arr_push`, `omni_arr_get`, `omni_file_write`, `omni_file_read`, `omni_tcp_connect`, `omni_tcp_send`, `omni_tcp_recv`, `__omni_profile_block`, and `omni_profile_dump`.

### 2.4 Package Manager (`src/compiler/src/package.rs`)
- Parses `omni.toml`, resolves local `path` dependencies transitively (rejects registry/simple deps), checks semver constraints, and generates/verifies SHA-256 `omni.pkg-lock` files.

### 2.5 Developer Tooling (`src/compiler/src/bin/`)
- `omni-fmt.rs`: CLI wrapper around `omni_compiler::format_source`.
- `omni-lint.rs`: CLI wrapper around `omni_compiler::lint_source`.
- `omni-lsp.rs`: JSON-RPC 2.0 over stdio supporting `initialize`, `textDocument/didOpen`, `textDocument/didChange`, `shutdown`, and `exit`, publishing `Lexer`/`Parser`/`TypeChecker` diagnostics.
- `omni-doc.rs`: **Incomplete** — doc comment claims it extracts `///` doc comments, but implementation only emits Markdown headings for `fn`, `struct`, `enum`, and `trait` signatures.
- `omni-test.rs`: **Incomplete** — only compiles `.omni` files via `omni_compiler::compile()` and checks `!bytes.is_empty()`; does not execute tests or assert runtime behavior.

### 2.6 Verification & CI Results (Observed 2026-12-23)
- `lib` unit tests: **25 passed, 0 failed**
- `e2e`: **19 passed, 0 failed**
- `stage_a_exhaustive`: **4 passed, 0 failed**
- `stage_b_exhaustive`: **4 passed, 0 failed**
- `stage_b_fuzz`: **2 passed, 0 failed**
- `conformance`: **25 passed, 7 failed** (`test_differential_arithmetic`, `test_differential_builtins`, `test_differential_builtins_non_literal`, `test_differential_fn`, `test_differential_len_type_str`, `test_differential_print`, `test_package_manager_wiring` — all failed with `error: linker 'link.exe' not found`)
- `stage_a_usefulness`: **0 passed, 1 failed** (`test_usefulness_all_in_one` — failed with `error: linker 'link.exe' not found`)
- `cargo clippy --all-targets -- -D warnings`: **FAILED** (`src/compiler/tests/exhaustive_1000.rs:908:196`: `0x1000 + 0` triggers `clippy::identity_op`)
- `cargo fmt -- --check`: **FAILED** (formatting diffs in `dwarf.rs`, `lib.rs`, `lir.rs`, `mir.rs`, `exhaustive_1000.rs`)

---

## 3. Repository & Branch Status
- **Branches:** Only `main` (`remotes/origin/main`) exists; no other branches to merge or delete.
- **File Organization:** Left intact because `Cargo.toml`, `.github/workflows/*.yml`, `src/compiler/src/main.rs`, and `src/compiler/tests/*.rs` reference the current `src/compiler`, `src/runtime`, `src/interpret.py`, and `examples/` paths.
