# Runtime portability

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. This document does not authorize source changes or restructuring. Inspect actual manifests, source, module declarations, interfaces and tests before implementation.

## 2. Responsibility

Negotiate target capabilities and adapt portable artifacts without silently changing their semantics.

## 3. Interface contract

- Inputs: Versioned artifact, target capability description and compatibility policy.
- Outputs: Compatible execution plan or structured incompatibility report.
- Define ownership, preconditions, postconditions, invariants, versioning and structured errors in approved file-level contracts.
- Exact signatures and imports MUST derive from inspected authoritative interfaces.

## 4. Domain-specific engineering requirements

Separate portable semantics from target-specific execution mechanisms. Artifacts must declare format version, required capabilities, ABI, data representation and relevant numerical or concurrency semantics. Target discovery must report actual supported features rather than assume vendor or operating-system defaults.

Define compatibility checks for architecture, endianness, pointer representation, alignment, calling conventions, floating-point behavior, memory ordering and external services where applicable. Unsupported requirements must produce structured errors before execution. Translation, interpretation, virtualization or recompilation must be explicit and authorized by the approved artifact contract.

Adapters must preserve observable semantics and provenance. Do not silently substitute weaker precision, isolation, synchronization or capability guarantees. Where a semantic variation is permitted, document its bounds and expose it to the caller. Unknown extensions must be safely preserved or rejected, not discarded.

Version portable state and checkpoint formats independently of host-native memory layouts. Migration requires compatible state, target capabilities and external-effect reconciliation. Never serialize raw process pointers as portable identities. Record supported target matrices and evidence; POCO-REAF remains an architectural objective rather than a claim of universal current execution.

## 5. Safety and resource policy

First-party implementation MUST use Safe Rust unless an explicitly owner-approved audited exception applies. Reuse canonical identities. Resource budgets MUST derive from configuration, capabilities, authorization or justified representation constraints. No arbitrary architectural ceilings. Define checked arithmetic, resource exhaustion handling, cancellation, backpressure and deterministic behavior where applicable.

## 6. Integration and compatibility

Document actual producers, consumers, exact paths, allowed and forbidden dependencies, version negotiation and failure propagation. Isolate platform-specific representations behind approved adapters. Review affected consumers before changing shared interfaces. Preserve unknown extensions safely or reject them explicitly. Do not silently weaken semantics to obtain compatibility.

## 7. Verification and acceptance

Test incompatible versions, missing capabilities, representation conversion, cross-target observable equivalence, migration rejection and explicit adaptation provenance.

Evidence MUST identify the reviewed commit, test configuration, expected and observed results and unresolved failures. Planned tests are not passing evidence. Unsupported features MUST NOT be represented as operational.

## 8. Implementation sequence and review

Resolve foundational identities, errors, types, configuration and interfaces before dependent algorithms and integration adapters, following the actual dependency graph. Approve file-level contracts before implementation. Record unresolved decisions and block affected work. Documentation-only assignments MUST NOT change source, manifests or workflows.

---

## 9. Normative portability authority and repository baseline

This extension supplements sections 1–8 and MUST be read with them. Baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. Inspected excerpts: `src/zur/platforms/mod.rs`, `src/zur/contracts/abi.rs`, `src/zur/interop/mod.rs`, `src/zur/version.rs`, and root `AGENTS.md` compatibility requirements. These are evidence of declared contracts, not proof of working implementations. Before implementation inspect nested instructions, complete child files, callers, manifests and tests. Where conflicts exist, resolve through the approved authority hierarchy; do not silently change signatures or create new modules.

