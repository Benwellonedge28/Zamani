# Debugger contribution standards

Status: Proposed normative contribution standard

## 1. Ownership
The debugger owns authorized debugging sessions, breakpoint requests, stepping, inspection and presentation. Runtime and backend adapters own execution control mechanisms and enforce isolation. Debugger requests MUST NOT bypass runtime capability checks.

## 2. Session contracts
Specify session identity, target identity, artifact provenance and lifecycle transitions. Distinguish launch from attach authorization. Define stopped, running, terminated and disconnected states, including concurrent events and invalid transitions. Release session resources on termination or disconnect according to explicit policy.

## 3. Source and execution mapping
Use versioned debug metadata to map source spans to executable locations. Report unresolved or optimized-away breakpoints and variables explicitly. Stepping semantics MUST identify the target execution model; do not imply classical stepping is available for every quantum or accelerator target. Inspection MUST distinguish unavailable values from actual null or zero values.

## 4. Security and effects
Treat debug expressions as potentially effectful execution. Default inspection SHOULD avoid side effects; mutation, evaluation and attachment require explicit capabilities. Never expose secrets or unrelated process memory. Remote adapters require authenticated authorization and documented transport protection. Resource budgets govern inspection depth, event queues and data transfer; cancellation must preserve session consistency.

## 5. Verification
Test state transitions, breakpoint mapping, optimized artifacts, concurrent stop events, denied attach, malformed metadata, disconnect cleanup and unsupported target features. Verify that inspection cannot bypass isolation and that failures are reported without fabricated values.

## 6. Governing requirements and integration evidence
Root AGENTS.md, applicable nested instructions and approved component designs take precedence. Before implementation record the repository commit, actual file paths, canonical interfaces, allowed and forbidden dependencies, feature gates and integration consumers. First-party code MUST use Safe Rust unless an explicitly approved audited exception applies. No arbitrary hardcoded operational ceilings are permitted; representation and protocol bounds require justification. Define structured errors, cancellation, compatibility and resource accounting in file-level contracts before implementing dependent files. Documentation-only assignments MUST NOT modify source, manifests or CI. These proposed standards require reconciliation with the actual implementation before approval.

## 7. Repository authority and integration baseline

Baseline inspected: `86953f4af2459c3a3ebc598397e77fa47938c9af`. This supplement is proposed, not an approved implementation specification. Root AGENTS sections 47–49 require canonical compiler integration, cancellation, authorization, isolation and sovereignty. `src/debugger/mod.rs` was absent at this commit; this does not establish absence of tools elsewhere. Discover actual executable targets, nested instructions and consumers before selecting a location.

| Authority | Integration obligation |
|---|---|
| `frontend` | Consume canonical source structure and spans. |
| `frontend::semantic` | Resolve expressions and symbols; never implement a parallel evaluator of language meaning. |
| `zuir` | Consume verified operation identities and provenance. |
| `compiler` | Request artifact-bound debug information and instrumentation through approved interfaces. |
| `backend` | Map logical locations to target locations; declare optimization losses. |
| `zur::ids` | Reuse SessionId and ExecutionId for runtime references. |
| `zur::execution::session` | Observe runtime session lifecycle and cancellation. |
| `zur::contracts::execution` | Consume ExecutionEngine, ExecutionHandle and ExecutionObservation. |
| `zur::execution::executor` | Coordinate accepted execution through existing monitoring contracts. |
| `zur::execution::result` | Preserve normalized completion and recovery evidence. |
| `stdlib::context` | Propagate OperationContext and CancellationSignal. |
| `zhal` | Delegate physical device interaction to authorized adapters. |
| `quantum` | Preserve measurement semantics and canonical qubit identities. |
| `distributed` | Delegate remote coordination and recovery. |

The inspected execution contracts do not establish a breakpoint or stepping API. Do not pretend that cancellation implements pause. Extend the owning authority only through approved contracts. SessionStatus Created, Active, Cancelling, Failed, Closing and Closed describes runtime session lifecycle, not debugger stop state. Only Active accepts new operations; Closed establishes local cleanup, not remote termination. ExecutionResultStatus Completed alone establishes full successful completion; PartiallyCompleted, Failed, Cancelled, TimedOut and Incomplete remain distinct. A stopped debugger is not a completed execution.

## 8. Debugger contract dossier and dependency direction

