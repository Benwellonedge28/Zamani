# Privacy engineering

Status: Proposed normative contribution standard

Authority: Root `AGENTS.md` and approved repository specifications.

## 1. Purpose and ownership

Owner: Data-processing component owners.

Privacy requirements apply to local and remote processing; local storage alone does not establish privacy.

## 2. Applicability and authority

Contributors MUST inspect applicable instructions, actual component interfaces and approved designs before applying this standard. Conflicts MUST be reported; this document does not authorize implementation or policy changes.

## 3. Data inventory

Record data categories, purposes, recipients, retention, storage locations and user controls. Minimize collection and default to local processing where feasible. Do not introduce undisclosed telemetry.

## 4. Processing

Require explicit authorization for optional external transfers. Separate operational diagnostics from user content; redact sensitive fields and avoid stable tracking identifiers without justification.

## 5. Lifecycle

Define deletion, export and retention behavior including caches, backups and derived artifacts. Document limitations and applicable policy. Test privacy behavior in offline and failure modes.

## 6. Integration and resource contracts

Use canonical types and explicit trust boundaries. Specify failure behavior, cancellation, concurrency and resource accounting where applicable. Limits MUST derive from configuration, negotiated capabilities, security policy or justified representation constraints; absence of an explicit limit does not remove physical restrictions. First-party implementation MUST use Safe Rust unless an owner-approved exception applies.

## 7. Acceptance evidence

- Network-disabled operation does not trigger unauthorized transfers.
- Diagnostics exclude sensitive content by default.
- Retention and deletion behavior match the documented contract.
- Record exact revision, applicable requirements, test results and unresolved risks. Do not claim verification without evidence.

## 8. Review and change control

Design independent contracts before dependent implementations. Reconcile changes with authoritative component specifications, compatibility requirements and the repository instruction hierarchy. Documentation-only assignments MUST NOT modify executable code, dependencies or workflows.

---

## 9. Normative privacy architecture and authority boundaries

The following requirements extend sections 1–8. They remain proposed until approved under the repository governance process. Baseline inspected: commit `86953f4af2459c3a3ebc598397e77fa47938c9af`, root AGENTS sections 49–50, and introductory contracts of `src/stdlib/context.rs` and `src/distributed/observability/tracing.rs`.

Privacy MUST address authorized but excessive processing as well as unauthorized disclosure. Encryption, local execution, authentication and Safe Rust are useful controls but none independently proves privacy. A privacy claim MUST identify the affected people, data, recipient, purpose, execution mode, adversary assumptions and verification evidence. The design MUST consider inference, correlation, retention and secondary use, not just direct disclosure. A public source file can still contain personal information. A pseudonym can still identify a person through linkage. A digest is not automatically anonymous, especially for small or predictable input spaces.

| Authority | Required integration | Forbidden responsibility transfer |
|---|---|---|
| Frontend and semantic analysis | Maintain declared data and effect semantics | Decide consent from syntax alone |
| ZUIR and compiler | Preserve required restrictions through transformations | Remove privacy-relevant effects as an optimization |
| Backend and ZHAL | Enforce target and provider feasibility constraints | Claim confidential execution from a capability name |
| ZUR security and policy | Authorize protected effects and verify required obligations | Treat consent as an unrestricted execution grant |
| Standard-library operation context | Carry scoped service references and descriptive metadata | Become a secret store or consent authority |
| Distributed transport | Apply authorized recipient and transport constraints | Treat correlation identity as authentication |
| Distributed observability | Generate scoped operational observations | Collect execution payloads or infer permission to export |
| Danga | Bind build inputs, cache scope and publication authority | Publish private sources as incidental provenance |
| AI subsystem | Constrain model inputs, retrieval, outputs and tool effects | Infer consent from generated text |
| Deployment data owner | Define purpose, retention and authorized recipients | Override mandatory repository security invariants |

These are responsibility boundaries, not new modules or proof that every implementation exists. Locate actual owning files before introducing a new contract. Resolve inconsistent identities or legacy paths with the approved architecture instead of copying competing implementations.

## 10. Data inventory and processing graph

Every applicable component MUST document a revision-bound inventory, including inputs, derived data, intermediate representations, outputs, caches, crash artifacts, metrics, identifiers, backups and provider copies. Inventory MUST include negative declarations where a category is deliberately never collected. Unknown data lineage prevents an unconditional privacy claim.

For each processing edge identify source, destination, operation, purpose, data fields, sensitivity, principal, authorization basis, transport protection, persistence, retention authority, permitted onward recipients and deletion semantics. Mark cross-process, cross-tenant, cross-device and external-service boundaries separately. An extension added by a provider is a new edge, not implicitly covered by the original request. A change to a schema, recipient, purpose or retention policy requires review of affected edges before release.

