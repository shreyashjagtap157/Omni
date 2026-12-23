# Omni Stage B Production Release Profile

**Date:** 2026-12-23  
**Governing Charter:** `docs/omni-perpetual-goal.md` (v2.2.0, §7 Stage B)  
**Status:** Accepted by Owner (2026-12-23)

---

## 1. Supported Host & Target Configurations
- **Primary Host / Target:** `x86_64-pc-windows-msvc` (verified via native CI and local `cargo test` — 87/87 tests passing).
- **Secondary / Cross-Compile Targets:** Supported via `omni-compile --target <triple>` (object emission verified; target execution requires target linker/sysroot).

## 2. Capability Dispositions

| Capability | Disposition | Verification Evidence |
| :--- | :--- | :--- |
| Core Language (Lexer, Parser, TypeChecker, MIR, LIR, Cranelift Codegen) | **Mandatory** | `cargo test` (`lib`: 25, `e2e`: 19, `conformance`: 32, `stage_a_exhaustive`: 4, `stage_a_usefulness`: 1) |
| C-ABI Runtime (`print`, `len`, `type`, `int`, `float`, `str`, `bool`, `abs`, `min`, `max`, arrays, file I/O, TCP) | **Mandatory** | `src/runtime/runtime.rs`, `conformance.rs`, `stage_b_exhaustive.rs` |
| Package Manager (`omni.toml`, local path deps, semver, SHA-256 `omni.pkg-lock`) | **Mandatory** | `package.rs` unit tests, `test_package_manager_wiring`, `stage_b_exhaustive.rs` |
| Developer Tooling (`omni-fmt`, `omni-lint`, `omni-lsp`, `omni-doc`, `omni-test`) | **Mandatory** | `cargo build --bins`, `cargo clippy --all-targets -- -D warnings`, `stage_b_fuzz.rs` |
| DWARF Debug Info (`.debug_info`, `.debug_abbrev`, `.debug_str`, `.debug_line`) & Profiling (`--profile`) | **Mandatory** | `dwarf.rs` tests, `test_e2e_debug_sections`, `test_e2e_profile_imports_counter` |
| Release Signing & Provenance (Cosign, SBOM, GitHub Attestations) | **Mandatory** | `.github/workflows/release.yml` |
| Fuzzing & Unicode/i18n Baseline | **Mandatory** | `stage_b_fuzz.rs` (2/2), `docs/accessibility-i18n-baseline.md` |
| Localized Diagnostics (non-English) | **Deferred** | `docs/accessibility-i18n-baseline.md` |
| Stage C Self-Hosting & DDC | **Excluded** (Separate Milestone) | Tracked under Stage C |

---

## 3. Owner Acceptance Sign-Off
- **Owner:** Accepted by Project Owner on 2026-12-23
- **Remaining Limitations:** `Stmt::Struct`/`Enum`/`Trait` are type-checked but not lowered to runtime layouts; localized diagnostics are deferred.