| Authority | Owns | Must not acquire |
|---|---|---|
| Grammar and frontend semantic authority | Source intent and semantic constraints | Physical host selection |
| ZUIR | Canonical portable computational semantics | Runtime provider lifecycle |
| Compiler | Translation and planning | Runtime authorization |
| `compiler/artifacts/` | Canonical artifact representation | Runtime ABI ownership |
| `backend::target` | Target descriptions | Host observation |
| `backend::capabilities` | Backend capability models | Authorization |
| `zur::platforms::host` | Host descriptions | Physical device allocation |
| `zur::platforms::provider` | Explicit platform observations | Execution-provider ownership |
| `zur::platforms::compatibility` | Compatibility evaluation | Compilation or execution |
| `stdlib::provider` | Provider identity and lifecycle | Artifact semantics |
| `stdlib::context` | Operation context and cancellation | Platform selection |
| `zur::version` | Runtime version identities and policies | Artifact migration implementation |
| `zur::contracts::abi` | Runtime ABI descriptors | Foreign invocation implementation |
| `classical::interoperability::abi` | Foreign ABI declarations | Runtime ABI duplication |
| `zur::interop::abi` | Foreign-to-runtime ABI adaptation | Physical layout invention |
| `zur::interop::ffi` | Safe invocation boundary | Unsafe calling sequences |
| `zur::interop::external` | External execution integration | New transport or registry |
| `zur::contracts::provider` | Execution-provider contracts | Host observation duplication |
| `zur::security` | Operational security enforcement | Source semantics |
| `zur::execution` | Loading, dispatch and coordination | Recompilation policy invention |

## 10. Portability guarantees and evidence classes

A portability claim MUST name the artifact, semantic contract, target class, runtime requirements, compatibility policy, evidence and unsupported conditions. Distinguish source portability, canonical IR portability, portable artifact portability, native binary compatibility, state portability and operational portability. A source program may be portable even where its compiled native image is not. A portable artifact may require interpretation, translation or virtualization; declare that requirement before execution. Recompilation is an explicit alternative, not evidence that the original binary ran unchanged. POCO-REAF is a long-term design objective, not a warranty of physical infinity or future hardware support.

Use the existing compatibility decision contracts; do not introduce a competing public enum. Conceptually distinguish direct compatibility, migration eligibility, incompatibility and insufficient evidence. Migration eligibility MUST NOT be reported as successful migration. A report MUST bind its conclusions to the exact artifact, target observation and policy revision. Unknown required semantics block execution. Unknown optional metadata may be preserved only when the owning schema permits it. An absent field must not be interpreted as a wildcard unless the authoritative contract expressly defines that meaning.

## 11. Platform observation and capability evaluation

The platform facade composes `host`, `provider` and `compatibility`. It MUST NOT perform implicit discovery, hardware selection, allocation, OS calls or loading. Inject platform providers explicitly; use `stdlib::provider` identities and lifecycle and `stdlib::context` for cancellation. Host descriptions are evidence, not permission. `@host` and `@device` describe semantic roles, not physical identities. Platform identifiers and facilities must remain open-ended; do not enumerate all possible vendors or operating systems in a closed core dispatch table.

Observation MUST preserve provider identity, observation scope, applicable validity conditions and uncertainty through existing contracts or an approved extension. Do not fabricate availability from a registered provider. A compatibility evaluator MUST compare mandatory artifact requirements against the applicable canonical target and capability evidence, distinguishing absent, unknown and unsupported information. It MUST NOT reserve resources or execute code. If observation becomes stale between evaluation and admission, refresh or reject as required by policy. Platform evidence for one environment cannot authorize another environment merely because their descriptive names match.

For N requirements and M observed facilities, prefer indexed matching where appropriate rather than repeated full scans; document actual complexity, memory and adversarial identifier costs. No universal count limit is introduced. Apply caller budgets before decoding or expanding untrusted descriptors. Deterministic report ordering must not depend on discovery order or hash iteration.

## 12. Runtime ABI and representation contracts

`zur::contracts::abi` owns runtime ABI descriptors, symbol identifiers, type references, entry points, calling conventions, invocation modes, parameter/result transfer, ownership/lifetime declarations, error transfer and service invocation. Structural validation MUST remain host-independent. Preserve declared parameter order. Reuse canonical type references; do not reconstruct source-language types from ABI labels.

