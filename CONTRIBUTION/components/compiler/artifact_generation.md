# Zamani — Artifact Generation

## 1. Document identification

| Property | Value |
|---|---|
| Document | Artifact Generation |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/components/compiler/artifact_generation.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/components/compiler/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Produce identifiable, verifiable and portable compilation outputs.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve root and nested AGENTS.md, owner authorization, approved decisions and component contracts before work. Report conflicts and unresolved interfaces. This document does not authorize source changes.

---

## 5. Artifact contract

Declare format, version, target requirements, entry points, dependencies and integrity metadata. Distinguish portable IR from native target artifacts.

---

## 6. Publication boundary

Generate into isolated staging; verify completeness before atomic publication where supported. Signing and deployment require separate authorization.

---

## 7. Reproducibility

Record compiler revision, configuration, dependencies and nondeterministic inputs. Avoid embedding secrets or unnecessary machine-local paths.

---

## 8. Verification

Validate format and checksums, test interrupted writes, unsupported consumers and compatibility. Record actual execution evidence separately from successful emission.

## 9. Integration and evidence

Record the pinned revision, applicable file contracts, producer and consumer interfaces, dependency order and verification outcomes. Preserve Safe Rust, POCO-REAF and configurable or negotiated resource budgets. Report unavailable evidence.

## 10. Prohibited practices

Do not invent repository interfaces, conceal unsupported behavior, bypass verification or introduce arbitrary architectural ceilings. Do not treat planned functionality as implemented.

## 11. Acceptance and maintenance

Review each requirement against approved component designs and map it to inspection, tests or proof. Record unresolved decisions before implementation. Update through the governance amendment process when contracts change.

---

## 12. Canonical ownership and repository evidence

Baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. The following register describes inspected composition contracts, not verified executable implementations. Root and applicable nested instructions remain authoritative.

| Authority | Responsibility | Forbidden substitution |
|---|---|---|
| `src/compiler/artifacts/mod.rs` | Composition and deliberate exports | A second artifact model in the facade |
| `compiler/artifacts/artifact.rs` | Artifact representation (declared child) | Backend output text as proof of executable validity |
| `compiler/artifacts/manifest.rs` | Manifest contract (declared child) | Independent package resolver |
| `compiler/artifacts/metadata.rs` | Metadata contract (declared child) | Hidden semantic requirements |
| `compiler/artifacts/portability.rs` | Portability classification (declared child) | Missing target interpreted as universal support |
| `compiler/artifacts/validation.rs` | Artifact validation (declared child) | Replacement for semantic or IR verification |
| `compiler/artifacts/serialization.rs` | Wire representation (declared child) | Native Rust memory layout |
| `compiler/linking/` | Symbols, composition, relocation, cross-input validation | Source name resolution or runtime loading |
| `src/backend/mod.rs` | Target-specific generation and transitional exports | Unverified string output declared executable |
| `src/zuir/` | Canonical universal computational representation | Artifact packaging redefining operation meaning |
| Danga artifact identity specification | Proposed content identity for package tooling | Assuming its proposed API is already implemented or canonical for compiler artifacts |

The compiler root declares `artifacts` (plural). The attempted singular path `src/compiler/artifact/mod.rs` does not exist at the inspected revision. Do not create a competing namespace. Child implementation contents and nested instructions were not inspected in this revision; the register is derived from the inspected facades. The linking facade references `crate::runtime`; reconcile that reference with the actual crate composition before approving a runtime adapter. Do not invent a compatibility alias. The backend facade documents a misleading legacy LLVM artifact contract and architecture misdispatch; those issues remain release blockers until independently resolved and tested.

## 13. Mandatory file-level contract

Before implementing any artifact-related file, the contributor MUST produce an approved contract containing the exact path, owning subsystem, input and output representations, public signatures, visibility, dependencies, preconditions, postconditions, invariants, structured errors, resource admission, cancellation, concurrency, security, encoding, compatibility, integration and executable acceptance cases. A facade MUST expose existing authoritative definitions rather than manufacture missing implementations. Child modules MUST use explicit owner paths. Every external format MUST identify its normative specification and supported revisions. No proposed interface in this handbook is an instruction to add a new type without checking existing ownership.

