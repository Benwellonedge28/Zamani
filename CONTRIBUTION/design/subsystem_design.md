# Zamani — Subsystem Design

## 1. Document identification

| Property | Value |
|---|---|
| Document | Subsystem Design |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/design/subsystem_design.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/design/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Decompose a component into coherent internal responsibilities without introducing competing authorities.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve owner instructions, root and nested AGENTS.md, approved decisions, component specifications, file contracts and compatibility obligations in their established hierarchy. Follow governance conflict resolution. This specification does not authorize implementation or repository changes.

---

## 5. Boundary selection

Identify cohesive behavior and reasons for separation, such as distinct invariants or resource ownership. Document parent contract and distinguish internal services from externally visible components.

---

## 6. State and data

Specify authoritative state, lifecycle, transitions, ownership, borrowing and synchronization. Identify transaction or checkpoint boundaries and behavior on cancellation or partial failure.

---

## 7. Internal interfaces

Define input and output types, preconditions, postconditions and errors. Reuse parent canonical identities. Adapters translate at boundaries and must not create competing semantic models.

---

## 8. Decomposition

Provide exact planned file paths, dependency edges and verification obligations. Keep private details private; public exports require parent approval and compatibility assessment.

---

## 9. Integration

Verify subsystem behavior in isolation and through parent entry points. Test failures at each boundary and ensure resource accounting is not duplicated or omitted.

## 10. Integration and evidence

Record the pinned repository revision, applicable instructions, affected contracts, review decisions and verification results. Preserve POCO-REAF, Safe Rust and configurable or negotiated resource budgets. Report unavailable evidence explicitly.

## 11. Prohibited practices

- Inventing repository state or claiming unexecuted verification.
- Introducing arbitrary architectural ceilings or unauthorized source changes.
- Treating planned capabilities as implemented or bypassing approved boundaries.

## 12. Acceptance and maintenance

The responsible reviewer MUST confirm every applicable requirement above against the relevant contract and evidence. Record failures and blockers before dependent work. Maintain this specification through authorized amendments and assess affected consumers whenever it changes.

---

## 13. Repository evidence and authority resolution

Before proposing a subsystem, inspect its parent composition root, applicable nested instructions, existing design records, consumers, tests, manifests and feature declarations. Record the inspected commit and exact paths. Distinguish a declaration, a documented intention, a compiled implementation and a verified behavior. None is evidence of the others by itself.

At reference commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, `src/quantum/mod.rs` documents separate ownership for IR, algorithms, routing, scheduling, hardware and resilience. `src/quantum/ir/mod.rs` documents the semantic WHAT boundary and prohibits downstream implementation dependencies. Root `AGENTS.md` sections 15–20 establish dependency-first development, file contracts, design completeness, documentation-only scope and resource policy. These are reference observations, not a claim that every declared subsystem compiles or is implemented. Reinspect the current revision before applying them.

A subsystem specification MUST identify its parent authority and the approved requirements delegated to it. If a proposed responsibility already belongs to another owner, use that owner's interface or seek an architectural decision; do not duplicate it. An unresolved conflict blocks the affected implementation.

## 14. Admission and decomposition decision

The designer MUST provide a responsibility statement, consumers, input and output boundaries, invariants, reasons for separation and alternatives considered. A subsystem is justified by cohesive behavior, independently testable invariants, distinct lifecycle or resource ownership, or a meaningful integration boundary. Directory depth, anticipated file count and fashion are not sufficient reasons.

| Decision | Required evidence |
|---|---|
| Retain within existing module | Same ownership and lifecycle; no conflicting invariants |
| Introduce internal subsystem | Distinct cohesive responsibility and explicit parent contract |
| Introduce public subsystem | Identified external consumers and compatibility commitment |
| Extract crate | Approved independent build, reuse or isolation requirement |
| Replace existing subsystem | Migration plan, compatibility assessment and authorization |

Record rejected alternatives and their tradeoffs. Do not create speculative folders or duplicate existing types merely to match a reference tree.

## 15. Mandatory subsystem design package

Every significant subsystem MUST have the following information, either directly or through exact references to approved parent contracts. Inherited requirements MUST identify the relevant version and section. An omitted requirement MUST be marked inapplicable with a reason, not silently ignored.

