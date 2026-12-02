# Zamani Contribution Standard — Concurrency Testing

Path: `CONTRIBUTION/testing/concurrency_testing.md`

Status: Proposed normative contribution contract; subject to repository approval.

## 1. Purpose and authority

Concurrency testing MUST establish observable safety, ordering, progress and resource properties under explicitly described execution conditions. Safe Rust is mandatory under the root governance contract but does not prove freedom from logical races, deadlocks or starvation. This document supplements testing/README.md, unit_testing.md, integration_testing.md, regression_testing.md, property_based_testing.md, resource_testing.md and security_testing.md. Root AGENTS.md and approved component contracts take precedence. POCO-REAF requires preservation of semantics across legal execution strategies, not identical physical schedules.

## 2. Inspected repository baseline

Inspection at commit `86953f4af2459c3a3ebc598397e77fa47938c9af` confirmed this destination absent. AGENTS.md sections 54–56 require explicit nondeterminism, ownership, synchronization, failure handling and distributed ordering. `src/classical/concurrency/mod.rs` composes task, data_parallel, synchronization, atomics, channels, futures and determinism. Its tests check public type exposure and the asynchronization alias, not concurrent execution. `join_all` does not spawn tasks. `src/zur/resources/lease.rs` uses shared Arc ownership and a Mutex-protected lifecycle; callbacks run outside the state lock. Renewing and Releasing are transitional states; failed renewal or release produces Uncertain. Expiration uses Instant::now and does not confirm physical release. These are static observations, not executed verification. The direct clock dependency limits fully virtual-time testing without an approved seam. No new clock API is authorized here.

## 3. Ownership and placement

Local primitive tests belong to their owning module; cross-component tests belong at the nearest existing integration boundary. The harness MUST NOT implement another scheduler, cancellation token, task identity, memory-order vocabulary or resource authority. Use canonical types and injected collaborators. Test-only adapters MUST remain outside production selection paths. A new test directory or dependency requires inspection and approval under repository rules.

## 4. Test contract

Each test MUST identify the subject revision, contract clause, participants, initial state, allowed operations, synchronization points, observable history, safety invariant, progress assumptions, oracle, resource budget and cleanup obligation. Define whether the claim concerns one trace, bounded exploration or a formally proven model. Record the linearization point when linearizability is promised; otherwise use the actual consistency contract. A history includes invocation and response events, identities and causal edges; wall-clock ordering alone is insufficient. A passing finite campaign never proves universal progress.

## 5. Independent implementation sequence

First establish existing contracts and legal state transitions. Next implement independent fixture identities and history recording using canonical types. Then implement pure history oracles and test them against known valid and invalid histories. Add controlled collaborators and synchronization gates before concurrent drivers. Integrate component tests before cross-component and provider tests. Register suites only after files exist. Verify each file independently where feasible and document dependencies, error paths and integration responsibilities. Do not change production semantics to accommodate a test harness without approval.

## 6. Controlled schedules and replay

Prefer barriers, channels and explicit phase acknowledgements to sleeps. A driver MUST distinguish an operation that has entered a boundary from one merely scheduled. A deterministic schedule records actor identity, event order, injected failures and relevant inputs. Replay MUST reject incompatible revisions or explicitly migrate the trace. Explore independent orderings and conflicting operations; pruning requires a justified independence relation. A seed alone is insufficient when OS scheduling or external services affect execution. Stress tests supplement controlled schedules, not replace them. Never require a particular order where the contract permits alternatives.

## 7. Synchronization and atomicity

Test mutual exclusion, publication visibility, ownership transfer, lock ordering and applicable memory-order legality against the authoritative primitive contract. An atomic variable does not make a compound update atomic. Use concurrent histories to detect lost updates and invalid intermediate observations. For lock-free algorithms, distinguish system-wide progress from per-participant progress; do not claim wait freedom from throughput. Test poisoning and recovery only where supported. No unsafe instrumentation may be introduced to manufacture invalid Rust references. External callbacks must not execute under locks where prohibited; test reentrant observation with a controlled callback and bounded supervisor.

## 8. Tasks, futures and channels

Verify task dependency readiness, duplicate completion handling, failure propagation and cancellation using logical task IDs rather than thread IDs. Futures tests MUST distinguish construction, polling, pending, waking, readiness and dropping. Test wake-before-pending and repeated wakes where the executor contract permits them. Do not poll a completed future unless its contract permits it. Joining futures is composition, not evidence of parallelism. Channel tests MUST cover documented ordering, disconnect, capacity and backpressure; no global FIFO across independent senders unless promised. A dropped receiver must not leave an unbounded producer queue. Validate the canonical futures alias with consumer compilation and behavior tests, not a second implementation.

## 9. Lifecycle and cancellation

For each transition, test competing operations before, during and after its commit boundary. Cancellation requested, acknowledged, locally stopped and remotely terminated are distinct. Verify completion racing with cancellation against the declared precedence rule; if no rule exists, record a specification gap rather than choose one. Ensure late responses cannot resurrect terminal state. Test cleanup once per owned resource, including partial initialization and failure. Local drop is not proof of remote release. Use injected cancellation at deterministic boundaries where supported, and distinguish timeout from confirmed cancellation.

