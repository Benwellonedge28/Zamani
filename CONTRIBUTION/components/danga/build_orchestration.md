# Build orchestration

Status: Proposed normative contribution standard

## 1. Purpose

Execute verified build plans with explicit dependencies and permissions.

## 2. Governing authority

Root AGENTS.md, applicable nested instructions and approved Danga designs govern this document. Resolve conflicts before implementation. This document does not authorize new source paths or claim existing functionality.

## 3. Planning

Construct a task graph from resolved packages, target profiles, toolchain identity and declared inputs. Validate dependency edges and output ownership before execution. Distinguish host tools from target artifacts.

## 4. Execution

Schedule ready tasks under negotiated CPU, memory and storage budgets. Propagate cancellation and dependency failures; never run a dependent task after an invalid prerequisite. Isolate untrusted build scripts using supported enforcement mechanisms and fail closed when required isolation is unavailable.

## 5. Outputs

Capture structured diagnostics, artifact digests and provenance. Publish outputs atomically where supported; interrupted or failed tasks must not become successful cache entries. Explicitly classify nondeterministic or externally dependent tasks.

## 6. Safety and resources

First-party implementation MUST use Safe Rust unless an explicitly approved audited exception applies. Fallible operations MUST return structured errors. Operational budgets MUST derive from configuration, capabilities or policy; justified representation and protocol bounds MUST be documented. Cancellation MUST preserve consistent state.

## 7. Integration and implementation order

Before implementation, identify actual owning files, canonical types, imports, consumers, error contracts and compatibility obligations. Establish independent identities and interfaces before dependent services and adapters. Each nontrivial file requires an approved file-level contract and integration tests. Do not modify manifests, source or CI during documentation-only work.

## 8. Acceptance criteria

Tests demonstrate dependency ordering, failure propagation, cancellation, resource contention and cache-safe output publication. Record the inspected commit, exact tests, results and unresolved limitations. Unsupported behavior MUST NOT be represented as success.

---

## 9. Authority, scope and baseline

Repository evidence: commit `86953f4af2459c3a3ebc598397e77fa47938c9af`; root AGENTS.md section 46; Danga master design sections 7–10 and planned directory inventory; core identity specifications `task.md` and `run.md`, revision 0.2. These are design authorities, not evidence of working executors. The following refinements are proposed contribution requirements, subject to ratification of individual file contracts. Danga-owned targets MUST forbid unsafe code as required by its master design; the general exception wording in section 6 does not itself authorize an exception.

A build is an authorized transformation of a declared input snapshot into verified outputs. A task declaration is not an invocation, a graph is not an executable plan, a plan is not authorization, a reservation is not execution, a process exit is not artifact verification, and a staged artifact is not a committed result. Every boundary MUST retain evidence of these distinctions. POCO-REAF requires preservation of computational intent and explicit target adaptation, not universal native binary compatibility.

## 10. Ownership and planned source inventory

All paths below are relative to `crates/danga/src/` and are taken from the master design inventory. They are planned, not confirmed implemented. Parent modules compose children and expose reviewed contracts; they MUST NOT contain competing engines.

