# Zamani — Determinism

## 1. Document identification

| Property | Value |
|---|---|
| Document | Determinism |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/determinism.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Make reproducibility guarantees explicit.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Classify deterministic, seeded stochastic and externally nondeterministic behavior.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Use stable ordering, explicit seeds and documented reduction strategies where required. Record algorithm versions, input identity and relevant environment. Distinguish exact replay from statistical reproducibility.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not promise identical physical quantum outcomes or cross-platform floating-point identity without evidence.

## 9. Verification and acceptance

Repeat deterministic workloads, replay seeded runs and test statistical contracts for stochastic operations.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Authority, scope and equivalence

This extension is proposed under AGENTS.md sections 16, 17 and 54. It applies to existing and future components, not only compiler passes. The semantic owner defines observable equivalence; the implementation owner defines reproducibility conditions; verification owners establish evidence. No contributor may redefine language semantics to obtain repeatable tests. Resolve conflicts with approved component contracts before implementation.

| Guarantee | Required interpretation |
|---|---|
| Bitwise | Identical specified output bytes under the declared conditions |
| Structural | Equivalent canonical structures under an approved comparison |
| Semantic | Observational equivalence under the owning semantic model |
| Numerical | Agreement under an explicitly justified numerical error contract |
| Seeded replay | Same specified random stream and algorithm under recorded conditions |
| Statistical | Distributional agreement under a stated statistical protocol |
| Recorded replay | Reproduction using recorded external observations, not new physical observations |
| Uncontrolled | No repeatability guarantee beyond stated invariants |

A file MAY provide several guarantees for different outputs. A guarantee MUST identify the observable boundary and conditions; a weaker guarantee MUST NOT be advertised as a stronger one. Exact mathematical equivalence is not necessarily byte equality. An unsupported reproducibility mode MUST fail explicitly rather than silently change semantics.

## 12. Mandatory file-level determinism contract

Before implementing each applicable file, record the following in its approved specification. The register below is a human review instrument, not a new runtime type or wire schema.

| Field | Required content |
|---|---|
| Identity | Exact path, owning component, contract revision and governing authorities |
| Interface | Public entry points and affected private helpers; canonical input and output types |
| Observables | Values, errors, diagnostics, effects, ordering and artifacts covered |
| Equivalence | Comparator, normalization rules and excluded observations |
| Inputs | Explicit and implicit inputs, versions, configuration and capability snapshot |
| State | Ownership, initial state, mutation, cache state and reset rules |
| Ordering | Total or partial order, tie-breaker and duplicate handling |
| Randomness | Source, algorithm, stream derivation, seed handling and replay scope |
| Numerics | Precision, rounding, reduction order, exceptional values and tolerance justification |
| Concurrency | Scheduling dependencies, merge rules, race resolution and cancellation |
| Resources | Budget, accounting, exhaustion behavior and admissible variation |
| External effects | Clock, filesystem, network, hardware, provider and observation dependencies |
| Compatibility | Version changes, migrations and cross-platform guarantees |
| Evidence | Fixtures, test commands, expected comparisons, negative cases and limitations |

A pure function MAY mark inapplicable entries with reasons. A component MUST NOT introduce a global replay service merely to satisfy this register. Use the owning layer's approved interfaces and explicit dependency injection. Document any nondeterministic output even when its value is not security-sensitive.

## 13. Input closure and environment

The effective input includes every value capable of changing the guaranteed observable. Identify source bytes and encoding, dependency identities, feature selection, toolchain and algorithm versions, target capabilities, policy, initial state and relevant environment. Declare which inputs are fixed, negotiated, recorded, ignored or intentionally variable. Do not hash unrelated environment variables indiscriminately; this leaks secrets and destroys cache reuse.

Resolve environment-dependent defaults before entering a deterministic computation. Pure foundational modules MUST NOT read the process clock, current directory, environment, network or global random state implicitly. Adapters MAY obtain authorized observations and pass typed values to the owning operation. A replay that lacks a required observation MUST report an incomplete replay, not silently obtain a new observation. Record logical paths rather than machine-specific absolute paths where the owning format permits; do not normalize away case or Unicode distinctions unless the format specifies that equivalence.

## 14. Ordering, identity and canonicalization

Define ordering at each observable collection boundary. Unordered internal maps are permitted; iteration order MUST NOT determine stable artifacts, diagnostic order, identifier assignment or tie resolution unless explicitly part of the contract. Sort using a documented comparator with complete tie-breakers or use a representation whose ordering is guaranteed. Duplicate keys MUST be rejected or combined under a specified rule; insertion timing is not a rule.

