# Quantum simulation

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. It does not authorize new implementation, relocation or public API changes. Contributors MUST inspect actual source, manifests, module declarations, tests and approved interfaces before selecting implementation paths.

## 2. Responsibility

Provide mathematically specified execution models and resource-aware simulation. The owning component MUST publish its boundary and MUST NOT duplicate responsibilities assigned to other components.

## 3. Interface contract

- Inputs: Verified program, simulation model, precision policy and resource budget.
- Outputs: Simulation observations with numerical and sampling provenance.
- Preconditions, ownership, units, representation versions and capability requirements MUST be explicit.
- Invalid, unsupported, cancelled and resource-limited operations MUST remain distinguishable from successful results.
- Exact Rust signatures and imports MUST be resolved from approved file-level contracts, not invented by this handbook.

## 4. Engineering requirements

Select representation by capabilities and requested semantics; document approximation, truncation and numerical error. Estimate memory with checked arithmetic before allocation. Support cancellation and reproducible randomness.

First-party implementation MUST use Safe Rust unless an audited owner-approved exception applies. Canonical identities MUST be reused. Dependencies MUST follow the approved graph; adapters MUST isolate provider-specific representations.

## 5. Resources and execution

Resource-intensive operations MUST declare configurable or negotiated budgets, checked size calculations, cancellation boundaries and partial-result semantics. Arbitrary architectural ceilings are forbidden. Mathematical, protocol and representation bounds require justification. Parallel execution MUST define ordering and reproducibility guarantees; nondeterminism MUST be disclosed.

## 6. Integration and compatibility

The file-level specification MUST identify producers, consumers, exact paths, allowed imports, forbidden dependencies, failure propagation and version compatibility. Changes to shared contracts require review of all affected consumers. Unknown extensions MUST be preserved safely or explicitly rejected. Serialized artifacts MUST carry sufficient version and provenance information for their intended use.

## 7. Verification and acceptance

Compare small systems with analytical results; verify normalization and measurement distributions; test resource exhaustion and unsupported model features.

Acceptance requires evidence tied to the reviewed commit, including relevant positive, negative, boundary and integration tests. Mathematical assumptions and numerical tolerances MUST be justified. A proposed test is not evidence of a passing test. Unsupported functionality MUST be reported explicitly.

## 8. Implementation sequence and review

Establish identities, errors, types, configuration and traits before dependent algorithms and adapters, subject to the actual dependency graph. Review each file contract before implementation. Record unresolved decisions and block affected implementation until resolved. Documentation-only assignments MUST NOT change executable code, manifests or workflows.

## 9. Repository evidence and architectural authority

Baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. This chapter is a contribution standard, not a new component design or evidence of executable conformance. Inspection covered excerpts of `src/quantum/mod.rs`, `src/quantum/hardware/simulator.rs`, `src/quantum/memory/mod.rs`, the public declarations in the memory and quantum roots, and matching simulation and mathematical-correctness provisions in `AGENTS.md`. The paths `src/quantum/simulation/mod.rs`, `src/quantum/simulator/mod.rs` and `src/quantum/hardware/simulator/mod.rs` were not found at that revision. Do not create any of those paths merely to match this chapter's title.

The actual simulator is documented as a local state-vector implementation in `hardware/simulator.rs`. The memory root declares representation-specific modules and shared numerical, allocation and state-management boundaries. Declarations are not proof that all child files compile or that every model is executable. The simulator's documented dependencies are the standard library and canonical circuit, gate and parameter interfaces; resolve the actual imports before editing. Its documented private `Complex64` and process-local atomic seed counter require reconciliation with shared numerical policy and explicit reproducibility. Preserve existing interfaces until an approved migration specifies consumers, conversions and compatibility tests. No source relocation is authorized.

## 10. Ownership and file-level integration register

The following register identifies observed paths or declared namespaces, not verified implementations. Before implementation, inspect each actual file, applicable nested instructions and consumers. For each file establish exact signatures, invariants, allowed imports, errors, allocation behavior, cancellation, serialization and tests. A missing contract blocks dependent work.

