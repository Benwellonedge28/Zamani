# Zamani Backward Compatibility Specification

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/compatibility/backward_compatibility.md |
| Parent | CONTRIBUTION/compatibility/README.md |
| Authority | Root AGENTS.md, particularly sections 58 and 75–78 |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Status | Proposed normative specification; approval required |
| Scope | All existing and future components |

## 2. Purpose and boundaries

Backward compatibility MUST preserve the applicable approved contracts of older consumers, programs, configurations and artifacts when they interact with a newer implementation. It is a directional, conditional relationship, not an intrinsic property of a version number. MUST, MUST NOT, SHOULD and MAY inherit the constitution's meanings. This document governs assessment and preservation of existing commitments; API lifecycle belongs to api_stability.md, newer inputs to forward_compatibility.md, representation evolution to format_versioning.md, transition execution to migration.md and retirement to deprecation.md. Planned siblings are not asserted to be implemented. No new runtime type, global registry, support period or implementation permission is established here.

## 3. Repository reconciliation

Fresh retrieval at the pinned revision covered AGENTS.md, src/stdlib/contract.rs, src/stdlib/version.rs and src/frontend/parser/api.rs. Section 75 requires explicit evolution mechanisms and prohibits blindly executing older artifacts whose assumptions conflict with current security requirements. The archive's compatibility overview and API stability specification establish the shared claim and ownership rules.

The standard-library contract module distinguishes Strict, Versioned, Managed and Unspecified policies. Strict is the default; Versioned and Managed require migration for breaking changes. The policy predicate permits_breaking_changes is not authorization. ChangeImpact is an author declaration, not an automatic compatibility proof. Stability is independent of runtime availability and implementation maturity. Custom compatibility dimensions have a public variant that can bypass constructor validation; display strings are not necessarily unique identities. These local contracts MUST NOT be promoted into universal compiler or runtime policies.

The standard-library Version exposes major, minor and patch as strings and provides precedence_cmp. Build metadata does not affect semantic precedence; precedence equality MUST NOT be treated as artifact identity. No fixed-width numeric conversion may be presumed necessary for version comparison. Standard-library versions are distinct from package, grammar, IR and runtime versions. ParserService uses associated AST types and injected services; its façades delegate rather than implement parsing. The parser contract distinguishes complete and recovered results and requires canonical tokens and structured diagnostics. A newer parser that accepts old text but changes its approved interpretation is not thereby backward compatible. These are static observations, not executed conformance tests.

## 4. Direction and claim construction

Each claim MUST identify the old contract and revision, newer implementation and revision, producer and consumer roles, direction of data flow, applicable dimensions, environment, feature predicates, capability assumptions, resource policy, security policy and observable oracle. Distinguish an older caller using a newer library from a newer reader consuming an older artifact. A newer writer serving an older reader is a separate direction and MUST NOT be inferred from successful old-artifact import. A claim MUST identify whether recompilation, adaptation, migration or unchanged execution is required. A migration-assisted transition is not direct compatibility.

For each supported old input x and environment e, define the old approved observable contract C(x,e), the newer execution or translation N(x,e), and the applicable equivalence relation R. Compatibility requires R(C(x,e),N(x,e)) under the stated assumptions. Where behavior is nondeterministic, compare approved sets, distributions or bounds rather than fabricated exact outputs. A finite test corpus supplies bounded evidence, not a proof of the universal statement. Exclusions MUST be explicit and authorized; narrowing the input domain is itself a potential breaking change.

## 5. Baseline inventory and admission

Before proposing a change, resolve root and nested instructions, pin the repository revision, identify the canonical owner and retrieve declarations, implementations, exports, manifests, feature predicates, relevant schemas, consumers and tests. Record the supported historical revisions from authoritative policy, not from guessed version ranges. Preserve immutable baseline fixtures and their provenance. Identify undocumented behavior separately from approved guarantees; investigate material reliance before changing it. An absent or inaccessible historical implementation MUST be recorded as missing evidence, not silently substituted with a modern implementation.

For each affected commitment record the old and new contract, dimension, change classification, required evidence, migration disposition, security impact and approval status. Compare under equivalent assumptions; where environments differ, record the confounding factors. A missing policy or uncertain consumer impact MUST remain unresolved. Do not infer compatibility from a successful build, unchanged signature, higher version number or absence of known consumers.

## 6. Source and API preservation

Preserve approved import paths, public names, signatures, generic bounds, associated types, lifetime and ownership requirements, visibility, feature availability and documented observable behavior. Adding a required trait method, tightening a bound, removing a re-export, changing an exhaustive enum or adding a conflicting implementation can break older callers even when existing method names remain. Evaluate type inference, trait coherence, macro expansion, auto-trait guarantees and downstream implementation rights where applicable. Additive changes require assessment rather than automatic acceptance. Prefer a delegating compatibility façade over duplicated semantics when the canonical owner can preserve the old contract. Do not expose private implementation details merely to retain an accidental dependency without review.

## 7. Language, compiler and intermediate representations

