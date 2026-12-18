# Trusted Computing Base (TCB) Inventory
Version: 1.0.0
Status: Preliminary
Owner: Project owner

## Purpose
This document identifies components whose compromise or incorrect behavior could invalidate correctness, security, reproducibility, bootstrap, or assurance claims (§4.1.1).

## TCB Register

### Compiler Stack

| Component | Version | Provenance | Trust Assumption | Consequence of Failure | Verification Method | Update Policy |
|-----------|---------|------------|------------------|----------------------|---------------------|---------------|
| Stage 0 compiler | TBD | Build source or binary | Partial - documented rebuild | Compiler miscompilation, bootstrap compromise | DDC verification | Per milestone |
| Stage 0 toolchain | TBD | OS package manager | Partial - controlled environment | Non-reproducible build | Repro verification | Per milestone |
| Host OS | Windows 11 | Microsoft | Partial - assumed secure | Build environment compromise | Audit trail | As updated |
| Build system | TBD (Make/Bash/etc) | OS-provided | Partial - script isolation | Uncontrolled build execution | Reproducibility | As updated |
| Linker | TBD | LLVM/GCC | Partial - verified artifact | Symbol resolution errors | ELF/PE validation | As updated |

### Compiler Components

| Component | Version | Provenance | Trust Assumption | Consequence of Failure | Verification Method | Update Policy |
|-----------|---------|------------|------------------|----------------------|---------------------|---------------|
| Omni compiler source | Git HEAD | Author-signed | Full - core artifact | Semantic errors, bugs | Testing, code review | Per commit |
| AST representation | TBD | In repo | Full | Parser/backend mismatch | Type checker | Per commit |
| Parser | TBD | In repo | Full | Miscompilation | Lexer/parser tests | Per commit |
| Type checker | TBD | In repo | Full | Soundness violation | Type system tests | Per commit |
| Middle-end IR | TBD | In repo | Full | Optimization bugs | IR validation | Per commit |
| Code generator | TBD | In repo | Full | Wrong code gen | Differential testing | Per commit |
| Standard library | TBD | In repo | Full | Unsafe operations | Library tests | Per commit |

### Build Infrastructure

| Component | Version | Provenance | Trust Assumption | Consequence of Failure | Verification Method | Update Policy |
|-----------|---------|------------|------------------|----------------------|---------------------|---------------|
| CI runner environment | TBD | Controlled | Partial - isolation | Build compromise, artifact tampering | Clean room reproduction | Per build |
| Dependencies (external) | TBD | External | Partial - verification | Supply chain attack | SBOM, signature check | Continuous |
| Package registry | TBD | External | Partial - integrity | Package substitution | Hash verification | Per package |

### Release Infrastructure

| Component | Version | Provenance | Trust Assumption | Consequence of Failure | Verification Method | Update Policy |
|-----------|---------|------------|------------------|----------------------|---------------------|---------------|
| Signing keys (future) | TBD | HSM | High - secret | Artifact forgery | Key rotation | Periodic |
| Release artifacts | TBD | Built | Full - public | Distribution of bad code | Reproducibility | Per release |

## Verification-Infrastructure TCB

| Component | Purpose | Trust Level | Failure Impact |
|-----------|---------|-------------|----------------|
| Test oracle suite | Compiler correctness verification | High | False positive/negative verification |
| DDC comparator | Bootstrap trust verification | High | Failed trust check |
| Repro build system | Build determinism verification | High | Undetected nondeterminism |

## TCB Notes

1. **Binary vs Source Trust**: Stage 0 may be provided as binary; recovery documentation required for rebuild.

2. **Build Toolchain**: Build system and compiler chosen through documented comparison (see bootstrap-research.md).

3. **Dependency Verification**: All external dependencies must be pinned by hash and verified against signed SBOMs.

4. **Independent Review TCB**: Reviewers must have independence from authoring path (see §10.1.6).

## TCB Register Maintenance
- Updated when new significant components added
- Reviewed per development loop (§9)
- Evidence links maintained for each entry