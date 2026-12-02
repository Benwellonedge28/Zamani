# Zamani — Traits and Interfaces

## 1. Document identification

| Property | Value |
|---|---|
| Document | Traits and Interfaces |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/traits_and_interfaces.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define stable capability and behavior contracts.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Identify callers, implementors, ownership, object-safety needs and compatibility constraints.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Specify signatures, associated types, error behavior, thread-safety bounds and semantic guarantees. Use narrow traits and dependency inversion; keep provider-specific details in adapters. Version incompatible changes.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not add blanket implementations that obscure ownership or require unrelated capabilities.

## 9. Verification and acceptance

Compile representative implementations and verify contract conformance, unsupported capabilities and failure propagation.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Repository evidence and authority

Baseline inspected: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. The following evidence establishes boundaries, not proof of execution:

| Path | Contract implication |
|---|---|
| `src/frontend/mod.rs` | Composition exposes canonical services without duplicating lexer, parser or semantic implementation. |
| `src/quantum/hardware/mod.rs` | Provider-neutral HAL; provider SDKs belong in adapters; asynchronous-capable job lifecycle; benchmarking consumes hardware, not the reverse. |
| `crates/danga/docs/DANGA-MASTER-DESIGN.md` | Proposed ports and adapters architecture; compiler does not depend on Danga; versioned compiler adapter. |

Danga is a design proposal. Do not infer implemented traits from its architecture. Before changing any actual trait, retrieve its definition, implementors, callers, nested instructions and tests at the current pinned revision. Record missing or inaccessible evidence. Resolve conflicts through the governing authority rather than editing an interface to accommodate a convenient implementation.

## 12. Interface admission and ownership

A trait MUST represent a coherent substitutable behavior. A concrete type is preferred when no substitution, abstraction boundary or generic behavior is required. Every proposed interface MUST name its owning component, exact source path, implementor set (open or restricted), consumers, semantic purpose, visibility and forbidden dependencies. A second interface for an existing behavior requires a documented reason and explicit conversion contract; a second canonical identity is prohibited.

| Decision | Required evidence |
|---|---|
| Generic dispatch | Consumers require compile-time specialization; bounds are sufficient and minimal. |
| Dynamic dispatch | Runtime selection is necessary; dyn compatibility and ownership of trait objects are verified. |
| Closed implementation set | Sealing is justified by invariant or compatibility needs. |
| External implementation | Contract is implementable without private knowledge or inaccessible types. |
| Concrete API | No meaningful substitution requirement; avoids unnecessary abstraction. |

Do not expose internal data structures merely to make a trait implementable. Do not make a trait public solely because an internal module consumes it. Public interfaces require compatibility review.

## 13. Mandatory behavioral contract

Each method specification MUST define its receiver and ownership, argument types and units, valid input domain, preconditions, postconditions, invariants, effects, result and error semantics, resource requirements, cancellation points, concurrency and compatibility. Associated types and constants MUST have documented semantic meaning. Default methods MUST obey the same contract as overrides; they cannot return artificial success or silently discard effects.

For every operation distinguish validation from execution, unsupported capability from invalid input, denial from exhaustion, and confirmed completion from uncertain outcome. Specify whether repeated calls are pure, idempotent, retryable or nonrepeatable. Specify which state remains observable after failure. An implementation MUST NOT strengthen preconditions or weaken postconditions relative to the interface. A caller MUST NOT rely on undocumented implementation details.

## 14. Rust representation and dispatch

Use Safe Rust and the repository's declared toolchain. Prefer borrowed inputs where ownership is not transferred; specify lifetimes where returned references depend on caller or receiver state. Use associated types when a type is determined by the implementation and generic parameters when the caller selects a type. Document variance, ownership and any required lifetime bounds. Avoid unnecessary Clone, Copy, Default, Send, Sync or static bounds; each bound requires a consumer or invariant justification.

For dynamic dispatch verify the actual trait is dyn-compatible under the declared toolchain. Generic methods, associated constants, opaque return types and Self-dependent signatures require deliberate treatment; methods restricted to sized implementors must not be advertised as callable through a trait object. Async interfaces must specify whether futures are borrowed, owned, Send or local, and whether dynamic dispatch needs an explicit adapter. Do not introduce boxing, allocation or runtime dependencies merely for uniformity. Never use unsafe to bypass object or lifetime restrictions.

## 15. Coherence and extension

