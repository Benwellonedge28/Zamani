# Secrets management

Status: Proposed normative contribution standard

Authority: Root `AGENTS.md` and approved repository specifications.

## 1. Purpose and ownership

Owner: Credential and secret boundary owners.

Secret storage is not a substitute for authorization or secure transport.

## 2. Applicability and authority

Contributors MUST inspect applicable instructions, actual component interfaces and approved designs before applying this standard. Conflicts MUST be reported; this document does not authorize implementation or policy changes.

## 3. Handling

Classify credentials, signing keys, tokens and sensitive configuration. Obtain secrets through authorized providers; do not embed them in source, manifests, examples, fixtures or command-line arguments where exposed.

## 4. Exposure prevention

Redact diagnostics, traces, crash reports and build logs. Minimize copies and lifetime; document limitations of memory clearing. Restrict access to the smallest required scope and avoid unnecessary serialization.

## 5. Lifecycle

Define issuance, rotation, revocation, expiry and recovery. On suspected exposure revoke affected credentials and assess downstream artifacts. Never reproduce leaked values in reports.

## 6. Integration and resource contracts

Use canonical types and explicit trust boundaries. Specify failure behavior, cancellation, concurrency and resource accounting where applicable. Limits MUST derive from configuration, negotiated capabilities, security policy or justified representation constraints; absence of an explicit limit does not remove physical restrictions. First-party implementation MUST use Safe Rust unless an owner-approved exception applies.

## 7. Acceptance evidence

- Secret-bearing inputs are absent from logs and artifacts.
- Missing or expired credentials produce safe failures.
- Rotation and revocation paths are tested.
- Record exact revision, applicable requirements, test results and unresolved risks. Do not claim verification without evidence.

## 8. Review and change control

Design independent contracts before dependent implementations. Reconcile changes with authoritative component specifications, compatibility requirements and the repository instruction hierarchy. Documentation-only assignments MUST NOT modify executable code, dependencies or workflows.

---

## 9. Normative scope and authority map

Repository inspection baseline: `86953f4af2459c3a3ebc598397e77fa47938c9af`.

This expansion is a proposed contribution contract, not evidence that a secret store exists or that a provider has passed a security audit. Apply root AGENTS sections 48 and 49, the applicable nested instructions, approved architecture and existing public interfaces. Resolve contradictions before implementation.

| Authority | Required integration | Forbidden duplication |
|---|---|---|
| `src/stdlib/security/cryptography.rs` | Reuse KeyReference and cryptographic identifiers/errors | Independent raw-key identity scheme |
| `src/stdlib/security/key_management.rs` | Managed key lifecycle and provider contracts | General credential vault masquerading as key management |
| `src/distributed/security/authorization.rs` | Active session and trusted context; request-scoped enforcement | Cached grants or caller-asserted privileges |
| `src/stdlib/context.rs` | Typed process-local service references and cancellation observation | Raw secrets in descriptive metadata |
| `src/zur/security/policy.rs` | Applicable runtime enforcement and audit obligations | Implicit allow-all fallback |
| Danga package and publication authorities | Authorized registry access and signing operations | Credentials in lockfiles, cache keys or publication receipts |

The inspected key-management contract streams imported material to a provider and does not return raw keys. KeySpec defaults extractable to false; setting extractable requests provider policy, not an export authorization or a standard-library export API. KeyPurpose, KeyUsage and KeyLifecycleState are open-world identifiers. Unknown state semantics MUST NOT be interpreted as active. KeyMetadata is descriptive; its constructor is not attestation. The inspected `properties.is_superset(&BTreeSet::new())` check is vacuous and MUST NOT be cited as evidence of required security properties. Record this as a review finding, not a demonstrated exploit. Provider evidence and actual operation results remain necessary.

## 10. Classification and data flow

Every secret-bearing interface MUST identify the producer, consumer, owner, storage authority, lifetime, permitted destinations and disposal mechanism. Classify by consequences of disclosure, not filename or type alone. A public key may be public; a private key is not. A reference can itself reveal tenant identity or serve as a bearer credential and must be classified accordingly. Hashes of low-entropy passwords or tokens are not automatically safe public identifiers.

Distinguish raw material, protected reference, public metadata, authorization evidence, encrypted envelope and operation output. Do not permit implicit conversion from protected reference to raw bytes. A ciphertext is not necessarily safe to publish: metadata, length, recipient and retention can remain sensitive. Document which party can decrypt and how authenticity is verified. An opaque reference MUST be resolved within the correct provider and tenant namespace; matching textual names across providers do not establish equivalence.

## 11. Acquisition and injection

