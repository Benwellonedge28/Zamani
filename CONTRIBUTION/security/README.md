# Security engineering governance

Status: Proposed normative contribution standard

Authority: Root `AGENTS.md` and approved repository specifications.

## 1. Purpose and ownership

Owner: All contributors and component owners.

Security policy coordinates controls; it does not replace component ownership or grant privileges.

## 2. Applicability and authority

Contributors MUST inspect applicable instructions, actual component interfaces and approved designs before applying this standard. Conflicts MUST be reported; this document does not authorize implementation or policy changes.

## 3. Security lifecycle

Classify assets and trust boundaries before design; trace threats to controls, implementation contracts and verification evidence. Reassess on interface, dependency, privilege or deployment changes.

## 4. Release decisions

Unresolved security findings MUST have documented impact, remediation and authorized disposition. Missing evidence is not a passing result. Emergency exceptions require scope, expiry and review.

## 5. Navigation

Use threat_modeling.md for analysis, capability_security.md for authorization, input_validation.md for untrusted data, cryptography.md for primitives, dependency_security.md and supply_chain_security.md for provenance, secrets_management.md for credentials, privacy.md and sovereignty.md for data governance, unsafe_code_exceptions.md for exceptional boundaries and vulnerability_reporting.md for incident intake.

## 6. Integration and resource contracts

Use canonical types and explicit trust boundaries. Specify failure behavior, cancellation, concurrency and resource accounting where applicable. Limits MUST derive from configuration, negotiated capabilities, security policy or justified representation constraints; absence of an explicit limit does not remove physical restrictions. First-party implementation MUST use Safe Rust unless an owner-approved exception applies.

## 7. Acceptance evidence

- Trace a representative component from threat to control to test evidence.
- Reject a release decision that omits unresolved critical findings.
- Record exact revision, applicable requirements, test results and unresolved risks. Do not claim verification without evidence.

## 8. Review and change control

Design independent contracts before dependent implementations. Reconcile changes with authoritative component specifications, compatibility requirements and the repository instruction hierarchy. Documentation-only assignments MUST NOT modify executable code, dependencies or workflows.

---

## 9. Normative security architecture and authority register

This expansion is proposed for review against repository commit `86953f4af2459c3a3ebc598397e77fa47938c9af`. MUST requirements below elaborate the root instructions; proposed interfaces and review gates do not authorize source changes. Resolve conflicts through the owner before implementation. Inspection covered the relevant excerpts of root AGENTS.md and three security composition roots, not a complete dependency or implementation audit.

| Authority | Responsibility | Boundary |
|---|---|---|
| `AGENTS.md` §§48–50 | Security, sovereignty and autonomy rules | No new grant of privileges |
| `grammar/security/` | Source-level security syntax | Syntax is not enforcement |
| `frontend::semantic` | Resolve and validate security intent | Meaning is not runtime permission |
| `stdlib::security::cryptography` | Portable cryptographic operation contracts | No fabricated provider outputs |
| `stdlib::security::hashing` | Hash APIs and verification | Digest is not authenticity |
| `stdlib::security::signatures` | Signing and verification interfaces | Signature is not trust or permission |
| `stdlib::security::key_management` | Managed-key lifecycle contracts | Reference is not key material |
| `stdlib::security::identity` | Portable identity representations | Registration is not authentication |
| `stdlib::security::policy` | Portable authorization and audit contracts | Do not duplicate operational engines |
| `distributed::security::identity` | Cryptographic peer identity and proofs | Proof is not trust |
| `distributed::security::authentication` | Peer authentication, trust and sessions | Session is not permission |
| `distributed::security::authorization` | Protected-operation orchestration | Caller metadata is not trusted context |
| `distributed::security::policy` | Policy evaluation, obligations and permits | No parallel policy engine |
| `zur::security::permissions` | Runtime authorization adapter | No new identity authority |
| `zur::security::policy` | Runtime enforcement and mandatory audit | Permit is not isolation |
| `zur::security::isolation` | Establish and verify provider-managed isolation | Provider declaration is not evidence |
| Compiler/backend artifact authorities | Artifact identity and integrity integration | Manifest is not verified content |
| Danga | Package/build/release trust integration | Do not redefine cryptographic primitives |

