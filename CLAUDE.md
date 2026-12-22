# Omni — Project Instructions (CLAUDE.md)

## 1. Purpose of this file

This file is the standing instruction set for every person and every AI agent (sub-agent, specialist agent, persona-driven agent) working on the Omni programming language project. It defines the project identity, architecture, agent professions/personas/roles, development lifecycle, milestones and phases, git workflow, code and safety standards, and constraints. Read it in full before starting work. When in doubt, defer to this file and to `docs/status.md`.

> **Highest goal:** Completion of the Omni programming language — a statically-typed, safety-critical language — with a native Rust/Cranelift compiler and a Python reference interpreter, progressing through defined milestones and phases to a production-grade, self-hosting toolchain.

---

## 2. Project identity

| Field | Value |
|---|---|
| Name | Omni |
| Description | Statically-typed programming language for safety-critical applications (memory safety, type safety, deterministic behavior, defined overflow, IEEE 754, reproducible builds) |
| Repo path | `C:\Users\siddh\Downloads\ABC\Omni` |
| GitHub | `https://github.com/shreyashjagtap157/Omni` (private) |
| Default branch | `main` |
| License | MIT (pending confirmation per `docs/status.md` §4) |
| Bootstrap language | Rust |
| Codegen framework | Cranelift 0.110 (cranelift-codegen, cranelift-frontend, cranelift-module, cranelift-object) |
| Target lexicon | target-lexicon 0.12 (`Triple::host()`) |
| Reference interpreter | Python 3.10+, `src/interpret.py` |
| Stage A | Complete (working core language; lexer, parser, type checker; 25 unit tests) |
| Stage B | In Progress (production platform; codegen + object emission + DWARF + profiling + package wiring complete; full standard library incl. len/type/str implemented & verified end-to-end) |
| Stage C | Not Started (self-hosting and compiler trust) |

---

## 3. Repository layout

```
Omni/                                         # project root
├── CLAUDE.md                                 # this file — standing instructions
├── README.md                                 # project overview & quick start
├── LICENSE                                   # MIT (pending confirmation)
├── Cargo.toml                                # Rust workspace root
├── src/
│   ├── interpret.py                          # Python reference interpreter
│   ├── runtime/
│   │   └── runtime.rs                        # builtin runtime (omni_print, omnis_*, profiling)
│   └── compiler/                             # Rust native compiler crate
│       ├── Cargo.toml                        # compiler crate manifest
│       ├── Cargo.lock
│       ├── src/
│       │   ├── lib.rs                        # lexer, tokens, AST, type checker, compile() API (+ unit tests)
│       │   ├── mir.rs                        # MIR + MirBuilder + optimize()
│       │   ├── lir.rs                        # LIR register-based IR (lowering not wired into codegen)
│       │   ├── codegen.rs                    # Cranelift lowering + object file emission
│       │   ├── dwarf.rs                      # DWARF v4 debug section emission
│       │   ├── main.rs                       # CLI: --run --profile --target --pkg
│       │   ├── parser.rs                     # recursive-descent parser (+ unit tests)
│       │   ├── package.rs                    # omni.toml manifest + dependency resolution
│       │   └── profiling.rs                  # MIR profiling instrumentation
│       └── tests/
│           ├── conformance.rs                # differential tests vs Python interpreter (31 tests)
│           └── e2e.rs                        # end-to-end object/DWARF/profiling tests (19 tests)
├── docs/
│   ├── status.md                             # stage milestones & acceptance criteria
│   ├── spec.md                               # language specification (grammar, semantics)
│   ├── compiler-design.md                    # compiler architecture & implementation plan
│   ├── requirements-register.md
│   ├── threat-model.md
│   ├── tcb-inventory.md
│   ├── omni-perpetual-goal.md                # governing project charter (v2.2.0)
│   ├── stdlib-capability-matrix.md
│   ├── bootstrap-research.md
│   ├── evidence/
│   └── decisions/                            # architecture decision records (9 DEC records)
├── docs/tutorials/                           # getting-started, language-basics, compiler-development
└── docs/api/                                 # compiler-api, standard-library (planned)
```

---

## 4. Build, test, and run commands

Run all Rust commands from `src/compiler/`.

```
# Build (debug)
cargo build

# Build (release)
cargo build --release

# Full test suite (lib + integration)
cargo test

# Library unit tests only
cargo test --lib

# Conformance / differential tests vs Python interpreter
cargo test --test conformance

# A single test
cargo test <test_name> -- --nocapture

# Generate docs
cargo doc --no-deps

# Run the Python reference interpreter on a source file
python3 src/interpret.py path/to/file.omni

# Check formatting
cargo fmt --check

# Run clippy lints
cargo clippy --all-targets -- -D warnings
```

