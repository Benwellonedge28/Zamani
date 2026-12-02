# Runtime execution

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. This document does not authorize source changes or restructuring. Inspect actual manifests, source, module declarations, interfaces and tests before implementation.

## 2. Responsibility

Manage admission, lifecycle and completion of verified artifacts.

## 3. Interface contract

- Inputs: Verified artifact, entry point, arguments, resource reservation and scoped authority.
- Outputs: Typed completion, failure, cancellation or explicitly valid partial result.
- Define ownership, preconditions, postconditions, invariants, versioning and structured errors in approved file-level contracts.
- Exact signatures and imports MUST derive from inspected authoritative interfaces.

## 4. Domain-specific engineering requirements

Define a lifecycle state machine with legal transitions and terminal outcomes. Admission MUST validate artifact identity, format version, target requirements, ABI, entry point, capability grants and resource availability before effects occur. State transitions must be atomic or have documented recovery semantics; concurrent cancellation and completion must have an unambiguous outcome.

Separate admission, preparation, execution, result collection and cleanup. Define ownership transfer for arguments, handles and results. Distinguish program failures from infrastructure failures, unsupported capabilities and exhausted budgets. A retry requires an explicit idempotency or compensation contract for effectful work. Cancellation MUST NOT be represented as rollback.

Execution scheduling must respect declared dependencies, fairness policy and resource reservations. Bound queues through configuration and backpressure, not arbitrary architectural ceilings. Define safe interruption points and cleanup of tasks, memory and handles. Noncooperative execution requires an approved containment strategy rather than a false promise of immediate cancellation.

Checkpointing, if supported, must identify artifact version, state schema, outstanding effects and compatibility requirements. Resume must validate all of these before continuing. Execution provenance must identify relevant configuration and target capabilities without leaking secrets.

## 5. Safety and resource policy

First-party implementation MUST use Safe Rust unless an explicitly owner-approved audited exception applies. Reuse canonical identities. Resource budgets MUST derive from configuration, capabilities, authorization or justified representation constraints. No arbitrary architectural ceilings. Define checked arithmetic, resource exhaustion handling, cancellation, backpressure and deterministic behavior where applicable.

## 6. Integration and compatibility

Document actual producers, consumers, exact paths, allowed and forbidden dependencies, version negotiation and failure propagation. Isolate platform-specific representations behind approved adapters. Review affected consumers before changing shared interfaces. Preserve unknown extensions safely or reject them explicitly. Do not silently weaken semantics to obtain compatibility.

## 7. Verification and acceptance

Test illegal transitions, admission failures, concurrent completion and cancellation, partial-result validity, resource release and retry behavior with external effects.

Evidence MUST identify the reviewed commit, test configuration, expected and observed results and unresolved failures. Planned tests are not passing evidence. Unsupported features MUST NOT be represented as operational.

## 8. Implementation sequence and review

Resolve foundational identities, errors, types, configuration and interfaces before dependent algorithms and integration adapters, following the actual dependency graph. Approve file-level contracts before implementation. Record unresolved decisions and block affected work. Documentation-only assignments MUST NOT change source, manifests or workflows.

## 9. Repository-grounded authority register

Baseline inspected: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. The following register describes the inspected interfaces and normative integration requirements, not verified implementation completeness. Root AGENTS.md section 41 governs runtime execution; section 42 governs foreign interoperability. Nested instructions MUST be resolved before implementation.

| Authority | Contract | Forbidden substitution |
|---|---|---|
| `zur::contracts::execution` | ExecutionRequest, ExecutionHandle, ExecutionObservation, ExecutionStatus, ExecutionEngine, CancellationDisposition | Local duplicate lifecycle or engine trait |
| `zur::contracts::abi` | RuntimeAbi, AbiSymbol, InvocationMode | Guessing calling convention from target name |
| `zur::contracts::provider` | Provider-specific execution and sessions | Treating provider registration as execution authorization |
| `zur::contracts::service` | Optional service contracts | Starting every service unconditionally |
| `zur::ids` | ExecutionId and SessionId | Using provider record strings as globally unique runtime IDs |
| `zur::error` | ZurError and ZurResult | Parsing diagnostic prose for control flow |
| `stdlib::context` | OperationContext and cooperative cancellation | Independent ambient cancellation state |
| `compiler::artifacts` | Canonical artifact and metadata | Runtime-generated competing artifact schema |
| `zur::execution::artifact` | Runtime artifact validation | Treating a reference as verified bytes |
| `zur::execution::loader` | Loading through explicit format adapters | Executing arbitrary bytes during decoding |
| `zur::execution::session` | Session lifecycle and retained references | Claiming ownership of external reservations |
| `zur::execution::instance` | Accepted loaded execution ownership | Treating a loaded instance as a completed run |
| `zur::execution::dispatch` | Plan evidence, authority binding and receipt | Selecting hardware or rewriting plans |
| `zur::execution::executor` | Submission, observation, monitoring and collection | Implementing a second execution engine |
| `zur::execution::cancellation` | Cooperative cancellation coordination | Reporting requested cancellation as confirmed |
| `zur::execution::result` | Normalized results and recovery reporting | Performing recovery merely by constructing a report |
| `zur::resources::lease` | Lease coordination and injected reservation authority | Fabricating availability or release |
| Domain subsystems | Domain-specific execution semantics and plans | Flattening quantum, HDL or distributed state into host memory |

