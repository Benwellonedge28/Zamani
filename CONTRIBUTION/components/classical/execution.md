# Classical execution

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. This document does not authorize source changes or restructuring. Inspect actual manifests, source, module declarations, interfaces and tests before implementation.

## 2. Responsibility

Define the execution boundary for verified classical computations without duplicating runtime or backend ownership.

## 3. Interface contract

- Inputs: Verified artifact or execution representation, capability grant and resource policy.
- Outputs: Typed execution outcome with status, results and provenance.
- Define preconditions, postconditions, invariants, ownership, versions and structured errors in approved file-level contracts.
- Exact Rust signatures and imports MUST be derived from inspected authoritative interfaces.

## 4. Domain-specific engineering requirements

Validate artifact format, version, target compatibility, entry-point signature and capability requirements before execution. Separate preparation, execution and result collection. Runtime services own their approved memory, isolation and lifecycle responsibilities; backend services own target translation. Do not introduce a second authoritative scheduler or allocator through this standard.

Specify argument and result representation, ABI compatibility, memory ownership, external effects and failure propagation. Distinguish normal completion, program error, unsupported capability, cancellation, resource exhaustion and infrastructure failure. Partial results require explicit validity and completeness metadata. Retrying an effectful computation requires an approved idempotency or compensation contract.

Define concurrency, synchronization, memory ordering and cancellation boundaries consistent with the language memory model. Resource reservations MUST be released on all terminal paths. Cancellation MUST NOT imply rollback of already committed external effects. Checkpointing and migration require versioned state and explicit compatibility checks.

Portable artifacts MUST declare target requirements and required adaptation; unsupported hardware MUST fail before unsafe execution. Execution provenance SHOULD identify artifact identity, relevant configuration and target capabilities without exposing secrets or unnecessary personal data.

## 5. Safety and resource policy

First-party implementation MUST use Safe Rust unless an explicitly owner-approved audited exception applies. Reuse canonical identities. Resource budgets MUST derive from configuration, capabilities, authorization or justified representation constraints. No arbitrary architectural ceilings. Define checked size calculations, allocation failure handling, cancellation, backpressure and deterministic behavior where applicable.

## 6. Integration and compatibility

Document producers, consumers, exact paths, allowed and forbidden dependencies, version negotiation and failure propagation. Isolate target-specific representations behind approved adapters. Review affected consumers before changing shared interfaces. Preserve unknown extensions safely or reject them explicitly. Do not silently weaken semantics to obtain compatibility.

## 7. Verification and acceptance

Test artifact rejection, ABI mismatch, capability denial, cancellation, cleanup, concurrent execution and resource exhaustion. Compare observable results across supported execution targets under the declared semantic and numerical policies.

Evidence MUST identify the reviewed commit, test configuration, expected and observed results and unresolved failures. Numerical tolerances require justification. Planned tests are not passing evidence. Unsupported features MUST NOT be represented as operational.

## 8. Implementation sequence and review

Resolve foundational identities, errors, types, configuration and interfaces before dependent algorithms and integration adapters, following the actual dependency graph. Approve file-level contracts before implementation. Record unresolved decisions and block affected work. Documentation-only assignments MUST NOT change source, manifests or workflows.

---

## 9. Repository-grounded execution authority

Baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. The inspected excerpts of `src/classical/execution/mod.rs`, `src/classical/concurrency/mod.rs`, `src/zur/mod.rs`, `src/zhal/mod.rs` and relevant root `AGENTS.md` establish the following boundaries. This supplement is proposed normative guidance, not proof of implementation or authorization to restructure. Resolve nested instructions and inspect actual child signatures before implementation.

