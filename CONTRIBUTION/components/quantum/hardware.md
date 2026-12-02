# Quantum hardware abstraction

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. It does not authorize new implementation, relocation or public API changes. Contributors MUST inspect actual source, manifests, module declarations, tests and approved interfaces before selecting implementation paths.

## 2. Responsibility

Expose device capabilities and execution contracts without owning program semantics. The owning component MUST publish its boundary and MUST NOT duplicate responsibilities assigned to other components.

## 3. Interface contract

- Inputs: Verified target-compatible artifact, device identity, capabilities and authorization.
- Outputs: Job lifecycle and execution observations with provenance.
- Preconditions, ownership, units, representation versions and capability requirements MUST be explicit.
- Invalid, unsupported, cancelled and resource-limited operations MUST remain distinguishable from successful results.
- Exact Rust signatures and imports MUST be resolved from approved file-level contracts, not invented by this handbook.

## 4. Engineering requirements

Separate discovery, calibration, topology, submission, cancellation and result retrieval. Treat provider data as untrusted. Negotiate capabilities and calibration freshness; distinguish simulator and physical execution.

First-party implementation MUST use Safe Rust unless an audited owner-approved exception applies. Canonical identities MUST be reused. Dependencies MUST follow the approved graph; adapters MUST isolate provider-specific representations.

## 5. Resources and execution

Resource-intensive operations MUST declare configurable or negotiated budgets, checked size calculations, cancellation boundaries and partial-result semantics. Arbitrary architectural ceilings are forbidden. Mathematical, protocol and representation bounds require justification. Parallel execution MUST define ordering and reproducibility guarantees; nondeterminism MUST be disclosed.

## 6. Integration and compatibility

The file-level specification MUST identify producers, consumers, exact paths, allowed imports, forbidden dependencies, failure propagation and version compatibility. Changes to shared contracts require review of all affected consumers. Unknown extensions MUST be preserved safely or explicitly rejected. Serialized artifacts MUST carry sufficient version and provenance information for their intended use.

## 7. Verification and acceptance

Test unsupported operations, stale calibration, duplicate submission, timeout and ambiguous job status; never report successful execution without evidence.

Acceptance requires evidence tied to the reviewed commit, including relevant positive, negative, boundary and integration tests. Mathematical assumptions and numerical tolerances MUST be justified. A proposed test is not evidence of a passing test. Unsupported functionality MUST be reported explicitly.

## 8. Implementation sequence and review

Establish identities, errors, types, configuration and traits before dependent algorithms and adapters, subject to the actual dependency graph. Review each file contract before implementation. Record unresolved decisions and block affected implementation until resolved. Documentation-only assignments MUST NOT change executable code, manifests or workflows.

## 9. Architectural authority and evidence register

This extension is normative proposed contribution guidance, subordinate to root and nested AGENTS instructions and approved designs. Evidence baseline: repository commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, inspected excerpts of `AGENTS.md` section 32, `src/quantum/hardware/mod.rs` and `src/zhal/mod.rs`. The paths `src/quantum/hardware/backend/mod.rs` and `src/quantum/hardware/hal/mod.rs` were not found at that commit. Do not create them merely to match a conceptual diagram. The root describes flat child modules; verify declarations, actual files and nested instructions before implementing. No compilation or provider conformance was established by this inspection.

| Authority | Owns | Does not own |
|---|---|---|
| quantum::ir | Computational meaning and canonical qubit vocabulary | Physical allocation |
| quantum::hardware | Quantum device evidence and typed execution boundary | Universal provider lifecycle duplication |
| zhal | Common physical hardware integration | Quantum semantics |
| stdlib::provider | Common provider contracts | Quantum workload mathematics |
| stdlib::capability | Common capability vocabulary and snapshots | Proof of current capacity |
| stdlib::context | Operation context and cancellation contracts | Provider-specific execution |
| quantum::routing | Logical-to-physical placement | Device discovery authority |
| quantum::scheduling | Temporal realization | Provider authentication |
| quantum::zqn | Noise and uncertainty models | Physical calibration acquisition authority |
| quantum::error_correction | Logical protection and decoding | Provider job lifecycle |
| zur | Runtime orchestration and allocation | Quantum semantic redefinition |
| quantum::benchmarking | Measurement and evaluation | Hardware implementation |
| danga | Toolchain orchestration | Second hardware abstraction |

