Zamani — Getting Started

1. Document identification

Property| Value
Document| Getting Started
Repository| Benwellonedge28/Zamani
Path| "CONTRIBUTION/getting_started/README.md"
Classification| Normative contribution procedure
Authority| Repository-wide engineering constitution
Parent document| "CONTRIBUTION/README.md"
Scope| Contributor onboarding and development readiness
Applicability| Human developers, maintainers, AI agents and automated contributors
Status| Proposed normative specification

---

2. Purpose

This document establishes the universal entry point for beginning development, research, documentation, verification, maintenance and other authorized contributions to Zamani.

Its purpose is to ensure that every contributor possesses the necessary knowledge, authorization, development environment, repository context and verification capabilities before undertaking work.

Getting started with Zamani MUST involve more than cloning the repository and compiling its source code.

Every contributor MUST understand:

- The engineering constitution.
- The repository governance hierarchy.
- The applicable architectural principles.
- The actual repository structure.
- Component responsibilities.
- Development environment requirements.
- Implementation standards.
- Security requirements.
- Resource management requirements.
- Verification obligations.
- Contribution authorization boundaries.
- Repository integration procedures.

The onboarding process MUST prepare contributors to produce maintainable, verifiable and architecturally consistent contributions without compromising Zamani's long-term objectives.

All contributions MUST advance or preserve the principle of:

Program Once, Compile Once, Run Everywhere, Anywhere, Forever — POCO-REAF.

---

3. Normative terminology

The following terminology applies throughout this document:

- MUST: Mandatory requirement.
- MUST NOT: Prohibited behavior.
- SHOULD: Expected requirement unless a documented technical justification exists.
- SHOULD NOT: Discouraged behavior requiring justification.
- MAY: Permitted behavior.
- REQUIRED: Necessary for acceptance.
- FORBIDDEN: Prohibited engineering practice.
- Contributor: Any human or automated participant performing authorized work.
- Development environment: The tools, configurations, dependencies and execution resources used to prepare or verify contributions.
- Repository baseline: An identified repository revision against which work is performed.
- Readiness: The demonstrated ability to perform a particular authorized assignment.
- Capability: An available and appropriately authorized technical operation.
- Assignment: A defined and authorized unit of contribution work.

Normative terminology MUST remain consistent with the root "AGENTS.md".

---

4. Authority and instruction hierarchy

Every contributor MUST resolve applicable instructions before beginning work.

The governing order established by the engineering constitution is:

1. Repository owner's explicitly authorized instructions.
2. Root "AGENTS.md".
3. Applicable nested "AGENTS.md" files.
4. Approved architectural decisions.
5. Approved component design specifications.
6. File-level implementation contracts.
7. Existing public interfaces and established compatibility requirements.
8. Repository contribution standards.

This document MUST NOT independently modify that hierarchy.

Where conflicting instructions are discovered, contributors MUST follow the applicable conflict resolution procedures.

Contributors MUST NOT:

- Select instructions according to implementation convenience.
- Ignore applicable nested instructions.
- Treat existing implementation defects as authorization to violate specifications.
- Treat documentation as authorization to perform unrelated external operations.
- Assume that repository access grants unrestricted modification authority.
- Treat automated tool capabilities as equivalent to repository-owner authorization.

---

5. Mandatory foundational reading

Before beginning a contribution, contributors MUST inspect the applicable foundational documents.

Document| Responsibility
"AGENTS.md"| Universal engineering constitution
"README.md"| Repository overview and project direction
"CONTRIBUTING.md"| Existing contribution guidelines
"CODE_OF_CONDUCT.md"| Contributor conduct
"CONTRIBUTION/README.md"| Comprehensive contribution handbook
"CONTRIBUTION/ARCHITECTURE.md"| Planned handbook organization
"CONTRIBUTION/governance/README.md"| Governance navigation and requirements
"CONTRIBUTION/governance/authority.md"| Authority and responsibility
"CONTRIBUTION/governance/authorization.md"| Assignment authorization
"CONTRIBUTION/governance/architectural_decisions.md"| Architectural decision procedures
"CONTRIBUTION/governance/conflict_resolution.md"| Conflict resolution procedures
"CONTRIBUTION/governance/amendments.md"| Governance amendment procedures

Contributors MUST additionally inspect applicable:

- Component-specific instructions.
- Component design documents.
- File-level implementation contracts.
- Dependency manifests.
- Existing interfaces.
- Relevant tests.
- Relevant verification procedures.
- Applicable CI/CD workflows.

The existence and applicability of referenced files MUST be verified against the selected repository revision.

Reading foundational documents MUST NOT be represented as complete repository inspection.

---

6. Getting-started directory organization

The getting-started section SHALL contain the following planned documents:

CONTRIBUTION/
└── getting_started/
    ├── README.md
    ├── prerequisites.md
    ├── environment_setup.md
    ├── repository_setup.md
    ├── toolchain_setup.md
    └── first_contribution.md

Each document MUST possess a clearly defined primary responsibility.

6.1 README.md

Responsible for:

- Contributor onboarding architecture.
- Navigation.
- Universal readiness requirements.
- Onboarding lifecycle.
- Assignment classification.
- Readiness gates.
- Integration with governance.
- Onboarding completion criteria.

6.2 prerequisites.md

Responsible for defining:

- Required foundational knowledge.
- Technical prerequisites.
- Hardware prerequisites.
- Software prerequisites.
- Domain-specific prerequisites.
- Security prerequisites.
- Verification prerequisites.
- Contributor capability assessment.

6.3 environment_setup.md

Responsible for defining:

- Development environment preparation.
- Operating-system considerations.
- Environment isolation.
- Configuration management.
- Filesystem requirements.
- Resource management.
- Environment reproducibility.
- Offline development considerations.

6.4 repository_setup.md

Responsible for defining:

- Repository access.
- Repository cloning.
- Fork-based development.
- Remote configuration.
- Branch preparation.
- Repository baseline identification.
- Working tree integrity.
- Repository synchronization.
- Repository inspection.

6.5 toolchain_setup.md

Responsible for defining:

- Rust toolchain configuration.
- Cargo configuration.
- Compiler tooling.
- Formatting tools.
- Linting tools.
- Verification tools.
- Component-specific toolchains.
- Toolchain compatibility.
- Toolchain reproducibility.

6.6 first_contribution.md

Responsible for defining:

- Initial assignment selection.
- Authorization.
- Scope definition.
- Repository inspection.
- Contribution preparation.
- File-level execution.
- Verification.
- Commit preparation.
- Pull request preparation.
- Completion reporting.

