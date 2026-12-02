# Zamani Deprecation Specification

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/compatibility/deprecation.md |
| Parent | CONTRIBUTION/compatibility/README.md |
| Authority | Root AGENTS.md and approved component contracts |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Status | Proposed normative specification; approval required |
| Scope | Lifecycle of published computational and interoperability contracts |

## 2. Purpose and boundaries

Deprecation MUST communicate a controlled transition away from a published contract. It is not removal, a security revocation, permission to change behavior, or proof that a replacement exists. Normative terminology inherits AGENTS.md. This specification applies to language syntax, standard-library APIs, compiler interfaces, IR semantics, serialized formats, protocols, package interfaces, hardware adapters and public tooling contracts. Private implementation changes remain subject to their own contracts. Component owners retain lifecycle authority within governance; this document creates neither a universal registry nor a new runtime service. POCO-REAF requires preserving meaning through supported adaptation, not claiming perpetual native execution on every target. Safe Rust remains mandatory. Quantum semantics remain owned by quantum::ir; ZQN is a noise layer.

## 3. Repository reconciliation

AGENTS.md requires intentional, documented and authorized breaking changes, deprecation, removal strategies and preservation of existing public capabilities. CONTRIBUTION/ARCHITECTURE.md identifies deprecation.md in compatibility. The inspected src/stdlib/contract.rs defines Stability::Deprecated, Deprecation metadata with a reason, optional removal version and optional replacement ContractId. Its constructor rejects an empty reason and removal versions without strictly greater semantic precedence than the introduction of deprecation. Its builder rejects inconsistent stability and metadata. These are standard-library contracts, not global lifecycle types. A missing replacement or removal version is representable and MUST NOT be interpreted as automatic permission to remove. The version comparator excludes build metadata from precedence. CompatibilityPolicy permitting breaking changes does not authorize them. Existing tests in source are evidence of intended behavior, not evidence of a passing test run. Do not modify these types or impose their representation on other owners through this document.

## 4. Inventory and ownership

Before proposing deprecation, the contributor MUST identify the canonical contract owner, stable identifier, revision, visibility, lifecycle state, published guarantees, consumers and dependency edges. Inventory source, binary, behavioral, semantic, data, serialization, portability, extension and documentation effects as applicable. Include indirect consumers, generated code, persisted artifacts, offline users, external integrations and supported targets. Distinguish verified usage from unknown usage; absence of telemetry or repository references is not proof of absence of consumers. Identify nested instructions and governing decisions. Do not introduce telemetry to discover consumers without authorization. Record unresolved ownership or conflicting guarantees and block the transition until reconciled.

## 5. Lifecycle and authorization

The following are conceptual review states, not a mandatory enum: proposed, approved for notice, deprecated and supported, eligible for retirement, approved for removal, retired, and withdrawn proposal. A proposal has no effect on consumers. Publication requires owner approval and applicable governance authorization. A deprecated contract retains its declared behavior and support obligations unless a separately authorized policy changes them. Eligibility requires evidence that published conditions are satisfied; it is not removal authorization. Removal requires an independent decision and compatibility review. Withdrawal MUST update notices and metadata consistently without rewriting historical records. No fixed release count, elapsed time or version interval is imposed globally; the owner MUST document an appropriate transition window or an indefinite support policy. A calendar date or version threshold alone MUST NOT trigger destructive changes.

## 6. Deprecation proposal contract

A proposal MUST record the owner and affected identity; current and proposed lifecycle state; rationale and alternatives; affected compatibility dimensions; evidence of consumer impact; introduction revision; proposed retirement conditions and optional planned removal version; replacement identity or explicit absence; migration and adapter availability; known limitations; security implications; resource and platform impacts; communication plan; validation plan; rollback or withdrawal strategy; and required approvals. Every assertion MUST be linked to evidence or marked unresolved. Where a version ordering is used, use the owning contract's comparator and identity domain. Do not compare package versions with IR schema versions. A replacement identifier MUST resolve to an approved contract before claiming availability. A proposal MUST distinguish a planned future feature from a working replacement.

## 7. Replacement and migration