A proposed inventory record consists of a stable component reference, schema revision, data-category identifier, field paths, origin, transformation references, purpose identifiers, recipient constraints, local/external classification, retention trigger, deletion method, authorization reference and evidence references. Use canonical identities; the record itself MUST contain no raw user data or credentials. Persistent encoding and identity ownership require approval. Unknown mandatory privacy classifications MUST prevent the affected transfer; unknown optional descriptive metadata MAY be retained only within its approved scope.

## 11. Purpose and consent enforcement

A processing purpose MUST be sufficiently narrow to determine whether a particular field, recipient and action are necessary. Authorization to compile a project does not authorize its publication, remote analysis, telemetry upload, model training or sharing with another tenant. Separate deliberate external operations from optional secondary collection. For automated pipelines bind externally authorized effects to the actual immutable operation intent, not an editable display label.

For optional external processing, explicit consent MUST be obtained before dispatch. The decision must convey categories of data, recipient or recipient class, purpose, duration or termination condition, relevant retention and material consequences of refusal. A denial or absent decision MUST NOT silently switch to another external recipient. If local execution is supported, offer that path without hidden network dependencies. If external processing is inherent, report the requirement before performing it. Consent must not be confused with authentication, capability availability or policy authorization.

The proposed consent record binds decision identity, authorized principal, purpose, data scope, destination scope, effective interval, policy revision and revocation authority. It must be validated by the owning service. A local boolean is not a distributed consent receipt. Do not serialize a borrowed runtime permit as a consent grant. Existing policy and authorization contracts retain authority; no new evaluator is implied.

At the protected boundary resolve the current purpose and recipient, minimize payload, validate consent where required, enforce applicable policy and obligations, verify recipient trust and isolation, reserve resources, then transfer. Any preceding operation that itself discloses data requires its own authorization. Recheck scope when a queued operation resumes, a destination changes, or a retry occurs. Record outcomes without copying the payload. Withdrawal prevents future optional processing under the withdrawn grant; it does not prove previously delivered copies have disappeared.

## 12. Local-first and external communication

Components MUST make deliberate network effects visible. Initialization, module import, parsing, formatting, local compilation, cache lookup and help commands MUST NOT trigger unrelated telemetry, registration, update polling or remote identity validation. Offline mode must prevent network access across nested providers and subprocesses, not merely disable one HTTP client. If an operation inherently needs a network, fail with a structured explanation rather than attempting an unapproved connection.

A network adapter MUST receive explicit effective policy and authorized destination scope. Resolve aliases and redirects under the same constraints, validate endpoint changes at use, and reject fallback to an unknown recipient. DNS requests and connection metadata can disclose information before an application payload is sent; account for them in the operation contract. No hidden background retries after consent withdrawal. Local caches must remain scoped even when network access is unavailable. A stale remote observation must retain freshness metadata and cannot become evidence of current remote state.

Offline tests MUST exercise configuration, subprocesses, plugins, dependency resolvers and provider adapters with observable network denial. A successful test under a mock transport alone does not prove absence of OS-level connections. Document the isolation harness, covered execution paths and exclusions. Neither the privacy standard nor offline mode creates a remote-disable mechanism.

## 13. Operation context and information propagation

The inspected `OperationContext` contract is an immutable shared envelope; typed extensions are process-local and not implicitly transmitted or persisted. Its documentation explicitly distinguishes descriptive metadata from authorization. MUST preserve that distinction. A shared `Arc` extends lifetime; it does not delimit disclosure or enforce erasure. Child-context construction MUST NOT be used to grant broader secret access or silently add an external exporter.

Only the minimum non-sensitive operational metadata belongs in component, operation and scope descriptions. Opaque references can themselves reveal project or user associations; classify them. Attach a narrow service reference rather than raw credentials. A receiver must authenticate authority independently of extension presence. Cross-process serialization requires an explicit versioned adapter with allowlisted fields, validation, recipient-specific authorization, and a documented failure mode. Never serialize Rust TypeId as a portable extension identity. Do not infer that a missing extension means unrestricted permission.

## 14. Diagnostics, tracing and auditing

The inspected distributed tracing contract owns sampling, span lifecycle, transport-extension propagation and injectable exporters. `TRACE_CONTEXT_EXTENSION` is `zamani.tracing.context`. Received trace context is correlation data only. Export is documented as best effort unless the exporter establishes stronger delivery; local span completion is not durable audit confirmation. Required security audit obligations MUST remain separate from optional tracing.

Design log schemas before implementation. Allowlist event codes, phase, bounded counts and non-sensitive scoped identifiers. Exclude keys, access tokens, raw payloads, private source fragments, prompts, model outputs, absolute private paths, environment dumps and unnecessary personal identifiers. Redact at event construction and verify again at the sink boundary; sanitizing only the formatted message leaves structured attributes exposed. Validate external error codes, do not forward opaque provider text by default. Escape control sequences for presentation. Correlation and sampling cannot expand consent scope. Turning off export MUST NOT disable mandatory authorization or audit enforcement.

