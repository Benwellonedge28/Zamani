# Zamani — Module Declarations

## 1. Document identification

| Property | Value |
|---|---|
| Document | Module Declarations |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/structure/module_declarations.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/structure/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Govern Rust module discovery and integration without accidental exposure.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope. A baseline is an identified repository revision.

## 4. Authority and scope

Resolve applicable owner instructions, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility obligations in the established hierarchy. Follow governance conflict resolution. Preserve POCO-REAF, Safe Rust and explicit resource-aware policies. This document does not authorize repository modifications.

---

## 5. Module inventory

Inspect the actual crate root and parent module declarations before adding files. Determine whether the repository uses mod.rs, sibling module files or explicit path attributes. Do not create competing module roots.

---

## 6. Declaration placement

Declare each module at its owning parent. Use explicit visibility consistent with the approved contract. A source file existing on disk does not prove it is compiled.

---

## 7. Conditional compilation

Align cfg attributes with declared features and supported targets. Verify both enabled and disabled paths where relevant. Do not hide unfinished implementations behind undocumented feature flags.

---

## 8. Integration verification

Check module resolution, duplicate declarations, imports, feature combinations and public reexports. Introduce module wiring in the authorized integration phase; report pending wiring explicitly.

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

## 13. Baseline evidence and canonical resolution

The following observations were obtained at commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. They describe declarations, not proof that every target compiles.

| Evidence | Consequence |
|---|---|
| `src/lib.rs` declares frontend, compiler, zuir, classical, quantum, hdl, ai, hybrid, distributed, backend, zhal, zur, stdlib and zamani_project_config | Preserve the crate composition boundary; do not add parallel authorities. |
| `src/frontend/mod.rs` declares an inline `ast` facade and an explicit `#[path = "ast/node/mod.rs"]` child | Resolve the actual declaration context; a guessed filesystem path is insufficient. |
| `src/quantum/ir/mod.rs` declares `quantum` and re-exports `quantum::qubit`, `quantum::gate` and other modules | Historical paths may be aliases, not physical sibling files. |
| The same IR root exports `hashing as hash` and `model::circuit as circuit` | Preserve compatibility aliases without duplicating definitions. |
| Root and component files forbid unsafe code | Wiring MUST NOT weaken inherited safety enforcement. |

These observations supersede earlier guesses about the physical location of `quantum::ir::qubit`. The actual implementation file still requires direct inspection before editing. Refresh evidence against the authorized baseline for every assignment.

## 14. Declaration admission contract

Before introducing or changing a declaration, the contributor MUST record:

| Field | Required evidence |
|---|---|
| Target | Cargo package, target name, target root and applicable manifest |
| Owner | Parent module, applicable AGENTS instructions and approved design |
| Logical path | Fully qualified module path from the target root |
| Physical source | Exact repository-relative file, or inline declaration location |
| Activation | Feature, target, test and other cfg predicates |
| Visibility | Intended consumer set and minimum necessary exposure |
| Dependencies | Imported authorities and forbidden reverse dependencies |
| Compatibility | Existing paths, aliases, consumers and migration obligations |
| Verification | Commands and expected outcomes for applicable configurations |

A declaration MUST NOT be admitted if its owner, source or activation contract is ambiguous. Resolve the ambiguity through the governing design before implementation. Documentation-only authorization permits recording the proposed declaration, not modifying Rust files or manifests.

## 15. Module resolution procedure

1. Read the actual Cargo manifest and identify the relevant target root. Do not assume that every target begins at src/lib.rs.
2. Follow the parent declarations from that root, evaluating the relevant configuration predicates.
3. For an out-of-line module, resolve the Rust module file convention in its actual parent context. Check both candidate forms and any explicit path attributes. Do not create both a sibling module file and a directory module root for the same declaration.
4. For an inline module, inspect its lexical parent and any path attributes; do not assume resolution is identical to an out-of-line parent.
5. Distinguish a declaration from a use or pub use statement. A re-export creates a name for an existing item; it does not load another implementation.
6. Record any generated source or macro-generated declarations and the build inputs that produce them. Resolve them through the authorized build procedure rather than guessing their contents.
7. Confirm the resolved source belongs to the intended owner and does not escape the authorized repository boundary.
8. Check the resulting module graph with the actual compiler in the authorized verification phase.