| Owner | Required contract | Forbidden responsibility |
|---|---|---|
| `frontend::semantic` | Validated requirements, effects and source meaning | Physical dispatch |
| `zuir` | Canonical computational representation and verification | Device allocation |
| `classical::zcir` | Classical adapters over canonical IR | Competing graph or identity authority |
| `classical::execution::plan` | Logical steps, dependencies, deterministic ordering | Physical execution |
| `classical::execution::requirements` | Requirement aggregation and completeness | Inventing source semantics |
| `classical::execution::capabilities` | Assessment against supplied scoped evidence | Discovery or authentication of evidence |
| `classical::execution::placement` | Abstract placement intent | Assigning physical workers |
| `classical::execution::partitioning` | Logical partitions and dependencies | Physical data movement |
| `classical::execution::scheduling` | Schedule from explicit durations, capacities and dependencies | Dispatch or resource discovery |
| `classical::execution::fallback` | Ordered alternatives and retained outcomes | Proving arbitrary alternatives equivalent |
| `classical::concurrency::task` | Logical task descriptors and lifecycle contracts | Independent runtime executor |
| `classical::concurrency::futures` | Executor-independent composition | Implicit task spawning |
| `classical::concurrency::synchronization` | Synchronization contracts and local primitives | Global scheduling |
| `classical::concurrency::atomics` | Atomic descriptions and memory-order validation | Redefining synchronization types |
| `classical::concurrency::channels` | Local channel and buffering semantics | Implicit distributed transport |
| `classical::concurrency::data_parallel` | Logical index domains and partitions | Physical worker allocation |
| `classical::concurrency::determinism` | Ordering and reproducibility policies | Guaranteeing arbitrary execution deterministic |
| `backend` | Target-specific artifact generation | Source semantic reinterpretation |
| `zhal` | Physical provider and hardware evidence | Independent allocator |
| `zur` | Operational sessions, leases, dispatch and lifecycle | Domain plan construction |
| `distributed` | Distributed placement and execution infrastructure | Classical semantic ownership |
| `stdlib` | Shared provider, capability and context contracts | Duplicate domain-specific identities |

ZHAL documentation references both `crate::zur` and `crate::runtime`; the latter is not established as a current crate-root module by this inspection. Resolve the reference through an approved compatibility review. Do not invent an alias. The classical concurrency facade explicitly aliases `asynchronization` to `futures`; do not register a second implementation or retire legacy tests without migration evidence.

## 10. Planning and admission lifecycle

The following is a conceptual integration contract, not a new Rust enum or mandatory new directory. Separate each transition and retain its evidence:

1. Accept a validated canonical computation or compatible artifact reference with explicit invocation arguments and policy.
2. Resolve required semantic, numerical, effect, ABI and capability obligations. Record unresolved obligations without converting them into optional preferences.
3. Construct logical plan steps with stable scoped identities, input/output contracts and dependency kinds. Reject duplicate identities, missing dependencies and illegal cycles. Dynamic control flow must use its approved representation, not an invented static DAG interpretation.
4. Validate the plan independently of the planner. Bind the validation evidence to the exact plan revision and relevant inputs.
5. Obtain authorized capability observations from the owning provider or runtime interface. Assess scope, freshness, trust, compatibility and completeness.
6. Assess target feasibility, placement intent, partitioning, scheduling and resource estimates. A feasibility decision is not a reservation.
7. Submit the verified plan or artifact to the owning execution service for authorization and admission. Recheck mutable evidence at the point of use.
8. Obtain confirmed resource leases, prepare inputs and validate ABI, isolation and effect permissions. Release acquired leases if preparation fails.
9. Dispatch only after mandatory checks pass. Record submission identity and distinguish acknowledged submission from ambiguous transport failure.
10. Collect typed outcomes, verify result completeness and required postconditions, commit permitted outputs and release resources according to actual lifecycle state.

A plan may be useful for analysis even when infeasible. Analysis output MUST NOT be labeled executable. A dry run MUST NOT dispatch work; discovery or external queries still require their own authorization. A valid plan cannot grant permissions or manufacture resources. Do not treat a planner returning success as execution evidence.

## 11. Requirements, capability evidence and placement

A requirement expresses what must be supplied; a preference ranks otherwise acceptable realizations; a constraint excludes invalid realizations; a hint may be ignored without semantic change. Capability evidence describes what a scoped provider or target can supply. Feasibility combines relevant evidence with the actual workload and policy. Availability is a time-dependent observation; reservation is a confirmed allocation. Preserve these distinctions in APIs and diagnostics.

