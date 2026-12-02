# Zamani Compatibility Migration Specification

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/compatibility/migration.md |
| Parent | CONTRIBUTION/compatibility/README.md |
| Authority | Root AGENTS.md and approved component contracts |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Status | Proposed normative specification; approval required |
| Scope | Compatibility-driven transformations of versioned contracts and artifacts |

## 2. Purpose and boundaries

Normative terminology inherits AGENTS.md. Migration MUST preserve the required meaning of information when crossing contract revisions. It is an explicit transformation, not a version comparison, a parser fallback, a promise of universal execution, or an authorization to break an interface. This document governs contributor obligations and evidence, not a new global migration service. Component owners retain their schemas, transformations, validation and public APIs. The separate maintenance/migration.md specification governs operational maintenance and rollout procedures; it MUST consume compatibility evidence rather than redefine semantic equivalence.

Apply this specification to source editions, AST and IR schemas, packages, manifests, lockfiles, configuration, persistent data, checkpoints, protocols and compiled artifacts where a declared migration contract exists. External formats retain their own authorities and translation boundaries. POCO-REAF requires explicit adaptation where necessary, not unsupported execution claims. Quantum semantics remain owned by quantum::ir; ZQN remains a noise layer. No implementation or repository mutation is authorized by this draft.

## 3. Repository reconciliation

At the stated revision, AGENTS.md requires format migration to preserve required meaning and the contribution architecture identifies both compatibility/migration.md and maintenance/migration.md. The inspected src/quantum/ir/compatibility/migration.rs defines explicitly registered transformations, opaque payloads, caller-selected policies, deterministic and transactional intent, and rejects fabricated historical migrations. Its migration engine identity is distinct from semantic IR version identity. The previously inspected core/version.rs owns version semantics; it does not own transformation execution. The preceding format_versioning.md documents this separation.

The quantum migration implementation declares configurable defaults of 1024 steps and 256 MiB payload size. These are operational safeguards, not universal machine or artifact capacity ceilings. Do not propagate them into unrelated components. A policy permitting loss does not itself constitute user authorization. The engine's opaque payload cannot establish semantic equivalence without the owning schema's validation. The documented current quantum IR version is 1.0.0; no historical transition is to be invented. Source declarations and comments are evidence of intended contracts, not proof of successful execution or exhaustive integration.

## 4. Ownership and migration inventory

Before proposing a migration, record the canonical owner, source and target contract identities, exact revisions, supported encodings, required extensions, dependencies, consumers, observable semantics, security assumptions and affected public interfaces. Identify existing adapters and migration registries before creating anything. Distinguish observed implementation, proposed implementation, verified support and unsupported transitions. Record whether direct reading, explicit conversion, recompilation, re-export, or rejection is appropriate. Do not require migration merely because versions differ.

The schema owner defines meaning and valid representations; the compatibility owner assesses direction and supported pairs; the migration owner implements transformations; the serializer owns framing; the validator establishes structural and semantic validity; the execution owner independently verifies target capabilities and security policy. Danga may coordinate approved operations but must not duplicate these authorities. A contributor must resolve conflicting ownership before implementation.

## 5. Migration contract

Every supported transition MUST have an independently reviewable contract containing:

- Stable transition identity and implementation revision, exact source and target contract identities and supported direction.
- Preconditions, required capabilities, input validation, output schema, postconditions and declared semantic equivalence relation.
- Field-by-field mapping, defaults justified by source semantics, units, numeric conversion, identifier and reference preservation, extension handling and dependency changes.
- Explicit loss classification, affected observables, authorization requirements, and reversibility classification.
- Resource accounting, cancellation boundaries, failure taxonomy, transaction scope and recovery strategy.
- Determinism conditions, provenance, verification fixtures and measurable acceptance criteria.

