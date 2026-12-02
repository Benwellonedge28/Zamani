# Zamani — Engineering Design

## 1. Document identification

| Property | Value |
|---|---|
| Document | Engineering Design |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/design/README.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Establish the design lifecycle and navigation for all contribution specifications.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve owner instructions, root and nested AGENTS.md, approved decisions, component specifications, file contracts and compatibility obligations in their established hierarchy. Follow governance conflict resolution. This specification does not authorize implementation or repository changes.

---

## 5. Design inventory

The master design owns ecosystem-wide boundaries; component design owns a component; subsystem design decomposes it; file-level contracts define implementation. Dependency graphs and implementation order establish sequencing. Integration contracts define boundary behavior; acceptance criteria and design review establish evidence and approval.

---

## 6. Lifecycle

Identify the assignment and baseline, resolve instructions, inspect affected components, identify owners and consumers, prepare contracts in dependency order, review cross-boundary behavior, obtain approval and record the approved revision before implementation.

---

## 7. Readiness states

Distinguish proposed, reviewed, approved, blocked, implemented and verified. Approval is an authorized decision, not a document label. A blocked dependency prevents dependent implementation; independent work may proceed within scope.

---

## 8. Navigation

Read master_design.md for system architecture, component_design.md and subsystem_design.md for decomposition, file_level_contracts.md for implementation details, dependency_graphs.md and implementation_order.md for ordering, integration_contracts.md for interfaces, acceptance_criteria.md and design_review.md for gates.

## 9. Integration and evidence

Record the pinned repository revision, applicable instructions, affected contracts, review decisions and verification results. Preserve POCO-REAF, Safe Rust and configurable or negotiated resource budgets. Report unavailable evidence explicitly.

## 10. Prohibited practices

- Inventing repository state or claiming unexecuted verification.
- Introducing arbitrary architectural ceilings or unauthorized source changes.
- Treating planned capabilities as implemented or bypassing approved boundaries.

## 11. Acceptance and maintenance

The responsible reviewer MUST confirm every applicable requirement above against the relevant contract and evidence. Record failures and blockers before dependent work. Maintain this specification through authorized amendments and assess affected consumers whenever it changes.

---

## 12. Repository evidence and authority resolution

This revision is informed by the inspected portions of `AGENTS.md` (sections 15–17), `CONTRIBUTION/ARCHITECTURE.md`, and `crates/danga/docs/DANGA-MASTER-DESIGN.md` at commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. These observations are not a repository-wide audit. The Danga design is explicitly proposed, not proof of an implemented crate. The architecture inventory uses the illustrative spelling `CONTRIBUTING/`; this handbook uses the actual `CONTRIBUTION/` directory. Contributors MUST resolve physical paths against their own pinned baseline rather than silently normalizing discrepancies.

Before drafting, record the assignment, authorized paths, baseline commit, applicable root and nested instructions, approved architectural decisions, affected public contracts and evidence gaps. Read the actual implementation of affected owners and consumers. A directory listing alone does not establish behavior. Where a required file cannot be retrieved, mark the relevant requirement blocked; do not reconstruct its contents from its name.

The handbook defines engineering procedure, not independent authority to alter source code, manifests, dependencies, workflows or public interfaces. A documentation-only assignment MUST remain documentation-only. Proposed source trees and interface signatures in design documents are specifications, not permission to create those source files.

## 13. Design document ownership and navigation

| Document | Owns | Must not own |
|---|---|---|
| [Master design](master_design.md) | System mission, cross-component boundaries, global invariants | Private implementation details |
| [Component design](component_design.md) | Component responsibilities, public boundary, lifecycle, inventory | Unapproved changes to another component |
| [Subsystem design](subsystem_design.md) | Internal decomposition and collaboration | Competing canonical component interfaces |
| [File contracts](file_level_contracts.md) | Exact source path, signatures, algorithms and invariants | Unresolved architectural alternatives |
| [Dependency graphs](dependency_graphs.md) | Typed dependency relationships and cycle analysis | Invented imports or unverified registration |
| [Implementation order](implementation_order.md) | Dependency-respecting work sequence | Arbitrary ordering by directory name |
| [Integration contracts](integration_contracts.md) | Producer/consumer behavior and compatibility | Duplicate authoritative types |
| [Acceptance criteria](acceptance_criteria.md) | Observable pass/fail conditions | Unsupported declarations of readiness |
| [Design review](design_review.md) | Review decisions, blockers and approval evidence | Self-authorization by the author |

