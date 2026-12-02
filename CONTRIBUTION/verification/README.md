# Zamani Engineering Verification Standard

## 1. Document identity

| Property | Value |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/verification/README.md |
| Classification | Proposed normative engineering specification |
| Governing authority | Root `AGENTS.md` |
| Parent | `CONTRIBUTION/README.md` |
| Inspected baseline | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All existing and future computational domains and engineering artifacts |
| Audience | Owners, maintainers, implementers, researchers, reviewers and automated contributors |

This document defines verification obligations, not a new executable verification subsystem. It grants no repository, execution, disclosure or deployment permission. Its proposed procedures require approval under the existing governance model.

## 2. Purpose and constitutional authority

Verification MUST establish whether a precisely identified artifact satisfies precisely identified obligations under stated assumptions. It MUST NOT manufacture confidence from the existence of tests, comments, type declarations, tool output or an implementation's self-description.

Section 51 of `AGENTS.md` requires formal verification where the applicable component specification requires it, identification of proof assumptions, model and property, and distinction between verified, partially verified and unverified states. Sections 52–53 govern structured errors and explicit configuration. Applicable nested instructions MAY strengthen but MUST NOT weaken the constitution. Conflicts MUST be escalated to the authoritative specification owner; a verifier MUST NOT silently choose a new language semantics.

The handbook distinguishes evidence of correctness from permission to execute, feasibility, resource reservation and release approval. None implies the others.

## 3. Handbook composition and ownership

| Planned document | Exclusive procedural responsibility |
|---|---|
| `formal_verification.md` | Selection, construction and checking of formal models and proofs |
| `invariants.md` | Invariant identification, establishment, preservation and invalidation |
| `semantic_equivalence.md` | Observational equivalence and permitted refinement across transformations |
| `mathematical_correctness.md` | Mathematical models, numerical error and statistical claims |
| `proof_requirements.md` | Required proof scope, trusted base, certificates and review obligations |
| `verification_evidence.md` | Evidence identity, storage, validation, traceability and lifecycle |

These paths are planned by `CONTRIBUTION/ARCHITECTURE.md`; this document does not assert that the companion files already exist. Testing, benchmarking, security and quality procedures retain their own responsibilities. A shared evidence format MUST be agreed with those authorities rather than independently duplicated by every subsystem.

## 4. Repository authority and inspected boundaries

| Authority | Verification responsibility | Prohibited substitution |
|---|---|---|
| `AGENTS.md` | Mandatory engineering rules | Local convenience cannot waive obligations |
| `src/zuir/mod.rs` | Canonical ZUIR composition and child ownership | Root facade is not the verifier |
| `src/quantum/scheduling/mod.rs` | Scheduling composition, target-dependent timing and verification boundary | Candidate schedule is not proof of executable timing |
| `CONTRIBUTION/governance/authority.md` | Proposed authority and accountability procedures | Repository access is not review authority |
| `CONTRIBUTION/ARCHITECTURE.md` | Planned handbook organization | Planned files are not implemented capabilities |

The inspected ZUIR root explicitly separates verification, analysis, transformation and lowering algorithms from composition. It requires preservation of meaning or explicit rejection/permitted alternative when a target cannot realize required semantics. Its comments identify a dialect integration issue requiring reconciliation; the comment is not an independently reproduced build failure. The scheduling root distinguishes semantic computation, routing and timing, and forbids artificial machine-size ceilings. Its illustrative pipeline and qubit paths MUST be reconciled with the current canonical compiler and IR specifications before implementing adapters. This inspection is limited to retrieved relevant excerpts, not an exhaustive repository audit.

## 5. Normative vocabulary and claim boundaries

- **Obligation:** a requirement with an authoritative source, subject and acceptance predicate.
- **Model:** an explicit representation of relevant semantics and environmental assumptions.
- **Witness:** evidence supporting a property or demonstrating a counterexample.
- **Verification:** assessment of a claim against its declared predicate.
- **Validation:** assessment that inputs and models satisfy applicable contracts; not automatically proof of the resulting computation.
- **Certificate:** independently checkable evidence in a declared format; not necessarily a signature.
- **Trusted computing base:** all assumptions, tools, checkers and components whose correctness is relied upon.
- **Acceptance:** an authorized decision based on applicable obligations and evidence, distinct from proof construction.

