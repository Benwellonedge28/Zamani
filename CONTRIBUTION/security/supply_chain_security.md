# Supply-chain security

Status: Proposed normative contribution standard

Authority: Root `AGENTS.md` and approved repository specifications.

## 1. Purpose and ownership

Owner: Build, distribution and release owners.

Artifact provenance establishes origin and integrity, not automatic correctness.

## 2. Applicability and authority

Contributors MUST inspect applicable instructions, actual component interfaces and approved designs before applying this standard. Conflicts MUST be reported; this document does not authorize implementation or policy changes.

## 3. Build inputs

Record source revision, dependency resolution, toolchain, build configuration and generated inputs. Isolate untrusted build scripts with least privilege and explicit network policy. Prevent credentials entering build outputs.

## 4. Artifact integrity

Bind artifact digests to versioned provenance and authorized signing identities. Verify before installation or execution. Define trust roots, rotation and revocation; reject invalid signatures and unauthorized rollback.

## 5. Distribution

Support offline verification where required. Publish reproducibility evidence and distinguish reproducible artifacts from nondeterministic outputs. Separate build and publication authority; record release decisions.

## 6. Integration and resource contracts

Use canonical types and explicit trust boundaries. Specify failure behavior, cancellation, concurrency and resource accounting where applicable. Limits MUST derive from configuration, negotiated capabilities, security policy or justified representation constraints; absence of an explicit limit does not remove physical restrictions. First-party implementation MUST use Safe Rust unless an owner-approved exception applies.

## 7. Acceptance evidence

- Tampered artifacts and provenance fail verification.
- A release can be traced to exact inputs.
- Offline verification does not silently bypass trust checks.
- Record exact revision, applicable requirements, test results and unresolved risks. Do not claim verification without evidence.

## 8. Review and change control

Design independent contracts before dependent implementations. Reconcile changes with authoritative component specifications, compatibility requirements and the repository instruction hierarchy. Documentation-only assignments MUST NOT modify executable code, dependencies or workflows.

---

## 9. Normative expansion and repository baseline

This expansion is a proposed contribution contract, not a claim of implemented controls. Its repository baseline is commit `86953f4af2459c3a3ebc598397e77fa47938c9af`. Root AGENTS.md sections 48, 49 and 59 govern security, sovereignty and dependency admission. The inspected `.github/workflows/ci.yml` uses mutable action references, unversioned cargo-audit installation, nonblocking audit and a final gate explicitly checking formatting and test results. Build commands do not explicitly enforce locked resolution. These observations require remediation review; they do not establish compromise. Lookups of `src/backend/artifacts/mod.rs` and `crates/danga/DANGA-MASTER-DESIGN.md` failed at this baseline. Their locations and contracts MUST be resolved before implementation; absence at those paths is not absence of the subsystem.

## 10. Security objectives and trust boundaries

Every release MUST identify its source, material inputs, builder, effective configuration, output bytes and authorization to distribute. Integrity, authenticity, provenance, semantic correctness, vulnerability status and release authorization are independent claims. A signed malicious artifact remains malicious. A reproducible vulnerable build remains vulnerable. A trusted builder does not automatically authorize publication.

| Boundary | Required evidence | Failure behavior |
|---|---|---|
| Contributor to source repository | Authenticated change, scoped review and exact revision | Reject unauthorized changes |
| Registry to resolver | Source identity, resolved version and content digest | Reject substitution or ambiguity |
| Resolver to builder | Immutable input closure and effective feature graph | Reject unresolved required inputs |
| Builder to artifact store | Output digest, build identity and provenance | Quarantine unverified outputs |
| Store to publisher | Approved release intent and verified subject | Reject mismatched subjects |
| Publisher to consumer | Trusted metadata, integrity and applicable freshness | Reject invalid or indeterminate required evidence |
| Consumer to execution | Compatibility, policy, authorization and isolation | Do not execute protected operation |

