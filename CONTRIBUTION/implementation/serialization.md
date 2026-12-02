# Zamani — Serialization

## 1. Document identification

| Property | Value |
|---|---|
| Document | Serialization |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/serialization.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Preserve semantic meaning across persistent and external representations.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Identify schema owner, version, identity stability and trust boundaries.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Validate decoded data before use; define canonical ordering where needed, numeric representation, unknown extension policy and migrations. Apply resource budgets during parsing and preserve provenance.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not serialize secrets by default or silently discard unknown semantic extensions.

## 9. Verification and acceptance

Test round trips, malformed inputs, version compatibility, deterministic encoding and resource exhaustion.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.


---

## 11. Architectural authority and scope

Serialization is a representation boundary, not a new semantic authority. The owner of a model defines its meaning and invariants; the approved codec owner defines its external representation. A codec MUST NOT redefine canonical identities, infer unsupported semantics, select execution targets or authorize execution. A successfully decoded program is not necessarily verified or authorized to execute.

Distinguish persistent artifacts, interchange formats, internal transient messages, diagnostic exports, cache records, checkpoints and signed envelopes. Each has a separate compatibility and trust contract. An internal debug representation MUST NOT become a persistent format by accident. No universal codec, dependency, file extension or directory is mandated by this document. Select these through approved component design.

## 12. Mandatory schema and file contract register

Before implementation, record the following for each format and each codec file. The register is review evidence, not a prescribed wire format.

| Contract field | Required specification |
|---|---|
| Authority | Exact source path, owning component, schema owner, approval reference and pinned baseline |
| Scope | Model types, consumers, purpose, excluded responsibilities and trust boundary |
| Schema identity | Stable format identifier, revision, supported versions and feature negotiation |
| Representation | Field identifiers, types, units, widths, byte order, text encoding, presence and defaults |
| Collections | Ordering, duplicate policy, reference resolution and cardinality semantics |
| Identity | Canonical identity mapping, namespace, collision handling and lifetime |
| Canonicalization | Normalization, ordering, numeric equivalence and exact signed/hashed bytes |
| Extensions | Required versus optional semantics, unknown-field behavior and preservation |
| API | Exact public/private signatures, ownership, input/output and error types |
| Resources | Input/output bytes, expansion, depth, allocations, work, cancellation and admission authority |
| Security | Threat model, secret classification, integrity, authenticity and authorization |
| Publication | Staging, validation, commit point, failure cleanup and recovery |
| Compatibility | Reader/writer matrix, migration, deprecation and rollback |
| Verification | Golden vectors, negative cases, property tests and acceptance evidence |

Unresolved field semantics MUST block implementation of the affected contract. An example encoding MUST NOT substitute for a schema. Every mandatory field MUST have an unambiguous interpretation independent of host layout.

## 13. Encoding and canonicalization

Define the distinction between semantic equality, representation equality and byte equality. Where canonical bytes are required, equivalent values within the declared equivalence relation MUST produce identical bytes under the same schema revision. Canonicalization MUST be idempotent. Do not normalize values whose differences are semantically meaningful.

Specify integer signedness and range, overflow behavior, floating-point NaN and signed-zero treatment, decimal precision, units, Unicode normalization (or explicit absence thereof), invalid text handling, byte order, length framing, optional values and duplicate fields. Reject ambiguous representations unless the schema explicitly permits them and defines a unique interpretation. Map ordering MUST NOT depend on randomized hash iteration. Preserve ordered sequences where order is meaningful. Sorting MUST be resource-admitted and use a specified comparator.

Never persist native struct layout, pointer addresses, padding, host-sized integers without a portable contract, Debug output, enum discriminants without stable assignment, or standard-library Hash output. A schema change MUST NOT silently change the meaning of previously signed or hashed bytes. Human-readable encodings need explicit escaping and duplicate-key rules just as binary encodings do.

## 14. Identity, graph and reference integrity

Reuse canonical identifiers from their owning layer. Serialize identity values, not addresses or incidental traversal positions. Define whether references are local to a document, scoped to an artifact, or externally resolved. Preserve aliasing and sharing when required by semantics; do not duplicate an object and silently assign it the same identity. Reject conflicting definitions, dangling required references and forbidden cycles. For permitted cyclic graphs, use explicit identity tables and resource-admitted traversal; do not recursively expand cycles.

External reference resolution is a separate authorized effect. A decoder MUST NOT implicitly fetch a URL, execute a package, load a plugin or access a device to resolve a reference. Unresolved references MUST be represented or rejected according to the schema. Remapping identities during migration requires a documented mapping and verification of all affected references.

## 15. Decode, validate and publish lifecycle

The required logical sequence is:

1. Establish caller authority, supported schema and effective resource policy.
2. Read framing and version metadata within admitted budgets; reject malformed framing.
3. Validate lengths, counts, arithmetic and feature requirements before dependent allocation.
4. Decode into private staged values; retain provenance and enforce cumulative budgets.
5. Resolve internal references and validate structural invariants.
6. Invoke owning-layer semantic verification where required by the contract.
7. Verify integrity and authenticity at the required boundary before trusting or publishing content.
8. Publish atomically where the contract requires all-or-nothing visibility; otherwise expose explicitly framed, independently validated units.
9. Release temporary resources and report the precise outcome.

Integrity verification may need to precede decoding for signed envelopes; the approved format MUST specify the exact ordering. No unverified bytes may acquire trusted status merely because a parser accepted them. A streaming decoder may expose validated records only when its contract permits partial publication and defines how later failure affects them. No staged value may escape as a complete verified artifact after a failed operation.

## 16. Resource admission and scalable processing

All variable-size allocations MUST be preceded by checked size calculations and admission under the caller's effective policy. Validate conversion from wire widths to host indexing types. Count cumulative decoded bytes, objects, nesting, reference work, decompression expansion, temporary buffers and output bytes as applicable. An input length is not proof of available memory. Use fallible reservation where supported; do not promise recovery from process-level allocator abort.

Prefer streaming, chunking, sparse representations and incremental validation where semantics permit. Bound queues through configuration or negotiated capacity, not arbitrary architectural ceilings. Compression, deduplication and lazy decoding MUST NOT bypass cumulative accounting. Reject truncated frames and invalid lengths without allocating based solely on untrusted claims. Distinguish malformed input, representation overflow, resource denial, unsupported format, cancellation and I/O failure.

No absent application limit removes OS, allocator, hardware or security constraints. Representation widths and protocol constants require documented justification; they are not permission to impose unrelated semantic ceilings. A policy change MUST NOT change the meaning of an otherwise valid encoded value.

## 17. Versioning, extension and compatibility

Version the format independently of compiler release, language edition, runtime version and component API unless an approved contract explicitly couples them. Define reader/writer compatibility for every supported revision. Never infer compatibility from a version number alone. Unknown required semantics MUST fail closed; unknown optional data MAY be preserved when the schema explicitly allows opaque preservation. Unknown fields MUST NOT be silently discarded if doing so changes semantics, signatures or round-trip guarantees.

Define absent, null, defaulted and unknown values independently where applicable. Adding an optional field is compatible only if older readers retain their promised interpretation. Reusing a retired field identifier for different semantics is forbidden. Downgrade MUST reject values that cannot be faithfully represented unless the caller explicitly authorizes a documented lossy export; such output MUST NOT be labeled equivalent.

Migration MUST validate the source revision, apply a versioned transformation, verify target invariants, preserve required provenance and publish only after success. Preserve the original or an approved recovery mechanism until commit. Record the migration identity and source/target revisions. Unsupported versions MUST produce structured errors rather than heuristic parsing. No implicit migration of signed bytes without re-establishing authenticity under the new representation.

## 18. Security, integrity and sovereignty

Treat all external bytes as untrusted, including local files, cache entries, checkpoints and messages from authenticated peers. Authentication does not establish structural validity or execution authorization. Define exact digest/signature coverage, algorithm identifiers, domain separation and trust policy. Verify required signatures with approved algorithms and keys; reject unknown required algorithms. A checksum is not authentication. Do not design custom cryptography in a codec.

Classify fields before encoding. Secrets, credentials, private keys, sensitive source contents and personal data MUST NOT be included in diagnostics or exported by default. Redaction MUST preserve the distinction between omitted and empty data. Avoid exposing raw untrusted payloads through errors. Escape control characters in diagnostic renderers. Encrypt sensitive persistence when required by the approved threat model; encryption does not replace access control. No implicit telemetry, remote validation, network access or cloud dependency. External effects require separate authorization.

## 19. Failure, cancellation and concurrency

Use owning-component typed errors and preserve classification across adapters. Report unsupported revision, malformed data, duplicate identity, invalid reference, integrity failure, resource exhaustion, cancellation, sink failure and indeterminate publication distinctly when applicable. Include safe field/path or offset context without leaking secrets. Cleanup errors MUST NOT erase the primary failure. No panic on ordinary malformed input.

Check cancellation at declared safe boundaries in long-running traversal, compression, migration and I/O. Cancellation requested is not proof of termination. A cancelled encoder MUST NOT publish an incomplete artifact as complete. If a commit has already occurred, report the committed outcome according to the transaction contract; do not pretend it was rolled back. Specify ownership of buffers, streams, temporary files and reservations. Concurrent writers MUST use an approved synchronization or transactional protocol; readers MUST NOT observe torn state. No hidden global mutable codec state. Deterministic encoding MUST NOT depend on worker completion order.