Requirement aggregation MUST preserve provenance and completeness, including conditional requirements, units, multiplicity and mutually incompatible obligations. Do not merge incompatible resource kinds by adding their numeric values. Unknown mandatory capability evidence is not satisfied. Explicitly distinguish unsupported, denied, stale, conflicting and unavailable evidence. Do not invent hardware capabilities from a target name or processor count.

Placement intent describes required locality, affinity, isolation, communication and compatibility, without binding a physical device. Physical placement belongs to the appropriate runtime or distributed authority. Verify placement against the current resource snapshot and authorization. Accelerator support requires explicit representation, numerical, memory-transfer and synchronization contracts; the presence of a GPU does not establish any particular kernel is executable.

## 12. Partitioning and scheduling

Logical partitions MUST cover the required index domain with no unintended gaps or overlaps. Overlap is legal only when the algorithm explicitly requires it and defines ownership and merge semantics. Empty domains and zero work must be represented without fabricating work. Use checked arithmetic for range ends, strides, products and offsets. Partition count is not worker count; avoid allocating a record per possible index when a lazy representation suffices.

For each dependency edge, verify that its predecessor's required completion or event occurs before the dependent step can proceed. For a static nonpreemptive schedule with duration d and start s, compute finish using checked s+d. Resource occupancy for each resource must not exceed its supplied capacity over overlapping intervals; use an explicit interval convention, normally half-open intervals, and define zero-duration event semantics. Distinguish precedence, synchronization, communication and resource constraints. A dynamic event must not be treated as already resolved.

Verify that each scheduled step corresponds to the intended plan, preserves effects and ordering, and satisfies all applicable deadlines and resource constraints. Use resource-indexed interval or event structures rather than dense time-by-worker matrices unless explicitly justified and admitted. Report complexity and worst-case behavior; do not promise optimal scheduling merely because a feasible schedule exists. Revalidate schedules when the target snapshot, plan or policy changes.

## 13. Execution models and artifact contracts

ZUR documents runtime-free, runtime-enabled and hybrid execution. Preserve all three as architectural options, not claims of current support. A runtime-free AOT artifact must carry or satisfy its required platform and ABI contracts without a separately installed ZUR. Runtime-enabled execution activates only configured services. Hybrid execution explicitly coordinates direct, managed and provider-backed work, including ownership and failure boundaries.

Before execution validate artifact identity, integrity, authenticity where required, schema, target architecture, ABI, entry point, argument/result types, alignment, endianness, calling convention, required features and permitted effects. Never infer executable compatibility from a file extension. A portable artifact may require authorized target adaptation; portability does not mean every machine can execute the same native binary. Unknown mandatory extensions must fail closed. No implicit download, remote execution or provider substitution is permitted.

Input ownership, borrowing, copying and transfer must be explicit. A device buffer or opaque handle is not a host pointer. Validate lengths and layouts before transfer. Define completion fences before reading results, reusing buffers or releasing device resources. Safe Rust is mandatory for first-party classical implementation; foreign interfaces require approved safe boundaries and dependency review.

## 14. Concurrency, numerical semantics and cancellation

Logical task IDs must not encode physical worker identity. Validate task graphs and dependency scopes. Futures require an executor to poll them; joining futures does not spawn tasks or guarantee parallelism. Preserve the canonical `futures` module and compatibility alias. Adapt cancellation and task identities across classical and ZUR boundaries using explicit scope and lifecycle contracts; inspect actual types before assuming interchangeability.

Parallel execution must preserve required observable ordering, synchronization, ownership and numerical behavior. Reordering floating-point reductions can change results; require the declared numerical policy and approved reduction strategy. Do not replace a strict reproducibility contract with a tolerance without authorization. Atomic ordering must be valid for the selected operation and language memory model; a stronger or weaker ordering is not automatically interchangeable when observable behavior or progress guarantees matter.

