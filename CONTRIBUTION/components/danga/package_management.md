# Package management

Status: Proposed normative contribution standard

## 1. Purpose

Define trustworthy package identity and lifecycle operations.

## 2. Governing authority

Root AGENTS.md, applicable nested instructions and approved Danga designs govern this document. Resolve conflicts before implementation. This document does not authorize new source paths or claim existing functionality.

## 3. Manifest semantics

Use the authoritative manifest schema and distinguish absent fields from explicit values. Preserve supported extension fields; reject unsupported mandatory semantics. Validate names, versions, sources, features and target conditions before resolution.

## 4. Identity

Package identity must include the source identity where required to prevent registry confusion. Distinguish package identity, resolved version and content digest. Do not use a display name as a unique key.

## 5. Transactions

Plan additions, removals and updates before mutation. Detect concurrent manifest changes, use recoverable writes and avoid leaving manifest and lock state inconsistent. Workspace membership and path dependencies must respect authorized roots.

## 6. Safety and resources

First-party implementation MUST use Safe Rust unless an explicitly approved audited exception applies. Fallible operations MUST return structured errors. Operational budgets MUST derive from configuration, capabilities or policy; justified representation and protocol bounds MUST be documented. Cancellation MUST preserve consistent state.

## 7. Integration and implementation order

Before implementation, identify actual owning files, canonical types, imports, consumers, error contracts and compatibility obligations. Establish independent identities and interfaces before dependent services and adapters. Each nontrivial file requires an approved file-level contract and integration tests. Do not modify manifests, source or CI during documentation-only work.

## 8. Acceptance criteria

Tests cover malformed manifests, conflicting identities, interrupted writes, offline operation and unchanged state after rejected plans. Record the inspected commit, exact tests, results and unresolved limitations. Unsupported behavior MUST NOT be represented as success.

## 9. Repository baseline and authority reconciliation

Reviewed baseline: `86953f4af2459c3a3ebc598397e77fa47938c9af`. Root AGENTS.md sections 45–46, master design sections 1–9 and complete revision 0.2 specifications for core identity/package.md and identity/artifact.md inform this extension. All source paths below are planned contracts, not verified implementations. The master design's broader package identity sketch conflicts with the detailed identity tuple; obtain approval for reconciliation before freezing public interfaces. Do not add namespace or artifact digest fields independently to PackageId. The source descriptor must bind the trust namespace without credentials. The detailed specifications are proposals, not evidence of ratification.

## 10. Ownership and dependency boundaries

| Planned authority | Mandatory responsibility |
|---|---|
| core/identity/package.rs | Resolved source/name/version identity |
| core/identity/artifact.rs | Immutable byte content identity |
| core/model/version.rs | Version representation and comparison |
| core/model/digest.rs | Algorithm-qualified digest value |
| core/validation/canonicalization.rs | Canonical writer |
| manifest/model/package.rs | Package declaration |
| manifest/model/dependency.rs | Dependency request, not resolved identity |
| manifest/codec/ | Versioned parsing and emission |
| manifest/validation/ | Semantic and include validation |
| workspace/discovery/ | Authorized project roots |
| package/model/ | Package metadata, source and archive descriptors |
| package/lifecycle/ | Create, pack, unpack, install, uninstall |
| package/sources/ | Local, registry, git and external source adapters |
| resolver/ | Deterministic graph solution |
| lockfile/ | Exact resolved graph and integrity |
| registry/ | Registry metadata and distribution |
| storage/ports/ | Blob, metadata, lock and transaction contracts |
| security/ | Trust, cryptography and secrets |
| policy/ | Authorization decisions |
| sandbox/ | Isolation enforcement |
| transaction/ | Durable intent and recovery |
| provenance/ | Materials, subjects and attestations |
| api/application/ | Shared operation coordination |

Core MUST NOT import lifecycle, registry, CLI, concrete storage or compiler adapters. Package operations consume ports and validated values. CLI and RPC delegate to the same application service; neither owns package mutation. Package model identity must reuse the core type, not define another tuple. Concrete storage and network adapters implement approved interfaces without reverse dependencies. Compiler never depends on Danga.

