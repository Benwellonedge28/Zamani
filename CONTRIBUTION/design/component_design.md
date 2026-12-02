# Zamani — Component Design

## 1. Document identification

| Property | Value |
|---|---|
| Document | Component Design |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/design/component_design.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/design/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Specify a cohesive component that can be implemented without unresolved architectural choices.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve owner instructions, root and nested AGENTS.md, approved decisions, component specifications, file contracts and compatibility obligations in their established hierarchy. Follow governance conflict resolution. This specification does not authorize implementation or repository changes.

---

## 5. Ownership

Identify exact path, owning layer, purpose, non-goals, upstream producers and downstream consumers. Resolve overlaps with existing components before creating new modules.

---

## 6. Inventory

Provide complete nested directory and file inventory, each file’s responsibility, status and contract reference. Include module declarations, exports, tests, benchmarks and adapters where justified; do not create directories merely to match an illustrative tree.

---

## 7. Behavior

Specify types, algorithms, interfaces, configuration precedence, error taxonomy, state transitions, resource accounting, cancellation, concurrency and persistence. Define unsupported behavior and failure atomicity.

---

## 8. Verification

Map invariants to tests or proofs; define representative workloads and measurement methodology. Establish compatibility and migration checks for existing consumers.

---

## 9. Handoff

Supply dependency graph, independent-file-first order, integration contracts and acceptance evidence. Unresolved decisions must have owners and block affected implementation.

## 10. Integration and evidence

Record the pinned repository revision, applicable instructions, affected contracts, review decisions and verification results. Preserve POCO-REAF, Safe Rust and configurable or negotiated resource budgets. Report unavailable evidence explicitly.

## 11. Prohibited practices

- Inventing repository state or claiming unexecuted verification.
- Introducing arbitrary architectural ceilings or unauthorized source changes.
- Treating planned capabilities as implemented or bypassing approved boundaries.

## 12. Acceptance and maintenance

The responsible reviewer MUST confirm every applicable requirement above against the relevant contract and evidence. Record failures and blockers before dependent work. Maintain this specification through authorized amendments and assess affected consumers whenever it changes.

---

## 13. Repository baseline and design authority

This extension is a proposed procedure, not an approval of any component implementation. Its reference baseline is commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. Relevant inspected excerpts include root `AGENTS.md` sections 8–12, `src/quantum/mod.rs`, and `crates/danga/docs/DANGA-MASTER-DESIGN.md`. The quantum root documents semantic ownership by IR and separate optimization, routing, scheduling, hardware and resilience responsibilities. Danga's master design is explicitly proposed; its workspace membership and interfaces must not be inferred to exist. Reinspect the actual baseline for each assignment.

Before drafting, record the authorized scope, commit, applicable nested instructions, existing component entry points, manifests, public exports, consumers, tests, design decisions and unresolved conflicts. Resolve logical module paths through declarations rather than guessing physical paths. Mark unread evidence as unavailable. A conflicting instruction or missing authoritative interface blocks the affected design decision; it does not authorize invention.

## 14. Component admission and boundary decision

The designer MUST identify the problem, observable outcome, owning layer, existing alternatives, and reason a new component or decomposition is necessary. Compare extending the current owner, extracting a reusable contract, introducing an adapter, and creating a separate component. Document rejected alternatives and their costs. A new crate requires a separate justification for compilation, isolation, distribution or reuse; a directory alone does not establish an independent crate.

For each responsibility identify exactly one authoritative owner. Consumers may hold derived views, caches or references but MUST NOT independently redefine canonical meaning. A component boundary MUST specify inputs, outputs, effects, trust assumptions, ownership transfer and failure propagation. Distinguish compile-time dependencies from runtime messages and feedback loops. A feedback loop is not permission for circular crate dependencies.

| Boundary question | Required decision |
|---|---|
| Who defines meaning? | Canonical semantic owner and invariant |
| Who chooses realization? | Planner or target-specific owner |
| Who performs effects? | Authorized execution boundary |
| Who observes outcomes? | Observation contract and provenance |
| Who decides recovery? | Policy owner and bounded recovery contract |
| Who verifies acceptance? | Verification owner and evidence requirements |

## 15. Required design package

A component design MUST include the following artifacts, either as cohesive sections or linked versioned documents. Splitting documents is justified by ownership and maintainability, not arbitrary page counts.

| Artifact | Required content | Rejection condition |
|---|---|---|
| Scope | Objectives, non-goals, supported and unsupported behavior | Unowned responsibility |
| Architecture | Context, logical decomposition, data and control flows | Contradictory boundaries |
| Inventory | Exact nested paths, roles, status, contract references | Missing planned file |
| Interfaces | Signatures, types, effects, ownership, compatibility | Consumer must invent contract |
| Behavior | Algorithms, state transitions, invariants and failure paths | Undefined observable result |
| Resources | Units, budgets, admission, release, cancellation | Hidden ceiling or unbounded allocation |
| Security | Trust boundaries, threats, authorization, privacy | Uncontrolled external effect |
| Verification | Requirement-to-test mapping, oracles, acceptance evidence | Unmeasurable requirement |
| Delivery | Dependency order, integration checkpoints, migration | Missing prerequisite |

