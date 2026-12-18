# Omni Threat Model
Version: 1.0.0
Status: Proposed
Owner: Project owner

## Asset and Objective Scope
Primary assets:
- Compiler source code and generated binaries
- Standard library implementation
- Bootstrap chain integrity
- Build artifacts and signatures

Intended use: Safety-critical, aerospace, defense, enterprise contexts.

## Threat Model

### Trust Boundaries
1. **Source Input** (Untrusted) → Compiler Parser/Frontend
2. **Compiler Frontend** (Trusted) → Middle-end/Backend
3. **Bootstrap Compiler** (Partially Trusted) → Self-hosting
4. **Build Infrastructure** (Partially Trusted) → Artifact Generation
5. **Release Artifacts** (Trusted output) → End users

### Attack Surfaces
- Parser/compiler denial of service (large/malformed inputs)
- Compiler compromise leading to malicious codegen
- Bootstrap chain compromise (Stage 0-3)
- Macro/compile-time execution abuse
- Excessive resource consumption during compilation
- Unauthorized filesystem/network access in compile-time code
- Dependency substitution in build chain
- Build environment compromise
- Artifact tampering or signature hijacking

### Initial Assumptions
- Bootstrap compiler (Stage 0): Source available, provenance to be documented
- Build environment: Host OS and toolchain partially trusted
- Developer workflow: Users may run arbitrary build commands
- Package dependencies: External, require pinning and verification
- Signing infrastructure: Not yet established

## Trust Computing Base (TCB) Register - Preliminary

| Component | Purpose | Trust Level | Verification Method |
|-----------|---------|-------------|---------------------|
| Stage 0 compiler | Initial bootstrap | Partial | Provenance, rebuild |
| Compiler source | Implementation | Full | Code review, testing |
| Build toolchain | Compilation/linking | Partial | Reproducibility |
| Sysroot | Platform headers/libs | Partial | Hash verification |
| Dependencies | External packages | Partial | SBOM, signature verification |
| CI runners | Build automation | Partial | Isolation, audit |
| Signing keys | Artifact authentication | High | HSM, rotation policy |

## Mitigation Strategies
- Diverse Double-Compiling (DDC) for bootstrap verification
- Reproducible builds for artifact integrity
- SBOM and dependency pinning
- Gradual trust expansion from Stage 0 upward
- Independent reviewer requirement for high-risk changes

## Risk Register
See docs/risk-register.md for detailed likelihood/impact assessment.

## Residual Risks
- Bootstrap compiler compromise: If Stage 0 is compromised, all downstream builds inherit untrusted behavior
- Build environment: Cannot fully defend against compromised host OS
- Macro execution: Compile-time code execution by design, limited by policy and sandboxing