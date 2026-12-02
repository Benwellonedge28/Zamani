# Technological and data sovereignty

Status: Proposed normative contribution standard

Authority: Root `AGENTS.md` and approved repository specifications.

## 1. Purpose and ownership

Owner: Architecture and deployment owners.

Sovereignty is control over dependencies, data and execution choices; it does not imply universal hardware support.

## 2. Applicability and authority

Contributors MUST inspect applicable instructions, actual component interfaces and approved designs before applying this standard. Conflicts MUST be reported; this document does not authorize implementation or policy changes.

## 3. Independence

Keep provider-specific behavior behind explicit adapters. Document required external services, licenses, trust roots, platform constraints and replacement paths. Avoid mandatory proprietary services where an approved independent alternative exists.

## 4. Offline operation

Specify which operations work without connectivity and which require external capabilities. Preserve local artifacts, configuration and verification material. Do not silently fall back to remote execution.

## 5. Control

Expose authorized choices for storage, execution, registry and provider selection. Preserve exportable versioned formats and migration paths. Record jurisdictional constraints where relevant without claiming universal legal compliance.

## 6. Integration and resource contracts

Use canonical types and explicit trust boundaries. Specify failure behavior, cancellation, concurrency and resource accounting where applicable. Limits MUST derive from configuration, negotiated capabilities, security policy or justified representation constraints; absence of an explicit limit does not remove physical restrictions. First-party implementation MUST use Safe Rust unless an owner-approved exception applies.

## 7. Acceptance evidence

- Offline-capable operations pass network-isolated tests.
- Provider substitution preserves declared contracts.
- Unsupported targets fail explicitly rather than misrepresenting portability.
- Record exact revision, applicable requirements, test results and unresolved risks. Do not claim verification without evidence.

## 8. Review and change control

Design independent contracts before dependent implementations. Reconcile changes with authoritative component specifications, compatibility requirements and the repository instruction hierarchy. Documentation-only assignments MUST NOT modify executable code, dependencies or workflows.

---

## 9. Normative sovereignty boundary

This extension elaborates sections 1–8; it does not supersede root AGENTS.md, approved decisions or canonical interfaces. Repository inspection baseline: `86953f4af2459c3a3ebc598397e77fa47938c9af`. The requirements below are proposed contribution requirements, not claims that every existing implementation satisfies them.

Sovereignty MUST be assessed per operation, deployment and artifact. A local user controls resources they legitimately own or administer, not resources belonging to another principal. Provider-side safety restrictions, explicit local administrator policy, credential revocation and physical emergency stops are not inherently prohibited remote-disable mechanisms. Their authority, scope and effect MUST be disclosed. A third party MUST NOT acquire an undisclosed ability to disable unrelated local computation.

## 10. Architectural authority register

| Authority | Required integration | Forbidden substitution |
|---|---|---|
| Root AGENTS.md §§49–50 | Offline-first, explicit external consent, bounded AI authority | Provider terms silently replacing repository requirements |
| `src/stdlib/provider.rs` | ProviderId, ProviderDescriptor, ProviderLifecycle and specialized operation contracts | Vendor identity as authorization or automatic initialization |
| `src/stdlib/capability.rs` | Evidence-backed capability snapshots | Declaration as reservation or permission |
| `src/stdlib/feasibility.rs` | Findings and aggregate feasibility | Preference as proof or unknown as success |
| `src/zur/security/policy.rs` | Explicit authorization, obligations and audit confirmation | Offline mode bypassing enforcement |
| Frontend semantic authority | Canonical requirements and effects | Deployment policy redefining source semantics |
| Backend and HAL authorities | Target compatibility and actual resource realization | Provider-neutral metadata as hardware proof |
| Danga package authority | Resolved dependencies, verified artifacts and explicit registry choices | Implicit registry substitution |
| Security key-management authority | Protected key references and provider-side enforcement | Raw key export as a universal portability requirement |

The last four rows identify responsibility boundaries, not newly verified file-level interfaces. Inspect their actual contracts before implementation. Historical `crate::runtime` references in provider and feasibility documentation MUST be reconciled with the actual ZUR module graph; do not create another runtime namespace to satisfy historical prose.

## 11. Operation classification and offline contract

Every externally interacting operation MUST declare whether it is local-only, locally realizable with optional remote alternatives, or inherently external. These are review categories, not a new Rust enum. A local-only invocation MUST prohibit outbound communication, including DNS, update checks, license validation, remote diagnostics, credential discovery and indirect subprocess requests. Inherently external operations MUST identify their connectivity prerequisites before dispatch. An unavailable external service MUST NOT prevent unrelated local operations.

The component contract MUST identify its local dependencies, external endpoints or endpoint selection authority, data categories, credential scope, trust roots, expected network effects and behavior when disconnected. Network admission MUST precede external effects. A cached consent record MUST NOT override current policy or expand its original scope. A user selecting an online provider does not thereby authorize arbitrary data export.

