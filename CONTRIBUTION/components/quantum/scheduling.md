# Quantum scheduling

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. It does not authorize new implementation, relocation or public API changes. Contributors MUST inspect actual source, manifests, module declarations, tests and approved interfaces before selecting implementation paths.

## 2. Responsibility

Assign ordering and timing under dependency and resource constraints. The owning component MUST publish its boundary and MUST NOT duplicate responsibilities assigned to other components.

## 3. Interface contract

- Inputs: Routed operations, dependency graph, timing capabilities and resource policy.
- Outputs: Schedule with timing and resource verification evidence.
- Preconditions, ownership, units, representation versions and capability requirements MUST be explicit.
- Invalid, unsupported, cancelled and resource-limited operations MUST remain distinguishable from successful results.
- Exact Rust signatures and imports MUST be resolved from approved file-level contracts, not invented by this handbook.

## 4. Engineering requirements

Use explicit time units and checked arithmetic. Respect precedence, alignment, exclusivity, measurement latency and feedback. Distinguish scheduling policy from correctness constraints.

First-party implementation MUST use Safe Rust unless an audited owner-approved exception applies. Canonical identities MUST be reused. Dependencies MUST follow the approved graph; adapters MUST isolate provider-specific representations.

## 5. Resources and execution

Resource-intensive operations MUST declare configurable or negotiated budgets, checked size calculations, cancellation boundaries and partial-result semantics. Arbitrary architectural ceilings are forbidden. Mathematical, protocol and representation bounds require justification. Parallel execution MUST define ordering and reproducibility guarantees; nondeterminism MUST be disclosed.

## 6. Integration and compatibility

The file-level specification MUST identify producers, consumers, exact paths, allowed imports, forbidden dependencies, failure propagation and version compatibility. Changes to shared contracts require review of all affected consumers. Unknown extensions MUST be preserved safely or explicitly rejected. Serialized artifacts MUST carry sufficient version and provenance information for their intended use.

## 7. Verification and acceptance

Verify dependency order, resource conflicts, timing windows and target resolution; test infeasible deadlines, cancellation and deterministic tie-breaking.

Acceptance requires evidence tied to the reviewed commit, including relevant positive, negative, boundary and integration tests. Mathematical assumptions and numerical tolerances MUST be justified. A proposed test is not evidence of a passing test. Unsupported functionality MUST be reported explicitly.

## 8. Implementation sequence and review

Establish identities, errors, types, configuration and traits before dependent algorithms and adapters, subject to the actual dependency graph. Review each file contract before implementation. Record unresolved decisions and block affected implementation until resolved. Documentation-only assignments MUST NOT change executable code, manifests or workflows.

## 9. Authority reconciliation and ownership register

This expansion is a proposed normative contribution standard, subordinate to root AGENTS.md §37 and applicable nested instructions. Repository evidence is pinned to `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`: excerpts of scheduling/mod.rs, config.rs and timing/mod.rs were inspected. Their declarations describe intended contracts, not proof of compiled implementations. The following paths are relative to `src/quantum/scheduling/`; namespace names are taken from the root documentation and must be resolved against actual module declarations before implementation.

