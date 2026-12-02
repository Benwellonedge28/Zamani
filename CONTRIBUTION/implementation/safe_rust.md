# Zamani — Safe Rust

## 1. Document identification

| Property | Value |
|---|---|
| Document | Safe Rust |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/safe_rust.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Enforce memory-safe first-party implementation.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Inspect crate lint policy and existing unsafe sites; prefer forbid(unsafe_code) where compatible.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Use ownership, borrowing, checked indexing and safe abstractions; isolate genuinely necessary FFI behind a minimal owner-approved audited boundary with lifetime, aliasing and platform invariants. Review unsafe dependencies separately.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not hide unsafe operations in generated code, macros or dependencies to evade review.

## 9. Verification and acceptance

Inspect unsafe sites and lint configuration; test boundary failures and document independent review of any exception.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Enforcement baseline and authority

The root AGENTS.md sections 8 and 9 establish Safe Rust and production-quality requirements. The inspected src/lib.rs declares `#![forbid(unsafe_code)]`, `#![deny(unsafe_op_in_unsafe_fn)]` and `#![deny(unused_must_use)]`. These are observed declarations, not proof that every target compiles or that every dependency is sound. Cargo.toml declares the library `zamani_compiler`, Rust edition 2021 and rust-version 1.97; contributors MUST revalidate these facts against their pinned revision.

| Boundary | Required treatment |
|---|---|
| First-party library | Preserve crate-level prohibition; do not attempt local overrides |
| Binary, independent crate, test or benchmark | Inspect its own crate root; apply governing safety policy independently |
| Generated Rust and macro expansion | Include in the effective compilation and safety review |
| Third-party dependency | Review provenance, features, advisories and unsafe exposure |
| Native or device interface | Require explicit authorization and independently reviewed safety boundary |

An exception to policy does not override a Rust `forbid` lint. Any architectural separation or lint-policy change necessary for an approved exception requires separate explicit authorization. This document grants none.

## 12. Ownership and lifetime contracts

Every file contract MUST identify the owner of each mutable resource, whether inputs are borrowed or transferred, output lifetime relationships, sharing requirements and destruction behavior. Prefer borrowed views when the caller retains ownership; return owned values when results must outlive the input. Use shared ownership only when independently justified. Do not use leaks, unnecessary cloning or global state to evade lifetime design.

For each resource transition specify valid states, consuming operation, resulting owner and failure outcome. A failed transfer MUST leave a documented owner responsible for cleanup. Cyclic shared ownership MUST be prevented or explicitly broken. Borrowed data MUST NOT be represented as permanently valid merely to satisfy a consumer interface.

## 13. Representation and arithmetic

Use private fields and validated constructors for invariant-bearing types. Reject malformed representations before admitting them to canonical models. For indices, offsets, lengths, allocation sizes and conversions, prove bounds or use checked operations and typed errors. Wrapping or saturating arithmetic is permissible only when it is part of the specified mathematical semantics; it MUST NOT conceal resource overflow.

A fixed-width identity or format field has a representation boundary, not an arbitrary architectural quota. Report exhaustion explicitly. Do not silently truncate, reuse or alias canonical identities. Preserve units and distinguish unavailable values from zero.

## 14. Allocation and resource safety

Before allocating from external dimensions, validate the shape, calculate aggregate sizes with checked arithmetic, consult the invocation resource policy and reserve through the owning resource mechanism. Account for temporary buffers and simultaneous allocations, not just final outputs. Use fallible reservation where supported and appropriate; document any remaining allocator-abort exposure rather than promising universal recoverability.

Do not impose arbitrary universal ceilings on qubits, tensor dimensions, devices or participants. Actual representability, negotiated capabilities, physical capacity and authorized invocation budgets govern admission. Release reservations on success, error and cancellation. Streaming or partitioned processing MUST preserve semantics and report partial outcomes explicitly.

## 15. Fallibility and panic policy

| Condition | Required outcome |
|---|---|
| Invalid external input | Typed validation failure before effect |
| Unsupported capability | Explicit unsupported result |
| Exhausted budget | Resource failure with relevant accounting |
| Arithmetic overflow | Typed failure unless wrapping is specified |
| Cancellation | Documented cancellation state and cleanup |
| Broken internal invariant | Documented invariant failure; escalation according to contract |

`unwrap`, `expect`, `panic`, `todo` and `unimplemented` MUST NOT substitute for ordinary fallible control flow. A test assertion or a demonstrably unreachable invariant branch requires context-specific justification. Do not catch panics as a substitute for validation; aborting configurations and foreign boundaries may not permit recovery. Destructors SHOULD avoid panics and MUST NOT be the sole reporting mechanism for fallible durable commits.

## 16. Concurrency and asynchronous execution

Use safe synchronization and ownership transfer. Require Send and Sync only where actual cross-thread contracts demand them. Document lock ownership, acquisition order, poison handling and reentrancy. Do not hold blocking guards across suspension or external callbacks without a reviewed protocol. Never treat memory safety as proof of race-free business semantics, deadlock freedom or deterministic scheduling.

