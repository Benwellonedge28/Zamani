# Zamani Quantum Noise

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. It does not authorize new implementation, relocation or public API changes. Contributors MUST inspect actual source, manifests, module declarations, tests and approved interfaces before selecting implementation paths.

## 2. Responsibility

Represent noise, uncertainty and characterization without replacing canonical IR. The owning component MUST publish its boundary and MUST NOT duplicate responsibilities assigned to other components.

## 3. Interface contract

- Inputs: Channel descriptions, calibration observations, timestamps and sampling policy.
- Outputs: Validated noise model or uncertainty-qualified prediction.
- Preconditions, ownership, units, representation versions and capability requirements MUST be explicit.
- Invalid, unsupported, cancelled and resource-limited operations MUST remain distinguishable from successful results.
- Exact Rust signatures and imports MUST be resolved from approved file-level contracts, not invented by this handbook.

## 4. Engineering requirements

Specify channel composition, units, correlation and temporal assumptions. Validate physicality according to the representation; distinguish estimated parameters from measured values. Make sampling seeds and model versions explicit.

First-party implementation MUST use Safe Rust unless an audited owner-approved exception applies. Canonical identities MUST be reused. Dependencies MUST follow the approved graph; adapters MUST isolate provider-specific representations.

## 5. Resources and execution

Resource-intensive operations MUST declare configurable or negotiated budgets, checked size calculations, cancellation boundaries and partial-result semantics. Arbitrary architectural ceilings are forbidden. Mathematical, protocol and representation bounds require justification. Parallel execution MUST define ordering and reproducibility guarantees; nondeterminism MUST be disclosed.

## 6. Integration and compatibility

The file-level specification MUST identify producers, consumers, exact paths, allowed imports, forbidden dependencies, failure propagation and version compatibility. Changes to shared contracts require review of all affected consumers. Unknown extensions MUST be preserved safely or explicitly rejected. Serialized artifacts MUST carry sufficient version and provenance information for their intended use.

## 7. Verification and acceptance

Test normalization, applicable complete positivity and trace preservation, composition and reproducible sampling; reject invalid calibration and unsupported noise assumptions.

Acceptance requires evidence tied to the reviewed commit, including relevant positive, negative, boundary and integration tests. Mathematical assumptions and numerical tolerances MUST be justified. A proposed test is not evidence of a passing test. Unsupported functionality MUST be reported explicitly.

## 8. Implementation sequence and review

Establish identities, errors, types, configuration and traits before dependent algorithms and adapters, subject to the actual dependency graph. Review each file contract before implementation. Record unresolved decisions and block affected implementation until resolved. Documentation-only assignments MUST NOT change executable code, manifests or workflows.

## 9. Repository authority and evidence register

This revision is grounded in commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, root AGENTS.md section 34, `src/quantum/zqn/mod.rs`, `src/quantum/zqn/core/mod.rs` and `src/quantum/ir/quantum/channel.rs`. Relevant excerpts were inspected; implementation completeness and compilation have not been established. The following requirements are normative proposals subordinate to approved repository authority, not assertions of implemented features. Before implementation inspect nested AGENTS.md, actual declarations, child files, consumers and tests. Record discrepancies and obtain an approved resolution before freezing affected interfaces.

## 10. Ownership and integration register

| Boundary | Owns | Must not own |
|---|---|---|
| ZQIR | Computational meaning, canonical quantum identities, abstract control resources | Realized noise assumptions |
| ZQN | Physical uncertainty, noise models, characterization and propagation | A replacement program IR |
| Hardware | Device identity, capabilities and authoritative device observations | Generic noise mathematics |
| Routing | Logical-to-physical mapping | Noise model definition |
| Scheduling | Realized timing and resource occupation | Calibration inference |
| QEC | Encoding, syndrome interpretation, decoding and correction | Competing noise authority |
| Simulation | Mathematical state evolution and execution | Implicit substitution of noise models |
| Benchmarking | Experiment design, statistical comparison and reporting | Fabricated calibration measurements |
| Resilience | Policy, adaptation and recovery orchestration | Duplicate channel or decoder implementations |
| Runtime | Authorized execution and resource lifecycle | Unapproved physical approximations |