Pre-flight checklist before any commit: `cargo build`, `cargo test`, `cargo fmt --check`, `cargo clippy`.

---

## 5. Sub-agents: specialized professions, personas, and roles

Whenever a task needs doing, spawn a sub-agent whose role matches the work. Use the smallest useful scope (one file, one test, one fix). Do not delegate work you can settle in one call; do not spawn several agents for work one call settles.

### Agent registry

| Role / persona | When to invoke | Typical scope |
|---|---|---|
| `code-modernization:code-reviewer` | Review a change for bugs, logic errors, security issues, convention adherence before committing | Any changed file; full diff review |
| `code-modernization:code-simplifier` | Refactor recently modified code for clarity while preserving behavior | Recently edited files |
| `code-modernization:test-engineer` | Add characterization, contract, or equivalence tests before/after a rewrite | Test files; conformance suite |
| `feature-dev:code-architect` | Design a new feature architecture: files to create/modify, data flow, build sequence | New language feature, new compiler pass |
| `feature-dev:code-explorer` | Trace execution paths, map architecture layers, document dependencies | Unknown code areas, trace a flow |
| `general-purpose` | Research a keyword/file across many files when the first match is uncertain | Cross-repo lookup |
| `code-modernization:security-auditor` | Security debt scan: OWASP Top 10, CWE, dependency CVEs, secrets, injection | Before modernizing or releasing |
| `claude-security:claude-security` | Full security scan end to end producing patch files | Security review cycles |

### How to invoke

```
Agent({
  subagent_type: "<role from registry above>",
  description: "<3-5 word task summary>",
  prompt: "<brief: goal, what's already ruled out, relevant files, done criteria>"
})
```

Brief every agent with: (1) the goal, (2) what is already ruled out, (3) relevant file paths, (4) what "done" looks like. One agent per independent task. Agents run concurrently when independent.

### Persona guidance for safety-critical work

When the task touches the compiler, codegen, type checker, or interpreter, the acting persona must adopt the **safety-critical systems engineer** mindset:

- Assume every change can silently change generated code semantics.
- Prefer explicit over implicit; reject undefined behavior.
- Every new feature must have: spec entry, interpreter implementation first, conformance test, then compiler implementation.
- Differential testing (Rust compiler vs Python interpreter) is the source of truth for semantics.
- Document every design decision in `docs/decisions/`.

---

## 6. Development lifecycle — phases and milestones

### Phase 0 — Project Genesis (complete)
Language spec, reference interpreter, compiler design doc, Rust framework with lexer/parser/type checker.

### Stage A — Working Core (complete)
- [x] Language specification finalized (`docs/spec.md`)
- [x] Reference interpreter passes conformance tests
- [x] Native compiler framework: lexer, parser, type checker
- [x] MIR implementation (three-address code IR)
- [x] Conformance/differential test suite established
- [x] Cranelift backend integration
- [x] Object file emission

Evidence: 76 tests passing (25 unit + 32 conformance + 19 e2e), build clean, fmt clean, clippy clean.

### Stage B — Production Platform (in progress)
- [x] Full standard library (builtins implemented: print/abs/min/max/int/float/bool/len/type/str; all end-to-end verified via differential conformance tests vs the Python reference interpreter)
- [x] Optimized code generation (MIR optimizations to fixpoint: constant folding, copy propagation, CSE, DCE; LIR drops Le/Gt/Ge/Mod no-ops — matches codegen handling directly)
- [x] Debug information (DWARF) — emitted and end-to-end verified via gimli round-trip
- [x] Profiling support — `--profile` flag + MIR instrumentation + runtime consumer wired
- [x] Package manager integration — wired into end-to-end builds (`--pkg` resolves deps, compiles to `.omni/target/debug/<name>.o`, links all objects)
- [x] Complete `JumpIf` → `Brif` branch lowering in `codegen.rs`

### Stage C — Self-hosting and Compiler Trust (in progress)
- [ ] Compiler written in Omni
- [x] Cross-compilation support — `--target <triple>` CLI flag; codegen `new_for_target` targets any target-lexicon triple; host triple verified via conformance test
- [ ] Bootstrap verification
- [ ] Compiler-as-library API
- [ ] IDE tooling (LSP)

### Phase cadence
1. Spec change → `docs/spec.md`
2. Implement in Python interpreter first (`src/interpret.py`)
3. Add conformance test (`src/compiler/tests/conformance.rs`)
4. Implement in Rust compiler (`src/compiler/src/`)
5. Add decision record (`docs/decisions/`)
6. Update `docs/status.md` acceptance criteria
7. Build + test + fmt + clippy → commit → push (only when user asks)

