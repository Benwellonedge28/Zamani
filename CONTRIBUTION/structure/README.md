# Zamani — Structure Standards

## 1. Document identification

| Property | Value |
|---|---|
| Document | Structure Standards |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/structure/README.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Establish the navigation and ownership model for repository organization.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope. A baseline is an identified repository revision.

## 4. Authority and scope

Resolve applicable owner instructions, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility obligations in the established hierarchy. Follow governance conflict resolution. Preserve POCO-REAF, Safe Rust and explicit resource-aware policies. This document does not authorize repository modifications.

---

## 5. Document inventory

repository_structure.md governs repository roots; crate_structure.md governs Cargo package boundaries; component_structure.md governs logical subsystems; directory_structure.md and subdirectory_structure.md govern physical organization; file_structure.md governs individual files; naming_conventions.md governs names; module_declarations.md governs module wiring; visibility.md governs access; public_exports.md governs supported interfaces.

---

## 6. Structural planning

Before adding a path, identify the owning component, approved design, dependency direction and applicable instructions. Record existing and proposed trees separately. A directory tree alone is not proof of implementation.

---

## 7. Review sequence

Review repository placement first, then crate and component ownership, then directory and file placement, then module declarations, visibility and exports. Independent foundational contracts precede dependent files.

---

## 8. Cross-domain applicability

Classical, quantum, hybrid, distributed, AI, HDL and future domains inherit these rules. Domain-specific layouts MAY differ when their governing design explains the need.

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

## 13. Structural vocabulary and ownership

| Entity | Meaning | Required evidence |
|---|---|---|
| Repository | Version-controlled engineering boundary | Repository identity and immutable revision |
| Crate | Cargo compilation/package boundary, as applicable | Manifest, targets and dependency declarations |
| Component | Logical owner of an engineering responsibility | Approved component design |
| Subsystem | Cohesive subdivision of a component | Responsibility and integration contract |
| Directory | Physical grouping of related artifacts | Path inventory and ownership rationale |
| Module | Rust namespace and visibility boundary | Actual module declaration or crate entry point |
| File | Independently reviewable engineering artifact | File-level contract and verification evidence |
| Public interface | Supported consumer-facing contract | Explicit exports and compatibility policy |

A directory MUST NOT be assumed to constitute a crate or module merely because of its name. A component MAY span multiple crates only where its approved design establishes the ownership and dependency boundaries. Every artifact MUST have one accountable primary owner; shared consumption MUST NOT imply shared authority to redefine its semantics.

## 14. Structural document responsibility matrix

| Document | Owns | Does not own |
|---|---|---|
| repository_structure.md | Root placement and repository-wide organization | Individual API design |
| crate_structure.md | Package boundaries and manifest organization | Domain semantics |
| component_structure.md | Logical responsibility decomposition | Cargo policy overrides |
| directory_structure.md | Component directory placement | Public API approval |
| subdirectory_structure.md | Recursive organization and nesting | Arbitrary depth restrictions |
| file_structure.md | Individual artifact organization and contract | Component-wide architectural decisions |
| naming_conventions.md | Naming and collision prevention | Semantic ownership transfer |
| module_declarations.md | Rust module discovery and wiring | Automatic public exposure |
| visibility.md | Minimum necessary access | Compatibility exceptions |
| public_exports.md | Supported consumer interfaces | Unapproved semantic duplication |

Each specialized document MUST reference the governing architecture and applicable design. Where a rule belongs to another document, reference it instead of establishing a competing rule. Missing specialized documents MUST be recorded as unresolved dependencies, not assumed approved.

## 15. Baseline inspection procedure

Before proposing a structural change, identify the repository, immutable commit, assignment classification and authorized paths. Enumerate the affected tree, including nested instructions, manifests, module entry points, tests, fixtures, generated artifacts and build configuration. Inspect the content necessary to establish actual ownership and integration. Record enumeration separately from content inspection. Pagination, truncation, inaccessible paths and uninspected files MUST be disclosed.

