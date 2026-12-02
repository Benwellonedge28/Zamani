# Zamani — Proof Requirements

Path: `CONTRIBUTION/verification/proof_requirements.md`  
Status: Proposed normative contribution specification; pending architectural acceptance  
Authority: Root `AGENTS.md`, applicable nested instructions and approved semantic/component specifications  
Implementation: Stable Safe Rust, repository MSRV and edition  
Objective: Program Once, Compile Once, Run Everywhere, Anywhere, Forever (POCO-REAF)

## 1. Purpose and scope

This document governs the sufficiency, admission, review and invalidation of proofs. It complements `formal_verification.md` (methods), `invariants.md` (properties), `semantic_equivalence.md` (relations), `mathematical_correctness.md` (mathematical models), and the planned `verification_evidence.md` (evidence lifecycle). It MUST NOT establish a competing IR, mathematical representation, resource manager, solver implementation or authorization authority. The terms MUST, SHOULD and MAY denote requirements, justified recommendations and permitted choices respectively. Requirements here are proposed until accepted through repository governance.

## 2. Repository authority and inspected baseline

Baseline: `86953f4af2459c3a3ebc598397e77fa47938c9af`. The target document was absent. Root AGENTS section 51 requires assumptions, model and property to be identified and incomplete verification distinguished. Inspected excerpts of `src/zuir/verify/full.rs` establish the existing eight-stage verification boundary; they expressly exclude complete SSA legality and arbitrary extension correctness. `src/quantum/error_correction/distance.rs` distinguishes exact distance, lower bound, upper bound, unverified, resource limited and cancelled. Its `is_verified` includes bounds; `is_exact` is the stronger predicate. Neither excerpt establishes that all algorithms compile or are sound. No executable tests were performed. Existing public APIs MUST NOT be changed merely to match conceptual terminology in this document.

## 3. Obligation admission

The semantic or component owner MUST enumerate mandatory properties before implementation. Each obligation MUST identify its originating requirement, subject, applicability predicate, model, assumptions, conclusion, quantification, observation boundary, required evidence strength and acceptance authority. A proof obligation is not a request for permission to execute. The following matrix establishes selection rules; concrete obligations remain with the owning specification.

| Claim | Minimum sufficient evidence |
|---|---|
| Universal safety | Sound derivation covering all admitted states and transitions |
| Termination | Well-founded progress argument under stated environment assumptions |
| Exact minimum | Attaining witness plus exclusion of every smaller admissible value |
| Lower bound | Sound exclusion of all values below the claimed bound |
| Upper bound on minimum | Admissible witness at or below the bound |
| Semantic equivalence | Both required directions of the specified relation, or a sound equivalent characterization |
| Refinement | Required directional simulation or trace inclusion, including progress obligations |
| Bounded safety | Exhaustive or sound symbolic coverage of the declared bound only |
| Statistical acceptance | Approved sampling model, decision rule and uncertainty evidence; not universal proof |
| Type-level guarantee | Demonstration that the actual type and construction boundary enforce the property |

A mandatory proof cannot be waived by a contributor, optimizer, provider or verifier. A proposed change to the requirement must follow governance and cannot retroactively relabel missing evidence as proof.

## 4. Proof statement and scope

A universal claim has the form `forall x in D: A(x) implies P(x)`. D, A and P MUST be defined in the authoritative semantics, not inferred from a solver's default arithmetic. A proof of this implication with inconsistent assumptions is logically vacuous; it MUST NOT establish executable feasibility. Establish nonvacuity separately where required. Existential claims require an admissible witness or a sound existence proof; existence does not establish uniqueness. Partial correctness does not imply termination. Safety does not imply liveness. A theorem about an idealized model is not a theorem about an implementation until a sound correspondence is established.

Each proof MUST bind the exact subject revision, semantic version, dependency closure, model translation, property identity and configuration. Target-independent claims MUST NOT inherit a particular device capacity or provider. Target-dependent claims MUST name the applicable capability snapshot and freshness conditions.

## 5. Assumptions and discharge

Maintain an explicit assumption ledger. Each entry identifies source, owner, scope, discharge method, dependencies and current status. Separate mathematical axioms, language guarantees, environment contracts, trusted implementation assumptions, empirical estimates and unverified hypotheses. A declared capability is not evidence that the environment satisfies it. Assumptions inherited from another proof require matching quantifiers, types, units, versions and scope. Circular assume-guarantee reasoning requires an independently justified induction or fixed-point rule; a cycle of declarations is insufficient.

At admission, every mandatory assumption MUST be discharged by current evidence or enforced by an authorized guard that dominates all dependent effects. A failed guard MUST prevent those effects. A conditional proof may remain useful without authorizing unconditional execution. Environment assumptions that may change during execution require monitoring or an explicit validity interval and safe response to invalidation. An unknown assumption MUST remain unknown.

