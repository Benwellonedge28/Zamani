# Zamani — Concurrency

## 1. Document identification

| Property | Value |
|---|---|
| Document | Concurrency |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/concurrency.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Coordinate parallel work without violating invariants.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Define shared state, ordering requirements, ownership, synchronization and cancellation boundaries.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Use safe synchronization and bounded or policy-controlled queues; establish lock order and avoid blocking while holding unrelated locks. Specify worker failure propagation and deterministic reduction where required.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not assume scheduling order or permit unbounded task spawning.

## 9. Verification and acceptance

Test contention, cancellation, worker failures, ordering and deadlock-sensitive paths with appropriate tooling.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Architectural ownership and applicability

Concurrency is an execution property, not an independent authority over language semantics. Each component MUST retain ownership of its state, invariants and public contracts. Runtime task coordination belongs to the applicable runtime authority; compiler pass dependencies belong to the compiler; quantum scheduling and physical resource reservations belong to their respective authorities. A general executor MUST NOT silently replace any of these decisions.

Concurrency (overlapping progress), parallelism (simultaneous execution), asynchronous suspension and distributed execution MUST be distinguished. A component MAY support one without supporting the others. Neither a thread-safe type nor an asynchronous signature proves that an operation is parallelizable, deterministic or distributed-safe.

## 12. Mandatory concurrency contract

Before implementing a concurrent file, record the following in its approved file-level specification. A nonapplicable field requires a reason, not an empty placeholder.

| Contract field | Required decision |
|---|---|
| Ownership | State owner, readers, writers, lifetime and transfer rules |
| Execution | Calling context, executor ownership, blocking and suspension behavior |
| Synchronization | Primitive, protected invariant, lock order and linearization point |
| Admission | Task, queue, memory and external resource budget sources |
| Ordering | Dependency edges, observable ordering and tie-breaking |
| Failure | Worker failure, panic, partial completion and cleanup |
| Cancellation | Observation points, commit boundary and acknowledgement |
| Progress | Fairness assumptions, starvation and deadlock prevention |
| Security | Tenant isolation, authority propagation and diagnostic redaction |
| Verification | Interleavings, fault injection, resource and compatibility evidence |

Public interfaces MUST identify whether calls may overlap, whether an instance may be shared, whether callbacks may reenter, and whether results depend on scheduling. These properties are behavioral compatibility commitments. Changes require review of consumers.

## 13. Safe Rust ownership and synchronization

First-party implementations MUST use Safe Rust under the governing constitution. Prefer immutable shared data, exclusive mutable ownership and message passing when these satisfy the contract. Use shared mutable state only where a documented invariant requires it. Arc provides shared ownership, not automatic synchronization of the enclosed value. Send and Sync bounds MUST reflect actual transfer and sharing requirements; do not impose them on unrelated interfaces merely for convenience.

A mutex or read-write lock MUST protect a named invariant. Acquire the lock before inspecting or modifying that invariant, and release it after restoring a valid state. Do not expose mutable references that outlive the protection. Poisoning or equivalent failure MUST be handled explicitly: recovery requires invariant validation, otherwise report failure. Never blindly clear poisoning or treat a partially updated value as valid.

Atomic operations require a documented memory-ordering argument, including publication, observation and lifetime relationships. Relaxed ordering is suitable only where no additional synchronization is required. Sequential consistency alone does not prove a multi-object invariant. Prefer established safe abstractions over speculative lock-free designs. No unsafe Send or Sync implementation is authorized by this document.

## 14. Deadlock and progress discipline

For every operation acquiring multiple locks, define a consistent acquisition order or a protocol that avoids simultaneous ownership. The review MUST include indirect acquisition through callbacks, logging, destructors and adapters. Do not invoke unknown callbacks, perform blocking I/O, wait for another task, or suspend while holding an unrelated lock. Where a guard must survive suspension, document why progress and cancellation remain safe.

