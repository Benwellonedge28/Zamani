# Package publishing

Status: Proposed normative contribution standard

## 1. Purpose

Publish authorized, verified package releases without ambiguous outcomes.

## 2. Governing authority

Root AGENTS.md, applicable nested instructions and approved Danga designs govern this document. Resolve conflicts before implementation. This document does not authorize new source paths or claim existing functionality.

## 3. Preflight

Validate package metadata, ownership, version policy, licensing, dependency constraints and archive contents. Verify required tests, provenance and signatures. Produce a reviewable publication plan before external mutation.

## 4. Authorization

Require explicit authority for the destination and release identity. Keep signing keys and tokens outside package contents and logs. A dry run must not mutate remote state.

## 5. Commit and recovery

Use provider-supported idempotency or reconcile remote state before retrying uncertain writes. Verify the published digest and identity. Do not silently overwrite immutable releases; handle revocation or yanking through explicit supported operations.

## 6. Safety and resources

First-party implementation MUST use Safe Rust unless an explicitly approved audited exception applies. Fallible operations MUST return structured errors. Operational budgets MUST derive from configuration, capabilities or policy; justified representation and protocol bounds MUST be documented. Cancellation MUST preserve consistent state.

## 7. Integration and implementation order

Before implementation, identify actual owning files, canonical types, imports, consumers, error contracts and compatibility obligations. Establish independent identities and interfaces before dependent services and adapters. Each nontrivial file requires an approved file-level contract and integration tests. Do not modify manifests, source or CI during documentation-only work.

## 8. Acceptance criteria

Tests cover rejected authorization, duplicate versions, secret exclusion, ambiguous network failures and verified publication receipts. Record the inspected commit, exact tests, results and unresolved limitations. Unsupported behavior MUST NOT be represented as success.

---

## 9. Authority and implementation status

This extension is a proposed contribution contract, not approval to implement or publish. Baseline 86953f4af2459c3a3ebc598397e77fa47938c9af: root AGENTS.md section 45, DANGA-MASTER-DESIGN.md sections 6, 9, 10 and 12, and specifications/core/identity/transaction.md revision 0.2 were inspected. The master tree is planned. No registry service or publication API is asserted to exist. The master design's package identity sketch requires reconciliation with the detailed PackageId contract before freezing wire formats. Section 6 above does not independently permit unsafe code: the Danga master design forbids unsafe in Danga-owned Rust targets.

| Planned authority (relative to crates/danga/src) | Responsibility | Forbidden duplication |
|---|---|---|
| core/identity/package.rs | Resolved package identity | Registry authorization |
| core/identity/artifact.rs | Immutable content identity | Authenticity verdict |
| core/identity/transaction.rs | Durable mutation identity | Journal implementation |
| core/validation/canonicalization.rs | Canonical byte framing | Publication schema semantics |
| release/operations/prepare.rs | Release preparation | Registry index writes |
| release/operations/verify.rs | Release evidence aggregation | Compiler verification |
| release/operations/publish.rs | Publication orchestration | Transport implementation |
| release/operations/promote.rs | Channel promotion | Replacing immutable content |
| registry/client/publish.rs | Registry publication request | Local release policy |
| registry/server/authorization.rs | Server-side authorization | Client trust decisions |
| registry/server/index.rs | Index mutation | Artifact generation |
| registry/model/receipt.rs | Receipt contract | Journal durability |
| registry/client/yank.rs | Explicit yank operation | Content destruction |
| provenance/attestation/sign.rs | Attestation signing | Secret persistence |
| provenance/attestation/verify.rs | Attestation verification | Authorization grant |
| security/trust/revocation.rs | Revocation evidence | Silent artifact deletion |
| security/secrets/provider.rs | Scoped secret access | Plaintext manifest fields |
| artifact/operations/verify.rs | Content verification | Release promotion |
| transaction/journal/append.rs | Durable intent and transition recording | Registry authority |
| storage/ports/transaction.rs | Storage transaction contract | Remote atomicity claims |
| network/transport/client.rs | Transport | Publication policy |
| policy/engine/evaluate.rs | Policy evaluation | Effect execution |

Verify each path against the approved tree and actual files before registration. Do not create duplicate modules to satisfy this table.

## 10. Publication request and immutable plan

The application boundary MUST accept a typed request describing destination source, package identity, expected content digest, release channel if applicable, requested effects, configuration revision and evidence references. Resolve destination aliases before authorization. Never infer a public destination from a local package name. An omitted destination is not consent to publish to a default public service. A plan MUST bind the exact archive bytes, canonical metadata, expected index revision where supported, trust policy revision and authorized effect scope. A changed archive, destination, identity or material policy invalidates approval; regenerate and reauthorize the plan. Display intended public visibility and irreversible effects in the preview. Dry-run MUST NOT upload, reserve a remote version, sign with a protected key or mutate remote state. Any remote discovery requires its own authorization; offline dry-run uses local evidence and labels unknowns.