Before implementation, record protocol revision, feature gates, supported targets, authority graph, threat model, public signatures, identity scopes, ownership, error classifications, compatibility and acceptance evidence. A debugger-specific identity may identify a connection or breakpoint request but MUST NOT replace canonical runtime identities. A connection may refer to multiple executions only when its authorization explicitly covers each one. References must bind artifact revision, execution authority and observation epoch. Never use a process address as a portable identifier.

Protocol adapters depend on debugger application contracts; application orchestration depends on domain-neutral control and observation ports; concrete adapters implement those ports using canonical authorities. Compiler, runtime and domain cores MUST NOT depend on an editor protocol. A facade only composes and selectively re-exports. Do not introduce a mandatory debugger dependency into runtime-free artifacts. The proposed logical units are identity, errors, capabilities, configuration, limits, session model, source mapping, control ports, inspection ports, event coordination, adapters and verification. These are responsibilities, not an approved physical directory inventory.

## 9. Session lifecycle and concurrency

Specify separate connection, execution and stop-observation lifecycles. A proposed debugger connection lifecycle is Created → Negotiating → Attached → Detaching → Closed, with explicit failure transitions. A target observation is Unknown, Running, Stopped or Terminal only when the owning authority supplies evidence; these labels are proposed and must not replace ZUR statuses. Track outstanding commands independently. A stop request creates pending intent, not a stopped observation. A disconnect invalidates local handles but does not prove remote stop or termination.

Serialize conflicting mutations per execution using a scoped coordinator. Read-only queries may run concurrently against immutable observation snapshots. Never hold a session lock across provider calls or callbacks. Associate every command with a request identity, expected observation revision, authorization and cancellation context. Reject stale mutation requests before dispatch; if the provider cannot enforce the expected revision, report unsupported atomicity rather than claiming it. Late replies cannot resurrect a closed connection. A provider reconnect must reconcile identity and state before accepting further mutations.

## 10. Launch, attach and control authorization

Launch creates an execution only through the owning engine and requires approved artifact, configuration, target and effect scope. Attach requires independently verified execution ownership or delegated debugging authority; knowledge of an execution ID is insufficient. Distinguish permission to observe, suspend, resume, evaluate, mutate, terminate, export and detach. Recheck scope at the effect boundary, including after asynchronous waits. Default deny when identity, scope, freshness or isolation evidence is missing.

A launch plan identifies the artifact digest, arguments, environment allowlist, working directory, provider and resource policy. Secrets are references resolved by the owning authority, never embedded in diagnostic metadata. Preview must not launch. Attaching must not implicitly suspend, terminate or transfer ownership. Disconnect behavior is explicit: detach, continue or request termination only if authorized and supported. For uncertain external outcomes, reconcile before retrying; never launch a duplicate execution merely because a reply was lost.

## 11. Source mapping and breakpoint resolution

A mapping record binds artifact identity, source identity and revision, source span, canonical operation reference, target location and mapping quality. Preserve one-to-many and many-to-one relationships caused by inlining, specialization and optimization. Use canonical span units internally; convert at protocol boundaries with checked arithmetic and the exact source snapshot. Reject stale mappings rather than silently binding to a different build.

Resolve a breakpoint by validating the requested source location, querying artifact-bound mappings, filtering locations by negotiated target capability, then submitting a scoped request to the owning adapter. Record requested, resolved, installed and confirmed states separately. Unmapped, optimized-away, unsupported and denied requests have distinct diagnostics. Do not report verified breakpoints merely because a source line exists. Replacement of a breakpoint set must either commit atomically or report the actual partial installation and reconcile it. Use indexes over actual mapping entries; avoid dense arrays indexed by sparse addresses or source identifiers.

## 12. Execution control and domain-specific semantics

Step-in, step-over, step-out, continue, suspend and reverse execution are negotiated capabilities, not universal commands. Define each operation's observable boundary, effects, preconditions, completion evidence and behavior when interrupted. Classical targets may expose instruction or source-level boundaries; optimized code can skip or combine them. HDL simulation may expose simulation time, delta cycles or signal events; physical hardware may not be stoppable. AI targets may expose graph operations or tensor summaries without promising visibility into fused kernels. Distributed targets may stop one worker without stopping the computation. A global stop requires evidence for every required participant and an explicit consistency model.

