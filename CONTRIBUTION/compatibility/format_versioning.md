# Zamani Format Versioning Specification

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/compatibility/format_versioning.md |
| Parent | CONTRIBUTION/compatibility/README.md |
| Authority | Root AGENTS.md and approved component contracts |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Status | Proposed normative specification; approval required |
| Scope | Existing and future persistent and transferable formats |

## 2. Purpose and ownership

Normative terminology inherits AGENTS.md. This document governs how contributors specify, change, review and verify versioned formats. It does not define a new wire envelope, universal version type, migration engine, serializer, registry or semantic IR. Each authoritative component retains its existing ownership. A format is a contract for interpreting information, not merely a file extension or a Rust struct. POCO-REAF requires durable meaning and explicit adaptation, not a promise that every historical artifact executes on every future machine.

Apply this policy to AST and IR persistence, packages, manifests, lockfiles, compiled artifacts, caches, checkpoints, configuration, network protocols, extension payloads and interchange formats whenever their owners declare a persistent or transferable contract. Internal ephemeral structures need not become public formats merely because they can be serialized.

## 3. Repository reconciliation

At the stated revision, AGENTS.md section 57 requires documented schemas, encoding, field semantics, numeric representation, endianness where applicable, validation, compatibility, unknown-field handling, extension preservation and resource constraints. Section 75 requires explicit mechanisms for technological evolution. CONTRIBUTION/ARCHITECTURE.md identifies this document's placement. Earlier inspection of src/stdlib/version.rs and src/stdlib/contract.rs at the same revision established independent version identities and standard-library API ownership; neither owns IR schema policy.

Fresh retrieval of src/quantum/ir/core/version.rs establishes the canonical IrVersion contract, three u16 components, current constants 1.0.0, conservative rejection of future versions (including future patches), and separation from serialization, hashing and migration. The u16 representation is a schema constraint, not a qubit or machine capacity limit. Do not replace it with the standard-library decimal-string Version or silently widen its encoding. A change to its representational range requires an explicit schema evolution assessment.

Fresh retrieval of src/quantum/ir/compatibility/migration.rs establishes explicit registered transformations, opaque MigrationPayload bytes, transactional intent, deterministic behavior and separate migration-engine identity/version. Its documented default step and payload budgets (1024 steps and 256 MiB) are caller-adjustable operational safeguards, not universal IR ceilings. Do not copy these defaults into other components or infer that an unbounded policy bypasses actual allocation or security restrictions. The module explicitly states that historical migration implementations must not be fabricated. Its existence is not proof that every migration is implemented or tested.

The earlier attempted path src/quantum/ir/version.rs does not exist at this revision; use the actual core/version.rs path. The canonical quantum semantic IR remains quantum::ir; ZQN does not become a second semantic IR. External formats retain their own specifications and translation boundaries. No source changes are authorized here.

## 4. Format inventory and independent identities

Before changing a format, identify its canonical owner, namespace, version representation, schema location, supported readers/writers, semantic dependencies, encoding, compatibility policy, trust boundary, extension policy and verification fixtures. Record the inspected revision and distinguish observed declarations from demonstrated behavior. Identify consumers through actual imports, manifests, public interfaces, fixtures and integration documentation; do not assume a directory is registered or executable.

Keep language edition, grammar, compiler, API, semantic IR, serialization schema, package, protocol, runtime, target, calibration and migration-engine identities separate. Equal numbers across namespaces do not imply compatibility. Where an envelope carries multiple identities, document which identity governs framing, decoding, semantic interpretation and execution. Never infer a missing semantic version from the producer's package version unless the historical contract explicitly defines that mapping.

The inventory is review evidence, not authorization to create a new repository-wide registry. Use existing owner-controlled records. An unresolved owner or undocumented legacy encoding blocks a compatibility claim until reconciled.

## 5. Schema contract

Each format owner MUST specify the following before accepting a new or changed persistent contract:

| Contract area | Required specification |
|---|---|
| Identity | Namespace, version encoding, version location and discovery mechanism |
| Structure | Required/optional fields, cardinality, ordering, framing and termination |
| Meaning | Units, defaults, absence, nullability, invariants and cross-field relationships |
| Representation | Numeric widths, signedness, precision, overflow, byte order and text encoding |
| Extensions | Namespace ownership, criticality, unknown-field behavior and preservation |
| Integrity | Covered bytes, canonicalization, hash/signature context and trust requirements |
| Resources | Allocation, nesting, expansion, work, cancellation and storage policy |
| Compatibility | Supported reader/writer pairs, migration and unsupported-version behavior |
| Verification | Fixtures, expected results, reproducibility and acceptance criteria |

Specify duplicate fields, invalid encodings, trailing bytes, ambiguous alternatives, reserved identifiers and malformed references. A reader MUST NOT guess which duplicate field wins unless the authoritative schema explicitly permits and defines that behavior. Defaults MUST be stable for the version that defines them; absence MUST NOT acquire new meaning silently. Rust memory layout, pointer addresses, native usize width and unordered map traversal are not portable persistence contracts.

## 6. Version evolution and change classification

Classify each change against actual consumer obligations, not its apparent size. A documentation-only clarification that changes normative meaning is a semantic change. A new optional field is compatible only if existing readers can safely ignore or preserve it and absence has a defined meaning. A required field, changed unit, altered default, reused discriminant, narrowed range or changed canonical hash can be breaking even when the syntax remains valid.

Use the version scheme owned by the affected format. For the canonical quantum IR, follow its actual major/minor/patch semantics and conservative future-version behavior. Other formats may use independently approved schemes; do not impose quantum IR rules on them. Version precedence is not evidence of compatibility. A patch label cannot excuse a breaking change. A producer MUST NOT emit new semantics under an old version label. A reader MUST NOT silently relabel input to make it appear supported.

For every change, record old and new contract identities, affected fields and semantics, compatibility dimensions, consumer impact, security impact, resource impact, required migration and approval. If impact is uncertain, classify it as unresolved and block release claims until evidence resolves it.

## 7. Reader and writer compatibility

Assess compatibility directionally for each supported operation: identify, inspect, decode, preserve, transform, validate, execute and re-encode. A reader that can identify or archive an artifact is not necessarily authorized to execute it. A writer targeting an older format MUST validate representability and refuse unsupported semantics rather than silently truncate them.

The following decision procedure is normative at the policy level, not a new implementation API:

1. Establish the input trust boundary and effective resource policy before parsing.
2. Identify framing and format identity using the authoritative format contract.
3. Validate the declared version representation and required metadata.
4. Resolve the owner-declared reader/writer compatibility rule and required capabilities.
5. If directly supported, decode using the declared schema; if migration is required, resolve an explicitly registered and authorized path; otherwise return a structured unsupported result.
6. Validate structural and semantic invariants and security policy before exposing an executable or trusted result.
7. Preserve provenance, extension obligations and compatibility decisions in the owner-defined representation.

Unknown versions MUST NOT be accepted merely because their major number matches. An exact version match does not waive validation. A missing version is malformed unless an explicit historical format rule defines it. Never try unrelated decoders until one happens to accept the bytes.

## 8. Unknown fields and extensions

The owner MUST distinguish information that can be safely ignored, information that must survive round-trip, and information required for correct interpretation. Unknown critical semantics MUST prevent execution or semantic transformation. Unknown noncritical information MAY be preserved opaquely only where the schema defines a safe boundary and the resource policy permits it. Preservation is not interpretation, validation of unknown semantics or permission to execute embedded content.

If an operation cannot preserve required unknown information, reject it or require explicit authorization under the applicable lossy migration policy. Do not discard unknown fields by decoding into a narrower struct and reserializing without an assessment. Preserve namespace, version, ordering and raw bytes where the contract requires them. Reject namespace collisions, conflicting duplicate identifiers and extensions that attempt to override core meaning without an approved mechanism.

## 9. Canonical encoding and integrity

Where canonical bytes are promised, define ordering, whitespace, numeric normalization, Unicode treatment, floating-point special values, duplicate handling and deterministic representation. Do not normalize values when doing so changes their meaning. Distinguish semantic equivalence from byte equality; only require byte-identical round trips where the contract promises them.