A requirement MUST have one authoritative owner. Other documents reference its stable identifier and revision instead of maintaining divergent copies. The master design may delegate decisions but MUST identify the delegation boundary. File contracts refine approved decisions; they MUST NOT override them. This README coordinates the lifecycle and does not replace any of the specialized documents.

## 14. Design admission procedure

1. Resolve the requested outcome and authorization; identify exclusions and protected paths.
2. Pin the repository baseline and resolve applicable instructions for each affected subtree.
3. Inventory existing implementations, planned specifications, tests, manifests and module declarations. Record physical and logical paths separately.
4. Identify canonical owners, downstream consumers, external protocols and persistent data affected by the proposal.
5. Classify the change as new capability, refinement, defect correction, compatibility migration, or retirement. A change may have several classifications; record each.
6. Establish requirements and measurable acceptance criteria before selecting implementation mechanisms.
7. Compare feasible alternatives against semantic correctness, safety, compatibility, resource behavior, portability and maintenance cost. Escalate unresolved material decisions.
8. Draft the master/component/subsystem changes and file contracts in dependency order. Cross-check signatures at both ends of every integration edge.
9. Submit the exact document revision for authorized review. Record approval scope and unresolved blockers.
10. Only after approval and separate implementation authorization may source work begin. Revalidate the baseline if repository state has changed.

If a proposed component overlaps an existing owner, stop decomposition of that responsibility until ownership is resolved. A missing implementation is not permission to introduce a competing owner.

## 15. Required design package

Every significant component design MUST provide the following, either directly or through exact references to approved companion specifications. A reference MUST identify the requirement or section and revision; a generic link to a large document is insufficient when the implementer cannot locate the decision.

| Area | Required engineering content |
|---|---|
| Intent | Objectives, non-goals, supported use cases, unsupported cases, stakeholders |
| Architecture | Canonical owner, inputs/outputs, trust boundaries, dependency direction, lifecycle |
| Structure | Exact recursive inventory, module registration, planned/existing status, visibility |
| Data | Types, units, identities, ownership, representation, validity, schema evolution |
| Behavior | Algorithms, state transitions, preconditions, postconditions, invariants, error semantics |
| Execution | Configuration, resource admission, concurrency, cancellation, deterministic ordering |
| Security | Threat model, authorization, validation, sensitive data handling, external effects |
| Integration | Producer and consumer contracts, feature/target requirements, migration and rollback |
| Evidence | Tests, mathematical obligations, benchmarks where applicable, acceptance and review |

For each planned file, specify its exact path, responsibility, non-responsibilities, required imports, permitted and forbidden dependencies, public and private structures, signatures, trait laws, failure behavior, resource consumption, concurrency and cancellation, security, encoding, compatibility, integration and tests. Mark nonapplicable fields with a reason rather than omitting them. A signature without behavioral semantics is not a complete contract.

## 16. Requirement traceability and decision closure

Assign stable identifiers within the owning design's namespace. Identifiers are references, not numerical limits on the number of requirements. Each mandatory requirement MUST identify its owner, normative statement, rationale, applicable files, dependencies, acceptance method and current evidence state. Maintain reverse traceability from every planned nontrivial source file to its requirements. Every externally observable behavior MUST have an owning requirement.

An open decision record contains the question, affected requirements, alternatives, constraints, trade-offs, decision authority, blocking scope and eventual approved outcome. Do not leave competing alternatives in a supposedly implementation-ready contract. An implementer may select ordinary local implementation details only within explicitly stated freedoms; semantic behavior, public signatures, security policy, persistence compatibility and resource ownership are not implicit freedoms.

Example (illustrative record, not a registered schema): a Danga package identity requirement distinguishes package source, name and version. Its resolver and lockfile consumers must agree on identity equality and canonical encoding. A registry transport must not become a dependency of the identity value. Acceptance requires distinct source identities not to alias and equivalent canonical identities to compare consistently. The exact representation and encoding belong to the approved identity contract, not this README.

## 17. Lifecycle gates and state transitions

