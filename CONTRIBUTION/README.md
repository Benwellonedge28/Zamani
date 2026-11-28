Zamani Universal Contribution Handbook

1. Document identity

Property| Description
Repository| Benwellonedge28/Zamani
Project| Zamani Universal Trinity Language and Compiler Ecosystem
Document| CONTRIBUTION/README.md
Classification| Repository-wide contribution standards
Governing authority| Root AGENTS.md
Scope| All existing and future repository components
Audience| Human developers, maintainers, researchers, AI agents and automated contributors
Status| Proposed normative contribution handbook

---

2. Purpose

The Zamani Universal Contribution Handbook establishes the comprehensive engineering procedures, development standards, architectural practices, documentation requirements, verification procedures and operational responsibilities governing contributions to Zamani.

This handbook translates the principles and mandatory requirements established in the root engineering constitution into actionable engineering procedures.

Its purpose is to ensure that every contribution is:

- Architecturally consistent.
- Correct by design.
- Secure by design.
- Privacy-preserving.
- Resource-aware.
- Scalable.
- Extensible.
- Portable.
- Reproducible.
- Verifiable.
- Maintainable.
- Properly documented.
- Compatible with applicable existing contracts.
- Suitable for its intended production responsibilities.
- Traceable to an authorized assignment.

The handbook MUST support the long-term development of Zamani without creating unnecessary dependencies on individual contributors, organizations, hardware architectures, operating systems, service providers or technological generations.

---

3. Governing constitution

The "Zamani Universal Engineering Constitution" (../AGENTS.md) establishes the repository-wide engineering requirements governing this handbook.

The contribution handbook MUST NOT:

- Replace the engineering constitution.
- Weaken constitutional requirements.
- Introduce unauthorized constitutional exceptions.
- Establish conflicting architectural authority.
- Bypass repository-owner authorization.
- Override applicable security requirements.
- Remove mandatory verification obligations.

Where a contribution procedure conflicts with the engineering constitution, the conflict MUST be documented and resolved through the applicable governance procedure.

Contributors MUST NOT silently select whichever requirement is easier to satisfy.

The contribution handbook provides procedural guidance subordinate to the engineering constitution and the applicable instruction hierarchy.

---

4. Universal engineering mission

Every contribution MUST advance Zamani's long-term architectural objective:

Program Once, Compile Once, Run Everywhere, Anywhere, Forever — POCO-REAF.

This objective encompasses the preservation and portability of computational intent across:

- Programming models.
- Operating systems.
- Processor architectures.
- Instruction sets.
- Hardware generations.
- Classical computing environments.
- Quantum computing environments.
- Hybrid computing environments.
- Distributed computing environments.
- Artificial intelligence systems.
- Hardware description environments.
- Accelerator technologies.
- Runtime implementations.
- Deployment environments.
- Future computational paradigms.

POCO-REAF is an architectural objective.

It MUST NOT be interpreted as a guarantee that every compiled artifact can execute directly on every existing or future target.

Where execution requires translation, interpretation, virtualization, recompilation, capability negotiation or compatibility adaptation, those requirements MUST be explicitly represented.

Unsupported capabilities MUST be reported accurately.

---

5. Normative terminology

The following terminology applies throughout this handbook.

Term| Meaning
MUST| Mandatory requirement
MUST NOT| Absolute prohibition
REQUIRED| Necessary condition for acceptance
SHALL| Mandatory obligation
SHALL NOT| Prohibited action
SHOULD| Expected practice unless a documented justification exists
SHOULD NOT| Discouraged practice requiring justification
MAY| Permitted action or implementation choice
FORBIDDEN| Prohibited practice

Recommendations MUST NOT be interpreted as authorization to violate mandatory requirements.

Examples and reference structures MUST NOT be interpreted as authorization to introduce unapproved architectural changes.

---

6. Scope of applicability

This handbook applies recursively to all existing and future components of Zamani.

Its applicability includes, but is not limited to:

6.1 Language infrastructure

- Language specifications.
- Grammar definitions.
- Lexical specifications.
- Syntax definitions.
- Language dialects.
- Grammar ownership.
- Grammar conformance.
- Grammar compatibility.
- Language evolution.
- Extension mechanisms.
- Type systems.
- Effect systems.
- Capability systems.
- Resource declarations.
- Language interoperability.

6.2 Compiler infrastructure

- Lexical analysis.
- Parsing.
- Abstract syntax trees.
- Structural validation.
- Semantic analysis.
- Type checking.
- Intermediate representations.
- ZUIR.
- Domain-specific intermediate representations.
- Optimization.
- Lowering.
- Code generation.
- Target selection.
- Artifact generation.
- Compilation diagnostics.
- Compiler verification.

6.3 Computational domains

