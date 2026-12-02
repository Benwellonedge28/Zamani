# Quantum routing

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. It does not authorize new implementation, relocation or public API changes. Contributors MUST inspect actual source, manifests, module declarations, tests and approved interfaces before selecting implementation paths.

## 2. Responsibility

Map logical resources to permitted physical connectivity. The owning component MUST publish its boundary and MUST NOT duplicate responsibilities assigned to other components.

## 3. Interface contract

- Inputs: Verified IR, topology, placement constraints and calibration snapshot.
- Outputs: Mapping and routed operations with provenance.
- Preconditions, ownership, units, representation versions and capability requirements MUST be explicit.
- Invalid, unsupported, cancelled and resource-limited operations MUST remain distinguishable from successful results.
- Exact Rust signatures and imports MUST be resolved from approved file-level contracts, not invented by this handbook.

## 4. Engineering requirements

Track logical-to-physical mapping across swaps and dynamic operations. Respect directed connectivity, unavailable resources and native operation constraints. Report infeasible mappings explicitly.

First-party implementation MUST use Safe Rust unless an audited owner-approved exception applies. Canonical identities MUST be reused. Dependencies MUST follow the approved graph; adapters MUST isolate provider-specific representations.

## 5. Resources and execution

Resource-intensive operations MUST declare configurable or negotiated budgets, checked size calculations, cancellation boundaries and partial-result semantics. Arbitrary architectural ceilings are forbidden. Mathematical, protocol and representation bounds require justification. Parallel execution MUST define ordering and reproducibility guarantees; nondeterminism MUST be disclosed.

## 6. Integration and compatibility

The file-level specification MUST identify producers, consumers, exact paths, allowed imports, forbidden dependencies, failure propagation and version compatibility. Changes to shared contracts require review of all affected consumers. Unknown extensions MUST be preserved safely or explicitly rejected. Serialized artifacts MUST carry sufficient version and provenance information for their intended use.

## 7. Verification and acceptance

Verify every physical interaction against topology and preserve logical semantics; test disconnected devices, mapping changes and resource exhaustion.

Acceptance requires evidence tied to the reviewed commit, including relevant positive, negative, boundary and integration tests. Mathematical assumptions and numerical tolerances MUST be justified. A proposed test is not evidence of a passing test. Unsupported functionality MUST be reported explicitly.

## 8. Implementation sequence and review

Establish identities, errors, types, configuration and traits before dependent algorithms and adapters, subject to the actual dependency graph. Review each file contract before implementation. Record unresolved decisions and block affected implementation until resolved. Documentation-only assignments MUST NOT change executable code, manifests or workflows.

---

## 9. Repository authority and reconciliation

This expansion is a proposed contribution contract, subordinate to root and nested AGENTS.md and approved designs. Evidence baseline: commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, root AGENTS.md §36 and inspected excerpts of `src/quantum/routing/mod.rs` and `mapping.rs`. The requested `placement.rs` was absent; the root assigns initial placement to `layout`. Do not create a competing placement module merely to match terminology. The root describes topology as a routing representation of physical connectivity; hardware remains authoritative for observations of actual devices. A routing graph is a scoped projection, not a second hardware inventory.

The mapping implementation imports `LogicalQubitId` and `PhysicalQubitId` from routing `types.rs` and explicitly describes conversion at the IR adapter. This differs from the repository-wide canonical identity direction. Until the actual types and consumers are reviewed, treat these as existing routing-local representations, not permission to create another canonical identity. Require an approved reconciliation decision before changing public signatures. Conversion MUST preserve identity, scope and representability; numeric equality alone is insufficient. Reject ambiguous or lossy conversion. The inspected mapping uses two HashMaps and sorts exported assignments; deterministic output does not establish deterministic internal search. Snapshot export allocates and sorts; account for both costs. The stated average constant-time lookup is not a worst-case guarantee.

## 10. Ownership and file contracts

The following register reflects the root's documented namespaces, not independent confirmation of every child file. Before implementation resolve each actual path, nested instruction, signature and dependency. No new directory or file is authorized by this register.

