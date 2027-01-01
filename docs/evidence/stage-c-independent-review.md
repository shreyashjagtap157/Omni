# Independent Review — Stage C Bootstrap Verification (DBS-REQ-005)

**Reviewer:** separate agent execution (session `ses_d301d7a01ffewDj3oOE0R6wMMa`), distinct from the authoring execution; no shared authorship of the change set.
**Independence limitation (disclosed):** same model family as the authoring agent — independence is execution-level, not vendor/model-level. No human reviewer has yet re-run the chain.
**Date:** 2027-01-01
**Checkout reviewed:** clean git worktree at `b9490b5` (created for this review, removed afterwards; `git status --short` empty before and after all runs; no tracked files modified by the reviewer).
**Environment:** Windows x86_64, rustc/cargo 1.101.0 — same host class as the primary evidence (not a second platform).

## Verdicts

| Item | Expected | Observed | Verdict |
|---|---|---|---|
| ir1 = ir2 = ir3 | SHA256 `1406821A…884A87`, 31,422 B each | all three identical, 31,422 B | **PASS** |
| s2.o = s3.o | SHA256 `7B0E6BDC…EEEB7B735` | both identical, 40,433 B | **PASS** |
| Corpus s1 vs s2 | 8/8 identical | `RESULT: 8 identical, 0 differ` | **PASS** |
| `cargo test --lib` | — | **FAILED** 41/42 in clean checkout (defect below) | **FAIL → fixed** |

Chain elapsed 14m33s (exit 0, final line `PASS: Stage 1/2/3 self-parse IR and Stage2/3 object payloads are bit-identical.`). Corpus elapsed 17.7 s.

## Defect found by review (fixed by author after report)

`ir::tests::test_debug_real_ir_parse` read `../../target/stage2_ir.txt`, a generated uncommitted artifact, and panicked in a clean checkout — fresh-clone `cargo test` was red out of the box. The primary evidence environment had the file from prior runs, masking this.

**Fix:** the test now skips cleanly when the artifact is absent. Verified 2027-01-01 in the main tree with `target/stage2_ir.txt` temporarily removed: `cargo test --lib` → **42 passed, 0 failed**; artifact restored afterwards.

## Scope notes

- This review reproduces §6 criteria 3/4 as scripted (bit-identity + corpus equivalence) and the recorded recovery starting point. It does not assess DDC (not performed; Option C trust assumption per DEC-2026-12-27-007 / goal patch 2.3.1), semantic/security design review beyond reproduction, or second-platform behavior.
- DBS-REQ-005 is closed as Passed on the basis of this execution-level independent reproduction, with the shared-model limitation recorded here and in `stage-c-bootstrap-chain.md`. A human or different-vendor reproduction remains stronger evidence if later claimed.

## Reproduction (reviewer procedure)

```powershell
git worktree add <temp>/review-wt b9490b5
cd <temp>/review-wt
powershell -ExecutionPolicy Bypass -File scripts/bootstrap_chain_verify.ps1
powershell -ExecutionPolicy Bypass -File scripts/bootstrap_corpus_diff.ps1
cd src/compiler && cargo test --lib   # after the fixture-skip fix: 42 passed
git worktree remove --force <temp>/review-wt
```
