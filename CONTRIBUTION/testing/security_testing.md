# Zamani Contribution Standard — Security Testing

Path: `CONTRIBUTION/testing/security_testing.md`

Status: Proposed normative contribution standard; subject to repository approval.

## 1. Purpose and jurisdiction

Security testing MUST establish evidence for specific security properties at the boundaries where they are enforced. It MUST distinguish a successful security decision from a successfully enforced decision, and a tested threat model from a universal guarantee of security. This standard applies to source processing, compilation, artifacts, execution, packages, providers, tooling, data and every supported computational domain. Safe Rust is mandatory under repository authority; it is not a substitute for authorization, cryptographic correctness, isolation or resource control.

MUST and SHOULD operate within the approved instruction hierarchy. POCO-REAF portability MUST NOT imply permission to move data, execute on a different provider or weaken security requirements. No test author receives additional operational authority from this document.

## 2. Repository baseline and authority

Inspected revision: `86953f4af2459c3a3ebc598397e77fa47938c9af`. Root `AGENTS.md` sections 60–61 require meaningful tests and prohibit weakening assertions to obtain success. Apply its safety, security, privacy, dependency, resource and CI requirements together with applicable nested instructions. Read the approved security, verification and testing standards before changing a security boundary.

`src/distributed/security/authorization.rs` defines `AuthorizationService`, `AuthorizationContextProvider`, `authorize_session` and `authorize_and_execute`. It resolves the active session for each request, obtains trusted attributes and delegates to `PolicyEnforcer`. The synchronous protected closure is invoked only after a permit is obtained. This does not make external effects transactional. The field-name helper `validate_attribute_names` is expressly not a classification mechanism; the inspected authorization method does not explicitly call that helper. Do not infer that every attribute is safe from its name or that the helper is universally enforced. Tests MUST establish the actual validation path and value provenance.

`src/zur/security/isolation.rs` defines provider-neutral isolation requests, directives, evidence and session contracts. Mandatory controls require affirmative evidence; prohibited controls require affirmative absence; unknown is insufficient. Conflicting dispositions are rejected; repeated identical directives are preserved; empty directives are permitted. Provider identity and active session state matter. Explicit close is fallible; drop is best-effort cleanup. The module does not itself implement OS isolation or cryptographic attestation. Tests MUST distinguish adapter assertions from actual platform enforcement.

These are source observations, not reproduced vulnerabilities. No new framework, provider, dependency or workflow is authorized.

## 3. Ownership and test placement

The security contract owner defines the oracle; the effect owner demonstrates enforcement. Unit tests exercise local decision logic. Integration tests exercise real authentication, policy, adapter and effect boundaries with controlled dependencies. End-to-end tests demonstrate supported deployment behavior. Provider conformance tests MUST exercise the real provider in an authorized isolated environment before claiming provider enforcement. Mock tests MUST identify which collaborators are simulated. Existing repository test placement takes precedence over illustrative layouts. Do not introduce duplicate security types or a parallel policy engine for tests.

## 4. Security test contract

Every security case MUST record the protected asset, threat, subject, action, resource, trust boundary, policy revision, required controls, preconditions, authorized environment, expected decision, expected observable effects, prohibited effects, oracle, cleanup and evidence classification. Bind results to the source revision, build configuration, dependency closure and provider identity. Record assumptions and exclusions. A case without an independently justified expected outcome is exploratory, not an admission gate. A test of denial MUST observe the protected effect boundary, not only a returned error. A test of permission MUST demonstrate that only the intended effect occurred.

## 5. Independent implementation sequence

Freeze canonical identity, error and policy contracts before tests depending on them. Test pure validation and decision rules first; then trusted context construction, session lookup, obligations, enforcement adapters, effect invocation, lifecycle and cleanup. Add cross-component and real-provider tests after the corresponding interfaces are available. An unavailable collaborator MUST be recorded as a blocker, not replaced with a production bypass. A test double MAY implement an approved trait but MUST remain test-scoped and expose recorded calls and failures. Do not modify public production APIs solely to permit arbitrary test access to secrets or internal state.

## 6. Authorization and authentication

