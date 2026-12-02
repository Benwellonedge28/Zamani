# Zamani — Semantic Analysis

## 1. Document identification

| Property | Value |
|---|---|
| Document | Semantic Analysis |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/components/compiler/semantic_analysis.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/components/compiler/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Establish meaning and legality before executable lowering.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve root and nested AGENTS.md, owner authorization, approved decisions and component contracts before work. Report conflicts and unresolved interfaces. This document does not authorize source changes.

---

## 5. Resolution

Define scope, symbol identity, imports, overload resolution and ambiguity diagnostics. Resolve names before dependent type decisions.

---

## 6. Typing

Specify inference constraints, conversions, generic substitution, ownership, lifetimes, effects and capability obligations as applicable.

---

## 7. Recovery

Represent unresolved or erroneous semantic states explicitly. Do not lower them as valid executable programs.

---

## 8. Verification

Test shadowing, unresolved symbols, incompatible types, invalid resource use and deterministic diagnostics; verify semantic-model contracts before ZUIR lowering.

## 9. Integration and evidence

Record the pinned revision, applicable file contracts, producer and consumer interfaces, dependency order and verification outcomes. Preserve Safe Rust, POCO-REAF and configurable or negotiated resource budgets. Report unavailable evidence.

## 10. Prohibited practices

Do not invent repository interfaces, conceal unsupported behavior, bypass verification or introduce arbitrary architectural ceilings. Do not treat planned functionality as implemented.

## 11. Acceptance and maintenance

Review each requirement against approved component designs and map it to inspection, tests or proof. Record unresolved decisions before implementation. Update through the governance amendment process when contracts change.

---

## 12. Canonical authority and admission

The following register records the architectural ownership observed at repository commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. It is not an assertion that every child module compiles or implements its documented contract.

| Authority | Responsibility | Prohibited duplication |
|---|---|---|
| `grammar/specification/semantic-model.md` | Normative source meaning | Implementation-defined language changes |
| `src/frontend/ast/node/` | Source structure and node identity | Semantic facts embedded as competing AST authority |
| `src/frontend/semantic/mod.rs` | Composition and public boundary | Analysis algorithms in the facade |
| `src/frontend/semantic/api.rs` | Service and result validity contract | Alternative result lifecycle |
| `semantic/config.rs`, `context.rs`, `session.rs` | Declared options, immutable services, invocation state respectively | Hidden global policy or mutable shared invocation state |
| `semantic/pipeline.rs` | Analysis ordering and orchestration | Duplicate resolution or typing engines |
| `semantic/model/` | Semantic program representation | Alternative canonical IR |
| `semantic/symbols/`, `types/`, `effects/`, `capabilities/`, `resources/`, `contracts/` | Shared semantic infrastructure | Domain-local competing foundations |
| `semantic/domains/` | Domain-specific validation and extensions | Physical realization |
| `semantic/validation/`, `diagnostics/`, `traversal/`, `incremental/` | Their designated analysis services | Unapproved cross-layer authority |
| `src/zuir/` | Universal IR | Source-language redefinition |

Paths abbreviated as `semantic/` in this register are relative to `src/frontend/`. Child ownership is based on the inspected facade and API declarations; existence, signatures and behavior of individual children require separate inspection. The legacy `src/semantic.rs` is identified by the facade as transitional. Do not remove or redirect its consumers without an approved migration contract.

Before changing a semantic file, retrieve applicable nested instructions, the relevant normative rules, the complete owning file, its dependencies and consumers at a pinned revision. Record unresolved conflicts. The repository manager refused full retrieval of `grammar/specification/semantics.md` because of its text-size limit; obtain it in supported ranges before freezing affected rules. The semantic-model document contains conversational preamble and trailing commentary; these are not normative rules and require editorial review rather than interpretation as implementation evidence.

## 13. Mandatory file-level contract

Each source file MUST have an approved specification identifying its exact path, owner, purpose, exclusions, imports, public and private types, signatures, preconditions, postconditions, invariants, error cases, resource accounting, cancellation, concurrency, security, versioning, integration and verification. Use actual repository signatures; this handbook does not create replacement Rust interfaces.

