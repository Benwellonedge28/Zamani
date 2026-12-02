# Quantum verification

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. It does not authorize new implementation, relocation or public API changes. Contributors MUST inspect actual source, manifests, module declarations, tests and approved interfaces before selecting implementation paths.

## 2. Responsibility

Establish evidence for structural, semantic and mathematical correctness. The owning component MUST publish its boundary and MUST NOT duplicate responsibilities assigned to other components.

## 3. Interface contract

- Inputs: Artifact, declared invariants, assumptions and verification budget.
- Outputs: Verification report with scope, evidence and unresolved obligations.
- Preconditions, ownership, units, representation versions and capability requirements MUST be explicit.
- Invalid, unsupported, cancelled and resource-limited operations MUST remain distinguishable from successful results.
- Exact Rust signatures and imports MUST be resolved from approved file-level contracts, not invented by this handbook.

## 4. Engineering requirements

Select verification methods appropriate to representation and scale. Distinguish proof, bounded checking, numerical evidence and sampling. Bind evidence to artifact identity and version.

First-party implementation MUST use Safe Rust unless an audited owner-approved exception applies. Canonical identities MUST be reused. Dependencies MUST follow the approved graph; adapters MUST isolate provider-specific representations.

## 5. Resources and execution

Resource-intensive operations MUST declare configurable or negotiated budgets, checked size calculations, cancellation boundaries and partial-result semantics. Arbitrary architectural ceilings are forbidden. Mathematical, protocol and representation bounds require justification. Parallel execution MUST define ordering and reproducibility guarantees; nondeterminism MUST be disclosed.

## 6. Integration and compatibility

The file-level specification MUST identify producers, consumers, exact paths, allowed imports, forbidden dependencies, failure propagation and version compatibility. Changes to shared contracts require review of all affected consumers. Unknown extensions MUST be preserved safely or explicitly rejected. Serialized artifacts MUST carry sufficient version and provenance information for their intended use.

## 7. Verification and acceptance

Test invalid artifacts and known counterexamples; ensure timeout or inconclusive checks cannot be interpreted as proof; preserve independent verification evidence.

Acceptance requires evidence tied to the reviewed commit, including relevant positive, negative, boundary and integration tests. Mathematical assumptions and numerical tolerances MUST be justified. A proposed test is not evidence of a passing test. Unsupported functionality MUST be reported explicitly.

## 8. Implementation sequence and review

Establish identities, errors, types, configuration and traits before dependent algorithms and adapters, subject to the actual dependency graph. Review each file contract before implementation. Record unresolved decisions and block affected implementation until resolved. Documentation-only assignments MUST NOT change executable code, manifests or workflows.

---

## 9. Repository-grounded authority and status

Baseline inspected: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. This extension is a proposed normative handbook contract, subordinate to root AGENTS.md, nested instructions and approved designs. Root instructions require independent mathematical reference cases, mandatory IR verification, approved equivalence models and formal verification where required. Inspection covered excerpts of the quantum IR, scheduling verification and resilience verification composition files. No child implementation or executable conformance is certified by this document.

`src/quantum/verification/mod.rs` was not found at the baseline. This handbook chapter is not a request to create that module. Existing verification authorities MUST remain in their respective components. Resolve historical import paths and verify module registration against actual source before implementation. A documented module name is not evidence of a working implementation.

| Authority | Obligation | Forbidden substitution |
|---|---|---|
| quantum::ir::validation (documented owner) | Structural and semantic validity of canonical IR | Target feasibility as semantic validity |
| quantum::frontend | External syntax, import fidelity, lowering obligations | Parser success as semantic proof |
| quantum::optimization | Transformation equivalence under declared assumptions | Lower cost as correctness |
| quantum::routing | Mapping legality, permutation and connectivity | Connectivity alone as equivalence |
| quantum::scheduling::verification | Structural, dependency, resource, timing and semantic verification | Planner success as executable schedule |
| quantum::error_correction | Code, decoder and distance claims | Decoder output as proof of correction |
| quantum::zqn | Noise/channel validity and uncertainty | Calibration estimate as exact channel |
| quantum::memory | State representation, allocation and numerical invariants | Valid buffer as valid quantum state |
| quantum::hardware | Capability, artifact admission and execution evidence | Provider success as mathematical proof |
| quantum::benchmarking | Experimental and statistical claims | Benchmark score as universal correctness |
| quantum::resilience::verification | Acceptance after adaptation, recovery and mitigation | Successful recovery as acceptance |
| ZUIR verification | Universal IR invariants at the universal boundary | Domain verifier as replacement for universal verification |

