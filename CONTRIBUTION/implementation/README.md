# Zamani — Implementation Standards

## 1. Document identification

| Property | Value |
|---|---|
| Document | Implementation Standards |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/README.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Establish the implementation lifecycle and navigation for all first-party components.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Resolve approved design and file contracts before implementation; classify work as foundational, dependent, integration or verification.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Use safe_rust.md and independent_files_first.md before coding; use coding_standards.md, type_system.md and canonical_identities.md for representation; use the remaining operational standards for execution and review.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Reject incomplete contracts and unsupported functionality presented as complete.

## 9. Verification and acceptance

Trace every changed file to its contract and verification evidence; verify applicable sibling standards.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Repository evidence and applicability

The root `AGENTS.md` establishes Safe Rust, production-quality behavior, single responsibility, explicit module composition and dependency-first development. The inspected `src/lib.rs` forbids unsafe code and denies unused must-use results. The inspected `Cargo.toml` declares Rust 2021, rust-version 1.97, library `zamani_compiler`, and binaries `zamani`, `zamani-lsp` and `zamani-pkg`; the latter two require `lsp` and `buildsystem` respectively. These observations establish the starting contract, not proof that every declared target compiles. Reinspect the pinned revision and nested instructions before applying this standard. Do not infer that `full` or `omniversal` enables every subsystem merely from its name.

## 12. Admission and scope control

Before changing any source, record the authorized repository, base commit, exact paths, governing design revisions, expected outputs and verification environment. Read the existing implementation and direct consumers, including relevant nested AGENTS files. Classify each path as existing, proposed, generated, external or missing. Resolve conflicting instructions through governance rather than choosing the easiest interpretation. Documentation authorization does not authorize source, manifest, lockfile or workflow changes. An incomplete file contract blocks implementation of that file; unrelated authorized independent work may proceed if its own prerequisites are satisfied.

## 13. Navigation and mandatory companion standards

| Standard | Decision it governs | Required evidence |
|---|---|---|
| safe_rust.md | Memory safety and exception boundaries | Safety review and applicable lint results |
| independent_files_first.md | Prerequisite ordering | Dependency graph and completed prerequisites |
| coding_standards.md | Source cohesion and idiomatic behavior | File review and formatting |
| type_system.md | Representation and semantic invariants | Type contracts and negative cases |
| canonical_identities.md | Identity ownership and scope | Owner path and identity equivalence tests |
| traits_and_interfaces.md | Consumer-facing behavior | Signature and implementation compatibility |
| error_handling.md | Failure taxonomy and propagation | Typed failure tests |
| configuration.md | Policy and configuration precedence | Validated effective configuration |
| resource_management.md | Reservation, accounting and release | Resource lifecycle tests |
| no_hardcoded_limits.md | Operational versus representational bounds | Bound provenance and exhaustion tests |
| memory_management.md | Ownership and allocation | Allocation and lifetime review |
| concurrency.md | Shared state and synchronization | Race, ordering and shutdown tests |
| cancellation.md | Interruption and cleanup | Cancellation boundary tests |
| determinism.md | Reproducibility and declared variability | Replay or statistical evidence |
| serialization.md | Encoding and migration | Versioned round-trip and rejection tests |
| performance.md | Cost and regression assessment | Reproducible measurements |
| scalability.md | Growth across available resources | Scaling evidence and failure behavior |
| generated_code.md | Generator provenance and reproducibility | Regeneration and diff evidence |
| prohibited_practices.md | Rejection conditions | Review findings and resolution |

These documents refine the governing constitution; they cannot authorize exceptions to it. Where a companion standard is absent or unapproved, consult the governing design and report the gap rather than inventing policy.

## 14. Implementation lifecycle and transition guards

| State | Entry condition | Exit evidence |
|---|---|---|
| Identified | Exact path and owner known | Scope and existing-file inspection |
| Designed | Complete proposed file contract | Resolved dependencies and acceptance criteria |
| Ready | Contract approved; prerequisites available; work authorized | Pinned implementation assignment |
| Implemented | Behavior written within scope | Source diff and contract trace |
| Integrated | Required declarations and consumers connected | Compilation and interface checks |
| Verified | Applicable acceptance tests executed | Actual outcomes and reproducible evidence |
| Accepted | Authorized reviewer accepts evidence | Recorded decision at exact revision |

These are review terms, not a new runtime enum. A blocked or failed check prevents the corresponding transition. Changes to a prerequisite invalidate dependent evidence where affected. Do not mark a file integrated simply because it exists on disk, or accepted because a PR was opened.

## 15. Independent-file-first execution procedure

Build a graph whose edges point from prerequisites to consumers. Include type, trait, configuration, feature, generated-source and test prerequisites. Select a ready node only when its required contracts are available. Implement identities, errors, primitive representations and foundational interfaces before dependent algorithms where the actual graph permits. Record mutually dependent contracts and resolve cycles through ownership or interface design before coding. A module declaration may be introduced when necessary to compile a completed file, but must not reference missing planned modules. Never add dummy definitions to make an incomplete dependency appear ready. A foundational correction requires documented cause, impact on consumers, compatibility assessment and re-verification; the objective is stable design, not a ban on correcting defects.

## 16. Source-file execution contract