Hash and signature contracts MUST identify algorithm, version, domain/context, covered bytes and verification rules. A change to canonicalization may invalidate content identities even if decoded values remain equal. Record this impact and provide an approved transition. Verify authenticity according to the applicable trust policy; a matching unkeyed hash alone does not authenticate an artifact. Migration invalidates signatures over changed bytes unless the signature contract explicitly establishes otherwise; never copy a signature as proof of authenticity for modified content.

## 10. Migration and publication

Migration is a separately owned transformation, not a version comparison. Require explicit source and destination contracts, registered transformation identity, preconditions, loss classification, postconditions, resource estimates and verification evidence. Validate every intermediate step. Resolve paths deterministically under the approved policy; reject absent, ambiguous or unauthorized paths. Do not invent historical transformations for versions whose schemas are unavailable.

Preserve original input until the destination has passed validation and publication succeeds. Failed or cancelled migrations MUST NOT expose partial output as valid. Where storage cannot provide atomic replacement, use the owner's documented recovery mechanism and distinguish incomplete state from committed state. Record source and destination identities, transformation chain, integrity evidence and authorized losses. Lossy conversion requires explicit policy and authorization; security requirements cannot be waived by a compatibility flag. Downgrade is a separate operation with separate representability and security checks.

## 11. Resource and security requirements

All external bytes are untrusted. Enforce effective limits before allocation, decompression, recursive traversal or expensive validation. Use checked arithmetic and checked conversions; reject lengths not representable on the current host rather than truncating. Account for cumulative work, expanded bytes, intermediate buffers, extension storage and migration steps. Where streaming is supported, verify boundaries and final completeness before publication. Where it is not supported, document memory complexity and fail safely when the budget cannot be met.

No arbitrary maximum qubit count, tensor dimension, processor count, topology size or other machine capacity may be introduced through format policy. Fixed-width fields are permissible only as explicit representational contracts with documented overflow and evolution behavior. Configurable operational budgets are not semantic ceilings. Missing optional limits do not bypass enclosing policies or physical constraints.

Use Safe Rust under AGENTS.md. Reject malformed framing, decompression abuse, path traversal in archive entries, unauthorized external references, signature downgrade, replay where relevant and executable payloads outside the declared trust boundary. Never automatically fetch remote schemas or execute migration plugins solely because untrusted input requests them. Diagnostics MUST avoid exposing secrets or unbounded attacker-controlled payloads.

## 12. Domain integration

Classical and universal IR owners preserve type, effect, control-flow and resource semantics; quantum IR owners preserve operation, measurement, timing and logical identity semantics without introducing physical mappings into semantic version identity. HDL owners preserve timing, signal and elaboration meaning; AI and numerical owners preserve tensor layout, precision and model metadata; distributed owners preserve protocol, consistency and identity contracts. These are review obligations, not claims that all corresponding formats currently exist.

Danga consumes approved package, compiler and artifact contracts; it MUST NOT invent a parallel semantic version authority for the compiler. Backend and runtime owners verify target ABI, capability requirements and execution policy independently of schema readability. External format import/export owners document loss, unsupported constructs and provenance; they do not redefine canonical IR meaning. Caches and checkpoints MUST distinguish invalidation from migration and MUST NOT be reused across incompatible semantic or security contexts.

## 13. Structured failure and evidence

Use existing owner-defined error types; the following are required distinguishable outcomes, not proposed enum variants: malformed framing, invalid version, unknown format, unsupported version, missing capability, unknown critical extension, invalid semantics, integrity failure, unauthorized migration, unavailable path, unrepresentable output, resource exhaustion, cancellation and publication failure. Do not collapse them into success with warnings. Report the relevant format identity, operation and safe diagnostic context; distinguish retryable resource failures from permanent incompatibility.

A review record MUST include inspected revision, affected files, owner, old/new identities, reader/writer matrix, schema diff, semantic impact, security/resource assessment, migration plan, fixtures, executed verification results and unresolved issues. Mark unexecuted checks as unverified. Approval of documentation is not evidence of implementation correctness.

