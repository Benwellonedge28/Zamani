# Build and package caching

Status: Proposed normative contribution standard

## 1. Purpose

Reuse verified content without weakening correctness or isolation.

## 2. Governing authority

Root AGENTS.md, applicable nested instructions and approved Danga designs govern this document. Resolve conflicts before implementation. This document does not authorize new source paths or claim existing functionality.

## 3. Keys

Derive cache keys from canonical inputs, relevant environment, toolchain, target, configuration and dependency digests. Version key schemas and separate namespaces where trust or semantics differ.

## 4. Integrity

Verify content before reuse. Stage writes and commit complete entries only. Detect corruption and concurrent publication; quarantine invalid entries rather than treating them as hits.

## 5. Lifecycle

Use configurable retention and storage budgets, safe eviction and active-use protection. Remote caches require explicit authorization and trust policy. Secrets and private inputs must not leak through shared metadata or artifacts.

## 6. Safety and resources

First-party implementation MUST use Safe Rust unless an explicitly approved audited exception applies. Fallible operations MUST return structured errors. Operational budgets MUST derive from configuration, capabilities or policy; justified representation and protocol bounds MUST be documented. Cancellation MUST preserve consistent state.

## 7. Integration and implementation order

Before implementation, identify actual owning files, canonical types, imports, consumers, error contracts and compatibility obligations. Establish independent identities and interfaces before dependent services and adapters. Each nontrivial file requires an approved file-level contract and integration tests. Do not modify manifests, source or CI during documentation-only work.

## 8. Acceptance criteria

Tests demonstrate misses after semantic input changes, corruption detection, concurrent writes and safe eviction of inactive entries. Record the inspected commit, exact tests, results and unresolved limitations. Unsupported behavior MUST NOT be represented as success.

## 9. Repository evidence and authority register

Inspected baseline: `86953f4af2459c3a3ebc598397e77fa47938c9af`. Root AGENTS.md section 46 requires complete cache keys, integrity, reproducible dependencies, isolation and resource-aware execution. DANGA-MASTER-DESIGN.md sections 7–9 and its planned tree establish the boundaries below. The detailed core/model/digest.md and core/validation/canonicalization.md revision 0.2 proposals refine the foundational contracts. These are design evidence, not evidence of working implementations. All source paths below are relative to the proposed `crates/danga/src/` tree; registration and signatures require approved file contracts.

| Authority | Responsibility | Forbidden competing responsibility |
|---|---|---|
| core/model/digest.rs | Algorithm-qualified digest value | Hash computation or trust decisions |
| core/validation/canonicalization.rs | Canonical byte writer | Cache schema or persistence |
| core/identity/artifact.rs | Immutable content identity | Build equivalence |
| cache/keys/canonical.rs | Cache-specific canonical schema | Alternate generic writer |
| cache/keys/fingerprint.rs | Semantic input fingerprint | Compiler dependency inference |
| cache/keys/dependency.rs | Dependency evidence projection | Resolver or semantic analyzer |
| cache/store/lookup.rs | Candidate lookup and reuse gate | Granting trust |
| cache/store/insert.rs | Verified entry publication coordination | Independent blob database |
| cache/store/quarantine.rs | Isolation of suspect entries | Silent deletion of evidence |
| cache/maintenance/lease.rs | Active-use protection coordination | Competing storage lock authority |
| cache/maintenance/eviction.rs | Policy-driven candidate selection | Unconditional deletion |
| cache/maintenance/gc.rs | Reachability and reclamation coordination | Removal of live references |
| cache/granularity/artifact.rs | Whole-artifact reuse contract | Artifact identity redefinition |
| cache/granularity/unit.rs | Compilation-unit reuse contract | Compiler semantic analysis |
| cache/granularity/function.rs | Compiler-certified function reuse | Source-text equivalence guessing |
| artifact/operations/verify.rs | Artifact verification | Cache hit policy |
| storage/ports/blob.rs | Blob storage contract | Build key generation |
| storage/ports/transaction.rs | Atomic metadata publication contract | Cache policy |
| storage/ports/lock.rs | Storage coordination primitives | Resource admission |
| compiler/ports/adapter.rs | Authoritative compiler interface | Cache storage |
| build/execution/invalidation.rs | Build invalidation coordination | Independent compiler semantics |
| security/crypto/verification.rs | Approved verification provider | Cache key policy |
| policy/engine/evaluate.rs | Authorization and policy decisions | Physical enforcement |
| resource/management/reserve.rs | Resource admission | Semantic equivalence |
| provenance/model/statement.rs | Evidence representation | Implicit trust grant |