Every artifact MUST identify its revision, authority and relationship to the parent design. Status must distinguish proposed, approved, implemented, verified, deprecated and unsupported. Approval of a design does not imply successful implementation.

## 16. Recursive decomposition and inventory procedure

Start from observable responsibilities, partition by cohesive ownership, then recursively decompose only where independent contracts justify it. For each directory identify its composition root, permitted children, public surface, and prohibited responsibilities. For each file record its exact repository-relative path, canonical symbols, primary responsibility, prerequisites, consumers, feature predicates, verification owner, implementation status and specification reference. Include tests, fixtures, schemas, generated artifacts and integration entry points when required. Record generation inputs and reproducibility rules separately from generated outputs.

Use the root AGENTS reference structure as guidance, not a compulsory template. A small component may need only a few files; a complex component may need nested subsystems. Do not add empty `core`, `api`, `utils` or `tests` directories to satisfy a visual pattern. A planned path must be distinguished from an observed path. Compare the inventory against the pinned tree and resolve collisions, case sensitivity, ignored files, duplicate module declarations and orphaned source files.

## 17. Canonical model and interface closure

For each type specify its owner, representation, valid states, constructors, equality, ordering, hashing, lifetime, units, conversions and serialization obligations where applicable. Identity scope must be explicit: local graph, invocation, persistent artifact or external provider. Never infer interchangeability from equal integer representations. Public aliases must preserve the same type identity.

For each callable interface provide exact proposed Rust signatures, generic bounds, ownership and borrowing rules, preconditions, postconditions, error variants, side effects, cancellation points, resource charges, thread-safety and compatibility obligations. For each trait specify implementor obligations and whether external implementations are supported. Document object safety or static dispatch requirements where relevant. Do not promise `Send`, `Sync`, determinism or constant-time behavior without a supporting contract.

Resolve interface dependencies with both producer and consumer specifications before implementation. A placeholder type name or unspecified return value is not a closed contract. If an interface cannot yet be settled, record the decision and block dependent files.

## 18. Behavior and algorithm specifications

Every nontrivial algorithm MUST define its mathematical or operational problem, admissible input, output semantics, correctness invariant, termination conditions, complexity in relevant dimensions, tie-breaking and failure behavior. Distinguish exact, approximate, heuristic and probabilistic results. Approximation contracts must state the error measure, assumptions and confidence or bound where applicable. A resource-limited result must not be labeled exact unless the proof obligation is satisfied.

Stateful components MUST define initial state, legal transitions, triggering events, guards, effects, terminal states and recovery behavior. Specify the linearization or commit boundary for concurrent state changes. Invalid transitions return typed errors without silently publishing inconsistent state. For external effects distinguish not started, in progress, committed, failed and outcome unknown; retries must account for idempotency and reconciliation. Pure components may explicitly mark state transitions and external effects not applicable with justification.

## 19. Dependency graph and independent-file-first handoff

Construct a directed graph with file contracts as vertices and typed prerequisite edges. Separate required compile dependencies, schema dependencies, runtime ports, test dependencies and optional feature edges. Validate every edge against the owning layer and applicable configuration. Detect strongly connected groups; resolve forbidden crate cycles through approved interfaces or decomposition rather than hiding them behind globals. Legitimate mutually recursive types require explicit representation and integration design.

Produce a deterministic topological order for the acyclic prerequisite graph, using stable path ordering only as a tie-breaker. For each file identify the completed prerequisites, implementation contract, integration action and verification gate. Design all affected consumer contracts before implementing foundations. Register modules at authorized checkpoints so partial work remains honestly classified; do not claim an unregistered file is integrated. Necessary foundational corrections require impact assessment, not a blanket prohibition on fixing defects.

## 20. Resource, capability and failure architecture

The component MUST distinguish semantic validity, representation bounds, target capability, available capacity and invocation policy. A valid program may exceed current resources without becoming semantically invalid. Representational overflow must be checked and reported, not silently truncated. Operational budgets must be caller-configurable, negotiated or inherited from explicit policy. Absence of a configured limit does not authorize unlimited allocation.

For each resource identify unit, accounting owner, admission point, reservation lifetime, cumulative charging, release behavior and denial error. Include memory, work, storage, concurrency, external requests and domain-specific resources where relevant. Specify streaming or partitioning when justified; preserve semantics and deterministic ordering across partitions. Propagate cancellation to child operations and define cleanup, partial-result validity and commit behavior. Do not reset a cumulative budget at recursive boundaries. Timeouts, retries and fallback policies must be explicit and must not weaken safety or trust requirements.