| File family | Required specific contract |
|---|---|
| Symbols | Identity scope, declaration order, visibility, namespaces, lookup and ambiguity |
| Types | Canonical representation, constraints, substitution, equality, conversions and unresolved states |
| Effects | Composition, propagation, observation and permitted discharge |
| Capabilities | Requirement identity, compatibility and explicit unsupported outcomes |
| Resources | Units, symbolic expressions, ownership, cardinality and constraint validity |
| Contracts | Assumptions, obligations, proof status and authorized deferred checks |
| Model | Fact ownership, source mapping, completeness and publication invariants |
| Pipeline | Pass prerequisites, produced facts, invalidation, failure and admission gates |
| Incremental | Dependency tracking, cache identity, invalidation and equivalence oracle |

Every file MUST declare which facts it reads, creates, refines or invalidates. Two passes MUST NOT publish conflicting authoritative facts without an explicit reconciliation rule. Consumers MUST distinguish absent, unresolved, invalid, unsupported and established facts. A missing implementation is not a successful analysis.

## 14. Analysis lifecycle and publication

The inspected `SemanticStatus` defines `Complete`, `Incomplete`, `Aborted` and `Failed`. These are completion outcomes, not a four-value type system or proof of validity. Preserve the existing API rather than inventing an additional status enum.

| Outcome | Admission to executable lowering |
|---|---|
| Complete with finalized valid model and no error diagnostics | Eligible, subject to all required checks and downstream admission |
| Complete with errors, missing model or invalid model | Reject |
| Incomplete | Reject; retain only explicitly marked partial facts |
| Aborted | Reject; cancellation is not success |
| Failed | Reject; preserve infrastructure or integration cause |

`SemanticDiagnostic::is_error` must faithfully classify error diagnostics. `SemanticModelState::establishes_completion` and `establishes_validity` must derive their answers from checked model invariants, not caller optimism. `SemanticResult` must enforce the public validity contract even when a partial model appears locally valid. The API source contains tests for noncomplete outcomes and a complete result without a model; test presence is not a passing test result.

Admission requires a structurally valid canonical AST, known language/extension versions, explicit configuration and a consistent source snapshot. A diagnostic-only mode may accept recovered syntax under an explicit contract but MUST NOT certify it. The pipeline must identify mandatory checks for its invocation purpose; a reduced IDE pass must not become a full compiler certification by relabeling its status. Publication must be atomic with respect to validity: no downstream consumer may observe a partially finalized model as verified.

## 15. Resolution and typing

Symbol resolution MUST define lexical scopes, declaration visibility, module boundaries, imports, shadowing, overload candidates and namespace separation according to approved language rules. Never select an ambiguous candidate by hash iteration order or filesystem enumeration. Preserve canonical symbol identity independently of source spelling and AST node identity. Diagnose duplicate declarations and unresolved references at their relevant source locations. Handle import cycles according to the normative language rule, not an assumed universal prohibition.

Type checking and inference MUST distinguish source type expressions from resolved semantic types. Document constraint generation, solver inputs, substitution, occurs checks where applicable, recursive-type rules, generic bounds, conversion ranking and ambiguity behavior. Do not invent implicit conversions or numeric coercions. Preserve source-level symbolic dimensions and resource quantities until evaluation is justified. Inference must report unsatisfied constraints, ambiguity or incomplete work without substituting a convenient default type.

Constant evaluation MUST follow language arithmetic, overflow, rounding and effect rules. Host integer width or host floating-point behavior must not silently define target-independent semantics. Evaluation of user-controlled expressions must be budgeted and must not grant filesystem, network, device or process access. Where a value is not statically known, preserve the approved symbolic or deferred representation rather than fabricate a constant.

Ownership and lifetime analysis MUST track applicable moves, aliases, borrows, initialization and release obligations. Quantum-specific restrictions, including non-cloning where required by the language model, must be checked through the shared semantic foundations and approved domain rules. Do not treat an AST copy as permission to copy a quantum state. Domain validation must not allocate physical qubits or consult calibration to decide source validity.

## 16. Effects, capabilities, resources and contracts

