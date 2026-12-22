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
| `print` | Mandatory | Yes (`omni_print`) | Numbers as `str(float)`; booleans as `true`/`false`; nil as `"nil"`; packed strings their text; `"number"`/`"string"` via TAG_TYPE_NUMBER/TAG_TYPE_STRING sentinels (NaN-boxed type tags) | `test_differential_print`, `test_differential_len_type_str` | Whole numbers show `.0`; string printing end-to-end via packed-string arms |
| `abs` | Mandatory | Yes (`omni_abs`) | `f64::from_bits(v).abs().to_bits()` | `test_differential_builtins` | End-to-end verified |
| `min` | Mandatory | Yes (`omni_min`) | `f64::min` on bit patterns | `test_differential_builtins` | End-to-end verified |
| `max` | Mandatory | Yes (`omni_max`) | `f64::max` on bit patterns | `test_differential_builtins` | End-to-end verified |
| `int` | Implemented | Yes (`omni_int`) | `f64` truncate→i64→f64 bits | `test_differential_builtins`, `test_differential_builtins_non_literal` | Literal args lowered inline; non-literal args use `omni_int` runtime |
| `float` | Implemented | Yes (`omni_float`) | i64→`f64` bits (identity for f64 args) | `test_differential_builtins`, `test_differential_builtins_non_literal` | Literal args lowered inline; non-literal f64 args are identity (correct since all Omni numbers are f64) |
| `len` | Implemented | Yes (`omni_len`) | Returns actual character count (`string_len` from packed-string bits 8-15, uncapped) as f64 bytes 2-5 | | Needs packed-string runtime; verified end-to-end |
| `type` | Implemented | Yes (`omni_type`) | Returns packed-string sentinel for `"number"`/`"string"` (6-char type names exceed pack limit) or packed-string text for `"bool"`/`"nil"`; printed via `omni_print` sentinel arms | `test_differential_len_type_str` | Uses TAG_TYPE_NUMBER/TAG_TYPE_STRING sentinels; verified end-to-end |
| `str` | Implemented | Yes (`omni_str`) | Returns packed-string text carrying the string representation; unpacks via `string_chars`/`format_f64` | `test_differential_len_type_str` | Verified end-to-end |
| `bool` | Implemented | Yes (`omni_bool` + print via NaN-boxed tags) | `v != 0 ? 1 : 0`; printed as `true`/`false` via NaN-boxed type tags | `test_differential_print` | Conversion + printing verified end-to-end |

## Deferred rationale

None - all Mandatory stdlib capabilities (`print`, `abs`, `min`, `max`, `int`, `float`, `bool`, `len`, `type`, `str`) are Implemented and verified by differential conformance tests against `src/interpreter/interpret.py`.

## Verification evidence

- `cargo test --test conformance`: differential tests for `print`, `abs`, `min`, `max`, `int`, `float`, `bool`, `len`, `type`, `str` pass against `src/interpreter/interpret.py`
- `test_differential_len_type_str`: 12 differential cases covering `len`/`type`/`str` end-to-end through the packed-string NaN-boxing calling convention

## Next actions

None - the full Mandatory standard library is complete. Remaining Stage B work is optional/enhancement (formatter, linter, LSP).
