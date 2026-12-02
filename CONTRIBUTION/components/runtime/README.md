# Runtime engineering standards

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. This document does not authorize source changes or restructuring. Inspect actual manifests, source, module declarations, interfaces and tests before implementation.

## 2. Responsibility

Own the lifecycle and execution services of verified computational artifacts, not source semantics or target code generation.

## 3. Interface contract

- Inputs: Verified artifact, execution context, capability grant and target description.
- Outputs: Typed lifecycle outcome, results and provenance.
- Define ownership, preconditions, postconditions, invariants, versioning and structured errors in approved file-level contracts.
- Exact signatures and imports MUST derive from inspected authoritative interfaces.

## 4. Domain-specific engineering requirements

Define the runtime boundary through execution, memory, isolation and portability contracts. The runtime MUST consume verified artifacts and reject incompatible formats, unresolved capabilities and invalid entry points before activation. The compiler owns translation and semantic verification; the runtime owns enforcement of execution-time obligations. Domain adapters MUST NOT create competing authoritative lifecycle or resource managers.

Maintain an inventory of actual runtime modules, their owners, dependencies and supported execution modes. Distinguish native execution, interpretation, virtualization and remote execution where supported. Do not claim any mode exists merely because this document permits it. Define startup, readiness, draining, termination and recovery transitions, including responsibility for resources at each transition.

Each execution context MUST carry scoped authority, resource accounting and cancellation semantics. Shared services require explicit tenant and context boundaries. Define which state is durable, transient or externally committed; recovery MUST NOT imply reversal of external effects. Runtime telemetry must minimize sensitive data and respect approved privacy policy.

Review execution.md, memory.md, isolation.md and portability.md together. Conflicts between these standards and approved runtime designs MUST be resolved before implementation.

## 5. Safety and resource policy

First-party implementation MUST use Safe Rust unless an explicitly owner-approved audited exception applies. Reuse canonical identities. Resource budgets MUST derive from configuration, capabilities, authorization or justified representation constraints. No arbitrary architectural ceilings. Define checked arithmetic, resource exhaustion handling, cancellation, backpressure and deterministic behavior where applicable.

## 6. Integration and compatibility

Document actual producers, consumers, exact paths, allowed and forbidden dependencies, version negotiation and failure propagation. Isolate platform-specific representations behind approved adapters. Review affected consumers before changing shared interfaces. Preserve unknown extensions safely or reject them explicitly. Do not silently weaken semantics to obtain compatibility.

## 7. Verification and acceptance

Demonstrate lifecycle transitions, rejection of incompatible artifacts, cleanup after failures, capability denial and cross-target semantic consistency. Trace every runtime service to its authoritative owner.

Evidence MUST identify the reviewed commit, test configuration, expected and observed results and unresolved failures. Planned tests are not passing evidence. Unsupported features MUST NOT be represented as operational.

## 8. Implementation sequence and review

Resolve foundational identities, errors, types, configuration and interfaces before dependent algorithms and integration adapters, following the actual dependency graph. Approve file-level contracts before implementation. Record unresolved decisions and block affected work. Documentation-only assignments MUST NOT change source, manifests or workflows.

---

## 9. Repository baseline and normative interpretation

This extension supplements sections 1–8; it does not replace the root instructions or authorize implementation. Baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. Reviewed excerpts of `src/zur/mod.rs`, `src/zur/execution/mod.rs`, `src/zur/resources/mod.rs` and runtime-related lines of `AGENTS.md` establish the following boundaries. Child implementations and nested instructions require separate inspection. The runtime root is `crate::zur`, not a proposed `crate::runtime` replacement. Historical references to the latter require compatibility investigation before any change. The diagrams in the root describe responsibility, not a verified compiler pipeline; in particular, reconcile the domain-IR-to-ZUIR diagram with the approved compiler pipeline rather than infer a new lowering order.

## 10. Authority register and dependency boundaries

