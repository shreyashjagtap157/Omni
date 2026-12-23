# Omni Accessibility & Internationalization Baseline (Stage B)

**Last Updated:** 2026-12-23  
**Governing Charter:** `docs/omni-perpetual-goal.md` (§2, Stage B)

## 1. Accessibility Baseline
- **CLI & Diagnostics:** `omni-compile`, `omni-fmt`, `omni-lint`, `omni-doc`, and `omni-test` emit plain-text, screen-reader-friendly diagnostics on `stderr` without requiring color or cursor-positioning escape sequences.
- **LSP Integration:** `omni-lsp` emits standard LSP `textDocument/publishDiagnostics` JSON-RPC messages with exact `line`/`character` ranges, enabling editor assistive technologies to announce errors inline.

## 2. Internationalization (i18n) & Unicode Baseline
- **Source Encoding:** UTF-8 source files are decoded via Rust `char` iteration in `Lexer`.
- **Unicode & Locale Independence:** Non-ASCII identifiers and string literals are handled without panics (verified in `src/compiler/tests/stage_b_fuzz.rs`). Numeric parsing and formatting use locale-independent decimal rules.
- **Localized Messages:** Deferred for Stage B; all compiler diagnostics are currently in English.
