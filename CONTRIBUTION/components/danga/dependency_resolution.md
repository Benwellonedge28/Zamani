# Dependency resolution

Status: Proposed normative contribution standard

## 1. Purpose

Resolve package constraints without hidden semantic or resource assumptions.

## 2. Governing authority

Root AGENTS.md, applicable nested instructions and approved Danga designs govern this document. Resolve conflicts before implementation. This document does not authorize new source paths or claim existing functionality.

## 3. Inputs

Resolution consumes validated manifests, source policy, target capabilities, feature requirements, lock state and an identifiable registry snapshot. Separate candidate discovery from constraint solving.

## 4. Solver contract

A successful graph satisfies every applicable version, feature and source constraint. Define deterministic tie breaking and cycle policy according to approved semantics. Report conflicts with causal constraint chains; distinguish unsatisfiable from budget exhaustion.

## 5. Scale

Use configurable search budgets, cancellation and incremental graph processing where justified. Never silently discard candidates to satisfy a fixed graph size. Locked mode rejects unauthorized changes; offline mode uses only locally available evidence.

## 6. Safety and resources

First-party implementation MUST use Safe Rust unless an explicitly approved audited exception applies. Fallible operations MUST return structured errors. Operational budgets MUST derive from configuration, capabilities or policy; justified representation and protocol bounds MUST be documented. Cancellation MUST preserve consistent state.

## 7. Integration and implementation order

Before implementation, identify actual owning files, canonical types, imports, consumers, error contracts and compatibility obligations. Establish independent identities and interfaces before dependent services and adapters. Each nontrivial file requires an approved file-level contract and integration tests. Do not modify manifests, source or CI during documentation-only work.

## 8. Acceptance criteria

Property tests verify all returned constraints; conflicting, cyclic, cancelled and resource-limited cases produce distinct outcomes. Record the inspected commit, exact tests, results and unresolved limitations. Unsupported behavior MUST NOT be represented as success.

---

## 9. Repository baseline and authority reconciliation

This revision is grounded in commit `86953f4af2459c3a3ebc598397e77fa47938c9af`, root AGENTS.md §45, Danga master design §§4–6 and the detailed core/model/version.md specification. The attempted resolver/solver/search.md specification was absent. The following requirements refine the contribution standard; they do not ratify missing source contracts or claim a working resolver.

| Responsibility | Planned authority under crates/danga/src/ |
|---|---|
| Native version value | core/model/version.rs |
| Resolved identity | core/identity/package.rs |
| Content identity | core/identity/artifact.rs |
| Dependency declaration | manifest/model/dependency.rs |
| Feature declaration | manifest/model/feature.rs |
| Constraint representation | resolver/model/constraint.rs |
| Candidate representation | resolver/model/candidate.rs |
| Graph representation | resolver/model/graph.rs |
| Validated solution | resolver/model/solution.rs |
| Search orchestration | resolver/solver/search.rs |
| Constraint propagation | resolver/solver/propagation.rs |
| Reversible decisions | resolver/solver/backtrack.rs |
| Candidate ordering | resolver/solver/ordering.rs |
| Feature closure | resolver/features/unification.rs |
| Conditional requirements | resolver/features/predicates.rs |
| Conflict evidence | resolver/explain/conflict.rs |
| Causal paths | resolver/explain/path.rs |
| Explanation rendering | resolver/explain/report.rs |
| Durable graph | lockfile/model/graph.rs |
| Lock verification | lockfile/operations/verify.rs |
| Source retrieval | package/sources/ and registry/client/ |
| Trust decision | security/trust/ and policy/engine/ |
| Admission and accounting | resource/management/ |
| Durable commit | transaction/ and storage/ports/ |

These paths follow the planned master tree, not verified source files. Resolve any discrepancies with approved detailed specifications before implementation. Do not create a second version or identity model inside the resolver.

## 10. Immutable resolution inputs

A resolution invocation MUST bind a validated manifest revision, workspace membership, root selections, target descriptors, requested features, source aliases, trust policy revision, lockfile state, update scope, resolver contract version and an identifiable candidate universe. Discovery may require separately authorized I/O; the solver itself consumes immutable evidence and MUST NOT fetch candidates implicitly. A snapshot may be materialized lazily through an explicit read-only interface only if its consistency and completeness semantics are defined. A changing registry must not silently change an in-progress search.

A candidate carries its source-qualified package identity, expected artifact digest, dependency and feature declarations, target predicates and evidence references. A dependency request is not a PackageId. Aliases are resolved by the source authority before identity construction. PackageId and ArtifactId are distinct: same identity with conflicting immutable bytes is an integrity failure, not another candidate to rank. Missing metadata, denied access and a verified empty candidate set are distinct states. Do not infer the latter from an unsuccessful request.