| Authority | Owns | Runtime integration obligation |
|---|---|---|
| `frontend::semantic` | Meaning, requirements, effects | Consume resolved contracts; never reparse |
| `zuir` | Universal IR and invariants | Accept verified representation through approved interfaces |
| `compiler` | Planning and feasibility | Retain plan revision and evidence; do not recompute source meaning |
| `compiler::artifacts` | Artifact identity, manifest, metadata | Validate exact payload and dependency closure |
| `backend` | Target realization | Consume compatible output; do not select compiler backend |
| `zhal` | Physical hardware evidence and provider integration | Request authorized observations; do not invent inventory |
| `stdlib::provider` | Common provider contracts | Reuse provider identity and lifecycle |
| `stdlib::capability` | Common capability contracts | Preserve scope and evidence freshness |
| `stdlib::context` | Operation context and cancellation | Propagate context through adapters |
| `zur::ids` | Runtime identities | Allocate scoped identities through canonical allocator |
| `zur::version` | Runtime compatibility | Negotiate ABI and service versions separately |
| `zur::core` | Context and lifecycle | Inject dependencies and enforce lifecycle transitions |
| `zur::contracts` | ABI, execution, provider and service contracts | Use canonical request and observation types |
| `zur::execution` | Validation, loading, sessions and coordination | Retain actual outcomes |
| `zur::resources::lease` | Operational lease lifecycle | Delegate physical acquisition to injected authority |
| `zur::memory` | Ordinary operational memory | Preserve allocation ownership and accounting |
| `classical::memory` | Underlying classical memory contracts | Do not replace with lease handles |
| `quantum::memory` | Quantum state and memory | Do not treat unknown states as copyable bytes |
| `quantum::hardware` | Quantum device contracts | Delegate quantum execution and device operations |
| `hybrid` | Hybrid graph and planning | Consume validated hybrid plans |
| `distributed` | Distributed planning and transport | Retain distributed failure and delivery semantics |

The table records ownership, not a claim that all imports compile. A dependency arrow means the consumer uses the owner's public contract; it does not imply the owner imports the consumer. Root facades MUST compose existing modules, not implement algorithms. Do not register speculative modules. Verify exact paths, visibility, feature configuration and downstream consumers before freezing any interface.

## 11. Execution model selection and portability

Runtime-free AOT execution MUST remain possible for compatible artifacts without separately installed ZUR. Runtime-enabled execution MUST activate only requested and authorized services. Hybrid execution MAY combine direct, managed and provider-backed execution through explicit boundaries. A runtime-free artifact may still require operating-system or platform services; it is not necessarily freestanding. A managed artifact is not necessarily portable across all ABIs. An unsupported mandatory service MUST produce incompatibility rather than trigger an undisclosed download or remote execution.

Record artifact format, target ABI, required services and versions, effects, resource requirements, entry point and execution model. The compiler owns these declarations; ZUR validates their compatibility. Selection MUST distinguish a mandatory requirement from a preference and a hint. Do not infer that a target can execute an artifact from its architecture name alone. A fallback to another target requires equivalent semantics, authorization, fresh feasibility and reservation evidence. Do not reinterpret a failed native load as permission to execute remotely. Preserve runtime-free build and execution evidence separately from managed-runtime evidence.

## 12. Lifecycle and service composition

The root exposes `RuntimeConfig`, `RuntimePolicy`, `EffectiveRuntimePolicy`, `RuntimeContext`, `RuntimeLifecycle`, `RuntimeState`, `RuntimeBuilder` and `RuntimeInstance`. These names are observed in composition tests; exact constructors and state variants require inspection. The following is a normative conceptual lifecycle, not a proposed Rust enum:

| Transition | Required evidence | Failure obligation |
|---|---|---|
| Construct | Validated configuration, injected authorities | No operational side effects on invalid configuration |
| Initialize | Authorized required services, dependency order | Release acquired services in reverse dependency order where safe |
| Ready | Required service readiness and compatible contracts | Do not admit work with missing mandatory service |
| Admit | Validated artifact, policy, budgets and session scope | Reject before dispatch; retain reason |
| Execute | Accepted request and authoritative observations | Preserve partial and uncertain outcomes |
| Drain | Stop new admission; account for accepted work | Do not claim stopped while work remains active |
| Terminate | Confirmed completion or explicitly unresolved obligations | Report retained resources and uncertain external effects |

