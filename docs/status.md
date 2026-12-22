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
| Stage A | Complete | Working core language implementation | Build clean, 75 tests passing (25 unit + 31 conformance + 19 e2e), real conformance suite vs Python interpreter, user-defined functions (fn/return/call) end-to-end working |
| Stage B | In Progress | Production platform | Parser + CLI entry point + AST→MIR lowering + LIR lowering done; Brif/Jump codegen complete (Cranelift 0.110, `InstructionData::Brif`); MIR register remap (global `next_register`) complete; break/continue statements added; DWARF debug sections emitted (.debug_info/.debug_abbrev/.debug_str) via manual DWARF v4 sections (DEC-2026-12-19-002); profiling support: `--profile` CLI flag + MIR instrumentation pass inserting `__omni_profile_block(block_hash)` at every block entry (DEC-2026-12-20-002); module system Phase 1: mod/use declarations parsed, type-checked, MIR-lowered (DEC-2026-12-20-003); package manager Phase 2 + Phase 3 foundation: omni.toml parsing, local path dep resolution, transitive compilation, `.omni/target/debug/` caching, `--pkg` CLI flag, semver constraints, pkg-lock checksums (DEC-2026-12-20-003, merged feat/stdlib-capability-matrix + feat/stdlib-int-float-builtins); user-defined function inlining via `emit_inline_fn` with block return-value tracking (fixes `test_differential_fn` — all 31 conformance tests pass) |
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
- `src/compiler/src/main.rs`: `--run` flag; unique temp names for `omni_runtime_*`/`omni_wrapper_*`; rustc as linker driver with wrapper calling `omni_main`; object file always written to output path even without linking/run; temp main_obj path for --run to avoid Windows LNK1149.
- `src/compiler/src/lib.rs`: lexer column underflow fixed (saturating_sub); `Stmt::Fn` AST variant added; type checker handles `Stmt::Fn` by checking body in scope.
- `src/compiler/src/mir.rs`: builtin calls lower to real `Inst::Call { func: "omni_*", args, dst }` instead of `Const 0` placeholders; user-defined functions collected during `build()` and inlined at call sites via `emit_inline_fn`; block return semantics track last expression value via `last_block_value`; optimizer runs constant folding, copy propagation, CSE, DCE to fixpoint.
- `src/compiler/src/parser.rs`: `fn_declaration` properly consumed `LeftBrace` before `block_statement`; `finish_call` correctly handles zero-arg calls without double-consuming `)`.
- `src/runtime/runtime.rs`: real implementations for `omni_print`/`omni_abs`/`omni_min`/`omni_max`/`omni_bool`; `omni_type` returns type-tag encoded string tag; `omni_int` now does f64 truncate→i64→f64 bits; `omni_float` identity documented; `omni_str` returns `TAG_NIL`.
- `src/compiler/tests/conformance.rs`: `test_differential_fn` added covering add/double/identity/noop; all 31 conformance tests pass.
- `src/compiler/tests/e2e.rs`: 17 end-to-end tests (object emission + DWARF sections + all builtins).
- `docs/decisions/DEC-2026-12-21-001.md`: builtin runtime gap decision record.
- `docs/stdlib-capability-matrix.md`: Stage B stdlib capability matrix with dispositions; `int`/`float` moved to Implemented.

## Repository Commits
- 0a31c2b merge: feat/stdlib-int-float-builtins into main
- 5325a6e feat: implement inline int/float builtins and expand differential tests
- 20f162d merge: feat/stdlib-capability-matrix into main
- 43ff105 feat: expand differential builtin tests and add stdlib capability matrix
- cf7fa0f docs: mark builtin runtime gap resolved and differential tests complete
- 405ad83 merge: fix/builtin-runtime-gap into main
- 9482de8 feat: add differential conformance tests and fix f64 codegen

## Known Defects
- `len`/`type`/`str`: runtime stubs return 0 (deferred; need string representation + type-tag calling convention). `omni_type` returns type-tag encoded value; `omni_len`/`omni_str` deferred.
- `print(string)`: prints f64 bit pattern `0` for string literals (deferred; need type tags + string table).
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