Canonicalization belongs to the authoritative format owner. Do not sort semantically ordered operations, reorder noncommutative effects or merge distinct identifiers for convenience. Preserve source order where meaningful. For parallel AST construction, allocate deterministic disjoint identity scopes or perform an approved deterministic merge with reference remapping. A numeric ID is not a pointer, thread ID or global allocation timestamp. Exhaustion MUST fail explicitly. Equality, ordering and hashing MUST agree with the canonical identity contract; Rust's process-local hash output MUST NOT be persisted as a stable digest.

## 15. Randomness and stochastic computation

Distinguish simulation randomness, randomized algorithms, cryptographic entropy and physical observations. For replayable algorithms accept an explicit approved randomness source and record algorithm identity and version, seed or authorized replay reference, stream derivation and consumption semantics. Parallel workers MUST derive streams from stable logical work identities rather than worker arrival order when deterministic replay is promised. Define stream splitting and collision handling; a seed alone is insufficient if the generator or sampling algorithm changes.

Never force predictable entropy into production cryptographic key generation, nonce generation or other security-critical randomness. Deterministic test generators MUST be isolated from production entropy providers. Secret seeds and raw entropy MUST NOT enter ordinary logs, public manifests or cache keys. Where replay of sensitive operations is authorized, use protected references and retention policy; otherwise declare replay unavailable.

Quantum simulation MAY reproduce a seeded sampling sequence under its declared model. Physical quantum measurements MUST be treated as observations; replay of recorded measurements is not re-execution of the device. Statistical acceptance MUST specify model, estimator, sample selection, uncertainty, significance or confidence procedure and resource policy. Do not retry failed statistical tests until they pass without reporting the selection bias.

## 16. Numerical reproducibility

Specify numeric types, precision, rounding, overflow, underflow, NaN, infinity, signed zero and subnormal behavior where relevant. Document whether fused operations, vectorization, accelerator kernels and parallel reduction may change outputs. If bitwise identity is required, constrain the relevant operation order and supported execution conditions or reject unsupported targets. If numerical equivalence is required, define absolute/relative or domain-specific error bounds, including near-zero behavior and nonfinite values; derive bounds from analysis or measured reference evidence, not arbitrary tolerances.

Do not replace exact arithmetic with approximation without authority. Quantum amplitudes, probabilities, Hamiltonian evolution and optimization objectives MUST follow their owning mathematical contracts. Global phase equivalence or other domain equivalences MAY be used only when valid for the specified observable. Distinguish numerical drift from physical noise. Record reference implementation, precision and comparison method. Deterministic reductions MUST preserve required semantics and document any cost in memory or execution time.

## 17. Concurrency, cancellation and resource policies

Concurrent execution MUST NOT introduce hidden dependence on thread count, work-stealing order or lock acquisition when these are outside the declared input. Use stable work identities, deterministic tie-breaking and approved merge/reduction order. Do not serialize all computation merely to obtain repeatability if the contract permits a scalable deterministic alternative. Shared state MUST have an explicit ownership and synchronization model using Safe Rust.

Resource budgets are configurable or negotiated, not fixed architectural ceilings. A resource-limited run MAY differ from an unrestricted run, but its status, partial-result validity and accounting MUST be explicit. Define whether work budgets count logical steps or elapsed time; elapsed time is externally variable. Cancellation requests and completion races MUST follow the owning lifecycle contract. Replay of cancellation requires a recorded logical boundary or observation; do not promise identical cancellation points from wall-clock deadlines. Never publish a partial artifact as a complete deterministic output.

## 18. Compilation, artifacts and Danga integration

A reproducible build contract MUST identify source and dependency digests, resolved dependency graph, toolchain, target, features, build configuration, generator versions and declared environment. Build task ordering MUST respect dependencies; independent tasks MAY execute concurrently with deterministic publication. Generated parser artifacts MUST be regenerated from authoritative grammar and recorded generation configuration, not manually patched to match a fixture.

Cache keys MUST cover all inputs that influence the cached observable, with algorithm and schema versions and unambiguous encoding. A cache hit MUST verify identity and integrity under the approved trust policy. Cache presence MUST NOT change semantics. Separate timestamps, signatures and deployment observations from reproducible payloads when the artifact format permits; never discard required security metadata merely to match bytes. If a build requires network or provider observations, record the dependency and declare the reproducibility boundary. Offline operation MUST NOT silently substitute dependencies.

## 19. External observations and replay

Time, filesystem enumeration, network replies, hardware state, calibration, provider responses and distributed message arrival are external observations. Their adapters MUST define observation identity, ordering, validity interval, provenance and error handling where relevant. Use explicit clock interfaces for time-dependent logic; monotonic durations and wall-clock timestamps have distinct semantics. Never infer current hardware state from stale replay data.

