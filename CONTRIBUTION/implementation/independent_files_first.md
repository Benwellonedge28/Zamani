# Zamani — Independent Files First

## 1. Document identification

| Property | Value |
|---|---|
| Document | Independent Files First |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/independent_files_first.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Implement stable foundational contracts before their consumers.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Build a dependency graph from approved signatures, imports and module declarations; identify cycles and resolve ownership before coding.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Topologically order identities, errors, types, configuration, traits, models, algorithms and adapters according to actual dependencies. Record each file completion before dependent work. Register modules when their required dependencies are ready.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not introduce dummy modules or repeatedly rewrite foundational interfaces to accommodate speculative consumers.

## 9. Verification and acceptance

Verify each file against its contract and compile at meaningful integration boundaries; document any justified contract amendment.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Dependency evidence and admission

Before writing a source file, pin the repository commit and resolve applicable instructions at its exact path. Record the approved specification revision, existing source and manifest paths, feature predicates, public exports and known consumers. A missing file is not an implemented dependency. An illustrative directory tree is not evidence of a module declaration. A contributor MUST stop at an unresolved architectural decision rather than invent an interface to keep a batch moving.

The dependency register MUST distinguish compile-time imports, trait bounds, generated inputs, build dependencies, runtime services, persistent formats, test-only dependencies and integration prerequisites. Each edge identifies the consumer, provider, required symbol or behavior, applicable feature and evidence location. A runtime callback does not automatically justify a reverse source dependency. Conditional edges MUST be checked in each supported feature configuration.

## 12. Definition of independence

A foundational file is independent relative to its declared component boundary when every prerequisite is already available and its implementation requires no speculative downstream contract. Independence does not mean absence of imports or standalone compilation with rustc. Standard-library facilities, approved external crates and verified earlier foundations MAY be prerequisites. A file with no dependencies but no approved purpose MUST NOT be introduced.

| Classification | Admission condition |
|---|---|
| Foundation | All required types and behavior are available or defined locally within ownership |
| Consumer | Every provider contract is accepted for the intended use |
| Composition | Declared children and exports are available for the selected configuration |
| Adapter | Both sides of the boundary and conversion guarantees are specified |
| Verification | Subject and test oracle are identified; planned tests may precede implementation |

## 13. Ordering procedure

Construct a directed graph with an edge from each prerequisite to its consumer. Include external prerequisites as separately verified vertices. Resolve aliases to their canonical owners before constructing edges. Identify strongly connected components; a cycle among implementation prerequisites MUST be resolved by approved decomposition, a shared lower-level contract or an explicitly justified mutually dependent compilation unit. Do not break a cycle by copying identities or inserting dummy behavior.

Select vertices whose prerequisites are satisfied. Where multiple vertices are ready, use an explicitly recorded stable ordering, such as canonical repository path order, unless the approved design specifies a different priority. Implement and verify each selected file before releasing its consumers. Parallel work MAY proceed on independent ready vertices when shared interfaces and mutation scopes are stable. Recompute the affected graph when a contract changes; do not silently retain a stale order.

A blocked vertex does not prevent unrelated ready work, but a blocked prerequisite MUST prevent acceptance of its dependent implementation. The graph and its ordering MUST NOT impose arbitrary ceilings on file count, dependency depth or component size. Traversal resources are governed by explicit operational budgets, with typed exhaustion and resumable progress where supported.

## 14. Contract stabilization

Before implementing a foundation, examine approved downstream use cases without importing downstream implementation details. Establish exact types, signatures, ownership, lifetimes, invariants, error behavior, resource policy, concurrency, cancellation, compatibility and test obligations required by AGENTS.md section 16. Record unresolved questions and obtain the necessary decision before declaring the contract ready.

Stability is not a prohibition on correcting defects. A correction MUST identify affected consumers, compatibility consequences, migration requirements and regression evidence. Do not add unused parameters, universal extension hooks or speculative abstractions solely to avoid a future edit. Prefer the smallest complete contract that satisfies approved requirements and preserves extension boundaries.

## 15. Per-file execution protocol

| Stage | Required evidence | Stop condition |
|---|---|---|
| Inspect | Pinned source, applicable instructions, actual imports | Missing authority or source context |
| Design | Approved file contract and dependency edges | Unresolved signature or invariant |
| Admit | Verified prerequisites and authorized scope | Blocked provider or cycle |
| Implement | Complete behavior within file ownership | Speculative dependency or placeholder |
| Verify | Applicable tests, review and recorded outcomes | Failed or unavailable mandatory check |
| Integrate | Module registration and consumer compatibility | Missing module or incompatible export |
| Record | Diff, evidence and remaining limitations | Unsupported completion claim |

A file MAY be locally complete while integration remains pending. Record these states separately. A batch MUST NOT be represented as verified merely because its individual files were written.

