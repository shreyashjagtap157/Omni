# Bootstrap Language and Tooling Research Plan
Version: 1.0.0
Status: Proposed
Owner: Project owner

## Selection Criteria (per §2.1 requirements)

### Trust
- Audit history and security posture
- Verification infrastructure (proofs, testing)
- Provenance and maintainer trustworthiness

### Availability
- Active development community
- Stable release channels
- Documentation quality and completeness

### Portability
- Cross-platform support
- Minimal platform dependencies
- Standard tool distribution

### Reproducibility
- Deterministic builds
- Environment isolation capabilities
- Version pinning support

### Security
- Secure defaults
- Vulnerability disclosure process
- Supply chain protections

### Performance
- Compilation speed for large codebases
- Optimization quality for critical paths
- Memory usage during compilation

### Licensing
- Permissive open source (to be approved)
- No copyleft restrictions on output
- Clear derivative work policies

### Maintenance
- Active issue triage
- Regular release cadence
- Backward compatibility commitment

### Recovery
- Source availability
- Build recreation from clean environment
- Toolchain reconstruction paths

## Candidate Comparison

### Rust (preferred candidate)
| Criterion | Assessment | Evidence Source |
|-----------|------------|-----------------|
| Trust | Strong - Mozilla/Apache pedigree, security focus | rust-lang.org, GitHub security advisories |
| Availability | Excellent - 1.85M+ crates, active community | crates.io, rust-lang.rs |
| Portability | Excellent - all major platforms | rustup.rs |
| Reproducibility | Good - Cargo.lock, sbuild, reproducible builds | RFC 2709 |
| Security | Good - memory safety, borrow checker | Miri, miri-checker |
| Performance | Excellent - LLVM backend, optimizations | rustc -O |
| Licensing | MIT/Apache 2.0 - needs owner approval | SPDX License List |
| Maintenance | Excellent - 6-week cadence, RFC process | rust-lang.github.io |
| Recovery | Good - self-hosting, extensive docs | The Rust Book |

### OCaml
| Criterion | Assessment | Evidence Source |
|-----------|------------|-----------------|
| Trust | Moderate - INRIA/France research pedigree | opam-repository |
| Availability | Good - large ecosystem for functional langs | opam.ocaml.org |
| Portability | Good - Unix-like primary, some Windows support | OCaml Platform |
| Reproducibility | Moderate - dune-lockfiles possible | dune.readthedocs.io |
| Security | Moderate - safe by design, fewer unsafe ops | Ocamllabs safety work |
| Performance | Good - native code compiler | Flambda optimizer |
| Licensing | LGPL 2.1 with static linking exception | LICENSE file |
| Maintenance | Moderate - stable but slower evolution | GitHub releases |
| Recovery | Good - mature, well-documented | Real World OCaml |

### C (as alternative)
| Criterion | Assessment | Evidence Source |
|-----------|------------|-----------------|
| Trust | Depends on toolchain - varies | GNU toolchain, LLVM |
| Availability | Universal - every platform has C | POSIX, C standard |
| Portability | Excellent - universal availability | C standard |
| Reproducibility | Good with controlled toolchain | Guix, Nix |
| Security | Poor - no memory safety | CVE database |
| Performance | Excellent - direct control | Compiler Explorer |
| Licensing | Varies by toolchain | GPL/LGPL/MIT |
| Maintenance | Universal - always available | GNU |
| Recovery | Excellent - any Unix-like system | Unix philosophy |

## Recommendation
**Rust** as preferred bootstrap candidate, with OCaml as alternative.

Rationale:
1. Memory safety aligns with safety-critical requirements
2. Reproducible builds with Cargo.lock
3. Active security response process
4. Excellent documentation for research reproducibility
5. Self-hosting capability with DDC verification

## Decision Record Template
Template: docs/decisions/template.md
Process: Each major decision requires:
- Problem statement and requirements
- Alternatives considered
- Chosen option with rationale
- Verification criteria
- Evidence links

## Next Steps
1. Owner acceptance of bootstrap language choice
2. Detailed toolchain comparison (compiler, linker, build system)
3. Primary platform definition (host/target)
4. Build reproducibility verification setup