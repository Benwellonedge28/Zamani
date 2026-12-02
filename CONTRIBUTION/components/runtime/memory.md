# Runtime memory management

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. This document does not authorize source changes or restructuring. Inspect actual manifests, source, module declarations, interfaces and tests before implementation.

## 2. Responsibility

Manage execution-time memory ownership, allocation and accounting under the approved language memory model.

## 3. Interface contract

- Inputs: Allocation request, layout, lifetime, context and resource policy.
- Outputs: Owned allocation or structured allocation failure.
- Define ownership, preconditions, postconditions, invariants, versioning and structured errors in approved file-level contracts.
- Exact signatures and imports MUST derive from inspected authoritative interfaces.

## 4. Domain-specific engineering requirements

Define ownership, borrowing, aliasing, alignment, initialization and lifetime rules at every boundary. Safe Rust MUST be used for first-party implementation unless an audited owner-approved exception applies. External memory and device buffers require explicit ownership and synchronization contracts; a foreign handle is not proof of valid memory access.

Use checked arithmetic for size, offset, stride and alignment calculations. Distinguish invalid layout, representation overflow, quota denial and allocator exhaustion. Reserve resources before allocation where feasible and reconcile accounting on success or failure. Avoid infallible allocation paths for untrusted resource-intensive requests where recoverable allocation is required; document platform abort behavior that cannot be recovered.

Specify allocation ownership, release behavior and accounting for shared buffers, copies, caches and transferred resources. Prevent double charging and premature release. Cancellation and error paths must release reservations and owned resources. Sensitive memory requires a documented retention and clearing policy without unsupported guarantees about compiler or platform behavior.

Define memory ordering and synchronization for shared state. Device or distributed memory adapters must disclose transfer costs, consistency model and failure semantics. Streaming, sparse storage and chunking should be used when appropriate without altering computational semantics.

## 5. Safety and resource policy

First-party implementation MUST use Safe Rust unless an explicitly owner-approved audited exception applies. Reuse canonical identities. Resource budgets MUST derive from configuration, capabilities, authorization or justified representation constraints. No arbitrary architectural ceilings. Define checked arithmetic, resource exhaustion handling, cancellation, backpressure and deterministic behavior where applicable.

## 6. Integration and compatibility

Document actual producers, consumers, exact paths, allowed and forbidden dependencies, version negotiation and failure propagation. Isolate platform-specific representations behind approved adapters. Review affected consumers before changing shared interfaces. Preserve unknown extensions safely or reject them explicitly. Do not silently weaken semantics to obtain compatibility.

## 7. Verification and acceptance

Test overflow, invalid alignment, quota denial, allocation failure, concurrent ownership transfer, cancellation cleanup and accounting reconciliation. Review unsafe dependency boundaries separately.

Evidence MUST identify the reviewed commit, test configuration, expected and observed results and unresolved failures. Planned tests are not passing evidence. Unsupported features MUST NOT be represented as operational.

## 8. Implementation sequence and review

Resolve foundational identities, errors, types, configuration and interfaces before dependent algorithms and integration adapters, following the actual dependency graph. Approve file-level contracts before implementation. Record unresolved decisions and block affected work. Documentation-only assignments MUST NOT change source, manifests or workflows.

## 9. Repository-specific authority and scope refinement

Baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. Reviewed relevant excerpts of `src/zur/memory/mod.rs`, `src/zur/memory/allocator.rs`, `src/classical/memory/mod.rs`, `src/quantum/memory/mod.rs` and root `AGENTS.md` §§20–22. This is a contribution contract, not evidence of successful compilation. The generic responsibility in §2 is refined by the following ownership matrix. No new allocator or garbage collector is authorized.

