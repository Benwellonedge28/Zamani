# Zamani Formal Verification Specification

## 1. Document identity

| Property | Value |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/verification/formal_verification.md |
| Classification | Proposed normative engineering specification |
| Governing authority | Root AGENTS.md |
| Parent | verification/README.md |
| Inspected commit | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | All existing and future computational domains |

This specification grants no execution, repository modification or release authority. MUST denotes a mandatory requirement upon adoption, SHOULD a justified default and MAY a permitted alternative. Existing approved specifications prevail; conflicts require resolution by their owner.

## 2. Purpose and boundaries

Formal verification MUST establish a defined property of a defined subject under explicitly identified assumptions and semantics. Section 51 of AGENTS.md requires formal verification where the relevant component specification requires it. This handbook does not mandate one solver, logic, language, vendor or proof format for all components. It does not claim that every program property is decidable. A verified property MUST NOT be advertised as complete program correctness.

The parent verification standard owns general lifecycle and disposition. The planned invariants, semantic equivalence, mathematical correctness, proof requirements and verification evidence documents own their respective specialized policies. This document owns construction, discharge and checking of formal obligations. It MUST NOT establish a duplicate semantic model, IR, resource manager or authorization service.

## 3. Inspected repository authorities

| Authority | Integration contract |
|---|---|
| AGENTS.md section 51 | Identify assumptions, model and property; distinguish incomplete verification |
| src/zuir/mod.rs | Canonical IR composition; declares verify namespace |
| src/zuir/verify/mod.rs | Facade; reexports verify_full, FullVerificationInput, FullVerificationReport, VerificationIssue, VerificationSeverity, VerificationStage and VerificationStatus |
| src/quantum/scheduling/verification/mod.rs | Candidate schedule verification independent of planner; structural, dependency, resource, timing and semantic layers |
| verification/README.md | Archived handbook parent; proposed general verification policy |

The ZUIR facade declares structural, control_flow, dominance, types, effects, ownership, resources, dialects and full submodules. Each owns its algorithm; full orchestrates existing stages. Dominance does not alone prove SSA legality. A declaration is not evidence that a child compiles or proves a property. The previously requested src/zuir/verification/mod.rs is not the canonical path. The actual facade is src/zuir/verify/mod.rs. Do not invent paths or replace existing public status types with handbook labels. Inspect child implementations and applicable nested instructions before implementing an adapter. This inspection is selective and does not establish build readiness.

## 4. Obligation definition

Every obligation MUST bind an authoritative requirement identifier and revision, canonical subject identity and content digest, model revision, property, quantified variables and domains, assumptions, permitted observation model, verification method and acceptance rule. A requirement without an executable predicate or mathematically reviewable proposition MUST be escalated rather than replaced by a convenient weaker property.

Separate safety (bad states cannot occur), liveness (specified progress occurs under stated fairness), refinement, equivalence, termination, resource bounds, confidentiality and numerical error. Proving one does not discharge another. Quantification over a finite word width MUST NOT be reported as quantification over arbitrary integers. An obligation concerning one target MUST NOT be promoted to all targets without a portability argument.

Each assumption MUST identify its source, enforcement point, scope and invalidation condition. An assumption may be a caller precondition, established invariant, environmental contract or explicit abstraction hypothesis. An unchecked assumption remains conditional; it is not a proven fact. Contradictory assumptions MUST be investigated before a vacuous theorem is accepted.

## 5. Model construction and soundness

The semantic authority defines observable behavior. The verifier translates that behavior into a suitable formal model without changing required semantics. The encoding MUST document preservation of types, numeric widths and overflow, ownership, aliases, effects, exceptional termination, nondeterminism, time, external calls and domain-specific operations wherever relevant.

For a safety proof using an overapproximation, every relevant concrete behavior MUST be represented in the abstract model. A counterexample in the abstraction may be spurious and requires concretization. An underapproximation may find real violations but cannot establish universal absence. Abstraction refinement MUST retain the original property and record each changed model. A solver cannot establish encoding soundness merely by solving the encoded formula.

Unsupported constructs MUST be rejected or explicitly modeled with justified conservative semantics. Uninterpreted functions MUST NOT accidentally imply purity, determinism or equality of results when the source contract permits effects or nondeterminism. External contracts MUST bind the provider version and applicable guarantees. Unknown behavior MUST NOT be encoded as a successful no-op.

## 6. Verification condition generation