A requirement states what must hold; a capability describes supported behavior; a constraint restricts permissible realization; a preference ranks permissible choices; a hint guides implementation without changing meaning. Preserve these categories independently. A preference cannot waive a requirement, and a hint cannot authorize a side effect.

Effects must describe observable behavior, including applicable mutation, I/O, measurement, nondeterminism, allocation and communication. Define propagation through calls, control flow and domain boundaries. Unknown effects must not be treated as pure. Effect inference and validation must respect explicit contracts and preserve observations that later optimization is obliged to retain.

Resources must use canonical identities, explicit units and checked arithmetic. Preserve symbolic cardinality and constraints when static evaluation is unavailable. Separate semantic contradictions from target infeasibility and operational budget exhaustion. A valid requirement for a large computation is not invalid merely because the current host lacks resources. Actual target capability negotiation, allocation, routing, scheduling and runtime admission belong downstream.

Contract verification must distinguish proven, disproven, unresolved and explicitly deferred obligations using the owning model's actual vocabulary. A deferred obligation is permitted only when the normative language contract allows it and a named downstream consumer enforces it. Preserve assumptions and proof dependencies. A solver timeout or unsupported theory must never be reported as proof. Runtime checks must not be invented as a fallback for obligations required to be statically established.

## 17. Domain integration and lowering boundary

Domain validators MUST reuse the canonical symbol, type, effect, resource, capability and diagnostic contracts. Register extensions explicitly, with stable identity, compatible versions, dependencies, supported constructs and failure behavior. Resolve conflicting registrations deterministically. Unknown required semantic extensions must block certification unless an approved opaque-preservation contract establishes that all required semantics remain verifiable.

Classical, quantum, HDL, AI, hybrid and distributed constructs may require specialized rules, but their presence in a module declaration or grammar does not establish implementation readiness. Preserve quantum semantic obligations for `quantum::ir`; do not introduce a second quantum IR in the semantic model. The native semantic layer must not import vendor SDKs, physical scheduling or backend implementation types merely to classify source constructs.

The ZUIR handoff MUST identify the validated model, semantic and language versions, extension snapshot, required capabilities, effects, resources, contracts and source provenance. Lowering must account for every required fact or report a structured unsupported conversion. A verified source model does not prove that generated IR is valid: the IR owner must perform its own verification. Document actual producer and consumer interfaces before implementation; do not infer a lowering signature from architectural diagrams.

## 18. Operational safeguards and incremental analysis

Budgets belong to explicit configuration and invocation accounting. Distinguish limits on work, memory, recursion, solver steps, diagnostics, graph size and elapsed time from semantic restrictions. Define units, admission, charging, release and exhaustion behavior. Use checked arithmetic and fallible allocation where supported; do not promise recovery from every allocator or process failure. Avoid unbounded recursion on untrusted input and justify traversal complexity. Exhaustion must preserve an incomplete or failed outcome, never truncate obligations and certify the remainder.

Cancellation must be cooperative, observed at documented safe boundaries and reflected in the final status. Cancellation requests do not establish that work has stopped. Shared services and extension snapshots must be immutable or explicitly synchronized; invocation state must be isolated. Parallel work must merge facts and diagnostics deterministically where required. Do not introduce implicit workers or global mutable registries.

Incremental analysis must identify cache inputs including source identity/content, language edition, semantic configuration, extension versions and dependency facts. Invalidate affected transitive consumers when a declaration, import, type, effect, contract or policy changes. A cached partial result cannot be reused as a completed result. Compare incremental outcomes with a clean full analysis under equivalent inputs; document identity remapping and diagnostic ordering. Persistent caches must use versioned formats, integrity validation and bounded decoding. No source text or secrets may be sent to external services without authorization.

## 19. Diagnostics and provenance

Use the canonical structured diagnostics and source mapping. Distinguish source errors from unavailable capabilities, exhausted budgets, cancellation and internal failures. Preserve causal information, stable diagnostic identifiers, severity, primary and related spans where supported. Sort diagnostics by documented stable keys, not worker completion order. Recovery may propagate tainted facts to reduce cascades, but cannot erase an originating error. Diagnostic limits must preserve a summary of omitted diagnostics and prevent a false success outcome. Redact sensitive source or configuration details in external reports; no mandatory telemetry.

