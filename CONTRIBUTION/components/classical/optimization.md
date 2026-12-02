# Classical optimization

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. This document does not authorize source changes or restructuring. Inspect actual manifests, source, module declarations, interfaces and tests before implementation.

## 2. Responsibility

Define requirements for classical transformation passes while preserving observable semantics.

## 3. Interface contract

- Inputs: Validated classical representation, analysis results and optimization policy.
- Outputs: Verified transformed representation with provenance and pass outcome.
- Define preconditions, postconditions, invariants, ownership, versions and structured errors in approved file-level contracts.
- Exact Rust signatures and imports MUST be derived from inspected authoritative interfaces.

## 4. Domain-specific engineering requirements

Every pass MUST specify applicability, required analyses, invalidated analyses, rewrite rules, termination conditions and preserved invariants. The pass pipeline MUST expose ordering dependencies and distinguish mandatory legalization from optional optimization. Failed verification MUST prevent publication of an invalid transformed artifact.

Constant folding, dead-code elimination, common-subexpression elimination, loop transformations and vectorization are examples, not claims of existing passes. Each transformation MUST account for effects, aliasing, traps, overflow, floating-point rules and synchronization. Reassociation or speculative execution requires proof of legality under the active semantic policy. Target-dependent profitability belongs behind explicit capability and cost interfaces.

Cost models MUST identify units, assumptions and uncertainty. Optimization budgets MUST be configurable; cyclic rewrite systems require convergence or bounded work policies. A budget-limited pipeline MAY return the last verified representation if its contract permits it, with explicit status and provenance.

Parallel pass execution MUST establish conflict isolation and deterministic merge behavior where promised. Preserve source provenance and diagnostic mappings. Never claim improved performance without appropriate measurements.

## 5. Safety and resource policy

First-party implementation MUST use Safe Rust unless an explicitly owner-approved audited exception applies. Reuse canonical identities. Resource budgets MUST derive from configuration, capabilities, authorization or justified representation constraints. No arbitrary architectural ceilings. Define checked size calculations, allocation failure handling, cancellation, backpressure and deterministic behavior where applicable.

## 6. Integration and compatibility

Document producers, consumers, exact paths, allowed and forbidden dependencies, version negotiation and failure propagation. Isolate target-specific representations behind approved adapters. Review affected consumers before changing shared interfaces. Preserve unknown extensions safely or reject them explicitly. Do not silently weaken semantics to obtain compatibility.

## 7. Verification and acceptance

Require semantic equivalence evidence, negative legality tests, analysis invalidation tests, deterministic replay where promised and benchmarks for performance claims. Test effectful operations and numeric edge cases that invalidate apparently obvious rewrites.

Evidence MUST identify the reviewed commit, test configuration, expected and observed results and unresolved failures. Numerical tolerances require justification. Planned tests are not passing evidence. Unsupported features MUST NOT be represented as operational.

## 8. Implementation sequence and review

Resolve foundational identities, errors, types, configuration and interfaces before dependent algorithms and integration adapters, following the actual dependency graph. Approve file-level contracts before implementation. Record unresolved decisions and block affected work. Documentation-only assignments MUST NOT change source, manifests or workflows.

---

## 9. Repository-specific authority and integration baseline

Baseline inspected: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. This chapter is a proposed contribution contract, not an assertion of implemented functionality. The inspected composition boundaries are `src/classical/optimization/mod.rs`, `src/classical/zcir/passes/mod.rs`, `src/zuir/pass/mod.rs` and `src/classical/lowering/mod.rs`. Root AGENTS requires verified transformations and evidence-driven performance. Nested instructions and individual child implementations must be inspected before implementation.

The optimization root declares seven child modules. Their contracts below refine the documented ownership, not their uninspected signatures. The root's statement that its parent is placeholder text is stale relative to the parent inspected at the same baseline. Correcting source documentation requires a separately authorized change. ZUIR and ZCIR pass roots explicitly document legacy duplicate pass types in the ZUIR manager and registry. This is an integration blocker until the actual types and consumers are reconciled; do not resolve it by defining a third pass model.

