# Classical component governance

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. This document does not authorize source changes or restructuring. Inspect actual manifests, source, module declarations, interfaces and tests before implementation.

## 2. Responsibility

Define the classical domain boundary and coordinate its computation, optimization and execution responsibilities.

## 3. Interface contract

- Inputs: Verified universal semantics and declared capabilities.
- Outputs: Domain contracts and traceable integration decisions.
- Define preconditions, postconditions, invariants, ownership, versions and structured errors in approved file-level contracts.
- Exact Rust signatures and imports MUST be derived from inspected authoritative interfaces.

## 4. Domain-specific engineering requirements

Maintain an ownership matrix: computation owns classical semantic representation and evaluation contracts; optimization owns semantics-preserving transformations; execution owns realization of verified computations through approved runtime and backend interfaces. These are proposed responsibility boundaries, not assertions that corresponding modules exist. Resolve exact paths against the repository.

Classical semantics MUST NOT become the default representation for quantum or future domains. Hybrid operations MUST cross explicit typed interfaces with declared effects, resource ownership and synchronization. Target selection MUST NOT silently alter source semantics. Shared compiler and runtime services remain owned by their authoritative layers.

Document supported numeric representations, memory models, control flow, effects and external interfaces. Publish a capability matrix distinguishing implemented, experimental, planned and unsupported features. A target-independent artifact MUST declare the adaptation necessary for each supported execution environment.

## 5. Safety and resource policy

First-party implementation MUST use Safe Rust unless an explicitly owner-approved audited exception applies. Reuse canonical identities. Resource budgets MUST derive from configuration, capabilities, authorization or justified representation constraints. No arbitrary architectural ceilings. Define checked size calculations, allocation failure handling, cancellation, backpressure and deterministic behavior where applicable.

## 6. Integration and compatibility

Document producers, consumers, exact paths, allowed and forbidden dependencies, version negotiation and failure propagation. Isolate target-specific representations behind approved adapters. Review affected consumers before changing shared interfaces. Preserve unknown extensions safely or reject them explicitly. Do not silently weaken semantics to obtain compatibility.

## 7. Verification and acceptance

Review ownership conflicts, hybrid boundaries and capability negotiation; demonstrate that unsupported targets fail explicitly and that no domain-specific representation leaks into the universal layer.

Evidence MUST identify the reviewed commit, test configuration, expected and observed results and unresolved failures. Numerical tolerances require justification. Planned tests are not passing evidence. Unsupported features MUST NOT be represented as operational.

## 8. Implementation sequence and review

Resolve foundational identities, errors, types, configuration and interfaces before dependent algorithms and integration adapters, following the actual dependency graph. Approve file-level contracts before implementation. Record unresolved decisions and block affected work. Documentation-only assignments MUST NOT change source, manifests or workflows.

## 9. Repository baseline and authority reconciliation

Reviewed baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, repository `Benwellonedge28/Zamani`. The classical root and library root establish the following contracts; the root AGENTS classical references were retrieved. This is a proposed handbook revision, not a compilation certificate. Nested instructions, child implementations and referenced design documents require inspection before implementation.

The original section 4 uses the phrase classical semantic representation. Interpret that phrase strictly as classical-facing adapters and evaluation contracts over canonical semantics, not an independent semantic authority. The inspected root explicitly forbids a second IR graph, duplicate entity IDs, independent canonical serialization or competing semantic authority in ZCIR. This more specific repository contract governs the earlier general wording.

`src/lib.rs` registers `classical` and `zuir` once each, alongside `frontend`, `compiler`, `quantum`, `hdl`, `ai`, `hybrid`, `distributed`, `backend`, `zhal`, `zur`, `stdlib` and `zamani_project_config`. Registration is evidence of a declared boundary, not successful compilation. Rust 2021 and minimum Rust 1.97 are documented; the crate and classical root forbid unsafe code. No child may relax that prohibition.

The classical root references legacy `crate::source_map`, but the inspected library root does not declare that module. It also registers `span` through `#[path = "span.r"]`. The existence and compilation of that file and the legacy source-map integration are unresolved. Do not rename the file, invent a source-map alias or add a duplicate span type to resolve this without inspecting consumers and obtaining appropriate authorization. ZUIR integration is explicitly conditional on its module tree compiling. Do not interpret this condition as proof that it currently compiles or fails.