The inspected stdlib security root declares six child authorities; their actual implementations and cross-consumer type compatibility require independent verification. Its historical `crate::runtime` reference must be reconciled with `crate::zur`. Distributed cryptographic identity and portable identity contracts must be explicitly mapped; similarly named identities must not be assumed interchangeable. The ZUR composition root documents a future `code_integrity.rs`; do not claim this control is implemented or register that module without verification. A root `SECURITY.md` lookup returned file missing at the inspected revision; do not invent a vulnerability intake address or infer that no other reporting policy exists.

## 10. Security claims and threat boundaries

Every component security design MUST identify protected assets, permitted principals, attacker capabilities, trust assumptions, privileged operations, entry points, failure consequences and residual risk. Include source confidentiality, semantic integrity, artifact integrity, key custody, resource availability, execution correctness, provider authenticity and audit confidentiality where applicable. Identify the deployment scope: local process, host, cluster, remote service or physical device. A process-local security guarantee cannot be widened to a cluster merely by reusing an interface.

Security properties MUST be stated as testable predicates under explicit assumptions. For example, a verified artifact digest binds bytes to a particular expected digest under the approved algorithm; it does not certify source equivalence, publisher authorization or absence of vulnerabilities. A memory-safe implementation does not establish absence of logic errors, denial of service, side channels or compromised dependencies. No absolute security claim is permitted. An unknown or untested assumption remains an unresolved risk.

For each boundary specify the sender and receiver, schema and version, trust transition, authentication requirements, authorization context, validation owner, permitted effects, failure disposition and resource reservation. Treat external data as untrusted even when transported over an authenticated channel. Revalidate decisions when the bound inputs or authority change. A local tool must treat opened repositories, build scripts, macros and plugin metadata as potentially hostile.

## 11. Protected-operation enforcement contract

An operation plan MUST bind principal, action, resource, intended effects, execution authority, policy revision and relevant freshness evidence. Names, paths and aliases must resolve to authoritative objects before authorization. The binding must survive adapters without privilege expansion. The following sequence is a proposed integration checklist, not a new runtime state enum or replacement policy interface:

1. Decode and validate the request under an explicit admission budget; reject malformed or unsupported mandatory fields.
2. Resolve the canonical identities and authenticated subject using the owning services. Acquire context from trusted authorities, not supplied claims.
3. Evaluate the current applicable policy for the actual action and resource. Unknown, missing, denied or indeterminate decisions cannot authorize protected effects.
4. Establish required obligations, including audit confirmation at the point specified by policy. Do not silently defer preconditions to after execution.
5. Negotiate and reserve resources and establish required isolation with the authorized provider; any effectful acquisition itself requires authorization. Verify actual isolation evidence.
6. Verify artifact bytes, origin and other required integrity/provenance evidence using their owners. Bind the verified object to use; prevent substitution between check and execution.
7. Revalidate expiration, revocation, policy revision, resource identity and required isolation immediately before protected execution. Delegate the effect to its owning authority.
8. Record actual outcome and reconcile uncertain effects; release resources through their owners. Preserve failure information even when cleanup also fails.

Ordering may vary with the dependency graph, but no protected effect may occur before every applicable precondition is established. Authentication, feasibility, planning, registration, reservation, submission and completion remain separate facts. Authorization receipts are scoped evidence, not permanent transferable grants. A retry requires fresh applicable authorization and idempotency reconciliation; a timeout is not proof that an external operation stopped. No automatic fallback may weaken a required control.

## 12. Capability and policy integration