## 10. Resource lease reference contract

Use an injected ResourceLeaseAuthority that records actual calls and controls response timing. Acquire a lease through the real manager, clone it and verify that the authority has one reservation. Block renewal inside the authority, observe Renewing through another handle, and attempt release: expect lifecycle rejection and no release callback. Complete renewal with a future expiration and verify shared Active state. Repeat with failed renewal and expired returned instant: expect Uncertain. Block release, observe Releasing, reject competing renewal and release, then confirm Released across clones. A subsequent release returns false without another callback. Failed release must leave Uncertain; retry uses the same lease identity and idempotent authority contract. A callback may inspect state without deadlock. Expired status is not release evidence. Real clock tests must record timing uncertainty; do not assert precise wall-clock timing or claim an injected clock exists. A mock grant proves orchestration only, not physical reservation.

## 11. Resource accounting and backpressure

Exercise simultaneous admission near configured byte, task, queue and reservation budgets. Assert aggregate live accounting and ownership conservation, not just individual success. Rejected work must not consume a reservation or invoke a forbidden backend. Failure after reservation must reconcile or roll back according to the owner contract. Peak accounting is not current accounting. Test queue saturation, producer cancellation, consumer failure and recovery without requiring an arbitrary universal capacity. Use small explicit fixture budgets to reach boundaries safely; large-scale campaigns require separate authorization and actual capacity evidence. No process-wide exhaustion on shared hosts.

## 12. Distributed concurrency

Model message duplication, reordering, loss, delay, partition, restart and uncertain external effects. Test authenticated identities and authorization at the effect boundary, not merely on connection establishment. A retry MUST obey idempotency and reconciliation contracts; do not infer exactly-once effects from one successful response. Test stale ownership and fencing only where supported by the actual protocol. Separate safety from liveness under partition; do not require progress when the declared consistency model forbids it. Use logical causal histories and explicit clock assumptions. Simulated network evidence is not production provider evidence.

## 13. Domain-specific obligations

- Frontend: concurrent independent parses must not share mutable session state; diagnostics retain source revision and identity.
- Semantic analysis: concurrent analysis caches must not publish stale results or confuse distinct configurations.
- ZUIR: pass execution must preserve dependencies, effects and revision-bound analysis validity; parallel execution is legal only under the pass contract.
- Classical: compare parallel reductions using declared numerical and ordering guarantees; do not require bitwise equality where only bounded error is promised.
- Quantum: scheduling must preserve qubit dependencies, measurement feedback and exclusive resource intervals; statistical outcomes are not deterministic traces.
- HDL: verify event ordering and clock-domain assumptions against the declared simulation or synthesis model; software threads are not physical timing evidence.
- AI: concurrent batching must preserve request identity, model revision, privacy and cancellation; stochastic outputs require appropriate statistical oracles.
- Hybrid: verify cross-domain handoffs, ownership and classical feedback causality; no hidden fallback changes semantics.
- Distributed: test duplicate handling, partial failure and recovery under the actual consistency contract.
- ZUR/ZHAL: verify shared lifecycle, capability versus availability, provider callback isolation and uncertain completion; actual device enforcement needs provider evidence.
- Danga: concurrent cache and publication operations must preserve immutable identity, transaction ownership and atomic visibility where promised; failed writers cannot publish valid-looking incomplete artifacts.

## 14. Security and privacy

Concurrent tests MUST exercise revocation versus protected effects, cross-tenant isolation, stale context and resource ownership transfer. A permit is not reusable across requests. Use synthetic identities and secrets; redact traces, panic messages and provider responses. No live credentials or unauthorized external operations. Test isolation and authorization separately. A test-only bypass must never become reachable through a production configuration. Race reproduction must not expose confidential workloads. Report security-sensitive counterexamples through approved private channels.

## 15. Campaign execution and evidence

Define configurable exploration depth, actor count, work, memory, duration and trace-storage budgets per campaign. Distinguish exhaustive exploration of a finite model from sampled schedules. Record skipped schedules, pruning rationale, cancellations and resource exhaustion. A watchdog is a containment mechanism, not proof of deadlock: distinguish blocked progress, slow environment and confirmed wait cycle. A supervisor must terminate isolated workers safely and preserve available evidence. Record toolchain, features, target, executor, seed, schedule, contract version, oracle revision, results and cleanup outcome. Flaky failures remain failures or unresolved evidence; retries are diagnostic, never automatic erasure. No mandatory model-checking library is selected by this document.

## 16. Integration contracts