The execution contract currently defines `ExecutionFuture<'a, T>` as `Pin<Box<dyn Future<Output = ZurResult<T>> + Send + 'a>>`. Implementations MUST respect the lifetime and Send obligations of that interface; single-threaded environments require a compatible adapter, not an unchecked relaxation. The interface is not proof of parallelism or an instruction to spawn threads. The contract validates external reference components against empty strings, surrounding whitespace and control characters. Those checks establish syntax, not integrity, authenticity or authorization. Do not normalize opaque identifiers without the owning authority's contract.

## 10. Admission and artifact trust

Admission MUST bind the exact artifact identity and verified content to the requested entry point, ABI, invocation mode, plan revision, authority, session, effective policy and required services. A digest is content evidence only; trust policy must independently establish acceptable provenance and authorization. Validate transitive dependencies and reject missing, incompatible or untrusted required dependencies before invoking a loader. A loader MUST consume the same verified content or revalidate any replacement; a mutable path alone is insufficient to prevent substitution between verification and use.

For each format adapter document the supported format versions, architecture, endianness, calling convention, argument layout, alignment, ownership, lifetime, return representation, error propagation, thread-safety and required platform protections. Reject unknown required semantics. A portable artifact is not necessarily executable on the current target. Runtime-free AOT artifacts remain supported by their appropriate launch boundary; this chapter does not require ZUR to be installed for every program.

Admission records MUST distinguish malformed input, incompatible ABI, unsupported capability, untrusted artifact, denied authorization, unavailable service, stale evidence, infeasible plan and exhausted budget. None of these conditions may be repaired by silently dropping requirements. A failed preflight MUST NOT dispatch work. If loading has already acquired resources, release through the actual owner and preserve uncertain cleanup outcomes.

## 11. Dispatch evidence and authority binding

The inspected `dispatch.rs` declares contract ID `zamani.zur.execution.dispatch`, version 1.0.0, and an open-ended namespaced ExecutionAuthorityId. This is a dispatch-contract version, not a runtime ABI or artifact format version. The authority ID is not a physical device, vendor, backend or closed domain enumeration.

Dispatch MUST verify that the supplied plan evidence belongs to the requested plan and artifact and that compatibility evidence applies to the same revision and execution scope. Bind the explicitly supplied authority; do not select a different provider as a hidden fallback. Recheck cancellation and policy at the effect boundary. The dispatch receipt MUST retain accepted-submission identity and relevant provenance. A receipt is not an execution result. If the authority accepts work but the response is lost or inconsistent, record an uncertain submission and reconcile through that authority before any retry. Do not manufacture a fresh execution ID to conceal the first attempt.

## 12. Engine, executor and monitoring contracts

The engine owns actual invocation and coordinates the authoritative validation, authorization, resource acquisition and release services. This does not transfer canonical artifact, feasibility or resource ownership into the engine. The executor consumes the engine contract and MUST NOT independently implement provider-specific invocation. `ExecutionWaiter` supplies asynchronous waiting between observations through the embedding environment. It receives OperationContext and returns ExecutionFuture; it must not unnecessarily block an asynchronous executor thread. Polling intervals, deadlines and work budgets belong to explicit policy or provider negotiation. Do not add an unconditional sleep, busy loop or fixed retry ceiling.

The inspected `ExecutionOutcome::new` checks that the handle and result share an ExecutionId. That check alone does not establish authority identity, valid transitions, authenticity or correct output. The caller must establish those obligations at their respective boundaries. Validate observations against the accepted handle and session; reject cross-execution records, contradictory transitions and stale observations that would regress confirmed state. Preserve the last authoritative observation when monitoring fails. A monitoring timeout is not proof that remote computation stopped.