Canonical capability descriptions identify supported operations, not grants. Requirements, constraints, preferences and hints must retain their distinct meaning at every boundary. Unsupported mandatory requirements fail explicitly; unmet preferences may be reported without silently weakening policy. The owning policy service determines decisions and obligations; the enforcement adapter checks them, and the provider must enforce its own applicable boundaries. An unrecognized obligation is unresolved, not satisfied.

Do not let untrusted users supply trusted time, identity, resource ownership, clearance, provider attestation or policy revision. Use injected context and authority-specific evidence. Cache authorization only under an approved policy that binds all relevant decision inputs, validity intervals and revocation semantics; otherwise reevaluate. Offline trust information must disclose freshness limitations. Deny new protected operations when required freshness cannot be established. Do not equate stale evidence with revocation, or lack of a network connection with permission.

Autonomous agents, compiler plugins and build scripts receive scoped permissions, explicit resource budgets and verifiable effects. Their generated code and suggested policies are untrusted inputs. They cannot approve their own escalation, change policy, publish or deploy beyond the authorized scope. User approval of a plan is not a grant for arbitrary additional operations discovered during execution.

## 13. Input, resource and concurrency security

Validate lengths, encodings, schemas, offsets, numeric conversions, references and semantic invariants at the owning boundary. Admission checks precede expensive allocation, decompression, parsing, cryptographic verification and graph traversal. Reject ambiguous encodings where canonical interpretation is required. Validate full consumption where an entire object is expected; preserve unknown optional fields only under the approved compatibility contract. Unknown mandatory features fail explicitly.

Configure work, bytes, recursion, queue occupancy, concurrent requests, external effects and retention according to workload risk and actual resources. No arbitrary universal ceilings on domains, principals, devices or computational dimensions are allowed. A security policy maximum is an operational limit, not a language restriction. A declared unlimited policy does not remove representation or physical constraints. Checked arithmetic, fallible reservations where available, per-operation accounting and aggregate reservations must prevent oversubscription. Account for retained buffers, expanded data and queued work, not only input size. Allocation recovery is not guaranteed under process-wide exhaustion.

Do not hold global locks across blocking provider operations. Scope mutable state to the owning invocation or service and define consistent lock ordering. Concurrent authorization and revocation require a defined consistency boundary; do not claim instantaneous global revocation in partitioned systems. Replay protection must cover the actual deployment boundary: process-local challenge storage cannot establish cluster-wide single use. Cancellation is cooperative, and cleanup and outcome reconciliation remain mandatory when a remote effect may have occurred.

## 14. Cryptographic integrity and secret handling

Use approved reviewed cryptographic implementations through canonical provider interfaces. Algorithm identifiers must accurately represent actual operations; never substitute an unsupported algorithm silently. Algorithm-specific parameters and representation constraints are legitimate; hardcoded vendor catalogs and unreviewed universal resource ceilings are not. Preserve algorithm agility without treating arbitrary identifiers as executable algorithms. Policy must govern allowed algorithms, versions, parameters and purposes.

Bind signatures to the correct canonical message, schema, purpose and trust context. Verify authentication before accepting plaintext for authenticated encryption. Define key generation, import, storage, use, rotation, revocation and destruction through the key lifecycle owner. Never log secrets, raw private keys, recovery codes or session tokens; avoid exposing them through Debug, error chains, serialized metadata, crash artifacts or build output. A key handle does not grant use of a key. Use explicitly authorized entropy sources for security randomness; deterministic test fixtures must not leak into production defaults. Do not assert complete memory erasure without evidence covering copies, allocator and platform behavior.

Artifact verification must bind actual consumed bytes to approved identity, integrity and provenance evidence. Record algorithms and canonical schema versions, not native memory layout or implementation-specific hash values. A verified package cannot automatically execute install hooks. Danga must enforce source identity, trust policy, content verification and isolated execution as distinct steps. A locally cached result may be reused only when identity, correctness, trust and compatibility requirements still hold.

## 15. Privacy, sovereignty and isolation

