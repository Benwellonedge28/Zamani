# Registry integration

Status: Proposed normative contribution standard

## 1. Purpose

Provide interchangeable, authenticated package discovery and retrieval.

## 2. Governing authority

Root AGENTS.md, applicable nested instructions and approved Danga designs govern this document. Resolve conflicts before implementation. This document does not authorize new source paths or claim existing functionality.

## 3. Provider contract

Define capabilities for discovery, metadata, retrieval and publication independently. A read-only provider must not pretend to support writes. Registry identity and trust policy must be explicit.

## 4. Trust

Validate transport authentication, package digests and signatures according to approved policy. Protect against dependency confusion, replay, path traversal and archive expansion. Do not expose credentials in diagnostics or cache keys.

## 5. Offline and recovery

Use verified local metadata and content when offline. Distinguish unavailable, stale, unauthorized and invalid responses. Retry only eligible operations within configured budgets; respect cancellation and provider rate limits.

## 6. Safety and resources

First-party implementation MUST use Safe Rust unless an explicitly approved audited exception applies. Fallible operations MUST return structured errors. Operational budgets MUST derive from configuration, capabilities or policy; justified representation and protocol bounds MUST be documented. Cancellation MUST preserve consistent state.

## 7. Integration and implementation order

Before implementation, identify actual owning files, canonical types, imports, consumers, error contracts and compatibility obligations. Establish independent identities and interfaces before dependent services and adapters. Each nontrivial file requires an approved file-level contract and integration tests. Do not modify manifests, source or CI during documentation-only work.

## 8. Acceptance criteria

Adapter conformance tests cover corrupted content, unauthorized requests, offline cache misses and unsupported capabilities. Record the inspected commit, exact tests, results and unresolved limitations. Unsupported behavior MUST NOT be represented as success.

## 9. Authority, scope and integration boundaries

Repository baseline: `86953f4af2459c3a3ebc598397e77fa47938c9af`. Root AGENTS section 45 and master design sections 6, 9, 10 and 12 govern this extension. The following paths are planned under `crates/danga/src/`, not verified implementations. The detailed namespace specification was absent at the inspected path. Ratify missing contracts before implementation.

| Planned owner | Exclusive responsibility | Required integration |
|---|---|---|
| core/identity/package.rs | Resolved package identity | Source digest, canonical name, Version |
| core/identity/artifact.rs | Immutable content identity | Algorithm-qualified Digest |
| registry/model/namespace.rs | Namespace descriptors and naming scope | Source identity and delegation evidence |
| registry/model/index.rs | Index representation and revision | Verified metadata snapshot |
| registry/model/metadata.rs | Registry package metadata | PackageId, artifact digest, dependency declarations |
| registry/model/receipt.rs | Registry operation evidence | Transaction and committed revision |
| registry/client/discover.rs | Discovery requests | Explicit source and network authorization |
| registry/client/fetch.rs | Metadata and content retrieval | Verified staging and resource admission |
| registry/client/publish.rs | Publication request coordination | Authorized transaction and receipt |
| registry/client/yank.rs | Yank requests | Namespace permission and revision precondition |
| registry/server/service.rs | Registry service composition | Policy, storage and protocol ports |
| registry/server/authorization.rs | Registry-specific authorization integration | Canonical policy decisions |
| registry/server/index.rs | Index mutation and consistency | Atomic storage transaction |
| registry/federation/mirror.rs | Mirror mapping | Original source identity |
| registry/federation/replication.rs | Replication progress | Verified revision and checkpoint |
| registry/federation/conflict.rs | Divergence reporting | Preserve conflicting evidence |
| registry/federation/trust.rs | Federation trust integration | security/trust authority |
| network/transport | Authenticated transport | No package semantics |
| network/offline | Network prohibition and synchronization | Explicit invocation mode |
| security/trust | Roots, delegation, revocation, freshness | Injected trust evidence |
| security/crypto | Digest and signature verification | Approved algorithms |
| storage/ports | Durable blob and metadata operations | Atomicity and fencing |
| resolver | Dependency solution | Immutable verified candidate universe |
| transaction | Journal and recovery | Durable intent and receipt reconciliation |

No registry adapter may implement a second resolver, cryptographic algorithm, secret store or package identity system. Registry server and client must not depend on one another's concrete implementations. Shared protocol schemas belong to protocol/registry; domain records must not depend on transport framing.

## 10. Identity and namespace contracts

The detailed PackageId proposal uses source Digest, name and Version; artifact digest is separate. The master design's broader identity sketch requires reconciliation through an approved decision. Until then do not create an alternate PackageId. Source aliases resolve before identity construction; credentials are excluded from source descriptors. Names are validated by the source naming policy and the canonical constructor rejects empty names, Unicode controls, slash and backslash. Preserve exact UTF-8 unless the source explicitly defines normalization. A namespace cannot be encoded by silently inserting forbidden separators into the package name. Namespace-to-source binding and qualified-name grammar require ratification.

