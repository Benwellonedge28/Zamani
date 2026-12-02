# Zamani Refactoring Governance

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/maintenance/refactoring.md` |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Authority | Root `AGENTS.md` and applicable approved subordinate contracts |
| Applicability | All current and future components, contributors, domains and targets |

Normative terminology inherits AGENTS.md. This document specifies a maintenance procedure, not a permission grant, executable service or certification of existing source code.

## 2. Purpose and ownership

Refactoring MUST improve internal structure while preserving the approved observable contract under its supported operating conditions. It MUST NOT substitute a different computational meaning, remove a capability, conceal a defect or transfer architectural ownership without the applicable decision process. The objective is durable maintainability rather than a particular file count, line count, naming preference or fashionable abstraction.

This document owns refactoring classification, equivalence planning, dependency-aware restructuring and refactoring acceptance. `README.md` owns common maintenance coordination; `bug_resolution.md` owns defect correction; `migration.md` owns migration execution; `incident_response.md` owns incident coordination; quality owns gate decisions and debt admission; governance owns authorization and architectural decisions; component owners own semantics; testing and CI/CD own verification methods and execution; Git owns repository transitions. Reference existing evidence rather than introducing competing registries.

## 3. Repository reconciliation

At the inspected revision, AGENTS sections 58–59 establish public API stability and deliberate dependency management. Breaking changes require intention, documentation and authorization. Dependency admission includes licensing, maintenance, security, transitive dependencies, platform compatibility, performance, unsafe exposure, offline availability and replaceability. Section 73 requires identifying conflicting contracts, authoritative owners, historical decisions and compatibility consequences before an authorized resolution. Sections 74–75 require explicit debt and compatibility mechanisms. Authorization section 25 bounds maintenance to its identified objective and excludes unrelated improvements.

The inspected `src/lib.rs` forbids unsafe Rust, denies unsafe operations in unsafe functions and unused must-use values, and defines the canonical crate composition root. It assigns source processing to frontend, compilation coordination to compiler, universal IR to zuir, domain responsibilities to their respective modules, target generation to backend, physical integration to zhal, execution orchestration to zur, distributed infrastructure to distributed, shared contracts to stdlib and project configuration to zamani_project_config. Refactoring MUST preserve these boundaries unless an approved architectural decision changes them. A re-export MUST NOT create a competing representation. A composition root MUST NOT absorb subsystem algorithms merely to reduce file count. The root expressly rejects arbitrary universal resource ceilings and distinguishes physical constraints from architecture.

These observations establish source-level policy, not successful compilation or complete module implementations.

## 4. Classification and authorization

Classify each proposed change by its actual effect, not its title. Pure refactoring preserves the approved observable contract; corrective maintenance changes defective behavior toward that contract; optimization changes measured operational characteristics while preserving required semantics; migration changes representation or deployment state; architectural amendment changes approved ownership or obligations. A change may have several classifications, each requiring its applicable authorization and evidence. Do not label an API removal, changed numerical tolerance, altered default, new external request or changed failure behavior as pure refactoring.

Before mutation record assignment identity, repository, exact baseline, intended paths, permitted operations, purpose, expected effects, governing contracts and actual authorization evidence. Read authorization does not permit writes. Maintenance authorization does not automatically permit dependency upgrades, public API changes, deletion, remote publication or migration of user data. Revalidate material changes to scope or baseline before execution. If a defect is discovered, preserve evidence and route it to bug resolution; do not silently repair unrelated behavior. Emergency conditions do not create permanent authority.

## 5. Baseline and observable contract

Identify the authoritative specification, applicable nested instructions, approved decisions, public API, schema versions, supported configurations and actual implementation. Establish the baseline commit and relevant blob identities; for local candidates record content digests and distinguish them from Git object IDs. Preserve unrelated changes. Record the test environment, target, feature set, dependency resolution, toolchain, inputs and resource policy. Do not infer successful baseline behavior from existing tests or documentation.

Construct an equivalence obligation matrix covering inputs, outputs, errors, ordering, side effects, resource ownership, cancellation, concurrency, serialization, compatibility, diagnostics, security and externally visible timing where contractually significant. For each obligation identify the authority, baseline observation, required equivalence relation, method, candidate evidence and outcome. The approved contract, not accidental historical behavior, determines correctness. Where baseline behavior contradicts the contract, separate the defect correction or obtain approval for a combined change with distinct evidence. Unknown baseline behavior MUST remain unknown until investigated.

Exact equivalence is required for exact contractual values, stable identifiers and required byte representations. Numerical tolerance, statistical equivalence, nondeterministic trace equivalence and permissible ordering differences require contract-defined relations; do not choose a tolerance after seeing results. Preserve reproducibility guarantees, including seed semantics and deterministic modes. Internal implementation details need not be preserved unless observable or relied upon by an approved contract.

## 6. Dependency and impact analysis

Enumerate affected files, modules, public re-exports, consumers, manifests, build scripts, generated sources, tests, fixtures, documentation, schemas and deployment artifacts. Inspect direct and transitive dependencies and reverse consumers, including feature-gated and target-specific paths, macros and dynamically registered adapters. Distinguish inspected relationships from inferred or unresolved relationships. A directory listing is not evidence of implementation inspection.

Construct a dependency graph with prerequisite-to-dependent edges and classify design, compilation, runtime, generation, verification and integration relationships. Use the established file-by-file execution procedure to order work. Strongly connected groups require coordinated contract review and group verification; do not invent isolated compilation where the language requires a crate context. Preserve canonical identities and ownership, and avoid new cycles or unnecessary coupling. Assess changes to visibility, trait coherence, generic bounds, auto traits, lifetimes, object safety, error conversions, feature unification and target support. Where a path move affects public imports, provide an approved compatibility mechanism or route the change to migration.

## 7. Refactoring plan and implementation

Prepare a scoped plan with the problem, evidence, desired structural improvement, alternatives, selected approach, rejected alternatives, contract obligations, affected inventory, dependency order, integration steps, verification matrix and recovery strategy. Prefer the smallest coherent change that resolves the identified structural problem; avoid unrelated formatting churn and speculative generalization. Do not introduce abstractions without an identified responsibility or duplicate existing types to avoid integration work.

Prepare independent prerequisites before consumers. Each nontrivial changed file MUST have an adequate approved implementation contract. For moves and splits, map old responsibilities to new owners and identify every affected import, registration, build path and test. For merges, demonstrate that responsibilities remain coherent and boundaries remain enforceable. Preserve generated-source authority and regenerate through the approved process rather than hand-editing generated outputs. Maintain valid intermediate checkpoints where feasible; when atomic integration is required, identify the group and do not publish a broken intermediate state as complete.

Use Safe Rust throughout applicable Zamani source. Do not replace checked operations with unsafe operations, unchecked conversions, panic-based handling of recoverable failures or silent default values. Preserve error propagation, ownership, cancellation and cleanup. Do not introduce arbitrary architectural ceilings to simplify an algorithm or fixed-size structure. Derive operational budgets from validated policy, capabilities and actual resource availability; document representational constraints separately. Maintain offline behavior and avoid hidden telemetry, external control or unauthorized network access.

## 8. Domain-specific equivalence

Frontend changes MUST preserve accepted grammar, AST meaning, source spans, diagnostics and recovery contracts. Compiler and IR changes MUST preserve typing, effects, control flow, ownership, lowering semantics, verification boundaries and canonical representation identities. Target lowering MUST preserve required observable semantics under declared target capabilities; unsupported capabilities must remain explicit errors, not silent fallback.

Classical transformations require exact or contract-defined numerical equivalence and preservation of overflow, memory and concurrency semantics. Quantum transformations require the approved equivalence relation for states, channels, measurements, classical feedback and observable outcomes; global phase equivalence is not automatically valid in every controlled context. Verify small reference cases independently and use appropriate symbolic, numerical or statistical methods for larger cases. Do not treat a simulator result as physical hardware evidence. HDL changes MUST preserve clock, reset, timing, signal and synthesis contracts; simulation equivalence alone does not establish physical timing closure. AI and tensor changes MUST preserve shape, dtype, numerical stability, determinism modes and model semantics. Distributed changes MUST preserve ordering, consistency, idempotency, failure and partition behavior under the declared model. Hybrid transformations MUST preserve inter-domain synchronization, capability negotiation and resource ownership. Future domains use their approved contracts rather than a closed list of assumptions.

## 9. Security, resources and operational behavior

Assess trust boundaries, validation order, authorization checks, capability propagation, secret handling, serialization of untrusted data and dependency exposure. Moving validation MUST NOT allow a side effect before validation succeeds. Preserve fail-closed behavior and distinguish recoverable errors from invariant violations. Review changes to logging and diagnostics for accidental disclosure; preserve stable error identifiers where required. Do not claim Safe Rust alone proves security.

Evaluate allocation patterns, checked arithmetic, memory lifetime, bounded operational queues, backpressure, cancellation responsiveness, cleanup, lock ordering, task ownership, retries and external effects. Compare resource usage under equivalent workloads and environments. Do not assume lower average latency establishes improved worst-case behavior. A performance regression outside approved criteria blocks acceptance; a material change in performance expectations requires explicit review. Benchmark budgets and sample sizes derive from the approved measurement design, not universal constants. Preserve resource accounting and report exhaustion without corrupting state or silently truncating results.

## 10. Compatibility and migration boundaries

Inventory public signatures, trait implementations, feature flags, command interfaces, configuration keys, serialized formats, artifact versions, diagnostic contracts and externally visible defaults. Preserve documented compatibility and assess known consumers. Private symbols may still be operationally significant through generated code, reflection-like registration or persisted names; inspect these uses. Use approved re-exports, adapters, deprecation and versioned contracts when needed. Do not maintain duplicate authoritative implementations indefinitely; record adapter ownership and retirement conditions.

A representation change affecting persisted data, IR, packages or artifacts requires explicit schema and compatibility assessment. If migration is necessary, route it to `migration.md`; record the old/new formats, preservation obligations, validation and recovery requirements. Do not execute older artifacts blindly when security assumptions are incompatible. No promise of universal future compatibility follows from a successful refactoring. Preserve extension data according to the owning format contract and reject unsupported required semantics explicitly.

## 11. Verification and acceptance procedure

Before changing behavior, capture applicable baseline tests and independent reference cases. Where feasible, execute the same verification against baseline and candidate using matched environments. A baseline failure is not permission to weaken the test; classify it and record whether it blocks the refactoring. New characterization tests MUST assert approved behavior, not freeze an identified defect. For equivalence tests, avoid using the same transformed algorithm as both implementation and oracle. Include negative, boundary, resource, cancellation, concurrency, serialization and compatibility cases where relevant. Test each affected configuration and integration boundary according to the approved matrix; record untested combinations and do not generalize beyond evidence.

Execute applicable formatting, compilation, linting, unit, integration, end-to-end, documentation, security, formal and performance checks under actual repository configuration. Preserve original failures and reruns. Inspect the complete change set, including deletions, moves, generated files and manifest changes. Verify module registration, public consumers and dependency boundaries. Map each obligation to evidence with exact candidate identity. Use canonical outcomes: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. Justify non-applicability. Required missing, failed or inconclusive evidence blocks acceptance; a green aggregate workflow cannot override it. Independent review must not be fabricated or replaced with self-approval.

## 12. Integration, recovery and handoff

Apply the established file completion, component completion and quality gate requirements to the affected scope. A refactoring candidate may be locally verified without being remotely committed, merged or released; report these states separately. Before authorized integration, revalidate base/head, dependency changes, effective protections and evidence validity. Material baseline or candidate changes invalidate affected evidence and require re-evaluation. Do not force-push, discard unrelated work or bypass checks to resolve integration conflicts.

Prepare a recovery strategy appropriate to the change: preserve baseline identities, reversible patches or authorized corrective commits; for persistent state use approved migration recovery procedures. A source revert does not automatically reverse external effects or schema changes. If integration fails, preserve evidence, contain effects within authorization, diagnose causes and request additional authority where needed. Verify resulting state independently where supported. Handoff MUST include changed paths, ownership mapping, equivalence obligations, verification outcomes, known limitations, remaining debt, recovery conditions and exact commit/PR status if applicable. Do not claim production readiness from refactoring acceptance alone.

## 13. Acceptance criteria

A refactoring is eligible for acceptance only when applicable criteria below are evidenced. These criteria supplement rather than replace constitutional and component requirements.

1. Assignment and exact repository baseline are identified.
2. Actual authorization covers the proposed operations and paths.
3. Change classifications reflect actual effects.
4. Applicable instructions and authoritative contracts are identified.
5. The structural problem and intended improvement are evidenced.
6. Alternatives and selected approach are justified.
7. Observable equivalence obligations are defined before evaluation.
8. Baseline behavior and known defects are distinguished from approved semantics.
9. Affected file inventory includes consumers and integration artifacts.
10. Dependency ordering and coordinated groups are documented.
11. Canonical ownership and identities are preserved or separately authorized.
12. Changed files have adequate implementation contracts.
13. Module registration and imports are verified.
14. Public API and feature compatibility are verified or separately authorized.
15. Serialization and artifact compatibility are verified where applicable.
16. Safe Rust requirements remain enforced.
17. Security validation and authorization boundaries remain effective.
18. No arbitrary architectural resource ceilings are introduced.
19. Resource, cancellation and concurrency obligations are verified.
20. Domain-specific semantic equivalence is evidenced.
21. Independent reference oracles are used where required.
22. Regression tests preserve meaningful assertions.
23. Required performance criteria are evaluated under recorded conditions.
24. Applicable verification outcomes are recorded against the exact candidate.
25. Required failures and missing evidence block acceptance.
26. Recovery and integration plans are appropriate to actual effects.
27. Final change set and resulting state are verified where supported.
28. Handoff reports limitations, outstanding work and actual repository status.

## 14. Verification scenarios

The following scenarios define expected procedural outcomes, not claims of executed tests.

| Scenario | Required outcome |
|---|---|
| Private helper extraction preserves all obligations | Accept only after applicable equivalence and integration checks pass |
| Public type moved without compatible import | Block pure refactoring acceptance; require compatibility resolution |
| Duplicate canonical IR introduced | Reject competing authority |
| Existing test exposes a defect | Preserve assertion and route defect correction |
| Baseline cannot compile | Record blocked or inconclusive evidence; do not invent baseline success |
| New dependency added for convenience | Require deliberate dependency review and authorization |
| Fixed qubit or processor ceiling added | Reject arbitrary architectural limit |
| Operational budget derived from capability | Verify validation, accounting and exhaustion behavior |
| Validation moved after external side effect | Reject security regression |
| Cancellation now leaks a reservation | Reject resource and cancellation regression |
| Lock order changed | Verify concurrency and deadlock obligations |
| Quantum equivalence only checked on basis inputs | Require adequate approved equivalence evidence |
| HDL simulation passes but timing evidence absent | Do not claim physical timing closure |
| Numerical tolerance enlarged after failure | Reject unsupported acceptance criterion change |
| Serialized field removed | Require compatibility and migration assessment |
| Feature-gated consumer omitted | Block affected configuration acceptance |
| Generated parser manually modified | Require authoritative generation procedure or approved exception |
| Benchmark improves average but violates required tail bound | Reject performance acceptance |
| CI summary green with required check skipped | Block gate; report actual check outcome |
| Baseline changes after review | Revalidate affected evidence and authorization |
| Refactoring requires unrelated bug fix | Obtain separate or expanded authorization and evidence |
| Local candidate verified but remote state unknown | Report local status only; do not claim merge or release |

## 15. Evidence, limitations and specification maintenance

Use the established agent evidence and completion reporting procedures. A refactoring record SHOULD reference assignment, baseline, candidate identity, authority, classification, purpose, alternatives, inventory, dependency graph, equivalence matrix, verification environment and outcomes, review, recovery plan, integration state and outstanding limitations. These are proposed procedural fields, not a new canonical serialized schema or mandatory external tracker. Storage and retention follow approved policy and confidentiality requirements. Do not impose fixed universal evidence size or retention limits.

This draft was prepared against the retrieved AGENTS.md, src/lib.rs and CONTRIBUTION/governance/authorization.md at revision `86953f4af2459c3a3ebc598397e77fa47938c9af`, with partial inspection of the preceding maintenance README, bug resolution and quality gates in the cumulative archive. It does not establish an exhaustive repository audit, executed refactoring, compilation, equivalence testing, security scanning, performance benchmarking, hardware verification or independent review. The proposed procedure and acceptance matrix require approval. No remote changes are implied. Future amendments MUST identify dependent specifications, preserve constitutional requirements and obtain applicable authorization before adoption.
