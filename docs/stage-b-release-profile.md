# Omni Stage B Production Release Profile

**Date:** 2026-12-28
**Governing Charter:** `docs/omni-perpetual-goal.md` (v2.3.0, §7 Stage B)
**Status:** **Accepted** (owner sign-off 2027-01-01; aligned with `docs/status.md` and `docs/evidence/stage-b-release-record.md`)

---

## 1. Supported Host & Target Configurations

- **Primary Host / Target:** `x86_64-pc-windows-msvc` (verified via local `cargo test` — **1,044 passed, 0 failed**).
- **Secondary / Cross-Compile Targets:** `omni-compile --target <triple>` (evidence mode: **cross-compilation object emission only**; target execution is not verified).

---

## 2. Capability Dispositions

| Capability | Disposition | Verification Evidence / Open Gaps |
| :--- | :--- | :--- |
| Core Language (Lexer, Parser, TypeChecker, MIR, LIR, Cranelift Codegen) | **Mandatory** | `cargo test` (lib: 28, e2e: 19, conformance: 33, exhaustive_1000: 950, stage_a_exhaustive: 4, stage_a_usefulness: 1, stage_b_exhaustive: 4, stage_b_fuzz: 2); **Open:** `Stmt::Struct`/`Enum`/`Trait` parsed + formatted but **not lowered to runtime** — formally **Deferred** from Stage B profile (see note below); cross-block `while`/`for` fixed (DEC-2026-12-27-006, `test_differential_nested_while` passes); recursive `if`-return verified |
| C-ABI Runtime (`print`, `len`, `type`, `int`, `float`, `str`, `bool`, `abs`, `min`, `max`, arrays, file I/O, TCP) | **Mandatory** | `src/runtime/runtime.rs`, `conformance.rs`, `stage_b_exhaustive.rs` (4/4); all 10 builtins differential-verified against `src/interpret.py` |
| Package Manager (`omni.toml`, local path + registry deps, semver, SHA-256 `omni.pkg-lock`) | **Mandatory** | `package.rs` unit tests, `test_package_manager_wiring`, `stage_b_exhaustive.rs` |
| Developer Tooling (`omni-fmt`, `omni-lint`, `omni-lsp`, `omni-doc`, `omni-test`) | **Mandatory** | `omni-doc` (1/1), `omni-lsp` (2/2), `cargo clippy --all-targets -- -D warnings` (0 warnings); formal dispositions for static analysis, profiling, migration recorded |
| DWARF Debug Info (`.debug_info`, `.debug_abbrev`, `.debug_str`, `.debug_line`) & Profiling (`--profile`) | **Mandatory** | `dwarf.rs` tests, `test_e2e_debug_sections`, `test_e2e_profile_imports_counter`, gimli round-trip verified |
| Release Signing & Provenance (Cosign, SBOM, GitHub Attestations) | **Mandatory** | `.github/workflows/release.yml` configured; CI release run `v0.1.0-alpha` completed (GitHub Actions run 52138125036) — all 6 binaries built, packaged, checksums signed with Cosign, SBOM generated, build provenance attested; `docs/evidence/stage-b-sbom.txt` regenerated with licenses via `cargo tree --format "{p} {l}"` |
| Fuzzing & Unicode/i18n Baseline | **Mandatory** | `stage_b_fuzz.rs` (2/2 Rust harness); `cargo-fuzz` **not run locally** on Windows MSVC (verified in remote Linux CI `fuzz-smoke`: 925k/642k/615k runs, no crashes); formal accessibility evaluation recorded in `docs/accessibility-i18n-baseline.md` |
| Localized Diagnostics (non-English) | **Deferred** | `docs/accessibility-i18n-baseline.md`; all compiler diagnostics in English |
| Stage C Self-Hosting & DDC | **Excluded** (Separate Milestone) | Tracked under Stage C |

**Deferred from Stage B:** `Stmt::Struct` / `Stmt::Enum` / `Stmt::Trait` are parsed, formatted, and type-checked but not lowered to MIR/Cranelift runtime. They are explicitly Deferred from the Stage B Mandatory profile and will be addressed in a future release. No program in the conformance or validation suite requires them.

---

## 3. Owner Acceptance Sign-Off

- **Owner:** **Accepted 2027-01-01** (owner sign-off recorded in `docs/status.md`).

---

## 4. Evidence Index

| Evidence | Location | Status |
|----------|----------|--------|
| Full test suite (1,044 passed, 0 failed) | `cargo test --jobs 2 -- --test-threads=1` | Passed |
| `cargo fmt --check` | clean | Passed |
| `cargo clippy --all-targets -- -D warnings` | clean (0 warnings) | Passed |
| Differential tests (7) vs Python interpreter | `tests/conformance.rs` | Passed |
| DWARF gimli round-trip | `tests/e2e.rs` | Passed |
| SBOM with licenses | `docs/evidence/stage-b-sbom.txt` | Generated |
| Threat model | `docs/threat-model.md` | Exists |
| TCB inventory | `docs/tcb-inventory.md` | Preliminary |
| Accessibility/i18n baseline | `docs/accessibility-i18n-baseline.md` | Exists |
| Fuzz smoke (remote CI) | GitHub Actions run 52126362738 | 925k/642k/615k runs, no crashes |
| CI release v0.1.0-alpha | GitHub Actions run 52138125036 | All 6 binaries, Cosign signed, SBOM, provenance |