## 10. Verification requests and evidence contracts

Every verification request MUST identify the artifact and schema version, canonical semantic input, claimed property, equivalence model, applicable domain, assumptions, input constraints, verification method, target snapshot if relevant, policy version, resource budget, cancellation source and required evidence. These are conceptual fields, not new Rust signatures. Reuse owning component types; introduce local identities only for genuine verification-domain objects. Logical and physical qubit identities MUST use `crate::quantum::ir::qubit::{QubitId, PhysicalQubitId}`. Do not equate logical identities with physical positions or allocation indices.

The verifier MUST validate request completeness before expensive work. Evidence MUST bind the actual input and output content, property and assumptions, method and version, outcome, diagnostics, resource consumption and any counterexample. Content digests MUST use approved canonical encoding; digest equality is identity evidence, not a proof of correctness. External certificates require integrity, authenticity where applicable, schema compatibility and independent checking. A proof for a different artifact or weaker property MUST NOT be reused.

Distinguish at minimum the following conceptual outcomes (map to actual owning APIs): established, refuted, inconclusive, unsupported, invalid input, resource limited, cancelled and internal failure. Statistical support and bounded proof MUST retain their scope rather than being relabelled established universal correctness. A mandatory property with missing evidence blocks acceptance. Optional checks may be omitted only under documented policy, with omissions recorded. Unknown is not false and not true. Failure of a verifier is not a counterexample unless a valid witness establishes the violation.

## 11. Mathematical equivalence and proof obligations

Define the observable contract before selecting a method. For closed unitary circuits, equality up to a single global phase may be acceptable if the enclosing context cannot observe that phase. For controlled use of a subroutine, a phase on the controlled branch may become relative and observable; do not discard it without a contextual proof. Compare operators over the same ordered basis and input domain, not only their action on the all-zero state. For ancilla-assisted transformations, establish initialization, permitted entanglement, cleanup or discard semantics and the induced channel on visible resources.

For channels, compare the induced completely positive trace-preserving maps on the specified domain, including reference-system behavior when the contract requires it. For instruments, preserve both classical outcome probabilities and conditional post-measurement states. Equality of marginal output histograms does not establish instrument equivalence. For postselected computations, report success probability and conditional semantics separately. For dynamic programs, preserve reachable branches, feedback dependencies, classical effects and termination obligations. For timing-sensitive programs, preserve required timing and noise assumptions; abstract unitary equivalence alone is insufficient.

For approximate transformations, specify the norm or operational distance, domain, tolerance, confidence if statistical, and composition rule. A bound on selected expectation values does not imply a diamond-norm bound. Use a justified triangle inequality or stronger composition theorem when accumulating errors; do not reset the error budget at subsystem boundaries. Relative error near zero requires an explicit absolute-error convention. For unbounded or continuous-variable models, declare truncation, energy/domain assumptions and tail bounds. A finite cutoff is an approximation parameter, not a language ceiling.

Proof obligations MUST identify premises and conclusion, and whether the result is symbolic, exact finite, bounded, numerical or statistical. Use algebraic identities, stabilizer/tableau methods, decision diagrams, symbolic solvers or independently checked certificates where applicable. Exhaustive matrix comparison has exponential cost; use only under admitted resources. Solver timeout or unknown is inconclusive. Bounded model checking MUST report the bound and cannot establish unbounded correctness without an additional completeness argument. Randomized tests are useful for falsification, not universal proof.

## 12. Structural and semantic validation

Validate version and extension requirements, identities and references, operand/result types, arity, parameter domains, resource lifetime, region/block ownership, control-flow consistency, classical data dependencies and effects before downstream transformations. Apply dominance and SSA checks only where the actual representation requires them. Validate quantum resource use against the declared model rather than imposing a universal circuit-only interpretation. Reject unknown required operations unless a supported semantic extension establishes their meaning. Preserve optional metadata according to its schema.