| Owner | Required contract | Forbidden responsibility |
|---|---|---|
| `build/graph/node.rs` | Immutable task instance description and references | Process spawning |
| `build/graph/edge.rs` | Typed prerequisite relationship | Implicit execution |
| `build/graph/dag.rs` | Validated graph and adjacency | Worker allocation |
| `build/graph/cycle.rs` | Cycle detection and witness | Silently deleting edges |
| `build/planning/inputs.rs` | Declared input snapshot | Secret acquisition |
| `build/planning/outputs.rs` | Output declarations and ownership | Durable publication |
| `build/planning/fingerprint.rs` | Build input identity composition | Cryptographic implementation |
| `build/planning/plan.rs` | Immutable validated build plan | Granting permissions |
| `build/execution/dispatch.rs` | Coordinate ready build tasks through execution contracts | Second process engine |
| `build/execution/incremental.rs` | Reuse decisions backed by dependency evidence | Compiler semantic analysis |
| `build/execution/invalidation.rs` | Dirty-set propagation | Unverified function dependency inference |
| `build/report/status.rs` | Evidence-backed build status | Invented success |
| `build/report/metrics.rs` | Measured resource and timing observations | Scheduling policy |
| `build/report/summary.rs` | Aggregate task outcomes | Hiding failures |
| `compiler/ports/` | Versioned compiler request, response and capability boundary | Compiler internals |
| `compiler/adapters/` | Translate approved compiler contracts | New language semantics |
| `compiler/integration/` | Diagnostics, artifacts and cancellation adaptation | Competing artifact authority |
| `execution/` | Invocation, ready queue, local and remote execution | Dependency resolution |
| `resource/` | Capacity, demand, admission and accounting | Build graph ownership |
| `sandbox/` | Required isolation and enforcement | Granting implicit trust |
| `cache/` | Verified lookup, insertion and retention | Declaring compiler equivalence |
| `artifact/` | Stage, verify and commit artifacts | Source-language type ownership |
| `transaction/` | Durable intent, state and recovery | Pretending irreversible effects can roll back |
| `storage/ports/` | Persistence, locking and atomicity contracts | Build policy |
| `provenance/` | Material and subject evidence | Authorization |
| `api/application/` | Shared application orchestration | Bypassing domain services |

The graph and plan layers MUST be independently testable with no concrete process, filesystem, registry or network implementation. Concrete adapters implement injected interfaces. Compiler core MUST NOT depend on Danga. Any additional source file requires an approved design change, not merely a desire to match a directory template.

## 11. Identity and graph invariants

Use canonical `TaskId` from `core/identity/task.rs`: project plus exact UTF-8 task name, nonempty and free of Unicode control characters. It is never a filesystem path. Manifest policy may be stricter; do not silently normalize. Duplicate declarations return `core.conflict`. A renamed task has a new identity unless a manifest-level alias explicitly maps it.

`RunId` from `core/identity/run.rs` is a separate 32-byte attempt identity supplied by an injected entropy source. All byte patterns are valid representations; uniqueness is enforced at durable registration. Collision is `core.conflict`, entropy failure `core.io`. Resume retains the ID; a new attempt records its parent and obtains a new ID. Do not derive it from time, host identity or global counters. Do not put it in the build fingerprint. Its fixed width is a representation contract, not a task-count ceiling.

A declaration may expand to multiple task instances for targets, profiles or arguments. The instance identity contract MUST be ratified before implementation; do not overload TaskId or RunId to distinguish these instances. Graph edges reference validated instances and specify their dependency meaning. Unknown endpoints, ambiguous output producers and incompatible dependency kinds MUST fail before dispatch. Self-edges and cycles are invalid for the build DAG. A source-language cycle is not necessarily a build cycle; compilation units and language-level cycles remain compiler-owned.

Use sparse adjacency indexed by validated instance identities. Validate endpoints and construct indegrees using checked arithmetic. Kahn traversal with a deterministic ready ordering can establish acyclicity; if vertices remain, derive an actual cycle witness using iterative traversal of the residual graph. Do not label every residual vertex a cycle member. Expected graph traversal cost is O(V+E) excluding ordering, identity comparison and storage costs; ordered queues add logarithmic operations. No recursive traversal proportional to untrusted graph depth without an admitted stack strategy. Duplicate edges must be rejected or canonicalized consistently before indegree computation under an approved edge contract.

## 12. Planning and snapshot contract

The planner consumes a verified resolved graph, lockfile revision, manifest/configuration provenance, target requirements, compiler/toolchain descriptor, input snapshot and policy context. Resolve host tools separately from target outputs: a cross-compiled executable is not automatically runnable on the build host. Capability support is distinct from availability and reservation. Missing required capabilities yield an actionable unsupported result rather than silently selecting another target.

Each task plan declares its inputs, output ownership, dependency edges, invocation arguments, working-root reference, permitted environment, resource demand, required isolation, external effects and verification criteria. These are conceptual fields; exact Rust signatures and persistent schema require approval. Plan creation MUST NOT execute scripts. Discovery requiring network access is itself an effect and requires prior authorization; offline mode denies it. Dry-run cannot silently perform network discovery or write project state.