Trust boundaries MUST include local processes, build scripts, procedural macros, generated source, external tools, remote runners, caches, signing providers and mirrors. The threat model MUST identify which authorities may collude and what happens when a builder, signing key or registry is compromised. No universal assumption of honest infrastructure is permitted.

## 11. Source and material admission

The build owner MUST resolve a source reference to immutable content before constructing a build plan. A branch, tag, filename or package version is a locator, not a content identity. Record submodules, generated inputs, patches, local modifications and external source material. A dirty tree MAY be used for explicitly authorized development builds, but MUST NOT be represented as the clean commit. Release policy MUST specify whether dirty inputs are permitted.

The dependency authority MUST resolve the complete applicable graph, including host build dependencies, target dependencies, feature activation, optional dependencies and code generators. Lockfile existence alone is insufficient: verify that the effective resolution matches the intended lock state. Changes to the graph require review and a new input identity. Do not silently switch registries, mirrors, algorithms or versions when verification fails.

Archive ingestion MUST validate paths, link behavior, duplicate entries, expanded sizes, file types and containment before exposing content to the builder. Resource admission MUST precede expansion. Reject paths escaping the authorized root and revalidate containment at use. Preserve evidence of rejection without copying sensitive contents into diagnostics.

## 12. Builder isolation and execution contracts

Separate source acquisition, dependency resolution, build execution, signing and publication. Each phase MUST receive only the credentials and resources needed for its purpose. Untrusted build steps MUST NOT inherit publication credentials, unrelated home directories, unrestricted network access or ambient signing authority. Isolation evidence MUST come from the actual enforcement provider, not from a configuration label.

The build plan MUST specify readable input roots, writable output roots, executable tools, environment allowlist, network policy, resource budgets and cancellation behavior. A missing required isolation capability MUST prevent execution; fallback requires independently authorized equivalent protection. Build scripts and compiler plugins are executable inputs, not passive metadata. Their effects MUST be admitted and monitored according to the threat model.

Use immutable snapshots or verified content handles where available. A path checked before execution may change; bind verification to the bytes actually consumed. External tool invocation MUST use structured arguments rather than interpolated shell commands unless shell execution is explicitly required and authorized. Record tool binary identity, not merely its displayed version.

Cancellation MUST stop admitting new work, request termination through the owning executor and reconcile outstanding effects. A timeout is not proof of termination. Do not publish outputs from cancelled, incomplete or uncertain builds. Cleanup MUST preserve forensic evidence when policy requires it and MUST NOT delete unrelated resources.

## 13. CI and verification toolchain

Workflow actions, runner images, compiler distributions and verification tools are supply-chain inputs. Release jobs MUST use reviewed immutable references or an equivalent verified content mechanism. Moving references MAY be used in explicitly designated compatibility experiments; their results MUST NOT be represented as reproducible release evidence without recording resolved identities.

For Cargo-based builds, the approved build contract MUST establish locked resolution where required and record actual feature and target selection. Offline mode MUST prohibit network activity rather than silently fetch missing material. Frozen operation combines locked and offline requirements. Do not introduce a mandatory remote service merely to verify local inputs.

The CI owner MUST distinguish required, optional, skipped, failed, cancelled and unavailable checks. A required check that continues after failure MUST still propagate its actual outcome into the release decision. A successful aggregate job cannot substitute for missing underlying evidence. Audit databases and scanners MUST record identity, version, coverage and freshness; an unavailable database is not a clean scan. Proposed changes to existing CI gates require separate authorization.

## 14. Provenance and inventory

The provenance record MUST bind the exact output digest to the source snapshot, dependency closure, toolchain identities, build recipe, target, effective configuration, builder identity and execution outcome. Record schema version and canonical encoding. Exclude credentials and unrelated personal information. Unknown mandatory fields or unsupported schema versions MUST prevent acceptance; optional extensions MAY be retained without interpreting them as trusted claims.

The software bill of materials MUST identify components actually included or used in the relevant build, with relationships and scope. Distinguish runtime components from build-only tools, generated inputs and external services. A manifest listing direct dependencies is not a complete SBOM. Document incomplete discovery and unresolved identities. SBOM formats and provenance envelopes MUST be selected through approved interoperability contracts; no specific external service is mandatory.