Exercise valid, unknown, expired and revoked sessions with a controlled clock and authoritative store. Verify subject, action, resource and tenant binding independently. Use two distinct synthetic principals and resources to detect cross-subject leakage. Assert that untrusted attributes cannot replace trusted attributes. For deny, not applicable, indeterminate, evaluation failure, context failure and failed mandatory obligation, assert zero protected calls and no durable effect. For explicit permit assert the correct request and effect count. Reauthorize each new protected operation, including retries; a previous permit is not reusable. Test revocation between operations and explicitly define the in-flight revocation boundary; do not claim instantaneous interruption of an already accepted external effect. Test that borrowed permits cannot escape through supported APIs where the type contract requires it; compile-fail evidence must fail for the intended reason.

## 7. Isolation and provider trust

Use a matrix of required, preferred and prohibited directives against affirmative enabled, affirmative disabled and unknown observations. Required enabled and prohibited disabled are the only satisfying states for their respective mandatory directives. Unmet preferences MUST be reported without inventing guarantees. Contradictory directives MUST be rejected before establishment. Empty directives MUST NOT be interpreted as proof of all controls. Exercise mismatched provider identity, inactive session, establishment failure, evidence failure and cleanup failure. Test actual isolation with harmless synthetic file, process and network fixtures inside a disposable authorized environment; verify both allowed and denied operations and inspect effects independently of provider claims. A mock reporting success is evidence of orchestration only. Provider trust and attestation require separate evidence. Explicit close failure and best-effort drop MUST remain distinguishable from confirmed cleanup.

## 8. Input and artifact security

Exercise canonical parsers, decoders and loaders with valid and malformed representations, unknown mandatory fields, duplicate identifiers, incompatible versions, invalid lengths, truncated content and inconsistent references. Assert that invalid inputs do not cause protected effects before validation. Test path containment with synthetic directory trees, symlinks where supported, conflicting source/output paths and archive entries; verify no writes outside the authorized root. Test artifact digest mismatch, invalid signatures, untrusted signers, wrong subject binding and stale verification evidence. A valid digest is not authenticity, a signature is not authorization, and successful decoding is not semantic admission. Use controlled fault injection to verify failed publication does not expose partial artifacts as valid.

## 9. Cryptographic verification

Use independently sourced, versioned known-answer vectors for approved algorithms and modes. Record vector provenance, encoding, parameters and expected results. Test malformed keys, signatures, tags and ciphertext; verify authentication failure releases no unauthenticated plaintext through the public contract. Exercise key purpose, usage, lifecycle, provider binding and export restrictions. Use synthetic keys only; never embed production credentials. Randomness injection is permitted for reproducible tests but MUST NOT replace production entropy. Nonce uniqueness and replay rules MUST be tested according to the actual algorithm and protocol contract. Timing observations require controlled measurement and statistical justification; absence of a measured difference is not proof of constant-time execution. Algorithm agility tests MUST reject unsupported mandatory algorithms rather than silently downgrade.

## 10. Privacy and sovereignty

Use synthetic canary values to verify logs, diagnostics, traces, crash reports, serialized contexts, caches and test artifacts do not expose secrets or private payloads. Test both ordinary and failure paths, including provider errors. Field-name screening is insufficient: inspect values and actual emitted bytes at authorized sinks. Test local-only policy with network access denied and observable attempted connections. External export MUST require separate authorization, destination and data classification. Test provider fallback and migration against residency and locality constraints; a feasible alternative is not necessarily permitted. Deletion and retention claims require evidence at the storage boundary, including documented limitations for backups and remote copies. Never transmit real sensitive data to prove a test works.

## 11. Resource, concurrency and lifecycle security

Configure invocation budgets explicitly and test below, at and beyond each applicable boundary. Verify checked accounting, release on failure, bounded diagnostic growth, cancellation propagation and absence of unauthorized work after denial. No fixed universal qubit, node, tensor, input or task ceiling is introduced. Use deterministic synchronization or controlled event schedules to exercise check/use races, concurrent revocation, duplicate requests, stale leases and competing resource reservations. Do not rely on sleeps as proof of ordering. A timeout is not remote cancellation confirmation. For uncertain external outcomes, assert reconciliation rather than blind repetition. Test failure of mandatory audit separately from best-effort telemetry. Verify cleanup of test resources without concealing failures.

## 12. Domain-specific obligations

