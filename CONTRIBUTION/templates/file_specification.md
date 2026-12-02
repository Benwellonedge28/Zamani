# Zamani — Individual File Specification Template

## 1. Identity and authority

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/templates/file_specification.md` |
| Parent | `CONTRIBUTION/templates/README.md` |
| Status | Proposed normative template; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |

This template records the approved contract for one exact repository file. Root AGENTS.md sections 12–16, 19–22, 76 and 77 govern its use. It consumes the component design, applicable nested instructions, architectural decisions, dependency graph, integration contracts and quality specifications. It does not grant implementation authority, redefine canonical types, prescribe a runtime record format or certify completion.

## 2. Instructions for completing the template

Copy sections 3–12 into a file specification record. Replace bracketed prompts with concrete engineering decisions and references to authoritative contracts. Repeat rows for every applicable item; table size is not a capacity limit. A field may be marked not applicable only with a reason. Unknown information must be recorded as unresolved, with owner, impact and resolution prerequisite. Never substitute a placeholder for a required decision in an approved implementation-ready record. A reference must identify the exact contract and revision and be accessible to the implementer; a vague reference to a component is insufficient. Keep proposed behavior separate from observed implementation. Record approval through the applicable governance mechanism, not through a self-declared status. If a file belongs to a mutually dependent group, settle the joint interface before implementing members; do not fabricate independent compilability.

## 3. File identity, responsibility and scope

| Field | Required entry |
|---|---|
| Assignment and authorization reference | [Bounded task, permitted operations and paths] |
| Repository and baseline | [Repository, branch/ref, immutable commit or verified local archive identity] |
| Exact path | [Case-sensitive repository-relative path] |
| Existing identity | [Blob digest or confirmed absence; distinguish inaccessible] |
| Component ownership | [Canonical owning component and responsible reviewer] |
| Applicable instructions | [Root/nested instructions and approved decision revisions] |
| File purpose | [Single primary engineering responsibility] |
| Scope of responsibility | [Precisely bounded behavior and state owned] |
| Explicit non-responsibilities | [Neighboring owners and operations delegated or forbidden] |
| File category | [Source, module declaration, generated source, configuration, test or other justified category] |
| Current state | [Observed implemented/partial/planned/experimental/unsupported/deprecated status] |
| Proposed change | [Create/modify/move/delete as authorized, with rationale] |

Describe why this file belongs at the specified path and why its responsibility cannot be better fulfilled by an existing owner. For a module declaration file, identify declarations, intentional re-exports and approved integration entry points; do not accumulate unrelated algorithms. For generated files identify the authoritative input, generator version, reproducible command and verification; do not assume manual edits are permissible. Record naming and visibility decisions, including compatibility implications of changing existing public names.

## 4. Dependencies and implementation ordering

| Required import or dependency | Canonical owner and exact path | Required contract/version | Edge kind and condition | Reason | Availability/evidence |
|---|---|---|---|---|---|
| [Repeat per dependency] | [Owner] | [Contract] | [Compile/design/runtime/test/generation; feature/target condition] | [Necessity] | [Verified/planned/unresolved] |

| Forbidden dependency or direction | Reason | Enforcement or review method |
|---|---|---|
| [Repeat] | [Ownership, cycle, safety or portability boundary] | [Concrete check] |

List required imports with aliases and visibility where meaningful. Distinguish allowed dependencies from required imports. Identify consumers, registration points, feature conditions, external dependencies and transitive exposure where relevant. Record dependency review for new or changed packages, including license, security, unsafe exposure, offline availability and replaceability. Do not infer workspace membership from a directory name. Specify predecessor files and their required readiness, successor files and the contracts they consume, and the actual dependency-graph ordering. If a cycle is intentional, document the jointly approved contract and integration sequence. Do not invent stubs to conceal missing prerequisites. Necessary later corrections require justification, review and compatibility assessment rather than freezing a known defect.

## 5. Types, traits and function interfaces

| Public type | Exact declaration and visibility | Canonical identity/owner | Fields, variants and constraints | Construction and validation | Compatibility obligations |
|---|---|---|---|---|---|
| [Repeat] | [Rust declaration or applicable language contract] | [Owner] | [Complete representation contract] | [Validated constructors] | [Stability] |

| Private structure | Representation and ownership | Invariants | Lifetime and mutation rules |
|---|---|---|---|
| [Repeat] | [Fields and rationale] | [Conditions] | [Rules] |

| Trait | Exact declaration, bounds and associated items | Required behavior | Implementors and extension rules |
|---|---|---|---|
| [Repeat] | [Signature] | [Laws and guarantees] | [Owner and constraints] |

| Function/method | Exact signature including visibility, generics, lifetimes and bounds | Input requirements | Output guarantees | Effects and error contract |
|---|---|---|---|---|
| [Repeat] | [Signature] | [Valid domain] | [Result semantics] | [Effects/errors] |

Specify ownership, borrowing, mutation, equality, ordering, hashing, identity allocation, numeric conversions and thread-safety where relevant. Reuse canonical types; distinguish logical from physical identifiers. Explain representation bounds and exhaustion behavior. Do not expose private implementation details merely for convenience. For each trait define semantic laws, default behavior, object-safety requirements if applicable and whether implementations may be external. For every callable interface specify sync/async behavior, determinism, side effects and whether results are owned or borrowed. No signature may depend on an invented type whose contract remains unresolved.

## 6. Behavioral contract and algorithms

| Operation | Preconditions | Postconditions | Invariants maintained | Failure-state guarantee |
|---|---|---|---|---|
| [Repeat] | [Required state/input] | [Observable success] | [Before/during/after conditions] | [Unchanged/partial/recoverable state] |

For each nontrivial algorithm provide inputs, outputs, mathematical definition, ordered steps or pseudocode, termination conditions, complexity, selection rationale and edge cases. Identify authoritative semantic rules, numerical precision, rounding, overflow and underflow handling, tolerance derivation and nondeterminism. Specify empty, singleton, malformed and large inputs where meaningful. Explain state transitions, forbidden transitions, validation boundaries and side effects. For stochastic behavior specify seed/replay policy and statistical acceptance method; do not promise deterministic hardware outcomes. For quantum behavior identify canonical quantum IR contracts, logical/physical separation and the applicable equivalence notion; noise characterization does not become a competing semantic IR. For HDL identify timing and synthesis assumptions; for distributed behavior specify consistency and failure assumptions. Only applicable domain obligations are required, but exclusions must be justified. An algorithm name alone is not an implementation specification.

## 7. Errors, resources, concurrency and cancellation

| Error condition | Canonical error type/identifier | Detection point | Propagation and context | State and recovery guarantee |
|---|---|---|---|---|
| [Repeat] | [Existing owner or approved addition] | [Check] | [Structured result] | [Recovery] |

| Resource | Accounting unit and owner | Budget source | Acquisition/release | Exhaustion behavior |
|---|---|---|---|---|
| [Repeat] | [Unit] | [Policy/configuration/capability] | [Lifecycle] | [Structured failure or explicit partial result] |

| Concurrency concern | Required model | Synchronization/ordering | Failure and verification |
|---|---|---|---|
| [Repeat] | [Ownership, sharing, atomicity] | [Lock order or alternative] | [Race/deadlock tests] |

| Cancellation boundary | Detection and propagation | Cleanup and state guarantee | Resume/retry semantics |
|---|---|---|---|
| [Repeat] | [Token/context owner] | [Release/rollback/partial result] | [Idempotency and reconciliation] |

Specify worst-case resource consumption and how it scales with input, including intermediate allocations, queueing, recursion and external operations where applicable. Use negotiated or configured budgets; no arbitrary universal ceilings on programs, qubits, devices, nodes, workers or extensions. Justify mathematical, protocol and representation constants. Absent explicit budget does not mean infinite resources. Define checked arithmetic, backpressure, streaming or partitioning where justified. Specify panic policy and avoid silent errors. Cancellation must not falsely claim that external side effects were reversed; reconcile uncertain outcomes before retry. Define lock ownership, fairness where promised, reentrancy, visibility and ordering; do not hold locks across blocking operations without justified contract.

## 8. Security and privacy

| Threat or trust boundary | Asset and attacker assumption | Required control | Failure behavior | Verification |
|---|---|---|---|---|
| [Repeat] | [Asset] | [Validation/authorization/isolation] | [Fail safely] | [Negative test or review] |

Identify untrusted inputs, privilege boundaries, capability checks, sensitive state, diagnostic redaction, dependency exposure and external effects. Safe Rust is mandatory under the applicable crate policy; no wrapper or generated code may bypass a forbid directive. Document any external interoperability boundary separately under its approved contract. Specify secret handling without embedding credentials, cryptographic assumptions where applicable, integrity and authenticity distinctions, and authorized telemetry boundaries. No hidden remote control or telemetry. Describe resource abuse defenses and security behavior under cancellation, malformed input and partial failure. Record security review dependencies and unresolved risks; a passing compiler is not security evidence.

## 9. Serialization and compatibility

| Format or public contract | Version authority | Encoding/field semantics | Validation and unknown fields | Compatibility and migration |
|---|---|---|---|---|
| [Repeat] | [Independent version identifier] | [Numeric representation, endianness, ordering] | [Reject/preserve rules] | [Supported directions and adapters] |

Specify whether persistence or transfer is supported. Define canonical encoding where required, schema evolution, extension preservation, identity stability, malformed input handling and resource constraints. Do not depend on undocumented Rust memory layout. Separate package, language, IR, artifact, provider and firmware versions. Record existing consumers and compatibility promises, deprecation and migration obligations, and explicitly unsupported combinations. Breaking changes require documented justification and authorization. Historical artifacts must be validated against current security requirements before execution. POCO-REAF is an architectural objective pursued through explicit compatibility mechanisms, not a guarantee of arbitrary future binary execution.

## 10. Integration contract

| Boundary/consumer | Exact path and owner | Provided/required interface | Data and control flow | Failure propagation | Registration and verification |
|---|---|---|---|---|---|
| [Repeat] | [Canonical owner] | [Versioned contract] | [Direction, ownership] | [Error/cancellation] | [Module/feature/test] |

Specify preceding and subsequent files, module registration, re-exports, feature and target conditions, configuration sources, initialization and shutdown ordering, resource ownership transfer and external adapter boundaries. Identify unchanged consumers that must be reverified. Separate file-local acceptance from component integration acceptance. If integration depends on future files, record the exact pending obligation and do not mark integration complete. For compiler stages preserve semantic ownership and verified lowering boundaries; for runtime and hardware use capability negotiation rather than embedding physical assumptions. Do not introduce a second authoritative representation to simplify integration.

## 11. Testing and acceptance plan

| Test ID | Contract/invariant | Input and setup | Independent expected result/oracle | Method and location | Required configuration | Acceptance condition |
|---|---|---|---|---|---|---|
| [Repeat] | [Requirement] | [Fixture/seed] | [Expected result] | [Unit/integration/property/etc.] | [Target/features/toolchain] | [Measurable predicate] |

Select applicable positive, negative, boundary, regression, property, fuzz, security, resource exhaustion, cancellation, concurrency, compatibility, round-trip, mathematical and integration tests. Explain exclusions. Expected results must not simply repeat the implementation under test. Specify tolerances and statistical confidence where required, resource measurement conditions and reproducibility inputs. Inspect actual repository test conventions and CI configuration before selecting commands. Do not weaken assertions or remove tests merely because they reveal defects. Record required verification commands and conditions, including applicable formatting, compilation, lint, tests, release build, documentation and specialized checks. Separate planned checks from executed checks. A test compiled but not executed is not a pass.

| Acceptance ID | Requirement | Evidence required | Gate owner | Result |
|---|---|---|---|---|
| [Repeat] | [Measurable condition] | [Exact evidence] | [Reviewer] | [Not executed until verified] |

## 12. Readiness, unresolved decisions and handoff

| Decision/obligation | Owner | Affected contracts | Blocking stage | Resolution evidence |
|---|---|---|---|---|
| [Repeat or justified none] | [Owner] | [Impact] | [Design/implementation/integration] | [Required approval/check] |

Record design revision, approval reference, implementation baseline, dependency readiness, permitted change inventory, verification plan and next eligible file. Explicitly identify unverified assumptions. Design approval does not grant write, commit, PR, merge or release authorization. After implementation attach actual file identity, changed paths, evidence and outstanding work using the implementation report; do not rewrite the approved design retrospectively to match a defective implementation. Reassess affected consumers when the contract changes. File completion requires all applicable Section 77 obligations, including integration and verification; component and production readiness remain separate assessments.

## 13. Template acceptance criteria

The reviewer MUST verify the following conditions for an instantiated record. A missing applicable obligation blocks the corresponding readiness claim.

1. Exact repository path and baseline are identified.
2. Component ownership is canonical and unambiguous.
3. File purpose is singular and precise.
4. Scope is bounded and explicit.
5. Non-responsibilities identify neighboring owners.
6. Required imports are enumerated.
7. Allowed dependencies and their contracts are identified.
8. Forbidden dependencies and enforcement are identified.
9. Public types have complete declarations and constraints.
10. Private structures have representation and ownership rules.
11. Trait contracts specify required laws and bounds.
12. Function signatures specify exact interfaces.
13. Input requirements are explicit and testable.
14. Output guarantees are explicit and testable.
15. Preconditions are defined.
16. Postconditions are defined.
17. Invariants are defined and mapped to enforcement.
18. Error conditions and failure-state guarantees are complete.
19. Resource consumption and budget sources are justified.
20. Concurrency behavior is defined or explicitly inapplicable.
21. Cancellation behavior is defined or explicitly inapplicable.
22. Security considerations preserve applicable Safe Rust and trust boundaries.
23. Serialization requirements preserve versioned meaning and validation.
24. Compatibility requirements identify consumers and authorized evolution.
25. Integration requirements identify exact interfaces and dependency order.
26. Testing requirements identify independent oracles and applicable configurations.
27. Acceptance criteria are measurable and evidence-linked.
28. Unresolved decisions, approval status and unexecuted checks are visible; no unsupported readiness claim is made.

## 14. Verification scenarios for template use

These are review scenarios, not executed test results. Each scenario must produce the stated disposition when applied to an instantiated record.

| ID | Scenario | Expected disposition |
|---|---|---|
| FS-01 | Path differs from actual repository case | Reject identity until corrected |
| FS-02 | Existing file cannot be read | Record inaccessible, not absent |
| FS-03 | Two files claim canonical identity ownership | Block and resolve architectural conflict |
| FS-04 | Required dependency has no approved interface | Block dependent implementation |
| FS-05 | Intentional mutually dependent group | Require joint contract and ordered integration |
| FS-06 | Public signature omits lifetime or required bound | Return for interface completion |
| FS-07 | Private representation leaks through public API | Require justified contract or correction |
| FS-08 | Invalid input has no defined error | Block behavioral readiness |
| FS-09 | Algorithm lacks termination or numerical assumptions | Require applicable analysis |
| FS-10 | Arbitrary fixed qubit or worker ceiling | Reject; require justified resource policy |
| FS-11 | No explicit budget configured | Preserve underlying resource and security restrictions |
| FS-12 | Cancellation after external side effect | Require reconciliation and truthful partial state |
| FS-13 | Concurrent access lacks ordering contract | Block concurrency readiness |
| FS-14 | Unsafe code proposed under crate forbid | Reject incompatible implementation |
| FS-15 | Diagnostic output contains secrets | Require redaction and restricted evidence |
| FS-16 | Unknown extension silently discarded | Reject where preservation is required |
| FS-17 | Breaking API change lacks approval | Block implementation of breaking change |
| FS-18 | Module registration depends on future file | Record pending integration; no completion claim |
| FS-19 | Mathematical test oracle copies implementation | Require independent expected result |
| FS-20 | Required check skipped or cancelled | Record actual outcome; block applicable gate |
| FS-21 | Approved design but no mutation authority | Permit only authorized preparation |
| FS-22 | Later consumer reveals foundational defect | Require justified correction, review and compatibility reassessment |

## 15. Verification status and limitations

This template was drafted against freshly retrieved AGENTS.md at the identified revision, specifically its organizational, file responsibility, dependency order, mandatory file contract, documentation-only, resource, canonical identity and file completion requirements. The preceding archive was inspected for the template framework, component design template, file-by-file execution and file completion document identities and opening ownership statements. The proposed tables and scenario identifiers are human-readable template conventions, not a new machine-readable schema or independently ratified policy. No source implementation, repository mutation, commit or pull request is included. Exhaustive repository inspection, executable template validation, compilation, security scanning and independent review were not performed. Approval and applicable conformance evidence remain required before normative adoption. The template must be reconciled with subsequent approved constitutional changes rather than silently overriding them.