| Design view | Required content |
|---|---|
| Responsibility | Purpose, non-goals, parent obligations, consumers |
| Structure | Exact recursive directory and file inventory, existing versus planned |
| Semantics | Data model, canonical identities, invariants, units, algorithms |
| Interfaces | Signatures, visibility, ownership, errors, compatibility |
| Execution | State transitions, effects, concurrency, cancellation |
| Resources | Accounting, reservations, limits, exhaustion and cleanup |
| Security | Trust boundaries, authorization, validation, dependency risks |
| Integration | Producer-consumer contracts, adapters, orchestration, version negotiation |
| Verification | Requirement-to-test mapping, negative cases, performance evidence |
| Delivery | Dependency order, migration, acceptance gates, unresolved decisions |

A subsystem document is not a substitute for the individual file contracts required by AGENTS.md section 16. Each nontrivial planned file MUST have an approved contract before implementation.

## 16. Ownership and state authority

For every mutable or persistent state record, identify the authoritative writer, permitted readers, identity scope, lifetime, synchronization method, version and recovery behavior. Distinguish authoritative state from derived views, caches, snapshots and observations. A cache MUST NOT silently become a source of truth.

Specify every legal state transition with its triggering event, preconditions, effects, resulting state and failure outcome. Specify illegal transitions and their typed errors. For operations with externally visible effects, identify the commit point and what cancellation means before, during and after that point. Never promise rollback of an irreversible effect; describe reconciliation or compensation instead.

State shared across subsystems MUST be accessed through approved interfaces. A consumer MUST NOT mutate another owner's internal state by exposing fields, bypassing validation or copying an authoritative model. Borrowed views must specify lifetime and snapshot consistency. Persistent records must specify recovery after interruption and handling of incompatible versions.

## 17. Interface and semantic contracts

For each boundary record producer, consumer, canonical type paths, exact signatures, ownership and borrowing, units, validation responsibilities, preconditions, postconditions, error variants, effects, determinism and compatibility. Define whether an output is complete, partial, estimated, provisional or verified. Consumers MUST NOT interpret these categories interchangeably.

An adapter may translate representations, but MUST document information loss and reject unsupported required semantics. It MUST NOT silently substitute a different operation or capability. Use explicit capability negotiation before selecting an implementation. Unknown capability is not equivalent to supported capability.

For mathematical or computational transformations specify the equivalence relation, assumptions, numerical tolerance where relevant, and verification method. A performance improvement is not permission to alter semantics. A subsystem must not expose vendor-specific representations through a domain-neutral contract without an approved extension boundary.

## 18. Dependency graph and implementation order

Maintain a directed graph whose edge A -> B means A requires B. Record source imports, trait contracts, generated dependencies, feature predicates and external dependencies separately from runtime dataflow. The graph MUST be acyclic at the approved implementation-layer boundary; runtime feedback does not authorize cyclic source dependencies. Where mutually related definitions cannot be ordered, redesign their shared contract or document an approved cohesive implementation unit.

Topologically order foundational files before consumers. Verify the actual dependency graph rather than applying a fixed sequence blindly. Identity, errors, value objects, configuration and capability contracts normally precede algorithms and orchestration. Composition roots and public facades follow the definitions they expose. A change to a foundational contract requires downstream impact analysis, not repeated speculative rewriting.

For each file record required predecessor contracts, integration location, expected consumer and verification gate. An unavailable prerequisite blocks only the affected dependency closure; unrelated approved work may proceed independently.

## 19. Resource and concurrency design

Every resource-intensive subsystem MUST specify the resource owner, units, accounting scope, acquisition and release rules, cancellation checkpoints and exhaustion behavior. Derive budgets from configuration, capabilities, policy, available resources and representation constraints. Do not impose universal limits on program size, qubits, tasks, workers or extensions. Equally, an unspecified budget MUST NOT be interpreted as permission to allocate indefinitely.

Account for temporary allocations, queues, retained state, retries, parallel tasks and external effects. A parent reservation may be subdivided into child reservations; define whether accounting is inclusive or exclusive so that resources are neither counted twice nor omitted. Failed or cancelled work must release reservations or explicitly transfer ownership to recovery.

Document synchronization, lock ordering, backpressure, task ownership, fairness requirements, deterministic ordering where required, and shutdown behavior. Avoid holding locks across external calls unless the design proves the necessity and safety. Test resource exhaustion and cancellation at each meaningful transition. Fixed protocol and representation bounds require justification; they are not arbitrary operational ceilings.

## 20. Failure, recovery and observability

Classify invalid input, unsupported capability, policy denial, exhaustion, cancellation, transient dependency failure, permanent failure, inconsistent state and verification failure. Specify the actual owning error type and mapping at each boundary. Preserve causal context without exposing secrets. A retry policy MUST state eligibility, budget, idempotency and reconciliation behavior; no unconditional retry loops.

