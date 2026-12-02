# Zamani Engineering Invariant Specification

## 1. Document identity

| Property | Value |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/verification/invariants.md |
| Classification | Proposed normative engineering specification |
| Governing authority | Root `AGENTS.md` |
| Parent | `CONTRIBUTION/verification/README.md` |
| Inspected baseline | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All existing and future components and computational domains |
| Audience | Designers, implementers, reviewers, researchers and automated contributors |

This document establishes engineering procedures, not a new executable invariant registry or a grant of repository authority. Proposed interfaces and policy changes require approval. MUST, MUST NOT, SHOULD and MAY have the meanings established by the contribution governance documents.

## 2. Purpose and ownership

An invariant is a predicate over a defined subject and its admissible states or observations. Its truth is required at specified observation boundaries under explicit assumptions. A predicate over all reachable states is stronger than one required only at transaction commit. Neither may be substituted for the other without approval.

The owner of a representation or operation MUST define its invariants. The verifier MUST consume that definition, not create competing semantics. The compiler coordinates verification; it does not acquire ownership of every domain predicate. Runtime and provider authorities establish actual operational conditions, not merely declarations of intent.

This document owns the procedure for identifying, establishing, preserving and invalidating invariants. Formal proof construction belongs to `formal_verification.md`; observational equivalence, mathematical correctness, proof requirements and evidence persistence belong to their respective planned sibling documents. This division MUST NOT create a second type system, identity namespace or resource manager.

## 3. Repository authority and review findings

At the inspected commit, `AGENTS.md` section 51 requires explicit assumptions, models and verified properties and distinguishes partial from verified states. `src/zuir/verify/full.rs` defines `FullVerificationInput`, `FullVerificationReport`, `VerificationIssue`, `VerificationStage`, `VerificationSeverity` and `VerificationStatus`. The input borrows program, regions, blocks, operations, types, effects, ownership, resource intents, dialect registry and operation schemas; the caller is responsible for their consistency as one snapshot.

The existing status aggregation gives Error precedence over Deferred; otherwise it returns Valid. Warnings alone do not invalidate IR. The report derives Default, and the status function does not inspect `stages_completed`. Consequently a default empty report can appear valid. A production consumer MUST NOT infer coverage from `is_valid()` alone. The proposed remediation is an approved coverage-aware admission adapter or report-contract change; neither is implemented by this document. Check required stages, their applicability and their actual completion, and bind the report to the input revision before admitting a protected effect.

`src/zuir/verify/ownership.rs` checks ownership-index consistency, recorded events, capabilities, captures and references. It explicitly excludes complete path-sensitive linearity, borrow lifetime, aliasing and escape analysis. Its report is not a proof of those excluded properties. Its index-building code uses `BTreeMap::insert` and reports duplicates; a comment about first canonical occurrence in the operation-owner indexing helper should be reconciled with replacement behavior in the block index. Duplicate identity is invalid regardless of which entry is retained for diagnostics; downstream consumers MUST NOT use that diagnostic index as a canonical repaired graph.

The target contribution path was absent at the inspected commit. These observations are static source review, not execution results. The preceding archive documents define proposed procedures, not already approved executable APIs.

## 4. Invariant classification and observation boundaries

| Class | Subject and observation boundary | Required distinction |
|---|---|---|
| Representation | Constructed value at public API entry and exit | Well-formed is not semantically valid |
| Structural | Complete graph or hierarchy snapshot | Resolved reference is not legal use |
| Semantic | Program meaning at semantic/lowering boundaries | Syntax is not meaning |
| Transition | Before and after an allowed operation | Precondition is not postcondition |
| Temporal | Trace, interval or event sequence | Safety is not liveness |
| Resource | Reservation, consumption and release ledger | Intent is not actual capacity |
| Security | Protected effect and trusted context | Identity is not permission |
| Numerical | Value and declared mathematical error model | Finite is not accurate |
| Distributed | Authority, epoch and observable history | Local success is not global commit |
| Compatibility | Versioned public contract and migration | Decodable is not compatible |

