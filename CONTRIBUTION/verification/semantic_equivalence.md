# Zamani Semantic Equivalence Engineering Specification

## 1. Document identity

| Property | Value |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/verification/semantic_equivalence.md |
| Classification | Proposed normative engineering specification |
| Governing authority | Root `AGENTS.md` |
| Parent | `CONTRIBUTION/verification/README.md` |
| Inspected baseline | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All existing and future computational domains, transformations and execution boundaries |
| Audience | Designers, developers, reviewers, researchers and automated contributors |

MUST, MUST NOT, SHOULD and MAY follow the contribution governance terminology. This document establishes engineering obligations, not an executable API, approval of a new solver, or authorization to modify source code.

## 2. Purpose and authority

Semantic equivalence establishes whether two representations or realizations preserve a specified computational meaning under explicitly stated conditions. It is not textual similarity, structural equality, identical performance, successful compilation, or agreement on selected examples. A transformation MUST establish the relation required by the semantic owner before its result becomes an accepted replacement for the original.

The source semantic model owns meaning; ZUIR owns the universal representation of established meaning; domain authorities own their specialized representations; target backends own realizations. Verification consumes these contracts without inventing another semantic model. The compiler coordinates obligations and acceptance. Runtime and hardware providers establish operational facts; their availability does not establish semantic correctness. This document owns the contribution procedure for equivalence, refinement and permitted approximation. Proof construction, invariant preservation, numerical correctness and evidence persistence belong to their respective verification documents.

## 3. Inspected repository authorities and findings

`grammar/specification/semantic-model.md` states that implementation may differ but meaning MUST NOT silently change. It distinguishes mandatory requirements and constraints from preferences and hints, and requires explicit failure when a target cannot satisfy required semantics. Its early pipeline diagram omits the explicit ZUIR boundary; apply the canonical pipeline in `AGENTS.md` and report the documentary discrepancy rather than treating the older diagram as authority to bypass ZUIR.

`src/zuir/pass/contracts.rs` owns `PassId`, `PassVersion`, `PassDescriptor` and structured pass errors. The descriptor declares required and invalidated analyses, preservation of all analyses, verified-input and output-verification flags and determinism. The constructor defaults to verified input, output verification and deterministic behavior, with `preserves_all_analyses` false. Descriptor validation rejects a blank description, contradictory preservation/invalidation declarations and invalid analysis identifiers. These are metadata checks, not proof of transformation correctness. The output verification flag is interpreted with manager policy; it cannot independently waive a mandatory semantic obligation. Pass identity and version identify a contract, not the digest of the actual implementation or its proof.

`src/zuir/verify/full.rs` aggregates structural, control-flow, dominance, types, effects, ownership, resources and dialect checks. Its documented scope excludes complete SSA legality and arbitrary extension correctness. `FullVerificationReport::status()` returns Invalid for errors, Incomplete for deferred findings and otherwise Valid; a default empty report can appear Valid. The consumer MUST independently establish coverage and snapshot binding. Even a complete run of the existing stages does not establish equivalence between two programs. No new equivalence API is claimed to exist. The target contribution path was confirmed absent. These are static observations, not executed tests.

## 4. Relation and observation model

For an approved semantic model M, input domain D, environment assumptions A and observation projection O, define the behavior of subject P as B_M(P,x,e), including permitted outcomes and traces. Exact observational equivalence requires equality of the projected behavior sets for every admissible x and e. For probabilistic semantics use equality of the specified probability measures, not equality of their supports. For deterministic semantics the behavior set may be a singleton. Undefined or unspecified behavior MUST be interpreted only according to the owning specification; the verifier MUST NOT introduce undefined behavior to make a proof vacuous.

| Relation | Required evidence | Prohibited substitution |
|---|---|---|
| Representation identity | Canonical encoding and identity contract | Digest equality as universal semantic proof |
| Exact observational equivalence | Equality under declared observation model | Selected example agreement |
| Refinement | Directional inclusion under approved specification | Symmetric equivalence claim |
| Bounded equivalence | Proof over explicit finite scope | Unbounded correctness claim |
| Approximate equivalence | Approved metric, tolerance and domain | Hidden relaxation of exact semantics |
| Statistical agreement | Sampling design, uncertainty and decision rule | Exact distribution equality claim |
| Conditional equivalence | Established or enforced assumptions | Unconditional acceptance |

