# Zamani — Coding Standards

## 1. Document identification

| Property | Value |
|---|---|
| Document | Coding Standards |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/coding_standards.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Require readable, cohesive and maintainable Rust implementations.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Inspect local conventions, formatting configuration, public interfaces and applicable lint rules.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Use semantic names, narrow visibility, explicit fallible results, documented invariants and cohesive functions. Prefer checked conversions and exhaustive handling of known states. Keep mod.rs focused on composition.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not suppress warnings indiscriminately or use panic, unwrap or expect as ordinary error handling.

## 9. Verification and acceptance

Run applicable formatting, lint and compilation checks; inspect deviations and document justified exceptions.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Repository evidence and applicability

The reference baseline for this revision is commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. Root `AGENTS.md` sections 8–17 establish safety, production quality, naming, composition and file contracts. `src/lib.rs` declares `forbid(unsafe_code)`, `deny(unsafe_op_in_unsafe_fn)` and `deny(unused_must_use)`. `Cargo.toml` declares Rust edition 2021 and rust-version 1.97. These are observed declarations, not evidence of successful compilation. Contributors MUST re-resolve the current baseline before applying this standard.

| Observed source | Coding implication |
|---|---|
| `src/frontend/ast/node/node_id.rs` | Opaque identity, explicit allocation ownership, checked representation and no downstream dependencies |
| `src/frontend/ast/node/mod.rs` | Composition and deliberate re-exports, not duplicate implementations |
| `src/lib.rs` | Crate root owns composition and package identity, not domain algorithms |

## 12. Admission and contract traceability

Before editing a source file, identify its exact path, owner, applicable instructions, approved specification and existing consumers. Record the intended behavior and non-responsibilities. For a nontrivial file, the full contract required by AGENTS section 16 MUST exist. A missing signature, ownership decision, error contract or resource policy MUST be resolved before implementation rather than invented during coding. Documentation-only authorization MUST NOT be interpreted as permission to edit Rust, manifests or workflows.

## 13. Names, units and representation

Use snake_case for Rust modules, functions and variables, PascalCase for types and traits, and SCREAMING_SNAKE_CASE for constants. Names MUST distinguish semantic identity from indices, physical locations and counts. Quantities with different units MUST not be interchangeable merely because their underlying representation is identical. Use explicit conversion boundaries and document rounding, precision and overflow behavior. Public names MUST remain compatible unless a reviewed migration authorizes change. Avoid unexplained abbreviations and generic utility dumping grounds.

## 14. Types and invariant construction

Prefer types that make invalid states difficult to construct. Keep invariant-bearing fields private and expose checked constructors or validated builders. Distinguish absence, unsupported capability, invalid input, denial and execution failure where consumers need different behavior. A default value MUST have documented semantics; it MUST NOT silently grant permissions, allocate unbounded resources or claim a capability. Derive equality, ordering, hashing, cloning and serialization only when their semantics are appropriate to the type. Do not derive an ordering that implies a domain relationship absent from the specification.

The observed AST `NodeId(NonZeroU64)` illustrates a representation invariant, not a universal computational ceiling. Do not copy its representation into unrelated identities without an approved contract. Identity scope and allocator ownership MUST be explicit.

## 15. Functions and control flow

A function MUST have a coherent responsibility, explicit inputs and outputs, and documented observable effects. Separate pure transformations from effectful execution when the component contract permits. Use exhaustive handling of closed state sets; for extensible sets, preserve unknown values or reject them explicitly according to compatibility policy. Avoid deeply nested control flow where named validation or transformation steps improve clarity. No arbitrary function length, argument count or file length is imposed; cohesion and measurable maintainability govern decomposition.

Use checked arithmetic for externally influenced counts, offsets, sizes and conversions. Saturation or wrapping is permissible only where it is the specified mathematical behavior. A narrowing conversion MUST establish representability. Validate ranges before slicing or indexing untrusted data. Do not substitute unchecked casts for unit conversion or domain validation.

## 16. Ownership, borrowing and concurrency

Choose ownership according to lifecycle and mutation authority. Borrow when ownership transfer is unnecessary; clone only when its cost and semantic effect are justified. Shared ownership MUST NOT become a substitute for a clear lifecycle. Avoid global mutable state and hidden singleton allocators. Document Send/Sync expectations where cross-thread use is part of the contract. Lock ordering, cancellation, blocking behavior and synchronization scope MUST be specified where relevant. Do not hold a lock across an asynchronous suspension or external call without a reviewed justification. Parallel work MUST preserve specified determinism and respect caller budgets.

## 17. Errors and diagnostics

Use typed errors at domain boundaries. Preserve actionable context and causal information without exposing secrets. Map dependency errors at their owning adapter rather than leaking vendor-specific errors into universal interfaces. Distinguish recoverable failures from invariant violations. `panic!`, `unwrap`, `expect`, `todo!` and `unimplemented!` MUST NOT substitute for ordinary fallible control flow. Any permitted invariant assertion MUST document why its condition holds and how it is verified. Never return fabricated success, empty output or dummy values to conceal unsupported functionality. Respect must-use results and explicitly justify discarded outcomes.