Each runtime instance MUST have explicit ownership and context. No global mutable singleton, implicit thread pool, unconditional provider discovery or hidden service startup. Service dependency cycles MUST be rejected before activation. A service may be shared only with an explicit ownership, isolation and shutdown contract. Initialization and shutdown failures MUST preserve primary and cleanup errors. Dropping a local handle cannot establish that an external operation stopped. If a service cannot be safely released synchronously, retain an explicit reconciliation obligation rather than claim success.

## 13. Execution composition and artifact trust

The inspected execution facade declares eight children. Preserve their independent responsibilities:

| Child | Observed contract | Required boundary |
|---|---|---|
| `artifact` | `VerifiedArtifact`, `ArtifactLoadPolicy`, validation report | Validate compiler artifact, dependencies, ABI and services; no execution |
| `loader` | `ArtifactFormatAdapter`, `ArtifactLoader`, `LoadedArtifact` | Load only validated artifact via explicit adapter |
| `session` | `ExecutionSession`, `SessionSnapshot`, lease/accounting references | Retain lifecycle and references, not physical ownership |
| `instance` | `ExecutionInstance`, snapshot | Observe accepted loaded execution |
| `dispatch` | `DispatchCoordinator`, `DispatchPlanEvidence`, `DispatchReceipt` | Hand off to explicit execution authority |
| `executor` | `ExecutionExecutor`, `ExecutionOutcome`, `ExecutionWaiter` | Submit, observe and collect through execution-engine contract |
| `cancellation` | `ExecutionCancellationController`, request report | Coordinate cooperative cancellation; no fabricated acknowledgement |
| `result` | `ExecutionResult`, `ExecutionResultStatus`, recovery report | Normalize actual outcomes without hiding uncertainty |

Validation MUST bind to the exact immutable payload or verified content identity used by loading. Prevent validation-to-use substitution, dependency confusion, path traversal and unauthorized executable content. Authenticity, integrity, ABI compatibility and authorization are separate checks. A matching digest does not prove trusted origin or safe behavior. Artifact dependency resolution MUST detect cycles and missing dependencies, enforce resource budgets, and never fetch from an unapproved source. Loading MUST NOT be conflated with submission; if a platform loader can run initialization code, treat that as an effect requiring authorization before loading. No raw-pointer execution interface or unchecked foreign boundary. Preserve artifact provenance and actual adapter version. No placeholder engine may return success.

## 14. Capability, feasibility and lease protocol

Requirements, capabilities, preferences, constraints, hints, feasibility, availability, reservation, submission and completion MUST remain distinct. A provider registration proves neither availability nor authorization. Unknown or stale evidence cannot satisfy a mandatory capability. Scope evidence to provider, device, workload, version and validity conditions. Revalidate when the relevant state changes.

`zur::resources::lease` owns the lease lifecycle. `ResourceLeaseAuthority` performs and confirms acquisition, renewal and release; `ResourceLeaseManager` coordinates identities and delegates; `ResourceLease` represents a confirmed reservation. Use `ResourceLeaseId` and canonical `IdAllocator`. A session may retain `ResourceAccountingReference` without acquiring ownership of physical resources. An expired, released or uncertain lease MUST NOT authorize new work. An ambiguous acquisition or release MUST be retained as uncertain and reconciled with the authority; never fabricate an active lease or confirmed release. A failed renewal cannot silently extend validity. Concurrent renew/release/expiry operations require a defined linearization or equivalent synchronization contract. Do not hold local locks across provider calls unless the reviewed protocol explicitly proves safety. Duplicate requests must be idempotent where supported, otherwise require reconciliation before retry.

Admission MUST account for cumulative resource demand, checked arithmetic, concurrent reservations and actual availability. Explicit budgets may bound work, time, memory, I/O or external cost; they are not universal semantic limits. Absent local limits do not imply infinite capacity. Resource failures MUST be distinct from invalid source semantics. Do not replace ordinary `MemoryAllocation` or `MemoryHandle` with lease objects. Domain-specific resources retain their own lifecycle and identity.