## 10. Module ownership register

The following names are actual declarations in `src/classical/mod.rs`; the contracts in this table are normative contribution requirements, not assertions about child implementation status. Each child must have an independently reviewed file inventory and integration contract. Root registration must not perform execution, discovery, allocation or semantic analysis.

| Namespace | Owns | Must not own | Required evidence |
|---|---|---|---|
| api | Stable classical-facing entry points and delegation | Second compiler or runtime | Caller compatibility and structured failure |
| compatibility | Consumer and artifact compatibility decisions | Silent semantic downgrade | Version negotiation and rejection tests |
| config | Validated invocation configuration and budgets | Universal machine ceilings | Precedence and invalid-input tests |
| diagnostics | Structured diagnostic context | Secret disclosure or process exit | Stable codes and redaction |
| error | Classical error/result vocabulary | Replacement of upstream errors without cause | Lossless error translation |
| ids | Canonical identity facade | Independent IR identity allocation | Type identity and scope tests |
| provenance | Compilation lineage | Claims unsupported by evidence | Artifact and input binding |
| span | Source-location integration | Competing source map | Actual path and canonical span compatibility |
| algorithms | Generic classical algorithm contracts | Target discovery and runtime ownership | Reference cases and complexity |
| collections | Collection operations and adapters | Hidden allocation or semantic changes | Ordering, bounds and resource tests |
| concurrency | Classical concurrency contracts | Competing runtime executor | Synchronization and cancellation tests |
| control_flow | Classical control-flow planning | Source syntax or new IR graph | Branch, loop and effect preservation |
| execution | Execution planning and capability requirements | Physical execution or allocation authority | Plan validation and runtime handoff |
| expressions | Expression analysis and transformation adapters | Independent source-language meaning | Evaluation order and effect tests |
| memory | Classical memory contracts and adapters | Physical allocator duplication | Ownership, alignment and budget checks |
| numeric | Numerical operations and guarantees | Implicit target-dependent arithmetic semantics | Independent numerical references |
| optimization | Classical optimization planning and legality | Unverified rewrites or duplicate pass infrastructure | Equivalence and invalidation evidence |
| types | Canonical type adapters | Independent semantic type system | Type identity and conversion checks |
| values | Value operations and canonical adapters | Duplicate canonical values | Representation and evaluation tests |
| interoperability | Typed cross-domain contracts | Unchecked cross-domain coercion | Ownership and synchronization evidence |
| lowering | Target-independent classical lowering adapters | Target-specific artifact generation | Source-to-output semantic trace |
| validation | Aggregation of classical validation | Bypassing canonical verification | Negative and incomplete-evidence cases |
| zcir | Classical-facing integration over ZUIR | Second IR graph, IDs, serialization or pass authority | Actual ZUIR API and integration checks |
| tests | Internal test composition | Production side effects | Meaningful assertions and fixtures |

## 11. Semantic and identity boundaries

The frontend owns syntax and source meaning; ZUIR owns canonical universal IR. Classical consumers must reuse canonical entities and IDs rather than infer identity from memory addresses, display names, array positions or target registers. `quantum::ir::classical` retains ownership of classical values and control contracts within quantum IR. Interoperability must translate through explicit typed boundaries, not equate the two representations merely because both contain integers or booleans.

A classical operation contract must identify operand and result types, effects, evaluation order, overflow and exceptional behavior, ownership, lifetime, required capabilities and observable results. Unknown required semantics must be rejected; optional extensions may be preserved only when the owning schema permits it. Source spans are diagnostic context, not semantic identity. A digest is content identity, not authorization or proof of equivalence.

## 12. Computational semantics and numerical guarantees

For each operation, document its mathematical domain, representation, preconditions, result, failure conditions and complexity. Integer overflow behavior must follow the approved semantic contract (checked, wrapping, saturating or other explicitly specified behavior); it must not be selected by build profile or host word size. Division by zero, invalid shifts and narrowing conversions require defined outcomes. Floating-point contracts must specify precision, rounding, exceptional values, signed zero, subnormal handling and whether reassociation or fused operations are permitted. Do not assume algebraic identities valid over real numbers are valid for floating-point arithmetic.