Default to local processing wherever feasible. Identify data collection purposes, sensitivity, recipients, retention, deletion and export mechanisms before integration. No undisclosed network communication, telemetry, mandatory external authentication for a supported local workflow or hidden remote-disable mechanism is permitted. Explicitly disclose inherently remote operations and obtain authorization for data transfer in scope. A remote provider's declaration of deletion, isolation or locality must not be represented as independently verified evidence.

Verify mandatory isolation controls through the injected provider and fail closed if controls cannot be established. Document whether the control protects process memory, filesystem, networking, devices, secrets, execution privileges or tenant separation, and identify the trusted computing base. A container label, registered provider or sandbox request is not proof of effective isolation. Runtime-free AOT programs must not acquire a mandatory ZUR dependency merely because the language supports security syntax; the selected realization must still enforce its required controls or report unsupported behavior.

Local audit and outbound telemetry are distinct. Require explicit authorization for external diagnostic transmission. Audit records should bind operation, authority, decision, policy revision, obligations, outcome and evidence references without secrets or unnecessary sensitive data. Protect access and integrity, configure retention, and disclose audit completeness. Audit failure must block operations when policy requires prior confirmation. Do not promise tamper-proof audit storage without a defined trust model and verification.

## 16. Contribution and release gates

Use the following proposed review gates alongside AGENTS.md, nested instructions and approved component designs. A documentation revision does not establish that the code passes any gate.

| Gate | Required evidence | Failure disposition |
|---|---|---|
| Scope | Authorized paths, applicable instructions, pinned revision | Stop and resolve scope conflict |
| Design | Asset/ threat inventory, boundaries, requirements and ownership | Return for design review |
| Implementation | File-level contracts, independent prerequisites, input and failure handling | Reject incomplete or contradictory implementation |
| Dependency | Direct/transitive inventory, feature and platform graph, review of unsafe dependencies | Quarantine unreviewed changes |
| Verification | Positive and negative tests, fuzz/resource tests as applicable, exact commands and results | Mark missing evidence unverified |
| Release | Artifact integrity, provenance, unresolved-risk disposition, approved publication scope | Block publication when mandatory controls fail |
| Maintenance | Incident intake, remediation, compatibility and secure update plan | Escalate unresolved risk |

Exceptions must identify exact requirement, component, affected versions, reason, compensating controls, approver, review/expiry condition and residual risk. Contributors cannot waive security gates on their own. An owner decision cannot turn a failed test into a passing test. Crate-level `forbid(unsafe_code)` cannot be bypassed by a local allow attribute; any proposed exceptional boundary requires an approved architectural design and separate review. Do not change lint policy in a documentation-only task.

