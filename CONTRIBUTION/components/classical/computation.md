# Classical computation

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. This document does not authorize source changes or restructuring. Inspect actual manifests, source, module declarations, interfaces and tests before implementation.

## 2. Responsibility

Define classical computation semantics and representation contracts without owning target scheduling or machine code generation.

## 3. Interface contract

- Inputs: Verified ZUIR or approved classical semantic input.
- Outputs: Validated classical computation representation or explicitly specified evaluation result.
- Define preconditions, postconditions, invariants, ownership, versions and structured errors in approved file-level contracts.
- Exact Rust signatures and imports MUST be derived from inspected authoritative interfaces.

## 4. Domain-specific engineering requirements

Specify integer width, signedness, overflow, division by zero, shift validity, conversion and floating-point behavior for each supported operation. Define NaN, signed zero, rounding and exceptional behavior where relevant; do not assume host arithmetic matches language semantics. Distinguish mathematical integers from fixed-width representations.

Define control flow, evaluation order, memory access, aliasing, ownership, lifetime, effects and observable failures. Pure and effectful operations MUST be distinguishable. Constant evaluation MUST respect the same semantics as runtime evaluation, including overflow and resource exhaustion. External calls require explicit ABI and capability contracts.

Use canonical identities and types from their owning layer. Validate operand and result types, control-flow references and resource lifetimes before evaluation. Unknown operations MUST be preserved only where safe or rejected explicitly. Do not encode processor registers, instruction selection or provider-specific data into semantic models.

For potentially unbounded evaluation, define work accounting, cancellation and termination policy; use checked allocation and arithmetic for representation sizes. A resource-limited evaluation is not a successful constant result.

## 5. Safety and resource policy

First-party implementation MUST use Safe Rust unless an explicitly owner-approved audited exception applies. Reuse canonical identities. Resource budgets MUST derive from configuration, capabilities, authorization or justified representation constraints. No arbitrary architectural ceilings. Define checked size calculations, allocation failure handling, cancellation, backpressure and deterministic behavior where applicable.

## 6. Integration and compatibility

Document producers, consumers, exact paths, allowed and forbidden dependencies, version negotiation and failure propagation. Isolate target-specific representations behind approved adapters. Review affected consumers before changing shared interfaces. Preserve unknown extensions safely or reject them explicitly. Do not silently weaken semantics to obtain compatibility.

## 7. Verification and acceptance

Use reference semantics and differential tests for arithmetic, conversions, branches, effects and failure cases. Include representation boundaries, malformed inputs, resource exhaustion and equivalence between constant and runtime evaluation where applicable.

Evidence MUST identify the reviewed commit, test configuration, expected and observed results and unresolved failures. Numerical tolerances require justification. Planned tests are not passing evidence. Unsupported features MUST NOT be represented as operational.

## 8. Implementation sequence and review

Resolve foundational identities, errors, types, configuration and interfaces before dependent algorithms and integration adapters, following the actual dependency graph. Approve file-level contracts before implementation. Record unresolved decisions and block affected work. Documentation-only assignments MUST NOT change source, manifests or workflows.

## 9. Repository baseline and authority reconciliation

Reviewed baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. Relevant excerpts of `AGENTS.md`, `src/classical/mod.rs`, `numeric/mod.rs`, `algorithms/mod.rs`, `values/mod.rs` and `zcir/mod.rs` establish the boundaries below. This is a proposed contribution standard, not an assertion that the child implementations compile. Inspect nested instructions and the actual child signatures before freezing a file contract.

The original responsibility in section 2 must be interpreted as implementing and adapting established semantics, not defining a competing language specification. Grammar owns syntax; semantic analysis owns source-level legality; ZUIR owns universal IR; ZCIR adapts canonical entities; concrete classical algorithms realize approved operations. The classical root and ZCIR root show different conceptual pipeline orderings. Treat these as responsibility diagrams, not proof of actual call order. Resolve the integration graph before changing either interface.

The retrieved `values/mod.rs` begins with a literal Markdown Rust fence. This is an apparent Rust syntax blocker; reproduce with the actual compiler before recording a confirmed build failure. Do not remove it in this documentation-only assignment. The numeric facade identifies `quantum::ir::classical::float` and `integer` as canonical numerical representations, while the values facade re-exports `BigInt`, `BigUint`, `BitVector`, `ClassicalValue`, `ClassicalValueError`, `ClassicalValueKind`, `ComplexValue` and `FiniteFloat` from `quantum::ir::classical::value`. These are documented paths, not verified type equivalences. Check actual definitions and re-exports; do not create replacement types to resolve an import error. Any relocation of shared numerical authority requires an approved compatibility decision.

## 10. Ownership and integration register

