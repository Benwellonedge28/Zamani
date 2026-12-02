# Zamani Public API Stability Specification

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/compatibility/api_stability.md |
| Parent | CONTRIBUTION/compatibility/README.md |
| Authority | Root AGENTS.md and applicable approved subordinate contracts |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Status | Proposed normative specification; approval required |
| Scope | All existing and future public interfaces |

## 2. Purpose and jurisdiction

Public APIs are architectural contracts. Every change MUST preserve applicable approved guarantees or follow an explicitly authorized transition. Stability describes a commitment, not implementation completeness, availability, security certification or universal portability. MUST, MUST NOT, SHOULD and MAY inherit the root constitution's meanings. This specification governs the lifecycle of public contracts; it does not implement an API registry, amend language semantics, grant permissions or establish a universal version type. POCO-REAF requires explicit adaptation where direct compatibility is unavailable.

## 3. Repository reconciliation

The inspected AGENTS.md requires intentional, documented and authorized breaking changes, explicit compatibility mechanisms and preservation of public names subject to compatibility assessment. The recovered archive contains the compatibility overview, API documentation and compatibility testing procedures. The actual contribution directory is CONTRIBUTION; the architecture proposal's illustrative CONTRIBUTING spelling does not authorize renaming.

Fresh inspection of src/stdlib/contract.rs establishes the following local contracts:

- ContractId validates nonempty strings without surrounding whitespace or control characters. It imposes no fixed length and does not require dot-separated names.
- Stability distinguishes Experimental, Development, Preview, Stable, Deprecated and Legacy. is_stable matches Stable only; deprecated or legacy status alone does not prove that existing commitments have ended.
- CompatibilityDimension distinguishes Source, Binary, Behavioral, Semantic, Data, Serialization, Portability, Extension, Documentation and Custom. The public Custom variant can bypass its validating constructor and can display the same text as a standard variant without sharing its enum identity. Do not claim a stronger invariant or use display strings as lossless identities.
- CompatibilityPolicy defaults to Strict. Versioned and Managed require migration for breaking changes; Unspecified provides no guarantee. permits_breaking_changes is not governance authorization.
- ChangeImpact classifies None, Compatible, Additive, Breaking, Semantic, DataFormat, Portability and Security. Its is_breaking method treats the latter five categories as potentially breaking. Author classification is not automatic proof of compatibility.
- Deprecation::new rejects a blank reason and requires an optional removal version to have strictly greater semantic precedence than the since version. Replacement and migration guidance are optional in the data model; their absence does not waive applicable handbook requirements.
- Standard-library contract versions use the owning stdlib Version type, not Cargo, grammar, compiler, runtime or IR versions. The module explicitly excludes ownership of those other domains.

Fresh inspection of src/frontend/parser/api.rs establishes that ParserService has associated Program, Expression, Type and Item types, with free functions delegating to an injected service. The token entry point consumes canonical frontend tokens without re-tokenizing. Complete-program parsing requires complete consumption; recovered or incomplete results are distinct. The declared contract requires structured budget failures, deterministic behavior under identical inputs and configuration, and no panics on malformed input. These are requirements on implementations, not proof of conformance. The inline mock test module contains deferred implementation comments, not executable contract tests. No absence of tests elsewhere is inferred.

These observations are static inspection, not executed verification. No source changes are authorized by this document.

## 4. Public surface and ownership

Before a change, inventory declarations, supported import paths, re-exports, trait implementers, feature predicates, target requirements, generated interfaces, consumers and applicable specifications. Distinguish public visibility from a supported stability promise. Public visibility, undocumented exposure and experimental status MUST NOT be used to evade an existing commitment. The owner of the canonical interface MUST determine its contract; adapters and re-exports MUST reference that owner. An incomplete inventory MUST be marked incomplete and cannot support an exhaustive compatibility claim.

Include applicable language syntax, standard library, compiler services, runtime interfaces, CLI options and exit status, extension protocols, provider interfaces, foreign interfaces, schemas and documented observable effects. Private implementation details are not automatically public contracts, but changes to them MUST be assessed for effects on public guarantees.

## 5. Required stability declaration

Each supported interface MUST identify its canonical identity, owner, declaration and export paths, applicable version namespace, lifecycle state, supported consumers, compatibility dimensions and policies, availability predicates, required capabilities, error behavior, resource policy, concurrency guarantees, security assumptions, exclusions and evidence. Record the revision and authority for each commitment. Unknown information MUST remain unknown rather than being filled with an invented default. Existing approved guarantees remain in force until an authorized transition changes them.

