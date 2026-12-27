# Omni Project Status

**Last Verified:** 2026-12-27
**Governing Charter:** [omni-perpetual-goal.md](omni-perpetual-goal.md) (v2.3.0)
**Detailed Audit:** [AUDIT-REPORT.md](AUDIT-REPORT.md)

## Milestone Status

- **Project Genesis:** Accepted (repository and governance baseline established).
- **Stage A (Working Core):** **In progress** (core compiler, `src/interpret.py`, and `conformance.rs`/`e2e.rs`/`stage_a_exhaustive.rs`/`stage_a_usefulness.rs` pass; interpreter now supports `if`/`else`/`while`/`break`/`continue`, assignment, and `<=`/`>=`; cross-block loop variables fixed via transitive codegen liveness with nested-while differential test; pre-loop bindings preserved and branch/loop values no longer leak across merges; undefined MIR register reads are now codegen errors instead of silent zeroes (DEC-2026-12-27-009); recursive `if`-return verified via recursion validation case; separate lexer/parser/compiler fuzz targets compile and run as a 20s-each Linux CI smoke job; remote CI run 52126362738 passed with 925k/642k/615k fuzz runs and no crashes; local `cargo-fuzz` on Windows MSVC not run; validation suite 8/8 PASS). See [stage-a-verification.md](evidence/stage-a-verification.md).
- **Stage B (Production Platform):** **In progress** (foundation/tooling implemented and `stage_b_exhaustive`/`stage_b_fuzz` pass; DWARF `.debug_info`/`.debug_abbrev`/`.debug_str`/`.debug_line` sections emitted and gimli round-trip verified; omni-fmt AST formatting covers all stmt/expr types with idempotency tests; omni-lsp `textDocument/formatting` JSON-RPC handler added (advertises `formattingProvider` in `initialize`, returns whole-document `TextEdit`); SBOM generated with 84 packages including licenses (`docs/evidence/stage-b-sbom.txt`); bit-identical reproducibility verified across two clean builds (SHA256 `795803319...C12E`); CI release run `v0.1.0-alpha` completed successfully — all 6 binaries built, packaged, checksums signed with Cosign, SBOM generated, build provenance attested; pending formal Production Release Profile review and owner acceptance). See [stage-b-release-record.md](evidence/stage-b-release-record.md).
- **License:** MIT (`LICENSE` at repository root; owner-confirmed).
- **Goal v2.3.0 Decisions:** §2.2 model choices (ownership/borrowing, threads and channels, result types, nominal typing with explicit inference) confirmed; §9.4 specification-defect paragraph retained in §9.4.
- **Stage C (Self-Hosting & Compiler Trust):** **In progress** (bootstrap `src/bootstrap/omni_stage1.omni` replaced with a recursive lexer written in Omni that self-hosts on the Omni compiler; tokenizes source into TYPE\tVALUE\tLINE\tCOL IR with multi-char identifier/keyword/number/string/operator recognition; `str_concat`/`file_write` builtins added to type checker). Remaining: parser, codegen, DDC, bootstrap verification. See DEC-2026-12-27-007 (trust-root: Option C) and DEC-2026-12-27-008 (assurance: Option D).

## Immediate Next Actions

1. Restore MSVC Build Tools (`link.exe`) in the local environment and run `cargo test` + `cargo clippy` to obtain fresh local verification evidence.
2. Complete remaining Stage B gaps (full `omni-fmt` AST formatting, JSON-RPC parser in `omni-lsp`, DW_AT_stmt_list wiring to `.debug_line`, registry/remote package support).
3. Replace the `src/bootstrap/omni_stage1.omni` stub with a real Omni-in-Omni compiler before claiming Stage C progress.