The owner MUST compare the old and replacement contracts using documented observable semantics, effects, permissions, errors, precision, determinism, resource behavior and target constraints. A replacement with narrower capabilities MUST disclose the difference and provide an authorized transition or preserve the old path. An adapter MUST use canonical types and preserve required meaning. Migration MUST follow compatibility/migration.md; no implicit reinterpretation, fabricated historical steps or silent data loss. Lossy migration requires explicit policy and authorization. Provide reproducible examples and fixtures for supported paths, including failure and recovery. If no replacement exists, explain why and define support or retirement conditions; do not invent a substitute. Migration availability MUST be verified independently of compatibility declarations. Offline migration MUST remain possible wherever the existing contract guarantees offline operation.

## 8. Diagnostics and communication

Notices MUST identify the affected contract, reason, effective revision, replacement or its absence, migration guidance and retirement status. Diagnostics MUST be structured where the component supports structured diagnostics, distinguish warning from unsupported-feature error, and preserve source location where applicable. Warning emission MUST NOT change semantics, introduce hidden network activity, leak secrets, or create unbounded diagnostic amplification. Deduplication and suppression MUST respect caller policy and must not hide mandatory security failures. A build configured to reject warnings may fail by explicit policy; this is distinct from removing the deprecated capability. Publish notices in the authoritative documentation, release notes and applicable tooling metadata. Maintain accessible offline documentation for offline-supported workflows. Correct stale notices and preserve historical release records.

## 9. Domain integration

| Domain | Required treatment |
|---|---|
| Grammar and frontend | Preserve accepted syntax and AST meaning within the supported edition; diagnostics must not silently rewrite source. |
| Semantic analysis and IR | Preserve types, effects, identities and operation meaning; use explicit versioned lowering or migration. |
| Quantum | Preserve measurement, reset, control, timing and model semantics; distinguish hardware availability from semantic retirement. |
| HDL and embedded | Preserve clock, reset, timing and resource contracts; validate replacement on declared targets. |
| AI and scientific | Preserve numeric tolerances, tensor/data semantics, reproducibility and declared stochastic behavior. |
| Distributed and networking | Negotiate protocol support, mixed-version behavior and failure semantics; avoid silent downgrade. |
| Danga and build tooling | Preserve declared manifest, lockfile, package and artifact contracts; do not assume a crate is registered merely from its path. |
| Standard library | Use existing owner-local lifecycle metadata and compatibility policy. |
| Hardware and backends | Declare actual capability changes, distinguish unsupported hardware from deprecated APIs, and validate alternatives. |
| External formats | Respect external authorities; import/export adapters do not redefine canonical Zamani semantics. |

## 10. Security and exceptional retirement

A vulnerability may require immediate containment under applicable security authority. Record affected versions, threat, scope, authorized mitigation, consumer impact and recovery guidance. Do not execute unsafe legacy artifacts merely to maintain compatibility. Prefer the least disruptive effective mitigation; preserve safe inspection or migration where feasible. Emergency action MUST NOT be used to bypass unrelated compatibility or governance obligations. Never weaken authentication, integrity checks, sandboxing, capability enforcement or validation to keep an obsolete path working. Distinguish revocation from ordinary deprecation in diagnostics and release records. Sensitive vulnerability details MUST follow authorized disclosure policy.

## 11. Resource and scalability requirements

Lifecycle metadata, notices, adapters and migration work MUST respect caller-selected or negotiated budgets and underlying platform constraints. No arbitrary maximum number of contracts, versions, extensions, devices, qubits, threads, targets or consumers may be introduced. Representation bounds are distinct from architectural capacity; document them and handle overflow explicitly. Use bounded work, cancellation and structured resource failures as appropriate. Avoid unbounded dependency traversal, cyclic replacement chains and repeated diagnostics. A missing explicit budget does not waive operating-system or security constraints. Do not impose one component's operational defaults on another. Preserve deterministic behavior under equivalent inputs and policy.

## 12. Removal decision and execution gate

Before removal, verify the original notice, applicable support policy, elapsed transition conditions, consumer impact evidence, migration availability, replacement equivalence or approved exceptions, security review, target coverage and required approvals. If any mandatory evidence is missing, retain the contract or escalate; do not mark it retired. Update the authoritative schema or API version where required. Preserve historical fixtures, identifiers and documentation; do not reuse retired identifiers for incompatible meaning. Update adapters, examples, diagnostics, manifests and release records consistently. Validate mixed-version consumers and downgrade paths. Destructive changes require explicit authorization; this draft authorizes none. Rollback MUST restore the supported contract or document why restoration is unsafe and provide an approved recovery path.

## 13. Verification matrix