## 18. Resource and configuration discipline

Every allocation, iteration, queue, retry or expansion influenced by external input MUST have a resource policy appropriate to its risk. Obtain operational limits from validated configuration, invocation budgets or negotiated capabilities; do not introduce arbitrary universal ceilings. Distinguish representational bounds, mathematical constraints, protocol bounds and operational budgets. Document units, scope, accounting owner, exhaustion behavior and cancellation. An absent optional limit does not imply unlimited physical resources or authorization. Use fallible reservation where appropriate and report allocation failure honestly. Avoid repeated copying and unbounded buffering when streaming or partitioning preserves semantics.

## 19. Module boundaries and public APIs

Use private visibility by default and widen it only for identified consumers. Composition files MUST declare modules and deliberate exports rather than reimplement child behavior. Use the canonical owning type instead of introducing equivalent local structs for convenience. Adapters MAY translate external representations but MUST validate the mapping and preserve meaning. No frontend code may depend on target routing, scheduling, calibration or provider credentials merely to make a local implementation easier. Review imports and feature-gated paths for forbidden dependency edges. A public API change MUST identify consumers and compatibility consequences.

## 20. Determinism, numerical correctness and portability

Specify which results must be deterministic and which depend on randomness, scheduling, measurements or external state. Inject seeds or explicit randomness sources where reproducibility is required; do not use predictable randomness for cryptographic purposes. Do not rely on unordered collection iteration for canonical serialization or stable output. Floating-point comparisons MUST use domain-justified tolerances and address NaN, infinities and rounding where relevant. Quantum and classical numerical algorithms MUST document mathematical assumptions and validation evidence. Target-specific behavior belongs behind negotiated capability boundaries. A successful simulation does not establish hardware correctness.

## 21. Documentation and comments

Public contracts MUST describe purpose, inputs, outputs, errors, invariants and relevant resource or concurrency behavior. Comments SHOULD explain why a non-obvious decision is necessary rather than restating syntax. Examples MUST be identified as illustrative or verified; do not advertise unexecuted examples as tested. Keep documentation synchronized with signatures and behavior. Generated code MUST identify its generator and regeneration procedure; do not silently hand-edit generated artifacts. No comment may claim an implementation is production-ready without the corresponding evidence.

## 22. Verification procedure

Resolve actual manifest targets, feature combinations, toolchain and CI rules before selecting commands. The following are candidate Cargo checks, not claims that the current repository passes them:

| Candidate check | Evidence expected |
|---|---|
| `cargo fmt --all -- --check` | Formatting status for applicable packages |
| `cargo check --locked` | Type checking for selected targets and features |
| `cargo clippy --locked --all-targets -- -D warnings` | Lint results for the selected configuration |
| `cargo test --locked` | Executed test results, including failures and ignored tests |

Select additional feature-specific, integration, property, resource, security and mathematical checks according to the contract. Do not assume all-features is a valid configuration or that a command exercises every target. Record exact command, revision, toolchain, feature set, exit status and relevant output. If a check cannot run, mark it blocked and explain why. Do not weaken lint policies, remove tests or alter CI to obtain a passing result without explicit authorization.

## 23. Review matrix and rejection conditions

| Review dimension | Required evidence | Reject when |
|---|---|---|
| Ownership | Canonical owner and dependency edges | Duplicate authority or forbidden import |
| Safety | Applicable lint policy and reviewed boundaries | Unauthorized unsafe code or unchecked invariant |
| Behavior | Contract-linked positive and negative tests | Fabricated success or missing failure semantics |
| Resources | Budget source, units and exhaustion behavior | Arbitrary architectural ceiling or unaccounted growth |
| Compatibility | Consumer and migration assessment | Unreviewed breaking change |
| Portability | Capability requirements and target evidence | Hidden target assumptions |
| Documentation | Current signatures and verified claims | Stale or misleading contracts |

A reviewer MUST distinguish an unverified requirement from a failed requirement; neither is a pass. Exceptions MUST identify the governing authority, scope, rationale and verification obligations. This document cannot authorize an exception to root governance.

## 24. Completion record and maintenance

For each changed file record its path, owner, contract revision, baseline commit, dependency changes, public API impact, resource implications, safety assessment, verification outcomes, unresolved issues and reviewer disposition. This is a human-readable evidence register, not a new persistent schema. Reopen review when a dependency, feature, platform, representation or governing contract changes in a way that invalidates evidence. Correct foundational defects through reviewed compatibility-aware changes rather than preserving a known error to avoid rework.

## 25. Final declaration

Coding quality is established by observable conformance to approved contracts, not by file length, stylistic uniformity alone or compilation alone. Zamani contributors MUST preserve semantic ownership, Safe Rust, explicit resource policy, truthful verification and POCO-REAF across all supported and future domains. This proposed standard remains subject to repository governance approval.