Preserve approved syntax and semantic meaning under the declared language edition and extension set. Compare tokenization, precedence, associativity, name resolution, typing, effects, resource ownership, diagnostics contracts and lowering where relevant. Recovered syntax is not successful complete parsing. Legacy lexer tokens MUST NOT be silently reinterpreted as canonical frontend tokens. An adapter MUST explicitly translate and validate their semantics if authorized. AST, ZUIR and domain IR identities remain owned by their canonical components. An older IR reader or translator MUST validate schema, invariants, effects and capabilities before lowering. Do not execute an unknown operation as a no-op. Preserve semantic equivalence across optimization, scheduling and target adaptation using the owning verification procedure. POCO-REAF does not promise unchanged native binaries across architectures.

## 8. Binary, protocol and persistent data compatibility

Binary compatibility is required only where explicitly promised. Verify calling conventions, layout, alignment, ownership, allocation boundaries, symbol resolution and target ABI; Rust source compatibility does not establish a stable Rust ABI. Persistent and transferred data MUST identify the applicable schema and encoding through the owning format contract. Validate old input before allocation, decoding or execution. Preserve required identities, units, ordering, numeric precision, references and extension payloads. Missing fields may receive defaults only when the old semantics and approved migration rule justify them. Distinguish absent, null, zero and unknown. Reject unsupported or ambiguous representations rather than guessing. A successful decode is not proof of semantic preservation. Preserve original bytes where required for audit, signatures or lossless round trips; do not claim transformed bytes retain the original signature.

## 9. Domain-specific observables

| Domain | Compatibility assessment |
|---|---|
| Classical and standard library | Values, errors, effects, ordering, numeric conventions and ownership |
| Quantum | Canonical operation meaning, measurement mapping, parameter units, declared tolerances, logical identities and statistical guarantees |
| HDL | Signal widths, timing semantics, reset behavior, elaboration and observable circuit equivalence |
| Distributed | Message meaning, ordering, retry and deduplication guarantees, consistency and failure semantics |
| AI and accelerators | Tensor shape, dtype, layout, numerical tolerance, model/operator versions and capability requirements |
| Runtime | Isolation, memory and execution contracts, cancellation and artifact validation |
| Danga | Manifest and lockfile semantics, resolution policy, package identity, provenance and reproducibility |
| Tooling | Machine-readable output, diagnostic codes, protocol versions, exit status and documented command behavior |

This inventory is extensible, not a closed domain enumeration. Component owners define the actual oracle and tolerances. Hardware calibration drift, stochastic outcomes and external provider changes MUST be distinguished from software regressions. No new domain-specific semantics are defined by this table.

## 10. Compatibility adapter contract

An adapter proposal MUST identify source and destination contracts, supported revisions, preconditions, translation rules, invariant preservation, loss policy, error mapping, resource behavior, capability requirements, provenance and verification. Resolve adapters through explicit approved metadata; do not infer them from filenames or version proximity. Validate the input, select an authorized path, reserve required resources, translate, validate output and return the outcome with provenance. If any step fails, stop dependent execution and release owned resources according to the owning transaction contract. Do not silently fall back to a less secure implementation. An adapter chain MUST be checked for semantic composition, loss accumulation, cycles, resource costs and authorization at every boundary. No fixed chain length is imposed; traversal is governed by validated graph structure and configured budgets. Prefer canonical translation over duplicated execution engines.

## 11. Resource, concurrency and security constraints

Backward compatibility does not authorize unlimited memory, time, recursion, network activity or device usage. Derive operational budgets from explicit configuration, negotiated capabilities, input representation and security policy. Distinguish intrinsic representation limits from invocation budgets. Use checked arithmetic and structured exhaustion outcomes; never truncate an old artifact and report success. Preserve documented concurrency, ordering, atomicity and cancellation semantics. Cancellation of a local adapter does not prove remote termination. Avoid hidden global state and unbounded retry. Use Safe Rust in first-party implementations subject to the constitution's explicit exception procedure.

Older inputs remain untrusted. Validate provenance, integrity, authorization, capabilities and current security policy before effects. A historical permission or signature does not establish current authorization. If preserving an old behavior would violate current mandatory security requirements, reject or isolate it and escalate the compatibility conflict. An emergency restriction MUST be documented and reviewed through applicable authority; it is not a general waiver of compatibility. Never restore insecure defaults merely to make historical tests pass. Do not disclose secrets in fixtures or migration logs.

## 12. Decision and failure procedure

1. Establish the baseline and supported old contract.
2. Identify changed observables and applicable policies per dimension.
3. Check current authorization, security, capability and resource assumptions.
4. Evaluate direct preservation using the approved oracle.
5. If direct preservation fails, evaluate an explicitly authorized adapter or migration.
6. Record incompatibility, unknown evidence or blocked verification where appropriate.
7. Require governance approval for a changed mandatory commitment before integration.
8. Publish only the verified scope of the resulting claim.