| Boundary | Consumes | Produces | Failure rule |
|---|---|---|---|
| Component owner → test specification | Approved concurrency semantics | Named obligations and allowed histories | Missing ordering contract blocks normative assertion |
| Fixture → driver | Canonical IDs and controlled collaborators | Isolated initial state | Invalid fixture stops campaign |
| Driver → subject | Authorized operations and schedule | Invocation/response history | Unexpected termination is recorded |
| Subject → resource authority | Existing lease/allocation contracts | Confirmed or uncertain outcome | Never fabricate confirmation |
| History → oracle | Causal events and model revision | Valid, invalid or inconclusive assessment | Incomplete history cannot prove success |
| Counterexample → regression suite | Reproducible failing trace | Minimal preserved regression | Reduction must retain failure signature |
| Campaign → CI | Required matrix and budgets | Evidence with explicit disposition | Skipped required checks cannot pass |
| Evidence → review | Revision-bound results and limitations | Approved or rejected completion | Stale evidence requires revalidation |

## 17. Review and maintenance

Reviewers MUST check oracle independence, schedule sensitivity, allowed nondeterminism, cleanup, resource accounting and actual coverage. A test that always passes when the protected operation is removed is inadequate. Use controlled negative histories to validate oracles. Preserve original counterexamples alongside minimized cases where lawful. Changes to scheduling, synchronization, dependency versions, executor, memory ordering or provider protocol invalidate affected evidence. Quarantine requires explicit ownership, rationale and restoration criteria; it does not waive required verification. Avoid timing-dependent assertions and blanket retries. Document every unsupported platform or unavailable provider as a coverage gap.

## 18. Mandatory acceptance scenarios

The following are required where the relevant contract applies. Each scenario must bind to actual APIs and fixtures before implementation completion; non-applicability requires rationale.

| ID | Stimulus | Required observation |
|---|---|---|
| C01 | Two conflicting updates | No lost update under promised atomic contract |
| C02 | Independent operations reordered | Allowed equivalent history |
| C03 | Invalid history injected into oracle | Oracle rejects it |
| C04 | Incomplete history | Inconclusive, not verified |
| C05 | Replay with changed revision | Reject or approved migration |
| C06 | Lock acquisition conflict | Documented ordering or bounded failure |
| C07 | Reentrant lease observation | Callback can observe transitional state |
| C08 | Clone lease | No extra authority acquisition |
| C09 | Release during renewal | Lifecycle rejection, no release callback |
| C10 | Second renewal during renewal | Lifecycle rejection |
| C11 | Renewal confirmed | Shared active state and new expiration |
| C12 | Renewal fails | Shared uncertain state |
| C13 | Renewal returns expired instant | Contract failure and uncertain state |
| C14 | Release during release | Lifecycle rejection |
| C15 | Renewal during release | Lifecycle rejection |
| C16 | Release confirmed | All clones observe released |
| C17 | Release repeated after confirmation | False result, no extra callback |
| C18 | Release acknowledgement lost | Uncertain, not released |
| C19 | Retry uncertain release | Same identity, idempotent authority behavior |
| C20 | Lease expires | Not usable; no claim of physical release |
| C21 | Concurrent budget admission | Aggregate budget respected |
| C22 | Backend fails after reservation | Accounting reconciled |
| C23 | Queue reaches configured capacity | Documented backpressure |
| C24 | Receiver disconnects | Documented producer outcome |
| C25 | Task dependency fails | Dependent behavior follows contract |
| C26 | Duplicate completion event | No duplicate committed effect |
| C27 | Future returns pending | No fabricated completion |
| C28 | Wake races with pending | No lost progress under executor contract |
| C29 | Future join without executor | No claim of spawned work |
| C30 | Cancellation races with completion | Declared precedence preserved |
| C31 | Late response after terminal state | No unauthorized resurrection |
| C32 | Network message duplicated | Idempotency or explicit rejection |
| C33 | Network partition | Declared safety preserved |
| C34 | Stale authorization context | No unauthorized protected effect |
| C35 | Concurrent independent parsing | No cross-session state contamination |
| C36 | Parallel numerical reduction | Declared error and ordering contract preserved |
| C37 | Conflicting quantum resource intervals | Illegal overlap rejected |
| C38 | Concurrent artifact publication | No valid-looking incomplete artifact |
| C39 | Campaign budget exhausted | Explicit incomplete/resource-limited evidence |
| C40 | Worker stalls or terminates | Contained failure and cleanup disposition |

## 19. Completion gates

A concurrency test file is complete only when its ownership, actual imports, fixture setup, oracle, schedule control, resource policy, error handling, cleanup and evidence are reviewed and applicable tests executed. A component is not concurrency-ready merely because its types compile or implement Send and Sync. Required histories must pass on the approved feature and target matrix. Unsupported obligations remain visible. No weakened assertions, ignored failures or fabricated provider outcomes. Formal claims require separate proof evidence. Documentation completion does not imply executable test completion.

## 20. Outstanding decisions and final declaration

Repository approval is required for a shared schedule explorer, virtual-clock interfaces, trace schema, evidence retention, model-checking dependencies and mandatory CI campaign matrix. Existing lease clock use and provider uncertainty require explicit integration review; no source change is proposed here. The finite acceptance matrix is a minimum applicable verification inventory, not an architectural limit on concurrency. Preserve canonical ownership, Safe Rust, sovereignty and POCO-REAF throughout future implementation. This document is a proposed contribution standard, not a report of executed concurrency tests.