- Classical computing.
- Quantum computing.
- Hybrid computing.
- Distributed computing.
- Parallel computing.
- Artificial intelligence.
- Scientific computing.
- Symbolic computing.
- Probabilistic computing.
- Hardware description.
- Accelerator computing.
- Nanocomputing.
- Future computational domains.

The inclusion of a computational domain in this handbook does not establish that its implementation currently exists or is complete.

6.4 Execution infrastructure

- Runtime systems.
- Execution engines.
- Memory management.
- Resource management.
- Hardware abstraction.
- Device integration.
- Scheduling.
- Communication.
- Distributed execution.
- Execution isolation.
- Recovery.
- Resilience.
- Capability negotiation.

6.5 Development ecosystem

- Danga.
- Package management.
- Dependency resolution.
- Build orchestration.
- Package registries.
- Standard libraries.
- Language servers.
- Debuggers.
- Formatters.
- Development tools.
- Documentation generators.
- Testing infrastructure.
- Benchmarking infrastructure.
- Verification infrastructure.

6.6 Repository infrastructure

- Source files.
- Configuration files.
- Documentation.
- Design specifications.
- Dependency manifests.
- Lockfiles.
- Generated artifacts.
- Examples.
- Tests.
- Benchmarks.
- Container configurations.
- CI/CD workflows.
- Release infrastructure.
- Security policies.
- Repository automation.

No component is exempt because it is experimental, newly introduced, independently maintained or located outside the primary source directory.

---

7. Instruction hierarchy

Contributors MUST resolve applicable instructions before beginning an assignment.

The governing order established by the engineering constitution is:

1. Repository owner's explicitly authorized instructions.
2. Root AGENTS.md.
3. Applicable nested AGENTS.md files.
4. Approved architectural decisions.
5. Approved component design specifications.
6. File-level implementation contracts.
7. Existing public interfaces and established compatibility requirements.
8. Repository contribution standards.

Nested instructions MAY specialize or strengthen repository-wide requirements.

They MUST NOT weaken mandatory safety, security, correctness or authorization requirements.

The existence of a repository document MUST NOT be interpreted as authorization to execute unrelated actions, disclose confidential information or bypass access controls.

Unresolved instruction conflicts MUST be reported before proceeding with affected work.

---

8. Contribution handbook organization

The handbook is organized into specialized directories according to engineering responsibility.

The following structure defines the intended organization of the completed handbook.

CONTRIBUTION/
├── README.md
├── ARCHITECTURE.md
│
├── governance/
├── getting_started/
├── architecture/
├── structure/
├── design/
├── implementation/
│
├── components/
│   ├── compiler/
│   ├── quantum/
│   ├── classical/
│   ├── runtime/
│   ├── danga/
│   ├── stdlib/
│   └── tooling/
│
├── security/
├── verification/
├── testing/
├── benchmarking/
├── documentation/
├── compatibility/
├── dependencies/
├── ci_cd/
├── git/
├── agents/
├── quality/
├── maintenance/
├── templates/
└── checklists/

The existing ARCHITECTURE.md records the proposed detailed handbook organization.

The handbook structure MUST be reconciled with the actual repository before final integration.

Additional directories MAY be introduced where repository inspection establishes a legitimate responsibility not adequately covered by the existing organization.

Directories MUST NOT be introduced solely to make the handbook appear comprehensive.

Every directory MUST have a clearly defined responsibility.

Every handbook subdirectory MUST contain a README.md explaining its purpose, scope, applicable documents and navigation.

The existence of a handbook directory MUST NOT be interpreted as evidence that a corresponding implementation component exists.

---

9. Handbook responsibility register

9.1 Governance

Location: "CONTRIBUTION/governance/"

Defines engineering authority, authorization, architectural decision procedures, conflict resolution and constitutional amendment procedures.

Governance documents establish how decisions are made, approved, recorded and enforced.

9.2 Getting started

Location: "CONTRIBUTION/getting_started/"

Defines contributor prerequisites, development environment preparation, repository setup, toolchain configuration and initial contribution procedures.

Setup instructions MUST reflect actual repository requirements.

9.3 Architecture

Location: "CONTRIBUTION/architecture/"

Defines architectural principles, component boundaries, dependency direction, domain neutrality, extensibility, interoperability and POCO-REAF alignment.

9.4 Structure

Location: "CONTRIBUTION/structure/"

Defines repository, crate, component, directory, subdirectory, nested directory, file and module organization.

It also establishes naming, visibility and public export procedures.

9.5 Design

Location: "CONTRIBUTION/design/"

Defines master designs, component specifications, subsystem specifications, file-level contracts, dependency graphs, implementation order, integration contracts and design acceptance criteria.

9.6 Implementation

Location: "CONTRIBUTION/implementation/"

Defines Safe Rust development, coding standards, canonical identities, interfaces, error handling, configuration, resource management, concurrency, cancellation, determinism, serialization, performance and scalability.