Rust module resolution, Cargo target selection and filesystem traversal are separate operations. A repository listing alone cannot establish the active module graph. Compiler diagnostics are evidence of a failure, not permission to restructure unrelated modules.

## 16. Composition root responsibilities

A composition root owns declarations, intentional exports, module documentation and approved integration entry points. It MAY contain narrowly scoped tests of its public surface and approved composition logic. It MUST NOT absorb algorithms, persistence, provider communication, scheduling, resource allocation or other responsibilities belonging to child modules.

A parent MUST NOT redeclare grandchildren merely to shorten imports. A child MUST NOT depend on an application-level facade when its required foundational contract is available from the canonical owner. A convenience prelude MUST remain an explicit, reviewed collection of existing items, not an alternative implementation namespace.

Review the composition root as a public contract. Adding a private child, exposing a public child and re-exporting a public item are different changes with different compatibility consequences. Record each independently.

## 17. Declaration and alias decision matrix

| Situation | Required decision |
|---|---|
| New private implementation | Declare at the owning parent with private visibility unless a wider scope is justified. |
| Shared internal contract | Select the narrowest valid restricted visibility and document consumers. |
| Approved public subsystem | Declare or re-export the approved interface without exposing unrelated internals. |
| Historical module path | Preserve an explicit alias when required by compatibility policy. |
| Existing implementation under another directory | Resolve and reuse its canonical module; do not compile the same source again under a second name. |
| Alternative platform implementation | Use reviewed mutually exclusive activation predicates and a stable interface. |
| Unsupported configuration | Produce the approved diagnostic or explicit unsupported result; never report false success. |
| Missing planned source | Record pending integration; do not declare nonexistent files in an active build. |

Two declarations loading the same source can produce distinct Rust types and independent state. Textual equality of source is not proof of type identity. Re-exporting the canonical item is the preferred compatibility mechanism where the contract permits it.

## 18. Conditional compilation and target contracts

Every cfg predicate MUST have an identified source of truth: Cargo features, compiler target configuration, test configuration or an approved build-generated predicate. Document the supported configuration matrix, required features, exclusions and expected behavior when functionality is unavailable.

Cargo features SHOULD be additive where feasible because dependency feature resolution may unify enabled features. Mutually exclusive features require explicit justification and diagnostics. Do not infer functionality from feature names alone. In particular, the presence of a feature named full or omniversal does not prove that all subsystems are implemented.

Use cfg to remove unavailable code from compilation where necessary. A runtime boolean or cfg! expression does not by itself remove code from type checking. Test-only declarations MUST NOT become production dependencies. Platform-specific imports MUST remain within the appropriate activation boundary.

For each supported configuration, verify that exactly the intended implementation is active, required public contracts resolve, and no inactive implementation leaks into the dependency graph. For unsupported combinations, verify the documented failure or exclusion behavior. Do not introduce arbitrary limits on feature counts, target counts or extension counts.

## 19. Independent-file-first integration sequence

Design the full dependency graph before implementation. For each file, establish its exact module path, imports, signatures, invariants and consumer contracts. Implement foundational files before dependent files, adjusting the sequence to actual dependencies rather than alphabetical order.

Where an independent file cannot yet be compiled through its final parent, record it as implemented but not integrated. A separately authorized test harness MAY verify isolated behavior, provided it uses the actual source and does not introduce a competing production implementation. Isolated tests do not prove integration.

Wire declarations in an authorized integration step when their prerequisites exist. Review the parent diff for unrelated changes. Compile the owning target, then affected consumers, then the required repository checks. If integration fails, identify the missing dependency or contract; do not weaken visibility, remove tests or disable functionality merely to obtain a passing build.

## 20. Safety, resource and extensibility constraints

Module declarations MUST preserve crate-level Safe Rust policy. Do not add lint exceptions, unsafe wrappers, unreviewed generated code or build-script side effects as a shortcut to integration. External provider and platform adapters MUST remain behind their owning capability and security boundaries.

Static Rust module composition is not a runtime plugin registry. Extensible domain, provider and operation discovery MUST use approved interfaces and capability contracts. Do not require edits to a central exhaustive enumeration merely to register every future device or computational domain unless the normative semantic model explicitly requires a closed set.

Tools that inspect module graphs MUST account for input size, filesystem access, memory, recursion and cancellation. Detect cycles in traversal state and avoid following untrusted symlinks outside the authorized root. Use checked arithmetic and explicit invocation budgets. A resource-limited inspection MUST report incomplete coverage, not silently omit modules or impose a permanent architectural maximum.

