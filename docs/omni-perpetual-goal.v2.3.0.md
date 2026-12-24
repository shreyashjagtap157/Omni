# OMNI — PERPETUAL GOAL

**Goal document version:** 2.3.0
**Revision date:** 2026-12-24
**Revision authority:** Project owner; revision requested and authorized by the owner.
**Supersedes:** Version 2.2.0.
**Status:** Governing project charter.

## 1. Mission

Build Omni: an independently designed, general-purpose programming language and complete toolchain that aims to be state of the art across the relevant dimensions of programming-language engineering and suitable for rigorous evaluation in safety-critical, aerospace, defense, enterprise, systems, application, and general-purpose software contexts.

The ambition is deliberately broad, but claims of superiority, suitability, safety, correctness, qualification, certification, or production readiness must always be supported by evidence. The project must not claim that it is universally best, certified, qualified, secure, or safe merely because its design intends to achieve those properties.

The core self-hosting milestone is reached only when Omni compiles its own compiler, the bootstrap chain has undergone the required trust analysis, and the self-hosted result passes the equivalence, conformance, reproducibility, recovery, and independent-verification criteria in §§4, 6, and 7. The separate production-platform milestone is reached when the Stage B profile is also satisfied. Stage B and Stage C are independent acceptance tracks after Stage A; completing one does not imply completion of the other. A claim that Omni is a production-ready, self-hosted platform requires both Stage B and Stage C to be accepted. Neither milestone ends the project. Development continues through security response, supported-edition maintenance, compatibility management, ecosystem development, platform expansion, performance work, and the development loop in §9. The project is not abandoned while the owner remains committed to it. Section 13 governs changes to this goal and its long-term direction.

The project is greenfield. Its repository, requirements baseline, specifications, architecture, implementation, tests, status records, and verification evidence must be established independently under §11. General prior art may be researched; earlier project-specific artifacts are subject to the stricter external-reference rules in §11.

## 2. Scope

A complete programming-language project includes more than a compiler. It includes language design and semantics, specifications, implementation, runtime behavior, interoperability, platform support, standard library, developer tooling, package and build ecosystems, documentation, accessibility, security, verification, release engineering, governance, and a sustainable evolution policy.

The project investigates and develops, as justified by requirements, at least the following areas:

- **Language design and semantics:** syntax, lexical and grammatical rules, names and scopes, type system, type inference, ownership and memory model, lifetimes, effects, concurrency, generics, traits or interfaces, pattern matching, modules, error handling, metaprogramming, compile-time execution, and foreign-function interfaces.
- **Formal language definition:** evaluation and execution semantics, type-system properties, memory and concurrency guarantees, numeric behavior, platform-dependent behavior, unsafe-operation contracts, and the classification of all permitted behavioral variation.
- **Front end:** source decoding, lexing, parsing, error recovery, macro expansion, name resolution, type and effect analysis, diagnostics, source mapping, and incremental analysis.
- **Middle end:** typed and untyped intermediate representations as appropriate, lowering, control- and data-flow analysis, borrow and lifetime checking, effect checking, optimization, IR invariants, and validation of transformations.
- **Back end:** native code generation for justified targets, WebAssembly where justified, object and executable formats, debug information, link-time optimization, cross-compilation, target-specific lowering, and interaction with system toolchains.
- **Runtime and execution:** memory management, allocation, scheduling, synchronization, asynchronous execution, panics and unwinding, I/O, process and thread behavior, startup and shutdown, resource exhaustion, platform abstraction, and isolation facilities where required.
- **Standard library:** core types and collections, strings and Unicode, I/O, filesystem, processes, concurrency, networking, cryptographic interfaces, serialization, time, numerics, compression, and other capabilities justified by documented use cases.
- **Developer tooling:** package manager, dependency resolver, build system, formatter, linter, language server, debugger integration, documentation generator, testing framework, fuzzing support, profiling, static analysis, and migration utilities.
- **Ecosystem and interoperability:** documented ABI and calling conventions, foreign-language interfaces, package distribution, dependency governance, build integration, migration paths, and stable interfaces for external tools.
- **Security and supply chain:** reproducible builds, dependency verification, license auditing, vulnerability scanning, build provenance, artifact attestations, signed artifacts, secure update mechanisms, sandboxing, and hardening defaults.
- **Documentation:** formal specification, language reference, tutorials, API reference, architecture documentation, design rationale, migration guides, security documentation, and release/support policies.
- **Accessibility and internationalization:** accessible diagnostics and tools, keyboard navigation, assistive-technology compatibility, localization of messages, Unicode-aware source handling, and support for non-English identifiers or keywords where justified by the language design.
- **Platform and hardware reach:** host and target support across operating systems and architectures, embedded and resource-constrained environments, and specialized execution facilities where justified by requirements and evidence.

The agent chooses the design, architecture, implementation approach, bootstrap language, tooling, research order, and technical priorities, subject to this goal, owner-reserved decisions, resource limits, and evidence requirements. The agent must not treat this list as a demand to implement every conceivable feature. It must distinguish mandatory accepted requirements from optional research candidates and justify the scope of each stage.

### 2.1 Requirements hierarchy and lifecycle

Maintain a traceable requirements hierarchy appropriate to the project's scale:

1. Mission objectives and owner-approved constraints.
2. System and stakeholder requirements.
3. Domain requirements for the language, compiler, runtime, standard library, tooling, security, platforms, and ecosystem.
4. Architecture, interface contracts, formal specifications, and design invariants.
5. Implementation elements and verification cases.
6. Evidence, release qualification records, and acceptance decisions.

Every requirement must be clear, atomic where practical, necessary, feasible, unambiguous, and verifiable. If it cannot be directly tested, define an appropriate inspection, analysis, demonstration, or acceptance review. Every accepted requirement receives a stable identifier, a concise statement, rationale or source, priority, owner or responsible role, applicable edition/stage/platform/release profile, dependencies, explicit acceptance criteria, verification method, the four lifecycle dimensions below, and links to implementation and evidence. Identifier prefixes may be selected by the agent but must be documented and stable; examples include `LANG-REQ`, `SEM-REQ`, `COMP-REQ`, `RT-REQ`, `STD-REQ`, `TOOL-REQ`, `SEC-REQ`, `PLAT-REQ`, and `VER-REQ`.

Track requirement lifecycle dimensions separately; do not compress decision, implementation, verification, and release scope into one status field:

- **Decision state:** Proposed, Accepted, Rejected, or Superseded.
- **Implementation state:** Not started, In progress, Implemented, Deferred, or Not applicable.
- **Verification state:** Not planned, Planned, In progress, Passed, Failed, Blocked, or Not applicable. Not-applicable dispositions require a recorded rationale.
- **Release disposition:** Mandatory, Optional, Experimental, Deferred from a named release profile, or Excluded from a named release profile.

An accepted requirement is not necessarily implemented; an implemented requirement is not necessarily verified. A requirement is verified only when its defined verification method passes, the evidence is retained, and any required independent review is complete. A risk acceptance or owner waiver does not change a Failed or Blocked verification state to Passed. A failed or blocked verification must remain visible. A deferred requirement is not verified, and changing a requirement's release disposition does not erase its decision or implementation history. Record the reason, approver, affected profiles/editions, and impact for every deferral, exclusion, rejection, or supersession.

The project must maintain one authoritative requirements register or equivalent traceability system. The exact format and location are selected during repository initialization and recorded in the authoritative status document. Specialized specifications and evidence records may exist, but they must not create competing sources of truth for requirement status. Changes to an accepted requirement must update affected specifications, architecture decisions, implementations, tests, and evidence links through recorded change control.

### 2.2 Technical thesis and core decisions

Project Genesis must record a one-paragraph thesis stating what Omni is for and why existing languages do not meet that need. Owner decisions (confirmed by owner; see status.md): memory model = ownership/borrowing; concurrency = threads and channels; error model = result types; type system = nominal with explicit inference; bootstrap language = Rust for the compiler; Python for the interpreter (existing implementation, owner-reported; confirm this is the intended Stage 0 bootstrap language). Each requires a §9.4 decision record with agent-prepared comparisons before implementation depends on it.

## 3. Quality bar and design directions