| Scenario | Expected result |
|---|---|
| Empty deprecation reason | Rejected by applicable metadata validation. |
| Missing optional removal version | No automatic retirement. |
| Equal or earlier removal version | Rejected under the stdlib contract. |
| Build-metadata-only version change | Does not establish later semantic precedence. |
| Deprecated state without metadata | Rejected by the stdlib builder. |
| Metadata on non-deprecated stdlib state | Rejected by the stdlib builder. |
| Replacement absent | Explicitly disclosed; no fabricated replacement. |
| Replacement unresolved | Availability claim blocked. |
| Existing program uses deprecated feature | Declared behavior preserved, notice emitted according to policy. |
| Warnings-as-errors enabled | Explicit policy failure, not silent semantic change. |
| Unsupported future schema | Structured rejection or approved safe preservation. |
| Migration unavailable | No claim of migration readiness. |
| Lossy migration without authorization | Rejected. |
| Replacement chain cycle | Structured failure, no infinite traversal. |
| Offline consumer | Required notices and migration remain accessible offline. |
| Mixed-version protocol | Negotiated support or explicit incompatibility. |
| Hardware capability absent | Explicit capability failure, not fabricated deprecation. |
| Resource budget exhausted | Structured failure without partial destructive change. |
| Security-revoked legacy path | Execution denied under authorized security policy. |
| Removal without approval | Blocked. |
| Withdrawal of proposal | Current metadata corrected; history retained. |
| Retired identifier reused incompatibly | Rejected. |
| Cross-domain replacement | Required domain observables verified. |
| Repeated identical inputs | Equivalent lifecycle assessment and deterministic diagnostics under equivalent policy. |

Tests MUST include positive, negative, boundary, regression, security, compatibility and resource cases as applicable. Record exact revision, environment, fixture identity, policy, command, result and limitations. Do not claim a test passed merely because its source exists.

## 14. Acceptance criteria

- DEP-01: Canonical owner and stable contract identity recorded.
- DEP-02: Governing instructions and compatibility policy identified.
- DEP-03: Current and proposed lifecycle states distinguished.
- DEP-04: Nonempty rationale and alternatives documented.
- DEP-05: Affected compatibility dimensions inventoried.
- DEP-06: Known and unknown consumers distinguished.
- DEP-07: Notice introduction revision recorded.
- DEP-08: Retirement conditions or indefinite support documented.
- DEP-09: Optional removal version validated using owner-specific precedence.
- DEP-10: Replacement identity verified or absence explicitly declared.
- DEP-11: Replacement semantic comparison recorded.
- DEP-12: Migration evidence provided or unavailability disclosed.
- DEP-13: Lossy migration separately authorized.
- DEP-14: Deprecated behavior preserved within declared guarantees.
- DEP-15: Structured diagnostics and warning policy verified.
- DEP-16: Offline guarantees preserved.
- DEP-17: Domain-specific observables and target constraints verified.
- DEP-18: Security exceptions separately authorized and scoped.
- DEP-19: No arbitrary architectural resource ceilings introduced.
- DEP-20: Cancellation and resource failures handled where applicable.
- DEP-21: Replacement cycles and invalid identifiers rejected.
- DEP-22: Removal eligibility distinguished from approval.
- DEP-23: Independent removal authorization recorded.
- DEP-24: Version changes and release records reconciled.
- DEP-25: Historical fixtures and retired identities preserved.
- DEP-26: Recovery or withdrawal procedure verified.
- DEP-27: Applicable verification matrix executed with evidence.
- DEP-28: Unverified claims and unresolved decisions explicitly reported.

## 15. Integration and evidence status

This document consumes compatibility/README.md, api_stability.md, backward_compatibility.md, forward_compatibility.md, platform_compatibility.md, format_versioning.md and migration.md. It completes the planned compatibility group without changing those documents. Governance retains authorization; maintenance owns operational rollout; CI owns execution of verification; component owners retain their actual contracts. No new dependency, global lifecycle enum, registry, schema or fixed support duration is mandated. The repository inspection was scoped to AGENTS.md, CONTRIBUTION/ARCHITECTURE.md and src/stdlib/contract.rs at the stated revision. Full consumer inventories, executable tests, security audits and release-history verification were not performed. The conceptual review states and evidence checklist are proposed contribution rules, not claims of existing implementation. Approval and component-specific evidence remain required before application. No source changes or removal actions are authorized.