A bounded queue can itself participate in deadlock: a producer holding a resource needed by the consumer MUST NOT wait indefinitely for capacity. Model wait-for relationships among locks, queues, worker slots, resource leases and external services. A timeout is a recovery mechanism, not proof of deadlock freedom. Fairness and starvation guarantees MUST be stated with their assumptions; do not promise scheduling fairness unsupported by the selected executor.

## 15. Admission, backpressure and resource accounting

Concurrency MUST be admitted through explicit caller or deployment policy and available capabilities. Do not spawn a task for every input item without a bound on outstanding work. Distinguish queued, running, suspended and completed-but-unconsumed work; account for memory retained in each state. A worker count is not a complete memory budget.

The admission sequence MUST validate requirements, reserve applicable resources, publish work only after successful reservation, and reconcile reservations on every terminal path. Concurrent reservations MUST be atomic with respect to the protected budget. Checked arithmetic MUST prevent counter wraparound. Nested work MUST consume a delegated budget rather than bypass the parent's limits.

Queue saturation MUST follow an explicit policy: wait with cancellation, reject, or use an approved alternative that preserves semantics. Dropping or coalescing work requires a contract permitting that loss and observable accounting. Queue capacity, worker count and retry budgets MUST be configurable or capability-derived; justified defaults are not universal architectural ceilings. An absent explicit limit does not override physical or security restrictions.

## 16. Task lifecycle and structured completion

Each task-owning component MUST define its lifecycle and terminal outcomes. The following is a conceptual model, not a new canonical enum: submitted, admitted, running, completed, failed, cancelled, or explicitly indeterminate. Queued cancellation and running cancellation have different cleanup obligations. A terminal outcome MUST be published at most once under the owning contract.

A parent operation MUST identify who owns its children and who observes their outcomes. Returning success while required child work remains unobserved is prohibited. Detached work requires explicit authorization, lifetime ownership, resource accounting and a failure-reporting destination. Shutdown MUST stop admission, resolve or cancel outstanding work, release resources, and report work whose outcome cannot be established.

## 17. Cancellation and transactional boundaries

Cancellation MUST be observable at documented safe points. A request to cancel is not proof that execution stopped. Acknowledgement MUST distinguish work not started, work stopped before commitment, and effects already committed or of unknown status. Cancellation MUST NOT discard required cleanup or conceal external effects.

For a state-changing operation, specify its linearization or commit point. Before commitment, failure or cancellation MUST leave the prior valid state intact or return a documented partial result. After commitment, report the committed outcome even if delivery of the response fails. Retrying an indeterminate external operation requires an idempotency or reconciliation contract; do not assume exactly-once delivery.

## 18. Determinism and dependency scheduling

Parallel execution MUST respect semantic dependency edges. Independent tasks MAY execute in any order only when their observable results satisfy the approved equivalence contract. Stable output order MUST be established explicitly, for example by canonical input keys or a specified reduction tree, not by completion order or hash-table iteration.

Floating-point reductions may differ with association order; specify reproducibility requirements, numerical tolerances and reduction strategy. Randomized algorithms MUST define seed ownership and stream derivation independent of incidental worker scheduling when reproducibility is required. Quantum measurements remain probabilistic; deterministic orchestration does not imply deterministic physical outcomes.

For AST construction, the inspected `src/frontend/ast/node/node_id.rs` documents explicit allocator ownership and deterministic allocation for the same allocation sequence. Parallel builders MUST NOT infer global uniqueness from independent allocator origins. Fragment merging requires an approved identity allocation or remapping contract. Preserve canonical identity references during merging.

## 19. Async and blocking integration

An async API MUST specify cancellation safety at suspension points and whether dropping its future abandons, cancels or merely stops observing work. Blocking operations MUST execute in an appropriate context rather than monopolize an asynchronous executor. CPU-intensive work MUST have explicit admission and a scheduling policy appropriate to the workload.

Do not introduce a second runtime or executor dependency solely to satisfy a local implementation preference. The owning component MUST approve executor integration, feature requirements, supported platforms and shutdown semantics. Synchronous adapters MUST avoid nested execution patterns that can block the executor needed to complete their own request.