## 14. Verification matrix

| Scenario | Required outcome |
|---|---|
| Exact supported version, valid input | Decode and validate according to owner contract |
| Exact version, malformed input | Structured rejection |
| Supported older version | Direct read or explicit migration as declared |
| Future quantum IR patch | Conservative rejection under current core version policy |
| Unknown major version | Reject unless explicitly supported migration exists |
| Equal version numbers in different namespaces | No inferred compatibility |
| Missing version | Reject unless documented historical rule applies |
| Unknown optional extension | Preserve or safely ignore only as specified |
| Unknown critical extension | Reject semantic use |
| Duplicate or conflicting fields | Apply explicit schema rule or reject |
| Numeric overflow or host-width mismatch | Structured representability failure |
| Canonical encoding repeated | Identical bytes where promised |
| Noncanonical valid encoding | Owner-defined normalization or rejection |
| Tampered authenticated bytes | Integrity/authenticity failure |
| Migration step failure or cancellation | No committed partial result |
| Missing migration implementation | Explicit unavailable-path failure |
| Unauthorized lossy downgrade | Reject |
| Resource budget exhaustion | Structured failure without silent truncation |
| Compressed expansion or hostile nesting | Enforce effective budgets |
| Cross-platform fixtures | Equivalent declared semantics; no unsupported portability claim |

Use independently reviewed golden fixtures, historical fixtures where available, malformed-input tests, property-based round trips, differential tests where a trustworthy reference exists, and integration tests across actual supported readers/writers. Record toolchain, feature configuration, fixture identity and observed result. Do not fabricate historical fixtures or report a planned test as passed.

## 15. Acceptance criteria

A format change is acceptable only when reviewers can establish all applicable criteria below with concrete evidence:

1. Canonical owner and affected consumers identified.
2. Version namespace and representation documented.
3. Independent version identities preserved.
4. Schema and field meaning fully specified.
5. Numeric representation and overflow behavior defined.
6. Framing and malformed-input behavior defined.
7. Compatibility direction and supported operations explicit.
8. Change classification justified by consumer impact.
9. Version transition authorized under owner policy.
10. No silent reinterpretation of unknown versions.
11. Unknown critical semantics rejected.
12. Required extension information preserved.
13. Canonicalization defined where promised.
14. Hash and signature impact assessed.
15. Untrusted input validated before trusted use.
16. Effective resource budgets enforced.
17. No arbitrary architectural capacity limits introduced.
18. Safe Rust requirements respected.
19. Migration path explicitly registered where needed.
20. Lossless behavior verified or loss explicitly authorized.
21. Failed migration cannot publish partial valid output.
22. Downgrade representability and security checked.
23. Original input and provenance protected.
24. Structured failure outcomes distinguishable.
25. Actual supported reader/writer pairs tested.
26. Historical evidence distinguished from hypothetical fixtures.
27. Documentation and implementation contracts reconciled.
28. Unexecuted verification and unresolved decisions recorded.

A criterion may be marked not applicable only with an owner-reviewed reason. A failed or unresolved mandatory criterion blocks the corresponding compatibility claim; it must not be hidden by an aggregate score.

## 16. Integration and review boundaries

Read README.md, api_stability.md, backward_compatibility.md, forward_compatibility.md and platform_compatibility.md in this directory together with this specification. The planned migration.md and deprecation.md govern their respective detailed procedures when approved; this document does not preempt their ownership. Apply the root constitution and relevant nested instructions first. Resolve contradictions through governance rather than silently editing previously accepted contracts.

This document is a proposed contribution policy, not a release certification. Fresh repository inspection covered the root serialization policy and the quantum IR version and migration contracts; the architecture and standard-library contracts were inspected earlier at the same revision. A complete format inventory, nested instruction audit, serializer implementation audit, historical fixture audit, compilation, security testing and executable compatibility verification were not performed. The precise format envelopes, support windows, algorithm selections and component-specific migration implementations remain with their approved owners. No source code, manifest, lockfile or existing contribution document is modified by this draft.
