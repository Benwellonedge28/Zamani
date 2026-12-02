# Standard library module design

Status: Proposed normative contribution standard

## 1. Objective

Design cohesive, independently implementable library modules whose observable behavior is independent of incidental implementation choices.

## 2. Required design inventory

For each module record exact approved paths, ownership, non-goals, public exports, private helpers, canonical types, dependency graph, feature and capability requirements, algorithms, resource accounting, error taxonomy, security assumptions, compatibility strategy and tests. Identify existing versus proposed functionality. Do not introduce speculative directories.

## 3. Layering and dependency direction

Pure value and mathematical abstractions SHOULD depend only on foundational contracts. Allocation-dependent abstractions MUST identify allocation ownership. Effectful facilities MUST consume approved capability interfaces rather than call platform services implicitly. Platform adapters MUST not leak provider types into portable interfaces. Compiler intrinsics require an explicit compiler-library contract covering lowering and fallback behavior. Cycles require redesign or an approved architectural decision.

## 4. Semantic specification

Define domains of inputs, units, ownership, lifetimes, aliasing, mutation, output invariants and failure behavior. Numeric facilities MUST specify overflow, rounding, precision, exceptional values and reproducibility requirements where applicable. Collections MUST specify ordering, equality, invalidation and complexity guarantees. Text facilities MUST identify encoding and normalization assumptions. Domain-specific operations MUST preserve the owning domain's canonical semantics.

## 5. Resources and concurrency

Specify allocation behavior, complexity, streaming opportunities, backpressure and cancellation boundaries. Derive budgets from configuration, capabilities and actual resources. Distinguish representational exhaustion from policy denial. Define thread-safety, synchronization, ordering and shared-state ownership. Avoid claiming deterministic behavior where external effects or scheduling make it impossible.

## 6. Implementation sequence

Establish independent identities, value types, errors and traits first, then data models, validation, algorithms, adapters and exports according to the actual dependency graph. Each nontrivial file MUST have an approved contract with signatures, imports, invariants, failure cases and tests. Necessary foundational corrections require compatibility assessment; do not freeze known defects.

## 7. Verification matrix

Test normal and boundary inputs, invalid inputs, arithmetic and allocation exhaustion, cancellation, feature combinations and unsupported capabilities as applicable. Use property tests for algebraic laws, round trips and collection invariants. Compare portable behavior across supported targets; document justified differences. Security-sensitive modules require threat analysis and adversarial tests.

## 8. Acceptance

Review the module against approved architecture and existing exports. Require evidence of dependency direction, resource accounting, documented complexity and public contract consistency. No placeholders, fabricated results or silent failure may be accepted as production behavior. Record the inspected commit and unresolved design decisions.

---

## 9. Repository-grounded authority register

Baseline inspected: `86953f4af2459c3a3ebc598397e77fa47938c9af`. The following contracts are proposed contribution requirements; declarations are not evidence of working implementations. Inspect nested instructions and actual child files before implementing.

| Authority | Module design obligation | Forbidden substitution |
|---|---|---|
| `stdlib/mod.rs` | Composition and stable paths | Initialization or execution |
| `stdlib/foundation/mod.rs` | Foundational aggregation and selected exports | Semantic types or allocation policy |
| `stdlib/foundation/collections` | General List, Map and collection errors | Specialized classical collections or tensors |
| `stdlib/foundation/comparison` | Rust-compatible comparison utilities | Source operator semantics |
| `stdlib/foundation/conversion` | Checked and explicit conversions | Semantic conversion legality |
| `stdlib/foundation/iteration` | Iterator and fallible materialization contracts | Parallel scheduler |
| `stdlib/foundation/math` | Checked general mathematics | Advanced domain algorithms |
| `stdlib/domains/mod.rs` | Public domain namespace | Closed domain enumeration |
| `stdlib/contract.rs` | API identity and compatibility policy | Runtime availability |
| `stdlib/version` | API version values | Package or IR schema version inference |
| `stdlib/error` | Shared error representation | Erasure of specialized causes |
| `stdlib/provider.rs` | Provider descriptions and lifecycle interfaces | Trust, registration or selection |
| `stdlib/context.rs` | Immutable operation envelope | Authorization or execution state |
| `stdlib/registry` | Provider registration and discovery | Physical allocation |
| `stdlib/lifecycle` | Explicit lifecycle coordination | Import-time effects |
| `frontend/semantic` | Language meaning and legality | Library reinterpretation |
| `zuir` | Universal IR authority | Independent library IR |
| `classical` | Specialized classical computation | Generic library duplication |
| `quantum` | Quantum semantics and operations | Facade-owned quantum state |
| `zur` | Runtime execution and resources | Library scheduler |
| `zhal` | Hardware integration | Portable API vendor assumptions |