## 20. Distributed and heterogeneous execution

Local synchronization primitives do not establish cross-process consistency. Distributed operations MUST define message identity, ordering, duplication, loss, partition behavior, timeout and reconciliation semantics. A remote timeout does not prove remote cancellation. Leases MUST have explicit expiry and fencing or equivalent stale-owner protection where required by the consistency contract.

Hardware adapters MUST negotiate queue capacity, execution availability and cancellation capabilities. Logical concurrency MUST NOT be confused with simultaneous physical execution. Quantum operations sharing incompatible physical resources MUST be constrained by the canonical routing, scheduling and hardware contracts. No generic executor may override those constraints. Host, accelerator and remote memory retained by tasks MUST be accounted for according to the owning resource contract.

## 21. Failure isolation and observability

Worker errors MUST propagate through the canonical component result contract. Preserve failure classification and causal context without exposing secrets. A worker panic MUST NOT become a fabricated successful result. Panic containment, where supported, does not guarantee that shared state remains valid; validate invariants or quarantine affected state. Process-aborting failures cannot be promised recoverable.

Record task identity, parent relationship, lifecycle outcome and relevant resource usage where required. Observability MUST respect authorization, privacy and sovereignty; no mandatory external telemetry is introduced. Diagnostic collection itself MUST be budgeted and MUST NOT deadlock the operation it observes.

## 22. Repository integration and implementation order

Repository evidence for this revision: commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, root `AGENTS.md` concurrency requirements, `src/zur/mod.rs` concurrency module declaration and TaskExecutor reachability reference, and `src/frontend/ast/node/node_id.rs` allocator contract. These excerpts establish architectural intent and selected declarations, not verified executor behavior.

Inspect the actual concurrency implementation and nested instructions before implementing a consumer. Determine the dependency graph from source and approved contracts. Prefer foundational identities, errors, policy and cancellation contracts before task models, synchronization protocols, executor interfaces, concrete executors, adapters and composition roots. This ordering is illustrative; actual dependencies govern. Do not invent a module or duplicate a canonical interface merely to follow the sequence.

## 23. Verification matrix

| Case | Required evidence |
|---|---|
| Concurrent mutation | Invariant holds across competing operations; no lost updates |
| Admission race | Concurrent reservations cannot exceed the effective budget |
| Queue saturation | Documented backpressure or rejection; no hidden task loss |
| Lock contention | Acquisition order and progress assumptions verified |
| Cancellation before/after commit | Correct terminal outcome and resource reconciliation |
| Worker failure | Required parent failure propagation and cleanup |
| Shutdown | No unowned work or leaked reservations under supported conditions |
| Deterministic mode | Equivalent inputs and different worker schedules meet the output contract |
| Distributed timeout | Indeterminate effects remain explicit; safe reconciliation |
| Platform compatibility | Supported executor and synchronization features verified |

Use unit and integration tests, controlled synchronization barriers, repeated stress runs and model-based interleaving exploration where justified and available. Avoid sleep-only synchronization in correctness tests. Stress testing alone does not prove absence of races or deadlocks. Record tool versions, commands, configuration, seeds, observed results and untested assumptions. Performance claims require measured workload and resource conditions.

## 24. Acceptance and rejection

Reject uncontrolled task creation, hidden global mutable state, undocumented lock ordering, ignored worker results, silent queue drops, unauthorized executor dependencies, cancellation reported before acknowledgement, and claims of deterministic behavior without evidence. Reject any hardcoded worker or queue ceiling presented as a language or architecture restriction. Reject interfaces whose concurrency guarantees cannot be implemented under their documented resource and security policies.

Completion requires an approved concurrency contract, actual dependency inspection, implementation evidence, applicable tests and explicit unresolved limitations. Documentation completion does not establish source implementation correctness. This standard remains subordinate to the engineering constitution and does not authorize changes to runtime APIs or repository state.