A claim MUST state whether it is structural, semantic, mathematical, temporal, security-related, statistical, resource-related or another explicitly defined kind. These categories are extensible and not a closed domain enumeration.

## 6. Obligation discovery and traceability

Before implementation, enumerate applicable requirements from the constitution, nested instructions, approved architecture, semantic specifications, component contracts and file contracts. Record the source revision and exact requirement locator. Assign a stable obligation identity through the approved owning authority; do not derive semantic identity from file ordering or a machine address.

For each obligation record subject kind, property, quantification domain, preconditions, postconditions, relevant effects, dependencies, method, acceptance predicate, required evidence and invalidation triggers. Distinguish mandatory requirements from preferences and informative examples. Missing or contradictory requirements MUST be resolved before declaring readiness; an implementation MUST NOT define its own acceptance predicate merely to match observed behavior.

A requirement-to-evidence matrix MUST include negative and boundary behavior. An obligation marked not applicable MUST include an accountable scope justification. Unmapped mandatory requirements block the applicable acceptance gate.

## 7. Verification lifecycle

The proposed logical workflow is:

```text
resolve authority and subject revision
  -> enumerate obligations and assumptions
  -> validate model and input closure
  -> admit authorized verification work
  -> execute selected verification methods
  -> check witnesses and counterexamples
  -> reconcile coverage and dependencies
  -> issue scoped evidence and disposition
  -> independently review where required
  -> revalidate at integration or use
```

The sequence describes dependencies, not a mandatory synchronous implementation. Independent obligations MAY execute concurrently. Every stage MUST retain subject identity and configuration. Invalid model construction prevents dependent verification. Cancellation or budget exhaustion MUST preserve completed evidence without falsely completing outstanding obligations. Reverification after change creates a new assessment; it MUST NOT overwrite historical evidence as though it applied to the new subject.

## 8. Result semantics and aggregation

The following are proposed semantic dispositions, not existing Rust variants or a mandated shared enum:

| Disposition | Meaning |
|---|---|
| Verified | Required predicate established for the stated subject, model and scope |
| Refuted | Valid counterexample or decisive evidence establishes violation |
| Partially verified | Explicit subset established; remaining obligations unresolved |
| Unknown | Evidence insufficient, inconclusive or contradictory |
| Unsupported | Method or target explicitly cannot assess the required property |
| Resource limited | Assessment stopped by an identified resource constraint |
| Cancelled | Assessment stopped or cancellation observed according to the method contract |
| Failed | Verification infrastructure or input processing failed |
| Not applicable | Authorized scope determination excludes the obligation |

A timeout is not a counterexample; solver unknown is not proof; unsupported is not success. A verified subset MUST NOT erase a refuted mandatory obligation. Aggregation MUST preserve individual dispositions, coverage and causes. A mandatory gate passes only when every applicable mandatory obligation has acceptable current evidence under its approved predicate. A statistical acceptance predicate MUST NOT be relabeled universal mathematical proof. Infrastructure failure and property violation remain distinguishable even when both prevent acceptance.

## 9. Method selection and assurance

Choose methods according to property, model, risk, decidability, available resources and component specification. Structural checks establish representation invariants; type checking establishes only properties encoded by the type system; unit and integration tests establish observed behavior on selected cases; property-based tests and fuzzing explore generated cases; exhaustive checking establishes a property only over the explicitly exhausted finite domain; model checking and theorem proving establish claims under their model and assumptions; symbolic execution requires explicit path and theory coverage; statistical experiments establish claims with specified uncertainty.

A proof-producing solver's output SHOULD be independently checked when the required assurance calls for it. If a solver is trusted without a certificate, the trusted base MUST disclose that fact. Tool version, theory, flags, model translation and unsupported constructs MUST be recorded. A successful process exit is not sufficient evidence. Do not mandate a particular solver, cloud service or proof language without an approved component decision.

