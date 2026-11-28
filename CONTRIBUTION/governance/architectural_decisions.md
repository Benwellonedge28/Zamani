Zamani Architectural Decision Governance

File: "CONTRIBUTION/governance/architectural_decisions.md"

Classification: Normative repository-wide governance specification

Scope: Entire Zamani ecosystem

---

1. Purpose

This document establishes the mandatory framework for proposing, evaluating, approving, recording, implementing, verifying, maintaining, superseding, and retiring architectural decisions within the Zamani ecosystem.

Architectural decisions shall be deliberate, traceable, evidence-based, reproducible, and consistent with the governing principles of Zamani.

No contributor, maintainer, automated system, artificial intelligence agent, external integration, or subsystem shall introduce unauthorized architectural changes.

The architectural decision process shall protect the long-term integrity, interoperability, portability, extensibility, security, maintainability, correctness, and independence of Zamani.

2. Foundational dependencies

This document shall be interpreted alongside:

- "AGENTS.md"
- "CONTRIBUTION/ARCHITECTURE.md"
- "CONTRIBUTION/README.md"
- "CONTRIBUTION/governance/README.md"
- The governance authority specification.
- The governance authorization specification.
- Applicable component-level architectural specifications.
- Applicable approved architectural decision records.
- Applicable normative design documents.
- Applicable repository-wide security and verification requirements.

This document shall not independently override any superior governing authority.

Where contradictions exist, contributors shall resolve them through the established governance and authorization processes before proceeding with implementation.

3. Normative terminology

The following terms establish requirement strength:

- MUST and SHALL: Mandatory requirements.
- MUST NOT and SHALL NOT: Absolute prohibitions within the applicable scope.
- SHOULD: Recommended requirements requiring documented justification when omitted.
- MAY: Permitted behavior subject to applicable governance requirements.

An architectural decision shall not weaken a mandatory requirement unless an authorized amendment explicitly permits the change.

4. Architectural objectives

Every architectural decision shall preserve or advance the following objectives:

1. Architectural correctness.
2. Language and platform independence where applicable.
3. Hardware and execution-model extensibility.
4. Deterministic behavior where required.
5. Explicit ownership and responsibility.
6. Modular subsystem composition.
7. Safe implementation.
8. Sustainable long-term maintenance.
9. Reproducible compilation and execution where applicable.
10. Backward and forward compatibility where technically feasible.
11. Resource-aware execution.
12. Security and privacy.
13. Offline operation where applicable.
14. Independence from unnecessary external dependencies.
15. Verifiable implementation contracts.
16. Elimination of unnecessary architectural duplication.
17. Support for existing and future computational domains.

Architectural decisions shall support the Zamani vision of:

Program Once, Compile Once, Run Everywhere, Anywhere, Forever (POCO-REAF).

This objective shall not be used to justify unsupported guarantees or conceal target-specific capabilities and limitations.

5. Scope of architectural decisions

Architectural decision governance applies to all existing and future Zamani components, including:

- Language syntax and semantics.
- Lexical analysis.
- Parsing.
- Abstract syntax trees.
- Semantic analysis.
- Type systems.
- Intermediate representations.
- Compiler infrastructure.
- Optimization systems.
- Classical computing.
- Quantum computing.
- Hybrid computing.
- Distributed computing.
- Artificial intelligence infrastructure.
- Hardware description and synthesis.
- Accelerator integration.
- Runtime systems.
- Virtual machines.
- Memory management.
- Resource management.
- Foreign function interfaces.
- Application binary interfaces.
- Standard libraries.
- Package management.
- Danga.
- Developer tooling.
- Build systems.
- Testing infrastructure.
- Security infrastructure.
- Serialization.
- Persistent formats.
- Documentation systems.
- Repository governance.
- Continuous integration and delivery.
- External integrations.
- Future computational domains.

The absence of a component from this enumeration shall not exempt that component from architectural governance.

6. Definition of an architectural decision

An architectural decision is a decision that materially affects the structure, behavior, responsibilities, contracts, dependencies, guarantees, or evolution of Zamani.

A decision shall be considered architectural when it affects one or more of the following:

- Public interfaces.
- Subsystem boundaries.
- Canonical representations.
- Dependency direction.
- Ownership models.
- Execution semantics.
- Security guarantees.
- Resource management.
- Compatibility.
- Persistent data formats.
- Compilation behavior.
- Runtime behavior.
- Hardware abstraction.
- Repository structure.
- Cross-component integration.
- Long-term maintainability.
- Supported computational models.
- Governance obligations.

A change shall not be classified as non-architectural merely because its implementation is small.

A single-line modification may constitute an architectural change when it alters an established guarantee.

7. Decision classification

7.1 Repository-wide decisions

Repository-wide decisions affect the entire Zamani ecosystem or multiple independent architectural domains.

Examples include:

- Changes to implementation-language requirements.
- Changes to canonical intermediate representations.
- Changes to repository-wide dependency policies.
- Changes to resource-management principles.
- Changes to security guarantees.
- Changes to compatibility policies.
- Changes to architectural governance.

Repository-wide decisions require authorization at the applicable repository-wide governance level.

7.2 Cross-component decisions

Cross-component decisions affect two or more independently governed components.

Such decisions shall identify every affected component and establish explicit integration contracts.

No component shall unilaterally impose architectural obligations upon another component.

7.3 Component-level decisions

Component-level decisions affect the internal architecture of a particular component without modifying superior architectural guarantees.

Component-level decisions shall remain consistent with repository-wide and cross-component decisions.

7.4 Implementation-level decisions

Implementation-level decisions concern internal implementation techniques that do not modify approved architectural contracts.

These decisions may include:

- Internal algorithm selection.
- Private helper organization.
- Internal data-structure selection.
- Equivalent implementation optimizations.
- Internal test organization.

An implementation-level decision shall be escalated when it changes an observable guarantee, resource contract, dependency boundary, or public interface.

7.5 Experimental decisions

Experimental decisions authorize controlled investigation without establishing permanent architectural commitments.

Experimental implementations shall be isolated from production contracts and shall not silently become normative.

8. Architectural authority

Architectural authority shall be determined by the applicable governance and authorization specifications.

The authority to propose a decision shall not imply authority to approve that decision.

The authority to implement an approved decision shall not imply authority to modify its requirements.

The authority to review an implementation shall not imply authority to amend superior governing documents.

No contributor shall derive architectural authority solely from:

- Repository access.
- Administrative permissions.
- Commit permissions.
- Pull request creation permissions.
- Automated execution permissions.
- Technical expertise.
- Previous contributions.
- Artificial intelligence capabilities.
- Ownership of an individual implementation file.

Architectural authority must originate from the established governance framework.

9. Architectural decision records

Every material architectural decision shall be represented by an Architectural Decision Record, referred to as an ADR.

An ADR shall provide a durable record of:

- The problem being addressed.
- The architectural context.
- Applicable constraints.
- Available alternatives.
- The selected decision.
- The justification for selection.
- Expected consequences.
- Required implementation changes.
- Verification requirements.
- Authorization evidence.
- Compatibility implications.
- Migration requirements.
- Relevant dependencies.

An ADR shall not consist solely of a statement announcing a preferred solution.

10. Architectural decision record placement

Architectural decision records shall be stored in the location established by the applicable repository architecture.

Where a component maintains its own authorized architectural decision directory, component-level decisions may be recorded within that directory.

Repository-wide and cross-component decisions shall be recorded or referenced through the applicable central architectural decision registry.

Contributors shall not create competing architectural decision directories without authorization.

The actual repository structure shall be inspected before introducing a new ADR.

11. Architectural decision identification

Every architectural decision shall possess a stable, unique identifier.

Identifiers shall:

- Remain stable throughout the decision lifecycle.
- Support unambiguous references.
- Prevent accidental collisions.
- Remain independent of mutable decision titles.
- Support relationships between decisions.
- Remain traceable after supersession or retirement.

An identifier belonging to a retired, rejected, or superseded decision shall not be reassigned to another decision.

Identification mechanisms shall not impose arbitrary architectural limits on the number of decisions that may exist.