## 20. Independent-file-first sequencing and migration

Derive a dependency DAG from actual imports and public contracts. Begin with independent identities, primitive facts, error vocabulary and source mappings; then configuration and accounting, foundational symbol/type/effect/resource contracts, models and validation primitives. Implement dependent resolution, inference and domain checks only after their prerequisites are verified. Integrate pipeline and public service after their consumed contracts are established. Finish with incremental integration, lowering consumers and cross-component tests. This is a dependency-driven recommendation, not a claim that the current repository follows this exact order.

Freeze each file only after its own contract and integration evidence are accepted. Reopen a frozen file only through documented defect or change governance. Legacy migration requires a consumer inventory, semantic parity fixtures, explicit compatibility adapters, verified cutover and rollback strategy. Do not silently remove the legacy analyzer or claim parity from module registration. Documentation-only work must not modify source, manifests, generated artifacts or CI.

## 21. Mandatory verification scenarios

The following scenarios define required evidence; they are not executed test results. Select actual fixtures and expected results from the normative language rules before implementation.

| ID | Scenario | Acceptance oracle |
|---|---|---|
| SA01 | Valid structurally checked input | All mandatory passes complete and model validity established |
| SA02 | Recovered malformed AST | No executable certification |
| SA03 | Complete analysis with source error | Validity gate rejects |
| SA04 | Complete status without model | Validity gate rejects |
| SA05 | Incomplete result with locally valid model | Validity gate rejects |
| SA06 | Cancellation during dependent pass | Aborted outcome; no partial publication |
| SA07 | Infrastructure failure | Failed outcome distinct from source error |
| SA08 | Nested scope and shadowing | Binding matches normative scope rule |
| SA09 | Ambiguous import or overload | Deterministic ambiguity diagnostic |
| SA10 | Unresolved symbol | No fabricated binding or type |
| SA11 | Incompatible type constraints | Structured rejection |
| SA12 | Generic substitution | Preserves bounds and canonical type identity |
| SA13 | Constant arithmetic boundary | Normative arithmetic or explicit failure |
| SA14 | Ownership or lifetime violation | Required obligation rejected |
| SA15 | Quantum resource misuse | Domain rule enforced without physical allocation |
| SA16 | Unknown effect | Not certified pure |
| SA17 | Symbolic large resource requirement | Preserved independently of host capacity |
| SA18 | Conflicting extension registration | Explicit deterministic rejection |
| SA19 | Unproven mandatory contract | No proof or validity fabrication |
| SA20 | Budget exhaustion | Explicit noncomplete outcome |
| SA21 | Parallel versus serial analysis | Equivalent facts and required diagnostic order |
| SA22 | Incremental edit to dependency | Equivalent to clean analysis after invalidation |
| SA23 | Unsupported required lowering fact | Explicit conversion failure; no silent omission |
| SA24 | Legacy/native migration fixture | Approved semantic equivalence or documented intentional difference |
| SA25 | Untrusted deep or cyclic input | Bounded work and structured outcome under configured policy |
| SA26 | Diagnostic truncation | Error presence and incomplete evidence remain visible |

## 22. Acceptance, evidence and maintenance

Before approval, provide a pinned source revision, applicable instruction inventory, normative rule mapping, actual file contracts, dependency DAG, consumer inventory, verification commands and observed outcomes, resource test conditions, compatibility assessment and unresolved risks. Record whether each scenario passed, failed, was not run or is inapplicable with justification. Do not claim successful compilation from source inspection. The inspected API declares version 1 independently of language, AST, semantic-model and artifact versions; do not conflate these versions.

Reject changes that bypass mandatory checks, publish incomplete models, silently change source meaning, duplicate canonical authorities, impose arbitrary hardware ceilings, conceal unsupported behavior, or depend on unapproved target-specific semantics. Require explicit governance review for changes to language meaning, public interfaces, validity gates and migration policy. Final approval remains with the authorized repository governance process.

End of expanded contribution standard — `CONTRIBUTION/components/compiler/semantic_analysis.md`.