## 10. Semantic preservation across compiler boundaries

The canonical source-to-semantic-model-to-ZUIR-to-domain/target realization sequence MUST preserve required meaning. Each lowering or transformation MUST identify source and destination revisions, operation/type mappings, effects, resource and ownership obligations, target assumptions and allowed observational differences. Verify structural validity before interpreting semantics. Preserve source provenance for counterexamples and diagnostics.

Equivalence MUST be defined over observable behavior, including termination, exceptions, memory effects, I/O, nondeterminism, concurrency and domain-specific observations where applicable. Refinement is acceptable only where the authoritative contract permits it. A target inability to represent a required property MUST cause rejection or an explicitly permitted, verified alternative. A cost improvement, smaller circuit or successful backend compilation is not equivalence evidence.

Transformations MUST invalidate affected evidence and re-establish required invariants before publishing a verified artifact. Unchanged evidence MAY be reused only with a justified dependency closure and compatible checker/model identity. A mutable artifact MUST NOT retain an unconditional verified marker after mutation.

## 11. Domain-specific verification contracts

| Domain | Required scope when applicable | Insufficient evidence |
|---|---|---|
| Frontend | Complete token consumption, structural validity, resolved types/effects and diagnostic status | Recovered AST alone |
| ZUIR | Canonical identities, operand/result contracts, control flow, effects, dialect requirements and transformation legality | Successful serialization |
| Classical | Arithmetic semantics, overflow, aliasing, memory lifetime, concurrency and observable effects | Passing happy-path tests |
| Quantum | State/channel semantics, measurement, classical feedback, logical/physical mapping, timing and error bounds | Matching one sampled output |
| HDL | Bit widths, reset/clock behavior, temporal properties, synthesis correspondence and timing assumptions | Successful synthesis alone |
| AI/tensor | Shape, dtype, numerical tolerances, model identity, data assumptions and statistical evaluation | One accuracy number |
| Distributed | Message identity, ordering, failure model, partition behavior, authorization and recovery invariants | Single-node simulation |
| Hybrid | Cross-domain conversion, ownership, synchronization, feedback and composed effects | Independent component success |
| Runtime/HAL | Actual capability, isolation, resource and execution evidence, ABI and provider contract compatibility | Provider declaration |
| Danga/tooling | Input closure, artifact identity, reproducibility, trust, edit and transaction integrity | Cache hit or successful command exit |

Future domains MUST declare their observation model and verification authority before making correctness claims. The table is an applicability guide, not an exhaustive set of implementations or mandatory identical algorithms.

## 12. Mathematical and numerical evidence

Specify mathematical objects, units, dimensions, arithmetic domain, precision, rounding, overflow and exceptional values. Exact, bounded approximate and statistical claims MUST remain distinct. Numerical tolerances MUST follow the relevant error model and caller-approved accuracy contract; a universal epsilon is forbidden. Error propagation across composed operations MUST account for conditioning, correlation and rounding where relevant.

Quantum equivalence MUST distinguish unitary, channel and measurement semantics. Global phase equivalence is not a universal rule for every controlled or embedded context. Sampling-based claims MUST state the experiment, sample dependence assumptions, estimator, confidence procedure and stopping rule. QEC distance bounds MUST NOT be reported as exact distances. HDL timing evidence MUST bind the target and timing model. AI evaluation MUST identify dataset scope and uncertainty rather than claim universal correctness.

## 13. Security, privacy and sovereignty

Verification tools process potentially hostile models, source, proof objects and counterexamples. Validate untrusted representations before interpretation, use checked arithmetic and resource admission, isolate external tools, authorize each protected effect and prohibit implicit execution of embedded scripts. Safe Rust remains mandatory under the existing crate policy; external tools and dependencies require their own review.