| Concern | Owner | Runtime obligation |
|---|---|---|
| Allocation request, limits and accounting | `classical::memory::allocation` | Reuse exact types |
| Storage and backend interface | `classical::memory::allocation` | Inject compatible backend |
| Allocation and release | `MemoryAllocation` | Preserve unique ownership |
| Host realization | `HostAllocationBackend` | Check host representability |
| Runtime allocator facade | `zur::memory::allocator` | Re-export, not duplicate |
| Runtime handle facade | `zur::memory::handle` | Preserve `MemoryHandle` alias |
| Accounting facade | `zur::memory::accounting` | Expose canonical counters |
| Logical region descriptor | `zur::memory::region` | Validate metadata only |
| Region identity | `zuir::ids::RegionId` | Preserve identity scope |
| Structural region | `zuir::ir::region` | Do not duplicate IR |
| Ownership contracts | `zuir::ir::ownership` | Preserve semantic obligations |
| Borrow and lifetime correctness | Semantic analysis and verification | Consume validated facts |
| Logical address spaces | `classical::memory::address_space` | Resolve explicit bindings |
| Reclamation | `zur::memory::reclamation` | Reclaim transferred handles only |
| Resource lease | `zur::resources::lease` | Separate reservation from storage |
| Quantum state | `quantum::memory` | Preserve domain-specific handles |
| Physical device information | ZHAL and domain providers | Consume scoped evidence |
| Tensor storage | Existing classical collection authority | Preserve shape and layout |
| Distributed consistency | Distributed subsystem | Use explicit transport contracts |
| Execution session | `zur::execution::session` | Retain references without assuming ownership |

## 10. Allocation admission and transactional accounting

The existing allocator facade documents `AllocationRequest`, `AllocationLimits`, `AllocationAccounting`, `AllocationError`, `AllocationResult`, `AllocationStorage`, `AllocationBackend`, `MemoryAllocator`, `MemoryAllocation` and `HostAllocationBackend` as canonical classical allocation types. Preserve these names and identity; inspect definitions before choosing signatures. The request carries byte quantity, resolved memory-space identity, allocation-class identity and optional diagnostic label. Space and class identifiers are open-ended. A request for device memory MUST NOT silently become a host allocation.

Required lifecycle: validate request and authority; check resolved space support; calculate checked accounting delta; reserve accounting; invoke explicitly supplied backend; validate returned byte quantity and space; commit owned handle. On backend failure or mismatch, dispose of any returned storage according to its contract and roll back reservation exactly once. A provider with ambiguous external effects needs reconciliation, not an invented release confirmation. These requirements refine the documented lifecycle; exact synchronization and error signatures must be verified in the implementation.

For each accounting scope, committed live bytes equal the sum of charged live allocations. Pending reservations must participate in admission so concurrent requests cannot each pass against the same remaining capacity. Counter overflow is a structured error even when no configured limit exists. Reserve both bytes and handle count atomically with respect to admission, or provide an equivalent proven protocol. Do not hold accounting locks across arbitrary provider callbacks. Failure to acquire one budget dimension must not leave the other charged. Account actual overhead separately where the policy requires it; requested bytes alone do not measure resident memory or allocator overhead.

## 11. Representation, layout and address spaces

The documented accounting representation is `u128`; host allocation sizes require checked conversion to the backend's representable size. Do not narrow with unchecked casts. A valid `u128` quantity does not prove that a host can allocate it. A zero-byte request must follow the canonical request contract; do not assume it is either forbidden or free of handle overhead. Validate alignment and stride only at the layer that owns layout, without inventing fields in the existing request. For a dense array, checked products of extents and element size are required before allocation; for a view, validate the reachable offsets and extent, including empty dimensions. Reject arithmetic overflow before backend invocation. Padding, alignment and ABI constraints must be explicit when crossing a foreign boundary.

Logical address-space descriptors are not raw addresses. A region descriptor is not an allocation, a capability grant or proof of lifetime validity. Do not serialize native pointers or Rust object layouts as portable identities. Device storage may be opaque and not CPU-addressable. Access requires an explicit supported operation, correct range, permission and synchronization evidence. Never infer coherent access from a device label or shared-memory marketing name.

## 12. Ownership, borrowing and reclamation

`MemoryHandle` is an alias for the non-Clone `MemoryAllocation`, not a second handle implementation. Moving it transfers ownership. Dropping it releases owned storage and updates canonical accounting under the documented contract; explicit release supports early disposal. Do not infer that dropping a local wrapper confirms remote physical release. For asynchronous or external providers, establish the actual release and uncertainty contract before integration. A borrowed view cannot outlive its owner; a logical region ID cannot extend a borrow. Shared access must use an approved ownership and synchronization abstraction rather than duplicating an owning handle.

Reclamation is opt-in: only a handle explicitly transferred through `ReclamationManager::register_evictable` is eligible. Successful `unregister` returns ownership without releasing storage. Reclamation MUST NOT inspect arbitrary live allocations and free them, infer source-language liveness, or implement tracing GC behind the facade. Define the race between unregister and eviction so exactly one outcome owns the handle. If an eviction cannot be completed, retain an accurate state and diagnostic. Eviction policy must be supplied or documented; deterministic policy requires stable tie-breaking, not pointer order. Reclamation cannot invalidate active authorized views or pending device operations. An evictable designation does not prove that data is reconstructible; the caller must establish any recovery obligation before transfer.