## 11. Preflight and release evidence

Validate manifest schema, canonical source/name/version, dependency lock graph, package contents and declared target requirements. Obtain test and compiler verification evidence from their owning services, bound to the exact source and artifact revisions. Do not treat a successful previous build as evidence for changed sources. Verify licensing and required attestations according to explicit policy; missing evidence is not a pass. Enumerate archive contents from a stable snapshot; reject path traversal, ambiguous entries, unsafe links and secret-bearing files according to approved rules. Record file inclusion decisions without disclosing secret values. If the source changes during packaging, discard the inconsistent snapshot or repeat preflight with fresh authorization where required. Archive format and normalization must be versioned; do not assume a specific compression format. Stage bytes in a private location and verify digest before exposing them to publication.

## 12. Identity, signing and provenance

Use canonical PackageId and ArtifactId rather than names, URLs or display versions as identity. Bind signature and provenance to the destination namespace, immutable content, metadata schema and relevant release intent using approved versioned envelopes. Signatures prove only the claims covered by their verified envelope and trusted key policy; they do not prove package safety. Obtain signing authority through a scoped secret handle; never serialize keys or bearer tokens in plans, receipts, journals, archives or diagnostics. Verify signatures using approved providers and current policy; unsupported algorithms fail closed. Preserve algorithm-qualified digests and canonical byte encoding; standard Rust Hash is not a persistent digest. Distinguish signer identity, publisher authorization and build provenance. Do not silently substitute a different signer or algorithm after denial.

## 13. Transaction lifecycle

Use the master design states prepared, executing, verifying, committed, aborted and recovery-required. Allocate TransactionId before durable prepare using injected entropy. Bind it to canonical intent digest; identical ID and intent resumes or returns the recorded result, different intent yields core.conflict. Do not convert RunId into TransactionId. Record intent durably before external effects; a flush alone does not establish durability. Stage immutable content, authorize server-side namespace mutation, submit the exact intent, then verify authoritative receipt and content identity before local commit. Record remote operation identifiers and expected revision without credentials. If a crash occurs after remote commit but before local commit, reconcile using the original transaction and receipt. Never declare aborted solely because the connection was lost. A cancellation before dispatch may abort safely; cancellation after dispatch requires reconciliation if outcome is uncertain. Do not promise rollback of a public release. A compensating yank is a separate authorized operation.

## 14. Registry protocol and concurrent publication

Negotiate supported schema, content limits, authentication and idempotency capabilities before submission. The server MUST independently validate namespace authority, content digest, metadata and policy; a client approval is not server authorization. Commit immutable version metadata using an atomic conditional mutation where the provider supports it. If two publishers race for the same identity, identical content and equivalent intent may return an existing verified receipt under provider policy; different immutable content MUST fail with integrity conflict. Never use last-writer-wins. A stale lease or fencing token cannot commit. Providers lacking safe conditional mutation or reconciliation MUST NOT be advertised as providing transactional publication; reject operations whose required guarantees cannot be met. A remote receipt must bind destination, package identity, artifact digest and committed outcome; exact wire fields and signature requirements await protocol ratification. Validate receipts independently of transport success codes.

## 15. Offline, federation and revocation

Offline mode MUST perform no network access, including DNS and credential refresh. Local registry publication may proceed only through authorized local providers with equivalent integrity checks. A queued remote intent is not a published release; replay requires current authorization, unchanged intent and revalidated trust. Mirrors preserve origin identity and immutable digest; replication lag is not proof of publication failure. Federation does not automatically confer signing or namespace authority. Report per-destination outcomes for multi-registry publication; do not claim cross-registry atomicity. Yank changes eligibility for future resolution under explicit policy, not content identity. Revocation changes trust evidence; neither operation silently deletes local artifacts. Promotion changes a channel reference, not immutable version bytes. Stale trust evidence must be labeled and evaluated under explicit policy; never fabricate freshness or remotely disable locally trusted artifacts.

## 16. Resources, cancellation and privacy

Admission MUST cover staged bytes, archive expansion, metadata, concurrent transfers, journal growth and provider quotas using checked accounting and configurable budgets. Stream archives and digests; avoid copying whole artifacts merely to retry. Reserve storage before staging and release only after ownership transfers or cleanup is confirmed. Use bounded queues derived from negotiated capacity; no fixed package count, archive size, retry count or worker ceiling as architectural policy. Protocol and representational bounds must be documented separately. Cancellation propagates to child operations; a blocked provider may not be interruptible, and cancellation acknowledgement is not proof of remote rollback. Retry only within caller policy and only after classifying effect uncertainty. Never log credentials, private source paths or private package metadata beyond authorized scope. No mandatory telemetry, AI or central authentication. First-party code forbids unsafe; review dependency safety separately.

## 17. Failure and recovery matrix