| Path relative to `src/quantum/` | Contract and integration obligation |
|---|---|
| `hardware/simulator.rs` | Local execution facade; validate circuit and concrete parameters, admit resources, evolve state, sample, report; no provider authentication or arbitrary analog/pulse support. |
| `memory/numeric` and `memory/complex` | Shared numerical policy and complex values; finite-value checks, checked operations and explicit tolerances; no execution orchestration. |
| `memory/representation` and `memory/state` | Representation capabilities and state contracts; distinguish opaque hardware state from inspectable classical data. |
| `memory/state_vector` | Dense amplitude storage and supported state operations; checked indexing and normalization evidence. |
| `memory/density_matrix` | Mixed-state representation; dimensions, trace, Hermiticity and positivity requirements. |
| `memory/stabilizer` | Tableau representation and supported algebra; reject unsupported non-Clifford evolution unless an authorized conversion is available. |
| `memory/sparse` | Sparse representation, canonical indexing and explicit pruning policy; absent entry semantics must be defined. |
| `memory/tensor_network` and `memory/tensor` | Tensor representation, index dimensions and contraction resources; truncation must be authorized and reported. |
| `memory/layout`, `memory/indexing`, `memory/permutation`, `memory/view`, `memory/slice` | Safe representation indexing and layout transformations; preserve logical identity and declared ordering. |
| `memory/limits`, `memory/budget`, `memory/reservation`, `memory/allocator`, `memory/pool` | Estimate, admit, reserve, allocate, initialize and commit; release on failure; no unmanaged bypass for managed allocations. |
| `memory/measurement`, `memory/collapse`, `memory/reset` | Representation-level state transitions under canonical IR semantics; simulator coordinates execution without redefining the operations. |
| `memory/snapshot`, `memory/checkpoint`, `memory/serialization` | Versioned classical representation persistence; no claim of arbitrary physical quantum-state copying. |
| `memory/backend_state`, `memory/qpu` | Opaque backend state and resource handles; no invented amplitude access. |
| `memory/cpu`, `memory/simd`, `memory/gpu`, `memory/distributed` | Representation storage and execution-resource integration; capability evidence and safe interfaces required. |
| `memory/coherence`, `memory/synchronization`, `memory/migration` | Ownership and consistency of state across storage locations; do not confuse memory coherence with physical quantum coherence. |
| `ir` | Canonical operation, parameter, qubit, measurement, timing and program meaning; never depend on simulator internals. |
| `zqn` | Noise/channel/fault models and uncertainty; simulation consumes validated models rather than inventing a second noise authority. |
| `hardware` | Backend integration and execution lifecycle; simulation is one backend kind, not proof of physical device support. |
| `benchmarking` | Consumer of results and performance evidence; simulator must not depend on benchmark orchestration. |
| `resilience` | Recovery policy and verification orchestration; simulator exposes supported checkpoint capabilities, not recovery decisions. |

## 11. Request admission and execution transaction

A request MUST identify the verified program, requested observation, initial state contract, representation requirements, parameter bindings, numerical policy, noise model if applicable, sampling policy, resource budget and cancellation context. Validate these before expensive work. Unknown required operations or extensions MUST fail explicitly; never skip an operation because the simulator lacks a kernel. Validate all operands and their scope, not merely the maximum numeric identifier. Resolve logical ordering separately from physical placement. An identifier is not an array index without an approved mapping.

Execution proceeds through validation, capability matching, representation selection, checked resource estimation, reservation, initialization, evolution, observation and verification. Publish successful results only after all required gates pass. Candidate state and temporary buffers remain invocation-owned. On cancellation or failure release reservations and invalidate incomplete outputs; retain partial observations only when explicitly authorized and labelled with completed work and missing coverage. An interrupted shot is not a completed shot. No result may claim hardware execution merely because a simulator implements a backend interface.

## 12. Mathematical representation contracts

For n binary qubits, a dense pure state has 2^n complex amplitudes and a dense density matrix has 4^n complex entries. These are mathematical dimensions, not architecture-wide limits. Qudits and oscillator truncations require their own explicit dimensions and semantics. A pure-state vector must have squared norm one within an approved numerical tolerance. A density operator must be Hermitian, positive semidefinite and have trace one within the declared validation policy. Full positivity checking can be expensive; report the actual validation method and any unverified condition rather than claiming exhaustive proof.