Provenance generation MUST occur from authoritative build observations, not from untrusted caller assertions. Bind each subject independently when multiple outputs exist. Verify the association between provenance and actual output bytes before signing. A provenance signature MUST NOT be copied to another artifact, even if filenames and versions match.

## 15. Signing and publication

Signing authority MUST be separate from ordinary build authority. Sign only an approved immutable release subject and its canonical metadata. The key-management authority owns key lifecycle and signing authorization; the cryptographic provider owns algorithm implementation and verification. No private key material belongs in ordinary manifests, logs or cache keys.

Publication MUST bind a release intent to destination, namespace, version, subject digest and applicable policy. Revalidate authorization at the protected publication boundary. A previously approved build is not a reusable publication grant. Use the transaction authority to record intent before external effects. On uncertain remote outcomes, reconcile using authoritative receipts or queries before retrying. Do not promise rollback of irreversible publication.

Consumers MUST verify content, signature, signer trust, scope, compatibility and applicable freshness before installation or execution. A mirror may distribute identical bytes without becoming a signing authority. Reject unauthorized rollback according to the configured version and trust policy; intentional recovery to an older release requires explicit authorization and documented risk. Do not silently replace a revoked release with an unrelated package.

## 16. Reproducibility, cache and long-term preservation

Reproducibility claims MUST specify equivalence: byte-identical, semantic, numerical or statistical. For byte identity, compare actual output digests from independently executed builds under the declared input contract. Semantic or statistical equivalence requires its own approved verification procedure and MUST NOT be advertised as byte reproducibility. A matching digest is not proof that the compiler is correct.

Cache lookup MUST bind all output-affecting inputs and relevant policy. Cache entries are untrusted until integrity and provenance checks succeed. Cache hit does not bypass authorization, compatibility or current trust requirements. Publish cache entries only after successful verification and atomic commit. Partial writes, stale leases and concurrent writers MUST be reconciled through the storage authority. Quarantine corrupt entries and preserve safe diagnostic references.

POCO-REAF preservation MUST retain sufficient material and versioned contracts to reconstruct or verify artifacts without mandatory access to the original vendor. Archive toolchain descriptors, source closure, recipes, provenance and verification evidence subject to licensing and privacy. Cryptographic migration MUST preserve historical evidence while distinguishing historical validity from present acceptance. Offline verification MUST disclose trust-data age and unresolved revocation status. No promise of perpetual availability or unconditional future execution is permitted.

## 17. Cross-domain integration and ownership

| Authority | Supply-chain contract |
|---|---|
| Frontend and semantic analysis | Validate generated source and imported syntax without trusting generator identity |
| Compiler and IR verification | Preserve semantic obligations and verify transformed representations |
| Backend artifact authority | Own artifact encoding, identity, manifest and compatibility contracts |
| Danga resolution and build orchestration | Own resolved material graph, immutable plan and build lifecycle |
| Danga registry and publication | Own distribution transactions and authoritative receipts |
| Standard-library security | Own portable cryptographic and key-management contracts |
| ZUR and distributed security | Enforce protected operations, trusted context and isolation |
| ZHAL and domain providers | Supply actual target capability and hardware evidence |
| CI and release owners | Collect independent verification and authorize release under policy |

Quantum workloads MUST bind circuit, calibration assumptions and provider transformations where relevant; physical measurement results are not reproducible binary artifacts. HDL releases MUST bind synthesis inputs, constraints, tools and bitstream target compatibility. AI releases MUST identify model weights, preprocessing, training or acquisition provenance where available, and executable extensions; model provenance does not establish output correctness. Runtime-free AOT artifacts MUST be verifiable without forcing ZUR into the executable. Future domains MUST declare their material and output equivalence contracts before claiming supply-chain compliance.

## 18. Resource management, failures and privacy