Offline support MUST distinguish installed and verified dependencies from missing dependencies. Missing material produces a structured failure or an explicit acquisition plan; it MUST NOT trigger unauthorized fetching. Local operation MUST NOT fabricate remote results, freshness, identity or hardware availability.

## 12. Provider selection and replacement

Use the existing provider contracts and specialized domain interfaces. Provider descriptors are descriptive; registration does not establish trust. ProviderLifecycle initialization and shutdown MUST be explicitly coordinated. Merely importing a module or enumerating descriptors MUST NOT activate a provider or initiate communication.

Selection MUST evaluate mandatory semantics, security, privacy, locality, compatibility and resource constraints before preferences. The inspected feasibility contract distinguishes Infeasible, Unsupported, Unknown and Feasible. Blocking findings take precedence over unsupported findings, then unknown findings; an empty or advisory-only report remains Unknown. Feasible is scoped to assessed conditions, not a reservation or guarantee of successful execution. A replacement MUST be independently admitted, verified and authorized; a failed or denied provider MUST NOT be bypassed through fallback.

A migration plan MUST identify source and destination contract versions, state representation, unsupported features, data movement, credentials, resource budgets, verification, rollback limitations and operator authorization. A migration MUST preserve mandatory effects and security semantics. If exact preservation is impossible, report the incompatibility rather than silently approximating. Provider-specific opaque state MUST be explicitly disclosed; exportability MUST NOT be claimed without a working export/import contract.

## 13. Data and key control

Data owners MUST be able to identify storage locations, processors, retention rules and authorized export paths. Local configuration MUST remain usable without a central account where the operation has no inherent external dependency. Export MUST preserve schema version, integrity and interpretation metadata while excluding credentials unless a separately authorized protected migration protocol requires them.

Non-extractable keys MUST remain non-extractable. Key portability can be achieved through authorized rekeying, provider-supported protected transfer or re-encryption; do not require raw key extraction. Key revocation MUST remain scoped to the key and affected authority. A missing remote key service MUST NOT cause plaintext fallback. Data deletion claims MUST distinguish local removal, provider-confirmed deletion, backup expiry and unresolved remote copies.

## 14. Artifact independence and preservation

A release dossier MUST bind the artifact digest to source revision, dependency closure, toolchain identity, target and ABI, relevant configuration, required capabilities, security assumptions and verification evidence. Preserve versioned formats, decoding specifications and lawful reconstruction material. A digest establishes content identity under its algorithm, not provenance or authorization. A signature requires trusted verification context; an expired or revoked credential MUST NOT silently become trusted because a system is offline.

Runtime-free AOT artifacts MUST NOT acquire a mandatory ZUR service or network dependency merely to enforce a documentation preference. Required enforcement MUST be realized by the appropriate target, operating system, linked implementation or deployment boundary. If the target cannot enforce a mandatory requirement, reject that realization. Preserve explicit distinctions between runtime-free, runtime-enabled and hybrid artifacts.

Long-term preservation MUST account for unavailable vendors, obsolete algorithms, changed formats and unsupported hardware. Migration MUST preserve original evidence and record new evidence separately. POCO-REAF is an architectural objective, not a guarantee that every historical binary will run on every future device.

## 15. Updates, licensing and remote authority

Updates MUST be explicit, integrity-verified and subject to authorized installation policy. A notification is not permission to install. No hidden expiration, remote command channel or mandatory periodic check-in may be introduced to disable otherwise independent local functionality. Legitimate external service subscriptions and hardware access restrictions MUST be documented as scoped dependencies. Do not bypass third-party licensing or access controls.

Security advisory acquisition MUST be independently configurable. Offline verification MUST identify the freshness of its trust material and report when policy requires newer evidence. Failure to obtain required evidence MUST prevent the affected protected operation, not disable unrelated operations. Local emergency policy MUST remain enforceable without a central service.

## 16. Cross-domain realization

| Domain | Required sovereignty evidence |
|---|---|
| Classical | Local execution dependencies, filesystem and network effects, target ABI |
| Quantum | Local simulator versus physical QPU explicitly distinguished; remote job consent and measurement data handling |
| HDL | Synthesis tool licensing, bitstream target compatibility, programming authorization and vendor format restrictions |
| AI | Model and weight provenance, local inference availability, prompt and training data destinations, explicit external inference consent |
| Distributed | Participant trust, placement constraints, partition behavior, scoped remote authority and reconciliation |
| Hybrid | Each partition independently satisfies mandatory locality and security constraints; cross-boundary transfers explicitly admitted |
| Embedded | Boot and update authority, local recovery, hardware resource limits and physical safety requirements |
| Future | Explicit extension contract, capability evidence and unsupported mandatory requirement handling |

A simulator MUST NOT be represented as a physical device. A local model MUST NOT silently invoke remote inference. AI agents MUST NOT alter security policy, deploy artifacts or expand authority autonomously. Source-language meaning MUST NOT depend on the identity of a commercial provider.

## 17. Resource, concurrency and failure contracts

