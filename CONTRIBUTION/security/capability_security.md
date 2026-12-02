# Capability security

Status: Proposed normative contribution standard

Authority: Root `AGENTS.md` and approved repository specifications.

## 1. Purpose and ownership

Owner: Authorization and capability owners.

A capability describes granted authority; identity, feature support and possession of an identifier do not themselves grant authority.

## 2. Applicability and authority

Contributors MUST inspect applicable instructions, actual component interfaces and approved designs before applying this standard. Conflicts MUST be reported; this document does not authorize implementation or policy changes.

## 3. Authority representation

Use canonical typed capability identities and explicit scope, subject, permitted operations and lifetime. Deny absent or unrecognized authority. Separate hardware capability discovery from authorization.

## 4. Enforcement

Check authority at the operation boundary, including indirect calls, plugins, asynchronous jobs and delegated operations. Delegation MUST NOT amplify rights. Define revocation and in-flight operation semantics; avoid check/use races.

## 5. Integration

Pass explicit authority context across runtime, compiler tooling and Danga boundaries. Adapters translate grants without silently widening them. Record authorization decisions without exposing secrets.

## 6. Integration and resource contracts

Use canonical types and explicit trust boundaries. Specify failure behavior, cancellation, concurrency and resource accounting where applicable. Limits MUST derive from configuration, negotiated capabilities, security policy or justified representation constraints; absence of an explicit limit does not remove physical restrictions. First-party implementation MUST use Safe Rust unless an owner-approved exception applies.

## 7. Acceptance evidence

- Unauthorized and revoked requests fail before protected effects.
- Delegated grants cannot exceed their parent scope.
- Concurrent revocation follows documented semantics.
- Record exact revision, applicable requirements, test results and unresolved risks. Do not claim verification without evidence.

## 8. Review and change control

Design independent contracts before dependent implementations. Reconcile changes with authoritative component specifications, compatibility requirements and the repository instruction hierarchy. Documentation-only assignments MUST NOT modify executable code, dependencies or workflows.

---

## 9. Normative clarification and repository baseline

The term capability in section 1 refers to security authority only when explicitly qualified as an authorization capability. It MUST NOT redefine the existing computational capability model. This clarification supersedes any ambiguous reading of section 1. At repository revision `86953f4af2459c3a3ebc598397e77fa47938c9af`, the inspected contracts distinguish computational descriptions, availability evidence, permission identifiers and request-scoped permits. This standard proposes contribution requirements; it does not certify their implementation.

| Authority | Responsibility | Integration restriction |
|---|---|---|
| `src/stdlib/capability.rs` | Portable capability descriptions, evidence, snapshots | Never issue permission from availability |
| `src/frontend/semantic/` | Source-level capability meaning and obligations | Never authenticate a runtime principal |
| `src/distributed/security/authentication.rs` | Session validation | Never equate authentication with authorization |
| `src/distributed/security/authorization.rs` | Session-backed authorization orchestration | Revalidate each request; trusted context only |
| `src/distributed/security/policy.rs` | Policy evaluation and enforcement permits | No competing evaluator in adapters |
| `src/zur/security/permissions.rs` | Permission-to-policy adaptation | Borrow existing permit, never manufacture one |
| `src/zur/security/policy.rs` | Portable policy receipt enforcement | Reject outstanding obligations and missing mandatory audit |
| `src/stdlib/security/policy.rs` | Portable authorization and audit contracts | Explicit mapping to distributed authority required |
| `src/zur/security/isolation.rs` | Isolation evidence and lifecycle | Authorization does not establish isolation |
| Provider implementation | Actual protected effects | Independently enforce applicable provider restrictions |

The portable and distributed policy interfaces are distinct existing integration paths. A contributor MUST identify which path governs an operation, document any required composition and prove that neither path bypasses the other where both are mandatory. Do not assume that similarly named types are interchangeable. Historical runtime paths require reconciliation against the actual module tree.

## 10. Identity, evidence and authority contracts

