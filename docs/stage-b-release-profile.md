# Omni Stage B Production Release Profile (Draft)

**Date:** 2026-12-24
**Governing Charter:** `docs/omni-perpetual-goal.md` (v2.3.0, §7 Stage B)
**Status:** **In progress** (Draft; aligned with `docs/status.md` and `docs/evidence/stage-b-release-record.md`)

---

## 1. Supported Host & Target Configurations
- **Primary Host / Target:** `x86_64-pc-windows-msvc` (verified via local `cargo test` — **1,044 passed, 0 failed**).
- **Secondary / Cross-Compile Targets:** `omni-compile --target <triple>` (evidence mode: **cross-compilation object emission only**; target execution is not verified).

## 2. Capability Dispositions

| Capability | Disposition | Verification Evidence / Open Gaps |
| :--- | :--- | :--- |
| Core Language (Lexer, Parser, TypeChecker, MIR, LIR, Cranelift Codegen) | **Mandatory** | `cargo test` (`lib`: 28, `e2e`: 19, `conformance`: 33, `exhaustive_1000`: 950, `stage_a_exhaustive`: 4, `stage_a_usefulness`: 1); **Open:** `Stmt::Struct`/`Enum`/`Trait` not lowered to runtime; cross-block `while`/`for` & recursive `if`-return defects |
| C-ABI Runtime (`print`, `len`, `type`, `int`, `float`, `str`, `bool`, `abs`, `min`, `max`, arrays, file I/O, TCP) | **Mandatory** | `src/runtime/runtime.rs`, `conformance.rs`, `stage_b_exhaustive.rs` (4/4) |
| Package Manager (`omni.toml`, local path + registry deps, semver, SHA-256 `omni.pkg-lock`) | **Mandatory** | `package.rs` unit tests, `test_package_manager_wiring`, `stage_b_exhaustive.rs` |
| Developer Tooling (`omni-fmt`, `omni-lint`, `omni-lsp`, `omni-doc`, `omni-test`) | **Mandatory** | `omni-doc` (1/1), `omni-lsp` (2/2), `cargo clippy --all-targets -- -D warnings` (0 warnings); **Open:** formal dispositions for static analysis, profiling, migration |
| DWARF Debug Info (`.debug_info`, `.debug_abbrev`, `.debug_str`, `.debug_line`) & Profiling (`--profile`) | **Mandatory** | `dwarf.rs` tests, `test_e2e_debug_sections`, `test_e2e_profile_imports_counter` |
| Release Signing & Provenance (Cosign, SBOM, GitHub Attestations) | **Mandatory** | `.github/workflows/release.yml` configured (**no CI release run yet**); `docs/evidence/stage-b-sbom.txt` generated via `cargo tree --prefix none` (**lacks licenses/hashes**) |
| Fuzzing & Unicode/i18n Baseline | **Mandatory** | `stage_b_fuzz.rs` (2/2 Rust harness); **`cargo-fuzz` not run** (Windows MSVC); **Open:** formal accessibility evaluation & exception record |
| Localized Diagnostics (non-English) | **Deferred** | `docs/accessibility-i18n-baseline.md` |
| Stage C Self-Hosting & DDC | **Excluded** (Separate Milestone) | Tracked under Stage C |

---

## 3. Owner Acceptance Sign-Off
- **Owner:** **Pending** (Stage B remains In progress until open Mandatory gaps are resolved or formally dispositioned).