## 13. Resource policy, concurrency and cancellation

Optional live-byte and live-handle budgets are operational controls. Absence of either limit removes only that local check; parent quotas, provider capacity, process address space and security policy still apply. Intersect applicable budgets without silently expanding authority. Explicitly document units, scope, source and lifetime of each budget. Do not add universal MAX_MEMORY, MAX_ALLOCATIONS or fixed device counts. Use bounded admission and backpressure when producers can outrun storage. Streaming and sparse storage are valid only if they preserve required semantics.

Cancellation before reservation must not acquire storage. Cancellation during allocation must preserve enough state to reconcile the eventual backend result. Cancellation after allocation must either transfer a valid handle to its authorized owner or release it through the canonical contract. A cancelled waiter does not prove the provider stopped. In-flight device access must finish or be authoritatively fenced before reuse. Concurrent snapshots must document whether they include pending reservations; they must not be presented as exact physical capacity. Avoid lock-order inversions across allocation, lease, session and provider boundaries. Test cancellation and release races with controlled synchronization rather than sleep-based timing assumptions.

## 14. Heterogeneous and quantum memory

The quantum memory root explicitly separates dense state vector, density matrix, stabilizer, sparse, tensor-network, backend-native and QPU resource representations. A physical qubit or opaque QPU state is not a byte buffer. ZUR MUST NOT convert it into a host allocation merely to satisfy a generic interface. Quantum semantic IDs remain owned by quantum IR; memory-specific IDs remain scoped to their owning subsystem. Dense simulation of n qubits requires 2^n amplitudes or 4^n density-matrix elements; compute representation-specific size and scratch-space estimates with checked arithmetic before admission. Do not impose a universal qubit ceiling based on one dense representation. Quantum memory's documented estimate, validate, reserve, allocate, initialize, commit pipeline must remain authoritative for its managed storage. No implicit representation substitution is allowed when it changes numerical or physical semantics.

For accelerator and distributed storage, distinguish allocation, transfer, visibility, synchronization, ownership transfer and release. Record source and destination spaces, authorized transfer scope, consistency guarantees and completion evidence. Failed transfers must not publish an initialized destination prematurely. Replicas, staging buffers and migration overlap require separate accounting where charged. A snapshot of a simulator may be serializable; an arbitrary unknown quantum state cannot be copied or restored merely from classical metadata. HDL storage and tensor layouts retain their domain contracts. No provider SDK or hardware-specific memory driver belongs in the generic facade.

## 15. Security and isolation

Validate caller authority before allocation or transfer, and before exposing any storage contents. Scope handles and region references to their authorized owner and execution context. Do not treat possession of a serialized identifier as authorization. Prevent cross-session disclosure through reused buffers, caches, diagnostics and failed transfers. Define initialization guarantees before reads; never claim secure erasure merely because a Rust value was dropped. Sensitive clearing must be supported by the actual backend and documented threat model. Avoid recording payloads, secrets, raw addresses or provider credentials in diagnostic labels. External telemetry requires explicit authorization. Safe Rust is mandatory within these modules; foreign adapters require separate approved review, including dependencies and platform assumptions. Safe Rust alone does not prove isolation, correct accounting or absence of denial of service.

## 16. Integration and failure contracts

Use canonical structured allocation errors and preserve their causes when converting to `ZurError` at the runtime boundary. Distinguish malformed request, unsupported space, representation overflow, policy denial, budget exhaustion, backend failure, returned-storage mismatch and uncertain external release. These are required distinctions, not proposed enum variant names. Inspect the actual error vocabulary before implementation. Never classify resource exhaustion as invalid language semantics. Do not retry allocation automatically without a bounded policy and evidence that the previous attempt did not leave resources outstanding. Session accounting references are not owning allocations; a resource lease is not a memory handle. Releasing a lease while dependent storage remains active requires an explicit provider contract. Maintain compatibility of qualified public paths and exact re-exported type identities. Version persistent metadata independently from ABI and allocation implementation versions.

## 17. Independent-file-first integration sequence

