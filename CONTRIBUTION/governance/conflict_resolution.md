Zamani Conflict Resolution Governance

1. Document identification

Property| Value
Document| Conflict Resolution Governance
Repository| Zamani
Path| "CONTRIBUTION/governance/conflict_resolution.md"
Classification| Normative governance specification
Scope| Entire Zamani ecosystem
Applicability| Human and automated contributors
Status| Proposed normative specification

2. Purpose

This document establishes the principles, requirements, responsibilities, procedures and verification mechanisms governing conflict resolution throughout the Zamani ecosystem.

Conflict resolution SHALL preserve the architectural integrity, correctness, security, sustainability, interoperability and long-term independence of Zamani.

Conflicts SHALL be resolved through evidence, established specifications, reproducible verification and authorized governance procedures rather than personal preferences, organizational influence, implementation convenience or artificial urgency.

Conflict resolution SHALL support Zamani's foundational objective:

Program Once, Compile Once, Run Everywhere, Anywhere, Forever (POCO-REAF).

No conflict resolution decision SHALL unnecessarily restrict the future evolution, extensibility, portability or technological independence of Zamani.

3. Normative terminology

The following terminology SHALL be interpreted consistently throughout this document:

- MUST / SHALL: Mandatory requirement.
- MUST NOT / SHALL NOT: Prohibited behavior.
- SHOULD: Recommended requirement from which deviations require documented justification.
- MAY: Permitted behavior.
- Conflict: An incompatibility between requirements, decisions, implementations, interfaces, responsibilities or proposed actions.
- Resolution: An authorized and documented determination addressing a conflict.
- Escalation: Referral of an unresolved conflict to an appropriate authority.
- Affected component: Any component whose behavior, responsibilities, interfaces or guarantees may be changed by a resolution.
- Resolution authority: A person or governance body authorized to determine a particular conflict.
- Evidence: Verifiable information supporting or challenging a position.
- Invariant: A property that SHALL remain valid throughout an operation, transformation or architectural evolution.

4. Scope of application

This document SHALL apply to every existing and future Zamani component, including but not limited to:

- Language specifications.
- Lexical analysis.
- Parsing.
- Abstract syntax trees.
- Semantic analysis.
- Type systems.
- Intermediate representations.
- Classical computing.
- Quantum computing.
- Hybrid computing.
- Distributed computing.
- Artificial intelligence.
- Hardware description.
- Accelerators.
- Compilation.
- Optimization.
- Code generation.
- Runtime systems.
- Virtual machines.
- Standard libraries.
- Foreign function interfaces.
- Application binary interfaces.
- Package management.
- Danga.
- Toolchains.
- Development tools.
- Security infrastructure.
- Verification infrastructure.
- Testing infrastructure.
- Documentation.
- Build systems.
- Continuous integration.
- Continuous delivery.
- External integrations.
- Governance.
- Repository management.
- Future computing domains and execution environments.

The enumeration above SHALL NOT be interpreted as an exhaustive architectural boundary.

Every newly introduced component SHALL automatically fall within the scope of this document.

5. Fundamental principles

5.1 Architectural integrity

Conflict resolution SHALL preserve established architectural boundaries.

A resolution MUST NOT:

- Introduce unauthorized dependencies.
- Duplicate authoritative responsibilities.
- Circumvent canonical representations.
- Create competing sources of truth.
- Introduce unnecessary coupling.
- Transfer responsibilities without architectural authorization.
- Weaken component isolation.
- Circumvent established verification boundaries.

5.2 Evidence-based determination

Every substantive technical position SHALL be supported by appropriate evidence.

Evidence MAY include:

- Formal specifications.
- Mathematical proofs.
- Reproducible tests.
- Compiler diagnostics.
- Static analysis.
- Dynamic analysis.
- Security analysis.
- Benchmark results.
- Dependency analysis.
- Compatibility reports.
- Architectural decision records.
- Resource consumption measurements.
- Hardware capability descriptions.
- Verified implementation behavior.

Unsupported assertions SHALL NOT independently justify architectural changes.

5.3 Technology independence

Conflict resolution SHALL NOT unnecessarily bind Zamani to:

- A particular hardware manufacturer.
- A particular processor architecture.
- A particular operating system.
- A particular cloud provider.
- A particular compiler backend.
- A particular programming language implementation.
- A particular external runtime.
- A particular commercial service.
- A particular quantum computing provider.
- A particular communication protocol.

Technology-specific decisions SHALL remain within appropriately defined implementation or integration boundaries.

5.4 Long-term sustainability

Immediate implementation convenience SHALL NOT override long-term architectural correctness.

Temporary solutions SHALL require documented justification, ownership, review conditions and removal criteria.

Temporary solutions MUST NOT silently become permanent architectural dependencies.

5.5 Determinism

Conflict resolution procedures SHALL be sufficiently documented to permit independent review and reconstruction of the reasoning that produced a decision.

Equivalent evidence and applicable requirements SHOULD produce equivalent technical determinations.