| Boundary | Required responsibility | Forbidden duplication |
|---|---|---|
| `classical::numeric::arithmetic` | Checked concrete arithmetic | Source promotion rules |
| `numeric::elementary` | Elementary functions and domain errors | Independent precision policy |
| `numeric::linear_algebra` | Matrix/vector algorithms using collections | Competing matrix storage |
| `numeric::statistics` | Defined estimators and sample validation | Benchmark protocol orchestration |
| `numeric::reproducibility` | Reduction and numerical reproducibility contracts | Physical scheduling |
| `algorithms::reduction` | Sequential folds and reductions | Implicit parallel reassociation |
| `algorithms::scan` | Lazy inclusive/exclusive prefix operations | Runtime dispatch |
| `algorithms::sorting` | Stable/unstable slice sorting adapters | Collection ownership |
| `algorithms::searching` | Sequential search contracts | Implicit sorting |
| `algorithms::partitioning` | Predicate partition and logical range planning | Physical worker placement |
| `values::{comparison,conversion,float,integer}` | Explicit adapters over canonical values | Second value enum or integer engine |
| `collections` | Storage, shape and collection invariants | Source type inference |
| `expressions` | Expression analysis and transformation adapters | Parsing or precedence rules |
| `control_flow` | Classical control-flow planning | Independent IR graph |
| `memory` | Classical memory contracts and adapters | Physical allocator authority |
| `concurrency` | Classical concurrency contracts | Competing runtime scheduler |
| `types` | Classical-facing type adapters | Semantic type system |
| `zcir` | Canonical ZUIR integration | Independent IDs, serialization or IR graph |
| `validation` | Classical validation aggregation | Replacing canonical verifiers |
| `lowering` | Target-independent lowering adapters | Machine instruction selection |

The numeric facade deliberately does not flatten child APIs. Operation-specific errors remain with their owning modules; do not reference a hypothetical `numerical_error.rs`. The algorithms facade exposes selected re-exports as well as named submodules. Preserve both public paths where established. The values facade documents canonical re-exports, not new representations. Child presence and callable signatures must be checked individually.

## 11. Operation contracts and numerical semantics

Every operation contract MUST state operand/result types, shape, signedness, width, conversion policy, evaluation order, exceptional values, error behavior, effects, resource cost and observable precision. A mathematical specification and a host-language implementation are different artifacts. Rust debug/release overflow differences MUST NOT determine Zamani semantics. For fixed-width integers, specify whether overflow is checked, wrapping, saturating or otherwise defined by the authoritative operation. Do not choose a policy merely because a host primitive is convenient. Arbitrary-width arithmetic still has finite allocation and work requirements.

Division must define zero-divisor behavior and signed quotient/remainder conventions. Test the minimum signed value divided by negative one for fixed-width signed arithmetic. Shift counts must be validated before shifting; specify negative counts and counts at or above width. Conversion must identify exact, lossy, rounded and rejected outcomes. Distinguish numerical equality, representation equality and total ordering. NaN, infinity, signed zero and subnormal behavior apply only where supported by the canonical representation; finite-only values must reject unsupported nonfinite inputs rather than invent their semantics. Specify rounding mode and intermediate precision where relevant. Fused operations, reassociation and flush-to-zero require semantic permission, not just faster execution.

For elementary functions, specify mathematical domain, range, singularities, error bound and behavior near boundaries. For matrix multiplication validate compatible dimensions and checked output size before allocation. Empty matrices, zero-length reductions and degenerate dimensions need explicit contracts. For statistics distinguish population and sample variance, missing values, weights and degrees of freedom; an undefined estimator must not return a fabricated zero. Numerical tolerances must be justified by conditioning, representation and algorithm; a fixed epsilon is not a universal correctness policy. Compare against independent reference calculations, not the same implementation through a different facade.

## 12. Algorithms, ordering and partition contracts

The documented sequential algorithms operate on caller-provided slices, iterators and values. Reduction must specify empty-input behavior and whether an identity is supplied. A fold with a nonassociative operation cannot be freely regrouped. Inclusive scan includes the current element; exclusive scan uses the preceding prefix and a defined initial state. Lazy scans must not consume an unbounded iterator eagerly; fallible scans must document whether iteration terminates after an error and what state remains observable.

Stable sorting preserves relative order of equivalent elements; unstable sorting need not. Comparators must satisfy the required ordering contract. Define behavior for unordered values and comparator failures; do not silently invent total ordering. Binary search requires a compatible sorted input; a duplicate match need not be the first unless promised. Predicate partition must preserve membership and multiplicity and document whether it preserves order. A balanced logical partition plan must cover the requested index domain without gaps or overlap, including empty inputs and more partitions than elements. Its logical partition count is not the number of threads. Use checked range arithmetic and lazy planning where feasible. Do not spawn workers from a sequential algorithm adapter.