| Owner | Required contract | Forbidden responsibility |
|---|---|---|
| types | Schedule, dependency, reservation and epoch identities; scheduler-specific status and references | Duplicate canonical qubit, operation or resource IDs |
| errors | Structured failures with phase, relevant identity and cause | Parse display strings to determine recovery |
| limits | Invocation guardrails with units and accounting semantics | Universal machine-size ceilings |
| config | Immutable strategy, objective, verification and transformation policy | Discovery, credentials, target capacity |
| context | Consistent input, mapping, target, timing, policy snapshots | Ambient hardware discovery |
| result | Candidate/verified status, placements, reservations, metrics, provenance | Claim execution completion |
| ir | Scheduling projection and dependency graph | Second semantic quantum IR |
| resources | Capacity, occupation and reservation models | Provider job submission |
| timing | Canonical timing façade and scheduling constraints | New semantic time types |
| policies | Declarative preferences and constraints | Mutable planner state |
| planners | Candidate construction from validated context | Publish unverified executable artifacts |
| algorithms | Replaceable temporal placement methods | Vendor SDK integration |
| constraints | Composable feasibility predicates | Silently weaken mandatory requirements |
| transformations | Authorized delay, alignment, padding and decoupling | Unapproved semantic change |
| verification | Independent structural, temporal, resource and semantic checks | Trust planner success as proof |
| optimization | Feasible schedule objective evaluation | Override mandatory constraints |
| qec | Scheduling-facing syndrome, ancilla and feedback requirements | Decoder implementation |
| dynamic | Event-conditioned continuation and branch scheduling | Runtime event transport ownership |
| distributed | Clock-domain and communication constraints | Network authentication or transport |
| adapters | Explicit IR, routing, hardware and QEC translation | Competing source of truth |
| serialization | Versioned schedule artifact encoding | Replace canonical IR persistence |
| diagnostics | Explain delays, infeasibility and resource use | Leak credentials or fabricate evidence |

Every file contract MUST specify exact path, public signatures, input ownership, lifetime, units, identity scope, allowed dependencies, forbidden dependencies, invariants, failure mapping, resource accounting, cancellation, determinism, compatibility, tests and consumers. Resolve the actual dependency graph before freezing a contract. A conceptual namespace is not permission to create a new directory.

## 10. Admission and immutable context

Admission MUST bind a verified program revision, routing mapping and movement history, target capability snapshot, calibration validity, timing domain, resource capacities, applicable QEC constraints and caller policy. Validate referential integrity and compatible versions before planning. Distinguish malformed input, missing evidence, unsupported capability, policy denial, proven infeasibility and exhausted search. Unknown duration is not zero; unknown capacity is not unlimited; discovery is not reservation. A stale snapshot MUST NOT silently satisfy a freshness requirement.

Use canonical `crate::quantum::ir::qubit::{QubitId, PhysicalQubitId}` and `crate::quantum::ir::core::identity::{OperationId, ResourceId}` where those identities apply. Schedule-local IDs identify artifacts, not replacements for IR objects. Bind routed identities to the exact mapping revision and preserve original logical provenance. Routing-local identity differences identified in the routing chapter require explicit checked adapters or approved migration, not unchecked casts.

A candidate context is immutable for the lifetime of a planning transaction. A change in calibration, resource capacity or mapping creates a new context revision and invalidates dependent evidence. The scheduler MUST NOT discover devices or acquire credentials. A scheduling reservation is a plan-level occupation claim; actual device reservation and execution authorization remain with the appropriate runtime/hardware authority.

## 11. Temporal model and arithmetic

The inspected timing façade documents `Duration`, `TimePoint` and `TimeOffset` as canonical IR types, with scheduling-facing exports through `timing::duration` and `timing::time`. It documents `crate::quantum::ir::timing` as their source; this path and type equality require compilation verification against the current IR tree. Do not introduce a replacement timing type to hide an unresolved import. The root's broad description of scheduler-owned abstract time must be reconciled with this more specific single-owner contract.

Semantic duration is elapsed semantic time, not `std::time::Duration`, an OS clock or a device tick. Wall-clock planning deadlines are a separate policy domain. Time points require a common epoch/domain before comparison; offsets may be signed. All addition, subtraction, scaling, alignment and conversion MUST detect overflow and invalid domain conversion. Use exact rational or integer arithmetic when required by the approved timing representation; approximation must identify direction, bound and authorization.

For operation i with start s_i and nonnegative duration d_i, finish f_i = s_i + d_i. For precedence i -> j with minimum lag l_ij, require s_j >= f_i + l_ij. Maximum lag, release time and deadline constraints must be checked independently. A zero-duration operation may still impose ordering, synchronization or event semantics. It is not automatically removable. Occupation intervals should use a documented half-open convention [start, finish) where applicable; instantaneous events and guard intervals require explicit separate semantics. A device alignment grid requires an explicit origin and positive resolution. Rounding MUST NOT violate a deadline or minimum separation; reverify the realized timing after conversion.