## 10. Identity and canonical encoding

A build fingerprint identifies declared semantic inputs under a specific schema. An ArtifactId identifies immutable bytes, not the computation that produced them. A cache entry binds a fingerprint to a verified output set and provenance. A run ID identifies an attempt and MUST NOT be included merely to make a key unique. A storage locator is not an identity. A digest is not a signature or proof of equivalence.

Use the proposed canonical Digest contract: algorithm token matches `[a-z][a-z0-9-]*`, bytes nonempty; textual form uses lowercase even-length hexadecimal. Unknown algorithms can be represented but cannot establish verification. Provider-specific length and policy checks occur at use. Ordinary equality is not a substitute for security-sensitive verification. Use the approved cryptographic provider, not std Hash or a locally invented hash.

CanonicalWriter v1 emits a 16-byte big-endian domain length, exact domain bytes and nonzero 4-byte big-endian schema version. Byte fields use a 16-byte big-endian length followed by payload; unsigned quantities use exactly 16 bytes. Composite schema defines field order, counts, tags and map ordering. Reject duplicate semantic or encoded keys. Do not sort ordered compiler flags. No native layout, locale, implicit Unicode normalization or enum discriminants. Schema-specific cache domain and field register must be ratified before implementation; do not invent a competing generic encoding.

The writer is poisoned after a failed write; finish must reject poisoned state and flush before returning the sink. Flush does not establish durable commit. Cancellation, failed write or budget denial invalidates unfinished key material. Discard staged bytes or incomplete hash; never resume by repeating a partially written field. Decoder checks lengths before allocation, rejects trailing bytes in standalone records and rejects unsupported required versions.

## 11. Fingerprint completeness and dependency evidence

The schema MUST bind the following inputs where they influence output, with explicit presence tags and canonical ordering:

| Input class | Required evidence |
|---|---|
| Source | Immutable content snapshot, logical path mapping, generated inputs |
| Dependencies | Resolved identities, exact content digests, features and relevant edges |
| Toolchain | Compiler and tool identities, versions, executable or distribution digests |
| Target | Architecture, ABI, runtime mode, capabilities and target descriptor revision |
| Invocation | Ordered arguments, optimization and language settings, declared task parameters |
| Environment | Relevant variables, locale, time/entropy policy, working-directory mapping |
| Policy | Semantically relevant restrictions, isolation contract and trust partition |
| Compiler analysis | Dependency evidence, granularity, analysis revision and invalidation rules |
| Output contract | Expected output roles, schema and verification requirements |

A field may be omitted only with documented evidence that it cannot affect output or reuse eligibility. Unknown inputs are not empty inputs. If undeclared reads, nondeterministic inputs or unavailable dependency evidence cannot be controlled, mark the task ineligible for deterministic reuse. Never add plaintext secrets to keys; even hashing low-entropy secrets can disclose them. Secret-dependent outputs require an approved private partition and explicit policy, or no caching. Paths must use approved logical mapping; do not normalize away distinctions affecting compiler behavior. File modification time alone is not content identity. Snapshot and verify inputs against concurrent mutation; do not hash one version and compile another.

## 12. Granularity and invalidation