9.7 Components

Location: "CONTRIBUTION/components/"

Defines component-specific contribution procedures.

Component-specific documents MUST reference authoritative component specifications rather than establish competing architectural definitions.

Additional component procedures MUST be introduced when justified by the actual repository architecture.

9.8 Security

Location: "CONTRIBUTION/security/"

Defines threat modeling, capability security, input validation, cryptography, dependency security, supply-chain integrity, privacy, sovereignty, secret management and vulnerability reporting.

9.9 Verification

Location: "CONTRIBUTION/verification/"

Defines formal verification, invariants, semantic equivalence, mathematical correctness, proof requirements and verification evidence.

9.10 Testing

Location: "CONTRIBUTION/testing/"

Defines unit, integration, end-to-end, regression, property-based, fuzz, security, resource, compatibility, concurrency and mathematical testing procedures.

9.11 Benchmarking

Location: "CONTRIBUTION/benchmarking/"

Defines benchmark methodology, reproducibility, statistical analysis and performance regression assessment.

9.12 Documentation

Location: "CONTRIBUTION/documentation/"

Defines documentation standards, design documentation, documentation-only assignments, source documentation, API documentation, examples and documentation review.

9.13 Compatibility

Location: "CONTRIBUTION/compatibility/"

Defines API stability, backward compatibility, forward compatibility, platform compatibility, format versioning, migration and deprecation.

9.14 Dependencies

Location: "CONTRIBUTION/dependencies/"

Defines dependency selection, dependency review, Cargo manifests, feature management, lockfiles and licensing.

9.15 Continuous integration and delivery

Location: "CONTRIBUTION/ci_cd/"

Defines formatting, linting, compilation, testing, security checks, feature matrices, container verification, release procedures and failure resolution.

Actual repository workflows remain authoritative for the automated checks they require.

9.16 Git

Location: "CONTRIBUTION/git/"

Defines branch management, commit standards, pull requests, batch management, code review, merge requirements and repository integrity.

9.17 Agents

Location: "CONTRIBUTION/agents/"

Defines requirements for AI agents, autonomous contributors, repository inspection, instruction resolution, authorization, file-by-file execution, evidence collection and completion reporting.

9.18 Quality

Location: "CONTRIBUTION/quality/"

Defines design readiness, implementation readiness, individual file completion, component completion, production readiness, technical debt and quality gates.

9.19 Maintenance

Location: "CONTRIBUTION/maintenance/"

Defines bug reporting, defect resolution, refactoring, migration, incident response and long-term maintenance.

9.20 Templates

Location: "CONTRIBUTION/templates/"

Provides standardized engineering document structures.

Templates MUST support meaningful engineering decisions rather than encourage superficial completion of mandatory fields.

9.21 Checklists

Location: "CONTRIBUTION/checklists/"

Provides actionable verification checklists for major contribution stages.

Checklist completion MUST be supported by actual evidence where verification is required.

---

10. Mandatory repository inspection

Before beginning any contribution, contributors MUST inspect the relevant repository state.

Repository inspection MUST establish, where applicable:

- Repository identity.
- Target branch.
- Base commit SHA.
- Working tree status.
- Root engineering constitution.
- Applicable nested instructions.
- Existing directory structure.
- Existing implementation.
- Relevant design documents.
- File-level contracts.
- Public interfaces.
- Dependency manifests.
- Feature configuration.
- Module declarations.
- Integration boundaries.
- Tests.
- Benchmarks.
- CI/CD workflows.
- Pending changes affecting the assignment.

Repository-wide assignments require repository-wide inspection.

Contributors MUST distinguish between:

- Files discovered.
- Files retrieved.
- Files partially inspected.
- Files fully inspected.
- Files verified.
- Files inaccessible.
- Files excluded with documented justification.

Directory enumeration alone MUST NOT be represented as complete file inspection.

A file MUST NOT be marked fully inspected when its retrieved content is truncated or incomplete.

When repository access is paginated, contributors MUST continue through the applicable pages before claiming complete enumeration.

Where complete inspection cannot be performed, the limitation MUST be disclosed and affected completion claims MUST remain qualified.

---

11. Repository inspection evidence

Significant assignments MUST maintain an inspection record containing applicable information.

Field| Requirement
Repository| Exact repository identity
Branch| Inspected branch
Commit| Immutable baseline commit SHA
Path| Repository-relative file path
File identity| Blob SHA or equivalent identifier where available
Inspection status| Complete, partial, inaccessible or not inspected
Applicable instructions| Governing documents
Relevant contracts| Identified architectural or implementation contracts
Findings| Relevant observations
Limitations| Unresolved inspection restrictions

Inspection evidence MUST remain traceable to the repository revision against which the assignment was performed.

