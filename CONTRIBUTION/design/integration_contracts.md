# Zamani — Integration Contracts

## 1. Document identification

| Property | Value |
|---|---|
| Document | Integration Contracts |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/design/integration_contracts.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/design/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define observable behavior across component and subsystem boundaries.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve owner instructions, root and nested AGENTS.md, approved decisions, component specifications, file contracts and compatibility obligations in their established hierarchy. Follow governance conflict resolution. This specification does not authorize implementation or repository changes.

---

## 5. Boundary record

Identify producer, consumer, owning layer, exact interface and version, transport or invocation mechanism, trust boundary and capability requirements.

---

## 6. Data contract

Define canonical identities, types, units, encoding, validation, provenance, ownership and lifetime. Specify lossless conversions or explicitly documented loss; reject unsupported semantics rather than silently dropping them.

---

## 7. Execution contract

Define ordering, concurrency, cancellation, deadlines, resource accounting, backpressure and error propagation. Specify retry eligibility, idempotency and atomicity where relevant; distinguish partial results from success.

---

## 8. Compatibility

Specify version negotiation, extension handling, migration and behavior for unknown capabilities. Keep provider-specific translation in adapters; avoid leaking target-specific types into universal layers.

---

## 9. Verification

Test both sides with valid, malformed, incompatible, cancelled and resource-exhausted inputs. Verify identity preservation and observable semantics. Record integration evidence against exact revisions.

## 10. Integration and evidence

Record the pinned repository revision, applicable instructions, affected contracts, review decisions and verification results. Preserve POCO-REAF, Safe Rust and configurable or negotiated resource budgets. Report unavailable evidence explicitly.

## 11. Prohibited practices

- Inventing repository state or claiming unexecuted verification.
- Introducing arbitrary architectural ceilings or unauthorized source changes.
- Treating planned capabilities as implemented or bypassing approved boundaries.

## 12. Acceptance and maintenance

The responsible reviewer MUST confirm every applicable requirement above against the relevant contract and evidence. Record failures and blockers before dependent work. Maintain this specification through authorized amendments and assess affected consumers whenever it changes.

---

## 13. Integration authority and admission

An integration is a dependency between independently owned responsibilities, not permission to merge them. Before designing a boundary, the contributor MUST identify the exact repository revision, governing instructions, approved designs, existing public signatures and both endpoint owners. Inspect actual definitions and callers; a module declaration or design aspiration does not establish working behavior. Record missing evidence as a blocker. Resolve conflicts through governance before implementation.

Each boundary MUST have one authoritative contract owner and identified producer and consumer reviewers. Ownership of the contract does not transfer ownership of either endpoint's state. A change affecting multiple owners requires coordinated review. A documentation-only assignment MUST NOT introduce source, manifest or workflow changes.

Classify each boundary as in-process call, asynchronous service, persistent artifact, external protocol, hardware adapter or distributed exchange. A boundary may combine these mechanisms, but each mechanism needs its own failure and lifetime rules. Do not introduce network transport for an ordinary local call without an approved architectural reason.

## 14. Mandatory contract register

The following fields form a human-review record, not a prescribed serialization format. Every field MUST be resolved or explicitly marked inapplicable with justification.

| Field | Required evidence |
|---|---|
| Identity | Stable contract name, owner, revision and status |
| Endpoints | Exact producer and consumer paths, public symbols and supported configurations |
| Authority | Governing design and decision references |
| Dependency | Direction, required features and forbidden imports |
| Inputs | Types, units, identity scope, validity and ownership |
| Outputs | Guarantees, provenance, completeness and validity |
| Execution | Ordering, concurrency, effects, cancellation and completion |
| Failure | Typed errors, retry rules, cleanup and recovery |
| Resources | Accounting authority, reservations, budgets and release |
| Security | Trust boundaries, authorization and sensitive data handling |
| Compatibility | API, schema, semantic and capability negotiation |
| Verification | Test locations, fixtures, assertions and evidence |
| Change control | Affected consumers, migration and approval |

A contract is not implementation-ready if an endpoint cannot determine what it must do on every reachable outcome. References to other contracts MUST identify the relevant revision and responsibility rather than merely naming a directory.

## 15. Canonical ownership and dependency direction

