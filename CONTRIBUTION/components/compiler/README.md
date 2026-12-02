# Zamani — Compiler Engineering

## 1. Document identification

| Property | Value |
|---|---|
| Document | Compiler Engineering |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/components/compiler/README.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/components/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define compiler-stage ownership and the conditions for valid transitions.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve root and nested AGENTS.md, owner authorization, approved decisions and component contracts before work. Report conflicts and unresolved interfaces. This document does not authorize source changes.

---

## 5. Pipeline

Source → lexer → parser → AST → structural validation → semantic model → ZUIR → verification → domain matching → domain IR → optimization → target IR → backend → artifact. Actual ordering MUST follow approved contracts.

---

## 6. Stage boundaries

Each stage MUST declare input validity, output invariants, diagnostics, provenance and resource consumption. Recovery artifacts MUST NOT be accepted as verified programs.

---

## 7. Navigation

Grammar, lexer, parser, AST, semantic analysis, ZUIR, optimization, backend and artifact generation have separate procedures in this directory.

---

## 8. Verification

Require positive and negative stage tests, end-to-end semantic checks and explicit unsupported-target results.

## 9. Integration and evidence

Record the pinned revision, applicable file contracts, producer and consumer interfaces, dependency order and verification outcomes. Preserve Safe Rust, POCO-REAF and configurable or negotiated resource budgets. Report unavailable evidence.

## 10. Prohibited practices

Do not invent repository interfaces, conceal unsupported behavior, bypass verification or introduce arbitrary architectural ceilings. Do not treat planned functionality as implemented.

## 11. Acceptance and maintenance

Review each requirement against approved component designs and map it to inspection, tests or proof. Record unresolved decisions before implementation. Update through the governance amendment process when contracts change.

---

## 12. Architectural authority register

The following register records the inspected composition boundaries at commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. It is not an assertion that every child module builds or every planned capability exists.

| Authority | Owns | MUST NOT own |
|---|---|---|
| `src/frontend/mod.rs` | Native frontend composition | Target realization or runtime execution |
| `src/frontend/ast/node/` | Native source structure and identity | Physical device identities or backend instructions |
| `crate::frontend::semantic` | Source meaning and validity | Target-specific code generation |
| `src/zuir/mod.rs` | Universal IR composition | Competing source semantics or physical scheduling |
| `src/compiler/mod.rs` | Compilation coordination and planning | Duplicate frontend, IR, hardware or runtime implementation |
| `src/backend/mod.rs` | Target-specific artifact integration | Redefinition of source meaning or deployment policy |
| `crate::zur` | Runtime coordination, as declared by the crate root | Compiler semantic authority |
| `crate::zhal` | Common physical hardware integration | Source-language semantics |
| Domain authorities | Specialized representations and computation | Unapproved replacement of universal semantics |

The compiler root references `crate::runtime` in its documentation; the inspected crate root declares `crate::zur`. Treat this as an unresolved documentation/interface reconciliation item, not permission to create a runtime alias. Inspect actual declarations and consumers before proposing a correction. The backend root explicitly describes transitional legacy exports and unresolved architecture misdispatch and misleading LLVM artifact contracts. These are recorded risks, not independently reproduced defects. No source changes are authorized by this handbook revision.

## 13. Stage admission and publication contracts

Each stage MUST have a named producer, consumer, accepted input state, output state, verification authority, failure classification, resource owner and compatibility contract. The following table defines minimum review obligations; it does not prescribe new Rust types.