5.6 Non-retaliation

Contributors SHALL be permitted to raise legitimate technical, security, governance and architectural concerns without retaliation.

Disagreement SHALL NOT independently constitute misconduct.

Deliberate obstruction, harassment, evidence manipulation and unauthorized modification SHALL be handled through applicable governance procedures.

6. Authority and precedence

6.1 Applicable authority

Conflict resolution SHALL respect the repository's established governance hierarchy.

Applicable authority SHALL be determined from:

1. Binding constitutional and foundational requirements, where established.
2. Authorized repository-wide governance requirements.
3. Applicable "AGENTS.md" instructions.
4. Approved architectural decisions.
5. Normative language and system specifications.
6. Approved component design contracts.
7. Authorized interface and compatibility contracts.
8. Implementation documentation.
9. Existing implementation behavior.
10. Non-normative recommendations and contributor preferences.

This ordering SHALL be interpreted consistently with any explicitly established repository-wide precedence rules.

A lower-level document MUST NOT silently override a higher-level requirement.

6.2 Local instructions

Component-specific instructions MAY establish additional requirements within their authorized scope.

Local instructions MUST NOT weaken repository-wide requirements unless an explicit, authorized exception mechanism permits the deviation.

6.3 Conflicting authoritative documents

Where two authoritative documents conflict:

- The conflict SHALL be registered.
- The applicable authority and scope SHALL be identified.
- Affected work SHALL be isolated where necessary.
- An authorized determination SHALL be obtained.
- The conflicting documents SHALL be reconciled.
- Dependent specifications SHALL be reviewed.

Contributors MUST NOT independently select whichever authoritative document is easier to implement.

6.4 Existing implementation

Existing implementation behavior SHALL NOT automatically override an approved specification.

Where implementation behavior conflicts with a normative requirement, the discrepancy SHALL be treated as an implementation defect unless an authorized specification amendment determines otherwise.

7. Conflict classification

Every registered conflict SHALL be classified according to its actual nature.

Classification SHALL be extensible and MUST NOT be restricted to a permanently closed set of categories.

7.1 Architectural conflicts

Architectural conflicts include disagreements involving:

- Component ownership.
- Responsibility allocation.
- Dependency direction.
- Architectural layering.
- Representation boundaries.
- Abstraction boundaries.
- Integration mechanisms.
- Cross-component communication.
- Platform independence.
- Architectural invariants.

7.2 Specification conflicts

Specification conflicts include:

- Contradictory requirements.
- Ambiguous normative statements.
- Undefined behavior.
- Incomplete contracts.
- Incompatible terminology.
- Inconsistent semantics.
- Unspecified error behavior.
- Conflicting resource requirements.

7.3 Implementation conflicts

Implementation conflicts include:

- Competing algorithms.
- Incompatible implementations.
- Conflicting implementation strategies.
- Incorrect abstractions.
- Unsafe implementation behavior.
- Inconsistent error handling.
- Unnecessary duplication.
- Violations of approved design contracts.

7.4 Interface conflicts

Interface conflicts include:

- Incompatible public APIs.
- ABI incompatibilities.
- Serialization incompatibilities.
- Ownership disagreements.
- Lifetime disagreements.
- Data representation incompatibilities.
- Protocol incompatibilities.
- Versioning disagreements.

7.5 Security conflicts

Security conflicts include:

- Capability violations.
- Unauthorized access.
- Trust boundary violations.
- Dependency vulnerabilities.
- Unsafe execution.
- Data exposure.
- Integrity violations.
- Authentication failures.
- Authorization failures.
- Security verification disagreements.

7.6 Resource conflicts

Resource conflicts include disagreements concerning:

- Memory.
- Storage.
- Processing capacity.
- Execution time.
- Concurrency.
- Network resources.
- Quantum resources.
- Hardware resources.
- Scheduling.
- Cancellation.
- Resource accounting.

7.7 Compatibility conflicts

Compatibility conflicts include:

- Backward compatibility.
- Forward compatibility.
- Cross-platform compatibility.
- Cross-domain compatibility.
- Cross-version interoperability.
- Artifact portability.
- Migration requirements.
- External format compatibility.

7.8 Governance conflicts

Governance conflicts include:

- Unclear decision authority.
- Contradictory approvals.
- Unauthorized changes.
- Disputed review outcomes.
- Conflicting governance requirements.
- Conflicts of interest.
- Procedural violations.

7.9 Documentation conflicts

Documentation conflicts include:

- Inconsistent architectural descriptions.
- Incorrect file responsibilities.
- Outdated directory structures.
- Contradictory integration instructions.
- Incomplete implementation contracts.
- Documentation that misrepresents implementation status.

8. Conflict severity

Conflict severity SHALL be determined according to actual impact, risk, reversibility and affected guarantees.

Severity| General interpretation
Informational| Clarification without material implementation impact
Minor| Localized disagreement with limited consequences
Significant| Material component or interface impact
Major| Cross-component, compatibility or architectural impact
Critical| Threat to security, correctness, integrity or foundational guarantees