Define whether partial output may be retained, resumed, discarded or exposed as explicitly partial. Never report incomplete work as success. Recovery must restore documented invariants or report an unrecoverable state. Checkpoint contracts must specify schema, consistency boundary, required resources and compatibility checks.

Diagnostics and observations must identify the relevant operation and provenance, distinguish measured values from estimates, and respect privacy and authorization. External telemetry is not implicitly authorized by a diagnostic requirement. Observability must not become a competing control authority.

## 21. Quantum boundary example

The following matrix interprets the documented architecture in the inspected quantum composition roots. It is an ownership example, not evidence that every implementation exists or passes tests.

| Responsibility | Documented owner | Prohibited substitution |
|---|---|---|
| Quantum semantic meaning | `quantum::ir` | Hardware provider defining language semantics |
| Physical mapping | `quantum::routing` | IR selecting physical qubits |
| Physical operation timing | `quantum::scheduling` | IR executing a scheduling algorithm |
| Noise characterization | ZQN | Noise model replacing canonical IR |
| Execution integration | `quantum::hardware` | Algorithm module holding provider credentials |
| Recovery orchestration | `quantum::resilience` | Recovery module duplicating routing or scheduling |

Semantic timing representations inside IR are distinct from physical scheduling decisions. Recovery may request a new mapping or schedule through approved contracts; it must not own those algorithms. The feedback loop is a runtime interaction, not justification for a reverse dependency into the semantic IR. Verify actual paths, declarations and interfaces before implementing any example.

## 22. Integration and verification matrix

| Scenario | Required evidence |
|---|---|
| Valid input | Expected result and preserved invariants |
| Invalid input | Typed rejection before unauthorized effects |
| Unsupported capability | Explicit failure or approved equivalent realization |
| Resource exhaustion | Correct accounting, cleanup and truthful status |
| Cancellation | Defined state and no orphaned owned work |
| Concurrent access | Race-free ownership and documented ordering |
| Dependency failure | Causal error and bounded recovery |
| Version mismatch | Negotiation, migration or explicit rejection |
| Parent integration | End-to-end behavior through approved entry point |
| Semantic transformation | Equivalence evidence under stated assumptions |

Tests MUST trace to requirements and identify fixtures, expected outcomes and relevant configuration. Test isolation does not replace parent integration. Where applicable, verify default and supported feature combinations, public API reachability, negative compilation cases, serialization round trips and deterministic replay. Use actual manifest and toolchain evidence to select commands. Record commands, revision, environment, exit status and failures; do not claim execution from a proposed test plan.

## 23. Review record and implementation handoff

The following is a human-review record template, not a repository-defined machine schema:

```yaml
subsystem: <approved identifier>
parent: <canonical owner>
repository_revision: <commit>
applicable_instructions: []
requirements: []
file_contracts: []
canonical_types: []
allowed_dependencies: []
forbidden_dependencies: []
resource_policy: <reference>
state_model: <reference>
integration_contracts: []
verification_plan: []
open_decisions: []
review_status: proposed
```

Each entry must resolve to evidence or an explicitly tracked blocker. The reviewer MUST confirm that the parent and consumer contracts agree, all necessary files have sufficient specifications, and implementation order follows dependencies. An unresolved decision affecting behavior, safety, compatibility or integration blocks the affected implementation. Approval of a design is not approval to modify source files under a documentation-only assignment.

## 24. Acceptance and rejection gates

Reject the design if any of the following applies: competing semantic authority; undocumented state mutation; unspecified failure or cancellation semantics; arbitrary operational ceiling; unbounded resource consumption; unapproved dependency cycle; missing file contract; ambiguous producer-consumer interface; unsupported capability presented as implemented; unapproved unsafe code; missing migration for a breaking change; or acceptance criteria that cannot be objectively evaluated.

A design may be ready for implementation only when all applicable requirements are satisfied, required approvals are recorded and no blocking decision remains. Implementation completion requires separate executed verification. Production readiness requires integration, security, resource and compatibility evidence appropriate to the intended deployment. Do not collapse these distinct states into a single completion label.

## 25. Final declaration

Subsystems exist to make Zamani's responsibilities clearer, not to multiply authorities. Every subsystem MUST preserve its parent's semantics, expose only approved interfaces, use Safe Rust under the governing policy, respect negotiated resources and support future compatible realizations. POCO-REAF is an architectural objective subject to actual capabilities and verified semantic compatibility, not a promise of physically unlimited computation. Maintain this document through authorized amendments and reassess affected consumers whenever a contract changes.