| Transition | Admission | Publication gate |
|---|---|---|
| Source to tokens | Authorized source and encoding; admitted input size | Valid spans, explicit lexical diagnostics, progress |
| Tokens to AST | Canonical token contract and dialect | Structural validity or explicitly marked recovery state |
| AST to semantic model | Valid structure or authorized diagnostic recovery | Resolved required names, types, effects and capabilities |
| Semantic model to ZUIR | Validated meaning and lowering support | Verified IR with provenance and preserved required semantics |
| ZUIR to domain IR | Explicit domain selection and supported extensions | Domain verifier accepts required invariants |
| IR to optimized IR | Declared pass prerequisites and resource budget | Required equivalence and post-pass verification |
| IR to target plan | Target capabilities and explicit policy | Feasibility evidence and permitted realization |
| Plan to artifact | Verified plan, ABI and toolchain compatibility | Artifact format and integrity validation |
| Artifact to runtime | Verified artifact and authorized execution | Runtime admission; no implied execution success |

An error-recovery AST or semantic model MAY be used for diagnostics, but MUST NOT cross a verified artifact boundary as valid input. A stage MUST NOT infer success from the existence of output bytes. Failed transformations MUST preserve the previous valid state or explicitly invalidate the staged result. A consumer MUST reject an incompatible producer contract rather than silently repair semantics.

## 14. File-level compiler contract

Before implementation, each file specification MUST identify its exact path, owning subsystem, purpose, non-responsibilities, allowed and forbidden dependencies, canonical types, public signatures, private state, preconditions, postconditions, invariants, error mapping, resource units, cancellation boundaries, concurrency model, determinism, security, serialization and compatibility requirements. Include integration imports and exports, test vectors, and acceptance evidence. Mark unresolved decisions as blockers. A facade MUST compose existing implementations rather than implement algorithms merely to expose them. Do not require a file to import a later dependent file; order work using the actual dependency graph.

## 15. Semantic preservation and capability negotiation

A lowering or optimization MUST state which observable properties it preserves: values, effects, ordering, resource ownership, termination assumptions, precision, measurement semantics and externally visible interactions as applicable. Approximation MUST be authorized by the semantic contract, with an explicit error measure and acceptance rule. An unavailable target feature is not a reason to erase an operation or change its meaning. Distinguish unsupported semantics, unavailable capability, policy denial, resource exhaustion and internal verification failure. Target selection MUST consume capability evidence rather than infer support from provider names. Where a portable artifact requires translation, interpretation or recompilation, record that requirement and the compatible realization contract. POCO-REAF does not certify execution on arbitrary hardware.

## 16. Pass orchestration and verification

Pass specifications MUST declare required analyses, invalidated analyses, mutation scope, dependency order, termination argument or bounded work policy, and verifier obligations. Recompute or invalidate stale analysis after changes. A pass MUST NOT retain invalid references across mutation. Deterministic modes MUST define stable traversal and tie-breaking; parallel scheduling MUST NOT change required observable results. Pass failures and cancellation MUST prevent publication of unverified IR. Iterative optimization MUST respect configured budgets and report incomplete optimization separately from invalid computation. A valid but unoptimized result MAY be accepted only under the caller's declared policy and verified output contract.

## 17. Resources, concurrency and cancellation

Separate semantic cardinality, representation capacity, target capability and invocation budgets. No arbitrary architectural maxima for source size, functions, operations, qubits, passes or targets. Use checked arithmetic and fallible reservation where supported; do not promise recovery from every allocator or process failure. Account for temporary IR copies, analysis caches, generated output, concurrent tasks and external tool processes. Bound queues through policy and apply backpressure. Cancellation requests are not termination acknowledgments; stop or reconcile child work before releasing leases or publishing terminal state. Preserve valid checkpoints only when their schema and input identity match the resumed compilation. Pure fixed-size operations need not introduce cancellation infrastructure solely for uniformity.

## 18. Diagnostics, provenance and external effects

Preserve source spans through lowering where meaningful; generated operations MUST have documented origin or an explicit synthetic provenance classification. Diagnostics MUST distinguish primary failures from cleanup failures and use owning-layer error codes. Do not expose secrets, private source contents or environment values in logs by default. External tool invocation MUST use authorized executable identity, arguments, environment, working directory and resource policy. Do not construct shell commands from untrusted source text. Network discovery, package resolution, file publication and execution require their own authorization. Danga orchestrates lifecycle work through versioned compiler interfaces; the compiler MUST NOT depend on Danga's application orchestration or duplicate its package resolver. Danga's inspected master design is proposed, not proof of an integrated Cargo crate.