| Gate | Entry evidence | Exit evidence | Failure disposition |
|---|---|---|---|
| Admission | Authorized scope and baseline | Instruction resolution and affected inventory | Block affected scope |
| Architecture | Requirements and ownership map | Approved boundary decisions | Return to design |
| Decomposition | Approved boundary | Complete recursive inventory and dependency graph | Resolve omissions/cycles |
| Contract | File inventory and consumer map | Consistent signatures, invariants, failure and resource contracts | Revise owning contract |
| Readiness review | Traceable requirements and acceptance plan | Authorized approval of exact revision | Record changes requested |
| Implementation handoff | Approved design and separate authorization | Ordered work units and verification plan | Do not implement blocked units |
| Verification | Actual implementation and test environment | Recorded observed results | Reject failed or unverified claims |
| Maintenance | Accepted baseline and change request | Impact review, migration and updated evidence | Preserve prior valid baseline |

Design state, implementation state and verification state MUST be recorded separately. A reviewed proposal is not necessarily approved. An approved design may have no implementation. An implemented feature may have failed verification. A passing unit test does not establish production readiness. Use `not_run`, `blocked`, `failed`, `passed` and justified `not_applicable` for individual evidence obligations; never convert missing evidence into a pass.

Approval is tied to the reviewed revision and scope. A material change invalidates affected approvals until reviewed again. Independent approved work may proceed only when its dependency closure excludes blocked requirements and its authorization remains valid.

## 18. Dependency-first design and handoff

Construct a graph whose nodes are exact file contracts or external prerequisites and whose directed edges identify what a consumer requires from a provider. Label edges by compile-time type/import, runtime service, data/schema, build/generation, test or policy dependency. Record feature and target predicates. Analyze cycles in each relevant configuration; a runtime callback cycle is not automatically a compile-time cycle, but requires an explicit lifecycle and termination contract.

Order foundational contracts before dependent implementations. Typical foundations include identity, error, primitive values, configuration, resource policies and capabilities. The actual graph determines the sequence; a serialization contract required by a foundational identity cannot be postponed merely because a generic ordering places serialization later. Public facade contracts may be designed early while their implementation is registered after prerequisites are ready.

For each implementation unit record approved contract revision, prerequisite units, authorized paths, expected integration edits, verification commands and acceptance obligations. A documentation-only handoff records these edits as future work. If a later contract exposes a foundational defect, stop affected work, document impact, amend and review the foundation, and rerun affected verification. The independent-file-first principle prohibits avoidable speculative churn, not necessary corrections.

## 19. Cross-domain semantic and portability obligations

POCO-REAF requires portable expression of computational meaning and compatible realization, not literal infinite resources or execution of an arbitrary machine binary on every target. Designs MUST distinguish source semantics, universal representation, domain representation, target lowering, hardware capability and runtime policy. Identify what is preserved at each transformation and what requires negotiation or rejection.

For example, native AST contracts describe source structure; target topology and calibration belong downstream. Quantum IR describes semantic operations; physical mapping and scheduling algorithms belong to their respective owners. Danga orchestrates compilation and execution through declared interfaces instead of duplicating compiler semantics. These are architectural examples, not assertions that every subsystem is implemented.

A new domain or provider MUST be admitted through a documented extension contract. Avoid closed vendor lists in universal semantics. Unsupported required semantics MUST produce explicit failure rather than silent substitution. Specify semantic equivalence, approximation tolerances, provenance and verification methods wherever lowering or optimization can change observable behavior.

## 20. Resource and safety design obligations

Safe Rust is the default mandatory implementation policy; any exception must follow the governing authorization and safety process. A design cannot grant itself an exception. Dependencies require independent review; a safe public Rust interface alone does not prove that all transitive code is safe.

Separate representational bounds (integer width, protocol fields), physical capacity, negotiated capabilities and operational policy. Document each bound's source, units, enforcement point, failure behavior and compatibility consequences. Do not impose arbitrary language-level maxima on file counts, graph size, qubits, devices or computational domains. Conversely, absence of an architectural maximum MUST NOT imply unbounded allocation, recursion, retries or execution.

Specify resource admission before expensive work, checked arithmetic, cumulative accounting, cancellation propagation, release on all terminal paths and behavior under exhaustion. Define whether partial results are valid, provisional or discarded. Specify transaction/commit boundaries for persistent or externally visible changes. Resource-denied work must not be reported as successful.