Review Rust orphan and coherence rules before introducing implementations. Blanket implementations MUST be checked for overlap, future downstream implementation conflicts and unintended capability grants. Prefer explicit adapters for foreign types when direct implementations are unavailable or would conflate semantics. A marker trait MUST describe a meaningful invariant; an empty marker is not evidence of validation. Sealing MUST be documented and must not prevent legitimate extension required by the approved architecture.

New provider or target implementations MUST normally be added outside the canonical core. Core traits MUST NOT acquire vendor-specific fields, closed provider enumerations or arbitrary target counts solely to accommodate an adapter. Extension mechanisms must preserve unknown optional data where supported and reject unknown required semantics explicitly.

## 16. Capability negotiation and resource admission

Capability discovery is not authorization. A reported capability is not a guarantee that a resource is currently available. Before effects, validate requirements against capabilities, policy and current resource reservations. Distinguish supported, unsupported, unknown and denied outcomes. A fallback is permissible only when the caller's policy allows it and semantic guarantees are preserved; record the selected realization and provenance.

Every allocating or effectful method MUST identify the resource authority, units, admission timing and release responsibility. Use checked arithmetic for sizes, counts and conversions. No arbitrary universal limits on implementors, devices, qubits, tasks or data sizes. Physical, representational and configured operational bounds are distinct. For streaming operations enforce cumulative budgets and backpressure; an absent configured limit does not authorize unbounded allocation. Resource denial must not publish a successful artifact.

## 17. Concurrency, cancellation and lifecycle

Document whether an implementation is shareable, reentrant, exclusive or thread-affine. Send and Sync bounds must reflect actual requirements, not substitute for a synchronization design. Specify ordering, lock ownership, callback reentrancy and whether calls may block. Avoid holding locks across external callbacks or await points unless explicitly justified and verified. Cancellation must propagate through owned work and release reservations; distinguish requested, acknowledged and completed cancellation. Dropping a local future does not prove a remote operation stopped.

For stateful interfaces define legal transitions and terminal states. Example review model (not an existing Zamani API): validate -> authorize -> reserve -> submit -> observe -> verify -> publish. Failure before submission releases reservations; uncertain submission requires reconciliation using a stable operation identity; cancellation after submission requires explicit provider acknowledgement or a reported uncertain state. Repeated status queries must not repeat submission. Never convert partial results into completed success.

## 18. Boundary-specific integration

| Boundary | Producer obligation | Consumer obligation | Forbidden shortcut |
|---|---|---|---|
| Native frontend facade | Expose canonical service and diagnostic types | Consume declared service contracts | Duplicate semantic analyzer in facade |
| Quantum HAL | Provider-neutral capability and lifecycle semantics | Negotiate requirements and handle asynchronous outcomes | Import provider SDK into core |
| Benchmarking / HAL | Hardware exposes observations through its contract | Benchmarking owns metrics and protocols | Reverse dependency from HAL to benchmarking |
| Danga ports (proposed) | Domain owns port semantics; adapter implements effects | Orchestrator authorizes and accounts for effects | Compiler dependency on Danga |

These examples establish review obligations; exact method signatures MUST be obtained from actual definitions or approved specifications. Canonical identities must cross boundaries through explicit typed mappings. External errors must retain actionable category and provenance without exposing credentials. Do not leak native handles or provider-specific types into portable semantic contracts.

## 19. Evolution and persistent compatibility

Adding a required trait method, changing bounds, associated types, lifetime requirements, object compatibility or observable behavior may break downstream users. Even a default method may create method-resolution ambiguity or change behavior. Before publication inventory implementors and consumers, compile representative configurations, document compatibility impact and obtain required approval. Preserve old interfaces through an explicit adapter where justified; do not silently reinterpret an existing method.

Rust trait object layout, vtables, memory layout and compiler-generated symbols are not stable wire formats or portable ABI contracts. Persistent and cross-process interfaces require separately versioned schemas, canonical encoding, capability negotiation and migration. Unknown required semantics fail closed. Never persist pointer values or implementation-specific hash output as portable identity.

## 20. Independent-file-first implementation procedure

1. Pin repository revision and resolve governing instructions.
2. Inventory existing identities, errors, configuration, limits and capability types.
3. Identify authoritative interface owner and actual dependency edges.
4. Complete method contracts and resolve open semantic decisions before coding.
5. Implement prerequisite types before the trait; avoid speculative downstream imports.
6. Implement the smallest representative conforming implementation, then additional adapters according to dependency order.
7. Register deliberate exports in the owning composition module; do not duplicate types.
8. Execute contract tests for every supported implementation and relevant feature combination.
9. Verify integration, compatibility, resource denial and cancellation; record evidence and limitations.

