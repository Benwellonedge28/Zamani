# Quantum optimization

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. It does not authorize new implementation, relocation or public API changes. Contributors MUST inspect actual source, manifests, module declarations, tests and approved interfaces before selecting implementation paths.

## 2. Responsibility

Transform quantum programs while preserving declared semantics. The owning component MUST publish its boundary and MUST NOT duplicate responsibilities assigned to other components.

## 3. Interface contract

- Inputs: Verified IR, optimization objectives, target constraints and budget.
- Outputs: Verified transformed IR with pass provenance.
- Preconditions, ownership, units, representation versions and capability requirements MUST be explicit.
- Invalid, unsupported, cancelled and resource-limited operations MUST remain distinguishable from successful results.
- Exact Rust signatures and imports MUST be resolved from approved file-level contracts, not invented by this handbook.

## 4. Engineering requirements

Define pass preconditions, equivalence obligations and cost model. Distinguish exact transformations from approximations with explicit error bounds. Keep routing and scheduling ownership separate.

First-party implementation MUST use Safe Rust unless an audited owner-approved exception applies. Canonical identities MUST be reused. Dependencies MUST follow the approved graph; adapters MUST isolate provider-specific representations.

## 5. Resources and execution

Resource-intensive operations MUST declare configurable or negotiated budgets, checked size calculations, cancellation boundaries and partial-result semantics. Arbitrary architectural ceilings are forbidden. Mathematical, protocol and representation bounds require justification. Parallel execution MUST define ordering and reproducibility guarantees; nondeterminism MUST be disclosed.

## 6. Integration and compatibility

The file-level specification MUST identify producers, consumers, exact paths, allowed imports, forbidden dependencies, failure propagation and version compatibility. Changes to shared contracts require review of all affected consumers. Unknown extensions MUST be preserved safely or explicitly rejected. Serialized artifacts MUST carry sufficient version and provenance information for their intended use.

## 7. Verification and acceptance

Compare small circuits using appropriate equivalence methods including global-phase policy; test dynamic control and measurement semantics; reject unverifiable transformations.

Acceptance requires evidence tied to the reviewed commit, including relevant positive, negative, boundary and integration tests. Mathematical assumptions and numerical tolerances MUST be justified. A proposed test is not evidence of a passing test. Unsupported functionality MUST be reported explicitly.

## 8. Implementation sequence and review

Establish identities, errors, types, configuration and traits before dependent algorithms and adapters, subject to the actual dependency graph. Review each file contract before implementation. Record unresolved decisions and block affected implementation until resolved. Documentation-only assignments MUST NOT change executable code, manifests or workflows.

## 9. Repository evidence and authority reconciliation

This extension is grounded in root AGENTS.md section 35 and the inspected quantum/optimization/mod.rs at commit bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee. The root describes a flat foundation and nested algorithm families. Neither core/mod.rs nor pass/mod.rs exists at that snapshot; do not create either merely to fit a generic directory template. The documented physical path src/quantum/ir/qubit.rs is historical: the previously inspected canonical implementation is quantum/ir/quantum/qubit.rs, exposed through the IR facade. Verify imports against actual declarations before implementation. Root documentation is evidence of intended ownership, not proof that every listed child compiles or implements its contract.

## 10. Ownership and dependency register

All paths below are relative to src/quantum/optimization and follow the inspected root's documented inventory. Confirm each child and its nested instructions before freezing signatures.

