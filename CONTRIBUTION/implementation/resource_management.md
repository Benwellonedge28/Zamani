# Zamani — Resource Management

## 1. Document identification

| Property | Value |
|---|---|
| Document | Resource Management |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/resource_management.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Account for finite resources without imposing architectural ceilings.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Identify memory, time, storage, network and hardware costs and the authoritative budget owner.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Reserve before expensive work; use checked accounting, release on every exit, propagate budgets to child operations and apply backpressure. Define partial results and cancellation at safe boundaries.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not interpret absent explicit limits as permission to bypass physical or security constraints.

## 9. Verification and acceptance

Test exhaustion, overflow, concurrent reservations, cleanup and cancellation; measure representative workloads.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Resource authority and classification

Resource management is an explicit engineering responsibility, not a property inferred from a successful allocation. Each component MUST identify its resource owner, accounting scope, admission authority and release authority before implementation. A resource identity is not a quantity, and a quantity is not a capability or an entitlement.

| Resource class | Accounting basis | Required boundary |
|---|---|---|
| Memory | Bytes, including owned auxiliary allocations | Before allocation or growth |
| Computation | Defined work units and elapsed time | Before dispatch and at safe checkpoints |
| Quantum | Logical resources, physical leases, shots and execution time separately | Compilation admission and target reservation |
| Storage | Logical and physical bytes, temporary artifacts | Before writing and publication |
| Network | Transferred bytes, requests, concurrent connections | Before authorized external effects |
| Distributed execution | Worker leases, queued work and aggregate consumption | Coordinator and worker admission |
| Diagnostics | Retained records and encoded bytes | Before accumulating or emitting records |

The table defines categories, not mandatory new modules or a universal resource manager API. Existing canonical component contracts take precedence. New resource categories MUST have explicit units and extension semantics. No category may silently account for a different resource.

## 12. Mandatory resource contract

Every resource-consuming file contract MUST specify:

| Field | Required engineering decision |
|---|---|
| Owner | Exact canonical policy and accounting owner |
| Quantity | Type, unit, precision and checked conversion rules |
| Scope | Invocation, tenant, session, process, target or shared pool |
| Estimate | Algorithm, assumptions and whether upper bound or approximation |
| Admission | Applicable policy, authorization and capability prerequisites |
| Reservation | Atomicity, lifetime, ownership transfer and failure semantics |
| Consumption | Measurement points, cumulative charging and reconciliation |
| Release | Success, error, cancellation, panic and worker-loss behavior |
| Exhaustion | Typed outcome, partial-result validity and cleanup |
| Evidence | Boundary tests, concurrency tests and measured resource behavior |

If any required decision is unresolved, the design MUST remain blocked rather than delegating architectural choices to implementation. Pure value types need not own resource acquisition; their callers MUST account for variable-size work at the appropriate boundary.

## 13. Policy, representation and capability

Distinguish semantic cardinality, representation bounds, operational budgets, actual available capacity and authorized entitlement. A program may describe more logical resources than a selected device can execute; lowering and capability negotiation determine feasibility. A policy may admit less work than hardware supports. Neither condition changes source semantics.

An absent application-level ceiling does not guarantee unlimited physical resources. Represent absence explicitly according to the owning contract. Zero MUST retain its documented meaning and MUST NOT silently become unlimited. Where an existing contract uses a maximum integer sentinel, document its exact semantics and conversion constraints; changing it requires compatibility review.

Numerical defaults MUST be justified by deployment policy, discoverable, configurable through authorized interfaces and tested for override behavior. No default may silently become a language-wide capacity restriction. Do not remove protective budgets merely to satisfy the no-hardcoded-limits principle. Untrusted workloads require an appropriate admission policy.

## 14. Admission and reservation lifecycle

