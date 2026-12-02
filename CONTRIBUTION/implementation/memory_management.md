# Zamani — Memory Management

## 1. Document identification

| Property | Value |
|---|---|
| Document | Memory Management |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/memory_management.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Maintain sound ownership and resource-aware allocation.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Identify allocation lifetimes, peak working sets, sharing and sensitive buffers.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Prefer borrowing and streaming where suitable; account for allocation growth, use fallible reservation where supported and bound queues by policy. Define ownership transfer and cleanup; avoid unnecessary cloning.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not claim all allocation failures are recoverable where allocator behavior does not guarantee it.

## 9. Verification and acceptance

Measure peak memory, test allocation budget rejection, cleanup and large inputs.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Architectural authority and terminology

Memory management is an implementation responsibility, not a new computational semantic authority. Each owning component MUST define the lifetime and representation of its objects. The runtime coordinates execution resources; the hardware abstraction and backend owners describe target memory capabilities. Neither a compiler memory budget nor host pointer width may redefine the source language or canonical IR.

| Concept | Required interpretation |
|---|---|
| Logical size | Semantic cardinality, independent of physical storage |
| Allocated capacity | Storage reserved by a container or allocator |
| Live memory | Storage retained by reachable objects or outstanding leases |
| Peak working set | Maximum simultaneously retained storage within a declared measurement boundary |
| Reservation | Accounted permission to consume resources, not proof that allocation will succeed |
| Device memory | Storage governed by a target-specific capability and access contract |
| Exhaustion | Explicit inability to satisfy a representation, policy or allocation requirement |

These terms MUST NOT be conflated. Resident process memory, allocator capacity and logical payload bytes are different measurements. A report MUST identify which it measures.

## 12. Mandatory file-level memory contract

Before implementation, each resource-consuming file MUST record the following information in its approved file specification. This table is a review instrument, not a new persistent schema.

| Field | Required evidence |
|---|---|
| Owner and consumers | Exact paths and canonical interfaces |
| Allocation sites | Constructors, growth, copies, decoding, temporary workspaces |
| Lifetime | Creation, transfer, last use, cleanup and retained references |
| Size model | Units, checked formula, alignment and representation constraints |
| Budget | Policy source, reservation owner and release responsibility |
| Sharing | Borrowing, exclusive mutation, synchronization and cycle prevention |
| Failure | Typed outcomes and state guarantees for each fallible stage |
| Cancellation | Safe interruption points and cleanup obligations |
| Sensitive data | Classification, exposure boundaries and disposal guarantees |
| Target storage | Capability, transfer and synchronization requirements |
| Verification | Boundary cases, peak measurement method and regression criteria |

A field may be marked not applicable only with a reason. An unresolved allocation or ownership decision blocks implementation admission. Pure value types need not acquire a resource manager merely to satisfy this register.

## 13. Ownership, borrowing and lifetime discipline

First-party code MUST use Safe Rust under AGENTS.md. Prefer owned values for independent lifetimes, borrowed references for scoped access and exclusive mutable references for mutation. Shared ownership is justified only when multiple consumers genuinely retain a value. A clone MUST be classified as a cheap handle clone or a payload copy; the latter requires accounting when material.

A borrowed value MUST NOT outlive its owner. An asynchronous operation retaining data beyond the call MUST own that data or hold a documented lease. A view into a mutable buffer MUST NOT remain usable after invalidating mutation. Stable semantic identifiers MUST NOT be replaced with addresses or container offsets.

Reference-counted graphs MUST document how cycles are prevented or broken. Weak references may represent non-owning links, with explicit handling when the target has expired. Interior mutability MUST have a justified synchronization or single-thread ownership model. Do not use leaked allocations, forgotten guards or artificial static lifetimes as ordinary lifetime-management mechanisms.

## 14. Size calculation and admission

Every variable-sized allocation influenced by input MUST be evaluated before allocation where practicable. Determine element count, element representation size, auxiliary structures, capacity growth and simultaneous temporary storage. Use checked multiplication and addition; checked conversion is required when moving between semantic cardinality and host indexing types.

For example, a dense matrix with r rows and c columns requires a checked product r*c before multiplying by the element size. That payload estimate does not include row metadata, allocator overhead, alignment or temporary copies. The owning contract MUST state whether those costs are measured, conservatively estimated or outside the accounting boundary.

The admission sequence SHALL be:

1. Validate shape, cardinality and input provenance.
2. Calculate representable demand using checked arithmetic.
3. Resolve the applicable policy and available capability.
4. Reserve the required budget without racing competing consumers.
5. Attempt allocation using fallible reservation where the chosen API supports it.
6. Initialize and validate the object before publication.
7. Reconcile actual accounted capacity and release unused reservation.
8. On failure, release provisional reservations and preserve the documented prior state.

A successful reservation is not a guarantee of physical allocation. Do not claim universal recoverability from out-of-memory conditions: Rust allocation APIs, dependencies and operating systems may abort or terminate a process. Where recoverability is mandatory, the design MUST identify supported fallible APIs and any necessary process isolation.

## 15. Accounting and policy composition

Memory budgets MUST originate in explicit configuration, authorized deployment policy or negotiated capabilities. Defaults require justification and an authorized override path. No override may bypass an enclosing security boundary. Absence of a local limit does not remove parent budgets, address-space limits or physical constraints.

A hierarchical reservation MUST be charged consistently to its owning scope and ancestors without double-counting the same payload in a single aggregate. Shared immutable buffers require a documented charging rule; a consumer retaining a shared buffer must not be treated as free when its retention prevents reclamation. Capacity retained after clear or truncation remains accounted until actually released or transferred.

Concurrent admission MUST prevent check-then-allocate races. The reservation protocol MUST specify synchronization, rollback, ownership transfer and reconciliation. Cleanup SHOULD use scoped ownership or guards where appropriate; fallible external cleanup needs an explicit result path because Drop cannot return an error. Accounting underflow, overflow and duplicate release MUST be detected rather than silently saturated.

## 16. Representation and scalability

Select representations based on semantic requirements, expected workloads and measured resource behavior. Dense storage is acceptable where justified; sparse, chunked, streaming, lazy or partitioned alternatives SHOULD be considered when dense growth is prohibitive. No representation may silently discard data or reduce numerical accuracy to fit a budget.

A state-vector simulator, for example, MUST calculate exponential state size with checked arithmetic and reject infeasible requests before allocation. Alternative simulation methods require explicit applicability and accuracy contracts; they are not automatically equivalent to a full state vector. A large logical quantum program need not allocate a state vector merely to represent its operations.

Streaming interfaces MUST bound retained chunks through policy, propagate backpressure and define end-of-stream, cancellation and malformed-input behavior. Incremental processing MUST account for caches, indexes and retained history, not only the current input chunk. Spilling to storage requires explicit authorization, integrity protection, cleanup and a storage budget; it MUST NOT silently upload data or write sensitive content to an unauthorized location.

## 17. Concurrency and asynchronous retention

Every shared mutable object MUST have an identified synchronization owner. Document lock ordering where multiple locks are acquired and avoid holding a blocking lock across asynchronous suspension unless the approved contract explicitly establishes safety and progress. Work queues MUST account for both item count and retained bytes where variable-sized items make count insufficient.

A cancelled task MUST release its reservations when ownership ends. Dropping a future does not necessarily cancel external work; device operations, worker threads and remote requests may retain buffers until acknowledged completion. The owning adapter MUST keep leases valid until the external consumer can no longer access them. Timeouts MUST NOT be treated as proof that memory is safe to reuse.

## 18. Heterogeneous and distributed memory

Host, accelerator, device, remote and persistent storage are distinct resource domains. The target owner MUST describe supported allocation, alignment, accessibility, transfer, synchronization and release capabilities. A portable artifact MUST NOT persist a host pointer or assume a uniform address space.

Transfers require source and destination admission, checked lengths, explicit ownership or borrowing, completion evidence and integrity checks where applicable. During migration both copies may coexist; peak accounting MUST include this overlap. Remote handles require scope, lifetime and stale-handle rejection. Loss of connectivity MUST NOT imply successful remote deallocation; reconcile outstanding leases using the owning protocol.

Quantum state is not ordinary copyable classical memory. Logical qubit identity, physical allocation and simulator storage MUST remain separate. No generic memory-copy interface may imply cloning an unknown quantum state. Domain-specific transfer semantics remain with the approved quantum and hardware contracts.

## 19. Security, privacy and sensitive buffers

Untrusted lengths, decompression, nested structures and repeated requests MUST be subject to cumulative admission before expansion. Validate external sizes without allocating proportional storage merely to report an error. Avoid diagnostic copies of large or sensitive payloads. Logs, Debug output, crash reports, caches and temporary files MUST follow data classification and authorization rules.