For every invariant identify the observation boundary, including intermediate states that may be private and temporarily inconsistent. Private transient states MUST NOT escape through callbacks, asynchronous suspension, public references, logs, persistence or cancellation cleanup unless explicitly represented as valid transitional states. A liveness claim MUST state fairness, progress and failure assumptions; it MUST NOT be derived from a safety predicate alone.

## 5. Invariant definition contract

Each invariant specification MUST record:

- Stable requirement reference from the owning specification, its revision and jurisdiction.
- Subject identity using the canonical owner type, representation version and observation scope.
- Predicate in unambiguous mathematical or executable terms, quantification domain and units.
- Preconditions, assumptions, environment and admissible transitions.
- Establishment mechanism, preservation mechanism and invalidation triggers.
- Verification method, coverage, expected evidence and required strength.
- Failure classification, affected state, containment and recovery behavior.
- Dependencies on other invariants, including whether they are assumed or established.
- Owner, applicable reviewer and approval reference where required.

For example, a resource ledger predicate may state `sum(active reservations for resource r) <= capacity(r, epoch)` at each committed ledger revision, with checked arithmetic and an explicitly supplied capacity. The quantifier ranges over all reservations in the authoritative scope, not merely the local worker's cache. Unknown capacity cannot satisfy the predicate. A capacity reduction MUST either preserve existing obligations under the provider contract or transition to an explicitly degraded state that blocks incompatible new admission. It MUST NOT rewrite accounting to pretend that existing reservations disappeared.

Invariant names MUST NOT replace canonical entity identifiers. Persistent identifiers, predicate syntax and versioning are architectural decisions, not implementation conveniences. An open-world extension MUST declare its semantics and verification obligations before a mandatory extension property can be accepted.

## 6. Establishment and construction

Validate raw input before converting it into a trusted representation. Prefer private fields, checked constructors and types representing established local facts. A public field, derived deserializer, builder, conversion, default constructor or extension adapter MUST NOT provide an alternate path that bypasses mandatory validation.

Construction MUST distinguish local validation from context-dependent validation. A syntactically valid ID does not establish existence, uniqueness or authority. A locally valid block does not establish graph completeness. A deserialized report does not establish that verification occurred.

Where construction needs multiple steps, keep the incomplete state separate from the published representation. Establish required references, ownership, schema, semantic constraints and resource accounting before publication. Failure MUST leave the previous valid state intact or return a documented recoverable state; do not claim atomicity when external effects cannot be rolled back.

A type-level guarantee is limited to the safe constructors, methods and assumptions that actually establish it. Audit all public construction paths and dependency boundaries. Safe Rust remains mandatory; it does not establish semantic correctness or prevent denial of service by itself.

## 7. Preservation across transitions