Compare the observed tree with approved designs. Classify each relevant path as existing and verified, existing but uninspected, proposed, deprecated, generated, externally supplied or unresolved. A proposed path MUST NOT be described as implemented. Where repository-wide inspection is required, partial inspection MUST NOT satisfy that requirement.

## 16. Structural placement decision procedure

1. Identify the engineering responsibility and canonical owner.
2. Determine whether an existing artifact already fulfills the responsibility.
3. Identify the appropriate crate or non-crate boundary using actual manifests.
4. Select the component and subsystem using approved designs.
5. Select the directory based on cohesion and dependency direction.
6. Define the file contract, module wiring, visibility and consumers.
7. Check compatibility, security, portability and resource implications.
8. Obtain any required architectural decision and assignment authorization.
9. Record the proposed change and verify it before integration.

If ownership is ambiguous, stop the affected placement decision and use governance conflict resolution. Do not create a duplicate owner as a temporary workaround.

## 17. Repository and crate boundaries

Root placement MUST be justified by repository-wide responsibility or an established tool convention. Component-specific files SHOULD remain with their owner unless an approved cross-component contract requires another location. Discover workspace membership from the actual Cargo manifests; a directory named crates does not establish workspace membership. A crate split MUST identify build targets, dependency edges, feature behavior, public contracts, licensing and migration effects. A crate merge MUST demonstrate that isolation and independent verification are not weakened.

Do not introduce a new manifest, workspace member, dependency or feature during a documentation-only assignment. Examples of possible organization are proposals until reconciled with actual repository state.

## 18. Recursive organization

Apply the same ownership and instruction-resolution procedure at every nesting level. Nesting MUST reflect responsibility rather than an arbitrary maximum depth or file count. Introduce a subdivision when it improves cohesion, independently verifiable contracts or ownership clarity. Avoid empty directory hierarchies and one-file subdivisions without a justified purpose. Do not flatten a meaningful boundary merely to reduce path length. Actual filesystem and toolchain constraints MUST be discovered and handled explicitly; they are not universal architectural limits.

## 19. Module wiring and visibility

For each Rust source path, identify its actual crate target and module parent. Verify declaration mechanisms, conditional compilation and re-exports against the selected edition and supported targets. A file's existence does not prove that it is compiled. Use the narrowest visibility that satisfies approved consumers. Public re-exports MUST have a named owner, stable contract and compatibility assessment. Do not make internals public merely to bypass a dependency or testing problem. Do not introduce a second canonical type through a convenience module.

## 20. File-by-file implementation sequence

Construct a dependency graph whose nodes are file contracts and whose edges identify required prior contracts. Distinguish compile-time, semantic, generated-artifact and verification dependencies. Implement independent foundational contracts first. A file is ready only when its prerequisites are satisfied or an approved integration strategy explicitly accounts for them. Resolve dependency cycles through architectural review rather than placeholders or unrestricted visibility. Record each file's completion evidence before proceeding to dependent work. Integration files MAY follow their prerequisites where the approved plan requires that order.

## 21. Structural change classes and required review

| Change | Required review |
|---|---|
| New internal file | Ownership, contract, module wiring, tests |
| New directory | Cohesion, instruction inheritance, inventory |
| New crate | Architecture, manifest, features, dependency and release effects |
| Move or rename | Consumers, imports, documentation, tooling and compatibility |
| Public export change | API compatibility and migration |
| Removal | Consumer discovery, retention obligations and authorization |
| Generated artifact relocation | Generator ownership, reproducibility and build integration |

A structural change MUST NOT silently expand the assignment. Destructive or remote operations require applicable authorization. An approved design tree does not itself authorize implementation.

## 22. Cross-domain structural contracts

Universal foundations MUST remain domain-neutral where their approved responsibility is universal. Native AST, semantic analysis and ZUIR MUST NOT acquire vendor-specific representations merely to simplify adapter placement. Domain-specific IRs own their approved domain semantics; target mapping, scheduling and execution belong to their designated owners. Quantum noise, error correction, routing, scheduling and resilience MUST retain distinct responsibilities. Danga package and build orchestration MUST consume compiler contracts rather than duplicate compiler semantics. Runtime and hardware adapters MUST preserve capability and trust boundaries. These are architectural placement criteria, not assertions that corresponding source paths already exist.