Snapshot mutable files by a reviewed stable-read or immutable staging mechanism. Record content digests and relevant file metadata under the approved canonicalization policy. Detect changes between planning and consumption; replan or fail rather than execute a plan against a different input universe. Reject output aliases, path traversal, symlink escapes and collisions under the actual target filesystem semantics. Logical path normalization is not proof of filesystem containment. If containment cannot be enforced safely, refuse the operation.

## 13. Fingerprints and incremental invalidation

A fingerprint MUST bind all output-affecting inputs: canonical source digests, resolved dependency graph and selected features, compiler and toolchain identity, target and ABI, flags, relevant environment, declared generated inputs, task parameters and policy-sensitive inputs. Include schema and algorithm identifiers. Use canonical writer contracts rather than Rust memory layout, `std::hash::Hash`, locale-dependent ordering or concatenation without field boundaries. Do not include credentials, attempt IDs or unrelated wall-clock timestamps. Secret-dependent outputs require an approved non-disclosing identity and reuse policy; otherwise disable shared caching.

Build fingerprints are not ArtifactId: the former identifies declared transformation inputs; the latter identifies immutable output bytes. A matching key is not proof of integrity or trust. Validate expected output manifest, digests, compatibility and provenance on every reuse under explicit storage policy. A missing, corrupted or untrusted entry cannot become a successful hit. Quarantine integrity failures through cache ownership and report the reason. A policy change that invalidates prior trust must prevent reuse even when bytes match.

Maintain reverse dependency indexes. Seed dirty nodes from changed or removed inputs, changed toolchain/target/policy, missing outputs and invalid evidence. Propagate to dependent nodes with a visited set and cancellation checks. Reuse unaffected outputs only when their dependency evidence remains complete. Unknown dynamic inputs invalidate the affected scope conservatively. Function-level caching is prohibited without compiler-provided dependency and invalidation contracts; compilation-unit reuse is the fallback only when its own inputs are complete. Never infer function equivalence from text similarity or names.

## 14. Scheduling, admission and execution

The dispatcher consumes the immutable plan and verified prerequisite outcomes. The execution scheduler owns the ready queue, priority and reservations. A node becomes ready only after all required predecessors have accepted outputs. An optional or order-only edge, if approved, must have distinct semantics and tests; do not infer optionality from failure. Deterministic tie-breaking applies to equivalent scheduling inputs, not to physical completion times.

For each ready instance: check cancellation and current authorization; request admission against negotiated capacity; reserve resources; establish required sandbox; resolve verified inputs; journal intent before effects; invoke the approved adapter; collect outputs and diagnostics; verify outputs; stage accepted results; release or reconcile reservations; publish through the transaction authority. No lock may be held across an unbounded external wait unless its contract explicitly permits it. A stale fencing token MUST NOT commit.

Resource demand is not actual usage. Account for CPU, memory, storage, accelerators, workers and provider-specific resources using explicit units and checked conversions. Include graph storage, queue entries, staging, output buffering, logs and retries in applicable budgets. No fixed worker count, graph size or retry count as an architectural ceiling. Limits come from caller policy, negotiated capacity and representational bounds. Missing budget does not mean infinite resources. Admission denial is distinct from permanent unsupported capability. Waiting requires an injected cancellation-aware mechanism, not busy polling. Oversized tasks must fail or use an explicitly supported partition strategy, not wait forever.

## 15. Compiler and heterogeneous integration

Use `compiler/ports/{adapter,request,response,capabilities}.rs` as the planned integration boundary. Negotiate interface versions before invocation. Preserve canonical compiler diagnostics, source spans and artifact manifests through adapters; do not invent successful outputs on missing compiler results. Compiler verification remains mandatory. Danga may request compilation, optimization or verification through approved contracts but cannot implement competing ZUIR, domain IR, lowering or scheduling semantics.

Target descriptors remain extensible. Host/target architecture, ABI, operating system, runtime requirement, domain capabilities and physical resource needs are separate. Quantum execution requires appropriate backend capabilities, calibration and authorization; stochastic verification uses approved statistical criteria, not fabricated bitwise equality. HDL synthesis and hardware deployment use delegated tools and explicit effects. AI, embedded and accelerator tasks obey the same dependency, admission and evidence rules. A new domain should integrate through adapters without changing generic graph algorithms.

