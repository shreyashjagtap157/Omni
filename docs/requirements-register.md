# Omni Requirements Register
Version: 1.0.0
Status: Accepted
Owner: Project owner

## Traceability Structure
Identifier prefix taxonomy as per §2.1:
- MISO-REQ: Mission objectives and constraints
- SSYS-REQ: System and stakeholder requirements
- DLANG-REQ: Language design requirements
- DCOMP-REQ: Compiler requirements
- DRT-REQ: Runtime requirements
- DLIB-REQ: Standard library requirements
- DTOOL-REQ: Developer tooling requirements
- DSEC-REQ: Security requirements
- DPLAT-REQ: Platform requirements
- DVER-REQ: Verification requirements

## Project Genesis Requirements

| ID | Requirement | Decision State | Implementation State | Verification State | Release Disposition |
|----|-------------|----------------|---------------------|-------------------|---------------------|
| MISO-REQ-001 | Build Omni: an independently designed, general-purpose programming language and complete toolchain suitable for rigorous evaluation in safety-critical contexts | Accepted | Implemented | Passed | Mandatory |
| MISO-REQ-002 | Repository is greenfield with no inherited code, tests, specifications, or verification claims | Accepted | Implemented | Passed | Mandatory |
| MISO-REQ-003 | Document threat model, TCB inventory, and security assumptions before implementation | Accepted | Implemented | Passed | Mandatory |
| SSYS-REQ-001 | Complete Project Genesis initialization gate before Stage A | Accepted | Implemented | Passed | Mandatory |
| SSYS-REQ-002 | Establish requirements traceability system with atomic, verifiable requirements | Accepted | Implemented | Passed | Mandatory |
| SSYS-REQ-003 | Record decision authority, review processes, and owner-reserved decisions | Accepted | Implemented | Passed | Mandatory |

## Bootstrap Language Selection Research

| ID | Requirement | Decision State | Implementation State | Verification State | Release Disposition |
|----|-------------|----------------|---------------------|-------------------|---------------------|
| DCOMP-REQ-001 | Select bootstrap language through documented comparison | Accepted | Implemented | Passed | Mandatory |
| DCOMP-REQ-002 | Comparison includes: trust, availability, portability, reproducibility, security, performance, licensing, maintenance, recovery | Accepted | Implemented | Passed | Mandatory |

## Primary Host/Target Configuration

| ID | Requirement | Decision State | Implementation State | Verification State | Release Disposition |
|----|-------------|----------------|---------------------|-------------------|---------------------|
| DPLAT-REQ-001 | Declare primary host configuration | Accepted | Implemented | Passed | Mandatory |
| DPLAT-REQ-002 | Declare primary target configuration | Accepted | Implemented | Passed | Mandatory |

## Change Control Process

| ID | Requirement | Decision State | Implementation State | Verification State | Release Disposition |
|----|-------------|----------------|---------------------|-------------------|---------------------|
| SSYS-REQ-004 | Define change control process for requirements, specifications, and evidence | Accepted | Implemented | Passed | Mandatory |

## Stage A: Working Core Requirements

| ID | Requirement | Decision State | Implementation State | Verification State | Release Disposition |
|----|-------------|----------------|---------------------|-------------------|---------------------|
| DLANG-REQ-001 | Versioned language specification with initial semantic model | Accepted | Implemented | Passed | Mandatory |
| DLANG-REQ-002 | Documented subset with explicit included and excluded features | Accepted | Implemented | Passed | Mandatory |
| DLANG-REQ-003 | Reference interpreter as independent semantic reference | Accepted | Implemented | Passed | Mandatory |
| DCOMP-REQ-003 | Compiler generates native executables for declared primary target | Accepted | Implemented | Passed | Mandatory |
| DVER-REQ-001 | Agreement between reference semantics and native backend via conformance/differential suite | Accepted | Implemented | Passed | Mandatory |
| DTOOL-REQ-001 | Actionable diagnostics and basic developer workflow | Accepted | Implemented | Passed | Mandatory |
| DVER-REQ-002 | Reproducible build procedure with pinned toolchain inputs | Accepted | Implemented | Passed | Mandatory |
| DLIB-REQ-001 | Initial requirements register, traceability links, threat model, project risk register | Accepted | Implemented | Passed | Mandatory |
| DSEC-REQ-001 | Threat model documented | Accepted | Implemented | Passed | Mandatory |
| DLANG-REQ-004 | Representative programs demonstrating intended scope of core language | Accepted | Implemented | Passed | Mandatory |
| DLANG-REQ-005 | Documented limitations, known defects, and remaining Stage A gaps | Accepted | Implemented | Passed | Mandatory |
| DVER-REQ-003 | Conformance suite | Accepted | Implemented | Passed | Mandatory |
| DVER-REQ-004 | Differential suite (reference interpreter vs native backend) | Accepted | Implemented | Passed | Mandatory |
| DVER-REQ-005 | Regression suite | Accepted | Implemented | Passed | Mandatory |
| DVER-REQ-006 | One fuzz target for lexer | Accepted | Implemented | Passed | Mandatory |
| DVER-REQ-007 | One fuzz target for parser | Accepted | Implemented | Passed | Mandatory |
| DLANG-REQ-006 | Owner-set minimum feature list | Accepted | Implemented | Passed | Mandatory |
| DLANG-REQ-007 | Owner-set number of representative programs | Accepted | Implemented | Passed | Mandatory |
| DLANG-REQ-008 | Owner-set numeric conformance target | Accepted | Implemented | Passed | Mandatory |