Whole-artifact reuse requires all output roles and their verification evidence to match the current request. Compilation-unit reuse additionally requires authoritative dependencies including imported interfaces, generated files and toolchain options. Function-level reuse requires compiler-issued stable semantic identity, dependency closure, relevant type/layout/effect information, linkage and specialization context, target assumptions and invalidation contract. Function name or source text alone is insufficient. Cross-function optimization, inlining, generic instantiation and changed ABI may invalidate otherwise unchanged bodies. If evidence is absent, use a verified coarser granularity or rebuild; never fabricate function-level support.

Maintain reverse dependency edges or an equivalent index. On changed input, traverse affected dependents using visited state, checked resource accounting and cancellation. For a reachable subgraph with V vertices and E edges, target O(V+E) traversal excluding storage and semantic analysis. Cycles in invalidation metadata must terminate traversal; invalid build dependency cycles are rejected by the build graph authority. Invalidation removes eligibility for reuse, not necessarily immutable content. Preserve unrelated entries. A compiler revision that changes analysis semantics must invalidate affected evidence or supply an approved migration. Partial invalidation must not leave stale entries eligible: use a revision-bound index or transactionally publish the complete new eligibility state.

## 13. Lookup and reuse protocol

1. Validate request, schema and cache scope; enforce offline and authorization policies before contacting any provider.
2. Obtain immutable input evidence and compute fingerprint using the approved schema and provider.
3. Acquire a candidate metadata snapshot and active-use protection; verify the entry still matches the observed revision.
4. Validate key, output roles, artifact identities, provenance, target compatibility, policy and trust freshness. Verify bytes before exposing them to consumers.
5. If any mandatory evidence is absent, incompatible or indeterminate, reject reuse. Quarantine integrity failures and report the cause without exposing private data.
6. Return verified outputs with lease or equivalent lifetime protection; release protection after consumption or transfer under an explicit ownership contract.

A miss means no eligible entry was found within the completed lookup scope. Denial, cancellation, corrupt metadata, unsupported schema and provider failure are distinct outcomes. Rebuilding after a failed lookup is allowed only under explicit policy and available resources; report the original failure. A remote cache timeout is not proof of absence. Do not execute a cached artifact solely because the lookup succeeded.

## 14. Insertion, atomicity and concurrent publication

Reserve resources before staging. Validate output manifest and expected roles, stream content through approved digest verification, then stage immutable blobs. Verify provenance and authorization before publishing metadata. Use storage transaction or compare-and-swap to bind the complete output set to its fingerprint. No reader may observe a partially published entry. A failed metadata commit may leave unreachable staged blobs, but never a successful cache entry; journal and reclaim them safely.

Concurrent writers producing the same verified output set may converge on an existing entry after checking its evidence. Different outputs for the same deterministic fingerprint require conflict diagnosis; never overwrite silently. Preserve evidence of nondeterminism, missing inputs or compromise. A nondeterministic workload may store artifacts by content identity without claiming deterministic reuse. If an external commit response is lost, reconcile durable state using the transaction identity before retry. Stale fencing tokens cannot publish. Cancellation before commit aborts staged publication; after commit report committed state rather than falsely claiming rollback.

## 15. Local, shared and remote cache boundaries

Local cache operation must not require network, AI, telemetry or remote authorization for locally trusted content. Shared caches require explicit trust scope, access controls and provenance policy. Remote lookup, upload, synchronization and metadata disclosure are separate authorized effects. Offline mode prevents network calls including discovery, credential refresh and fallback. A private miss must not trigger public lookup unless explicitly authorized. Cache endpoint identity, transport authentication, artifact integrity and producer authorization are distinct checks. A valid signature from an untrusted producer is insufficient. Reject replayed or stale metadata according to configured policy; report freshness uncertainty offline rather than fabricating current verification.

Remote cache adapters implement storage and protocol ports; cache domain services must not import concrete HTTP clients or credentials. No automatic export of source paths, private package names, build logs or secrets. Cache partitioning must prevent cross-tenant access and unauthorized inference through metadata, hit status or timing where the threat model requires it. Do not promise perfect side-channel elimination without evidence. Revocation affects future eligibility according to policy, not remote deletion of locally owned content.