Cancellation MUST be cooperative at documented boundaries. Specify which operations are atomic, which may partially complete and how callers reconcile external effects. Dropping a future does not prove remote cancellation. Shared work and resource permits MUST have explicit lifetime and cleanup rules.

## 17. External input and serialization

Treat files, network messages, provider results, plugin outputs and generated artifacts as untrusted. Decode into a representation that permits validation before constructing invariant-bearing objects. A derived deserializer MUST NOT bypass constructor invariants. Validate lengths, nesting, versions, discriminants, units and cross-field relationships; enforce configured resource budgets during decoding, not solely after allocation.

Unknown extensions MUST follow the owning compatibility contract. Do not silently reinterpret malformed or unsupported data. Serialization MUST NOT expose secrets or process-local addresses as portable identities. Canonical encodings and hashes require explicit version and algorithm contracts.

## 18. Native interoperability exception procedure

Before proposing any unsafe boundary, demonstrate why a safe implementation or existing reviewed adapter cannot satisfy the requirement. Submit exact paths, target predicates, native ABI and dependency versions, ownership and allocator pairing, alignment, initialization, aliasing, lifetime, thread-affinity and callback contracts. Include error and unwinding behavior, teardown order, threat analysis and independent verification.

Owner approval MUST precede implementation. The exception MUST be limited to the approved boundary; safe consumers MUST NOT need to uphold undocumented memory-safety preconditions. An adapter MUST reject unsupported platform combinations. A safe wrapper is not evidence of native soundness. Changes to the native ABI, compiler assumptions or dependency version trigger reassessment.

## 19. Dependency and generated-code assurance

Inspect resolved dependency versions, enabled features, build scripts, procedural macros, generated outputs and native linkage for affected targets. Distinguish first-party policy from dependency internals: crate-level `forbid(unsafe_code)` does not prohibit unsafe in dependencies. A dependency advisory scan alone cannot establish soundness. Record review limitations, upstream safety documentation, relevant advisories and approved alternatives.

Generated code MUST have a reproducible source and generation procedure, reviewed inputs and an explicit owner. Do not manually alter generated output to conceal policy violations. Build scripts and procedural macros execute during compilation and require supply-chain review even when their generated Rust is safe.

## 20. Domain-specific obligations

| Domain | Additional evidence |
|---|---|
| Frontend and IR | Valid source ranges, checked identities, structural invariants, semantic preservation |
| Quantum | Valid resource references, dimension arithmetic, measurement and numerical semantics |
| Classical and AI | Shape, indexing, numerical error and allocation contracts |
| HDL and embedded | Width and timing semantics, target capability and device-boundary validation |
| Runtime and distributed | Ownership of handles, isolation, cancellation, replay and partial failure |
| Danga and tooling | Path confinement, process authorization, artifact integrity and reproducibility |

These obligations do not transfer ownership from canonical subsystems to the safety policy. Proposed components require approved designs before implementation; their inclusion here does not establish their current availability.

## 21. Verification procedure

Pin the commit and resolve nested instructions. Inspect affected crate roots and manifests, then map each safety requirement to source locations and evidence. Run applicable repository-approved formatting, compilation, lint and test commands for the actual target and feature matrix. Examples to validate against the repository include `cargo fmt --all -- --check`, `cargo check --locked`, `cargo clippy --locked --all-targets`, and `cargo test --locked`. Do not claim that these examples are the complete CI matrix or that they have passed without execution.

Test malformed input, overflow, boundary indexing, failed reservation, ownership transfer, cancellation, cleanup and concurrent state transitions where applicable. Include property tests for invariants and regression tests for identified defects. For an authorized unsafe boundary, select appropriate independent review and dynamic-analysis techniques; unsupported tools or targets MUST be reported as blocked. Text searches for unsafe tokens are discovery aids, not proof of absence; comments, macros, generated code and conditional compilation require contextual inspection.

## 22. Acceptance and evidence register

| Evidence field | Required content |
|---|---|
| Baseline | Commit, affected paths, governing instructions |
| Safety policy | Actual crate lints and target/feature scope |
| Ownership | Resource owners, lifetimes, transitions and cleanup |
| Fallibility | Error mapping and negative test references |
| Resources | Checked arithmetic, admission and accounting evidence |
| Dependencies | Resolved versions, features and review findings |
| Exceptions | Owner approval, exact boundary and independent review, or none |
| Verification | Commands, environment, outcomes and blocked checks |
| Disposition | Accepted, rejected or blocked with reasons |

This register is a human-review contract, not a new serialized format. Missing mandatory evidence blocks acceptance. No exception may be inferred from an existing unsafe site. A successful build does not establish security, mathematical correctness or production readiness.

## 23. Maintenance and final declaration

Reassess safety evidence whenever ownership, representation, dependencies, feature predicates, native interfaces, concurrency or resource policies change. Preserve regression evidence and report discovered violations through the governing security and contribution procedures. Do not weaken lint rules or suppress diagnostics merely to pass CI.

Safe Rust is a mandatory implementation foundation, not a substitute for semantic correctness, resource discipline, security review or verification. Every contributor MUST preserve the repository's governing safety policy and report uncertainty explicitly.

End of `CONTRIBUTION/implementation/safe_rust.md`.