A transition must not be registered merely to satisfy a version range. Identity conversion is allowed only when the owner establishes identical interpretation and valid framing; relabeling bytes is not evidence. An unsupported historical schema remains unsupported until authoritative fixtures and semantics exist. Registration and selection must reject conflicting identities or ambiguous mappings unless an approved deterministic policy resolves them.

## 6. Planning and negotiation

Resolve the requested target against explicit consumer support, security policy and required capabilities. Validate source identity before selecting any transformation. Prefer direct consumption when the contract permits it and validation succeeds. Otherwise obtain an authorized migration plan using registered transitions. Evaluate each edge for direction, preconditions, loss, resource cost and security restrictions. Detect cycles and unreachable targets without unbounded search; use invocation budgets and deterministic ordering. Multiple paths must be resolved by documented policy, not incidental collection order. A cheaper path must not override semantic or security requirements.

Record the selected transition sequence, registry revision, policy identity, source digest and intended target. Revalidate these inputs at execution to prevent stale plans and substitution. A plan is not execution evidence. Downgrades require explicit support and assessment of lost features, security protections and dependencies; do not infer reversibility from an upgrade. If no valid path exists, return a structured unsupported-transition result and preserve the source.

## 7. Semantic preservation and loss

Lossless is the default. Define equivalence using the owning domain's observables, not byte equality alone. Preserve identity relationships, ordering where meaningful, units, precision, effects, ownership, permissions, error semantics and required metadata. Canonical re-encoding may change bytes without changing meaning; record both digests. A default value may be inserted only when it represents the source contract's meaning. Never infer missing permissions, capabilities or measurement results.

Classical migration must preserve specified numeric, control-flow and memory semantics. Quantum migration must preserve declared operations, parameters, logical identities, measurement and classical feedback semantics, timing constraints and applicable model invariants. Approximation requires owner-defined equivalence or tolerance and explicit authorization. HDL migration must preserve clock/reset, signal width, timing and concurrency semantics. Distributed migration must preserve identity, ordering, consistency and trust contracts. AI/data migration must preserve tensor shape, dtype, preprocessing, units and model metadata where required. These are assessment categories, not claims that all domains currently implement migrations.

Lossy conversion requires a declared loss manifest, policy permission and explicit authorization covering affected information and downstream use. Report exact discarded or approximated semantics and whether restoration is possible. Do not allow loss of mandatory security or correctness invariants even with ordinary loss permission. A lossy result must never be labeled lossless. Unknown semantics cannot be classified as harmless by assumption.

## 8. Extensions and schema evolution

Classify extensions and fields using the authoritative source schema. Required unknown semantics block semantic migration unless a registered handler understands them. Optional opaque data may be preserved only if the target contract supports preservation without changing its meaning or violating security policy. Preserve namespace, identity, version, payload and association with the owning object. Distinguish opaque transport from semantic acceptance. Reject unsupported critical extensions, collisions, invalid encodings and unknown data whose requiredness cannot be determined safely.

If target encoding cannot preserve required opaque information, reject rather than silently discard. Authorized optional loss must be recorded. A round trip through an older representation must not erase newer data when preservation is promised. Extension handlers must be explicitly selected and validated; untrusted identifiers must not trigger arbitrary code loading. Do not create a parallel semantic IR to accommodate extensions.

## 9. Execution and transaction protocol

1. Establish authorization, source identity, trust boundary, target contract and resource policy.
2. Validate framing, integrity and source semantics to the extent required by the registered transition; reject malformed or unsupported input.
3. Pin the migration plan, registry, dependencies and policy. Keep the source immutable or retain a verified recovery copy.
4. Execute each transition in isolated working state, validating declared preconditions and postconditions and accounting for cumulative resources.
5. Verify target schema, semantic equivalence, extensions, integrity, security and applicable capabilities independently of transformation success.
6. Produce provenance and a complete result; publish atomically where the storage contract permits it. Otherwise use an approved durable commit/recovery protocol with explicit visibility guarantees.
7. On failure or cancellation, discard unpublished output, preserve source and report recovery state. Never report a partial result as a completed migration.