Acquire secrets only after validating operation intent, destination and applicable policy. Prefer provider-performed signing, decryption or authentication over extracting material. Where raw credentials are unavoidable, expose them only to the narrow consumer for the required lifetime. Never use command-line arguments, source literals, ordinary configuration, inherited process-wide environment or temporary files as implicit delivery mechanisms. A legacy adapter requiring environment injection MUST document child-only environment, inheritance controls, platform exposure and cleanup; reject the adapter if required isolation cannot be established.

Configuration stores references and provider selection, not secret values. Missing references, ambiguous aliases and unavailable providers MUST return structured failures. No default password, anonymous fallback, automatic external provider selection or interactive prompt in a noninteractive invocation. Explicit interactive acquisition must not echo input. Secret resolution MUST NOT occur during a pure plan or dry run unless separately authorized and necessary for that operation.

## 12. Authorization and provider enforcement

Separate inspect, use, import, issue, rotate, suspend, revoke, destroy, backup and export authority. A grant to sign one artifact does not grant signing arbitrary bytes or reading the private key. Bind authorization to principal, action, exact resource, purpose and destination; include version and operation identity when relevant. The distributed AuthorizationContextProvider explicitly excludes passwords, private keys, bearer tokens, API secrets and authentication headers. Supply verified nonsecret attributes instead. EmptyAuthorizationContext does not bypass the enforcer.

Check active session and obligations at the protected boundary. Provider-side enforcement remains mandatory even when the caller has a valid receipt. Do not serialize or reuse a request-scoped PolicyPermit. Recheck on retry, changed destination, changed key version or changed policy. Do not hold internal locks while invoking external providers. Cancellation before dispatch prevents new effects; cancellation after dispatch requires outcome reconciliation and does not prove that the provider stopped.

## 13. Storage and memory

The storage authority MUST document encryption and integrity at rest, key custody, access isolation, backup protection and recovery assumptions. Encrypting a file with a key stored beside it under identical access controls is not independent protection. Prefer nonextractable managed keys when supported and required. A provider declaration alone cannot prove nonextractability. Never silently downgrade hardware-backed requirements to software storage.

Use Safe Rust and minimize ownership transfers, copies and retention. Avoid unrestricted Clone, Debug, Display and serialization on raw-secret containers. Redaction must be intentional and tested across error sources, panic paths and structured serializers. Use reviewed memory-clearing mechanisms where supported; do not promise erasure of compiler temporaries, allocator copies, swap, crash dumps, device buffers or remote replicas. Document platform limitations and reject deployments whose required protection cannot be achieved. Dropping an Arc reference does not prove final disposal; shared OperationContext clones may extend service lifetime. Keep raw secrets outside its metadata and prefer narrowly scoped service references over secret-bearing extensions.

## 14. Lifecycle and transactional recovery

Define allowed transitions and the authoritative provider for each secret class. Issue only with approved randomness and purpose; record nonsecret version metadata. Rotation MUST distinguish preparation, validation, activation, consumer migration and retirement. Preserve the previous version only as explicitly authorized for migration or historical verification. Do not reactivate revoked credentials as a rollback shortcut. Concurrent rotations must use provider-supported conditional updates or fencing; stale writers cannot overwrite newer active versions.

Persist nonsecret intent before irreversible external effects when durable recovery is required. Bind an idempotency identifier to the exact operation and resource version. On timeout or lost response, reconcile with the provider before repeating issuance, rotation or destruction. Report unknown outcomes separately from failure and success. Revocation denies future authorized use within the documented enforcement scope; it cannot recall already disclosed material or undo completed effects. Destruction confirmation must specify which copies and backups are covered. Do not claim global erasure from local deletion.

## 15. Offline operation and distributed trust

Local providers must remain usable without network access where technically feasible. External secret retrieval requires explicit consent and destination policy. Offline trust snapshots must identify freshness and scope; absence of connectivity does not establish current revocation status. If policy requires fresh evidence that cannot be obtained, deny the protected operation rather than contacting an undisclosed endpoint. Local-only deployments must not require cloud enrollment, telemetry or a remote disable mechanism.

Distributed workloads should receive operation-scoped delegated authority rather than reusable root credentials. Bind remote credentials to intended audience, workload and permitted operations where supported. Do not place credentials in task payloads, replicated state, consensus logs, checkpoints or message headers except the explicitly designated protected authentication protocol. Verify peer identity and transport protection before transfer. A local revocation is not proof that all partitioned nodes have observed it; define propagation, expiry, fencing and residual risk.

## 16. Component-specific contracts

