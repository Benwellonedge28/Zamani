# Quantum resilience

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. It does not authorize new implementation, relocation or public API changes. Contributors MUST inspect actual source, manifests, module declarations, tests and approved interfaces before selecting implementation paths.

## 2. Responsibility

Orchestrate detection, diagnosis, adaptation and recovery without owning underlying algorithms. The owning component MUST publish its boundary and MUST NOT duplicate responsibilities assigned to other components.

## 3. Interface contract

- Inputs: Execution observations, fault evidence, policy and recovery budgets.
- Outputs: Verified recovery decision or explicit escalation.
- Preconditions, ownership, units, representation versions and capability requirements MUST be explicit.
- Invalid, unsupported, cancelled and resource-limited operations MUST remain distinguishable from successful results.
- Exact Rust signatures and imports MUST be resolved from approved file-level contracts, not invented by this handbook.

## 4. Engineering requirements

Classify faults with confidence and preserve incident history. Delegate remapping, rescheduling and QEC to owning components. Define checkpoint validity and retry idempotency; distinguish mitigation from correction.

First-party implementation MUST use Safe Rust unless an audited owner-approved exception applies. Canonical identities MUST be reused. Dependencies MUST follow the approved graph; adapters MUST isolate provider-specific representations.

## 5. Resources and execution

Resource-intensive operations MUST declare configurable or negotiated budgets, checked size calculations, cancellation boundaries and partial-result semantics. Arbitrary architectural ceilings are forbidden. Mathematical, protocol and representation bounds require justification. Parallel execution MUST define ordering and reproducibility guarantees; nondeterminism MUST be disclosed.

## 6. Integration and compatibility

The file-level specification MUST identify producers, consumers, exact paths, allowed imports, forbidden dependencies, failure propagation and version compatibility. Changes to shared contracts require review of all affected consumers. Unknown extensions MUST be preserved safely or explicitly rejected. Serialized artifacts MUST carry sufficient version and provenance information for their intended use.

## 7. Verification and acceptance

Test repeated faults, exhausted budgets, stale checkpoints and failed recovery verification; never silently accept degraded results.

Acceptance requires evidence tied to the reviewed commit, including relevant positive, negative, boundary and integration tests. Mathematical assumptions and numerical tolerances MUST be justified. A proposed test is not evidence of a passing test. Unsupported functionality MUST be reported explicitly.

## 8. Implementation sequence and review

Establish identities, errors, types, configuration and traits before dependent algorithms and adapters, subject to the actual dependency graph. Review each file contract before implementation. Record unresolved decisions and block affected implementation until resolved. Documentation-only assignments MUST NOT change executable code, manifests or workflows.

## 9. Repository evidence and authority reconciliation

Baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. Inspected excerpts of `src/quantum/resilience/mod.rs`, `src/quantum/resilience/recovery/mod.rs` and root AGENTS.md. The policy facade exceeded the retrieval size limit. Its implementation and nested instructions remain unverified. The root describes a feedback loop, not proof of working recovery. The recovery facade names retry, restart, resume, rollback, checkpoint and recoverer as current modules; migration and compensation are explicitly future modules. Do not register future files before their implementations exist. All requirements below are proposed normative acceptance contracts, not claims of existing APIs.

## 10. Ownership and integration register

| Boundary | Required contract | Forbidden responsibility |
|---|---|---|
| model | Typed incident, evidence, health and uncertainty records | Physical noise simulation |
| detection | Observations to candidate incidents | Unilateral recovery |
| diagnosis | Evidence to ranked hypotheses | Fabricated certainty |
| policy | Authorized actions, budgets and acceptance conditions | Provider execution |
| planning | Immutable dependency-ordered recovery actions | Hidden side effects |
| adaptation | Delegate remapping, recompilation and rescheduling | Duplicate compiler algorithms |
| recovery | Execute authorized recovery mechanisms | Invent retry policy |
| mitigation | Coordinate explicitly authorized estimators | Claim logical error correction |
| checkpoint | Coordinate supported state boundaries | Clone unknown quantum state |
| verification | Independent evidence and acceptance decision | Trust planner assertions alone |
| coordination | Ownership, epochs and distributed fencing | Assume perfect connectivity |
| telemetry/history | Redacted observations and durable audit | Implicit external transmission |
| learning | Optional predictive recommendations | Override security or policy |
| serialization | Versioned resilience artifacts | Duplicate quantum IR |
| errors/limits | Structured failures and invocation budgets | Arbitrary architectural ceilings |

These are responsibility labels; exact physical paths and exports require inventory verification. Canonical qubit identities remain `crate::quantum::ir::qubit::{QubitId, PhysicalQubitId}`. Incident, checkpoint and attempt identities may be resilience-owned; they MUST NOT substitute for job or qubit identity. Hardware owns device observations; ZQN owns physical uncertainty; QEC owns syndrome decoding; runtime owns actual execution and allocation. A recovery plan is not authorization, a reservation or evidence of execution.