The foundation and domains roots were inspected as source excerpts; the listed child modules must be checked independently. Historical `crate::runtime` references in domain documentation require reconciliation with `crate::zur`. The foundation diagram is explanatory, not a license to create reverse dependencies from semantic analysis or IR to concrete library implementations.

## 10. Module admission and structure

Before adding a module, the contributor MUST identify an unmet responsibility, search for existing owners, inspect callers and document why an extension or re-export is insufficient. A single file is appropriate for a cohesive contract; a directory is appropriate when independent responsibilities justify decomposition. Do not split files by arbitrary line count or create empty directories for anticipated features. Preserve existing `provider.rs`, `context.rs` and `contract.rs` unless an authorized migration explicitly changes layout.

The following is an illustrative layout, not a mandatory inventory or permission to add paths:

```text
module/
  mod.rs              # composition only
  identity.rs         # only when a new identity is justified
  error.rs            # specialized failure information
  model.rs            # validated values
  contracts.rs        # independent interfaces
  validation.rs       # boundary validation
  algorithms.rs       # pure operations where applicable
  adapters/           # authorized effect boundaries
  tests/              # integration and contract evidence
```

Each proposed leaf MUST specify its owner, public signature, imports, private invariants, allocation and effect behavior, cancellation obligations, compatibility dimensions, verification oracle and consumer integration. Do not introduce local identity or error types merely to fill the layout. The root declares children and curated exports only after their contracts exist. A declaration is not an implementation; a compiling stub is not acceptance evidence.

## 11. Dependency and integration design

Record directed edges as consumer → dependency, including feature-gated and test-only edges. Separate conceptual data flow from Rust import direction. Foundational values MUST NOT depend on concrete provider implementations, runtime sessions or compiler internals. Where an operation needs an effect, define the narrow contract at the appropriate authority and inject the implementation from the composition boundary. A domain facade MUST NOT import another facade's private implementation to coordinate cross-domain execution. Use canonical semantic and IR contracts instead.

For every adapter specify source and destination types, ownership transfer, mapping of unknown variants, loss of information, failure translation and version compatibility. Reject unsupported required semantics before side effects. Re-export canonical types where identity and behavior are identical; wrappers require a documented invariant or adaptation purpose. Never use a wrapper to conceal a second authority.

An integration review MUST inspect all affected Cargo features, module declarations, public paths and downstream imports. Conditional compilation must not silently change the meaning of a portable operation. Missing features produce documented unavailable or unsupported outcomes, not fabricated success. Test supported feature combinations and record exclusions with reasons.

## 12. Value and algorithm contracts

Every operation MUST define input validity, output invariants and failure atomicity. Constructors establish structural invariants; validation of external evidence remains separate. Define whether equality is structural, semantic or identity-based. If ordering and hashing are provided, their consistency with equality MUST be tested. Do not persist standard Hash output or native memory layout.

Collections specify insertion and traversal ordering, duplicate handling, mutation invalidation, ownership of elements, iterator lifetime and complexity. A failed fallible insertion must preserve existing elements and invariants; if partial mutation is intrinsic, document its exact boundary and recovery contract. Iteration must not materialize an entire unbounded source by default. Conversion MUST distinguish checked, lossy and exact operations; lossy behavior requires an explicit interface. Text APIs define encoding, normalization and whether indices count bytes, scalar values or graphemes. Numeric APIs define representation, overflow, rounding, NaN and infinity handling where applicable, precision and reproducibility. Do not silently substitute a different numerical method when an operation is unsupported.