For each file, reconcile the approved signatures with actual imports and visibility. Implement constructors that enforce representation invariants, typed errors for fallible operations, and documented ownership of mutable state. Keep external effects behind authorized interfaces. Review every public item for legitimate consumers; do not widen visibility to bypass a design error. Composition roots should expose authoritative definitions rather than duplicate them. Keep tests with the owning responsibility or in the approved test structure. Record exact integration points, including module declarations and feature conditions. If the file requires a new dependency, stop and obtain the applicable dependency review before altering manifests.

## 17. Safety and operational correctness

First-party code MUST comply with the Safe Rust policy. A crate-level forbid cannot be overridden by a nested allow. Any proposed exception requires the owner-approved audited boundary described in AGENTS.md and must not weaken existing enforcement. Validate untrusted input before allocation or effects. Use checked arithmetic where overflow can occur; distinguish invalid input, unsupported capability, resource exhaustion, cancellation and internal invariant failure. Do not convert a failed operation into success through a default value. Panic-like constructs in ordinary fallible paths are prohibited; any justified invariant assertion must document its proof obligation. Safe Rust does not by itself establish confidentiality, algorithm correctness or availability.

## 18. Resource and capability decision procedure

Determine semantic requirements first, then discover actual capabilities, resolve policy and invocation budgets, and reserve resources before committing effects. Distinguish representation bounds, protocol bounds, physical capacity and configurable operational budgets. Every finite bound must have an owner, units, provenance and failure behavior. An absent optional budget is not permission for unchecked allocation. Account for concurrent reservations and release on success, failure and cancellation. Where a representation cannot express a requested quantity, report the representational limitation instead of truncating. Do not promise literal infinite execution. Unsupported targets must return an explicit capability mismatch rather than silently changing program semantics.

## 19. Cross-domain integration

The native frontend owns source-level meaning; ZUIR owns the universal IR boundary; domain IRs own their respective semantic contracts; backend and hardware boundaries own realization; runtime owns execution orchestration. Verify actual component contracts before selecting a transformation. Preserve identity, effects, ordering constraints and provenance across lowering. A target adapter may reject unsupported operations or use an approved semantics-preserving lowering, but cannot redefine the source meaning. Quantum routing and scheduling must not become alternative owners of quantum IR semantics. Package orchestration must not duplicate compiler semantics. POCO-REAF requires explicit compatibility evidence, not an assertion that arbitrary artifacts run on every machine.

## 20. Verification execution matrix

| Check | Candidate command or method | Interpretation |
|---|---|---|
| Target inventory | `cargo metadata --no-deps --format-version 1` | Confirm actual packages and targets |
| Formatting | `cargo fmt --all -- --check` | Report formatting differences; do not silently rewrite unrelated files |
| Default compilation | `cargo check --locked --all-targets` | Default configuration only |
| Feature compilation | `cargo check --locked --all-targets --features lsp,buildsystem` | Verify selected declared feature combination |
| Lints | `cargo clippy --locked --all-targets -- -D warnings` | Record actual lint policy and failures |
| Tests | `cargo test --locked` | Record executed tests and outcomes |
| Documentation | `cargo doc --locked --no-deps` | Check applicable documentation and public links |
| Domain correctness | Approved mathematical or semantic oracle | Establish required equivalence or bounded error |
| Resource behavior | Contract-specific exhaustion and cancellation fixtures | Verify cleanup and typed failure |

Commands are candidates based on the inspected manifest, not claims of execution or substitutes for actual CI instructions. Inspect toolchain availability and workflows first. Test each required feature/platform configuration; a combined feature run does not prove isolated configurations. Do not change the lockfile, suppress warnings, remove tests or weaken CI to obtain a passing result. Record unavailable hardware or toolchains as blocked.

## 21. Negative acceptance cases

Reject a change when it introduces a duplicate canonical identity, references a nonexistent module, bypasses validation through public mutable fields, assumes an arbitrary machine size, discards a must-use result, hides a provider failure, leaks a reservation on cancellation, substitutes a mock for production behavior, silently changes an encoding, or reports an unexecuted test as passed. Each relevant rejection case must map to a concrete review or executable test. A test fixture may use finite small sizes without establishing an architectural maximum. Generated artifacts must identify their generator and inputs; manual edits must follow the approved generation contract.

## 22. Evidence and handoff record

Record repository and base/head commits, authorized paths, design revision, dependency prerequisites, changed files, public API impact, resource and security decisions, verification command, working directory, toolchain, feature set, target, exit status, relevant output and unresolved findings. Classify each check as passed, failed, blocked, not run or not applicable with justification. Redact secrets from logs. This record is a human-review contract, not a newly mandated serialized format. The next contributor must be able to reproduce the checks and identify precisely which behavior remains unverified.

## 23. Review and change control

Compare the final diff against the approved assignment. Review source and tests separately for contract compliance and accidental scope expansion. Preserve unrelated existing work. Any change to canonical ownership, public API, persistent formats, safety policy or dependency direction requires the relevant architectural and compatibility review. Submit only authorized files; a successful commit or PR creation is not merge approval. If the repository has moved since inspection, reconcile the changed baseline before submission. Never overwrite an existing handbook file without reviewing its current content and authorization.

## 24. Final acceptance declaration

Implementation readiness requires approved contracts and available prerequisites. Implementation completion requires actual behavior, not placeholders. Integration requires connected authoritative interfaces. Verification requires executed, applicable checks and recorded results. Acceptance requires authorized review. These gates apply to all present and future domains without arbitrary universal size limits. No contributor may substitute document length, code volume or a successful build for evidence of correctness.