A compatible invocation requires evidence for all applicable calling convention, layout, alignment, endianness, width, signedness, floating-point, ownership, lifetime, error, threading and service contracts. Version equality is insufficient. Check representability before narrowing any quantity. Never serialize raw pointers, native padding, process handles or Rust enum memory layout as portable state. An opaque handle is valid only within its issuing authority and declared lifetime; transferring its textual identifier does not transfer ownership.

Adapters MUST distinguish lossless conversion from explicitly authorized bounded variation. Reject overflow, unsupported layout and invalid values before invocation. A caller's permission to execute does not imply permission to disclose data to an external provider. Preserve error semantics without collapsing failure into a default value. Foreign calls MUST use the safe injected interface; no new unsafe FFI or raw-pointer public API is authorized by this document.

## 13. Version contracts and long-term evolution

`zur::version` owns separate runtime API, protocol, ABI and service-contract version identities. Do not conflate these with Cargo, language, ZUIR, compiler, backend, artifact or firmware versions. The inspected implementation represents numeric components as canonical decimal strings. It rejects empty components, non-decimal characters, leading zeroes and versions without exactly three components. Preserve that representation; do not parse into fixed-width integers merely for convenience. Numeric comparison MUST be tested across unequal digit lengths and very large values; lexical ordering alone is not sufficient. Inclusive ranges must reject inverted endpoints. The current version must be inside its direct-compatibility range as required by the documented policy error.

Use the explicitly supplied `RuntimeAbiCompatibilityPolicy` for ABI acceptance. Unknown, future and out-of-range versions are rejected by default. Direct compatibility, migration eligibility and actual migration are separate. Do not automatically rewrite persisted artifacts or select older security policies. Bound parsing work and input storage through invocation budgets rather than arbitrary architectural version-number ceilings. Maintain canonical encoding, deterministic comparison, and compatibility tests for each version family independently. A migration must preserve original evidence and record the transformation, source and destination identities, validation result and authorization. Failed migration must leave the original artifact usable under its original contract.

## 14. Admission, adaptation and execution lifecycle

The following is a proposed integration sequence, not a new execution engine or a replacement for existing contracts:

1. Resolve artifact reference through its owner; validate identity, integrity and applicable authenticity.
2. Read bounded manifest and ABI declarations; reject unsupported required semantics.
3. Obtain explicitly authorized platform observation and capability evidence.
4. Evaluate target and ABI compatibility under the supplied policy.
5. If adaptation is required, obtain authorization and delegate to the owning translator, interpreter or compiler. Validate the resulting artifact independently.
6. Resolve required runtime services and execution provider; verify availability, authorization and isolation.
7. Acquire resources through their authoritative lease/allocation services; revalidate evidence at the protected operation boundary.
8. Load and dispatch using existing ZUR execution contracts; correlate accepted handle with request.
9. Observe authoritative results; distinguish partial, failed, cancelled, timed out and incomplete outcomes from full success.
10. Reconcile resource release and external effects; retain provenance under approved privacy policy.

Each stage MUST fail closed when mandatory evidence is missing. A retry must not duplicate an uncertain external effect. Cancellation before submission prevents new submission; cancellation after submission requires authoritative reconciliation. Do not claim remote termination merely because local waiting ended. Compatibility reports are not permanent grants. A provider fallback must satisfy all original mandatory semantics, resource and security requirements and be explicitly permitted; never silently weaken precision or isolation.

## 15. Runtime optionality and heterogeneous execution

Runtime-free AOT artifacts MUST NOT require separately installed ZUR services unless declared by their artifact contract. Runtime-enabled programs activate only required configured services. Hybrid execution combines direct, managed and provider-backed operations through explicit boundaries. Verify optionality using actual build manifests and dependency graphs; a source comment alone does not prove a runtime-free configuration exists.

