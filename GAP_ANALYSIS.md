# Omni Gap Analysis (vs. C, Go, Rust, Python)

**Date:** 2026-12-24
**Baseline:** `omni-compile` v0.1.0-alpha (Cranelift 0.110) + `src/runtime/runtime.rs`

## 1. Language & Semantics Gaps
| Area | Current Omni Status | Gap vs. C / Go / Rust / Python |
|---|---|---|
| **Numeric / NaN-boxing** | All numbers are `f64`; `TAG_BOOL_FALSE` (`0x7FF0_0000_0000_0000`) collides with IEEE 754 `+inf` | Needs distinct tag bits or separate `i64`/`f64` representation |
| **Loops (`while` / `for`)** | `codegen.rs` resets `defined` per block; cross-block loop variables read `0` | Needs SSA phi nodes or persistent Cranelift `Variable`s across blocks |
| **Recursion & Control Flow** | `if` with early `return` + recursive `call` returns `0.0` | Needs proper SSA value/block handling in `MirBuilder` + `codegen.rs` |
| **Closures & First-Class Functions** | Not implemented | Required for functional patterns & callbacks |
| **Generics & Traits** | Parsed & partially type-checked; not lowered to MIR/codegen | Required for generic collections & abstractions |
| **Structs & Enums** | Parsed & type-checked; not lowered to MIR/codegen | Required for user-defined data types |
| **Error Handling** | `omni_ok` / `omni_err` / `omni_is_ok` / `omni_unwrap` in runtime; no `try`/`catch` or `?` operator | Needs language-level `Result` / `?` lowering |

## 2. Standard Library & Runtime Gaps
- **Data Structures:** Arrays (`[1, 2, 3]`), strings, maps (`omni_map_*`), sets (`omni_set_*`) exist in `runtime.rs`, but map/set/slice/split/join/regex syntax & stdlib bindings are incomplete.
- **File I/O & OS:** `omni_file_read`, `omni_file_write`, `omni_dir_list`, `omni_env_get`, `omni_env_args`, `omni_proc_run` exist in `runtime.rs`; streaming I/O, binary I/O, and JSON/CSV parsers are missing.
- **Networking & Concurrency:** `omni_tcp_*`, `omni_udp_bind`, `omni_thread_spawn`/`join`, `omni_mutex_*`, `omni_atomic_*`, `omni_channel_*` exist in `runtime.rs`; HTTP, DNS, TLS, and async/await are missing.

## 3. Tooling & Ecosystem Gaps
- **REPL & Debugger:** No interactive REPL; DWARF v4 emits CU/subprogram/base_type/line header, but no per-line/local-variable location tables.
- **Self-Hosting:** `src/bootstrap/omni_stage1.omni` is a stub; compiler is written in Rust.