A reduction must state its ordering and error model. Parallel reductions may change rounding and therefore require explicit semantic permission or a reproducible reduction strategy. Approximation must identify the metric, domain, bound and authorization; a tolerance is not a license to ignore invalid values. Exact mathematical operations and finite representation limits are distinct. Independent reference cases must include cancellation, overflow, underflow, boundary values and adversarial inputs. A numerical result that cannot be represented must produce the specified structured outcome, never a fabricated value.

## 13. Memory, collections and resource admission

All resource-intensive operations must estimate demand using checked arithmetic, validate applicable limits, reserve through the owning resource contract, allocate, initialize, and publish only after success. Account for temporary buffers, metadata, copies, concurrent reservations and output retention, not merely payload size. A failed reservation must not leave partially published state. Release resources on errors and cancellation. Do not promise recovery from every allocator or operating-system termination condition.

Collections must specify ordering, equality, indexing, mutation and iterator invalidation behavior. Sparse identifiers must not force allocation proportional to the largest identifier. Streaming, chunking and bounded queues should be used where the workload permits. Backpressure must propagate rather than discard work silently. A representational bound such as an index width is not a language-wide collection ceiling. Absence of an explicit budget does not mean infinite resources. Physical allocation belongs to the runtime or authorized allocator; classical memory contracts describe requirements and safe access.

## 14. Control flow, concurrency and effects

Preserve observable evaluation order, branch conditions, exceptional exits, loop-carried dependencies, synchronization and effect ordering. Reordering requires a justified dependency and effect analysis. Unknown operations must not be assumed pure. An optimization may not remove a potentially observable operation merely because its returned value is unused.

Concurrency contracts must define ownership transfer, synchronization, task lifetime, cancellation, failure propagation and ordering. The runtime owns execution infrastructure; classical concurrency adapters must not introduce hidden threads, timers or global mutable schedulers. Distinguish cancellation requested, acknowledged and completed. Do not release resources while a task may still use them. Define bounded admission and fair progress under contention; test deadlock, starvation, duplicate completion and cancellation races. Deterministic execution must document which observations are reproducible and which depend on external scheduling or input.

## 15. Lowering, optimization and execution handoff

The intended data flow is source -> frontend semantic model -> ZUIR -> ZCIR integration -> verification/analysis/legal transformations -> lowering/target feasibility -> backend/runtime. This is not a mandatory Rust import graph or proof of implementation. Canonical IR must not depend on ZCIR for shared infrastructure. Classical lowering must preserve semantic obligations and provenance; target selection must not silently replace unsupported operations. Target-specific artifact production belongs to backend, physical capabilities to ZHAL, and runtime orchestration to ZUR.

Before a transformation, validate input and applicability, identify the equivalence relation and effect constraints, reserve resources and record required analyses. Afterward validate output, invalidate affected analyses and bind evidence to the actual output identity. On failure, retain the original accepted artifact or return an explicitly invalid candidate; never publish a partially transformed artifact as verified. Execution planning must distinguish requirements, preferences, capabilities, current availability and authorization. A capability declaration is not a resource reservation. The runtime must revalidate stale plans before effects occur. Execution success does not establish semantic correctness.

## 16. Cross-domain and portability contracts

Every interoperability boundary must specify source and destination types, units, representation, ownership, lifetime, synchronization, effects, capability requirements and failure semantics. Quantum measurement results may enter classical control only after the owning execution contract establishes availability; classical code cannot inspect arbitrary unknown quantum state. HDL timing and AI tensor semantics remain owned by their domains. Distributed communication must account for partial failure, ordering, duplicate delivery and explicit consistency policy.

POCO-REAF requires portable meaning across compatible realizations, not universal target support or a promise that one native binary runs on every architecture. Distinguish portable IR, target-specific artifacts and runtime adaptation. Record target architecture, ABI, layout, endianness and required features where relevant. Unsupported requirements must be reported before execution rather than silently weakened. Preserve compatibility through approved versioned adapters and migrations; do not change public signatures merely to simplify a new implementation.

## 17. File-level contract and implementation order

Before editing any child, inspect its actual file, nearest AGENTS, callers, tests, manifests and approved designs. Record exact path, responsibility, non-responsibilities, public signatures, allowed imports, invariants, error taxonomy, resource accounting, cancellation, security, serialization, compatibility, test oracle and integration steps. Distinguish observed declarations from proposed interfaces. A file is not complete because a facade declares it.