Refinement requires more than trace inclusion if the specification imposes progress, fairness or probability obligations. An implementation with no behavior cannot satisfy required termination by vacuous subset inclusion. The direction of refinement MUST be recorded. Approximate closeness is generally not transitive at a fixed tolerance; the composition rule MUST account for accumulated error.

## 5. Equivalence obligation contract

Before implementing a transformation, its owner MUST record the source and destination representation versions, canonical subject identities, semantic contract revision, admissible inputs, observable outputs and effects, environment assumptions, relation and direction, proof method, acceptance strength, and invalidation triggers. Identify the transformation implementation and configuration, dependencies, target features and any externally supplied models. State the mapping between source and destination values, resources, control states and events; a mapping MUST NOT erase observable behavior merely to obtain a proof.

For each assumption record its authority, scope, establishment mechanism and disposition if false or unknown. Preconditions MUST be proved at the call site or checked by a valid guard before the transformed path executes. An unproved assumption is not an authorization to optimize. An empty input domain MUST be reported and justified rather than accepted as meaningful coverage. An extension whose mandatory semantics are unknown MUST remain unsupported or deferred, not silently treated as pure or inert.

## 6. Observable behavior and effects

The observation model MUST account for every property declared observable by the semantic owner: values, errors, termination, divergence, ordering, I/O, resource ownership, measurements, communication, externally visible state and required timing. Physical identity, allocation order or internal temporaries may be abstracted only when not observable under the contract. Security and privacy constraints remain mandatory even when a particular observer cannot see their violation.

Removing a computation that produces no used value is legal only when its effects, failure behavior and progress obligations permit removal. Reordering operations requires evidence about aliasing, effect independence, synchronization, exceptions and domain-specific dependencies. Duplicating an operation requires evidence that repeated effects are permitted. Speculative execution MUST NOT perform a protected effect before its guard and authorization are established. A change from an error to a successful value, or from a terminating execution to divergence, is not equivalent unless explicitly permitted by the semantic contract.

## 7. Compiler transformation lifecycle

1. Resolve the approved semantic and representation contracts and the exact input snapshot.
2. Establish required structural validity and stage coverage; collect required analyses bound to that snapshot.
3. Determine the relation and obligations applicable to the transformation, including its guards and target constraints.
4. Admit work using the existing resource and cancellation authorities.
5. Construct a candidate in private state; preserve the accepted input until publication is safe.
6. Verify candidate structural and domain validity independently of equivalence.
7. Discharge equivalence obligations or report a counterexample, deferred condition or incomplete result.
8. Invalidate affected analyses and evidence; re-establish required facts on the candidate revision.
9. Commit only after mandatory checks and authorization succeed; otherwise discard or retain a clearly non-executable analysis artifact.

A pass returning success is not proof of step 7. An optimization cost improvement cannot compensate for a failed mandatory obligation. When a legal fallback exists, it MUST be independently admitted under the same semantic constraints. No fallback may silently introduce remote execution, weaker isolation or a different approximation policy.

## 8. Composition, guards and analysis invalidation

For a sequence of transformations, each accepted relation MUST connect the exact output subject of the previous step to the exact input subject of the next. Composition is valid only when models, observation projections, assumptions and relation directions are compatible. For exact equivalence transitivity follows within the same relation; for refinement preserve direction; for approximate transformations use the domain-approved error propagation bound. For a metric with triangle inequality, additive bounds may be sound in a common observation space, but amplification by subsequent operations requires separate analysis. No universal additive rule is assumed.

An analysis preservation declaration MUST be checked against actual mutation and dependency contracts. Changes to CFG, type definitions, effect summaries, aliasing, ownership, dialect schemas, target assumptions or configuration MUST invalidate dependent facts unless preservation is established. A cache hit MUST bind to the semantic and artifact revisions, transformation identity, configuration, relevant environment and verification method. If dependency closure is uncertain, recompute rather than reuse. Guarded specialization MUST preserve the original semantics when the guard fails, including failure and resource behavior required by the contract.

## 9. Methods and evidence strength

| Method | Appropriate use | Limitation to record |
|---|---|---|
| Algebraic rewriting | Rules with proven side conditions | Model and arithmetic assumptions |
| Translation validation | Particular source/candidate pair | Exact subject binding |
| Simulation or bisimulation | State-transition relations | Observable actions and progress assumptions |
| Symbolic execution | Path-sensitive behavior | Path coverage and unresolved paths |
| SMT or theorem proving | Explicit mathematical obligations | Encoding soundness and trusted base |
| Exhaustive finite enumeration | Finite domain with verified enumeration | Domain bounds and completeness |
| Differential/property tests | Counterexample discovery | Samples are not universal proof |
| Statistical testing | Stochastic or noisy observations | Confidence, power, dependence and model |