## 19. Navigation and implementation order

| Handbook document | Review focus |
|---|---|
| `grammar.md` | Syntax authority and reproducible generation |
| `lexer.md` | Token contracts and source spans |
| `parser.md` | Recognition, recovery and AST construction |
| `ast.md` | Domain-neutral syntax and canonical identities |
| `semantic_analysis.md` | Meaning, resolution, types, effects and capabilities |
| `zuir.md` | Universal representation and verification |
| `optimization.md` | Verified transformations and analysis validity |
| `backend.md` | Target feasibility, ABI and compatibility |
| `artifact_generation.md` | Validation, provenance and transactional publication |

These are handbook paths, not a proposed source directory tree. Establish foundational identities, errors, configuration, capabilities and interface contracts before dependent models, algorithms, orchestration, adapters, serialization and facades. Adjust the order to the actual dependency graph. Do not create empty source files or competing implementations to satisfy a checklist. Preserve existing public interfaces until authorized migration and consumer verification are complete.

## 20. Verification matrix

| Case | Required evidence |
|---|---|
| C01 Valid source | Verified stage outputs and end-to-end semantic oracle |
| C02 Malformed token or syntax | Structured diagnostic and no valid artifact |
| C03 Recovery AST | Diagnostic use permitted; executable publication rejected |
| C04 Invalid type or effect | Semantic rejection before valid lowering |
| C05 Malformed IR | Owning verifier rejects before target realization |
| C06 Unknown required extension | Explicit unsupported result; no silent discard |
| C07 Unsupported target | Capability failure with no semantic substitution |
| C08 Optimization | Equivalence evidence and post-pass verification |
| C09 Stale analysis | Invalidation or recomputation verified |
| C10 Resource denial | Typed failure and no invalid publication |
| C11 Cancellation | Child work reconciled; leases released; no false success |
| C12 Deterministic build | Equivalent declared inputs yield required equivalent output |
| C13 ABI mismatch | Explicit rejection before execution |
| C14 External tool failure | Preserved failure classification and staged output discarded |
| C15 Artifact corruption | Integrity or format verification rejects |
| C16 Legacy adapter | Existing authorized contract preserved or migration approved |
| C17 Privacy | Secret fixtures absent from public diagnostics |
| C18 Cross-domain lowering | Required semantics preserved across verified boundary |

Each applicable case MUST identify fixture, expected result, actual result, command or proof, toolchain, feature set, target and commit. Nonapplicability requires justification. A green aggregate CI status does not prove a non-blocking check passed. Tests that were not executed MUST be recorded as not executed. Source inspection is not executable conformance evidence.

## 21. Acceptance, rejection and maintenance

Reject any contribution that duplicates canonical semantics, bypasses a verifier, conceals unsupported functionality, fabricates artifacts, weakens safety checks, introduces unapproved unsafe code, silently changes public contracts or imposes arbitrary architectural ceilings. Require approved design, exact file contracts, dependency reconciliation, meaningful tests, resource and security review, and evidence of integration with actual consumers before declaring production readiness. Record legacy discrepancies and unresolved interfaces with owning authority and remediation criteria. Review this handbook against the pinned repository and again against the intended merge revision. Update through the governance amendment process; no source, dependency, CI or GitHub changes are authorized by this document alone.

**Evidence status:** The compiler, frontend, ZUIR and backend composition files and relevant AGENTS sections were inspected at the stated commit. Child implementations, complete nested instructions, full dependency graph, actual compiler builds and executable verification remain unverified in this revision. This is a proposed contribution standard, not a certification of compiler readiness.