A model consumer MUST receive an immutable model snapshot, scope, applicability conditions, provenance and uncertainty contract. A change to calibration or mapping MUST invalidate affected derived results without rewriting canonical program meaning. Feedback from observations is a data-flow relationship, not permission to introduce circular Rust dependencies. Use explicit adapters or orchestration ports at the appropriate higher boundary.

The IR channel file defines abstract control/acquisition resources, not a mathematical superoperator. A ZQN channel describes a transformation of quantum states or a qualified mathematical representation of physical effects. The two channel identifiers MUST NOT be interchangeable. Where ZQN refers to an IR resource, retain its canonical typed reference. A ZQN-owned channel identifier identifies a noise-domain object only. Verify the historical `quantum::ir::identity` path against actual exports before introducing imports; do not create aliases solely to conceal an unresolved migration.

## 11. Foundational file contracts

The inspected core facade documents the following ownership. Exact signatures, visibility and physical presence of child files require verification before implementation. Each file specification MUST include inputs, outputs, invariants, typed errors, resource admission, cancellation, concurrency, serialization, compatibility, allowed and forbidden dependencies, tests and acceptance evidence.

| File under `src/quantum/zqn/core/` | Required contract |
|---|---|
| `error.rs` | Stable typed error and result vocabulary; distinguish invalid, unsupported, denied, exhausted, cancelled and numerical failure |
| `ids.rs` | Scoped ZQN object identities, explicit allocation and conversion; canonical qubit references only |
| `metadata.rs` | Deterministically ordered namespaced annotations; no hidden semantic changes |
| `version.rs` | Explicit schema and semantic compatibility, unknown version rejection or approved migration |
| `context.rs` | Caller-supplied operation context, cancellation and randomness access; no implicit global state |
| `capabilities.rs` | Model/representation capability requirements and supported operations; declaration is not authorization |
| `limits.rs` | Explicit per-invocation resource policies, checked units and intersection rules |
| `provenance.rs` | Scientific lineage, model/configuration identities, evidence and reproducibility records |
| `mod.rs` | Composition and selective exports only |

Core MUST NOT depend on concrete simulator, decoder, vendor SDK, network client, frontend AST, hardware implementation or downstream noise algorithms. A lower-level file MUST NOT import a higher-level facade merely for convenience. Foundational types MUST be constructible and testable without live hardware, credentials or network access. ZQN identities MUST be scoped to their object kind and allocation authority; physical references require device and mapping context when identifiers are not globally unique. Numeric identifier magnitude is not resource cardinality.

## 12. Probability and uncertainty mathematics

Probability values MUST be finite and in [0,1]. Discrete normalized distributions MUST establish nonnegative weights and unit total mass within a documented numerical tolerance; a subnormalized distribution MUST explicitly identify missing mass and its interpretation. Empty support, duplicate outcomes and zero total weight require defined behavior. Normalization MUST NOT silently change an invalid input into a valid model. Any explicit normalization operation MUST report its transformation and preserve original evidence. Continuous distributions require a declared measure, support and units; density values are not individual event probabilities and need not lie below one.

Conditional probabilities MUST specify conditioning events and reject undefined zero-probability conditioning unless an approved model defines a regular conditional distribution. Joint, marginal and conditional distributions MUST remain distinguishable. Independence is an explicit assumption, not the default consequence of separate records. Correlation coefficients require applicable bounds and valid joint covariance; pairwise correlations alone do not establish a valid joint distribution.

Uncertainty records MUST distinguish sampling uncertainty, parameter uncertainty, systematic error, model discrepancy and numerical approximation. Confidence intervals, credible intervals and deterministic error bounds MUST NOT be substituted for each other. Record estimator, sample count, confidence level or prior, units, assumptions and coverage limitations. Propagation MUST account for dependence or explicitly justify independence. Unknown uncertainty is not zero uncertainty. An absent observation is not evidence of zero noise.

Numerical operations MUST check nonfinite values, overflow, underflow and cancellation error. Stable summation or log-domain methods SHOULD be used where justified. Tolerances MUST be supplied by an approved numerical policy with scale and units; no universal epsilon may be assumed across representations. A tolerance-based validation result MUST report the tolerance and residual. Tests MUST include values near zero and one, highly unequal weights, ill-conditioned inputs and invalid floating-point values.