Method selection MUST follow the required assurance level. An inconclusive solver, timeout, unsupported theory or failed certificate check MUST NOT become proof. A counterexample SHOULD be replayed against the original semantic contract and both representations where safe; an encoding defect must be distinguished from a real semantic defect. Independent verification is required where specified by the component or release policy. Tool output MUST NOT be trusted solely because it is signed or produced by a familiar solver.

## 10. Classical and numerical computation

Integer rewrites MUST preserve the declared width, signedness, overflow, division and shift semantics. For example, replacing `(a + b) - b` with `a` requires a model in which intermediate overflow does not change observable behavior. Under trapping arithmetic the rewrite may remove an error. For floating point, reassociation, contraction, reciprocal substitution and elimination of signed zero or NaN handling require explicit authorization from the numerical contract. An exact real-number identity is not automatically an identity in finite precision.

The verifier MUST identify rounding mode, exceptional values, subnormal handling, fused operations, reduction order and reproducibility requirements where relevant. An approximate relation MUST specify absolute, relative, ULP or other approved error metric, units, domain and treatment of zero, infinities and NaNs. No arbitrary universal epsilon is permitted. Parallel reductions may differ only within the declared reproducibility and accuracy contract. Resource-dependent partitioning MUST preserve required results and observable errors, not merely improve throughput.

## 11. Quantum computation

Quantum equivalence MUST be defined at the appropriate abstraction: state preparation, unitary, channel, instrument, measurement distribution, logical operation or observable expectation. Equality of basis-state outputs alone does not establish unitary equivalence. Global phase may be ignored only when the observation and composition contract permits it; a phase that becomes relative under controlled composition may be observable. Channel equivalence may require behavior on entangled reference systems, not just isolated test states. Measurement, reset, feedback and classical outputs MUST be included where applicable.

Routing MUST preserve logical identity through a verified mapping; scheduling MUST preserve semantic dependencies and required timing; timing-only operations MUST be distinguished from semantic changes. Error correction and mitigation MUST establish their declared logical or statistical relation, not claim exact physical-state equivalence. Noise models, calibration and hardware assumptions MUST be revision-bound. An empirical fidelity estimate does not establish universal equivalence. The verifier MUST NOT require state-vector access from every hardware provider or silently substitute a simulator for actual execution.

## 12. HDL, AI, distributed and future domains

| Domain | Required equivalence scope |
|---|---|
| HDL | Clock/reset assumptions, state correspondence, latency, protocol and observable signal traces; distinguish combinational and sequential equivalence |
| AI/tensor | Shapes, dtype, layout interpretation, quantization, numerical bounds, stochastic state and model revision; task accuracy alone is insufficient |
| Distributed | Allowed histories, ordering, consistency, durability, failure and retry semantics; local result equality is insufficient |
| Hybrid | Cross-domain value/resource mappings, synchronization, measurement feedback and ownership transfer |
| Embedded/accelerator | Memory and device effects, interrupts, timing requirements, ABI and target capabilities |
| Cryptographic/security | Required algorithm semantics, randomness, authentication, confidentiality and applicable side-channel model |
| Future extensions | Registered semantic contract, observation model and proof obligations supplied by the owning authority |

For distributed refinement, state the failure model, partition assumptions, fairness and consistency contract. A retry that duplicates an externally visible effect is not equivalent to one execution. A timeout is not proof of remote termination. For HDL, an added pipeline stage is not equivalent if the external latency contract forbids it. For AI, an approximate kernel requires an approved error model; aggregate benchmark scores cannot authorize changing required per-input behavior. Domain categories are illustrative, not a closed enumeration.

## 13. POCO-REAF and target admission

The canonical pipeline MUST preserve meaning from source through lexical and syntactic processing, AST, structural validation, semantic analysis, semantic model, ZUIR and verification, capability/domain matching, domain IR, optimization, target IR, backend, artifact and execution. Each lowering boundary MUST identify its representation mapping and obligations. Target-independent correctness MUST NOT be confused with target feasibility, actual resource reservation or runtime enforcement.

A target unable to represent a required property MUST be rejected or use an explicitly permitted realization. A runtime-free AOT artifact MUST NOT acquire a mandatory ZUR or external proof-service dependency merely to satisfy this handbook. Verification may occur during build, loading or execution as required by the contract; evidence must remain independently inspectable. Future targets and migrations MUST preserve versioned semantic obligations, not reinterpret old artifacts according to current defaults. Provider substitution requires fresh compatibility and trust evidence where the original evidence depended on that provider.