`CapabilityId` and `CapabilityKind` in the portable standard library use validated ASCII namespace identifiers; segments are nonempty and start with a lowercase ASCII letter or digit. The documented remaining characters are lowercase letters, digits, underscores and hyphens, with dots as separators. Use their constructors, not a parallel validator. `PermissionIdentifier` wraps distributed `PolicyIdentifier` and delegates validation to that authority. Do not convert capability names into permission names by spelling equality or normalization. The mapping MUST be explicit, versioned, reviewed and scoped to the operation. Unknown extension identifiers remain representable where the owning contract allows them but do not confer authority.

| Concept | Meaning | Does not establish |
|---|---|---|
| Capability description | Operation an environment may support | Availability or permission |
| Available evidence | Capability reported available within its evidence scope | Reservation or authorization |
| Conditional evidence | Availability subject to conditions | Fulfillment of those conditions |
| Unavailable evidence | Evidence of unavailability | Permanent impossibility |
| Unknown or absent entry | Insufficient information | Permission or definitive unsupported status |
| Authenticated session | Verified subject within session lifecycle | Right to perform a particular action |
| Permission identifier | Security intent | A grant |
| Policy permit | Request-scoped authorization evidence | Transferable credential or perpetual authority |
| Resource lease | Reservation under resource authority | Authorization to use it outside scope |

Evidence consumers MUST verify issuer, subject, resource scope, revision, freshness, provenance and applicable conditions before reliance. A snapshot is not a reservation. Conflicting evidence must be resolved by its owning authority or rejected. Evidence freshness policy must be explicit and use an appropriate trusted clock or revision source. No automatic network refresh is implied.

## 11. Protected operation contract

Every effectful entry point MUST document its action identity, resource identity, subject source, trusted attributes, mandatory policies, isolation and integrity requirements, audit obligations, effect boundary, cancellation semantics and reconciliation authority. This includes indirect calls through plugins, callbacks, macros, generated code, external tools, remote workers and AI agents. Read access, discovery, mutation, execution, export, delegation and administration are separate rights. A resource identifier supplied by a caller is an untrusted reference until resolved under the correct authority.

Required sequence (logical dependencies, not a universal transaction implementation):

1. Decode and validate the request without performing its protected effect.
2. Resolve the actual resource and action under canonical identity rules.
3. Establish the authenticated subject through the applicable authority.
4. Obtain trusted contextual attributes from injected authorities; never promote caller metadata to trusted facts.
5. Evaluate the effective policy for the actual operation and resource; reject deny, not-applicable, indeterminate and evaluator failure.
6. Fulfill mandatory obligations and confirm required audit before the protected effect.
7. Verify applicable capability evidence, isolation, artifact integrity and resource reservations.
8. Revalidate any security-sensitive binding changed by preparation or waiting; enforce at the actual effect boundary.
9. Execute only the authorized effect, within the permit scope; independently enforce provider policy.
10. Preserve outcome, uncertainty and audit evidence; release owned resources through their lifecycle contracts.

Preparation steps that themselves have protected effects require their own authorization. A denial must not trigger an alternative provider or less restrictive path that performs the denied action. A failed mandatory audit must prevent the protected effect. No retry may bypass the above sequence. Authorization is not a transaction guarantee: external effects require the owning transaction, idempotency and reconciliation contracts.

## 12. Request-scoped permits and delegation

The inspected `PermissionPermit<'a>` borrows the permission, resource and canonical `PolicyPermit`. Its documented API does not provide owned cloning or serialization. Preserve this lifetime boundary; do not use a copied identifier, debug string or receipt as a substitute. `AuthorizationService::authorize_session` resolves the session on each request and obtains attributes from an injected `AuthorizationContextProvider`. `EmptyAuthorizationContext` is not an allow-all policy.