## 13. Mathematical quantum channel contracts

A finite-dimensional deterministic quantum channel represented as a linear map on density operators MUST be completely positive and trace preserving (CPTP). For Kraus operators K_i, validate compatible dimensions and the completeness condition sum_i K_i† K_i = I within the declared numerical policy. For a Choi representation, validate Hermiticity, positive semidefiniteness and the appropriate partial trace under the explicitly declared normalization and tensor ordering convention. A superoperator representation MUST specify vectorization order and basis; conversion MUST preserve the same linear map within the declared error bound.

Trace-nonincreasing completely positive maps may represent individual measurement outcomes or postselection. Their trace gives the outcome probability; renormalization is conditional and MUST reject zero-probability outcomes. A quantum instrument MUST validate the aggregate map and distinguish classical outcomes from the resulting conditional quantum states. Do not require every individual instrument branch to be trace preserving. Leakage and loss require explicit state-space extensions or a qualified reduced model with tracked lost probability; they MUST NOT disappear through unconditional renormalization.

Composition MUST specify order, domains, codomains, subsystem ordering and time dependence. Tensor products require compatible independent subsystem assumptions; correlated channels cannot generally be factored into local channels. A mathematical channel need not have a physical inverse. An inverse used for mitigation MUST be labelled as a mathematical estimator transformation rather than a realizable physical channel unless physicality is established.

For continuous-variable, fermionic, bosonic and other non-qubit modalities, validate the applicable representation-specific positivity, normalization, symmetry and domain constraints. Finite-dimensional truncation requires explicit cutoff policy and error evidence; a truncation is not an architectural limit. Do not claim a finite matrix test proves physical validity for an unbounded operator. Unsupported mathematical validity checks MUST produce an explicit unsupported or unverified status.

## 14. Noise model construction and applicability

Every noise model MUST declare model identity/version, representation, target scope, operation applicability, temporal assumptions, parameters and units, correlation structure, calibration dependencies, validity interval, uncertainty, approximation status and required capabilities. Distinguish a declared model from a fitted model, a validated mathematical model from an empirically validated model, and a model prediction from a measurement.

Gate noise MUST specify whether applied before, after or during the ideal operation, the affected resources and any dependence on gate parameters or neighboring operations. Measurement noise MUST distinguish classical readout confusion from quantum measurement backaction. Confusion matrices MUST specify row/column convention, outcome ordering and normalization. Reset noise MUST specify the resulting state or channel and whether leakage or residual correlations remain. Idle noise MUST consume actual or explicitly assumed elapsed time, not an arbitrary gate count. Pulse noise MUST identify waveform/frame/control scope, units and calibration dependencies without synthesizing hardware pulses.

Markovian models MUST state their memoryless assumption and applicable time scale. Non-Markovian models MUST preserve relevant history or an explicitly represented environment/memory state; resetting that state between operations requires a justified boundary. Correlated noise MUST identify spatial and temporal support, joint sampling rules and dependencies. Independent per-qubit approximations require explicit authorization and a stated error criterion. A missing correlation record MUST NOT silently become an independence guarantee.

Fault events MUST distinguish modeled events from observed events and inferred causes. Event identities, affected resources, time windows and confidence MUST be retained. A fault sample is not a syndrome, a syndrome is not a confirmed physical fault, and a decoder result is not a ZQN model update. Integration adapters MUST retain those distinctions.

## 15. Calibration and characterization lifecycle

Calibration-derived models MUST reference immutable calibration snapshots with device identity, scope, acquisition time, validity policy, source and units. Hardware remains authoritative for device observations and calibration execution; ZQN owns noise interpretation and uncertainty derived from those records. A timestamp alone does not establish freshness. Clock domain, time basis and validity window MUST be explicit. Expired, conflicting, incomplete or incompatible snapshots MUST be rejected or admitted only through a documented degraded policy with visible status.