## 11. Version and constraint semantics

Native versions use the proposed core Version contract: SemVer 2.0.0, canonical decimal strings for major/minor/patch, numeric comparison by length then bytes, prerelease ordering and build metadata retained in identity. Range matching MUST use precedence_cmp rather than total Ord; total Ord adds build-vector ordering only for deterministic identity tie-breaking. External version schemes require explicit adapters; never coerce foreign syntax into SemVer. Constraint grammar, prerelease admission, range endpoints and multiple-version coexistence rules require ratified specifications before coding. Do not infer these from Cargo behavior.

Conjunctions require all applicable predicates; alternatives require a declared disjunction contract. Preserve the origin of each constraint, including root, transitive edge, feature activation and target condition. A policy denial is not a mathematical version conflict. Unknown required predicate semantics must fail explicitly. An optional dependency is inactive only under the declared activation rules, not because the solver finds it inconvenient.

## 12. Search and propagation contract

The proposed implementation may use deterministic backtracking or an equivalent complete solver under its declared finite model. Normalize constraints and candidate ordering, propagate consequences until a fixed point or contradiction, choose an unresolved decision using a documented stable ordering, record reversible state, apply the candidate, and repeat. On contradiction restore the exact previous decision state, including activated features, edges and provenance. A complete solution is independently checked against all active requirements before publication. A solver that stops early MUST report incomplete status rather than unsatisfiability. Completeness claims require proof of exhaustive search or a sound contradiction certificate over a complete universe.

Use sparse adjacency and indexed candidate sets; avoid a dense package-by-package matrix. Use an explicit work queue or stack for deep graphs. Deduplicate propagation events by state revision and semantic key, not by name alone. Memoized conflicts must include the relevant constraint context and snapshot identity; never reuse across incompatible policies or candidate universes. Heuristics may change search cost, but must not silently change allowed solutions. Parallel search requires deterministic selection of the accepted solution under the documented ordering, not first thread to finish.

## 13. Feature and target closure

Feature activation consumes declared rules and emits additional constraints until no new activation is possible. Track feature sets by the approved package-instance and target scope. Do not merge features across incompatible source identities or target contexts merely because names match. Where the approved feature model is monotone, a worklist terminates over a finite declared feature universe; nonmonotone rules require an explicit solver contract. Feature cycles and package dependency cycles are different phenomena. Identify strongly connected components using an iterative or resource-admitted traversal; apply the approved cycle policy rather than deleting edges. A target predicate consumes validated target evidence, not an assumed local host architecture. Unknown capability evidence cannot establish satisfaction. Resolution feasibility does not reserve hardware or authorize execution.

## 14. Determinism and selection policy

Equivalent normalized inputs, candidate universe, policy and resolver version MUST yield equivalent canonical solutions and diagnostics. Define candidate ranking in the solver ordering contract, including lock preference, update scope, version precedence, identity tie-break and source policy. No implicit preference for a public registry or fastest responding mirror. Stable ordering must not depend on hash iteration, thread scheduling, locale, wall-clock time or filesystem enumeration. The master design does not ratify a highest-version or minimal-version policy; that decision belongs in the approved solver specification. Record the selection policy revision in reproducibility evidence.

## 15. Locked, offline and frozen operation

Locked mode validates the existing graph and rejects changes rather than rewriting it. Offline mode forbids network access including registry discovery, refresh and implicit authentication. Frozen mode combines both restrictions. Offline metadata freshness must be reported accurately; a stale trust record may be accepted only under explicit policy, never relabeled current. A missing local artifact is distinct from an unsatisfiable graph. Updates must be scoped, previewable and explain all graph changes, including necessary transitive changes; if scope is insufficient, request authorization rather than silently widening it. Dry-run cannot perform unauthorized discovery or durable mutation.

## 16. Resources, errors and cancellation

Account for candidate metadata bytes, active edges, constraint objects, decision trail, propagation work and explanation storage. Admission comes from caller policy and available resources; no fixed architectural package, recursion, version or iteration ceiling. Use checked arithmetic and fallible reservation where supported. Poll cancellation at discovery, propagation, branching, backtracking and verification boundaries. Resource denial, cancellation, unsupported semantics, integrity failure, policy denial, incomplete universe and proven unsatisfiability require distinguishable outcomes. Exact resolver error codes and result variants require ratification; reuse applicable core codes rather than inventing parallel error systems. Diagnostic truncation must be explicit and must not convert incomplete evidence into a proof. Preserve the last committed lockfile on all failed searches.

## 17. Lockfile publication and recovery