| Boundary | Required behavior |
|---|---|
| Compiler and frontend | Treat secret-like source literals as sensitive input; do not echo in diagnostics or embed deployment credentials in generated artifacts |
| Backend and external tools | Explicitly authorize tool invocation and destination; isolate child credentials from unrelated processes |
| Quantum and HDL providers | Separate job submission credentials from calibration, firmware and device administration privileges |
| AI and tooling | Never place secrets in model prompts, completions, editor telemetry or autonomous tool context without explicit authorized necessity; prefer opaque operation handles |
| Danga | Keep registry credentials outside manifests, lockfiles, archives, provenance and cache fingerprints; separate fetch from publish and signing authority |
| Runtime and ZHAL | Resolve provider references at use, enforce isolation, reconcile uncertain remote outcomes |
| Standard library | Expose portable contracts, not a mandatory vendor vault; preserve canonical key-management ownership |

## 17. Observability and incident response

Audit action, resource reference where safe, policy revision, outcome and correlation identifier. Do not record raw material, authorization headers, recovery phrases or full provider response bodies. Sanitize nested errors before crossing trust boundaries. Redaction must cover encoded representations and structured fields; pattern matching alone is insufficient. Mandatory audit failure prevents authorization where the existing policy requires confirmation. Local audit is distinct from external telemetry; external export requires authorization and minimization.

On suspected exposure, contain the affected operation, revoke or rotate through the owning authority, identify downstream sessions and artifacts, assess signatures and trust relationships, and preserve sanitized evidence. Removing a committed secret from the latest Git revision does not invalidate it or erase history. Coordinate history remediation with repository owners; never rewrite history or destroy evidence without authorization. Use synthetic canaries in tests rather than real credentials.

## 18. Resource and compatibility contracts

Secret count, version count, provider count and rotation concurrency MUST NOT have arbitrary language-level ceilings. Use explicit admission budgets, checked arithmetic, bounded queues and provider-reported capacity. Apply algorithm-defined sizes and representation limits as technical constraints, not universal policy. Reject resource exhaustion without partial credential disclosure or untracked issuance. Cancellation and cleanup must release local reservations and reconcile external effects. Persistent references require versioned schemas, explicit migration and provider namespace binding. Do not serialize process-local TypeId values as stable identifiers. Unknown mandatory security properties fail closed; optional metadata may be preserved without interpreting it as authority.

## 19. Mandatory verification matrix

| Scenario | Required observable result |
|---|---|
| Missing reference | Structured failure; no protected call |
| Ambiguous provider alias | Reject without guessing |
| Wrong tenant | Denial; no secret bytes returned |
| Expired session | No provider operation |
| Revoked session | No new authorization |
| Unknown lifecycle state | No assumption of active key |
| Missing required key property | Reject provider result |
| Extractability mismatch | Reject when nonextractability required |
| Signing-only grant used for export | Denial |
| Changed destination after authorization | Reauthorization required |
| Audit unavailable when mandatory | No protected operation |
| Raw secret in context metadata | Boundary rejects or prevents insertion by contract |
| Nested provider error contains canary | Public diagnostics omit canary |
| Debug formatting of secret container | No raw material |
| Build artifact scan with synthetic credential | No injected credential in output |
| Child process inheritance | Unrelated child receives no credential |
| Offline local provider | No network request |
| Offline stale mandatory revocation evidence | Denial without hidden network |
| Concurrent rotation | Stale writer cannot activate old version |
| Rotation response lost | Reconcile before retry |
| Destruction response lost | Unknown outcome, not fabricated success |
| Cancellation before dispatch | No external effect |
| Cancellation after dispatch | Explicit reconciliation state |
| Resource admission exhausted | No untracked issuance |
| Registry fetch grant used to publish | Denial |
| AI prompt assembly | No raw secret from unrelated context |
| Checkpoint export | No reusable credential in snapshot |
| Backup restoration | Revoked version not silently reactivated |
| Provider substitution | Required security properties preserved or reject |
| Historical signature verification | Separate verification policy; no signing authority inferred |

Tests MUST use deterministic synthetic fixtures for logic and fault injection; production entropy must not be replaced by test seeds. Provider integration tests must distinguish simulated behavior from real provider evidence. Record platform, revision, feature set, policy, provider and actual results. Missing tests remain unverified.

## 20. Implementation order and acceptance

First establish classification and canonical reference contracts; then provider interfaces and structured errors; then authorization adapters and storage implementations; then lifecycle orchestration, recovery, observability and domain integration. Each file contract must state ownership, dependencies, invariants, failure semantics, resource behavior and tests. Do not create new modules merely to mirror this document. A general-purpose credential-provider interface, persistent reference schema, lifecycle transition mapping, redaction API and recovery journal format require approved design decisions before implementation. Existing key management remains authoritative for managed cryptographic keys.

The review dossier MUST identify every secret flow, storage boundary, privilege, retention rule, provider assumption, failure path, test and residual risk. Reviewers must verify evidence against the exact revision. Approval of this contribution document does not certify any implementation. No arbitrary hardcoded operational limits, mandatory cloud vault, hidden telemetry, unauthorized remote control or competing key-management authority may be introduced.
