# Omni Codebase Audit Report

**Audit date:** 2026-12-22  
**Repository:** `C:\Users\siddh\Downloads\ABC\Omni`  
**Audited against:** `docs/omni-perpetual-goal.md` (governing charter, v2.2.0)  
**Trust stance:** Project documents (`CLAUDE.md`, `docs/status.md`, `README.md`, decision records, status records) are treated as **falsified/unreliable** per the audit mandate. All findings below are based on direct reading of source code, verified tool output (`cargo build`, `cargo test`, `cargo fmt --check`, `cargo clippy`), and git history. No document claim was accepted without code-level corroboration.

---

## 1. Executive Summary

| Item | Finding |
|------|---------|
| Build (`cargo build`) | **CLEAN** — compiles with no errors |
| Tests (`cargo test`) | **75 passing** (25 unit + 31 conformance + 19 e2e), 0 failing |
| Formatting (`cargo fmt --check`) | **CLEAN** |
| Clippy (`cargo clippy --all-targets -D warnings`) | **CLEAN** |
| Stage A (working core) | **Substantially complete** — lexer, parser, type checker, MIR, codegen, object emission all functional |
| Stage B (production platform) | **NOT complete on `main`** — `len`/`type`/`str` runtime stubs return `0`; only the unmerged feature branch `feat/stdlib-len-type-str-fixed-packed-string` implements them end-to-end |
| Stage C (self-hosting/trust) | **Not started** — no Omni-written compiler, no bootstrap/DDC, no LSP |
| Codegen Brif lowering | **Complete and functional** (the CLAUDE.md "BROKEN BUILD" note is outdated; build is clean) |
| Reference interpreter path | `src/interpret.py` (CLAUDE.md on `main` wrongly claims `src/interpreter/interpret.py`) |

**Bottom line:** The compiler builds and its full test suite passes. The code is internally consistent and well-tested for the subset it covers. However, multiple status documents overstate completion (Stage B is claimed complete on `main` while `len`/`type`/`str` are stubs), and Stage C plus most of the perpetual goal's assurance requirements (requirements traceability, formal semantics, DDC, self-hosting, reproducibility verification, SBOM, signing) are unimplemented.

---

## 2. Repository Layout (actual vs. intended)

### Actual top-level contents
```
Omni/
├── CLAUDE.md               # standing instructions (falsified claims re: Stage B / interpreter path)
├── Cargo.toml              # workspace root: members = ["src/compiler"]
├── Cargo.lock              # <-- extraneous lockfile at repo root (added by main's unique commit 24fbf14)
├── LICENSE
├── README.md               # outdated status claims
├── SECURITY.md             # only on feature branch, not on main
├── simple.exe / simple.omni / simple.pdb        # generated build artifacts (untracked)
├── test_fn.o / test_fn.o.exe / test_fn.o.pdb / test_fn_link.exe / test_fn_link.pdb / test_fn.omni
├── omni_wrapper_20736_*.rcgu.o / *.cee89d0da33867da-cgu.0.rcgu.o
├── .claude/                # settings.local.json (secret-like file; constraint #1)
├── .remember/              # session artifacts
├── target/                 # build output
└── src/
    ├── interpret.py        # Python reference interpreter (ACTUAL location)
    ├── compiler/           # Rust crate
    │   ├── Cargo.toml
    │   ├── Cargo.lock
    │   ├── target/         # build output
    │   ├── debug_fn_link.exe/.pdb, debug_fn.omni, debug_test1.exe/.pdb/.omni, ...
    │   │                   # (many generated .exe/.o/.pdb/.omni test artifacts)
    │   ├── src/
    │   │   ├── lib.rs      # lexer, tokens, AST, type checker, compile() API
    │   │   ├── mir.rs      # MIR + builder + optimize()
    │   │   ├── lir.rs      # LIR (lowering not wired into codegen)
    │   │   ├── codegen.rs  # Cranelift lowering + object emission (Brif complete)
    │   │   ├── dwarf.rs    # DWARF v4 debug sections
    │   │   ├── main.rs     # CLI (--run --profile --target --pkg)
    │   │   ├── parser.rs   # recursive-descent parser
    │   │   ├── package.rs  # omni.toml + dep resolution
    │   │   └── profiling.rs # MIR profiling instrumentation
    │   └── tests/
    │       ├── conformance.rs (31 differential tests)
    │       └── e2e.rs (19 object/DWARF/profiling tests)
    └── runtime/
        └── runtime.rs      # builtin runtime (omni_print, omni_len, ...)
└── docs/
    ├── status.md           # claims Stage B Complete (falsified for main)
    ├── spec.md             # language spec (draft, does not match implemented subset)
    ├── compiler-design.md
    ├── requirements-register.md (Proposed, not accepted)
    ├── threat-model.md (Proposed)
    ├── tcb-inventory.md (Preliminary)
    ├── omni-perpetual-goal.md  # governing charter (v2.2.0) — source of truth for intent
    ├── stdlib-capability-matrix.md
    ├── bootstrap-research.md
    ├── evidence/README.md (no records yet)
    ├── tutorials/
    ├── api/
    └── decisions/          # 9 DEC records + process doc
```