If an interface requires an unavailable prerequisite, report it as blocked. Do not introduce placeholder methods, dummy results or temporary public types to force compilation. Necessary foundational corrections require documented impact review.

## 21. Contract verification matrix

| Requirement | Minimum evidence |
|---|---|
| Substitutability | Shared contract suite against each implementation; same valid inputs satisfy same guarantees. |
| Invalid input | Typed rejection and unchanged protected state. |
| Capability mismatch | Explicit unsupported outcome; no unauthorized fallback. |
| Resource exhaustion | Admission failure and reservation cleanup. |
| Cancellation | Before, during and after effect boundaries; uncertain remote state reported. |
| Concurrency | Declared ordering, race and reentrancy behavior exercised. |
| Dynamic dispatch | Representative trait-object consumer compiles where promised. |
| Generic dispatch | Representative bounds and associated type combinations compile. |
| Compatibility | Existing consumers and implementors checked against revised contract. |
| Security | Malformed adapter input, unauthorized effects and secret redaction tested. |
| Determinism | Equivalent declared inputs produce equivalent outputs where promised. |

Use actual manifest and feature declarations to select cargo check, test, clippy and formatting commands. Do not claim that a command ran merely because it appears in this document. Mocks may verify caller behavior but cannot establish production provider conformance. Hardware-dependent cases without hardware must be marked blocked or simulated, not passed as physical execution.

## 22. Review record and rejection conditions

A human-readable interface review record MUST contain baseline commit, owner, path, visibility, method contract revision, implementors, consumers, dependency evidence, capability and resource authority, compatibility assessment, test commands and observed outcomes, unresolved issues and reviewer disposition. This is a review checklist, not a new persistent schema.

Reject an interface if ownership is ambiguous, canonical types are duplicated, vendor dependencies enter the core, bounds exclude valid implementations without justification, failure is disguised as success, cancellation or resource ownership is undefined, unsafe code is introduced without authorized exception, or required compatibility evidence is absent. Reject claims of production readiness when verification remains blocked. Review approval does not itself authorize source changes or deployment.

## 23. Final declaration

Interfaces preserve semantic meaning across implementation choices; they do not erase real differences in capability, resources or trust. Zamani MUST remain extensible without sacrificing correctness, Safe Rust, sovereignty or explicit failure semantics. POCO-REAF requires portable contracts and documented adaptation, not a promise that every implementation supports every workload.

---

## 11. Interface authority and admission

Before introducing a trait, the contributor MUST identify its semantic owner, consumers, implementors, existing alternatives and the reason a concrete type or function is insufficient. A trait is not required merely because a module may eventually have multiple implementations. The owner MUST establish the minimum behavior shared by all conforming implementations. Provider-specific operations belong in adapters or explicitly negotiated extensions.

| Decision | Required evidence |
|---|---|
| Ownership | Exact defining path and governing component contract |
| Abstraction | Existing interfaces inspected; duplication ruled out |
| Dispatch | Static or dynamic dispatch rationale and consumer requirements |
| Stability | Public, crate-local or private compatibility classification |
| Dependencies | Actual import graph and prohibited reverse dependencies |
| Verification | Conformance cases and responsible test owner |

Unresolved semantic decisions MUST block implementation. Interface sketches MUST be identified as proposals until approved. An interface MUST NOT be introduced solely to make an incomplete implementation appear extensible.

## 12. Mandatory interface contract register

For each method record its exact signature, receiver, generic and lifetime parameters, associated types, input domain, output semantics, preconditions, postconditions, invariant preservation, failure variants, side effects, resource accounting, cancellation points and concurrency guarantees. Record whether repeated calls are idempotent and whether partial results can escape. Distinguish absence, unsupported capability, invalid input, denial, exhaustion and execution failure. A consumer MUST NOT infer these distinctions from diagnostic strings.

The register MUST identify who owns returned values, borrowed data and external handles; how long each remains valid; and which operations invalidate it. State whether the method blocks, performs I/O, allocates, calls user code or invokes an external provider. A pure value interface MUST NOT acquire hidden network or filesystem dependencies.

## 13. Rust trait design and dispatch

