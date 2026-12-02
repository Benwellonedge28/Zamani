# Standard library contribution standards

Status: Proposed normative contribution standard

## 1. Purpose and scope

The standard library provides reusable language-level facilities with explicit semantic, safety, portability and compatibility guarantees. This handbook governs contributions; it does not establish that any proposed library module already exists.

## 2. Authority and inspection

Root AGENTS.md, applicable nested instructions, approved architectural decisions and component specifications govern this section. Before implementation, inspect the actual library inventory, manifests, exports, compiler intrinsic contracts, runtime interfaces and tests at a recorded commit. Resolve conflicting ownership before changing files.

## 3. Ownership and boundaries

The library owns documented reusable abstractions and their observable behavior. The compiler owns language semantics, lowering and intrinsic recognition; the runtime owns execution and resource enforcement; Danga owns package lifecycle. Platform adapters MUST remain behind explicit capability boundaries. Library code MUST NOT bypass verification, manufacture capabilities or depend on undocumented backend behavior.

## 4. Classification

Every proposed module MUST identify whether it is pure computation, allocation-dependent, capability-dependent, domain-specific or platform-adapted. A module may have multiple classifications. Each classification MUST determine its dependencies, effects, failure modes and availability contract. Unsupported capabilities MUST be reported rather than simulated as success.

## 5. Contribution workflow

Read [module design](module_design.md) before introducing or reorganizing a module and [public contracts](public_contracts.md) before changing observable behavior. Establish canonical types and independent contracts before algorithms, adapters and public facades. Document exact paths and integration consumers using the approved component inventory. No new path is authorized by this handbook alone.

## 6. Safety and resource policy

First-party implementation MUST use Safe Rust unless an owner-approved audited exception applies. Allocation, iteration, recursion, buffering and external operations MUST respect actual resources and configured policies. Representation bounds and mathematical constants require documented justification. No arbitrary ceiling may be introduced as a substitute for resource accounting. Fallible operations MUST expose structured failure.

## 7. Portability and longevity

Specify behavior independently of host byte order, pointer width, filesystem conventions and provider identity where possible. Where independence is impossible, document capability requirements and fallback semantics. Portable artifacts MUST not be described as executable on unsupported targets. Preserve stable public semantics across compatible releases.

## 8. Acceptance and evidence

A contribution MUST identify owning modules, public contracts, dependency direction, supported capabilities, failure semantics and verification evidence. Test applicable feature combinations and representative targets; record untested targets explicitly. Documentation-only assignments MUST NOT change implementation, manifests or CI. Acceptance requires review against authoritative component designs, not merely completion of this handbook.

---

## 9. Repository-grounded authority register

Baseline inspected: `86953f4af2459c3a3ebc598397e77fa47938c9af`. The following contracts refine sections 1–8; they do not authorize source changes. Root declarations establish intended public paths, not proof that every child builds. The actual provider and context files are flat `.rs` modules, not directories. Standard-library source explicitly forbids unsafe code; the general exception in section 6 does not authorize weakening that prohibition.

| Authority | Contribution obligation | Forbidden duplication |
|---|---|---|
| `stdlib/mod.rs` | Compose public namespaces without initialization | Global execution engine |
| `stdlib/version` | Distinguish library, API and schema revisions | Compiler language version authority |
| `stdlib/contract` | Public compatibility contracts | Semantic type checker |
| `stdlib/error` | Structured shared failures | Lossy replacement of domain diagnostics |
| `stdlib/requirement` | Mandatory operation requirements | Physical allocation |
| `stdlib/capability` | Descriptions and evidence | Authorization grants |
| `stdlib/preference` | Desirable realization properties | Mandatory constraints |
| `stdlib/constraint` | Mandatory restrictions | Silent relaxation |
| `stdlib/hint` | Nonbinding guidance | Semantic changes |
| `stdlib/feasibility` | Evidence-based assessment | Reservation |
| `stdlib/context.rs` | Immutable operation envelope | Runtime session or policy engine |
| `stdlib/provider.rs` | Common provider interfaces | Domain execution algorithms |
| `stdlib/registry` | Registration and discovery | Automatic trust |
| `stdlib/manifest` | Component metadata and dependencies | Danga package lifecycle |
| `stdlib/lifecycle` | Explicit initialization and shutdown | Import-time activation |
| `stdlib/foundation` | Foundational API aggregation | Duplicate canonical domain types |
| `stdlib/data` | Data abstractions and formats | Tensor storage authority |
| `stdlib/domains` | Domain facades | Duplicate domain IR |
| `stdlib/networking` | Portable networking contracts | Competing legacy network stack |
| `stdlib/integration` | Adapters to existing authorities | Second compiler or runtime |
| `frontend/semantic` | Language semantics | Library reinterpretation of types |
| `zuir` | Universal IR | Library-specific universal IR |
| `zur` | Runtime execution and services | Standard-library scheduler |
| `zhal` | Hardware abstraction | Physical device discovery in pure APIs |
| `classical`, `quantum`, `hdl`, `hybrid`, `distributed`, `ai` | Canonical domain semantics and operations | Parallel implementations in facades |