### Key layout discrepancies
- **Reference interpreter:** `CLAUDE.md` (§2, §3, §4) on `main` says `src/interpreter/interpret.py`, but the actual file is `src/interpret.py`. The feature branch's `CLAUDE.md` corrects this to `src/interpret.py`.
- **Two `Cargo.lock` files:** one at repo root (from main commit `24fbf14`) and one in `src/compiler/`. Redundant.
- **Generated artifacts scattered at repo root and in `src/compiler/`** (`.exe`, `.o`, `.pdb`, `.obj`, rcgu object files) — these are build outputs, not source, and are gitignored, but they clutter the working tree.
- **`docs/omni-perpetual-goal.md`** exists (matches the intended layout). Good.
- **`docs/decisions/`** has 9 DEC records + `process-decisions.md`.
- **`docs/evidence/`** exists but contains **no evidence records** (README says "None yet").
- Missing relative to intended layout: no `.github/workflows/ci.yml` on `main` (only on feature branch).

---

## 3. Source-code audit (every file read in full)

### 3.1 `src/interpret.py` (Python reference interpreter) — 38 KB, ~1300 lines
- **Lexer:** Tokenizes numbers, strings, chars, booleans, `nil`, identifiers, keywords, operators, comments (`//` and `/* */`). Supports a large keyword set including many unimplemented features (`mut`, `for`, `match`, `struct`, `enum`, `pub`, `unsafe`, `trait`, `async`, `await`, `dyn`, `const`, `Self`, `loop`, etc.) — spec-stated but not implemented in the compiler.
- **Parser:** Recursive descent + Pratt precedence climbing. Builds AST (`Program`, `Item`, `FnItem`, `ModItem`, `UseItem`, `Stmt`, `Expr`). Path resolution supports `mod::item` (single segment) and deeper member access.
- **Interpreter:** Environment chain, module environments, function registry, `ReturnValue` control-flow exception.
- **Builtins (`_call`):** `print`, `len`, `type`, `int`, `float`, `str`, `bool`, `abs`, `min`, `max`. All implemented with real semantics matching `docs/spec.md` §6. `_is_truthy`: bool → value, nil → false, everything else → true.
- **`main()`:** reads a file, interprets, prints the final value (Number → `str(float)`, Bool → true/false, String → verbatim, Nil → `nil`).
- **Verdict:** This is the **source of truth for semantics**. Fully self-consistent and implements the documented builtin set. No compiler currently matches it for `len`/`type`/`str`/`print(string)` on `main`.

### 3.2 `src/compiler/src/lib.rs` — ~31.6 KB
- **Tokens:** `Number`, `Boolean`, `String`, `Char`, `Identifier`, `Keyword`, operators, delimiters, `EOF`. No percent/mod token in lexer output handling (`Slashes` used for `/`; `%` token `Percent` exists but is never emitted by the lexer — dead token).
- **Lexer:** `scan_token` handles single chars, operators (`+=`, `-=`, `*=`, `->` arrow), comparators, numbers (incl. exponent), strings (no escape handling), identifiers/keywords. **Bug:** `'}'` case calls `self.advance()` twice (consumes the brace AND the next char) — a latent lexer bug. `read_string` does not handle the closing quote at EOF gracefully. `keyword_or_identifier` maps `nil` → `Keyword("nil")` (correct; `print(nil)` supported).
- **AST:** `Expr` (Number, Boolean, String, Char, Nil, Variable, Unary, Binary, If, Loop, Block, Call) and `Stmt` (Let, Expr, Return, Block, If, While, Break, Continue, Fn, Mod, Use). Note: `Expr::If`/`Expr::Loop`/`Expr::Block` exist in the AST but the parser does NOT produce them (parser only produces statements, no expression-if/loop/block). Dead AST variants.
- **Type checker:** Hindley-lite. Recognizes all 10 builtins with correct return types. Variable lookup is a linear `Vec` scan (O(n)), no scoping/popping — variables never leave scope, so shadowing and block scoping are **not** soundly handled. All locations are `{start:0,end:0,line:0,column:0}` — no real source spans in diagnostics.
- **`compile()` API:** lex → parse → type check → MIR build → optimize → codegen → emit. Returns `Vec<u8>` object bytes. Public, documented.
- **Tests:** 25 unit tests (lexer, parser, type checker, MIR optimizations, LIR lowering, DWARF, profiling, package, codegen, compile API).
- **Verdict:** Functional for the implemented subset. Type checker lacks real scoping, source spans, and the parser dead-variants are unreachable. The `Percent` token is never emitted (mod operator unimplemented).

