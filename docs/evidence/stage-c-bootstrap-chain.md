# Stage C Bootstrap Chain Evidence

**Evidence ID:** EV-STAGEC-2027-01-01-001
**Date:** 2027-01-01
**Status:** Passed (chain criteria verified locally; Stage C milestone acceptance pending independent review and owner decision — see Limitations)
**Governing charter:** `docs/omni-perpetual-goal.v2.3.0.md` §6, §7 Stage C, §8.1

## Claim / requirements

- §6 criterion 3: Stage 2 and Stage 3 produce bit-identical artifacts for identical inputs/configuration.
- §6 criterion 4: the Omni-written compiler agrees with the Stage 0 compiler on a declared corpus.
- §3 reproducibility: identical normalized inputs produce bit-identical build payloads (object files). Linked executables are compared via their object payloads because PE linking embeds timestamps/debug GUIDs outside the compiler payload.

## Source revision

- Repository HEAD at verification: `0df9f10bca54d60bf12def25a4a0a7b4e6684174d0290fcc2b55b1e99069e15f`
- Verification ran against the change set subsequently committed as `9ff34a4` (Stage 1 transport escaping, `src/compiler/src/ir.rs`, `--ir` CLI mode, deterministic phi/block ordering in `mir.rs`/`codegen.rs`) on branch `feat/stagec-bootstrap-chain`. Follow-up fallback disposition: `8387992`.

## Toolchain / environment

- Host: Windows, x86_64-pc-windows-msvc (native execution on the development host)
- rustc/cargo 1.101.0 (2026-12-16/22)
- Cranelift 0.110 (pinned in `src/compiler/Cargo.toml`)

## Procedure

Canonical, reproducible procedure: `scripts/bootstrap_chain_verify.ps1`
(requires a built `target/debug/omni-compile.exe`; the script also builds Stage 0 unless `-SkipBuild` is given).

1. Regenerate `self.omni` from `src/bootstrap/omni_stage1.omni` with only the trailing driver reconfigured to relative paths (`self.omni` → `out_ir.txt`). Identical bytes are copied to `run1/`, `run2/`, `run3/`.
   - `self.omni` SHA256: `1FB61F25741FAC463E6D23D60807D12CE498F4309B1C1D5CBDC332DF986AD207` (30,530 bytes)
2. Stage 1: Stage 0 compiles `self.omni` → `s1.exe`; `s1.exe` parses its own source → `ir1.txt`.
3. Stage 2: Stage 0 `--ir ir1.txt` → `s2.o` + `s2.exe`; `s2.exe` parses `self.omni` → `ir2.txt`.
4. Stage 3: Stage 0 `--ir ir2.txt` → `s3.o` + `s3.exe`; `s3.exe` parses `self.omni` → `ir3.txt`.
5. Compare SHA256 of `ir1/ir2/ir3` and of the Stage-2/Stage-3 object payloads.

Corpus equivalence: `scripts/bootstrap_corpus_diff.ps1` parses every file in
`tests/validation/` with both `s1.exe` and `s2.exe` and compares IR bytes.

## Expected vs observed

| Check | Expected | Observed |
|---|---|---|
| `ir1.txt` (31,422 bytes) | deterministic | SHA256 `1406821A0D9AF6C6EED6233C328DA90B547372C8A68CF2439240C3B33E884A87`, 261 s |
| `ir2.txt` (31,422 bytes) | = ir1 | identical hash, 257 s |
| `ir3.txt` (31,422 bytes) | = ir2 | identical hash, 267 s |
| `s2.o` vs `s3.o` payloads | bit-identical | both SHA256 `7B0E6BDC3676F9A78144ACCF74B9896F6EC09A428A5EEF395489870EEEB7B735` (40,433 bytes) |
| Corpus s1 vs s2 IR | identical | 8/8 files in `tests/validation/01_core` identical |
| Nasty-string round-trip | exact | `a)(,b`, `pipe\|char`, quotes, backslashes, `\n`, `\t` byte-identical through s1→IR→`--ir`→exe and direct compile |

Linked `s2.exe`/`s3.exe` hashes differ (`C8BB80FB…` vs `E457432E…`): PE link metadata
(timestamps/debug GUID). The compiler payloads (objects) and all generated IR are identical.

## Defects found and fixed during verification

1. **Ambiguous IR transport**: Stage 1 emitted raw string contents inside `STRING(...)`, so a literal `")"` was indistinguishable from an empty string plus a structural close. The reconstructed Stage 2 compiler emitted garbage IR. Fixed with explicit transport escaping (`escape_ir` in Stage 1; `transport_unescape` + escape-aware scanners in `ir.rs`), plus unit tests.
2. **Non-reproducible codegen**: identical IR/source produced different object sizes/hashes per run. Root cause: MIR loop/if phi destination registers were allocated in `HashMap` iteration order. Fixed by canonical sorted-name allocation in `mir.rs` and canonical ordering of FuncRef declaration, call discovery, block layout, and sealing in `codegen.rs`. Verified: repeated Stage 0 compilations of `omni_stage1.omni` now produce identical objects.

## Limitations and open §6 criteria (not claimed as passed)