Unitary evolution applies U to a vector or U rho U-dagger to a density operator. A nonunitary channel requires the appropriate channel semantics; a state-vector implementation must not represent a general mixed state as a single pure state without an explicitly defined trajectory or purification contract. For Kraus evolution, use the sum of K rho K-dagger and validate the channel's required completeness condition through the ZQN contract. Conditional instruments must preserve outcome probabilities and conditional states. Global phase may be ignored only under the approved equivalence model; relative phase and controlled-operation phase effects remain observable.

| Strategy | Required eligibility and evidence |
|---|---|
| Dense state vector | Pure-state evolution or explicitly sampled trajectories; checked dimensions and supported kernels. |
| Density matrix | Mixed-state and channel support; checked quadratic state storage and numerical invariants. |
| Stabilizer | Supported stabilizer operations; tableau consistency and phase conventions; no silent non-Clifford approximation. |
| Sparse state | Explicit basis convention and exact-zero versus threshold distinction; track discarded weight if pruning. |
| Tensor network | Valid tensor indices, contraction plan, peak workspace and truncation evidence; bond dimension is policy, not universal semantics. |
| Stochastic trajectories | Valid channel sampling, independent or documented correlated trials, uncertainty and seed provenance. |
| Analog or continuous-variable models | Approved evolution/discretization and truncation contracts; not inferred from circuit support. |

The last table describes contribution requirements for applicable strategies, not claims that they exist. Representation selection MUST consider the requested observations as well as evolution. Conversion MUST be explicit, resource-admitted and semantics-preserving within the authorized error model. A mixed-to-pure conversion is not generally valid. Failure to fit a dense representation is not permission to change the requested accuracy.

## 13. Operation and observation semantics

Use canonical gate definitions and operand ordering. Document matrix conventions, control and target ordering, parameter units, endianness and basis indexing. Validate symbolic bindings before numerical execution; the inspected simulator documents rejection of unresolved symbolic parameters. An unsupported gate must produce a structured failure or cross an approved synthesis boundary. The simulator documentation lists gate families, but each kernel's behavior requires independent tests. Gate-family names alone are not proof of implementation.

For computational-basis measurement, probabilities are squared amplitude magnitudes or the relevant density-matrix diagonal marginals. Sample from the validated distribution, project onto the selected outcome and normalize the conditional state when the outcome has nonzero probability. Zero-probability outcomes must not be selected. Preserve correlations, measurement ordering and classical destinations. Mid-circuit measurements and feedback must execute at their semantic positions; terminal-only sampling cannot replace them. Reset must implement the canonical reset semantics, not merely overwrite a bit label or delete amplitudes. Barriers and timing-sensitive operations must retain their required meaning; unsupported timing semantics must be reported.

Each independent shot starts from the specified initial state. Reusing a collapsed state across independent shots is invalid. An optimization that samples a shared terminal state without re-evolving is permissible only when the program and observation semantics establish equivalence. Counts, probabilities, expectation values and state inspection are distinct outputs. State inspection is not a physical measurement and must not be exposed as a capability of opaque QPU handles.

## 14. Numerical policy and approximation

Use the shared numerical authority where applicable; do not add competing tolerance constants to every kernel. Document scalar precision, rounding, accumulation strategy, complex arithmetic, finite-value validation and the units of error measures. Reject NaN and infinity where the contract requires finite values. Distinguish mathematical exactness from floating-point realization: a dense algorithm without deliberate truncation still incurs numerical error. Do not silently renormalize an invalid state to conceal a defective kernel. Authorized stabilization must record its trigger, correction magnitude and effect on the error budget.

An approximate request MUST identify the permitted metric and tolerance, such as a state-distance bound, observable error or statistical interval, and the scope over which it applies. A local truncation threshold is not automatically a global error bound. Accumulate error using a justified composition rule; distinguish proven bounds from empirical estimates. If the requested guarantee cannot be established, report uncertainty or failure rather than upgrading the result to exact. Statistical confidence does not bound systematic numerical or model bias. Approximation requires explicit authorization, including fallback from one representation to another.

## 15. Resource management and scalability

Use checked exponentiation, multiplication, addition, index conversion and byte-size calculations before allocation. For a representation with element size b, dense storage alone requires b times 2^n or b times 4^n bytes; account separately for workspace, copies, measurement buffers, output counts, worker-local state, transfer staging and checkpoint data. Do not compute a shift with an unvalidated width. Reject dimensions that cannot be represented by the host index type. A large identifier must not cause allocation proportional to its numeric value.