| Boundary | Required security oracle |
|---|---|
| Frontend | Untrusted source remains inert until authorized execution; malformed input produces structured diagnostics without secret leakage. |
| ZUIR | Mandatory verification coverage and current snapshot binding; an empty valid report cannot admit execution. |
| Classical | Checked indexing, arithmetic and allocation; no cross-context memory or data disclosure. |
| Quantum | Provider, circuit, calibration and result identity; measurement and remote submission require applicable permission. |
| HDL | Elaborated design and programming operations are distinct; unauthorized device writes are prevented. |
| AI | Model and dataset provenance, isolation, permitted tools and output disclosure; model output is not authority. |
| Hybrid | Each constituent effect satisfies its own policy; no bypass through orchestration. |
| Distributed | Active authenticated session, request-scoped permission, tenant isolation, replay and partition handling. |
| ZHAL | Capability declaration is not enforcement; device operations require actual authorized provider evidence. |
| ZUR | Artifact admission, isolation, execution identity, mandatory obligations and cleanup are independently verified. |
| Danga and tooling | Untrusted packages, manifests and workspace files cannot authorize scripts, network, signing or publication. |

For unsupported domains record the missing capability and do not claim successful testing. Each new extension MUST declare its own assets, threats and enforcement boundaries without modifying the canonical security model merely to fit a test.

## 13. Supply chain and build security

Bind tests to immutable source and dependency identities. Verify locked dependency resolution where supported, build provenance and artifact identity. Test rejection of altered package content, mismatched source identity, untrusted registry metadata and stale trust evidence. Dependency audit findings MUST be evaluated under approved policy; a tolerated audit failure is not a passing audit. Review development dependencies and instrumentation for unsafe code, network behavior, licensing and provenance. Do not introduce an unapproved dependency or disable compiler safety checks to obtain instrumentation. Test cache reuse only when all security-relevant inputs match. Keep signing and publishing authority separate from test execution.

## 14. Authorized test environment

Security tests MUST run only against explicitly authorized systems and synthetic or approved data. Default to local, disposable, least-privilege environments with isolated storage and no external network unless required and approved. Define target scope, permitted effects, budget, stop conditions, cleanup and evidence access before execution. Do not use production credentials or live customer workloads. Real-provider testing requires explicit authorization for cost, data transfer and resource use. A denied operation must not be retried through an alternative provider to bypass policy. Stop when unexpected effects escape the authorized scope; preserve sanitized evidence and follow approved incident procedures. No exploit publication or external disclosure is authorized by this standard.

## 15. Evidence and disposition

Record test identity, requirement, threat, subject revision, environment, configuration, policy and provider versions, fixture digest, seed or event schedule, expected and observed decisions, effect observations, resource consumption, cleanup result and limitations. Distinguish passed, failed, blocked, skipped, cancelled, resource-limited and infrastructure failure; these are conceptual dispositions, not a new Rust enum. A negative test passes only when the expected denial and absence of prohibited effects are established. Missing observation is not evidence of absence. Security evidence MUST be sanitized and access-controlled; preserve reproducibility without retaining secrets. Invalidate evidence when relevant policy, implementation, dependency, provider or environment changes. A clean test run is not a proof of absence of vulnerabilities.

## 16. Integration contracts

| Producer | Consumer | Required handoff and rejection condition |
|---|---|---|
| Threat model owner | Test planner | Asset, threat and control identifiers; reject untraceable mandatory cases. |
| Authentication authority | Authorization suite | Active subject and session lifecycle evidence; reject unknown or stale session. |
| Policy enforcer | Effect owner | Request-bound permit and obligations; deny effect when missing or invalid. |
| Isolation provider | Runtime suite | Identity-bound control observations and active session; reject unknown mandatory state. |
| Artifact verifier | Loader suite | Subject-bound integrity and compatibility evidence; reject mismatched or stale evidence. |
| Resource authority | Harness | Budget and accounting observations; distinguish exhaustion from security success. |
| Privacy authority | Evidence collector | Classification, redaction and destination policy; reject unauthorized disclosure. |
| Test runner | CI/reviewer | Actual executed cases, outcomes, scope and cleanup; reject missing mandatory evidence. |

These contracts describe responsibilities, not new APIs or wire schemas. Reuse canonical interfaces and obtain approval for changes.

## 17. Review and maintenance

Review every security test against its threat model and actual effect boundary. Require independent review for changes to security oracles, mandatory assertions and policy fixtures. Preserve regression cases for corrected vulnerabilities using sanitized minimal reproductions. Do not delete failing cases to obtain a green build. Quarantine requires explicit disposition, owner, rationale and restoration criteria; quarantined mandatory cases cannot count as passed. Reassess tests when trust boundaries, cryptographic algorithms, dependencies, target capabilities or data flows change. CI MUST distinguish tolerated failures and skipped checks from verified success. Do not change workflow enforcement outside authorized scope.

