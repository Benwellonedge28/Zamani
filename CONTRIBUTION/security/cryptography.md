# Cryptographic engineering

Status: Proposed normative contribution standard

Authority: Root `AGENTS.md` and approved repository specifications.

## 1. Purpose and ownership

Owner: Approved cryptographic boundary owners.

Components MUST NOT invent cryptographic primitives or conflate checksums with authentication.

## 2. Applicability and authority

Contributors MUST inspect applicable instructions, actual component interfaces and approved designs before applying this standard. Conflicts MUST be reported; this document does not authorize implementation or policy changes.

## 3. Selection

Use reviewed implementations and documented algorithm suites appropriate to threat model and protocol. Specify key sizes, randomness requirements, nonce uniqueness, domain separation and authentication semantics. Fixed protocol constants require justification.

## 4. Lifecycle

Define key generation, storage, rotation, revocation and destruction. Fail closed on authentication failure. Support versioned algorithm agility without accepting unauthorized downgrade or ambiguous encodings.

## 5. Integration

Keep cryptographic operations behind typed interfaces; distinguish hashes, signatures, authenticated encryption and key agreement. Review dependency unsafe code and side-channel assumptions. Never claim post-quantum security without evidence for the complete protocol.

## 6. Integration and resource contracts

Use canonical types and explicit trust boundaries. Specify failure behavior, cancellation, concurrency and resource accounting where applicable. Limits MUST derive from configuration, negotiated capabilities, security policy or justified representation constraints; absence of an explicit limit does not remove physical restrictions. First-party implementation MUST use Safe Rust unless an owner-approved exception applies.

## 7. Acceptance evidence

- Known-answer and negative authentication tests pass.
- Nonce and key lifecycle invariants are verified.
- Unsupported or downgraded suites are rejected according to policy.
- Record exact revision, applicable requirements, test results and unresolved risks. Do not claim verification without evidence.

## 8. Review and change control

Design independent contracts before dependent implementations. Reconcile changes with authoritative component specifications, compatibility requirements and the repository instruction hierarchy. Documentation-only assignments MUST NOT modify executable code, dependencies or workflows.

---

## 9. Canonical architecture and inspected baseline

This extension is a proposed normative contract, not evidence of implementation or certification. Repository baseline: `86953f4af2459c3a3ebc598397e77fa47938c9af`. The inspected excerpts establish the following ownership boundaries; inspect complete files, nested instructions, dependencies and tests before implementing changes.

| Authority | Contract | Prohibited duplication |
|---|---|---|
| `src/stdlib/security/cryptography.rs` | Operation, algorithm, provider and property identities; requests, streaming interfaces and errors | Independent provider model |
| `src/stdlib/security/hashing.rs` | Hash facade, digest representation and verification | Competing hash API |
| `src/stdlib/security/signatures.rs` | Signing and verification facade | Independent key resolution |
| `src/stdlib/security/key_management.rs` | Managed key lifecycle and protected import | Raw-key public API |
| `src/stdlib/crypto` | Existing concrete cryptographic implementations, subject to inspection | Unreviewed replacement primitives |
| `src/distributed/security` | Distributed identity, authentication and authorization | Trust inferred from signatures |
| `src/zur/security` | Runtime protection and enforcement | Independent cryptographic engine |
| Compiler/backend artifact authority | Artifact encoding and integrity requirements | Cryptographic interpretation of arbitrary compiler metadata |
| Danga package and artifact authorities | Package identity, canonical content and trust policy | Implicit equivalence of digest formats |

The portable cryptography module validates identifiers by splitting on `::`; each component starts with an ASCII alphanumeric character or underscore and subsequent characters may additionally contain hyphens and dots. It rejects empty identifiers, surrounding whitespace and control characters. Preserve exact identity rather than silently folding case or substituting the syntax of standard-library CapabilityId. Reference validation is distinct from identifier validation and does not establish ownership, authenticity or permission.

The hashing facade currently names SHA-256, SHA-512, SHA3-256 and SHA3-512 implementations backed by sha2 and sha3. The open identifier model does not imply that other algorithms are implemented. HashDigest retains algorithm and bytes; construction checks nonempty bytes, while the provider validates algorithm-specific length. A constructed digest is not verified integrity evidence. Signature facade metadata currently binds algorithm, key reference and provider identity, including on verification. Cross-provider signature verification therefore requires an explicit compatible mapping or reviewed interface revision; never bypass checks to achieve portability.

## 10. Algorithm registry and negotiation

