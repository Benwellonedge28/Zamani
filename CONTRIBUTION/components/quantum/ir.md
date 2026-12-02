# Quantum intermediate representation

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. It does not authorize new implementation, relocation or public API changes. Contributors MUST inspect actual source, manifests, module declarations, tests and approved interfaces before selecting implementation paths.

## 2. Responsibility

Represent computational meaning independently of physical implementation. The owning component MUST publish its boundary and MUST NOT duplicate responsibilities assigned to other components.

## 3. Interface contract

- Inputs: Typed operations, resources, parameters, control flow and extensions.
- Outputs: Canonical verified quantum program.
- Preconditions, ownership, units, representation versions and capability requirements MUST be explicit.
- Invalid, unsupported, cancelled and resource-limited operations MUST remain distinguishable from successful results.
- Exact Rust signatures and imports MUST be resolved from approved file-level contracts, not invented by this handbook.

## 4. Engineering requirements

Reuse canonical identities; distinguish logical and physical references. Specify measurement, reset, channels, timing constraints and classical feedback semantics. Keep device placement and execution scheduling outside canonical semantics.

First-party implementation MUST use Safe Rust unless an audited owner-approved exception applies. Canonical identities MUST be reused. Dependencies MUST follow the approved graph; adapters MUST isolate provider-specific representations.

## 5. Resources and execution

Resource-intensive operations MUST declare configurable or negotiated budgets, checked size calculations, cancellation boundaries and partial-result semantics. Arbitrary architectural ceilings are forbidden. Mathematical, protocol and representation bounds require justification. Parallel execution MUST define ordering and reproducibility guarantees; nondeterminism MUST be disclosed.

## 6. Integration and compatibility

The file-level specification MUST identify producers, consumers, exact paths, allowed imports, forbidden dependencies, failure propagation and version compatibility. Changes to shared contracts require review of all affected consumers. Unknown extensions MUST be preserved safely or explicitly rejected. Serialized artifacts MUST carry sufficient version and provenance information for their intended use.

## 7. Verification and acceptance

Verify identity uniqueness, operand validity, resource lifetimes, control flow and extension compatibility; test deterministic serialization and malformed graphs.

Acceptance requires evidence tied to the reviewed commit, including relevant positive, negative, boundary and integration tests. Mathematical assumptions and numerical tolerances MUST be justified. A proposed test is not evidence of a passing test. Unsupported functionality MUST be reported explicitly.

## 8. Implementation sequence and review

Establish identities, errors, types, configuration and traits before dependent algorithms and adapters, subject to the actual dependency graph. Review each file contract before implementation. Record unresolved decisions and block affected implementation until resolved. Documentation-only assignments MUST NOT change executable code, manifests or workflows.

## 9. Repository evidence and authority reconciliation

Baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. Relevant excerpts of the following files were inspected. This register establishes documented ownership, not executable conformance.

| Path | Authority and integration obligation |
|---|---|
| `AGENTS.md`, section 31 | Hardware-independent semantics, canonical identities and no arbitrary qubit ceilings |
| `src/quantum/ir/mod.rs` | Composition, selective exports, compatibility paths and semantic boundary |
| `src/quantum/ir/core/identity.rs` | Opaque u64 IR object identities and IR version contracts; excludes qubit identity |
| `src/quantum/ir/core/limits.rs` | Invocation-specific resource policy; excludes hardware capacity and identity |
| `src/quantum/ir/quantum/qubit.rs` | Canonical logical and physical qubit identities, references, registers and ranges |
| `src/quantum/ir/program/mod.rs` | Structured programs broader than circuits |

The physical qubit implementation is under `quantum/qubit.rs`; the public `quantum::ir::qubit` path is a compatibility exposure of the canonical implementation. Do not create another qubit module to satisfy historical references. Existing tests use `usize` qubit indices, whereas core object identities use `u64`. Do not assume the two representations are interchangeable. Inspect exact definitions and persistent codecs before promising cross-platform identity compatibility.

The root documentation names serialization and validation authorities; their declarations and implementations require separate inspection. The program facade contains tests referring to `super::super::identity` and an `assert!(true)` test for absence of machine-size constants. Resolve path consistency against actual exports and replace vacuous verification with substantive evidence in a separately authorized implementation assignment. Neither compilation failure nor success has been established by this review.

## 10. Mandatory file-level specification

Before implementation, each file MUST have a reviewed contract identifying exact physical path, public module path, owner, status, purpose, exclusions, dependencies and consumers. Include exact Rust types, visibility, constructors, trait bounds, signatures, lifetimes, ownership, units, representation and version rules. Define preconditions, postconditions, invariants, error codes, resource admission, cancellation, concurrency, security, persistence, compatibility and verification vectors. Specify what constitutes publication and what remains staged on failure. Record unresolved interface decisions as blockers rather than inventing APIs. A facade MUST only compose existing authoritative modules; no algorithm or duplicate type belongs there.