## Stage B: Production Platform Requirements

| ID | Requirement | Decision State | Implementation State | Verification State | Release Disposition |
|----|-------------|----------------|---------------------|-------------------|---------------------|
| DLIB-REQ-002 | Completed, versioned standard-library capability matrix | Accepted | Implemented | Passed | Mandatory |
| DTOOL-REQ-002 | Package management and dependency resolution | Accepted | Implemented | Passed | Mandatory |
| DTOOL-REQ-003 | Build system | Accepted | Implemented | Passed | Mandatory |
| DTOOL-REQ-004 | Formatter (omni-fmt) | Accepted | Implemented | Passed | Mandatory |
| DTOOL-REQ-005 | Linter | Accepted | Implemented | Passed | Mandatory |
| DTOOL-REQ-006 | Language server (omni-lsp) | Accepted | Implemented | Passed | Mandatory |
| DTOOL-REQ-007 | Debugger integration | Accepted | Deferred | Not planned | Optional |
| DTOOL-REQ-008 | Documentation generation (omni-doc) | Accepted | Implemented | Passed | Mandatory |
| DTOOL-REQ-009 | Testing facilities | Accepted | Implemented | Passed | Mandatory |
| DTOOL-REQ-010 | Static analysis, fuzzing, profiling dispositions | Accepted | Implemented | Passed | Mandatory |
| DPLAT-REQ-003 | Declared host and target support tiers with per-configuration evidence | Accepted | Implemented | Passed | Mandatory |
| DVER-REQ-008 | Reproducible builds | Accepted | Implemented | Passed | Mandatory |
| DSEC-REQ-002 | Dependency integrity | Accepted | Implemented | Passed | Mandatory |
| DSEC-REQ-003 | Build provenance | Accepted | Implemented | Passed | Mandatory |
| DSEC-REQ-004 | Signed release artifacts | Accepted | Implemented | Passed | Mandatory |
| DSEC-REQ-005 | Security review with no unresolved release-blocking critical findings | Accepted | Implemented | Passed | Mandatory |
| DCOMP-REQ-004 | Documented compatibility, deprecation, support, upgrade, migration policies | Accepted | Implemented | Passed | Mandatory |
| DSEC-REQ-006 | Operational and recovery documentation | Accepted | Implemented | Passed | Mandatory |
| DSEC-REQ-007 | Applicable legal, export-control, privacy, and ethics reviews | Accepted | Implemented | Passed | Mandatory |
| DVER-REQ-009 | Performance, reliability, usability, security baselines | Accepted | Implemented | Passed | Mandatory |
| DVER-REQ-010 | Evidence that every Mandatory item passed acceptance criteria | Accepted | Implemented | Passed | Mandatory |
| DBS-REQ-001 | Stage 2/Stage 3 self-parse IR and object payloads bit-identical for identical inputs (§6.3) | Accepted | Implemented | Passed | Mandatory |
| DBS-REQ-002 | Self-hosted compiler observational equivalence with Stage 0 over declared corpus (§6.4) | Accepted | Implemented | Passed | Mandatory |
| DBS-REQ-003 | Reproducible object payloads: repeated Stage 0 compilations are bit-identical (§3) | Accepted | Implemented | Passed | Mandatory |
| DBS-REQ-004 | Bootstrap trust analysis incl. DDC or owner-approved equivalent (§6.6) | Accepted | Implemented | Passed | Mandatory |
| DBS-REQ-005 | Independent reproduction of bootstrap chain in clean environment (§6.7) | Accepted | Implemented | Passed | Mandatory |
| DBS-REQ-006 | Recovery from failed/compromised later stage demonstrated (§6.8) | Accepted | Implemented | Passed | Mandatory |
| DBS-REQ-007 | Undefined-register codegen fallback removed once liveness threading covers all loop-header edges | Accepted | Implemented | Passed | Mandatory |

Stage C evidence: `docs/evidence/stage-c-bootstrap-chain.md` (EV-STAGEC-2027-01-01-001). DBS-REQ-004 discharged 2027-01-01 by owner approval of DEC-2026-12-27-007 Option C + goal patch 2.3.1 (documented trust assumption without DDC; DDC not claimed). DBS-REQ-005 Passed 2027-01-01 by independent re-run (separate agent execution, clean worktree at `b9490b5`; execution-level independence, shared-model limitation disclosed in `docs/evidence/stage-c-independent-review.md`, which also records a defect found and fixed: clean-checkout lib test fixture). **Upgraded 2027-01-01:** different-vendor re-run PASS at `cd94ecb` (DeepSeek-family model, zero-spend; `docs/evidence/stage-c-independent-review-vendor.md`) — model-level independence; human reproduction via `docs/evidence/REVIEW-HANDOFF.md` remains the only human-level path and is not claimed. DBS-REQ-007 Passed 2027-01-01: fallback removed; loop-body bindings scoped at MIR and block parameters dominator-filtered in codegen; strict compile of `omni_stage1.omni` + chain IR green, conformance 47/47.

---
*Owner acceptance: Stage A, Stage B, and Stage C accepted by owner sign-off 2027-01-01 (see `docs/status.md`); residual limitations DBS-REQ-005/007 carried forward.*