For persistent stores, define concurrency control, snapshot consistency, durable publication and recovery from interruption. A multi-store migration cannot claim global atomicity without an established protocol. For streaming formats, define checkpoint boundaries and whether partial output is visible; unverified output must remain distinguishable and must not be consumed as a committed artifact. External irreversible effects require separate authorization and a documented compensation or recovery plan. Do not claim rollback where only forward recovery exists.

## 10. Resource and security policy

Use Safe Rust and existing resource managers or caller-selected policies. Account for input, expanded and intermediate payloads, allocations, graph traversal, recursion, temporary storage, I/O, time and concurrency as applicable. Use checked arithmetic and conversions; reject invalid sizes before allocation. Budget exhaustion is a structured operational failure, not a semantic incompatibility. An absent explicit limit delegates to the enclosing policy and does not override physical or security constraints. Fixed schema widths are representation constraints, not machine capacity limits; changes require version review.

Treat all external bytes, metadata, registry inputs and migration plugins as untrusted. Validate framing and authentication where required, prevent path traversal, decompression abuse, identifier collisions, downgrade attacks and unauthorized dependency resolution. Preserve authorization boundaries and do not execute migrated code merely to inspect it. A valid signature on the source does not automatically authenticate transformed output; retain source verification evidence and apply the target signing policy through authorized mechanisms. Do not expose secrets in diagnostics or provenance. No telemetry or network access is implied by migration; respect offline and privacy requirements.

## 11. Results, diagnostics and provenance

Use existing owner-defined result types and structured diagnostics; the following are required distinctions, not a proposed universal enum: direct consumption, migrated and verified, unsupported transition, invalid source, policy denied, capability unavailable, resource exhausted, cancelled, transformation failed, target invalid, equivalence unverified, publication failed and recovery required. Distinguish retryable from permanent failures. Include transition identity, source and target versions, failed stage and actionable context without leaking sensitive data. Preserve original causes where appropriate.

A successful result must record source and output identity/digests, transition sequence and implementation revisions, policy and registry identity, required capabilities, validation evidence, loss manifest, and publication status. Record nondeterministic operational metadata separately from deterministic content identity. Identical pinned inputs and policies must yield identical canonical results or the documented equivalence relation; no reliance on wall clock, random state, addresses or unordered iteration. A migration report must not assert tests that were not run.

## 12. Integration and release requirements

Consume compatibility/README.md for claim structure, api_stability.md for interface changes, backward_compatibility.md and forward_compatibility.md for direction, platform_compatibility.md for target assumptions and format_versioning.md for schema identities. Future deprecation and maintenance specifications must preserve this contract. Component-specific implementation plans must identify actual files, public APIs, dependency direction, validation owners and tests before code changes. Do not assume a planned directory or module is registered or compiled.

Release evidence must identify supported source/target pairs, migration availability, direct-read alternatives, known exclusions, loss and downgrade policies, required resources and recovery instructions. Update relevant documentation and fixtures together with authorized changes. Retain historical readers or migration tools according to approved support policy; do not remove them merely because a newer version exists. A breaking transition requires the applicable authorization and release review. A successful migration is not proof of execution readiness on a particular target.

## 13. Verification matrix

Each applicable row requires pinned fixtures, expected outcome, actual outcome and reproducible command or review evidence. Mark non-applicable rows with owner-approved justification; mark unexecuted rows explicitly.