## 21. Compatibility and relocation protocol

Before moving a module, inventory its public and restricted paths, aliases, imports, macro references, documentation links, feature predicates and external consumers where known. Determine whether the change affects type identity, serialization identifiers, diagnostic codes, configuration or ABI contracts. A Rust module path change does not automatically require a wire schema change, but any actual wire change requires its own review.

Prepare a migration plan specifying the canonical destination, retained aliases, deprecation policy, verification cases and rollback procedure. Move the implementation once; never leave two independently maintained copies. Preserve required historical imports through explicit re-exports. Removing an alias requires the applicable compatibility authorization.

After relocation, verify old and new paths where promised, check that both identify the same canonical types, and test affected features and targets. Record unresolved external consumer coverage. A documentation-only assignment MUST NOT execute this migration.

## 22. Verification matrix

The following commands are examples for the observed root Cargo package; select actual targets and approved configurations from the current manifest. They are not a claim of execution.

| Check | Example or evidence | Acceptance condition |
|---|---|---|
| Target inventory | `cargo metadata --no-deps --format-version 1` | Target roots and features match the admission record. |
| Default library | `cargo check --lib` | Active declarations resolve and type-check. |
| Minimal library | `cargo check --lib --no-default-features` | Required minimal contracts remain available. |
| LSP target | `cargo check --bin zamani-lsp --features lsp` | Feature-gated target resolves its intended dependencies. |
| Package target | `cargo check --bin zamani-pkg --features buildsystem` | Feature-gated target resolves its intended dependencies. |
| Tests | `cargo test --lib` plus approved consumer tests | Module surface and behavioral contracts pass. |
| Public documentation | `cargo doc --no-deps` with applicable features | Intended paths and links resolve. |
| Compatibility | Compile representative old and new imports | Promised aliases remain valid and share canonical identity. |
| Security | Review lint policy and dependency boundaries | No unauthorized weakening or exposure. |

Use workspace commands only when actual workspace membership is established. Execute cross-target checks only with installed or authorized toolchains; record unavailable targets as blocked. All-features checks are appropriate only where the supported matrix permits that combination. Record command, working directory, toolchain, configuration, exit status and relevant diagnostics. Never mark an unexecuted command passed.

## 23. Negative acceptance cases

| Case | Required outcome |
|---|---|
| Active declaration references missing source | Reject integration and identify missing prerequisite. |
| Both foo.rs and foo/mod.rs compete for one module | Resolve ambiguity through the owning design. |
| Same identity implementation loaded twice | Reject duplicate ownership; use canonical import or re-export. |
| Public alias removed without approval | Block acceptance pending compatibility review. |
| Feature disabled but unconditional import remains | Correct activation boundary and verify disabled configuration. |
| Private item exposed solely to fix an import | Reject exposure; redesign the consumer boundary. |
| Generated source unavailable | Report blocked verification, not fabricated success. |
| Path attribute escapes authorized scope | Reject unauthorized access. |
| Inspection cancelled or resource budget exhausted | Report partial evidence and unresolved paths. |

Negative fixtures SHOULD be isolated from production targets and use the existing test infrastructure. Do not intentionally break the main branch to demonstrate rejection behavior.

## 24. Review and completion record

For every changed declaration, retain a review record containing baseline commit, owner, logical path, physical source, activation predicate, visibility, dependency changes, compatibility impact, authorization and verification evidence. Record status separately for design approval, source implementation, declaration integration and verification. A proposed record format is not a new executable schema.

Reviewers MUST reject unresolved mandatory failures, unknown canonical ownership, undocumented feature exclusions and unapproved public API changes. A blocked check remains blocked until evidence resolves it. Not applicable requires a reason tied to the actual target and contract.

A document may be revised without source integration. A source file may be implemented without integration. An integrated module may still lack behavioral verification. None of these intermediate states establishes production readiness.

## 25. Final structural declaration

Zamani module composition MUST preserve one authoritative implementation per semantic concept, explicit ownership, minimum necessary visibility, verified activation and stable approved interfaces. The module graph must evolve through authorized contracts without arbitrary architectural ceilings, duplicate semantic authorities or hidden unsupported behavior. POCO-REAF requires durable semantics and compatible realization, not a promise that every existing or future target already compiles.

End of expanded module declaration specification.
