# Omni Maintenance & Evolution Charter

**Version:** 1.0.0 — 2027-01-01
**Authority:** Goal v2.3.1 §13 (both Stage B and Stage C accepted 2027-01-01; owner sign-off recorded in `docs/status.md`)
**Relationship:** This charter supplements — and does not replace — `docs/omni-perpetual-goal.md`. The perpetual goal remains governing for mission, quality bar, governance, and the development loop (§9). Where this charter and the goal conflict, the goal prevails unless the owner records a goal revision under §13.

## 1. Purpose

Stages A, B, and C are accepted. Neither milestone ends the project (goal §1). This charter governs the continuing work: supported editions, security response, compiler correctness, compatibility, ecosystem stewardship, platform policy, documentation, and the research backlog — under the same evidence and governance principles as the milestone phases.

## 2. Supported editions & versions

- **Language editions** are versioned independently of compiler releases (goal §7.1). No edition is declared until its normative semantics, conformance tests, and migration notes are accepted through a decision record.
- **Compiler versions** follow the existing `0.1.0-alpha` line until the owner declares a stability policy. Version identifiers are not progress counters.
- **Support window:** the current development line (`main`) is supported. Backport policy for fixes into any future stable line requires an owner-approved support policy (§5 security backports included); until one exists, only `main` carries fixes.
- Compatibility dimensions are tracked separately (goal §3): source language, stdlib API, ABI, package metadata/resolution, diagnostics, debug information, serialized formats. A guarantee in one dimension implies nothing about the others.

## 3. Release cadence & channels

- Channels in use: **development** (`main`, CI-built artifacts where configured). No experimental/nightly/preview/stable/LTS channel exists until one has a defined audience, entry/exit gates, provenance, and support duration recorded by decision record (goal §7.1).
- A stable claim requires its release profile + evidence; channel names alone confer no assurance.
- Every release records: source commit, toolchain/dependency versions, SBOM, artifact hashes, known vulnerabilities and limitations, and backport status (goal §5, §8.1 evidence records).

## 4. Compatibility, deprecation & migration

- Breaking changes require: affected-edition analysis, migration guidance, a support window or justified urgent exception (security/correctness), and a decision record (goal §3.3, §9.3).
- Deprecated features remain functional with diagnostics until removal per policy; removed features stay recorded as rejected/abandoned so they are not reintroduced without new evidence.
- Miscompilations are a dedicated defect class (goal §4.1): minimized reproducer, affected versions/targets, root cause, regression test, fix evidence, backport assessment.

## 5. Security lifecycle

Per goal §5: threat model (`docs/threat-model.md`) and TCB inventory (`docs/tcb-inventory.md`) are living documents, reviewed at least at each release and on material change. Standing obligations:

- Vulnerability disclosure policy with authorized contact and coordinated disclosure (`SECURITY.md`).
- Dependency inventory/SBOM regenerated per release; vulnerability scanning; integrity verification.
- Security regression tests for every resolved vulnerability; residual risks recorded with owner, severity, and review trigger. Risks above the owner-approved threshold block release.
- Trust-root posture: Option C (DEC-2026-12-27-007, goal patch 2.3.1) — documented trust in Rust/Cranelift/linker/OS/CI with explicit TCB. DDC remains a future goal (research backlog), not a current claim.
- Signing keys (when release signing is in scope): protected, access-controlled, revocable, rotated; custody documented separately from keys; revocation/rotation exercised periodically (goal §4.1).

## 6. Compiler trust & bootstrap maintenance

- The bootstrap chain (`scripts/bootstrap_chain_verify.ps1`) is re-run on every change touching `src/bootstrap/`, `src/compiler/src/ir.rs`, MIR/codegen determinism, or the runtime string/array builtins. IR and object-payload hashes are compared against `docs/evidence/stage-c-bootstrap-chain.md`.
- **DBS-REQ-005** (independent reproduction): reviewer re-runs pending appointment outcome recorded in evidence; until the independent report is filed, Stage C evidence is labeled same-environment reproduced, not independently verified.
- **DBS-REQ-007** (undefined-register fallback in `codegen.rs`): **resolved 2027-01-01** — MIR drops loop-body-only bindings after loops and codegen dominator-filters block parameters, so the fallback was removed and undefined-register reads are strict errors. Regression gate: any change here must keep strict compile of `src/bootstrap/omni_stage1.omni` and chain IR green.
- Stage 1 self-parse performance (~4.3 min, O(n²) string cloning) is a known limitation; the runtime string model is the tracked constraint, not parser logic.
- Recovery (§6.8) is re-exercised at least annually and after material infrastructure change (goal §4.1).

## 7. Platform policy

- **Primary:** Windows x86_64 (MSVC) host/target — the configuration all current evidence comes from (native execution on the development host).
- **Secondary:** Linux x86_64 — native compile/link/run + full on-target conformance evidenced on GitHub Actions ubuntu-latest: `cargo build`, `cargo test --lib` (42/42), `cargo test --test conformance` (47/47 differential tests vs Python interpreter), execution of `01_01_hello` (`Hello, World!`) and `01_02_arithmetic` (`14.0/7.0/2.0/20.0` exact stdout diff) at `docs/evidence/platform-linux-native.md` and `docs/evidence/platform-linux-conformance.md` (2027-01-01).
- **Experimental:** any other host/target with per-configuration evidence labeled by mode (native/VM/emulation/cross-only) per goal §3. Cross-compilation alone never establishes target execution correctness.
- New platform claims require the host/target matrix entry, evidence mode, and limitations recorded before being stated.

## 8. Ecosystem & interoperability

- ABI: the documented calling convention is the current i64 NaN-boxed runtime convention (see `docs/spec.md`, DEC-2026-12-22-001). Changes are compatibility decisions (§4 above).
- Package ecosystem: `omni.toml` resolution + lockfile verification as implemented; registry/trust governance beyond local/path deps requires a decision record before adoption.
- Adoption claims require recorded evidence and adopter consent (goal §3); none are currently claimed.

## 9. Documentation

Normative: `docs/spec.md`, requirements register, decision records, evidence records. Status: `docs/status.md` is the single authoritative status document — other documents must not disagree with it. Tutorials (`docs/tutorials/`) and API references are updated in the same change as the behavior they describe (§9 loop, step 8).

## 10. Research backlog (non-binding candidates)

Per goal §2/§3.3, the following are research candidates, not commitments, each requiring a decision record and §9.2 stopping-rule evidence before implementation:

1. Diverse Double-Compiling (Option A trust root) — independent Stage 0 path.
2. Loop-header liveness threading completion (DBS-REQ-007) — engineering fix, near-term.
3. Struct/Enum/Trait lowering (deferred from Stage B profile).
4. Runtime string model revision to remove O(n²) cloning.
5. Ownership/borrowing, threads/channels, result types (§2.2 owner-confirmed model choices) — design research before any language change.
6. Additional targets (WebAssembly, embedded) only with justified use cases and measured value.

## 11. Governance carry-over

All goal §10 role rules, §10.1 review-degradation ladder, §10.2 provenance, and §11.4 owner-reserved decisions continue unchanged. AI-agent assistance is disclosed with model identifiers where material; agents never approve their own reserved decisions or represent same-execution review as independent.

## 12. Review of this charter

Reviewed at least every six months, at each release, and whenever a stage/milestone assumption, threat, standard, or platform materially changes (goal §13). Amendments receive version, date, reason, and approver; superseded versions are preserved.