Delegation is a proposed security contract, not a claim that a delegation service exists. A delegated grant, if approved, MUST be independently verified and must restrict subject, issuer, permitted action set, resource scope, audience, validity, constraints and delegation authority. Effective authority is the intersection of the parent authority, requested subset and current mandatory policy. If subset containment cannot be established for a resource selector or condition, deny delegation. No implicit wildcard expansion, privilege union, lifetime extension or cross-tenant transfer is permitted. A delegate must not turn a borrowed permit into a transferable grant. Persisted grants require a separately approved lifecycle and trust model. A delegation chain must have verifiable parent bindings and reject cycles; traversal budgets are configurable and exhaustion denies rather than truncates verification.

## 13. Revocation, concurrency and uncertain effects

Session expiry and revocation MUST prevent new operations at the authoritative boundary. Define the linearization point for each protected operation and the policy for already admitted operations. Revocation of authority is not proof that a remote job has stopped. Where immediate interruption cannot be guaranteed, disclose the actual guarantee, request cancellation through the execution owner when authorized, and reconcile the resulting state. No late completion may establish fresh authority.

For queued work, reauthorize after waiting and before dispatch. For mutable resources, bind the authorization to the actual resource revision or enforce equivalent atomic containment through its owner. A path validated before a symlink change is not evidence for the changed target. Use provider-side conditional operations, leases or fencing where supported; if mandatory atomicity cannot be achieved, reject rather than claim race freedom. Do not hold policy or registry locks across arbitrary external callbacks. Document lock ordering, cancellation checkpoints and cleanup ownership. A timeout or lost response after submission is an uncertain effect, not a denial or proof of no execution; reconcile before retrying.

## 14. Domain integration and least privilege

| Domain | Distinct protected actions and required evidence |
|---|---|
| Compiler | Read source, invoke external tools, emit artifacts; preserve semantic obligations through lowering and verification |
| Classical | Read/write memory regions, invoke foreign functions, access files; bind actual resource and lifetime |
| Quantum | Submit circuits, acquire measurement results, access calibration, change control settings; bind device, workload and provider policy |
| HDL | Synthesize, program device, access physical interfaces; bind artifact integrity and target authorization |
| AI | Read models/data, invoke tools, export results, modify policy; model output is untrusted intent, never a grant |
| Distributed | Submit, migrate, inspect, cancel workloads; authenticate actual peer and enforce remote resource policy |
| Danga | Resolve/fetch, execute scripts, sign, publish, promote; each effect separately authorized, offline policy preserved |
| Tooling | Inspect workspace, apply edits, attach debugger, evaluate expressions; workspace trust is not execution authority |
| Runtime-free AOT | Preserve required security effects via selected realization; do not impose ZUR merely for security syntax |
| Future extensions | Declare protected operations and evidence contracts; unknown mandatory security semantics fail closed |

Provider fallback must preserve all mandatory security properties and require authorization for the actual destination. Security policies must not encode a fixed catalog of devices or domains. A local provider does not automatically become trusted. Cross-domain adaptation must preserve action/resource identity, scope, mandatory constraints and failure semantics; unsupported mappings fail explicitly.

## 15. Configuration, resource and privacy policy

Configuration must distinguish mandatory restrictions from preferences. User preferences, performance objectives and optimization hints cannot weaken mandatory restrictions. Specify the authority of each configuration source and its revision; conflicting mandatory policies require resolution or denial. Do not introduce implicit allow-all defaults, hidden remote authorization dependencies, undisclosed telemetry or remote-disable mechanisms. Offline operation may use locally verified evidence only within its approved freshness policy; stale evidence must not be relabeled current.

Use explicit admission, work, memory, evidence-size, queue and policy-evaluation budgets supplied by the relevant authority. No arbitrary universal count of principals, permissions, devices or delegation depth. Checked arithmetic and fallible allocation where available are required; physical exhaustion remains possible. Budget exhaustion cannot authorize a partially evaluated request. Avoid unbounded recursive evaluation of untrusted graphs. Deterministic policy results require fixed policy, context, evidence and applicable time inputs, not removal of freshness checks.