Local sensitive diagnostics, where justified, require separate authorized access, storage protection and retention. Avoid stable cross-session tracking identifiers unless the purpose specifically requires them. Aggregation must consider small groups and linkage. Noise or sampling alone is not a claim of differential privacy; such claims require a specified privacy definition, parameters, composition accounting and tested implementation.

## 15. Storage, retention and deletion

Each store MUST identify the authoritative owner and scope, data-at-rest protection, key owner, access rules, indexes, replicas, temporary files, cache keys, retention triggers, legal or policy holds, and restoration behavior. No universal retention duration: derive the effective period from approved purpose, applicable policy and operation requirements. A missing retention rule is not permission for indefinite collection. Retention of portable program artifacts need not entail retention of private runtime inputs or identity linkage.

Deletion must specify logical removal, physical reclamation, replica convergence, backup aging and external provider confirmation separately. A successful local delete is not confirmed remote erasure. Cryptographic erasure claims require evidence that all applicable keys and recoverable key copies are rendered unavailable and that plaintext copies are addressed. Do not guarantee secure overwrite on storage devices that cannot provide that guarantee. Preserve lawful mandatory holds through a narrowly scoped, access-restricted exception. Report pending or failed deletion rather than pretending completion.

Indexes, derived artifacts, caches and exports MUST be included in the deletion graph. Backup restoration must reapply effective deletion and revocation records before exposing restored data. Use durable intent and idempotent reconciliation for multi-store operations. Prevent a delayed writer from recreating data after deletion by checking the current generation or authoritative fence before commit. Shared content-addressed objects require reference-aware reclamation; deleting one tenant's reference must not expose or destroy another tenant's authorized artifact. Deduplication must not become a cross-tenant existence oracle.

## 16. Domain-specific processing contracts

| Boundary | Required privacy evidence |
|---|---|
| Classical | Bounds and isolation for memory, file I/O, serialization, debug access and process inheritance |
| Quantum | Explicit circuit, parameter, calibration and measurement disclosure scope; distinguish simulated state from actual accessible observations |
| HDL | Protect design source, netlists, bitstreams, device identifiers and synthesis reports; disclose external tool inputs |
| AI | Inventory prompts, retrieval context, embeddings, checkpoints, fine-tuning data, outputs and tool requests; prohibit unauthorized training and secondary reuse |
| Hybrid | Preserve constraints at every domain transition, including intermediate classical readout and fallback |
| Distributed | Authenticate actual recipients; enforce tenant and placement scope at dispatch, replica creation, migration and retry |
| Embedded and edge | Document local sensor collection, offline buffering, debug interfaces and physical access assumptions |
| Future extensions | Require explicit data-flow and effect adapters; unknown mandatory privacy constraints block execution |

Quantum computation is not inherently confidential. A provider may observe circuit structure or metadata even where quantum state access is limited. A confidential-computing capability declaration is not attestation. An attestation claim must identify the measured workload, trusted verifier, freshness, platform assumptions and excluded side channels. AI-generated privacy classifications or redactions require validation and cannot authorize disclosure. Model weights and embeddings may retain information about training or retrieval data; deletion promises must account for feasible remediation and disclose unresolved limitations.

## 17. Concurrency, cancellation and resource admission

Privacy enforcement must remain correct under concurrent export, consent withdrawal, retention cleanup, cancellation, retries and failover. Bind dispatch to an immutable authorized intent and versioned policy context. Define the linearization boundary for accepting new processing and stopping further processing. Where external effects cannot be atomic with policy checks, specify the exposure window, provider-side enforcement, reconciliation and residual risk. No lock spanning an unbounded provider call solely to simulate transactional safety.

Resource limits for inventories, export queues, audit storage, redaction work, payload sizes and retention jobs MUST derive from configuration, provider contracts and actual capacity. Admission uses checked arithmetic and accounted reservations; streaming mechanisms must bound buffered data. On exhaustion, disable or reject optional collection rather than silently enabling less restrictive storage. Mandatory audit failure blocks the protected effect where required. Cancellation must release temporary resources and stop new authorized work where possible, but it does not imply remote termination or erasure. Reports shall distinguish confirmed completion, pending reconciliation and unknown outcome.

## 18. Verification matrix

Each scenario below requires a test fixture, exact revision, policy configuration, observed side effects and expected structured result. Use synthetic data and controlled recipients; never copy real credentials into fixtures. A test labelled not applicable requires an explicit rationale.

