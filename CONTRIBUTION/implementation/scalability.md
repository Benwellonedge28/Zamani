# Zamani — Scalability

## 1. Document identification

| Property | Value |
|---|---|
| Document | Scalability |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/scalability.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Support growth through appropriate representations and execution strategies.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Identify scaling dimensions, complexity, bottlenecks and physical constraints.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Select sparse, streaming, incremental, partitioned or distributed strategies where justified. Define backpressure, coordination, checkpointing and resource negotiation. Preserve semantics across partitions.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not equate scalability with infinite resources or assume distribution improves every workload.

## 9. Verification and acceptance

Measure growth across representative sizes and test partition equivalence, skew and exhaustion.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Architectural authority and applicability

This standard applies to compiler stages, IRs, runtimes, domain algorithms, package tooling, services, storage, adapters and generated artifacts. It supplements rather than replaces approved component contracts. The owner of semantics defines equivalence; the resource authority defines admission; the execution authority selects permitted strategies; the verification authority establishes evidence. No adapter may silently redefine any of these responsibilities.

| Scaling dimension | Required contract | Evidence |
|---|---|---|
| Input cardinality | Representation, traversal and admission | Size sweep and boundary tests |
| Structural depth | Stack and expansion accounting | Deep and adversarial fixtures |
| Workload concurrency | Queue, worker and lease policy | Saturation and cancellation tests |
| Data distribution | Partition identity, skew and merge | Equivalence and failure injection |
| Target diversity | Capability negotiation | Supported and unsupported target cases |
| Persistent history | Retention, indexing and migration | Growth and recovery tests |
| Extension count | Discovery, isolation and compatibility | Unknown extension and collision cases |

Every dimension MUST be classified as applicable, not applicable with rationale, or blocked with an identified owner. No claim of unlimited scale is permitted.

## 12. Mandatory file-level scalability contract

Before implementation, record the exact file path, governing revision, owner, consumers, canonical types, input and output invariants, scaling dimensions and units, expected and worst-case complexity, temporary and retained memory, stack use, external effects, resource policy source, cancellation points, partition boundaries, ordering, failure semantics, compatibility and verification plan. Identify whether each requirement is implemented, proposed or blocked. A pure value type need not implement a scheduler merely to satisfy this register.

For each dimension distinguish semantic restrictions, representational bounds, deployment policies, physical capacity and algorithmic feasibility. Document conversions and overflow behavior. A finite integer representation is not proof of a universal language maximum; a policy without an explicit cap is not proof of available memory. Never infer capacity from the largest identity.

## 13. Resource-parametric admission

Admission MUST precede expensive work where feasible. Derive costs from validated input shape, selected algorithm, actual target capabilities and current resource availability. Use checked arithmetic for products, sums, offsets, dimensions and allocation sizes. Unknown cost MUST remain unknown; it cannot be treated as zero. A conservative estimate may be used with documented assumptions and an enforced runtime accounting mechanism.

The resource owner MUST define reservation, acquisition, consumption, release and reconciliation. Child operations consume delegated budgets rather than independently assuming the entire parent budget. Include temporary copies, merge buffers, retries, queues and retained checkpoints. Distinguish logical accounting from actual process resident memory and device allocation. Denial must leave previously valid state intact. Report exhaustion, overflow, unsupported capability and cancellation distinctly according to canonical errors.

Configurable defaults MAY protect deployments. Record their source, units, override authority and behavior when absent. Never encode arbitrary limits in semantic types. Safe Rust fallible reservation SHOULD be used where supported; do not promise recovery from all allocator or operating-system failures.

## 14. Representation and algorithm selection

Choose dense, sparse, compressed, indexed, streaming or external-memory representations according to workload characteristics and approved semantics. Document conversion costs and worst-case expansion. Sparse input may produce dense output; admission MUST account for that possibility. Compression and deduplication require integrity verification and bounded expansion. Avoid repeated full copies, quadratic scans and hidden global registries where alternatives are justified by evidence.