The following is a proposed dependency-aware review sequence, not a request to create new source files. First inspect nested instructions, canonical ZUIR identities and ownership contracts, classical allocation types and backend traits, and their tests. Freeze existing errors, request validation, budget units and ownership invariants before reviewing accounting and backend realization. Verify canonical allocation and release paths before the ZUR allocator, handle and accounting facades. Review region descriptors against canonical IDs independently of physical allocation. Review reclamation only after handle ownership and release are established. Integrate session references, leases, cancellation and provider adapters after their respective contracts compile. Register only existing reviewed children in composition roots. Finally run repository-supported formatting, check, tests, lint and relevant feature configurations. Do not create a duplicate allocator to avoid unresolved upstream dependencies. Exact file order must be checked against actual imports and approved contracts.

## 18. Mandatory verification matrix

Each row requires an executable test or independently reviewable evidence appropriate to the owning layer. Tests must use controlled backend doubles for failure injection and real supported adapters for conformance; a mock cannot establish physical hardware support.

| Scenario | Acceptance criterion |
|---|---|
| Valid request | Correct space and bytes, one owned handle |
| Unsupported space | Explicit failure, no silent fallback |
| Invalid identifier | Rejected by canonical validator |
| Zero bytes | Documented canonical behavior |
| Host conversion overflow | Rejected before allocation |
| Dimension product overflow | No wrapped size or allocation |
| Invalid alignment | Rejected by layout owner |
| Out-of-range view | No unauthorized access |
| Byte budget boundary | Exact configured boundary respected |
| Handle budget boundary | Independent count policy respected |
| Absent local limit | Parent and platform restrictions remain |
| Concurrent admission | No aggregate quota overshoot |
| Counter overflow | Structured failure, unchanged state |
| Backend failure | Reservation rolled back once |
| Wrong returned size | Storage rejected and reconciled |
| Wrong returned space | Storage rejected and reconciled |
| Move handle | Ownership transferred, no duplicate charge |
| Explicit release | Canonical accounting reconciled |
| Drop handle | Canonical destruction behavior observed |
| Uncertain remote release | No fabricated physical confirmation |
| Unregistered allocation | Not reclaimed by manager |
| Register evictable | Ownership transferred explicitly |
| Unregister | Returns live handle without release |
| Evict/unregister race | Exactly one ownership outcome |
| Cancellation before admission | No allocation effect |
| Cancellation during backend call | Outstanding effect reconciled |
| Cancellation after allocation | Valid transfer or release |
| Device access in flight | No premature reuse |
| Failed transfer | No false initialized destination |
| Cross-session access | Denied without data disclosure |
| Sensitive buffer reuse | Backend initialization/clearing contract verified |
| Quantum native handle | No forced byte-addressable conversion |
| Dense quantum size overflow | Rejected before reservation |
| Sparse representation | No arbitrary dense-state ceiling |
| Lease versus allocation | Independent lifecycles preserved |
| Session accounting reference | No accidental ownership transfer |
| Public facade identity | Exact canonical types compile through both paths |
| Large workload | Measured resource use within declared policy |

## 19. Evidence and production gate

Record reviewed commit, source paths, nested instructions, supported Rust baseline, feature set, backend identity and version, policy values and units, test commands, expected and observed outcomes, peak accounting and measured resource use where relevant, failure-injection method and unresolved defects. Compare accounting against an independent ownership ledger in tests. Report actual physical measurements separately from requested bytes. Demonstrate deterministic behavior only within the documented scope. Require successful integration of canonical ZUIR identities, classical allocation and runtime facades; no facade-only test proves allocation correctness. Production qualification requires actual provider conformance for each claimed target, security review, concurrency tests and compatibility evidence. No claim of infinite capacity or universal hardware support is permitted.

## 20. Review status and maintenance

This revision is documentation only. The inspected module headers establish ownership and intended behavior, not successful implementation. Full `classical/memory/allocation.rs`, `zur/memory/handle.rs`, `accounting.rs`, `region.rs`, `reclamation.rs`, nested instructions and their tests remain to be inspected. Verify exact zero-byte policy, accounting synchronization, storage disposal on mismatch, remote release semantics and cancellation integration before freezing contracts. Referenced grammar and semantic specifications were not independently read in this revision. No executable tests were run. Any conflict must be resolved under root AGENTS and approved architectural decisions; do not silently alter public interfaces. Keep this document aligned with runtime execution, isolation, portability and classical memory contracts. Final approval remains pending.