| ID | Scenario | Required outcome |
|---|---|---|
| PRIV-01 | Offline local compile | No external connection or queued upload |
| PRIV-02 | Offline provider-only operation | Structured unavailable result before network access |
| PRIV-03 | Consent absent | Optional export not dispatched |
| PRIV-04 | Consent denied | No alternative external recipient selected |
| PRIV-05 | Consent withdrawn before dispatch | Queued transfer blocked |
| PRIV-06 | Recipient changed | New authorization required |
| PRIV-07 | Redirect out of scope | Connection or transfer rejected at boundary |
| PRIV-08 | Provider timeout after dispatch | Outcome unknown; reconcile without blind retry |
| PRIV-09 | Forged trace identity | No authentication or isolation grant |
| PRIV-10 | Secret in tracing attribute | Excluded or rejected before export |
| PRIV-11 | Sensitive provider error | Stable sanitized error only |
| PRIV-12 | Exporter failure | No fabricated durable receipt |
| PRIV-13 | Mandatory audit failure | Protected effect blocked |
| PRIV-14 | Typed context extension | No implicit serialization |
| PRIV-15 | Child context | No privilege expansion |
| PRIV-16 | Private source in build log | No unauthorized disclosure |
| PRIV-17 | Private package cache | No cross-tenant existence leak |
| PRIV-18 | Cache eviction | Scoped references and retention respected |
| PRIV-19 | Backup restoration | Deletion records applied before exposure |
| PRIV-20 | Replica deletion timeout | Pending state reported |
| PRIV-21 | Concurrent write after deletion | Stale generation rejected |
| PRIV-22 | Deletion under hold | Restricted retention and explicit status |
| PRIV-23 | AI prompt injection | No unauthorized tool transfer |
| PRIV-24 | AI training opt-out | No secondary training data route |
| PRIV-25 | Embedding export | Scope checked independently |
| PRIV-26 | Quantum circuit submission | Authorized payload and recipient only |
| PRIV-27 | HDL remote synthesis | Design disclosure separately authorized |
| PRIV-28 | Hybrid fallback | Privacy requirements maintained |
| PRIV-29 | Unknown future constraint | Affected operation rejected |
| PRIV-30 | Resource exhaustion | No unbounded collection or silent export |
| PRIV-31 | Cancellation during upload | No claim of confirmed remote deletion |
| PRIV-32 | Small-group aggregation | Linkage risk evaluated |
| PRIV-33 | Repeated deterministic build | No private runtime payload in provenance |
| PRIV-34 | Revoked grant after restart | No resurrection of authority |
| PRIV-35 | Local diagnostic mode | Access and retention separately enforced |
| PRIV-36 | Unknown schema field | No unreviewed sensitive field propagation |

## 19. Independent implementation contracts and review gates

The following logical implementation units are proposed, not prescribed new paths. First inspect existing owners and approved file contracts. Establish the inventory schema, classification semantics and error mapping independently; then freeze purpose/recipient policy adapters and effective consent resolution; next implement redaction and local storage lifecycle contracts; then connect export and provider adapters; finally validate cross-domain integration and recovery. Each unit MUST specify dependencies, public types, validation, cancellation, concurrency, ownership, compatibility, diagnostic behavior, resource accounting and acceptance evidence before code is written. Safe Rust remains mandatory unless an approved exception applies.

Review gates: design (complete processing inventory and threat assumptions); implementation (canonical owners and enforcement boundaries); integration (actual effects observed under offline, denial and failure conditions); release (approved policy, evidence and documented residual risks); maintenance (review changes to recipients, data schema, models, providers, retention and trust). A green compilation or unit-test run alone cannot satisfy release privacy requirements. Evidence must distinguish inspected code, tested behavior, provider statements and independently verified guarantees.

Proposed dossier fields: component revision, inventory revision, purpose registry reference, authorized recipient policy, retention contract references, threat model, applicable controls, test evidence, known exclusions, residual risk owner and approval status. Do not embed personal data in the dossier. Persistent encoding, consent authority, classification mapping, redaction ownership and distributed deletion coordination remain architectural decisions requiring ratification. Legal obligations depend on deployment jurisdiction and processing roles; this document does not establish legal compliance.

Informative reference: [NIST Privacy Framework 1.0](https://doi.org/10.6028/NIST.CSWP.01162020), a voluntary privacy-risk management framework. Zamani's repository authorities govern normative requirements; no external service or automatic compliance claim is introduced.

## 20. Final declaration

Privacy MUST be a verifiable property of the documented processing boundaries, not a marketing claim. POCO-REAF portability MUST preserve mandatory privacy constraints or report incompatibility. No component may silently exchange privacy for throughput, convenience, provider availability or autonomous adaptation. Documentation changes do not authorize executable modifications. This extension is proposed and requires repository review before normative adoption.