A registry endpoint is a locator, not necessarily the source identity. Moving a server, adding a mirror or rotating a credential must not silently change the identity of existing locked packages. Conversely, identical names at unrelated registries must not alias. Bind mirror equivalence to explicit verified source mappings, not URL similarity. A namespace delegation must identify the principal, scope, allowed operations, validity conditions and trust chain. Registration, ownership, delegation, authentication and authorization are separate facts.

## 11. Discovery and metadata lifecycle

Discovery consumes an explicit source selection, operation context, capability requirements, trust policy and budget. It returns a snapshot reference and evidence or a structured failure. It must not fetch from an unconfigured public fallback. A read-only source advertises no publication capability. Unsupported required protocol versions fail before effects. A capability advertisement is not permission or availability.

For each metadata page validate framing and size before allocation; verify source binding, schema, signature and freshness according to policy; validate every package identity and artifact reference; stage records; publish a coherent snapshot only after the required completeness and integrity checks. Pagination must bind cursors to a revision or report inconsistency. Never mix pages from incompatible revisions into a purported complete snapshot. Stable ordering is by canonical identity, not response arrival order. A partial page set may support explicitly partial discovery but cannot establish exhaustive absence. Resolver consumes a fixed snapshot, not a mutable live index during search.

## 12. Retrieval and immutable content

Resolve a requested PackageId against the selected snapshot, obtain its expected artifact digest, negotiate an authorized retrieval path, reserve resources, stream bytes into isolated staging and compute the approved digest. Verify the exact expected content identity before durable publication. Validate archive structure separately from byte integrity: reject traversal, escaping links, ambiguous paths, special files and resource amplification outside policy. Installation is a distinct authorized operation. A digest match is not a signature, a signature is not safety, and successful retrieval is not installation.

Use content-addressed storage with atomic commit where supported. Existing content may be reused only under explicit integrity and trust policy. If the same immutable package identity binds different content, report core.integrity, retain evidence and preserve the previous committed mapping; never select the newest response by default. Partial downloads remain staged, not visible as verified packages. Resume only with validated offset, expected digest and source revision; verify the complete final bytes.

## 13. Trust and freshness

Trust roots are user or organization controlled. Transport authentication protects the channel but does not establish package provenance. Verify signed metadata against authorized keys and namespace scope; reject revoked or unauthorized delegations under the applicable policy. Trust decisions bind evidence revision, policy revision and evaluation context. Freshness requires an explicit time or revision authority; missing clock or revocation evidence must be represented as unknown, not current. No universal fixed expiry, retry count or key lifetime is introduced here. Policy defines acceptable freshness and algorithm requirements. Rotation must preserve historical verification evidence without granting new keys retrospective authority by default.

Distinguish yank (candidate eligibility), revocation (trust decision), deletion (storage operation) and local retention. None implies automatic destruction of locally held artifacts. Offline use of previously verified artifacts remains subject to local policy; no remote kill switch or mandatory online authorization. Report stale evidence honestly and fail closed when the policy requires current evidence.

## 14. Federation and replication

Federation peers are independently administered. An authenticated peer is not automatically trusted to publish for another namespace. Mirror content retains original PackageId and artifact digest; locally added metadata has separate provenance. Replication negotiates schema and source scope, validates checkpoint lineage, streams changes into staging, verifies signatures and immutable bindings, and commits a coherent revision with a durable checkpoint. Replayed changes are idempotent only when their identity and payload agree. Missing predecessors require reconciliation or an authorized snapshot refresh. Conflicting histories must remain distinguishable; do not silently merge or overwrite immutable bindings. No consensus algorithm or global ordering guarantee is implied by the master design. Define conflict resolution authority and consistency model in a ratified protocol before implementation.

## 15. Publication, yank and authorization

Publication stages immutable bytes and metadata, validates source and namespace authority, checks expected index revision, verifies content and required provenance, journals intent, commits the mapping atomically and returns a receipt tied to the committed revision. A retry with the same idempotency key and identical request may return the existing receipt; a changed payload under that key is a conflict. An ambiguous timeout requires receipt reconciliation before retry. A stale lease or fencing token cannot commit. Yank updates eligibility metadata without rewriting package content. Unyank, deletion, namespace transfer and key rotation require their own explicit authority and compatibility contracts. Never grant publish permission because fetch permission exists. Audit evidence must exclude secrets and unnecessary personal data.

## 16. Offline operation and sovereignty

Offline mode prohibits network effects including discovery, DNS, background refresh and implicit credential validation. Locked mode preserves the exact resolved graph; frozen combines both. A local verified snapshot and content store can satisfy requests without a remote registry. Missing content, incomplete metadata, stale evidence and policy denial are different outcomes. A queued operation is not a completed publication; synchronization requires explicit authorization when connectivity returns. Preserve local artifacts and user trust roots independently of remote service availability. Export and import of registry snapshots must use versioned formats and verify integrity before activation. No mandatory telemetry, central account, AI provider or external registry is permitted.

## 17. Resources, concurrency and failures