### 3.3 `src/compiler/src/parser.rs`
- Recursive descent. Parses `let`, `fn`, `mod`, `use`, `if`, `while`, `break`, `continue`, `return`, blocks, expressions with Pratt precedence.
- `fn_declaration` correctly consumes `LeftBrace` before `block_statement`. `finish_call` handles zero-arg calls.
- `Expr::If`/`Expr::Loop`/`Expr::Block` from lib.rs are **never produced** by this parser (only `Stmt::If`/`Stmt::While`). Expression-form if/loop/block are unimplemented.
- **Verdict:** Consistent within the statement subset. Does not implement the full spec grammar (no `match`, `for`, `struct`, `enum`, `const`, trait, etc.).

### 3.4 `src/compiler/src/mir.rs` — ~56.2 KB
- `Value` (Immediate/Register/Stack), `Immediate` (I64/I32/F64/F32/Bool/Nil/Label/Offset), `Inst` (full 3-address set incl. Mod, Le, Gt, Ge), `Block`, `Terminator` (Jump, JumpIf, Return, Break, Continue, Unreachable), `MirModule`.
- `MirBuilder::build`: lowers `Stmt` slice → `MirModule`. Collects `Stmt::Fn` bodies into a `functions` map for **inline-at-call-site** lowering. Tracks `last_block_value` for block-return semantics. `next_register` is globally unique.
- `emit_expr`: lowers literals, variables, unary/binary, calls. Builtin calls → `Inst::Call { func: "omni_*", ... }` (real runtime calls, NOT `Const 0` placeholders — this fixes the DEC-2026-12-21-001 gap on this branch). User-defined calls → `emit_inline_fn` (inlines body, binds params via `self.vars`, no `Bind` inst emitted).
- `optimize()`: constant folding, copy propagation, CSE, DCE to fixpoint.
- **Verdict:** Well-structured. Builtin calls lower to real runtime calls. `emit_inline_fn` is `#[allow(dead_code)]` but is used (via `emit_expr` Call arm). `Mod`/`Use` lower to no-ops (module system is compile-time only, deferred). The `MirBuilder.emit_block` helper is `#[allow(dead_code)]` and unused.

### 3.5 `src/compiler/src/codegen.rs` — ~32.5 KB
- `Codegen::new()` / `new_for_target(triple)`: Cranelift ISA + ObjectModule setup. Works for any target-lexicon triple.
- `compile_module(module, export_main)`: lowers ALL MIR blocks into one Cranelift function. Pre-declares all `Inst::Call` functions as imports. Uses `builder.ins().build(InstructionData::{Jump,Brif,Trap,...})` to fix the 0.110 API mismatches (`builder.br`, `builder.brz`, `builder.ins().unreachable()` unavailable). 
- **JumpIf lowering:** truthy-aware — nil and f64-zero are falsy; everything else truthy (matches interpreter `_is_truthy`). `Brif { blocks: [else_dest, then_dest] }` branches to then when NOT falsy. `layout_blocks` places then-target as fall-through successor.
- **Return:** uses `MultiAry { Opcode::Return }`. Terminator `None` → returns 0.
- **DWARF:** after `module.finish()`, calls `dwarf::emit_sections` to attach `.debug_info`/`.debug_abbrev`/`.debug_str`.
- **Verdict:** Complete and correct. Brif lowering works (build + tests pass). NaN-boxed type tags used for bool/nil. f64 arithmetic via bitcast→operate→bitcast; f64 comparisons via icmp. The only deficit vs. the interpreter: string values lower to `I64(0)` (indistinguishable from nil) — `print(string)` and `len`/`type`/`str` on strings are unimplemented here (deferred, needs string table).