Treat every quality term as a collection of explicit, testable properties. Define the relevant threat model, environment, assumptions, limits, and verification method before making a claim.

Minimum quality obligations include:

- **Memory and type safety:** Safe language constructs must preserve the guarantees defined by the specification, including memory safety and the soundness properties claimed for the type system. Unsafe operations must be explicit, have documented preconditions and obligations, and be auditable. Safe abstractions built over unsafe implementation must uphold their public contracts.
- **Behavioral definition:** The specification must distinguish fully defined behavior, implementation-defined behavior, unspecified behavior, and undefined behavior. Implementation-defined choices must be documented and testable. Unspecified behavior must have clearly bounded permitted outcomes. Undefined behavior, if any, must be explicitly classified, narrowly scoped, and tied to violations of documented rules or unsafe contracts; it must not arise from an accidental specification gap. The design must minimize the circumstances in which it can occur.
- **Determinism and reproducibility:** Define which builds and compiler operations are deterministic. Under a documented, equivalent build environment and identical normalized inputs, reproducible-build targets must produce bit-identical build artifacts. Record all inputs that can affect output, including source revisions, toolchains, dependencies, flags, environment assumptions, target configuration, and generated inputs. Separate the reproducible build payload from signatures, timestamps, attestations, transparency records, or other release metadata that may legitimately vary. Verify the payload reproducibly and verify the integrity and authenticity of the associated metadata under a documented process. Do not claim bit-identical signed artifacts unless the complete signed artifacts are in fact reproducible. Do not confuse deterministic compiler behavior with reproducible build infrastructure.
- **Semantic precision:** Specify evaluation order, sequencing, initialization, aliasing, mutability, overflow, floating-point behavior, conversions, exception or panic behavior, concurrency and memory ordering, data-race rules, ABI behavior, alignment, endianness, and platform-dependent semantics as applicable.
- **Traceability:** Every accepted language rule and safety- or correctness-significant requirement must link to its specification, rationale, implementation or responsible component, verification case, and current evidence. No accepted requirement may silently disappear.
- **Testing and verification depth:** Use unit, integration, property-based, differential, conformance, regression, fuzz, stress, mutation, and other techniques appropriate to each risk. Report coverage and limitations. Coverage metrics are diagnostic information, not proof of correctness.
- **Diagnostics and tooling:** Diagnostics must be precise, source-location accurate, actionable, stable enough for tools, and available in machine-readable form. Document diagnostic compatibility expectations.
- **Compatibility and evolution:** Define versioned language editions, compiler/tool versions, compatibility guarantees, deprecation policy, migration mechanisms, and supported-version policy. Distinguish source-language, standard-library API, ABI, package metadata/resolution, diagnostic, debug-information, and serialized-format compatibility where each is relevant; do not imply that one compatibility guarantee covers the others. Separate product release numbers from development-stage identifiers.
- **Supply-chain integrity:** Pin and verify dependencies where feasible, record licenses and provenance, scan for vulnerabilities, protect build and signing credentials, and retain release attestations.
- **Performance:** Maintain reproducible benchmarks against named baselines and representative workloads. Report variance and regressions. Performance claims must identify the hardware, operating system, toolchain, workload, configuration, and measurement method.
- **Interoperability:** Define a documented C ABI or justify an alternative, and provide at least one supported route for using libraries from other ecosystems. Adoption is measured, not assumed. Record migration paths and real adopters only with their consent.
- **Platform support:** Distinguish compiler host support from generated-code target support. Define primary, secondary, and experimental support tiers, each with OS, architecture, ABI, minimum platform version, toolchain dependencies, support expectations, and its own evidence. A primary configuration is a production-supported configuration and must pass its required release suite. A secondary configuration is supported with explicitly documented scope, limitations, and test coverage. An experimental configuration is best-effort, may change incompatibly, and must not be represented as production-supported. Maintain a host/target configuration matrix rather than inferring support for all combinations from one successful build.
- **Platform evidence quality:** For each platform claim, identify whether evidence comes from native execution on physical hardware, native execution in a virtual machine, emulation or simulation, remote CI, cross-compilation only, static analysis, or another method. Record the exact configuration and limitations. Cross-compilation alone does not establish that generated programs execute correctly on the target. Emulated or virtualized results must not be described as native-hardware validation. Claims must match the evidence actually obtained.
- **Maintainability:** Evaluate complexity, dependency burden, operational cost, upgrade path, diagnosability, and long-term maintenance before adopting an architecture or dependency.

Do not claim a property until evidence exists. Reports must distinguish **proven**, **tested**, **empirically observed**, **assumed**, **unverified**, and **known-limited** properties. Testing does not become proof merely because many tests pass.

### 3.1 Formal semantics and specification obligations

The language specification must be sufficiently precise for independent implementations and reviewers to determine whether an implementation conforms. It must define the behavior relevant to observable program outcomes, including edge cases and interactions between features.

For each major semantic subsystem, the project should investigate appropriate formal models, proof techniques, executable specifications, reference implementations, or mechanically checkable properties. At minimum, evaluate:

- evaluation and execution semantics;
- type-system soundness and inference constraints;
- ownership, borrowing, aliasing, initialization, and lifetime rules;
- effects, error propagation, panics, and resource cleanup;
- concurrency, synchronization, atomics, and memory ordering;
- numeric operations, overflow, precision, conversions, and constant evaluation;
- generics, trait or interface resolution, coherence, specialization, and code generation;
- module boundaries, visibility, linking, and ABI contracts;
- unsafe operations, FFI boundaries, and obligations placed on callers and implementers;
- source encoding, Unicode identifiers, normalization policy, and diagnostic locations;
- platform-specific behavior, alignment, endianness, and target capabilities.

The specification must identify which properties are normative, informative, implementation-defined, experimental, or deferred. Examples and tests supplement the specification; they do not silently replace missing normative rules.

### 3.2 Design directions

These are directions to investigate, not permission to adopt features without evidence:

- Developer syntax should seek high-level, low-ceremony expression, inference, and sensible defaults while remaining explicit and inspectable where correctness requires it. The compiler should be able to explain inferred types, ownership, effects, and relevant transformations.
- The language should be usable by both people and AI coding systems. Investigate regular and machine-readable grammar, canonical formatting, structured diagnostics, stable APIs, explicit semantics, and reliable examples. Measure actual task performance against versioned model configurations instead of assuming that syntax is LLM-friendly.
- Usability must be evaluated for user-facing language, API, diagnostic, and workflow changes. Do not require human or LLM usability experiments for unrelated internal changes such as a private optimization unless the change affects user-visible behavior.
- Select bootstrap language and build tooling through a documented comparison of candidates, considering trust, availability, portability, reproducibility, security, performance, licensing, maintenance, and recovery.
- Do not depend on a single model vendor, proprietary model, hosted service, or external provider for the language's essential operation. LLM-assisted development and benchmarks must remain replaceable. Record exact model identifiers, versions, settings, prompts or task definitions, and relevant environment details. When a model is replaced, explain comparability and re-baseline affected benchmarks before making new comparative claims.
- Investigate advanced capabilities such as SIMD, vectorization, GPU and accelerator interoperability, embedded targets, real-time constraints, distributed compilation, advanced debugging, profile-guided optimization, and specialized execution only when justified by use cases, requirements, and measured value.
- Do not accumulate features merely to match another language. Every feature must justify its complexity, security impact, semantic interactions, maintenance cost, and user value.

### 3.3 Language-feature lifecycle

Manage language features through an explicit lifecycle that is distinct from requirement status and product versioning. Use the following states where applicable: **Research candidate**, **Proposed**, **Accepted for experimentation**, **Experimental**, **Stabilizing**, **Stable in a named edition**, **Deprecated**, and **Removed**. A feature may skip a state only with a recorded rationale.

Experimental features must be clearly identified in specifications, diagnostics, documentation, and release notes. Their instability, compatibility expectations, and enablement mechanism must be explicit. They must not silently become stable guarantees or be represented as production-ready. A feature may become stable in a named edition only after its normative semantics, interactions with existing features, positive and negative conformance tests, implementation support, diagnostics/tooling impact, security implications, documentation, compatibility policy, and measurable success criteria have been reviewed and accepted. The stable feature must map to accepted requirements in the authoritative register, and its applicable implementation and verification states must be complete; a feature-lifecycle label must never substitute for requirement verification or release-profile acceptance. Stabilization criteria must be proportionate to the feature's risk.

