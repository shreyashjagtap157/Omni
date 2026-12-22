# Reproducible Builds — Omni

**Version:** 1.0.0  
**Status:** Draft  
**Applies to:** `src/compiler` (Rust native compiler), `src/interpret.py` (reference interpreter)

## Goal

Deterministic builds: given identical source code and toolchain versions, every build of the Omni compiler and interpreter must produce bit-identical artifacts (object files, binaries) across machines and build invocations.

## Toolchain Pinning

| Component | Pinning Strategy | Where Declared |
|-----------|------------------|----------------|
| Rust toolchain | Stable toolchain via `rustup`, resolved in CI at build time | `.github/workflows/ci.yml` |
| Cranelift crates | Exact versions in `Cargo.lock` | `src/compiler/Cargo.lock` |
| Python interpreter | 3.10+ (realized via system interpreter) | Pre-flight setup |

### Actionable requirements

1. Commit `Cargo.lock` to the repository (already present in `src/compiler` — verify before each release).
2. CI pins to `stable` and installs `rustfmt`/`clippy` components on every run (see `.github/workflows/ci.yml`).
3. Release builds must specify an exact toolchain version (e.g. `rustup install 1.85.0 && rustup override set 1.85.0`) rather than floating `stable`.

## Determinism Controls

### Source ordering
- All file iteration in the compiler (`package.rs`, `parser.rs`, `codegen.rs`) must sort directory listings and module lists deterministically before processing. No reliance on filesystem entry order.
- Temporary files use unique names (pid + counter) to avoid collisions but must not embed timestamps or random values that differ between runs.

### Output bytes
- Object files emitted by Cranelift (`codegen.rs`) must not embed build timestamps, file paths, or absolute directory strings.
- DWARF debug sections reference source paths relative to the project root where possible.
- The MIR optimizer (`mir.rs::optimize`) runs its fixpoint passes (constant folding, copy propagation, CSE, DCE) in a fixed order with bounded iteration counts to guarantee identical IR regardless of host.

### MIR optimizations
Optimization passes run to fixpoint in the order:
1. Constant folding
2. Copy propagation
3. Common subexpression elimination
4. Dead code elimination

This order is fixed and must not change without re-verifying determinism.

## Build Verification

Each CI run must verify build determinism by:

1. Building the compiler twice on the same commit (clean checkout each time).
2. Hashing emitted object files / artifacts from both builds.
3. Comparing hashes — any mismatch fails the job.

CI does **not** yet perform double-build comparisons. This is tracked as a Phase 1 reproducibility milestone.

## SBOM and Signing (future)

Per goal document §8 implementation integrity:
- Software Bill of Materials (SBOM) generation via `cargo-deny` / `cargo-audit` (planned, not yet wired).
- Artifact signing with project key (pre-release; owner decision required).

License selection (MIT, pending confirmation per §4 of goal document) is owner-reserved and not assumed approved.
