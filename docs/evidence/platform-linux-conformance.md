# Platform Evidence — Linux x86_64 On-Target Conformance

**Date:** 2027-01-01 · **Commit:** `a049928` (branch `feat/linux-conformance-ci`, CI run `53109045251`, job `linux-execution` 164458632028)
**Evidence mode:** native execution on GitHub Actions ubuntu-latest (self-hosted CI VM).

## Procedure (CI job `linux-execution`, `.github/workflows/ci.yml`)

```powershell
cargo build                 # src/compiler
cargo test --lib            # 42/42
cargo test --test conformance   # 47 differential tests vs Python interpreter
./target/debug/omni-compile tests/validation/01_core/01_01_hello.omni /tmp/hello.exe
/tmp/hello.exe              # stdout == "Hello, World!"
./target/debug/omni-compile tests/validation/01_core/01_02_arithmetic.omni /tmp/arith.exe
/tmp/arith.exe | diff - <expected>
```

## Observed

| Step | Result |
|---|---|
| `cargo build` | success |
| `cargo test --lib` | 42 passed, 0 failed |
| `cargo test --test conformance` | 47 passed, 0 failed (differential compiler vs Python reference interpreter on Linux) |
| Compile `01_01_hello` | `compiled ... -> /home/runner/work/_temp/hello.exe (1504 bytes)` |
| Run hello | `output: Hello, World!` |
| Compile `01_02_arithmetic` | `compiled ... -> /home/runner/work/_temp/arith.exe (1768 bytes)` |
| Run arithmetic | `14.0 / 7.0 / 2.0 / 20.0` — exact stdout match via `diff` |
| Job total | 54 s |

## Tier promotion (charter §7)

Linux x86_64 promoted **Secondary → Primary-tier parity**: native compile/link/run + full on-target conformance suite evidenced on CI. Windows remains the primary development host; Linux is now a fully evidenced secondary configuration with native execution and differential conformance.

## Related fixes (same branch)

- `src/resource_limits.py`: `enforce_resource_limits()` no longer calls `ctypes.windll.kernel32` on Linux (job-object memory limit → `resource.setrlimit(RLIMIT_AS)`), fixing all 47 conformance tests crashing at setup with `AttributeError`.
- `src/compiler/tests/conformance.rs`: compiler binary path no longer hardcodes `.exe`; `.exe` only on Windows via `cfg!(target_os = "windows")`.