Sensitive buffers require a documented disposal strategy appropriate to their threat model. Ordinary Drop, clearing a collection or overwriting one copy does not prove secure erasure of allocator copies, swap, device memory or compiler-generated temporaries. Any zeroization claim MUST identify its mechanism and limitations; reviewed dependencies or approved isolated platform interfaces may be required. Do not introduce unsafe code to achieve an unverified security claim.

## 20. Failure, cancellation and publication

| Condition | Required behavior |
|---|---|
| Size not representable | Return representation/overflow failure before allocation |
| Policy denies demand | Return resource-policy failure without publishing a partial object |
| Fallible reservation fails | Preserve prior valid state and release provisional accounting |
| Cancellation before commit | Discard unpublished work and reconcile resources |
| Cancellation after external submission | Retain required leases until confirmed release or recovery |
| Cleanup fails | Report unresolved resource ownership through the owning recovery contract |
| Partial result permitted | Identify completeness, provenance and remaining obligations explicitly |

Use the canonical component error vocabulary. A failure MUST NOT be converted into an empty successful result. Retrying allocation requires an explicit policy and a meaningful change in available resources or representation; uncontrolled retry loops are forbidden.

## 21. Repository-specific integration evidence

Baseline inspected: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`.

| Actual file | Observed contract | Required integration consequence |
|---|---|---|
| `AGENTS.md`, sections 20–23 | Configurable budgets, structured exhaustion, scalable representations and canonical identities | Memory policy cannot redefine semantic limits |
| `src/quantum/ir/core/limits.rs` | Target-independent IR resource policy; distinct counts and qubit identities | Reuse the owning policy for IR work; do not treat it as a device allocator or proof of byte accounting |
| `src/frontend/ast/node/node_id.rs` | Deterministic identity independent of addresses and explicit allocation ownership | AST side tables and arenas must preserve identity independently of storage movement |
| `src/zur/mod.rs` | Safe Rust composition root for operational runtime coordination | Runtime memory integration belongs to the appropriate owning subsystem, not a second allocator implemented in the composition root |

These observations establish architectural boundaries, not proof of complete enforcement. Before changing a consumer, inspect its actual allocation sites, nested instructions, policy propagation and tests. Do not invent runtime memory module paths or claim that a particular allocator exists from composition-root comments alone.

## 22. Independent-file-first implementation order

Derive the order from the actual dependency graph. Establish canonical size and error contracts, policy values, accounting interfaces and ownership semantics before implementing consumers. Implement reservation and release behavior before concurrent admission; implement validated buffer and lease contracts before device or distributed adapters. Add composition exports only through the owning module. Integrate each consumer against the same contract rather than creating local substitutes. A dependency cycle or missing ownership decision requires design resolution before source implementation.

## 23. Verification matrix

| Requirement | Required test or evidence |
|---|---|
| Checked size arithmetic | Zero, ordinary, maximum representable and overflowing products/sums |
| Policy admission | Below, at and above configured limits; distinct parent and child policies |
| Reservation lifecycle | Successful transfer, failed allocation, cancellation and duplicate-release rejection |
| Concurrent accounting | Contending requests cannot jointly exceed the authorized budget |
| Ownership | Compile-time lifetime checks and runtime stale-handle rejection where applicable |
| Streaming | Increasing total input with controlled retained working set and backpressure |
| Sensitive data | Redacted diagnostics and documented disposal limitations |
| Heterogeneous transfer | Source/destination overlap, failed transfer and delayed completion |
| Compatibility | Checked host-width conversion and portable encoding where supported |
| Performance | Reproducible peak measurement and workload-specific regression analysis |

Failure injection SHOULD use approved test seams rather than forcing the entire host into uncontrolled exhaustion. Measure debug and release behavior where relevant; identify toolchain, target, workload, policy, allocator and measurement method. Unit tests alone do not establish process-wide memory bounds. Report unsupported target checks as blocked, not passed.

## 24. Acceptance, maintenance and rejection

A reviewer MUST reject a completed implementation that introduces an unjustified architectural memory ceiling, unchecked allocation-size arithmetic, unaccounted material retention, hidden global ownership, fabricated allocation success, unauthorized storage spill, unapproved unsafe code or unsupported erasure guarantees. The review record MUST identify exact paths, policy sources, resource formulas, tests, measured outcomes and unresolved risks.

Changes to representation, allocator, concurrency, caching or target transfer behavior require reassessment of peak working sets and compatibility. A performance improvement MUST NOT weaken correctness, privacy or failure handling. The document remains a proposed contribution standard until approved under repository governance; it grants no authority to modify source files or declare untested capabilities production-ready.