## 13. Lifecycle and effect boundaries

The following is a conceptual lifecycle, not a replacement enum. Map each stage to the actual canonical ExecutionStatus and session contracts before implementing.

| Stage | Required evidence | Failure behavior |
|---|---|---|
| Validate | Verified artifact and compatible invocation | No submission |
| Prepare | Authorized services and required leases | Release acquired resources through owners |
| Dispatch | Bound plan, artifact and authority | Preserve uncertain acceptance |
| Observe | Accepted handle and authoritative observations | Preserve last known state |
| Collect | Valid result classification and output references | Preserve partial or incomplete outcome |
| Finalize | Confirmed release or explicit uncertain cleanup | Retain reconciliation obligation |

Concurrent observations, completion and cancellation MUST use a documented synchronization and transition policy. Do not hold a shared state lock across an external await unless the owning contract proves that it cannot deadlock or prevent cancellation. Terminal observations must not be overwritten by older nonterminal records. A transport error after an external effect is not equivalent to a rejected request. Define the commit point of each externally visible effect and preserve enough correlation data to reconcile it. A session closing must not silently orphan accepted work or invalidate a still-owned resource handle.

## 14. Cancellation, deadlines and recovery

Cancellation is cooperative. Propagate the canonical operation context into waiting, dispatch, engine and nested service calls. A cancellation request before dispatch prevents submission; a race during dispatch requires reconciliation. Once accepted, only the execution authority can establish confirmed cancellation. A local deadline may stop monitoring without stopping remote work. Report the distinction explicitly and retain the handle needed for follow-up. Cancellation is not rollback, and irreversible effects may remain after confirmed cancellation.

Retries MUST require explicit authorization, a budget, a documented idempotency or compensation contract, and evidence about the previous attempt. Do not automatically retry an uncertain effect. RecoveryReport describes recovery status and evidence; it does not execute recovery or authenticate its references. Checkpoints must bind artifact and state schema, execution identity, completed effects, outstanding operations, capability requirements and resource ownership. A checkpoint reference is not proof of a valid checkpoint. Domain-specific recovery remains with its owning subsystem.

## 15. Result integrity and partial completion

The inspected `ExecutionResultStatus` is non-exhaustive and contains Completed, PartiallyCompleted, Failed, Cancelled, TimedOut and Incomplete. Only Completed represents full success. Partial completion is explicitly excluded from `is_successful` and `is_fully_successful`. Preserve this distinction in CLI exit behavior, API responses, logs, metrics and downstream orchestration. Do not use a successful transport response or a nonempty output list as the success oracle.

A result status is distinct from the canonical execution lifecycle. Output references must be scoped to the accepted execution and verified through their owning storage or provider authority before consumption. Record which outputs are complete, valid, unavailable or uncertain; never synthesize missing outputs. Recovery evidence is not independent proof. A provider-specific outcome must be normalized without losing meaningful error causes, partial effects or uncertainty. Unknown future status variants require an explicit compatibility disposition rather than defaulting to Completed.

## 16. Resources, security and observability

Reserve resources through the authorized owner; feasibility evidence does not reserve anything. Retain session accounting references without transferring ownership of the actual lease. Reject expired or uncertain leases before use. Release only resources actually acquired, and distinguish requested release from confirmed release. Charge monitoring, queued requests, output buffering, dependency resolution and retained results against applicable budgets. Use checked arithmetic for counts and sizes; stream or apply backpressure when the contract permits. An absent local budget is not infinite physical capacity. Never silently truncate outputs to fit a budget.

Use Safe Rust and explicit injected authorities. No global mutable execution singleton, raw-pointer invocation interface or hidden provider selection. Treat artifacts, provider observations, output references and diagnostic strings as untrusted at the relevant boundaries. Enforce scoped authorization for execution, observation, cancellation and result access independently. Avoid logging secrets, raw payloads or sensitive provider identifiers unless explicitly authorized. Local diagnostics do not authorize external telemetry. Runtime execution must remain possible without mandatory network access when the selected artifact and services support local operation.

## 17. Independent-file-first integration sequence

This sequence is proposed from inspected contracts; verify actual imports and nested instructions before implementation. Freeze canonical identities, errors, ABI and operation context before execution contracts. Establish artifact validation and explicit loader adapters before loaded-instance integration. Establish session and lease references before dispatch. Establish result classification and cancellation contracts before executor monitoring. Integrate dispatch and executor against the actual engine and provider contracts, then verify the composition root and downstream consumers. Do not add speculative module declarations or change public signatures merely to fit this sequence.

