# Evidence Record: Stage B Standard Library Conformance Tests

**Version:** 1.0.0  
**Status:** Passed  
**Claim:** Builtins `print`/`abs`/`min`/`max`/`int`/`float`/`bool`/`len`/`type`/`str` produce output matching the Python reference interpreter (differential conformance)

| Claim/Requirement ID | Source Commit | Toolchain | Environment | Procedure | Expected vs Observed | Status |
|----------------------|---------------|-----------|-------------|-----------|----------------------|--------|
| DL-STD-001 (print) | `main` @ 4036489 | rustc 1.85.0, cranelift 0.110.3, python3 3.10+ | Windows 11 x64, VS Code terminal | `cargo test --test conformance test_differential_print` | Interpreter stdout matches compiled executable stdout (after `\nnil` stub) | Passed |
| DL-STD-002 (abs/min/max) | `main` @ 4036489 | same | same | `cargo test --test conformance test_differential_builtins` | Interpreter stdout matches compiled executable stdout | Passed |
| DL-STD-003 (int/float/bool) | `main` @ 4036489 | same | same | `cargo test --test conformance test_differential_builtins test_differential_builtins_non_literal` | f64 bit pattern conversions match | Passed |
| DL-STD-004 (len/type/str) | `main` @ 4036489 | same | same | `cargo test --test conformance test_len test_type test_str test_differential_len_type_str` | All pass with packed-string NaN-boxing | Passed |
| DL-COMPILE-001 | `main` @ 4036489 | rustc 1.85.0 | Windows 11 x64 | `cargo build` | Clean compilation, no errors | Passed |
| DL-FMT-001 | `main` @ 4036489 | rustfmt 1.85.0 | Windows 11 x64 | `cargo fmt --check` | No formatting issues | Passed |
| DL-CLIPPY-001 | `main` @ 4036489 | clippy 0.1.5 | Windows 11 x64 | `cargo clippy --all-targets -D warnings` | No warnings as errors | Passed |
| DL-TEST-001 | `main` @ 4036489 | 76 tests | Windows 11 x64 | `cargo test` | 76 passed, 0 failed (25 unit + 31 conformance + 20 e2e) | Passed |

**Evidence location:** `docs/evidence/standard-library/` (this directory).

**Notes:**
- Differential tests compare Python interpreter output (`src/interpret.py`) against compiled executable output (`--run` links runtime and executes).
- `len`/`type`/`str` implementation via packed-string NaN-boxing (DEC-2026-12-22-001) enables string literals to be rendered at runtime.
- The type checker now uses proper scope scoping (function/mod scopes push child environments matching the interpreter).