| Owner | Required contract | Forbidden responsibility |
|---|---|---|
| optimization/mod.rs | Compose existing modules, stable paths | Execute transformations |
| optimization/legality.rs | Assess supplied proof evidence conservatively | Invent alias/dependence facts |
| optimization/cost_model.rs | Rank eligible candidates under explicit objectives | Establish legality from cost |
| optimization/loop_transform.rs | Plan loop transformations with obligations | Parse source or allocate workers |
| optimization/vectorization.rs | Describe vectorization opportunities and plans | Select physical SIMD instructions |
| optimization/parallelization.rs | Plan semantically permitted logical parallelism | Schedule physical workers |
| optimization/memory_planning.rs | Plan logical slots from lifetime evidence | Allocate physical memory |
| optimization/passes.rs | Classical orchestration and accounting | Duplicate universal pass identity |
| zcir/passes/canonicalize.rs | Adapt concrete rewrites to canonical IR | Own IR entities |
| zcir/passes/legality.rs | Adapt legality assessment to canonical contracts | Substitute declarations for proof |
| zcir/passes/manager.rs | Integrate canonical pass infrastructure | Introduce competing manager authority |
| zuir/pass/contracts.rs | Canonical pass IDs, descriptors, versions, outcomes, errors | Depend on manager |
| zuir/pass/registry.rs | Validate and register pass descriptors | Execute passes |
| zuir/pass/manager.rs | Ordered execution, budgets, verification | Redefine canonical contracts |
| zuir/pass/invalidation.rs | Compute invalidation decisions | Mutate manager analysis state |
| zuir/pass/determinism.rs | Assess determinism policy | Reorder pipeline |
| classical/lowering/ | Preserve scalar, aggregate and control-flow obligations | Silently resolve target requirements |
| backend, ZHAL, ZUR | Realize compatible target execution | Redefine source semantics |

## 10. Semantic preservation and legality evidence

For every candidate, define the source artifact revision, transformation scope, semantic policy, relevant assumptions, required analyses and expected output relation. Observable behavior includes returned values, termination where required, exceptions, traps, externally visible effects, memory ordering, ownership, synchronization and numerical guarantees. The equivalence relation MUST come from the approved language and IR contracts; do not assume undefined behavior or algebraic laws from another language.

Legality is established only when all mandatory obligations have sufficient applicable evidence. Distinguish proven, disproven, unknown, unsupported, cancelled and resource-limited outcomes conceptually; map these to actual canonical result types rather than inventing enums. Unknown is not legal. Evidence must bind to artifact revision, scope, analysis version and assumptions. A proof about one loop or alias set cannot authorize another. Invalidation must occur when an edit changes any premise. A declaration of purity is not proof that an unknown extension has no effects.

For approximate transformations, record the authorized metric, domain, bound, composition rule and consumer acceptance policy. A local numerical tolerance is not automatically a whole-program bound. Exact transformations cannot use approximate tests as their sole justification. If an approved guarded transformation depends on a runtime predicate, prove the predicate is evaluated safely and the fallback preserves original semantics, including effects and errors.

## 11. Pass lifecycle and transaction boundaries

The canonical manager owns the lifecycle. Classical planners produce candidates; adapters apply approved candidates through actual IR APIs. Before work, validate descriptor identity/version, artifact revision, configuration, required analyses and resource admission. Determine legality before profitability. Construct the candidate in a transaction or isolated representation. Validate structural invariants and semantic obligations before publication. Commit the verified artifact, lineage and analysis invalidations together, or discard the candidate and retain the previous verified artifact. An error after partial mutation must not expose an invalid artifact as usable.

Each pass contract MUST specify input scope, supported operations, required and preserved analyses, effects, determinism, cost units, cancellation boundaries, progress measure and verification strategy. Mandatory legalization differs from optional optimization: failure of mandatory legalization blocks downstream realization; skipping optional work is permitted only with explicit status and a still-valid artifact. A fixed-point pipeline must demonstrate termination or use explicit bounded work with a reported incomplete outcome. Repeated identical fingerprints may detect cycles but are not proof of equivalence. Do not count failed candidates as successful transformations.

## 12. Scalar and data-flow transformations

Constant folding must use canonical arithmetic and conversion semantics, including overflow, division by zero, shifts, rounding, signed zero, NaN and exception behavior where applicable. Host Rust arithmetic defaults are not the source-language specification. Folding a trapping expression must not move its trap into a path where the original expression was never evaluated. Short-circuit evaluation must preserve conditional effects.

Dead-code elimination requires proof that removal preserves observable effects, traps, termination and resource semantics where specified. An unused result does not imply a removable operation. Common-subexpression elimination requires equivalent operands, compatible memory versions, effect and exception guarantees and dominance. Loads cannot be reused across possible aliasing writes, volatile accesses or incompatible atomic operations. Copy propagation must preserve ownership and lifetimes. Inlining must preserve argument evaluation order, recursion semantics, source lineage and exceptional exits. Unknown operations must remain conservatively effectful unless authoritative metadata proves otherwise.

Data-flow analyses must define lattice, transfer functions, join, initialization and convergence policy. Distinguish unreachable from unknown. SSA rewrites must preserve dominance, use-def consistency, block argument types, successor arity and region ownership. Verify after edits; do not treat a successful builder call as semantic proof.

