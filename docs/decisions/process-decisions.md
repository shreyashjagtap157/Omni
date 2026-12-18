# Decision Record Process
Version: 1.0.0
Status: Accepted
Owner: Project owner

## Process Definition

### Decision Record Template

**Identifier**: DEC-YYYY-MM-DD-NNN  
**Date**: YYYY-MM-DD  
**Status**: Proposed / Accepted / Rejected / Superseded / Revisited  
**Owner**: Role/person making the decision  
**Contributing Roles**: List of involved experts  
**Reviewers**: Independent reviewers  

### 1. Problem Statement
Clear statement of the problem being solved, including requirements and constraints.

### 2. Decision Context
- Affected requirements (link to requirements-register.md)
- Assumptions and evidence sources
- Risk and impact assessment
- Timeline constraints

### 3. Options Considered
At least two credible alternatives with:
- Description of approach
- Trade-offs analysis
- Evidence supporting each option
- Resource implications

### 4. Chosen Option
- Selected approach
- Primary rationale
- Rejected options and reasons

### 5. Verification and Success Criteria
- Test evidence required
- Milestones for validation
- Evidence record location

### 6. Consequences
- Dependencies created
- Risks introduced
- Future work enabled/disabled
- Migration paths

### 7. Evidence Links
- Related requirements
- Test results
- Code commits
- Review records

## Decision Types and Authority

| Decision Type | Authority Required |
|---------------|-------------------|
| Language design | Language designer + type theorist |
| Compiler architecture | Compiler architect + verification engineer |
| Security policy | Security engineer + owner |
| Platform support | Platform specialist + owner |
| License selection | Owner (§4) |
| Public release | Owner (§4) |
| Major feature adoption | Owner approval after review |
| Bug fix priority | Assigned role owner |
| Documentation changes | Documentation writer |

## Change Classification (§9.1)

| Class | Required Records |
|-------|------------------|
| Language feature | DEC record, spec update, tests, usability eval |
| Compiler change | DEC record, IR invariants, differential tests |
| Runtime change | DEC record, lifecycle/resource tests |
| Security change | DEC record, threat model update, security tests |
| Library/API | DEC record, contract tests, docs |
| Refactor | DEC record, regression verification |
| Docs/spec | DEC record, consistency review |
| Build/CI | DEC record, reproducibility check |

## Independent Review (§10.1.6)

- Author cannot review own change
- Different role required for substantive changes
- High-risk changes need additional reviewers
- Shared assumptions must be disclosed
- Reviewer identity must be independent of authorship

## Decision Record Location
Path: docs/decisions/DEC-YYYY-MM-DD-NNN.md

## Decision History

- DEC-2026-12-18-001: Project Genesis process adoption