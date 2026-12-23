---
description: Codebase audit truth-stance and synchronous test execution guardrails
---

# Audit & Testing Guardrails

1. **Verify against code, not docs:** Never treat `README.md`, `CLAUDE.md`, `docs/status.md`, or prior audit reports as authoritative truth. Always verify claims directly against source files and fresh `cargo test` output.
2. **Synchronous test runs when requested:** When the user asks not to run a test in the background, use the maximum `WaitMsBeforeAsync` (10000ms) and avoid `IsDaemon: true`.
