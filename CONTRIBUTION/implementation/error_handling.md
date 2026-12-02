# Zamani — Error Handling

## 1. Document identification

| Property | Value |
|---|---|
| Document | Error Handling |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/error_handling.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Make failures explicit and actionable.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Classify validation, unsupported capability, resource exhaustion, cancellation, dependency and internal invariant failures.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Return typed errors at recoverable boundaries; preserve causal context without leaking secrets. Define retryability, partial-result validity and state after failure. Translate errors at layer boundaries without losing meaning.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not fabricate success, swallow errors or panic on ordinary invalid input.

## 9. Verification and acceptance

Inject each documented failure and verify error classification, cleanup and diagnostic redaction.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Normative refinement and authority

Sections 11 onward refine the preceding requirements without replacing the repository constitution. The governing baseline for the repository examples is commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. Examples establish observed contracts, not proof of successful compilation. Applicable nested instructions and approved component contracts MUST be reconciled before implementation. No new universal error type, wire format or error-code registry is authorized by this document.

## 12. Ownership and dependency direction

Each component MUST identify the authoritative owner of its failure vocabulary, result types and diagnostic representation. Foundational error modules MUST NOT import higher-level consumers merely to describe their failures. Context MAY carry validated primitive representations or independent identity types when the approved dependency graph permits them. Consumers MUST NOT redefine canonical errors to avoid importing their owner.

| Observed contract | Ownership implication |
|---|---|
| `src/quantum/ir/core/errors.rs` | Tier-0 IR error vocabulary; `IrResult<T>` is `Result<T, IrError>`; machine consumers classify by `IrErrorKind` and `IrErrorCode`, not message text. |
| `crates/danga/docs/specifications/core/error/kind.md` | Proposed namespaced classification with unknown codes representable; constructor failure must not recursively construct an invalid code. |
| `crates/danga/docs/specifications/core/error/result.md` | Proposed `DangaResult<T>` and contextual propagation; exposed source chains require security review. |

Danga examples are design proposals. Do not infer that their planned Rust files exist or that their identifiers are repository-wide requirements. The IR error owner does not own qubit identity, routing, scheduling or recovery policy.

## 13. Failure classification and outcome contracts

Every fallible interface MUST document the following distinctions where applicable. The table describes semantic categories, not mandatory enum variants or literal codes.

| Category | Required interpretation | Default handling obligation |
|---|---|---|
| Invalid input | Caller data violates a documented precondition | Reject without publishing invalid state; identify the violated rule safely. |
| Unsupported | Required semantics or capability unavailable | Report missing capability; never silently substitute weaker semantics. |
| Representation overflow | Value cannot be represented by the chosen type | Checked failure; never wrap, saturate or truncate unless explicitly part of semantics. |
| Resource denial | Admission or execution budget exhausted | Report resource, phase and known consumption; release reservations. |
| Cancellation | Authorized request to stop | Preserve cancellation classification and describe committed effects. |
| Deadline | Applicable time budget expired | Distinguish deadline from cancellation and transport failure. |
| Conflict | State/version/identity precondition no longer holds | Revalidate before any retry. |
| Integrity violation | Data or proof fails required validation | Reject or quarantine under owning policy. |
| External failure | Dependency, transport, provider or device failure | Preserve safe cause and uncertainty about effects. |
| Internal invariant | Implementation violated its own contract | Stop affected operation; do not classify as caller error without evidence. |

A warning is not a failed result, and a diagnostic severity is not a retry policy. Absence, unknown, unsupported, denied, incomplete and failed MUST remain distinguishable when they affect consumer decisions. An empty collection is successful only when it is a valid complete answer under the contract. A partial result MUST declare completeness, validity scope and unresolved obligations; it MUST NOT be promoted to a verified result.

## 14. Mandatory per-interface failure register