## 16. Isolation, remote execution and cancellation

Build scripts and hooks are untrusted effects, not privileged because they appear in a manifest. Require scoped filesystem, process, network, credential and resource permissions. Pass arguments as structured values; no shell interpolation of untrusted text. Use explicit working roots and environment allowlists. Fail closed when required sandbox enforcement is unavailable. No mandatory telemetry, remote authorization, AI or registry access for locally trusted artifacts.

Remote dispatch requires authenticated worker identity, negotiated capability, scoped credentials, approved data export, required isolation and verifiable output receipts. Registration alone is not trust. Bind receipts to attempt, plan, input and output identities. Reject stale or mismatched receipts. Never export local secrets or source material beyond approved scope. Offline mode must prevent remote dispatch and network fallback.

Cancellation stops new admission, propagates to children and requests termination through the owning execution adapter. A cancellation request or timeout is not confirmation that a remote process stopped. Reconcile uncertain effects and reservations before retrying. Independent branches may continue only under an explicit failure policy; dependents of invalid prerequisites cannot run. Partial outputs remain staged or quarantined and must not be published as successful build results.

## 17. Transactions, recovery and reporting

Use the master design transaction states prepared, executing, verifying, committed, aborted and recovery-required. Exact transition APIs belong to transaction specifications. Journal intent before external effects. Verify staged outputs before committing references. Atomic replacement is conditional on the storage provider's guarantees; multi-object publication needs a transaction or recoverable commit protocol. A process exit code of zero is insufficient to establish accepted artifacts.

On restart, reconcile durable intent, staged content, receipts, locks and fencing tokens. Never overwrite user modifications during recovery. Remote uncertain outcomes require reconciliation using stable idempotency references; a new RunId does not make an irreversible action safe to repeat. Preserve prior committed state on failure wherever supported and report irreversible effects explicitly. Garbage collection cannot remove live leased inputs or outputs.

Reports distinguish accepted, failed, blocked, cancelled, incomplete and recovery-required outcomes conceptually; ratify exact status types before implementation. Preserve causal prerequisite references and original typed errors. Measure durations and resource usage through injected observation interfaces. Unknown measurements remain unknown, not zero. Stable report ordering is independent of worker completion order. Record plan identity, input snapshot, compiler/target versions, output digests, verification evidence, policy decisions and attempt lineage. Redact credentials and sensitive paths under explicit policy.

## 18. Independent-file-first integration sequence

Proposed dependency order, subject to actual file-level graph review:

1. Ratify core identity, digest, version, error, units and canonical writer contracts; verify parent exports.
2. Establish graph node and edge contracts, including instance identity and dependency semantics; then graph validation and cycle detection.
3. Establish input and output models and fingerprint contract; then immutable plan construction.
4. Establish compiler ports, execution requests/outcomes, resource admission, sandbox and storage ports independently of concrete adapters.
5. Establish cache verification and transaction staging interfaces; then incremental invalidation and reuse decisions.
6. Integrate dispatch with the existing execution scheduler and compiler adapter; do not duplicate ready queues or process engines.
7. Integrate reports, provenance and application orchestration; register composition modules only when their children exist.
8. Verify local, offline, cross-target and remote integration separately. Enable optional capabilities only after their enforcement and failure paths are verified.

Every file contract MUST specify inputs, outputs, invariants, exact public types, dependencies, error mapping, complexity, allocation and cancellation boundaries, compatibility, tests and consumers. Do not create placeholder implementations or edit foundational contracts later merely to accommodate unreviewed downstream assumptions. Necessary corrections require impact review and authorization. Cargo workspace integration and coexistence with `zamani-pkg` remain separate approved changes.

## 19. Mandatory verification matrix

These are required scenarios, not executed tests. Use injected providers, deterministic fixtures and fault injection; do not require real resource exhaustion or live remote infrastructure for unit tests.