## 15. Concurrency, cancellation and recovery

Execution requests MUST bind session identity, artifact identity, policy, authorized authority and resource references. Task IDs are not worker IDs. Preserve dependency ordering, numerical reproducibility, effects and memory semantics across local and remote execution. Use canonical concurrency contracts; do not create a second executor solely to simplify integration. Apply backpressure before unbounded queue growth. Never wait indefinitely by default without a documented caller-controlled policy.

Cancellation is a request, not proof of termination. Propagate the canonical operation context through nested work and retain cancellation disposition. Distinguish not submitted, accepted, running, cancellation requested, confirmed stopped, completed, failed, partial and unknown outcomes using actual authoritative types. A completion/cancellation race MUST retain the authoritative terminal outcome. Resource release MUST follow confirmed ownership and lifecycle rules, not merely the cancellation flag. Timeouts bound waiting, not necessarily external work. Recovery MUST delegate domain-specific decisions to their owners; no automatic replay of irreversible effects. Checkpoints require version, integrity, ownership, compatibility and explicit recovery boundaries. Quantum state cannot be reconstructed from ordinary classical metadata. Preserve recovery history and distinguish resumed execution from a new attempt.

## 16. Isolation, policy and observability

Effective runtime policy MUST be derived from authorized configuration and applicable constraints, never from an untrusted artifact's request alone. Apply least privilege at artifact loading, service activation, dispatch, memory access, network access and provider calls. Safe Rust is mandatory but does not establish sandboxing, tenant isolation or trustworthy dependencies. Require an explicit isolation mechanism appropriate to the threat model. If the requested isolation is unavailable, reject the execution rather than silently run with broader privileges.

No hidden telemetry, mandatory network dependency, implicit credential discovery or remote kill switch. Local diagnostics and external telemetry are separate effects. Record structured errors, execution IDs, artifact provenance, policy version, service versions, resource accounting and outcome evidence with sensitive fields minimized. Do not log secrets, raw credentials, private payloads or unrestricted memory dumps. Diagnostic failures MUST NOT change computational semantics or conceal primary failures. Exporting observations requires explicit authorization and a documented retention policy. A runtime provider must not gain authority beyond its scoped grant.

## 17. Independent-file-first implementation and integration

The following sequence is a proposed review order, not a verified dependency graph or authorization to create files. Inspect actual declarations, nested instructions, signatures and tests before each file. First freeze canonical identities, versions, errors and context dependencies; then ABI, execution, service and provider contracts; then configuration and effective policy; then lifecycle and instance composition; then resource leases and memory/concurrency adapters; then artifact validation and loading; then session, cancellation, dispatch, executor and result integration in actual dependency order; finally domain adapters and composition roots. Where existing dependencies contradict this order, record and resolve the conflict rather than introduce duplicate types or cyclic imports.

Every file contract MUST identify exact path, owner, public API, allowed dependencies, preconditions, postconditions, invariants, failure atomicity, resource units, cancellation points, compatibility, security and test oracles. A facade must register only existing reviewed implementations. Freeze only after actual consumers compile. Composition tests that merely accept a type reference establish API visibility, not runtime correctness. Preserve public paths and migrate legacy paths only through approved compatibility decisions.

## 18. Mandatory verification matrix

The following are required scenarios, not executed tests. Each test must record baseline, fixture, configuration, expected outcome, actual outcome and evidence. Use controlled fake authorities for fault injection and separate real-provider conformance tests; never present fake-provider results as physical execution evidence.