The root and provider comments refer to `crate::runtime`; the existing runtime workstream uses `crate::zur`. Reconcile these references against actual crate exports before implementing adapters. Do not create a new runtime namespace merely to satisfy historical comments. Root AGENTS.md was queried for standard-library wording, but no matching heading was recovered; its full applicable general rules must be checked before implementation. Child module declarations and nested instructions remain subject to inspection.

## 10. Module admission and dependency direction

Every proposal MUST record canonical owner, public path, source path, classification, required features, dependency edges, effects, input invariants, resource units, failure behavior, compatibility and tests. Pure functions MUST NOT import concrete provider, runtime, network or storage implementations. A capability-dependent abstraction accepts explicit service contracts; platform adapters implement those contracts and translate errors without changing semantics. A facade may re-export an existing type, but MUST NOT create a structurally identical competing type merely for convenience. A wrapper is justified only by an observable invariant or compatibility requirement and must specify conversion loss and ownership.

Before adding a dependency, inspect both directions of the graph. Reject cycles rather than hiding them through globals or dynamic loading. Distinguish compile-time dependency from invocation-time service dependency. Domain facades delegate to canonical domain modules. Runtime-free computation must not require provider discovery, an installed ZUR service or network access solely to use pure library functionality. Verify actual feature configuration before claiming runtime-free linkage. Do not infer Cargo feature names from the namespace tree.

## 11. Requirements, capabilities and feasibility

A request describes mandatory requirements separately from preferences and hints. Constraints restrict acceptable realizations. A provider declaration describes supported operations; a snapshot supplies observations under a defined scope and freshness. Feasibility is an assessment, not a grant or a reservation. The owning execution authority must acquire resources and revalidate relevant evidence before effects.

| Evidence | Permitted conclusion | Prohibited inference |
|---|---|---|
| Valid request | Structurally acceptable input | Authorized execution |
| Registered provider | Known descriptor | Trusted or ready provider |
| Declared capability | Claimed support | Current availability |
| Fresh snapshot | Observed capability at stated scope | Guaranteed future availability |
| Feasible assessment | Evidence supports realization | Resources reserved |
| Reservation | Scoped resource grant | Unrestricted host access |
| Successful compilation | Artifact produced under stated contract | Successful physical execution |

Unknown, unsupported, denied, unavailable and stale evidence must remain distinguishable. Do not invent exact enum names before inspecting their owning contracts. Required unsupported semantics fail explicitly. Optional fallback requires explicit policy and preservation of the advertised behavior; a simulation must be labeled as such.

## 12. Provider contract and lifecycle

`provider.rs` owns ProviderId, ProviderKind, ProviderContractId, ProviderOperationId, ProviderOperationDescriptor, ProviderDescriptor, ProviderStatus, Provider, ProviderLifecycle and ProviderFuture. Identifiers are validated open-world strings, not vendor enumerations. Operation descriptors identify request and response contracts; they do not own specialized payloads. Metadata uses BTreeMap; capability and operation declarations preserve insertion order. Do not treat insertion order as semantic priority or registry ordering.

Provider descriptors must not contain credentials. Registration, authentication, trust evaluation, sandboxing, selection and physical allocation belong to separate authorities. Lifecycle initialization and shutdown are asynchronous contracts; the lifecycle manager owns dependency ordering, readiness and rollback coordination. Importing a namespace must not trigger any of these operations. A failed initialization cannot be reported as ready. Rollback must distinguish confirmed cleanup from unresolved external effects; do not claim remote shutdown from local handle disposal.