## 11. Observation and diagnosis contracts

Each observation MUST carry source identity, execution correlation, sequence or event identity, time domain, freshness, schema version, units and uncertainty where applicable. Distinguish missing evidence, negative evidence and stale evidence. Deduplicate repeated delivery without discarding conflicting observations. Validate before admission; preserve original evidence and transformations. An anomaly is not necessarily a fault and a fault is not necessarily the root cause. Diagnosis MUST state competing hypotheses, supporting and contradictory evidence, model assumptions and confidence semantics. A probability, heuristic score and statistical confidence interval are not interchangeable. Do not normalize incompatible scores into invented probabilities. Correlated observations MUST NOT be counted as independent evidence without justification. Unknown causes MUST remain representable. A detector may recommend isolation; only the authorized policy and execution owners may perform it.

## 12. Policy and resource accounting

Policy evaluation MUST be explicit, versioned and reproducible for equivalent evidence. Hard safety and authorization constraints precede optimization objectives. Intersect caller, deployment, target and security restrictions without relaxing any mandatory constraint. A missing retry ceiling is not infinite permission. Charge attempts, elapsed time, shots, compilation work, memory, communication and mitigation overhead to their respective budgets. Reserve before effects; reconcile actual usage even on failure. Rollback does not refund consumed physical resources. Checked arithmetic MUST reject overflow. Budget exhaustion returns a typed non-success result and preserves evidence. No fixed universal retry count, fidelity threshold, timeout or qubit count. Thresholds require units, model, scope and provenance. Escalation MUST be possible when no safe action remains. Prevent repeated adaptation cycles through explicit progress evidence and bounded invocation policy.

## 13. Recovery planning and transaction protocol

A plan MUST identify the incident, original program fingerprint, affected job, expected state revision, capability and calibration snapshots, required permissions, action dependencies, resource estimates, preconditions, postconditions and verification method. Planning MUST NOT perform provider effects. Reject cyclic action dependencies unless represented by an explicit bounded policy loop. Rank only feasible plans using declared objectives and stable tie-breaking. Before dispatch, revalidate freshness, authorization and resource admission; acquire exclusive execution ownership or a fencing token. Persist intent where crash recovery requires it. Dispatch with an idempotency identity scoped to the operation and provider. Record outcome before advancing dependent actions. On ambiguous submission, reconcile remote state before retrying. Never claim exactly-once physical execution without a supported protocol. Commit only after independent verification; otherwise retain failure evidence and isolate unsafe continuation. Compensation is a new authorized action, not a promise to undo physical effects.

## 14. Recovery mechanisms and quantum-state boundaries

| Mechanism | Preconditions | Required outcome |
|---|---|---|
| Retry | Authorized repeat, known prior outcome or deduplication guarantee | New attempt linked to original; no duplicate acceptance |
| Restart | Accepted restart boundary and reconstructible inputs | New execution identity and verified initialization |
| Resume | Valid resumable state, compatible target and ownership | Continue from verified boundary without repeating completed effects |
| Rollback | Explicitly supported state restoration | Restore only represented state; report irreversible effects |
| Checkpoint recovery | Integrity, freshness, compatibility and restoration evidence | Reconstruct exactly the supported state scope |
| Migration (future) | Approved transfer protocol and target compatibility | Verified transfer or explicit failure |
| Compensation (future) | Authorized compensating action | Recorded effect, not fictional reversal |

Classical metadata cannot restore arbitrary unknown quantum state. Measurement may irreversibly change state; no-cloning prevents generic copying of unknown states. Simulator snapshots, classical control checkpoints, logical encoded-state protocols and provider resumable handles have different guarantees. Checkpoints MUST identify their kind, state scope, execution epoch, mapping, program and artifact identity, dependencies, calibration assumptions, integrity and restore capability. Reject stale or mismatched checkpoints. Reinitializing and replaying a circuit is a new execution, not restoration of the original measurement history. Never promise migration of live quantum state without an applicable physical protocol and verified capabilities.

## 15. Adaptation and mitigation

Remapping delegates to routing; rescheduling delegates to scheduling; recompilation delegates to compiler/backend; QEC adaptation delegates to error correction. Each changed artifact MUST be reverified against the original semantic contract and current target. Invalidate dependent schedules, mappings and estimates when their inputs change. Do not silently substitute unsupported instructions, relax fidelity requirements or change observable meaning. Mitigation methods MUST specify estimator, assumptions, calibration, uncertainty, bias, variance and additional sampling cost. Readout correction requires a valid applicable calibration model; zero-noise extrapolation requires justified scaling and extrapolation; probabilistic cancellation requires a characterized decomposition and overhead accounting. Negative quasi-probability weights are not physical probabilities. Dynamical decoupling requires authorized transformations and timing verification. Mitigated estimates MUST remain distinguishable from raw observations and fault-tolerant corrected results. No method guarantees improved fidelity for every workload.

## 16. Verification and acceptance gate