- **Criterion 1 (Stage 0 rebuild/recovery):** demonstrated by the recovery exercise below (fresh build of Stage 0 from commit `9ff34a4` in a clean worktree with no Stage 1/2/3 artifacts present). Recovery of the wider infrastructure (repository host, CI, signing) remains out of scope and untested.
- **Criterion 2 (recorded inputs):** recorded above; environment is a single Windows host. No second-platform reproduction yet.
- **Criterion 5 (independent test generation):** corpus exists in-repo; no independently generated test corpus was used. Shared-implementation correlated-failure risk remains.
- **Criterion 6 (DDC / trust analysis):** not performed. DEC-2026-12-27-007 selects Option C (documented trust assumption without DDC), which per §4.1/§6 requires an owner-approved goal change before it can support a Stage C acceptance claim. **Owner decision required.**
- **Criterion 7 (independent reproduction):** procedure is scripted (`bootstrap_chain_verify.ps1`), but no independent reviewer has re-run it.
- **Criterion 8 (recovery demonstration):** demonstrated 2027-01-01 — see Recovery exercise below.
- **Criterion 9 (known limitations):** Stage 1 self-parse takes ~4.3 minutes (O(n²) string cloning in the runtime). Stage 1 emits s-expression IR consumed by Stage 0's `--ir` mode; it is not yet a standalone executable-producing compiler.

**Masking-fallback disposition (2027-01-01, follow-up to commit `9ff34a4`):**
- `mir.rs` undefined variable → `0.0`: **removed**, now a compile error. Verified: lib tests 42/42, loop/recursion conformance 3/3, strict compile of the real 31,422-byte chain IR and of `omni_stage1.omni` both succeed.
- `codegen.rs` missing call arguments padded with `0`: **removed**, now an arity error. Same verification as above.
- `codegen.rs` undefined register → `0`: **removed 2027-01-01 (DBS-REQ-007 Passed)**. Root fix: (1) MIR no longer retains loop-body-only bindings after a loop (undefined on the zero-trip path; fabricated stale phi sources such as r289 on the `lex_char` entry→`while_header` edge); (2) codegen filters block parameters to registers defined in a dominating block or phi destinations of the block. Verified: strict (error-on-undefined-register) compile of `src/bootstrap/omni_stage1.omni` and of the 31,422-byte chain IR both succeed; repeated compiles bit-identical; full conformance 47/47; lib 42/42; fmt/clippy clean. Post-fix chain re-run PASS: IR unchanged (`1406821A…884A87`), new object payload SHA256 `9EA760136D028D9054823E6B604F880188228F30D161DC6528DA6F2F43E0EFEE` (supersedes `7B0E6BDC…` for Stage 0 builds at/after the fix commit); corpus 8/8 identical with post-fix binaries.
- **Owner acceptance:** not recorded. This evidence supports, but does not by itself grant, Stage C acceptance under §7.

## Recovery exercise (§6 criterion 8, 2027-01-01)

Trusted starting point: commit `9ff34a4` (branch `feat/stagec-bootstrap-chain`) =
repository source + pinned Cargo toolchain (rustc/cargo 1.101.0). No Stage 1/2/3
artifacts, object files, or prior build outputs were present or reused.

Procedure:

```powershell
git worktree add target/recovery-wt 9ff34a4
powershell -ExecutionPolicy Bypass -File target/recovery-wt/scripts/bootstrap_chain_verify.ps1 -WorkDir target/recovery-chain
# (script builds Stage 0 from the worktree source into the worktree's own target/, then runs Stages 1-3)
```

Observed: **PASS**, reproducing the primary hashes exactly from the clean starting point:

- ir1=ir2=ir3 = `1406821A0D9AF6C6EED6233C328DA90B547372C8A68CF2439240C3B33E884A87` (31,422 bytes)
- s2.o=s3.o = `7B0E6BDC3676F9A78144ACCF74B9896F6EC09A428A5EEF395489870EEEB7B735`

Interpretation: loss or compromise of every later-stage artifact is recoverable by
rebuilding Stage 0 from the committed source and re-running the chain; the regenerated
artifacts are bit-identical to the recorded evidence. This exercise was performed by the
same agent/environment as the primary run, so it evidences recoverability, not
independence (criterion 7 still requires an independent reviewer).

## Reproduction

```powershell
cd src/compiler && cargo build
powershell -ExecutionPolicy Bypass -File scripts/bootstrap_chain_verify.ps1
powershell -ExecutionPolicy Bypass -File scripts/bootstrap_corpus_diff.ps1
```

Expected final lines: `ir1 == ir2 : True`, `ir2 == ir3 : True`, `s2.o == s3.o : True`, `PASS`.

## Owner acceptance addendum (2027-01-01)

The project owner approved all pending decisions as recommended and recorded acceptance of Stages A, B, and C:

- Trust root: DEC-2026-12-27-007 Option C approved; goal patch 2.3.1 amends §6 criterion 6 accordingly. DBS-REQ-004 → Passed. DDC is not performed and not claimed.
- Independent reviewer (DBS-REQ-005, recommended profile): a person or agent execution distinct from the authoring agent and host environment, with no shared authorship of this change set; tasks: re-run both scripts above from a clean checkout, verify hashes against this record, and review Stage 1/Stage 0 semantics and security. **Appointed 2027-01-01:** a separate agent execution (distinct session, clean worktree at `b9490b5`); shared-model limitation disclosed — same model family as the authoring agent, so independence is execution-level, not vendor/model-level. Report pending at time of writing; DBS-REQ-005 remains In progress until filed. The owner accepted Stage C with this limitation explicitly disclosed. Self-review by the authoring agent was not used and is not represented as independent review.
- Residual limitations carried forward: DBS-REQ-007 (undefined-register fallback), ~4.3 min self-parse, single-platform evidence.