If the repository changes during an assignment, affected files and contracts MUST be reconciled before submission.

---

12. Universal contribution lifecycle

Every significant contribution MUST follow an appropriate engineering lifecycle.

Assignment identification
          |
          v
Authorization verification
          |
          v
Repository inspection
          |
          v
Instruction resolution
          |
          v
Scope and component identification
          |
          v
Design contract inspection
          |
          v
Dependency analysis
          |
          v
Implementation planning
          |
          v
Independent file preparation
          |
          v
File-level verification
          |
          v
Component integration verification
          |
          v
Repository-wide checks where applicable
          |
          v
Change-set review
          |
          v
Authorized submission
          |
          v
Repository state verification
          |
          v
Completion reporting

The lifecycle MUST be adapted to the nature of the assignment.

Documentation-only assignments MUST NOT introduce executable implementation changes.

Read-only assignments MUST NOT modify repository contents.

A contributor MUST NOT bypass a required stage solely to reduce execution time.

---

13. Contribution classifications

Every assignment MUST identify its authorized contribution classification.

Classification| Authorized purpose
Inspection| Read and analyze repository contents
Research| Investigate technical alternatives
Architecture| Establish or revise architectural contracts
Design| Prepare implementation specifications
Documentation| Create or improve documentation
Implementation| Implement authorized functionality
Testing| Develop or improve verification coverage
Verification| Evaluate correctness and compliance
Maintenance| Correct defects and maintain existing capabilities
Refactoring| Improve internal organization while preserving contracts
Security| Investigate or remediate authorized security concerns
Release| Prepare authorized distribution artifacts
Infrastructure| Maintain authorized development or deployment infrastructure

An assignment MAY contain multiple classifications when explicitly authorized.

Authorization for one classification MUST NOT automatically authorize unrelated classifications.

---

14. Independent-file-first development

Contributors MUST prepare individual files according to their actual dependency relationships.

Foundational contracts MUST be established before dependent contracts.

The recommended engineering sequence is:

1. Canonical identities.
2. Error contracts.
3. Fundamental types.
4. Value objects.
5. Configuration.
6. Resource policies.
7. Capability declarations.
8. Foundational interfaces.
9. Data models.
10. Validation.
11. Algorithms.
12. Execution.
13. Integration.
14. Adapters.
15. Serialization.
16. Public facades.
17. Integration verification.

The sequence MUST be adjusted according to the actual dependency graph.

Files MUST NOT be generated as unrelated collections of speculative functionality.

Contributors MUST consider downstream requirements before finalizing foundational contracts.

Necessary corrections to foundational files remain permissible when justified and reviewed.

The objective is stable engineering contracts, not the prohibition of legitimate corrections.

---

15. Documentation development procedure

Documentation MUST be developed with the same architectural discipline applied to implementation.

Each significant document MUST establish:

- Document identity.
- Purpose.
- Scope.
- Governing authority.
- Responsibilities.
- Non-responsibilities.
- Applicable terminology.
- Normative requirements.
- Engineering procedures.
- Integration requirements.
- Verification requirements.
- Acceptance criteria.
- Related specifications.
- Known limitations where applicable.

Documents MUST be written individually before integration into a larger documentation change set.

A document MUST NOT be accepted merely because it exists.

A document MUST NOT be considered complete when mandatory engineering decisions remain unspecified.

Where a decision requires repository-owner authorization, the document MUST identify that dependency rather than invent approval.

---

16. File-level implementation contracts

Nontrivial implementation files MUST be governed by an approved design specification.

The specification MUST establish applicable:

- Exact repository path.
- Component ownership.
- File responsibility.
- Explicit non-responsibilities.
- Required imports.
- Allowed dependencies.
- Forbidden dependencies.
- Public interfaces.
- Internal structures.
- Function signatures.
- Trait contracts.
- Input requirements.
- Output guarantees.
- Preconditions.
- Postconditions.
- Invariants.
- Error conditions.
- Resource consumption.
- Concurrency behavior.
- Cancellation behavior.
- Security requirements.
- Serialization requirements.
- Compatibility requirements.
- Integration requirements.
- Testing requirements.
- Acceptance criteria.

Implementation MUST NOT proceed against materially incomplete contracts when doing so requires speculative architectural decisions.

---

17. Universal implementation principles

Every implementation MUST preserve the engineering principles established by AGENTS.md.

These include:

- Separation of concerns.
- Single authoritative ownership.
- Explicit interfaces.
- Strong typing.
- Minimal coupling.
- High cohesion.
- Dependency inversion.
- Composability.
- Determinism where possible.
- Resource awareness.
- Capability-based operation.
- Hardware independence.
- Operating-system independence.
- Provider independence.
- Extensibility.
- Reproducibility.
- Testability.
- Verifiability.
- Security by design.
- Privacy by design.
- Compatibility.
- Explicit failure handling.
- Long-term maintainability.