Adaptive selection MUST expose the selection inputs, strategy version, feasibility checks and fallback semantics. Thresholds are configurable policy or mathematically justified crossover criteria, not universal constants. A fallback MUST preserve required semantics or explicitly return an authorized approximation with its error contract. Never silently substitute a weaker algorithm to fit a budget.

## 15. Streaming and incremental processing

Define framing, chunk ownership, ordering, cumulative accounting, partial input, end-of-stream and failure handling. Chunk boundaries MUST NOT change meaning unless the approved protocol explicitly makes them semantic. Retain only necessary state; bound pending data by negotiated policy. A producer MUST respect consumer backpressure. Do not claim streaming if an implementation collects the complete input or output without an explicit bounded contract.

Incremental processing MUST define dependency identity, invalidation, versioning and reuse conditions. Changes in configuration, capabilities, toolchain, semantic dependencies or relevant external observations MUST invalidate affected results. Compare incremental results with a clean computation under equivalent conditions. Cache eviction cannot alter correctness. A failed or cancelled update must not publish an apparently complete new state.

## 16. Partitioning and composition

Partitioning requires a declared ownership rule, stable partition identity, coverage, overlap policy, boundary dependencies and merge semantics. For disjoint partitions verify no gaps or unintended duplicates. For overlapping partitions specify deduplication or weighting. Preserve canonical object identities and distinguish local indexes from global identities. Partition ordering and tie-breaking MUST follow the determinism contract.

A merge MUST validate schema, provenance, compatible configuration, completeness and integrity before publication. Define treatment of empty partitions, skew, duplicate deliveries, missing partitions and failed workers. Repartitioning MUST preserve required semantics; use reference equivalence tests and mathematical justification where exhaustive testing is impossible. A partial result MUST explicitly identify coverage and missing work. Never label a partial merge complete.

## 17. Parallel and distributed execution

Parallelism is permitted only when dependencies and effects allow it. Select concurrency from available capacity, workload and policy. Include coordination overhead and contention in cost models. Use bounded admission and backpressure rather than unbounded spawning. Define ownership, synchronization, cancellation propagation, task completion and lease reconciliation under the concurrency standard.

Distributed execution additionally requires authenticated identities, authorization, message versioning, duplicate handling, ordering, retry policy, idempotency, partition behavior and recovery. Do not assume exactly-once delivery, synchronized clocks or permanent connectivity. External effects require an explicit commit or reconciliation protocol. A retry must not duplicate an irreversible effect. Remote failure is not proof of remote termination. Preserve local/offline operation where required by the owning contract; distribution must not introduce mandatory telemetry or an unauthorized service dependency.

## 18. Heterogeneous and domain-specific scaling

The canonical frontend and IR MUST describe computation without embedding a specific provider capacity. Hardware and runtime authorities supply actual capabilities; routing, scheduling and execution consume them without redefining canonical semantics. Distinguish host memory, accelerator memory, logical resources, physical resources and communication bandwidth. Transfer, conversion, synchronization and calibration costs belong in applicable estimates.

Quantum state-vector simulation may require exponential storage; sparse, tensor or approximate methods have different feasibility and correctness conditions. Do not claim arbitrary qubit simulation capacity from an IR identity width. Quantum partitioning must respect entanglement, measurement and communication semantics. Approximation requires explicit authorization and a documented accuracy contract. HDL scaling must respect synthesis and timing constraints; AI workloads must account for tensor shapes, precision and intermediate memory. These examples do not establish implemented provider support.

## 19. Checkpointing, recovery and cancellation

Checkpoint only at boundaries whose state and effects can be represented consistently. Record schema version, operation identity, input identity, configuration, completed coverage and required provenance. Validate integrity and compatibility before resume. Account for checkpoint storage, serialization overhead and retention. A checkpoint is not proof that external effects can be rolled back.

Cancellation MUST be observable at justified safe boundaries, stop new admission and reconcile outstanding resources. Define maximum work between checks where meaningful, rather than an unsupported wall-clock guarantee. Resume must avoid duplicate effects and preserve completed work only when the contract permits reuse. Cleanup failure must remain visible. A resource-limited outcome cannot be relabelled as success.

## 20. Repository-specific integration evidence