---

## 7. Git workflow — commit to remote properly

### Branch rules
- Work on a feature branch off `main` unless the task is a trivial fix directly on `main`.
- Branch naming: `<type>/<short-description>` e.g. `feat/codegen-brif-lowering`, `fix/brz-unreachable`, `docs/claude-md`.
- Never commit directly to `main` for feature work; use PRs.

### Commit rules
```
# Stage only files you changed
git add <specific files>

# Commit
git commit -m "<type>: <short summary>

<body explaining why and what>

Co-Authored-By: Claude Code <noreply@anthropic.com>"
```

Commit types: `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `perf`, `security`.

### Push rules
- Push only when the user asks ("Update the remote git repo properly as well", "push", "commit and push").
- `git push origin <branch-name>` — never force-push to `main`.
- Do not make the private repo public.
- Do not commit secrets: `.env`, `credentials.json`, `.claude/settings.local.json`, `*.pem`, `*.key`, `id_*`.

### Pre-commit verification (run from `src/compiler/`)
```
cargo build
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

---

## 8. Code and safety standards (enterprise / space / military grade)

### Safety-critical mandates
- No undefined behavior from type errors; memory safety guaranteed at compile time.
- Defined overflow behavior; IEEE 754 compliance; panic-on-error semantics.
- Deterministic, reproducible builds with pinned toolchain versions.
- Exhaustive handling of all edge cases; no silent fallthrough.

### Code style
- Follow existing code style in the file being edited.
- Document public items; comment the "why", not the "what".
- Keep diffs small and scoped to one concern.
- Every public function/item needs a doc comment.

### Testing mandates
- Differential/conformance testing: Rust compiler output must match Python interpreter output.
- Unique temp files per test invocation (Windows-safe names — no `=`, `<`, `>`).
- No shared mutable state between tests.
- Tests must pass on Windows (host platform).

---

## 9. Constraints (verbatim — do not violate)

1. Do not commit files that likely contain secrets (`.env`, `credentials.json`, `.claude/settings.local.json`).
2. License: MIT to be confirmed per §4 of `docs/status.md`.
3. GitHub repo `shreyashjagtap157/Omni` is private — do not make it public.
4. Push changes to `origin/main` only when the user asks.
5. Reduce content shown outside thinking blocks to a minimum (file operations, command executions, and tool calls only; no narration).

---

## 10. Current in-flight work

### `src/compiler/src/codegen.rs` — JumpIf → Brif branch lowering (COMPLETE)

`compile_module` lowers all MIR blocks into a single Cranelift function using `InstructionData::Brif` along with `build`/`seal_block`/`finalize`. NaN-boxed type tags (bool/nil), truthy-aware `Not`/`JumpIf`, and nil literal support are implemented.

### Status
- Build: clean (no errors).
- Tests: 76 passing (25 unit + 32 conformance + 19 e2e); fmt clean; clippy clean.
- `docs/status.md`: Stage A Complete, Stage B In Progress.
- `print(nil)`: lexer/parser keyword + codegen tag support implemented (DEC-2026-12-21-003).
- Packed-string NaN-boxing bit-layout overhauled: `MAX_PACKED_CHARS` reduced to 4 (chars in bits 16-47, tag bytes 6-7 preserved), actual (uncapped) length stored in bits 8-15, and 6-char type names `"number"`/`"string"` emitted as `TAG_TYPE_NUMBER`/`TAG_TYPE_STRING` sentinels. Fixed `print(type(42))` garbling (`"numbõ\u{7f}"`) caused by tag/data bit overlap.

---

## 11. Definition of done for any task

- [] `cargo build` clean (no new errors)
- [ ] `cargo test` passes (all unit + conformance)
- [ ] `cargo fmt --check` clean
- [ ] `cargo clippy --all-targets -- -D warnings` clean
- [ ] Spec updated if language changed
- [ ] Interpreter implemented first if semantics changed
- [ ] Conformance test added/updated
- [ ] Decision record added if architecture changed
- [ ] `docs/status.md` acceptance criteria updated
- [ ] Committed on a feature branch (not pushed unless user asks)

---

## 12. How to use these instructions

- Every agent and every human: read §1–§9 before starting.
- Match the task to a role in §5; spawn that agent with a tight brief.
- Follow the lifecycle in §6; verify with §4; commit per §7; meet the bar in §11.
- When the highest goal (language completion) advances a milestone, update `docs/status.md` and this file.