12. Architectural decision record structure

Every ADR shall contain the following information where applicable.

12.1 Identification

- Decision identifier.
- Decision title.
- Decision classification.
- Decision status.
- Applicable scope.
- Responsible authority.
- Responsible contributors.
- Creation information.
- Revision information.

12.2 Context

Describe the existing architecture, relevant constraints, affected components, and circumstances requiring the decision.

12.3 Problem statement

Define the architectural problem precisely.

The problem statement shall distinguish verified deficiencies from assumptions and anticipated requirements.

12.4 Objectives

Identify the measurable or verifiable outcomes the decision must achieve.

12.5 Non-objectives

Identify matters intentionally excluded from the decision.

12.6 Governing requirements

Identify all applicable governing documents, specifications, contracts, and approved decisions.

12.7 Alternatives

Document viable alternatives, including retention of the existing architecture where appropriate.

12.8 Evaluation

Evaluate alternatives against applicable technical, operational, security, compatibility, resource, and maintenance requirements.

12.9 Selected decision

State the selected architectural approach unambiguously.

12.10 Rationale

Explain why the selected approach satisfies the applicable requirements more effectively than the evaluated alternatives.

12.11 Consequences

Document positive, negative, immediate, long-term, and potentially irreversible consequences.

12.12 Integration contracts

Identify affected interfaces, dependencies, ownership boundaries, and interaction requirements.

12.13 Migration

Define the transition from the existing architecture to the approved architecture.

12.14 Verification

Define objective acceptance criteria and required verification evidence.

12.15 Authorization

Record the applicable approval and authorization evidence.

12.16 Relationships

Identify related, dependent, conflicting, superseded, and superseding decisions.

13. Architectural decision lifecycle

An architectural decision shall progress through an explicitly recorded lifecycle.

13.1 Draft

The decision is being prepared and has not completed formal evaluation.

Draft decisions shall not be treated as approved architectural requirements.

13.2 Proposed

The decision has been submitted for formal consideration.

A proposed decision shall contain sufficient information for meaningful evaluation.

13.3 Under review

The decision is undergoing technical, architectural, security, compatibility, or governance review.

Review findings shall remain traceable.

13.4 Changes required

The decision requires modification before further consideration.

Outstanding deficiencies shall be documented.

13.5 Approved

The applicable authority has authorized the decision.

Approval shall not independently establish that implementation is complete.

13.6 Rejected

The applicable authority has declined the decision.

The rejection rationale shall be preserved.

13.7 Deferred

The decision has been postponed pending additional information, dependencies, resources, or authorization.

Deferral shall not constitute approval.

13.8 Implementing

Implementation of the approved decision is underway.

Implementation shall remain within the approved scope.

13.9 Implemented

The required implementation changes have been completed.

Implementation status shall not substitute for verification.

13.10 Verified

The implementation has satisfied the applicable acceptance criteria.

Verification evidence shall be recorded or referenced.

13.11 Superseded

A subsequent authorized decision has replaced the decision.

The original record shall remain available.

13.12 Retired

The decision is no longer applicable and has been formally retired.

Retirement shall not erase historical evidence.

14. Decision lifecycle integrity

Lifecycle transitions shall be authorized, traceable, and consistent with applicable governance requirements.

A decision shall not be marked as approved without approval evidence.

A decision shall not be marked as implemented solely because a pull request exists.

A decision shall not be marked as verified solely because compilation succeeds.

A decision shall not be marked as superseded without identifying its authorized replacement.

A decision shall not be marked as retired to conceal an unresolved architectural violation.

Automated systems may validate lifecycle transitions but shall not fabricate authorization.

15. Architectural proposal requirements

Before proposing an architectural decision, contributors shall:

1. Inspect the relevant repository structure.
2. Read applicable governing documents.
3. Identify existing architectural decisions.
4. Inspect affected specifications and implementations.
5. Identify existing responsibilities and ownership boundaries.
6. Identify relevant integration contracts.
7. Determine whether the proposed capability already exists.
8. Identify dependencies and potential conflicts.
9. Evaluate the consequences of retaining the existing architecture.
10. Determine the appropriate authorization scope.