## 16. Canonical repository example: AST identity

At repository commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, `src/frontend/ast/node/node_id.rs` declares an opaque `NodeId` backed by `NonZeroU64`, imports `core::fmt`, `core::num::NonZeroU64` and `core::str::FromStr`, and documents explicit allocator ownership. Zero is reserved; the finite representation is not a universal AST-size policy. Its documented identity scope is the AST graph, not a globally persistent identity across unrelated compiler invocations.

A parser, builder or semantic side table may consume this identity. The identity MUST NOT import the parser, semantic model, ZUIR, quantum IR or hardware identity to accommodate those consumers. Persistent identity and serialization schema ownership remain separate concerns. The documented allocation order provides determinism under equivalent allocation sequences; it is not proof that arbitrary parallel schedules produce identical identities.

The example illustrates actual source declarations and documented intent, not a claim that every downstream module compiles or that its tests have been executed.

## 17. Composition and registration

The inspected `src/frontend/ast/node/mod.rs` describes a canonical aggregation boundary that owns declarations, visibility and stable re-exports, not parsing, semantic analysis or target lowering. Follow this separation when registering newly completed foundations. Do not create a second implementation inside a facade. Do not expose private internals merely to make a test or consumer compile.

Register modules at a meaningful integration boundary when their declared prerequisites exist. If the repository requires a composition file to compile a foundation, an authorized minimal registration MAY accompany that foundation; record it as a separate affected file and verify the actual diff. Do not register absent files, disable existing features, or replace existing declarations to conceal a dependency failure. A documentation-only assignment MUST NOT modify composition source.

## 18. Resource and error contracts

Foundations MUST distinguish representational bounds, semantic restrictions, target capabilities and invocation budgets. Arithmetic and conversions MUST preserve invariants and report overflow or exhaustion explicitly. Configuration and resource policies belong to their approved owners; a foundational identity MUST NOT acquire a scheduler or resource manager dependency solely to enforce a global quota.

Error types MUST remain usable by their consumers without requiring the consumer itself as a dependency. Preserve causal information at translation boundaries. Cancellation, allocation failure and unsupported capabilities MUST NOT be converted into artificial success. Where a foundational operation has no cancellation or allocation behavior, document why rather than introducing unnecessary dependencies.

## 19. Verification boundaries

Verify foundational invariants with focused tests, including invalid construction, boundary values, deterministic behavior and applicable failure paths. Verify consumer integration through the actual crate and feature configuration. Review imports and public exports against the graph. Tests that require later components may be planned but MUST remain explicitly pending until those components exist. Do not add mock production modules to satisfy a test harness.

Record commands, commit, toolchain, features, target, exit status and relevant output. A command not executed is NOT_RUN, not PASS. An isolated harness does not establish full-crate compatibility. Existing unrelated failures MUST be recorded without weakening checks or modifying unrelated source outside authorization.

## 20. Change propagation and recovery

When a foundation changes, compute the transitive affected consumer set using the recorded graph and actual source evidence. Reassess signatures, semantic invariants, serialization and compatibility; invalidate stale acceptance evidence for affected requirements. Re-run the applicable checks in dependency order. Preserve the previous accepted baseline until the correction is reviewed. A failed batch MUST NOT advance dependent work by reporting the foundation as complete.

## 21. Review record

The following human-readable register is illustrative, not an approved persistent schema. Each entry MUST contain actual evidence rather than copied example values.

| Field | Required content |
|---|---|
| Baseline | Repository commit and specification revision |
| File | Exact path and owning component |
| Prerequisites | Canonical providers, symbols, feature predicates and evidence |
| Consumers | Known approved consumers and compatibility obligations |
| Order | Ready-set decision and unresolved dependencies |
| Contract | Approved signatures, invariants and acceptance references |
| Verification | Actual checks, outcomes and blocked checks |
| Integration | Registration status and affected files |
| Disposition | Reviewer decision, limitations and follow-up |

## 22. Mandatory rejection conditions

Reject implementation admission when authority, ownership, contract or required prerequisites are unresolved. Reject completion when a file contains fabricated results, duplicate canonical identities, reverse architectural dependencies, unapproved unsafe code, arbitrary operational ceilings, missing mandatory behavior or unsupported verification claims. A later consumer's convenience does not override the foundational contract. Exceptions require the applicable governance process and explicit evidence.

## 23. Final declaration

Independent-file-first development is a dependency-aware engineering discipline, not a rigid filename sequence or a guarantee that every file will never change. It protects canonical ownership, Safe Rust, reproducibility and POCO-REAF by making prerequisites and evidence explicit. Every contributor MUST preserve these guarantees and report limitations truthfully. This proposed handbook revision does not itself approve a source implementation, alter existing repository policy or establish production readiness.