Quantum debugging MUST distinguish simulation from physical execution. State-vector access is a simulator capability, not a universal QPU inspection contract. Measurement can change state; require explicit effect authorization and report basis, scope and observation provenance. Repeated shots are new executions or samples, not arbitrary copies of an unknown state. Reverse stepping requires an approved reversible model or a valid checkpoint and replay contract; classical metadata cannot restore an arbitrary unknown quantum state. Do not fabricate amplitudes, deterministic measurement results or physical timing.

## 13. Inspection, evaluation and mutation

An inspection request binds a stop observation, scope, requested representation and resource budget. Return typed values or opaque references through the canonical owner. Distinguish actual zero, null, empty, unavailable, optimized away, redacted, unsupported and stale. A value handle is scoped to its observation and authorization; invalidate it when execution resumes or the provider invalidates the snapshot. Paginate or stream large collections and tensors with checked offsets, explicit truncation and continuation identity. Never materialize an entire remote tensor merely to show a summary.

Expression evaluation is potentially effectful. Use canonical parser and semantic services and the target's authorized evaluation interface. A read-only mode must reject expressions whose effects cannot be established as permitted; getters, overloaded operators and external calls are not inherently pure. Mutation requires separate permission, type and lifetime validation, current stop evidence and an explicit target-side effect contract. A failed write may have partially changed state; return evidence and reconcile rather than assuming rollback. Never expose unrelated process memory, credentials or private provider state.

## 14. Event ordering, monitoring and recovery

Use immutable event envelopes containing execution reference, source authority, observation revision or provider sequence, event kind and evidence reference. Define ordering within each authority; do not invent a total causal order across distributed providers. Deduplicate only with reliable identity. Detect gaps and request resynchronization. A bounded operational queue must apply backpressure or report loss and invalidate affected observations; it must not silently drop stop or termination events. Cancellation of monitoring does not cancel execution. Use the existing ExecutionWaiter abstraction where appropriate; no busy polling or hidden sleeps in the portable core.

A timeout is an observation failure or deadline outcome, not confirmation that the target stopped. Recovery must preserve the original execution reference and distinguish retrying an observation from retrying an effect. Checkpoint creation, restoration and migration belong to canonical recovery authorities. Record whether external effects remain uncertain. On reconnect, authenticate the authority, compare execution identity and artifact revision, reconcile outstanding commands and refresh handles before publishing a new consistent view.

## 15. Protocol and compatibility boundaries

Select an approved debugger protocol and revision only after inspecting actual consumers. If a Debug Adapter Protocol adapter is selected, keep framing, request correlation, capability negotiation and protocol-specific positions outside the portable core. Advertise only implemented and currently supported capabilities; distinguish adapter support from target readiness and authorization. Unknown requests receive structured unsupported responses, not fabricated success. Validate lengths, encoding, message shape and request identifiers before allocating or dispatching. Transport failure must be observable. Never mix protocol output with diagnostic logs.

Public contracts specify ownership, lifetimes, cancellation, error semantics, concurrency, version negotiation and extension handling. Unknown mandatory fields fail safely; optional extensions are preserved where the approved schema requires it. Do not infer wire compatibility from Rust struct layout or package version. Maintain compatibility adapters with tested migration paths; do not silently remove existing public functionality.

## 16. Resource management and sovereignty

No arbitrary universal ceiling on breakpoints, threads, qubits, devices, events, stack frames or tensor dimensions. Operational limits must be explicit, scoped, configurable and justified by actual resource and security policy. Account for queued bytes, decoded messages, retained snapshots, mapping indexes, inspection results and outstanding provider operations. Reserve before expensive work where the owning allocator permits it; use checked arithmetic and release on all terminal paths. Budget exhaustion yields structured incomplete or resource-limited results, never a fake empty stack or successful stop.

Local debugging must not require cloud registration or telemetry. Remote transport and source upload require explicit authorization, documented trust and appropriate protection. Redact sensitive values before logs or export. Retention and deletion policies apply to snapshots, crash dumps and traces. Debugging must not introduce a hidden remote-control or disable mechanism. Instrumentation must declare its performance and semantic effects; production artifacts must not silently enable unrestricted debug access.

## 17. Independent-file-first implementation and integration gates

Proposed dependency order, subject to the actual graph: identity references and errors; capability and policy descriptors; resource accounting contracts; immutable session and observation models; mapping records and validation; control and inspection ports; event coordination; application orchestration; concrete runtime/domain adapters; protocol adapter; composition and executable integration; verification. Each file contract must name exact canonical imports, public signatures, invariants, failure modes, resource units, cancellation points, concurrency rules, consumers and tests before implementation. Avoid placeholder success and speculative public types. A facade cannot be declared integrated until its actual child modules and exports compile. Source changes, Cargo changes and CI changes require separate implementation authorization.