Proofs and counterexamples can disclose private inputs, keys, source code or proprietary model structure. Store the minimum necessary evidence, redact before formatting, restrict access and explicitly authorize external processing. Do not transmit artifacts to remote solvers by default. Offline verification MUST remain available where a local equivalent exists. A missing remote verifier MUST produce an honest unresolved or unsupported result, not fabricated evidence. Verification MUST NOT introduce remote-disable mechanisms or weaken mandatory privacy policy.

## 14. Resource management and scalability

No arbitrary universal ceilings on program size, qubits, proof depth, participants, tensor dimensions, obligations or verification steps are permitted. Actual representational limits, algorithmic complexity, physical capacity and explicit invocation budgets MUST be documented. Absence of a configured budget does not imply infinite capacity.

Admit work against applicable memory, time, solver steps, proof size, storage, concurrency and external service budgets. Account for decoded data and nested work, not just compressed input size. Use iterative traversal or justified bounded recursion for hostile graph structures. Check arithmetic and conversions before allocation. Share aggregate accounting across workers; do not multiply a global budget by the number of tasks. Report the exhausted resource and unresolved scope. Never convert resource exhaustion into a semantic rejection or verified result.

## 15. Determinism, concurrency and cancellation

Bind evidence to immutable subject snapshots. Parallel workers MUST NOT publish results for a superseded revision as current. Use deterministic ordering for canonical evidence and diagnostics where specified; preserve actual causal order separately. Randomized methods MUST record seeds or replay information where possible, without exposing secret randomness. Reproducibility claims MUST identify platform and tool assumptions.

Cancellation MUST propagate through the existing operation authority and release local resources. A cancellation request does not prove remote solver termination. Track uncertain external outcomes and reconcile before reusing reservations or publishing completion. Do not hold shared locks across unbounded provider calls. Evidence publication MUST be atomic or explicitly report partial publication; incomplete evidence MUST NOT be treated as complete.

## 16. Evidence contract and invalidation

The following proposed logical record is not a frozen wire format:

```yaml
schema: proposed-verification-record
subject: {identity: required, revision: required, digest: required}
obligation: {identity: required, authority_revision: required, locator: required}
model: {identity: required, version: required, assumptions: required}
method: {identity: required, tool_version: required, configuration_digest: required}
coverage: {assessed_scope: required, unresolved_scope: required}
result: {disposition: required, predicate: required, evidence_refs: required}
resources: {budget_policy: required, observed_usage: required}
provenance: {dependency_closure: required, checker_identity: required}
review: {required_authority: required, disposition: required}
```

Placeholder values illustrate required fields and MUST NOT be accepted as actual evidence. The approved evidence authority MUST define canonical encoding, digest algorithms, identity mapping, compatibility, confidentiality and storage. Verify referenced evidence content and binding before acceptance. A signature establishes authenticity only under its trust model, not correctness. Invalidate or re-evaluate evidence when subject, assumptions, semantics, dependency closure, tool soundness, checker, configuration, target, calibration or required policy changes. Missing dependency information requires conservative invalidation.

## 17. Integration and implementation order

Implement independent foundational contracts before orchestration: identify existing owner types and errors; define approved obligation and evidence adapters; implement model validation; implement individual checkers; implement aggregation; integrate resource and cancellation services; connect stage gates; add persistence and review integration only where justified. Do not create a competing universal verifier or a second canonical IR. Each new file MUST specify dependencies, public API, invariants, failure modes, tests, integration and freeze criteria.

ZUIR verification belongs to its owning child subsystem, not its composition root. Quantum scheduling verification consumes candidate schedules and authoritative target/timing/resource evidence; it MUST NOT redefine quantum semantics or routing. Runtime verification MUST distinguish artifact validity from current authorization and actual provider enforcement. Danga MAY orchestrate approved verification commands but MUST NOT reinterpret solver or compiler semantics. Documentation-only tasks MUST NOT introduce executable implementation or alter CI without authorization.

## 18. Mandatory acceptance scenarios

Each applicable scenario requires an executable test, checked proof, reviewed analysis or other approved evidence appropriate to its predicate. Record non-applicability explicitly.