Architectural proposals shall be grounded in the actual repository state.

Contributors shall not invent existing files, interfaces, capabilities, or architectural guarantees.

Unverified information shall be explicitly identified.

16. Architectural alternatives

Architectural decisions shall consider viable alternatives.

Alternatives may include:

- Retaining the existing architecture.
- Extending an existing component.
- Refactoring an existing component.
- Introducing a new component.
- Introducing an abstraction.
- Replacing an existing abstraction.
- Deferring implementation.
- Removing unnecessary functionality.
- Supporting multiple implementations through a common contract.

Alternatives shall be evaluated according to their actual suitability.

An alternative shall not be rejected solely because it requires more initial implementation effort.

An alternative shall not be selected solely because it is familiar, fashionable, or easier for an automated contributor to generate.

17. Architectural evaluation criteria

Architectural evaluation shall consider applicable requirements concerning:

- Correctness.
- Safety.
- Security.
- Privacy.
- Determinism.
- Portability.
- Interoperability.
- Scalability.
- Extensibility.
- Performance.
- Resource consumption.
- Maintainability.
- Testability.
- Observability.
- Reproducibility.
- Compatibility.
- Failure isolation.
- Recovery.
- Dependency management.
- Implementation complexity.
- Operational complexity.
- Long-term sustainability.
- External dependency risks.
- Migration complexity.
- Architectural reversibility.

Evaluation criteria shall be selected according to the decision's actual scope.

No universal arbitrary numerical scoring threshold shall substitute for architectural judgment and evidence.

18. Architectural boundaries

Architectural decisions shall preserve explicit subsystem boundaries.

Every subsystem shall have a clearly defined responsibility.

A subsystem shall not assume responsibilities belonging to another subsystem without an authorized architectural decision.

Architectural boundaries shall identify:

- Owned responsibilities.
- Excluded responsibilities.
- Public contracts.
- Internal implementation details.
- Permitted dependencies.
- Prohibited dependencies.
- Data ownership.
- Resource ownership.
- Error propagation.
- Lifecycle obligations.
- Integration responsibilities.

Architectural convenience shall not justify boundary violations.

19. Canonical representations

Architectural decisions affecting canonical representations shall receive particular scrutiny.

A canonical representation shall not be duplicated merely to simplify a local implementation.

Domain-specific representations shall have explicitly defined relationships with applicable canonical representations.

Transformations between representations shall establish:

- Semantic preservation requirements.
- Validation requirements.
- Information-loss policies.
- Provenance requirements.
- Compatibility requirements.
- Error-handling requirements.
- Extension-handling requirements.

Where transformations cannot preserve all information, the limitation shall be explicit and verifiable.

20. Dependency governance

Architectural decisions introducing or modifying dependencies shall identify:

- Dependency ownership.
- Dependency direction.
- Dependency purpose.
- Required capabilities.
- Versioning requirements.
- Security implications.
- Licensing implications.
- Availability implications.
- Offline-operation implications.
- Replacement feasibility.
- Failure behavior.
- Maintenance obligations.

Circular architectural dependencies shall not be introduced unless explicitly authorized and supported by a verified architecture that preserves correctness and maintainability.

Unnecessary dependencies shall not be introduced.

External dependencies shall not become architectural authorities over Zamani.

21. Repository and directory structure

Architectural decisions affecting repository organization shall establish the complete structural consequences of the decision.

Where applicable, the decision shall identify:

- Directories.
- Subdirectories.
- Nested directories.
- Crates.
- Packages.
- Modules.
- Source files.
- Public entry points.
- Internal entry points.
- Configuration files.
- Documentation files.
- Test directories.
- Integration tests.
- Verification infrastructure.
- Build integration.
- Continuous integration requirements.

Every introduced file shall have an identifiable responsibility.

Directory structures shall reflect architectural responsibilities rather than arbitrary grouping.

Contributors shall not introduce duplicate directory hierarchies that represent the same architectural responsibility.

22. Implementation language and safety

Architectural decisions shall comply with the implementation-language and safety requirements established by superior governing documents.