The proposed dependency-first review order is canonical upstream contracts and identity/span/error adapters; configuration and provenance; types, values and numeric contracts; collections and memory; expressions, control flow and algorithms; concurrency and interoperability; ZCIR integration, validation, lowering and optimization; execution planning, compatibility and public API; composition and cross-component tests. Adjust this order to actual imports and strongly connected components; resolve cycles through approved contracts rather than temporary stubs. Existing registered modules must not be removed to make a partial build pass. Freeze interfaces only after affected callers and integration checks pass.

## 18. Security, provenance and evidence

Treat source, serialized artifacts, external values, capability reports and configuration as untrusted. Validate before expensive allocation or effects. Reject malformed lengths, unsupported schema versions, invalid indices and unauthorized external calls. Keep credentials outside classical computational models. Local diagnostics must not become external telemetry without authorization. Use safe Rust and audited dependencies; safety of Rust source alone does not establish security or mathematical correctness.

Evidence must bind the input and output identities, source revision, schema and toolchain versions, target/capability snapshot, policy and resource configuration, verification method, assumptions, observed result and limitations. Record explicit status for failed, cancelled, incomplete, unsupported and resource-limited work. Unknown is not success. Serialization must use owning canonical contracts, not native Rust memory layout. Verification evidence becomes stale when its bound artifact or relevant assumptions change.

## 19. Mandatory verification scenarios

The following are required acceptance scenarios, not executed tests. Each applicable case must identify fixture, oracle, expected result, actual result and evidence location. A nonapplicable case requires justification.

| ID | Scenario | Required outcome |
|---|---|---|
| C01 | Root module registration | All declared paths resolve under actual crate configuration |
| C02 | ZCIR canonical identity | No competing entity allocator or IR graph |
| C03 | Legacy span integration | Actual span path resolves and preserves source location |
| C04 | Unsupported required extension | Structured rejection without semantic loss |
| C05 | Integer overflow | Approved behavior independent of build profile |
| C06 | Division by zero | Defined failure or semantic result |
| C07 | Invalid shift/narrowing | No silent truncation outside approved semantics |
| C08 | Floating-point exceptional values | Declared NaN/infinity/signed-zero behavior |
| C09 | Floating-point reassociation | Rejected unless permitted by equivalence contract |
| C10 | Parallel reduction | Reproducible or explicitly qualified result |
| C11 | Sparse high identity | No allocation proportional to largest ID |
| C12 | Size arithmetic overflow | Failure before allocation |
| C13 | Reservation denial | No partially published collection |
| C14 | Cancellation during initialization | Cleanup and no valid partial artifact |
| C15 | Collection iteration | Documented ordering preserved |
| C16 | Branch with side effects | Observable ordering preserved |
| C17 | Loop-carried dependency | No illegal reordering |
| C18 | Unknown effect | Conservative handling, not assumed pure |
| C19 | Concurrent cancellation | No use-after-release or duplicate completion |
| C20 | Queue saturation | Backpressure and explicit failure policy |
| C21 | Transformation failure | Original accepted artifact retained |
| C22 | Analysis invalidation | Stale facts not reused |
| C23 | Unsupported target | No silent fallback that changes semantics |
| C24 | Stale capability snapshot | Revalidation before execution |
| C25 | Quantum feedback | No premature classical read |
| C26 | Cross-domain ownership | No unauthorized alias or transfer |
| C27 | Distributed duplicate message | Defined idempotency/ordering outcome |
| C28 | Malformed serialized input | Rejected before unbounded allocation |
| C29 | Incompatible artifact version | Explicit migration or rejection |
| C30 | Diagnostic containing secret | Redaction and no unauthorized export |
| C31 | Evidence for modified artifact | Prior evidence invalidated |
| C32 | Resource-limited verification | Incomplete status, not success |

## 20. Acceptance and maintenance

Before accepting a classical contribution, verify the actual module tree, canonical ZUIR integration, source-map/span compatibility, absence of competing canonical types, resource behavior, numerical semantics, cross-domain contracts, and compatibility with existing callers. Run applicable repository formatting, compilation, lint, test and release checks under the actual manifest and CI matrix; record unexecuted checks. Do not weaken tests or safety policy to obtain a passing result. Review unresolved legacy references and the conditional ZUIR integration before claiming production readiness. The handbook chapter is a governance contract; detailed algorithms and exact signatures belong to approved child specifications. No source modifications or executable checks were performed for this documentation revision.