| Owner | Required contract | Forbidden responsibility |
|---|---|---|
| errors.rs | Structured failure and cause propagation | Fabricated success |
| limits.rs | Invocation budgets and checked admission | Universal circuit-size ceilings |
| config.rs, profile.rs | Explicit policies and reproducible profiles | Hidden environmental defaults |
| context.rs | Scoped execution, cancellation and evidence | Global mutable optimizer state |
| cost.rs | Typed objective units and comparison | Semantic equivalence decisions |
| circuit.rs, operation.rs | Canonical IR views and classification | Duplicate circuit or gate types |
| canonical.rs | Normalization under approved equivalence | Unconditional deletion of unknown effects |
| analysis/ | Immutable facts tied to IR revision | Mutation of analyzed IR |
| pass.rs | Applicability, effects and pass result | Pipeline orchestration |
| registry.rs | Stable pass registration and lookup | Implicit execution of registered passes |
| planner.rs | Feasible pass selection | Physical routing |
| pipeline.rs | Transactional execution and verification | Unbounded fixed-point loops |
| scheduler.rs | Optimization work ordering | QPU operation timing |
| rules.rs, pattern.rs, matcher.rs | Typed rewrite conditions and matches | Unchecked substitution |
| rewrite.rs | Validated replacement and identity mapping | Bypassing verification |
| egraph.rs | Bounded equality saturation | Assuming all matches are equal |
| local/, algebra/ | Local and algebraic transformations | Hardware control |
| synthesis/ | Verified decomposition and synthesis | Provider submission |
| parameter/, structure/ | Parameter and structured control rewrites | Changing source meaning |
| stochastic/ | Authorized seeded search | Ambient randomness |
| fault_tolerant/ | Logical resource objectives | QEC decoder semantics |
| targets/ | Abstract target constraints | Physical topology ownership |
| passes/ | Composite strategies | Duplicate pass contracts |
| equivalence.rs, validation.rs, verification/ | Explicit equivalence and verification evidence | Treating cost reduction as proof |
| statistics.rs, provenance.rs, result.rs | Measurements, history and outcome | Hiding rejected candidates |
| serialization/ | Versioned reports and policy interchange | New canonical IR encoding |
| mod.rs, tests/ | Composition and independent verification | Production algorithm duplication |

Dependency direction MUST remain IR to optimizer consumers, never IR importing optimizer implementations. Benchmarking observes outputs; it is not an optimizer dependency. Routing owns placement; scheduling owns actual execution timing; ZQN owns noise models; QEC owns logical protection. Target-aware post-routing optimization MUST invalidate and revalidate affected mapping and schedule evidence.

## 11. Per-pass implementation contract

Before implementation, publish the stable pass identity and version, owning file, exact input/output types and imports, supported computational models, required analyses, applicability predicate, semantic preconditions, mutation scope, preserved and invalidated analyses, cost units, resource estimates, cancellation points, equivalence relation, proof method, error propagation, provenance fields and independent tests. Specify whether the pass accepts symbolic parameters, controlled operations, measurements, reset, classical feedback, regions, external effects and unknown extensions. Unsupported inputs MUST return a structured non-applicable or unsupported outcome; they MUST NOT be rewritten by guessing semantics.

A pass receives an admitted immutable input or isolated working revision. Validate the input, establish preconditions, reserve resources, construct a candidate, validate structural invariants, verify the required equivalence, evaluate cost and publish atomically only if policy permits. Failure retains the last verified revision. A candidate is not a successful result merely because it was constructed. No pass may weaken the caller's equivalence policy.

## 12. Mathematical legality and equivalence

Define the observable contract before selecting an oracle. For closed unitary circuits exact equivalence means equal operators on the declared domain. Global-phase equivalence permits U = exp(i phi)V only when that phase is unobservable in the complete context; controlled lifting can make a previously global phase relative and observable. For isometries compare the declared input subspace and output embedding. For channels compare their action on all admitted states including entangled reference systems where required. For instruments preserve outcome labels, probabilities and conditional output states, not merely aggregate counts. For dynamic programs preserve classical outputs, branch conditions, termination semantics and observable quantum effects. Measurement and reset are not unitary gates and cannot be canceled using unitary inverse rules.

Use exact symbolic or algebraic proof when available; numerical comparison requires explicit norm, precision, tolerance, dimension and error analysis. Random testing and finite sampled distributions are evidence, not universal equivalence proofs. Unknown required semantics block a rewrite unless an approved extension provides a sound proof rule. Distinguish verified exact, verified approximate, inconclusive, rejected, cancelled and resource-limited outcomes. These are proposed outcome categories, not invented Rust variants.

## 13. Rewrite, analysis and synthesis requirements

