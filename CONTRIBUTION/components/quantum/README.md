# Quantum component governance

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. It does not authorize new implementation, relocation or public API changes. Contributors MUST inspect actual source, manifests, module declarations, tests and approved interfaces before selecting implementation paths.

## 2. Responsibility

Coordinate quantum components without transferring their semantic ownership to a central orchestration layer. The owning component MUST publish its boundary and MUST NOT duplicate responsibilities assigned to other components.

## 3. Interface contract

- Inputs: Canonical IR, capability declarations and verified execution results.
- Outputs: Explicit component contracts and traceable orchestration decisions.
- Preconditions, ownership, units, representation versions and capability requirements MUST be explicit.
- Invalid, unsupported, cancelled and resource-limited operations MUST remain distinguishable from successful results.
- Exact Rust signatures and imports MUST be resolved from approved file-level contracts, not invented by this handbook.

## 4. Engineering requirements

Maintain a responsibility matrix covering frontend, IR, algorithms, QEC, noise, hardware, optimization, routing, scheduling, resilience, simulation, benchmarking and verification. Resolve cross-component changes through approved interface contracts.

First-party implementation MUST use Safe Rust unless an audited owner-approved exception applies. Canonical identities MUST be reused. Dependencies MUST follow the approved graph; adapters MUST isolate provider-specific representations.

## 5. Resources and execution

Resource-intensive operations MUST declare configurable or negotiated budgets, checked size calculations, cancellation boundaries and partial-result semantics. Arbitrary architectural ceilings are forbidden. Mathematical, protocol and representation bounds require justification. Parallel execution MUST define ordering and reproducibility guarantees; nondeterminism MUST be disclosed.

## 6. Integration and compatibility

The file-level specification MUST identify producers, consumers, exact paths, allowed imports, forbidden dependencies, failure propagation and version compatibility. Changes to shared contracts require review of all affected consumers. Unknown extensions MUST be preserved safely or explicitly rejected. Serialized artifacts MUST carry sufficient version and provenance information for their intended use.

## 7. Verification and acceptance

Reject duplicate authoritative representations; test unsupported capabilities and cross-component failure propagation.

Acceptance requires evidence tied to the reviewed commit, including relevant positive, negative, boundary and integration tests. Mathematical assumptions and numerical tolerances MUST be justified. A proposed test is not evidence of a passing test. Unsupported functionality MUST be reported explicitly.

## 8. Implementation sequence and review

Establish identities, errors, types, configuration and traits before dependent algorithms and adapters, subject to the actual dependency graph. Review each file contract before implementation. Record unresolved decisions and block affected implementation until resolved. Documentation-only assignments MUST NOT change executable code, manifests or workflows.

---

## 9. Repository authority and evidence baseline

This extension is a proposed contribution standard, not approval of implementation. At inspected commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, root AGENTS.md sections 30–39 establish the quantum responsibility matrix and requirements for IR, hardware, QEC, ZQN, optimization, routing, scheduling, resilience and benchmarking. The inspected excerpts of `src/quantum/mod.rs`, `src/quantum/ir/mod.rs` and `src/quantum/resilience/mod.rs` establish the intended composition and feedback boundaries. These are source observations, not proof of executable conformance. Before implementation, resolve current HEAD, read applicable nested instructions and inspect the complete affected dependency closure. Do not infer implementation from a module comment or a proposed directory.

The quantum root MUST remain a composition boundary. It MUST NOT accumulate algorithms or wildcard exports. Each child owns its public interfaces, tests and compatibility. The root documentation additionally assigns quantum/hybrid state-resource management to `quantum::memory`; this responsibility must be included in cross-component reviews even though this handbook batch has no separate memory document. The absence of a handbook chapter is not permission to transfer ownership. The IR documentation refers to historical paths including `quantum::qec` and `quantum::simulator`; resolve actual module declarations before using those names. Do not introduce aliases merely to conceal unresolved migration.

## 10. Ownership and integration register

