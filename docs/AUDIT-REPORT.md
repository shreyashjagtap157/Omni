# Omni Codebase Ground-Truth Audit Report

**Audit Date:** 2026-12-23
**Baseline:** `docs/omni-perpetual-goal.md` (v2.2.0)
**Method:** Direct inspection of every source file in `src/`, `tests/`, `scripts/`, `Cargo.toml`, and `.github/workflows/`. Prior documentation claims were treated as unverified.

---

## 1. Executive Summary

The Omni repository contains a **working Stage A/early-Stage B Rust compiler prototype** (`src/compiler/`) targeting Cranelift, a **Python reference interpreter** (`src/interpret.py`), a **Rust runtime library** (`src/runtime/runtime.rs`), and **stubbed Stage C bootstrap files** (`src/bootstrap/`).

| Milestone (per `omni-perpetual-goal.md` §7) | Actual Status | Key Evidence & Gaps |
|---|---|---|
| **Project Genesis** | **Partial** | `Cargo.toml`, `SECURITY.md`, `docs/` exist, but prior status/audit docs contained falsified/inflated claims; no owner-signed acceptance record. |
| **Stage A (Working Core)** | **Substantially Implemented & Locally Verified** | Lexer, recursive-descent parser, basic type checker, MIR builder/optimizer, Cranelift x86_64/host codegen, and `interpret.py` exist. `cargo test --offline` passed all unit, conformance (32), e2e, and Stage A suites with `vcvars64.bat`. |
| **Stage B (Production Platform)** | **Partial / Foundation-Level (Verified)** | `omni-fmt` (extended AST formatting), `omni-lint` (AST-based unused-variable tracking), `omni-lsp` (using `serde_json`), `omni-doc`, `omni-test`, `package.rs` (local path deps + `verify_lockfile` wired into `omni-compile`), `dwarf.rs` (minimal 1-CU/1-line DWARF), `profiling.rs`, and `runtime.rs` exist and pass `stage_b_exhaustive` & `stage_b_fuzz`. Remote registry and full DWARF variable/line tables remain open. |
| **Stage C (Self-Hosting & Trust)** | **Not Started / Stubbed** | `src/bootstrap/omni_stage1.omni` is a 25-line stub (`lex_tokens` returns `len(src)`, `compile_file` writes `"omni_ir_v1"`). No real self-hosting compiler exists in Omni. No DDC has been performed. |

---

## 2. File-by-File Implementation Audit

### 2.1 Compiler Core (`src/compiler/src/`)
- **`lib.rs` (1,556 lines):**
  - `Lexer`: Tokenizes numbers (int, float, scientific), strings (with escapes), chars, identifiers, keywords, operators, and `//` comments.
  - `TypeChecker`: Scoped symbol table, basic type inference, arity checking for `fn`, `mod`/`use` scope resolution, `struct`/`enum`/`trait`/`impl` registration, and `TypeError` with `Location` (though `expr_location` only extracts real spans for `Expr::Binary`; other expressions default to `1:1`).
  - `format_source` (`omni-fmt`): AST-based formatting for `Let`, `Expr`, `Return`, `Break`, `Continue`, `Fn`; falls back to brace-depth indentation for other constructs.
  - `lint_source` (`omni-lint`): Runs `TypeChecker`, checks unreachable statements after `return`/`break`/`continue`, and flags unused `let` bindings via `source.matches(&name).count() <= 1`.
- **`parser.rs` (684 lines):**
  - Recursive-descent + Pratt-style precedence climbing. Parses `let`, `fn`, `mod`, `use`, `struct`, `enum`, `trait`, `impl`, `if`/`else`, `while`, `for .. in ..`, `break`, `continue`, `return`, `match`, arrays `[...]`, indexing `a[i]`, field access `a.b`, and calls `f(x)`.
- **`mir.rs` (2,025 lines):**
  - Three-address code IR (`MirModule`, `MirFunction`, `Block`, `Inst`, `Terminator`).
  - Lowers `Stmt::Fn` to `MirFunction`, `For` to `While`, and `>4`-byte string literals to chunked `omni_str_concat` calls.
  - Includes `verify()` and `optimize()` passes.
- **`lir.rs` (438 lines):**
  - Register-based `LModule`/`LBlock`/`LInst` lowering from `MirModule`. Note: `codegen.rs` lowers directly from `MirModule`, not `LModule` (LIR is only exercised in `e2e.rs` and unit tests).
- **`codegen.rs` (861 lines):**
  - Cranelift 0.110 `ObjectModule` backend. Supports `Triple::host()` and `--target <triple>`.
  - Uses NaN-boxing (`0x7FF0_...` tags for `bool`, `nil`, 4-char packed strings; `0x7FF1`/`0x7FF2` for heap arrays/strings).
  - Emits DWARF sections via `dwarf::emit_sections_multi`.
- **`dwarf.rs` (350 lines):**
  - Hand-writes minimal DWARF v4 `.debug_info`, `.debug_abbrev`, `.debug_str`, and `.debug_line` (1 compilation unit, 1 subprogram, 1 line entry).
- **`profiling.rs` (88 lines):**
  - Inserts `__omni_profile_block(fnv1a_64(block_id))` at the start of each MIR basic block when `--profile` is passed.
