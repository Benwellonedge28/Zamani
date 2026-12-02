# Runtime isolation

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. This document does not authorize source changes or restructuring. Inspect actual manifests, source, module declarations, interfaces and tests before implementation.

## 2. Responsibility

Enforce execution-context separation and scoped authority at runtime boundaries.

## 3. Interface contract

- Inputs: Execution identity, capability grants, isolation policy and resource context.
- Outputs: Authorized operation or structured denial with safe diagnostic.
- Define ownership, preconditions, postconditions, invariants, versioning and structured errors in approved file-level contracts.
- Exact signatures and imports MUST derive from inspected authoritative interfaces.

## 4. Domain-specific engineering requirements

Treat artifacts, inputs, extensions and external responses as untrusted until validated. Define the threat model, trust boundaries and protected assets. Default to denial for capabilities not granted. Bind grants to the intended execution context, operation and resource scope; validate authority at the point of use rather than relying solely on admission checks.

Separate execution contexts, handles, memory, storage and external effects according to the approved isolation model. Prevent confused-deputy behavior by propagating caller authority explicitly. Define delegation, revocation and outstanding-operation semantics. Avoid ambient authority and unrestricted host access. Safe Rust is not a substitute for sandboxing or process isolation.

Resource accounting must prevent one context from consuming another context’s allocation or starving shared services beyond the approved policy. Apply backpressure and cancellation without exposing cross-context data. Diagnostics and telemetry must not disclose secrets or unrelated tenant state.

Document platform-specific isolation guarantees and residual risks, including side channels and shared infrastructure. If a required isolation property cannot be enforced on a target, reject execution or require an explicitly authorized alternative; never silently downgrade security.

## 5. Safety and resource policy

First-party implementation MUST use Safe Rust unless an explicitly owner-approved audited exception applies. Reuse canonical identities. Resource budgets MUST derive from configuration, capabilities, authorization or justified representation constraints. No arbitrary architectural ceilings. Define checked arithmetic, resource exhaustion handling, cancellation, backpressure and deterministic behavior where applicable.

## 6. Integration and compatibility

Document actual producers, consumers, exact paths, allowed and forbidden dependencies, version negotiation and failure propagation. Isolate platform-specific representations behind approved adapters. Review affected consumers before changing shared interfaces. Preserve unknown extensions safely or reject them explicitly. Do not silently weaken semantics to obtain compatibility.

## 7. Verification and acceptance

Test cross-context handle misuse, denied capabilities, delegation and revocation, malformed artifacts, resource contention and diagnostic leakage. Record residual risks and target-specific limitations.

Evidence MUST identify the reviewed commit, test configuration, expected and observed results and unresolved failures. Planned tests are not passing evidence. Unsupported features MUST NOT be represented as operational.

## 8. Implementation sequence and review

Resolve foundational identities, errors, types, configuration and interfaces before dependent algorithms and integration adapters, following the actual dependency graph. Approve file-level contracts before implementation. Record unresolved decisions and block affected work. Documentation-only assignments MUST NOT change source, manifests or workflows.

## 9. Repository-grounded authority register

Baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. This extension specifies proposed mandatory contribution gates, not evidence of implemented security. Root AGENTS and approved designs take precedence. Relevant excerpts of the following authorities were inspected; child implementation and nested instruction verification remains mandatory before source changes.

| Authority | Owns | Must not be substituted by |
|---|---|---|
| `zur::policy` | Operational policy descriptions and validation | Authentication or actual enforcement |
| `zur::config` | Service activation and operational budgets | A permission grant |
| `zur::security::permissions` | Runtime authorization integration | A new principal database |
| `zur::security::policy` | Authorization result, obligations and audit enforcement | A policy definition engine |
| `zur::security::isolation` | Provider-neutral isolation establishment and verification | A second runtime or OS sandbox |
| `distributed::security` | Canonical distributed security integration | Session labels |
| `stdlib::security` | Shared security authorities | Runtime-specific duplicate cryptography |
| `zur::execution::session` | Session lifecycle and references | Physical isolation proof |
| `zur::ids` | Runtime session and execution identities | Unvalidated strings |
| `zur::execution::artifact` | Runtime artifact validation boundary | Manifest presence alone |
| Compiler/backend artifacts | Artifact identity, manifests and provenance | Runtime-created competing formats |
| `zur::resources::lease` | Operational resource leases | Permission receipts |
| `classical::memory::allocation` | Allocation ownership and accounting | Session-local duplicate counters |
| `quantum::memory` | Quantum state and resource contracts | Host memory assumptions |
| Platform/provider adapters | Actual isolation realization and evidence | Configuration flags |
| `stdlib::context` | Operation context and cancellation observation | Global ambient authority |