For each producer-consumer edge record the producer path, consumer path, exact shared type and schema, validity predicate, ownership transfer, required capability evidence, error mapping, verification boundary and migration state. Distinguish inspected, declared, proposed, implemented and tested. An unresolved edge blocks release of the affected path, not unrelated documentation work.

## 14. Artifact lifecycle and publication

The following are conceptual states, not a new Rust enumeration. Each owning implementation MUST map its existing states to these guarantees or document a reviewed extension.

| State | Admission evidence | Permitted next action |
|---|---|---|
| Planned | Validated request and requirements | Generate within authorized budget |
| Staged | Isolated output, not publicly consumable | Validate format and contents |
| Structurally validated | Complete decode and structural checks | Check semantic/target evidence |
| Verified for declared use | Applicable upstream, format, compatibility and policy checks | Link/package or publish within authorization |
| Published | Durable commit and verified identity | Resolve through authorized consumer |
| Rejected/incomplete | Explicit failure or cancellation | Cleanup, diagnostic inspection or authorized retry |

A successful emission is not a successful link, publication, load or execution. Each transition MUST have an independently checkable predicate. A transformation or relocation that changes bytes invalidates affected identity and verification evidence. Revalidate before publication. Staged or rejected outputs MUST NOT be returned through an interface promising verified executable artifacts. Diagnostic retention must be explicit, isolated and subject to privacy policy.

Generation procedure: validate input and semantic evidence; resolve exact format and target; check capabilities and toolchain; admit resources; generate into isolated staging; validate emitted bytes and declared metadata; link where applicable; revalidate changed outputs; compute final identities; commit payload and associated manifest using the storage owner's transaction contract; report actual outcomes. If a durable atomic commit is unavailable, use a documented recovery protocol that prevents readers from treating incomplete transactions as published. Never assert atomicity merely because a rename was attempted.

## 15. Identity, manifest and provenance

Content identity MUST distinguish the digest algorithm and digest bytes. Use the owning digest contract and approved provider. Compute over the exact declared byte scope; record whether the scope is a payload, canonical manifest or complete container. Do not conflate content identity with semantic identity, build request identity, target identity, authenticity, authorization or storage location. A digest constructor does not verify bytes. A digest mismatch MUST prevent publication or loading. A signature verifies only its declared signed scope and trust policy, not semantic correctness.

A manifest contract MUST define required versus optional fields, field encoding, ordering, multiplicity, uniqueness and cross-reference validation. The following is a review register, not a prescribed wire schema:

| Information | Required validation |
|---|---|
| Format and schema revision | Recognized, supported decoding contract |
| Payload identity and length | Actual bytes match; checked lengths |
| Artifact kind and entry points | Consistent with parsed payload and consumer |
| Target and ABI requirements | Explicit compatibility evidence |
| Dependencies | Exact identities, required versions and resolution policy |
| Semantic and IR provenance | Traceable to validated inputs and transformations |
| Toolchain and configuration | Exact versions and output-affecting options |
| Verification evidence | Scope, method, result and input identity |
| Extensions | Required semantics understood; optional data preserved where permitted |
| Trust information | Explicit signed scope, verification policy and signer evidence where required |

Avoid self-referential digest definitions. A manifest that describes its own container MUST specify which bytes are excluded or use a separately identified envelope. Never silently normalize paths, identifiers, floating-point encodings or unknown fields. Provenance must distinguish observed evidence from producer assertions. Do not embed credentials, private source paths, personal information or environment dumps by default. Record redaction and its effect on reproducibility.

## 16. Portability and target realization

A portable artifact carries established meaning and explicit requirements. A native realization carries the constraints of its concrete target. Neither is automatically suitable for every consumer. Classify portability by evidence, not extension, filename or absence of target metadata. Distinguish required capabilities, constraints, preferences and hints. Unknown capability is not supported capability; discovery is not reservation. A compatible ABI does not imply available resources or authorization.

The consumer MUST validate required operation semantics, data layout, calling conventions, dependencies, format versions, resource requirements and applicable execution policy. Classical native code, WebAssembly, quantum programs, HDL products, tensor graphs and distributed plans require domain-appropriate validators. Do not impose a closed list of artifact kinds. A new kind requires a registered format contract, validator, compatibility rules and tested producer-consumer integration. Preserve quantum measurement and feedback, HDL timing, numerical precision and distributed effects according to the authoritative domain contracts. Unsupported semantics must fail explicitly; no silent downgrade or substitution.