## 20. Persistence and publication

For all-or-nothing artifacts, stage output in an authorized destination, finish encoding, verify required invariants and integrity, then publish through a platform-supported commit mechanism. Specify whether atomic replacement and durability are actually guaranteed by the selected storage backend; do not claim crash safety from rename alone. Handle short writes, flush failures, storage exhaustion, permission errors, concurrent replacement and interruption. Cleanup only resources owned by the operation. Never overwrite an existing artifact without authority.

Cache keys MUST include all semantic inputs, schema revisions and relevant execution configuration. A cache hit is not evidence of integrity; validate according to the cache trust model. Checkpoints MUST identify the compatible execution state, artifact identity, policy and required capabilities. Restoring a checkpoint MUST NOT bypass current authorization. Partial or incompatible checkpoints MUST be rejected or explicitly handled under the owning recovery contract.

## 21. Repository-specific integration and implementation order

Evidence baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`.

- Root `AGENTS.md`, section 57, requires documented schemas, untrusted-input treatment and meaning-preserving migration. Sections 15–17 govern dependency order and file contracts.
- `src/quantum/ir/core/identity.rs` documents fixed-width identity representations and delegates encoding to `quantum::ir::serialization`. This is evidence of the documented ownership intent, not proof that the named codec module is implemented or exported. Verify actual module paths before implementation; do not add a duplicate identity or codec authority.
- `crates/danga/docs/specifications/core/model/digest.md` proposes a versioned canonical writer with explicit big-endian framing and invalidation on sink failure. Its byte layout is scoped to Danga's proposed contract; it is not an approved repository-wide format. Verify approval and actual implementation separately.

Implement independent schema identifiers, primitive representations, errors and resource contracts first; then validated model mappings, framing and codecs, reference resolution, migration, adapters and public facade in actual dependency order. Integrate verification before exposing trusted artifacts. Do not introduce dependencies from foundational identity modules into codecs or provider layers. Exact paths, signatures and imports MUST be established in approved component file contracts. This document authorizes no source changes or new dependencies.

## 22. Verification matrix and acceptance gates

| Case | Required observable outcome |
|---|---|
| Valid model round trip | Required semantic equivalence and identity preservation |
| Canonical encoding | Identical bytes for equivalent inputs under declared conditions |
| Noncanonical input | Rejection or documented normalization; no ambiguity |
| Truncation and malformed framing | Typed failure; no complete artifact publication |
| Duplicate fields and identities | Declared rejection or explicitly specified interpretation |
| Dangling references and cycles | Required graph invariants enforced |
| Overflow and host-width conversion | Checked failure; no truncation or wraparound |
| Resource exhaustion and expansion | Budget enforced before dependent allocation; cleanup verified |
| Unknown required feature | Unsupported outcome; no silent fallback |
| Unknown optional extension | Preservation or declared safe omission |
| Supported older revision | Meaning preserved through approved reader or migration |
| Unsupported revision and lossy downgrade | Explicit rejection unless authorized export contract applies |
| Corrupted or forged envelope | Integrity/authenticity failure; no trusted publication |
| Secret fixture | No unauthorized disclosure in output, errors or logs |
| Cancellation and short write | No falsely complete artifact; resources reconciled |
| Concurrent publication and crash recovery | Guarantees match storage contract; no torn trusted state |
| Cross-platform golden vectors | Portable bytes and equivalent decoded meaning |
| Fuzz and property testing | No ordinary-input panic, invariant violation or uncontrolled expansion within test policy |

Use independent golden vectors where feasible; round trips alone can hide symmetric encoder/decoder defects. Test both debug and release configurations where applicable. Record exact commands, environment, schema revision, fixtures, expected and observed results. Cross-platform and historical compatibility claims require actual evidence from the relevant environments or explicitly scoped mathematical reasoning. Blocked tests MUST remain blocked, not passed by inspection.

## 23. Rejection, maintenance and completion

Reject a proposed codec when its schema owner is unknown, required semantics are ambiguous, untrusted lengths drive unchecked allocations, unknown required features are ignored, native layout is persisted, identities are lost, canonical bytes depend on incidental ordering, secrets leak, migration silently changes meaning, or failed output is published as successful. Reject unsupported claims of universal compatibility or unlimited resources.

Review schema evolution against all declared consumers, cache and signature contracts, migration obligations and POCO-REAF. Maintain a versioned compatibility matrix and trace each requirement to evidence. Document approved deviations through governance; no local convenience overrides root authority. This specification remains proposed until reviewed and approved. Documentation completion is not implementation or production-readiness certification.
