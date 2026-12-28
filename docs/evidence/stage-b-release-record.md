# Stage B Release & Assurance Record (Draft)

**Date:** 2026-12-24
**Status:** In progress (not yet accepted; aligned with `docs/status.md`)
**Profile:** [stage-b-release-profile.md](../stage-b-release-profile.md)

## 1. Build & Verification Evidence

- **Toolchain:** Rust `rustc` / `cargo` (`x86_64-pc-windows-msvc` with MSVC `vcvars64.bat`)
- **Format Check:** `cargo fmt --manifest-path src/compiler/Cargo.toml --check` — Passed
- **Lint Check:** `cargo clippy --manifest-path src/compiler/Cargo.toml --all-targets -- -D warnings` — Passed (0 warnings)
- **Full Test Suite (`cargo test --manifest-path src/compiler/Cargo.toml`):** See live run totals in the accompanying verification output (library unit tests + binary unit tests + `conformance` + `e2e` + `exhaustive_1000` + `stage_a_exhaustive` + `stage_a_usefulness` + `stage_b_exhaustive` + `stage_b_fuzz`).

## 2. Software Bill of Materials (SBOM)

- **Direct dependencies:** Listed in `src/compiler/Cargo.toml` (`cranelift-*` 0.110, `target-lexicon` 0.12, `object` 0.36, `toml` 0.8, `serde` 1, `serde_json` 1, `sha2` 0.10).
- **Transitive SBOM:** Generated at `docs/evidence/stage-b-sbom.txt` via `cargo metadata --format-version 1`; 84 packages with name, version, and license fields.

## 3. Assurance & Governance Status

- **Security Review & Fuzzing:** Threat model ([threat-model.md](../threat-model.md)) and disclosure policy ([SECURITY.md](../../SECURITY.md)) exist; `stage_b_fuzz.rs` passes as a Rust test harness, but coverage-guided `cargo-fuzz` was **not run** (Windows MSVC host).
- **Accessibility & i18n:** [accessibility-i18n-baseline.md](../accessibility-i18n-baseline.md) exists; formal accessibility evaluation and owner-approved exception records are **not yet recorded**.
- **Reproducibility & Release Workflow:** `.github/workflows/release.yml` is configured; **bit-identical reproducibility verified locally** across two clean `cargo clean && cargo build --release` builds — identical SHA256 `795803319AA5413E6F8F066FB1722594118E658F0C1CFFB90DF8963BB272C12E` for `omni-compile.exe` output on `tests/validation/01_core/01_01_hello.omni`; **CI release run `v0.1.0-alpha` completed successfully** (GitHub Actions run 52138125036) — all 6 binaries built and packaged, checksums signed with Cosign, SBOM generated (`sbom-cargo-metadata.json`), build provenance attested, GitHub Release created with all assets.
- **Owner Acceptance:** **Pending** (Stage B is In progress).