| ID | Scenario | Required observation |
|---|---|---|
| V01 | Missing mandatory obligation | Gate blocked |
| V02 | Contradictory authoritative requirements | Conflict escalated |
| V03 | Empty evidence collection | No verified claim |
| V04 | Valid counterexample | Refuted with scoped witness |
| V05 | Invalid counterexample | Rejected, no false refutation |
| V06 | Solver unknown | Unresolved, no success |
| V07 | Solver timeout | Resource-limited or method-specific unresolved result |
| V08 | Solver crash | Infrastructure failure retained |
| V09 | Partial proof coverage | Remaining obligations explicit |
| V10 | Proof for wrong artifact digest | Evidence rejected |
| V11 | Changed model assumption | Evidence invalidated |
| V12 | Changed dependency or checker | Revalidation required |
| V13 | Unsupported mandatory target property | Lowering rejected or approved verified alternative |
| V14 | Structural validity without semantic validity | Semantic gate blocked |
| V15 | Recovered parser output | No unconditional complete claim |
| V16 | Transformation changes observable effect | Equivalence rejected |
| V17 | Quantum sampling agreement only | No exact equivalence claim |
| V18 | QEC lower bound | Bound retained, not exact |
| V19 | HDL target timing changed | Timing evidence re-evaluated |
| V20 | Numerical overflow | Contract-defined failure or behavior |
| V21 | Statistical correlated samples | Assumption violation disclosed |
| V22 | Untrusted proof with malformed encoding | Structured rejection before checking |
| V23 | Oversized decoded proof | Admission/accounting failure, no panic |
| V24 | Deep cyclic dependency graph | Safe termination or explicit resource failure |
| V25 | Concurrent subject mutation | Stale result cannot authorize current artifact |
| V26 | Aggregate worker budget exhausted | No over-admission or false success |
| V27 | Cancellation during verification | Completed subset preserved, unresolved scope explicit |
| V28 | Remote cancellation uncertain | No claim of remote termination |
| V29 | Secret in counterexample | Protected handling and redacted diagnostics |
| V30 | Unauthorized remote solver | No external transmission |
| V31 | Offline local checker available | No mandatory remote dependency |
| V32 | Required checker unavailable | Gate remains unresolved |
| V33 | Signed but invalid proof | Rejected despite signature |
| V34 | Interrupted evidence publication | No complete record exposed |
| V35 | Unapproved waiver | Mandatory gate blocked |
| V36 | New domain extension | Explicit model and obligations, no closed-domain assumption |

## 19. Review, acceptance and maintenance

Before accepting a file or component, reviewers MUST confirm requirement traceability, model adequacy, trusted base, evidence integrity, coverage, negative cases, resource behavior, security, compatibility and actual integration. Independent review is required where the approved risk or component policy requires it. Reviewers MUST distinguish documentary readiness from executable verification. No document alone proves the implementation satisfies its requirements.

A verification report MUST identify inspected revision, commands actually run, tool versions, outcomes, skipped checks, unresolved obligations and limitations. Do not invent successful CI or test execution. Exceptions require explicit authority, bounded scope, rationale, compensating controls and re-evaluation conditions; they MUST NOT silently weaken constitutional rules. Retain historical evidence subject to approved retention and privacy policies. Reassess when defects, unsound tools, semantic changes or new target assumptions invalidate prior claims.

## 20. Completion and unresolved decisions

This handbook root is ready for approval only after its companion documents and cross-references are reconciled, the authority and evidence model is approved, and the acceptance scenarios are mapped to actual owners. Proposed disposition names, persistent schema, proof-tool selection, independent-review policy and evidence retention are not frozen interfaces. Actual verifier child APIs and nested instructions require inspection before implementation. No executable checks were run for this documentation-only revision.

The governing principle is that Zamani MUST preserve computational meaning and explicitly communicate the limits of its evidence across supported domains, targets and generations. POCO-REAF is a portability objective, not a claim of unlimited physical resources or universal decidability. Verification MUST remain honest, scoped, reproducible where possible, and subordinate to authorized engineering decisions.

Canonical document path: `CONTRIBUTION/verification/README.md`.