A proposed algorithm descriptor MUST bind an exact algorithm identity, specification revision, parameter set, operation class, encoding rules, security properties, implementation revision and supported usage restrictions. The descriptor is not permission or a certification. Unknown algorithm identities MAY be preserved as data but MUST NOT be executed without a reviewed implementation and applicable policy.

Selection MUST intersect mandatory requirements, policy-approved suites, verified provider capabilities, key usage and actual resource feasibility. Preferences rank only admissible candidates. A provider failure or missing accelerator MUST NOT trigger a weaker suite. Report requirement unsatisfied or unavailable according to the canonical error authority. Preserve the negotiated algorithm and parameter set in authenticated protocol context; reject mismatches and ambiguous aliases. Do not use a generic security-level label as a proof of equivalence between algorithms.

Policy MUST separate new protection, historical verification, migration and recovery. Changes to algorithm policy require authorized configuration and auditable provenance. Historical verification under an obsolete algorithm MUST NOT silently establish present-day trust. Cryptographic migration is explicit, not a hidden remote disable mechanism.

## 11. Entropy and nonce contracts

Production key generation and randomized cryptographic operations MUST receive an approved cryptographic randomness source through an explicit provider boundary. Entropy failure MUST abort the affected operation; time, process counters, ordinary simulation seeds and device identifiers are not substitute entropy. Test randomness MUST remain isolated from production constructors and configurations. Deterministic cryptographic algorithms MAY follow their reviewed specifications; reproducible compilation does not require deterministic secret generation.

Nonce requirements derive from the specific algorithm and key scope. Where uniqueness is required, demonstrate uniqueness across concurrent writers, process restart, snapshots, rollback, migration and distributed replicas. A durable counter scheme MUST reserve its values before use and reject exhaustion; random nonce schemes MUST justify their collision bounds under the configured usage budget. Never assume a successful local increment proves global uniqueness. Failed or uncertain submissions MUST NOT cause unsafe nonce reuse. Rotation MUST bind a new key version, not merely rename an old key. Tests MUST exercise concurrency, rollback and entropy failure without recording production secrets.

## 12. Key lifecycle and authorization

The inspected key_management.rs reuses CryptoAlgorithmId, CryptoProviderId, KeyReference and CryptoError. KeyPurpose, KeyUsage and KeyLifecycleState are open-world validated identifiers. Provider-defined lifecycle names MUST be mapped to documented security semantics before use; an unknown state MUST NOT authorize a protected operation. Do not introduce a competing closed lifecycle enum as a public replacement.

| Operation | Required precondition | Required evidence |
|---|---|---|
| Generate | Approved algorithm, purpose, entropy and authorization | Provider-bound reference and actual key metadata |
| Import | Explicit authorized protected input and compatible format | Validated key type and usage, no raw key returned |
| Derive | Authorized parent, domain-separated context and approved derivation | Child reference bound to intended purpose |
| Activate | Verified eligible state and policy | Provider-confirmed state/version |
| Rotate | Authorized transition, replacement compatibility | New version and documented old-version status |
| Suspend/revoke | Authorized management action | Effective scope and provider confirmation |
| Destroy | Authorized destruction and retention review | Confirmed outcome or explicit uncertainty |

A KeyReference identifies a managed object; it is neither raw key material nor a bearer grant. Resolve it only in the authorized provider scope. Authorization MUST separately cover key use, creation, import, derivation, rotation, revocation, export if separately supported, and destruction. No raw-key export shall be added to the existing public managed-key facade by this document. Imported material streams directly to the provider. Temporary buffers require minimized lifetime and reviewed clearing behavior; Safe Rust alone does not guarantee zeroization, absence of copies or protection against paging. Do not claim physical erasure of backups or remote replicas without evidence.

## 13. Operation-specific contracts

**Hashing:** bind the algorithm and exact byte domain. A checksum or digest is not authentication without an independent trusted expected value or authenticated binding. Verify expected length against the selected algorithm. Use reviewed constant-time comparisons where secret-dependent comparison is relevant; ordinary equality is not sufficient evidence of constant-time behavior. A Danga digest and HashDigest require an explicit encoding/algorithm mapping before interchange.

**Authentication and MAC:** use reviewed keyed constructions; do not substitute unkeyed hashes or invent hash concatenation schemes. Authenticate protocol context and message boundaries. Reject wrong keys, altered tags and truncated inputs under the selected specification.

**Authenticated encryption:** bind algorithm, key version, nonce and associated data. Do not expose plaintext as authenticated before successful tag verification. Streaming decryption MUST stage or quarantine unauthenticated output until the applicable authenticated unit is verified. Chunked protocols require independently authenticated framing and ordering, including termination, to prevent truncation or reordering. Failed output writes require explicit partial-output status and cleanup responsibilities.