The hardware root describes benchmarking as a consumer, not a dependency. Danga likewise consumes the public boundary. References to `crate::runtime` in ZHAL require reconciliation with actual root declarations before imports are chosen. Do not manufacture compatibility aliases to resolve documentation discrepancies. ZHAL explicitly reuses common ProviderId, ProviderDescriptor, ProviderStatus, ProviderFuture, ProviderLifecycle, CapabilityId, CapabilitySnapshot, OperationContext, CancellationSignal, DeviceDescriptor, DeviceConnection and DeviceProvider contracts. Quantum-specific identity and operation contracts may specialize those concepts without redefining their common meaning. Byte-oriented device transport is not a mandatory abstraction for quantum execution.

## 10. File ownership and implementation contracts

The following register follows the hardware root's documented namespaces, not an assertion that every child exists or compiles. Resolve each namespace to its actual file or directory before implementation. Every file specification MUST identify exact public signatures, private invariants, dependencies, error mappings, resource admission, cancellation, compatibility, tests and consumers. No sibling may implement another owner's responsibility for convenience.

| Namespace | Required contract and acceptance condition |
|---|---|
| identity | Scoped provider/device/backend identities; stable equality and explicit external-ID mapping; no credentials or implicit global uniqueness |
| technology | Extensible physical technology descriptors; no inference of capability from technology alone |
| capabilities | Versioned workload support and quantitative constraints; unknown and experimental evidence explicit |
| instruction_set | Native instruction identity, operand roles, parameter domains and semantic mapping; reject unsupported operations |
| timing | Units, clock resolution, alignment, latency and uncertainty; checked conversions |
| topology | Directed or undirected typed connectivity and shared resources; validate endpoints and snapshot scope |
| calibration | Immutable measured snapshot, applicability, freshness and uncertainty; never fabricate defaults |
| backend_status | Observed operational status and observation time; unknown is not ready |
| backend_config | Validated caller policy and options; no embedded secrets or silent fallback |
| errors | Structured provider-neutral failures and redacted diagnostics; preserve retry and ambiguity semantics |
| backend_trait | Typed backend operation boundary with documented concurrency and lifecycle |
| backend | Backend composition and descriptor integration; no vendor dispatch in common semantics |
| compatibility | Requirement-to-evidence evaluation; explicit incompatibility and unknown evidence |
| validation | Nonmutating workload and request checks before external effects |
| execution | Immutable admitted request and execution context; explicit workload model and options |
| job | Scoped job identity and lifecycle observations; ambiguous submission represented |
| queue | Queue observations and estimates; no guaranteed start from estimated position |
| result | Typed results with completeness, units, provenance and validation |
| cancellation | Request and acknowledgement distinction; no false terminal state |
| provider | Domain-specific provider contract extending common authority |
| provider_registry | Explicit registration, conflict policy and stable lookup |
| device_registry | Device evidence and scoped identity; distinguish cached and fresh observations |
| discovery | Authorized observation only; no implicit allocation or submission |
| credentials | Opaque secret access and lifetime policy; no secret serialization |
| authentication | Scoped authentication boundary; no credential exposure to algorithms |
| health | Timestamped operational observations, not automatic recovery authority |
| telemetry | Opt-in bounded observations with redaction and explicit destination |
| serialization | Versioned portable encoding and validation before publication |
| routing | Hardware-facing routing integration, not a competing routing algorithm authority |
| scheduling | Hardware-facing scheduling integration, not a competing scheduling authority |
| resource_estimator | Estimates with assumptions, units and uncertainty, not reservations |
| pulse | Typed target pulse constraints and realization boundary |
| analog | Analog workload and target compatibility boundary |
| annealing | Annealing workload and target compatibility boundary |
| logical | Logical capability evidence and fault-tolerant workload integration |
| simulator | Hardware-facing simulation adapter, not duplicate mathematical simulator |
| emulator | Hardware-oriented emulation contract and fidelity disclosure |
| adapters | Isolated provider-specific translations, authentication and protocol handling |
| mod.rs | Composition, selective exports and version identity only |

## 11. Identity, discovery and capability negotiation

Device identity MUST be scoped to the issuing provider and applicable environment. Provider job identifiers MUST NOT be assumed globally unique. A device rename MUST NOT silently change identity; a replacement device MUST NOT silently inherit calibration or job history. Logical and physical qubit identifiers MUST use canonical IR vocabulary, with explicit device scope for physical references. Numeric identifiers are not capacities or allocation permissions. Cross-provider translation MUST retain original identity and reject ambiguous mappings.

Discovery MUST be explicitly invoked under an authorized context. Offline operation MUST support locally supplied descriptors and cached evidence without hidden network calls. Cache age, source and trust status MUST remain observable. Registry insertion MUST validate identity and schema before publication; conflicts require explicit resolution, not last-writer-wins. Concurrent readers MUST see a consistent snapshot. Discovery errors MUST distinguish authentication failure, unreachable provider, unsupported discovery and an actual empty result.