These documents constitute a planned documentation inventory.

A planned document MUST NOT be represented as existing until its presence and contents have been verified.

---

7. Scope of contributor onboarding

The onboarding process MUST accommodate contributions involving:

- Language development.
- Grammar development.
- Compiler development.
- Frontend development.
- Semantic analysis.
- Intermediate representations.
- Classical computation.
- Quantum computation.
- Hybrid computation.
- Distributed computation.
- Artificial intelligence.
- Hardware description.
- Accelerator integration.
- Runtime systems.
- Virtual machines.
- Standard libraries.
- Package management.
- Danga.
- Language servers.
- Development tools.
- Security.
- Formal verification.
- Mathematical verification.
- Testing.
- Benchmarking.
- Documentation.
- Build infrastructure.
- Continuous integration.
- Continuous delivery.
- Repository maintenance.
- Research.
- Future Zamani components.

This enumeration MUST NOT establish a permanently closed set of supported contribution categories.

New contribution categories MUST inherit the applicable onboarding requirements.

---

8. Contributor categories

8.1 Human contributors

Human contributors MUST establish the knowledge, authorization and development capabilities necessary for their assignments.

8.2 Maintainers

Maintainers MUST additionally understand:

- Repository governance.
- Architectural decision procedures.
- Review responsibilities.
- Compatibility requirements.
- Release responsibilities where applicable.
- Security reporting.
- Integration verification.

Maintainer status MUST NOT exempt an individual from applicable engineering requirements.

8.3 Automated contributors

Automated contributors include:

- AI coding agents.
- Documentation agents.
- Research agents.
- Verification agents.
- Repository management agents.
- Build automation.
- Continuous integration automation.
- Other authorized autonomous systems.

Automated contributors MUST satisfy the same applicable correctness, authorization and verification requirements as human contributors.

8.4 External contributors

External contributors MUST operate through authorized contribution mechanisms.

External contribution status MUST NOT grant unrestricted access to private infrastructure, credentials or protected repository operations.

8.5 Specialized contributors

Specialized contributors MAY possess capabilities limited to particular domains.

Examples include:

- Quantum algorithm researchers.
- Compiler engineers.
- Security researchers.
- Mathematical verification specialists.
- Hardware integration engineers.
- Documentation specialists.

Contributors MUST NOT be required to master every Zamani subsystem before contributing to a properly scoped assignment.

---

9. Assignment classification

Before preparing a development environment, contributors MUST identify the type of assignment they are authorized to perform.

Assignment type| Primary readiness requirements
Documentation| Repository context, governance, Markdown and relevant specifications
Architectural design| Architectural knowledge, dependency analysis and design contracts
Rust implementation| Rust toolchain, approved design and applicable verification
Mathematical research| Mathematical definitions, assumptions and reproducible evidence
Quantum development| Quantum semantics and relevant component contracts
Security review| Authorized scope, threat model and secure evidence handling
Testing| Applicable test infrastructure and expected behavior
Benchmarking| Reproducible workloads and measurement environment
Repository maintenance| Git, repository integrity and authorization
Release engineering| Release procedures, artifact verification and signing authorization

Assignments MAY combine multiple contribution types.

The applicable readiness requirements SHALL be derived from the combined assignment scope.

Documentation-only assignments MUST NOT require unrelated hardware or execution environments merely because those capabilities exist elsewhere in Zamani.

---

10. Onboarding lifecycle

The reference onboarding lifecycle is:

IDENTIFY CONTRIBUTION OBJECTIVE
              |
              v
RESOLVE APPLICABLE INSTRUCTIONS
              |
              v
ESTABLISH AUTHORIZED SCOPE
              |
              v
CLASSIFY ASSIGNMENT
              |
              v
ASSESS PREREQUISITES
              |
              v
IDENTIFY REPOSITORY BASELINE
              |
              v
INSPECT RELEVANT REPOSITORY STATE
              |
              v
PREPARE DEVELOPMENT ENVIRONMENT
              |
              v
CONFIGURE APPLICABLE TOOLCHAINS
              |
              v
VERIFY ENVIRONMENT CAPABILITIES
              |
              v
ESTABLISH COMPONENT CONTRACTS
              |
              v
ESTABLISH VERIFICATION PLAN
              |
              v
EVALUATE READINESS GATES
              |
              v
BEGIN AUTHORIZED CONTRIBUTION

The actual execution order MAY be adapted to the assignment's dependency relationships.

No adaptation SHALL bypass mandatory authorization, instruction resolution or verification requirements.

Where a required prerequisite cannot be satisfied, the contributor MUST report the limitation before performing work that depends upon it.

---

11. Authorization readiness

Before beginning work, contributors MUST establish:

- Repository identity.
- Authorized assignment.
- Permitted contribution type.
- Authorized components.
- Authorized paths.
- Permitted operations.
- Applicable restrictions.
- Required approvals.
- Expected deliverables.
- Submission boundaries.

Authorization MUST distinguish between:

- Reading repository contents.
- Preparing documentation.
- Preparing implementation.
- Creating local files.
- Modifying existing files.
- Creating branches.
- Committing changes.
- Pushing changes.
- Creating pull requests.
- Approving pull requests.
- Merging pull requests.
- Publishing packages.
- Deploying artifacts.
- Accessing external infrastructure.

Authorization for one operation MUST NOT automatically authorize another.

Preparing a contribution MUST NOT be interpreted as permission to publish, merge or deploy it.

---

12. Repository identity and baseline

Every contribution MUST be associated with an identifiable repository baseline.

The canonical repository addressed by this handbook is:

https://github.com/Benwellonedge28/Zamani

Contributors MUST verify the actual repository identity rather than relying exclusively on a local directory name.

A repository baseline SHOULD identify:

- Repository owner.
- Repository name.
- Remote identity.
- Selected branch.
- Commit SHA.
- Relevant working tree state.
- Applicable instructions.
- Relevant pending changes.

The default branch MUST be discovered from the repository where necessary.

Contributors MUST NOT assume that a previously used branch remains the correct contribution target.

The baseline MUST remain traceable throughout preparation, verification and submission.

---

13. Repository inspection readiness

Before modifying any file, contributors MUST inspect the relevant repository state.

Inspection MUST include, where applicable:

- Root "AGENTS.md".
- Applicable nested "AGENTS.md" files.
- Relevant directory structures.
- Existing source files.
- Existing documentation.
- Component boundaries.
- Dependency manifests.
- Module declarations.
- Public interfaces.
- Integration interfaces.
- Relevant tests.
- Relevant benchmarks.
- Applicable CI/CD workflows.
- Pending changes affecting the assignment.

Repository-wide assignments MUST receive repository-wide inspection.

Component-scoped assignments MUST receive sufficient component and dependency inspection.

File-scoped assignments MUST receive sufficient inspection of the file's governing contracts and integration boundaries.

Contributors MUST NOT:

- Guess file contents.
- Invent repository paths.
- Assume missing functionality without inspection.
- Invent dependency relationships.
- Ignore incomplete retrieval.
- Claim complete inspection when pagination remains outstanding.
- Claim to have inspected inaccessible files.

Where complete inspection cannot be performed, the limitation MUST be documented.

---

14. Development environment principles

Zamani development environments MUST support:

- Reproducibility.
- Security.
- Maintainability.
- Appropriate isolation.
- Explicit configuration.
- Resource awareness.
- Toolchain compatibility.
- Reliable verification.
- Traceable dependency resolution.

Development environments MUST NOT depend unnecessarily on:

- A particular editor.
- A particular integrated development environment.
- A particular cloud provider.
- A particular hardware manufacturer.
- A particular operating system.
- A particular commercial AI service.
- A particular proprietary repository management tool.

Where an assignment genuinely requires platform-specific capabilities, those requirements MUST be documented.

Platform independence MUST NOT be interpreted as a guarantee that every toolchain currently supports every platform.

---

15. Supported development environment categories

The onboarding process SHOULD accommodate appropriately capable environments such as:

- Local physical workstations.
- Virtual machines.
- Isolated development containers.
- Remote development environments.
- Cloud development environments.
- Continuous integration runners.
- Offline development environments.
- Specialized hardware laboratories.
- Authorized automated execution environments.

Each environment MUST be evaluated against the actual assignment requirements.

An environment MUST NOT be classified as fully suitable merely because it can access repository files.

For example, a documentation environment MAY be suitable for preparing Markdown specifications while remaining unsuitable for compiling Rust or executing quantum simulations.

---

16. Operating-system independence

Zamani contributors MAY use any operating system that provides the required development capabilities.

Potential environments include:

- Linux.
- Windows.
- macOS.
- BSD-based systems.
- Other compatible operating systems.
- Future development environments.

Actual support MUST be established through the relevant toolchains, dependencies and verification results.

Contributors MUST identify operating-system-specific differences affecting:

- Filesystem behavior.
- Path separators.
- Case sensitivity.
- Symbolic links.
- Executable permissions.
- Shell behavior.
- Process management.
- Networking.
- Native dependencies.
- Build scripts.
- Artifact formats.

Operating-system-specific workarounds MUST NOT unnecessarily enter universal component implementations.

---

17. Hardware and resource readiness

Development hardware MUST be evaluated according to the authorized assignment.

Applicable considerations include:

- Processor capabilities.
- Available memory.
- Available storage.
- Network availability.
- Accelerator capabilities.
- Hardware virtualization.
- Specialized device availability.
- Execution duration.
- Resource consumption.
- Power availability.

No universal fixed hardware requirement SHALL be introduced without technical justification.

A documentation contributor MUST NOT be required to possess quantum hardware.

A compiler contributor MUST NOT be required to possess every supported target architecture.

A simulation contributor MUST NOT assume unlimited computational resources.

Resource-intensive work MUST use appropriate configured or negotiated budgets.

---

18. No arbitrary hardcoded limits

Onboarding procedures MUST NOT introduce arbitrary architectural ceilings.

Prohibited restrictions include unjustified fixed limits on:

- Repository size.
- Number of source files.
- Number of components.
- Number of crates.
- Number of packages.
- Number of contributors.
- Number of dependencies.
- Number of development environments.
- Number of supported platforms.
- Number of supported targets.
- Number of verification operations.
- Number of concurrent development tasks.

Operational constraints MAY be established from:

- Actual available resources.
- Security policy.
- Toolchain capabilities.
- Repository hosting constraints.
- Representation constraints.
- User authorization.
- Applicable external protocols.

Such constraints MUST remain distinguishable from Zamani's architectural capabilities.

---

19. Rust development readiness

First-party Zamani implementation code MUST comply with the Safe Rust policy established by the engineering constitution.

The preferred crate-level enforcement is:

#![forbid(unsafe_code)]

Contributors MUST inspect existing crate policies before introducing or modifying enforcement mechanisms.

Existing unsafe implementations MUST be identified and reviewed before applying stricter enforcement that could prevent compilation.

The root Cargo manifest MUST be inspected to determine:

- Package identity.
- Rust edition.
- Minimum declared Rust version.
- Library targets.
- Binary targets.
- Feature declarations.
- Dependencies.
- Development dependencies.
- Build profiles.
- Benchmark targets.
- Workspace configuration, where present.

Contributors MUST NOT assume that the latest Rust toolchain is automatically compatible with every repository revision.

The actual manifest and applicable CI/CD requirements SHALL determine the required toolchain configuration.

---

20. Repository-specific toolchain context

At the repository baseline used to prepare this document, the root "Cargo.toml" declares:

Property| Observed value
Package| "zamani"
Package version| "0.1.0"
Rust edition| "2021"
Declared minimum Rust version| "1.97"
Library target| "zamani_compiler"
Primary binary| "zamani"
Additional binary| "zamani-lsp"
Additional binary| "zamani-pkg"

The observed feature declarations include:

- "default"
- "lsp"
- "buildsystem"
- "full"
- "omniversal"

The observed binary requirements include:

- "zamani-lsp" requiring "lsp".
- "zamani-pkg" requiring "buildsystem".

These observations are revision-specific.

They MUST NOT become permanently hardcoded onboarding requirements.

Contributors MUST inspect the current manifest before relying on these values.

The presence of a declared feature MUST NOT be interpreted as proof that every capability associated with its name is implemented.

---

21. Toolchain capability verification

A contributor SHOULD verify the availability of applicable development tools.

Common Rust development checks include:

git --version
rustup --version
rustc --version
cargo --version

Where formatting and linting are required, contributors SHOULD verify:

cargo fmt --version
cargo clippy --version

Where Rustup manages the environment, contributors MAY inspect:

rustup show
rustup component list --installed

These commands are examples of capability inspection.

Their successful execution MUST NOT independently establish full development readiness.

Contributors MUST additionally verify compatibility with:

- Repository manifests.
- Toolchain configuration.
- Applicable target requirements.
- Dependency requirements.
- Relevant CI/CD workflows.

Tools MUST NOT be installed or modified without appropriate environment authorization.

---

22. Toolchain version management

Toolchain versions MUST be derived from authoritative repository configuration.

Applicable sources MAY include:

- "Cargo.toml".
- "rust-toolchain.toml".
- "rust-toolchain".
- Component-specific manifests.
- CI/CD workflows.
- Approved toolchain documentation.
- Target-specific requirements.

Contributors MUST verify which of these files actually exist.

A toolchain version MUST NOT be selected solely because it is the latest available version.

Where the required toolchain is unavailable, contributors MUST report the blocker.

They MUST NOT silently lower the declared minimum supported Rust version.

They MUST NOT alter the Rust edition merely to accommodate an incompatible development environment.

They MUST NOT remove dependencies or features solely to make an unsupported toolchain compile.

---

23. Cargo and Zamani manifest distinction

Contributors MUST distinguish between the Rust implementation manifest and Zamani-language project configuration.

23.1 Cargo.toml

"Cargo.toml" defines applicable Rust package and build configuration.

Its responsibilities MAY include:

- Rust package metadata.
- Dependencies.
- Feature declarations.
- Library targets.
- Binary targets.
- Build profiles.
- Workspace membership.

23.2 Zamani.toml

"Zamani.toml" describes Zamani project configuration according to the applicable Zamani project manifest design.

Its presence MUST NOT be interpreted as proof that every declared configuration field has an implemented consumer.

The observed root "Zamani.toml" contains conceptual project configuration involving application metadata, dependencies, targets, deployment and other capabilities.

Contributors MUST verify actual implementation support before treating those configurations as executable production behavior.

23.3 Manifest boundaries

Contributors MUST NOT:

- Treat "Zamani.toml" as a replacement for Cargo configuration without architectural authorization.
- Assume conceptual dependencies are available packages.
- Execute deployment configuration merely because it exists.
- Treat example resource settings as universal architectural limits.
- Assume that every declared target is implemented.

---

24. Danga onboarding considerations

Danga is intended to provide Zamani's package management and broader development orchestration capabilities.

Danga-related assignments MUST inspect:

- Actual Danga directory structure.
- Applicable Danga instructions.
- Danga manifests.
- Approved Danga design documents.
- Existing implementation.
- Integration contracts.
- Relevant verification infrastructure.

Contributors MUST distinguish between:

- Cargo as a Rust development tool.
- Existing Zamani package-management implementation.
- Danga's approved architecture.
- Planned Danga capabilities.
- Verified Danga capabilities.

The presence of a planned Danga command MUST NOT be represented as proof that the command is executable.

Contributors MUST NOT assume that a crate located under "crates/" automatically belongs to a Cargo workspace.

Workspace membership MUST be established from actual Cargo configuration.

Danga MUST NOT be treated as a mandatory onboarding dependency for unrelated assignments unless the applicable repository configuration requires it.

---

25. Dependency preparation

Dependencies MUST be prepared according to the applicable repository manifests and dependency policies.

Contributors MUST consider:

- Dependency versions.
- Dependency integrity.
- Dependency provenance.
- Licensing.
- Feature selection.
- Transitive dependencies.
- Platform compatibility.
- Security.
- Reproducibility.
- Offline availability.

Contributors MUST NOT:

- Introduce unauthorized dependencies.
- Replace dependencies without justification.
- Disable dependency verification.
- Modify lockfiles unnecessarily.
- Bypass integrity checks.
- Install arbitrary packages from untrusted sources.
- Expose credentials during dependency resolution.

Dependency preparation MUST remain within the authorized assignment scope.

---

26. Network and offline readiness

Development procedures SHOULD support offline operation where technically feasible.

Contributors MUST identify operations requiring network access.

Examples include:

- Initial repository retrieval.
- Dependency acquisition.
- Toolchain installation.
- Remote verification.
- External provider integration.
- Repository synchronization.
- Pull request submission.

Offline development MAY require:

- Previously acquired dependencies.
- Local toolchains.
- Verified repository snapshots.
- Local documentation.
- Cached build artifacts.
- Locally available test fixtures.

Offline operation MUST NOT be represented as available when required dependencies or tools have not been prepared.

Network access MUST NOT be used to transmit repository data, credentials or confidential information without authorization.

---

27. Security readiness

Before beginning work, contributors MUST establish applicable security requirements.

These include:

- Least-privilege access.
- Credential protection.
- Trusted dependency acquisition.
- Environment isolation.
- Input validation.
- Secure configuration.
- Appropriate access control.
- Confidentiality.
- Integrity verification.
- Secure evidence handling.

Contributors MUST NOT commit:

- Personal access tokens.
- Passwords.
- Private cryptographic keys.
- Authentication secrets.
- Session credentials.
- Unredacted sensitive configuration.
- Confidential provider credentials.

Repository credentials MUST be stored using appropriate secure mechanisms.

Secrets MUST NOT be embedded in source code, documentation, test fixtures, logs or contribution archives.

---

28. External execution readiness

Some assignments MAY require external execution environments.

Examples include:

- Quantum computing providers.
- Remote build infrastructure.
- Hardware laboratories.
- Distributed execution environments.
- Accelerator infrastructure.
- External verification services.

Before using such environments, contributors MUST establish:

- Explicit authorization.
- Provider identity.
- Applicable trust boundaries.
- Data handling requirements.
- Resource budgets.
- Capability availability.
- Execution limitations.
- Verification requirements.
- Expected costs where applicable.

The availability of provider credentials MUST NOT independently authorize execution.

External execution MUST NOT occur merely because a repository configuration references an external provider.

---

29. Component-specific readiness

Every contributor MUST understand the responsibilities of the affected component.

Component readiness SHALL include, where applicable:

- Component purpose.
- Architectural ownership.
- Explicit non-responsibilities.
- Canonical representations.
- Dependency direction.
- Public interfaces.
- Internal interfaces.
- Resource contracts.
- Security contracts.
- Error contracts.
- Verification contracts.
- Integration requirements.

Component-specific documentation MUST remain authoritative within its approved scope.

Onboarding documents MUST NOT redefine component semantics.

---

30. Compiler contribution readiness

Contributors working on compiler components MUST identify the applicable compilation stage.

The existing root contribution guidelines describe the following high-level pipeline:

Source
  |
  v
Lexer
  |
  v
Parser
  |
  v
Semantic Analyser
  |
  v