**Signatures:** preserve distinct `cryptography::signature::sign` and `cryptography::signature::verify` operations. The existing facade requires a key reference and checks metadata against the provider and request. Invalid signatures are errors, not successful verification. Cryptographic validity alone does not establish signer trust, freshness, authorization or legal non-repudiation. Canonical signed payloads MUST bind purpose, schema revision and relevant subject identity. Do not sign ambiguous concatenations or self-referential envelopes.

**Key establishment:** distinguish key agreement and encapsulation from payload encryption, signature verification and peer authentication. Use reviewed protocol key derivation and transcript binding. Do not release raw established secrets through ordinary result metadata. Reject invalid input according to the algorithm specification, including required implicit-rejection semantics; do not introduce observable oracle behavior. A successful encapsulation is not an authenticated session.

## 14. Post-quantum migration and hybrid security

Informative references: NIST FIPS 203 (ML-KEM, https://doi.org/10.6028/NIST.FIPS.203), FIPS 204 (ML-DSA, https://doi.org/10.6028/NIST.FIPS.204), FIPS 205 (SLH-DSA, https://doi.org/10.6028/NIST.FIPS.205). These standards define key encapsulation and signature schemes; their mention does not establish Zamani implementation, certification or mandatory adoption. Inspect applicable errata before implementation.

Inventory cryptographic dependencies across transport, identity, artifact signing, package registries, backups and stored data. Prioritize migration by confidentiality lifetime, trust dependencies and exposure to future cryptanalysis. Classical signatures and key agreement must not be called quantum-resistant merely because computation runs on a QPU. Post-quantum algorithms may run on ordinary classical hardware. A hybrid protocol MUST specify an independently reviewed combiner, transcript, downgrade resistance, acceptance rule and failure handling; independently concatenating secret values or accepting either signature without an approved policy is insufficient. Parameter sizes are algorithm constraints, not arbitrary Zamani architectural ceilings.

Preservation requires versioned encoding, provenance, program-independent verification records and explicit transitions. Where appropriate, renew artifact attestations using approved algorithms while retaining original evidence and recording what was actually verified. Renewal cannot establish authenticity that was never demonstrated. No promise of perpetual confidentiality or universal future hardware support is justified.

## 15. Provider execution and failure boundaries

The following is a proposed integration sequence, not a new runtime type: validate request and encoding; resolve trusted provider and key version; check mandatory capabilities and policy; reserve resources; authorize at the protected operation boundary; invoke provider; verify output metadata and required cryptographic evidence; commit staged output; report outcome and reconcile uncertain effects.

Provider declarations are not evidence of trusted implementation. Record algorithm implementation version, configuration, verification evidence and relevant isolation assumptions. Hardware-backed operation is not automatically secure. Do not dispatch a secret to an external accelerator or service without explicit authorization and data-handling approval. Local equivalents SHOULD remain available where technically feasible.

Preserve CryptoErrorKind distinctions including InvalidParameters, RequirementUnsatisfied, CapabilityUnavailable, UnsupportedOperation, ProviderUnavailable, ProviderFailure, AuthenticationFailed, SignatureVerificationFailed, Denied, InvalidProviderResult, InputFailure, OutputFailure, Cancelled and TimedOut. Do not convert failures into empty output or success. Sanitize errors at trust boundaries, preserving machine-readable classification and nonsecret provenance. The inspected signature facade reconstructs errors with classification, operation and provider context rather than copying potentially secret-bearing sources.

A cancellation request or timeout does not prove the provider ceased processing or destroyed temporary material. Partial writes MUST be considered uncommitted until reconciled. Signing or key-generation retries MUST account for uncertain effects and transaction semantics; do not silently create or publish duplicate key identities. Reauthorize every protected retry. No shared lock should span unbounded external provider work; use owning lifecycle contracts and explicit concurrency policies.

## 16. Resources, side channels and privacy

Budget input bytes, output staging, concurrent operations, provider slots, key handles, computational work and elapsed time through canonical configurable authorities. Calculate lengths and expansion with checked arithmetic before allocation. Streaming buffers are not maximum message sizes. Respect algorithm-specific lengths, integer representation bounds and provider capabilities. Reject unsupported demands rather than truncate. Distinguish configured admission limits from physical exhaustion and cryptographic parameter restrictions.

Review timing, branch and memory-access patterns, cache leakage, faults, power and electromagnetic exposure according to the threat model. Compiler optimization and Safe Rust do not prove constant-time execution. Use reviewed primitives and validate applicable build/target combinations; statistical timing tests are supporting evidence, not proof. Never log keys, shared secrets, plaintext, entropy state or authentication credentials. Treat key identifiers and metadata as potentially sensitive. Audit only the minimum authorized data. Offline operation MUST NOT silently fetch keys or trust updates; unknown revocation freshness remains unknown, not a fabricated current trust decision.

## 17. Independent implementation and integration order

Do not create new modules solely to satisfy this contribution standard. First inspect existing definitions and tests. Freeze or reconcile identity and error contracts; define approved algorithm descriptors and encoding mappings; establish entropy and protected-key provider contracts; specify authorization and policy integration; verify primitive provider adapters; integrate hashing, signatures, encryption and key establishment facades only as applicable; integrate runtime and Danga adapters; verify lifecycle, migration and interoperability. Facades MUST NOT become primitive owners. Each implementation file requires explicit input/output types, dependencies, invariants, failure and cancellation contracts, resource accounting, security assumptions and objective tests. No first-party unsafe code without approved exception; audit dependency unsafe code independently.

## 18. Mandatory verification matrix

| Scenario | Acceptance oracle |
|---|---|
| Unknown algorithm | Preserved as data; execution rejected |
| Invalid identifier | Canonical validation rejects |
| Case change | No implicit identity equivalence |
| Wrong parameter set | Rejected before protected operation |
| Unsupported mandatory property | Requirement failure, no downgrade |
| Provider unavailable | Explicit unavailable result |
| Forged provider metadata | Invalid provider result |
| Entropy failure | No key or purported success |
| Production test RNG | Configuration rejected |
| Concurrent nonce allocation | No reuse within applicable key scope |
| Restart and rollback | No repeated nonce under same key |
| Nonce exhaustion | Explicit failure or authorized rotation |
| Wrong key purpose | Denied |
| Unknown lifecycle state | Denied |
| Revoked key | New use rejected by applicable policy |
| Unauthorized key import | No accepted key |
| Key destruction uncertain | No confirmed destruction claim |
| Known-answer hash | Exact expected bytes |
| Wrong digest length | Rejected by provider |
| Modified content | Integrity mismatch |
| Wrong MAC/tag | Authentication failure |
| Truncated authenticated stream | No committed plaintext |
| Wrong associated data | Authentication failure |
| Partial output write | No successful committed result |
| Known-answer signature | Correct verification outcome |
| Altered message/signature | Verification failure |
| Wrong signature provider metadata | Rejected by current facade |
| Untrusted signer | Valid signature does not confer trust |
| Malformed KEM input | Specification-conforming handling |
| Negotiation downgrade | Rejected |
| Hybrid constituent failure | Approved protocol acceptance rule enforced |
| Legacy verification | No automatic current trust |
| Secret-bearing provider error | Redacted public diagnostic |
| Excessive allocation request | Structured admission/resource failure |
| Cancellation in provider | No fabricated termination |
| Timeout during key creation | Uncertain effect reconciled |
| Unauthorized remote provider | No secret transfer |
| Offline stale trust | Explicit freshness limitation |
| Cross-provider migration | Only approved mappings accepted |
| Dependency update | Regression and security evidence refreshed |

Tests MUST use published vectors where available, independent interoperability fixtures, malformed and adversarial inputs, fuzzing, property tests and fault injection. Preserve exact algorithm revision and test-vector source. Include negative tests for every supported provider and enabled algorithm profile. Performance evidence must report workload, target, version, configuration and resource consumption without revealing secret values.

## 19. Review evidence and unresolved decisions

A cryptographic review dossier MUST identify the protected assets, algorithm inventory, threat assumptions, key lifecycle, entropy source, encoding specifications, provider identity and verification evidence, authorization boundaries, side-channel assessment, dependency review, migration and rollback procedure, test outcomes, unresolved risks and approving authority. Record exact repository revision and feature profile. Missing evidence blocks production-readiness claims.

The algorithm descriptor wire format, portable/distributed identity mapping, cross-provider signature policy, entropy provider selection, approved suites, hybrid protocol profiles, canonical envelope encoding, revocation freshness and output transaction adapters require explicit architectural approval. The inspected excerpts do not prove full implementation or test success. Reconcile historical runtime paths and ensure applicable nested governance before implementation. No mandatory external certification is imposed by this document, and no compliance claim is made.

## 20. Final acceptance declaration

A contribution is acceptable only when the canonical ownership and approved security requirements are preserved, dependencies and applicable implementations are reviewed, failures remain explicit, protected operations require authorization, resource consumption is accounted for and objective evidence supports each claimed guarantee. No cryptographic implementation, dependency or policy change is authorized by this documentation revision alone.

End of `CONTRIBUTION/security/cryptography.md`.