| ID | Scenario | Required oracle |
|---|---|---|
| R01 | Runtime-free compatible artifact | Runs without separately installed ZUR |
| R02 | Managed artifact missing required service | Rejected before activation |
| R03 | Optional service absent | Unrelated workload remains usable |
| R04 | Invalid configuration | No provider calls or service activation |
| R05 | Service dependency cycle | Explicit rejection before initialization |
| R06 | Partial startup failure | Acquired services accounted for; cleanup failures retained |
| R07 | Two independent runtime instances | No cross-instance state or authority leakage |
| R08 | Admission during drain | New work rejected; accepted work tracked |
| R09 | Artifact digest mismatch | No loader invocation |
| R10 | Untrusted signer | Trust policy rejects artifact |
| R11 | Payload substituted after validation | Load rejected or immutable verified bytes used |
| R12 | Missing dependency | Structured failure, no unauthorized fetch |
| R13 | Cyclic artifact dependencies | Bounded rejection |
| R14 | Incompatible ABI | No execution submission |
| R15 | Unknown mandatory extension | Explicit incompatibility |
| R16 | Registered unavailable provider | No false availability claim |
| R17 | Stale capability evidence | Revalidation or rejection |
| R18 | Feasible plan without lease | No reservation claim |
| R19 | Concurrent competing acquisitions | No overcommit beyond authority policy |
| R20 | Acquisition response lost | Uncertain state retained; no fabricated lease |
| R21 | Renewal failure | No unauthorized validity extension |
| R22 | Expired lease | New work denied |
| R23 | Ambiguous release | No confirmed release claim |
| R24 | Session reference dropped | Physical ownership follows lease contract |
| R25 | Checked resource arithmetic overflow | Explicit failure before allocation |
| R26 | Queue budget exhausted | Backpressure or structured rejection |
| R27 | Cancellation before dispatch | No unauthorized submission |
| R28 | Cancellation during remote execution | Request distinct from confirmed stop |
| R29 | Completion races cancellation | Authoritative terminal result preserved |
| R30 | Partial result | Never promoted to full success |
| R31 | Provider disconnect after acceptance | Unknown outcome retained |
| R32 | Irreversible effect with lost response | No blind retry |
| R33 | Incompatible checkpoint | Recovery rejected without state corruption |
| R34 | Isolation unavailable | No weaker silent execution |
| R35 | Unauthorized telemetry | No external transfer |
| R36 | Sensitive error payload | Redacted diagnostics, original error category retained |
| R37 | Deterministic workload across compatible targets | Required equivalence oracle passes |
| R38 | New provider/domain | Integrates without closed hardware inventory |
| R39 | Large logical workload with small budget | Bounded operational failure, unchanged semantics |
| R40 | Shutdown with unresolved external work | Explicit unresolved obligations, no false clean shutdown |

## 19. Production acceptance and evidence register

Acceptance requires actual compilation at the supported Rust baseline, formatting, linting, unit and integration tests, relevant feature combinations, artifact compatibility tests, fault injection, resource accounting, isolation tests and end-to-end execution evidence. Use repository-supported commands after inspecting manifests and CI; do not assume every proposed feature exists. Verify runtime-free, managed and hybrid models separately. Record supported platforms and providers with exact versions and limitations. Performance claims require measured workload, configuration, resource use and uncertainty; a type-level composition test is not performance evidence.

The review record MUST include source commit, nested instruction paths, contract versions, inspected files, dependency graph, test commands and results, artifact identity, provider evidence, unresolved failures and reviewer decision. A document may be revised without being implementation-ready; a compiled module may remain unqualified for production. Do not mark planned capabilities as implemented. Any unresolved ownership, security, compatibility or lifecycle conflict blocks the affected acceptance gate.

## 20. Outstanding reconciliation and maintenance

The baseline excerpts establish composition contracts, not complete implementation. Verify all declared child files, actual imports, trait object compatibility, resource authority semantics and feature wiring. The root's domain-IR/ZUIR diagram and historical `crate::runtime` references require reconciliation with the approved compiler architecture. Verify `compiler::planning::resource_planning` and `compiler::planning::feasibility` paths cited by the resource facade before treating them as stable imports. Verify runtime-free build configuration rather than infer it from documentation. Inspect the actual lease implementation for expiry clock, uncertain operations and synchronization; inspect loader behavior for initialization effects. Review `runtime/execution.md`, `runtime/memory.md`, `runtime/isolation.md` and `runtime/portability.md` against these boundaries during their individual revisions. No source, manifest, workflow or repository structure change is authorized by this document. Re-review when any canonical contract changes; retain compatibility and migration evidence.