## 11. Identity and resource semantics

Every identity has a declared scope, allocation owner, equality relation, persistence policy and exhaustion behavior. Distinguish logical qubit identity, physical reference, register membership, operation identity, value identity and collection index. A physical reference does not reserve a device. A large identity does not imply a large allocation. Clone preserves identity only when representing the same semantic object; duplication of a distinct object requires explicit remapping of references and provenance. Cross-program composition MUST detect collisions or remap deterministically. No global mutable allocator, unchecked narrowing or pointer-derived persistent identity.

`QubitState` is compiler bookkeeping, not a wavefunction or density matrix. Register membership and disabled-resource rules MUST be checked before operation admission. Range endpoints, cardinality and indexing MUST use checked arithmetic. Lazy ranges MUST not materialize all elements merely to validate endpoints. Resource lifetime analysis MUST reject use after release and illegal aliasing under the applicable semantic model; it must not infer physical availability from logical validity.

## 12. Structured programs and operations

`QuantumProgram` is the general structured representation; `QuantumCircuit` is a specialized model. Preserve regions, blocks, symbols, operands, results, control successors and model-specific structure. Define each operation's semantic contract, operand roles, arity, parameter domain, result types, effects, resource ownership and extension version. Validate references, uniqueness, scope, dominance where applicable, termination of structural traversal and control-flow consistency. Distinguish structural graph cycles from legitimate loop control edges. Do not flatten dynamic control into an unconditional gate sequence. Measurements produce typed outcomes with explicit destinations; reset is not unitary evolution. Preserve measurement basis, ordering, classical feedback and conditional effects. Unknown operations are not presumed pure or removable.

## 13. Mathematical model obligations

Each model MUST declare its state space, admissible operations, parameter units, equivalence relation, numerical assumptions and verification method. Circuit unitaries require the applicable unitarity condition; channels require complete positivity and trace preservation when defined as deterministic physical channels; trace-nonincreasing instruments require explicit outcome semantics and normalization policy. Hamiltonians require Hermiticity under the declared representation. Probability distributions require nonnegative weights and normalization within a justified numerical tolerance. Fermionic operators preserve the specified anticommutation convention; bosonic and continuous-variable approximations disclose truncation and convergence assumptions. Annealing and QUBO conversions preserve objective conventions, offsets and variable mappings. Measurement-based programs preserve dependencies and correction conditions. Distributed and logical models preserve communication and encoded-resource semantics. No model is forced into a gate vector when that loses meaning.

Numerical tolerance is a documented policy or mathematical bound, not an arbitrary universal constant. Reject nonfinite values where the model does not permit them. Exact and approximate equivalence MUST be distinguished; global phase equivalence is valid only in contexts where it is unobservable, not automatically under controlled composition. Mathematical validity is separate from target feasibility and execution success.

## 14. Timing, pulse and extension semantics

Represent abstract duration, timing constraints, frame, port, waveform, capture and calibration intent using owning IR contracts. Declare units, timebase, reference frame, sampling convention and symbolic dependencies. Check conversions, interval consistency and dimensional correctness. Do not select device calibration, physical channels or schedules in the canonical layer. A semantic schedule representation is not the scheduling algorithm. Preserve unknown optional metadata when safe; reject unknown required semantics unless an authorized equivalent representation exists. Dialect registrations MUST be namespaced, versioned and validated against their declared operation contracts. No central closed vendor catalogue or arbitrary universal gate arity.

## 15. Validation and publication

Admit input and policy before construction; validate local invariants before inserting entities; verify cross-reference and whole-program semantics before publishing a verified result. Validation MUST not silently repair meaning. Recovery representations used for diagnostics remain distinct from verified executable inputs. Mutations MUST invalidate affected verification and derived analyses. A failed transactional mutation leaves prior valid state intact; if a contract permits partial work, mark it explicitly unverified and prevent downstream consumption as success. Diagnostics identify the owning entity, stable error classification and relevant source provenance without exposing secrets. Unsupported model, malformed input, resource denial, cancellation and internal failure remain distinguishable.

## 16. Resource and concurrency contract

Use `QuantumIrLimits` as an invocation policy, not a semantic or hardware limit. Existing production defaults are deployment choices; `unbounded()` does not promise infinite resources. Count entities separately from identity values. Admit bytes, nodes, edges, expression depth, waveform samples and cumulative work before allocation or expansion. Check arithmetic for dimensions, products, offsets and time conversions. Use fallible reservation where supported; document unrecoverable platform allocation behavior. Streaming, sparse, lazy, incremental and partitioned representations SHOULD be used when justified by workload and verified semantics. Cancellation checkpoints MUST bound additional work under the applicable policy; cancellation cannot refund work already consumed. Concurrent readers require immutable snapshots or documented synchronization; concurrent mutations require explicit ownership and deterministic merge/conflict rules. No implicit external I/O, hardware discovery or telemetry.