| Authority | Admitted inputs | Published outputs | Forbidden ownership |
|---|---|---|---|
| Frontend | Source or external format, version and import policy | Canonical IR with diagnostics and provenance | Physical mapping, execution |
| IR | Validated computational intent | Canonical structured program and semantic constraints | Provider connections, routing algorithm |
| Algorithms | Problem specification, algorithm options | IR construction or execution request, typed result | Device allocation, duplicate IR |
| Error correction | Code, fault assumptions, syndrome and policy | Encoding/decoding evidence, logical protection | General recovery orchestration |
| ZQN | Noise observations, calibration evidence, mathematical model | Validated uncertainty model and samples | Alternative program semantics |
| Optimization | Verified IR, equivalence contract, cost context | Verified transformed IR and provenance | Physical allocation or execution |
| Routing | Verified program, topology and capability snapshot | Mapping and connectivity transformations | Scheduling ownership |
| Scheduling | Mapped operations, dependencies, timing and resources | Verified temporal plan | New logical identities |
| Hardware | Authorized request, provider and device context | Capability evidence, execution observations and results | Source semantics |
| Memory | State/resource requests and ownership context | Managed state/resource handles and lifecycle evidence | Competing qubit identity |
| Resilience | Observations, incidents, policy and budgets | Verified adaptation/recovery decision | Decoder, router or scheduler implementation |
| Simulation | Model, initial state, operations and numerical policy | Simulated outcomes with approximation evidence | Claim of physical execution |
| Benchmarking | Workload, protocol and execution evidence | Statistical measurements and comparisons | Semantic authority |
| Verification | Artifact, model and declared obligations | Scoped correctness evidence or rejection | Silent repair of invalid input |

This register defines conceptual boundaries, not new Rust signatures or a claim that every listed subsystem is implemented. A consumer MUST import the actual canonical owner type, not a locally copied equivalent. Cross-boundary conversions MUST state information lost, preserved and rejected. No consumer may interpret an omitted requirement as permission to weaken semantics.

## 11. Mandatory file-level contract

Every proposed quantum source file MUST identify its exact path, parent declaration, owner, status, purpose, exclusions, public and private types, exact approved signatures, allowed and forbidden imports, construction rules, units, invariants, failure variants, resource accounting, cancellation, concurrency, security, encoding, compatibility, producer and consumer paths, verification cases and acceptance evidence. Record mathematical assumptions and the domain over which they hold. State whether an operation is pure, mutating, externally effectful or stochastic. Specify who owns mutable state and when outputs become visible. If a prerequisite interface is absent, stop at a design dependency rather than inventing a placeholder or claiming readiness. A facade may only register actual approved children; a proposed module tree is not executable evidence.

## 12. Canonical identities and computational models

Use the public canonical `quantum::ir::qubit::{QubitId, PhysicalQubitId}` paths identified by the inspected IR root. Verify actual owner declarations and representation before implementation. Logical and physical identities are distinct; neither is a count, array offset, provider credential or allocation proof. Mapping must record scope, lifetime and target identity. A transformation preserving a logical entity retains its identity according to the owner contract; a new entity requires an explicitly allocated identity and provenance. Reject collisions when combining fragments. Never truncate IDs to fit a target index. Convert through checked, scoped mapping tables. Do not infer physical availability from representability.

QuantumCircuit is a specialized model, not the universal quantum program. Preserve structured control, classical feedback, analog and Hamiltonian semantics, annealing, fermionic and bosonic models, continuous-variable, measurement-based, logical and distributed computation when supported by the registered model. An adapter unable to represent a required construct MUST reject it or use an explicitly authorized, verified equivalent. Do not flatten arbitrary programs into gate lists. Pulse semantics may express intent; device-specific calibration and waveform realization remain downstream. ZUIR integration must preserve the canonical domain authority and must not invent parallel quantum operation meanings.

## 13. Mathematical and numerical correctness

Each mathematical algorithm MUST specify input domain, basis and ordering conventions, units, normalization, exactness, numerical precision and error propagation. State whether complex amplitudes, density operators, channels, stabilizers, probability distributions or another representation are used. Validate physicality only under the applicable model: for example, a density operator requires Hermiticity, positive semidefiniteness and unit trace within justified numerical tolerance; a deterministic quantum channel requires complete positivity and trace preservation, while a postselected operation may be trace non-increasing with explicit success probability. Do not silently renormalize invalid input to pass validation. Distinguish roundoff correction authorized by policy from a change of model.

