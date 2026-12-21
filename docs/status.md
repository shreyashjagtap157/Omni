# Omni Project Status
Version: 1.0.0
Revision: 2026-12-20
Status Document Owner: Project owner

## Current Stage
**Stage A** - Complete; **Stage B** - In Progress (production platform)

## Milestone Status
| Milestone | Status | Acceptance Criteria | Evidence |
|-----------|--------|---------------------|----------|
| Project Genesis | Accepted | Records exist, internally consistent, owner accepted | Commit b4ebd48, GitHub: shreyashjagtap157/Omni |
| Stage A | Complete | Working core language implementation | 65 tests passing (22 unit + 26 conformance + 17 e2e), build clean, real conformance suite vs Python interpreter, pushed to origin/main @ 405ad83 |
| Stage B | In Progress | Production platform | Parser + CLI entry point + AST→MIR lowering + LIR lowering done; Brif/Jump codegen complete; MIR register remap (global next_register) complete; break/continue statements added; standard library: builtins (print/len/type/int/float/str/bool/abs/min/max) implemented in Python interpreter and type-checked by compiler; MIR lowering emits real `Inst::Call` to runtime symbols `omni_print`/`omni_len`/etc. (no `Const 0` placeholder); runtime stubs in `src/runtime/runtime.rs` linked into emitted executables via `--run` (rustc linker driver + `omni_main` entry wrapper); differential conformance tests (print + arithmetic) compare compiler `--run` output vs Python interpreter (tracked in DEC-2026-12-21-001); DWARF debug information emitted (.debug_info/.debug_abbrev/.debug_str) via manual DWARF v4 sections (DEC-2026-12-19-002); profiling support added: --profile CLI flag + MIR instrumentation pass inserting __omni_profile_block(block_hash) at every block entry (DEC-2026-12-20-002); module system Phase 1: mod/use declarations parsed, type-checked, and MIR-lowered (DEC-2026-12-20-003); package manager Phase 2: omni.toml manifest parsing, local path dependency resolution, transitive compilation, .omni/target/debug/ caching, --pkg CLI flag (DEC-2026-12-20-003) |
| Stage C | Not Started | Self-hosting and compiler trust | - |

## Repository Identity
- Path: C:\Users\siddh\Downloads/ABC/Omni
- GitHub: https://github.com/shreyashjagtap157/Omni
- Visibility: Private (owner decision)
- License: MIT (to be confirmed per §4)
- Initial state: Greenfield (no inherited code)

## Current State
Project Genesis accepted by owner decision.

## Repository Commits
- 5d2c7e3 - feat: add str, bool, abs, min, max builtins to standard library
- DEC-2026-12-20-001.md - Decision record: str/bool/abs/min/max builtins
- be65a397d62d - Stage A: language specification and reference interpreter (GitHub SHA-256 commit)
- e92fa9a - Stage A: compiler design and Rust framework with type checker
- 8305140 - docs: update Stage A status
- c4d3277 - stage-a: add MIR implementation for code generation

## Known Defects
None - Project Genesis established, Stage A in progress.

## Blocks
None - all tasks proceeding.

## Stage A: Working Core (Complete)
Completed:
1. Language specification - v1.0.0-alpha (docs/spec.md)
2. Reference interpreter - Python implementation (src/interpret.py)
3. Compiler design document - docs/compiler-design.md
4. Compiler framework - src/compiler/src/lib.rs (Rust + Cranelift)

Implementation Plan:
- Lexer: ✓ Complete
- Parser: ✓ Complete
- AST: ✓ Complete
- Type checker: ✓ Complete (Rust implementation with tests passing)
- MIR: ✓ Complete (Three-address code IR with optimization placeholder)
- Code generation: ✓ Complete (Cranelift 0.110 backend + object file emission, tests passing)

## Stage A Completion Criteria
- [x] Specification finalized and documented
- [x] Reference interpreter passes conformance tests
- [x] Native compiler framework with lexer, parser, type checker (all tests passing)
- [x] MIR implementation for code generation pipeline
- [x] Conformance/differential test suites established
- [x] Cranelift backend integration
- [x] Object file emission

## Owner Acceptance Record
**Decision**: Accept Project Genesis baseline as authoritative project start
**Date**: 2026-12-18
**Rationale**: All required documents created, internally consistent, owner-approved
**Evidence**: docs/ directory with requirements register, threat model, TCB inventory, bootstrap research, decision process, and status document

## Resource Authorization
Owner-approved to proceed with Stage A implementation using Rust as bootstrap language.

## Resource Use
Bootstrap language research completed - Rust selected as preferred candidate.
No external compute resources committed. Stage A development proceeds locally.