The owning subsystem MUST define a state machine equivalent to request, validate, estimate, admit, reserve, execute, reconcile and release. Names are illustrative; use approved existing contracts. Rejected requests MUST NOT acquire unauthorized resources. A reservation MUST be associated with an owner and scope, and its release MUST be idempotent or otherwise protected against duplicate accounting.

For multiple resource dimensions, admission MUST be atomic with respect to competing requests or use a documented rollback protocol. Partial reservations MUST be released if a subsequent dimension fails. Check-then-act races are forbidden. Resource estimates that are not proven upper bounds MUST be labeled and supplemented with incremental charging before additional work.

A reservation transfer MUST preserve the total charge and establish the new owner before the previous owner relinquishes responsibility. Publication of results MUST occur only after required verification and reconciliation. External effects that cannot be rolled back MUST be recorded with explicit outcome uncertainty and recovery obligations.

## 15. Arithmetic and allocation safety

All externally influenced size, stride, product, offset, count and duration calculations MUST use checked operations or a documented mathematically equivalent proof. Conversions to host-sized integers MUST be fallible when the source range exceeds the destination. Overflow MUST be distinguished from policy denial and allocator failure.

For a dense matrix, account for checked rows multiplied by columns multiplied by element size, plus separately owned auxiliary storage. For state-vector simulation, establish representability and budget before computing or allocating exponential state dimensions. Do not impose simulator representation constraints on canonical quantum IR semantics.

Use fallible allocation interfaces where available and required by the failure contract. Account for allocator behavior and container capacity, not merely logical length, where memory guarantees depend on it. Safe Rust does not guarantee recovery from every allocator or process failure; document those limits and isolate workloads where required. Never claim that catching a panic recovers an aborted process.

## 16. Hierarchical and concurrent budgets

Parent budgets MUST constrain aggregate child consumption. A child MUST NOT obtain a fresh independent budget merely by spawning work, retrying, partitioning or invoking another subsystem. Define whether reservation is exclusive, shared or delegated. Concurrent reservations MUST preserve the invariant that committed and outstanding charges do not exceed the authorized budget, subject to explicitly documented measurement uncertainty.

Use synchronization appropriate to the existing ownership model. Do not hold locks across blocking external operations unless the approved contract proves this is necessary and safe. Define lock ordering, cancellation interaction and fairness where relevant. Counter updates MUST not wrap, underflow or silently saturate in a manner that hides exhaustion.

## 17. Streaming, partitioning and scalability

Algorithms SHOULD support incremental processing, sparse representations, bounded queues, spill storage or partitioning when mathematically valid and justified by the workload. Such strategies MUST preserve semantic correctness, ordering requirements, provenance and cumulative accounting. Streaming MUST NOT reset the budget for every chunk. Spill storage MUST be authorized and charged; it is not free memory.

Backpressure MUST propagate to producers. A full queue MUST produce the documented wait, rejection or cancellation behavior rather than silently dropping work. Approximation, sampling and truncation require explicit authorization and result metadata. A resource-limited result MUST NOT be represented as exact or complete.

## 18. Cancellation, failure and recovery

Cancellation MUST stop new admission and propagate to owned child work at documented checkpoints. Cleanup MUST release reservations, temporary storage and leases exactly according to their ownership contracts. Cancellation after an irreversible effect MUST report that effect rather than claiming rollback.

Retries MUST be authorized, account for previous consumption and respect remaining deadlines and budgets. Distributed worker loss MUST distinguish confirmed release from unknown lease state. Reconciliation MUST prevent double charging or premature reuse; lease expiry alone does not prove a remote effect did not occur.

Where partial results are permitted, specify their validity, completeness, provenance and resumability. Otherwise discard or quarantine incomplete artifacts. Use canonical typed failures and preserve causal context without exposing secrets.

## 19. Security and isolation

Admission MUST precede expensive parsing, decompression, recursion, graph expansion and external execution wherever feasible. Enforce cumulative decoded sizes and work rather than trusting declared lengths. Validate untrusted dimensions before allocation. Resource accounting MUST cover failure paths and diagnostic generation to prevent amplification.