Equivalence obligations MUST match observable behavior: global phase may be irrelevant for an isolated unitary but a phase change in a controlled context may become observable. Measurement distributions alone do not prove channel equivalence. Include classical outcomes, conditional state, reset, feedback, timing constraints and effects as applicable. Approximate transformations require an approved metric, error bound or clearly labeled estimate, tolerance, accumulation rule and authorization. Exact, bounded, estimated, sampled and inconclusive outcomes MUST remain distinguishable. Numerical solver convergence is not proof of physical correctness. Use independent analytical fixtures and reference implementations with documented assumptions; avoid circular tests using the same algorithm as its oracle.

## 14. Capability, resource and execution admission

Separate semantic requirements, target capabilities, policy permissions, preferences, hints, current availability and reservations. A target declaration is not a live reservation. Unknown evidence MUST NOT become supported capability. Bind feasibility decisions to a versioned snapshot, target identity, calibration validity and applicable policy. Revalidate when assumptions change before committing external work. Unsupported targets must fail explicitly without silently substituting a simulator or another provider.

Operational budgets may constrain memory, time, shots, work units, queue capacity, search, retries, verification and external costs. They belong to explicit configuration and resource owners, not arbitrary universal limits. Use checked arithmetic for dimensions, products, byte lengths and index conversion; account for intermediate and retained allocations. Dense state-vector storage grows as 2^n complex amplitudes and dense density matrices as 4^n entries; admission must consider representation-specific costs before allocating. Sparse, stabilizer, tensor and partitioned approaches are alternatives only when their assumptions hold. A missing budget is not infinite capacity. Report denial, exhaustion and representation overflow distinctly. Do not claim recoverable allocation failure where the allocator may abort. Use bounded queues, backpressure, streaming and cancellation checkpoints where justified by actual workloads.

## 15. Cross-component handoff and publication gates

A handoff record MUST identify input identity and revision, producer and consumer, schema version, assumptions, capability snapshot, policy, resource accounting, provenance, verification status and failure semantics. These are required information categories, not a new shared struct. Reuse approved existing representations. Validate before mutation or external effects. Stage results privately; publish only after required checks. Partial results may be exposed for diagnostics or explicitly authorized bounded computation, never mislabeled as verified executable output.

| Boundary | Mandatory gate |
|---|---|
| Frontend to IR | Supported format, structural and semantic validation |
| IR to optimization | Verified input and applicable equivalence contract |
| Optimization to routing | Verified transformed meaning and traceable identities |
| Routing to scheduling | Mapping validity, topology and dependency preservation |
| Scheduling to hardware | Timing, resource conflicts, feedback latency and current capability validation |
| Hardware to result consumer | Job identity, completeness, units, provenance and outcome status |
| Resilience to re-execution | Authorized recovery plan, checkpoint validity and reverified changed assumptions |

The order is a conceptual handoff graph, not a compulsory linear pipeline. QEC, ZQN and verification may participate at multiple stages; each iteration MUST invalidate stale evidence and preserve original intent. No required stage may be skipped merely because another subsystem returned success.

## 16. Fault response, uncertainty and recovery

Resilience coordinates observe, detect, diagnose, policy evaluation, plan, adapt/recover and verify. Distinguish observation from diagnosis and confidence from certainty. Bind observations to execution, device, calibration and time scope. Conflicting evidence must remain explicit. Retry decisions require authorization, cumulative resource accounting and a safe replay boundary. A timeout does not establish that a remote job stopped; reconcile its state before resubmission. Never assume an unknown quantum state can be copied or restored from a classical checkpoint. Checkpoints must describe what is actually recoverable, including logical boundaries, classical outcomes and provider-supported state where applicable. Mitigation estimates are not automatically corrected physical outcomes. A recovery that changes mapping, timing, noise assumptions or code configuration requires relevant revalidation. Preserve failed attempts and degraded results in provenance; do not discard them to improve reported success.

## 17. Determinism, concurrency, security and persistence

Stochastic algorithms MUST accept an explicit randomness source or documented seed policy; record algorithm/version and stream partitioning when reproducibility is required. Do not promise identical physical measurements from a seed. Parallel execution must define ownership, stable reduction order where required, synchronization and cancellation acknowledgment. No hidden global mutable state. A cancellation request is not completion; terminal state requires evidence that work stopped or a documented unresolved external status. Resource reservations must be released or reconciled by their owner.