A component MUST NOT accumulate unrelated responsibilities merely because it provides a convenient implementation location.

---

18. Safe Rust policy

First-party Zamani implementation code MUST use Safe Rust unless an exception is explicitly authorized under the engineering constitution.

Unsafe code MUST NOT be introduced as a convenience mechanism.

Where an authorized exception exists, it MUST include applicable:

- Safety contracts.
- Ownership requirements.
- Lifetime requirements.
- Memory invariants.
- Threat analysis.
- Failure handling.
- Platform limitations.
- Verification evidence.
- Independent review.

Authorized unsafe operations MUST include appropriate SAFETY documentation.

The existence of a SAFETY comment alone does not authorize unsafe code.

Existing unsafe code MUST be inspected before introducing enforcement changes that could invalidate existing compilation paths.

Dependencies containing unsafe code MUST undergo appropriate security and supply-chain assessment.

---

19. Resource management and architectural limits

Zamani MUST NOT introduce arbitrary hardcoded architectural ceilings.

Contributors MUST distinguish between:

19.1 Architectural capacity

The ability of a component to represent, process or extend supported functionality without unnecessary fixed architectural restrictions.

19.2 Operational resource budgets

Limits required to protect actual execution environments and resources.

19.3 Mathematical constraints

Bounds derived from mathematical definitions or algorithmic correctness.

19.4 Representation constraints

Bounds derived from documented data representations, numeric ranges or encoding requirements.

19.5 Protocol constraints

Restrictions required by external or internal protocol specifications.

19.6 Hardware constraints

Restrictions derived from actual device capabilities.

Operational limits MUST be configurable, negotiated or derived from justified constraints where appropriate.

The absence of arbitrary hardcoded limits MUST NOT imply unlimited resource consumption.

Resource-intensive components MUST establish appropriate accounting, exhaustion behavior and cancellation mechanisms.

Resource exhaustion MUST NOT be misrepresented as successful completion.

---

20. Canonical ownership

Every architectural concept MUST have an identifiable authoritative owner.

Contributors MUST NOT introduce competing representations of an existing authoritative concept without approved architectural justification.

This applies to:

- Identities.
- Types.
- Abstract syntax.
- Semantic models.
- Intermediate representations.
- Quantum resources.
- Capability declarations.
- Error contracts.
- Package identities.
- Artifact identities.
- Resource policies.
- Execution contracts.
- Serialization formats.

Adapters MAY translate between representations where required.

Adapters MUST NOT silently establish competing semantic authority.

Component-specific contribution documents MUST identify existing authoritative representations before prescribing new integration procedures.

---

21. Production implementation integrity

Completed production implementations MUST NOT contain:

- Empty implementations presented as functional.
- Fabricated results.
- Artificial success responses.
- Unnecessary placeholders.
- Unimplemented execution paths presented as supported.
- Silent failures.
- Dummy production return values.
- Hardcoded demonstration data.
- Unverified algorithms presented as correct.
- Hidden operational restrictions.
- Undocumented security exceptions.

Unsupported functionality MUST be reported explicitly.

Experimental functionality MUST be identified accurately.

A successful compilation MUST NOT be interpreted as proof of production readiness.

---

22. Component integration

Every significant contribution MUST establish its integration boundaries.

Integration requirements MUST identify applicable:

- Upstream dependencies.
- Downstream consumers.
- Canonical representations.
- Interface contracts.
- Data ownership.
- Resource ownership.
- Error propagation.
- Capability negotiation.
- Version compatibility.
- Concurrency behavior.
- Security boundaries.
- Verification requirements.

Components MUST communicate through approved interfaces.

A component MUST NOT bypass another component's authoritative validation or verification responsibilities.

Target-specific behavior MUST remain within appropriate target-specific boundaries.

Provider-specific implementations MUST NOT unnecessarily contaminate domain-neutral contracts.

---

23. Verification requirements

Every meaningful contribution MUST have appropriate verification evidence.

Verification MAY include:

- Structural validation.
- Static analysis.
- Unit testing.
- Integration testing.
- End-to-end testing.
- Regression testing.
- Property-based testing.
- Fuzz testing.
- Security testing.
- Compatibility testing.
- Resource exhaustion testing.
- Cancellation testing.
- Concurrency testing.
- Mathematical reference testing.
- Formal verification.
- Serialization round-trip testing.
- Performance benchmarking.
- Documentation validation.

Verification methods MUST be selected according to the responsibilities and risks of the contribution.

Tests MUST verify meaningful behavior.

Assertions MUST NOT be weakened merely to obtain successful results.

Verification failures MUST be investigated at their underlying cause.

Unexecuted checks MUST be reported as unexecuted.

---

24. Development verification baseline