Validation MUST be read-only with respect to the artifact under test. A repair is a separate transformation that creates a new candidate and requires verification again. Do not silently normalize malformed values or delete unsupported operations to make a verifier pass. Diagnostics MUST identify the violated property and stable location/identity, with bounded diagnostic output and deterministic ordering where requested. An invalid reference MUST be rejected before dereference or allocation based on it.

## 13. Numerical and statistical verification

Use shared numerical policies from the authoritative component. Validate finite values before arithmetic, use checked dimension and byte calculations, and reject invalid probability, norm, trace and positivity claims. For a pure state, test normalization within a justified tolerance; for a density operator, test Hermiticity, trace and positive semidefiniteness using a method whose error bounds are declared. For a channel, verify complete positivity and trace preservation (or explicitly declared trace-nonincreasing instrument behavior). A small negative eigenvalue within numerical uncertainty must be reported according to the policy, not silently repaired. If the check cannot distinguish numerical error from invalidity, return inconclusive.

Independent reference cases SHOULD include analytic one- and two-qubit states, noncommuting gate sequences, entangled reference systems, known channels, and deliberately invalid matrices. A reference implementation MUST NOT merely call the same kernel under test. Specify basis order, complex conjugation, precision, units and tolerance derivation. Test cancellation and overflow before allocation of dense operators. Floating-point agreement is numerical evidence, not exact algebraic identity.

For sampled results, define the estimand, sample unit, dependence structure, confidence method, missing-data policy, stopping rule and multiplicity correction where applicable. Record raw counts, failed trials and effective sample size assumptions. Confidence intervals are not proof probabilities. Do not treat repeated shots from correlated circuits or drifting devices as independent without justification. An insufficient sample is inconclusive; do not increase shots beyond authorized budgets. Mitigated quasi-probabilities MUST be distinguished from physical probabilities, with uncertainty and estimator assumptions retained.

## 14. Transformation and execution gates

Each transformation MUST declare input invariants, output invariants, preservation obligations and verification method. Verify input before transformation, stage candidate output, verify candidate, then publish only after all mandatory gates pass. If a transformation fails or is cancelled, preserve the last accepted artifact and report partial work without promoting it. Revalidate dependent evidence when the artifact, mapping, calibration, capabilities, policy or relevant assumptions change.

Routing verification MUST reconstruct the logical-to-physical mapping history, check occupancy and directed connectivity, and verify inserted SWAPs or equivalent permutations against the final measurement interpretation. Scheduling verification MUST independently check operation coverage, precedence, resource capacities, exclusivity, timing alignment and semantic preservation. Dynamic feedback constraints must remain conditional until resolved. A schedule verified under one hardware snapshot MUST NOT be assumed valid after incompatible changes. Resource feasibility is not proof of semantic equivalence.

Hardware admission MUST verify artifact identity, compatibility, capabilities, authorization and applicable safety constraints. Execution results MUST be linked to the admitted artifact and attempt, with explicit partial, failed, cancelled or uncertain completion. Verification of a local simulator does not establish the correctness of a remote physical execution. Do not claim arbitrary quantum-state inspection on hardware that exposes only measurement outcomes.

## 15. Existing scheduling and resilience verification contracts

The inspected scheduling composition file documents five independent dimensions: structural, dependency, resource, timing and semantic. It distinguishes timing-only artifacts from semantic operations and static DAGs from dynamic dependencies. Contributors MUST preserve these distinctions. For V operations and E dependency edges, aim for O(V+E) dependency traversal; use resource-indexed interval checks rather than dense resource-by-time matrices unless explicitly justified. These are design targets, not measured performance claims. Disabled checks in specialized analysis do not authorize execution without mandatory verification.

The inspected resilience verification composition file documents `invariant.rs`, `semantic.rs`, `result.rs`, `confidence.rs`, `provenance.rs`, `acceptance.rs` and `verifier.rs`. The following responsibilities are proposed handbook guidance consistent with that composition, not verified signatures:

| File | Required contract |
|---|---|
| invariant.rs | Evaluate declared execution invariants; identify failed and unknown obligations |
| semantic.rs | Check preserved computation under the approved equivalence model |
| result.rs | Validate result shape, attempt identity, completeness and declared numerical/statistical semantics |
| confidence.rs | Evaluate evidence sufficiency under the applicable uncertainty model |
| provenance.rs | Bind evidence to artifact, attempt, configuration and resource snapshot |
| acceptance.rs | Apply mandatory policy gates; never convert missing evidence into success |
| verifier.rs | Coordinate immutable verification requests and aggregate dimension outcomes without concealing failures |
| mod.rs | Compose modules and selective public exports; no verification algorithms |