A lifecycle proposal must document dependency graph validation, readiness conditions, ownership of handles, cancellation boundaries, partial initialization cleanup and repeated shutdown behavior. These are contribution requirements, not a declaration of existing lifecycle state variants.

## 13. Operation context and cancellation

`context.rs` owns OperationContext, OperationContextBuilder, CancellationSignal observation, caller metadata and typed extension storage. Context is immutable after construction; cloning shares internal allocation through Arc. Extension values are shared through Arc and require Send + Sync. Context is an envelope, not an execution engine. An attached identity does not authenticate a caller, a policy extension does not authorize effects, and a scope reference does not select hardware.

Operations MUST check cancellation before costly work and at appropriate bounded traversal or streaming boundaries, and propagate the signal to nested operations. Cancellation is cooperative; a request is not proof a process, device or remote worker has stopped. The context must not introduce a second token state machine, hidden timers or runtime deadlines. Mutable state belongs to the owning operation or session. Child contexts must preserve required restrictions; do not silently replace a cancellation signal with a never-cancelled signal. Exact child-context behavior must be checked against the implementation before modifying it.

## 14. Resource and scalability contract

Admit variable-size work before allocation where supported. Use checked arithmetic for byte counts, dimensions, strides, offsets, collection growth and aggregate budgets. Distinguish logical cardinality from physical allocation and provider reservation. A large logical identifier does not justify allocating a dense table indexed by its numeric value. Stream or partition data where semantics permit; report complexity and peak working storage. Do not impose arbitrary maximum tensor rank, qubit count, provider count, namespace depth, worker count or input length. Explicit policy budgets may deny work without changing language semantics. Document platform representation bounds and allocator failure limitations; do not promise recovery from allocator abort. Release reservations and owned handles on all applicable failure paths, recording uncertainty when external release cannot be confirmed.

## 15. Portability, effects and compatibility

Public contracts must identify byte order, numeric representation, precision, ordering, ownership, aliasing, cancellation, blocking and asynchronous behavior where relevant. Never persist Rust memory layout or process-local type identities. Use versioned codecs with explicit unknown-field handling. Portable APIs cannot assume filesystem case sensitivity, native path separators, wall-clock monotonicity or a particular network stack. Time, randomness and external state are explicit inputs or services. Numeric equivalence and stochastic acceptance require domain-defined criteria, not universal bitwise equality.

Legacy root paths include core, collections, numeric, io, fs, serialize, sync, concurrent, net and network. The root declares foundation, data, domains, networking and integration as aggregation namespaces. Preserve existing consumers while migrating to canonical owners. Re-export identity must remain the same where promised; document any conversion or behavior change. Do not remove a legacy path until consumer inventory, migration and compatibility approval exist. The root describes canonical collections under foundation while classical contributions identify classical collections authority; inspect actual definitions and reconcile aggregation versus implementation before adding collections. Likewise, multidimensional APIs must not introduce independent tensor storage.

## 16. Security and sovereignty

Validate external data at owning boundaries before publication. Provider metadata, context extensions, capability claims and serialized descriptors are untrusted until verified by appropriate authorities. Keep secrets out of descriptors, public diagnostics, cache keys and provenance. Require explicit authorization for network, filesystem mutation, process execution, device access and external service calls. No mandatory telemetry, remote authorization or central service for pure local computation. Fail closed if required isolation or trust evidence cannot be established. Safe Rust is mandatory in this namespace but does not by itself establish correctness, authorization or resistance to resource exhaustion.

## 17. Independent-file-first implementation and integration

The following is a proposed dependency ordering, not authorization to create paths. Inspect actual imports, nested AGENTS.md, existing public exports and test fixtures first. Implement independent value and error contracts before consumers; review version and contract dependencies before changing them. Then validate requirements, capabilities, preferences, constraints and hints, followed by feasibility and operation context. Provider contracts precede registry and lifecycle orchestration; manifest dependencies must be validated before activation. Domain and platform adapters follow their canonical owner interfaces. Aggregation facades and compatibility bridges follow the underlying contracts. Tests accompany each file; integration tests follow consumer availability. Never defer known integration obligations to an unspecified future edit.