Cancellation is cooperative unless the owning executor explicitly provides another safe mechanism. Distinguish requested, observed and confirmed stopped states. A request does not establish rollback, termination or resource release. Poll at bounded work checkpoints where practical; document noninterruptible operations. Propagate cancellation to child work and await confirmed cleanup or transfer responsibility to an authorized supervisor. Do not publish incomplete output as complete. Preserve committed external effects and report uncertainty rather than pretending they were undone.

## 15. Resource accounting, fallback and failure semantics

Use explicit budgets for work, time, memory, queued operations, transfer bytes, concurrency and provider usage as applicable. No arbitrary universal ceiling. Absent local budget does not mean infinite resources or bypass of parent policy. Intersect applicable budgets, check estimates before allocation, reserve before dispatch and account for actual consumption. Include temporary buffers, duplicated inputs, result storage and concurrent work in peak estimates. Use checked arithmetic and fallible allocation where supported; do not promise recovery from every allocator abort.

Fallback candidates must independently satisfy semantic equivalence, capabilities, security, resource and numerical requirements. A candidate's lower cost is not proof of equivalence. Retain ordered attempt outcomes, consumed resources and failure causes. Retry only within explicit policy and after establishing whether previous effects occurred. Ambiguous submission requires reconciliation or a verified idempotency contract; never blindly repeat irreversible effects. Do not silently switch from local to remote execution or from exact to approximate computation.

Distinguish invalid input, unsupported semantics, infeasibility, denied authorization, resource exhaustion, cancellation, program failure, infrastructure failure, ambiguous submission and verification failure. Preserve causes when converting component errors into `classical::error` or canonical diagnostics. Human-readable messages are not stable error codes. Partial results require explicit scope and validity. Release leases on terminal paths when safe; if work may still be running, retain or transfer lease responsibility rather than prematurely freeing resources.

## 16. Security, evidence and compatibility

Treat artifacts, plans, provider observations, arguments and serialized results as untrusted. Validate before expensive allocation or effects. Enforce least privilege, isolation, capability grants, path and device scope, and explicit network authorization. A capability declaration is not an authorization grant. Do not expose credentials, raw secrets or unnecessary personal data in diagnostics or provenance. Do not introduce mandatory telemetry, remote services or hidden execution dependencies.

Record plan/artifact identity and revision, semantic and numerical policy, target and provider identity, capability snapshot, relevant configuration, authorization scope (not secret tokens), resource reservations, attempt outcomes, cancellation state, result verification and unresolved obligations. Distinguish measured from estimated quantities. Use canonical serialization and versioning owned by the relevant subsystem; a digest alone is not proof of authenticity or semantic validity. Deterministic reports must use stable ordering independent of hash iteration or concurrent completion order. Preserve unknown optional metadata safely and reject unknown mandatory semantics.

## 17. Independent-file-first implementation and integration

The following order is a proposed review sequence, not a verified dependency graph. Inspect each actual file and its nested instructions before freezing signatures. Start with canonical requirement, identity, error, policy and resource contracts; then review `plan` and `requirements`, capability evidence assessment, placement and partitioning, scheduling and fallback. Review concurrency task and synchronization foundations before dependent atomics, channels, futures and data-parallel integration according to actual imports. Finally connect approved ZUIR, backend, ZHAL and ZUR adapters, module registration and end-to-end verification. Existing public paths must not be renamed merely to fit this sequence.

Every file-level contract MUST state its exact path, owner, public API, allowed dependencies, forbidden dependencies, canonical identity reuse, invariants, error conversion, resource estimates and admission, cancellation, deterministic behavior, compatibility, security, tests and integration consumers. Independent foundational files must not import nonexistent future modules. Adapters must use actual upstream signatures, not speculative stubs. Do not add a second executor, scheduler, resource allocator or capability registry to satisfy a missing integration. Resolve contradictions through an approved architectural decision before changing ownership.

## 18. Mandatory verification matrix

