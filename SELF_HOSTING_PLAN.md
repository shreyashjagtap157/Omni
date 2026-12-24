# Omni Self-Hosting Plan

**Goal:** Rewrite the Omni compiler in Omni and bootstrap Stage 1 → Stage 2 → Stage 3 with bit-identical Stage 2/3 outputs and DDC trust verification.

## Ordered Prerequisites (Blockers)

1. **Cross-Block SSA Variables (`codegen.rs` & `mir.rs`):**
   - Persist Cranelift `Variable` definitions across basic blocks (instead of resetting `defined` per block) so `while`/`for` loops and `if` branches with `return` work reliably.
2. **NaN-Boxing Collision Fix (`codegen.rs` & `runtime.rs`):**
   - Separate `TAG_BOOL_FALSE` from IEEE 754 `+inf` (`0x7FF0_0000_0000_0000`) so arithmetic (`1 / 0`) and booleans never collide.
3. **Structs, Enums, and Pattern Matching Lowering (`mir.rs` & `codegen.rs`):**
   - Lower `Stmt::Struct`, `Stmt::Enum`, `Expr::FieldAccess`, and `Expr::Match` into memory-backed layouts so AST nodes, Tokens, and IR instructions can be represented in Omni.
4. **First-Class Strings, Arrays, and Maps in Language Syntax:**
   - Expose `str_slice`, `str_concat`, `arr_new`/`push`/`get`, and `map_new`/`set`/`get` cleanly in Omni source so the lexer, parser, and symbol tables can be written in Omni.
5. **File I/O & CLI Args (`omni_file_read`, `omni_file_write`, `omni_env_args`):**
   - Wire into `MirBuilder` so the self-hosted compiler can read `.omni` files and emit `.o` files.
6. **Bootstrap Stage 1 (`src/bootstrap/omni_stage1.omni`):**
   - Implement lexer → parser → typechecker → MIR/codegen in Omni, compile with Rust Stage 0, then self-compile Stage 2 and Stage 3 and verify bit-identity.