Recovery, mitigation, decoding and backend success do not establish acceptance. Degraded acceptance requires explicit authorization, a compatible semantic contract, recorded degradation and satisfied mandatory safety gates. Confidence cannot override a failed invariant. A retry or adaptation invalidates evidence affected by the change. Verification MUST not silently execute additional recovery actions, acquire provider credentials or transmit evidence externally.

## 16. Resources, cancellation, security and reproducibility

Verification may itself be computationally expensive. Estimate work, memory, certificate size, solver steps, communication and diagnostic output before admission. Intersect caller, deployment and security budgets with actual capability limits. Use checked arithmetic, streaming or partitioned checking where valid, bounded queues, backpressure and explicit reservations. No arbitrary global maximum qubits, proof steps, circuit depth, shots or verification time may be introduced. Representation overflow is a structured failure, not an architectural ceiling. An absent caller limit does not imply infinite resources or authorization to consume them.

Poll cancellation at documented safe boundaries, including expensive solver and matrix operations where the selected implementation permits it. Cancellation requested is distinct from cancellation acknowledged. Release owned resources on all supported exit paths. Partial evidence MUST be labelled and cannot satisfy an unfinished mandatory property. Parallel checking MUST preserve stable report ordering and disclose numerical reduction differences. Deterministic replay requires recorded inputs, method/version, configuration, explicit random streams and relevant environment assumptions; real quantum outcomes are not deterministic merely because a seed is supplied.

Treat artifacts, proof certificates, extensions, solver output and remote observations as untrusted. Validate lengths, recursion, counts, identities and schema before expensive parsing. Do not execute certificate-supplied code or allow it to select arbitrary network destinations. Isolate external solver/provider adapters under approved capabilities and resource policy. Safe Rust is mandatory under the governing rules; dependency safety and sandboxing require separate review. Local diagnostics are distinct from external telemetry. Redact secrets and unnecessary program data, and obtain authorization before external transmission. Evidence retention and deletion follow applicable policy. No hidden remote verification service or mandatory online dependency may be introduced.

## 17. Integration, compatibility and independent implementation order

Before implementing a verifier, inspect the actual owning component, nested AGENTS.md, approved design, existing tests and consumers. Record exact source path, public interface, allowed imports, forbidden dependencies, input/output ownership, failure propagation, resource model, serialization and integration tests. Do not add a top-level verification module solely because this chapter exists. Preserve existing public APIs; reconcile conflicts through an approved architectural decision. Version evidence schemas independently of compiler releases where the owning design requires it. Unknown mandatory proof formats must be rejected; optional extensions may be preserved without claiming their properties are established.

Recommended dependency order, subject to actual imports: canonical identities and errors; property/assumption vocabulary; configuration and resource contracts; immutable request and evidence models; independent mathematical primitives; structural validators; specialized semantic/numerical/statistical verifiers; aggregation and acceptance; adapters; persistence; facade registration; integration and regression tests. Complete each independent file before dependent files. Avoid cyclic dependencies between verification and producers: producers expose immutable artifacts and contracts; verification consumes them; orchestration invokes verification. A verifier MUST NOT depend on a producer's private success flag as its correctness oracle.

## 18. Mandatory verification scenarios

The following are required test obligations where applicable, not executed tests. Each test contract MUST identify fixture, expected outcome, oracle, resource conditions and relevant component. Use independently derived expected values rather than copying implementation output.