## 6. Trusted computing base

Identify the checker, proof rules, model encoder, semantic translation, libraries, arithmetic implementation, compiler/runtime dependencies and any trusted external service on which the conclusion relies. Record exact identities and versions. Minimize the trusted base: prefer independently checkable certificates over accepting a complex search engine's assertion. Independence means a separately justified checking path, not running the same executable twice. A signature authenticates a statement's origin and integrity, not its mathematical truth. A reproducible result can still be wrong. Where certificate checking is unavailable, the owning policy must explicitly authorize the trusted method and record its limitations; otherwise the obligation remains incomplete.

## 7. Certificate and witness validation

Decode certificates as hostile data using bounded, checked parsing. Verify schema, subject and obligation binding, rule identifiers, premises, conclusion, dependency identities and completeness. Reject unsupported mandatory rules, missing premises, contradictory identities, invalid references and trailing data prohibited by the format. Check proof graphs without assuming acyclicity; permit cyclic reasoning only under an approved sound proof calculus. Never execute embedded scripts as a consequence of decoding. A witness MUST be validated against the original semantics, not only the transformed solver formula. For a counterexample, verify admitted inputs, assumptions, transition legality and actual property violation. A spurious abstract counterexample triggers refinement or an incomplete result, not a false refutation.

## 8. Sufficiency and coverage

Required obligations MUST be derived independently of the returned report. An empty report, default value, missing stage, skipped check, warning-free run or successful process exit cannot establish coverage. Match each required obligation to accepted evidence. Unknown applicability is not nonapplicability. A nonapplicable disposition requires a justified scope decision. A known violation remains a violation even when other obligations are incomplete. Preserve both findings. ZUIR consumers MUST inspect actual completed stages and required properties; `VerificationStatus::Valid` alone is insufficient for claims outside the integrated checks. The default report's empty issue list can yield Valid without completed stages; this is a review finding, not a change to the existing API.

## 9. Method-specific proof conditions

- Induction: establish base cases, preservation and the implication from invariant to desired conclusion; include exceptional and cancellation transitions.
- Deduction: check every inference against the selected calculus and discharge side conditions.
- SMT/SAT: record the actual query and encoding; unsatisfiability of the negated property under assumptions may establish the property only with sound translation and accepted solver evidence. Unknown is not unsatisfiable.
- Exhaustive search: establish enumeration completeness, sound pruning and checked counting; interrupted search cannot prove absence outside completed coverage.
- Model checking: identify transition relation, initial states, temporal semantics, fairness and finite bounds; bounded checking does not imply unbounded correctness.
- Abstract interpretation: establish sound abstraction and transfer functions, including widening and concretization; an overapproximation may prove safety but an abstract violation may be spurious.
- Numerical proof: use justified rounding/error bounds, interval enclosure or exact arithmetic as required; an approximate residual is not automatically a certificate.
- Testing: use tests to discover defects and corroborate proofs; finite samples establish universal claims only when the complete finite domain and checking soundness are demonstrated.

## 10. Composition and transformation

Proof composition MUST bind intermediate subjects and establish that conclusions satisfy downstream premises. A changed representation requires an approved correspondence relation. Proofs of individual compiler passes compose only if their semantic relations, preconditions and observation boundaries are compatible. Approximation bounds require a justified composition law, including amplification by later operations; do not simply add unrelated metrics. Preserve effects, errors, ownership, termination and required ordering. A pass descriptor declaring preserved analyses is not proof of preservation. A transformation that cannot discharge a mandatory obligation must be rejected or replaced by an explicitly admissible alternative. Candidate artifacts remain unpublished until the applicable acceptance gate completes.

## 11. Domain-specific obligations

| Domain | Required proof boundary when the corresponding claim is made |
|---|---|
| Frontend | Binding, typing and semantic translation preserve the authoritative source meaning; parser success alone is insufficient |
| ZUIR | Structural, CFG, type, effect, ownership, resource and dialect coverage; complete SSA and interprocedural claims need additional evidence |
| Classical | Exact arithmetic, overflow behavior, aliasing, memory and numerical semantics under the declared representation |
| Quantum | Valid state/channel model, measurement and classical feedback semantics, ancilla and entanglement obligations; global phase equivalence is context dependent |
| QEC | Stabilizer assumptions, phase conventions, normalizer and membership checks; exact distance requires a valid witness and exclusion of lower weights |
| Scheduling | Dependency, resource, timing and semantic preservation against the exact target snapshot; a planner result is not proof |
| HDL | Clock/reset assumptions, cycle or trace correspondence, defined unknown-state semantics and timing requirements |
| AI/tensor | Shape, dtype, numerical contract and effect preservation; empirical model quality is not universal correctness |
| Distributed | Failure model, membership, message ordering, quorum and fencing assumptions; local success does not establish global consistency |
| Hybrid/runtime | Cross-domain transfer, ABI, ownership and effect correspondence; actual provider enforcement is separate from proof of a model |
| Danga | Artifact identity and dependency closure; build reproducibility and signatures do not prove application semantics |