## 16. Resource accounting, leases and reclamation

Use configured storage, memory, bandwidth, concurrency and work budgets; no arbitrary fixed entry count, dependency depth or file-size ceiling. Distinguish physical capacity, policy quota, reservation and actual usage. Checked aggregate arithmetic must account for staged and committed bytes, metadata, indexes and concurrent transfers. Deduplicated blobs count physical storage once but logical tenant accounting follows explicit policy. Stream verification and use fallible reservation where supported. Resource denial must preserve previously valid entries.

Lease acquisition must precede exposure to consumers. Eviction selects candidates using configured policy and must not delete protected objects. Lease expiry alone does not prove an external consumer stopped; require the storage authority's fencing and ownership contract. Garbage collection identifies roots including committed entries, active leases, transactions, retained archives and other authorized references. Traverse reachable objects against a consistent snapshot, recheck protection at deletion or use an equivalent transactional barrier. Do not reclaim shared blobs when one entry is removed. Interrupted collection must be resumable or safely restartable; preserve journal evidence. Report reclaimed bytes only after confirmed removal. Retention policy is not permission to delete user-owned project artifacts. No implicit destructive cleanup of quarantined evidence.

## 17. Failure, diagnostics and recovery contracts

Use canonical DangaResult and reviewed error codes; operation-specific codes must be ratified. Preserve underlying causes through structured, redacted diagnostics. Existing foundational codes include core.invalid_input, core.unsupported, core.integrity, core.io, core.overflow, core.resource_exhausted, core.cancelled and core.conflict. Do not invent a parallel error hierarchy.

| Condition | Required behavior |
|---|---|
| Unknown required key schema | Reject reuse; explicit migration only |
| Unknown digest algorithm | Reject verification; preserve representable metadata if permitted |
| Digest mismatch | Quarantine, report integrity failure, no output exposure |
| Budget exhausted | Resource failure, no partial publication |
| Input snapshot changed | Reject stale plan and obtain authorized new snapshot |
| Lost remote response | Reconcile, no blind repeat of uncertain mutation |
| Concurrent conflicting output | Preserve conflict evidence, no last-writer-wins |
| Missing compiler dependency contract | Coarser verified reuse or rebuild |
| Policy denial | No provider effect or unauthorized fallback |
| Interrupted GC | Preserve live roots and recover journal |

Recovery must distinguish committed, aborted and recovery-required state. Logs record schema, scoped fingerprint, artifact references, decision and evidence revisions, not secrets. Metrics distinguish verified hits, misses, rejected candidates, errors and avoided work; do not report unverified candidates as hits. No mandatory telemetry. Use injected clocks and deterministic test providers where time is needed. A blocked synchronous sink or remote call may not be immediately interruptible; report cancellation request separately from confirmed termination.

## 18. Independent-file-first implementation and integration

The following order is a proposed dependency sequence, not authorization to create files or alter public signatures. Confirm nested AGENTS.md and approved file specifications first. Implement and verify foundational Digest, ArtifactId, canonical writer, errors and resource units before cache schemas. Ratify storage, policy, compiler evidence and provenance ports before dependent services. Then implement cache/keys/canonical.rs, dependency.rs and fingerprint.rs according to their actual dependency graph. Implement granularity contracts independently of storage adapters. Implement lookup, insert and quarantine against injected ports; implement lease, eviction and GC against the canonical storage coordination contracts. Compose parent mod.rs only after children exist. Integrate build invalidation and compiler adapters after their contracts pass. Remote adapters follow local correctness and security gates.

Every file contract MUST identify owning path, public API, canonical imports, consumers, input/output invariants, resource admission, cancellation, error mapping, concurrency, encoding compatibility, security and named tests. No placeholder modules, dummy digests, fabricated cache hits or unsafe code in Danga-owned targets. Do not add a cache dependency to the compiler core. No fixed line count requirement. Changes to root workspace or existing zamani-pkg integration require separate authorization. Verify the actual dependency graph before selecting a batch.