Severity classification SHALL remain extensible.

Severity MUST NOT be determined solely by:

- Number of changed files.
- Lines of code.
- Contributor seniority.
- Popularity of a proposal.
- Estimated implementation effort.
- External commercial pressure.

A small change MAY constitute a critical conflict.

9. Conflict lifecycle

Every substantive conflict SHALL follow a documented lifecycle.

The reference lifecycle is:

DETECTED
    |
    v
REGISTERED
    |
    v
CLASSIFIED
    |
    v
EVIDENCE_COLLECTION
    |
    v
IMPACT_ANALYSIS
    |
    v
RESOLUTION_PROPOSAL
    |
    v
REVIEW
    |
    +----------------------+
    |                      |
    v                      v
APPROVED               ESCALATED
    |                      |
    v                      v
IMPLEMENTATION        REASSESSMENT
    |                      |
    v                      |
VERIFICATION <-------------+
    |
    v
RESOLVED
    |
    v
CLOSED

Additional states MAY include:

- Deferred.
- Rejected.
- Withdrawn.
- Superseded.
- Reopened.
- Blocked.
- Awaiting evidence.
- Awaiting authorization.

State transitions SHALL be authorized, traceable and justified.

A conflict SHALL NOT be marked resolved merely because discussion has stopped.

10. Conflict registration

10.1 Registration requirements

A conflict record SHALL contain, where applicable:

- Unique conflict identifier.
- Title.
- Description.
- Detection source.
- Affected components.
- Affected files.
- Applicable specifications.
- Relevant architectural decisions.
- Conflict classification.
- Severity.
- Current state.
- Responsible parties.
- Evidence references.
- Known risks.
- Proposed containment measures.
- Resolution authority.
- Related conflicts.
- Creation and modification provenance.

10.2 Stable identity

Conflict identifiers SHALL remain stable throughout the conflict lifecycle.

Identifiers MUST NOT depend exclusively on mutable properties such as:

- File names.
- Directory names.
- Contributor names.
- Issue titles.
- Current component names.

10.3 Duplicate conflicts

Related conflicts SHOULD be linked rather than unnecessarily duplicated.

Consolidation SHALL preserve the original evidence, provenance and affected requirements.

11. Immediate containment

Where an unresolved conflict threatens correctness, security or architectural integrity, appropriate containment measures SHALL be applied.

Containment MAY include:

- Blocking an affected pull request.
- Suspending an affected integration.
- Isolating an experimental implementation.
- Preventing publication of affected artifacts.
- Disabling an unsafe execution path.
- Preserving an existing verified implementation.
- Restricting changes to an affected interface.
- Quarantining an untrusted dependency.

Containment SHALL be proportional to the identified risk.

Containment MUST NOT unnecessarily suspend unrelated development.

Containment decisions SHALL be documented and reviewed.

12. Evidence collection

12.1 Evidence requirements

Evidence SHALL be:

- Relevant.
- Verifiable.
- Traceable.
- Sufficiently complete.
- Reproducible where applicable.
- Associated with the correct repository revision.
- Explicit about assumptions and limitations.

12.2 Benchmark evidence

Performance-related evidence SHALL identify applicable:

- Hardware characteristics.
- Software environment.
- Compiler configuration.
- Workload characteristics.
- Input characteristics.
- Measurement methodology.
- Statistical uncertainty.
- Resource configuration.
- Dependency versions.

Benchmark results MUST NOT be generalized beyond their demonstrated applicability.

12.3 Mathematical evidence

Mathematical claims SHALL identify:

- Definitions.
- Assumptions.
- Preconditions.
- Applicable domains.
- Proof obligations.
- Known limitations.

Unverified mathematical assertions MUST NOT be represented as established correctness guarantees.

12.4 Security evidence

Security evidence SHALL identify:

- Threat assumptions.
- Trust boundaries.
- Affected assets.
- Exploitability conditions.
- Potential impact.
- Existing mitigations.
- Residual risks.

Sensitive security information SHALL be handled according to applicable security disclosure requirements.

13. Impact analysis

Before approving a substantive resolution, affected parties SHALL evaluate its consequences.

Impact analysis SHALL consider applicable effects on:

- Language semantics.
- Architectural invariants.
- Component responsibilities.
- Public interfaces.
- Internal interfaces.
- Dependency relationships.
- Compilation.
- Runtime behavior.
- Resource consumption.
- Security.
- Portability.
- Interoperability.
- Performance.
- Reliability.
- Determinism.
- Error handling.
- Serialization.
- Versioning.
- Migration.
- Testing.
- Documentation.
- Existing artifacts.
- Future extensibility.

Impact analysis SHALL include indirect and transitive effects where relevant.

A resolution MUST NOT be evaluated solely within the component proposing it.

14. Resolution proposal

Every substantive resolution proposal SHALL contain:

1. Conflict identification.
2. Applicable authority.
3. Problem definition.
4. Established facts.
5. Assumptions.
6. Evaluated alternatives.
7. Proposed resolution.
8. Architectural justification.
9. Compatibility implications.
10. Security implications.
11. Resource implications.
12. Implementation requirements.
13. Verification requirements.
14. Migration requirements.
15. Rollback considerations.
16. Documentation changes.
17. Remaining risks.
18. Required approvals.

Alternatives SHALL be evaluated against applicable requirements rather than arbitrary preference.

Where only one valid alternative exists, the proposal SHALL explain why other alternatives are invalid or infeasible.

15. Resolution evaluation

15.1 Mandatory constraints

A proposed resolution SHALL be rejected when it violates a binding requirement without an authorized amendment or exception.

Mandatory constraints SHALL NOT be traded against convenience or performance.

15.2 Evaluation criteria

Valid alternatives SHOULD be evaluated according to:

- Semantic correctness.
- Architectural consistency.
- Security.
- Reliability.
- Portability.
- Compatibility.
- Extensibility.
- Maintainability.
- Resource efficiency.
- Testability.
- Reproducibility.
- Implementation complexity.
- Migration complexity.
- Long-term sustainability.

Evaluation criteria and their relative importance SHALL reflect the affected component and applicable requirements.

15.3 No arbitrary scoring

Conflict resolution MUST NOT depend on permanently hardcoded scoring weights, approval thresholds or numerical evaluation formulas unless explicitly required by an authoritative specification.

Where quantitative evaluation is appropriate, its methodology SHALL be documented and configurable within authorized boundaries.

15.4 Trade-offs

Accepted trade-offs SHALL be explicitly documented.

A trade-off MUST NOT conceal the weakening of an established guarantee.

16. Resolution methods

16.1 Specification clarification

Where a conflict results from ambiguity, the authoritative specification SHALL be clarified.

Clarification SHALL NOT introduce an undisclosed semantic change.

16.2 Implementation correction

Where an implementation violates an established contract, the implementation SHALL be corrected.

Tests SHALL verify the corrected behavior.

16.3 Architectural amendment

Where the established architecture requires modification, the proposed change SHALL follow the architectural decision process.

The conflict resolution process SHALL NOT substitute for architectural approval.

16.4 Interface reconciliation

Where interfaces conflict, the resolution SHALL identify:

- The authoritative interface.
- Ownership responsibilities.
- Compatibility obligations.
- Required adapters.
- Migration requirements.
- Versioning requirements.
- Verification obligations.

16.5 Controlled experimentation

Where evidence is insufficient, isolated experimentation MAY be authorized.

Experimental work SHALL NOT be represented as production-ready implementation.

Experimental results SHALL be evaluated before incorporation into authoritative components.

16.6 Coexistence

Multiple implementations MAY coexist when they:

- Implement the same applicable contract.
- Preserve equivalent required semantics.
- Have clearly defined selection mechanisms.
- Remain independently verifiable.
- Do not create competing authoritative definitions.

Coexistence SHALL NOT be used to avoid resolving contradictory semantics.

16.7 Deferral

A conflict MAY be deferred when immediate resolution is unnecessary or impossible.

Deferral SHALL identify:

- The reason for deferral.
- Affected work.
- Interim restrictions.
- Residual risks.
- Responsible authority.
- Conditions requiring reassessment.

Deferral MUST NOT be interpreted as approval.

17. Escalation

17.1 Escalation conditions

A conflict SHALL be escalated when:

- Applicable authority is disputed.
- Architectural invariants are threatened.
- A binding requirement cannot be satisfied.
- Multiple components claim incompatible responsibilities.
- Security guarantees may be weakened.
- Required compatibility cannot be preserved.
- Evidence remains materially contradictory.
- Reviewers cannot reach an authorized determination.
- A proposed resolution requires foundational amendments.
- A conflict of interest prevents impartial determination.

17.2 Escalation package

Escalation SHALL include:

- Complete conflict record.
- Relevant evidence.
- Applicable requirements.
- Evaluated alternatives.
- Previous review outcomes.
- Unresolved questions.
- Known risks.
- Recommended containment.
- Required decision scope.

17.3 Escalation authority

Escalation SHALL follow established repository governance.

Contributors MUST NOT invent governance roles, voting rights, approval powers or decision authorities that have not been established by authoritative governance documents.

17.4 Escalation outcome

An escalation outcome SHALL be recorded with:

- Decision.
- Responsible authority.
- Justification.
- Applicable requirements.
- Required actions.
- Verification obligations.
- Remaining limitations.

18. Architectural conflict resolution

18.1 Canonical representations

Conflicts involving intermediate representations SHALL preserve the responsibilities of each authoritative representation.

A domain-specific representation MUST NOT silently redefine the semantics of a canonical representation.

Translation boundaries SHALL remain explicit and verifiable.

18.2 Component ownership

Every responsibility SHALL have an identifiable authoritative owner.