## 14. Resource management, determinism and cancellation

Verification MUST use explicit invocation budgets for memory, work, time, solver resources and diagnostic retention where required. No fixed universal ceiling on operations, qubits, tensor rank, proof depth or participants may be introduced. Actual finite representability and physical capacity remain explicit. Use checked arithmetic, sparse representations, incremental or compositional reasoning when sound, and bounded admission before expensive expansion. Exponential state exploration MUST disclose its complexity and return incomplete when resources are exhausted rather than silently truncate coverage.

Parallel checks MUST preserve deterministic report ordering for identical deterministic inputs. Randomized methods MUST record seed or randomness provenance as appropriate; a seed alone does not guarantee cross-platform reproducibility. Cancellation MUST stop local work cooperatively, release reservations and distinguish remote cancellation requested from confirmed termination. Partial results MUST remain labeled and MUST NOT be published as verified candidates. No lock should be held across an external solver invocation unless an approved synchronization contract requires it.

## 15. Security, privacy and sovereignty

Treat candidate IR, proof scripts, certificates, solver output and extension metadata as untrusted inputs. Validate before use; isolate external tools; authorize filesystem, network and process effects independently. No mandatory cloud solver, hidden telemetry or automatic export of proprietary programs is permitted. Use local verification where technically possible. Counterexamples and diagnostic traces may contain secrets; redact before export, preserve necessary evidence under authorized access and avoid recording credentials in proof manifests. A semantic proof does not grant permission to execute a protected operation. Safe Rust is mandatory under existing crate policy; no unsafe exception is created here.

## 16. Integration contracts and implementation order

| Authority | Input and output responsibility |
|---|---|
| Semantic owner | Versioned meaning, observation model and admissible relations |
| Representation owner | Canonical identities, immutable snapshots and mapping contracts |
| Pass owner | Candidate, transformation identity, side conditions and affected analyses |
| ZUIR verification | Existing structural/semantic checks and explicit coverage |
| Domain verifier | Domain-specific relation and evidence |
| Compiler coordinator | Obligation planning, admission, invalidation and publication decision |
| Backend/provider | Target realization and actual capability evidence |
| Resource/cancellation owner | Budget admission, accounting and cancellation observation |
| Evidence owner | Versioned subject-bound evidence and retention |

These are logical responsibilities, not proposed Rust type names or mandatory new directories. Implement independent foundational relation/obligation contracts first only after their owning specifications are approved; then adapters to canonical snapshots and identities; then domain methods; then aggregation and policy; finally compiler integration and tests. Reuse existing pass and verification contracts. Do not create a competing universal IR or duplicate resource manager. Any new public interface requires a file-level contract, dependency graph, error semantics, compatibility review and acceptance criteria before implementation.

## 17. Disposition and evidence contract

The following conceptual dispositions require mapping to approved owner-specific result types: established exact, established refinement, established bounded, established approximate, statistical evidence, disproved, incomplete, unsupported, cancelled and resource-limited. A disposition MUST carry scope and method; none of the weaker evidence classes may satisfy a stronger obligation by implicit conversion. A known counterexample remains a failure even if other checks are incomplete. Warnings do not independently establish or disprove equivalence. Required coverage MUST be checked separately from absence of findings.

An evidence record MUST bind source and candidate digests, canonical encoding versions, semantic model revision, observation relation, input domain, assumptions and their discharge, transformation identity/version and implementation digest, tool/model/configuration identity, target context where relevant, coverage, result, diagnostics and proof/counterexample references. Record resource and cancellation disposition and reviewer/approval reference where required. Evidence must be invalidated when any relevant bound material changes. A proposed persistent schema requires separate approval; this document does not define a new serialization format. Evidence authenticity and semantic validity are independent checks.

## 18. Mandatory acceptance scenarios

Each scenario MUST be implemented by the applicable owner before claiming the corresponding capability. These are required tests or proof obligations, not executed results. Fixtures must identify the exact semantic contract and expected disposition.