Given assumptions A, transition relation T and property P, construct obligations whose validity implies the required property under the declared model. For a state invariant I, establish initialization Init => I and preservation I(s) and T(s,s') => I(s'). Include all modeled error, cancellation, recovery and concurrent transitions. For an operation contract, establish its preconditions at each call and prove its postcondition for applicable exits. For total correctness, add a termination argument such as a well-founded ranking function.

A condition generator MUST preserve provenance from the source requirement and canonical operation identifiers to the generated formula. Generated symbols MUST have collision-free scoped identities. Fresh variables MUST not capture existing bindings. Substitution MUST be type-correct and respect quantifier scope. Formula simplification MUST preserve the relevant logical relationship. When formula generation itself is trusted, record it in the trusted base; when verified, bind its proof to the actual generator revision.

For modular proofs, imported contracts are assumptions until their own obligations are discharged or explicitly accepted as trusted. Cyclic dependencies MUST use a sound mutual-induction or fixed-point argument; mutually citing unproven conclusions is prohibited.

## 7. Method selection

| Method | Suitable claim | Required qualification |
|---|---|---|
| Type-level proof | Properties enforced by the type system | Language and compiler assumptions; no blanket functional correctness |
| Deductive verification | Contract validity under axioms | Discharged conditions and trusted axioms |
| Model checking | Temporal or state-space property | State abstraction, fairness, exploration completeness |
| Bounded model checking | Absence or presence within a bound | Explicit bound and completeness justification if generalized |
| Symbolic execution | Path constraints and feasible violations | Path coverage, loop handling, external model |
| SAT/SMT | Satisfiability of an encoded formula | Logic, encoding, solver outcome and evidence |
| Interactive theorem proving | Checked proposition | Kernel, axioms, theorem statement and proof dependencies |
| Translation validation | Correctness of a particular transformation | Exact input/output identity and relation |
| Property-based tests | Empirical violations or supporting evidence | Sample population and coverage; not universal proof |

Method choice MUST be justified by claim, risk, model fidelity and available resources. A fallback MAY provide weaker evidence but MUST retain its actual assurance classification. A timeout MUST NOT silently switch a mandatory proof into an accepted test result.

## 8. Solver protocol and result interpretation

Solver adapters MUST negotiate supported logics, theories, features, incremental contexts, proof production and model extraction before submitting obligations. No solver-specific data type may become canonical Zamani semantics. Requests MUST use immutable obligation identity and explicit configuration. Responses MUST bind request identity, context revision and provider identity.

For checking A => P by refutation, submit A and not P. SAT indicates a satisfying assignment to the encoded violation; validate its mapping to the subject before declaring a concrete defect. UNSAT supports validity in the encoded model subject to soundness and applicable certificate/trust policy. UNKNOWN is inconclusive. Protocol error, malformed output, unsupported logic, cancellation and resource exhaustion are separate operational outcomes. For a direct satisfiability obligation, SAT has a different meaning; adapters MUST preserve query polarity.