Previously inspected repository evidence at commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee` illustrates the intended boundaries below. These are architectural observations, not proof of executable integration.

| Boundary | Producer responsibility | Consumer obligation |
|---|---|---|
| `frontend::ast::node` to semantic analysis | Canonical source representation and identity | Interpret source without redefining AST identities |
| `frontend` to compiler | Source and semantic service contracts | Coordinate stages without duplicating semantic analysis |
| `quantum::ir` to routing | Canonical quantum meaning | Map logical resources without redefining meaning |
| Routing to scheduling | Mapping and applicable constraints | Establish ordering and timing against capabilities |
| Hardware to resilience | Observations and execution outcomes | Diagnose and orchestrate recovery without owning hardware execution |
| Danga to compiler (proposed) | Lifecycle request and artifact requirements | Use versioned compiler interfaces; no reverse dependency on Danga |

The actual `src/quantum/ir/mod.rs` re-exports `QubitId` from `quantum::qubit`; consumers MUST NOT create a competing identity merely to avoid an import. A compatibility path does not create a second owner. The actual `src/frontend/mod.rs` exposes canonical `Program` and semantic service types. Preserve their identity through integration. Danga's master design is a proposal and its workspace membership must be independently verified before using package-specific commands.

## 16. Data and semantic contract

Specify the exact accepted type and representation for each input and output. Identify units, coordinate systems, index bases, identity namespaces, ownership and lifetime. Distinguish missing, unknown, unsupported, denied and invalid values; they are not interchangeable. Define whether the producer may retain references, whether mutation is allowed and who owns cleanup. A borrowed reference MUST NOT outlive its owner; an owned transfer MUST state whether the sender retains any valid handle.

Validation MUST occur at the authoritative trust boundary. Consumers may rely on validated types only while their invariants remain intact. An external decoder MUST NOT manufacture a validated object by bypassing its constructor. Define checked conversions and overflow behavior. Never silently truncate identifiers, quantities, precision or required extensions.

For transformations, specify the preserved semantic relation: exact equality, observational equivalence, declared approximation or another approved domain-specific relation. Approximation MUST carry a defined metric, tolerance authority and evidence; no generic numerical tolerance may substitute for a domain contract. A consumer that cannot preserve required meaning MUST return an explicit unsupported or incompatible outcome.

## 17. Invocation and lifecycle protocol

For every callable interface, document signatures, preconditions, postconditions, permitted effects and completion criteria. For stateful interactions, enumerate states, transition triggers, legal callers and terminal outcomes. An illustrative lifecycle is request, validation, authorization, reservation, execution, verification, commit and release. It is not a mandatory universal state machine: pure functions need no effect authorization or transaction phase.

Define the commit point precisely. Before commit, failure MUST leave the authoritative state unchanged or provide documented compensation. After commit, cancellation cannot truthfully report that no effect occurred. If commit status is uncertain, expose uncertainty and reconciliation rather than inventing success or retrying blindly. A result is successful only after the applicable postconditions hold.

For streaming contracts, specify ordering scope, framing, end-of-stream, partial records, acknowledgement and backpressure. Define whether consumers can resume and which cursor or checkpoint identifies the exact continuation. A truncated stream MUST NOT be treated as complete merely because transport closed normally.

## 18. Failure and recovery obligations

| Condition | Producer guarantee | Consumer obligation |
|---|---|---|
| Invalid input | Reject before unauthorized effects | Correct input; do not retry unchanged |
| Unsupported capability | Identify unmet requirement | Select an approved alternative or stop |
| Resource exhaustion | Report resource and committed effects | Replan within policy; never bypass accounting |
| Cancellation | Report completion and cleanup state | Respect terminal outcome and reconcile uncertain effects |
| Transient failure | Preserve retry eligibility information | Retry only within authorized budget and idempotency rules |
| Invariant violation | Fail closed at affected boundary | Escalate; do not normalize into success |
| Partial output | Label completeness and provenance | Consume only when partial semantics are explicitly supported |

Errors MUST preserve meaningful causes across adapters while redacting secrets. A consumer MUST NOT translate every failure into a generic retry. Retry policy belongs to its designated owner and MUST have explicit termination conditions. For effectful operations, specify idempotency key scope, retention and conflict behavior; repeated keys with different payloads MUST NOT silently reuse unrelated results. Exactly-once effects MUST NOT be promised without a protocol and failure model that establish them.

## 19. Resource and concurrency contract

Define resource units, accounting scope, reservation owner and release behavior. Operational budgets MUST be supplied by configuration, policy, negotiated capability or available resources, not arbitrary universal ceilings. Representation bounds and protocol bounds MUST be distinguished from operational limits. An absent optional budget is not permission for unbounded allocation.

The producer MUST declare whether it borrows or consumes a reservation. Consumers MUST NOT double-count or spend the same reservation concurrently. Where hierarchical budgets apply, specify how child reservations are derived and reconciled. Account for queued work, intermediate allocations, serialization buffers, retries and retained outputs as applicable. Reject arithmetic overflow and infeasible reservations before effects where possible.

Declare thread-safety requirements, ordering guarantees, synchronization ownership and permitted concurrent operations. Do not hold a lock across an external callback or await point unless the design explicitly establishes safety and progress. Define cancellation propagation to child work, cleanup ownership and race behavior between cancellation and completion. Backpressure MUST prevent uncontrolled queue growth; policy determines whether to wait, reject, spill or otherwise adapt.

## 20. Trust, effects and sovereignty

Rust visibility is not runtime authorization. Each effectful boundary MUST identify the principal, capability, scope and policy authority before performing the effect. An adapter MUST NOT expand permissions merely because its provider credentials allow more. Validate external responses, paths, lengths, identifiers and declared capabilities. Treat provider claims as untrusted until verified under the relevant contract.

Keep secrets out of ordinary diagnostics, cache keys, fixtures and provenance records. Specify data retention, deletion and locality where applicable. Local execution MUST NOT acquire mandatory remote dependencies without approved justification consistent with governing sovereignty requirements. Offline behavior must distinguish unavailable remote information from verified local information. Safe Rust is mandatory under the root policy; it does not prove authorization, semantic correctness or resource safety.

## 21. Versioning and capability negotiation

Separate package version, public API version, wire schema version, semantic version and provider protocol version where applicable. The contract MUST state which combinations are supported and how incompatibility is detected before effects. Capability negotiation MUST evaluate required semantics as well as available resources. Unknown required capabilities fail explicitly; unknown optional extensions may be preserved or ignored only under documented rules.

A compatibility adapter MUST identify the source and destination contracts, conversion rules, loss conditions and verification evidence. Never use a version number alone as proof of semantic equivalence. Preserve canonical identities across aliases and migrations. A deprecated path MUST have an approved migration and compatibility assessment before removal. Future domains MUST be admitted through extensible capability and semantic contracts rather than hardcoded vendor lists in universal layers.

## 22. Independent-file-first integration sequence

1. Inspect both endpoints and identify authoritative foundational contracts.
2. Resolve identities, errors, units, capability declarations and resource semantics.
3. Approve interface signatures and dependency direction before implementing consumers.
4. Implement prerequisite files according to the actual dependency graph.
5. Verify each endpoint against its local contract before composing them.
6. Add the narrowest approved adapter or composition boundary.
7. Register modules and exports only where authorized and required.
8. Execute boundary tests under supported configurations and record exact results.
9. Review compatibility and effects before declaring integration complete.

A feedback loop in runtime behavior does not justify a circular crate dependency. Use approved orchestration or dependency inversion where necessary. Test doubles may verify isolated behavior but MUST NOT be reported as proof that a real provider or downstream component works. Do not introduce temporary production stubs to make integration appear complete.

## 23. Verification and acceptance matrix

| Test class | Required assertion |
|---|---|
| Valid exchange | Output meets declared semantics and provenance |
| Invalid exchange | Typed rejection without unauthorized effects |
| Identity | Canonical identity survives boundary and aliases |
| Compatibility | Supported versions interoperate; unsupported versions fail explicitly |
| Resource | Exhaustion and overflow are handled without hidden limits or leaks |
| Concurrency | Declared ordering and ownership survive interleavings |
| Cancellation | Child work and reservations reach documented terminal states |
| Recovery | Retry, duplicate delivery and uncertain commit follow protocol |
| Security | Unauthorized effects and malformed external data are rejected |
| Portability | Capability differences produce correct adaptation or explicit rejection |

Each applicable row MUST map to named tests or other objective evidence. Pure contracts may justify inapplicable rows. Test both producer and consumer, including external-crate visibility where relevant. Verify feature and target combinations using actual manifest declarations; commands such as `cargo check`, `cargo test` and `cargo doc` are candidate checks, not evidence of execution. Mathematical transformations require domain-specific equivalence evidence. Record command, revision, configuration, exit status and artifact or log reference. Unavailable checks remain pending.

## 24. Review and change control

Reject a contract when it duplicates canonical ownership, omits failure outcomes, leaks provider types into universal layers, hides resource ceilings, assumes unsupported capabilities, or requires consumers to guess behavior. Reject a claim of completion based solely on documentation or mock execution.

Before changing a contract, identify direct and transitive consumers, persistent artifacts, supported features and external protocols. Classify the change as compatible, conditionally compatible or breaking with evidence. Specify migration ordering, coexistence, rollback feasibility and data integrity. Obtain required approvals before changing endpoints. If rollback cannot undo an external effect, document reconciliation instead. Update contract records and affected tests together under the authorized scope.

## 25. Final integration declaration

An integration is design-ready only when both endpoint obligations, semantic relation, dependency direction, failure model, resource policy, security boundary, compatibility and verification criteria are resolved and reviewed. It is implementation-complete only when the actual endpoints satisfy those obligations with recorded evidence. Neither status establishes production readiness of the entire ecosystem. Preserve POCO-REAF by expressing meaning independently of incidental hardware and adapting only within verified capabilities. Report every unresolved decision and unexecuted check honestly.