| Owner under routing/ | Contract and required evidence |
|---|---|
| types | Routing vocabulary and movement descriptors; identity conversion tests and explicit scopes |
| errors | Routing-wide structured failures; preserve mapping-local causes without dependency cycles |
| topology | Immutable graph projection and directed operation legality; compare against hardware evidence |
| mapping.rs | Bidirectional placement and atomic changes; inverse-map invariants and rollback tests |
| config | Policy, objective selection, budgets, deterministic context; validate before work |
| cost | Comparable objective values and uncertainty; checked arithmetic and units |
| result | Verified mapping, operations, metrics and provenance; distinguish incomplete results |
| path | Graph traversal and path primitives; directed reachability and independent shortest-path oracle |
| candidates | Legal candidate enumeration and ranking; stable ties and bounded expansion |
| layout | Initial placement subject to pins, availability and lifetime; no hidden movement |
| algorithms | Strategy contract and implementations; no dependency on router or transpiler |
| moves | Semantic movement and permutation effects; verify operation and mapping together |
| cache | Scoped reusable results; invalidation and bounded retention |
| parallel | Independent trials and deterministic reduction; aggregate budget enforcement |
| distributed | Explicit inter-module movement and communication constraints; no implicit teleportation |
| plugins | Caller-owned registration and extension contracts; validate identity and authority |
| router | Admission, selection, orchestration and transactional publication |
| verification | Independent structural, mapping, executability and semantic checks |
| transpiler | Canonical IR conversion and compiler integration; preserve provenance and unsupported semantics |
| mod.rs | Composition and selective exports; no search implementation |

Each implementation contract MUST identify exact input/output types, ownership and lifetime, valid state transitions, failure categories, complexity, budget consumption, cancellation points, deterministic ordering, version compatibility and independent test oracle. Freeze only after actual producer and consumer signatures agree. A module declaration is not implementation evidence.

## 11. Mapping mathematics and identity

For a live logical set L and permitted physical set P, placement is a partial injection m: L → P. Every forward association has exactly one inverse association. Equal map lengths alone are insufficient: verify both directions and absence of collisions. All required live logical resources MUST be assigned at each executable boundary. A partial map is legal during planning only when explicitly classified. Physical IDs are scoped to device and topology revision; logical IDs are scoped to program identity and lifetime. Never infer physical availability from an index range.

A physical permutation π updates placement to π∘m. Apply the permutation to the pre-mutation snapshot, not to progressively overwritten entries unless the contract explicitly specifies sequential swaps. Validate every endpoint and collision before committing. Distinguish a logical program SWAP (changes logical state) from an inserted routing SWAP (changes placement while preserving intended logical computation). A virtual relabeling is legal only when the equivalence model and all consumers account for it; it is not physical movement. An unoccupied location is not necessarily initialized, clean or available. Reuse requires verified lifetime, reset and resource policy.

Mapping snapshots describe classical placement state, not unknown quantum states. Restoring a snapshot cannot reverse physical execution. Failed planning may roll back local state, but executed operations require runtime/resilience recovery. Snapshot identity, program revision, topology revision and live resource scope MUST be checked before reuse.

## 12. Topology and operation legality

Represent connectivity as directed, typed relations with explicit operation family, operand ordering, parameter restrictions, resource scope and evidence version. Multi-resource interactions may require hyperedges or a typed capability predicate; pairwise adjacency does not establish native multi-qubit legality. Preserve unavailable resources, reserved resources, disabled links, asymmetric interactions and unknown capability states. A graph edge is not proof of a native SWAP, simultaneous use or current reservation.

Topology projection MUST preserve hardware identity, calibration validity, instruction-set revision and the assumptions used to exclude resources. Missing duration or error rate remains unknown, not zero. A stale observation may support a clearly labelled hypothetical plan only when policy permits; it cannot authorize submission requiring fresh evidence. Revalidate at the handoff to scheduling and execution. If evidence changes, invalidate dependent plans or replan under explicit authority. Routing MUST NOT contact providers directly to repair missing evidence.

## 13. Placement, paths and movement

Initial layout MUST honor pinned resources, allocation scope, logical lifetimes, native interaction constraints and caller preferences in their declared priority order. Reject conflicting mandatory pins before search. Layout may use interaction graphs, weighted matching, heuristics or exact search under declared budgets. Distinguish an infeasibility proof from failure of a heuristic to find a solution.

Path search MUST define directed edge eligibility, cost domain and termination. Dijkstra-style search requires nonnegative weights; negative or nonfinite weights require rejection or an explicitly suitable alternative. Unreachable destinations are not zero-length paths. Source equal to destination is a valid empty path only when the resource itself is valid. Check arithmetic when accumulating costs; never use overflowed values as preferred candidates. All ties use documented stable ordering when deterministic mode is requested.