Every file-level contract MUST identify exact imports, public signatures, preconditions, postconditions, state transitions, error conversions, resource accounting, cancellation points, compatibility rules, allowed dependencies, forbidden dependencies and executable acceptance tests. A facade must not conceal a missing concrete implementation. Changes to the canonical engine contract require downstream compatibility review.

## 18. Mandatory verification scenarios

Each scenario requires a fixture, explicit oracle, observed result and reviewed commit. These are planned acceptance tests, not passing test evidence.

| ID | Scenario | Required oracle |
|---|---|---|
| EX01 | Empty artifact reference | Structured rejection before effects |
| EX02 | Reference with surrounding whitespace | Rejected without normalization |
| EX03 | Reference with control characters | Rejected without dispatch |
| EX04 | Digest mismatch | Loader not invoked |
| EX05 | Untrusted artifact | Authorization failure |
| EX06 | Artifact replaced after verification | Replacement rejected or revalidated |
| EX07 | Unsupported format | Explicit incompatibility |
| EX08 | ABI mismatch | No invocation |
| EX09 | Missing entry point | No invocation |
| EX10 | Missing required service | Admission rejected |
| EX11 | Stale capability evidence | Fresh assessment required |
| EX12 | Feasible plan without reservation | No resource-dependent invocation |
| EX13 | Expired lease | Use rejected |
| EX14 | Plan and artifact mismatch | Dispatch rejected |
| EX15 | Wrong authority | No implicit substitution |
| EX16 | Cancellation before dispatch | No submission |
| EX17 | Cancellation during submission | Acceptance reconciled |
| EX18 | Lost submission response | No blind retry |
| EX19 | Wrong execution handle | Inconsistent receipt rejected |
| EX20 | Wrong execution result ID | Outcome constructor rejects |
| EX21 | Observation from another session | Rejected by scoped validation |
| EX22 | Stale nonterminal observation | Confirmed state not regressed |
| EX23 | Concurrent completion and cancellation | Authoritative outcome retained |
| EX24 | Cancellation requested only | Not classified as Cancelled |
| EX25 | Monitoring timeout | Remote stop not asserted |
| EX26 | Waiter failure | Last observation retained |
| EX27 | Partial outputs | Not full success |
| EX28 | Incomplete observation | Not full success |
| EX29 | Confirmed failure | Error cause retained |
| EX30 | Unknown future status | Explicit compatibility disposition |
| EX31 | Output reference substitution | Unauthorized output rejected |
| EX32 | Uncertain effectful retry | Retry blocked pending reconciliation |
| EX33 | Invalid checkpoint schema | Resume rejected |
| EX34 | Release response lost | Release not reported confirmed |
| EX35 | Queue budget exhausted | Explicit backpressure or rejection |
| EX36 | Size arithmetic overflow | Checked error before allocation |
| EX37 | Unauthorized observation | Access denied |
| EX38 | Unauthorized cancellation | No cancellation dispatched |
| EX39 | Local execution without network | No hidden network dependency |
| EX40 | Compatible runtime-free artifact | No mandatory ZUR installation |

## 19. Evidence and production acceptance

Record the exact repository commit, toolchain, enabled features, target, artifact and ABI versions, authority adapter, policy, resource budgets, test fixtures and expected/observed outcomes. Include deterministic replay conditions where applicable, concurrency race tests, failure injection, compatibility checks and resource accounting. A mock engine verifies orchestration only; actual provider conformance requires separate evidence. A successful build is not evidence of execution correctness. No production claim is permitted while mandatory checks remain unresolved.

The present inspection covered excerpts of `executor.rs`, `dispatch.rs`, `contracts/execution.rs`, `result.rs` and AGENTS.md sections 41–42. Full method bodies, nested instructions, backend manifest path, artifact loader, cancellation controller and provider integration were not verified in this revision. The documented engine responsibility for validation and reservation must be reconciled with the dedicated owning services through explicit delegation. No source changes or executable tests are authorized by this document.

## 20. Freeze and maintenance

Freeze only after canonical contracts compile, concrete adapters satisfy their documented behavior, all mandatory scenarios pass on applicable configurations, and unresolved authority conflicts are resolved. Preserve existing public paths and version contracts; changes require compatibility review and migration evidence. Update this handbook when an approved architecture decision changes ownership, lifecycle or trust requirements. Documentation-only changes MUST NOT modify implementation, manifests or workflows. End of `CONTRIBUTION/components/runtime/execution.md`.