Compatibility evaluation MUST separate mandatory requirements, preferences, constraints, hints, capabilities and feasibility. A supported instruction family does not establish support for every operand arrangement, parameter value or concurrent operation. Evaluate workload model, instruction semantics, topology, timing, measurement, feedback, logical protection, resource demand and required calibration jointly. Missing evidence MUST remain unknown; experimental support cannot satisfy stable-only requirements. Record the evidence snapshot, evaluated requirement, decision and reason. Revalidate mutable evidence before submission. A successful compatibility result does not grant authorization or reserve capacity.

## 12. Technology, topology and instruction semantics

The architecture MUST admit gate-based, dynamic, pulse, analog, annealing, sampling, logical and distributed workloads without coercing them into a gate circuit. Physical technology, backend kind and workload kind are separate dimensions. A simulator is not a physical QPU, and a hardware emulator is not evidence of actual device performance. Future modalities MUST use approved extension contracts rather than vendor fields in common structures.

Topology MUST represent directed interactions where direction matters, multi-resource interactions where pairwise edges are insufficient, disabled resources and shared control or acquisition constraints. Validate endpoints, duplicate identities, direction, scope and snapshot version. Connectivity does not imply simultaneous availability. Sparse representations MUST be preferred when dense adjacency is disproportionate to actual connectivity. Mapping MUST remain owned by routing; topology evidence MUST NOT mutate logical program identity.

Native instructions MUST describe operand roles, arity, parameter units and domains, applicable resource constraints and semantic effects. A matching instruction name alone is insufficient evidence of equivalence. Decomposition requires approved semantic verification, including controlled-operation phase, measurement ordering, reset and classical feedback. OpenQASM and QIR are interoperability representations, not replacements for canonical IR. Unsupported semantics MUST be rejected or transformed only under an explicitly authorized equivalence or approximation contract.

## 13. Timing, calibration and physical validity

Timing evidence MUST identify units, clock domain, resolution, alignment, minimum and maximum supported durations where applicable, acquisition latency, feedback latency and shared-resource restrictions. Conversion MUST use checked arithmetic and explicit rounding policy. Rounding MUST NOT silently violate a mandatory constraint. Scheduling consumes this evidence; hardware does not independently rewrite the schedule.

Calibration snapshots MUST identify device, hardware revision, instruction-set and topology versions, measurement time, validity interval or freshness policy, source, uncertainty and applicable resources. Missing values MUST NOT become zero error or perfect fidelity. Reject nonfinite values and physically invalid probabilities; validate dimensional consistency. Calibration updates MUST publish a new immutable snapshot rather than silently change the evidence attached to an admitted job. A stale snapshot may be used only under an explicit policy that permits it, with recorded limitations. Revalidate when execution depends on freshness; report if provider execution used a different snapshot. ZQN consumes calibration-derived noise evidence without assuming ownership of device acquisition. Benchmarking observes calibration and performance but does not own hardware calibration state.

## 14. Workload admission and execution lifecycle

A submission MUST bind the verified workload identity, target compatibility evidence, adapter version, execution options, authorization, resource reservation where applicable, and cancellation/deadline context. The original interface contract in section 3 must be read as accepting an appropriately verified workload, not exclusively a precompiled binary artifact. Translation MUST preserve required semantics and record the realized representation. Validation and authorization MUST precede external effects. Dry runs MUST disclose any discovery I/O and MUST NOT submit jobs.

Remote submission is asynchronous-capable. The following conceptual states are required distinctions, not a prescribed Rust enum: prepared, submitting, accepted, queued, running, completed, failed, cancellation requested, cancelled, and unknown. Provider-specific states MUST map without inventing certainty. A transport timeout after submission can mean the provider accepted the job; do not blindly retry. Use a scoped idempotency token when supported, reconcile by provider query, and retain an ambiguous state when reconciliation fails. A retry MUST be authorized and accounted against the original budget. A successful response MUST bind the returned job identity to the admitted request. Polling MUST be bounded and cancellable; queue estimates MUST NOT be treated as execution guarantees. Terminal observations MUST NOT regress due to stale polling data without explicit reconciliation evidence.

Cancellation request is not cancellation acknowledgement. A job may complete while cancellation is in flight. Preserve the actual outcome and any cost or resource usage. A local timeout does not establish that a remote QPU stopped. Release local reservations according to ownership; do not release remote capacity on an unverified assumption. No automatic failover may submit a second workload without policy authorization and duplicate-execution safeguards.