Identity elimination must account for parameters, modifiers and effects. Inverse cancellation requires the same ordered operands and compatible parameter bindings, and no intervening dependency. Commutation requires an algebraic or dependency proof, not disjoint textual names. Rotation fusion must preserve axis, units, periodicity and phase in context. Gate fusion must preflight exponential matrix dimensions and must not materialize a dense operator solely because an operand count fits an integer. Clifford and Pauli transformations must preserve phase conventions and symplectic relations. Phase polynomial rewrites must preserve the coefficient domain and wire ordering. Ancilla introduction requires explicit initialization, lifetime, uncomputation or approved disposal semantics. Synthesis must identify the legal target gate set and prove exact or authorized approximate realization, including controlled forms.

Analyses carry input revision, assumptions, scope and version. A changed operand, parameter, effect or control edge invalidates dependent facts. Reuse only when a pass proves preservation. E-graph rules require sound typed congruence, including effects and parameter domains; saturation and extraction have separate budgets, deterministic tie-breaking and verification. A cheapest extracted expression is not automatically legal. Fixed-point pipelines require progress detection, cycle detection or a justified termination measure plus explicit work limits.

## 14. Objectives, noise and fault tolerance

Define gate count, depth, width, two-qubit count, T-count, T-depth, estimated duration, error and energy separately with units and assumptions. Logical depth is not measured runtime. A fidelity estimate is not measured fidelity. Multi-objective policies must specify ordering, weights or Pareto acceptance and tie-breaking; do not compare incompatible units without normalization. A pass may temporarily increase cost only within an authorized search strategy and may publish only according to the final acceptance policy.

Noise-aware optimization consumes versioned ZQN evidence and calibration scope; missing or stale data is unknown, not zero noise. Preserve ideal semantics unless approximation is explicitly authorized. Fault-tolerant estimates must identify code assumptions, logical gate model, factory assumptions and error budget; do not present estimated physical resources as reserved hardware. QEC semantics and decoder choice remain with their owners. Approximation budgets must compose using a justified bound, with metric and confidence where statistical; do not silently reset the budget between passes.

## 15. Resource, determinism and security contracts

Budget input size, candidate count, rewrite work, analysis memory, e-graph nodes, synthesis dimensions, verification work, elapsed time and retained provenance separately where applicable. Use checked arithmetic before allocations, reserve through the owning resource policy, account actual work including rejected candidates, release reservations on all exits. Local pass limits may tighten but never expand the invocation policy. No arbitrary MAX_QUBITS, MAX_GATES or fixed universal iteration ceiling. Finite representation bounds and mathematically required constants must be documented. Prefer sparse, symbolic, streaming or partitioned strategies when sound; partition boundaries must preserve cross-region dependencies and entanglement. A resource-limited verifier cannot certify an unverified candidate.

Deterministic mode fixes pass order, tie-breaking, iteration order, reduction policy and explicit seed derivation. Parallel work must commit in an order consistent with dependencies and the reproducibility contract. Cancellation must be polled during expensive work and acknowledged only after work stops; a timeout does not establish termination. No provider credentials, implicit network access, ambient randomness or telemetry in optimizer core. Treat imported rules, profiles and serialized evidence as untrusted data; validate version, size, identity and authorization before use. Safe Rust is mandatory under the repository policy.

## 16. Integration, persistence and publication

Frontend and algorithms provide canonical IR; IR validation remains authoritative. Optimization consumes target capability evidence through approved adapters and produces a verified IR revision plus invalidation and provenance records. Routing and scheduling must revalidate their own contracts after relevant changes. Runtime and hardware execute only admitted artifacts. Benchmarking consumes comparable before/after metrics and must not alter optimizer behavior implicitly.

Record input/output fingerprints, pass identity/version, configuration, target and calibration references, seed, analysis revisions, equivalence model, tolerance, verification method, result status, resource usage and termination reason. Canonical encoding must be versioned, deterministic and independent of native memory layout; standard Hash is not a persistent digest. Unknown required fields must fail closed; optional extensions may be preserved under approved compatibility policy. A digest proves identity of bytes, not semantic correctness. Never serialize credentials or private workload content beyond authorized scope. Failed publication must leave the previous verified artifact usable.

