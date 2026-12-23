# Stage C: Self-Hosting & Compiler Trust Plan

**Date:** 2026-12-23  
**Governing Charter:** `docs/omni-perpetual-goal.md` (§6, §7 Stage C)

## 1. Bootstrap Chain
- **Stage 0:** Rust-based `omni-compile` (`src/compiler/`), compiled with MSVC + `rustc`.
- **Stage 1:** `src/bootstrap/omni_stage1.omni` compiled by Stage 0.
- **Stage 2:** `omni_stage1` compiling `src/bootstrap/omni_stage1.omni`.
- **Stage 3:** Stage 2 compiling `src/bootstrap/omni_stage1.omni` (must be bit-identical to Stage 2).

## 2. Diverse Double-Compiling (DDC)
- Independent trust root comparison planned between Stage 0 (Cranelift/Rust) and an independent reference compiler/interpreter (`src/interpret.py`).