Operational limits MUST come from effective configuration, negotiated capabilities, physical availability, policy or justified representation constraints. No arbitrary universal count of providers, devices, nodes, artifacts or keys may be imposed. Account for aggregate memory, queued work, storage, network bytes and concurrent migration staging. Reserve before expensive work; release on confirmed completion or failure. Unknown remote outcomes require reconciliation rather than optimistic release or blind retry.

Provider changes MUST use a consistent configuration and policy snapshot. Revalidate authorization and resource identity at the actual effect boundary. Do not hold registry locks across external calls. Concurrent migration MUST prevent stale writers from committing against a superseded generation. Cancellation is cooperative; a cancellation request is not proof of remote termination or deletion. A failed migration MUST preserve the last confirmed valid state where the provider supports that guarantee; otherwise report partial or uncertain outcome.

Structured failures MUST preserve canonical component error ownership and distinguish policy denial, missing local material, unsupported target, unavailable provider, insufficient resources, stale evidence, integrity failure, cancellation and uncertain outcome. These are semantic categories, not a mandate to introduce duplicate error enums. Diagnostics MUST omit secrets and disclose actionable remediation without automatically initiating external activity.

## 18. Implementation order and review dossier

Independent contracts MUST precede dependent implementations. First inventory actual component authorities and classify operation effects. Then define locality and trust requirements using existing types; freeze explicit adapter mappings; establish configuration and admission behavior; implement provider integration; verify failure paths; finally integrate release and migration evidence. Do not create speculative directories or modify executable code in this documentation assignment.

For each applicable operation, the review dossier MUST record: component and revision; operation identity and owner; locality classification; required and optional dependencies; data categories and destinations; trust roots and freshness; authorization and isolation boundary; artifact and state portability; resource and cancellation contract; failure and reconciliation behavior; verification environment and results; unresolved decisions and approval reference. The dossier is a logical record, not an approved serialization schema. Schema, storage location and role assignments require ratification before implementation.

## 19. Mandatory verification matrix

| Scenario | Required observable result |
|---|---|
| Local operation with network denied | Completes if declared local prerequisites are satisfied; no outbound attempt |
| DNS unavailable | Unrelated local operation unaffected |
| Missing offline dependency | Explicit failure; no automatic download |
| Optional update service unavailable | Existing independent functionality remains available |
| Inherently remote operation offline | Explicit connectivity failure, no fabricated result |
| Remote fallback not authorized | No remote invocation |
| Remote provider denied by policy | Alternative cannot bypass denial |
| Provider registered but untrusted | Activation rejected |
| Descriptor advertises capability without evidence | No feasibility claim from declaration alone |
| Empty feasibility report | Unknown, not Feasible |
| Mandatory locality constraint violated | Candidate rejected despite preference score |
| Provider replacement incompatible ABI | Reject or approved migration, never silent conversion |
| Provider initialization fails | No ready status; cleanup or reconciliation recorded |
| Export contains secret material | Reject or use explicitly authorized protected migration |
| Non-extractable key migration | No raw key export |
| Remote key provider unavailable | No plaintext fallback |
| Artifact digest mismatch | Reject before use |
| Offline trust evidence too stale | Affected protected operation fails closed |
| Runtime-free artifact | No undeclared runtime or network dependency |
| Unsupported physical QPU | No simulator substitution without authorization and semantic disclosure |
| AI local inference | No hidden external prompt transfer |
| AI attempts policy modification | Reject unauthorized change |
| Hybrid partition violates locality | Reject plan before transfer |
| Concurrent provider migration | Stale generation cannot commit |
| Resource exhaustion during staging | Structured failure and correct accounting |
| Cancellation after remote dispatch | Unknown until authoritative outcome established |
| Remote deletion unconfirmed | No claim of complete deletion |
| Update signature invalid | No installation |
| Remote disable instruction outside authority | No effect on independent local functionality |
| Local safety stop authorized | Applicable safety restriction remains enforced |
| Historical format unsupported | Explicit migration requirement; preserve original evidence |
| Diagnostic contains credential | Redacted or rejected before persistence/export |

Tests MUST include negative paths and observe actual network effects, not merely mock return values. Record environment, exact revision, effective policy, provider versions, evidence freshness and expected versus observed outcomes. Network-isolated tests MUST account for child processes and indirect provider calls. Do not claim passing tests from this specification alone.

## 20. Acceptance and unresolved decisions

A component MUST NOT be described as sovereignty-ready until applicable contracts, negative tests, provider substitution evidence and offline behavior are reviewed. Where external dependence is inherent, readiness requires truthful disclosure rather than impossible independence. Security exceptions MUST be scoped, justified and approved under existing governance; no exception may silently grant external control.

Before implementation, ratify the locality policy representation, network enforcement adapters, migration evidence schema, trust freshness rules and release dossier format. Confirm canonical Danga and HAL interfaces and resolve historical runtime namespace references. No new API, dependency, workflow or policy is approved by this document. Preserve original contribution requirements and record conflicts for owner review.

Final declaration: technological sovereignty means independently controlled, verifiable computation within legitimate authority and actual physical capabilities, without concealed external dependencies or fabricated guarantees.