Where multiple components require access to the same capability, the resolution SHOULD establish shared contracts or appropriate integration mechanisms rather than duplicate ownership.

18.3 Dependency direction

Dependency conflicts SHALL be resolved according to approved architectural layering.

Circular dependencies MUST NOT be introduced merely to simplify implementation.

18.4 Domain neutrality

Shared infrastructure SHALL remain domain-neutral where required by its architectural contract.

Classical, quantum, hybrid, distributed, artificial intelligence and future computing requirements SHALL NOT be unnecessarily embedded into shared foundational abstractions.

18.5 Future domains

A resolution MUST NOT assume that currently supported computing domains constitute the complete set of future Zamani capabilities.

Extension mechanisms SHALL preserve future domain integration.

19. Quantum and hybrid computing conflicts

Conflicts involving quantum and hybrid computing SHALL respect established responsibilities for:

- Quantum intermediate representations.
- Quantum algorithms.
- Hardware abstraction.
- Routing.
- Scheduling.
- Optimization.
- Error correction.
- Noise modeling.
- Resilience.
- Benchmarking.
- Classical feedback.
- Distributed quantum execution.

A conflict resolution MUST NOT transfer responsibilities between these components without architectural authorization.

Quantum-specific decisions SHALL account for applicable:

- Mathematical correctness.
- Measurement semantics.
- Probabilistic behavior.
- Physical constraints.
- Hardware capabilities.
- Noise characteristics.
- Logical and physical resource distinctions.
- Timing requirements.
- Fault-tolerance requirements.
- Reproducibility requirements.

Hardware-specific constraints SHALL NOT become universal language limitations unless justified by authoritative language semantics.

20. Resource and scalability conflicts

20.1 Prohibition of arbitrary limits

Conflict resolution MUST NOT introduce arbitrary hardcoded operational limits.

Examples include unjustified limits on:

- Source file size.
- Program size.
- Number of modules.
- Number of functions.
- Number of instructions.
- Number of qubits.
- Circuit depth.
- Graph size.
- Compilation complexity.
- Number of packages.
- Number of dependencies.
- Concurrent operations.
- Distributed participants.
- Execution duration.
- Memory consumption.

20.2 Legitimate constraints

Constraints MAY arise from:

- Mathematical requirements.
- Representation invariants.
- Physical hardware capabilities.
- Explicit security policies.
- Configured resource budgets.
- Execution environment capabilities.
- User-authorized restrictions.
- Applicable external standards.

Such constraints SHALL be explicitly identified and enforced at the appropriate boundary.

20.3 Resource management

Resource conflicts SHOULD be resolved through appropriate mechanisms such as:

- Resource accounting.
- Configurable budgets.
- Capability negotiation.
- Streaming.
- Partitioning.
- Incremental processing.
- Backpressure.
- Cancellation.
- Distributed execution.
- Graceful degradation.
- Explicit resource exhaustion reporting.

Resource exhaustion MUST NOT silently produce incorrect results.

21. Security conflict resolution

Security conflicts SHALL receive treatment proportional to their potential impact.

A proposed resolution MUST NOT:

- Disable security checks to obtain passing tests.
- Bypass authorization.
- Conceal vulnerabilities.
- Introduce undocumented trust assumptions.
- Weaken cryptographic guarantees without authorization.
- Suppress security diagnostics.
- Permit unauthorized capability acquisition.
- Remove isolation solely for performance improvement.

Where security and performance requirements conflict, alternatives SHALL be evaluated without silently weakening mandatory security guarantees.

Security exceptions SHALL require explicit authorization and documented residual risks.

22. Safety and correctness conflicts

Correctness SHALL NOT be sacrificed to satisfy implementation schedules.

A resolution MUST NOT:

- Replace required verification with unsupported assumptions.
- Suppress meaningful compiler errors.
- Ignore failed invariants.
- Convert invalid states into successful outcomes.
- Silently discard invalid data.
- Conceal arithmetic overflow.
- Misrepresent approximate results as exact.
- Misrepresent partial results as complete.
- Misrepresent unverified behavior as verified.

Where exact results cannot be obtained within authorized resources, the implementation SHALL report the appropriate result status according to its contract.

23. Dependency conflicts

Dependency conflicts SHALL consider:

- Necessity.
- Licensing.
- Security.
- Maintenance status.
- Portability.
- Transitive dependencies.
- Build reproducibility.
- Version compatibility.
- Resource consumption.
- Replacement feasibility.
- Long-term availability.

Dependencies MUST NOT be introduced solely to avoid implementing an already established internal capability.

External dependencies SHALL remain behind appropriate abstraction boundaries where required.

A dependency resolution MUST NOT compromise Zamani's ability to evolve independently.

24. Compatibility conflicts

Compatibility conflicts SHALL be resolved through established compatibility policies.

Where breaking changes are authorized, the resolution SHALL identify:

- Affected consumers.
- Affected versions.
- Changed semantics.
- Migration requirements.
- Deprecation requirements.
- Compatibility adapters where applicable.
- Verification requirements.
- Artifact compatibility implications.