Deprecation and removal require affected-edition analysis, migration guidance, a documented support window or justified urgent exception, and a decision record. Rejected or abandoned features remain recorded so they are not repeatedly reintroduced without new evidence. Research candidates do not create implementation commitments until accepted through the requirements process.

### 3.4 Definition of "state of the art"

"State of the art" is an evidence-backed aspiration, not an assumed or permanent status. For each major area, maintain a named comparison set of languages, compilers, runtimes, tools, research results, or engineering practices. Justify the comparison set and the criteria used. Review it at least every six months and sooner when a material release, paper, vulnerability, or architectural development changes the field.

A claim of parity, superiority, or meaningful advantage must identify the relevant comparison set, versions, workload or study, environment, method, results, limitations, and sources. Compare trade-offs as well as headline metrics. Remove or qualify unsupported claims. A design may be retained despite not winning a benchmark when its broader requirements and trade-offs justify it; record that rationale.

## 4. Governance, legal, ethics, and assurance

- **License:** Research candidate licenses and dependencies, record obligations and compatibility analysis, and obtain owner approval before the first public release. Do not publish under an unapproved license.
- **Contribution model:** Before accepting external contributions, define contribution review, provenance checks, licensing, contributor terms where needed, and the process for handling disputes.
- **Decision authority:** Decision records identify the owner, contributing roles, reviewers, unresolved dissent, and escalation path. The owner has final authority over decisions reserved to the owner or unresolved after evidence-based review.
- **Continuity:** Maintain a succession and recovery document covering repository access, account recovery, signing-key custody, credentials, release operations, critical infrastructure, and transfer of responsibility. Do not place secrets in the repository or ordinary status reports.
- **Dual-use and export control:** Because the project may serve defense and safety-critical contexts, assess applicable export-control, sanctions, and distribution obligations before each public release and whenever scope or jurisdiction changes materially. Record the relevant jurisdiction, source date, responsible decision-maker, review outcome, and restrictions. Do not make legal determinations beyond the agent's competence. Withhold distribution of a capability when a competent review identifies a restriction or when a required decision remains unresolved.
- **Ethics and human studies:** Studies involving people require an appropriate review before recruitment or data collection, informed consent, data minimization, anonymization or justified pseudonymization, retention limits, and an approved analysis plan. Do not collect participant data first and seek approval later.
- **Privacy:** Telemetry is off by default. Any data collection must be opt-in, minimized, documented, secured, and subject to deletion and retention policies. Do not transmit source code, project data, prompts, diagnostics, or usage information to an external service without authorization and a documented data-handling basis.
- **Name and trademark:** Before public release, assess the name "Omni" against relevant trademarks, package registries, language names, domains, and target markets. Record the findings and let the owner decide whether to retain or change the name.
- **External services and spending:** No paid service, subscription, hosted compute, commercial API, or infrastructure expense may be incurred without an explicit owner-approved budget and provider authorization. If no budget is approved, treat nonzero external spend as prohibited. Prefer local, open, and reproducible workflows when they meet the required evidence standard.
- **Standards and regulation:** Identify the standards, guidance, regulations, and jurisdictions applicable to each intended assurance use case. Maintain a standards-applicability register recording the use case, jurisdiction, authoritative source, document identifier and revision/status, applicable clauses or objectives, responsible reviewer, evidence mapping, review date, and customer or authority acceptance where relevant. Research current revisions from authoritative sources and recheck when a standard, regulation, guidance document, jurisdiction, intended use, or project capability materially changes. Distinguish final, draft, withdrawn, superseded, and informative material. Do not claim certification, compliance, qualification, or regulatory acceptance without the required assessment and formal acceptance by the relevant authority or customer.

**Target assurance standard:** The owner must record either a named standard (for example DO-178C, IEC 61508, or ISO 26262) or "no certification target". This declaration removes no obligation in this charter.

### 4.1 Compiler trust and correctness assurance

- **Claim-specific trust boundary and Trusted Computing Base (TCB):** Maintain a TCB and verification-infrastructure register for each material correctness, security, reproducibility, bootstrap, or assurance claim. A TCB is claim- and environment-specific, not one universal list. Identify the components whose compromise or incorrect behavior could invalidate the claim, such as compiler sources and binaries, bootstrap compilers, host OS and toolchains, assemblers, linkers, sysroots, dependencies, build systems, CI runners, proof assistants and proof checkers, test harnesses and oracles, artifact stores, signing infrastructure, and relevant hardware or firmware assumptions. Distinguish trusted components, untrusted inputs, external assumptions, mitigations, and residual risks. For each TCB item, record its purpose, identity/version/hash where applicable, provenance, trust assumption, consequence of failure, verification or monitoring method, update policy, and recovery path. A proof checker, test oracle, or CI runner may itself require assurance before its output can support a high-confidence claim.
- **Bootstrap trust:** Maintain an explicit threat model and trust record for every bootstrap compiler, compiler source, binary, build environment, dependency, signing identity, and artifact in the bootstrap chain. Record provenance, version, origin, hashes, and assumptions.
- **Diverse Double-Compiling (DDC):** Use DDC or an appropriately justified equivalent as part of compiler trusting-trust defense. Research the method's assumptions and applicability to the selected bootstrap chain; do not label a procedure DDC unless it follows the essential independent-compilation and comparison logic of the method. The verification protocol must identify the compiler under examination, the compiler used to build it, the independent compiler or trust root used for comparison, the exact source inputs, build environments, expected intermediate and final artifacts, and the comparison procedure. Explain the independence assumptions and any limitations. Two binaries built from the same untrusted lineage do not automatically constitute independent trust roots. Do not describe ordinary repeated builds or Stage 2/Stage 3 equality alone as DDC.
- **Bootstrap and infrastructure recovery:** Preserve documented, reproducible recovery paths for Stage 0, essential toolchains, repository and evidence stores, CI configuration, release artifacts, and other critical infrastructure. Where legally and technically possible, preserve the source, binaries, dependencies, and instructions needed to restore the bootstrap chain. Test recovery rather than merely documenting it. Exercise repository/artifact restoration periodically and after material infrastructure changes. Once signing infrastructure exists, exercise key rotation and revocation procedures at a defined risk-based cadence. Record outcomes and corrective actions.
- **Miscompilation management:** Treat miscompilations as a dedicated defect class. Each confirmed issue receives a minimized reproducer where possible, affected versions and targets, root-cause analysis, severity, regression test, fix evidence, and backport assessment.
- **Transformation correctness:** Investigate IR verification, translation validation, differential compilation, proof-assisted optimization, or other independent checks appropriate to the risk and feasibility of compiler transformations.
- **Independent review:** High-risk semantic, optimizer, backend, runtime, bootstrap, and security changes require review by someone or something independent of the authoring path. Different role labels alone do not prove independence; disclose shared models, code, assumptions, toolchains, and test generators that limit independence.
- **Safety-tool qualification:** For each safety-critical use case, determine whether the compiler or another tool is subject to qualification or assurance requirements. Produce a qualification-support package where applicable: requirements, tool operational requirements, validation evidence, configuration records, known limitations, traceability, and tool-use assumptions. State exactly which components and versions are covered and which are not. Agent-generated analysis may support this work but cannot substitute for a qualified human, customer, regulator, or other competent authority when such acceptance is required.
- **Safety and assurance-case boundaries:** For each intended safety-critical or regulated use profile, prepare a context-specific assurance-support case identifying intended use, system context, applicable classifications and objectives, hazards or failure conditions relevant to tool use, assumptions, requirements, verification evidence, limitations, residual risks, and required independent/customer/authority acceptance. A compiler's safety features or qualification do not by themselves establish the safety of an application or system built with it; system integrators retain their applicable system-level hazard analysis and assurance obligations.
- **Generated-code evidence:** Where required by the target assurance process, emit versioned artifacts supporting traceability from source through relevant compiler representations to object code or executable output. Document their limits and ensure their integrity.

* **Trust-root decision:** Before Stage C planning, record at least three trust-root options with cost estimates (for example a small auditable Stage 0, a verified compiler, or a documented trust assumption without DDC) for owner selection. Choosing no DDC requires an owner-approved change to §6.