| ID | Scenario | Expected outcome |
|---|---|---|
| EQ-01 | Identical valid subjects under same model | Exact relation established by appropriate method |
| EQ-02 | Equal bytes under different semantic versions | No automatic equivalence |
| EQ-03 | Structurally valid candidate changes result | Counterexample or rejection |
| EQ-04 | Default empty full-verification report | Coverage gate rejects |
| EQ-05 | Missing required SSA evidence | Incomplete, not accepted |
| EQ-06 | Pass declares all analyses preserved but invalidates one | Descriptor rejection |
| EQ-07 | Pass success without equivalence evidence | Mandatory gate rejects |
| EQ-08 | Stale analysis after CFG mutation | Invalidate/recompute |
| EQ-09 | Unknown extension effects | Defer or reject mandatory obligation |
| EQ-10 | Dead result with observable I/O | Removal rejected |
| EQ-11 | Rewrite removes trapping overflow | Rejected under trapping semantics |
| EQ-12 | Floating-point reassociation under exact contract | Rejected unless established |
| EQ-13 | Signed zero or NaN observable difference | Detected |
| EQ-14 | Guarded specialization with false guard | Valid original path or explicit failure |
| EQ-15 | Empty input domain | Report vacuity and require justification |
| EQ-16 | Solver unknown | Incomplete |
| EQ-17 | Invalid proof certificate | Evidence rejected |
| EQ-18 | Counterexample from faulty encoding | Investigate encoding; no false proof |
| EQ-19 | Two approximate passes exceed total budget | Reject composition |
| EQ-20 | Reversed refinement direction | Reject relation mismatch |
| EQ-21 | Refinement removes required termination | Reject progress violation |
| EQ-22 | Quantum basis agreement but relative phase differs | Not sufficient for equivalence |
| EQ-23 | Controlled operation exposes previously ignored phase | Re-evaluate phase relation |
| EQ-24 | Measurement feedback dependency lost | Reject |
| EQ-25 | Routing changes logical mapping incorrectly | Reject |
| EQ-26 | Stale calibration-dependent evidence | Invalidate |
| EQ-27 | HDL pipeline violates latency contract | Reject |
| EQ-28 | AI quantization exceeds approved bound | Reject |
| EQ-29 | Distributed retry duplicates effect | Reject |
| EQ-30 | Remote timeout with unknown outcome | Incomplete; reconcile |
| EQ-31 | Target lacks mandatory capability | Explicit unsupported/admission failure |
| EQ-32 | Offline verification with local tool | No unauthorized network activity |
| EQ-33 | Proof contains secret | No unauthorized disclosure |
| EQ-34 | Budget exhausted during exploration | Resource-limited, no proof claim |
| EQ-35 | Cancellation during candidate verification | No accepted publication |
| EQ-36 | Parallel deterministic checks | Stable report ordering |
| EQ-37 | Artifact changed after proof | Reject stale evidence |
| EQ-38 | Statistical agreement only | No exact-equivalence claim |
| EQ-39 | Unknown mandatory future relation | Unsupported, no silent downgrade |
| EQ-40 | AOT target without runtime dependency | Preserve runtime-free contract |

## 19. Review, acceptance and maintenance

A design review MUST establish that every transformation has an owner, relation, observation model, assumptions, required evidence strength, failure policy and integration boundary. Implementation review MUST verify actual dependency direction, Safe Rust policy, checked resource accounting, deterministic diagnostics, coverage and invalidation. Release review MUST confirm that mandatory obligations were discharged for the exact published artifacts and supported configurations. A missing check cannot be waived by a contributor merely because tests pass. Exceptions require legitimate authority, explicit scope and documented risk; no exception may override the constitution.

Maintain a traceability record linking requirement to transformation, verification method, fixture, result and artifact. Changes to semantics, toolchain, dialects, target capabilities or approximation policy MUST trigger impact analysis and re-verification where relevant. Historical evidence remains historical, not proof of a changed subject. Regression fixtures SHOULD preserve minimized counterexamples without exposing confidential data. Report incomplete coverage honestly. Documented readiness is distinct from implemented or verified readiness.

## 20. Outstanding decisions and final declaration

The exact persistent evidence schema, relation identifiers, proof-provider interface, coverage-aware admission mapping, numerical error composition policies and domain-specific observation models require approval by their respective authorities. Reconcile the older semantic-model pipeline diagram with the canonical ZUIR pipeline through the authorized documentation process. Review the default-report coverage issue separately; this document does not modify the verifier. The inspected repository excerpts do not establish that all declared modules compile or that every semantic relation has an implementation. No executable tests or formal proofs were performed in preparing this specification.

Zamani MUST preserve computational meaning across supported realizations, or explicitly report why the required relation cannot be established. POCO-REAF is a semantic portability objective, not a license to weaken correctness, security, privacy or resource contracts. This specification remains proposed until approved through the repository governance process.