## 11. Identity, canonical encoding and immutability

Use the proposed private-field PackageId constructor `new(source: Digest, name: String, version: Version) -> DangaResult<Self>` and borrowed accessors. Source adapters resolve aliases and apply source naming policy before construction. Reject empty names, Unicode controls, slash and backslash. Preserve exact UTF-8; no implicit case folding or Unicode normalization. Equality, ordering and hashing use the same fields. Version precedence and identity differ: build metadata breaks precedence ties for identity. Distinct sources remain distinct even when artifact bytes match.

The proposed canonical encoding domain is `danga.package-id`, version 1. Encode domain byte length as u128 big endian, domain UTF-8, schema version as u32 big endian, then four length-delimited byte fields: algorithm identifier, source digest bytes, name bytes and canonical version bytes. Each field length is u128 big endian. ArtifactId wraps Digest and uses domain `danga.artifact-id`, version 1, with algorithm and digest bytes as separate fields. Do not persist native memory or std Hash output. Failed writes invalidate staged encoding and any incomplete digest. No silent schema reinterpretation.

Storage verifies staged content against expected digest before publication. A repeated PackageId with different immutable content is core.integrity, never last-writer-wins. Mutable local working trees require explicit snapshot or revision evidence before immutable publication. A local path is not a content digest. Metadata and target compatibility are separate from ArtifactId. Source aliases must not alter identity without an explicit migration.

## 12. Manifest and workspace contracts

Zamani.toml owns package identity, source entry points, language features and dependency declarations; Danga.toml owns workspace orchestration, tasks, profiles and targets. Specialized policy, trust, contract, deployment and reproduction files retain their separate ownership. Danga.lock records exact resolved graph, sources, digests, features and schema/resolver versions. Do not introduce a second manifest authority. Syntax in the master design is illustrative pending schema approval.

Parsing MUST be side-effect free. Decode under caller admission, reject ambiguous duplicate declarations and unsupported required semantics, retain optional extensions where permitted. Semantic validation checks source identity, version constraints, feature references, target predicates and workspace membership. Include resolution requires authorized roots and cycle detection. Normalize relative paths against declared roots, not process working directory; reject escapes and symlink traversal. Revalidate containment at actual filesystem use to prevent time-of-check/time-of-use substitution. Unsupported filesystem guarantees must fail closed for protected operations.

Configuration precedence follows built-in defaults, user, workspace, project, invocation, subject to non-overridable trust constraints. Record provenance of effective values. Secrets are handles, never plaintext manifest fields or diagnostic values. Migration must preview changes, validate the complete replacement, and preserve the original until recoverable commit.

## 13. Package lifecycle and application contract

Every mutation follows validate request → observe authorized state → construct immutable plan → authorize effects → reserve resources → stage → verify → commit → report. Planning and execution are distinct; network discovery is itself an effect. A dry run cannot fetch remote metadata or mutate durable state without separate authorization. Plan records bind observed manifest and lock revisions, source snapshot, policy decision, intended effects and expected outputs. Recheck revisions and authorization at commit.

Create: validate name and destination, preview files, refuse unapproved overwrite, stage template expansion without executing template code, publish only complete validated project. Pack: select declared files under authorized root, capture a stable snapshot, normalize archive entries according to approved format, exclude secrets and transient files according to explicit policy, verify digest and metadata before publishing. Unpack: validate archive structure and entry types before materialization; stream into private staging; reject traversal, unsafe links, ambiguous normalized paths and unsupported special files; verify content and commit only to authorized destination.

Install: resolve exact graph or consume verified lockfile, fetch only authorized sources, verify metadata and bytes, stage package content, check required target and policy constraints, commit references and installation records. Installing does not imply executing scripts or granting capabilities. Script execution is a separate authorized sandboxed operation. Uninstall: identify exact installation scope and references, preview affected records, preserve shared content while referenced or leased, remove only authorized records, defer unreachable blob reclamation to storage/cache maintenance. Never delete user modifications implicitly.