## 12. Dependencies and scheduling projection

The scheduling projection MUST preserve canonical operation identity, operands, classical inputs/results, effects, resource requirements, durations or unresolved duration expressions, control guards and source provenance. It may index and compress information but MUST NOT reinterpret program meaning. Include dependencies for noncommuting operations, measurement-to-feedback, reset, allocation/release, classical memory effects, explicit barriers, pulse conflicts, communication and QEC constraints as applicable. Independence must be established rather than inferred solely from disjoint qubit operands.

For a static DAG, validate endpoints, detect cycles and use deterministic topological ordering. A cycle in a static precedence graph is invalid or infeasible under the declared model; structured loops in canonical IR are not inherently invalid. Represent loops using approved regions, bounded expansion or dynamic continuation. Never unroll arbitrary loops without admission. A graph reduction MUST preserve all relevant timing constraints, including weighted lags; ordinary reachability equivalence is insufficient for weighted constraints. Invalidate dependency analyses after any transformation that changes their assumptions.

## 13. Resources, calendars and reservations

Resource requirements include exclusive qubits, shared control channels, couplers, measurement apparatus, classical processors, memory, communication links, synchronization and composite resources. For a capacity resource r, the sum of demands of overlapping active reservations MUST NOT exceed its capacity at any time. Exclusive resources have unit capacity only when that is the declared resource model. Alternative resource sets require an explicit choice; composite claims must be admitted atomically. Respect setup, teardown, cooldown, reset and acquisition guard intervals.

Calendar insertion MUST validate interval arithmetic, resource identity, capacity and availability before commit. A failed multi-resource reservation leaves all calendars unchanged. Release is scoped to reservation identity and generation; stale releases cannot free another operation's claim. Distinguish speculative, committed plan and runtime-confirmed reservations. A sparse interval representation should scale with actual reservations rather than the maximum resource identifier or absolute time. Document worst-case query and insertion complexity and account for index overhead, snapshots and rollback logs.

## 14. Policies, planners and algorithms

The inspected configuration declares strategies ASAP, ALAP, List, CriticalPath, ResourceConstrained, EventDriven and Adaptive; List is the current default. Objectives include Feasible, Makespan, Depth, IdleTime, Fidelity, Energy and MultiObjective; Makespan is the current default. These are invocation choices, not guarantees of global optimality. Preserve current public variants unless an approved compatibility decision changes them.

ASAP selects the earliest feasible placement respecting all constraints, not merely the earliest dependency finish. ALAP requires an explicit feasible horizon and checked backward arithmetic; reject absent or inconsistent horizons when required. List scheduling maintains a ready set with stable tie-breaking. Critical-path analysis provides a lower bound only under its declared duration/dependency assumptions; resource conflicts may increase makespan. Resource-constrained search must distinguish a feasible incumbent, a proven optimum, proven infeasibility and a search terminated by budget. Event-driven scheduling must make progress or return a structured blocked state, not spin on unavailable events. Adaptive selection records the chosen strategy and rationale. Every planner declares supported models, preconditions, complexity, budget consumption, cancellation checkpoints and independent verification requirements.

## 15. Transformations and objective evaluation

The inspected configuration exposes None, TimingOnly, TimingAndPadding and TimingPaddingAndDecoupling, with TimingOnly as default. Delay insertion must preserve required relative timing and explicitly represent idle behavior where relevant. Padding is not universally neutral: analog evolution, decoherence and timing-sensitive semantics may change. Dynamical decoupling requires explicit authorization, applicable target support, verified pulse/gate sequence, available idle window, calibration and resource legality; it is not a default correctness repair. Any change to duration, operation set or dependencies invalidates affected verification and reservations.