`src/zur/isolation/mod.rs` and `src/zur/core/policy.rs` were absent at the inspected commit. Do not create them merely to match a conceptual diagram. The security root declares `permissions`, `policy`, and `isolation`; its documentation describes a dedicated `code_integrity.rs` as future work. Verify the actual artifact-validation path before relying on integrity guarantees. Do not declare missing modules or claim security coverage from facade declarations.

## 10. Threat model and protected assets

Every implementation contract MUST enumerate trusted components, untrusted inputs, principals, assets, permitted effects and attacker capabilities. Consider malicious workloads, compromised or stale providers, unauthorized peer sessions, malformed artifacts, replayed evidence, resource exhaustion, confused deputies, concurrent revocation and accidental disclosure. Protect program data, credentials, code, memory, output references, service handles, physical reservations and audit records. Explicitly distinguish local trusted workloads from mutually untrusted workloads and remote providers. The threat model MUST state whether host administrators, firmware, physical access, timing leakage and shared hardware are within scope. Unsupported threat assumptions MUST NOT be concealed behind a generic secure flag.

## 11. Authorization and effective policy

The operational policy model is descriptive, not an authorization authority. Unknown policy extensions MUST NOT grant permission. A preference for AOT, JIT, adaptive execution or fallback MUST NOT weaken required controls. Resolve mandatory semantic requirements, deployment restrictions and explicit grants through their owning authorities; conflicting mandatory requirements block execution. An authenticated principal is not automatically authorized. A capability declaration describes ability, not permission.

For each protected operation, bind the decision to authenticated subject, action, resource, execution context and applicable policy revision. Verify scope and freshness at the point of effect. Do not accept caller-controlled diagnostic metadata as authority. Delegation MUST be explicitly allowed and no broader than the delegator's effective scope. A receipt is evidence for its authorized operation, not a permanent grant. Mandatory obligations and audit confirmation MUST be satisfied before effects; failure or uncertainty blocks the operation. Providers MUST enforce their own applicable boundaries independently.

## 12. Isolation lifecycle and evidence

The following is a proposed conceptual lifecycle, not a new Rust enum or replacement for the existing provider contract:

1. Resolve the requested controls and their mandatory or optional status.
2. Validate context, policy, authorization and applicable artifact evidence.
3. Select an explicitly supplied compatible isolation authority through existing planning and provider interfaces.
4. Establish provider-managed isolation under authorized resource budgets.
5. Verify evidence binds the actual subject, provider, session, controls and current execution context.
6. Admit protected effects only while required controls and authorization remain valid.
7. Revalidate when policy, provider, placement, credentials or relevant evidence changes.
8. Stop admission on revocation, failed verification or uncertainty; coordinate cancellation and cleanup through owning services.
9. Release isolation resources through their lifecycle owner and retain accurate cleanup evidence.

A provider registration, capability advertisement, requested control or successful constructor MUST NOT establish active isolation. A mandatory control that cannot be verified MUST prevent protected execution. Optional controls may be omitted only when the effective policy permits omission and the resulting protection is reported accurately. Do not invent a universal provider-specific control inventory. Evidence formats and freshness rules must be specified by the authoritative provider contract and policy, not arbitrary fixed durations.

## 13. Session separation and concurrency

The inspected `execution/session.rs` declares `SessionStatus::{Created, Active, Cancelling, Failed, Closing, Closed}`. Only `Active` accepts operations according to `accepts_operations`; `Closed` is the terminal state and describes completed local cleanup. Neither state proves a remote sandbox exists or has terminated. Preserve the separate execution lifecycle in `contracts::execution`. Do not add an alternative session identity.

Associate every retained service and resource reference with its authorized session and owner. Validate reference scope before dereferencing or forwarding it. A valid identifier from another session is not authorization. Shared services must separate tenant-specific state and use explicitly permitted sharing. Snapshot creation must not leak unrelated session records. Session diagnostics use descriptive metadata, not grants. Synchronization must preserve atomic admission decisions relative to cancellation and closing; avoid holding session locks across provider waits. Document lock ordering, reentrancy and poison/error handling. The inspected imports include `Arc`, `Mutex`, `AtomicBool` and `BTreeMap`; these are implementation mechanisms, not proof of race freedom or isolation.

## 14. Platform and domain isolation contracts

Each adapter MUST document supported isolation controls, enforcement authority, evidence verification, resource accounting, failure behavior and residual risks. Process, VM, container, enclave and hardware isolation are distinct mechanisms, not interchangeable labels. In-process execution of untrusted native code MUST NOT be described as a sandbox merely because the runtime uses Safe Rust. Runtime-free AOT artifacts retain applicable platform security obligations without a mandatory ZUR dependency. JIT code requires the same applicable integrity and authorization checks as precompiled code; no implicit permission follows from selecting JIT.

