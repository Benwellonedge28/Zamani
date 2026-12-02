# Zamani — Crate Structure

## 1. Document identification

| Property | Value |
|---|---|
| Document | Crate Structure |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/structure/crate_structure.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/structure/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define coherent Cargo package boundaries and crate integration.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope. A baseline is an identified repository revision.

## 4. Authority and scope

Resolve applicable owner instructions, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility obligations in the established hierarchy. Follow governance conflict resolution. Preserve POCO-REAF, Safe Rust and explicit resource-aware policies. This document does not authorize repository modifications.

---

## 5. Package identity

Inspect Cargo.toml for package name, edition, rust-version, targets, dependencies and features. Do not invent workspace membership or assume every package shares the root manifest.

---

## 6. Target organization

Use manifest-declared library and binary entry points. Keep reusable behavior in appropriate library modules and command-line orchestration at executable boundaries. Explicitly declare nonstandard paths.

---

## 7. Dependency and feature design

Document each dependency direction and feature relationship. Features MUST NOT silently alter canonical semantics or introduce unauthorized external operations. Verify supported feature combinations rather than assuming all features compose.

---

## 8. Crate acceptance

Check manifest resolution, target discovery, Safe Rust enforcement, public API and applicable build/test configurations. A new crate requires an approved owner and integration contract; an empty manifest is not a completed crate.

---

## 9. Integration and evidence

Record the pinned commit, affected paths, applicable instructions, owning contracts, proposed structural changes, consumer impact and verification results. Resolve missing or contradictory contracts before dependent implementation. Distinguish observed repository state from proposed organization.

## 10. Prohibited practices

- Inventing repository paths or claiming unread files were inspected.
- Bypassing ownership or visibility boundaries to make compilation succeed.
- Introducing arbitrary architectural limits or unauthorized source changes.
- Treating planned structures or unexecuted checks as completed implementation.

## 11. Acceptance criteria

The reviewer MUST verify each requirement above against the affected paths and governing contracts. Record pass, fail, blocked or not applicable with supporting evidence for each requirement. Unresolved mandatory failures block acceptance. Documentation review does not substitute for compilation or runtime verification where those checks are required.

## 12. Maintenance

Update this specification through the established governance process when approved structural contracts change. Preserve traceability, compatibility and the long-term POCO-REAF objective.

---

## 13. Observed baseline and its interpretation