For each fallible method, record its exact path and signature, error owner, triggering predicate, classification, diagnostic fields, caller obligations, effects before failure, state after failure, cleanup owner, retry eligibility, cancellation boundary and verification case. Include allocation and decoding failures where recoverable. For an infallible interface explain why all admitted inputs satisfy its invariants. A constructor that validates external input MUST expose failure rather than create an invalid value.

A human-readable register MAY use the following columns: requirement ID; interface; trigger; result classification; state guarantee; cleanup; retry; test; evidence. This is not an approved serialization schema. Every row MUST have a concrete triggering condition and observable acceptance predicate. Unresolved rows block design readiness for the affected interface.

## 15. Propagation and translation

Use typed `Result` contracts at recoverable boundaries. The `?` operator is appropriate only when the conversion preserves required semantics. Review `From` implementations for loss of classification, cancellation, causal information and effect certainty. An adapter MUST document a mapping for every known source classification and a conservative treatment of unknown classifications. Unknown provider failures MUST NOT become success or automatically retryable failures.

The original cause SHOULD remain available within the authorized diagnostic boundary. Public errors MUST expose only reviewed information. Preserve the originating stage, relevant safe identifiers and context order without requiring foundational modules to import downstream types. Avoid repeated wrapping that creates unbounded context growth. The caller's diagnostic budget MUST govern retained context; if detail is omitted, indicate omission without changing the primary classification.

At a CLI or protocol boundary, translate the component result into the approved exit/status contract. Do not invent numeric exit codes in individual components. At a compiler boundary preserve source diagnostics and distinguish a failed analysis from an analysis that produced warnings. At a provider boundary distinguish a rejected submission from an accepted submission whose final status is unknown.

## 16. State, effects and recovery

Each operation MUST declare whether it is pure, transactional, compensatable or externally irreversible. Validate preconditions before effects where possible. Specify the commit point and the state visible to observers on every failure path. Rollback claims require evidence; external effects may not be reversible. If cleanup also fails, preserve the primary failure and report cleanup failure separately, including any residual resource ownership.

Retry policy belongs to the authorized orchestration layer, not an error constructor. Retry only when the contract permits it and the remaining deadline, resource budget and effect certainty allow it. An unknown submission outcome requires reconciliation or a verified idempotency mechanism before repeating effects. Never retry malformed input unchanged. Do not assume that a quantum measurement or hardware execution can be undone or replayed identically. Recovery MUST preserve semantic guarantees or explicitly report degraded/incomplete outcomes under an approved policy.

## 17. Resource exhaustion and cancellation

No arbitrary global error-count, message-size, retry-count or context-depth ceiling may be introduced as a language restriction. Operational policies MAY impose explicit, configurable budgets for diagnostics, memory, time and work. Representation bounds and protocol constraints MUST be documented separately. Use checked accounting, including cumulative work across retries and nested calls. Report policy denial distinctly from physical allocation failure when distinguishable. Do not claim all allocator failures are recoverable in Rust; document allocator and process-abort behavior for the supported environment.

Cancellation MUST be observed at documented safe boundaries, including long-running loops and blocking adapter operations where supported. A cancellation request is not proof that work stopped. The result MUST distinguish cancellation before commit, cancellation after committed effects, and uncertain external completion. Release owned reservations and handles or report outstanding cleanup. Do not hide cancellation behind generic I/O errors.

## 18. Panic and invariant policy

Ordinary malformed input, unsupported capabilities, missing records and expected resource denials MUST NOT use `panic!`, `unwrap`, `expect`, `todo!` or `unimplemented!` as substitutes for error handling. Tests MAY use assertions and unwraps where failure is the intended test outcome. Production invariant assertions require a documented justification, proof or verification strategy and containment policy. Debug assertions MUST NOT be the sole enforcement of externally reachable invariants. Do not assume `catch_unwind` catches aborts, repairs state or provides a security boundary. No unsafe code may be introduced to bypass error handling.

## 19. Diagnostics, privacy and security