Where Safe Rust is mandated, contributors shall not introduce unsafe Rust or alternative implementation languages to bypass that requirement.

External interoperability requirements shall be handled through authorized boundaries and explicitly documented contracts.

An architectural decision shall not silently weaken memory safety, type safety, concurrency safety, or resource safety.

23. Resource and limit governance

Architectural decisions shall distinguish between:

- Mathematical invariants.
- Language invariants.
- Protocol-defined constraints.
- Hardware capabilities.
- Platform constraints.
- Configurable operational limits.
- Resource budgets.
- Invocation-specific restrictions.
- Security controls.
- Implementation limitations.

Arbitrary hardcoded operational limits shall not be introduced.

Resource restrictions shall originate from appropriate sources, including:

- Configuration.
- Resource-management policies.
- Negotiated capabilities.
- Target capabilities.
- Available system resources.
- User-authorized budgets.
- Security policies.
- Applicable protocol requirements.

The absence of an arbitrary hardcoded limit shall not imply unrestricted resource consumption.

Architectures shall support controlled resource exhaustion, cancellation, backpressure, and graceful failure where applicable.

24. Security and privacy impact

Every architectural decision shall evaluate applicable security and privacy consequences.

The evaluation shall consider:

- Trust boundaries.
- Authentication.
- Authorization.
- Data confidentiality.
- Data integrity.
- Availability.
- Capability isolation.
- Input validation.
- Dependency security.
- Supply-chain security.
- Resource exhaustion.
- Privilege escalation.
- Unauthorized information disclosure.
- Failure containment.
- Recovery.
- Auditability.

Security requirements shall not be weakened merely to simplify implementation.

Architectural decisions shall not introduce undisclosed telemetry, mandatory external connectivity, hidden data transfers, or unauthorized remote control.

25. Portability and computational independence

Architectural decisions shall avoid unnecessary assumptions about:

- Processor architecture.
- Operating systems.
- Hardware vendors.
- Quantum computing technologies.
- Accelerator technologies.
- Execution environments.
- Deployment models.
- Network availability.
- Storage implementations.
- External service providers.

Target-specific behavior shall be isolated behind explicitly defined architectural boundaries.

Unsupported capabilities shall be reported accurately.

Portability shall not be achieved by silently changing program semantics.

26. Compatibility governance

Every architectural decision shall evaluate applicable compatibility requirements.

Compatibility evaluation shall include:

- Source compatibility.
- Semantic compatibility.
- API compatibility.
- ABI compatibility.
- Serialization compatibility.
- Persistent-format compatibility.
- Package compatibility.
- Compiler compatibility.
- Runtime compatibility.
- Target compatibility.
- Configuration compatibility.
- Tooling compatibility.

Breaking changes shall be explicitly identified and authorized.

Compatibility adapters shall not conceal semantic incompatibilities.

Where compatibility cannot reasonably be preserved, the decision shall establish migration requirements and documented consequences.

27. Architectural migration

Architectural decisions replacing existing structures shall include an appropriate migration strategy.

Migration specifications shall identify:

- Existing architecture.
- Target architecture.
- Required transition stages.
- Affected components.
- Dependency ordering.
- Compatibility requirements.
- Data transformation requirements.
- Validation requirements.
- Recovery requirements.
- Rollback feasibility.
- Irreversible operations.
- Completion criteria.
- Retirement requirements.

Existing implementations shall not be removed prematurely when they remain necessary for compatibility, migration, or verification.

Migration shall not silently discard required functionality.

28. Architectural reversibility

Architectural decisions shall evaluate whether their consequences can be reversed.

Where practical, implementation shall support controlled rollback or replacement.

Where a decision is irreversible, the ADR shall document:

- The irreversible consequences.
- The justification for irreversibility.
- The affected assets and contracts.
- Required safeguards.
- Required authorization.
- Recovery alternatives.

An irreversible architectural change shall not be disguised as an ordinary refactoring.

29. Design document integration

Approved architectural decisions shall be reflected in applicable design documents.

Design documents shall not contradict approved architectural decisions.

Where an approved decision introduces new source files, the corresponding implementation specifications shall define applicable:

- File responsibilities.
- Public interfaces.
- Internal responsibilities.
- Data structures.
- Algorithms.
- Invariants.
- Dependencies.
- Error models.
- Resource requirements.
- Security requirements.
- Integration contracts.
- Verification requirements.
- Acceptance criteria.

Architectural approval shall not substitute for implementation-ready design documentation.

Developers shall not be required to invent unresolved architectural decisions during implementation.

30. Implementation sequencing

Architectural decisions shall establish dependency-aware implementation sequencing where necessary.

Implementation shall begin with independent foundational components whenever practical.

Dependent components shall be implemented against approved contracts.

A contributor shall not implement dependent components using fabricated interfaces merely because foundational components are incomplete.

Temporary implementations shall not silently become permanent architectural dependencies.

Approved foundational contracts shall remain stable unless an authorized decision establishes the need for modification.

31. Architectural verification

Every approved architectural decision shall define objective verification requirements.

Verification may include:

- Static analysis.
- Compilation.
- Unit testing.
- Integration testing.
- Property-based testing.
- Fuzz testing.
- Formal verification.
- Mathematical verification.
- Dependency analysis.
- Compatibility testing.
- Resource testing.
- Security testing.
- Failure-injection testing.
- Recovery testing.
- Reproducibility testing.
- Performance benchmarking.
- Cross-platform testing.
- Cross-target testing.
- Documentation validation.

Verification methods shall be selected according to the decision's requirements.

Successful compilation alone shall not establish architectural correctness.

32. Architectural acceptance criteria

An architectural decision shall be considered fully realized only when applicable acceptance criteria are satisfied.

Acceptance shall require evidence that:

- The implementation conforms to the approved decision.
- Governing requirements remain satisfied.
- Architectural boundaries remain intact.
- Dependencies remain authorized.
- Required interfaces are implemented.
- Required integration contracts are satisfied.
- Resource behavior is controlled.
- Security requirements remain satisfied.
- Compatibility requirements are satisfied.
- Migration requirements are completed.
- Required documentation is updated.
- Required verification has succeeded.
- Outstanding limitations are accurately documented.

Incomplete verification shall not be represented as production readiness.

33. Architectural conflicts

When two architectural decisions conflict, contributors shall:

1. Identify the conflicting requirements.
2. Determine the applicable authority hierarchy.
3. Identify affected components.
4. Suspend implementation of the conflicting portion where necessary.
5. Document the conflict.
6. Request resolution through the applicable governance process.
7. Record the authorized resolution.
8. Update affected specifications and decision records.

Contributors shall not resolve architectural conflicts by silently selecting their preferred interpretation.

34. Architectural exceptions

An exception permits a narrowly defined deviation from an applicable architectural requirement only when authorized.

An exception shall identify:

- The affected requirement.
- The reason for the deviation.
- The permitted scope.
- Affected components.
- Associated risks.
- Compensating controls.
- Applicable termination conditions.
- Required verification.
- Authorizing authority.

Exceptions shall not become general precedents automatically.

Repeated exceptions shall trigger consideration of whether the underlying architecture requires formal revision.

35. Emergency architectural decisions

Emergency architectural decisions may be necessary to address critical correctness, security, integrity, or operational failures.

Emergency decisions shall remain subject to applicable authority requirements.

Emergency procedures shall:

- Minimize the affected scope.
- Preserve evidence.
- Document the immediate problem.
- Identify temporary deviations.
- Establish compensating safeguards.
- Require subsequent architectural review.
- Establish restoration or permanent-resolution requirements.

Emergency circumstances shall not permanently suspend architectural governance.

36. Experimental architecture

Experimental architectural work shall be explicitly identified.

Experimental components shall not:

- Replace canonical production contracts without approval.
- Introduce mandatory experimental dependencies.
- Represent unverified capabilities as production-ready.
- Weaken repository-wide safety requirements.
- Modify stable interfaces without authorization.
- Bypass applicable security requirements.

Successful experiments may inform subsequent architectural proposals.

Experimental success shall not constitute automatic architectural approval.

37. Architectural decision supersession