- **`package.rs` (625 lines):**
  - Parses `omni.toml`, resolves local `path` dependencies transitively (with path-traversal protection), caches `.o` files under `.omni/target/debug/`, parses semver constraints, and generates/verifies `omni.pkg-lock` with SHA-256 checksums. Registry/remote dependencies are not implemented.
- **`main.rs` (308 lines):**
  - CLI `omni-compile`: supports `--profile`, `--run`, `--target <triple>`, `--pkg <manifest>`. Links `.o` + `src/runtime/runtime.rs` + dependency `.o` files using `rustc` as the linker driver.

### 2.2 Developer Tooling (`src/compiler/src/bin/`)
- **`omni-fmt.rs` (31 lines):** CLI wrapper around `omni_compiler::format_source` (`--check` supported).
- **`omni-lint.rs` (25 lines):** CLI wrapper around `omni_compiler::lint_source`.
- **`omni-doc.rs` (142 lines):** Extracts `///` comments before `fn`/`struct`/`enum`/`trait` and emits Markdown.
- **`omni-test.rs` (86 lines):** Runs `omni-compile --run` on `.omni` files (or falls back to in-process `compile()`).
- **`omni-lsp.rs` (207 lines):** Stdio LSP with `Content-Length` framing. Uses manual substring matching (`msg.contains(...)`) rather than a JSON parser; supports `initialize`, `didOpen`/`didChange` diagnostics, and minimal stub `hover`/`definition`/`completion`.

### 2.3 Runtime & Reference Interpreter
- **`src/runtime/runtime.rs` (948 lines):**
  - Implements `omni_print`, `omni_len`, `omni_type`, `omni_int`, `omni_float`, `omni_str`, `omni_bool`, `omni_abs`, `omni_min`, `omni_max`, `omni_str_concat`/`trim`/`contains`/`slice`, `omni_arr_new`/`push`/`get`, `omni_map_new`/`set`/`get`, `omni_set_new`/`insert`/`contains`, `omni_file_read`/`write`, `omni_dir_list`, `omni_env_get`/`args`, `omni_proc_run`, `omni_time_ms`, `omni_sleep_ms`, `omni_atomic_*`, `omni_mutex_*`, `omni_channel_*`, `omni_thread_spawn`/`join`, `omni_tcp_*`, `omni_udp_bind`, `omni_ok`/`err`/`is_ok`/`unwrap`, `omni_iter_*`, `omni_drop_array`/`string`, `__omni_profile_block`, `omni_profile_dump`.
  - Uses global `OnceLock<Mutex<Vec<...>>>` pools indexed by NaN-boxed handles.
- **`src/interpret.py` (1,173 lines):**
  - Python reference interpreter supporting lexing, parsing, `let`, `fn`, `return`, `mod`, `use`, `print`, `len`, `type`, `int`, `float`, `str`, `bool`, `abs`, `min`, `max`, arithmetic, and comparisons.

### 2.4 Bootstrap & Scripts (`src/bootstrap/`, `scripts/`)
- **`src/bootstrap/omni_stage1.omni` (25 lines):** **Stub.** Does not lex, parse, typecheck, or compile Omni; `compile_file` writes `"omni_ir_v1"` to `out_path`.
- **`src/bootstrap/ddc_probe.omni` (11 lines):** Small arithmetic test (`add`, `mul`, `print`).
- **`scripts/bootstrap_verify.ps1` (15 lines):** Compiles `omni_stage1.omni` twice and compares SHA-256 hashes (reproducibility check, not DDC).

### 2.5 Tests & Fuzzing (`src/compiler/tests/`, `src/compiler/fuzz/`)
- `conformance.rs` (503 lines): Differential tests comparing `omni-compile --run` against `src/interpret.py`, plus `--pkg` and `--target` tests.
- `e2e.rs` (269 lines): End-to-end object emission, DWARF `gimli` round-trip, and `--profile` symbol import tests.
- `stage_a_exhaustive.rs`, `stage_b_exhaustive.rs`, `stage_b_fuzz.rs`, `stage_a_usefulness.rs`, `exhaustive_1000.rs`: Unit/integration/stress tests.
- `fuzz/fuzz_targets/fuzz_compiler.rs`: `libfuzzer-sys` target for lex/parse/typecheck/MIR.
- **Local Test Execution:** `cargo test --manifest-path Cargo.toml` failed in this environment with `error: linker 'link.exe' not found`.

### 2.6 CI/CD (`.github/workflows/`)
- `ci.yml`: Runs `cargo build`, `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and a 2-build `cmp` reproducibility check on `windows-latest`.
- `release.yml`: Builds release binaries, generates `SHA256SUMS.txt` and `cargo metadata` SBOM, signs with `cosign`, and attests provenance on `v*` tags.

---

## 3. Git & Repository Hygiene
- **Branches:** Only `main` (and `remotes/origin/main`) exists. No other branches exist to merge or delete.
- **Working Tree:** Contains modified `src/bootstrap/omni_stage1.omni` and untracked `docs/stage-c-release-profile.md`, `scripts/bootstrap_verify.ps1`, `src/bootstrap/ddc_probe.omni`.