For concurrency, identify state owners, synchronization, ordering guarantees, cancellation races and shutdown behavior. For determinism, identify canonical ordering, explicit seeds where relevant, environment inputs and nondeterministic effects. Do not require deterministic physical measurement outcomes; require accurate recording and reproducibility of controllable conditions.

## 21. Integration and compatibility review

For every cross-boundary operation record producer, consumer, authoritative types, version, required capabilities, preconditions, output semantics, errors, ownership transfer, resource charging, cancellation and trust boundary. Define behavior for unsupported versions, unavailable providers, invalid input and partial failures. External effects require explicit authorization; offline or dry-run modes must not silently perform network operations.

Compare proposed public interfaces against existing declarations and consumers. Preserve canonical identities through re-exports rather than duplicate representations. Persistent formats require explicit schema versions, canonical encoding and migration rules; do not equate Rust memory layout or package version with a wire-format contract. Changes to public behavior require a compatibility assessment and authorized migration or deprecation plan. Identify recovery and rollback limitations honestly.

## 22. Acceptance and evidence planning

Acceptance criteria MUST be observable and falsifiable. Avoid criteria such as 'fast', 'secure', 'scalable' or 'production ready' without an identified measurement or proof obligation. Use the following review matrix as a minimum planning aid, extending it to the actual risk and component scope.

| Obligation | Evidence required |
|---|---|
| Ownership | Exact paths, declarations, canonical owner and consumer references |
| Correctness | Valid/invalid cases, boundary conditions, invariant or mathematical checks |
| Integration | Consumer compilation and behavioral tests across relevant configurations |
| Safety | Unsafe-policy review, input validation and dependency review |
| Resources | Exhaustion, overflow, cancellation and cleanup tests |
| Compatibility | Existing consumer and format fixtures, migration tests where relevant |
| Determinism | Repeatability under declared inputs and explicit nondeterminism reporting |
| Portability | Capability/target matrix and unsupported-target rejection |
| Performance | Defined workload, environment, metric and justified threshold where applicable |

Each evidence record identifies the exact baseline, contract revision, command or method, configuration, expected result, actual result and artifact reference. Commands listed in a design are planned checks until actually executed. Compile checks alone do not establish mathematical correctness, security or production readiness. A failed check must retain its failure evidence; do not weaken the requirement merely to obtain a pass.

## 23. Review record and change control

The following human-review record is illustrative and does not establish a new repository schema:

```yaml
assignment: <authorized scope reference>
baseline: <commit>
design_revision: <document digest or revision>
applicable_instructions: []
requirements: []
canonical_owners: []
affected_consumers: []
open_decisions: []
blocked_units: []
acceptance_obligations: []
review_decision: pending
implementation_authorization: not_granted
verification_state: not_run
```

A reviewer MUST be able to trace each decision to evidence. Record disagreement and route it through governance conflict resolution; do not invent an approval. When a baseline changes, compare affected contracts, declarations and consumers, then decide whether re-review is necessary. Preserve historical decision references and distinguish superseded requirements from active requirements. Do not silently rewrite historical approval records.

## 24. Negative acceptance cases

Reject or return a design for correction when any applicable condition holds:

- A planned file has no exact path, owner, contract or acceptance criteria.
- A public signature differs between producer and consumer specifications.
- A dependency cycle is hidden by an unexplained facade or feature flag.
- A proposed canonical type duplicates an existing authoritative identity.
- A resource limit is arbitrary, unexplained or enforced after irreversible effects.
- A safety, persistence, authorization or compatibility decision is left to the implementer without an approved boundary.
- A proposed capability is represented as implemented without repository evidence.
- A documentation-only assignment introduces source, manifest or workflow modifications.
- Approval or verification is asserted without an authorized decision or observed result.

Record the failed obligation, affected units, correction owner and evidence needed to reopen the gate. Do not classify unrelated independent units as blocked without tracing the dependency.

## 25. Final declaration

Engineering design is the authoritative bridge between approved architecture and implementation. The Design section is complete for a particular assignment only when the relevant master, component, subsystem, file, dependency, integration, acceptance and review contracts agree and the authorized reviewer has accepted the exact revision. This document does not itself approve any component, implementation, repository change or production release.