## 17. Persistence, hashing and compatibility

Persistent schemas MUST define version, field order, integer widths, endianness, lengths, canonical ordering, extension handling and numerical encoding. Never persist native Rust memory layout, pointer addresses or standard-library Hash output as a stable content identity. Existing host-sized qubit indices require an explicitly reviewed portable encoding and checked decoding on narrower hosts. Distinguish object identity, canonical content digest, provenance and authenticity. Hash only the documented canonical semantic fields; state whether optional metadata participates. Decode untrusted input under resource policy, verify references and semantics before publication, reject unsupported required versions and preserve permitted optional extensions. Failed writes invalidate staged bytes. Version migration MUST preserve meaning or report explicit incompatibility. Do not claim a codec exists solely because a facade comment names it.

## 18. Downstream integration and implementation order

Frontend supplies validated source semantics and provenance; ZUIR integration uses approved lowering contracts; optimization consumes verified IR and returns verified transformations; ZQN supplies noise representations without redefining operations; QEC supplies encoding and correction through its owning contracts; routing maps logical identities; scheduling resolves temporal/resource constraints; hardware and backend realize compatible targets; simulation implements mathematical execution; resilience orchestrates recovery; benchmarking observes results. None may reverse foundational dependencies. Domain-specific requirements remain explicit through every handoff.

Implement independent identity, error, version and resource contracts first, then foundational parameters/types, qubit and classical values, operation and dialect contracts, structured program and model representations, local and whole-program validation, analysis, persistence and compatibility adapters, and finally composition and integration tests. Adjust this order to the verified dependency graph; do not create speculative modules or edit unrelated frozen files. Review exact public paths and all affected consumers before changing a shared contract.

## 19. Mandatory verification register

| ID | Scenario | Required oracle |
|---|---|---|
| QIR01 | Canonical and compatibility qubit paths | Same Rust type, no duplicate definition |
| QIR02 | Logical versus physical reference | Type mismatch rejected or explicit validated conversion |
| QIR03 | Large identity, small range | No allocation proportional to identity value |
| QIR04 | Identity exhaustion | Structured failure, no wraparound |
| QIR05 | Program composition collision | Deterministic remap or rejection |
| QIR06 | Register count exceeds policy | Rejected before allocation |
| QIR07 | Disabled or missing operand | Local validation failure |
| QIR08 | Use after release | Semantic rejection |
| QIR09 | Duplicate forbidden operands | Operation-specific rejection |
| QIR10 | Invalid successor or value reference | Whole-program rejection |
| QIR11 | Legitimate control loop | Preserved, bounded validator traversal |
| QIR12 | Measurement and feedback | Correct typed result and dependency |
| QIR13 | Reset | Nonunitary semantics preserved |
| QIR14 | Unitary reference matrix | Independent mathematical oracle |
| QIR15 | Invalid deterministic channel | Physical validity rejection |
| QIR16 | Instrument outcome | Correct trace and normalization contract |
| QIR17 | Non-Hermitian Hamiltonian | Rejection under Hermitian model |
| QIR18 | QUBO conversion | Objective and offset preserved |
| QIR19 | Fermionic convention | Independent algebraic reference |
| QIR20 | Continuous-variable truncation | Approximation metadata and bound retained |
| QIR21 | Controlled phase transformation | Context-sensitive equivalence checked |
| QIR22 | Inconsistent timing units | Explicit rejection |
| QIR23 | Unknown required dialect | Unsupported, no semantic erasure |
| QIR24 | Optional extension round trip | Preserved under schema policy |
| QIR25 | Mutation after verification | Stale verification invalidated |
| QIR26 | Cancellation during construction | No verified partial publication |
| QIR27 | Malformed serialized length | Checked rejection before allocation |
| QIR28 | Cross-host identity encoding | Stable bytes or explicit incompatibility |
| QIR29 | Equivalent canonical ordering | Deterministic digest under declared schema |
| QIR30 | Unsupported future schema | Explicit compatibility failure |
| QIR31 | Multiple computational models | No forced lossy circuit conversion |
| QIR32 | Foundational dependency audit | No downstream/vendor dependencies |

Tests MUST use independent expected values where possible, cover positive and negative paths, and identify the exact commit, configuration and model assumptions. A vacuous assertion or module reachability test is not evidence of semantic correctness or absence of hardcoded limits. Include property tests, malformed-input tests and cross-component integration tests where applicable. Do not report these proposed scenarios as executed.

## 20. Acceptance and maintenance

Reject implementation readiness when identity ownership, mathematical semantics, extension handling, resource admission, persistence, verification or downstream contracts remain unresolved. Production readiness additionally requires executable evidence, reviewed security boundaries, supported-target compatibility and reproducible test results. Maintain a traceable register of approved deviations and migrations. Changes to canonical semantics require owner review and affected-consumer assessment. This handbook revision is documentation only; no source code, manifests, workflows or repository branches are changed.