The inspected simulator documents an amplitude limit; that check alone does not establish aggregate memory safety. Integrate with the memory admission contract and verify actual allocation paths. Distinguish estimated memory, reserved budget and measured consumption. Optional limits do not imply unlimited physical resources. Configured defaults must be documented deployment policy, not a universal maximum qubit count. Reserve peak concurrent resources before spawning work. Bound queue growth and output cardinality by explicit policy; provide streaming observations where the contract permits. Allocation failure and process termination are different failure modes; do not promise recovery from allocator aborts that cannot be intercepted safely.

Cancellation must be checked before allocation and at bounded work boundaries in evolution, contraction, sampling and transfer. Release temporary state on every recoverable failure. Record work completed and whether a valid checkpoint exists. Resource exhaustion must not trigger an unapproved approximate fallback. Complexity claims must state representation, operation arity, sparsity, contraction structure, shot count and parallelism assumptions. No fixed polynomial scaling claim is valid for arbitrary quantum simulation.

## 16. Determinism, sampling and distributed execution

The inspected simulator documents deterministic seeded sampling and an implicit process-local counter when no seed is supplied. The latter is order-dependent; do not describe it as cross-run deterministic. A reproducible invocation must record the effective seed, random algorithm/version, stream derivation, trial ordering, numerical policy and relevant execution environment. A deterministic request must reject or explicitly disclose unavailable determinism. Never use a shared mutable random stream whose assignment to trials depends on worker completion order. Derive independent streams using an approved stable scheme and record the scheme; a simulation PRNG is not a cryptographic generator.

Parallel reductions must define ordering and numerical reproducibility guarantees. Bitwise reproducibility across architectures is not implied by a seed. Distributed simulation must define partition ownership, message identity, versioned transfer formats, synchronization, failure handling and resource accounting. Partitioning amplitudes does not permit independent evolution of entangled partitions without the required communication. On worker failure, do not merge incompatible epochs or duplicate shot counts. Resume only from an accepted checkpoint with matching representation, program, numerical policy and random-stream state. External workers and accelerators require explicit authorization and capability negotiation; no hidden network access.

## 17. Result, provenance and security contract

The simulator documents intended public types including `SimulatorConfig`, `SimulatorLimits`, `StateVectorSimulator`, `SimulationResult`, `SimulationStatistics` and `MeasurementCounts`. Their exact signatures and implementation remain to be inspected. Result reporting must distinguish successful verified observations, unsupported semantics, invalid inputs, resource exhaustion, cancellation, numerical failure and incomplete verification. Preserve canonical program identity, representation and model version, parameter bindings or their approved fingerprint, requested and completed shots, seed provenance, effective limits, precision, approximation evidence and verification status. Counts must sum to completed valid shots, not necessarily requested shots after interruption. Do not fabricate unavailable fidelity or hardware calibration measurements.

Serialization must specify schema version, dimensions, basis ordering, scalar encoding, byte order, validation and compatibility. Treat imported states and checkpoints as untrusted: admit sizes before decoding, validate numeric invariants and reject incompatible required fields. State vectors may contain sensitive computation data; avoid logging amplitudes, parameters, secrets or raw checkpoint contents by default. External telemetry requires authorization. No hidden provider calls, credentials, environment-dependent policy or remote control belongs in local simulation. Safe Rust is mandatory subject only to the repository's approved exception process; this chapter grants no exception.

## 18. Independent-file-first contribution sequence

The following is proposed dependency-oriented guidance, not a new directory layout. Inspect actual dependencies and existing contracts before each step.

1. Resolve canonical IR identities, timing, gate and parameter contracts and applicable nested instructions.
2. Reconcile shared numeric/complex types, representation capability vocabulary and structured errors; obtain approval for any public migration.
3. Establish resource estimation, limits, reservation and allocation contracts, then safe indexing and layout primitives.
4. Verify each representation's state invariants and supported operations independently; do not require backend orchestration to test numerical kernels.
5. Establish measurement, collapse, reset and random-stream contracts; integrate ZQN channels only through approved interfaces.
6. Verify local simulator configuration, admission, execution and result contracts; preserve existing public APIs until migration is authorized.
7. Integrate backend adapters, parallel/distributed execution, snapshots and recovery only after foundational contracts pass.
8. Add independent mathematical reference tests, integration tests and resource evidence; register only real modules and run applicable repository checks.