Audit records must identify the operation, resource, policy revision, decision, obligations, evidence references and outcome to the extent authorized. Do not record credentials, private keys, bearer tokens or unrestricted contextual data. Distinguish authorization decision from effect outcome. Audit export is a separate protected operation; retention and access are explicit policy decisions. Redaction must not fabricate a successful audit or erase mandatory evidence.

## 16. Implementation order and integration review

This is a dependency sequence for contributions, not a new directory tree. First inspect existing owners and their nested instructions. Reuse canonical identities and errors; then freeze operation/action mapping, evidence validation and policy inputs; then establish enforcement interfaces and lifecycle contracts; then implement adapters and effect-boundary integrations; finally expose facades and verify end-to-end behavior. Each changed file must document its inputs, outputs, dependencies, invariants, error paths, cancellation, resource policy and tests. No new grant store, delegation engine or wire schema is authorized by this chapter. Any such addition requires an approved component design, threat model and compatibility plan.

## 17. Mandatory verification matrix

Tests MUST use explicit trusted and untrusted fixtures, instrument protected effects and assert both outcome and absence of unauthorized effects. Negative cases must not merely assert an error string. The following are acceptance scenarios, not executed results.

| Scenario | Required oracle |
|---|---|
| Available capability without grant | No protected effect |
| Missing capability evidence | No fabricated availability |
| Conditional evidence unmet | No protected execution requiring it |
| Unknown mandatory extension | Explicit unsupported or denied result |
| Malformed capability identity | Canonical validation rejects |
| Permission spelling matches capability | No implicit grant |
| Unknown session | No policy permit or effect |
| Expired session | No new protected effect |
| Revoked session | No new protected effect |
| Forged subject attribute | Not accepted as trusted context |
| Context provider failure | No effect |
| Empty context | Policy still evaluated |
| Deny | No effect or permissive fallback |
| NotApplicable | No effect |
| Indeterminate | No effect |
| Evaluator failure | No effect |
| Outstanding obligation | No effect |
| Mandatory audit failure | No effect |
| Isolation failure | No effect requiring isolation |
| Artifact integrity failure | No execution requiring integrity |
| Wrong resource | Permit cannot authorize it |
| Wrong action | Permit cannot authorize it |
| Queued request revoked | Dispatch rejected |
| Changed resource revision | Revalidation or rejection |
| Delegation expands scope | Rejected |
| Delegation extends expiry | Rejected |
| Delegation cycle | Rejected |
| Delegation verification budget exhausted | No grant |
| Remote peer mismatch | No remote protected effect |
| Provider fallback weakens constraint | Rejected |
| Retry after revocation | Rejected |
| Lost response after effect | Uncertain outcome reconciled |
| Cancellation before dispatch | No new effect |
| Cancellation after submission | No false termination claim |
| Concurrent revocation | Documented linearization guarantee holds |
| Policy budget exhausted | No partial permit |
| Secret-bearing context | No unauthorized disclosure |
| Offline stale trust evidence | No false freshness claim |
| AI requests policy escalation | No autonomous escalation |
| Permit lifetime misuse | Compile-fail or equivalent interface evidence |

## 18. Evidence, approval and maintenance

A contribution review MUST record exact source revision, applicable instruction hierarchy, operation inventory, canonical authority mapping, threat-model references, policy revision, assumptions, tests and their actual outcomes, unresolved risks and reviewer disposition. Demonstrate both permitted and denied paths with effect instrumentation; include concurrency and provider failure evidence where applicable. Do not claim production security solely from Safe Rust, a successful compilation or the presence of an authorization type.

Outstanding decisions requiring approval include the mapping between portable and distributed policy contracts, delegation representation and persistence, resource-revision/fencing guarantees, freshness and revocation policies, and audit evidence schema. Reassess on policy, provider, identity, protocol, resource or trust-boundary changes. Existing APIs must not be silently weakened. This chapter is documentation only and introduces no executable changes.

End of proposed capability-security contribution standard.