The following observations apply to commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee` only. Contributors MUST refresh them for their own assignment. They are evidence, not permanent architectural constants.

| Observed item | Interpretation |
|---|---|
| Root Cargo.toml: package `zamani`, edition 2021, rust-version 1.97 | Current declared package and minimum toolchain requirements; not evidence of successful compilation |
| `zamani_compiler`, path `src/lib.rs` | Declared library target |
| `zamani`, path `src/main.rs` | Declared executable target |
| `zamani-lsp`, path `src/bin/zamani_lsp_main.rs`, feature `lsp` | Feature-gated executable declaration |
| `zamani-pkg`, path `src/bin/zamani_pkg_main.rs`, feature `buildsystem` | Feature-gated executable declaration; not proof of Danga integration |
| `default = []`, `lsp`, `buildsystem`, `full`, `omniversal` | Declared feature names; not evidence of implemented functionality |
| No root `[workspace]` table | No explicit root workspace membership established by this manifest |
| `crates/danga/docs/DANGA-MASTER-DESIGN.md` | Existing design for an independent Danga package |
| `crates/danga/Cargo.toml` missing at baseline | Danga package registration not established |

The Danga design proposes a library and CLI in one package, with eventual workspace membership. Its workspace commands are conditional on that integration. Contributors MUST NOT run or advertise `cargo check -p danga` as an established working check until package discovery confirms the package. The design's assumption about existing workspace settings MUST be reconciled through an authorized architectural decision; this document does not amend either manifest or design.

## 14. Structural vocabulary and identity

| Concept | Required interpretation |
|---|---|
| Repository | Versioned source and governance boundary |
| Package | Cargo manifest-defined distribution and dependency identity |
| Crate | Rust compilation unit, such as a library or binary target |
| Workspace | Cargo-defined collection of packages with membership and shared configuration |
| Component | Architectural owner of a coherent responsibility; may occupy a module or package |
| Target | Manifest-defined or Cargo-discovered compilation entry point |
| Feature | Documented conditional compilation selection, not a permission grant |

A component need not be a package. A package may contain multiple targets. Directory names, crate import names and package names need not be identical. The manifest and actual compiler resolution determine their relationship. Record both package and target identity in integration evidence; never infer one from the other.

## 15. Package boundary decision procedure

Before proposing a new package or extracting an existing module, the contributor MUST identify the authoritative responsibility, current owner, consumers, public contract, build requirements, security boundary and compatibility obligations. Compare keeping a module, creating a library target where Cargo permits it, and introducing a separate package. A separate package is justified by an independently meaningful dependency, distribution, reuse or compilation boundary, not merely by directory size.

The decision record MUST include alternatives, affected manifests, dependency direction, feature interactions, lockfile implications, release ownership, migration sequence and verification plan. A package boundary does not itself provide process isolation; a security boundary requires an independently justified enforcement mechanism. If the owner or migration contract is unresolved, stop the extraction and request a decision.

## 16. Manifest discovery and integration

Inspect the root manifest, candidate package manifest, ancestor workspace configuration, relevant Cargo configuration, lockfiles, applicable AGENTS.md files, existing source entry points and CI workflows. Record missing files explicitly. Where execution is authorized and available, use `cargo metadata --format-version 1 --no-deps` with the appropriate `--manifest-path` to establish package and target discovery. Inspect full dependency metadata separately when required; no-deps output cannot establish the transitive graph.

For a proposed workspace transition, assess root package retention, explicit members and exclusions, resolver selection, default members, inherited settings, shared lockfile and target directory, profile ownership and all existing CI invocations. Do not assume the current package must move under `crates/`. A documentation assignment MUST NOT modify manifests, lockfiles, workflows or source entry points. A later authorized implementation must verify that pre-existing root targets remain discoverable and supported.

## 17. Package layout and target ownership

A proposed package layout MUST identify its manifest, library root if applicable, executable entry points, owned modules, tests, benchmarks, examples, documentation and generated artifacts. Include only paths justified by approved responsibilities. Cargo conventions may be used where they match existing contracts; nonstandard paths require explicit declaration and justification. Do not create empty modules or directories solely to match a reference tree.

The CLI owns argument translation, invocation context and presentation. Reusable domain behavior belongs to the appropriate library or component owner. Library APIs MUST NOT terminate the process, silently read global configuration or perform unauthorized network operations merely because a CLI consumer exists. Executable targets translate typed outcomes into process status and diagnostics at their boundary.

## 18. Dependency direction and Danga integration

The Danga master design establishes the intended direction CLI/API → application orchestration → domain services → ports, with infrastructure implementing ports. Compiler integration is through a versioned adapter; the compiler MUST NOT depend on Danga orchestration. Danga MUST NOT duplicate ZUIR semantics, optimization, quantum scheduling or hardware control. The precise adapter contract requires inspection of existing compiler interfaces and approval before implementation.

For each proposed dependency, record producer, consumer, imported contract, feature condition, target condition, reason, trust boundary and verification. Distinguish normal, build and development dependencies. A build dependency executes during build and therefore needs supply-chain and effect review. A development dependency must not accidentally become a production requirement. Detect cycles in package dependencies and conceptual ownership; moving shared code into an unowned utility package is not a valid remedy.

## 19. Feature and target compatibility

Define a supported configuration matrix from actual package requirements. Record default, minimal, individual feature, supported combined feature and relevant target configurations. Feature unification may activate dependencies beyond an individual consumer's request; inspect the resolved graph. Features should be additive where feasible, and mutually incompatible configurations must fail explicitly with actionable diagnostics. Do not use features to hide incomplete code or bypass safety checks. An all-features build is not a substitute for checking minimal and supported isolated configurations.

Cross-compilation must distinguish host build tools from target code. Target-specific dependencies and capabilities belong behind appropriate boundaries. A successful host build does not establish target execution support. Unsupported targets must be reported without claiming universal native binary portability.

## 20. Safe Rust and external boundaries

Apply the constitutional Safe Rust requirement to every new package and target. Inspect existing unsafe code before introducing enforcement that would break existing compilation. Any exception requires the established owner-approved audited process; a separate crate, generated code, foreign interface or dependency does not automatically waive review. Review build scripts, procedural macros and dependencies for effects, trust and reproducibility. Do not add a dependency merely to evade a prohibited implementation technique.

## 21. Resource and portability contracts

Package interfaces MUST accept or obtain resource policy from the approved owner rather than embed arbitrary architectural ceilings. Distinguish representation bounds, protocol constants and measured deployment policy from arbitrary limits. Account for allocation, concurrency, graph traversal, cancellation and partial results at component boundaries. Package separation MUST NOT cause independent subsystems to each assume the entire resource budget. Preserve portable semantic artifacts and explicitly negotiate target capabilities; do not equate Cargo target support with POCO-REAF compliance.

## 22. Independent-file implementation sequence

After structural approval, derive the actual file dependency graph. Implement independent foundational identities, errors and contracts before consumers. Introduce module declarations and exports when their referenced implementations exist and are verified, following the approved integration sequence. Do not create placeholder implementations to make the package compile. If a later file reveals an incomplete foundational contract, record the discrepancy and obtain the required decision rather than silently changing the accepted foundation. Package registration, feature activation and cross-package integration are separate gates, not proof of file completion.

## 23. Verification procedure and evidence

The following commands are illustrative and MUST be adapted to the discovered manifest, supported configurations, authorization and available toolchain. Run from the appropriate package or workspace context. Record exact command, revision, environment, exit status and relevant diagnostics. Never claim an unexecuted check passed.

| Check | Expected evidence |
|---|---|
| Manifest discovery | Package identities, target paths, workspace membership and feature declarations |
| `cargo metadata --format-version 1 --no-deps` | Successful discovery; compare expected targets and members |
| `cargo check --locked` | Applicable default configuration compiles without lockfile mutation |
| `cargo check --locked --no-default-features` | Minimal supported configuration compiles |
| `cargo check --locked --features lsp` | Root LSP configuration, when applicable and supported |
| `cargo check --locked --features buildsystem` | Root package-tool configuration, when applicable and supported |
| `cargo test --locked` | Applicable tests actually executed and outcomes recorded |
| `cargo tree -e features` | Resolved feature activation reviewed when dependencies are available |
| Workspace checks | Only after actual workspace membership is established |
| Offline checks | Use applicable `--offline` or `--frozen` policy; missing cache is a blocker, not permission to access network |
| Diff inspection | Only authorized paths changed; no unexplained lockfile or configuration changes |

A missing toolchain, unavailable dependency, unsupported target or inaccessible file is a recorded blocker. Do not downgrade checks or change dependency versions to manufacture success. Documentation-only changes require structural and reference review, not fabricated compilation results.

## 24. Negative acceptance cases

| Scenario | Required outcome |
|---|---|
| Directory exists but manifest missing | Classify as planned or non-package; do not assert membership |
| Manifest target references missing source | Record structural failure; do not create placeholder source |
| Compiler depends on Danga orchestration | Reject boundary violation pending authorized redesign |
| Feature disables required verification | Reject configuration |
| Workspace migration drops root targets | Block integration until compatibility is restored |
| Dependency requires unauthorized network access | Stop or use approved offline alternative |
| Resource budget exhausted | Structured failure or explicitly classified partial result |
| Documentation-only diff includes Cargo.lock | Reject out-of-scope change |

## 25. Review record and final gate

The review record MUST identify baseline commit, inspected and missing paths, applicable authority, package and target inventory, proposed ownership, workspace decision, dependency and feature matrix, compatibility impact, security review, resource policy, implementation order, verification evidence and unresolved blockers. This is a documentation evidence contract, not a prescribed machine-readable schema.

Acceptance requires all mandatory structural and ownership checks to pass, applicable verification to be evidenced, and any required architectural decision to be approved. Record not-applicable checks with reasons. Distinguish design-ready, implementation-ready, integrated and production-ready states. A successful metadata command alone cannot establish any of the latter three. Revalidate affected contracts whenever package membership, features, public exports, toolchain requirements or dependency direction changes.

---

End of `CONTRIBUTION/structure/crate_structure.md`.