Use the owning component's representation. The stdlib Stability and CompatibilityPolicy types MUST NOT become mandatory cross-domain representations merely because they exist. Where a component lacks an approved declaration mechanism, use a documented contract pending a separate design decision.

## 6. Lifecycle and transition rules

| State concept | Admission and transition obligation |
|---|---|
| Experimental | Identify unstable scope, consumers and known limitations; preserve security obligations |
| Development | Document changes and dependencies; do not imply stable support |
| Preview | Declare limited commitments and evaluation conditions |
| Stable | Require approved contract, compatibility evidence and known support boundaries |
| Deprecated | Preserve applicable commitments, document notice and migration under deprecation.md |
| Legacy | Declare retained behavior, maintenance boundaries and security support |

The table describes lifecycle concepts, not a new universal enum or mandatory linear state machine. Promotion requires evidence and approval; demotion cannot retroactively erase obligations. Removal requires an authorized retirement decision. No fixed support period or number of releases is introduced. The applicable policy determines support windows and exceptions.

## 7. Change classification and decision procedure

For each candidate change:

1. Resolve immutable baseline and candidate revisions and applicable instructions.
2. Identify affected interfaces, supported consumers and declared dimensions.
3. Compare signatures, types, feature conditions, semantics, effects, failure behavior and operational guarantees.
4. Classify each affected dimension independently and record rationale, counterexamples and unknowns.
5. Determine whether existing policy permits the proposed transition; distinguish policy assessment from authorization.
6. Obtain applicable approval for breaking changes, migrations and exceptions before integration.
7. Execute required compatibility verification against the actual supported matrix.
8. Record evidence, residual risks, migration and release obligations; block unresolved mandatory failures.

A change may affect several dimensions simultaneously. A source-compatible change can break semantics, security or serialized data. An additive declaration is not necessarily compatible. Unknown impact is not equivalent to no impact. Do not infer classification solely from a version number or a successful compilation.

## 8. Rust source and trait stability

Assess removed or renamed exports, changed visibility, generic bounds, associated types, lifetime relationships, ownership, mutability, return types, error types, trait requirements, object safety, auto traits, coherence, exhaustive matching and feature availability. Adding a required trait method can break downstream implementations. Adding a default method can create ambiguity or alter behavior. Adding an enum variant can break exhaustive matches where the enum contract permits them. Changing an inferred Send or Sync property can break consumers even when the explicit signature is unchanged. New blanket implementations require coherence assessment. A public alias or re-export can be a supported import path; moving a definition MUST NOT silently remove it.

Do not add unsafe code to preserve compatibility without the separate approved exception required by AGENTS.md. Do not promise a stable Rust ABI from source compatibility alone. Foreign ABI commitments require explicit representation, calling convention, ownership, lifetime, alignment, error and version contracts.

## 9. Behavioral and semantic stability

Compare observable results, accepted inputs, validation order where guaranteed, side effects, ordering, determinism, precision, units, rounding, diagnostics, cancellation and completion semantics. Correcting a defect may still break consumers relying on documented or established behavior; record the conflict and obtain the applicable decision. Do not preserve a vulnerability merely to avoid a breaking change, and do not silently weaken security in a compatibility adapter.

For ParserService, replacing complete parsing with recovery-only success would violate the declared distinction. Re-tokenizing canonical tokens would violate the stated entry-point boundary. A compatible implementation replacement MUST preserve the approved parsing contract, not merely its function signatures. Grammar and AST semantics remain owned by their respective components.

## 10. Configuration, resources and concurrency

Preserve documented configuration precedence, defaults, units, validation, feature predicates and error dispositions. Distinguish intrinsic representation bounds from configurable invocation budgets and discovered physical capabilities. No arbitrary universal limits may be introduced to simplify compatibility. A changed default or resource policy MUST be assessed for supported workloads, denial-of-service exposure and reproducibility. Unbounded configuration does not imply infinite resources.

Assess allocation ownership, cancellation propagation, deadlines, partial results, backpressure, ordering, synchronization and documented progress guarantees. A new asynchronous implementation MUST NOT silently convert cancellation requests into claims of completed termination. Compatibility tests MUST use explicit synchronization where practical rather than timing assumptions. Resource-limited verification MUST report incomplete coverage, not a successful exhaustive result.

## 11. Domain and platform obligations