Characterization MUST distinguish raw observations, preprocessing, estimator configuration, fitted parameters, residuals, uncertainty and model selection. Preserve experiment and workload identity, preparation and measurement assumptions, sample size, selection criteria, rejected observations and provenance. A fit MUST NOT overwrite raw data. A statistically acceptable fit does not prove the model is universally valid. Record scope of extrapolation and independent validation evidence.

Publication of a new model snapshot MUST be transactional: validate parameters and scope, establish compatibility, record lineage, then publish. A failed update MUST leave the previous accepted snapshot intact. Concurrent readers MUST see a coherent snapshot. Consumers MUST not silently mix calibration epochs. Invalidation MUST include dependent predictions, caches and target-specific realizations. Historical results retain their original snapshot identity.

## 16. Sampling, propagation and approximation

Randomness MUST be injected through an explicit caller-controlled context. Reproducibility requires the RNG algorithm/version, seed or replay stream identity, domain separation and stable event addressing. Derive independent substreams from canonical encodings of relevant program, model, calibration, operation, resource and shot identities; do not use ambiguous string concatenation or process-local hash values. Parallel partitioning MUST NOT change the sample assigned to an event when the contract promises partition-independent replay. Distinguish deterministic sampling from physical device outcomes, which cannot generally be reproduced by setting a software seed.

Sampling MUST validate distributions before use, account for generated and accepted samples separately, and report rejection or truncation. A partial sample set MUST retain its actual denominator and completion status. Cancellation MUST NOT be reported as a completed statistical estimate. Adaptive stopping MUST disclose the stopping rule and use an uncertainty method valid for that rule. Weighted sampling MUST record weights and the applicable effective sample size calculation.

Propagation MUST preserve operation order, timing, subsystem mapping, measurement feedback and applicable correlations. A propagation result MUST identify whether it is exact relative to a specified model, approximate, bounded, statistical, unsupported or incomplete. Exact relative to a model is not exact physical prediction. Approximation MUST record requested and realized representation, tolerance, metric, error evidence and authorization. Unsupported models MUST NOT silently become depolarizing or independent Pauli noise. Numerical and statistical errors MUST be tracked separately from physical model discrepancy.

## 17. Resource, concurrency and security contracts

Admission MUST occur before expensive materialization. Estimate dimensions, matrix entries, tensor sizes, correlation support, sample count, history length, temporary buffers, output size and work using checked arithmetic. Dense representations can grow exponentially; an estimator MUST report overflow or unknown cost rather than wrap. Sparse, lazy, symbolic, tensorized, streaming or sampled alternatives SHOULD be selected only when their semantics and approximation contracts permit. Policy absence does not establish unlimited memory. Intersect local limits with runtime and security limits; no child may silently expand an admitted budget.

Account for cumulative work, not merely the largest individual allocation. Reservations MUST be released on success, failure and cancellation; consumed work MUST NOT be refunded by rolling back output. Bound queues and apply backpressure. Poll cancellation at documented safe boundaries. A cancellation request is not proof that workers stopped. Partial output MUST be explicitly typed and MUST NOT be published as complete. Concurrent operations MUST use immutable model snapshots or synchronized ownership, deterministic merge rules and explicit error propagation.

Use Safe Rust under the repository safety policy. Validate untrusted model documents, dimensions, extension payloads and decompression sizes before allocating. No implicit network, device access, credential lookup, telemetry or filesystem effects belong in core mathematics. Provider adapters require explicit authorization and must redact secrets from errors and provenance. Model imports MUST NOT execute embedded directives. Unknown required semantics fail closed. Scientific reproducibility does not authorize disclosure of private device data or credentials.

## 18. Persistence and integration gates

The inspected root assigns external persistence to `quantum::zqn::io`; verify its actual implementation before declaring support. Canonical encoding MUST define version, units, numeric representation, basis/order, identity scope, extension behavior and deterministic field ordering. Do not serialize native memory layouts or process-local hashes as portable identities. Reject invalid or incompatible artifacts before publication. A digest identifies bytes, not physical validity, authenticity or permission to execute. Preserve unknown optional extensions only when safe and reject unknown required semantics. Cache keys MUST include all model, calibration, mapping, timing, numerical policy and algorithm versions that affect results.