Add/remove/update dependency declarations: compute proposed manifest and graph together, report changes and conflicts, commit with recoverable journal. A failed resolution leaves original manifest and lock unchanged. Locked mode rejects graph changes; offline prohibits network; frozen combines both. Missing local material is an explicit failure, not a reason to silently access network or substitute a source.

## 14. Source and trust integration

Source adapters expose approved descriptor, metadata and content acquisition contracts. Local directories, immutable archives, registry, git and external sources must resolve to explicit identities and provenance. Git branches or tags are mutable references; lock exact revision and verified content. Mirrors must preserve source identity and trust evidence; a different source is not an automatic fallback. Credentials remain outside descriptors and canonical encodings. Source access must enforce authorization, offline policy and data export constraints before any DNS or network request.

Verify signed metadata against configured trust roots and freshness policy, then verify content digest independently. Signature validity does not establish package safety. Record revocation/yank status and observation freshness; offline absence of fresh information is not proof of validity. Policy decides whether locally trusted stale material may be used. Revocation does not silently delete local artifacts or implement a remote kill switch. Unknown required algorithms fail closed; cryptographic algorithms belong to reviewed providers.

## 15. Transaction and failure semantics

Use the master design transaction states prepared, executing, verifying, committed, aborted and recovery-required. Journal intent before effects; use scoped locks and fencing tokens. Local atomic replacement of one file is not atomic replacement of manifest plus lockfile: require recoverable multi-record publication, with readers observing a consistent generation or recovery-required state. Preserve old generation until commit durability is established. Crash recovery reconciles journal, staged bytes and external receipts. Never claim rollback of irreversible external effects. Retrying after uncertain remote outcome requires reconciliation and idempotency evidence.

| Failure | Required outcome |
|---|---|
| Invalid identity or malformed manifest | core.invalid_input; no publication |
| Unsupported required semantics or algorithm | core.unsupported; no fallback |
| Representation overflow | core.overflow; no truncation |
| Budget denial | core.resource_exhausted; no new effect |
| Digest mismatch or immutable identity conflict | core.integrity; quarantine staging |
| Sink or storage write failure | core.io; discard partial output or reconcile |
| Concurrent revision change | Reject stale plan; preserve newer state |
| Cancellation before commit | Abort staged operation and reconcile resources |
| Uncertain commit outcome | Recovery-required; no fabricated success |
| Policy denial or missing trust evidence | Fail closed; no protected effect |

Only the core codes above are grounded in inspected identity specifications; remaining operation-specific codes require approved error contracts. Preserve causal diagnostics and redact credentials. A committed result requires authoritative durable evidence, not merely successful download or extraction.

## 16. Resource, concurrency and portability

Admit manifest bytes, decoded records, archive entry counts, expanded bytes, temporary storage, graph work, open handles and concurrent operations through explicit budgets. Account cumulative decompression output, not just compressed size or advertised lengths. Checked arithmetic and fallible reservations precede allocation where supported. No arbitrary architecture-wide package count, name length, dependency depth or archive size ceiling. Protocol and platform bounds must be documented. Missing budget does not imply infinite capacity. Stream content and hashes; avoid retaining entire archives in memory. Poll cancellation during long reads, writes, traversal and verification; do not report stopped until owning operation confirms. Release reservations on failure and reconcile remote leases separately.

Concurrent readers consume immutable snapshots; writers use revision checks and fencing. Cache or content store deduplication must not merge source trust decisions. Portable archive paths and permissions require explicit schema and platform mapping; reject case collisions on case-insensitive targets and unrepresentable names rather than silently rename. Native artifacts retain target requirements. Package availability is not executable compatibility. Safe Rust is mandatory, with dependency review; memory safety does not prove archive containment or authorization.

## 17. Independent-file-first implementation sequence