## 13. Loop transformation contracts

Loop plans must identify iteration domain, induction variables, bounds, step, dependence relations, exits, effects and arithmetic obligations. Interchange, fusion, fission, tiling, unrolling and invariant motion are candidate families, not claims of implemented passes. Each requires a mapping from original iterations to transformed iterations and proof that required execution order and multiplicity are preserved.

Zero-trip loops must remain zero-trip where observable. Hoisting must not introduce evaluation on an unexecuted path. Unrolling must handle remainder iterations and checked index arithmetic. Tiling must preserve boundary coverage without overlap or omission. Fusion must account for cross-loop dependences and exceptional exits. Interchange must preserve dependence direction. Unknown trip counts may require symbolic plans or guarded fallback; they do not justify fixed maximum iteration counts. Transformation profitability must include code growth and working-set costs. Do not assume that all loops terminate or that induction arithmetic cannot overflow.

## 14. Vectorization and parallelization

Vector plans describe logical lane grouping, dependence evidence, alignment requirements, masking, tail behavior and supported numerical policy. Physical width is a target capability, not a universal semantic constant. A vectorized operation must not read or write inactive lanes outside valid memory or evaluate a trapping inactive lane unless permitted by the contract. Scalar fallback must be explicit and semantically equivalent. Alignment and alias assumptions require evidence or a verified guard.

Parallel plans distinguish logical partitions from available workers. Prove independence or supply a valid synchronization and reduction contract. Associativity, commutativity and identity must be established for the actual operation and numerical policy, not assumed from mathematical notation. Floating-point addition is generally not associative in finite precision. Preserve deterministic reduction order where promised; otherwise disclose the allowed result variation. Respect atomic ordering, cancellation, failure propagation and ownership transfer. Physical scheduling and worker admission remain runtime responsibilities. Never spawn threads merely to assess a plan.

## 15. Logical memory planning

Memory planning consumes object size, alignment, lifetime and alias evidence. Slot reuse requires disjoint lifetimes under every applicable control-flow path, including exceptional exits and asynchronous consumers. Escaping references, pinned objects, externally visible addresses and concurrent access require explicit handling. Compute aligned offsets and aggregate sizes with checked arithmetic; reject overflow before allocation. A logical slot is not a physical address or a reservation. Unresolved target layout remains an obligation for lowering. Do not infer that two objects can share storage solely because their declarations appear in different lexical blocks.

A plan must preserve initialization, destruction, ownership, confidentiality and observable allocation behavior where specified. Reusing a slot must not expose stale data across isolation boundaries. Runtime owns actual allocation and release. A cost reduction in planned bytes is not proof of reduced measured peak memory.

## 16. Cost, feasibility and operational budgets

Rank only candidates that satisfy mandatory legality and feasibility requirements. Cost estimates must state units, target snapshot, workload assumptions, model version and uncertainty. Keep latency, throughput, memory, energy and code size distinct; multi-objective weighting requires explicit normalization and policy. Unknown estimates are not zero. Stable tie-breaking must use canonical candidate identity or documented ordering. A target snapshot is not a resource reservation.

Admission must account for candidate generation, analysis storage, rewrite work, verification, diagnostics and temporary copies. Use checked arithmetic for work and size estimates. A missing local budget does not imply infinite host resources. Cancellation must be checked during expensive traversal and search, not only at entry. Release temporary resources on failure. Budget exhaustion must distinguish incomplete optimization from invalid program semantics. Do not hardcode pass counts, vector widths, worker counts or memory ceilings as architectural limits. Mathematical constants and justified representation bounds remain permissible.

## 17. Integration, compatibility and security

ZCIR must adapt to `zuir::pass::contracts` rather than depend on the legacy aliases as canonical definitions. Inspect `manager.rs`, `registry.rs`, classical `passes.rs` and actual consumers before approving a migration. Preserve public paths until a compatibility decision authorizes changes. Classical lowering consumes verified plans and retains symbolic width, layout and capability obligations. Its documented scalar, aggregate, context, control-flow and target-independent modules do not authorize a new IR or backend.

Treat imported IR, proof certificates, cost profiles and plugin descriptors as untrusted. Validate schema, scope, provenance and resource requirements before use. A signed certificate establishes origin only under the trust policy, not mathematical validity. Cache keys must include artifact revision, semantic policy, analysis versions, target snapshot where relevant and pass version. Reject stale evidence. Do not expose source secrets in diagnostics or telemetry. No ambient network, credentials, global mutable state or hardware discovery in pure legality and planning modules. Parallel analysis must use immutable snapshots or explicit synchronization; deterministic reports must not depend on completion order.