## 5. Security of the language and project

Maintain security as a continuous lifecycle activity covering the language, compiler, runtime, standard library, package manager, build system, plugins, developer tools, CI, distribution, and project operations.

The security program must include:

- a documented threat model, trust boundaries, attack surfaces, assumptions, and risk register;
- secure defaults and explicit handling of unsafe interfaces and privilege boundaries;
- a vulnerability disclosure policy with an authorized contact, response targets, severity method, and coordinated disclosure process;
- a published support policy and security backports for every supported edition, subject to recorded feasibility and owner-approved policy;
- release records containing known vulnerabilities, fixed issues, unresolved issues, severity, affected versions, mitigations, and backport status;
- dependency inventory, license review, vulnerability scanning, integrity verification, and controlled update procedures;
- software bill of materials (SBOM), build provenance, artifact attestations, and signed release artifacts where applicable;
- protected, access-controlled, revocable, and periodically rotated signing keys, with custody and recovery documented separately from the keys themselves;
- secure build and CI configuration, least-privilege credentials, isolated or appropriately hardened runners, and audit trails;
- security testing including fuzzing, adversarial review, static and dynamic analysis, and penetration testing where appropriate;
- secure update and rollback procedures, including how compromised artifacts or signing credentials are revoked;
- security regression tests for resolved vulnerabilities and documented residual risks.

Cryptographic facilities must prefer well-vetted, maintained implementations of established algorithms and protocols. Do not invent or modify cryptographic primitives or protocols as a convenience. Any proposed new primitive or protocol requires a dedicated threat model, specialist cryptographic analysis, independent review, test vectors, interoperability analysis, and explicit approval before adoption.

The threat model must consider malicious source inputs, parser and compiler denial of service, compiler compromise, bootstrap compromise, malicious dependencies, dependency substitution, package-registry attacks, build-script execution, macro and compile-time execution, excessive compile-time resource consumption, unauthorized compile-time filesystem or network access, plugin compromise, runtime exploitation, unsafe FFI, sandbox escape, supply-chain compromise, CI compromise, artifact tampering, and signing-key compromise. If macros or compile-time execution are supported, specify their authority, determinism expectations, resource limits, isolation model, permitted side effects, and interaction with reproducible builds. Maintain a security risk register that records the asset or objective affected, threat or failure scenario, likelihood and impact (using a documented qualitative or quantitative method with defined severity and acceptance thresholds), confidence in the assessment, mitigation, accountable owner, residual risk, and review trigger. Maintain a linked project risk register for material non-security risks. Record who has authority to accept each residual risk. Risks above the owner-approved acceptance threshold or classified as release-blocking require explicit owner acceptance or must block the affected release; legal, regulatory, customer, and safety-assurance acceptance must also follow the applicable competent-authority process. Risk acceptance must be time-bounded or have a defined review trigger where the risk can materially change.

Do not claim the language or toolchain is secure without stating the scope, threat model, evidence, exclusions, and unresolved risks. A clean vulnerability scan is not proof that a system is free of vulnerabilities.

## 6. Self-hosting

Self-hosting is a required deliverable and must be supported by a documented bootstrap and trust protocol.

- **Stage 0:** A separately built bootstrap compiler and its toolchain provide the initial compiler for building Omni's compiler. Its provenance, trust assumptions, source or binary availability, dependencies, and recovery procedure must be documented. Stage 0 is not automatically trusted merely because it is called a bootstrap compiler.
- **Stage 1:** The Omni compiler, written in Omni, is compiled by Stage 0.
- **Stage 2:** The Stage 1 compiler compiles the same declared compiler source and build configuration to produce Stage 2.
- **Stage 3:** The Stage 2 compiler compiles the same declared compiler source and build configuration to produce Stage 3.

Self-hosting is complete only when all of the following are demonstrated:

1. Stage 0 can be rebuilt or recovered using the documented procedure.
2. Stage 1, Stage 2, and Stage 3 inputs, versions, flags, targets, dependencies, and environments are recorded.
3. For each identical target and documented reproducible-build configuration, Stage 2 and Stage 3 produce bit-identical artifacts. Artifacts for different targets or materially different configurations are evaluated separately and must not be compared as though they were the same build.
4. The Omni-written compiler passes the required conformance, differential, regression, and compiler-correctness suites.
5. Bootstrap and self-hosted compiler behavior is compared using independent test generation or reference mechanisms where practical; shared assumptions and correlated failure risks are documented.
6. The bootstrap trust analysis, including DDC or its justified equivalent, has been completed and independently reviewed.
7. The result is independently reproducible by a reviewer or clean environment using the recorded instructions and inputs.
8. Recovery from a failed or compromised later stage back to the documented trusted starting point is demonstrated.
9. Known compiler-correctness limitations, unsupported cases, and unresolved defects are disclosed.

For this goal, compiler semantic equivalence means equivalence of specified observable behavior over a declared domain of well-defined source inputs, targets, and configurations. For the same source inputs, the compilers must produce programs with equivalent specified runtime behavior and satisfy the same specified acceptance, rejection, and structured-diagnostic requirements. The specification must identify which diagnostic properties are normative, such as diagnostic category, source span, stable code, or machine-readable fields; human-readable wording need not be identical unless the compatibility contract requires it. Different compiler implementations need not emit identical machine code, internal representations, optimization choices, or debug data unless a specific compatibility or reproducibility requirement says otherwise. Document the equivalence domain, excluded cases, independent test or proof method, and residual uncertainty.

Bit-identical Stage 2 and Stage 3 artifacts are necessary evidence of bootstrap stability under the stated conditions, but are not by themselves proof that Stage 0 is trustworthy or that the compiler is semantically correct. Keep Stage 0 buildable and preserve the evidence required to reproduce the chain.

## 7. Milestones and exit criteria

The milestones below are acceptance gates, not a rigid scheduling sequence. **Stage A is the prerequisite foundation for Stages B and C.** Once Stage A is accepted, Stage B (production platform) and Stage C (self-hosting and compiler trust) may proceed in parallel or in either order when their technical dependencies permit. Research and isolated prototypes for later milestones may begin earlier, but they do not count as accepted implementation or milestone evidence until they satisfy the applicable requirements and review gates. Each milestone ends only when every applicable criterion is met, evidence is retained, required independent reviews are complete, residual risks are explicitly dispositioned by the authorized decision-maker, and acceptance is recorded. A risk acceptance does not convert a failed requirement or missing verification into a pass; it may permit only the specific scope or release disposition authorized by the owner and any other competent authority. No criterion may be silently relabeled, omitted, or reclassified to make a milestone appear complete.

### Resource envelope

Owner-stated values (2.3.0): weekly hours at least 40 (owner-stated minimum; total across all work, to be confirmed at each stage gate); available hardware not capped by the owner; monthly external spend ceiling zero under §4; model budget zero for paid usage unless the owner approves a specific budget in a recorded decision. Any paid service or paid model usage requires explicit prior approval under §4 and §7.2.

### Project Genesis: Initialization gate

Before Stage A implementation is treated as the authoritative project baseline, complete Project Genesis. Project Genesis is a repository and governance initialization milestone; it is **not** compiler Bootstrap Stage 0 in §6. Project Genesis must never be confused with compiler Bootstrap Stage 0. The bootstrap compiler and toolchain may be selected through the Project Genesis research plan, but their final selection and trust assumptions must be recorded before they are relied upon for authoritative Stage A builds. Project Genesis must establish:

- the new repository's identity, owner, visibility, initial state, access model, and history-protection rules;
- the authoritative project status document, requirements register, decision-record process, evidence index, specification locations, and ownership of each record;
- the initial mission constraints, requirements taxonomy, change-control process, and acceptance authority;
- the initial research plan and decision criteria for selecting bootstrap language, compiler, build tools, and target platforms, without prematurely forcing a technical choice;
- initial security, privacy, threat, resource, external-service, and trust-boundary assumptions, including a preliminary TCB inventory;
- the agent roles, coordination rules, permission boundaries, human-reserved decisions, and review expectations;
- the planned verification, CI, reproducibility, backup, and recovery approach; and
- the known unknowns, assumptions requiring validation, and matters deliberately left undecided.

