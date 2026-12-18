# Omni Requirements Register
Version: 1.0.0
Status: Proposed
Owner: Project owner (pending acceptance)

## Traceability Structure
Identifier prefix taxonomy as per §2.1:
- MISO-REQ: Mission objectives and constraints
- SSYS-REQ: System and stakeholder requirements
- DLANG-REQ: Language design requirements
- DCOMP-REQ: Compiler requirements
- DRT-REQ: Runtime requirements
- DLIB-REQ: Standard library requirements
- DTOOL-REQ: Developer tooling requirements
- DSEC-REQ: Security requirements
- DPLAT-REQ: Platform requirements
- DVER-REQ: Verification requirements

## Project Genesis Requirements

| ID | Requirement | Decision State | Implementation State | Verification State | Release Disposition |
|----|-------------|----------------|---------------------|-------------------|---------------------|
| MISO-REQ-001 | Build Omni: an independently designed, general-purpose programming language and complete toolchain suitable for rigorous evaluation in safety-critical contexts | Accepted | Not started | Not planned | Mandatory |
| MISO-REQ-002 | Repository is greenfield with no inherited code, tests, specifications, or verification claims | Accepted | Implemented | Not planned | Mandatory |
| MISO-REQ-003 | Document threat model, TCB inventory, and security assumptions before implementation | Accepted | Not started | Not planned | Mandatory |
| SSYS-REQ-001 | Complete Project Genesis initialization gate before Stage A | Accepted | Not started | Not planned | Mandatory |
| SSYS-REQ-002 | Establish requirements traceability system with atomic, verifiable requirements | Accepted | Not started | Not planned | Mandatory |
| SSYS-REQ-003 | Record decision authority, review processes, and owner-reserved decisions | Accepted | Not started | Not planned | Mandatory |

## Bootstrap Language Selection Research

| ID | Requirement | Decision State | Implementation State | Verification State | Release Disposition |
|----|-------------|----------------|---------------------|-------------------|---------------------|
| DCOMP-REQ-001 | Select bootstrap language through documented comparison | Proposed | Not started | Not planned | Mandatory |
| DCOMP-REQ-002 | Comparison includes: trust, availability, portability, reproducibility, security, performance, licensing, maintenance, recovery | Proposed | Not started | Not planned | Mandatory |

## Primary Host/Target Configuration

| ID | Requirement | Decision State | Implementation State | Verification State | Release Disposition |
|----|-------------|----------------|---------------------|-------------------|---------------------|
| DPLAT-REQ-001 | Declare primary host configuration | Proposed | Not started | Not planned | Mandatory |
| DPLAT-REQ-002 | Declare primary target configuration | Proposed | Not started | Not planned | Mandatory |

## Change Control Process

| ID | Requirement | Decision State | Implementation State | Verification State | Release Disposition |
|----|-------------|----------------|---------------------|-------------------|---------------------|
| SSYS-REQ-004 | Define change control process for requirements, specifications, and evidence | Accepted | Not started | Not planned | Mandatory |

---
*Next: Owner acceptance requires recording acceptance of Project Genesis as the initial project baseline.*