The lockfile authority serializes the verified solution with exact source identities, artifact digests, features, graph edges, resolver/schema versions and required provenance. Canonical serialization must not use Rust memory layout or std Hash output. The resolver returns a staged solution, not a filesystem mutation. The application verifies authorization and expected manifest/lock revisions, stages writes, and commits through the transaction and storage authorities. Concurrent edits cause conflict or explicit re-resolution, never last-writer-wins. A crash before commit leaves the prior durable state or an explicitly recoverable journal. Cancellation after commit must report committed state accurately. No secrets in graph keys, lockfiles or diagnostics. No package scripts execute during solving.

## 18. Independent-file-first implementation gates

1. Ratify Version, Digest, PackageId, ArtifactId, error and canonical encoding contracts.
2. Ratify manifest dependency, feature and target predicate semantics and snapshot completeness contracts.
3. Define independent constraint, candidate and graph invariants and validated solution contract.
4. Define ordering and propagation contracts, then reversible decision trail and search orchestration.
5. Integrate feature closure and predicate evaluation with explicit dependency direction; resolve cycles in the source dependency graph before coding.
6. Define conflict evidence and independent solution validation; explanation rendering consumes evidence without changing solver decisions.
7. Integrate lockfile verification, source adapters, resource policy and application transaction boundaries.
8. Register facades and run unit, property, integration, compatibility and failure-injection suites.

This is a proposed sequence, not authorization to create files. Every file needs its own approved public signatures, imports, invariants, error mapping, resource and cancellation contract, consumers, tests and migration requirements. Do not introduce placeholder implementations to satisfy directory inventory.

## 19. Mandatory verification matrix

| Scenario | Required observable result |
|---|---|
| Same name/version, different sources | Distinct identities |
| Same identity, different immutable digest | Integrity failure |
| Source alias normalization | Stable canonical source identity |
| 1.0.0+a versus 1.0.0+b | Equal precedence, distinct identity |
| Very large numeric version | Correct magnitude comparison |
| Leading zero in native core version | Invalid input |
| Unsupported external version scheme | Explicit unsupported outcome |
| Permuted candidate enumeration | Same canonical solution |
| Permuted manifest ordering where semantically irrelevant | Same canonical solution |
| Compatible transitive constraints | All active edges verified |
| Contradictory complete universe | Sound conflict evidence |
| Missing registry page | Incomplete universe, not conflict |
| Cancel during propagation | Cancelled, no lock mutation |
| Budget exhausted during backtrack | Resource-limited, not conflict |
| Failed branch activates feature | Activation removed on rollback |
| Optional dependency inactive | No unauthorized activation |
| Feature closure with repeated activation | Stable fixed point under approved rules |
| Unknown target capability | No fabricated feasibility |
| Package cycle | Approved cycle policy applied |
| Deep dependency chain | No arbitrary depth rejection or uncontrolled stack growth |
| Locked graph mismatch | Reject change, preserve lock |
| Offline missing metadata | No network, explicit missing evidence |
| Frozen mode | No network or graph mutation |
| Stale trust evidence | Accurate freshness and policy decision |
| Scoped update requires wider change | Explicit scope conflict or approval |
| Concurrent manifest edit | Stale solution cannot commit |
| Crash during staged write | Recoverable state, no false success |
| Corrupted lockfile digest | Integrity failure |
| Unknown required schema | Reject without reinterpretation |
| Parallel completion order varies | Stable accepted solution |
| Conflict cache from older snapshot | No invalid reuse |
| Malformed metadata | Structured error, no panic |
| Secret in source credential | Redacted diagnostics and canonical records |
| Solver success with invalid edge | Independent verifier rejects |
| Untrusted package hook | No execution during solving |
| Diagnostic budget exhausted | Explicitly incomplete explanation |

Use deterministic injected providers and budgets. For small finite generated universes compare solver results with an exhaustive reference oracle; verify soundness and completeness within the declared model. Test ordering laws, rollback equivalence, graph invariants, canonical round trips, resource accounting and cancellation at every effect boundary. Record seeds, fixture digests, policy and resolver versions. Large-scale benchmarks must report graph shape, candidate counts, work and peak memory; no unsupported complexity or performance guarantee.

## 20. Completion and production evidence

A contributor MUST record inspected commit, applicable instructions, approved specifications, exact changed paths, unresolved authority conflicts, commands, test results and resource measurements. Production readiness requires validated solution semantics, deterministic replay, offline enforcement, transactional recovery, independent graph verification and security review. Missing solver specifications, crate integration and unratified range/feature/cycle policies remain blockers. This revision is documentation only; no source implementation or executable test result is asserted.

End of `CONTRIBUTION/components/danga/dependency_resolution.md`.