Contributors MUST inspect the actual repository manifests and CI/CD workflows before selecting verification commands.

The established repository baseline includes applicable commands such as:

cargo fmt --all -- --check
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test --all
cargo build --release

Additional verification MAY include:

cargo doc
cargo test --doc

The existing contribution guidelines also identify compiler integration test targets including:

cargo test --test lexer_tests
cargo test --test parser_tests
cargo test --test semantic_tests
cargo test --test ir_gen_tests
cargo test --test optimizer_tests
cargo test --test backend_tests
cargo test --test compiler_pipeline

Contributors MUST verify that named targets remain present and applicable at the inspected revision.

Feature-specific verification MUST be performed where relevant.

Workspace-specific commands MUST only be selected when the actual Cargo configuration establishes the applicable workspace.

The presence of a directory under crates/ does not establish Cargo workspace membership.

Actual repository workflows determine the authoritative automated verification matrix.

Documentation-only contributions MUST receive appropriate documentation verification and any additional checks required by applicable repository workflows.

---

25. Security and privacy

Every contribution MUST preserve applicable security and privacy requirements.

Contributors MUST NOT:

- Introduce hidden telemetry.
- Introduce hidden remote-control mechanisms.
- Commit secrets.
- Disclose confidential repository information without authorization.
- Bypass access controls.
- Introduce unauthorized network communication.
- Weaken security verification.
- Disable required security controls.
- Introduce undocumented privileged operations.
- Misrepresent security capabilities.

External inputs MUST be treated according to their trust boundaries.

Security-sensitive configuration MUST fail safely.

Diagnostic information MUST NOT unnecessarily expose confidential information.

Security claims MUST identify their supporting evidence and applicable operating conditions.

---

26. Compatibility and technological continuity

Contributions MUST preserve applicable existing compatibility contracts.

Compatibility assessment MUST consider:

- Source compatibility.
- API compatibility.
- Semantic compatibility.
- Intermediate representation compatibility.
- Package compatibility.
- Artifact compatibility.
- Serialization compatibility.
- Platform compatibility.
- Protocol compatibility.
- Runtime compatibility.

Breaking changes MUST be intentional, justified and authorized.

Migration procedures MUST preserve required information and semantics.

Future compatibility MUST be supported through explicit versioning, capability negotiation and extension mechanisms.

Contributors MUST NOT claim unconditional compatibility with unsupported or unknown future technologies.

---

27. Git and contribution integrity

Every repository change MUST be traceable to an authorized assignment.

Contributors MUST:

- Identify the base revision.
- Preserve unrelated changes.
- Use meaningful branch names.
- Prepare scoped commits.
- Follow Conventional Commits.
- Inspect the final change set.
- Respect repository protections.
- Preserve repository history.
- Verify the resulting repository state.

Contributors MUST NOT:

- Force-push without authorization.
- Rewrite protected history.
- Delete unrelated files.
- Discard another contributor's changes.
- Commit credentials.
- Introduce unauthorized dependencies.
- Modify unrelated components.
- Merge unauthorized pull requests.

Preparing a contribution does not automatically authorize its submission or merge.

---

28. Pull request preparation

Every significant pull request MUST identify:

- Contribution purpose.
- Authorized scope.
- Base revision.
- Affected components.
- Created files.
- Modified files.
- Deleted files.
- Architectural implications.
- Dependency implications.
- Compatibility implications.
- Security implications.
- Verification performed.
- Verification results.
- Unexecuted verification.
- Known limitations.
- Outstanding work.

Pull requests MUST remain cohesive and reviewable.

The requested batch size MUST be respected.

Files MUST be individually prepared and reviewed before inclusion in a batch.

A successful pull request creation MUST NOT be represented as successful integration or production readiness.

Pull request status, CI/CD results and merge status MUST be verified before being reported.

---

29. Offline preparation and archive-based contributions

Contributions MAY be prepared in an isolated local workspace before submission.

This includes documentation collections prepared for later repository integration.

Where an archive is used, contributors MUST:

1. Identify the repository baseline.
2. Preserve repository-relative paths.
3. Maintain an inventory of prepared files.
4. Record created, modified and proposed deleted files.
5. Validate file encodings.
6. Detect duplicate or conflicting paths.
7. Reject unauthorized absolute paths.
8. Reject path traversal entries.
9. Validate archive integrity.
10. Inspect the complete proposed change set.
11. Reconcile changes against the current repository revision.
12. Obtain applicable submission authorization.

Archive creation MUST NOT be interpreted as authorization to modify GitHub.

Archive extraction MUST NOT overwrite unrelated repository files.

Archives MUST NOT contain credentials, unnecessary build artifacts or unrelated repository contents.

Unless separately authorized, a preparation archive is a transfer artifact rather than a repository deliverable.