Verify original semantic identity, action completion, resource ownership, mapping, schedule, target compatibility, result integrity and applicable numerical/statistical requirements independently of the recovery planner. Proposed decision vocabulary: ACCEPT, DEGRADED_ACCEPT, RETRY, RECOVER, ESCALATE, REJECT; exact API names require approved contracts. Degraded acceptance requires explicit prior authorization, quantified deviation and visible provenance. Incomplete evidence MUST NOT become success. A timeout does not establish remote termination. Cancellation request and acknowledged termination are distinct. Partial results require declared scope and must not be presented as complete. A verifier that exhausts its budget returns inconclusive/resource-limited evidence, not a passing result. Acceptance must be tied to the specific artifact and execution epoch; any subsequent material change invalidates it.

## 17. Concurrency, security and persistence

Use caller-owned state and explicit synchronization. Concurrent recoverers MUST NOT act on the same execution epoch without coordinated ownership. Reject stale fencing tokens and late results. Network partitions require an explicit consistency policy; do not assume synchronized clocks or permanent connectivity. Bound queues and work admission by supplied policies; cancellation must propagate to owning operations. Preserve outstanding reservations until their disposition is known. Safe Rust is mandatory under root policy; do not introduce hidden threads, timers, retries or provider calls in foundational modules. Credentials remain in authorized adapters; redact diagnostic payloads and checkpoint metadata. Local observability is distinct from external telemetry, which requires authorization. Optional learning must not upload data or change policy implicitly. Persist versioned records with canonical identities, explicit encoding, integrity validation and migration rules. Treat deserialized plans and checkpoints as untrusted; reauthorize before execution. A digest establishes integrity only relative to trusted expected content, not authenticity or permission.

## 18. Independent-file-first delivery

Proposed order, subject to actual imports: identities and errors; primitive evidence and state models; limits and policy values; capability and execution ports; detection and diagnosis; plan/action contracts; checkpoint contracts; concrete recovery mechanisms; adaptation and mitigation; independent verification; orchestration; coordination and persistence adapters; public facade and integration tests. Each file dossier MUST identify exact path, owner, imports, public signatures, invariants, error variants, resource accounting, cancellation, concurrency, serialization, security, consumers and test oracle. Freeze only after consumer compatibility is verified. Do not create migration or compensation declarations merely to satisfy a proposed tree. Resolve conflicts with approved decisions before modifying existing APIs.

## 19. Mandatory verification matrix

| ID | Scenario | Required oracle |
|---|---|---|
| R01 | Duplicate observation | One incident contribution |
| R02 | Conflicting observations | Conflict retained |
| R03 | Stale calibration | Freshness rejection |
| R04 | Missing evidence | Unknown, not healthy |
| R05 | Correlated evidence | No unjustified independence |
| R06 | Invalid confidence | Structured rejection |
| R07 | Unauthorized action | No dispatch |
| R08 | Exhausted retry budget | Explicit escalation/failure |
| R09 | Accounting overflow | No wraparound |
| R10 | Cyclic plan | Reject or explicit bounded loop |
| R11 | Changed execution epoch | Stale plan rejected |
| R12 | Ambiguous submit | Reconcile before repeat |
| R13 | Duplicate response | Single accepted result |
| R14 | Timeout | No false termination |
| R15 | Cancellation race | Ownership retained until resolved |
| R16 | Two recoverers | Only authorized epoch owner acts |
| R17 | Network partition | No unsafe split ownership |
| R18 | Late result | Reject stale epoch |
| R19 | Classical-only checkpoint | No claim of quantum restoration |
| R20 | Corrupt checkpoint | Integrity failure |
| R21 | Incompatible target | No resume |
| R22 | Restart | Distinct execution identity |
| R23 | Irreversible effect | No fictional rollback |
| R24 | Mapping change | Dependent schedule invalidated |
| R25 | Unsupported migration | Explicit unsupported |
| R26 | Mitigation estimator | Reference bias/variance checks |
| R27 | Unauthorized degradation | Reject |
| R28 | Verification budget exhausted | Inconclusive, not accepted |
| R29 | Deterministic replay | Same decision under same recorded inputs |
| R30 | Secret-bearing provider error | Redacted diagnostics |
| R31 | Unknown required schema | Reject safely |
| R32 | Resource exhaustion | Bounded failure and accounting |
| R33 | Repeated adaptation without progress | Stop according to policy |
| R34 | Post-verification artifact change | Acceptance invalidated |

## 20. Completion and evidence

Acceptance requires actual file inventory, nested instruction resolution, approved contracts, dependency review, meaningful unit and integration tests, mathematical reference checks, fault injection, concurrency and cancellation tests, persistence compatibility and resource measurements. Report commit, configurations, commands, results and unexecuted checks. This revision is documentation only. No compilation, hardware execution or conformance tests were performed. The policy facade size blocker and uninspected child implementations remain open. Neither this document nor the composition root establishes production readiness.
