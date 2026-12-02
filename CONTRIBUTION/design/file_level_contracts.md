# Zamani — File-Level Contracts

## 1. Document identification

| Property | Value |
|---|---|
| Document | File-Level Contracts |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/design/file_level_contracts.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/design/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define the complete contract required before implementing a nontrivial source file.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve owner instructions, root and nested AGENTS.md, approved decisions, component specifications, file contracts and compatibility obligations in their established hierarchy. Follow governance conflict resolution. This specification does not authorize implementation or repository changes.

---

## 5. Identity and responsibility

Specify exact path, owner, purpose, scope, non-responsibilities, module registration and intended visibility. List required imports, allowed and forbidden dependencies with reasons.

---

## 6. API specification

Give exact public types, fields or constructors, trait bounds, function signatures, ownership and lifetimes, and private structures necessary to implement behavior. Define input validity, outputs, preconditions, postconditions and invariants.

---

## 7. Operational behavior

Specify algorithms, error variants and propagation, resource units and accounting, configurable limits, concurrency, cancellation, security, serialization and compatibility. Mark genuinely inapplicable items with justification.

---

## 8. Integration

Identify each consumer and producer, required exports, conversion rules, identity preservation and failure behavior. Define integration tests and dependency order before writing the file.

---

## 9. Acceptance

Map each contract requirement to a test, proof, inspection or measurement. Reject unresolved signatures, dummy results, unspecified failure paths and invented dependencies. Record approved contract revision and necessary amendments.

## 10. Integration and evidence

Record the pinned repository revision, applicable instructions, affected contracts, review decisions and verification results. Preserve POCO-REAF, Safe Rust and configurable or negotiated resource budgets. Report unavailable evidence explicitly.

## 11. Prohibited practices

- Inventing repository state or claiming unexecuted verification.
- Introducing arbitrary architectural ceilings or unauthorized source changes.
- Treating planned capabilities as implemented or bypassing approved boundaries.

## 12. Acceptance and maintenance

The responsible reviewer MUST confirm every applicable requirement above against the relevant contract and evidence. Record failures and blockers before dependent work. Maintain this specification through authorized amendments and assess affected consumers whenever it changes.

---

## 13. Authority and evidence baseline

Root `AGENTS.md` sections 15 and 16 require dependency-ordered implementation and an approved contract before nontrivial source implementation. Section 17 requires comprehensive design documentation. These obligations apply equally to human and automated contributors. The reference repository revision is `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`; the previously inspected `src/frontend/ast/node/node_id.rs` illustrates a private representation, checked construction and explicit allocator state. This example is evidence of a design pattern, not proof of successful compilation. Inspect the current revision and applicable nested instructions before approving any actual file contract.

## 14. Contract identity and admission

Each contract MUST identify the exact source path, owning component, parent specification and revision, applicable instructions, requirement identifiers, intended consumers, implementation status and approval evidence. A proposed path MUST be distinguished from an existing path. A renamed path requires a migration assessment. The contract MUST identify whether it creates, extends, replaces or integrates a file. Approval of a design does not itself authorize a source change.

A contract MUST state one primary responsibility and explicitly exclude neighboring responsibilities. For every exclusion, identify the responsible owner where one exists. If no owner exists and the exclusion is necessary to complete behavior, resolve ownership before implementation. Do not silently introduce a second authority.

## 15. Mandatory contract register

| Contract field | Required content | Rejection condition |
|---|---|---|
| Identity | Exact path, module, owner and revision | Ambiguous destination |
| Scope | Responsibility, non-responsibilities and consumers | Overlapping authority |
| Imports | Exact canonical paths and feature conditions | Invented or unresolved imports |
| Dependencies | Allowed and forbidden edges with rationale | Cycle or unauthorized dependency |
| Types | Representation, constructors, visibility and invariants | Invalid states admitted without validation |
| Interfaces | Complete signatures, bounds, lifetimes and effects | Implementer must invent an API |
| Algorithms | Steps, termination, correctness and complexity | Unspecified behavior |
| Errors | Conditions, typed outcomes, propagation and recovery | Silent failure |
| Resources | Units, accounting, limits, allocation and release | Arbitrary ceiling or unbounded consumption |
| Concurrency | Ownership, synchronization, ordering and progress | Undefined races or deadlock behavior |
| Cancellation | Observation points, cleanup and result semantics | Partial success falsely reported |
| Security | Trust boundary, validation and authorization | Uncontrolled external effect |
| Persistence | Encoding, version, validation and migration | Unspecified persistent representation |
| Integration | Producers, consumers, exports and compatibility | Unresolved boundary |
| Verification | Requirement-to-evidence mapping | Unmeasurable acceptance |