NIST SP 800-218 SSDF v1.1 (https://csrc.nist.gov/pubs/sp/800/218/final) is an informative reference for integrating secure development, protection of build inputs, vulnerability prevention and response into the lifecycle. It is not an approved Zamani compliance claim or a replacement for repository rules.

## 17. Security review record

The following is a proposed documentation record, not an implemented wire schema. Each security-relevant contribution should supply it or equivalent evidence through the owning review process.

```yaml
revision: <exact commit>
component: <canonical path>
requirements: <applicable instruction and design references>
assets: <inventory and sensitivity>
trust_boundaries: <boundary references>
threats: <threat identifiers and assumptions>
controls: <owner, precondition, enforcement point, failure disposition>
resource_policy: <units, limits, accounting, cancellation>
verification: <test identifiers, commands, environment, outcomes>
residual_risk: <unresolved findings and impact>
exceptions: <approved scope and expiry or none>
release_disposition: <approved decision or pending>
```

Evidence must distinguish inspected, specified, implemented, executed, verified and independently reviewed states. Include skipped tests, inaccessible files, unsupported targets and tool failures. Link tests to each requirement and retain reproducible evidence without embedding credentials or confidential payloads. A reference to an evidence object is not proof that it is authentic. A reviewer must validate evidence scope and provenance before relying on it.

## 18. Mandatory acceptance scenarios

These are proposed minimum behavioral verification obligations for applicable components, not executed test results. The component must identify a fixture, expected outcome and owning test file for each applicable scenario; inapplicability requires justification.

| Scenario | Expected outcome |
|---|---|
| Unknown principal | No protected effect |
| Valid identity document without authentication | No authenticated subject |
| Valid signature from untrusted issuer | No trust grant |
| Authenticated but unauthorized operation | Denied |
| Capability present without permission | Denied |
| Caller supplies forged trusted attribute | Attribute rejected or ignored as untrusted |
| Indeterminate policy result | No permit |
| Unknown mandatory obligation | No protected execution |
| Mandatory audit fails before effect | Effect blocked |
| Isolation provider registered but not active | No isolation success |
| Required isolation unavailable | No execution under weaker controls |
| Artifact changed after verification | Substitution rejected |
| Incorrect digest or canonical schema | Integrity/compatibility failure |
| Unsupported cryptographic algorithm | Explicit unsupported outcome |
| Authentication tag invalid | No accepted plaintext |
| Revoked session attempts new operation | Denied |
| Expired permit reused | Reauthorization required |
| Operation resource changes after authorization | Bound permit invalidated |
| Duplicate challenge across cluster nodes | Rejected under shared replay policy |
| Remote timeout after submission | Uncertain outcome retained; no blind retry |
| Cancellation during provider call | No fabricated cancellation confirmation |
| Oversized declared message | Admission failure before costly allocation |
| Malformed encoding | Structured validation failure |
| Arithmetic overflow in resource estimate | No wrapped reservation |
| Concurrent aggregate budget exhaustion | No oversubscription |
| Decompression expands beyond policy | Stop with resource failure |
| Secret-bearing provider error | Sensitive fields redacted |
| Debug formatting of secret handle | No underlying secret disclosure |
| Local-only configuration | No unauthorized network effects |
| Stale offline trust data | Freshness limitation explicit; required verification fails closed |
| AI agent attempts self-escalation | Denied |
| Build script requests undeclared external access | Denied |
| Cache entry from untrusted source | No implicit trust elevation |
| Runtime-free AOT build | No unnecessary ZUR security dependency |
| Failed security test in release review | Not reported as passing |
| Missing security reporting route | Explicit unresolved governance issue |

## 19. Independent-file-first integration and section navigation

Before adding code, identify existing owners and verify their actual interfaces. Begin with independent identity and error contracts only if not already provided; then validated configuration, context and resource requirements; provider traits; validation and policy adapters; orchestration and persistence; protocol and platform integration; facade registration; and verification. This is dependency ordering, not a mandatory directory inventory. Do not introduce a new generic security crate or global registry merely to centralize documentation. Reuse existing canonical types or propose a deliberate compatibility adapter where genuinely different concepts meet.

The eleven sibling chapters elaborate specific controls: threat modeling derives requirements; capability security defines authorization boundaries; input validation addresses admission and parsing; cryptography and secrets management govern primitive and key usage; dependency and supply-chain security govern external inputs and releases; privacy and sovereignty govern data and user control; unsafe-code exceptions govern exceptional architecture; vulnerability reporting governs intake and remediation. Their revision must reconcile with this overview without repeating or overriding their owning contracts. A missing sibling requirement is an open issue, not permission to invent a replacement policy.

## 20. Completion declaration

This document is a proposed contribution standard, not a security audit certificate. Before adoption, verify nested instructions, actual module definitions, provider implementations, policy and identity mappings, dependency graphs, approved security schemas and deployment-specific obligations. Resolve the historical runtime path, verify the future artifact-integrity integration and establish an authorized reporting channel. Review all sibling security chapters and reconcile conflicting requirements. No source code, manifests, workflows, branches or pull requests are authorized by this document. Security readiness requires actual verification evidence at the relevant revision and explicit disposition of residual risk; safe Rust and documentation completeness alone do not establish production security.