An approved decision may be superseded by a subsequent authorized decision.

The superseding decision shall identify:

- The original decision.
- The reason for replacement.
- Changed requirements.
- Preserved requirements.
- Affected implementations.
- Compatibility implications.
- Migration requirements.
- Verification requirements.

The superseded decision shall remain accessible for historical and technical traceability.

Historical decisions shall not be rewritten to create the appearance that a subsequent decision was always in effect.

38. Architectural decision amendments

Material modifications to approved architectural decisions shall follow the applicable amendment governance process.

Editorial corrections may be handled through authorized documentation maintenance where they do not alter normative meaning.

Changes affecting the following shall not be classified as editorial:

- Responsibilities.
- Authority.
- Requirements.
- Interfaces.
- Dependencies.
- Guarantees.
- Compatibility.
- Security.
- Resource behavior.
- Acceptance criteria.
- Implementation obligations.

Amendments shall preserve traceability between previous and current requirements.

39. Architectural decision retirement

An architectural decision may be retired when its requirements are no longer applicable.

Retirement shall establish that:

- Remaining dependencies have been identified.
- Required migrations are complete.
- Applicable compatibility obligations are satisfied.
- Remaining implementations are consistent with current architecture.
- Historical records remain accessible.
- Retirement has been authorized.

Retirement shall not authorize deletion of architectural history.

40. Architectural decision registry

The applicable architectural decision registry shall support discovery and traceability of decisions.

Registry information should include:

- Decision identifiers.
- Titles.
- Classifications.
- Statuses.
- Applicable scopes.
- Affected components.
- Responsible authorities.
- Dependencies.
- Supersession relationships.
- Applicable verification references.

The registry shall not become a competing source of normative architectural requirements.

Where registry metadata conflicts with an authorized decision record, the conflict shall be resolved through the applicable governance process.

Registry mechanisms shall support future architectural growth without arbitrary capacity restrictions.

41. Architectural traceability

Architectural decisions shall remain traceable to applicable:

- Governing requirements.
- Design specifications.
- Source files.
- Public interfaces.
- Integration contracts.
- Tests.
- Verification evidence.
- Issues.
- Pull requests.
- Commits.
- Releases.
- Migration records.
- Security assessments.

Traceability shall support both forward and backward navigation.

A contributor should be able to determine why an architectural requirement exists and which implementation artifacts satisfy it.

42. Pull request requirements

A pull request implementing an architectural decision shall identify the applicable decision.

Where applicable, the pull request shall include:

- Architectural decision references.
- Implementation scope.
- Affected components.
- Changed interfaces.
- Changed dependencies.
- Compatibility implications.
- Migration implications.
- Security implications.
- Resource implications.
- Verification evidence.
- Remaining limitations.

A pull request shall not introduce an unrelated architectural change under the authorization of another decision.

Approval of a pull request shall not retroactively authorize an otherwise unauthorized architectural decision.

43. Automated contributor obligations

Automated contributors, artificial intelligence agents, code-generation systems, and repository-management tools shall comply with the same architectural governance requirements as human contributors.

Automated contributors shall:

- Inspect applicable repository content.
- Read applicable governing documents.
- Identify existing architectural decisions.
- Respect authorization boundaries.
- Preserve approved contracts.
- Identify uncertainty.
- Avoid fabricated repository information.
- Avoid unauthorized architectural changes.
- Produce traceable implementation artifacts.
- Report verification results accurately.

Automated contributors shall not:

- Invent approval evidence.
- Assume architectural authority.
- Fabricate test results.
- Introduce unauthorized dependencies.
- Create competing canonical representations.
- Silently weaken requirements.
- Introduce arbitrary operational limits.
- Represent incomplete implementations as complete.
- Modify unrelated files without authorization.
- Circumvent repository protections.

Automation shall assist architectural governance rather than replace it.

44. Architectural governance enforcement

Architectural governance may be enforced through:

- Human review.
- Repository protection mechanisms.
- Continuous integration.
- Dependency validation.
- Architectural boundary validation.
- Specification validation.
- Decision-record validation.
- Interface compatibility checks.
- Security verification.
- Resource-policy validation.
- Traceability validation.
- Authorized automated review.