These are extensible categories, not a closed domain enumeration. A new domain MUST supply its own semantic model and proof obligations before claiming support.

## 12. Resources and cancellation

Use existing canonical resource and cancellation contracts. Admission MUST account for proof generation and checking separately, including decoded bytes, graph nodes, arithmetic bit complexity, solver memory, temporary storage, external jobs and diagnostics. Budget arithmetic MUST be checked. Reserve before allocation or dispatch where the owner supports reservation. No arbitrary global cap on proof size, qubits, states, workers or dimensions is permitted. Mathematical bounds and finite representation limits must be explicit and justified. Optional absent local limits do not override mandatory enclosing policy. Use iterative traversal or otherwise justified stack bounds for hostile depth. Cancellation MUST stop admission of new work, preserve only established evidence, release local reservations and report uncertain remote termination separately. A deadline is not a mathematical bound. Resource exhaustion never establishes a theorem.

## 13. Security, privacy and sovereignty

Proof input may contain private source, keys, proprietary constraints or sensitive counterexamples. Minimize data, enforce tenant and purpose isolation, and authorize external solver use before transfer. Offline checking MUST remain possible where the selected proof format and available local dependencies support it. No mandatory vendor or cloud account is introduced. External tools run with least privilege, explicit input/output boundaries and no implicit network or shell execution. Proof artifacts cannot grant permissions. Treat checker crashes, malformed outputs, revoked trust and compromised dependencies as operational or integrity failures, not mathematical refutations. Redact diagnostics without destroying the ability to distinguish incomplete evidence. Restrict access to unredacted witnesses; do not silently export them.

## 14. Evidence identity and invalidation

Bind evidence to canonical subject digest, obligation definition, semantic/model versions, assumptions, dependency digests, method and checker identity, relevant configuration and trust policy. Use the owning canonical serialization and digest contracts; do not invent a parallel format. Cache reuse requires all relevant identities to match or a sound compatibility proof. Changes to source, IR, semantics, model encoding, assumptions, target calibration, proof rules, checker trust or acceptance policy invalidate affected acceptance until re-evaluated. Historical evidence remains historical; revocation does not erase the record. Dependency invalidation MUST propagate transitively. Unknown dependency closure requires conservative recomputation. Publish evidence atomically with its binding; a partial write cannot be accepted. A digest alone does not establish authenticity or correctness.

## 15. Disposition and diagnostics

The following conceptual dispositions are not a new Rust enum: proven within scope, refuted, conditional, bounded/partial, unknown, unsupported, resource limited, cancelled, operational failure and justified nonapplicability. Exactness, coverage, evidence strength and operational completion are distinct dimensions. A completed checker may return unknown; a cancelled search may retain a previously established lower bound. Report the bound independently of the termination reason. Preserve canonical component status and stable diagnostic codes through adapters; never parse prose to determine acceptance. Include subject, obligation, missing assumption or failed rule, coverage, method and causal error without leaking secrets. Aggregate mandatory acceptance requires every applicable obligation to meet its required strength. Do not average proof statuses or hide a failed obligation behind a percentage.

## 16. Integration and independent implementation order

| Boundary | Producer | Consumer | Contract |
|---|---|---|---|
| Obligation | Semantic/component owner | Verification coordinator | Versioned property and applicability |
| Snapshot | IR/artifact owner | Model encoder | Immutable complete subject and dependency closure |
| Model | Domain adapter | Proof method | Sound correspondence and explicit assumptions |
| Certificate | Proof producer | Checker | Untrusted evidence bound to exact obligation |
| Finding | Checker | Existing verification coordinator | Typed result, scope and coverage |
| Budget | Resource authority | Producer/checker | Admission, accounting and cancellation |
| Evidence | Coordinator | Artifact/release gate | Accepted evidence and validity binding |
| Invalidation | Dependency/trust owner | Cache and gate | Revocation or changed dependency notification |

Implement independent obligation and evidence contracts first, using existing canonical identities. Then implement pure model validation and checker interfaces, domain adapters, resource-aware orchestration, persistence and finally integration facades. This is a dependency order, not authorization to create new files or duplicate existing contracts. Every proposed source file requires its own owner, imports, public API, errors, invariants, tests, compatibility and integration specification. Reconcile actual paths and nested AGENTS before implementation. No unsafe Rust or placeholder implementations. No dependency on a future unimplemented module merely to satisfy a directory diagram.

## 17. Review and acceptance procedure