Movement descriptors MUST identify affected physical endpoints, expected input mapping, output mapping, required native realization and provenance. A bridge interaction may preserve mapping while implementing a nonlocal logical interaction; verify its ancillary-state assumptions. A SWAP decomposition is owned by synthesis or lowering, not invented by the mapping primitive. Route unsupported native operations to the approved decomposition boundary or return unsupported. No silent substitution of a different gate.

## 14. Algorithm selection and objectives

Basic, shortest-path, lookahead, SABRE-style, noise-aware and dynamic strategies are documented by the root. Each concrete strategy MUST specify applicability, candidate-generation completeness, termination, deterministic tie rules, approximation status and complexity. A heuristic is not an optimal solver. Exact optimality claims require a certificate or exhaustive proof under the declared objective and feasible set. Search exhaustion MUST retain the distinction between no candidate found, proven infeasible and budget exhausted.

Objectives may include movement count, estimated depth, duration, fidelity proxy, resource contention and communication cost. Every metric MUST declare units, direction, scope and whether it is measured or predicted. Do not add unlike units without explicit normalization and weights. Mandatory constraints are not soft penalties. Pareto selection requires explicit dominance and tie policy. Products of independent success probabilities are valid only under the independence assumption; correlated noise requires ZQN evidence or an explicitly authorized approximation. A lower predicted error is not measured fidelity. Routing cannot claim a schedule makespan before scheduling establishes it.

## 15. Semantic preservation and dynamic programs

For unitary regions with initial and final placement isometries, verify that routed evolution intertwines with logical evolution on the admitted subspace, including ancilla initialization and cleanup assumptions. Equality up to global phase is acceptable only where the enclosing context cannot observe that phase. Controlled use can make a formerly global phase relative and observable. For measurements and feedback, compare outcome-labelled instruments and subsequent classical control, not only final marginal probabilities. Reset, allocation, release and measurement are semantic boundaries; do not commute movement through them without proof.

At branch joins, either reconcile placement on every incoming path or represent path-dependent mapping with an approved consumer contract. Loops require an invariant or explicit per-iteration mapping evolution. Dynamic resource allocation must be scoped to the live path. Preserve classical result identity and measurement bit ordering across final permutations. For logical/fault-tolerant workloads, respect code blocks, transversal constraints and logical resource boundaries supplied by QEC; do not replace logical operations with physical operations without approved lowering.

## 16. Transaction, resources and determinism

Admit validated input, resolve policy and snapshot evidence before search. Stage candidates privately, validate each committed movement and independently verify the complete candidate before publication. Failure leaves caller-owned program and mapping unchanged. Partial candidates may be returned only under a documented partial-result contract and MUST NOT be presented as executable. Resource consumption already incurred is not refunded by rollback.

Use checked arithmetic for vertex/edge counts, candidate products, queue sizes, matrix dimensions, memory estimates and counters. Dense all-pairs tables can require O(V²) storage; path enumeration and placement search may grow combinatorially. Prefer sparse adjacency, lazy candidates, bounded queues, incremental mapping changes and cache eviction when justified. Account for snapshots, sorting, worker copies, verification and serialization, not only the main graph. No arbitrary universal maximum qubit count, graph size, trial count or search depth. Configured budgets and representable bounds are explicit invocation constraints. An absent local limit does not imply unlimited allocation or override parent policy.

Poll cancellation during graph expansion, candidate scoring, trial reduction and verification. A timeout is not proof that workers have stopped; join or isolate outstanding work before releasing reservations. Parallel trials share aggregate budgets and derive randomness from explicit seed and stable trial identity. Winner selection MUST not depend on completion order in deterministic mode. HashMap iteration MUST NOT decide candidate ordering, serialized identity or ties. Record nondeterminism when requested execution cannot provide reproducibility.

## 17. Distributed routing, cache and security

Distributed plans MUST distinguish local moves, remote gates, entanglement generation, teleportation and classical communication. Model link direction, availability, fidelity, latency, entanglement consumption, heralding and failure outcomes explicitly. Teleportation is not cloning; require classical feedforward and frame updates where applicable. Routing plans declare dependencies and resource requirements; scheduling owns actual timing and runtime owns execution. Network partition or lost acknowledgement cannot be treated as completed movement.

Cache keys MUST include semantic input fingerprint, identity scope, topology/instruction/calibration revisions, algorithm version, configuration, objective and applicable policy. Cache hits require current admission and validation. Never reuse a result across incompatible devices merely because local numeric IDs match. Bound retention, isolate tenants and avoid credentials in cache keys or diagnostics. Plugins MUST receive least-authority interfaces and validated inputs; registration does not confer hardware access. Unknown required extensions fail closed. Persistence MUST use versioned canonical encoding, checked lengths and explicit identity conversion; native usize layout and randomized hash values are not portable encodings. No implicit network access or telemetry.