POCO-REAF does not guarantee that a single native executable runs on every architecture. Preserve portable representations and the evidence needed for future verified lowering when policy permits. Re-realization is a new verified operation, not an assertion that an old binary is universally executable.

## 17. Linking, packaging and dependency closure

Linking consumes resolved canonical modules and symbols. It MUST NOT repeat source-level resolution. Validate imports, exports, visibility, symbol identity, ABI, relocation kind, target compatibility and required dependency closure before committing output. Reject unresolved required symbols, incompatible duplicate definitions and relocation overflow according to the owning contracts. Compute patches before mutation; a failed relocation must not publish partially patched bytes. Recompute affected digests and verification evidence after composition.

Packaging MUST preserve exact artifact identities and dependency relationships. A package manager may orchestrate retrieval and storage but MUST NOT redefine compiler artifact semantics. The Danga `ArtifactId` specification is a normative proposal, not evidence of an implemented compiler integration. Establish a reviewed adapter before sharing identity or manifest representations. Validate archive paths against traversal, absolute paths, aliasing and unsafe links. Reject conflicting entries rather than relying on extraction order. Do not implicitly fetch missing dependencies, sign, deploy or execute as a side effect of local artifact generation. Each effect requires the applicable authorization and policy.

## 18. Serialization, reproducibility and cache integrity

Use versioned schemas with explicit byte order, lengths, discriminants, canonical ordering and encoding of optional fields. Reject malformed lengths, arithmetic overflow, truncated fields and unsupported required semantics before publication. Preserve unknown optional data only when the schema permits and its presence cannot alter required semantics. Never persist Rust memory layout, pointer values or `std::hash::Hash` output as a stable wire contract. Canonical encodings require golden vectors and cross-platform round trips.

Reproducibility evidence MUST identify input digests, compiler and backend revisions, toolchain versions, dependency lock state, configuration, target description, extension snapshots, pass ordering and output-affecting environment inputs. Distinguish byte-identical reproduction from semantic equivalence. If nondeterministic metadata is necessary, define its scope and comparison policy. Cache keys MUST cover all output-affecting inputs; a cache hit must still satisfy current integrity, compatibility and trust policy. Never reuse stale verification evidence after an input or policy change. Cache publication follows the same staging and validation contract as ordinary generation.

## 19. Resource, security and failure contracts

No arbitrary universal limit on artifact count, payload size, dependencies, domains, devices or metadata is permitted. Use caller-owned configurable budgets and checked arithmetic for lengths, offsets, decompression, relocation, memory, storage, processing and concurrency. Admit work before allocation or expansion; enforce cumulative budgets during streaming. Absent policy does not mean infinite resources. Representation and platform limits must be explicit. Use Safe Rust; fallible reservation where available does not guarantee recovery from every allocator failure.

Treat external payloads, manifests, plugins and toolchain outputs as untrusted. Validate before interpretation. Avoid shell interpolation of untrusted arguments; external tool execution must use explicit authorization, controlled environment and bounded output. Do not grant runtime privileges merely because a producer is trusted. Verify authenticity and integrity separately; apply capability and security policy before loading. A successful decoder does not establish executable safety.

| Failure | Required disposition |
|---|---|
| Invalid upstream IR or missing evidence | Reject generation; preserve diagnostics |
| Unsupported format, target or required extension | Explicit unsupported outcome; no fallback |
| Resource denial or overflow | Stop safely; no partial publication |
| Cancellation | Acknowledge only after work stops or report outstanding work accurately |
| Toolchain failure | Preserve causal error; never fabricate output |
| Digest or signature mismatch | Reject or quarantine according to policy |
| Interrupted write or commit | Preserve prior durable state; recover or discard staging |
| Concurrent publication conflict | Verify existing object and resolve under storage policy |
| Consumer incompatibility | Refuse loading; permit separately authorized re-realization |

Concurrency MUST use explicit ownership of staging, immutable published objects and deterministic conflict handling. Cancellation must not refund work already consumed. Cleanup errors must not hide the primary failure. Error categories above are conceptual; map to existing structured errors rather than introducing competing enums.