Enforcement mechanisms shall not silently modify normative architectural requirements.

A failed architectural verification shall be investigated and resolved.

Verification requirements shall not be weakened merely to obtain successful continuous integration results.

45. Architectural violations

An architectural violation occurs when an implementation, specification, configuration, dependency, or repository modification contradicts an applicable approved architectural requirement.

Violations may include:

- Unauthorized dependencies.
- Responsibility duplication.
- Unauthorized interface changes.
- Circular dependency introduction.
- Unauthorized canonical representation changes.
- Arbitrary hardcoded operational limits.
- Unauthorized implementation languages.
- Security requirement weakening.
- Compatibility violations.
- Undocumented architectural changes.
- Unauthorized directory restructuring.
- Fabricated verification evidence.

Architectural violations shall be documented, evaluated, and resolved through the applicable governance process.

The existence of a violation in historical implementation shall not establish authorization to reproduce that violation elsewhere.

46. Prohibited architectural practices

The following practices are prohibited unless an applicable superior governing requirement explicitly authorizes otherwise:

1. Architecture by accidental implementation.
2. Unauthorized architectural restructuring.
3. Silent modification of approved contracts.
4. Duplicate ownership of canonical responsibilities.
5. Undocumented dependency introduction.
6. Arbitrary hardcoded operational limits.
7. Fabricated architectural approval.
8. Fabricated implementation evidence.
9. Concealment of known architectural deficiencies.
10. Unauthorized weakening of safety guarantees.
11. Unauthorized weakening of security guarantees.
12. Undocumented breaking changes.
13. Premature retirement of required components.
14. Replacement of approved specifications with implementation assumptions.
15. Introduction of mandatory external services without authorization.
16. Circumvention of governance through temporary implementations.
17. Destruction of architectural decision history.
18. Approval by implication.
19. Verification by assertion.
20. Representation of experimental capabilities as verified production capabilities.

47. Architectural debt

Architectural debt shall be explicitly identified and governed.

An architectural debt record shall identify:

- The affected architectural requirement.
- The reason the debt exists.
- Affected components.
- Associated risks.
- Temporary safeguards.
- Resolution requirements.
- Relevant authorization.
- Applicable completion conditions.

Architectural debt shall not be concealed through undocumented workarounds.

The existence of architectural debt shall not justify introducing additional unauthorized debt.

48. Continuous architectural review

The Zamani architecture shall remain subject to ongoing review as requirements, computational models, hardware capabilities, security conditions, and implementation knowledge evolve.

Architectural review shall evaluate:

- Continued applicability of approved decisions.
- Emerging architectural conflicts.
- Dependency health.
- Compatibility obligations.
- Security implications.
- Resource-management effectiveness.
- Architectural debt.
- Implementation conformity.
- Documentation completeness.
- Verification completeness.
- Future extensibility.

Review findings shall inform authorized decisions rather than automatically modify the architecture.

49. Long-term architectural preservation

Architectural decision governance shall support the continued evolution of Zamani across generations of developers, maintainers, hardware platforms, execution environments, and computational technologies.

Architectural knowledge shall not depend exclusively on:

- Individual contributors.
- Private conversations.
- Temporary external services.
- Proprietary development tools.
- Undocumented implementation assumptions.
- Artificial intelligence conversation history.
- Unrecorded institutional knowledge.

Architectural rationale shall remain available through durable, version-controlled documentation.

Future contributors shall be able to understand not only what architectural decisions were made, but why they were made and under which constraints they remain applicable.

50. Final governing provision

Every architectural decision within Zamani shall be authorized, documented, traceable, technically justified, implementable, and verifiable.

No implementation convenience, development urgency, automated capability, contributor preference, external dependency, or historical implementation shall independently override an approved architectural requirement.

Architectural evolution shall occur through established governance rather than uncontrolled accumulation of implementation decisions.

Where uncertainty exists, contributors shall preserve existing approved contracts and obtain the necessary architectural clarification before introducing material changes.

The integrity of Zamani shall take precedence over unauthorized architectural convenience.

---

End of document.