An inapplicable field MUST carry a reason. For example, a pure identity value may have no cancellation points; a streaming decoder cannot omit cancellation merely because the API has not been designed.

## 16. Signature and representation closure

Specify every externally callable function and trait method, including receiver, parameter and return types, generic bounds, lifetimes, async behavior, ownership transfer, mutation and visibility. Include required trait implementations and their semantic obligations. Specify whether equality, ordering, hashing and serialization share the same identity semantics. Document representation constraints separately from invocation policy. A fixed-width integer representation does not establish an architectural maximum for all future implementations.

Private structures MUST be described to the extent necessary to establish invariants, ownership and resource behavior. Do not prescribe incidental implementation details that have no effect on correctness or integration. Where alternative representations are permitted, define the observable equivalence conditions and performance requirements. Do not leave externally observable behavior to implementer preference.

## 17. Dependency closure and independent-first sequence

Construct a directed graph whose edge A -> B means A requires B. Record the reason, imported symbols, feature predicates and whether the edge is a compile-time, runtime, build-time or test-only dependency. Topologically order compile-time prerequisites with dependencies first. Analyze conditional configurations separately. Runtime feedback loops do not authorize compile-time cycles.

For each dependency, record one of: existing and inspected; approved prerequisite awaiting implementation; external dependency awaiting review; unresolved. The last two states block implementation when required. Foundational files MUST NOT import their future consumers merely to simplify integration. Design downstream signatures before freezing foundational interfaces, but implement prerequisites first. A justified later correction requires an amendment and compatibility assessment, not a prohibition on correcting defects.

## 18. Behavioral and algorithm contract

For each operation define valid inputs, invalid inputs, preconditions, postconditions, preserved invariants, side effects, termination and observable ordering. State algorithm steps or reference an exact approved algorithm specification. Specify tie-breaking, numerical precision, rounding, overflow, underflow and exceptional values where relevant. Distinguish exact, approximate, probabilistic and heuristic outcomes. A heuristic MUST NOT claim an exact result without supporting evidence.

For quantum operations, identify the canonical semantic owner, admissible states, parameter domains, measurement semantics and the equivalence relation used for transformations. Physical mapping, scheduling and noise assumptions MUST be delegated to their respective owners unless the file is explicitly responsible for them. For classical, distributed, HDL and AI operations, similarly specify domain-appropriate correctness and failure conditions rather than importing quantum-specific assumptions.

## 19. Error and state-transition contract

Enumerate each recoverable failure with its triggering condition, error type, relevant context, retry eligibility, state after failure and responsible handler. Distinguish unsupported capability, invalid input, resource exhaustion, cancellation, authorization denial and internal invariant violation. Preserve causal information without exposing secrets. Do not substitute default values or empty results for failures.

For mutable operations, specify the initial state, transition guard, mutation sequence, commit point and final state. Define whether failure leaves state unchanged, rolls back, returns a recoverable partial state or requires explicit repair. If rollback can fail, specify that outcome. Retries of external effects require idempotency or explicit reconciliation. Panic is not an ordinary fallible control path.

## 20. Resource and scalability contract

For every resource-consuming operation, identify the resource owner, units, estimation method, reservation point, accounting mechanism, release point and exhaustion behavior. Include temporary allocations, recursion, queue entries, retained results, external requests and accelerator resources when applicable. Use checked arithmetic and fallible allocation strategies where required by the approved resource contract. No arbitrary universal limits on qubits, nodes, devices, participants or problem sizes may be introduced.

Distinguish representational bounds, physical capability, protocol bounds, invocation budgets and configurable defaults. Each bound MUST have a documented origin and failure behavior. An absent policy limit does not authorize unlimited allocation. Where materialization exceeds available resources, specify supported streaming, partitioning, spill or explicit rejection behavior. Never claim support for a fallback that has not been implemented and verified.

## 21. Concurrency, cancellation and determinism