### 3.6 `src/compiler/src/dwarf.rs`
- Hand-emits DWARF v4 `.debug_info`/`.debug_abbrev`/`.debug_str` for one CU + one subprogram `omni_main`. Round-trips through `object` crate + `gimli`. Unit tests + e2e test verify well-formedness.
- **Verdict:** Implemented correctly; incremental but functional.

### 3.7 `src/compiler/src/lir.rs`
- Register-based LIR (`Const`, `Add`/`Sub`/`Mul`/`Div`, `Eq`/`Ne`/`Lt`, `Neg`, `Not`, `Load`/`Store`, `Jump`, `BrIf`, `Return`, `Unreachable`, `Label`). `lower(MirModule) → LModule`.
- **Drops** `Mod`, `Le`, `Gt`, `Ge` (no-op) — matches codegen which handles them directly. `Call`/`Return`/`Bind`/`LoadLocal`/`Jump`/`JumpIfFalse`/`JumpIfTrue`/`Phi` produce no LIR (handled at MIR/terminator level).
- **Verdict:** LIR lowering exists but is **not wired into codegen** (codegen lowers MIR directly). `lower()` is called in e2e tests but its output is discarded (`let _lir =`). Dead-end IR.

### 3.8 `src/compiler/src/package.rs`
- `omni.toml` parsing, `find_manifest` (walks up dirs), `resolve_transitive` (local path deps), `cache_dir`/`.artifact_path` (`.omni/target/debug/<name>.o`), path-traversal rejection (`..` blocked), lockfile generation/verification, semver `version_satisfies`.
- **Verdict:** Phase 2/3 package foundation implemented. Wired into `--pkg` CLI. Tests pass.

### 3.9 `src/compiler/src/main.rs`
- CLI: `omni-compile <input.omni> [output.o] [--profile] [--run] [--pkg <manifest>] [--target <triple>]`.
- Duplicates the pipeline (lex/parse/type-check/MIR/optimize) inline instead of calling `omni_compiler::compile()` — code duplication with `lib.rs::compile`.
- `--run`: compiles runtime.rs via `rustc`, builds a wrapper calling `omni_main`, links with rustc as linker driver (`/SUBSYSTEM:CONSOLE`), runs the exe, prints stdout. Unique temp names (pid + counter) avoid Windows LNK1149 and parallel collisions.
- **Verdict:** Functional end-to-end. Duplication with `lib.rs::compile` is a minor maintainability smell.

### 3.10 `src/compiler/src/profiling.rs`
- `instrument(module)` inserts `Inst::Call { func: "__omni_profile_block", args: [fnv1a_64(block_id)] }` at the start of every block. FNV-1a 64-bit hash. Unit tests pass.
- **Verdict:** Implemented; zero overhead without `--profile`.

### 3.11 `src/compiler/tests/conformance.rs` — 31 differential tests
- Runs Python interpreter vs. compiler `--run`, compares stdout (strips trailing `\nnil`).
- Covers arithmetic, comparisons, `not`, `print`, booleans, `len`/`type`/`int`/`float`/`str`/`bool`/`abs`/`min`/`max` (interpreter-only for some), user-defined functions, modules, cross-compile `--target`, package manager wiring.
- **Verdict:** Good differential suite. 31 tests pass. Notes in comments acknowledge deferred items (comparison printing, len/type/str compiler rendering).

### 3.12 `src/compiler/tests/e2e.rs` — 19 object-emission tests
- Compiles source → object bytes; asserts non-empty. DWARF sections test round-trips through gimli and checks for `DW_TAG_subprogram` (0x2e). Profiling tests check `__omni_profile_block` import presence/absence.
- **Verdict:** All pass. Smoke-level (mostly "object emitted, non-empty"), not semantic.

### 3.13 `src/runtime/runtime.rs` — ~21.7 KB
- `omni_print`: matches NaN-boxed tags → prints `true`/`false`/`nil`/number. `format_f64` mimics Python `str(float)` (whole numbers show `.0`).
- `omni_len`: **stub, returns 0** (deferred; no string table).
- `omni_type`: returns type-tag-encoded i64 (`0x424F_4F4C` bool, `0x4E49_4C00` nil, `0x4E4D_4552` number for finite f64).
- `omni_int`: f64 truncate → i64 → f64 bits.
- `omni_float`: identity (correct only for f64 args).
- `omni_str`: **returns `TAG_NIL`** (stub; always nil).
- `omni_bool`: `v != 0 ? 1 : 0`.
- `omni_abs`/`omni_min`/`omni_max`: f64 bit-pattern ops.
- `__omni_profile_block` / `omni_profile_dump`: profiling runtime (Mutex<HashMap>, OnceLock).
- **Verdict:** `print`/`abs`/`min`/`max`/`bool` real. `len`/`type`/`str` are **stubs returning 0/nil** on `main`. This is the core Stage B gap.