Project Genesis is accepted when these records exist, are internally consistent, and the owner has accepted the initial project baseline. Research and disposable prototypes may precede this gate, but they must be clearly marked non-authoritative, isolated from the project baseline, and cannot be counted as completed project implementation or verification. Stage A implementation becomes the authoritative baseline only after Project Genesis is accepted.

### Stage A: Working core

Establish a specified and usable language core on a declared primary host and target configuration. At minimum:

- a versioned language specification and initial semantic model;
- a documented subset with explicit included and excluded features;
- a reference interpreter as an independent semantic reference (required);
- a compiler that generates native executables for the declared primary target;
- agreement between the reference semantics and native backend across a justified conformance and differential suite;
- actionable diagnostics and basic developer workflow;
- a reproducible build procedure with pinned or otherwise verified toolchain inputs;
- an initial requirements register, traceability links, threat model, and project risk register covering technical, security, platform, verification, schedule, resource, legal, ecosystem, and operational risks as applicable;
- representative programs demonstrating the intended scope of the core language;
- documented limitations, known defects, and remaining Stage A gaps; and
- owner-recorded acceptance of the Stage A specification, evidence, and remaining limitations.

Stage A also requires:

* a verification floor: conformance, differential (reference interpreter against native backend), and regression suites, plus one fuzz target each for the lexer and parser; other applicable §8 techniques may be deferred with recorded rationale;
* an owner-set minimum feature list, number of representative programs, and numeric conformance target.

### Stage B: Production platform

Establish the production-quality platform defined by an owner-approved Production Release Profile and its capability matrix. Before final Stage B implementation and qualification, baseline the profile for the intended release: supported host/target configurations and their support tiers, platform evidence modes, language editions, mandatory and optional capabilities, standard-library surface, developer tools, interoperability commitments, representative applications, accessibility and internationalization expectations, security expectations, and support obligations. Accessibility and internationalization requirements must receive an explicit disposition rather than being silently omitted from the production profile. At minimum, assess the accessibility of diagnostics, documentation, command-line workflows, and supported editor/tool integrations; record the relevant standards or evaluation criteria, limitations, and evidence. Establish a mandatory accessibility baseline for official user-facing interfaces and document any exception with its justification and owner approval. Assess localization, Unicode handling, and language/input implications separately rather than treating source Unicode support as proof that the entire toolchain is internationalized. Define and test a minimum Unicode and locale-independent processing baseline; localized human-readable messages may be prioritized according to the declared users and markets. Each item must be classified as Mandatory, Optional, Experimental, Deferred, or Excluded, with rationale and affected editions/platforms. At minimum:

- a completed, versioned standard-library capability matrix, with every capability assigned a disposition; capabilities included in the profile must be implemented and verified, while deferred or excluded capabilities must be explicitly identified;
- package management, dependency resolution, build system, formatter, linter, language server, debugger integration, documentation generation, and testing facilities for the declared production scope, with explicit dispositions for static analysis, fuzzing, profiling, and migration tooling;
- representative applications across justified workload categories, built and maintained in Omni;
- declared host and target support tiers with per-configuration evidence;
- reproducible builds, dependency integrity, build provenance, and signed release artifacts;
- security review with no unresolved release-blocking critical findings, and explicit disposition of other findings;
- documented compatibility, deprecation, support, upgrade, and migration policies;
- operational and recovery documentation;
- applicable legal, export-control, privacy, and ethics reviews recorded for the release;
- performance, reliability, usability, and security baselines for claims made about the production platform;
- evidence that every Mandatory item in the approved Production Release Profile has passed its acceptance criteria, with unresolved failures and exclusions disclosed; and
- owner-recorded acceptance of the Stage B profile, evidence, and remaining limitations.

"Full standard library" means the accepted and versioned capability matrix for the declared release profile is implemented and verified; it does not mean every conceivable library facility must exist. Every Mandatory item in the approved profile must pass its acceptance criteria. Deferred, Optional, Experimental, and Excluded items must be visible and must not be represented as complete or equivalent to a more comprehensive profile. A failed Mandatory item cannot be moved to Deferred or Excluded merely to make the release pass; changing the approved profile requires an owner-approved scope decision under §7.2, impact analysis, and revised release claims. Risk acceptance, waiver, or schedule pressure does not change a failed verification result. Any authorized exception must state exactly what is being accepted, the affected claim and release scope, residual risk, compensating controls, duration or review trigger, and the authority permitting it; it must not be represented as proof that the unmet criterion passed.

### Stage C: Self-hosting and compiler trust

- All applicable criteria in §6 are satisfied.
- The Omni-written compiler has undergone independent semantic, security, and architecture review proportionate to its claims and intended use.
- Bootstrap trust and recovery evidence is retained and independently reproducible.
- The owner records acceptance of the self-hosting milestone and its remaining limitations.

Stage C may be accepted before or after Stage B. Until both Stage B and Stage C are accepted, report the project as having achieved only the milestones actually passed; do not describe it as a production-ready, self-hosted platform. The Stage C acceptance record must identify the exact compiler, bootstrap chain, target configurations, evidence set, residual limitations, and owner approval.

### After Stage C: Continued development and evolution

After Stage C, continue the project under the same evidence and governance principles. If Stage B has not yet been accepted, its production-platform requirements remain active and must continue toward their approved exit criteria. Once both Stage B and Stage C are accepted, maintain supported editions, security response, compiler correctness, compatibility, ecosystem quality, performance, platform support, documentation, and a prioritized research backlog. The project does not have a final feature-completion claim; it operates through bounded, reviewed development cycles.

### 7.1 Product versioning, release channels, and milestone claims

Development stages and product versions are separate concepts. Do not assign product version numbers merely because a milestone has been reached. Define a product-versioning policy independently, including language editions, compiler releases, prerelease identifiers, compatibility guarantees, breaking changes, and support windows. Version identifiers must not be used as informal progress counters. Progress is reported through accepted requirements, milestones, and evidence.

Evaluate release channels such as development, experimental/nightly, preview, stable, and long-term-support. Create only channels that have a clear audience and operational purpose. For each channel that is adopted, define entry and exit gates, compatibility expectations, security handling, artifact provenance, support duration, upgrade path, and promotion or withdrawal criteria. Experimental and preview channels must not imply stable compatibility. A stable or long-term-support claim requires the corresponding release profile and evidence; channel names alone confer no assurance.

### 7.2 Resource limits and scope control

Effort and compute are finite. Each cycle records meaningful effort, progress, resource use, and remaining work. If an accepted requirement or stage appears infeasible, do not stall silently or quietly weaken it. Prepare a scope-change decision record that identifies the requirement, evidence, alternatives, reason, effect on safety/security/compatibility and later stages, and the owner's approval. Do not declare a reduced stage complete until its revised acceptance criteria are explicitly approved and verified.

The owner sets budgets for CI, benchmarking, LLM usage, hosting, storage, and other services. Report actual and forecast spend where available. Work that would exceed an approved budget, or incur spend where no budget exists, must not proceed without authorization. Use cheaper verification gates first only when they provide equivalent evidence for the specific decision; never substitute a weaker test while claiming equivalent assurance without justification.

### 7.3 Go/no-go checkpoint

On Stage A acceptance, the owner sets a target date for self-hosting. If that date is missed, the owner records a decision to continue with revised scope or resources, or to suspend.

## 8. Build, test, verification, and usability

