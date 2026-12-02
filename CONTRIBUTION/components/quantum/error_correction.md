# Quantum error correction

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. It does not authorize new implementation, relocation or public API changes. Contributors MUST inspect actual source, manifests, module declarations, tests and approved interfaces before selecting implementation paths.

## 2. Responsibility

Own code models, syndrome interpretation and decoding contracts. The owning component MUST publish its boundary and MUST NOT duplicate responsibilities assigned to other components.

## 3. Interface contract

- Inputs: Code specification, syndrome observations, noise assumptions and resource budget.
- Outputs: Correction or logical-frame update with verification status.
- Preconditions, ownership, units, representation versions and capability requirements MUST be explicit.
- Invalid, unsupported, cancelled and resource-limited operations MUST remain distinguishable from successful results.
- Exact Rust signatures and imports MUST be resolved from approved file-level contracts, not invented by this handbook.

## 4. Engineering requirements

Separate stabilizer representation, distance analysis, syndrome extraction contracts and decoder selection. Distinguish exact distance from bounds and resource-limited estimates. Reuse canonical identities and expose decoder assumptions.

First-party implementation MUST use Safe Rust unless an audited owner-approved exception applies. Canonical identities MUST be reused. Dependencies MUST follow the approved graph; adapters MUST isolate provider-specific representations.

## 5. Resources and execution

Resource-intensive operations MUST declare configurable or negotiated budgets, checked size calculations, cancellation boundaries and partial-result semantics. Arbitrary architectural ceilings are forbidden. Mathematical, protocol and representation bounds require justification. Parallel execution MUST define ordering and reproducibility guarantees; nondeterminism MUST be disclosed.

## 6. Integration and compatibility

The file-level specification MUST identify producers, consumers, exact paths, allowed imports, forbidden dependencies, failure propagation and version compatibility. Changes to shared contracts require review of all affected consumers. Unknown extensions MUST be preserved safely or explicitly rejected. Serialized artifacts MUST carry sufficient version and provenance information for their intended use.

## 7. Verification and acceptance

Check commutation, syndrome consistency and logical equivalence; compare small instances with exhaustive reference calculations; test ambiguous and uncorrectable syndromes.

Acceptance requires evidence tied to the reviewed commit, including relevant positive, negative, boundary and integration tests. Mathematical assumptions and numerical tolerances MUST be justified. A proposed test is not evidence of a passing test. Unsupported functionality MUST be reported explicitly.

## 8. Implementation sequence and review

Establish identities, errors, types, configuration and traits before dependent algorithms and adapters, subject to the actual dependency graph. Review each file contract before implementation. Record unresolved decisions and block affected implementation until resolved. Documentation-only assignments MUST NOT change executable code, manifests or workflows.

## 9. Repository authority and evidence register