Feasibility precedes objective ranking. Makespan is the difference between schedule finish and declared origin; depth is not necessarily elapsed time. Idle time must specify resource scope and accounting window. Fidelity and energy estimates require units, model, calibration identity, uncertainty and assumptions. Do not treat estimated fidelity as measured fidelity or multiply independent error probabilities when correlation is material. Multi-objective weights, normalization, direction and tie-breaking must be explicit; reject nonfinite or incompatible costs. A heuristic result must not be labelled optimal without an applicable proof.

## 16. Dynamic, distributed and fault-tolerant scheduling

Dynamic schedules represent conditional continuations, measurement availability, classical computation latency, branch guards and join conditions. A measurement finish is not necessarily the time its result is usable. Mutually exclusive branches may share resources only when exclusivity is established and runtime enforcement exists. Unknown branch outcomes must not be guessed. Replanning must bind the observed event and current state revision; preserve completed effects and committed operations. Cancellation of planning is not cancellation of already submitted hardware work.

Distributed schedules must identify clock domains, synchronization evidence, uncertainty, communication latency and resource availability. Compare timestamps across domains only through an approved conversion with error bounds. Entanglement generation, classical messages, heralding, retries and link occupancy must be explicit dependencies where required. A failed network operation cannot be represented as a successful zero-duration event. QEC supplies round, syndrome, ancilla, measurement, decoding-latency and feedback requirements; scheduling does not choose a decoder or invent a code. Fault-tolerant lowering that introduces new operations or changes timing requires renewed scheduling/verification. The root's conceptual pipeline does not justify a universal one-pass ordering between QEC and scheduling.

## 17. Resource safety, concurrency and publication

`SchedulingLimits` is documented as optional invocation guardrails; absent limits do not mean infinite resources. The inspected configuration describes parallelism as a scheduler worker hint, not a quantum channel count. Keep IR admission (`QuantumIrLimits`), planner budgets, target capacities and runtime allocation distinct. Intersect applicable policies without widening authority. Account for graph edges, candidate states, calendars, queued tasks, snapshots, diagnostics, serialization and verification work. Check size arithmetic before allocation; use fallible allocation where available. Avoid dense arrays indexed by arbitrary resource IDs. Bound queues and apply backpressure; do not spawn one worker per operation without admission. Rollback may release reserved capacity but must not refund work already expended.

Deterministic mode requires stable ready-set ordering, explicit randomness where needed, deterministic reduction and a reproducible tie-break independent of worker completion order. Parallel candidate trials use isolated state and bounded resources. Cancellation is cooperative; check before admission, in expensive loops and before publication. A timeout or cancellation request does not establish that workers have stopped. Return partial results only with explicit status and verified scope. Publication is transactional: validate input, admit resources, construct candidate, independently verify, record provenance, then publish. Failure leaves caller-owned state unchanged. No unverified schedule may be submitted for execution.

## 18. Verification, compatibility and integration gates

The inspected `VerificationPolicy` has Disabled, Standard, Strict and Exhaustive; Strict is default. Disabled is analysis-only unless an independent authorized verification gate subsequently establishes all execution requirements. Standard's documented structural/dependency/resource/timing checks alone do not establish semantic preservation. Strict and Exhaustive labels likewise are not evidence of completed checks. The verifier MUST independently reconstruct dependency satisfaction, resource occupation, timing arithmetic, alignment, mapping references, target compatibility and semantic preservation. A resource-limited verification is not a pass. Record verification scope, method, input/output identities, assumptions and status.

Serialize only scheduler-owned artifacts with versioned schema, canonical identity references, timing units/domain, mapping and target revisions, constraints, policy, objective, transformations and verification evidence. Unknown required semantics must be rejected or handled by an approved compatible extension. Decoding does not authorize execution; revalidate stale target evidence and resource reservations. Do not serialize credentials, ambient handles or native memory layouts. Diagnostics must distinguish invalid input, unsupported model, infeasible constraints, budget exhaustion, cancellation and internal failure. The timing root documents only duration.rs and time.rs as current primitive façades; resolution.rs, alignment.rs, windows.rs and constraints.rs are explicitly future extension examples, not verified existing files.