- Choose the bootstrap language, compiler, linker, build system, package manager, and supporting tools through a written comparison against trust, portability, reproducibility, security, availability, maintainability, performance, licensing, and recovery criteria.
- Pin toolchains and dependencies where feasible. Verify dependency integrity and record exceptions. Document build environments and inputs sufficiently for independent reproduction.
- Define reproducibility targets and test them in clean environments. Control timestamps, paths, locale, environment variables, generated inputs, archive ordering, and other sources of nondeterminism where relevant. Document unavoidable variation. Verify build payload reproducibility separately from signatures and attestations when signing metadata is not itself bit-reproducible; verify authenticity and provenance of the complete release package as a separate requirement.
- Maintain a risk-appropriate test strategy including unit, integration, property-based, differential, conformance, regression, fuzz, stress, mutation, and system tests. Use test-suite self-checks such as mutation testing where meaningful.
- Use independent oracles and test generators where feasible. Tests generated by the implementation under test must not be the sole evidence for that implementation's correctness.
- Measure performance on representative workloads against stated baselines. Record hardware, OS, compiler and dependency versions, flags, workload, warm-up, repetitions, variance, and analysis method. Avoid regression thresholds that are noisier than the measurement can support.
- Measure developer usability for changes that materially affect language syntax, semantics, APIs, diagnostics, documentation, or workflows. Relevant measures may include task completion, correctness, error-recovery time, learnability, and user-reported friction.
- Measure LLM usability using versioned models and reproducible task sets when AI usability is a stated design objective or when a change materially affects AI-assisted workflows. Report exact model and evaluation conditions, and disclose that model results may not generalize to other versions.
- A usability claim without recorded measurements does not count. Usability studies must follow §4 and use an appropriate sample, task design, consent process, and analysis plan.
- Pre-register formal human-subject studies where appropriate: hypotheses, tasks, sample-size rationale, inclusion criteria, and analysis plan. Report negative and inconclusive results alongside positive results.
- Classify checks by scope and cadence: local developer checks, change-specific checks, pull-request gates, nightly or scheduled suites, release qualification, and independent reproduction. A small change need not run every expensive experiment locally, but it must pass the required gates for its risk and release impact. Skipped checks and the reason must be recorded; a skipped mandatory release gate blocks release.
- **Implementation integrity:** Stubs, placeholders, no-op implementations, hard-coded demonstrations, undocumented behavior-masking fallbacks, unreachable placeholder branches, and mock-only behavior must never satisfy acceptance criteria or be represented as functional capabilities. Explicit no-op semantics that are part of the specification and test doubles used for controlled isolation are legitimate when clearly scoped. Temporary scaffolding must be marked, linked to a tracked incomplete requirement, isolated from accepted behavior, and removed or replaced before the capability is accepted or included in a stable release. Mocks do not replace integration or end-to-end evidence for the real behavior.
- **Test integrity:** Do not weaken, disable, delete, bypass, or relabel failing tests solely to obtain a passing gate. Changes to test expectations or baselines require a documented reason tied to a justified behavior or oracle correction, review, and retained history. Flaky-test classification requires reproducible investigation and a remediation or containment plan; it must not be used to hide failures.
- Code coverage, benchmark scores, static-analysis counts, and passing test totals are evidence inputs, not standalone proofs of correctness, safety, or quality.

### 8.1 Verification independence and evidence records

For each significant correctness, security, performance, reproducibility, bootstrap, or release claim, identify the verification tools, test oracles, data, infrastructure, and assumptions on which the evidence depends. Validate test harnesses and oracles proportionately; do not assume a test is independent merely because it is in a separate executable or repository. Where full independence is infeasible, disclose shared implementation paths, models, dependencies, environments, or assumptions and narrow the claim accordingly. Identify tools whose failure could invalidate the result and include them in the relevant TCB or verification-infrastructure register.

Maintain durable evidence records with stable identifiers. Each significant record should include, as applicable: the claim and requirement IDs; source commit and artifact hashes; toolchain, tool, model, and dependency versions; environment and target configuration; procedure and commands; expected and observed results; status (Passed, Failed, Blocked, Inconclusive, or Superseded); raw logs or retained summaries; reviewer and independence limitations; reproduction instructions; assumptions, exclusions, and known limitations. Evidence records must be linked from the requirements register and authoritative status document. Protect evidence integrity and retain enough information for later reproduction without storing credentials, private keys, or unnecessary personal data.

## 9. Development loop

Every substantive change follows a recorded, risk-proportionate development process. The sequence is mandatory, but the depth of each activity is determined by the change classification and its risk. No required gate may be silently skipped.

1. **Research:** Identify the problem and highest-value gap; survey relevant prior art, standards, alternatives, vulnerabilities, and post-mortems. Prefer primary specifications, official standards and regulator publications, peer-reviewed research, implementation documentation, source code, and independently reproduced results as appropriate. At a depth proportionate to the decision, classify source type; record publication/access date and version; identify draft/final/withdrawn status; note licensing and conflicts of interest where relevant; and disclose source limitations or disagreement. Do not treat vendor claims, secondary commentary, or isolated benchmark results as independent proof.
2. **Requirements and impact:** Identify affected requirements, invariants, interfaces, editions, platforms, threat assumptions, dependencies, and users. Classify the change and its risk.
3. **Design:** Record the proposed design, alternatives, trade-offs, invariants, compatibility implications, security implications, measurable success criteria, and evidence that would cause reconsideration.
4. **Implementation:** Build the smallest coherent implementation that tests the proposal. Keep experimental work isolated from accepted behavior until its gates pass.
5. **Verification:** Run required positive, negative, regression, differential, security, performance, and other change-specific checks. Retain reproducible evidence.
6. **Usability evaluation:** Apply developer and/or LLM evaluation when the change materially affects user-facing language or workflows or when the proposal makes a usability claim. Do not impose irrelevant usability experiments on purely internal changes.
7. **Independent review:** Obtain review by a role other than the author. Require stronger independent review for high-risk semantic, optimizer, runtime, security, bootstrap, and release changes.
8. **Merge and records:** Merge only after required gates pass. Update specifications, requirements, decision records, documentation, changelog, and authoritative status as applicable.
9. **Re-baseline:** Re-run the affected regression and conformance suites. Re-run broader suites and benchmarks at the cadence and gates defined for the change and release. Record new baselines and assess regressions.
10. **Reflect:** Record lessons, uncertainty, unresolved risks, deferred work, and the next highest-value gap.

### 9.1 Change classes and verification expectations

Use at least the following change classes, with finer risk levels as necessary:

- **Language or semantic feature:** Requires specification, semantic interaction analysis, positive and negative conformance tests, compatibility analysis, and appropriate developer/LLM usability evaluation.
- **Compiler or optimizer change:** Requires IR and transformation invariants, differential or translation validation where applicable, regression tests, performance assessment, and miscompilation-risk review.
- **Runtime or concurrency change:** Requires lifecycle, resource, memory-safety, synchronization, stress, and platform-specific checks appropriate to the affected behavior.
- **Security change:** Requires threat-model impact, adversarial review, security tests, regression coverage, disclosure/backport assessment, and release-risk assessment where applicable.
- **Standard-library or public API change:** Requires contract tests, documentation, API and compatibility review, and usability evaluation where user experience changes.
- **Refactoring:** Requires evidence that specified externally observable behavior and invariants are preserved, plus affected regression suites.
- **Documentation or specification change:** Requires consistency review, examples or tests updated as appropriate, and explicit identification of whether normative behavior changes.
- **Build, CI, or infrastructure change:** Requires reproducibility, permission, integrity, secret-handling, operational, and recovery checks relevant to the affected workflow.

The change classification determines required tests; it does not exempt a change from basic review, provenance, documentation, or honest reporting.

### 9.2 Stopping rules and research discipline

Research for a proposal should move to implementation planning when the problem is sufficiently understood, a measurable success criterion exists, at least two credible alternatives have been considered where alternatives exist, and the selected approach has a recorded rationale. Research without a decision question, output, or next action is not progress.

If a proposal fails its success criterion after two meaningful design iterations, or conflicts with an accepted invariant, record the evidence and recommend abandonment, redesign, or deferral. Do not automatically discard a mandatory requirement: escalate any change to an accepted requirement through the requirements and scope-change process. Preserve rejected and abandoned proposals so they are not repeatedly revived without new evidence.

### 9.3 Reversal and compatibility

A merged feature that proves harmful is reverted or replaced through a recorded decision. The record identifies the harm, affected users, editions, platforms, data or source compatibility, migration path, and verification. Reversal in a released edition normally follows the deprecation policy unless an urgent security or correctness issue justifies immediate action. Explain and record emergency exceptions.

**Specification defects:** Correcting a wrong specification rule invalidates the verification evidence that depends on it. That evidence must be re-verified, never relabeled, and any change to normative behavior gets a compatibility analysis.

### 9.4 Decision records

Architecture, language, security, platform, compatibility, and significant feature decisions use durable decision records. Each record includes:

- identifier, date, status, owner, and contributing/reviewing roles;
- problem statement, requirements, constraints, assumptions, and evidence sources;
- options considered, including at least two credible alternatives when they exist;
- chosen option and reasons, rejected options and reasons, and dissenting views;
- weighted criteria or a justified qualitative comparison;
- consequences, dependencies, risks, security and compatibility effects;
- verification and success criteria;
- evidence that would cause the decision to be revisited.

Use explicit statuses such as Proposed, Accepted, Rejected, Superseded, and Revisited. A rejected option must not be re-proposed without new evidence, changed requirements, or an explicit reason to reopen it.

## 10. Agent roles and coordination

Use specialized agents or reviewers for decisions and work. Each role has a defined mandate, inputs, authority limits, and output format. Assign roles according to the work; use multiple disciplines where a decision crosses boundaries. Role names do not by themselves establish competence or independence.

Roles include, at minimum:

- **Language designer:** proposes syntax, language structure, and semantics, with trade-offs and interaction analysis.
- **Type theorist / semantics specialist:** checks type-system soundness, inference, effects, ownership, and formal semantic proposals.
- **Compiler architect and engineers:** design and implement front end, middle end, back end, IR, optimization, and cross-compilation.
- **Runtime engineer:** designs memory management, scheduling, concurrency, panic behavior, resource lifecycle, and platform abstraction.
- **Verification engineer:** develops formal models, proofs where feasible, reference implementations, conformance tests, property-based tests, and independent checks.
- **Security engineer / reviewer:** reviews attack surfaces, unsafe boundaries, memory safety, dependencies, build systems, runtime security, and supply chain.
- **Safety-assurance specialist:** assesses applicable assurance standards, tool qualification, evidence, and limitations for intended use cases.
- **Legal, export-control, and ethics reviewer:** identifies issues requiring qualified human or institutional determination and records the review boundary.
- **Usability researcher:** designs and analyzes developer studies and user-facing evaluations.
- **LLM usability researcher:** designs reproducible model evaluations and interprets their limitations.
- **Standard-library and API designer:** defines APIs for consistency, safety, stability, and learnability.
- **Tooling and ecosystem engineer:** builds package, build, language-server, debugger, documentation, distribution, and migration tools.
- **Platform and hardware specialist:** assesses OS, architecture, ABI, embedded, accelerator, and target-specific behavior.
- **Accessibility specialist:** evaluates accessibility and assistive-technology support.
- **Documentation and specification writer:** maintains normative specifications, tutorials, references, rationale, and migration documents.
- **Prior-art researcher:** surveys languages, papers, standards, benchmarks, vulnerabilities, and post-mortems, and records sources.
- **Adversarial reviewer:** challenges assumptions and searches for unsound cases, hidden coupling, bypasses, and incorrect claims before merge.
- **Release and supply-chain engineer:** manages reproducibility, provenance, artifact signing, SBOMs, release automation, and recovery evidence.

### 10.1 Role output and review rules

Each substantive role handoff includes, as applicable:

1. assigned objective and scope;
2. inputs and evidence consulted;
3. assumptions and constraints;
4. methods and work performed;
5. findings and unresolved questions;
6. alternatives considered and rejected;
7. recommendation and rationale;
8. risks, uncertainty, and limitations;
9. verification evidence and reproducibility instructions;
10. files, interfaces, and next handoff requirements.

The author of a change may not be its sole reviewer. A reviewer must be a distinct person or genuinely separate agent execution/entity from the author; changing role labels or asking the same execution to review its own work does not satisfy this rule. At least one reviewer with a different relevant role must review substantive changes. High-risk changes require additional review proportionate to the risk. Where feasible, reviewers should use independent reasoning, test generation, implementation paths, or tools. Disclose shared models, model families, source material, code, assumptions, toolchains, and test oracles that limit independence; do not imply stronger independence than was established. If the required reviewer or specialist is unavailable, record the gap and do not merge or release a change whose mandatory review gate remains unsatisfied. An AI agent may research, draft, analyze, and prepare evidence for specialist work, but its assigned role name does not establish professional qualification, legal authority, regulatory authority, or independent human approval. Where law, a standard, customer contract, ethics process, or assurance plan requires a qualified human or institution, obtain that review and record who accepted the result.

Decision records identify contributing roles and dissent. A role's evidence-based claims cite their sources; unsupported judgments are labeled as opinions or hypotheses. Disagreements are resolved through evidence. If reviewers remain deadlocked after a meaningful evidence exchange, present the owner with the options, consequences, uncertainties, and recommendation. Record the owner's decision and preserve dissent. Roles may be added when justified; record their mandate.

**Review degradation ladder:** (1) review by a separate agent execution or person other than the owner; (2) if unavailable, owner review with the independence limit recorded and the claim labeled accordingly, for internal changes only; (3) otherwise blocked. Release-affecting and high-risk changes require level 1. Self-approval is never permitted.

### 10.2 Multi-agent coordination and provenance

- Parallel agents work on separate branches, worktrees, or isolated workspaces with one integration point. Two agents must not edit the same component concurrently without an explicit handoff and conflict-resolution plan.
- Every merged change records contributing roles, relevant agent/model identifiers and versions, material prompts or task specifications where required for audit, source provenance, and the merge authority. Identify the human who approved the merge when human approval was required, or the pre-approved repository policy and automation identity governing an authorized automated merge. Never fabricate or imply a human approval that did not occur.
- Agent-generated code is subject to the same license, provenance, security, and review requirements as human-written code. Code whose origin or licensing cannot be established must not be merged.
- Preserve enough information to reproduce important agent-assisted decisions without retaining secrets or unnecessary personal data.
- Human accountability remains explicit. Agents must not make legal determinations, approve their own release authority, grant themselves credentials, or bypass owner-reserved decisions.

## 11. Repository, greenfield boundary, and autonomy

### 11.1 Greenfield starting point

**Owner decision (2.3.0): existing repository as baseline.** The existing Omni repository is the authoritative project baseline. This amends the greenfield starting-point rule above. Existing code, tests, specifications, and status records are carried forward as project work, but every carried-forward claim is inherited only as an unverified claim until re-run against the Stage A requirements in §7 and recorded as an evidence record under §8.1. Nothing passes merely because it exists. Any component whose origin or license cannot be established must be reimplemented or excluded before merge (§10.2). External public prior art rules in this section still apply to new material.

The project begins from scratch in a new repository created specifically for this goal. The new repository is the sole project baseline. No existing repository, codebase, compiler, prior implementation, design document, architecture, specification, test suite, build configuration, status file, benchmark result, verification result, or completion claim is inherited as project work or evidence.

Earlier project-specific material, including any earlier Omni project or repository, is not a baseline and must not be inspected by default. It may be inspected only when the owner explicitly supplies or authorizes it as external research material. Such material remains external reference material. Its code, tests, specifications, design decisions, project history, and verification claims must not be copied, ported, translated, mechanically derived, or represented as completed work in this project. A conceptual approach may be independently researched and reconsidered through the normal prior-art and decision-record process. Any adopted concept must be justified against current requirements and evidence, not inherited because it appeared in an earlier project.

General public prior art—published languages, specifications, papers, standards, source repositories, tools, and research—is legitimate research input. Record sources, versions, access or publication dates, relevant licenses, and the specific ideas or evidence used. Public availability does not by itself grant permission to copy, adapt, redistribute, or incorporate source code, tests, documentation, or other protected expression. Any reuse or adaptation must have a documented legal and license basis, compatible provenance, and required notices or obligations. Keep independently implemented concepts distinct from copied or adapted implementation material. Distinguish independently established project decisions from externally sourced facts and concepts.

No prior progress, test result, benchmark, certification, platform claim, or self-hosting result carries forward. Establish new baselines and new evidence within the new repository.

**Reconciliation record (decided 2.3.0):** Outcome (a), existing repository as baseline. Inventory as of commit bfc213533e83373faed710a01bf7aee74f860bc0b6900444343fc46e0cc182f9 (SHA-256 object format; single repository at the project root): (1) Rust workspace: root Cargo.toml, compiler crate at src/compiler, fuzz crate at src/compiler/fuzz; license MIT (owner-stated; LICENSE file to be added to the repo root); (2) Python interpreter: src/interpret.py (single file; no pyproject.toml or setup.py); license MIT (owner-stated; LICENSE file to be added to the repo root); (3) tests, benchmarks, and status documents: not yet inventoried. Every component is Carried forward and Unverified until re-run against Stage A. Authorship and license origin must be recorded for each component before merge; anything unclear is reimplemented or excluded. Previously recorded results are not evidence until re-verified. Project license: MIT (owner-selected). Add a LICENSE file before public release (§4).