Algorithms state preconditions, postconditions, termination conditions and worst-case resource behavior where known. Complexity claims identify input measures and assumptions. Approximate algorithms specify error model, tolerance, confidence where applicable and acceptance oracle. A heuristic result must not be presented as a verified optimum.

## 13. Provider, context and lifecycle integration

Use canonical provider descriptors and operation contracts rather than introducing a local provider registry. Declaration, registration, authentication, authorization, readiness, capability observation, reservation and execution are separate facts. A capability snapshot is observational, not a resource lease. Require fresh evidence and actual admission at the owning execution boundary. Provider-specific payloads remain with specialized interfaces.

OperationContext is an immutable shared envelope. Its typed extensions and metadata are not proof of identity or permission. Context cloning shares storage; mutable session state belongs to its owner. Propagate cooperative cancellation through nested calls, but distinguish requested cancellation from confirmed termination. Do not start threads, discover devices, connect to networks or initialize providers during import or value construction. Lifecycle coordination owns dependency ordering, partial initialization failure and shutdown; individual modules report their actual state. A failed shutdown must not be reported as completed merely because a handle was dropped.

## 14. Resource and concurrency design

Define quantities and units, accounting owner, reservation lifetime and release boundary. Use checked arithmetic before allocation, indexing or conversion to platform-sized values. Variable-sized input requires caller-controlled admission and cumulative accounting. Prefer streaming and bounded work queues when the operation permits; bounds derive from policy and resources, not arbitrary language-wide constants. Distinguish budget denial, representation overflow, allocator failure and unsupported provider capability. Safe Rust does not guarantee recoverable allocation failure on every platform.

Document Send/Sync expectations and ownership of mutable state. Avoid holding locks across external calls or await points unless a reviewed protocol requires it. Concurrent operations define linearization or explicitly weaker consistency, ordering, cancellation races and failure recovery. No unbounded task creation. Use injected deterministic test schedulers or barriers for race tests; do not depend on timing sleeps. External timeout does not prove that work stopped. Never release a physical reservation on that assumption alone.

## 15. Public API and compatibility design

`stdlib/contract.rs` defines ContractId as a validated string: nonempty, no surrounding whitespace or control characters. Do not infer a stricter namespace grammar from examples. Preserve exact identity unless an approved migration changes it. API versions use `stdlib::version::Version`, not Cargo, grammar, compiler, runtime or serialization versions.

The existing Stability variants are Experimental, Development, Preview, Stable, Deprecated and Legacy. Stability describes compatibility promises, not maturity, security, feasibility or availability. CompatibilityDimension includes Source, Binary, Behavioral, Semantic, Data, Serialization, Portability, Extension, Documentation and Custom(String). Assess each applicable dimension independently; source compatibility does not imply binary or behavioral compatibility. New required semantics must not be silently ignored. A deprecated interface requires replacement guidance, migration tests and an authorized removal policy; do not remove legacy paths solely because a new facade exists.

Every public signature documents ownership, lifetimes, errors, effects, cancellation, resource behavior and feature requirements. Curated re-exports must preserve type identity. Private helpers remain private. Public traits require review of downstream implementers before adding required methods. Serialization requires versioned field semantics, validation and explicit unknown-field handling; Rust type layout is not a wire protocol.

## 16. Security and failure boundaries

Validate untrusted lengths, nesting, identifiers, provider responses and serialized values before publication or effects. Use approved cryptographic providers, not custom cryptography. Secrets are never ordinary descriptor metadata or diagnostic fields. No implicit network, telemetry, credential discovery or data export. Authorization must bind the requested operation, scope and relevant evidence; an extension value alone cannot grant authority. Unsupported mandatory isolation fails closed. Pure modules must not acquire ambient capabilities. External adapters must preserve the distinction between failure, partial completion, cancellation and uncertain external effects.

Use specialized errors where they convey meaningful detail and adapt to shared errors without losing causal context. Do not invent shared error variants without checking the owning contract. Panic is not a normal invalid-input response. Never replace failure with empty output, zero, default value or simulated success unless the documented operation explicitly defines that value as a valid result. Redact sensitive details before reporting external failures.

## 17. Independent implementation and review sequence