## 19. Independent-file-first implementation and review

Resolve nested AGENTS.md and actual declarations first. Establish canonical identity and timing imports, then independent error/limit/type contracts according to their real dependencies. Complete configuration after limits; establish immutable context and result contracts; implement scheduling projection, dependency validation, timing conversion and resource calendar primitives; define constraints and planner contracts; implement deterministic baseline strategies before advanced search; integrate transformations, optimization, dynamic/distributed/QEC interfaces; then adapters, serialization, diagnostics, independent verification and composition. Verification primitives should be developed alongside foundational invariants, not deferred until release. This is a proposed dependency order, not authorization to relocate existing files. Each file must have independently reviewable tests and explicit integration details before dependent implementation. Resolve the timing import discrepancy and any duplicate identity ownership before freezing affected contracts.

## 20. Mandatory verification scenarios and acceptance

| ID | Scenario | Required oracle |
|---|---|---|
| S01 | Empty workload | Valid empty result or documented rejection, no fabricated operations |
| S02 | Single operation | Finish equals checked start plus duration |
| S03 | Linear precedence | Every minimum lag respected |
| S04 | Independent operations | Overlap only if resource/effect constraints permit |
| S05 | Static cycle | Structured invalid/infeasible result |
| S06 | Structured loop | No accidental rejection as static cycle or unbounded expansion |
| S07 | Exclusive qubit conflict | Overlap rejected |
| S08 | Shared capacity | Sum of active demands within declared capacity |
| S09 | Composite reservation failure | All calendars unchanged |
| S10 | Adjacent half-open intervals | No false overlap under declared convention |
| S11 | Zero-duration barrier | Ordering preserved |
| S12 | Release time and deadline | Both satisfied or explicit infeasibility |
| S13 | Alignment near deadline | Conversion rechecked, no silent violation |
| S14 | Arithmetic overflow | Structured failure before publication |
| S15 | Unknown duration | Not silently replaced by zero |
| S16 | Mixed clock domains | Reject absent conversion evidence |
| S17 | ASAP reference DAG | Earliest feasible starts match independent oracle |
| S18 | ALAP without horizon | Explicit missing requirement |
| S19 | Critical-path bound | Bound not misreported as resource-constrained optimum |
| S20 | Search budget exhausted | Incumbent/status distinct from proven optimum |
| S21 | Measurement feedback | Consumer starts after result availability |
| S22 | Conditional branches | Exclusivity and join constraints independently checked |
| S23 | Distributed latency | Communication and uncertainty included |
| S24 | QEC round | Syndrome and feedback requirements preserved |
| S25 | Unauthorized decoupling | No transformation applied |
| S26 | Stale calibration | Revalidation or explicit rejection |
| S27 | Deterministic parallel trials | Equivalent result under different completion orders |
| S28 | Cancellation during search | No executable success publication |
| S29 | Disabled verification | Execution gate rejects unverified candidate |
| S30 | Corrupt serialized artifact | Reject without partial publication |
| S31 | Sparse high-valued IDs | No allocation proportional to maximum ID |
| S32 | Mapping revision change | Dependent schedule evidence invalidated |
| S33 | Nonfinite objective | Explicit numerical error |
| S34 | Tampered schedule | Independent verifier detects violated constraint |

Acceptance requires actual test evidence tied to a commit, independent reference cases, property tests for calendar and dependency invariants, adversarial resource tests, deterministic replay, compatibility checks and integration with canonical IR, routing, hardware and QEC. No passing tests are asserted by this document. Production readiness remains blocked by unresolved ownership, missing evidence or failed mandatory checks. Documentation-only work does not authorize source, manifest, workflow or repository changes.