For embedded targets, respect representable memory, available facilities and absence of host OS services. For accelerators, distinguish host and device layouts, synchronization and ownership; do not assume coherent shared memory. For quantum-native execution, preserve domain-specific state and provider handles; a host byte buffer is not a physical quantum state. For distributed execution, distinguish transport compatibility, peer trust, remote resource leases and actual execution outcomes. For HDL, preserve timing and hardware constraints. For AI and tensor workloads, preserve declared shape, dtype, precision and numerical policy. New domains must integrate through existing extensible contracts rather than requiring new branches in the platform facade.

## 16. State portability, security and sovereignty

State migration MUST use the authoritative checkpoint/state schema and verify version, identity, ownership, integrity, numerical semantics and target support. Do not infer restorability from a serialized session descriptor. Unknown quantum states cannot be reconstructed from ordinary classical metadata. Reconcile outstanding external effects and leases before resuming. Preserve the original checkpoint until destination validation and commit succeed. A failed destination restore must not silently destroy the source state.

Security controls apply to native, interpreted, translated and foreign execution alike. Validate artifact provenance and integrity through canonical owners; enforce authorization and isolation through `zur::security`. An adapter cannot grant privileges or weaken mandatory audit. Platform observation must be scoped and authorized; do not collect unrelated host identifiers, credentials or environment secrets. No mandatory network service, telemetry, remote disable mechanism or vendor-specific dependency may be introduced merely to claim portability. Offline operation must remain possible where the declared workload and available resources permit it. External transmission requires explicit authorization and appropriate data minimization.

## 17. File-level implementation and integration order

The following order is proposed for reviewing existing files, not authorization to create or rewrite them. Inspect the actual dependency graph and nested instructions first. For every file approve exact signatures, imports, visibility, errors, resource accounting, invariants, tests and integration consumers before implementation.

| File or boundary | Required contract and acceptance |
|---|---|
| `zur/version.rs` | Independent canonical version values, parsing, ordering, ranges and explicit policy; no host discovery; test huge components and boundary decisions. |
| `zur/contracts/abi.rs` | Consume version/error authorities; validate structural ABI and ordered parameters without host effects; test invalid identifiers and transfer declarations. |
| `zur/platforms/host.rs` | Describe host environment without physical allocation; preserve unknown facilities under approved schema; test identity separation. |
| `zur/platforms/provider.rs` | Consume canonical provider/context contracts; explicit observation, structured errors and cancellation; test unavailable and stale evidence. |
| `zur/platforms/compatibility.rs` | Consume host observations and canonical backend target/capability contracts; no loading or execution; test incompatible and indeterminate cases. |
| `zur/interop/abi.rs` | Adapt canonical foreign declarations into runtime ABI without duplicate types; test loss and layout rejection. |
| `zur/interop/ffi.rs` | Safe typed request/response and injected invocation; authorize before effects; test malformed and unauthorized calls. |
| `zur/interop/external.rs` | Delegate through canonical provider contracts; no competing registry or transport; test uncertain outcomes. |
| `zur/platforms/mod.rs`, `zur/interop/mod.rs` | Composition only; explicit exports; register only actual files; test public paths and dependency direction. |
| Execution loader and dispatch integration | Consume compatibility evidence, revalidate at admission, preserve canonical lifecycle; test failure before side effects. |

No foundational module may import a downstream executor merely to obtain a type. No new public compatibility model may shadow the existing version or backend contracts. If a child path or interface differs from the documented facade, reconcile the design before implementation. Preserve existing public interfaces unless an approved migration is required.

## 18. Mandatory verification matrix

The following are required test scenarios, not executed results. Use actual supported configurations, injected providers and independently checked expected outcomes. Tests must assert both result and absence of forbidden effects where applicable.