The obligation owner establishes required strength; the proof producer supplies evidence; the checker establishes validity under the approved model; the acceptance authority evaluates coverage, assumptions, freshness and policy. These roles may be implemented by existing components but MUST remain distinguishable. Independent review is mandatory where the approved component or risk policy requires it. Review the original claim, not only the proof report. Verify the exact subject and dependency closure, check nonvacuity where applicable, replay or check the certificate, inspect limitations and record the decision. A reviewer cannot silently weaken the obligation. Rejected evidence remains traceable. Release admission requires current evidence and separate authorization; proof acceptance does not grant release permission.

## 18. Mandatory acceptance scenarios

These are required future tests or review cases, not executed results. Each scenario must be linked to the owning implementation and recorded with actual observed outcomes.

| ID | Stimulus | Required outcome |
|---|---|---|
| PR-01 | Empty default ZUIR report | Mandatory coverage not accepted |
| PR-02 | Missing required stage | Incomplete, not proven |
| PR-03 | Known violation plus deferred stage | Violation retained and missing coverage recorded |
| PR-04 | Unknown applicability | No nonapplicable shortcut |
| PR-05 | Contradictory assumptions | No feasibility claim from vacuous proof |
| PR-06 | Undischarged environment assumption | Conditional result only |
| PR-07 | Guard fails before effect | Effect prevented |
| PR-08 | Guard bypass path | Proof rejected for unconditional admission |
| PR-09 | Circular assumption dependencies | Reject unless sound cyclic rule established |
| PR-10 | SAT witness violates original property | Validated counterexample recorded |
| PR-11 | Spurious abstract witness | Refine or report incomplete |
| PR-12 | Solver unknown | No proof acceptance |
| PR-13 | Unsat result for unrelated query | Binding mismatch rejected |
| PR-14 | Bounded search completes | Only declared bound established |
| PR-15 | Search interrupted before lower weights excluded | No exact minimum |
| PR-16 | Valid logical witness without minimality | Upper bound only |
| PR-17 | Verified lower bound consumed as exact | Admission rejected |
| PR-18 | Certificate with unknown mandatory rule | Unsupported, no acceptance |
| PR-19 | Certificate subject digest mismatch | Integrity rejection |
| PR-20 | Signed invalid proof | Mathematical rejection |
| PR-21 | Missing certificate premise | Rejected |
| PR-22 | Hostile cyclic proof graph | Safe rejection or approved calculus handling |
| PR-23 | Oversized decoded proof | Explicit resource disposition |
| PR-24 | Arithmetic accounting overflow | Explicit error before unsafe allocation |
| PR-25 | Cancellation during checker | No fabricated completion |
| PR-26 | Remote cancellation unconfirmed | Remote state remains uncertain |
| PR-27 | Model translation changes | Affected cached acceptance invalidated |
| PR-28 | Checker trust revoked | Current acceptance re-evaluated |
| PR-29 | Dependency closure unknown | Conservative recomputation |
| PR-30 | Pass declares all analyses preserved | No proof inferred from declaration |
| PR-31 | Quantum phase equivalence used in controlled context | Context-specific obligation required |
| PR-32 | Statistical benchmark passes | No universal mathematical proof inferred |
| PR-33 | Local distributed invariant holds | No global claim without composition |
| PR-34 | Private witness sent to unapproved solver | Transfer prevented |
| PR-35 | Partial evidence persistence | No accepted artifact binding |
| PR-36 | Offline supported certificate | Check without implicit network |
| PR-37 | Proof accepted but release unauthorized | Release prevented |
| PR-38 | Two proofs with incompatible intermediate models | Composition rejected |

## 19. Completion and maintenance gates

A proof-requiring component is not ready until its obligations are enumerated, applicability is established, required evidence is accepted, assumptions are discharged, dependency closure is recorded and negative cases are tested. A design document alone does not satisfy these gates. Verify actual module paths, Safe Rust policy, formatting, compilation, relevant tests, Clippy and required feature configurations during authorized implementation. Report commands and outcomes accurately. Review proof changes as semantic changes when they alter accepted behavior. Preserve historical evidence and migration rules; do not reinterpret older certificates silently. No arbitrary fixed proof-count or line-count target determines quality.

## 20. Outstanding decisions and final declaration

The repository must approve the concrete obligation identity and evidence schema, accepted proof calculi, checker trust and independence policies, resource adapter contracts, evidence retention and revocation mechanisms, and coverage-aware ZUIR admission integration. This document does not assert these interfaces already exist. Full source inspection and nested instruction reconciliation remain implementation prerequisites. No code changes, tests, formal proofs or release authorization are claimed here. The governing principle is that proof strength, scope, assumptions and evidence must remain explicit throughout POCO-REAF; inability to establish a required property is never permission to change its meaning.