| Condition | Required observable result |
|---|---|
| Missing authorization | No dispatch; structured policy denial |
| Invalid manifest or archive | No publication; validation diagnostic |
| Unsupported required schema or algorithm | core.unsupported; no downgrade |
| Digest mismatch | core.integrity; quarantine staged content |
| Transaction ID reused with changed intent | core.conflict; preserve journal |
| Budget denied | core.resource_exhausted; no new effects |
| Entropy or journal write failure | core.io; no dispatch before durable prepare |
| Transport failure before confirmed dispatch | Record evidence; retry only if safe |
| Unknown remote outcome | recovery-required; reconcile original intent |
| Receipt mismatch | Integrity failure; retain evidence; no success |
| Cancellation after remote commit | Reconcile and report committed outcome |
| Partial federation success | Per-destination results; no global success |

Operation-specific codes must be ratified with core error contracts; this table does not invent public enum variants. Preserve original errors and redact provider messages. A local report failure after remote commit must not cause a second publication.

## 18. Independent-file-first implementation gate

First ratify existing foundational identities, digest, version, canonical writer and error contracts. Next establish immutable publication request, receipt and intent schemas with explicit compatibility rules; identify their approved owning paths before writing. Then define storage, registry, trust, signing and cancellation ports and deterministic fake providers. Implement pure validation and plan construction before effectful services. Implement journal durability and reconciliation before enabling remote mutation. Implement registry authorization and conditional index updates before client retry behavior. Integrate release orchestration, then CLI/API adapters and facades. Register modules only when real files and dependency contracts exist. Each file contract must specify imports, exports, invariants, failure behavior, resource ownership, tests and consumers. This is a dependency proposal, not a verified topological ordering of implemented files.

## 19. Mandatory acceptance scenarios

| ID | Fixture and required assertion |
|---|---|
| PUB-01 | Missing destination: no implicit public upload |
| PUB-02 | Destination alias changes: prior authorization invalidated |
| PUB-03 | Dry-run: no mutation or protected signing call |
| PUB-04 | Offline: injected transport records zero calls |
| PUB-05 | Archive traversal: rejected before extraction |
| PUB-06 | Ambiguous duplicate archive path: rejected |
| PUB-07 | Source mutation during packaging: inconsistent snapshot discarded |
| PUB-08 | Secret fixture: absent from archive, receipt and diagnostics |
| PUB-09 | Changed content after approval: no dispatch |
| PUB-10 | Stale test evidence: preflight fails |
| PUB-11 | Missing required attestation: no success |
| PUB-12 | Unsupported digest algorithm: fail closed |
| PUB-13 | Tampered archive: integrity failure |
| PUB-14 | Valid signature but unauthorized namespace: denied |
| PUB-15 | Different registry, same name/version: distinct identity |
| PUB-16 | Duplicate ID with different intent: core.conflict |
| PUB-17 | Crash after prepare: original transaction retained |
| PUB-18 | Crash after remote commit: receipt reconciliation, no duplicate effect |
| PUB-19 | Lost response: recovery-required until verified |
| PUB-20 | Concurrent conflicting versions: no overwrite |
| PUB-21 | Stale fencing token: commit rejected |
| PUB-22 | Forged receipt: no local success |
| PUB-23 | Receipt for wrong destination: rejected |
| PUB-24 | Cancellation before dispatch: no remote effect |
| PUB-25 | Cancellation after dispatch: uncertainty preserved |
| PUB-26 | Budget exhaustion while staging: reservation released safely |
| PUB-27 | Oversized declared length: checked admission before allocation |
| PUB-28 | Partial multi-registry commit: per-destination outcome |
| PUB-29 | Mirror lag: no blind duplicate publication |
| PUB-30 | Yank: immutable bytes preserved |
| PUB-31 | Revocation: trust reevaluated without silent deletion |
| PUB-32 | Promotion: channel changes, artifact identity unchanged |
| PUB-33 | Queued offline intent: not reported published |
| PUB-34 | Provider lacks required atomicity: explicit unsupported result |
| PUB-35 | Journal write failure: no external effect |
| PUB-36 | Report failure after commit: recorded receipt returned on recovery |

Use deterministic injected providers, clocks, entropy and failure points. Assert exact durable state, effect counts, resource balances and stable errors, not merely absence of panic. Exercise debug and release builds once the crate exists. Add property tests for canonical encoding and transaction replay, fuzz untrusted receipt and archive decoders, and run concurrent integration tests against authorized disposable registries. Never publish real packages as an incidental test effect.

## 20. Completion evidence and unresolved decisions

Record baseline commit, approved schemas, dependency graph, exact files, test commands and actual outcomes, provider capability matrix, security review, crash recovery evidence and known limitations. Required unresolved decisions include namespace and release channel grammar, publication receipt schema, signature envelope, provider idempotency and durability guarantees, archive format, trust freshness and operation-specific errors. Do not mark implementation ready until these contracts are ratified. No source, manifest, CI or registry changes are authorized by this documentation revision. No executable tests were performed in preparing it. POCO-REAF requires preserving verified materials and provenance, not promising perpetual availability of any registry.