Safe Rust is mandatory under the quantum architecture. Validate untrusted formats, provider observations, extension payloads and serialized lengths. Isolate credentials in approved adapters; do not serialize secrets or expose them through diagnostics. Network, device execution and telemetry are explicit authorized effects, not implicit consequences of constructing IR. Offline computation must not require a provider account. Persistent encodings must be versioned, deterministic where promised, independent of native memory layout, and explicit about units, identity scope and unknown required extensions. A digest establishes content identity under its algorithm, not authenticity or correctness. Revalidate decoded artifacts before use.

## 18. Independent-first implementation and handbook coverage

Implement foundational identities, errors, units, mathematical primitives and configuration before dependent models and algorithms. Then establish canonical IR and validators, extension contracts, provider-neutral interfaces, independent mathematical algorithms, adapters and orchestration according to the verified dependency graph. Do not force this order where actual dependencies require another approved sequence. Each file must have its complete contract before implementation; no speculative imports or placeholder success. Integrate parent facades only when children resolve. Verify each file and its consumers before freezing public contracts.

The current handbook batch contains quantum README, frontend, IR, algorithms, error_correction, zqn, hardware, optimization, routing, scheduling, resilience, simulation, benchmarking and verification. Review each separately. Record memory coverage as an outstanding handbook gap for later authorized expansion, not a reason to add files to this revision. Cross-review compiler ZUIR, backend, artifact, runtime, security and resource standards before final approval.

## 19. Mandatory verification matrix

| ID | Scenario | Required oracle |
|---|---|---|
| Q01 | Duplicate logical identity | Collision rejected; no published fragment |
| Q02 | Logical/physical identity confusion | Type or validated mapping rejects misuse |
| Q03 | Unsupported model import | Explicit unsupported outcome; no silent flattening |
| Q04 | Invalid density operator | Physicality check rejects outside tolerance |
| Q05 | Invalid deterministic channel | Applicable CP/TP check rejects |
| Q06 | Postselection | Success probability and conditional outcome preserved |
| Q07 | Controlled phase transformation | Context-sensitive equivalence checked |
| Q08 | Approximate optimization | Unauthorized tolerance rejected |
| Q09 | Measurement and feedback | Conditional behavior preserved |
| Q10 | Unknown capability | No feasibility certification |
| Q11 | Stale calibration | Relevant plan revalidated or rejected |
| Q12 | Mapping conflict | Invalid mapping rejected before scheduling |
| Q13 | Resource overlap | Schedule verifier rejects conflict |
| Q14 | Feedback latency violation | Schedule rejected before execution |
| Q15 | Exponential allocation overflow | Checked failure before allocation |
| Q16 | Budget exhaustion | Explicit resource-limited outcome |
| Q17 | Cancel during computation | No false success; resources reconciled |
| Q18 | Remote timeout | No blind duplicate submission |
| Q19 | Invalid checkpoint | Recovery rejected without claiming state restoration |
| Q20 | QEC distance bounded | Bound not mislabeled exact |
| Q21 | Decoder failure | Failure and resource evidence retained |
| Q22 | Seeded simulation | Reproducibility under declared implementation conditions |
| Q23 | Physical sampling | Statistical uncertainty reported, no deterministic claim |
| Q24 | Unknown required extension | Fail closed; no silent loss |
| Q25 | Corrupted serialized result | Integrity/validation failure before consumption |
| Q26 | Provider credentials | No secret leakage in logs or artifacts |
| Q27 | Benchmark comparison | Conditions and uncertainty disclosed |
| Q28 | Failed recovery | No accepted result without required verification |
| Q29 | Cross-domain lowering | Required semantic properties preserved or rejected |
| Q30 | Facade integration | All declared children and public exports resolve |

For each applicable case record fixture identity, exact invocation, expected and observed outcome, environment, commit, configuration and evidence location. Include positive controls and independent reference cases. Tests not applicable require a reason tied to the file contract. A table of planned cases is not evidence that tests passed.

## 20. Acceptance and rejection

Accept a quantum contribution only when authority, exact paths, dependency direction, canonical identities, mathematical assumptions, resource policy, failure behavior, security and compatibility are reviewed; all applicable executable gates pass; and unresolved issues are explicitly recorded. Reject duplicate semantic models, arbitrary hardware ceilings, hidden provider dependence, fabricated measurements, unchecked conversions, unverified schedules, misleading approximation claims, and recovery that silently changes meaning. No production-readiness claim may rest on module registration or documentation alone. This revision is documentation-only and does not certify the inspected repository or authorize a pull request. Final approval requires cross-document reconciliation and owner review.