The intended repository files SHOULD be committed individually within the authorized change set instead of committing the preparation archive itself.

---

30. AI agents and automated contributors

AI agents MUST comply with the same engineering standards applicable to human contributors.

AI-generated content MUST NOT receive reduced verification requirements.

Automated contributors MUST:

- Verify assignment scope.
- Resolve applicable instructions.
- Inspect actual repository contents.
- Maintain traceable evidence.
- Follow approved architectural contracts.
- Prepare files individually.
- Preserve unrelated changes.
- Respect authorization boundaries.
- Report limitations.
- Verify external operation results.

Automated contributors MUST NOT:

- Invent repository contents.
- Fabricate approval identifiers.
- Fabricate test results.
- Claim unread files were inspected.
- Misrepresent incomplete work.
- Invent successful GitHub operations.
- Introduce speculative architecture without authorization.
- Treat generated content as inherently correct.

Repository Manager operations MUST comply with the actual authorization mechanisms provided by the integration.

---

31. Future component inheritance

Every future Zamani component MUST inherit applicable requirements from this handbook and the engineering constitution.

Before introducing a significant component, contributors MUST establish:

- Architectural necessity.
- Component ownership.
- Responsibilities.
- Non-responsibilities.
- Dependency boundaries.
- Integration contracts.
- Directory structure.
- Nested directory structure.
- Complete file inventory.
- File-level implementation contracts.
- Resource policies.
- Security requirements.
- Verification requirements.
- Compatibility requirements.
- Maintenance responsibilities.

Future components MUST NOT require unnecessary redesign of foundational architecture merely to obtain integration.

Extension mechanisms MUST preserve applicable existing contracts.

The absence of a component-specific contribution document MUST NOT exempt a component from universal requirements.

Where existing procedures are insufficient, appropriate specialized procedures MUST be established before affected implementation proceeds.

---

32. Contribution readiness gates

A contribution MUST pass the applicable readiness gates before acceptance.

Gate| Required evidence
Authorization| Verified assignment scope
Inspection| Relevant repository evidence
Governance| Resolved applicable instructions
Architecture| Established ownership and boundaries
Design| Sufficient engineering contracts
Structure| Approved paths and organization
Implementation| Complete authorized functionality
Security| Applicable security requirements satisfied
Resources| Justified resource behavior
Compatibility| Applicable contracts preserved
Verification| Relevant checks executed and evaluated
Documentation| Accurate and sufficient documentation
Integration| Required interfaces correctly connected
Submission| Authorized and reviewed change set

A gate MUST NOT be marked passed without supporting evidence.

A gate that does not apply MUST be identified as not applicable with appropriate justification.

Unresolved mandatory gates MUST prevent an unqualified completion claim.

---

33. Contribution status classification

Contributors MUST accurately classify work according to its actual state.

Status| Meaning
Proposed| Prepared but not approved
Approved| Authorized through the applicable mechanism
In progress| Work has begun but remains incomplete
Design complete| Applicable design requirements are satisfied
Implementation complete| Required implementation is present
Unverified| Required verification remains outstanding
Verified| Applicable verification has passed
Integration pending| Required integration remains incomplete
Integrated| Required integration has been established
Production-ready| Applicable production-readiness evidence is established
Blocked| Progress depends on an unresolved requirement
Deprecated| Scheduled for replacement or retirement under applicable policy

Design completeness MUST NOT be confused with implementation completeness.

Implementation completeness MUST NOT be confused with verification completeness.

Verification completeness MUST NOT automatically establish production readiness.

---

34. Bug reporting

Bug reports SHOULD include applicable:

- Affected repository revision.
- Affected component.
- Minimal reproducible example.
- Relevant Zamani source code.
- Expected behavior.
- Actual behavior.
- Operating system.
- Hardware environment where relevant.
- Rust version.
- Zamani version.
- Relevant feature configuration.
- Diagnostic output.
- Reproduction procedure.
- Observed impact.

Contributors SHOULD use the repository's established issue-reporting mechanisms.

Security-sensitive vulnerabilities MUST follow the applicable vulnerability reporting procedure rather than unnecessarily disclose exploitable information publicly.

---

35. Contributor conduct

All contributors MUST comply with the repository's "Code of Conduct" (../CODE_OF_CONDUCT.md).

Engineering disagreements MUST be addressed through evidence, documented reasoning and constructive review.

Contributors MUST distinguish criticism of an implementation from criticism of an individual.

Architectural disagreements MUST follow the applicable conflict resolution procedures.

No contributor's organizational position, experience or automation capability exempts them from mandatory engineering requirements.

---

36. Mandatory completion report

Every significant assignment MUST conclude with a traceable completion report.

Assignment:
Repository:
Target branch:
Base commit:

Authorized scope:

Components inspected:
Files discovered:
Files fully inspected:
Files partially inspected:
Files inaccessible:
Applicable instructions:

Files created:
Files modified:
Files deleted:

Architectural contracts satisfied:
Design contracts satisfied:
Integration contracts satisfied:

Verification performed:
Verification results:
Unexecuted checks:

Known limitations:
Outstanding work:
Completion status:

Preparation archive:
Commit:
Pull request:
Repository verification status:

Fields that do not apply MUST be identified appropriately.

Contributors MUST NOT fabricate information to complete the report.

Where no repository modification occurred, the report MUST state that fact.

---

37. Handbook document quality requirements

Every document within this handbook MUST:

- Possess a clearly defined responsibility.
- Remain consistent with the engineering constitution.
- Establish actionable engineering requirements.
- Identify applicable authority.
- Avoid unnecessary duplication.
- Distinguish mandatory requirements from recommendations.
- Reference related procedures.
- Establish meaningful acceptance criteria.
- Preserve applicable existing contribution requirements.
- Remain maintainable as Zamani evolves.

Handbook documents MUST NOT establish competing authoritative component specifications.

References MUST be validated before final handbook integration.

Planned documents MUST NOT be represented as existing documents.

Empty placeholders MUST NOT be represented as completed handbook content.

---

38. Handbook maintenance

The contribution handbook MUST evolve alongside the repository.

Maintenance MUST account for:

- New components.
- Architectural changes.
- New computational domains.
- Language evolution.
- Toolchain changes.
- Dependency changes.
- Security requirements.
- Verification improvements.
- Compatibility requirements.
- CI/CD changes.
- Repository restructuring.
- Contributor workflow improvements.

Handbook changes MUST identify affected documents and cross-references.

Contributors MUST reconcile related procedures when introducing changes that affect multiple handbook sections.

Obsolete procedures MUST be updated, deprecated or removed through authorized maintenance.

Historical architectural decisions SHOULD remain traceable through repository history.

---

39. Handbook amendment authority

Changes to this handbook MUST comply with applicable repository authorization requirements.

A handbook amendment MUST NOT modify the engineering constitution indirectly.

Where a proposed procedure requires constitutional changes, those changes MUST follow the constitutional amendment procedure established in AGENTS.md.

Contributors MUST document:

- Affected procedures.
- Reason for amendment.
- Architectural implications.
- Security implications.
- Compatibility implications.
- Affected components.
- Required verification.
- Applicable authorization.

An unresolved constitutional conflict MUST prevent adoption of the affected amendment.

---

40. Handbook acceptance criteria

The completed contribution handbook is acceptable only when:

1. Every required handbook document exists.
2. Every required document contains substantive engineering procedures.
3. Every handbook directory has an appropriate navigation document.
4. Applicable existing contribution requirements are preserved.
5. Constitutional requirements are not weakened.
6. Component-specific procedures reflect authoritative specifications.
7. Internal references are valid.
8. Architectural responsibilities are unambiguous.
9. Mandatory procedures have identifiable enforcement mechanisms.
10. Authorization boundaries are explicit.
11. Verification requirements are actionable.
12. Resource policies prohibit arbitrary architectural restrictions.
13. Future components inherit applicable requirements.
14. Existing repository conventions have been reconciled.
15. Repository inspection limitations are disclosed.
16. No unauthorized implementation changes are included.
17. The final change set has been reviewed.
18. Applicable repository-owner authorization has been obtained.

Handbook acceptance MUST be based on evidence rather than document count or document length.

---

41. Foundational references

The following existing repository documents provide foundational context for this handbook:

- "Zamani Engineering Constitution" (../AGENTS.md)
- "Repository Overview" (../README.md)
- "Existing Contribution Guidelines" (../CONTRIBUTING.md)
- "Code of Conduct" (../CODE_OF_CONDUCT.md)
- "Contribution Handbook Architecture" (ARCHITECTURE.md)
- "Repository Cargo Manifest" (../Cargo.toml)
- "Zamani Project Configuration" (../Zamani.toml)

Additional references MUST be established through inspection of the applicable repository components.

The authority of each reference MUST be interpreted according to the instruction hierarchy.

---

42. Perpetual contribution principle

Zamani contributions MUST be designed for long-term technological continuity.

Every contributor is responsible for preserving the ability of future developers to understand, verify, maintain, extend and operate the ecosystem.

Architecture MUST remain extensible.

Semantics MUST remain explicit.

Ownership MUST remain identifiable.

Resources MUST remain accountable.

Security MUST remain enforceable.

Verification MUST remain meaningful.

Documentation MUST remain accurate.

Authorization MUST remain traceable.

Implementation MUST remain honest.

Engineering quality MUST NOT be sacrificed for short-term convenience.

Program Once. Compile Once. Run Everywhere. Anywhere. Forever.

---

End of CONTRIBUTION/README.md