---

## 4. Comparison against `docs/omni-perpetual-goal.md` (honest gaps)

The perpetual goal (v2.2.0) requires extensive work that is **not** in the codebase:

| Goal section | Required | Status |
|-------------|----------|--------|
| §2 Requirements hierarchy | Traceable requirements register with atomic IDs, lifecycle states (decision/implementation/verification/release) | `docs/requirements-register.md` exists but is `Proposed`, not accepted; no linkage to implementation/tests |
| §3 Quality bar | Memory/type safety, defined overflow, IEEE 754, determinism, reproducibility, traceability | Partially (IEEE 754 via f64; `int` truncation defined). Reproducibility not verified (no double-build CI). No formal semantics. |
| §3.1 Formal semantics | Formal models for evaluation, type soundness, ownership, effects, concurrency, etc. | **None** |
| §4 Governance/legal | License approval, contribution model, export control, privacy, trademark | License MIT pending confirmation. No contribution model documented. |
| §4.1 Compiler trust | TCB register per claim, bootstrap trust, DDC, miscompilation management, transformation correctness | `docs/tcb-inventory.md` Preliminary; no DDC; no miscompilation register |
| §6 Self-hosting | Stage 0-3, DDC, bit-identical Stage 2/3, independent reproduction, recovery | **Not started** |
| §7 Milestones | Stage A prerequisite; Stage B & C independent acceptance gates | Stage A done; Stage B claimed complete but `len`/`type`/`str` stubbed on `main`; Stage C not started |
| §8 Code/safety | No UB, defined overflow, panic-on-error, reproducible builds, exhaustive edge cases | Typed AST but no ownership/borrow checking despite spec claiming it; no panics; diagnostics lack source spans |
| §9 Development loop | Research → requirements → design → implement → verify → review → merge → re-baseline → reflect | Not systematized; no CI gates |
| §10 Agent roles | Independent review, role separation, merge authority | No review records in decision records (Reviewers: —) |
| §11 Repository/greenfield | One authoritative status doc, no inherited code, history protection | Multiple status docs conflict; `.claude/settings.local.json` present (secret risk) |
| §12 Reporting | Post-cycle reports with commit SHAs, evidence | Not practiced |
| §13 Goal maintenance | 6-month review, versioning | Not practiced |

### Language features in spec but NOT implemented
`match`, `for`, `struct`, `enum`, `trait`, `impl`, `unsafe`, `mut`, `pub` (visibility), `const`, `loop` (expression), `Result<T,E>`, `?`, references/borrowing (`&`/`&mut`), `Drop`, ownership model, generics, pattern matching, FFI, hex/octal/binary integer literals, raw strings, escape sequences in strings, Unicode identifiers/NFC normalization, source spans/diagnostics, `mod`/`use` real name resolution (compile-time only), string type at runtime.

---

## 5. Falsified document claims (verified against code)

| Document | Claim | Reality |
|----------|-------|---------|
| `CLAUDE.md` (§2, main) | Reference interpreter at `src/interpreter/interpret.py` | **False** — actual file is `src/interpret.py` |
| `CLAUDE.md` (§2, main) | Stage B **Complete** | **False on `main`** — `len`/`type`/`str` return 0 stubs (see `runtime.rs`, capability matrix) |
| `CLAUDE.md` (§10, main) | codegen `JumpIf→Brif` **BROKEN BUILD** | **False** — `cargo build` is clean; Brif lowering works |
| `CLAUDE.md` (§10, main) | Tests: 68 passing | **False** — 75 passing (25 unit + 31 conformance + 19 e2e) |
| `docs/status.md` | Stage B **Complete** | **False on `main`** — `len`/`type`/`str` deferred (capability matrix confirms) |
| `docs/status.md` | Known defects: `len`/`type`/`str` stubs return 0 | **True** (honest) |
| `docs/stdlib-capability-matrix.md` | `len`/`type`/`str` Deferred, stubs return 0 | **True** (honest — matches `runtime.rs`) |
| `README.md` | Stage "Project Genesis - In Progress" | **False** — Stage A is complete; the repo is past genesis |
| `READEME.md` | Codegen "Pending", Stdlib "Planned" | **False** — both implemented |
| Decision records | Reviewers filled in | **False** — all `Reviewers: —` (no independent review occurred, violating §10.1.6) |