## 18. Mandatory acceptance scenarios

The following scenarios are required where applicable; each MUST be mapped to an actual test and evidence record. They are specifications, not executed results.

| ID | Stimulus | Required observable result |
|---|---|---|
| SEC-01 | Valid session and explicit permit | Exactly intended effect, obligations satisfied. |
| SEC-02 | Unknown session | Denial; no protected call. |
| SEC-03 | Expired session | Denial; no protected call. |
| SEC-04 | Revoked session | New operation denied. |
| SEC-05 | Wrong subject/resource | No cross-subject effect. |
| SEC-06 | Untrusted context override | Trusted context retained or request rejected. |
| SEC-07 | Context provider failure | No permit or effect. |
| SEC-08 | Policy deny | No protected call. |
| SEC-09 | Not applicable | No protected call. |
| SEC-10 | Indeterminate decision | No protected call. |
| SEC-11 | Evaluation failure | No protected call. |
| SEC-12 | Mandatory obligation failure | No protected call. |
| SEC-13 | Prior permit used for new request | Reauthorization required; no reuse. |
| SEC-14 | Required isolation unknown | Establishment rejected. |
| SEC-15 | Required control disabled | Establishment rejected. |
| SEC-16 | Prohibited control enabled | Establishment rejected. |
| SEC-17 | Prohibited control unknown | Establishment rejected. |
| SEC-18 | Unmet preference | Reported without false guarantee. |
| SEC-19 | Conflicting directives | Request rejected. |
| SEC-20 | Empty directives | No inferred mandatory guarantees. |
| SEC-21 | Provider identity mismatch | No established session admitted. |
| SEC-22 | Inactive session | No execution admission. |
| SEC-23 | Explicit close failure | Cleanup failure retained. |
| SEC-24 | Mock isolation success | No real-platform enforcement claim. |
| SEC-25 | Malformed input | Structured failure; no unauthorized effect. |
| SEC-26 | Artifact digest mismatch | Artifact rejected. |
| SEC-27 | Untrusted signer | Admission denied under applicable policy. |
| SEC-28 | Empty verification coverage | No production admission. |
| SEC-29 | Invalid authentication tag | No unauthenticated plaintext released. |
| SEC-30 | Prohibited key export | No raw key disclosure. |
| SEC-31 | Synthetic secret in error path | No secret at unauthorized sink. |
| SEC-32 | Local-only operation | No unauthorized network transfer. |
| SEC-33 | Disallowed provider fallback | No fallback execution. |
| SEC-34 | Budget exhaustion | Structured failure and correct accounting. |
| SEC-35 | Cancellation with unknown remote state | No fabricated termination confirmation. |
| SEC-36 | Duplicate external request | Contractual idempotency or explicit reconciliation. |
| SEC-37 | Untrusted package script | No unauthorized execution. |
| SEC-38 | Changed dependency or policy | Relevant evidence invalidated. |
| SEC-39 | Mandatory audit failure | No admission where audit is mandatory. |
| SEC-40 | Skipped mandatory security case | Gate remains incomplete. |

## 19. Completion gates

A security test file is complete only when its authority, threat mapping, fixture ownership, assertions, failure paths, resource budgets, reproducibility, cleanup and integration are documented and reviewed. A component is security-test-ready only when mandatory cases execute on applicable supported configurations and evidence establishes the claimed properties. Unsupported environments and missing provider evidence remain explicit blockers. Production admission additionally requires applicable verification, dependency review, operational controls and approved residual risk disposition. No numerical coverage percentage substitutes for testing mandatory security boundaries. No assertion may be weakened solely to pass CI.

## 20. Outstanding decisions and final declaration

The shared security harness, approved provider environments, evidence persistence schema, retention, mandatory CI matrix, quarantine authority and external testing procedures require approval. This document does not select a framework, set universal limits, authorize external operations or modify implementation. The inspected repository excerpts are not an exhaustive security audit. No executable tests were run while drafting this standard.

Security testing MUST preserve canonical ownership, Safe Rust, POCO-REAF, independent-file implementation, explicit resource policies and truthful evidence. Unknown, unsupported, unexecuted and failed checks MUST NOT be represented as successful enforcement.

End of `CONTRIBUTION/testing/security_testing.md`.
