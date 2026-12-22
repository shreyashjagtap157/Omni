# Security Policy

## Supported Versions

| Version | Supported |
|---------|-----------|
| 1.0.0-alpha (current) | ✅ |

Earlier releases are not supported.

## Reporting a Vulnerability

Omni is a safety-critical systems language project. Report security vulnerabilities responsibly:

1. **Do not** create public GitHub issues for suspected security vulnerabilities.
2. Email the project maintainer with details (steps to reproduce, affected component, version, impact assessment).
3. Allow a reasonable remediation window (target: 90 days) before public disclosure.

### Preferred contact

Use the repository's Security tab or contact the project owner directly. Do not paste exploit code, credentials, or sensitive data into comments or issues.

## Disclosure Process

1. **Acknowledgment**: within 7 business days of receipt.
2. **Triage**: severity assessed against CVSS v3.1; safety-critical impact (compiler correctness / codegen bugs) treated as highest severity.
3. **Fix development**: patch prepared on a private branch; tested via `cargo test` + conformance suite.
4. **Public advisory**: published after fix lands in `main`, with CVE requested if appropriate.
5. **Credit**: reporters credited unless anonymity is requested.

## Scope

In scope:
- Native Rust compiler code generation correctness (miscompilation is a security issue).
- Type checker soundness (unsoundness can lead to memory-safety violations in generated code).
- Reference interpreter correct semantics (differential testing source of truth).
- Dependency supply chain (Cargo dependencies pinned via `Cargo.lock`).

Out of scope:
- Issues in third-party tools (Rust toolchain, Cranelift, Python interpreter) — report upstream to their maintainers.
- Denial of service via resource-exhausting source files (no resource limits are implemented yet).

## Safe harbor

Good-faith security research is welcome and will not be subject to legal action, provided you:

- Do not access data beyond your own test projects.
- Do not degrade service availability for others.
- Follow this disclosure process.