For a state predicate I and transition T, preservation requires that I(s) and the documented preconditions imply I(s') for each permitted successful transition from s to s'. Failure, cancellation, timeout and panic paths require their own postconditions; the success implication alone is insufficient.

Every mutating operation MUST declare which predicates it preserves, establishes, invalidates or requires. A mutation may deliberately change a subject's revision, but MUST NOT retain evidence for the old revision without an approved preservation argument. A transformation may preserve one property while invalidating another; e.g., a valid type-preserving rewrite may change resource demand and timing.

Use staged mutation and validate before publishing when possible. A failed validation MUST NOT expose the candidate as accepted. For external effects, record authorized intent before dispatch where required by the transaction contract, then reconcile observed outcomes. A timeout is not evidence of rollback. Compensation is a new operation with its own authorization and invariants.

For loops, establish the invariant before entry, preserve it on each iteration including continue paths, and derive the required exit property using the actual exit condition. Termination requires a separate argument or a documented operational budget; reaching a budget does not prove termination of the modeled algorithm.

## 8. Composition and dependency reasoning

An invariant dependency graph MUST identify the exact predicates consumed by each verification stage. Validate prerequisites before dependent checks, or ensure each independent check validates its own inputs. Missing prerequisites produce incomplete evidence, not fabricated truth.

Assume-guarantee reasoning MUST bind assumptions to the producer's actual guarantee and compatible revision. Circular assumptions cannot establish themselves; require an approved inductive, fixed-point or other sound argument. A locally verified component may violate a global invariant when composed with another locally verified component, for example two independent allocations competing for one shared capacity.

When composing proofs, check compatible domains, quantifiers, units, precision, versions, trust assumptions and observation boundaries. A stronger guarantee may discharge a weaker obligation only through a documented implication. Unknown mandatory obligations MUST remain unresolved.

A full verification report MUST record required, invoked, completed, skipped and deferred obligations distinctly. Empty obligations may be valid only when an authorized applicability analysis establishes that none are required; an empty report by itself is not that analysis.

## 9. Verification and disposition semantics

The following conceptual dispositions are proposed for cross-component mapping; they are not new Rust enum declarations.

| Disposition | Meaning | Admission consequence |
|---|---|---|
| Established | Required predicate supported at stated scope and strength | Eligible for subsequent gates only |
| Violated | Validated evidence contradicts predicate | Reject affected candidate |
| Incomplete | Required evidence missing or inconclusive | Block mandatory gate |
| Not applicable | Authorized applicability analysis excludes predicate | Record rationale |
| Stale | Subject or assumptions changed | Reverify or prove preservation |
| Cancelled/resource-limited | Verification did not finish within invocation policy | Retain partial evidence without acceptance |

Map existing ZUIR `Valid`, `Invalid`, `Incomplete` without changing their API meaning. A known violation takes precedence over incomplete coverage for rejection, but both facts MUST be retained. A completed stage is not necessarily a passed stage. A warning MUST NOT silently downgrade a mandatory unresolved property. An analysis-only result MUST be visibly distinct from production admission.

Tests may demonstrate a counterexample or establish behavior for tested cases. Exhaustive finite verification requires evidence that the enumerated domain is complete. Statistical evidence must state confidence and sampling assumptions; it cannot establish a universal predicate by absence of observed failure.

## 10. Compiler and representation integration

| Boundary | Invariant obligation | Authority |
|---|---|---|
| Lexer/parser | Source identity, token boundaries, consumption and recovery status | Native frontend |
| AST | Containment, valid spans and structural shape | AST owner |
| Semantic model | Resolved names, types, effects and required capabilities | Semantic analysis |
| ZUIR | Structural, control-flow, dominance, types, effects, ownership, resources and dialect contracts | `zuir::verify` and owning representations |
| Domain lowering | Preserve required meaning or report unsupported conversion | Domain adapters |
| Optimization | Legal transformation, preserved observations and invalidated analyses | Pass and domain owners |
| Target artifact | Target representation, ABI, integrity and required provenance | Backend |
| Execution | Actual authorization, reservation, isolation and provider evidence | Runtime and platform authorities |

Use the constitutional source-to-semantic-model-to-ZUIR-to-domain/target sequence. External format adapters retain their own syntax authority and MUST NOT bypass canonical semantics. A target-specific implementation may change realization but MUST NOT silently weaken a mandatory property. Runtime-free AOT artifacts must preserve applicable invariants without introducing mandatory ZUR dependencies.

Dominance alone is not SSA legality. A complete SSA claim additionally needs definition uniqueness, use resolution, appropriate dominance for uses and edge arguments, region scoping and applicable dialect semantics. Ownership-index checks alone are not path-sensitive ownership safety. Symbolic resource intent alone is not physical allocation. Each additional obligation belongs to the appropriate existing owner and requires explicit integration before claims are expanded.

## 11. Computational domain contracts

| Domain | Required invariant examples | Evidence boundary |
|---|---|---|
| Classical | Bounds, ownership, arithmetic semantics, observable effects | Canonical semantic/IR and execution contracts |
| Quantum | Legal operands, measurement/control dependencies, channel semantics | Canonical quantum IR and mathematical model |
| Quantum routing/scheduling | Mapping consistency, dependency order, resource exclusivity and timing | Routed snapshot and target model; not actual execution |
| QEC | Stabilizer consistency, syndrome correspondence and qualified distance bounds | Code model and decoder evidence |
| HDL | Signal widths, clock/reset assumptions, temporal properties | Hardware model and target timing constraints |
| AI/tensor | Shape compatibility, dtype, numerical error, model identity and privacy | Model and operation contracts |
| Distributed | Authority epochs, message identity, consistency and fencing | Declared failure model and authoritative observations |
| Hybrid | Cross-domain data/control conversion and effect ordering | Explicit bridge contracts |
| Embedded/accelerator | Alignment, memory spaces, device capabilities and safe transfer | ZHAL/provider evidence |
| Future domains | Registered semantics and mandatory obligations | Versioned extension authority |

Do not impose classical copying semantics on unknown quantum states, assume ideal hardware from a valid circuit, equate simulated timing with measured timing, or equate model accuracy with formal correctness. For probabilistic or approximate computation, state the permitted error relation and observation distribution. A changed tolerance requires authorized semantic or policy change, not a verifier's convenience.

## 12. Resource, arithmetic and scalability invariants

No arbitrary universal ceiling on program size, qubits, nodes, operations, graph depth, tensor rank or proof size may be introduced. Actual address space, representational bounds, physical capacity, configured invocation budgets and provider limits MUST remain explicit. An absent configured limit is not infinite physical capacity.

Use checked arithmetic for lengths, offsets, counters, capacities and interval endpoints. Conversion to platform-sized integers MUST be fallible when the value may exceed the destination range. Do not saturate a quantity used to establish safety unless the predicate explicitly proves that saturation is conservative.

Reserve resources before allocation or expensive expansion; reconcile actual consumption and release on every exit path. Bound work using the owning resource policy, including decoded input, graph traversal, proof search, diagnostic retention and concurrent workers. Nested work MUST consume a shared or explicitly delegated budget rather than reset it per child. Budget exhaustion yields incomplete evidence, never a smaller silently accepted subject.

Prefer sparse adjacency and iterative traversal for untrusted graphs. Document time and memory complexity, worst-case behavior and representation tradeoffs. Incremental verification may reuse evidence only with complete dependency tracking; otherwise reverify conservatively. Diagnostic truncation MUST be reported separately from verification coverage.

## 13. Concurrency and distributed preservation

Define the synchronization boundary for each shared predicate. A check followed by an unprotected mutation is insufficient where another actor can invalidate the checked state. Use the owning synchronization or transactional authority to bind check and effect to the same revision, reservation or fencing token.

Document linearization points for linearizable operations and the actual consistency model for other operations. A local lock cannot establish cluster-wide exclusivity. An expired lease does not prove a remote worker stopped; stale workers MUST be prevented from committing through the authoritative fencing mechanism where supported. Unknown provider outcomes require reconciliation, not blind retry.

Verification workers SHOULD consume immutable snapshots. Do not hold internal locks across untrusted callbacks, remote calls or asynchronous waits unless a reviewed protocol requires it and establishes progress. Parallel diagnostics MUST have deterministic externally observable ordering when the inputs and policy are deterministic. A cancellation request is distinct from acknowledged cancellation and completed cleanup.

Distributed liveness depends on explicit assumptions about communication, failures, fairness and recovery. Partitioned nodes MUST NOT independently assert a global invariant unless the consistency protocol permits and proves that assertion. Availability tradeoffs must be reported rather than concealed.

## 14. Security, privacy and sovereignty

Invariant enforcement is not authorization. A valid artifact may still be forbidden to execute. Protected effects require current authorization, mandatory isolation and actual resource evidence as applicable. Never treat a verifier's success, an identity string, a cached receipt or a capability declaration as a universal permit.

Proof and verification inputs are potentially hostile. Decode inertly, validate schemas and resource demands, isolate external tools, and reject unknown mandatory semantics. Do not execute arbitrary proof scripts or extension code with ambient credentials. Verify evidence origin and subject binding; a signature authenticates a statement under its trust assumptions, not its mathematical truth.

Evidence MUST minimize confidential data and redact secrets before formatting. External verification or telemetry requires explicit authorization and consent where applicable. Local verification SHOULD remain available where technically possible. Offline evidence must disclose freshness limitations; no hidden remote-disable mechanism or mandatory central verifier may be introduced. Provider replacement requires equivalent verified guarantees, not silent downgrade.

## 15. Evidence binding and invalidation

Evidence MUST bind the invariant reference and revision, canonical subject identity and digest or equivalent immutable revision, model and assumptions, dependency closure, verifier version/configuration, coverage, result, resource disposition and provenance. Use existing canonical identity and serialization authorities; do not invent a parallel digest or persistent format.

Invalidate affected evidence when subject content, semantics, dependencies, extension schema, target snapshot, calibration, resource epoch, trust policy, verifier behavior or assumptions change. A change outside the dependency closure may preserve evidence only when the closure itself is justified. A cached positive result is not current authorization or current hardware availability.

Preserve the distinction between historical evidence and current applicability. A stale proof may remain useful for audit without admitting a new artifact. Evidence migration MUST preserve meaning, identify the original and verify the new representation. Unknown mandatory fields or unsupported evidence versions MUST NOT be silently ignored.

## 16. Integration contracts and implementation order

The following are logical contracts, not proposed source paths or already existing APIs.

| Unit | Inputs | Outputs and responsibility |
|---|---|---|
| Definition owner | Approved semantic/operational specification | Predicate, scope and transition obligations |
| Applicability resolver | Subject revision, requirements, capabilities | Required and excluded obligations with reasons |
| Snapshot adapter | Canonical owner objects | Consistent immutable verification view or structured error |
| Local validator | One subject and local contract | Local findings, never global claims |
| Context verifier | Snapshot and dependency evidence | Scoped findings and coverage |
| Transition verifier | Before/after revisions, transition contract | Preservation or invalidation evidence |
| Aggregator | Required obligations and stage reports | Coverage-aware disposition retaining all failures |
| Admission consumer | Evidence, current policy and subject | Gate decision, not a substitute for authorization |
| Evidence store adapter | Approved evidence schema | Durable record and retrieval with integrity checks |

Implement independent definitions and error contracts first, then snapshot adapters, local checks, context checks, transition checks, aggregation and consumers. Integrate persistence only after schema approval. Reuse `zuir::verify::full` and existing domain verifiers through their supported APIs; do not duplicate algorithms or make foundational modules depend on a handbook facade. Each executable file requires its own integration contract, tests and approval before implementation.

## 17. Failure handling and recovery

Errors MUST identify the invariant, subject, stage, expected property, observed violation or missing evidence, and safe remediation where available. Preserve stable machine-readable codes and underlying causes; never require parsing prose. Do not expose secrets or unnecessary payloads in diagnostics.

Reject invalid candidates before publication. If an invariant violation is discovered after a protected effect, contain affected state, preserve evidence, notify the authorized incident authority and reconcile actual outcomes. Recovery MUST establish the target state anew or prove preservation; a restored checkpoint is not automatically valid under changed dependencies or provider state.

Distinguish invalid input, unsupported semantics, missing context, stale evidence, resource exhaustion, cancellation, verifier failure and actual predicate violation. A verifier crash is not proof of invalidity or validity. Do not retry deterministic violations without changed input or an approved correction. Never silently repair semantic input merely to obtain a passing report.

## 18. Mandatory acceptance scenarios

Each applicable scenario MUST have a reproducible fixture, expected disposition, observed evidence and owner. These are required test designs, not executed results.

| ID | Scenario | Required outcome |
|---|---|---|
| INV-01 | Default empty full report | Mandatory coverage gate rejects |
| INV-02 | All required stages complete without findings | Eligible only for stated scope |
| INV-03 | Error and deferred finding coexist | Invalid; incomplete evidence retained |
| INV-04 | Required stage skipped | Incomplete, not accepted |
| INV-05 | No applicable obligations | Explicit applicability rationale required |
| INV-06 | Duplicate canonical block ID | Invalid; no silent repair |
| INV-07 | Missing operation reference | Structured structural finding |
| INV-08 | Mixed snapshot revisions | Reject inconsistent input |
| INV-09 | Valid dominance but unresolved SSA use | No complete SSA claim |
| INV-10 | Valid ownership index but path-dependent double use | No complete ownership claim; required analysis rejects or defers |
| INV-11 | Invalid public constructor input | No trusted value published |
| INV-12 | Deserialization bypass attempt | Same mandatory validation enforced |
| INV-13 | Failed staged mutation | Previous valid state preserved or recovery state explicit |
| INV-14 | Cancellation during mutation | No unverified candidate published |
| INV-15 | Loop continue path breaks predicate | Preservation fails |
| INV-16 | Safety proof without termination argument | No liveness claim |
| INV-17 | Circular ungrounded assumptions | Proof rejected or incomplete |
| INV-18 | Two locally valid reservations exceed shared capacity | Global admission rejects |
| INV-19 | Unknown resource capacity | Not treated as unlimited |
| INV-20 | Arithmetic overflow in interval | Structured failure, no wrapped acceptance |
| INV-21 | Deep hostile graph | Budgeted iterative processing or explicit failure |
| INV-22 | Nested proof budget exhausted | Incomplete, no reset bypass |
| INV-23 | Diagnostic truncation | Truncation explicit; coverage not fabricated |
| INV-24 | Parallel deterministic verification | Stable result and diagnostic order |
| INV-25 | Mutation between check and effect | Revision/fence rejects stale check |
| INV-26 | Expired remote lease | No assumption of remote termination |
| INV-27 | Partition with conflicting writers | Enforce declared consistency/fencing policy |
| INV-28 | Timeout after remote dispatch | Reconcile uncertain outcome |
| INV-29 | Unknown mandatory dialect predicate | Unsupported/incomplete gate |
| INV-30 | Optimization changes resource demand | Invalidate affected resource evidence |
| INV-31 | Target cannot preserve required semantics | Reject or explicitly authorized alternative |
| INV-32 | Quantum measurement dependency reordered | Reject incompatible schedule |
| INV-33 | Statistical success claimed universal | Claim rejected |
| INV-34 | Signed evidence for different subject | Reject subject mismatch |
| INV-35 | Changed verifier or calibration | Reassess applicability |
| INV-36 | External verifier requests credentials | Deny unauthorized disclosure |
| INV-37 | Offline stale trust evidence | Disclose and apply freshness policy |
| INV-38 | Valid artifact lacks execution authorization | Protected effect denied |
| INV-39 | Restored checkpoint under changed assumptions | Revalidate before admission |
| INV-40 | Future domain adds required predicate | Explicit registration and verification required |

## 19. Review and completion gates

Before accepting an invariant specification, the reviewer MUST verify authoritative ownership, precise predicate and scope, construction paths, transition coverage, failure semantics, dependency assumptions, evidence strength, resource behavior and integration boundaries. Every mandatory requirement must have an identifiable enforcement or verification mechanism. Unresolved mandatory obligations block production acceptance.

Before accepting implementation, inspect actual source and tests, run applicable formatting, compilation, linting and verification commands under authorized scope, record exact revisions and results, and independently review critical proof assumptions. Do not count proposed tests as passing. A documentation-only contribution MUST NOT modify executable code or claim executable verification.

Maintenance MUST revisit invariants after semantic changes, new providers, incident findings, compatibility migrations and verifier upgrades. Retire obsolete predicates through approved versioning; preserve historical evidence and explain changed guarantees. No fixed review interval is imposed here; the owner defines risk-appropriate policy.

## 20. Outstanding decisions and final declaration

The coverage-aware report admission contract, invariant identifier schema, snapshot revision binding, cross-component disposition mapping, evidence persistence and review roles require architectural approval. The default-report coverage issue and ownership-index comment/behavior discrepancy require implementation review; this document does not fix them. Complete SSA and path-sensitive ownership verification must not be claimed until actual integrated evidence establishes them.

This specification was prepared from relevant repository excerpts and the cumulative handbook context, not a complete repository audit. No executable tests, solver runs or proofs were performed. The proposed procedures preserve Safe Rust, canonical ownership, explicit authorization, POCO-REAF and resource-dependent scalability. No repository write, commit or pull request is authorized by this document.

**End of specification — `CONTRIBUTION/verification/invariants.md`.**