Filesystem and storage adapters must scope access to authorized objects and prevent path resolution from escaping that scope, including link and concurrent replacement cases. Network adapters must enforce destination, credential and data-transfer policy at the effect boundary. Environment variables, inherited descriptors and subprocess privileges must be explicitly controlled. Accelerator adapters must validate ownership of device buffers and synchronization before reuse; quantum providers must preserve opaque state ownership and must not promise arbitrary state inspection or copying. Distributed adapters must bind remote authority to authenticated participants and preserve uncertainty after communication failure. Hybrid execution must satisfy every mandatory control across all participating domains; one weak boundary cannot be masked by stronger controls elsewhere.

## 15. Artifact trust and external effects

Artifact authenticity, integrity, compatibility, authorization and isolation are independent gates. Bind validation to the bytes actually loaded and to the relevant artifact and plan identities. Prevent replacement between validation and execution by using an appropriate immutable or verified handle contract. A digest alone does not authenticate a publisher. A valid signature does not authorize execution. A trusted artifact can still require isolation. Reject unsupported mandatory security metadata and malformed external records. Do not execute diagnostic-recovery IR or incomplete artifacts.

Every external effect must be authorized at its owning adapter, including effects reached indirectly through services, foreign interfaces or nested execution. A parent operation's permit must not automatically authorize a child operation with broader scope. Foreign interfaces must document ownership, calling convention, lifetimes, errors, thread safety and trust assumptions under AGENTS section 42. No hidden telemetry, remote disable mechanism, ambient credentials or unauthorized external communication may be introduced. Dedicated integrity implementation status remains an explicit review item; this document does not authorize implementing it.

## 16. Resources, revocation and uncertain outcomes

Admission must account for aggregate memory, execution time, tasks, storage, network and provider resources under configured or negotiated budgets. Charge shared services according to approved accounting policy; prevent quota bypass through nested sessions or retries. Use checked arithmetic, bounded work, backpressure and structured resource failures. Absent explicit limits do not imply infinite resources or permission to consume another tenant's capacity. Do not impose arbitrary global session counts, device counts or isolation control counts.

Revocation must stop new protected operations and coordinate outstanding effects according to their authoritative lifecycle. Cancellation requested is not cancellation confirmed. Local cleanup is not proof of remote termination or physical release. If a provider disconnects after accepting work, preserve the uncertain state, prevent unsafe reuse of its resources and reconcile through authorized observations. Do not retry non-idempotent effects without reconciliation. Release or quarantine resources according to their owning contracts; do not report a successful release based on dropping a reference alone. Recovery must never silently switch to an unisolated execution strategy.

## 17. Diagnostics, privacy and audit

Return structured denial, unsupported control, invalid evidence, unavailable provider, resource exhaustion and uncertain cleanup outcomes using existing error contracts. Preserve cause and component identity without exposing credentials, protected data or unrelated tenant state. The security facade documents `IsolationResult`, `IsolationErrorKind`, `IsolationError` and `IsolationIdentifier`; inspect their complete definitions before selecting exact signatures or error variants. Do not create competing types. Audit records must bind operation, authorized subject, policy revision, decision, evidence reference and observed outcome as appropriate to the approved audit contract. Mandatory audit failure blocks protected effects. Local diagnostics and external telemetry are separate; external transmission requires authorization. Apply retention and access policy to audit and snapshot data. Deterministic record ordering does not imply deterministic external events. Never fabricate a successful audit receipt.

## 18. Independent-file-first integration and change gates

The following order is a proposed review sequence, not authorization to create files or replace working implementations. Inspect applicable nested AGENTS, manifests, complete source and tests before approving each contract. Resolve cycles and compatibility issues before implementation.

| Existing path or authority | Required contract review | Acceptance evidence |
|---|---|---|
| `zur/ids.rs`, `zur/error.rs` | Canonical identity and error scope | Identity separation and error propagation tests |
| `zur/config.rs`, `zur/policy.rs` | Mandatory policy, budget and extension semantics | Unknown policy cannot grant permission |
| `stdlib::context`, shared security authorities | Context, principal and cancellation binding | Cross-context rejection |
| `zur/security/permissions.rs` | Borrowed operation-scoped permit | Denied effects never invoked |
| `zur/security/policy.rs` | Obligations and mandatory audit | Failed audit blocks effect |
| `zur/security/isolation.rs` | Provider lifecycle and evidence contract | Missing mandatory evidence blocks admission |
| `zur/execution/session.rs` | Local lifecycle and retained references | Concurrent close and admission tests |
| Artifact validation and loader | Verified artifact binding | Replacement and malformed artifact tests |
| Resource and memory authorities | Accounting, ownership and release | No cross-session access or double release |
| Platform/provider adapters | Actual enforcement | Target-specific adversarial integration tests |
| Dispatch, JIT, hybrid, distributed | Complete enforcement at effect boundary | No bypass via alternative execution path |
| Security and runtime facades | Stable public composition | Compile and API compatibility checks |