## 18. Mandatory verification scenarios

| ID | Scenario and required oracle |
|---|---|
| DBG-01 | Unauthorized attach: no provider effect occurs. |
| DBG-02 | Valid ID with wrong authority: reject before inspection. |
| DBG-03 | Expired permission during wait: recheck before effect. |
| DBG-04 | Launch preview: no execution is submitted. |
| DBG-05 | Lost launch reply: reconcile, do not duplicate execution. |
| DBG-06 | Stop requested: state remains unconfirmed until evidence. |
| DBG-07 | Timeout: no fabricated terminal state. |
| DBG-08 | Closed local session: remote termination not inferred. |
| DBG-09 | Partial completion: never classify as full success. |
| DBG-10 | Stale command revision: reject or report unsupported atomicity. |
| DBG-11 | Concurrent resume and mutation: enforce defined ordering. |
| DBG-12 | Late reply after detach: cannot revive connection. |
| DBG-13 | Wrong artifact digest: mapping rejected. |
| DBG-14 | Unicode source span: correct negotiated position conversion. |
| DBG-15 | Inlined function: preserve multiple mapped locations. |
| DBG-16 | Optimized-away breakpoint: explicit unresolved result. |
| DBG-17 | Partial breakpoint install: report actual installed set. |
| DBG-18 | Sparse address space: storage proportional to mappings. |
| DBG-19 | Unsupported step: no substitute execution effect. |
| DBG-20 | Distributed partial stop: no global-stop claim. |
| DBG-21 | QPU state inspection unsupported: no invented amplitudes. |
| DBG-22 | Measurement denied: no measurement submitted. |
| DBG-23 | Unknown quantum checkpoint: no arbitrary state restoration. |
| DBG-24 | Actual zero vs unavailable: distinct presentation. |
| DBG-25 | Resume invalidates prior value handles. |
| DBG-26 | Large tensor: bounded page with continuation evidence. |
| DBG-27 | Effectful getter in read-only evaluation: reject. |
| DBG-28 | Mutation partial failure: reconcile actual state. |
| DBG-29 | Duplicate event: no duplicate state transition. |
| DBG-30 | Event sequence gap: resynchronize before claiming consistency. |
| DBG-31 | Queue pressure: backpressure or explicit loss. |
| DBG-32 | Monitoring cancellation: no implicit execution termination. |
| DBG-33 | Malformed framing: reject without unbounded allocation. |
| DBG-34 | Invalid encoding: no lossy interpretation of commands. |
| DBG-35 | Unsupported protocol request: structured failure. |
| DBG-36 | Transport write failure: surfaced to owner. |
| DBG-37 | Secret in provider diagnostic: redacted before export. |
| DBG-38 | Offline local operation: no unauthorized network activity. |
| DBG-39 | Resource exhaustion: incomplete result and accounting cleanup. |
| DBG-40 | Runtime-free build: no mandatory debugger dependency. |

Tests must exercise actual adapters where available; controlled test doubles may establish contract behavior but cannot certify physical hardware support. Record fixture revision, configuration, expected oracle, observed result and resource evidence. Property tests should cover mapping arithmetic and lifecycle transitions; concurrency tests must cover stale replies and cancellation races. Security tests must verify denied effects at the provider boundary, not merely UI messages.

## 19. Unresolved decisions and readiness

Ratify protocol revision, actual source layout, debug metadata schema, target capability vocabulary, observation revision semantics, authorization delegation, atomic breakpoint replacement, evaluation effects, checkpoint compatibility and event ordering before dependent implementation. The inspected files establish runtime ownership but not a complete debugger control interface. Full repository dependency and nested-instruction inspection remains required. No compilation, hardware execution or protocol conformance test was performed in this documentation revision. Do not claim production readiness from this supplement.

## 20. Final contribution gate

A debugger contribution is acceptable only when its owning contracts are approved, canonical dependencies resolve, all advertised capabilities have implementation and verification evidence, unsupported operations remain explicit, security and resource accounting are demonstrated, and migration and compatibility are documented. Preserve POCO-REAF by keeping debugging optional, target-aware, portable at the contract boundary and honest about physical limitations. Report incomplete work, unresolved decisions and actual test results. No source modification or repository publication is authorized by this documentation alone.