Use the smallest cohesive trait that expresses a complete behavioral obligation. Supertraits MUST be justified by obligations required of every implementor. Associated types SHOULD express a single implementor-selected type relationship; generic parameters SHOULD express caller-selected alternatives when that is the intended contract. Document variance, lifetime and ownership constraints where they affect callers.

Dynamic dispatch MUST be selected only when runtime substitution is needed or another documented requirement justifies it. Verify dyn compatibility using the actual compiler and intended trait-object type, including associated type bindings. Methods requiring concrete Self or generic method parameters MAY be restricted to Self: Sized where the contract permits. Do not remove meaningful type guarantees merely to enable trait objects. Static dispatch MUST NOT be presented as runtime plugin discovery. Rust trait objects are not stable cross-language or cross-version binary ABIs; external ABI boundaries require separately approved versioned representations.

Default methods MUST preserve the same guarantees as explicit implementations. A default implementation MUST NOT fabricate success, silently skip work or assume capabilities that are not guaranteed. Blanket implementations require coherence review, including overlapping implementations and downstream extension constraints. Sealed traits require an explicit reason and MUST NOT be used to prevent legitimate provider extension without approval.

## 14. Canonical types and public composition

Use the owning module's canonical types in signatures. Re-exports MUST preserve type identity; wrappers require a distinct semantic purpose and explicit conversion contracts. Do not flatten specialized interfaces into a global prelude. Public visibility MUST be intentional and no wider than needed. A public trait is a compatibility commitment even when no external implementor is currently known.

At inspected commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, `src/frontend/mod.rs` re-exports `SemanticService`, `SemanticResult`, `SemanticStatus`, `SemanticApiError` and `SEMANTIC_API_VERSION` from its semantic subsystem. Its test references `dyn SemanticService`, establishing an intended trait-object contract; this is source evidence, not evidence the test passed. The facade MUST NOT define a competing service or result type. `src/quantum/ir/mod.rs` similarly preserves canonical types and compatibility paths such as `circuit` and `hash`. Its prelude is deliberately limited. These examples establish composition principles, not permission to invent missing APIs.

## 15. Behavioral substitutability

Every conforming implementation MUST accept the documented input domain, preserve invariants and provide the specified output guarantees. Implementors MUST NOT strengthen caller preconditions or weaken postconditions without an explicit capability distinction. Differences in performance, physical realization and implementation strategy are permitted only within the semantic contract. A simulator and hardware adapter MUST NOT claim equivalent physical behavior merely because they implement the same trait.

For nondeterministic or probabilistic interfaces specify the distributional or statistical guarantee, reproducibility controls, uncertainty and acceptance method. Deterministic interfaces MUST define ordering and tie-breaking where observable. Mathematical equivalence MUST be demonstrated at the appropriate abstraction level; equality of serialized bytes is not a general proof of semantic equivalence.

## 16. Capabilities, resources and portability

A trait MUST NOT encode an arbitrary universal ceiling on devices, qubits, processors, tasks or other resources. Distinguish representational bounds, semantic constraints, target capacity and invocation policy. Resource-consuming methods MUST receive or resolve an explicit authorized budget through the owning component contract. State the unit, accounting owner, reservation lifetime, exhaustion outcome and cleanup behavior. Optional limits MUST have documented absence semantics; absence is not permission to exceed physical capacity.

Capability negotiation MUST occur before committing unsupported effects. Unknown required capabilities MUST fail explicitly; optional capabilities MAY be declined without silently changing required semantics. Hardware-specific types, credentials and topology MUST remain outside target-independent contracts unless the interface itself owns those concepts. POCO-REAF requires portable meaning, not a promise that every implementation supports every operation.

## 17. Errors, cancellation and lifecycle

Use the owning component's typed error and result contracts. Preserve causes across adapters without exposing credentials or unrelated internal details. Define whether failures leave state unchanged, partially committed, recoverable or indeterminate. For side-effecting methods specify commit boundaries, retry eligibility and idempotency scope. A timeout MUST NOT be interpreted as proof an external effect did not occur.

Long-running operations MUST define cancellation observation points and the outcome of cancellation before, during and after commitment. Cancellation MUST release owned reservations or transfer responsibility explicitly. Drop behavior MUST NOT be relied on for asynchronous completion unless the contract proves it. Unsupported operations MUST return the documented unsupported outcome, never a dummy result or panic.

## 18. Concurrency and security

