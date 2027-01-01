# Platform Evidence — Linux x86_64 Cross-Compilation (Experimental)

**Date:** 2027-01-01 · **Commit:** `262f6fd` (main; compiler unchanged since `cd94ecb`)
**Evidence mode:** cross-compilation only (object emission on Windows host). Not native execution, not emulation. Per goal §3, this does **not** establish that generated programs run correctly on Linux.

## Procedure

```powershell
.\target\debug\omni-compile.exe examples/beginner_hello.omni target/linux_hello.o --target x86_64-unknown-linux-gnu
# repeated identically for a second output
```

## Observed

- Exit 0; object 1,456 bytes.
- ELF magic `127,69,76,70`; `e_machine=62` (x86-64); `e_type=1` (REL relocatable).
- SHA256 `FE85AE53AF9F22DA69766776536A8F2E8F6967C0D71F1428FCED73E79CF0CDF4` — identical on recompile (deterministic).
- Host (Windows COFF) object for same source: 779 bytes, COFF machine header — distinct format as expected.

## Tier disposition (charter §7)

**Experimental.** Promotion requires linking+executing on Linux (native, VM, or CI runner) with recorded environment, plus the conformance suite on that target. Until then no Linux runtime-correctness claim is made. Linking via rustc/MSVC on this host cannot produce a runnable Linux executable; CI Linux runners are the upgrade path (fuzz-smoke already runs there for fuzz targets, not program execution).