Use Safe Rust and explicit operation context. Account cumulative metadata bytes, expanded bytes, entry counts, open handles, concurrent requests, staging storage and verification work. Limits come from policy, negotiated capabilities or resource admission, not arbitrary constants. Use checked arithmetic and fallible reservation where available. Stream large indices and artifacts; do not allocate an entire registry or archive based on an untrusted length. Cancellation stops admission and propagates to active operations; a cancellation request is not proof that remote effects stopped. Preserve durable committed state and reconcile uncertain operations. Backoff and retries require explicit budgets and injected time; respect provider constraints. Avoid holding local locks across remote waits; use revision preconditions and fencing for publication.

| Condition | Required outcome |
|---|---|
| Invalid identity or malformed schema | Reject before publication; core.invalid_input where applicable |
| Unsupported required algorithm or protocol | core.unsupported; no downgrade |
| Immutable content mismatch | core.integrity; quarantine staged content |
| Budget exhausted | core.resource_exhausted; no fabricated absence |
| Sink failure | core.io; discard incomplete encoding |
| Authorization denied | No effect; structured policy diagnostic |
| Snapshot changed during pagination | Restart only within authorized budget or report incomplete |
| Timeout after possible commit | Recovery-required; reconcile receipt |
| Stale trust evidence | Report freshness and apply explicit policy |

Operation-specific error codes beyond approved core contracts require ratification. Never expose credentials in error messages, URLs, fingerprints or logs.

## 18. Independent-file-first implementation sequence

First ratify canonical identity, Digest, Version, errors, canonical writer, resource and context contracts. Then specify namespace, index, metadata and receipt records independently, including schemas, invariants and compatibility. Establish storage, trust, crypto, policy and transport ports before concrete adapters. Specify protocol envelopes and registry requests/responses against these records. Implement pure validation and snapshot comparison before discovery or retrieval. Integrate local storage and offline guard first; then client retrieval, server index transaction, publication and yank. Federation mirror mapping, replication and conflict handling follow verified single-source behavior. Compose facades only when children exist. This is a proposed dependency order, not authorization to create files or change Cargo manifests. Every leaf requires exact imports, public interfaces, consumers, failure behavior, resource accounting, compatibility and tests; inspect nested instructions and dependency graph before implementation.

## 19. Mandatory verification scenarios

Each row requires a named test with deterministic fixtures, expected state and diagnostic; integration tests use injected providers and fault injection rather than mandatory live services.

| Scenario | Required observation |
|---|---|
| Same name/version at two sources | Distinct PackageIds |
| Two aliases for verified same source | Same canonical identity |
| Unverified mirror mapping | Rejected |
| Endpoint changes | No silent identity change |
| Namespace delegation outside scope | Denied |
| Read-only provider publish | Unsupported before effects |
| Invalid signature | No verified snapshot |
| Revoked signing key | Policy rejects required trust |
| Unknown freshness | Explicit unknown evidence |
| Unsupported required schema | No fallback |
| Mixed pagination revisions | No complete snapshot |
| Missing page | Incomplete, not absent |
| Shuffled page arrival | Same canonical ordering |
| Corrupted artifact | No verified publication |
| Same identity different bytes | Integrity conflict |
| Archive traversal | No escaped write |
| Escaping symlink | Rejected |
| Expansion budget exhausted | Staging stopped |
| Huge declared length | Admission before allocation |
| Cancel mid-download | No committed partial object |
| Resume with changed source revision | Reject or authorized restart |
| Offline cache hit | No network calls |
| Offline cache miss | Explicit unavailable result |
| Frozen graph mismatch | No graph mutation |
| Queued publication | Not reported committed |
| Fetch permission only | Publish denied |
| Identical idempotent retry | Existing receipt |
| Changed retry payload | Conflict |
| Lost commit response | Receipt reconciliation |
| Stale fencing token | No commit |
| Crash before commit | Previous index remains valid |
| Crash after commit | Recover durable receipt |
| Yank | Content remains immutable |
| Replication replay | No duplicate effect |
| Missing replication predecessor | No false convergence |
| Conflicting peer histories | Evidence preserved |
| Secret-bearing diagnostic | Redacted |
| Unsupported isolation or policy | Fail closed |
| Local export/import round trip | Verified identity preserved |
| Concurrent index writers | Revision conflict or serialized commit |

## 20. Acceptance and evidence

Review root AGENTS, nested instructions, master design and all applicable file specifications at a pinned commit. Record exact schema revisions, source and trust fixtures, dependency graph, test commands, debug/release results, fault-injection boundaries, resource measurements and unresolved decisions. Verify no reverse dependency from core to registry, no implicit network in offline mode, no unauthorized effect and no incomplete artifact reported as success. Require evidence of atomicity and recovery for each storage backend; an in-memory test alone cannot prove durable filesystem or remote behavior. Confirm compatibility and migration of persistent metadata. Namespace grammar, source descriptor encoding, federation consistency, signature envelopes, freshness policy and receipt schemas remain ratification prerequisites. This documentation revision does not claim source implementation, executable tests or production readiness.
