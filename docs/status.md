# Omni Project Status (Authoritative)

**Last Verified:** 2026-12-23  
**Governing Charter:** `docs/omni-perpetual-goal.md` (v2.2.0)  
**Detailed Audit:** `docs/AUDIT-REPORT.md`

---

## Milestone Status

- **Project Genesis:** **In Progress** — Governance, decision records, threat model, and TCB inventory exist; however, prior status claims were inconsistent with observed codebase state.
- **Stage A (Working Core):** **Partial** — Lexer, parser, scoped `TypeChecker`, MIR + optimizer, Cranelift object codegen, C-ABI runtime, and Python reference interpreter exist. However, `lir::lower()` output is discarded (`_lir`) in `compile_with_options()`, and 8 differential/usefulness tests (`conformance.rs` 7 failed, `stage_a_usefulness.rs` 1 failed) fail in this environment because `link.exe` is not on `PATH`.
- **Stage B (Production Platform):** **Incomplete / Not Accepted** — `omni-lsp` (`hover`, `definition`, `completion`, diagnostics), `omni-fmt`, `omni-lint` (unreachable + unused-variable lints), `omni-doc` (extracts `///` doc comments), `omni-test` (executes via `omni-compile --run` when available), `mir::verify`, DWARF sections, `release.yml`, `stage_b_fuzz.rs`, and runtime builtins (`omni_str_trim/contains/slice`, `omni_map_*`, `omni_dir_list`, `omni_proc_run`, `omni_env_get`, `omni_time_ms`) exist, but:
  - `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check` **pass**.
  - Link-dependent tests (`conformance.rs` 7 failed, `stage_a_usefulness.rs` 1 failed) still require `link.exe` on `PATH`.
  - Remaining Stage A/B work: full call-site/field-access enforcement in `TypeChecker`, deterministic memory management, AST-based `omni-fmt`, per-function DWARF `.debug_line`, `cargo-fuzz`, and SBOM/provenance in `release.yml`.
- **Stage C (Self-Hosting & Compiler Trust):** **Not Started** — No Omni-written compiler source, no Stage 1/2/3 bootstrap chain, and no Diverse Double-Compiling (DDC) verification.
