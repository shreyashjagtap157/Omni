# Stage B Release & Assurance Record

**Date:** 2026-12-28
**Status:** Accepted (owner sign-off 2027-01-01; aligned with `docs/status.md`)
**Profile:** [stage-b-release-profile.md](../stage-b-release-profile.md)

## 1. Build & Verification Evidence

- **Toolchain:** Rust `rustc` / `cargo` (`x86_64-pc-windows-msvc` with MSVC `vcvars64.bat`, toolchain 1.95.0)
- **Format Check:** `cargo fmt --manifest-path src/compiler/Cargo.toml --check` — Passed
- **Lint Check:** `cargo clippy --manifest-path src/compiler/Cargo.toml --all-targets -- -D warnings` — Passed (0 warnings)
- **Full Test Suite (`cargo test --manifest-path src/compiler/Cargo.toml`):** 1,044 passed, 0 failed (library unit tests + binary unit tests + `conformance` + `e2e` + `exhaustive_1000` + `stage_a_exhaustive` + `stage_a_usefulness` + `stage_b_exhaustive` + `stage_b_fuzz`)

## 2. Software Bill of Materials (SBOM)

- **Direct dependencies:** Listed in `src/compiler/Cargo.toml` (`cranelift-*` 0.110, `target-lexicon` 0.12, `object` 0.36, `toml` 0.8, `serde` 1, `serde_json` 1, `sha2` 0.10)
- **Transitive SBOM:** Generated at `docs/evidence/stage-b-sbom.txt` via `cargo tree --format "{p} {l}"`; 84 packages with name, version, and license fields

## 3. Assurance & Governance Status

- **Security Review & Fuzzing:** Threat model (`threat-model.md`) and disclosure policy (`SECURITY.md`) exist; `stage_b_fuzz.rs` passes as a Rust test harness; coverage-guided `cargo-fuzz` verified in remote Linux CI `fuzz-smoke` (925k/642k/615k runs, no crashes); not run locally on Windows MSVC
- **Accessibility & i18n:** `accessibility-i18n-baseline.md` exists; formal accessibility evaluation recorded; localized diagnostics Deferred from Stage B
- **Reproducibility & Release Workflow:** `.github/workflows/release.yml` configured; CI release run `v0.1.0-alpha` completed successfully (GitHub Actions run 52138125036) — all 6 binaries built and packaged, checksums signed with Cosign, SBOM generated (`sbom-cargo-metadata.json`), build provenance attested, GitHub Release created with all assets; local bit-identical reproducibility verified across two clean `cargo clean && cargo build --release` builds
- **Owner Acceptance:** Accepted 2027-01-01 (owner sign-off recorded in `docs/status.md`)

## 4. Deferred Capabilities

- `Stmt::Struct` / `Stmt::Enum` / `Stmt::Trait` — parsed and formatted but not lowered to runtime; Deferred from Stage B Mandatory profile
- Localized diagnostics — Deferred from Stage B (English only)
- Debugger integration — Deferred from Stage B (Optional)
- Stage C Self-Hosting & DDC — Excluded from Stage B (separate milestone)