### 11.2 Repository initialization and project records

Before the first implementation commit:

- create or designate the new repository and record its identity, owner, visibility, license status, and initial commit/state;
- define the canonical locations and ownership of the goal, requirements register, specifications, decision records, authoritative status, evidence, and release records;
- establish branch protection and review expectations where supported;
- record toolchain and dependency-management choices;
- define the initial security, threat, privacy, and resource assumptions;
- identify what is deliberately not yet decided.

Keep exactly one authoritative project status document. It records current stage, accepted milestone status, exact commit SHAs, relevant CI run identifiers and links, test and benchmark evidence, known defects, risks, blockers, resource use, decisions awaiting the owner, and next actions. Do not create parallel status documents that disagree. Other documents may serve their own distinct purposes, such as specifications, requirements, decision records, and detailed test reports.

### 11.3 Repository safety and history

Never force-push, rewrite published history, or use destructive operations such as hard reset or indiscriminate clean/delete commands. Do not overwrite or delete user work, untracked files, generated evidence, or existing history without inspecting the impact and obtaining explicit authorization where destructive. Prefer small, reviewable local commits. Preserve experimental work in appropriately named branches or workspaces. Push, publish, create public releases, or open external pull requests only when explicitly authorized by the owner. A stop request does not authorize destructive cleanup or publication.

### 11.4 Autonomy and reserved decisions

Proceed autonomously on reversible engineering work that is within the accepted requirements, approved resource limits, and repository permissions. Do not block unrelated work because a separate decision is pending. When blocked, state the decision needed, options, consequences, and recommendation once, then continue unblocked tasks.

The following are owner-reserved unless explicitly delegated:

- license selection and public release authorization;
- spending, paid services, subscriptions, and material infrastructure commitments;
- export-control, legal, trademark, or regulatory determinations;
- changes to mission, accepted mandatory requirements, stage exit criteria, or project scope;
- scope reduction or acceptance of unmet criteria;
- public disclosure of sensitive security information;
- release signing authority and custody of signing credentials;
- destructive repository operations, history rewriting, and publication actions;
- decisions affecting user data, privacy, or external data sharing beyond an approved policy.

No agent may approve its own reserved decision. The reserved list also includes the §2.2 core decisions, the §11.1 reconciliation outcome, the target assurance standard, and the resource envelope. Record the explicit delegation or approval and its scope. When no approval or budget exists, do not assume permission.

## 12. Reporting and evidence

After each meaningful development cycle, report:

- what changed, including files, interfaces, requirements, and exact commit SHAs;
- which stage and acceptance criteria moved, with evidence for each;
- requirements implemented, verified, deferred, rejected, or superseded;
- commands, tool versions, environments, and configurations used, with results;
- tests and checks passed, failed, skipped, or not run, including reasons;
- benchmark methodology, baselines, results, variance, and limitations;
- security findings, miscompilations, regressions, failures, and root-cause resolution;
- decisions made, alternatives rejected, roles involved, and unresolved dissent;
- effort and resource use, including actual or forecast spend where available;
- features abandoned, reverted, or scope-reduced, with their records;
- evidence provenance, reproduction instructions, and independent-review status;
- open assumptions, uncertainties, risks, external blockers, and owner decisions required;
- the next highest-value gap and why it is next.

Reports must be factual. Do not inflate counts, present plans as implementations, present tests as proofs, describe partial features as complete, or claim success when a command was not run. Distinguish local results from CI results and independently reproduced results. Include negative and inconclusive findings. A report listing only successes is incomplete.

Evidence must be retained in a form appropriate to its value and sensitivity. Record exact source revisions, tool versions, configurations, logs or summaries, artifact hashes, CI run identifiers, and reproduction steps. Do not place credentials, private keys, tokens, or unnecessary personal information in evidence records.

**Reporting cadence:** Give a full report at each milestone and weekly during active development. Other cycle reports cover only changes, evidence, failures, and new risks.

## 13. Goal maintenance and long-term evolution

- The owner reviews this goal at least every six months, whenever a stage completes, and whenever a major assumption, threat, standard, or project direction materially changes.
- Changes to this goal receive a version number, date, reason, and approver. Use a consistent versioning policy: a major revision changes the mission, fundamental constraints, greenfield boundary, or principal acceptance model; a minor revision adds or materially refines requirements, governance, or acceptance criteria without changing the mission; a patch revision corrects wording, organization, or non-substantive ambiguity without changing obligations. When classification is debatable, explain it in the revision record. Preserve earlier versions. Record which requirements, decisions, milestones, and in-progress work are affected by each revision.
- A goal change does not automatically invalidate work already merged. State explicitly which work remains valid, needs reassessment, or must be changed, and why.
- If the goal is contradictory, infeasible, unsafe, legally restricted, or materially incomplete, record the issue and its evidence. Ask the owner for a ruling when the conflict affects an owner-reserved decision or accepted requirement. Continue independent, unblocked work.
- Do not silently weaken a requirement or redefine a completion criterion to make a milestone appear complete. Requirement and scope changes follow §§2, 7, 9, and 11.
- Maintain separate records for accepted requirements, provisional research candidates, rejected proposals, and future opportunities. Research candidates are not mandatory implementation commitments until accepted through the requirements process.
- After both Stage B and Stage C have been accepted, revise this goal into or supplement it with a maintenance and evolution charter covering supported editions, security response, compatibility, deprecation, release cadence, ecosystem stewardship, platform policy, and long-term research. If Stage C is accepted before Stage B, continue the remaining production-platform work under this charter rather than treating the project as fully complete. Preserve the historical goal and follow the versioning and approval rules above.

### Revision history

- **2.3.0 — 2026-12-24:** Added technical thesis and core decisions, assurance-target declaration, trust-root decision, resource envelope, Stage A verification floor and mandatory reference interpreter, go/no-go checkpoint, review degradation ladder, specification-defect rule, repository reconciliation, and reporting cadence. No existing requirement was removed.

- **2.2.0 — 2026-12-18:** Owner-requested refinement following additional consistency and engineering reviews. Clarified observational compiler equivalence; distinguished build-payload reproducibility from signing/attestation metadata; defined platform support tiers and evidence modes; linked stable language features to accepted and verified requirements; consolidated claim-specific TCB requirements; strengthened DDC applicability analysis, risk and residual-risk handling, public-source licensing boundaries, independent reviewer identity, and merge-authority provenance; clarified Project Genesis bootstrap selection and milestone exception rules; and added compile-time execution threat coverage, explicit accessibility/internationalization baselines, separate compatibility dimensions, and production-profile dispositions for static analysis, fuzzing, profiling, and migration tooling.
- **2.1.0 — 2026-12-18:** Owner-requested refinement. Separated requirement decision, implementation, verification, and release-disposition states; added explicit requirement acceptance criteria, a language-feature lifecycle, claim-specific TCB and verification-infrastructure registers, a standards-applicability register, Project Genesis, independent Stage B/Stage C milestone tracks, a mandatory production release profile, release-channel governance, recovery exercises, standardized evidence records, stronger research-source evaluation, implementation/test-integrity rules, cryptographic and safety-assurance boundaries, clearer limits on agent qualifications and human authority, and a goal-versioning policy. Rechecked the revised charter for internal consistency and retained the greenfield boundary.
- **2.0.0 — 2026-12-18:** Substantive owner-requested revision. Preserved the original mission and 13-section structure while strengthening requirements traceability, formal semantics, compiler trust, self-hosting evidence, risk-based verification, stage acceptance, product versioning, security and supply-chain assurance, agent independence, autonomy boundaries, greenfield isolation, and long-term evolution. This revision does not authorize reuse of any earlier Omni repository or project artifacts as a baseline.
- **1.0.0 — Prior version:** Original perpetual-goal charter. Preserved separately as `omni-perpetual-goal-v1-2026-12-18.md`.