Send and Sync bounds MUST reflect actual sharing requirements, not convenience. Document exclusive mutation, shared state, lock ordering, reentrancy, callback execution and blocking behavior. Do not hold locks across external callbacks or suspension points without a reviewed protocol. Async interfaces MUST state future ownership, lifetime and Send requirements, executor assumptions and cancellation safety. Do not force a particular executor into a domain-neutral trait without architectural approval.

Identity is not authority. A handle or identifier MUST NOT implicitly grant access to a resource. External implementors and their outputs are trust boundaries; validate returned data before publishing it into canonical state. Authorization, privacy and sovereignty policies MUST remain effective across adapters. No mandatory telemetry, implicit credential collection or unauthorized network calls may be hidden behind an interface. Safe Rust is required under AGENTS.md; it does not prove semantic correctness or security.

## 19. Compatibility and evolution

Before changing a public trait inspect actual implementors and callers, feature combinations, object compatibility and external contracts. Adding a required method, changing associated types, tightening bounds or introducing overlapping blanket implementations may break consumers. Adding a default method is not automatically compatible: assess name collisions, dispatch and behavior changes. Version incompatible changes through approved migration procedures. Maintain compatibility aliases only where they preserve canonical identity and behavior. Do not confuse package, language, module, API and persistent schema versions.

For external protocols define version negotiation, required and optional fields, unknown semantics, encoding, validation and migration. Never serialize a Rust vtable, pointer or process-local handle as a portable interface. A proposed extension MUST NOT silently replace existing semantics.

## 20. Independent-file-first integration procedure

1. Pin the repository revision and resolve applicable instructions.
2. Identify canonical types, errors, configuration and capabilities already owned by foundational modules.
3. Complete and review the interface register before implementation.
4. Construct the dependency graph; resolve cycles through approved ownership changes or inversion, not duplicate types.
5. Implement foundational contracts before consumers and adapters.
6. Register modules and intentional exports when their dependencies are available.
7. Implement representative conforming implementations and negative cases.
8. Verify real consumers, feature predicates and compatibility paths.
9. Record unresolved dependencies and blocked verification; do not claim completion.

Necessary corrections to foundational contracts remain permissible with documented compatibility review. Independent-file-first does not require a file to compile outside its legitimate crate context or justify temporary production stubs.

## 21. Conformance and acceptance matrix

| Requirement | Required verification |
|---|---|
| Canonical signatures | Compile actual callers and implementors; check alias identity |
| Dynamic dispatch | Compile intended dyn usage and associated type bindings |
| Preconditions | Valid, invalid and boundary inputs |
| Postconditions | Observable results and invariant preservation |
| Capability negotiation | Supported, unsupported, unknown and denied cases |
| Resource policy | Exhaustion, overflow, cleanup and no unauthorized effects |
| Cancellation | Before admission, during work and around commitment |
| Concurrency | Applicable contention, reentrancy and ordering tests |
| Compatibility | Existing consumers, feature combinations and migration fixtures |
| Security | Malformed provider output, authorization denial and secret redaction |
| Determinism | Repeatable outputs or documented statistical acceptance |

Tests MUST exercise actual implementations rather than only mock success paths. Compile-time reachability tests do not prove behavior. Use repository-approved Cargo formatting, linting, compilation and test commands for the actual targets and feature matrix; record toolchain, command, exit status and evidence location. Do not report unexecuted commands as passed. Where an external provider cannot be exercised, distinguish simulated evidence from real integration evidence.

## 22. Review and rejection conditions

Reject an interface if ownership is ambiguous, dependencies reverse architectural direction, required behavior is unspecified, public bounds are unjustified, errors are silently discarded, unsupported capabilities fabricate success, resources are unaccounted, cancellation leaks ownership, or compatibility is broken without approved migration. Reject hidden I/O and unauthorized unsafe code. Reject arbitrary operational limits and provider coupling in domain-neutral contracts. A reviewer MUST trace each finding to a requirement and record correction evidence before acceptance.

## 23. Completion declaration and maintenance

The completion record MUST contain the pinned commit, exact interface path, governing design revision, owner, consumer and implementor inventory, dispatch choice, compatibility classification, requirement-to-evidence mapping, verification outcomes and unresolved risks. Separate design readiness from implementation, integration and production readiness. This register is a human-readable review requirement, not a new machine-readable schema. Changes to the governing architecture or public interface MUST trigger reassessment of affected consumers and tests. This document does not authorize implementation or changes to existing public contracts.

---

End of `CONTRIBUTION/implementation/traits_and_interfaces.md`.