| ID | Scenario | Required evidence |
|---|---|---|
| B01 | Empty valid graph | Defined no-work outcome, no process invocation |
| B02 | Linear prerequisites | Consumer starts only after accepted producer |
| B03 | Diamond graph | Shared prerequisite executed once per instance |
| B04 | Self-edge | Rejected before effects |
| B05 | Multi-node cycle | Actual closed cycle witness |
| B06 | Residual downstream vertex | Not falsely labeled cycle member |
| B07 | Unknown endpoint | Typed validation failure |
| B08 | Duplicate edge | Approved rejection or canonicalization; correct indegree |
| B09 | Duplicate declaration | core.conflict |
| B10 | Same task, different arguments | Distinct instance/fingerprint as specified |
| B11 | Resume | Same RunId and reconciled state |
| B12 | Retry | New RunId, parent reference, unchanged input fingerprint |
| B13 | Attempt collision | core.conflict; no overwrite |
| B14 | Entropy failure | core.io; no attempt publication |
| B15 | Input changed after planning | Replan or reject; no stale success |
| B16 | Target changed | Fingerprint changes |
| B17 | Compiler version changed | Reuse invalidated |
| B18 | Feature changed | Affected dependencies invalidated |
| B19 | Unrelated RunId changed | Fingerprint unchanged |
| B20 | Corrupted cache bytes | No accepted hit; integrity evidence |
| B21 | Trust policy changed | Unacceptable cache entry rejected |
| B22 | Unknown dynamic input | Conservative invalidation |
| B23 | No function dependency contract | Function cache disabled |
| B24 | Output path collision | Rejected before execution |
| B25 | Symlink escape | Containment enforcement denies |
| B26 | Cross-target executable | Not invoked as host tool without compatibility |
| B27 | Resource admission denied | No invocation or leaked reservation |
| B28 | Deep sparse graph | No arbitrary depth ceiling; admitted iterative traversal |
| B29 | Accounting overflow | Structured failure, no truncation |
| B30 | Prerequisite fails | Required dependent blocked |
| B31 | Cancellation while waiting | No new admission; wait terminates |
| B32 | Cancellation during execution | Child cancellation and reconciliation evidence |
| B33 | Required sandbox unavailable | Fail closed |
| B34 | Offline remote request | No network call |
| B35 | Unauthorized export | No source or credential transfer |
| B36 | Remote receipt mismatch | No accepted output |
| B37 | Remote timeout | Uncertain state retained until reconciliation |
| B38 | Zero exit, missing output | Verification failure |
| B39 | Crash before commit | Prior committed state remains valid |
| B40 | Stale fencing token | Commit denied |
| B41 | Crash after external effect | Reconcile before retry |
| B42 | Concurrent independent tasks | No output collision; correct accounting |
| B43 | Unknown metric | Report unknown, not fabricated zero |
| B44 | Equivalent graph insertion orders | Stable canonical plan and report ordering |
| B45 | Secret in environment | Redaction and no plaintext cache-key disclosure |
| B46 | Unsupported target capability | Explicit diagnostic, no silent substitution |

## 20. Acceptance and maintenance gate

Before declaring build orchestration implementation-ready, resolve instance identity, edge semantics, output ownership, fingerprint schema, resource units, execution status and transaction durability contracts. Record approved compiler interface versions and actual owning paths. Confirm root and nested instructions, Cargo integration and dependency direction. Verify each named scenario with a test identifier, exact command, commit, feature set, target and result. Run applicable debug/release tests and repository-required formatting, linting and compilation checks once the crate exists. A skipped or unavailable check is not a pass. Include complexity measurements for representative sparse and high-fanout graphs, resource accounting under contention and cancellation latency under declared conditions; do not impose arbitrary performance ceilings without approved evidence.

Review every change to task identity, graph semantics, fingerprint fields, compiler contracts and persistent receipts for backward and forward compatibility. Changes to canonical bytes require versioned migration. Preserve offline operation and sovereignty. A new provider cannot bypass the same authorization, isolation, verification and transaction gates. Documentation-only contributions MUST NOT modify source, manifests or CI. This document establishes contribution requirements; it does not certify implementation, executed tests or production readiness.

End of `CONTRIBUTION/components/danga/build_orchestration.md`.