Recorded replay MUST distinguish read-only simulation from effectful execution. Replaying a transaction MUST NOT repeat an irreversible effect without fresh authorization and the owning idempotency contract. Replay records MUST be versioned if persistent, integrity checked, resource-admitted before decoding, and redacted or access-controlled. Missing, corrupt or incompatible observations MUST produce structured failures. No mandatory telemetry, network access or central replay registry is introduced by this standard.

## 20. Repository-specific evidence and integration boundaries

Inspection baseline: bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee. The following are source/document observations, not executed conformance tests.

| Path | Observed contract | Required integration review |
|---|---|---|
| AGENTS.md | Section 54 requires explicit nondeterminism; generated parser reproducibility and sampling requirements also apply | Resolve nested instructions and approved component specifications |
| src/frontend/ast/node/node_id.rs | Caller-selected origin and monotonic allocation; no process-global counter | Verify fragment merging and parallel allocation consumers without redefining NodeId |
| src/quantum/ir/core/errors.rs | Diagnostic formatting independent of addresses, process identity and hash-map ordering | Verify callers preserve stable codes and deterministic ordering at observable boundaries |
| crates/danga/docs/specifications/core/model/digest.md | Proposed versioned canonical encoding; unknown algorithms cannot be verified as supported | Review approved implementation status, digest owner and codec before relying on it |

No new canonical identity, digest, random generator or replay type is authorized here. The Danga document is a proposal, not evidence of executable functionality. The inspected excerpts do not establish repository-wide compliance.

## 21. Independent-file-first integration sequence

Resolve actual dependency graph before selecting files. Begin with approved foundational identity, error, configuration and capability contracts. Next establish explicit randomness/clock/observation ports where justified, canonical ordering and comparison helpers, then pure algorithms, stateful execution, adapters, persistence and composition. Tests accompany each file; integration tests follow actual dependency boundaries. Avoid reverse dependencies from foundational types into schedulers, providers or orchestration. Existing canonical owners take precedence over illustrative sequencing. Do not create unnecessary modules or edit source under a documentation-only assignment.

## 22. Verification matrix

| Case | Required evidence and acceptance |
|---|---|
| D01 repeated pure computation | Same declared input; comparator passes across independent runs |
| D02 insertion permutation | Unordered inputs permuted; canonical output unchanged; ordered semantics preserved |
| D03 tie resolution | Equal-priority distinct work; stable documented tie-breaker |
| D04 identity exhaustion | Checked boundary failure; no wrap or identity reuse |
| D05 seeded replay | Same generator/version/stream yields expected sequence; changed seed is treated as changed input |
| D06 parallelism | Vary authorized worker counts and schedules; promised equivalence holds |
| D07 numerical boundaries | Near zero, extreme finite values and applicable nonfinite cases meet documented contract |
| D08 external replay | Recorded observations reproduce declared outputs; missing observation fails explicitly |
| D09 resource exhaustion | Valid partial status or structured failure; no false complete result |
| D10 cancellation | Recorded logical interruption boundary and race cases preserve invariants |
| D11 cache | Cold/warm equivalence; changed influential input invalidates; corrupt entry rejected |
| D12 artifact portability | Compare supported target/toolchain matrix using declared equivalence; unsupported modes reported |
| D13 statistical computation | Prespecified protocol, uncertainty and sample budget; no exact physical replay claim |
| D14 security | Secret entropy absent from public evidence; test RNG cannot replace production entropy |
| D15 version compatibility | Changed generator/schema/algorithm identified; incompatible replay rejected or explicitly migrated |
| D16 diagnostics | Stable code and specified ordering across runs; no pointer-dependent output |

Use unit, property, integration and end-to-end tests as applicable. Record exact commands, revisions, configuration, comparison method and observed outcomes. Test schedules and fixtures MUST be selected from actual supported interfaces. Repeat counts and statistical sample sizes require justified policy, not universal hardcoded limits. A passing test is evidence only for its declared scope; unavailable hardware or toolchain checks remain blocked.

## 23. Acceptance, rejection and maintenance

Reject a contribution if it claims deterministic behavior without defining equivalence, hides nondeterministic inputs, persists process-local hashes, introduces unsafe first-party code without authorized exception, weakens cryptographic entropy, silently changes numerical semantics, uses arbitrary operational ceilings, or reports incomplete execution as success. Reject replay formats that cannot identify their required algorithm/schema versions or that repeat unauthorized external effects.

Acceptance requires approved file contracts, traceability to governing requirements, explicit integration owners, applicable verification evidence, compatibility review and documented limitations. Record any justified deviation with authority, scope, rationale and review conditions. Changes to canonical ordering, random stream derivation, numeric equivalence, artifact encoding or replay semantics MUST undergo compatibility review before publication. Reassess when toolchains, providers, algorithms or supported targets change. No repository-wide compliance or production readiness is implied by approval of this document alone.