The following dispositions are descriptive, not a new shared enum: directly compatible; compatible under declared conditions; adapter-assisted; migration required; incompatible; unsupported; security rejected; resource limited; cancelled; evidence incomplete. Map these to the owning subsystem's actual structured results. Preserve causal diagnostics and avoid conflating unsupported input with malformed input. Partial translation MUST NOT be exposed as complete success. Unknown evidence MUST NOT be converted into a positive result.

## 13. Verification and historical fixtures

Use the existing compatibility-testing specification for test organization. Establish a matrix of supported historical producer and consumer revisions, feature sets, targets, capability profiles and applicable dimensions. Select cases based on commitments and risk rather than arbitrary coverage quotas. Include historical positive fixtures, invalid and hostile artifacts, boundary values, extension preservation, resource exhaustion, cancellation, concurrency and migration failures. Verify old callers against the new API and compare observable outcomes against approved historical contracts. Use compile-fail tests where source compatibility is relevant; use ABI checks only for declared binary contracts. Compare semantics using deterministic or statistical oracles appropriate to the domain. Preserve fixture origin, revision, schema, expected result and license; do not regenerate historical fixtures with the new implementation and call them historical evidence.

Where old tooling is unavailable, use independently justified archived evidence or a validated reference model and label the resulting scope. Record commands, environment, versions, features, fixture digests, oracle, observed outcomes and failures. Distinguish passed, failed, skipped, blocked and not executed. A compatibility declaration cannot replace tests; tests cannot authorize a breaking change. No CI workflow changes are authorized by this documentation-only assignment.

## 14. Integration and migration coordination

The canonical owner supplies contract identity, version and semantics; consumers supply reliance and integration evidence; capability and security owners supply current constraints; migration procedures own transition and recovery; verification owns evidence and acceptance. Resolve foundational identities, version comparison, errors, resource policies and interfaces before dependent adapters. Reuse existing contracts rather than introduce competing version types. If a later requirement exposes a conflict, record impact and obtain approval rather than silently revise an earlier document. Deprecation does not immediately terminate an existing guarantee. No universal support duration or mandatory number of historical releases is introduced; the applicable owner must declare an approved support policy. Release notes MUST distinguish direct compatibility, required adaptation, unsupported cases and authorized breaks.

## 15. Acceptance matrix

| ID | Scenario | Required result |
|---|---|---|
| BC-01 | Claim lacks old contract revision | Block admission |
| BC-02 | Producer and consumer roles reversed | Reassess direction |
| BC-03 | Same version precedence, different build metadata | Do not infer identity |
| BC-04 | Strict policy with breaking change | Reject absent authorized transition |
| BC-05 | Unspecified policy | No invented guarantee or permission |
| BC-06 | Required trait method added | Assess older implementers |
| BC-07 | Public import removed | Assess older callers |
| BC-08 | Source builds but semantics change | Reject semantic compatibility claim |
| BC-09 | Old program parsed only through recovery | Do not report complete success |
| BC-10 | Legacy tokens passed to canonical parser | Validate explicit adapter or reject |
| BC-11 | Old IR contains unsupported operation | Reject execution |
| BC-12 | Old artifact decodes with changed units | Reject semantic preservation claim |
| BC-13 | Missing field default changes meaning | Require approved migration |
| BC-14 | Unknown extension required for round trip | Preserve or reject |
| BC-15 | Transformed signed bytes | Do not claim original signature remains valid |
| BC-16 | Source compatibility used as ABI evidence | Reject inference |
| BC-17 | Adapter chain contains cycle | Detect and stop invalid traversal |
| BC-18 | Adapter exhausts configured budget | Structured resource-limited outcome |
| BC-19 | Historical artifact violates current security | Reject or authorized isolation |
| BC-20 | Local cancellation with unknown remote state | Report uncertainty |
| BC-21 | Stochastic output differs within approved oracle | Evaluate declared statistical criterion |
| BC-22 | Fixture regenerated by new implementation | Reject historical provenance claim |
| BC-23 | Historical tool unavailable | Record evidence limitation |
| BC-24 | Deprecation notice without authorized retirement | Preserve applicable commitment |
| BC-25 | Migration succeeds but direct use fails | Label migration-assisted only |
| BC-26 | Mandatory compatibility test not executed | Block verified claim |
| BC-27 | Custom dimension display collides with standard dimension | Preserve canonical identity distinction |
| BC-28 | Newer implementation needs unavailable capability | Report conditional or unsupported status |
| BC-29 | Partial conversion followed by error | No complete-success claim |
| BC-30 | No known downstream consumers | Do not infer no compatibility obligation |

## 16. Completion and outstanding decisions

This specification is documentation-ready for review when its authority, direction, ownership, evidence, failure handling and acceptance criteria are reconciled. Approval requires the applicable governance process. Repository-wide supported historical version inventories, actual adapter availability, target matrices and historical fixture retention policies remain component-specific decisions. No exhaustive source audit or executable compatibility test was performed in this assignment. The retrieved files provide scoped static evidence only. The target document is a proposal, not an implementation or release guarantee. No source, manifest, CI, repository branch or pull request is changed by this draft.

End of CONTRIBUTION/compatibility/backward_compatibility.md.