Each file dossier must identify exact imports and exports, construction invariants, error mapping, resource admission, cancellation ownership, serialization obligations, thread safety, forbidden dependencies, consumer integration and acceptance vectors. If an independent file depends on an unspecified sibling interface, resolve that contract before coding. A root module declaration is not proof of a working implementation.

## 18. Mandatory verification register

| ID | Scenario | Required evidence |
|---|---|---|
| SL-01 | Import pure module | No provider activation or external effects |
| SL-02 | Import domain facade | No hardware discovery |
| SL-03 | Unsupported domain | Explicit unsupported result |
| SL-04 | Unknown provider kind | Structurally representable where contract permits |
| SL-05 | Duplicate operation declaration | Structured error, no partial registration |
| SL-06 | Registered but untrusted provider | Activation denied |
| SL-07 | Declared but unavailable capability | No successful reservation claim |
| SL-08 | Stale snapshot | No current availability inference |
| SL-09 | Feasible but unreserved request | No physical dispatch |
| SL-10 | Mandatory constraint violated | No silent fallback |
| SL-11 | Preference unavailable | Policy-governed alternative only |
| SL-12 | Hint changed | No unauthorized semantic change |
| SL-13 | Context clone | Shared immutable envelope |
| SL-14 | Typed extension mismatch | No unchecked cast or fabricated value |
| SL-15 | Identity extension supplied | No implicit authentication |
| SL-16 | Policy extension supplied | No implicit authorization |
| SL-17 | Cancellation before work | No new effect |
| SL-18 | Cancellation during streaming | Bounded cooperative observation |
| SL-19 | Remote stop unconfirmed | Explicit unresolved state |
| SL-20 | Initialization dependency cycle | Reject before activation |
| SL-21 | Partial initialization failure | Cleanup evidence and original cause |
| SL-22 | Shutdown failure | No false success |
| SL-23 | Oversized declared allocation | Admission before allocation |
| SL-24 | Arithmetic overflow | Structured failure, no truncation |
| SL-25 | Sparse high logical ID | No dense allocation by identifier |
| SL-26 | Provider metadata permutation | Canonical map behavior |
| SL-27 | Legacy re-export | Same canonical type identity where promised |
| SL-28 | Unsupported schema | Explicit failure, no reinterpretation |
| SL-29 | Malformed external payload | No panic or partial publication |
| SL-30 | Secret-bearing diagnostic | Redacted output |
| SL-31 | Offline pure computation | No network dependency |
| SL-32 | Missing required isolation | Fail closed |
| SL-33 | Stochastic operation | Declared statistical acceptance |
| SL-34 | Domain adapter error | Preserved causal information |
| SL-35 | Runtime-free build claim | Actual linkage and execution evidence |
| SL-36 | Public API migration | Consumer compatibility tests |

Use injected providers, deterministic cancellation and budgets, failure-injection storage and explicit clocks where applicable. Test debug and release configurations, applicable feature combinations and representative supported targets. Record actual commands, revisions, failures and untested configurations. Do not substitute assertion-free tests or mocked success for integration evidence.

## 19. Review and readiness gates

A reviewer must confirm canonical ownership, absence of duplicate authorities, documented effect boundaries, resource policy, safe Rust, error propagation, compatibility and test traceability. Review public API changes against contract and version owners. Review provider changes against registry, lifecycle, context and domain consumers. Review portability claims against actual target and runtime support. Any unresolved ownership conflict blocks implementation of the affected interface. Documentation-only work does not modify source, manifests, tests or CI. No implementation or production readiness is established by this chapter alone.

## 20. Maintenance and final declaration

Maintain the authority register against actual repository revisions. Record renamed paths, compatibility bridges and approved architectural decisions. Update this chapter and the module-design and public-contract chapters together when an approved change affects their shared obligations. Preserve existing public semantics unless a breaking change is explicitly approved and documented. The standard library serves POCO-REAF through resource-parametric, portable contracts, explicit services and independently verifiable behavior, not by claiming universal physical execution or infinite resources.

End of `CONTRIBUTION/components/stdlib/README.md`.