## 18. Independent-file implementation and review sequence

This is a proposed dependency sequence, not a verified source graph. Inspect nested AGENTS, manifests, imports, public callers and existing tests before assigning files. First reconcile canonical pass contracts and existing error/identity ownership. Then review legality evidence vocabulary, cost model, loop/vector/parallel/memory planning contracts independently. Implement and verify concrete canonical IR adapters only after their upstream contracts are established. Integrate classical pass orchestration with the canonical manager and registry; review analysis invalidation and verification. Finally connect lowering, register modules and exercise end-to-end tests. Existing files must not be rewritten merely to match this suggested sequence.

Every file-level contract must identify exact path, authority, dependencies, public signatures derived from actual APIs, invariants, failure behavior, complexity, resource accounting, determinism, security, tests and integration consumers. Missing proof semantics or incompatible canonical types block affected work. A module declaration, trait or plan alone is not a completed transformation. Freeze only after supported compilation, formatting, lint, tests and compatibility checks succeed.

## 19. Mandatory verification scenarios

These are acceptance obligations, not executed tests. Each fixture must record expected behavior and independent oracle, configuration, artifact identity and observed result.

| ID | Scenario | Required result |
|---|---|---|
| CO-01 | Missing legality evidence | Candidate not applied |
| CO-02 | Stale analysis revision | Evidence rejected |
| CO-03 | Low-cost illegal candidate | Rejected regardless of cost |
| CO-04 | Unknown extension effects | No unsupported elimination |
| CO-05 | Overflow during folding | Canonical overflow behavior preserved |
| CO-06 | Division by zero in unreachable branch | No new observable trap |
| CO-07 | Signed zero or NaN | Approved numerical semantics preserved |
| CO-08 | Short-circuit effect | Evaluation order preserved |
| CO-09 | Unused effectful operation | Operation retained |
| CO-10 | Aliasing write between loads | Invalid reuse rejected |
| CO-11 | Atomic or volatile access | Required ordering preserved |
| CO-12 | Invalid SSA dominance | Verification rejects candidate |
| CO-13 | Wrong successor argument type | Structural rejection |
| CO-14 | Zero-trip loop | No introduced effects |
| CO-15 | Unroll remainder | Every required iteration exactly once |
| CO-16 | Tile boundary overflow | Checked failure or legal plan |
| CO-17 | Loop-carried dependence | Illegal interchange rejected |
| CO-18 | Unknown trip count | Explicit symbolic obligation or fallback |
| CO-19 | Vector tail | No out-of-bounds access |
| CO-20 | Inactive trapping lane | No new trap |
| CO-21 | Unsupported vector width | Compatible fallback or explicit failure |
| CO-22 | Nonassociative reduction | Required order retained |
| CO-23 | Worker count below partition count | Logical coverage preserved |
| CO-24 | Concurrent alias conflict | Parallel plan rejected |
| CO-25 | Overlapping object lifetimes | No unsafe slot reuse |
| CO-26 | Escaping reference | Lifetime preserved |
| CO-27 | Alignment arithmetic overflow | No wrapped allocation plan |
| CO-28 | Unknown cost | Not ranked as zero cost |
| CO-29 | Equal candidate scores | Stable tie-break |
| CO-30 | Rewrite cycle | Explicit bounded or convergent outcome |
| CO-31 | Cancellation during rewrite | No invalid published artifact |
| CO-32 | Verification failure after mutation | Transaction discarded |
| CO-33 | Mandatory legalization failure | Downstream execution blocked |
| CO-34 | Optional budget exhaustion | Explicit incomplete status, valid artifact only |
| CO-35 | Legacy pass type mismatch | No silent identity substitution |
| CO-36 | Approximation without authorization | Transformation rejected |
| CO-37 | Stale target capability snapshot | Revalidate feasibility |
| CO-38 | Claimed speedup | Reproducible comparable measurements |

## 20. Production acceptance and completion evidence

Record baseline commit, inspected instructions, approved file contracts, canonical API dependencies, transformation scope, proof method and assumptions, resource policy, exact commands, expected and actual results, compatibility impact, unresolved failures and reviewer decision. Distinguish planned, implemented, integrated, verified and approved status. A benchmark must identify workload, target, compiler configuration, warmup, sample methodology and uncertainty; report regressions and failures rather than selecting only favorable measurements. Semantic verification cannot be replaced by benchmark success.

The current review inspected composition files and selected AGENTS lines only. No compilation or tests were performed. The documented legacy pass migration, stale parent comment and concrete adapter availability require further inspection. This chapter does not authorize source changes or a PR. End of `CONTRIBUTION/components/classical/optimization.md`.