| Scenario | Required outcome |
|---|---|
| Matching version but incompatible calling convention | Reject before invocation |
| Matching ABI but incompatible layout | Reject before loading or invocation |
| Unsupported required capability | Structured incompatibility |
| Unknown required capability | No execution until resolved |
| Optional unknown metadata | Preserve or reject per schema |
| Registered but unavailable provider | No dispatch |
| Stale platform observation | Refresh or reject |
| Evidence for another target | Reject mismatched binding |
| Host role mistaken for device ID | Reject invalid translation |
| New namespaced platform | No core enum change required |
| Empty version component | Parse failure |
| Non-decimal version component | Parse failure |
| Leading zero | Parse failure |
| Wrong component count | Parse failure |
| Very large numeric version component | Correct comparison within budget |
| Inverted inclusive range | Construction failure |
| Current version outside direct range | Policy construction failure |
| Unknown future version | Reject by default |
| Migration-eligible version | No direct execution without migration |
| Failed migration | Original artifact retained |
| Artifact tampering | Integrity failure |
| Unauthorized translation | No transformation effects |
| Lossy conversion without permission | Reject |
| Narrowing overflow | Structured failure |
| Endianness mismatch | Explicit validated adaptation or rejection |
| Alignment mismatch | No invalid access |
| Foreign call denied | Injected invoker not called |
| Foreign error | Preserve structured failure |
| Runtime-free supported build | No undeclared ZUR dependency |
| Missing required runtime service | No execution |
| Accelerator synchronization missing | Reject unsafe realization |
| Quantum opaque handle treated as host bytes | Reject invalid adaptation |
| Incompatible checkpoint | No restore |
| Failed destination restore | Source checkpoint retained |
| Cancel before dispatch | No submission |
| Remote monitoring timeout | No fabricated termination |
| Resource exhaustion during decoding | Bounded structured failure |
| Unauthorized fallback | No alternate execution |
| Different discovery order | Equivalent deterministic report |
| Offline compatible execution | No undeclared network dependency |
| Unauthorized telemetry | No external transmission |
| Partial execution result | Never full success |

## 19. Evidence, performance and release gates

Record commit, artifact identity, version family, target observation, provider and policy versions, build features, test inputs, expected/actual outcomes, resource measurements and unresolved limitations. Do not include secrets or unnecessary host identifiers. Publish a compatibility matrix distinguishing tested, unsupported and untested combinations. Cross-compilation success is not proof of target execution. Emulation evidence must be labelled as such. Native execution evidence must identify the actual environment. Numerical equivalence must use the approved semantic and tolerance model rather than arbitrary approximate equality.

Measure observation, compatibility checking, adaptation, loading and execution separately. Include peak memory and input sizes for untrusted descriptor parsing and version comparisons. Do not claim constant cost for arbitrary-length identifiers or versions. Test cancellation and budget enforcement during expensive work. Regression gates must be justified by measured workloads and configurable policy, not invented universal thresholds.

Release acceptance requires reviewed contracts, complete dependency inspection, supported feature builds, applicable compatibility and adversarial tests, documented migration paths and explicit unresolved-risk disposition. Documentation approval is not implementation approval. No test in this document has been executed as part of this revision.

## 20. Outstanding decisions and completion declaration

The inspected excerpts establish intended platform, ABI, interoperability and version ownership. Complete child implementations, exact compatibility decision variants, actual numeric ordering implementation, loader integration, nested instructions, grammar references and runtime-free feature configuration remain unverified. The ABI documentation assigns entry-point invocation to the executor, while the previously inspected executor describes coordination through the execution engine; reconcile that wording with actual call paths rather than duplicating invocation authority. Confirm all referenced backend and classical interoperability paths before implementation. No source, manifest, workflow or repository structure change is authorized here.

A contributor MUST NOT mark runtime portability production-ready until every claimed supported combination has objective evidence and every unresolved mandatory compatibility or security condition is closed. This document is a proposed normative contribution standard awaiting repository-owner review.