| Scenario | Required outcome |
|---|---|
| Exact supported contract | Direct read when allowed; no fabricated transition |
| Known older readable contract | No unnecessary semantic conversion |
| Registered lossless edge | Target valid and declared observables preserved |
| Multi-edge chain | Every edge validated; final target exact |
| Missing historical schema | Unsupported; source unchanged |
| Future unknown semantics | Reject or approved opaque preservation only |
| Ambiguous registry entries | Reject or documented deterministic resolution |
| Cyclic graph | Bounded deterministic termination |
| Unauthorized downgrade | Policy denial before transformation |
| Authorized lossy conversion | Exact loss manifest and target validation |
| Required unknown extension | No semantic acceptance without handler |
| Optional preserved extension | Round-trip preservation of identity and payload |
| Malformed framing or invalid source | Structured rejection before unsafe processing |
| Numeric overflow or precision loss | Reject or explicitly authorized documented conversion |
| Resource exhaustion | No committed partial output; distinguish from incompatibility |
| Cancellation at each stage | Defined recovery state and preserved source |
| Failure in intermediate edge | No final publication |
| Concurrent source change | Detect stale plan or use verified snapshot |
| Tampered registry or payload | Integrity/security rejection |
| Interrupted publication | Recover according to declared durability contract |
| Repeated pinned execution | Deterministic canonical output or declared equivalence |
| Cross-platform execution | Equivalent results within declared platform scope |
| Invalid target semantics | Reject even if transformation returned success |
| Sensitive diagnostics | No secret leakage |

Include property-based tests for mappings, reference integrity and round trips where meaningful; fuzz untrusted framing and schema decoders; use boundary tests for configured budgets and representation widths. Test actual historical fixtures only when provenance is established. Synthetic fixtures must be labeled as synthetic and cannot establish historical support. For irreversible or lossy transitions test the declared recovery procedure rather than asserting inverse equivalence.

## 14. Acceptance criteria

A migration contribution is acceptable only when applicable criteria are evidenced:

1. Canonical owner and exact source/target identities are recorded.
2. Repository baseline and governing instructions are reconciled.
3. Direct-read versus migration decision is justified.
4. Every transition is explicitly registered and implemented.
5. No fabricated historical schema or migration is claimed.
6. Preconditions and postconditions are independently verifiable.
7. Field mappings and defaults preserve declared meaning.
8. Equivalence relation and observables are documented.
9. Lossless operation is the default.
10. Lossy operation has explicit authorization and a loss manifest.
11. Required unknown semantics cannot be silently accepted.
12. Promised opaque preservation is verified.
13. Downgrade policy is explicit and enforced.
14. Plan selection is deterministic and cycle-safe.
15. Stale plans and registry substitution are detected.
16. Source validation precedes transformation.
17. Target validation precedes publication.
18. Failure and cancellation preserve source or verified recovery state.
19. Publication guarantees match the actual storage contract.
20. Resource budgets are configurable or negotiated and enforced cumulatively.
21. No arbitrary architectural capacity ceiling is introduced.
22. Safe Rust and existing trust boundaries are preserved.
23. Integrity and authentication requirements are enforced independently.
24. Diagnostics distinguish unsupported, denied, exhausted and failed outcomes.
25. Provenance identifies actual transitions, policies and validation evidence.
26. Reproducibility and applicable round trips are verified.
27. Cross-domain and platform claims are limited to verified scope.
28. Recovery and rollback claims have corresponding evidence.
29. Existing public capabilities are not removed without authorization.
30. Unexecuted tests, exclusions and unresolved decisions are explicitly reported.

## 15. Review and unresolved verification

Reviewers must check the actual component contracts, not just this policy. The present draft is based on scoped static repository inspection and the cumulative contribution documents. No compilation, executable migration tests, historical fixture audit, full registry inventory, storage crash testing or repository-wide security audit was performed. The quantum migration module's stated transaction and determinism contracts must be tested before implementation readiness is asserted. Component-specific supported pairs, schema mappings, storage guarantees, resource defaults and authorization mechanisms remain with their owners and require evidence; this document does not invent them.

If an existing implementation conflicts with these proposed obligations, record the discrepancy and seek an approved reconciliation rather than silently rewriting code or weakening AGENTS.md. Approval of this document does not authorize a particular migration or release. No source implementation, dependency changes or pull request are included.
