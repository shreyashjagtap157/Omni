# Omni Project Status

**Last Verified:** 2026-12-27
**Governing Charter:** [omni-perpetual-goal.md](omni-perpetual-goal.md) (v2.3.0)
**Detailed Audit:** [AUDIT-REPORT.md](AUDIT-REPORT.md)

## Milestone Status

- **Project Genesis:** Accepted (repository and governance baseline established).
- **Stage A (Working Core):** **Ready for owner acceptance** (core compiler, `src/interpret.py`, and `conformance.rs`/`e2e.rs`/`stage_a_exhaustive.rs`/`stage_a_usefulness.rs` pass — 1,044 total, 0 failed; interpreter supports `if`/`else`/`while`/`break`/`continue`, assignment, `<=`/`>=`; cross-block loop variables fixed via transitive codegen liveness with nested-while differential test; pre-loop bindings preserved and branch/loop values no longer leak across merges; undefined MIR register reads are now codegen errors instead of silent zeroes (DEC-2026-12-27-009); recursive `if`-return verified via recursion validation case; separate lexer/parser/compiler fuzz targets compile and run as a 20s-each Linux CI smoke job; remote CI run 52126362738 passed with 925k/642k/615k fuzz runs and no crashes; local `cargo-fuzz` on Windows MSVC not run; validation suite 8/8 PASS). All Stage A §7 criteria implemented and verified. See [stage-a-verification.md](evidence/stage-a-verification.md).
- **Stage B (Production Platform):** **Ready for owner acceptance** (owner acceptance pending per `docs/evidence/stage-b-release-record.md`; foundation/tooling implemented and `stage_b_exhaustive`/`stage_b_fuzz` pass; DWARF `.debug_info`/`.debug_abbrev`/`.debug_str`/`.debug_line` sections emitted and gimli round-trip verified; omni-fmt AST formatting covers all stmt/expr types with idempotency tests; omni-lsp `textDocument/formatting` JSON-RPC handler added (advertises `formattingProvider` in `initialize`, returns whole-document `TextEdit`); SBOM generated with 84 packages including licenses (`docs/evidence/stage-b-sbom.txt`); bit-identical reproducibility verified across two clean builds (SHA256 `795803319...C12E`); CI release run `v0.1.0-alpha` completed successfully — all 6 binaries built, packaged, checksums signed with Cosign, SBOM generated, build provenance attested. `Stmt::Struct`/`Enum`/`Trait` deferred from Stage B Mandatory profile. See [stage-b-release-profile.md](stage-b-release-profile.md) and [stage-b-release-record.md](evidence/stage-b-release-record.md).
- **License:** MIT (`LICENSE` at repository root; owner-confirmed).
- **Goal v2.3.0 Decisions:** §2.2 model choices (ownership/borrowing, threads and channels, result types, nominal typing with explicit inference) confirmed; §9.4 specification-defect paragraph retained in §9.4.
- **Stage C (Self-Hosting & Compiler Trust):** **In progress** (bootstrap chain verified 2027-01-01: `scripts/bootstrap_chain_verify.ps1` — Stage 1/2/3 self-parse IR all 31,422 bytes, SHA256 `1406821A…884A87`; Stage-2/Stage-3 object payloads bit-identical, SHA256 `7B0E6BDC…EEEB7B735`; s1-vs-s2 corpus differential 8/8 identical. See [stage-c-bootstrap-chain.md](evidence/stage-c-bootstrap-chain.md). Remaining for acceptance: owner decision on trust root/DDC (DEC-2026-12-27-007 Option C requires an owner-approved §6 change), independent review and reproduction, recovery demonstration, owner-recorded acceptance. Known limitation: Stage-1 AST-as-string build is O(n²) due to string-cloning runtime, so self-parse takes ~4.3 min on host.

## Immediate Next Actions

1. Commit the bootstrap-chain change set (Stage 1 escaping, `ir.rs`, `--ir` mode, deterministic codegen) with this evidence, so the chain result is tied to a citable commit.
2. Owner records Stage A and Stage B acceptance (both Ready for owner acceptance; Stage B sign-off pending in its release record).
3. Owner decides the Stage C trust root: approve the §6 change required by DEC-2026-12-27-007 Option C (no DDC), or fund Option A (independent DDC). No agent may self-grant this.
4. Independent reviewer re-runs `scripts/bootstrap_chain_verify.ps1` + `bootstrap_corpus_diff.ps1` and reviews Stage C semantics/security; recovery exercise per §6 criterion 8.
5. Owner records Stage C acceptance (or continued In-progress disposition) with remaining limitations.