Separate tenant and invocation scopes where the deployment requires isolation. A caller MUST NOT increase its own authorized quota by editing an untrusted manifest or requesting a different backend. Resource observations MUST remain local unless external disclosure is explicitly authorized. No mandatory telemetry or remote control mechanism is introduced by this standard.

## 20. Repository evidence and reconciliation

At baseline `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, `src/quantum/ir/core/limits.rs` declares `QuantumIrLimits` with private `usize` count fields and a `u128` schedule-time field. It declares deployment defaults including `DEFAULT_MAX_QUBITS = 4_096` and `DEFAULT_MAX_OPERATIONS = 1_000_000`. These are observed declarations, not proof of enforcement or universal configurability. The module documentation separates logical resource counts, canonical qubit identities and hardware capacity.

Reviewers MUST trace each default through constructors, configuration acquisition, consumer checks and boundary tests before accepting claims of override support. Record any consumer that treats a default as a semantic maximum. Do not change these constants or source files under a documentation-only assignment.

`AGENTS.md` requires Safe Rust and prohibits hidden operational restrictions. `CONTRIBUTION/governance/authority.md` establishes that technical capability does not itself confer authority. Resource admission therefore cannot grant permissions beyond the authorized task. The present evidence is limited to retrieved excerpts; reconcile against the current branch and applicable nested instructions before integration.

## 21. Independent-file-first integration

Derive the implementation sequence from the actual dependency graph. Typically establish units, errors and resource identities before policy values, accounting contracts, reservation lifecycle, enforcement adapters, orchestration and verification. Foundational policy types MUST NOT depend on hardware providers or execution orchestration. Do not create a second resource authority merely to satisfy a directory template.

Each consumer MUST document the resource owner it imports, admission point, charge and release points, error translation and cancellation boundary. Composition roots expose canonical contracts rather than implementing accounting. Cross-component transfers require an explicit integration contract and tests proving that no charge is lost or duplicated.

## 22. Verification and acceptance matrix

| Case | Required observable outcome |
|---|---|
| Zero, exact budget, one beyond | Correct documented admission or typed denial |
| Arithmetic overflow | No wrapped allocation or state publication |
| Concurrent admission | Aggregate reservations remain within policy |
| Multi-resource failure | Earlier reservations released or explicitly reconciled |
| Nested work and retries | Cumulative budget preserved |
| Cancellation and worker loss | Correct cleanup or explicit uncertain lease state |
| Streaming and spill | Aggregate consumption charged; no silent truncation |
| Unsupported target | Capability failure distinct from resource denial |
| Default override | Authorized alternative policy honored throughout consumers |
| Malformed input | Bounded processing and safe diagnostic behavior |
| Compatibility | Existing policy encoding and migration verified |

Record exact commands, revision, feature selection, workload, measurement method and actual outcomes. Test debug and release behavior where arithmetic or optimization affects guarantees. Use deterministic synchronization in concurrency tests rather than relying solely on sleeps. Benchmark claims require measured evidence; skipped checks remain unresolved.

## 23. Mandatory rejection conditions

Reject implementations that introduce arbitrary architectural ceilings, unchecked arithmetic, unaccounted child work, silent resource exhaustion, duplicate ownership, unauthorized external effects, leaked reservations, hidden retries or fabricated completion. Reject resource policies that cannot distinguish representation failure from operational denial. Reject claims of unlimited capacity or complete recovery without supporting evidence.

## 24. Completion declaration

Acceptance requires an approved resource contract, actual dependency and consumer inspection, traceable verification, documented failure and cancellation behavior, and explicit unresolved limitations. Resource management MUST preserve Safe Rust, canonical ownership, sovereignty, portability and POCO-REAF. This proposed contribution standard does not authorize source changes or establish a new persistent schema.