## 20. Independent-first implementation and integration gates

Derive actual dependency graph before choosing file order. A candidate sequence is foundational identity/format contracts, artifact representation, metadata and manifest, portability predicates, validation, serialization, producer adapters, linking integration, storage/publication and consumer integration. This sequence is conditional on inspected dependencies; it does not prescribe new directories. Freeze independent contracts only after checking their actual consumers and compatibility. Do not modify earlier files merely to accommodate an unreviewed later interface. If a dependency conflict is discovered, stop and obtain an approved reconciliation.

For every integration edge require unit evidence, malformed input cases, cross-module conformance and failure-state tests. The artifact facade must compile with every declared child and deliberate export. A missing child or unresolved legacy adapter blocks the affected integration gate. No source, dependency, CI or release changes are authorized by this contribution document.

## 21. Mandatory verification scenarios

| ID | Scenario | Required oracle |
|---|---|---|
| AG01 | Valid verified IR | Declared output parses and matches kind |
| AG02 | Invalid or incomplete IR | No executable publication |
| AG03 | Unsupported target | Structured rejection |
| AG04 | Wrong architecture dispatch | Detected by target-specific validation |
| AG05 | Text mislabeled as native code | Rejected by format validator |
| AG06 | Truncated payload | Decode fails without publication |
| AG07 | Corrupted payload | Digest mismatch detected |
| AG08 | Valid digest, untrusted signer | Trust policy independently rejects |
| AG09 | Valid signature, invalid semantics | Semantic gate still rejects |
| AG10 | Unknown required extension | Explicit unsupported outcome |
| AG11 | Unknown optional extension | Preserved or handled by documented policy |
| AG12 | Incompatible ABI | Consumer rejects before execution |
| AG13 | Unresolved required symbol | Link fails without published result |
| AG14 | Relocation overflow | No partial patch commit |
| AG15 | Linked bytes changed | Identity and evidence recomputed |
| AG16 | Missing dependency | Explicit failure; no unauthorized network |
| AG17 | Archive traversal or conflicting path | Extraction rejected |
| AG18 | Oversized declared length | Checked admission before allocation |
| AG19 | Decompression budget exhausted | Bounded stop; staging not published |
| AG20 | Cancellation during emission | No incomplete artifact advertised |
| AG21 | Interrupted commit | Previous durable state remains usable |
| AG22 | Concurrent same-content publication | Verified deduplication or explicit conflict |
| AG23 | Identical deterministic inputs | Canonical bytes equal under declared scope |
| AG24 | Changed toolchain or target | Cache key/evidence invalidated |
| AG25 | Cross-platform canonical round trip | Same defined values and bytes |
| AG26 | Secret in environment | Not emitted into artifact or diagnostics |
| AG27 | Old artifact under changed security policy | Revalidated or refused |
| AG28 | Portable artifact on unsupported machine | Explicit infeasibility, no semantic substitution |
| AG29 | Generation succeeds but execution not tested | Report generation only |
| AG30 | New registered artifact kind | Existing contracts remain compatible; new validator exercised |

Tests MUST record fixture identities, toolchain, configuration, expected structured outcomes and actual results. Include property tests for canonical encoding and checked offsets, fuzzing of untrusted decoders, fault injection for publication, and integration tests for each claimed target. No test count alone establishes correctness. No tests were executed as part of this documentation revision.

## 22. Acceptance, maintenance and final declaration

Acceptance requires reviewed authority resolution, exact file contracts, one canonical owner per representation, validated producer-consumer edges, documented resource and security policy, explicit compatibility, verified failure behavior and evidence for every claimed capability. Reject arbitrary hardcoded architectural ceilings, unsupported format claims, hidden fallback, stale cache evidence, unsafe publication, fabricated execution results and unauthorized side effects.

Record the baseline commit, inspected paths, unavailable evidence, known defects, approved decisions, test commands and results. The current inspection covered relevant excerpts of the compiler, artifact, linking, backend and Danga contracts and matching AGENTS requirements. It did not establish complete repository conformance. Review nested instructions and full child implementations before implementation or final approval. Preserve this handbook through the approved amendment process; never silently change persistent artifact semantics.

End of `CONTRIBUTION/components/compiler/artifact_generation.md`.