Compiler and IR interfaces MUST preserve canonical semantics and distinguish source, IR, target and artifact versions. Quantum interfaces MUST preserve documented measurement interpretation, register identity, channel semantics, precision, statistical assumptions and logical versus physical distinctions. Hardware adapters MUST declare capability requirements and MUST NOT silently substitute a materially different execution model. Distributed interfaces MUST assess message ordering, retry, idempotency, partition behavior and consistency commitments. AI interfaces MUST distinguish model identity, configuration and stochastic behavior from API identity. HDL interfaces MUST preserve timing, width, signedness and elaboration contracts where promised. Danga interfaces MUST assess dependency resolution, manifest semantics, lockfile behavior, build reproducibility and command effects. These obligations apply where the corresponding interfaces exist; they do not assert implementation completeness.

## 12. Versioning and negotiation

Use the authoritative version namespace for each interface. A package version is not proof of API, language, schema or ABI compatibility. Version changes MUST be justified by the applicable policy and actual change assessment. Where negotiation is supported, define advertised versions, required and optional capabilities, selection rules, failure behavior and downgrade protections. A successful handshake does not establish semantic equivalence without evidence. Unknown mandatory requirements MUST fail explicitly; optional extensions may be ignored only when the contract permits and semantics remain intact. No implicit fallback to insecure or incompatible behavior is permitted.

## 13. Adapters and migration

An adapter MUST identify source and destination contracts, direction, mapping, unsupported values, lossiness, error translation, resource overhead, security implications and verification evidence. Keep canonical ownership intact; do not duplicate IR, identities or domain semantics. Lossy adaptation MUST be explicit and authorized. A compatibility shim MUST NOT claim equivalent behavior where it only preserves syntax. Migration and retirement details belong to the planned sibling specifications migration.md and deprecation.md; until approved, apply existing governing contracts and record unresolved decisions.

## 14. Verification and evidence

Follow testing/compatibility_testing.md and documentation/api_documentation.md. Compare baseline and candidate using supported consumer fixtures, source compilation, trait implementation fixtures, behavior oracles, schema round trips, negative cases, feature and target combinations and security checks as applicable. ABI verification requires the declared binary contract and relevant environments. Static API diff tools are aids, not substitutes for semantic tests. Record exact commands, toolchain, revisions, feature sets, targets, fixtures, configuration, results and limitations. Do not claim execution of unrun tests. Missing mandatory evidence blocks acceptance; an authorized exception must identify scope and residual risk.

## 15. Acceptance matrix

| Case | Required disposition |
|---|---|
| AS-01 Supported export removed | Breaking assessment and authorization |
| AS-02 Required trait method added | Test existing implementers; assess breakage |
| AS-03 New enum variant | Assess exhaustive matching and declared extensibility |
| AS-04 Same signature, changed units | Semantic assessment |
| AS-05 Changed default budget | Assess operational and security compatibility |
| AS-06 Stable label without evidence | Reject stability promotion |
| AS-07 Unspecified policy treated as approval | Reject unauthorized transition |
| AS-08 Custom dimension display collision | Preserve typed identity; record ambiguity |
| AS-09 Version namespace conflated | Reject invalid comparison |
| AS-10 Deprecated interface removed without approval | Block retirement |
| AS-11 Parser recovered result labeled complete | Reject behavioral incompatibility |
| AS-12 Canonical token stream re-tokenized | Reject boundary violation |
| AS-13 New adapter silently loses semantics | Reject equivalence claim |
| AS-14 Unsupported capability silently substituted | Reject execution claim |
| AS-15 Source compatibility claimed as ABI stability | Require separate binary evidence |
| AS-16 Security fix changes observable behavior | Record impact and authorized transition |
| AS-17 Test matrix partially executed | Report scope; block unsupported claims |
| AS-18 Documentation silently narrows guarantee | Require compatibility and authority review |
| AS-19 Fixed arbitrary architectural ceiling added | Reject or require approved intrinsic justification |
| AS-20 Prior archive document altered outside scope | Reject documentation batch |

## 16. Review and completion

The change record MUST contain the inventory, baseline, candidate, affected dimensions, policy, classification, consumer evidence, required approvals, migration obligations, verification results and unresolved risks. The interface owner reviews semantics; applicable governance approves transitions; verification reviewers assess evidence. These responsibilities do not invent organizational roles or grant repository write authority. Documentation readiness, implementation verification and production readiness remain distinct.

## 17. Outstanding decisions

Repository-wide API inventory completeness, automated API diff tooling, support matrices and cross-domain declaration mechanisms require separately approved decisions. The inspected Custom variant ambiguity requires owner review rather than an unauthorized source correction. ParserService conformance has not been executed. Full repository-wide source and consumer auditing was not performed for this document. Revalidate nested instructions and affected contracts before integration.

End of CONTRIBUTION/compatibility/api_stability.md.