## 18. Integration and independent-first sequence

The proposed dependency order follows the documented root, subject to actual imports: establish routing identity reconciliation and local error contracts; complete mapping, topology and configuration foundations; establish cost/result contracts; implement path, candidate and layout primitives; freeze algorithm and movement contracts; implement strategies; add bounded cache, parallel and distributed extensions; integrate router, verification and transpiler; finalize composition and cross-component tests. Resolve any dependency cycle through an approved narrower contract, not duplicate types. Verification contracts must be available before a router can publish a verified result, even if the full verification implementation is integrated later.

The transpiler consumes verified canonical IR and emits routed IR or an explicitly versioned routing artifact with original logical identity, initial/final mappings, movement trace and evidence. Hardware supplies topology and native legality; ZQN supplies applicable uncertainty; optimization supplies approved synthesis; QEC supplies logical constraints; scheduling consumes dependencies and resource occupancy requirements; runtime performs authorized execution. Benchmarking observes outcomes without becoming a dependency of routing. No source, manifest, workflow or public API change is authorized by this documentation revision.

## 19. Mandatory verification scenarios

Tests MUST use independent reference oracles where possible, explicit fixtures and documented expected outcomes. These are requirements, not executed results.

| ID | Scenario | Required outcome |
|---|---|---|
| R01 | Duplicate physical assignment | Reject; both maps unchanged |
| R02 | Inconsistent inverse map | Detect despite equal lengths |
| R03 | Atomic permutation cycle | Match independently computed permutation |
| R04 | Invalid final endpoint in batch | No partial mutation |
| R05 | Snapshot from another scope | Reject restoration |
| R06 | Large sparse physical ID | No dense allocation by largest ID |
| R07 | Lossy IR identity conversion | Structured rejection |
| R08 | Conflicting pinned layout | Reject before search |
| R09 | Disconnected graph | Distinguish unreachable from exhausted search |
| R10 | Directed asymmetric gate | Reject illegal operand direction |
| R11 | Adjacent but unsupported gate | Explicit synthesis handoff or unsupported |
| R12 | Native multi-qubit interaction | Verify full ordered operand predicate |
| R13 | Missing calibration | Unknown remains unknown |
| R14 | Stale topology revision | Invalidate dependent plan |
| R15 | Negative path cost | Reject or select suitable approved algorithm |
| R16 | Nonfinite/overflowing cost | Never rank as valid |
| R17 | Small graph shortest path | Match exhaustive independent oracle |
| R18 | Heuristic search exhausted | No false infeasibility or optimality claim |
| R19 | Routing SWAP vs logical SWAP | Preserve intended logical evolution |
| R20 | Bridge with dirty ancilla | Reject unsupported assumption |
| R21 | Final measurement permutation | Preserve logical outcome labels |
| R22 | Controlled phase-sensitive region | Reject invalid phase equivalence |
| R23 | Divergent branch mappings | Reconcile or preserve explicit path dependence |
| R24 | Loop mapping invariant | Verify repeated iteration behavior |
| R25 | Cancellation during search | No executable success publication |
| R26 | Aggregate parallel budget | All workers respect shared admission |
| R27 | Different worker completion order | Same deterministic winner |
| R28 | Cache revision mismatch | Miss or revalidate, never blind reuse |
| R29 | Remote link failure | No fabricated movement completion |
| R30 | Plugin without hardware authority | Deny effectful access |
| R31 | Malformed serialized mapping | Reject before publication |
| R32 | Independent verifier rejects candidate | Caller state unchanged |

## 20. Acceptance and evidence

Acceptance requires reviewed file contracts, actual dependency graph, nested instructions, successful applicable build/lint/test evidence, independent mathematical reference cases, resource-bound tests, deterministic replay evidence and integration verification tied to a specific commit. Record input and output fingerprints, topology and calibration revisions, algorithm and policy versions, seed, termination status, resource consumption, mapping trace, verification method and unresolved assumptions. Performance claims require workload and environment evidence. Provider availability, native movement support and distributed execution are not established by interface declarations.

Open reconciliation items: routing-local identity representations versus canonical IR identities; actual child paths and imports; mapping allocation accounting and worst-case complexity; supported non-circuit workloads; executable verification and nested instructions. The inspected excerpts do not establish production readiness. Keep this document proposed until the owner approves it and affected contracts are reconciled. Do not report tests as passed merely because scenarios are specified.