SMT-LIB 2.7 provides informative protocol guidance (https://smt-lib.org/papers/smt-lib-reference-v2.7-r2025-04-09.pdf, section 4.2.5). It is not a mandatory dependency. Incremental push/pop and assumptions MUST preserve context separation; stale models and proofs MUST be rejected. Unsatisfiable cores identify an inconsistent subset, not a complete independently checked proof or necessarily a minimal subset.

## 9. Certificates and trusted base

A proof certificate MUST bind the exact proposition, assumptions, encoding revision, proof format/version and subject digest. A checker MUST validate syntax, references, inference rules, axiom admission and final conclusion. Unknown mandatory rules, missing dependencies and unchecked proof holes MUST prevent a fully checked classification. A signature authenticates evidence origin but does not prove the theorem.

The trusted computing base MUST enumerate semantic definitions, translations, proof kernel/checker, trusted axioms, relevant compiler/runtime assumptions and external dependencies. Report whether evidence is independently checked, solver-reported or conditional on a trusted component. Independent checking SHOULD use a smaller trusted base than proof production where practical. Different solver brands do not guarantee independence if they share the same faulty encoding.

Proof dependencies MUST form an explicitly justified derivation. A cached theorem requires matching identity and compatible trust policy. Imported axioms require approval by the semantic authority; arbitrary axioms added to make a proof succeed are forbidden. Proof scripts MUST NOT silently use admission or placeholder commands to satisfy mandatory gates.

## 10. Counterexample lifecycle

A counterexample MUST record the violated obligation, model revision, relevant assignments or trace, assumptions, scope and reproducibility conditions. Validate it against the original encoded formula and, when feasible, replay or concretize it against canonical semantics. Distinguish confirmed violations from abstraction artifacts and unvalidated witnesses. If concretization fails, record why; do not discard a potentially real violation without review.

Minimization MAY reduce witnesses while preserving the violation. It MUST NOT erase relevant concurrency order, timing, input constraints or environmental conditions. Sensitive witness values MUST remain in authorized local evidence storage; exported records use approved redaction and references. Regression tests SHOULD be derived from confirmed defects without confusing the regression test with the original proof.

## 11. Compositional and concurrent verification

Specify component rely/guarantee conditions, ownership transfer, synchronization and observable effects. Check that each caller satisfies the callee assumptions, that discharged guarantees match actual contract revisions and that composition does not introduce interference. Local invariants alone do not establish deadlock freedom, global progress or distributed consistency.

Concurrent models MUST name the memory model, atomic ordering, scheduling assumptions and permitted interleavings. Partial-order reduction requires a justified independence relation. Fairness assumptions for liveness MUST be explicit. Distributed proofs MUST state failure models, partition behavior, clock assumptions, quorum conditions and whether Byzantine behavior is included. A proof under crash-only failures MUST NOT be marketed as Byzantine tolerance.

## 12. Domain-specific obligations

| Domain | Required modeling concerns when applicable |
|---|---|
| Frontend | Grammar interpretation, binding, type and effect preservation |
| ZUIR | Structural references, control flow, dominance, ownership, effects and dialect legality; no implied complete SSA proof |
| Classical | Arithmetic semantics, bounds, aliasing, termination and observable effects |
| Quantum | Linear operators/channels, measurement distributions, classical feedback, permitted phase equivalence and resource identity |
| Quantum scheduling | Structural validity before dependency/resource/timing/semantic checks; dynamic readiness and target snapshot |
| HDL | Clock/reset semantics, bit widths, temporal properties and synthesis equivalence |
| AI/tensor | Shape constraints, numerical model, operator equivalence and explicitly scoped robustness claims |
| Hybrid | Cross-domain value conversion, synchronization, effects and preservation of required semantics |
| Distributed | Fault model, message ordering, consistency, safety and liveness |
| Backend/ZHAL/ZUR | Target lowering, ABI, capability, isolation and actual provider evidence |
| Danga/tooling | Transaction invariants, artifact identity, authorized effects and state transitions |

Quantum statistical agreement from sampled shots is not exact operator equivalence. HDL bounded simulation is not an unbounded temporal proof. AI benchmark accuracy does not prove robustness. Hardware feasibility and physical execution remain separate from symbolic resource-intent verification.

## 13. POCO-REAF and transformation verification

Preserve universal computational meaning across the approved source-to-semantic-model-to-ZUIR-to-domain-IR-to-target pipeline. Each transformation MUST identify its input and output snapshots, semantic relation, permitted refinements and observable effects. The compiler MUST invalidate affected proofs after modification unless an approved preservation argument establishes continued validity.

Target-independent proofs MUST NOT embed device counts, vendor capabilities or fixed machine sizes. Target-specific assumptions belong in target-specific obligations. A target that cannot realize a mandatory property MUST be rejected or use an explicitly authorized semantics-preserving alternative. A proof of abstract meaning does not guarantee available hardware, resources or authorization. Runtime-free AOT artifacts MUST retain applicable proof obligations without requiring an unnecessary online verifier or mandatory ZUR service.

## 14. Resource and cancellation contracts

Proof search can be exponential, undecidable or limited by memory. Admission MUST consider formula size, expanded terms, graph edges, proof bytes, solver memory, CPU, elapsed time and concurrent work as appropriate. Budgets MUST come from explicit invocation/deployment policy and actual capacity; no arbitrary universal program or qubit ceiling. Absent policy limit does not promise infinite resources. Arithmetic for sizes and accounting MUST be checked. Reserve before large allocations; charge actual expanded work, not only compressed input bytes.

Iterative traversal or bounded explicit work stacks SHOULD be used for untrusted proof graphs. Shared subproofs SHOULD avoid repeated expansion; reject cyclic derivations unless the proof calculus explicitly supports and checks them. Cancellation MUST stop admission of new work, propagate to providers and release local reservations. Remote cancellation request is not confirmation of termination. Late completions MUST NOT overwrite a superseded or cancelled assessment. Return explicit incomplete evidence and cleanup state. No arbitrary proof-search bound may be presented as a semantic limit.

## 15. Security, privacy and sovereignty

Proof terms, solver scripts, certificates and provider responses are untrusted input. Parse inertly before any authorized execution; validate schemas, references and lengths. Invoke providers through safe typed interfaces with explicit capabilities. No implicit shell interpolation, network upload, dependency installation or hidden background execution. Apply least privilege and isolation. Safe Rust remains mandatory; external unsafe dependencies require applicable review and cannot bypass crate-level forbid(unsafe_code).

External processing requires explicit consent and authorization. Avoid sending proprietary formulas or secrets to remote services by default. Local verification SHOULD remain available where technically possible. Tool credentials, witness values and private input MUST NOT leak through diagnostic, cache or telemetry channels. Proof checking must not authorize executing the subject artifact. Verification provider registration is not proof of isolation or correctness. Preserve portable evidence and versioned checker inputs without mandatory central authority.

## 16. Interface and integration sequence

The following are proposed logical contracts, not new Rust type declarations. Reuse canonical types and actual owner modules after inspecting their definitions. Adapters MUST map all native statuses without losing incomplete or unsupported states.

| Contract | Required input | Required output / failure |
|---|---|---|
| Obligation construction | Approved requirement, immutable subject, semantic model | Typed obligation or unresolved requirement |
| Encoding | Obligation, logic capability, model revision | Formula and provenance or unsupported/invalid encoding |
| Admission | Work estimate, budget, authorization | Reservation or explicit denial/resource limit |
| Proof provider | Encoded request, configuration, cancellation | Bound outcome, witness/certificate or operational failure |
| Checker | Exact formula, certificate, trust policy | Checked validity, rejection or incomplete evidence |
| Witness validator | Model result, canonical semantics | Confirmed/spurious/unresolved witness |
| Aggregation | Expected obligation set, outcomes, policy | Complete or explicitly incomplete disposition |
| Evidence persistence | Validated record, storage authorization | Durable receipt or explicit failure |

Implementation order: inspect owner contracts; define independent obligation identity and model references only where absent; establish typed outcomes and resource/context adapters; integrate encoding; integrate provider; implement checker and witness validation; integrate aggregation and evidence; add orchestration and tests last. Each independently implemented file MUST specify dependencies, public interfaces, invariants, error paths and acceptance cases before code. Composition roots expose rather than duplicate algorithms. Existing ZUIR verify_full remains the canonical existing full-stage entry point, not a generic theorem prover. Formal adapters must not reinterpret its success as proof of every semantic property.

## 17. Result and evidence semantics

Represent proposition outcome independently from execution status and evidence assurance. A valid logical result from an untrusted or unchecked source may still fail the required assurance gate. Suggested conceptual dispositions are established, refuted, conditional, inconclusive, unsupported, cancelled, resource-limited and operational failure; these are not replacements for existing VerificationStatus variants. Establish a mapping after inspecting actual types. Not-applicable requires justification. Missing obligations are not successful obligations.

Evidence MUST include obligation identity, subject digest, model and encoding revisions, assumptions and source, formula identity, provider/version/configuration, method and scope, outcome, certificate/checker status, witness status, resource usage, cancellation/cleanup state, provenance and applicable policy revision. Use the shared evidence contract when approved; do not invent competing persistent schemas. Deterministically order reports by canonical obligation identity, not worker completion order. Record randomness and nondeterministic provider behavior; do not promise identical certificate bytes across implementations.

Invalidate evidence when subject, semantics, assumptions, relevant dependency, target snapshot, checker trust or acceptance policy changes. Reuse is permitted only with a documented compatibility or preservation argument. Hashes bind bytes, not semantic equivalence. Missing evidence MUST block a mandatory claim. Publication requires separate authority.

## 18. Mandatory acceptance scenarios

| ID | Scenario | Required observable outcome |
|---|---|---|
| FV-01 | Missing requirement source | Obligation rejected or unresolved |
| FV-02 | Contradictory assumptions | Vacuity flagged, not unconditional proof |
| FV-03 | Word-width mismatch | Encoding rejected |
| FV-04 | Unsupported operation | Explicit unsupported outcome |
| FV-05 | Variable capture | Encoding test detects semantic discrepancy |
| FV-06 | Unmodeled external effect | No unconditional correctness claim |
| FV-07 | Initial invariant false | Initialization obligation refuted |
| FV-08 | Cancellation transition violates invariant | Preservation obligation refuted |
| FV-09 | Partial correctness without termination | No total-correctness claim |
| FV-10 | Circular unproved contracts | Composition rejected |
| FV-11 | Refutation query SAT | Witness validated before concrete defect claim |
| FV-12 | Refutation query UNSAT | Scope and assurance recorded |
| FV-13 | Direct satisfiability query SAT | No incorrect refutation interpretation |
| FV-14 | Solver UNKNOWN | Inconclusive; mandatory gate not passed |
| FV-15 | Stale incremental context | Response rejected |
| FV-16 | Malformed certificate | Checker rejects |
| FV-17 | Certificate for different formula | Identity mismatch |
| FV-18 | Unchecked proof hole | Not fully checked |
| FV-19 | Unauthorized axiom | Proof not accepted |
| FV-20 | Spurious abstract counterexample | Recorded as spurious after validation |
| FV-21 | Bounded exploration with no completeness proof | Bounded claim only |
| FV-22 | Fairness omitted from liveness model | Claim unresolved |
| FV-23 | Quantum shot agreement | No exact equivalence claim |
| FV-24 | Stale target calibration or timing snapshot | Dependent evidence invalidated |
| FV-25 | Transformation changes protected effect | Equivalence gate fails |
| FV-26 | Oversized compressed proof expansion | Admission stops safely |
| FV-27 | Resource accounting overflow | Structured failure before allocation |
| FV-28 | Cancelled remote proof completes late | Superseded evidence not accepted |
| FV-29 | Unapproved remote upload | No transmission |
| FV-30 | Witness contains credentials | No unauthorized diagnostic disclosure |
| FV-31 | Missing mandatory obligation | Aggregate not complete |
| FV-32 | Parallel completion reordered | Stable report ordering |
| FV-33 | Provider signature valid but proof invalid | Proof rejected |
| FV-34 | Offline checker with available materials | No mandatory network activity |
| FV-35 | Proof accepted but runtime authorization absent | Execution still denied |
| FV-36 | Dominance passes but SSA legality unresolved | No complete SSA claim |

These are required test designs, not executed tests. Each implementation MUST bind them to actual test identifiers, fixtures and expected typed results; add domain-specific cases where necessary. Use small independently calculable models, mutation tests for unsound encodings, malformed proof fixtures and resource/cancellation fault injection. A passing positive example alone is insufficient.

## 19. Review and completion gates

Design review verifies semantics, authority, model fidelity, proof method, scope, resource behavior and trust assumptions. Implementation review verifies actual owner interfaces, Safe Rust, error mapping, cancellation, provider isolation and compatibility. Evidence review verifies proposition identity, certificate or approved trusted result, assumption status and completeness. Release review checks mandatory obligations against the relevant release policy; review approval is not proof or execution authorization.

A proof obligation is complete only when the claim and assumptions are traceable, model correspondence justified, required assurance achieved, evidence bound to the exact subject and applicable invalidation rules established. A component is not complete merely because one obligation passes. No missing test, unchecked proof or unresolved security requirement may be silently waived. Any exception requires the applicable approved governance procedure, scope and recorded rationale.

## 20. Unresolved decisions and maintenance

Before implementation, responsible authorities MUST approve or reconcile the shared evidence schema, actual status mappings, provider and proof-format selection, trust policy, obligation identity encoding, certificate retention, resource-accounting adapters and independent-review requirements. Inspect src/zuir/verify/full.rs and relevant child algorithms before choosing concrete integration signatures. Confirm applicable nested AGENTS.md and component design specifications. Do not introduce a new crate, dependency, public API or persistent format by implication from this handbook.

Maintain proof obligations alongside semantic changes. Reassess trust after checker vulnerabilities and invalidate affected evidence. Preserve old artifacts, models and checker versions where policy permits reproducibility, without implying every historical dependency will remain available forever. Record migration and compatibility decisions. Missing or obsolete proof tools MUST produce explicit limitations rather than fabricated success.

This document is documentation-only. Repository inspection is selective; no proof engine, source change, compilation, formal proof or executable test has been performed as part of its creation. Final acceptance remains with the authorized repository governance process.

**End of specification — CONTRIBUTION/verification/formal_verification.md**