## 15. Results, provenance and reproducibility

Results MUST distinguish measurement counts, samples, expectations, state-preparation acknowledgements, analog observations and other workload-specific data. Validate dimensions, bit ordering, register mapping, units, finite numerical values, counts and shot accounting. Requested, accepted, executed, discarded and returned shots MUST remain distinct where available. Missing observations MUST NOT be fabricated. Partial results MUST carry completeness and termination status; they cannot masquerade as full success. An execution acknowledgement alone is not a valid measurement result.

Provenance MUST bind workload and artifact identity, target and job identity, adapter and compiler versions, options, calibration and topology evidence, execution time where supplied, result schema and transformation history. Record seed and RNG contract where supported. A seed does not guarantee reproducibility on physical hardware. Distinguish deterministic construction, deterministic simulation, reproducible stochastic sampling and statistical repeatability. Compare distributions using declared uncertainty and statistical methodology, not equality of individual physical samples. Record unavailable provenance explicitly; do not invent timestamps or firmware versions.

## 16. Resource safety, concurrency and security

No arbitrary universal device, qubit, job, shot, queue or memory ceiling may be introduced. Effective limits are the intersection of authorized caller policy, service policy, actual resources, provider constraints and representation bounds. An absent limit is not proof of unlimited resources. Preflight checked arithmetic MUST cover workload expansion, serialized size, sample counts, topology edges, result buffering and retry work. Estimates MUST state assumptions and never replace actual reservation or accounting. Use bounded queues, backpressure, streaming, sparse structures and cancellation checkpoints where appropriate. Reject oversized provider responses before disproportionate allocation. A failed operation MUST release owned resources without hiding externally outstanding work.

Registry and adapter contracts MUST document Send/Sync guarantees, concurrent calls, snapshot consistency and lock ordering. Do not hold registry locks across network operations or callbacks. Concurrent job observations MUST be reconciled using documented ordering or version evidence. Cancellation and completion races require explicit tests. No hidden process-global mutable provider selection or random state.

Credentials MUST be accessed only through authorized secret boundaries. Never embed keys, tokens, passwords or authorization headers in descriptors, errors, traces, cache keys, serialization or Debug output. Treat provider responses and external artifacts as untrusted. Validate schema, lengths, identities and references; enforce transport authentication and endpoint policy. Provider errors MUST map to structured neutral errors with redacted context. No implicit telemetry, network discovery, provider registration or remote execution. Safe Rust is mandatory subject only to the root's audited owner-approved exception process. Provider dependencies require security and licensing review; provider SDK types MUST remain isolated from common contracts.

## 17. Persistence, adapters and downstream integration

Persistent records MUST carry explicit schema version, identity scope, canonical units and compatibility policy. Stable encoding MUST NOT depend on native pointer width, memory layout, hash-map iteration or Debug formatting. Unknown required semantics MUST be rejected; optional extensions may be preserved only when safe. Decode and validate before publication. Never serialize live handles or credentials. Cached calibration and capability evidence MUST preserve observation time and expiry. Digests establish content identity, not authenticity or execution correctness.

Each provider adapter MUST document supported API versions, workload modes, authentication scopes, translation semantics, pagination, rate limits, error mapping, cancellation and idempotency behavior, result validation and conformance fixtures. Adding or removing an adapter MUST NOT require unrelated providers to change. No provider interface or mock test proves live integration. Provider-specific feature support MUST be recorded as implemented, verified, experimental, unsupported or unknown according to evidence. Local simulation and emulation adapters MUST label their execution kind and limitations.

Routing consumes topology, native instruction and calibration evidence; scheduling consumes timing and shared-resource constraints; QEC consumes logical capabilities; ZQN consumes calibration-derived uncertainty; runtime owns orchestration and allocation; benchmarking consumes execution observations. Danga consumes stable APIs. Cross-component handoffs MUST include identity, version, validity, resource and error contracts. Hardware-facing routing/scheduling modules MUST remain adapters to their canonical owners. The exact relationship between hardware simulator/emulator namespaces and mathematical simulation requires verification before adding implementations.

## 18. Independent-file-first sequence and review gates

First inspect root and nested instructions, manifests, actual declarations, existing contracts and consumers. Establish the common provider/capability/context reuse decision before defining quantum-specific identities. Complete independent errors, identity, technology and primitive unit contracts before dependent descriptors. Then establish capabilities, topology, instruction, timing and calibration contracts; configuration, status and validation; compatibility and resource estimates; backend traits and execution/job/result/cancellation contracts; registry and discovery; credentials and authentication; domain workload interfaces; provider adapters; serialization and integration; composition and verification. This is a proposed dependency sequence, not authorization to relocate files or proof of an existing acyclic graph. Adjust according to actual imports and approved contracts.