## 19. Mandatory verification scenarios

| ID | Scenario | Required observation |
|---|---|---|
| C01 | Equivalent map insertion orders | Identical canonical key bytes |
| C02 | Ordered flags reversed | Different key when order is semantic |
| C03 | Ambiguous concatenation pairs | Distinct length-delimited encoding |
| C04 | Empty versus absent optional field | Distinct schema representation |
| C05 | Unknown required schema | Reuse rejected |
| C06 | Partial writer failure | Poisoned writer; no key publication |
| C07 | Flush failure | No successful key result |
| C08 | Same digest bytes, different algorithm | Distinct identity |
| C09 | Unknown digest provider | No verified hit |
| C10 | Incorrect provider digest length | Rejected before verification |
| C11 | Source content changes | Affected key changes |
| C12 | Dependency content changes | Affected closure invalidated |
| C13 | Compiler identity changes | No stale reuse |
| C14 | Target ABI changes | Incompatible candidate rejected |
| C15 | Relevant environment changes | Key or eligibility changes |
| C16 | Run ID changes alone | Build fingerprint unchanged |
| C17 | Input changes after hashing | Snapshot mismatch detected |
| C18 | Missing function dependency evidence | No function-level hit |
| C19 | Inlined dependency changes | Dependent function invalidated |
| C20 | Unrelated graph branch changes | Unaffected eligible entries retained |
| C21 | Cyclic invalidation metadata | Traversal terminates safely |
| C22 | Cancelled invalidation | No stale eligibility publication |
| C23 | Corrupt blob | Quarantine; no exposure |
| C24 | Missing output role | No complete hit |
| C25 | Untrusted producer signature | No authorized reuse |
| C26 | Stale trust evidence | Policy-specific rejection or qualified decision |
| C27 | Offline remote lookup | Zero network effects |
| C28 | Private scope miss | No unauthorized public fallback |
| C29 | Secret-bearing environment | No plaintext in keys or logs |
| C30 | Concurrent identical insertions | One consistent verified binding |
| C31 | Concurrent different outputs | Conflict preserved |
| C32 | Crash before metadata commit | No visible partial entry |
| C33 | Lost commit receipt | Reconciliation before retry |
| C34 | Stale fencing token | Publication denied |
| C35 | Active lease during eviction | Protected blob retained |
| C36 | Shared blob referenced twice | Removing one entry retains blob |
| C37 | New root during GC | Live object retained |
| C38 | Cancelled GC | Consistent recoverable state |
| C39 | Aggregate resource overflow | Structured overflow, no truncation |
| C40 | Admission denial during staging | Existing entries unchanged |
| C41 | Remote timeout | Not reported as confirmed miss |
| C42 | Nondeterministic output | No false deterministic equivalence |

Use golden byte vectors, property tests for canonical ordering, injected storage faults at every publication boundary, deterministic concurrency interleavings, and provider mocks that assert absence of unauthorized effects. Exercise debug and release, supported feature/platform matrices and large sparse dependency graphs under explicit budgets. Benchmark lookup and invalidation separately from hashing and remote transfer; report workload, input sizes, cache state, uncertainty and peak resources. No fabricated measurements.

## 20. Acceptance and unresolved design gates

Acceptance requires traceability from every applicable scenario to executed tests, approved schemas, verified dependency direction, Safe Rust, no unapproved external effects, compatibility assessment and evidence of crash-safe publication and reclamation. A document review is not executable verification. Record inspected commit, test commands, actual results and limitations. The cache key domain, precise field register, compiler dependency evidence protocol, lease fencing semantics, storage durability guarantees, trust partition and nondeterministic reuse policy require ratification. No source implementation, compiler integration or executable tests were verified by this revision. Preserve POCO-REAF through versioned evidence and explicit migration, not promises of perpetual binary compatibility.