IR Generator
  |
  v
Optimizer
  |
  v
Backend

This is a high-level orientation model.

Actual component boundaries and compilation stages MUST be established from approved architectural specifications and inspected implementation.

Contributors MUST distinguish between:

- Source representation.
- Lexical representation.
- Syntactic representation.
- Semantic representation.
- Canonical intermediate representation.
- Domain-specific intermediate representations.
- Target-specific representations.
- Generated artifacts.
- Runtime execution.

A contributor MUST NOT introduce target-specific behavior into an earlier representation merely to simplify implementation.

---

31. Quantum contribution readiness

Quantum computing assignments MUST establish applicable knowledge and verification capabilities concerning:

- Quantum state semantics.
- Quantum operations.
- Measurement.
- Classical feedback.
- Logical and physical resources.
- Quantum intermediate representations.
- Hardware capabilities.
- Routing.
- Scheduling.
- Optimization.
- Noise.
- Error correction.
- Resilience.
- Simulation.
- Benchmarking.

The required knowledge SHALL depend on the affected component.

A contributor working on quantum documentation MUST NOT be required to possess physical quantum hardware unless the assignment requires hardware verification.

A contributor working on mathematical quantum algorithms MUST identify assumptions, mathematical domains and correctness obligations.

Simulation results MUST NOT be represented as physical hardware verification.

---

32. Runtime and hardware readiness

Runtime and hardware-related assignments MUST establish:

- Execution environment.
- Target capabilities.
- Resource ownership.
- Memory requirements.
- Concurrency requirements.
- Isolation requirements.
- Error handling.
- Hardware abstraction boundaries.
- Compatibility requirements.
- Verification capabilities.

Hardware-specific behavior MUST remain within authorized architectural boundaries.

Unsupported hardware MUST be reported explicitly.

A successful build for one target MUST NOT be represented as universal target compatibility.

---

33. Documentation contribution readiness

Documentation contributors MUST inspect the actual requirements and repository state relevant to the document.

Documentation-only assignments MUST remain documentation-only.

Contributors MUST NOT:

- Implement Rust source files.
- Modify runtime behavior.
- Change Cargo dependencies.
- Change Cargo features.
- Modify CI/CD workflows.
- Introduce executable implementation.
- Perform unauthorized restructuring.
- Delete unrelated implementation.

Documentation MUST distinguish:

- Existing functionality.
- Verified functionality.
- Partially implemented functionality.
- Planned functionality.
- Experimental functionality.
- Unsupported functionality.
- Deprecated functionality.

A documentation contributor MAY prepare a specification without compiling Zamani when compilation is not required to substantiate the document.

Any unexecuted verification MUST be disclosed.

---

34. Research contribution readiness

Research assignments MUST establish:

- Research objective.
- Relevant mathematical or scientific foundations.
- Applicable assumptions.
- Evidence requirements.
- Reproducibility requirements.
- Experimental methodology.
- Resource budgets.
- Security considerations.
- Expected deliverables.

Research findings MUST NOT be represented as approved architecture until the applicable architectural decision procedures have been satisfied.

Experimental implementations MUST NOT be represented as production implementations.

Unsupported theoretical claims MUST NOT become normative guarantees.

---

35. Verification environment readiness

Before implementing changes, contributors MUST identify the applicable verification mechanisms.

Potential verification mechanisms include:

- Compilation.
- Formatting.
- Linting.
- Unit testing.
- Integration testing.
- End-to-end testing.
- Regression testing.
- Property-based testing.
- Fuzz testing.
- Formal verification.
- Mathematical verification.
- Security testing.
- Compatibility testing.
- Resource testing.
- Benchmarking.
- Documentation verification.

The actual verification plan MUST reflect the assignment.

Contributors MUST NOT claim that an environment supports verification merely because verification tools are installed.

Required verification MUST be executable within the applicable environment or explicitly identified as outstanding.

---

36. Baseline build verification

Where appropriate and authorized, contributors SHOULD establish the existing build state before modifying implementation.

The existing root contribution guidelines identify:

cargo build
cargo test

These commands MUST be interpreted according to the actual repository configuration.

Contributors SHOULD record:

- Repository baseline.
- Toolchain version.
- Target platform.
- Selected features.
- Command executed.
- Execution result.
- Relevant diagnostics.
- Known environmental limitations.

Existing build failures MUST be distinguished from failures introduced by the contribution.

A baseline failure MUST NOT authorize unrelated implementation changes.

---

37. Formatting and linting readiness

The existing contribution guidelines identify:

cargo fmt --all
cargo clippy --all-targets -- -D warnings

For read-only baseline formatting verification, contributors MAY use:

cargo fmt --all -- --check

Formatting commands that modify files MUST remain within authorized modification scope.

Contributors MUST inspect the actual change set after running formatting tools.

Linting MUST NOT be weakened merely to obtain successful verification.

Contributors MUST NOT:

- Disable applicable lint rules without authorization.
- Introduce broad lint suppressions to conceal defects.
- Remove meaningful diagnostics.
- Misrepresent lint failures as successful results.

---

38. Test readiness

The existing root contribution guidelines identify:

cargo test --all

They also identify the following compiler integration test commands:

cargo test --test lexer_tests
cargo test --test parser_tests
cargo test --test semantic_tests
cargo test --test ir_gen_tests
cargo test --test optimizer_tests
cargo test --test backend_tests
cargo test --test compiler_pipeline

Contributors MUST verify that named test targets exist at the selected revision.

These commands MUST NOT be treated as an exhaustive or permanently fixed verification matrix.

Feature-specific, target-specific and component-specific verification MUST be performed where applicable.

The presence of a test file MUST NOT independently establish test correctness or coverage completeness.

---

39. Feature configuration readiness

Contributors MUST understand the feature configuration relevant to their assignments.

Feature readiness SHALL include:

- Applicable default features.
- Required features.
- Optional features.
- Feature interactions.
- Target requirements.
- Dependency implications.
- Verification requirements.

Contributors MUST NOT assume that enabling every feature is always valid.

Feature combinations MUST be selected according to actual supported configurations.

A feature MUST NOT be removed, disabled or modified solely to conceal an implementation failure.

---

40. Architectural readiness

Before implementing a nontrivial file, contributors MUST establish its approved engineering contract.

The contract MUST identify applicable:

- Exact repository path.
- Component ownership.
- File responsibility.
- Non-responsibilities.
- Required imports.
- Allowed dependencies.
- Forbidden dependencies.
- Public types.
- Private implementation structures.
- Trait contracts.
- Function signatures.
- Preconditions.
- Postconditions.
- Invariants.
- Error conditions.
- Resource behavior.
- Concurrency behavior.
- Cancellation behavior.
- Security considerations.
- Serialization requirements.
- Compatibility requirements.
- Integration requirements.
- Testing requirements.
- Acceptance criteria.

An incomplete design MUST be addressed before speculative implementation begins.

Contributors MUST NOT invent unresolved architectural decisions merely to produce compilable code.

---

41. Independent-file-first readiness

Implementation planning MUST follow actual dependency relationships.

Foundational files MUST be prepared before dependent files where required by the architecture.

A reference progression is:

Identities
    |
    v
Error contracts
    |
    v
Primitive types
    |
    v
Configuration and resource contracts
    |
    v
Capabilities and foundational traits
    |
    v
Data models
    |
    v
Validation
    |
    v
Algorithms
    |
    v
Execution logic
    |
    v
Integration interfaces
    |
    v
Adapters and serialization
    |
    v
Public facade
    |
    v
Integration verification

The actual sequence MUST be derived from the component dependency graph.

Contributors MUST NOT treat this reference progression as a mandatory file inventory.

Necessary foundational corrections remain permissible when justified and appropriately reviewed.

---

42. Git readiness

Contributors performing repository modifications MUST understand applicable Git operations.

Common inspection commands include:

git status --short
git branch --show-current
git rev-parse HEAD
git remote -v

Contributors MUST understand:

- Repository identity.
- Branch identity.
- Commit identity.
- Working tree state.
- Staged changes.
- Unstaged changes.
- Untracked files.
- Remote configuration.
- Existing contributor changes.

Contributors MUST NOT:

- Discard unrelated modifications.
- Force-push without authorization.
- Rewrite protected history.
- Delete unrelated branches.
- Commit credentials.
- Introduce unauthorized files.
- Merge without authorization.

Git inspection MUST precede destructive or externally visible repository operations.

---

43. Fork-based development

The existing contribution guidelines describe a fork-based contribution workflow.

Where applicable, contributors SHOULD:

1. Establish authorized repository access.
2. Create or use an authorized fork.
3. Clone the appropriate repository.
4. Identify the upstream repository.
5. Verify remote configuration.
6. Identify the intended base revision.
7. Prepare an appropriately scoped contribution branch.
8. Preserve existing repository history.
9. Prepare and verify changes.
10. Submit through the authorized pull request process.

Fork-based development MUST NOT be required where another approved contribution mechanism is applicable.

Contributors with direct repository access MUST still respect authorization and repository protections.

---

44. Branch preparation

The existing contribution guidelines provide an example branch creation command:

git checkout -b feat/your-feature

Actual branch names MUST follow the applicable repository conventions.

Branch preparation MUST identify:

- Authorized assignment.
- Intended base branch.
- Base commit.
- Contribution scope.
- Branch purpose.

Contributors MUST NOT create branches merely because an example command appears in documentation.

Branch creation MUST remain within authorized repository operations.

---

45. Commit preparation

Contributions MUST follow applicable Conventional Commit requirements.

The existing contribution guidelines identify examples including:

feat:
fix:
test:
docs:
ci:

Commit categories MUST accurately represent the actual change.

A documentation-only contribution SHOULD use an appropriate documentation commit category.

Contributors MUST inspect the complete staged change set before committing.

A commit MUST NOT include unrelated modifications merely because they are present in the working tree.

---

46. Repository Manager readiness

Where Mukandara Repository Manager or another approved repository management integration is used, contributors MUST inspect its actual capabilities.

Relevant capabilities MAY include:

- Repository inspection.
- Directory listing.
- File retrieval.
- Instruction resolution.
- Commit inspection.
- Branch preparation.
- Change preparation.
- Pull request preparation.
- Repository status verification.

The existence of a capability MUST NOT be interpreted as authorization to execute it.

Automated contributors MUST:

- Verify the selected repository.
- Verify the selected revision.
- Respect retrieval pagination.
- Inspect applicable instructions.
- Preserve repository-relative paths.
- Report inaccessible files.
- Respect tool-specific authorization mechanisms.
- Verify actual operation results.

Contributors MUST NOT fabricate:

- Repository Manager capabilities.
- Approval identifiers.
- Commit identifiers.
- Pull request identifiers.
- Successful repository operations.
- Retrieved file contents.

Tooling limitations MUST be reported rather than concealed through unsupported completion claims.

---

47. Automated contributor onboarding

AI agents and other automated contributors MUST establish readiness for the particular assignment.

Automated onboarding MUST include:

1. Assignment identification.
2. Authorization verification.
3. Repository identity verification.
4. Instruction resolution.
5. Repository baseline identification.
6. Relevant repository inspection.
7. Component contract identification.
8. Capability assessment.
9. Resource assessment.
10. Verification planning.
11. Scope preservation.
12. Completion reporting.

Automated contributors MUST distinguish between:

- Information retrieved from the repository.
- Information provided by the repository owner.
- Approved specifications.
- Proposed specifications.
- Inferences.
- Assumptions.
- Unverified claims.

An automated contributor MUST NOT treat generated text as independent verification evidence.

---

48. Development environment isolation

Development environments SHOULD provide isolation appropriate to the assignment.

Isolation MAY include:

- Separate working directories.
- Separate branches.
- Isolated dependency environments.
- Containers.
- Virtual machines.
- Restricted execution environments.
- Temporary build directories.
- Separate test credentials.
- Network restrictions.

Isolation mechanisms MUST preserve required functionality.

Contributors MUST NOT bypass isolation merely to simplify development.

Production credentials MUST NOT be used in ordinary development environments without explicit authorization and appropriate safeguards.

---

49. Configuration readiness

Development configuration MUST be explicit and appropriately scoped.

Configuration MAY include:

- Toolchain selection.
- Build targets.
- Feature selection.
- Resource budgets.
- Dependency sources.
- Cache locations.
- Test configuration.
- Logging configuration.
- External provider configuration.
- Execution policies.

Configuration MUST NOT unnecessarily contain machine-specific absolute paths.

Machine-specific settings SHOULD remain separate from portable repository configuration.

Secrets MUST remain separate from ordinary committed configuration.

Configuration defaults MUST NOT silently weaken security or correctness.

---

50. Reproducibility readiness

Contributors SHOULD be able to reproduce applicable development and verification operations.

Reproducibility information SHOULD identify:

- Repository revision.
- Toolchain version.
- Operating system.
- Target architecture.
- Dependency versions.
- Feature configuration.
- Relevant environment configuration.
- Commands executed.
- Test inputs.
- Resource configuration.
- External dependencies where applicable.

Where full reproducibility is impossible, the limitation MUST be documented.

Probabilistic or hardware-dependent results MUST identify their relevant sources of variability.

Reproducibility MUST NOT be confused with mathematical determinism.

---

51. Accessibility and development flexibility

Onboarding procedures SHOULD accommodate contributors with different:

- Hardware capabilities.
- Network availability.
- Geographic locations.
- Operating systems.
- Development experience.
- Accessibility requirements.
- Specialized technical knowledge.
- Authorized tooling.

Contributors MUST NOT be excluded through arbitrary technical prerequisites unrelated to their assignments.

Mandatory engineering guarantees MUST nevertheless remain enforceable.

Development flexibility MUST NOT justify weakening correctness, security or verification requirements.

---

52. Readiness states

Contributor readiness SHOULD be represented using explicit states.

State| Meaning
Unassessed| Readiness has not been evaluated
Prerequisites pending| Required knowledge or tools remain outstanding
Authorization pending| Required assignment authorization is absent
Environment pending| Required environment capabilities are unavailable
Inspection pending| Required repository inspection remains incomplete
Design pending| Required architectural contracts remain incomplete
Verification pending| Required verification capabilities remain unavailable
Partially ready| Some authorized work can proceed within explicit limitations
Ready| Applicable prerequisites and readiness gates are satisfied
Blocked| A mandatory unresolved requirement prevents affected work

These states describe contributor readiness for an assignment.

They MUST NOT be interpreted as component implementation or production-readiness classifications.

Readiness classifications MAY be extended where required.

---

53. Readiness gates

Every contribution MUST satisfy applicable onboarding readiness gates.

Gate| Required evidence
Authority| Applicable governance hierarchy identified
Authorization| Assignment scope established
Repository identity| Correct repository verified
Baseline| Relevant revision identified
Instructions| Applicable instructions inspected
Knowledge| Required technical knowledge established
Environment| Required development capabilities available
Toolchain| Compatible tools available
Dependencies| Applicable dependencies available or accounted for
Architecture| Relevant responsibilities and boundaries understood
Design| Required implementation contracts established
Security| Applicable security controls established
Resources| Appropriate resource budgets identified
Verification| Applicable verification plan established
Integration| Relevant integration obligations identified

A gate MUST NOT be marked satisfied without supporting evidence.

A gate MAY be classified as not applicable when justified.

A failed mandatory gate MUST prevent work that depends on that gate.

---

54. Partial readiness

A contributor MAY possess sufficient capabilities for some authorized activities while lacking capabilities for others.

Examples include:

- Preparing documentation without a Rust compiler.
- Reviewing architecture without specialized hardware.
- Reviewing source code without permission to push changes.
- Preparing implementation without access to a required integration environment.
- Performing mathematical verification without access to a physical quantum device.

Partial readiness MUST be explicitly bounded.

Contributors MUST NOT represent partial readiness as unrestricted development readiness.

Work requiring unavailable capabilities MUST remain blocked or outstanding until the applicable requirements are satisfied.

---

55. Blocker handling

When an onboarding blocker is discovered, the contributor MUST identify:

- The blocked operation.
- The affected assignment.
- The missing requirement.
- The available evidence.
- The impact.
- Potential authorized resolution.
- Remaining work that can proceed safely.

Contributors MUST NOT conceal blockers by:

- Inventing successful tool execution.
- Fabricating repository contents.
- Removing mandatory checks.
- Lowering toolchain requirements without authorization.
- Introducing unauthorized dependencies.
- Replacing required verification with unsupported assumptions.
- Expanding assignment scope.

Blocker resolution MUST follow applicable governance and conflict resolution procedures.

---

56. Environment change management

Development environments MAY evolve during an assignment.

Changes affecting verification or reproducibility MUST be recorded.

Relevant changes include:

- Toolchain upgrades.
- Dependency changes.
- Operating-system changes.
- Target changes.
- Feature changes.
- Resource budget changes.
- Security configuration changes.
- External provider changes.

A material environment change MAY require repeating affected verification.

Previous verification results MUST NOT automatically be treated as valid after a material environment change.

---

57. Onboarding evidence record

Significant assignments SHOULD maintain a readiness evidence record.

The following structure provides a reference model:

assignment:
  objective: "<authorized-objective>"
  classification: "<assignment-type>"
  authorized_scope: []

repository:
  identity: "<repository-identity>"
  branch: "<selected-branch>"
  commit: "<baseline-commit>"
  working_tree_status: "<observed-status>"

instructions:
  root: "<applicable-root-instructions>"
  nested: []
  specifications: []
  unresolved_conflicts: []

environment:
  category: "<environment-category>"
  operating_system: "<observed-environment>"
  architecture: "<observed-architecture>"
  capabilities: []
  limitations: []

toolchain:
  required_tools: []
  available_tools: []
  versions: []
  unavailable_tools: []

inspection:
  components: []
  files_inspected: []
  files_partially_inspected: []
  files_inaccessible: []
  outstanding_inspection: []

verification:
  planned_checks: []
  available_checks: []
  unavailable_checks: []
  baseline_results: []

readiness:
  satisfied_gates: []
  outstanding_gates: []
  blockers: []
  permitted_work: []
  status: "<readiness-state>"

This structure is illustrative.

It MUST NOT independently establish a mandatory serialization format or require implementation of new onboarding infrastructure.

Actual evidence records MAY use any approved representation that preserves the required information.

---

58. First contribution transition

Once applicable readiness requirements are satisfied, contributors MAY proceed to the first authorized contribution.

The transition MUST establish:

- Contribution objective.
- Authorized scope.
- Relevant repository baseline.
- Applicable architectural contracts.
- Intended files.
- Expected deliverables.
- Verification obligations.
- Submission boundaries.

The first contribution SHOULD remain appropriately scoped to the contributor's demonstrated capabilities.

Contributors MUST NOT introduce broad architectural changes merely to demonstrate onboarding completion.

Detailed first-contribution procedures SHALL be defined in the planned "first_contribution.md" document.

---

59. Prohibited onboarding practices

The following practices are prohibited:

- Beginning unauthorized implementation.
- Ignoring root or nested instructions.
- Guessing repository contents.
- Inventing existing components.
- Inventing dependency relationships.
- Treating conceptual features as implemented features.
- Claiming unread files were inspected.
- Claiming unavailable tools were executed.
- Installing unauthorized dependencies.
- Modifying toolchain requirements without authorization.
- Disabling mandatory verification.
- Introducing arbitrary architectural limits.
- Exposing credentials.
- Performing unauthorized external execution.
- Performing unauthorized repository modifications.
- Claiming production readiness from onboarding completion.
- Treating repository access as unrestricted authority.
- Treating successful compilation as proof of complete correctness.
- Treating successful tests as proof of universal compatibility.

---

60. Future component onboarding

Every future Zamani component MUST inherit applicable onboarding requirements.

Before introducing a significant new component, contributors MUST establish:

- Architectural necessity.
- Component ownership.
- Component responsibilities.
- Explicit non-responsibilities.
- Dependency boundaries.
- Integration contracts.
- Required technical knowledge.
- Required development capabilities.
- Toolchain requirements.
- Security requirements.
- Resource requirements.
- Verification requirements.
- Compatibility requirements.

Future component onboarding MUST NOT require unnecessary modification of universal onboarding architecture.

Specialized prerequisites SHOULD be defined within the appropriate component-specific documentation.

The absence of specialized onboarding documentation MUST NOT exempt a component from repository-wide requirements.

---

61. Integration with governance

Getting-started procedures MUST operate consistently with:

CONTRIBUTION/
├── README.md
├── ARCHITECTURE.md
├── governance/
│   ├── README.md
│   ├── authority.md
│   ├── authorization.md
│   ├── architectural_decisions.md
│   ├── conflict_resolution.md
│   └── amendments.md
└── getting_started/
    └── README.md

Governance documents establish applicable authority, authorization and decision procedures.

Getting-started documents establish contributor preparation and readiness procedures.

Getting-started documents MUST NOT:

- Establish competing governance authority.
- Grant unrestricted repository access.
- Override architectural decisions.
- Authorize constitutional amendments.
- Bypass conflict resolution.
- Weaken repository-wide requirements.

---

62. Integration with future handbook sections

The getting-started section SHALL integrate with the planned contribution handbook sections governing:

- Architecture.
- Repository structure.
- Component design.
- Implementation.
- Component-specific procedures.
- Security.
- Verification.
- Testing.
- Benchmarking.
- Documentation.
- Compatibility.
- Dependencies.
- CI/CD.
- Git.
- Automated contributors.
- Quality.
- Maintenance.
- Templates.
- Checklists.

The existence of these planned sections MUST NOT be assumed before repository inspection confirms them.

Where specialized procedures are not yet available, contributors MUST follow applicable existing authoritative requirements and report unresolved procedural gaps.

---

63. Onboarding acceptance criteria

A contributor SHALL be considered ready for an assignment when the applicable criteria are satisfied:

- [ ] Repository identity has been verified.
- [ ] Assignment authorization has been established.
- [ ] Contribution scope has been defined.
- [ ] Root "AGENTS.md" has been inspected.
- [ ] Applicable nested instructions have been inspected.
- [ ] Relevant governance documents have been inspected.
- [ ] Repository baseline has been identified.
- [ ] Relevant repository contents have been inspected.
- [ ] Applicable component boundaries are understood.
- [ ] Required technical prerequisites are satisfied.
- [ ] Required development environment capabilities are available.
- [ ] Applicable toolchains are available and compatible.
- [ ] Dependency requirements are understood.
- [ ] Security requirements are understood.
- [ ] Resource requirements are understood.
- [ ] Required design contracts are available.
- [ ] Applicable verification requirements are established.
- [ ] Existing limitations are documented.
- [ ] Mandatory blockers are resolved.
- [ ] Submission boundaries are understood.
- [ ] No unauthorized operations have been performed.

Criteria classified as not applicable MUST have appropriate justification.

---

64. Document acceptance criteria

This document SHALL be acceptable for handbook integration when:

1. Its repository path matches the approved handbook structure.
2. Its responsibilities are distinct from specialized onboarding documents.
3. It preserves the engineering constitution.
4. It preserves applicable existing contribution requirements.
5. Its instruction hierarchy matches "AGENTS.md".
6. Its repository-specific observations are traceable.
7. It distinguishes planned capabilities from existing capabilities.
8. It does not introduce arbitrary architectural limits.
9. It supports human and automated contributors.
10. It establishes actionable readiness requirements.
11. It identifies meaningful readiness gates.
12. It preserves authorization boundaries.
13. It establishes blocker-handling requirements.
14. It supports future components.
15. Its references are validated before integration.
16. Its remaining inspection limitations are disclosed.
17. Applicable repository-owner authorization is obtained.

---

65. Maintenance requirements

This document MUST evolve consistently with:

- Repository structure changes.
- Governance changes.
- Toolchain changes.
- Language evolution.
- Compiler evolution.
- Danga development.
- New computing domains.
- New execution environments.
- Security improvements.
- Verification improvements.
- Contributor workflow improvements.

Revision-specific observations MUST be updated when they become inaccurate.

Maintenance MUST NOT introduce unnecessary duplication of specialized onboarding documents.

Changes affecting governance MUST follow the applicable amendment procedures.

---

66. Long-term onboarding principle

Zamani MUST remain accessible to future generations of contributors without compromising its engineering integrity.

Onboarding MUST support the evolution of:

- Programming languages.
- Compiler technologies.
- Processor architectures.
- Operating systems.
- Hardware accelerators.
- Quantum technologies.
- Distributed systems.
- Artificial intelligence.
- Verification technologies.
- Development environments.
- Future computational paradigms.

No onboarding procedure SHALL unnecessarily bind Zamani to a temporary development technology.

Contributors MUST remain capable of understanding, maintaining, verifying and extending the ecosystem as its underlying technologies evolve.

---

67. Final normative declaration

Every human contributor, automated contributor, maintainer, researcher and authorized development participant MUST satisfy the applicable onboarding requirements before undertaking work that depends upon them.

Getting started with Zamani means establishing the knowledge, authorization, architectural understanding, technical capabilities and verification discipline necessary to contribute responsibly.

Repository access alone does not establish readiness.

Tool installation alone does not establish readiness.

Successful compilation alone does not establish readiness.

Readiness MUST be established through applicable evidence.

All contributions MUST preserve correctness, security, architectural independence, interoperability, extensibility, scalability and long-term maintainability.

Program Once.

Compile Once.

Run Everywhere.

Anywhere.

Forever.

---

End of "CONTRIBUTION/getting_started/README.md"