For each file document exact existing imports, public signatures, ownership, preconditions, postconditions, errors, cancellation, concurrency, resource bounds, compatibility, forbidden dependencies and tests. No duplicate policy engine, principal store, sandbox manager or global registry. Keep source-level semantics upstream and provider realization downstream. Do not introduce reverse dependencies from foundational contracts to concrete adapters. No source, manifest or workflow edits are authorized by this documentation revision.

## 19. Mandatory verification matrix

Each scenario requires a test fixture, expected observation, actual observation and evidence reference. Negative tests must verify absence of unauthorized effects, not merely a returned error. Use deterministic injected providers for unit tests and actual supported platforms for enforcement claims. The following are required scenarios, not executed tests.

| ID | Scenario | Required result |
|---|---|---|
| ISO-01 | Unauthenticated subject | Protected effect denied |
| ISO-02 | Authenticated subject without grant | Denied |
| ISO-03 | Capability advertised without permission | Denied |
| ISO-04 | Wrong action scope | Denied |
| ISO-05 | Wrong resource scope | Denied |
| ISO-06 | Cross-session handle | Denied without disclosure |
| ISO-07 | Replayed or stale receipt | Rejected under freshness policy |
| ISO-08 | Unknown mandatory policy extension | Fail closed |
| ISO-09 | Unsatisfied obligation | No protected effect |
| ISO-10 | Mandatory audit failure | No protected effect |
| ISO-11 | Provider registered but unavailable | Explicit failure |
| ISO-12 | Missing mandatory isolation control | No execution |
| ISO-13 | Optional control unavailable | Only policy-authorized omission reported |
| ISO-14 | Evidence bound to wrong provider | Rejected |
| ISO-15 | Evidence bound to wrong session | Rejected |
| ISO-16 | Contradictory isolation evidence | Fail closed |
| ISO-17 | Artifact modified after validation | Rejected or immutable binding maintained |
| ISO-18 | Untrusted signature or invalid digest | No loading/execution |
| ISO-19 | Valid artifact without authorization | Denied |
| ISO-20 | JIT attempts to bypass isolation | Denied |
| ISO-21 | Fallback weakens mandatory control | Denied |
| ISO-22 | Path escapes authorized storage scope | No unauthorized access |
| ISO-23 | Unauthorized network destination | No transmission |
| ISO-24 | Inherited credential exposure | Prevented |
| ISO-25 | Child requests broader delegation | Denied |
| ISO-26 | Concurrent revocation and admission | Policy-defined linearization; no later unauthorized admission |
| ISO-27 | Closing session receives new work | Rejected |
| ISO-28 | Cancellation request without confirmation | Not reported stopped |
| ISO-29 | Remote disconnect after submission | Uncertain outcome preserved |
| ISO-30 | Ambiguous release | No confirmed-release claim |
| ISO-31 | Aggregate quota exhausted | Structured failure or authorized partial outcome |
| ISO-32 | Accounting arithmetic overflow | Rejected before effect |
| ISO-33 | Nested session attempts quota bypass | Prevented |
| ISO-34 | Device buffer reused before safe release | Prevented |
| ISO-35 | Quantum opaque handle used as host memory | Rejected unless explicit compatible contract |
| ISO-36 | Diagnostic includes secret or unrelated tenant state | Redacted or rejected |
| ISO-37 | External telemetry without permission | No transmission |
| ISO-38 | Runtime-free build | No unnecessary ZUR dependency; applicable security remains |
| ISO-39 | Provider restart invalidates evidence | Revalidation before further effects |
| ISO-40 | Hybrid participant lacks required control | Whole affected execution denied |

## 20. Production acceptance and maintenance

A contribution is ready only when its threat model, actual authority map, complete file contracts, platform capability matrix and failure semantics have been reviewed. Record commit, target, toolchain, feature set, provider versions, policy configuration, test commands and observed results. Include adversarial integration tests, concurrency tests, resource-exhaustion tests and negative effect assertions. Document residual side-channel risks, trusted infrastructure assumptions and unsupported environments. No universal security claim follows from passing one platform's tests. Reassess evidence when provider versions, policies, ABI, artifact format or execution paths change. Preserve public compatibility or obtain explicit approval for migration.

Review blockers at this baseline: complete `security/isolation.rs`, permission and policy enforcement bodies, nested instructions, provider adapters and actual integrity integration have not been verified in this revision. The security facade's future code-integrity statement must be reconciled with actual artifact validation before claiming complete protection. The proposed sequence must be checked against the actual dependency graph. No compilation or executable tests were performed. This standard does not establish production readiness or authorize repository changes.

End of `CONTRIBUTION/components/runtime/isolation.md`.