Specify whether the type is intended to be Send or Sync, whether state is shared, and the synchronization strategy. Define lock ordering, callback reentrancy, task ownership, shutdown and backpressure where applicable. No lock may be held across an external call or await unless justified by a reviewed progress and safety contract. Define cancellation observation points and the disposition of reservations, child tasks and partial outputs. Cancellation after an irreversible commit MUST be distinguishable from cancellation before commit.

Specify deterministic ordering, seed ownership, random-source injection, clock dependencies and replay inputs. For nondeterministic hardware or distributed execution, define what can be reproduced and what must instead be recorded as an observation. Do not promise bitwise equality across incompatible numerical environments without a defined contract.

## 22. Security, persistence and compatibility

Identify trusted and untrusted inputs, validation boundaries, capability requirements, external effects, sensitive data and permitted diagnostic fields. First-party code MUST follow Safe Rust policy; an exception requires explicit owner approval and independent evidence. Safe Rust does not replace authorization or semantic validation.

Persistent and wire representations MUST specify schema identity, version, canonical encoding where required, malformed-input behavior, unknown-field policy, migration and compatibility. Never infer wire compatibility from Rust memory layout. Specify API compatibility separately from language, IR, protocol and artifact compatibility. Changes to trait bounds, enum variants, public fields and observable error behavior require consumer assessment.

## 23. Integration and executable evidence

For every producer-consumer pair, record canonical import path, exchanged type, conversion rules, preconditions, ownership transfer, capability negotiation, error propagation and verification responsibility. A facade MUST re-export the canonical definition rather than duplicate it. Register the module only at its approved composition boundary. Identify tests that compile the actual public consumer path, not merely an internal alias.

| Evidence class | Minimum applicable obligation |
|---|---|
| Structural | Exact paths, imports, module registration and visibility |
| Positive | Valid inputs and expected outputs |
| Negative | Invalid input, unsupported capability and forbidden transitions |
| Boundary | Representation limits and configured resource exhaustion |
| Property | Invariants across generated valid and invalid cases |
| Integration | Actual producer-consumer compatibility |
| Concurrency | Ordering, cancellation and cleanup under contention |
| Persistence | Round trip, malformed input and version migration |
| Mathematical | Proof, reference comparison or justified numerical tolerance |

Use actual manifest targets and supported feature combinations when selecting Cargo commands. Record commands, revision, environment, exit status and relevant output. A proposed test is not a passing test. A documentation-only task MUST NOT modify implementation or CI to obtain evidence.

## 24. Illustrative foundational contract

The following example is a proposed review illustration based on the previously inspected NodeId pattern, not a replacement specification for the existing source file.

| Field | Example |
|---|---|
| Owner | Native AST foundational identity |
| Representation | Private nonzero integer value |
| Constructor | Checked construction rejects zero |
| Successor | Checked successor reports representation exhaustion |
| Dependencies | Core integer facilities; no parser, backend or hardware dependency |
| State | Value identity has no shared mutable state |
| Allocation | Separate explicit allocator owns sequence state |
| Verification | Zero rejection, maximum-value successor, deterministic independent allocation |

Before applying this example, inspect actual signatures and approved identity scope. Do not infer global uniqueness, persistent identity or cross-process uniqueness from a local allocator. A downstream consumer requiring those properties must use an approved identity contract that provides them.

## 25. Review record and implementation handoff

The reviewer MUST verify every mandatory field, dependency closure, downstream compatibility, resource behavior and objective acceptance criterion. Record requirement identifiers, exact evidence references, unresolved decisions, reviewer authority and approved revision. The record format is illustrative until a repository schema is approved. A contract is not implementation-ready if any mandatory signature, ownership boundary, failure behavior or required dependency remains unresolved.

Implementation MUST use the approved revision. If an ambiguity emerges, stop the affected work, record the issue and amend the contract through authorized review. Do not silently change the design to match an implementation. Completion requires actual implementation evidence and integration verification; design approval alone does not establish production readiness.

## 26. Final declaration

Every file MUST be independently understandable within its approved dependency context, cohesive, safe, resource-aware, testable and integrated through canonical interfaces. POCO-REAF requires stable semantic contracts and explicit capability boundaries, not speculative portability claims. No contributor may represent an incomplete contract, placeholder implementation or unexecuted test as completed engineering work.