Parallel or accelerator realizations require an explicit legality decision: associativity, commutativity where needed, purity/effects, ordering, floating-point reproducibility and failure semantics. A reduction tree may change floating-point results even when the mathematical operator is associative. If bitwise reproducibility is required, freeze the reduction order and numerical environment or reject the realization. If bounded numerical variation is allowed, record the bound and method. Runtime owns dispatch, cancellation and physical placement.

## 13. Values, expressions and control flow

Validate canonical types and conversion policy before evaluation. Never infer source-language promotion from the Rust `From`/`Into` ecosystem. Distinguish an unresolved symbolic expression from a concrete value; do not replace unknown values with zero. Preserve evaluation order and short-circuit effects. A branch whose condition is unresolved cannot be selected by guessing. Constant evaluation must preserve the same observable semantics as runtime evaluation, including exceptional behavior; its resource budget is separate from runtime budget. Budget exhaustion is an incomplete evaluation, not evidence that the source program is invalid or a successful constant result.

Loops and recursion require explicit work accounting and cancellation in evaluators. Do not promise termination of arbitrary programs. Preserve control-flow edges, dominance, operand availability, ownership and lifetime through transformations. External calls require declared ABI, effects, capability authorization and failure propagation. Compile-time evaluation must not execute unauthorized external effects. Canonical source locations and diagnostics must survive lowering; do not invent a second source map.

## 14. Collections, memory and concurrency

Collection contracts MUST specify shape, layout, indexing, bounds, borrowing, mutation and ownership. Distinguish logical shape from physical strides and contiguous storage. Validate shape products and byte counts with checked arithmetic before allocation; a zero dimension must follow the collection's documented empty-shape convention. Slices and views must retain lifetime and aliasing constraints. Reject invalid indices rather than silently clamp. Mutation must document whether failure leaves the input unchanged or a valid partial state. Do not claim atomicity for in-place operations without a rollback or commit mechanism.

Use canonical memory/resource interfaces; distinguish estimates, reservations, actual allocation and release. A successful estimate is not admission. Include temporary buffers, output, alignment and concurrent peak demand in estimates. Fallible allocation paths must propagate errors where supported; do not promise recovery from every process-level allocator abort. Shared mutable state requires explicit synchronization and ownership. Data-race freedom in Safe Rust does not prove freedom from deadlock, starvation or semantic races. Cancellation must not publish a partially initialized value as complete. A cancellation request is not proof that all workers stopped; release shared resources only after ownership permits it.

## 15. Resource and portability policy

Distinguish semantic requirements, representation bounds, invocation budgets, target capabilities and actual available resources. No arbitrary universal limits on widths, dimensions, collections, workers or operations. A `usize` bound is a representation limit on the current host, not a language limit. Portable encodings must use explicit widths and checked conversion; never serialize native memory layout as canonical data. Resource-consuming operations follow estimate, validate, reserve, execute, verify, commit/release. Work accounting includes iterator steps, numerical operations, temporary storage and callback costs where measurable. Missing budget does not mean infinite physical resources or authorization.

Support streaming, chunking, sparse representations and partitioning where semantics permit. Do not silently switch to a lossy representation to fit a budget. A target lacking required precision, ordering, memory or capabilities must return explicit infeasibility or an authorized equivalent. Hardware-independent meaning does not imply identical machine code or universal target support. Measure scalability under stated input sizes, representations and conditions; avoid claiming constant memory for algorithms that retain growing state.

## 16. ZCIR and cross-domain integration

ZCIR's documented public modules include `api`, `config`, `version`, `error`, `diagnostics`, `provenance`, `compatibility`, `capabilities`, `resources`, `ids`, `source_map`, `types`, `values`, `ir`, `builder`, `verify`, `analysis`, `passes`, `lowering` and `serialization`. These are adapter responsibilities, not permission to create parallel canonical systems. Canonical ZUIR must not depend on ZCIR for its shared infrastructure. Validate entity identity, type, effect and resource requirements at the boundary. Preserve required unknown extensions or reject unsupported semantics explicitly. Serialization must delegate to canonical owners; an adapter envelope must not redefine canonical identity.

Quantum/classical interoperability must preserve measurement-derived values, feedback dependencies and ownership of quantum resources. Classical computation cannot fabricate a measurement result or treat an opaque QPU state as host-addressable memory. HDL, AI, hybrid and distributed adapters must negotiate their actual capabilities and preserve numerical and effect contracts. Do not add domain-specific assumptions to generic numerical algorithms. Document exact producers, consumers, conversion failures and compatibility requirements before implementation.

## 17. Independent-file-first implementation and freeze