Inspection revision: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`.

| Actual path | Observed contract | Integration requirement |
|---|---|---|
| `AGENTS.md` | Section 21 requires scalability without unnecessary redesign, with streaming, partitioning and resource-aware scheduling where appropriate | Provide measured or mathematical evidence, not unlimited-capacity claims |
| `src/quantum/ir/core/limits.rs` | Foundational policy separates operational counts from hardware and identity | Consume policy at resource-intensive boundaries; do not move hardware ownership into core |
| `src/frontend/ast/node/node_id.rs` | Identity is not a resource count; no arbitrary language-level AST maximum | Preserve explicit allocation ownership and checked identity/index conversions |
| `src/zur/mod.rs` | Runtime composition root describes resource-parametric execution and declares testing infrastructure | Integrate through owning runtime contracts; do not duplicate execution authorities |

These are source-level observations, not executed conformance tests. Nested instructions, concrete implementation files and actual dependency graphs MUST be inspected before implementation. The table does not authorize new modules or claim every declared capability exists.

## 21. Independent-file-first implementation sequence

Use the actual dependency graph to order work: canonical identities and errors; units and checked arithmetic; policy and capability contracts; cost and partition models; admission interfaces; pure validation and equivalence helpers; algorithms; streaming and merge mechanisms; execution coordination; adapters and persistence; composition exports; integration verification. Omit unjustified files. Each file MUST have a complete contract and tests before dependent work proceeds. Do not introduce reverse dependencies or duplicate canonical types to avoid an unresolved prerequisite. Report blockers and obtain architectural resolution instead.

## 22. Verification matrix and evidence

| Case | Required assertion |
|---|---|
| S01 Empty and singleton | Defined semantics and no unnecessary work |
| S02 Increasing sizes | Report time, memory and growth assumptions |
| S03 Representation boundary | Checked failure without truncation |
| S04 Small configured budget | Denial before unsafe growth; valid prior state retained |
| S05 Temporary peak | Account for conversion and merge buffers |
| S06 Sparse-to-dense expansion | Admit or reject expansion explicitly |
| S07 Chunk variation | Equivalent results across valid chunk boundaries |
| S08 Incremental invalidation | Equivalent clean computation; stale cache rejected |
| S09 Partition coverage | No missing or unintended duplicate work |
| S10 Skew | Backpressure and resource policy maintained |
| S11 Worker failure | Explicit partial or failed outcome; leases reconciled |
| S12 Duplicate delivery | No duplicate unauthorized effect |
| S13 Cancellation | Stop admission, acknowledge only after applicable termination |
| S14 Resume | Validate checkpoint and avoid duplicate effects |
| S15 Target mismatch | Structured unsupported-capability outcome |
| S16 Approximation | Explicit accuracy and authorization contract |
| S17 Concurrent ordering | Required determinism under varied scheduling |
| S18 Adversarial expansion | Bounded decoding and cumulative accounting |

Use configurable small budgets and injected failures rather than requiring huge allocations. Record commit, toolchain, target, features, workload generator and seed where applicable, input sizes, policy, measurement method, repetitions, uncertainty, expected and actual results. Compare against a correct baseline. Report skipped or blocked cases and their owners. Do not invent benchmark results. Actual repository CI and approved component contracts govern executable commands.

## 23. Rejection, acceptance and maintenance

Reject arbitrary semantic ceilings, unchecked size arithmetic, hidden unbounded queues, unaccounted temporary allocations, incomplete merges reported as complete, silent approximation, invalid cache reuse, unauthorized network dependencies, weakened safety or verification, and unsupported scalability claims. Reject any implementation whose claimed growth behavior is contradicted by measured or mathematical evidence.

Acceptance requires traceability from every applicable scaling dimension to its owner, contract, implementation and verification evidence; explicit handling of all resource and representation boundaries; compatibility review; and documented deviations authorized under governance. No proposed capability is finally approved merely because this document exists. Reassess when algorithms, schemas, hardware capabilities, resource policies or dependency graphs change. Preserve the original engineering requirements and report unresolved conflicts rather than silently weakening them.

**End of expanded scalability standard.**