## 17. Independent-file-first implementation order

Inspect actual dependency edges and nested instructions before work. Proposed order: canonical IR contracts; errors and limits; configuration/profile and cost vocabulary; context and immutable views; analysis contracts; pass contract and verification interface; rule/pattern/matcher and rewrite; local/algebra/parameter/structure transformations; synthesis and fault-tolerant/stochastic strategies; registry and planner; pipeline and optimizer-work scheduler; results/statistics/provenance and serialization; facade and integration tests. Adjust only to the verified dependency graph. Do not implement later files by inventing missing foundational interfaces. Each file must be independently reviewed with exact signatures, invariants, consumers, failure behavior and tests before integration. This order is guidance, not authorization to move files.

## 18. Mandatory verification scenarios

| ID | Scenario | Required oracle |
|---|---|---|
| QO01 | Identity gate | Independent operator equality |
| QO02 | Inverse pair | Equality on ordered operands |
| QO03 | Intervening noncommuting gate | Cancellation rejected |
| QO04 | Controlled global phase | Relative phase preserved |
| QO05 | Measurement and reset | Instrument semantics preserved |
| QO06 | Classical feedback | Outcome-conditioned behavior preserved |
| QO07 | Symbolic rotation | Validity over declared parameter domain |
| QO08 | Unknown required operation | Explicit unsupported result |
| QO09 | Ancilla synthesis | Initialization and disposal proof |
| QO10 | Clifford rewrite | Independent symplectic and phase oracle |
| QO11 | Phase polynomial | Independent evaluation on small domain |
| QO12 | Approximate synthesis | Authorized norm bound |
| QO13 | Cumulative approximation | Composed bound within budget |
| QO14 | Missing calibration | Unknown, not zero error |
| QO15 | Stale calibration | Current requirement rejected |
| QO16 | Conflicting objectives | Declared policy determines choice |
| QO17 | Equal cost | Stable tie-breaking |
| QO18 | E-graph budget | Bounded termination, verified output only |
| QO19 | Rewrite cycle | Progress or cycle termination |
| QO20 | Analysis invalidation | Stale fact cannot authorize rewrite |
| QO21 | Dense dimension overflow | Reject before allocation |
| QO22 | Resource exhaustion | Previous verified revision retained |
| QO23 | Cancellation mid-pass | No unverified publication |
| QO24 | Parallel deterministic replay | Same declared reproducibility outcome |
| QO25 | Post-routing rewrite | Mapping and schedule revalidated |
| QO26 | Logical resource estimate | Explicit code assumptions |
| QO27 | Malformed serialized rule | Structured rejection |
| QO28 | Unknown required schema | Compatibility failure |
| QO29 | Verification inconclusive | Not reported equivalent |
| QO30 | Failed publication | Atomic rollback |
| QO31 | Large sparse workload | Measured bounded resource use |
| QO32 | New provider adapter | No canonical IR or unrelated pass changes |

## 19. Acceptance and evidence register

Require actual source paths, resolved instructions, reviewed file contracts, dependency graph, positive and negative tests, independent mathematical reference cases, resource and cancellation tests, reproducibility evidence and integration checks tied to a commit. Record commands, toolchain, feature set, fixtures, expected and observed outcomes, tolerances and unresolved failures. No gate-count improvement, nonempty invariant string, successful compilation or passing smoke test alone establishes semantic correctness. Performance claims require comparable workloads and measured conditions. Mark unsupported computational models explicitly. The inspected root emphasizes logical circuits; support for broader ZQIR models must be demonstrated individually, not inferred from architecture. Child implementations, nested instructions and executable conformance were not verified in this documentation review.

## 20. Final declaration

This proposed contribution standard extends, rather than replaces, the original document. It requires owner review before normative adoption. No source, manifest, workflow, provider integration or repository restructuring is authorized by this revision. A transformation is complete only when its declared semantics, resource policy, integration contract and verification evidence are satisfied.