The **feature branch** `feat/stdlib-len-type-str-fixed-packed-string` corrects these: it implements `len`/`type`/`str` end-to-end via packed-string NaN-boxing, updates `CLAUDE.md`/`status.md`/`capability-matrix`, adds CI workflow, `SECURITY.md`, `reproducible-builds.md`, and decision record `DEC-2026-12-22-001`. It is **not merged to `main`**.

---

## 6. Branch & git state

- Local branches: `main` (current, = `24fbf14`), `feat/stdlib-len-type-str-fixed-packed-string` (= `3e0b617`).
- Merge-base of main + feat: `ef2f33d`.
- `main` has 1 unique commit (`24fbf14`: "Agent Host changes for agents/exhaustive-codebase-audit (#1)") adding root `Cargo.lock`, `Cargo.toml` tweaks, and `.omni` test files.
- `feat` has commits `6fdc4b8` ("Agent Host changes for agents/exhaustive-codebase-audit") + `3e0b617` (stdlib packed-string) on top of shared history.
- Remotes: `origin/HEAD → origin/main`, `origin/main`, `origin/feat/stdlib-len-type-str-fixed-packed-string`, `origin/agents/exhaustive-codebase-audit`.
- `main` is up-to-date with `origin/main`; working tree clean.

Merge of `feat` into `main` will have **overlapping edits** to `codegen.rs`, `mir.rs`, `runtime.rs`, `status.md`, `CLAUDE.md`, `README.md` (both branches touch these from the shared base `ef2f33d`) and will require conflict resolution.

---

## 7. Reorganization plan

1. **Remove generated/build artifacts** from the working tree (untracked, gitignored): `.exe`, `.o`, `.pdb`, `.obj`, rcgu object files at root and under `src/compiler/`; `target/`, `src/compiler/target/`.
2. **Remove root `Cargo.lock`** (redundant with `src/compiler/Cargo.lock`) — keep only the crate-level lockfile.
3. **Align interpreter location:** keep `src/interpret.py` (correct); no move needed since CLAUDE.md on feature branch already documents this. Update main's `CLAUDE.md` accordingly.
4. **Consolidate docs:** keep `docs/` structure; no conflicting duplicate status docs.
5. **Do not touch** `.claude/settings.local.json` or `.remember/` (session/secret material; constraint #1 — do not commit, do not delete user work without authorization).

Note: reorganization of *source* files already matches the intended `CLAUDE.md` §3 layout (`src/compiler/src/{lib,mir,lir,codegen,dwarf,main,parser,package,profiling}.rs`, `src/compiler/tests/{conformance,e2e}.rs`, `src/runtime/runtime.rs`, `src/interpret.py`). No source reorg required beyond artifact cleanup.

---

## 8. Recommended next actions (priority order)

1. **Merge `feat/stdlib-len-type-str-fixed-packed-string` into `main`** (resolves the Stage B `len`/`type`/`str` gap; brings CI, SECURITY.md, reproducible-builds.md, DEC-2026-12-22-001). Delete local `feat` branch afterwards.
2. **Re-run `cargo build / test / fmt / clippy`** post-merge; fix any conflicts so all are clean.
3. **Correct `CLAUDE.md` / `docs/status.md` / `README.md`** to reflect reality: Stage B In Progress until `len`/`type`/`str` verified; Stage C Not Started; interpreter path `src/interpret.py`; 75 tests passing.
4. **Add real source-span diagnostics** and sound variable scoping (type checker currently has no scoping and all locations are zero).
5. **Implement `len`/`type`/`str` runtime** (already on feat branch) + string table so `print(string)` matches interpreter.
6. **Implement spec features missing from compiler** (`match`, `for`, `struct`, `enum`, ownership/borrowing, etc.) per the lifecycle: spec → interpreter → conformance test → compiler → decision record.
7. **Stand up Stage C** (Omni-written compiler, bootstrap Stage 0-3, DDC, LSP) and the assurance artifacts (requirements traceability, formal semantics, DDC evidence, SBOM, signing) required by the perpetual goal.
8. **Do not push** unless explicitly asked by the user (per constraint #4 / §7 push rules).