Each file MUST be complete against its own acceptance criteria before dependent implementation. Do not add placeholder success or temporary public interfaces that require later re-editing. Freeze shared contracts only after affected consumer review. A missing file, ambiguous ownership, incompatible type or unverified semantic translation blocks the affected integration. Document the blocker rather than weakening validation. Root composition tests must check actual type reachability and architecture; a nonempty invariant string is documentation evidence, not proof of dependency isolation.

## 19. Mandatory verification matrix

All scenarios require executable evidence tied to the reviewed commit, except explicit architecture inspections which require recorded source evidence. Fixtures must be deterministic or carry statistical acceptance criteria. Live provider tests require explicit authorization and must remain separate from offline conformance.

| ID | Scenario | Required oracle |
|---|---|---|
| HW01 | Same device name across providers | Distinct scoped identities |
| HW02 | Duplicate registry identity | Explicit conflict, no silent overwrite |
| HW03 | Offline discovery | No hidden network effect |
| HW04 | Discovery returns device | No reservation or submission |
| HW05 | Missing capability evidence | Unknown, not compatible |
| HW06 | Experimental feature vs stable requirement | Explicit incompatibility |
| HW07 | Analog workload on gate-only target | Rejection without semantic coercion |
| HW08 | Directed topology reversed | Invalid placement evidence |
| HW09 | Shared control contention | Constraint exposed to scheduler |
| HW10 | Unknown instruction semantics | No name-based acceptance |
| HW11 | Timing conversion overflow | Structured failure before mutation |
| HW12 | Alignment rounding violates constraint | Reject or authorized valid realization |
| HW13 | Stale calibration | Freshness requirement fails |
| HW14 | Calibration updated after admission | Original provenance retained; revalidation |
| HW15 | Invalid calibration probability | Rejection, no silent clamping |
| HW16 | Unauthorized submission | No provider effect |
| HW17 | Timeout after possible acceptance | Ambiguous state, no blind duplicate |
| HW18 | Idempotent retry | Same logical submission reconciled |
| HW19 | Stale queue observation | No unjustified terminal-state regression |
| HW20 | Cancel request races completion | Actual outcome preserved |
| HW21 | Local deadline expires remotely | No false remote cancellation claim |
| HW22 | Partial measurement result | Explicit completeness and shot accounting |
| HW23 | Incorrect bit ordering or dimension | Validation failure |
| HW24 | Seeded physical execution | No unsupported deterministic claim |
| HW25 | Oversized result response | Bounded admission failure |
| HW26 | Resource reservation failure | No submission and no leaked local reservation |
| HW27 | Concurrent registry read/update | Consistent snapshot |
| HW28 | Provider error contains secret | Redacted neutral error |
| HW29 | Serialize descriptor with live credentials | No secret or handle persisted |
| HW30 | Unknown required schema extension | Explicit unsupported result |
| HW31 | Add independent provider adapter | Existing unrelated adapters unchanged |
| HW32 | Mock backend passes | No claim of live QPU verification |
| HW33 | Benchmarking or Danga reverse dependency | Architecture check rejects dependency |
| HW34 | Common provider type duplication | Review rejects competing authority |

## 20. Acceptance, evidence and maintenance

A contribution is design-ready only when file ownership, exact dependencies, interface signatures, units, invariants, authorization, resource accounting, lifecycle and compatibility are unambiguous. It is implementation-ready only when the actual dependency graph and required upstream contracts are available and approved. It is verified only after relevant compilation, formatting, linting, unit, integration, adversarial, resource and conformance checks produce evidence. Live provider support requires separately recorded provider-specific verification; offline mocks establish only their declared scope. Record commit, toolchain, configuration, fixture identity, expected and actual results, failures, skipped tests and limitations. No documentation-only revision may modify executable source, manifests, workflows or provider configuration.

Review outstanding repository issues before freezing the hardware handbook: actual child paths and nested instructions remain unverified; common provider contract reconciliation requires inspection of quantum identity/provider modules; root tests that assert invariant strings are nonempty do not demonstrate enforcement; exact simulator and emulator ownership needs reconciliation; runtime naming references require verification. These are review items, not claims that compilation or live integration has failed. Maintain the register as approved interfaces evolve, preserve historical evidence, and require explicit migration for incompatible changes. The final PR must include the complete reviewed handbook and must not overwrite existing authoritative repository contribution files without authorization.
