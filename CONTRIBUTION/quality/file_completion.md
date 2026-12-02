# Zamani — Individual File Completion

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/quality/file_completion.md` |
| Authority | Root `AGENTS.md` and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All current and future file categories and contributors |

Normative terms inherit the constitution. This specification defines acceptance, not permission to write, submit, merge or release. POCO-REAF is an architectural objective, not evidence of universal target support.

## 2. Purpose and ownership

A file is complete only for an identified revision, approved contract and applicable operating conditions. Existence, line count, compilation, generated content and agent confidence are insufficient. This document owns file-level acceptance; `design_readiness.md` owns design assessment, `implementation_readiness.md` owns prerequisites, and `component_completion.md` owns component-wide acceptance. `../agents/file_by_file_execution.md` owns preparation and sequencing; verification and testing own methods; governance owns authorization. Component owners retain semantic authority. No competing IR, resource manager, error registry or evidence schema is created.

Documentation, grammar, configuration, generated artifacts, fixtures and tests require category-specific acceptance. Source-code requirements that genuinely do not apply MUST be justified, not silently omitted. A documentation draft is not executable implementation.

## 3. Repository reconciliation

Fresh inspection of root AGENTS.md at the identified revision retrieved sections 16, 77 and 78. Section 16 establishes 27 mandatory file-contract elements; section 77 requires responsibility alignment, implementation, correct interfaces, invariants, errors, resources, security, tests, documentation, integration and applicable passing verification (eleven conditions when implementation and responsibility are counted separately). Section 78 adds component-wide obligations. The preceding quality and agent drafts were inspected in the 198-entry cumulative archive; their presence does not establish remote adoption. This document preserves all constitutional conditions, including explicit unverified status when checks have not been performed.

## 4. Acceptance subject and procedure

Identify repository, base revision, exact path, candidate content identity, file category, effective instructions and approved contract revision. Record relevant dependency and consumer identities, feature predicates, target conditions and generation inputs. A local digest identifies bytes but is not a remote Git commit or proof of authenticity.

The assessor MUST establish scope, enumerate applicable obligations, map each to evidence, inspect the candidate and relevant interfaces, perform authorized checks, reconcile failures, and record a disposition. Review the actual candidate rather than an earlier version. For deleted or moved files, assess authorized removal, replacement and affected consumers instead of treating absence as implementation. Preserve unrelated changes and distinguish pre-existing defects from introduced defects; either may block a claim if it violates an applicable condition.

## 5. Mandatory contract traceability

Each applicable element below MUST map to a concrete implementation location or evidence record. A missing architectural decision blocks acceptance; it cannot be resolved by an undocumented guess.

| Contract element | Required assessment |
|---|---|
| Exact repository path | Match authorized inventory and actual candidate |
| Component ownership | Confirm canonical owner and dependency direction |
| File purpose | Demonstrate intended behavior |
| Scope of responsibility | Match all required obligations |
| Explicit non-responsibilities | Reject duplicated or misplaced behavior |
| Required imports | Resolve actual imports and configuration predicates |
| Allowed dependencies | Verify direct and relevant resolved dependencies |
| Forbidden dependencies | Inspect prohibited edges including indirect exposure where applicable |
| Public types | Compare visibility, identity and semantics |
| Private implementation structures | Verify invariants and encapsulation |
| Trait contracts | Verify obligations, associated types and behavioral guarantees |
| Function signatures | Compare parameters, returns, lifetimes and effects |
| Input requirements | Validate boundary and malformed inputs |
| Output guarantees | Verify values, ordering and failure behavior |
| Preconditions | Establish enforcement or documented caller obligations |
| Postconditions | Verify success and failure state transitions |
| Invariants | Check construction, mutation and restoration |
| Error conditions | Verify typed failures and propagation |
| Resource consumption | Account for allocation, work and external resources |
| Concurrency behavior | Verify ownership, synchronization and ordering |
| Cancellation behavior | Verify interruption and cleanup semantics |
| Security considerations | Verify trust boundaries and applicable controls |
| Serialization requirements | Verify schema, validation and compatibility |
| Compatibility requirements | Compare affected public and persisted contracts |
| Integration requirements | Verify registration and consumer interfaces |
| Testing requirements | Map tests to obligations and actual outcomes |
| Acceptance criteria | Evaluate measurable conditions against evidence |

## 6. Implementation and semantic correctness

Inspect all relevant branches, feature-gated paths, default implementations and error paths. Required functionality MUST NOT be replaced by placeholders, unconditional success, fabricated values, empty adapters, ignored errors or panic-based substitutes. A deliberately unsupported operation MUST return its specified explicit outcome; it is not a substitute for a required capability. Generated code MUST be traceable to authoritative inputs and verified under its generation contract.

For mathematical or quantum operations, establish applicable domains, units, precision, representation and invariants. Use independent reference cases or justified proofs where required; self-comparison against the same implementation is not independent evidence. For grammar and IR, verify semantic preservation, validation and canonical ownership; do not introduce parallel authoritative representations. For hardware and distributed paths, distinguish simulated behavior from physical or multi-node execution. No file-level assessment may infer unsupported target capabilities.

## 7. Interfaces and integration

Verify imports, visibility, module declarations, exports, feature conditions, type identities, trait implementations and dependency direction against the actual composition root. Inspect affected consumers and adapters, including unchanged files when their contracts are affected. Verify public compatibility, serialization and migration obligations where applicable. An isolated test harness may establish local behavior but does not establish integration with the real module graph.

A foundational file may be accepted as a verified local candidate before a planned consumer exists only if its approved contract permits staged integration. Record the missing consumer, required future check and dependency edge. Do not claim unconditional file completion while a required integration obligation remains unverified. Necessary corrections remain permissible with authorization, justification, review and compatibility assessment; foundational stability does not freeze defects.

## 8. Failure, resource and concurrency behavior

Validate malformed, empty, boundary and adversarial inputs according to the contract. Preserve error causes without exposing secrets; distinguish unsupported capability, invalid input, resource exhaustion, cancellation and internal failure where the contract requires. Verify rollback or explicitly documented partial effects. Silent truncation, ignored failures and unconditional success are prohibited.

Resource behavior MUST derive from approved policy, actual capabilities and invocation context. Verify checked arithmetic, allocation failure handling where supported, bounded work under configured budgets, cleanup and backpressure. Representation bounds and mathematical constraints require justification; operational budgets MUST NOT become arbitrary architectural ceilings. Do not claim that absence of a fixed limit means infinite resources. Verify concurrency ownership, ordering, deadlock avoidance and cancellation at documented safe boundaries. Test relevant races, interruption and repeated cleanup; do not assume Safe Rust alone establishes logical concurrency correctness.

## 9. Security and compatibility

Apply Safe Rust and existing crate restrictions. Do not introduce unsafe code or external dependencies without applicable authorization; do not weaken `forbid` policies or use wrappers to bypass them. Inspect trust boundaries, validation, access control, sensitive diagnostics, secret handling and external effects. Hidden telemetry and remote control are prohibited. Review dependency and generated-code exposure as applicable. Security claims MUST identify scope and evidence; a scanner pass is not proof of absolute security.

Check public signatures and behavioral contracts, persisted formats, version negotiation and unknown-extension handling against applicable compatibility policies. Reject unsupported semantics explicitly. Verify migrations where required, including failure recovery. Breaking changes require justification and authorization; do not silently remove capabilities. Record the exact affected versions and configurations rather than claiming perpetual compatibility.

## 10. Documentation and category-specific acceptance

Source documentation MUST describe actual behavior, preconditions, errors, resources, concurrency, security and examples where required. Examples MUST agree with the candidate interface. Design documents MUST distinguish planned, experimental, implemented and unsupported capabilities and resolve blocking decisions before implementation. Grammar files require rule ownership, ambiguity and AST mapping evidence; configuration requires schema, precedence, defaults and invalid-value handling; generated files require source identity and reproducibility evidence; fixtures require provenance, expected results and safe handling; tests require meaningful assertions and appropriate failure sensitivity. For each category, document why any source-specific obligation is not applicable. Do not create executable alternatives during documentation-only assignments.

## 11. Verification and evidence admission

Derive the verification matrix from the approved contract, effective instructions, actual manifest, toolchain and applicable CI configuration. Use relevant formatting, compilation, lint, unit, integration, property, regression, mathematical, security, resource and compatibility checks. Record commands, environment, features, targets, input identities, exit status and retained evidence. Test discovery and compilation are not test execution. A test passing without meaningful assertions does not satisfy a behavioral obligation. Required negative tests MUST demonstrate rejection or correct failure behavior.

Use canonical outcomes: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. Map native tool statuses without losing meaning. Required failed, missing, cancelled or inconclusive checks block completion; not applicable requires justification. Preserve failed attempts and explain corrections; a passing retry alone does not establish root-cause resolution. An advisory result remains visible. Revalidate evidence after candidate, dependency, configuration, toolchain or contract changes according to impact. Never weaken checks to obtain acceptance.

## 12. Disposition, handoff and integration

Record each obligation, applicability, evidence reference, outcome, assessor and unresolved issue. Suggested procedural dispositions are draft, implemented but unverified, locally verified integration candidate, blocked, and complete within stated scope. These are reporting labels, not a new canonical runtime state type. Only the final disposition permits a file-completion claim, and only when all applicable constitutional conditions are satisfied. An approved exception cannot override the constitution or transform missing evidence into a pass.

Handoff MUST identify candidate identity, approved contract, dependency conditions, actual checks, unexecuted checks, known defects, outstanding integration and next authorized action. Component acceptance consumes file records but independently verifies registration, composition and system behavior. Git commit, PR, merge and release status remain separate. Report local archive identity separately from remote repository state. If evidence is stale or unavailable, downgrade the claim and identify the necessary revalidation. Technical debt MUST be explicit; critical correctness or security defects cannot be hidden under that label.

## 13. Measurable acceptance criteria

1. Candidate path and content identity are recorded and match inspected bytes.
2. Effective instruction and approved contract revisions are identified.
3. All 27 contract elements have evidence or justified non-applicability.
4. Responsibility and non-responsibility match canonical ownership.
5. Required functionality is present without substitute placeholders.
6. Public types and signatures match approved contracts.
7. Private structures preserve encapsulation and invariants.
8. Required imports resolve under applicable configurations.
9. Forbidden dependency edges are absent or explicitly blocked from acceptance.
10. Input validation covers specified boundaries.
11. Output guarantees and postconditions have supporting evidence.
12. Invariants are verified across construction and mutation.
13. Error paths preserve specified semantics and causes.
14. Resource behavior follows approved policy without arbitrary ceilings.
15. Concurrency and cancellation obligations are verified where applicable.
16. Security controls and Safe Rust restrictions are preserved.
17. Serialization and compatibility obligations are assessed.
18. Required module registration and consumer integration are verified.
19. Documentation matches actual behavior.
20. Generated artifacts have applicable provenance and reproducibility evidence.
21. Relevant tests contain meaningful assertions and negative cases.
22. Required verification results identify exact candidate and conditions.
23. Unexecuted, skipped and inconclusive checks remain explicit.
24. Required failures prevent completion claims.
25. Evidence invalidation is applied after material changes.
26. Outstanding integration is identified without claiming unconditional completion.
27. Handoff separates local artifacts, remote state and authorization.
28. Completion disposition satisfies every applicable constitutional condition.

## 14. Verification scenarios

| Scenario | Expected disposition or evidence |
|---|---|
| File exists but contains required placeholder | Blocked |
| Candidate compiles but required tests were not run | Implemented but unverified |
| Signature differs from approved contract | Blocked pending authorized reconciliation |
| Public type duplicates canonical IR identity | Blocked |
| Invalid input silently returns success | Blocked |
| Resource policy replaced by arbitrary global cap | Blocked |
| Configured invocation budget exhausted | Verify specified failure and cleanup |
| Cancellation occurs during partial mutation | Verify rollback or documented partial effect |
| Safe Rust code exhibits logical race | Blocked until resolved and verified |
| Unauthorized unsafe dependency introduced | Blocked; report authorization and security issue |
| Diagnostic contains secret | Blocked; contain disclosure |
| Generated file differs from authoritative generation | Blocked pending reconciliation |
| Mathematical test compares implementation to itself | Independent evidence still required |
| Feature-specific path never exercised | Required coverage remains unverified |
| Consumer module not yet implemented | Local candidate only if staged contract permits |
| Module registration missing | Integration obligation blocked |
| Persisted format changes without migration | Blocked where compatibility requires migration |
| Test passes after assertions removed | Reject evidence and investigate weakening |
| CI cancelled | Cancelled, not passed |
| Dependency changes after verification | Reassess impacted evidence |
| Documentation-only file accepted | Draft or document acceptance, not executable completion |
| All applicable conditions verified for exact candidate | Complete within recorded scope; no automatic component certification |

## 15. Limitations and adoption

This is a proposed procedural specification. Fresh remote inspection was limited to AGENTS.md sections 16, 77 and 78; preceding archive excerpts were inspected for ownership consistency. No exhaustive repository audit, source implementation, executable conformance tests, compilation, security scan or independent review was performed. The disposition labels and obligation mapping procedure are proposed decisions requiring approval. Archive integrity checks establish preservation of bytes, not semantic correctness or remote adoption. No fixed resource ceiling, storage provider or new canonical schema is imposed. Future enforcement mechanisms require separately authorized design and implementation. The next quality specification owns component completion.
