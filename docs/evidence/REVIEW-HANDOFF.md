# Human Independent-Reproduction Handoff (DBS-REQ-005, full independence)

Purpose: allow a human reviewer (or any third party) with no involvement in the
authoring sessions to reproduce the Stage C bootstrap evidence from a clean
checkout and compare against recorded hashes. Filling this in upgrades
DBS-REQ-005 from execution-level independence (separate agent, same model
family — `docs/evidence/stage-c-independent-review.md`) to full independence.

## Prerequisites

- Git, Rust toolchain pinned by the repo lockfile (`rustc`/`cargo`; evidence was
  produced with 1.101.0 — any recent stable MSVC toolchain on Windows x86_64
  is acceptable, record yours).
- ~20 minutes wall time (three self-parses dominate), ~2 GB free disk for build artifacts.
- No network needed beyond the initial clone and Cargo dependency fetch.

## Procedure (clean checkout)

```powershell
git clone https://github.com/shreyashjagtap157/Omni.git omni-review
cd omni-review
git checkout cd94ecb   # or a later main commit; record the exact SHA you test

powershell -ExecutionPolicy Bypass -File scripts/bootstrap_chain_verify.ps1
powershell -ExecutionPolicy Bypass -File scripts/bootstrap_corpus_diff.ps1

cd src/compiler
cargo test --lib
```

`bootstrap_chain_verify.ps1` builds Stage 0 itself (`cargo build`), compiles
Stage 1 from `src/bootstrap/omni_stage1.omni`, then runs the full
Stage 1 → 2 → 3 self-parse chain and compares hashes. Do not reuse any
pre-existing `target/` directory from another checkout.

## Expected results (at commit `cd94ecb`)

| Check | Expected |
|---|---|
| `ir1 == ir2 == ir3` | SHA256 `1406821A0D9AF6C6EED6233C328DA90B547372C8A68CF2439240C3B33E884A87`, 31,422 bytes each |
| `s2.o == s3.o` (post-DBS-REQ-007 payload) | SHA256 `9EA760136D028D9054823E6B604F880188228F30D161DC6528DA6F2F43E0EFEE` |
| Final chain line | `PASS: Stage 1/2/3 self-parse IR and Stage2/3 object payloads are bit-identical.` |
| Corpus diff | `RESULT: 8 identical, 0 differ` |
| `cargo test --lib` | `42 passed; 0 failed` |

Notes: linked `.exe` hashes may differ between runs (PE timestamps/debug GUIDs);
only IR text and object payloads are claimed bit-identical. Pre-fix object hash
`7B0E6BDC…` applied at `b9490b5` and earlier — do not compare against it at
`cd94ecb` or later.

## Report template (return with your identity/affiliation)

```
Reviewer: <name / handle, independence statement>
Date: <date>
Commit tested: <full SHA>
Environment: <OS, CPU, rustc --version, cargo --version>
Chain: PASS/FAIL (observed hashes pasted)
Corpus: PASS/FAIL (RESULT line pasted)
Lib tests: N passed / M failed
Deviations or errors: <verbatim, or "none">
```