## 21. Security, portability and persistence

Map untrusted inputs, trust boundaries, credentials, external effects and data retention. Define validation before allocation or publication, authorization before effects, redaction in diagnostics and safe failure behavior. First-party implementation follows Safe Rust policy; any exception requires separate owner approval and audit. Safe Rust does not prove algorithmic correctness or security. Dependency review must include transitive risks and platform requirements.

POCO-REAF requires semantic portability, not universal binary compatibility. Specify required capabilities independently of vendor and machine size. Target adapters translate supported semantics or report unsupported requirements; they must not silently weaken meaning. For persisted records define schema identity, version, canonical encoding, unknown-field policy, integrity checks and migration. Do not persist Rust memory layout or unstable hash output as a portable contract. Offline behavior, network effects and trust freshness must be explicit where applicable.

## 22. Integration contract matrix

For each boundary maintain a producer-consumer record with contract revision, canonical type paths, transport or invocation mechanism, validation owner, capability negotiation, error mapping, resource ownership, cancellation propagation and compatibility tests. A consumer must not depend on a producer's private implementation. An adapter must preserve meaning and identify unsupported semantics.

Repository-grounded examples (architectural descriptions, not implementation certification):

| Boundary | Design obligation |
|---|---|
| Quantum IR to routing | Preserve logical identity and semantic meaning; mapping belongs to routing |
| Routing to scheduling | Define mapping and resource prerequisites; timing belongs to scheduling |
| Hardware observations to resilience | Define observation provenance, confidence and policy-controlled recovery |
| Danga to compiler | Use a versioned integration contract; do not duplicate compiler semantics |

Resolve concrete signatures against the actual component contracts before approval. These examples do not authorize changes to the listed modules.

## 23. Verification design and objective acceptance

Each requirement MUST map to an observable acceptance predicate, test or proof method, fixture provenance, execution configuration and evidence location. Specify the oracle independently of the implementation where practical. For mathematical algorithms include known cases, invariant/property checks, boundary conditions and independent reference comparisons. For stateful systems include invalid transitions, cancellation, resource denial, concurrent contention and recovery. For serialization include deterministic round trips, malformed inputs and supported migration cases. For public interfaces include downstream compilation and compatibility checks.

| Scenario | Required outcome |
|---|---|
| Unsupported capability | Explicit unsupported result; no silent semantic substitution |
| Resource denial | Typed failure and released reservations; no false success |
| Cancellation before commit | Defined cleanup and no unauthorized publication |
| Duplicate canonical identity | Rejected design or explicit alias to same owner |
| Missing prerequisite | Affected implementation remains blocked |
| Existing consumer | Preserved contract or approved migration |
| Untrusted input | Validation and policy enforcement before effects |

Performance targets must specify workload, environment, measurement method and rationale; do not invent universal latency or throughput thresholds. Record tests not run as not run. A successful build alone does not establish correctness, security or production readiness.

## 24. Design review, decision closure and change control

Review in dependency order: authority and scope; ownership; inventory; models and interfaces; behavior; resources and security; integration; verification; implementation order. Each unresolved issue must identify the affected contract, decision owner, alternatives, impact, and blocking status. A nonblocking deferral is permitted only when the current supported scope is explicit and no dependent implementation must guess its outcome.

The review record MUST include baseline commit, document revisions, inspected evidence, authorized scope, requirement identifiers, decisions, exceptions, affected consumers, verification plan and reviewer disposition. This is a human-review record specification, not an approved serialized schema. Changes after approval require a diff, compatibility assessment, updated dependent contracts and renewed review proportionate to impact. Never rewrite history to conceal an earlier decision or claim a proposed interface was implemented.

## 25. Final readiness gate

A component is design-ready only when all applicable requirements are satisfied and the responsible authority approves the scoped design. Every planned nontrivial file has a closed implementation contract, every prerequisite is identified, every boundary has an owner, and every acceptance criterion has a verification method. No unresolved blocking decision may be delegated to an implementer. Implementation-ready additionally requires the relevant prerequisites and authorization. Integrated and production-ready are separate states requiring actual execution evidence.

Reviewers MUST reject a design that contains duplicate canonical definitions, speculative repository paths presented as fact, arbitrary architectural ceilings, undefined failure behavior, missing consumer contracts, unauthorized effects, or untestable success claims. Cross-reference `master_design.md`, `subsystem_design.md`, `file_level_contracts.md`, `dependency_graphs.md`, `implementation_order.md`, `integration_contracts.md`, `acceptance_criteria.md` and `design_review.md` for detailed procedures. Where those documents are still proposed, record that status and resolve conflicts under governance before adoption.

This specification governs component design; it does not itself authorize source changes, approve exceptions, or certify any existing component.