| ID | Scenario | Required outcome |
|---|---|---|
| QV01 | Duplicate canonical identity | Reject before downstream use |
| QV02 | Dangling operand or resource reference | Structured invalid-artifact diagnostic |
| QV03 | Unknown required semantic extension | Unsupported or invalid; no silent deletion |
| QV04 | Invalid control-flow target | Reject with location |
| QV05 | Use after resource release | Reject under declared lifetime rules |
| QV06 | H followed by H | Identity under declared basis and precision |
| QV07 | Noncommuting gate order changed | Counterexample or failed equivalence |
| QV08 | Global phase in closed unitary | Accept only under phase-insensitive contract |
| QV09 | Same phase inside controlled branch | Detect observable relative-phase change |
| QV10 | Ancilla left entangled when cleanup required | Reject preservation claim |
| QV11 | Same histogram, different conditional states | Reject instrument equivalence |
| QV12 | Invalid postselection probability | Reject or inconclusive according to evidence |
| QV13 | Nonfinite matrix element | Reject before numerical kernel |
| QV14 | Unnormalized pure state | Reject outside justified tolerance |
| QV15 | Non-Hermitian density operator | Reject outside justified tolerance |
| QV16 | Negative density eigenvalue | Reject or inconclusive within uncertainty |
| QV17 | Non-CP map | Reject channel claim |
| QV18 | Trace-changing map claimed TP | Reject channel claim |
| QV19 | Approximation exceeds cumulative budget | Reject candidate |
| QV20 | Solver returns unknown | Inconclusive, never proof |
| QV21 | Bounded check without completeness argument | Report bounded scope only |
| QV22 | Mapping collision | Reject routing candidate |
| QV23 | Wrong final measurement permutation | Reject semantic preservation |
| QV24 | Dependency inversion | Reject schedule |
| QV25 | Overlapping exclusive reservations | Reject schedule |
| QV26 | Unresolved dynamic feedback | Do not claim unconditional readiness |
| QV27 | Changed calibration invalidates assumptions | Revalidate affected evidence |
| QV28 | Backend success with incomplete results | Not accepted as complete |
| QV29 | High confidence with failed invariant | Not accepted |
| QV30 | Correlated observations analysed as independent | Reject unsupported statistical claim |
| QV31 | Insufficient samples | Inconclusive under policy |
| QV32 | Certificate for different artifact | Reject evidence binding |
| QV33 | Oversized certificate or matrix dimension overflow | Reject before expensive allocation |
| QV34 | Cancellation during verification | Partial/unaccepted report and resource cleanup |
| QV35 | Parallel report ordering | Stable order under deterministic contract |
| QV36 | Unsupported proof schema | Explicit unsupported result |
| QV37 | Unauthorized external evidence transfer | Deny without transmission |
| QV38 | Recovery success with stale verification evidence | Block acceptance pending revalidation |
| QV39 | Independent oracle deliberately disagrees | Detect failure; do not weaken test |
| QV40 | Verification disabled for analysis | Candidate remains non-executable until mandatory gates pass |

## 19. Acceptance evidence and review

A review dossier MUST include baseline and candidate identities, applicable instructions, exact inspected files, property register, assumptions, selected methods and rationale, independent reference cases, results and counterexamples, numerical/statistical limitations, resource measurements, cancellation behavior, compatibility and security review, unresolved obligations and applicable CI evidence. Record commands actually executed and their results; list unexecuted commands separately. Compilation, formatting, linting, unit tests and integration tests are distinct evidence classes. Use the actual Cargo configuration and workflows to select commands. Never weaken tests or checks to obtain a passing result.

Acceptance is scoped to the declared property, artifact, model, conditions and evidence. A verified circuit is not a verified compiler; a verified compiler transformation is not a verified physical execution. A benchmark is not proof of all possible inputs. Production readiness requires integration, security, resource, reliability, performance and maintainability evidence in addition to correctness. Mandatory missing or inconclusive evidence blocks the affected claim. Any exception must follow the governing authorization policy and must not misrepresent the result.

## 20. Open decisions and final declaration

The baseline inspection did not establish the complete child module inventory, exact verifier signatures, nested instructions, registration of all documented IR validation modules, or compilation status. Historical references to `quantum::simulator` and `quantum::qec` in the IR documentation require reconciliation with actual module paths. The scheduling and resilience composition contracts are documented, not independently tested. No top-level verification implementation is proposed by this chapter. Exact proof formats, numerical tolerances, supported equivalence models and solver integrations must be established by their owning approved designs before implementation.

Contributors MUST preserve POCO-REAF by making verification extensible across computational models and technologies, without weakening semantic guarantees or introducing artificial machine-size ceilings. This chapter establishes contribution obligations only. It does not certify any existing implementation, authorize source changes, or replace the repository's constitutional approval process.

End of `CONTRIBUTION/components/quantum/verification.md`.