Machine-readable classifications MUST remain independent of localized messages. Diagnostic formatting MUST NOT rely on pointer addresses, unstable map iteration or secret-bearing debug output. Validate and sanitize external diagnostic text before rendering or logging; prevent control-character injection. Credentials, tokens, private source content and personal data MUST NOT be exposed without authorization. Review Display, Debug, source chains, structured logging, serialization and crash reports independently. Redaction MUST preserve actionable safe context and the primary classification. No mandatory telemetry or network transmission is introduced by an error path.

## 20. Concurrency and distributed failures

Document synchronization ownership, worker failure propagation, join behavior and publication rules. A failed worker MUST NOT be silently discarded when its result is required. Concurrent diagnostic ordering MUST use a documented deterministic key where reproducibility is required; arrival order is not necessarily reproducible. Cancellation and completion races MUST have defined outcomes. Distributed failures MUST distinguish local observation from confirmed remote state. A timeout alone does not prove remote nonexecution. Recovery MUST respect authority, resource leases and idempotency contracts. Do not hold locks across unbounded external operations unless an approved contract explicitly requires and verifies that behavior.

## 21. Compatibility and persistent errors

Stable public error codes and classifications are compatibility surfaces. Changes require consumer analysis, versioning and migration when necessary. Do not persist Rust enum discriminants, memory layout or localized messages as canonical identity unless an approved explicit encoding defines them. Unknown codes MUST remain safely reportable where the schema supports extensions; unknown required semantics MUST fail closed. Adding variants to a public exhaustive enum may break consumers; assess this before change. No new wire schema is defined here.

## 22. Implementation sequence and integration

1. Inspect the actual component error owner and existing consumers.
2. Resolve classification, representation and dependency contracts before dependent algorithms.
3. Specify constructors, validation and safe formatting; test invalid construction without recursive error generation.
4. Implement and verify foundational error types before adapters and orchestration.
5. Define each consumer's failure register and state guarantees.
6. Integrate explicit boundary mappings, cancellation and cleanup.
7. Register canonical exports without duplicate definitions.
8. Verify consumer behavior and compatibility against the pinned baseline.

The sequence MUST follow the actual dependency graph. Necessary corrections to foundations require reviewed compatibility assessment, not a prohibition on fixing defects.

## 23. Verification matrix

| Test | Acceptance predicate |
|---|---|
| Invalid input | Typed documented failure; no invalid state published. |
| Unknown external code | Safe conservative classification; original safe code retained where permitted. |
| Overflow | Checked failure or explicitly specified arithmetic semantics. |
| Resource denial | Correct category and accounting; reservations released or reported. |
| Cancellation before commit | No committed effects unless contract explicitly states otherwise. |
| Cancellation after commit | Committed effects accurately reported; no false rollback claim. |
| Timeout with unknown remote state | No blind duplicate submission. |
| Cleanup failure | Primary cause preserved; residual cleanup obligation reported. |
| Secret-bearing external error | No secret in public Display, Debug, logs or serialized output. |
| Parallel worker failure | Required result cannot be reported complete. |
| Compatibility round trip | Stable classification and required context preserved. |
| Invalid error-code construction | No recursion, panic or invalid constructed value. |

Tests MUST include negative cases, boundary values, fault injection and consumer integration where applicable. Record exact commands, toolchain, features, target, commit and actual outcomes. A test that was not run is not a passing test. A structural source inspection is not evidence of runtime recovery correctness.

## 24. Acceptance and maintenance

Reject implementation if ordinary failures panic, errors are swallowed, unsupported operations fabricate success, classification is inferred from message strings, cleanup obligations are hidden, retries are unbounded by policy, or public diagnostics expose secrets. Reject competing error owners and forbidden reverse dependencies. Document any blocked verification and its effect on readiness. Completion requires reviewed failure registers, verified boundary mappings, tests and compatibility evidence. Production readiness additionally requires the owning component's approved operational and security gates.

This standard is documentation only. It neither authorizes source changes nor asserts that the observed error implementations satisfy every requirement. Reconcile against the current repository before final handbook approval.