## 23. Resource, security and portability review

Structural organization MUST NOT encode arbitrary operational ceilings through fixed directory counts, target lists or closed extension inventories. Real platform constraints, protocol constants and safety budgets MUST be distinguished from arbitrary policy. Discover resource requirements and enforce configurable, validated budgets at the appropriate owner. Review path traversal, symlink handling, case collisions, generated-file trust and secret placement when applicable. Preserve offline operation and portable artifact semantics; do not assume a particular host filesystem or vendor service is universally available. Safe Rust remains mandatory under the governing constitution and its authorized exception process.

## 24. Structural evidence record

The following illustrative record describes review information, not a mandated serialization format or executable interface.

```yaml
repository: <repository identity>
baseline: <immutable revision>
assignment: <authorized scope reference>
path: <affected repository-relative path>
observed_state: <verified or unresolved state>
proposed_state: <intended organization>
owner: <approved responsibility reference>
instructions: <applicable instruction references>
prerequisites: <file contract references>
consumers: <affected consumer references>
module_and_exports: <applicable integration evidence>
compatibility: <assessment reference>
verification: <check results and evidence references>
blockers: <unresolved mandatory requirements>
```

Record actual evidence, not invented identifiers or success values. Sensitive credentials MUST NOT appear in review records. Maintain traceability from each changed path to its governing contract and acceptance result.

## 25. Verification and negative cases

| Check | Required result | Negative case |
|---|---|---|
| Path inventory | Every changed path accounted for | Unlisted generated or moved file |
| Ownership | One canonical owner established | Duplicate domain representation |
| Instruction resolution | Applicable instructions identified | Nested AGENTS.md ignored |
| Dependency direction | Approved graph preserved | New cycle or forbidden reverse edge |
| Module integration | Applicable targets discover intended modules | Orphan source file |
| Visibility | Only approved consumers gain access | Unintended public re-export |
| Compatibility | Consumer impact resolved | Broken supported import after rename |
| Authorization | Changes confined to assignment | Manifest edited in documentation task |
| Portability | Relevant platform assumptions documented | Case-only collision on supported filesystem |

Use actual repository tooling and approved checks. For Rust changes, applicable compilation and feature checks MUST be derived from the real manifests and CI requirements. Documentation-only review MUST NOT be presented as executable verification. Record commands, target scope, exit status and evidence where execution occurs; otherwise record the check as not run or blocked.

## 26. Acceptance gates and escalation

Structural readiness requires an identified baseline, resolved authority, approved ownership, complete affected-path inventory, file contracts, dependency order, integration plan and applicable compatibility/security assessment. Structural acceptance additionally requires verification of the actual change set and all mandatory checks. A blocked mandatory gate prevents acceptance of the affected change. A not-applicable result requires a reason; it is not a substitute for a failed check. Do not weaken tests, remove protections or broaden visibility to obtain a passing result. Escalate unresolved design decisions through governance and retain unaffected authorized work without claiming the blocked portion is complete.

## 27. Maintenance and migration

Maintain structural inventories when approved responsibilities or interfaces change. Before relocation, discover consumers including build scripts, documentation links, fixtures, packaging and automation. Plan migration and rollback according to actual compatibility obligations. Verify the resulting tree and absence of unintended duplicate ownership. Preserve historical evidence and avoid silently rewriting accepted contracts. Review obsolete paths before removal; authorization and retention requirements remain applicable.

## 28. Final declaration

Repository organization is an engineering contract, not merely a directory listing. Every structural decision MUST preserve canonical ownership, dependency direction, independently verifiable file contracts, applicable security boundaries and POCO-REAF. This proposed specification remains subordinate to the engineering constitution and applicable approved decisions. It grants no additional modification authority.

End of `CONTRIBUTION/structure/README.md`.