Breaking changes MUST NOT be concealed as ordinary maintenance.

Version identifiers SHALL accurately communicate changes according to applicable versioning requirements.

25. File structure conflicts

25.1 Directory ownership

Files SHALL be located within the directory responsible for their authoritative functionality.

A file MUST NOT be placed in an unrelated component merely to simplify imports.

25.2 Duplicate files

Conflicts involving duplicate files SHALL identify:

- The authoritative implementation or specification.
- Responsibilities of each duplicate.
- Existing consumers.
- Required migration.
- Compatibility implications.
- Safe removal conditions.

25.3 Directory restructuring

Directory restructuring SHALL preserve:

- Component ownership.
- Architectural layering.
- Public interfaces.
- Documentation references.
- Build integration.
- Test integration.
- Historical traceability where applicable.

25.4 Foundational files

Foundational files SHOULD be resolved before dependent files where the dependency graph requires that order.

Implementation order SHALL follow actual dependency relationships rather than arbitrary directory ordering.

25.5 Integration contracts

A file-level conflict resolution SHALL identify affected integration contracts.

Dependent files MUST NOT be repeatedly rewritten because foundational responsibilities were left undefined.

26. Documentation conflict resolution

Documentation SHALL accurately represent approved architecture and verified implementation status.

Documentation conflicts SHALL be resolved by:

1. Identifying the authoritative requirement.
2. Examining affected documents.
3. Determining the correct interpretation.
4. Updating affected specifications.
5. Reconciling integration instructions.
6. Verifying cross-references.
7. Recording the resolution.

Documentation MUST NOT claim that planned functionality has already been implemented.

Implementation documentation MUST NOT redefine normative requirements without authorization.

27. Pull request conflicts

27.1 Review disagreements

Pull request disagreements SHALL be resolved against applicable requirements and evidence.

Review comments SHALL identify the relevant issue rather than relying solely on subjective preference.

27.2 Merge restrictions

A pull request MUST NOT be merged while an unresolved conflict materially threatens:

- Correctness.
- Security.
- Architectural integrity.
- Required compatibility.
- Mandatory verification.
- Repository governance.

27.3 Continuous integration

Failed mandatory checks SHALL be investigated and resolved.

Contributors MUST NOT:

- Remove required tests to obtain approval.
- Weaken assertions to conceal defects.
- Disable mandatory workflows without authorization.
- Mark failed checks as successful.
- Introduce unjustified exclusions.
- Bypass required review protections.

27.4 Unrelated modifications

Conflict resolution changes SHOULD remain appropriately scoped.

Unrelated architectural changes MUST NOT be concealed within conflict resolution pull requests.

28. Automated contributor requirements

Artificial intelligence systems, coding agents, automated tools and other non-human contributors SHALL comply with the same applicable governance requirements as human contributors.

Automated contributors MUST:

- Inspect applicable repository instructions.
- Identify conflicting requirements.
- Preserve established architectural boundaries.
- Report unresolved ambiguity.
- Distinguish evidence from assumptions.
- Preserve authorized scope.
- Respect approval requirements.
- Report verification limitations.
- Avoid fabricating repository state.
- Avoid claiming unperformed operations.
- Avoid inventing governance authority.

Automated contributors MUST NOT independently override authoritative requirements.

Automated approval mechanisms SHALL verify authorization through established trusted mechanisms.

Model-generated statements MUST NOT be treated as independent proof of user authorization.

29. Human contributor responsibilities

Human contributors SHALL:

- Raise material conflicts promptly.
- Provide relevant evidence.
- Respect established authority.
- Disclose applicable conflicts of interest.
- Participate in constructive review.
- Preserve technical accuracy.
- Document accepted decisions.
- Implement approved resolutions.
- Report unresolved risks.

Contributors MUST NOT deliberately conceal material evidence or known architectural violations.

30. Conflict of interest

A contributor participating in a resolution SHALL disclose material interests that could compromise impartial determination.

Where necessary, an alternative authorized reviewer SHALL be appointed according to established governance.

A conflict of interest SHALL NOT automatically invalidate technical evidence.

Evidence SHALL be evaluated independently of the identity or organizational affiliation of its source.

31. Resolution implementation

An approved resolution SHALL be implemented according to its documented requirements.

Implementation SHALL include, where applicable:

- Source changes.
- Specification changes.
- Interface changes.
- Dependency changes.
- Configuration changes.
- Migration mechanisms.
- Verification mechanisms.
- Tests.
- Documentation.
- Build integration.
- Compatibility mechanisms.
- Security controls.

Implementation SHALL NOT exceed the approved resolution scope without additional authorization.

Unexpected implementation discoveries SHALL be reported and assessed before materially changing the resolution.

32. Verification

32.1 Verification obligations

A resolution SHALL be verified before closure.

Verification SHALL demonstrate, where applicable:

- Satisfaction of applicable requirements.
- Preservation of architectural invariants.
- Correct implementation behavior.
- Compatibility.
- Security.
- Resource correctness.
- Determinism.
- Error handling.
- Integration correctness.
- Documentation consistency.

32.2 Verification methods

Verification MAY include:

- Unit testing.
- Integration testing.
- Property-based testing.
- Differential testing.
- Regression testing.
- Fuzz testing.
- Formal verification.
- Static analysis.
- Dynamic analysis.
- Security testing.
- Compatibility testing.
- Performance testing.
- Resource exhaustion testing.
- Cancellation testing.
- Cross-platform testing.
- Cross-domain testing.

Verification methods SHALL be selected according to the affected guarantees.

32.3 Verification independence

Where appropriate, verification SHOULD be performed or reviewed independently of the original implementation.

32.4 Incomplete verification

Incomplete verification SHALL be explicitly reported.

A resolution MUST NOT be represented as fully verified when required verification remains outstanding.

33. Regression prevention

Every resolved conflict SHALL be evaluated for regression prevention opportunities.

Preventive measures MAY include:

- Regression tests.
- Stronger interface contracts.
- Architectural dependency checks.
- Static analysis rules.
- Improved diagnostics.
- Clarified specifications.
- Automated invariant verification.
- Documentation validation.
- Compatibility checks.
- Improved review procedures.

Preventive mechanisms SHALL address the underlying cause rather than merely the observed symptom.

34. Resolution record

Every substantive resolution SHALL produce a durable record.

The following reference structure MAY be adapted to established repository tooling:

schema_version: "<applicable-version>"

conflict:
  id: "<stable-identifier>"
  title: "<conflict-title>"
  classification: "<classification>"
  severity: "<severity>"
  state: "<current-state>"

scope:
  components: []
  files: []
  interfaces: []
  specifications: []
  architectural_decisions: []

evidence:
  references: []
  assumptions: []
  limitations: []

analysis:
  alternatives: []
  affected_invariants: []
  compatibility_implications: []
  security_implications: []
  resource_implications: []
  risks: []

resolution:
  decision: "<authorized-decision>"
  justification: "<technical-justification>"
  authority: "<authorized-authority>"
  required_actions: []
  migration_requirements: []
  rollback_requirements: []

verification:
  requirements: []
  evidence: []
  outstanding_obligations: []

provenance:
  related_conflicts: []
  related_changes: []
  approval_references: []
  superseded_decisions: []

The reference structure SHALL NOT establish a mandatory serialization format independently of approved repository contracts.

Additional fields SHALL be supported where required.

35. Resolution closure

A conflict MAY be closed only when:

- An authorized determination exists.
- Required implementation work is complete.
- Required verification has succeeded.
- Affected documentation is reconciled.
- Required migration obligations are satisfied or formally tracked.
- Remaining risks are explicitly documented.
- Relevant evidence is preserved.
- Required approvals are recorded.

Administrative closure SHALL NOT be used to conceal unresolved technical obligations.

36. Reopening conflicts

A resolved conflict SHALL be eligible for reopening when:

- New evidence invalidates the original determination.
- A regression is discovered.
- Previously unknown affected components are identified.
- Security implications change.
- Required compatibility fails.
- Foundational requirements change through authorized procedures.
- Implementation differs materially from the approved resolution.
- Original assumptions are demonstrated to be invalid.

Reopening SHALL preserve the original conflict history.

Previous decisions MUST NOT be silently erased.

37. Emergency resolutions

Emergency resolutions MAY be authorized where immediate action is required to protect:

- Security.
- System integrity.
- Data integrity.
- Repository integrity.
- Critical correctness guarantees.
- Essential operational continuity.

Emergency actions SHALL be:

- Appropriately scoped.
- Authorized.
- Documented.
- Traceable.
- Reversible where feasible.
- Subject to subsequent verification.

Emergency procedures MUST NOT establish unrestricted authority.

An emergency resolution SHALL undergo subsequent review under ordinary governance procedures.

38. Exceptions and deviations

Exceptions to applicable requirements SHALL be explicitly authorized.

An exception record SHALL identify:

- The affected requirement.
- Reason for deviation.
- Scope.
- Responsible authority.
- Applicable conditions.
- Residual risks.
- Verification requirements.
- Review conditions.
- Termination or reassessment criteria.

Exceptions MUST NOT automatically propagate to unrelated components.

An exception SHALL NOT establish a general precedent unless an authorized governance decision explicitly establishes one.

39. Scalability of conflict governance

Conflict resolution infrastructure SHALL support the growth of Zamani without requiring fundamental governance redesign.

Where automated governance infrastructure is introduced, it SHOULD support:

- Extensible conflict classifications.
- Distributed contribution workflows.
- Component-level responsibility.
- Cross-component escalation.
- Dependency-aware impact analysis.
- Machine-readable resolution records.
- Evidence indexing.
- Decision traceability.
- Concurrent conflict processing.
- Reproducible verification.
- Historical reconstruction.
- Configurable resource management.