This sequence is proposed pending full dependency review. First ratify Digest, Version, error and canonical writer contracts; then PackageId and ArtifactId. Next ratify manifest and package model contracts, source descriptors, archive format, storage and transaction ports, policy evidence and resource context. Implement pure validation and codecs before effectful source adapters. Implement lifecycle planning before execution; integrate resolver and lockfile through approved interfaces. Implement staging and verification before commit and recovery. Add application services, CLI adapters and facades only after their dependencies exist. Do not create empty modules to match the master tree. Every file contract must name exact imports, public API, invariants, errors, resource accounting, cancellation, serialization, consumers, forbidden dependencies and tests. No source or Cargo changes are authorized by this contribution revision.

## 18. Mandatory verification matrix

| Scenario | Required oracle |
|---|---|
| Same name/version, distinct sources | Different PackageId |
| Same source/name/version, different immutable bytes | Integrity failure |
| x versus X under case-sensitive policy | Distinct identities |
| Build metadata differs | Distinct identity despite equal precedence |
| Empty name | Invalid input |
| Slash, backslash or control in name | Invalid input |
| Equivalent source aliases | Same canonical source under approved mapping |
| Different digest algorithms, same bytes | Distinct ArtifactId |
| Metadata-only change | Content ID unchanged |
| Canonical encoding repeated | Exact same bytes |
| Sink failure at each byte boundary | No partial digest publication |
| Duplicate manifest key | Reject ambiguity |
| Unknown required field | Unsupported failure |
| Optional extension round trip | Preserved where schema permits |
| Include cycle | Diagnostic with path |
| Path escapes root | No external write |
| Symlink swapped after validation | No escaped access |
| Archive absolute path | Reject before publication |
| Archive case collision | Reject on incompatible target |
| Archive expansion exceeds budget | Stop and reconcile staging |
| Corrupt archive digest | Quarantine, no installation |
| Untrusted signer | Denial |
| Valid signature but wrong content | Integrity failure |
| Offline cache miss | No network access |
| Locked graph change | Reject unchanged lockfile |
| Frozen missing dependency | Explicit failure |
| Registry mirror changes identity | No silent substitution |
| Stale revocation evidence | Report freshness and enforce policy |
| Unapproved script | No execution |
| Sandbox unavailable | Fail closed |
| Concurrent manifest edit | Stale plan rejected |
| Crash between manifest and lock writes | Recover consistent generation |
| Stale fencing token | Commit denied |
| Cancellation during extraction | No published partial installation |
| Cancellation after durable commit | Report actual committed outcome |
| Remote outcome unknown | Reconcile before retry |
| Shared package uninstall | Other references remain valid |
| User-modified installed file | Preserve or request explicit authorization |
| Resource denial before staging | No mutation |
| Credential in source URL | Redacted diagnostics and excluded identity |

Use deterministic fake providers, temporary isolated roots, fault injection at durable boundaries and property tests for identity laws. Test debug and release; use platform-specific integration tests for filesystem guarantees. No real network or entropy dependency in deterministic tests. These are required future tests, not executed evidence.

## 19. Review and production evidence

Require a review dossier containing inspected commit, approved schema revisions, dependency graph, canonical encoding vectors, threat model, authorization matrix, transaction state transitions, crash-recovery traces, resource measurements, test commands and actual outcomes. Verify root workspace integration and coexistence with existing zamani-pkg before implementation. Ratify package identity reconciliation, archive format, source naming rules, error codes and persistence schemas before public API freeze. A package manager is not production-ready merely because identity constructors or a successful happy-path installation exist. Reject undocumented fallback, hidden network access, arbitrary ceilings, unrestricted scripts, fabricated verification and unsafe code without approved exception.

## 20. Completion declaration

This contribution standard extends the original document without replacing its governing requirements. It establishes package lifecycle review obligations, not implementation status. The detailed identity specifications remain proposals requiring approval; package source implementations, nested instructions and full dependency graph were not inspected. No executable tests were run. Any conflict with approved higher authority blocks implementation until resolved. POCO-REAF requires preserved source, verified materials and explicit compatibility adaptation, not universal native binary execution.