1. Inspect root and nested instructions, existing paths, canonical owners and consumers; record the commit.
2. Approve responsibility and dependency graph, including features and external effects.
3. Reuse existing identities, versions, errors and resource contracts; specify only justified independent additions.
4. Implement independent values and traits, then validated models and pure algorithms.
5. Add effect adapters only after authorization, lifecycle, resource and cancellation contracts are available.
6. Integrate curated exports and compatibility facades after child contracts resolve.
7. Verify unit, property, integration, feature, portability and adversarial cases.
8. Record evidence, unresolved decisions and migration requirements before declaring readiness.

The sequence is dependency-driven rather than a universal file order. A discovered foundational defect requires authorized correction and consumer impact analysis, not concealment to preserve an artificial freeze. Do not modify source during documentation-only assignments.

## 18. Mandatory verification matrix

The following are required scenarios when applicable. Each test must assert the stated outcome, not merely absence of panic. Record non-applicability with a reason and owner.

| Scenario | Required observable outcome |
|---|---|
| Empty ContractId | Constructor rejects |
| Surrounding whitespace | Constructor rejects rather than trims |
| Control character | Constructor rejects |
| Distinct valid IDs | Remain distinct |
| Custom compatibility dimension | Preserved without treating as known |
| Stable contract, unavailable provider | Availability remains false or unknown |
| API version differs from package version | No implicit equivalence |
| Legacy re-export | Same canonical type identity |
| Unknown mandatory capability | Explicit unsupported result |
| Registered untrusted provider | Activation denied |
| Capability observed but not reserved | No allocation claim |
| Context carries policy metadata | No implicit authorization |
| Import module | No provider initialization or external effects |
| Cancel before admission | No new effect |
| Cancel during external operation | No false termination claim |
| Partial initialization failure | Actual state and cleanup evidence retained |
| Invalid conversion | Explicit failure, no silent truncation |
| Explicit lossy conversion | Documented loss semantics |
| Equal collection keys | Documented duplicate policy |
| Failed fallible mutation | Prior invariant preserved |
| Iterator exceeds caller budget | Stops with resource outcome |
| Arithmetic overflow | No wrapping unless explicitly specified |
| Numeric exceptional value | Documented result or rejection |
| Invalid text boundary | No invalid indexing or silent corruption |
| Reordered unordered input | Deterministic canonical output where promised |
| Unsupported required schema | No fallback reinterpretation |
| Truncated external data | No partially published value |
| Malicious declared length | Admission before allocation |
| Concurrent mutation | Documented consistency and no lost update |
| Provider failure | Causal error retained and secrets redacted |
| Offline invocation | No implicit network access |
| Unsupported isolation | Fail closed |
| Feature disabled | Explicit documented availability behavior |
| Cross-target portable operation | Equivalent result under declared conditions |
| Domain facade | Canonical domain semantics preserved |
| Deprecated API migration | Existing consumer behavior tested |

## 19. Acceptance evidence and unresolved decisions

The module dossier MUST contain inspected commit, approved paths, authority register, dependency graph, file contracts, public export inventory, compatibility assessment, resource and effect model, threat analysis, test-to-requirement mapping, commands and actual results. Distinguish planned, implemented, integrated and verified states. Compilation alone does not establish correctness or production readiness. Require formatting, compilation, tests and Clippy under the actual repository toolchain and supported features; do not claim these checks ran for this documentation revision.

Before implementation, reconcile historical runtime paths, inspect actual foundation child implementations and specialized classical collection consumers, verify legacy export migration, and confirm nested AGENTS instructions. The inspected root excerpts establish intended ownership but do not establish complete dependency direction or successful compilation. Public compatibility and resource contracts require consumer-level review. No new module paths or source changes are authorized by this document alone.

## 20. Final normative declaration

A standard-library module is acceptable only when its responsibility is unique, its public contract is explicit, its dependencies respect canonical authorities, its effects are authorized, its resources are accounted for and its verification evidence supports its claims. POCO-REAF requires portable intent and explicit realization constraints, not promises of unlimited physical resources or universal binary compatibility. Maintain Safe Rust, independent-file-first implementation and deliberate compatibility evolution throughout.

End of `CONTRIBUTION/components/stdlib/module_design.md`.