Governance infrastructure MUST NOT impose arbitrary architectural limits on the number of:

- Components.
- Contributors.
- Conflicts.
- Decisions.
- Specifications.
- Computing domains.
- Supported platforms.
- Integration targets.

Operational constraints SHALL be managed through appropriate resource and authorization policies.

40. Auditability

Conflict resolution records SHALL permit authorized reviewers to determine:

- What conflict occurred.
- Why it occurred.
- Which requirements applied.
- Which evidence was considered.
- Which alternatives were evaluated.
- Who authorized the determination.
- What changes were implemented.
- How the resolution was verified.
- Which risks remained.
- Whether subsequent decisions superseded it.

Audit records SHALL preserve integrity and provenance.

Sensitive information SHALL remain protected according to applicable access control and disclosure requirements.

41. Prohibited resolution practices

The following practices SHALL be prohibited:

- Resolving conflicts through personal authority alone where technical verification is required.
- Silently changing normative requirements.
- Inventing architectural exceptions.
- Introducing arbitrary hardcoded limits.
- Weakening security to simplify implementation.
- Weakening tests to obtain successful builds.
- Suppressing legitimate diagnostics.
- Concealing known defects.
- Duplicating canonical responsibilities.
- Introducing unauthorized dependencies.
- Misrepresenting implementation status.
- Misrepresenting verification status.
- Fabricating approvals.
- Fabricating evidence.
- Ignoring applicable "AGENTS.md" requirements.
- Bypassing established governance.
- Treating temporary workarounds as permanent architecture without authorization.
- Closing conflicts solely to improve project statistics.
- Treating contributor popularity as technical evidence.

42. Integration with architectural decision governance

This document SHALL operate consistently with:

CONTRIBUTION/
└── governance/
    ├── architectural_decisions.md
    └── conflict_resolution.md

The architectural decision process SHALL govern the creation, amendment and supersession of architectural decisions.

The conflict resolution process SHALL govern the identification, analysis, reconciliation, escalation and verification of conflicts.

Neither process SHALL bypass the requirements of the other.

Where a conflict requires an architectural amendment, both applicable processes SHALL be satisfied.

43. Integration with repository governance

This document SHALL be interpreted alongside applicable:

- Repository-wide "AGENTS.md".
- Component-specific "AGENTS.md" files.
- Contribution requirements.
- Architectural governance documents.
- Security policies.
- Verification policies.
- Compatibility policies.
- Release policies.
- Dependency policies.
- Documentation standards.
- Implementation standards.
- Repository management requirements.

References to governance capabilities SHALL NOT imply that corresponding files, roles or automated mechanisms already exist.

Missing governance capabilities SHALL be identified and addressed through authorized repository development.

44. Acceptance criteria

Conflict resolution SHALL be considered compliant with this document when:

- [ ] The conflict is accurately identified.
- [ ] Applicable authority is established.
- [ ] Affected components are identified.
- [ ] Relevant evidence is preserved.
- [ ] Architectural implications are evaluated.
- [ ] Security implications are evaluated.
- [ ] Compatibility implications are evaluated.
- [ ] Resource implications are evaluated.
- [ ] Alternatives are appropriately assessed.
- [ ] The resolution is explicitly authorized.
- [ ] Implementation remains within approved scope.
- [ ] Required verification is completed.
- [ ] Architectural invariants remain satisfied.
- [ ] No arbitrary operational limits are introduced.
- [ ] No mandatory guarantees are silently weakened.
- [ ] Documentation is reconciled.
- [ ] Remaining risks are recorded.
- [ ] Regression prevention is considered.
- [ ] Resolution provenance is preserved.
- [ ] Closure requirements are satisfied.

45. Long-term governance commitment

Zamani SHALL resolve conflicts in a manner that preserves its ability to evolve across generations of computing technologies.

Conflict resolution SHALL NOT prioritize temporary convenience over permanent architectural integrity.

Every resolution SHALL respect the distinction between:

- Language semantics and implementation mechanisms.
- Canonical representations and specialized representations.
- Universal capabilities and platform-specific capabilities.
- Architectural requirements and operational configurations.
- Verified guarantees and unverified assumptions.
- Authorized decisions and individual preferences.
- Resource constraints and architectural limitations.

Zamani SHALL remain capable of supporting existing and future computing environments without unnecessary architectural restrictions.

46. Final normative declaration

All human contributors, automated contributors, maintainers, reviewers, component owners and authorized governance participants SHALL comply with this document within its approved scope.

No component, implementation, integration, dependency, tool, execution environment or future extension SHALL be exempt from applicable conflict resolution requirements merely because of its size, complexity, maturity or technological domain.

Conflict resolution SHALL preserve correctness, security, extensibility, interoperability, scalability, maintainability and architectural integrity throughout the Zamani ecosystem.

Program Once, Compile Once, Run Everywhere, Anywhere, Forever.

---

End of document — "CONTRIBUTION/governance/conflict_resolution.md"