This revision is grounded in excerpts retrieved from commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`: root `AGENTS.md` section 33 and `src/quantum/error_correction/{mod,distance,sparse,decoder}.rs`. These establish intended contracts, not passing implementation tests. Before implementation, inspect complete files, nested instructions, actual imports, manifests, consumers and tests. Do not infer module existence from a diagram. The root explicitly states that Rust declaration order does not enforce its dependency graph.

| Owning file (relative to QEC root) | Contract to establish or reconcile |
|---|---|
| `arithmetic.rs` | Checked numerical operations and conversion failures |
| `errors.rs` | Canonical QecError and QecResult; preserve local error causes |
| `version.rs` | Artifact and API compatibility, distinct from IR version |
| `limits.rs` | Declarative QecLimits, units and policy validation |
| `cancellation.rs` | Cooperative cancellation and deadlines |
| `deterministic.rs` | Explicit randomness, ordering and tie-breaking |
| `memory.rs` | Reservation and allocation enforcement |
| `resources.rs` | ResourceManager, cumulative accounting and snapshots |
| `configuration.rs` | Validated invocation configuration |
| `capabilities.rs` | Authorization, not hardware availability |
| `validation.rs` | Structural admission and invariant checking |
| `stabilizer.rs` | Pauli algebra, stabilizer membership and normalizer tests |
| `sparse.rs` | Sparse representation and checked preflight estimates |
| `distance.rs` | Resource-bounded distance verification |
| `syndrome.rs` | Syndrome interpretation and observation semantics |
| `decoding_graph.rs` | Decoder-facing graph and boundary semantics |
| `decoder.rs` | Decoder trait, DecodeInput, DecodeContext and admission |
| `decoder_result.rs` | Canonical DecodeResult, Correction and termination |
| `mwpm.rs`, `union_find.rs` | Concrete decoding strategies |
| `pauli_frame.rs`, `logical_equivalence.rs` | Frame updates and logical correctness |
| `scheduler.rs` | QEC workload admission and lifecycle, not quantum scheduling authority |
| `qpu_adapter.rs`, `syndrome_extractor.rs` | Authorized hardware integration and observation conversion |
| `streaming.rs`, `partition.rs` | Bounded event processing and partition boundaries |
| `verification.rs`, `tests/mod.rs` | Independent correctness evidence and test registration |

Paths in this register beyond the retrieved files are references in their documentation, not independently confirmed implementations. Resolve actual names and dependencies before freezing any contract. The root is composition, metadata and bounded self-check only; it MUST NOT contain decoder mathematics. QEC-specific identifiers identify code objects, rounds, events or decoder jobs, not replacement canonical qubit identities.

## 10. Mandatory file contract and mathematical vocabulary

Every implementation specification MUST state exact path, owner, public signatures, private state, allowed imports, forbidden dependencies, inputs, outputs, dimensions, units, preconditions, postconditions, mathematical assumptions, error conversions, allocation and work accounting, cancellation, concurrency, security, serialization, compatibility, tests and acceptance evidence. A consumer must be able to distinguish a code definition from an instantiated code, a syndrome observation from a decoded hypothesis, and a correction from a verified logical outcome. A physical qubit identifier is not a dense array index; a mapping must explicitly define scope, uniqueness and validity. Code parameters n, k and d refer to the stated mathematical code, not hardware capacity. A distance declaration is a claim until independently verified.

For a binary stabilizer representation, define the ordering of X and Z components, the phase convention, multiplication and the symplectic form. For vectors (x,z) and (u,v), commutation is determined by x·v + z·u modulo two. Check dimension compatibility before algebra. Independent commuting generators of rank r on n qubits describe k=n-r logical qubits when the stabilizer group is valid and excludes negative identity. Dependent generators are not automatically invalid, but rank and consistency must be established rather than counted from rows. Gauge/subsystem and non-stabilizer codes require their own explicitly approved mathematical contracts; do not apply stabilizer-only formulae to them.

## 11. Representation and conversion

Dense, packed and sparse representations MUST implement equivalent declared algebra. Specify zero/identity encoding, phase handling, bit ordering, duplicate-entry policy, index domain, canonical ordering and conversion costs. A sparse Pauli product must combine repeated indices by Pauli multiplication, including phase when represented; it must not merely discard duplicates. Binary matrix duplicate handling must follow the declared GF(2) convention. Graph duplicate edges require an explicit multigraph or canonical aggregation rule; aggregation must preserve the decoder objective. Sparse absence means zero only where the schema says so; missing observations are not zero syndrome.

`sparse.rs` declares ordered maps/sets and estimated per-entry byte constants. Those constants are estimates, not proof of actual allocator consumption or universal limits. Require checked estimates, reservation through the memory authority, and runtime accounting; measure overhead on supported platforms before claiming conservative bounds. A conversion MUST admit both source and destination working sets, including transient storage. Large logical identifiers MUST NOT trigger allocation proportional to the largest identifier unless explicitly justified and admitted. Preserve phase, dimension and identity scope on round trips. Reject incompatible representations before mutation.

## 12. Distance verification

For a stabilizer code encoding logical qubits, distance is the minimum Pauli weight of a nontrivial logical operator in the normalizer outside the stabilizer, with phases interpreted according to the declared quotient convention. The no-logical-qubit case requires a separately specified result; do not invent a finite distance. `distance.rs` declares `DistanceStatus::{VerifiedExact,VerifiedLowerBound,VerifiedUpperBound,Unverified,ResourceLimited,Cancelled}` and `DistanceOptions` with optional weight, work, memory, time and cancellation fields. Preserve these distinctions. A valid witness of weight w establishes an upper bound w; rejection of every candidate of weights below w establishes a lower bound w. Exactness requires both or an independently justified equivalent proof. A partial search at weight w cannot establish that all weight-w candidates are absent. A claimed lower bound must name the completed search range or proof method. A cancelled or resource-limited result may retain independently established bounds but must retain its termination status.

Preflight the code, generator rank, dimensions, policy and search configuration. Enumerate candidates deterministically or use a certified alternative proof method. Check candidate counts and memory estimates without overflowing; poll cancellation at bounded work intervals; account for membership checks and other expensive work rather than treating each candidate as constant cost. Verify witnesses against canonical stabilizer algebra. Record code identity, proof method/version, search coverage, witness, bounds, resource use and termination. `DistanceOptions::from_limits` and `constrain_by_limits` use verification work rather than decoder iteration policy; local options may only narrow the parent policy. The documented absence of a dedicated verification-time field means caller time policy must be explicit, not silently borrowed from decoding. Review the actual validation and accounting implementation before claiming these guarantees.

## 13. Syndrome and decoding graph contracts

A syndrome must bind to code identity, measurement/check identity, round or time reference, ordering convention, observation validity and relevant calibration/noise snapshot. Distinguish raw measurements, parity changes, detection events, erasures and missing observations. Validate dimensions and event ranges before constructing decoder input. Boundary events must be represented according to the code geometry, not invented to make a matching feasible. Graph construction must preserve edge meaning, units, weight convention, directionality, boundary types and mapping back to physical/logical corrections. For probability-derived weights, specify the probabilistic assumptions and handling of zero/one probabilities, nonfinite values and correlated faults. Independent-edge models must not silently claim correlated-noise optimality.

## 14. Decoder lifecycle and strategy correctness

`decoder.rs` owns the common `Decoder` contract and `DecodeContext`; `decoder_result.rs` owns `DecodeResult`. `DecodeInput::new` explicitly does not perform policy validation. Require preflight before dispatch: validate input and configuration, check Capability::Decode, reserve resources, bind deterministic context, check cancellation and select a supported strategy. Execute through the common contract, validate returned correction and termination, reconcile actual resource use, release reservations and publish only the validated result. Concrete implementations must poll cancellation during expensive loops; checks before and after dispatch alone are insufficient. Decoder-local failures must convert to QecError without losing cause or termination classification. No decoder receives unrestricted hardware handles or credentials.

MWPM must define graph construction, matching objective, boundary treatment, tie-breaking and whether the result is exact for that graph. An exact matching is not proof of globally optimal logical decoding under an arbitrary noise model. Union-Find must define cluster growth, parity, boundary merging, peeling and correction construction; do not claim exact MWPM equivalence without proof. Exact small-instance methods may serve as reference oracles, not universal production strategies. Strategy selection must depend on supported input, resource estimates, configured policy and required guarantees; never silently substitute an approximate decoder for an exact request. An empty syndrome may permit an identity correction under the stated model but does not prove absence of logical error.

## 15. Logical correction and fault tolerance

A correction must be dimensionally valid, consistent with the syndrome model and traceable to the originating code and observation. For ideal stabilizer syndrome decoding, compare the syndrome of the proposed correction with the observed syndrome under the declared convention. Equal syndrome alone does not establish logical success: residual errors can differ by nontrivial logical operators. Where reference error is known, verify residual stabilizer membership or the applicable logical equivalence. Where it is unknown, report inference and uncertainty, not certified success. Pauli frame updates must be atomic relative to their round and code version; repeated delivery must not apply a correction twice. Physical correction and virtual frame tracking are distinct operations with distinct authorization. Fault-tolerant logical operations must document fault assumptions, propagation, measurement/reset and classical feedback, and evidence for the claimed protection. Code distance alone is not a measured logical error rate or threshold.

## 16. Resources, cancellation and scale

`QecLimits` is invocation policy; `ResourceManager` accounts actual usage; `memory.rs` owns reservation; estimates are not reservations. Establish checked dimensions, graph sizes, candidate counts, working memory, operation counts, deadlines and communication costs before admission. Nested decoders, retries, partitions and verification share the parent budget; they cannot reset it. An absent local limit does not override a parent limit or guarantee infinite resources. Reject arithmetic overflow and failed reservation explicitly. Release reservations on success, failure and cancellation; do not refund work already consumed. Document platform allocator limitations. No arbitrary fixed maximum qubits, distance, rounds, decoder iterations, partitions or devices may be embedded as a universal architectural rule. Mathematical restrictions and finite representation bounds must be justified separately. Choose sparse, streaming or partitioned methods when evidence supports them; do not claim scalability solely because a type is sparse.

## 17. Streaming, distributed and replay contracts

Define event identity, ordering, deduplication, window boundaries, watermark semantics, backpressure, missing-event handling and late-event policy. A partition must identify shared boundaries, cross-partition edges and ownership of corrections. Independent local matches are not automatically a globally valid match. Verify reconciliation before publication and disclose any approximation. Distributed workers receive scoped authorization, versioned inputs and resource reservations; retries must be idempotent or explicitly compensated. Checkpoints bind code, syndrome range, decoder/version, policy, deterministic state, frame version and resource accounting. Reject incompatible or corrupt checkpoints before resuming. Replay must distinguish deterministic reproduction of a computation from re-execution of a physical experiment. Never replay hardware effects implicitly. Cancellation requests are not proof that remote workers stopped; reconcile outstanding work and report uncertainty.

## 18. Integration, security and compatibility

Consume canonical quantum identities and semantic requirements from quantum::ir, noise assumptions from ZQN, capability and device observations from hardware, timing contracts from scheduling, and recovery requests from resilience. QEC does not own those authorities. Provider-specific syndrome extraction remains in an adapter. Mathematical verification must work without QPU access. A QPU execution-environment classification is informational, not authorization. Require explicit capability, resource admission and approved hardware boundary before physical effects. No implicit network, credential access, telemetry or remote execution. Redact sensitive observations and identifiers according to policy. Persist versioned canonical records with explicit dimensions, units, phase conventions and stable encoding; never persist Rust memory layout or std Hash output. Unknown required semantics fail closed. Optional extensions may be preserved only under a documented compatibility contract. Changes to correction meaning, graph weights, identity scope or frame ordering require migration and consumer review.

## 19. Independent-first implementation and verification gates

Resolve the actual dependency graph before implementation. Establish arithmetic, errors, versions, limits, cancellation and deterministic contracts; then memory/resource accounting, validation/configuration/capabilities; then mathematical representations and code models; then distance and graph contracts; then canonical decoder input/result and execution contracts in actual dependency order; then concrete strategies, frame/equivalence, streaming/distributed integration, adapters and verification. Parent facades are composed after child contracts are established. Do not create placeholders to satisfy module declarations. Inspect whether distance and sparse are actually registered and whether local errors convert to canonical errors; the retrieved root excerpt does not establish either fact. No implementation or API change is authorized by this document.

| ID | Required independent verification scenario |
|---|---|
| QEC01 | Pauli multiplication and phase agree with independent small matrices |
| QEC02 | Symplectic commutation matches direct matrix commutation |
| QEC03 | Reject inconsistent generators containing negative identity |
| QEC04 | Dependent generators produce correct rank and logical count |
| QEC05 | Dense/packed/sparse conversions preserve algebra and dimensions |
| QEC06 | Duplicate sparse entries follow declared algebra |
| QEC07 | Large sparse index does not force dense allocation |
| QEC08 | Invalid indices and dimensions fail before mutation |
| QEC09 | Known small repetition or stabilizer code distance matches exhaustive oracle |
| QEC10 | Logical witness establishes upper bound only without lower proof |
| QEC11 | Exhausted lower weights establish correct lower bound |
| QEC12 | Interrupted weight enumeration never claims exactness |
| QEC13 | No-logical-qubit case follows explicit contract |
| QEC14 | Local distance options cannot enlarge parent limits |
| QEC15 | Verification uses verification work budget, not decoder iteration budget |
| QEC16 | Missing observations remain distinguishable from zero syndrome |
| QEC17 | Syndrome and graph code/round mismatch rejected |
| QEC18 | Invalid or nonfinite edge weights rejected according to model |
| QEC19 | Small MWPM cases agree with exhaustive matching oracle |
| QEC20 | Union-Find correction satisfies declared parity/boundary invariants |
| QEC21 | Equal-cost ties reproduce under deterministic policy |
| QEC22 | Unsupported exact strategy cannot silently fall back |
| QEC23 | Syndrome-consistent logical error is not classified as verified success |
| QEC24 | Duplicate correction delivery cannot double-update frame |
| QEC25 | Unauthorized decode/QPU request has no external effect |
| QEC26 | Memory denial and checked overflow leave state unchanged |
| QEC27 | Cancellation during expensive decoder work preserves termination |
| QEC28 | Partition boundary reconciliation agrees with declared reference |
| QEC29 | Late/missing/duplicate stream events follow explicit policy |
| QEC30 | Corrupt or incompatible checkpoint rejected before resume |
| QEC31 | Replay preserves deterministic inputs and does not repeat hardware effects |
| QEC32 | Statistical logical-error estimates retain sample size and uncertainty |
| QEC33 | Mathematical verification runs without network or physical QPU |
| QEC34 | Versioned artifacts round-trip and reject unknown required semantics |

## 20. Acceptance and evidence

Each scenario requires concrete fixtures, expected outcomes from independent reference calculations, exact commands, configuration, commit identity and observed results. For stochastic claims record model, seed or randomness source, sample size, estimator and confidence method; zero observed failures is not proof of zero failure probability. Report exact, estimated, bounded, unsupported, cancelled and resource-limited outcomes separately. Include resource and cancellation fault injection, concurrency races, compatibility tests and mathematical property tests. Source comments, self-checks and proposed tests do not establish correctness. Reject release claims when proof obligations, actual dependencies, authorization or resource accounting remain unresolved. Record defects in their owning files and obtain approval before implementation changes. This revision is documentation-only; no compilation, decoder execution or mathematical tests were performed.