No arbitrary language-wide ceiling on dependencies, artifact sizes, graph nodes, signers or providers is introduced. Effective budgets MUST derive from invocation policy, resource availability, negotiated capabilities and representation constraints. Use checked arithmetic for aggregate byte counts and graph sizes. Prefer streaming hashing and inventory traversal; reserve storage before expansion. Distinguish resource exhaustion from malformed input and invalid integrity evidence. Incomplete verification MUST NOT become successful verification.

Security errors MUST retain stable classifications and safe causal context. Distinguish unsupported algorithm, invalid signature, unknown signer, expired trust evidence, content mismatch, denied operation, resource exhaustion, cancelled work and uncertain publication. Redact secrets and sensitive paths from public reports. Local audit records and external telemetry are separate; exporting evidence requires explicit authorization. No hidden remote-disable mechanism is introduced by revocation or trust policy. Local user-controlled policy determines acceptance subject to applicable security requirements.

## 19. Implementation order and evidence dossier

Independent contracts MUST precede adapters and orchestration. First reconcile canonical identities, digest and schema contracts. Then establish material inventory, provenance and policy interfaces. Next implement verified acquisition, isolated execution, artifact verification and storage adapters. Integrate signing and publication only after these dependencies are verified. Finally integrate release gates and consumer verification. This is a dependency order, not authorization to create new files or duplicate existing authorities.

A proposed release evidence dossier contains: schema revision; source snapshot identity; resolved material graph reference; builder and toolchain identities; target and recipe identity; output subject digests; SBOM and provenance references; verification outcomes; signing and publication authorization references; trust freshness; exceptions and residual risks. The owning design MUST ratify encoding, persistence, retention, access control and migration before implementation. Missing required evidence blocks release; unavailable optional evidence is explicitly recorded.

## 20. Mandatory acceptance scenarios and review gates

| Scenario | Required observable outcome |
|---|---|
| Source tag changes after planning | Build uses verified snapshot or fails |
| Dirty source represented as clean | Release rejected |
| Dependency bytes differ from lock evidence | Integrity failure |
| Transitive build dependency omitted | Inventory incomplete; required gate fails |
| Registry substitutes source identity | Rejected |
| Offline material missing | Explicit offline failure, no network |
| Archive escapes destination | Rejected before exposure |
| Expanded archive exceeds budget | Resource failure without partial acceptance |
| Build script requests publication secret | Denied |
| Required isolation unavailable | No protected build execution |
| Tool binary differs from descriptor | Rejected |
| Input changes between check and use | Revalidate or fail |
| Build cancelled with worker still running | Uncertain state, no release |
| Required CI audit fails but job continues | Release gate fails |
| Advisory database unavailable | Unknown status, not clean |
| Provenance subject digest differs | Rejected |
| Unknown mandatory provenance schema | Unsupported, no acceptance |
| SBOM missing required component | Incomplete evidence |
| Valid signature from unauthorized signer | Denied |
| Signing request changes destination scope | Reauthorization required |
| Publication response lost | Reconcile before retry |
| Mirror serves altered bytes | Integrity failure |
| Unauthorized downgrade | Rejected |
| Cache entry tampered | Quarantine and no reuse |
| Concurrent cache write interrupted | No partial committed entry |
| Rebuild differs in bytes | Byte-reproducibility claim fails |
| Statistical result matches tolerance | Only declared statistical claim accepted |
| Offline trust data stale | Explicit policy outcome, no fabricated freshness |
| Unsupported target bitstream | No device programming |
| AI model provenance valid but output invalid | Output verification fails independently |
| Evidence contains secret | Redact and investigate exposure |
| Unknown future-domain mandatory obligation | Reject until supported |

Review gates MUST cover scope and threat model, input closure, build isolation, output verification, signing authorization, publication reconciliation and consumer verification. Every gate MUST cite exact revision, applicable policy, actual evidence and responsible reviewer. Exceptions require explicit scope, rationale, compensating controls, expiry and approval; they cannot override non-waivable security invariants. Documentation review is not execution evidence. No release may be declared production-ready merely because this chapter exists.

---

End of normative expansion — `CONTRIBUTION/security/supply_chain_security.md`.
