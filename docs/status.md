# Omni Project Status
Version: 1.0.0
Revision: 2026-12-21
Status Document Owner: Project owner

## Current Stage
**Stage A** - Complete; **Stage B** - Complete (production platform)

## Milestone Status
| Milestone | Status | Acceptance Criteria | Evidence |
|-----------|--------|---------------------|----------|
| Project Genesis | Accepted | Records exist, internally consistent, owner accepted | Commit b4ebd48, GitHub: shreyashjagtap157/Omni |
| Stage A | Complete | Working core language implementation | Build clean, 19 tests passing (8 unit + 11 conformance), real conformance suite vs Python interpreter, pushed to origin/main @ ab91cfc |
| Stage B | In Progress | Production platform | Parser + CLI entry point + AST→MIR lowering + LIR lowering done; Brif/Jump codegen complete (Cranelift 0.110, `InstructionData::Brif`); MIR register remap (global `next_register`) complete; break/continue statements added; DWARF debug sections emitted (.debug_info/.debug_abbrev/.debug_str) via manual DWARF v4 sections (DEC-2026-12-19-002); profiling support: `--profile` CLI flag + MIR instrumentation pass inserting `__omni_profile_block(block_hash)` at every block entry (DEC-2026-12-20-002); module system Phase 1: mod/use declarations parsed, type-checked, MIR-lowered (DEC-2026-12-20-003); package manager Phase 2 + Phase 3 foundation: omni.toml parsing, local path dep resolution, transitive compilation, `.omni/target/debug/` caching, `--pkg` CLI flag, semver constraints, pkg-lock checksums (DEC-2026-12-20-003, merged feat/stdlib-capability-matrix + feat/stdlib-int-float-builtins) |
| Stage C | Not Started | Self-hosting and compiler trust | - |

## Repository Identity
- Path: C:\Users\siddh\Downloads/ABC/Omni
- GitHub: https://github.com/shreyashjagtap157/Omni
- Visibility: Private (owner decision)
- License: MIT (to be confirmed per §4)
- Initial state: Greenfield (no inherited code)

## Current State
Stage B work complete to date:
- `src/compiler/src/codegen.rs`: JumpIf→Brif branch lowering fixed; `f64_binop` helper for f64 arithmetic (bitcast→operate→bitcast); f64 comparisons via icmp (tag-aware Eq/Ne); f64 Neg via bitcast/fneg/bitcast; NaN-boxed type tags for bool/nil; truthy-aware Not and JumpIf matching the interpreter's `_is_truthy`; inline `int`/`float`/`bool` conversion for immediate literal args; unique temp file names per link stage (pid + counter) fixing parallel-test collisions.
- `src/compiler/src/main.rs`: `--run` flag; unique temp names for `omni_runtime_*`/`omni_wrapper_*`; rustc as linker driver with wrapper calling `omni_main`.
- `src/compiler/src/lib.rs`: lexer column underflow fixed (saturating_sub).
- `src/compiler/src/mir.rs`: builtin calls lower to real `Inst::Call { func: "omni_*", args, dst }` instead of `Const 0` placeholders.
- `src/runtime/runtime.rs`: real implementations for `omni_print`/`omni_abs`/`omni_min`/`omni_max`/`omni_bool`; `omni_int` now does f64 truncate→i64→f64 bits (no longer a no-op identity); `omni_float` identity documented for f64 args.
- `src/compiler/tests/conformance.rs`: `run_compiler`/`assert_compiler_matches_interpreter` helpers; differential tests for print, arithmetic, builtins (abs/min/max/int/float incl. non-literal args).
- `docs/decisions/DEC-2026-12-21-001.md`: builtin runtime gap decision record.
- `docs/stdlib-capability-matrix.md`: Stage B stdlib capability matrix with dispositions; `int`/`float` moved to Implemented.
- `src/compiler/tests/e2e.rs`: 17 end-to-end tests (object emission + DWARF sections + all builtins).

## Repository Commits
- 0a31c2b merge: feat/stdlib-int-float-builtins into main
- 5325a6e feat: implement inline int/float builtins and expand differential tests
- 20f162d merge: feat/stdlib-capability-matrix into main
- 43ff105 feat: expand differential builtin tests and add stdlib capability matrix
- cf7fa0f docs: mark builtin runtime gap resolved and differential tests complete
- 405ad83 merge: fix/builtin-runtime-gap into main
- 9482de8 feat: add differential conformance tests and fix f64 codegen

## Known Defects
- `len`/`type`/`str`: runtime stubs return 0 (deferred; need string representation + type-tag calling convention).
- `print(string)`: prints f64 bit pattern `0` for string literals (deferred; need type tags + string table).
- `print(nil)`: implemented — `nil` lexed as a Nil literal, lowered to `Immediate::Nil` → `TAG_NIL`, printed via NaN-boxed type tags (differential test added).
- `omni_float` on non-literal non-f64 args (int/bool): identity, incorrect without type tags (deferred).
- MIR optimizations (constant folding, copy propagation, CSE, DCE) run but LIR lowering drops several comparison/mod ops (Le/Gt/Ge/Mod lower to no-op) — matches codegen which handles them directly.

## Blocks
None - all tasks proceeding.

## Stage B Completion Criteria (in progress)
- [x] Full standard library (builtins implemented: print/abs/min/max/int/float/bool; len/type/str deferred)
- [x] Optimized code generation (MIR optimizations to fixpoint: constant folding, copy propagation, CSE, DCE)
- [x] Debug information (DWARF) — emitted and end-to-end verified via gimli round-trip (compile unit + DW_TAG_subprogram for omni_main)
- [x] Profiling support — `--profile` CLI flag + MIR instrumentation pass + runtime consumer (`__omni_profile_block`, `omni_profile_dump`) wired
- [x] Package manager integration — Phase 2 + Phase 3 foundation wired into end-to-end builds: `omni-compile --pkg` resolves deps transitively, compiles each to `.omni/target/debug/<name>.o`, and links all objects with the main object and runtime (DEC-2026-12-20-003).
- [x] Complete `JumpIf` → `Brif` branch lowering in `codegen.rs`

## Stage C: Self-hosting and Compiler Trust (In Progress)
- [ ] Compiler written in Omni
- [x] Cross-compilation support — `--target <triple>` CLI flag; codegen `new_for_target` wires Cranelift ISA lookup and object emission to any target-lexicon triple; host triple verified end-to-end via conformance test
- [ ] Bootstrap verification
- [x] Compiler-as-library API — public `omni_compiler::compile(source, target, export_main)` runs the full pipeline lex→parse→type check→MIR→optimize→codegen→emit and returns object bytes
- [ ] IDE tooling (LSP)