Use the actual dependency graph, not a mandatory artificial directory template. First inspect canonical numeric and collection interfaces, existing errors, configuration and resource contracts. Freeze independent conversion/comparison and algorithm contracts before dependent numerical or expression adapters. Implement and verify sequential reduction, scan, search, sort and partition independently where their dependencies permit. Establish numerical operation contracts before linear algebra and statistics; verify reproducibility policy before parallel realizations. Integrate control flow, memory, concurrency, lowering and ZCIR adapters only after their actual upstream interfaces are established. Register or change facades after child contracts and compatibility checks. Existing modules need not be rewritten merely to match this suggested order.

Each file specification MUST record exact path, authority, status, dependencies, public signatures derived from source, input/output invariants, errors, effects, allocation/work complexity, cancellation, determinism, portability, serialization applicability, integration consumers and objective tests. Identify unresolved dependencies as blockers, not placeholders. Freeze requires actual applicable formatting, compilation, tests, lint and integration evidence. No dummy results, ignored errors, fabricated benchmarks or weakening of tests to obtain a pass.

## 18. Mandatory verification scenarios

These are proposed acceptance cases, not executed tests. Apply only to supported operations and record justified nonapplicability.

| ID | Scenario | Required oracle |
|---|---|---|
| C01 | Fixed-width addition overflow | Declared overflow policy |
| C02 | Signed minimum divided by -1 | Defined result/error without host panic |
| C03 | Division by zero | Explicit semantic outcome |
| C04 | Invalid shift count | Defined rejection or specified behavior |
| C05 | Wide integer beyond host word | Exact reference or explicit resource failure |
| C06 | Lossy conversion | Explicit policy and precision evidence |
| C07 | Nonfinite input to finite-only type | Rejection |
| C08 | Signed zero and NaN where supported | Declared equality/order semantics |
| C09 | Elementary function domain boundary | Independent reference and error bound |
| C10 | Matrix shape mismatch | Rejection before output allocation |
| C11 | Shape product overflow | Checked failure |
| C12 | Empty reduction | Documented identity or absence/error |
| C13 | Nonassociative fold | Sequential reference order |
| C14 | Inclusive/exclusive scan | Prefix reference including empty input |
| C15 | Fallible lazy scan | Documented consumption and failure state |
| C16 | Stable sort with equal keys | Original relative order |
| C17 | Invalid comparator contract | Documented handling, no unsafe behavior |
| C18 | Binary search duplicates | Promised matching semantics |
| C19 | Predicate partition | Membership and multiplicity preserved |
| C20 | Logical partitions exceed elements | Coverage without overlap |
| C21 | Parallel floating-point reduction | Required reproducibility or error bound |
| C22 | Short-circuit effect | Unselected effect not executed |
| C23 | Constant evaluation budget exhausted | Incomplete, not fabricated value |
| C24 | Invalid view/index | Structured rejection |
| C25 | Allocation admission denied | No unauthorized allocation |
| C26 | Cancellation during mutation | Documented valid state and cleanup |
| C27 | Concurrent execution | Ownership and ordering invariants |
| C28 | Unsupported target precision | Explicit infeasibility |
| C29 | Canonical ID round trip through ZCIR | Identity preserved |
| C30 | Unknown required IR extension | Safe preservation or rejection |
| C31 | Quantum feedback dependency | No fabricated or premature value |
| C32 | Debug/release differential | Same specified observable semantics |
| C33 | Cross-platform serialization | Canonical encoding and checked decoding |
| C34 | Unauthorized external call | No external effect |

## 19. Evidence and acceptance record

Record commit, file path, contract version, canonical dependencies, supported operation families, reference implementation and independence rationale, input distributions, seeds, precision and rounding environment, resource configuration, expected and observed results, commands, toolchain, platform and unresolved failures. Distinguish static inspection, mathematical proof, executable tests and measurements. A facade compiling does not prove its algorithms correct. A benchmark improvement does not prove semantic equivalence. Report partial coverage and unverified interfaces explicitly.

Before acceptance, verify the actual `values/mod.rs` syntax, canonical numeric imports, ZCIR/ZUIR dependency direction and child registration. The baseline excerpts do not establish these checks have passed. The proposed operation policies must be reconciled with the authoritative grammar and semantic specifications, which were not retrieved in this revision. No source changes or executable tests are authorized by this document.

## 20. Final contribution rule

Classical computation is acceptable only when its specified semantics, numerical guarantees, resource behavior and integration contracts are supported by evidence. Preserve existing canonical authorities, Safe Rust and POCO-REAF. Do not introduce a second numerical or IR system, arbitrary universal ceilings, implicit approximation or hidden execution effects. Unresolved architectural conflicts block the affected implementation until reviewed and approved.
