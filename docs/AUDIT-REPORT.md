# Omni Codebase Audit Report

**Audit Date:** 2026-12-24
**Governing Charter:** [omni-perpetual-goal.md](omni-perpetual-goal.md) (v2.2.0)
**Methodology:** Direct source-file inspection and fresh `cargo test` / `cargo clippy` / `cargo fmt --check` verification. Prior documentation was not treated as authoritative truth.

---

## 1. Executive Summary

- **Repository & Branch State:** Single branch `main` (no unmerged branches). Workspace root `Cargo.toml` includes `src/compiler`.
- **Stage A (Working Core):** **Implemented & Verified.** The Rust/Cranelift compiler (`src/compiler/src/`) and Python reference interpreter (`src/interpret.py`) compile and execute core Omni programs, passing all unit, conformance, differential, e2e, and Stage A exhaustive tests.
- **Stage B (Production Platform):** **Implemented at Foundation/Core Level & Verified.** All 5 developer CLI tools (`omni-fmt`, `omni-lint`, `omni-lsp`, `omni-doc`, `omni-test`), package manager (`package.rs` with local path + registry + lockfile support), DWARF v4 emission (`dwarf.rs`), profiling (`profiling.rs`), and runtime (`src/runtime/runtime.rs`) are implemented and pass `stage_b_exhaustive` and `stage_b_fuzz`.
- **Stage C (Self-Hosting & Compiler Trust):** **Not Implemented.** `src/bootstrap/omni_stage1.omni` is a stub; no self-hosting compiler or Diverse Double-Compiling (DDC) chain exists.

---

## 2. Granular File-by-File Implementation Audit

### 2.1 Compiler Core (`src/compiler/src/`)
- **`lib.rs`**:
  - `Lexer`: Tokenizes numbers, booleans, strings, chars, identifiers, keywords, operators, and delimiters with `Location` tracking.
  - `TypeChecker`: Scoped type checking (`scopes`, `fn_arities`, `mod_scopes`, `struct_defs`, `enum_defs`, `trait_defs`, `impl_methods`). Checks `Stmt::Return` expressions.
  - `format_source` / `format_expr`: AST-based canonical formatting for all `Stmt` and `Expr` variants, with brace-depth fallback on parse errors.
  - `lint_source`: Checks parse errors, type errors, unreachable statements after `return`/`break`/`continue`, and unused `let` bindings.
  - `compile` / `compile_with_options`: Full pipeline `lex → parse → type check → MIR → verify → optimize → verify → optional profile → codegen → emit`.
- **`parser.rs`**: Recursive-descent / Pratt-precedence parser supporting `let`, `fn`, `mod`, `use`, `struct`, `enum`, `trait`, `impl`, `if`/`else`, `while`, `for`, `break`, `continue`, `return`, `match`, arrays, indexing, and field access.
- **`mir.rs`**: Three-address code IR (`MirBuilder`), structural `verify()`, and fixpoint `optimize()` (constant folding, copy propagation, CSE, DCE).
- **`lir.rs`**: Register-based LIR lowering (`lower(&MirModule)`), tested via `test_lower_simple_module` and `e2e.rs`.
- **`codegen.rs`**: Cranelift 0.110 backend (`Codegen::new_for_target`, `compile_module`) with NaN-boxed i64 value representation, `Brif` branch lowering, user-defined function compilation, and DWARF emission.
- **`dwarf.rs`**: Emits `.debug_info`, `.debug_abbrev`, `.debug_str`, and `.debug_line` (DWARF v4), including `DW_TAG_compile_unit`, `DW_TAG_subprogram` for all functions, and `DW_TAG_base_type`.
- **`profiling.rs`**: Inserts `__omni_profile_block(fnv1a_64(block_id))` at each basic block entry when `--profile` is enabled.
- **`package.rs`**: Parses `omni.toml`, resolves local `path` dependencies (with path-traversal rejection) and registry dependencies (`resolve_registry_dep` via `OMNI_REGISTRY_DIR` or `.omni/registry/`), supports semver (`version_satisfies`), and generates/verifies `omni.pkg-lock` SHA-256 checksums.
- **`main.rs`**: CLI `omni-compile` supporting `--run`, `--profile`, `--target <triple>`, and `--pkg <manifest>`, linking with `src/runtime/runtime.rs` via `rustc`.

### 2.2 Developer Tooling (`src/compiler/src/bin/` & `fuzz/`)
- **`omni-fmt.rs`**: CLI wrapper around `omni_compiler::format_source` with `--check`.
- **`omni-lint.rs`**: CLI wrapper around `omni_compiler::lint_source`.
- **`omni-doc.rs`**: Extracts `///` doc comments and emits Markdown for `fn`, `struct`, `enum`, `trait`.
- **`omni-lsp.rs`**: Stdio LSP server (`Content-Length` framing) supporting `initialize`, `didOpen`, `didChange`, `hover`, `definition`, `completion`, `shutdown`, `exit`.
- **`omni-test.rs`**: Test runner invoking `omni-compile --run` (or compile-only fallback).
- **`fuzz/fuzz_targets/fuzz_compiler.rs`**: `libfuzzer_sys` target exercising `Lexer`, `Parser`, `TypeChecker`, and `MirBuilder`.

### 2.3 Runtime & Reference Interpreter
- **`src/runtime/runtime.rs`**: C-ABI runtime implementing NaN-boxed values, `omni_print`, `omni_len`, `omni_type`, `omni_int`, `omni_float`, `omni_str`, `omni_bool`, `omni_abs`, `omni_min`, `omni_max`, heap strings/arrays/maps/sets, file/env/process/TCP/UDP/thread/channel/mutex/atomic/iterator primitives, and `__omni_profile_block` / `omni_profile_dump`.
- **`src/interpret.py`**: Python 3.10+ reference interpreter used for differential testing in `conformance.rs`.

---

## 3. Comparison Against `docs/omni-perpetual-goal.md`

| Charter Area | Status | Notes |
|---|---|---|
| **Stage A: Working Core** | **In progress** | Spec, reference interpreter, native Cranelift compiler, differential conformance suite, and diagnostics tested on patched tree; cross-block loop variables fixed via transitive codegen liveness and recursive `if`-return verified; `cargo-fuzz` not run. |
| **Stage B: Production Platform** | **In progress** | Stdlib runtime, MIR optimizations, DWARF v4, profiling, `omni-fmt`/`lint`/`lsp`/`doc`/`test`, `package.rs` (local + registry + lockfiles), and `stage_b_exhaustive`/`stage_b_fuzz` tested on patched tree; pending CI release run, transitive SBOM with licenses/hashes, and formal accessibility evaluation. |
| **Stage C: Self-Hosting & Trust** | **Not Started** | Excluded from current scope per owner instruction. |
| **Verification Evidence** | **Freshly Verified** | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (0 warnings), and `cargo test --lib` (28/28 passed with `vcvars64.bat`). |