Integration gates MUST validate: canonical IR input; model applicability; calibration compatibility; target capability; resource admission; approximation authorization; execution or propagation result; and provenance before publication. Routing and scheduling changes MUST trigger applicability re-evaluation. QEC consumers MUST receive explicit fault assumptions and uncertainty rather than fabricated syndromes. Simulation consumers MUST reject unsupported noise representations or negotiate an approved approximation. Benchmarking MUST distinguish predicted from measured results. Resilience MUST consume qualified observations and may request a model refresh without modifying canonical IR semantics.

## 19. Independent implementation sequence

Establish the actual dependency graph before work. Recommended sequence: foundational errors, identities and versions; metadata and limits; context, capabilities and provenance; probability primitives and distributions; mathematical channel contracts and validation; fault and noise model contracts; operation applicability; calibration and characterization; sampling and propagation; simulation and target adapters; integration and persistence; composition and cross-component verification. This sequence is a proposed dependency order, not a claim that all corresponding directories exist. Verify actual paths and signatures before authorizing any new file. Each foundational file MUST be independently reviewed and tested before dependent implementation. A facade declaration is not implementation evidence. Do not freeze a public interface until representative consumers and compatibility requirements are verified.

## 20. Verification and acceptance register

The following scenarios are mandatory where applicable; they are proposed tests, not executed results. Each test record MUST identify commit, fixture, expected oracle, numerical policy, observed result and resource environment.

| ID | Scenario | Required outcome |
|---|---|---|
| ZN01 | NaN or infinite probability | Typed rejection |
| ZN02 | Negative probability or invalid total mass | Reject without silent repair |
| ZN03 | Explicit normalization | Transformation and provenance retained |
| ZN04 | Zero-probability conditioning | Undefined result rejected |
| ZN05 | Invalid covariance | Reject under applicable model |
| ZN06 | Identity channel | State preserved |
| ZN07 | Known amplitude damping channel | Independent analytic oracle agrees |
| ZN08 | Invalid Kraus completeness | Reject or explicitly unverified |
| ZN09 | Nonpositive Choi matrix | Reject beyond authorized tolerance |
| ZN10 | Trace-nonincreasing instrument branch | Outcome probability preserved |
| ZN11 | Instrument aggregate | Trace preservation established |
| ZN12 | Incompatible channel dimensions | Reject before allocation |
| ZN13 | Noncommuting channel composition | Correct order established |
| ZN14 | Correlated two-resource noise | Joint distribution preserved |
| ZN15 | Non-Markovian history | History-dependent result verified |
| ZN16 | Idle noise with different durations | Time-dependent oracle agrees |
| ZN17 | Readout confusion convention | Correct outcome ordering |
| ZN18 | Leakage or loss | Missing population explicitly represented |
| ZN19 | Stale calibration | Reject or authorized degraded status |
| ZN20 | Concurrent calibration update | Coherent snapshot and lineage |
| ZN21 | Same seed and event identity | Reproducible software sample |
| ZN22 | Different parallel partition | Same samples under promised contract |
| ZN23 | Physical measurement replay | No false determinism guarantee |
| ZN24 | Unauthorized approximation | Explicit rejection |
| ZN25 | Unsupported modality | No silent circuit/Pauli substitution |
| ZN26 | Dimension arithmetic overflow | Fail before materialization |
| ZN27 | Resource exhaustion | Typed incomplete result, no false success |
| ZN28 | Cancellation during propagation | Safe termination and accounting |
| ZN29 | Malicious serialized model | Bounded rejection without external effects |
| ZN30 | Unknown required extension | Fail closed |
| ZN31 | Mapping or timing changes | Dependent model applicability rechecked |
| ZN32 | Predicted versus measured result | Distinct provenance and status |
| ZN33 | Canonical serialization round trip | Semantic and version preservation |
| ZN34 | Qubit identity integration | No competing identity type |

Acceptance requires independent mathematical reference cases, negative tests, resource and cancellation tests, deterministic replay evidence where promised, compatibility checks and reviewed integration contracts. Unsupported features remain explicitly unsupported. A document, declaration, successful parse or model fit alone does not establish production readiness. Record unresolved paths, uninspected implementations and unexecuted tests in the completion report. This documentation-only revision authorizes no source, dependency, CI or repository mutation.
