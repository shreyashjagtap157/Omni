# Omni Standard Library Capability Matrix

**Stage:** Stage B — Production Platform  
**Status:** Draft (baseline for the Production Release Profile)  
**Owner:** Project owner / Compiler engineer  
**Source of truth:** `src/compiler/src/mir.rs` (MIR lowering), `src/runtime/runtime.rs` (runtime), `src/compiler/tests/conformance.rs` (differential tests)

## Conventions

Dispositions (per goal §7): Mandatory / Optional / Experimental / Deferred / Excluded.

Per goal §8 implementation integrity: stubs, placeholders, no-op implementations, and hard-coded results must never be represented as functional capabilities. A capability is "Implemented" only when it has real lowering + real runtime behavior verified by differential conformance tests against the Python reference interpreter.

## Capability matrix

| Capability | Disposition | Implemented in compiler | Runtime behavior | Differential test | Notes |
|---|---|---|---|---|---|
| `print` | Mandatory | Yes (`omni_print`) | Numbers as `str(float)`; booleans as `true`/`false`; nil as `"nil"` (NaN-boxed type tags) | `test_differential_print` | Whole numbers show `.0`; string printing deferred (no type tags yet) |
| `abs` | Mandatory | Yes (`omni_abs`) | `f64::from_bits(v).abs().to_bits()` | `test_differential_builtins` | End-to-end verified |
| `min` | Mandatory | Yes (`omni_min`) | `f64::min` on bit patterns | `test_differential_builtins` | End-to-end verified |
| `max` | Mandatory | Yes (`omni_max`) | `f64::max` on bit patterns | `test_differential_builtins` | End-to-end verified |
| `int` | Implemented | Yes (`omni_int`) | `f64` truncate→i64→f64 bits | `test_differential_builtins`, `test_differential_builtins_non_literal` | Literal args lowered inline; non-literal args use `omni_int` runtime |
| `float` | Implemented | Yes (`omni_float`) | i64→`f64` bits (identity for f64 args) | `test_differential_builtins`, `test_differential_builtins_non_literal` | Literal args lowered inline; non-literal f64 args are identity (correct since all Omni numbers are f64) |
| `len` | Deferred | No (stub: returns 0) | Always returns 0 | None | Needs string-length runtime |
| `type` | Deferred | No (stub: returns 0) | Always returns 0 | None | Needs type-tag runtime |
| `str` | Deferred | No (stub: returns 0) | Always returns 0 | None | Needs string-render runtime |
| `bool` | Implemented | Yes (`omni_bool` + print via NaN-boxed tags) | `v != 0 ? 1 : 0`; printed as `true`/`false` via NaN-boxed type tags | `test_differential_print` | Conversion + printing verified end-to-end |

## Deferred rationale

- `int`/`float`: Implemented — `int` truncates f64 bit patterns via `omni_int`; `float` is identity for f64 args (correct since all Omni numbers are f64). Literal args are lowered inline by codegen; non-literal args use the runtime functions (verified by `test_differential_builtins_non_literal`).
- `len`/`type`/`str`: Stubs return 0 unconditionally — no real computation. Requires string representation and type-tag infrastructure in the calling convention.
- `bool` printing: `omni_bool` computes correctly, but `print(true)` prints the i64 `1` bit pattern as an f64, not `"true"`. Requires type tags in the calling convention (see `DEC-2026-12-21-001`).

## Verification evidence

- `cargo test --test conformance`: differential tests for `print`, `abs`, `min`, `max` pass against `src/interpreter/interpret.py`
- Interpreter-only tests cover `len`, `type`, `int`, `float`, `str`, `bool` semantics (no compiler counterpart yet)

## Next actions

1. Implement real runtime for `int`/`float` (f64↔i64 conversion on bit patterns) — done.
2. Implement `len`/`type`/`str` with string representation + type tags — deferred (cranelift 0.110 has no `symbol_value` IR instruction, so pointer-based strings are blocked).
3. `print(bool)` printing done via NaN-boxed type tags (DEC-2026-12-21-002); `print(string)` deferred.
4. Add differential conformance tests for each once implemented; move disposition to Implemented.
