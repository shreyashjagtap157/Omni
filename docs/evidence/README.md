# Evidence Index
Version: 1.0.0
Status: Proposed
Owner: Project owner

## Purpose
This directory maintains durable evidence records for all significant claims, verification results, and acceptance decisions (§6.5, §8.1.3).

## Directory Structure
```
docs/evidence/
├── README.md              # This file
├── TCB/                   # Trusted computing base evidence
├── bootstrap/             # Bootstrap chain verification
│   ├── stage-0/           # Stage 0 rebuild evidence
│   ├── stage-1/           # Stage 1 compilation evidence
│   └── ddc/               # Diverse Double-Compiling results
├── conformance/           # Language conformance tests
├── security/              # Security assessment evidence
├── reproducibility/       # Build reproducibility verification
└── release/               # Release qualification evidence
```

## Evidence Record Format

Each evidence record must include:

| Field | Description |
|-------|-------------|
| **Claim/Requirement ID** | Link to requirements register |
| **Source Commit** | Exact git SHA being verified |
| **Toolchain Version** | Compiler, linker, build tools |
| **Environment** | OS, hardware, configuration |
| **Procedure** | Commands and steps performed |
| **Expected vs Observed** | What was expected vs actual |
| **Status** | Passed / Failed / Blocked / Inconclusive |
| **Raw Logs** | Full output retained in evidence/ |
| **Reviewer** | Independent verification |
| **Reproduction** | Instructions to verify independently |

## Current Evidence Records

None yet - Project Genesis baseline not accepted.

## Evidence Retention

- Source revisions, tool versions, configurations retained
- No credentials, private keys, or sensitive data stored
- Evidence linked from requirements register and decision records

## Review Process

- Evidence must be independently reproducible
- Reviewer must have independence from authoring path
- High-risk changes require additional verification