These are required scenarios, not executed tests. Each test must specify fixture, policy, expected result and observed evidence. Use independent reference calculations or oracles where applicable.

| ID | Scenario | Required outcome |
|---|---|---|
| EX01 | Duplicate plan step identity | Structured rejection before dispatch |
| EX02 | Missing dependency | Rejection with offending identity |
| EX03 | Illegal static dependency cycle | Rejection without partial schedule |
| EX04 | Valid dynamic dependency | Preserved unresolved event obligation |
| EX05 | Empty logical work domain | No fabricated work |
| EX06 | Partition gaps | Coverage validation fails |
| EX07 | Unauthorized overlap | Ownership validation fails |
| EX08 | Range arithmetic overflow | Explicit error before allocation |
| EX09 | Unknown mandatory capability | Not feasible or unresolved, never accepted |
| EX10 | Stale capability snapshot | Reassessment required |
| EX11 | Conflicting capability evidence | Explicit conflict, no silent selection |
| EX12 | Capability present but permission denied | No dispatch |
| EX13 | Feasible plan without reservation | No claim of admitted execution |
| EX14 | Reservation race | Reassess or reject safely |
| EX15 | Resource interval overlap exceeding capacity | Schedule verification fails |
| EX16 | Dependency order violation | Schedule verification fails |
| EX17 | Time arithmetic overflow | Structured failure |
| EX18 | Deadline infeasible | Explicit infeasibility |
| EX19 | Artifact integrity mismatch | Reject before execution |
| EX20 | ABI or entry-point mismatch | Reject before invocation |
| EX21 | Unsupported mandatory artifact extension | Reject explicitly |
| EX22 | Runtime-free compatible artifact | No unnecessary ZUR service requirement |
| EX23 | Unconfigured runtime service | No implicit activation |
| EX24 | Unauthorized remote fallback | No network dispatch |
| EX25 | Approximate fallback under exact policy | Reject candidate |
| EX26 | Ambiguous effectful submission | Reconcile, no blind retry |
| EX27 | Exhausted cumulative attempt budget | Stop with retained outcomes |
| EX28 | Cancellation before dispatch | No execution effects |
| EX29 | Cancellation during noninterruptible work | Report pending stop, retain lease responsibility |
| EX30 | Cancellation after committed effect | Report effect; no fabricated rollback |
| EX31 | Preparation fails after reservation | Safe cleanup or explicit transferred responsibility |
| EX32 | Floating-point reduction reorder | Enforce declared numerical policy |
| EX33 | Invalid atomic ordering | Structured rejection |
| EX34 | Future composition without executor | No claim of spawned execution |
| EX35 | Concurrent completion order changes | Stable report order where required |
| EX36 | Partial result | Explicit completeness and validity scope |
| EX37 | Secret-bearing provider failure | Redacted diagnostics with preserved cause |
| EX38 | Plan changes after verification | Invalidate stale evidence |
| EX39 | Large sparse logical domain | No unjustified dense allocation |
| EX40 | Cross-target equivalent execution | Independent observable-result comparison under declared policy |

## 19. Acceptance and evidence gate

Before approving a file, verify its actual dependency graph, canonical type reuse, compilation under the supported Rust baseline, formatting, lint, unit tests and applicable integration tests. Before approving the component, demonstrate plan-to-runtime integration, capability denial, resource accounting, cancellation races, fallback safety, artifact validation and cross-target semantic preservation. Record commands, commit, toolchain, configuration, fixtures, expected and observed outcomes, failures and unexecuted checks. A successful module declaration or a documented contract is not evidence that a feature works. Never weaken tests or verification to obtain a passing status.

## 20. Revision disposition

This documentation-only revision preserves the existing contribution text and expands its engineering requirements. Repository inspection was limited to the named root/facade excerpts and relevant AGENTS lines. Individual child implementations, nested instructions, actual type conversions, runtime integration and referenced grammar specifications remain unverified. The proposed sequence requires dependency review. No compilation, tests, source edits, commits or pull requests are authorized by this document. Final approval remains pending the repository-wide contribution review.
