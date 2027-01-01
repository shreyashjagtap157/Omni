# Platform Evidence — Linux x86_64 Native Execution (Secondary tier)

**Date:** 2027-01-01 · **Commit:** `9913282`→ CI merge `0e9a139`/`00677bd` (platform-gated linker + CI job)
**Evidence mode:** native execution on GitHub Actions ubuntu-latest (GitHub-hosted VM). Cross-compilation evidence superseded (`docs/evidence/platform-linux-cross.md`).

## Procedure (CI job `linux-execution`, `.github/workflows/ci.yml`)

```powershell
cargo build                 # src/compiler
cargo test --lib            # src/compiler
./target/debug/omni-compile tests/validation/01_core/01_01_hello.omni /tmp/hello.exe
/tmp/hello.exe              # assert stdout == "Hello, World!"
./target/debug/omni-compile tests/validation/01_core/01_02_arithmetic.omni /tmp/arith.exe
/tmp/arith.exe | diff - <expected>
```

## Observed (run 53107090109, job 164452608818)

| Step | Result |
|---|---|
| `cargo build` | success |
| `cargo test --lib` | 42 passed, 0 failed (0.01 s) |
| Compile `01_01_hello` | `compiled ... -> /home/runner/work/_temp/hello.exe (1504 bytes)` |
| Run hello | `output: Hello, World!` |
| Compile `01_02_arithmetic` | `compiled ... -> /home/runner/work/_temp/arith.exe (1768 bytes)` |
| Run arithmetic (diff vs `14.0\n7.0\n2.0\n20.0\n`) | exact match, no diff output |
| Job total | 45 s |

## Tier promotion (charter §7)

Linux x86_64 promoted **Experimental → Secondary**: native execution on CI runner evidenced (compile+link+run + exact stdout). Remaining for Primary promotion: on-target conformance suite on Linux CI, plus self-hosting/chain verification on Linux if Linux becomes a release target.