For every file, record path, responsibility, non-responsibilities, exact dependency imports, input/output invariants, errors, resource and cancellation behavior, security, compatibility, consumer integration and acceptance tests. Do not freeze an interface solely because a document exists. Resolve the private numerical representation and implicit seed policy before asserting shared numerical or deterministic conformance.

## 19. Mandatory verification scenarios

These are required test designs for applicable capabilities, not executed tests. Use independent analytical or reference oracles rather than comparing an implementation to itself.

| ID | Scenario | Acceptance oracle |
|---|---|---|
| S01 | Zero-qubit state if supported | Scalar normalized state; otherwise explicit unsupported contract. |
| S02 | X on zero | Unit probability of one. |
| S03 | H on zero | Equal basis probabilities and correct relative phase. |
| S04 | H twice | Original state within approved numerical tolerance. |
| S05 | Bell preparation | Only 00 and 11 outcomes, equal probabilities. |
| S06 | Bell marginal measurement | Conditional partner outcome agrees with measured bit. |
| S07 | Relative phase interference | H-Z-H on zero yields one. |
| S08 | Controlled phase | Reference matrix preserves observable relative phase. |
| S09 | Reversed operand order | Correct basis convention and control/target semantics. |
| S10 | Nonadjacent operands | Correct logical action without assuming dense identifiers. |
| S11 | Unresolved parameter | Structured failure before evolution. |
| S12 | Unsupported operation | No silent omission or substitution. |
| S13 | Mid-circuit measurement and feedback | Branch-dependent operation matches analytical distribution. |
| S14 | Reset entangled subsystem | Correct reduced-state behavior under canonical reset. |
| S15 | Independent shots | No reuse of collapsed state. |
| S16 | Zero-probability outcome | Never sampled. |
| S17 | Mixed-state channel | Trace and reference channel output agree. |
| S18 | Invalid density matrix | Rejected under declared validation contract. |
| S19 | Non-Clifford stabilizer request | Explicit rejection or authorized verified conversion. |
| S20 | Sparse pruning | Authorized error metric and discarded weight reported. |
| S21 | Tensor truncation | Reference comparison and justified error evidence. |
| S22 | Unauthorized approximation | Failure rather than silent fallback. |
| S23 | NaN or infinite parameter | Structured numerical/input failure. |
| S24 | Dimension arithmetic overflow | Rejected before allocation. |
| S25 | Aggregate workspace budget | Admission rejects excess peak memory. |
| S26 | Sparse large identity | No allocation proportional to identity value. |
| S27 | Cancellation during evolution | No successful incomplete result; reservations released. |
| S28 | Cancellation during sampling | Completed counts and incomplete status consistent. |
| S29 | Explicit seed replay | Same documented conditions reproduce observations. |
| S30 | Parallel trial reordering | Meets declared deterministic ordering contract. |
| S31 | Distributed worker failure | No duplicate or incompatible-epoch results. |
| S32 | Corrupt checkpoint | Rejected before restoration. |
| S33 | Opaque QPU state | No fabricated amplitude inspection. |
| S34 | Unsupported analog/pulse request | No circuit-only semantic substitution. |
| S35 | Statistical sampling | Predeclared confidence method and reference distribution; no flaky arbitrary tolerance. |
| S36 | Resource cleanup on error | All recoverable reservations released. |

## 20. Acceptance and outstanding decisions

A contribution is acceptable only when the actual file-level contracts, ownership, mathematical assumptions, numerical policy, resource admission, cancellation, security, compatibility and applicable test evidence are reviewed. Record the exact baseline, changed paths, test commands and outcomes, unexecuted checks and supported operating conditions. Do not infer production readiness from module names or source comments. In particular, inspect the simulator's actual kernels, configuration defaults, seed implementation, allocation paths, memory integration, and all nested instructions before accepting executable changes. The private complex representation and implicit seed policy are open reconciliation items. Broader simulation models remain capability-specific and unverified. This documentation-only revision does not create a simulation namespace, change source, run executable tests or authorize a PR. Final approval remains with the repository owner.
