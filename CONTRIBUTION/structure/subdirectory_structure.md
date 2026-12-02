# Zamani — Subdirectory Structure

## 1. Document identification

| Property | Value |
|---|---|
| Document | Subdirectory Structure |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/structure/subdirectory_structure.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/structure/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Govern nested decomposition without arbitrary depth restrictions.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope. A baseline is an identified repository revision.

## 4. Authority and scope

Resolve applicable owner instructions, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility obligations in the established hierarchy. Follow governance conflict resolution. Preserve POCO-REAF, Safe Rust and explicit resource-aware policies. This document does not authorize repository modifications.

---

## 5. Decomposition criteria

Create a nested directory when it represents a coherent responsibility with identifiable consumers or a meaningful internal boundary. Do not split files solely to meet an arbitrary count or size.

---

## 6. Inherited instructions

Resolve root and all applicable ancestor AGENTS.md files before editing. A nested directory cannot weaken higher authority. Record the governing instruction chain.

---

## 7. Nested dependencies

Prefer explicit interfaces between sibling subsystems. Shared foundations belong with their canonical owner; do not copy types into sibling directories to avoid dependency analysis.

---

## 8. Evolution

When splitting or consolidating a subtree, map module declarations, imports, tests and documentation. Verify the migration at the pinned baseline and preserve supported interfaces or follow approved deprecation.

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

## 13. Repository evidence and applicability

The following observations are tied to commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. They are evidence of documented ownership, not proof that all declared modules compile or that every planned file exists.

| Inspected path | Structural implication |
|---|---|
| `src/frontend/ast/node/mod.rs` | The node aggregation boundary owns composition; source identity, expressions, declarations and types retain their individual owners. Target-specific implementation is excluded. |
| `src/quantum/ir/quantum/mod.rs` | A nested facade may expose existing canonical modules without moving or duplicating definitions. |
| `crates/danga/docs/specifications/core/identity/package.md` | A nested specification identifies a proposed source path, foundational dependencies, consumers and acceptance requirements. The specification alone does not establish implementation. |

Revalidate these observations against the assignment baseline. A changed source path or contract MUST be investigated rather than silently corrected by this handbook.

## 14. Recursive ownership contract

Every proposed subtree MUST identify its parent authority, primary responsibility, explicit exclusions, canonical concepts owned, public entry points, internal children, consumers, permitted dependencies and verification owner. The parent retains composition responsibility; children retain implementation responsibility. A child MUST NOT inherit permission to implement every responsibility of its parent.

For each concept, record exactly one definition owner. Distinguish definition, re-export, adapter, derived view and test fixture. Multiple views are permissible only when their relationship to the canonical definition is explicit. A directory name is not a type identity or an authorization boundary by itself.

## 15. Decomposition decision procedure

1. Pin the repository revision and inspect the existing subtree, parent declarations, ancestor instructions and affected consumers.
2. Enumerate the responsibilities and invariants currently owned by the parent. Identify the proposed child's cohesive responsibility and exclusions.
3. Determine whether an existing owner already satisfies the requirement. If so, reuse it rather than create a competing subtree.
4. Compare a private file, private nested module, public nested module and separate component. Choose the least expansive boundary that satisfies cohesion, dependency and compatibility requirements.
5. Record the planned paths, logical module paths, ownership and dependency edges. Resolve cycles and conflicting definitions before implementation.
6. Obtain approval for structural or public API changes where required. A documentation-only assignment ends at the specification and evidence stage.
7. Implement approved independent foundations before consumers, integrate declarations deliberately, and verify the affected feature configurations.

A split is justified by independent invariants, meaningful dependency isolation, a coherent algorithm family, distinct trust boundaries or independently testable responsibilities. A split is not justified solely by file length, number of files, a fashionable directory layout or symmetry with another component.

## 16. Nested boundary classification

| Boundary | Permitted purpose | Required review |
|---|---|---|
| Foundational | Identities, values, errors, contracts | Canonical ownership and absence of downstream dependencies |
| Domain model | Domain-specific semantics | Semantic authority and invariants |
| Algorithm family | Related implementations of a defined contract | Correctness, selection and resource behavior |
| Adapter | Translation or external integration | Trust boundary, capability and error mapping |
| Composition | Module declarations and deliberate exports | Visibility, API compatibility and unique definitions |
| Verification | Tests, fixtures, proofs and evidence | Independence from implementation assumptions |
| Documentation | Design and file-level contracts | Traceability and status accuracy |

These classifications are review vocabulary, not mandatory directory names or an exhaustive taxonomy. New classifications MAY be introduced with a justified responsibility and approved ownership.

## 17. Physical and logical paths

A physical path, Rust module path, public import path, Cargo target and serialized identity are distinct. Record each applicable mapping. Inspect `mod` declarations, path attributes, conditional compilation and explicit re-exports before assuming that directory nesting determines logical module nesting.

Do not declare the same source file independently in multiple module contexts to simulate a re-export: doing so can create distinct Rust types and duplicate state. Use the existing module identity and an intentional re-export where appropriate. A directory containing documentation or fixtures need not declare a Rust module.

The observed quantum facade illustrates this distinction: `quantum::ir::quantum` exposes canonical concepts owned by existing IR modules. New code MUST NOT introduce a second `QubitId` merely to populate the nested namespace. Verify actual declarations and type definitions before proposing any relocation.

## 18. Sibling dependencies and composition

Represent each dependency as consumer -> provider. Distinguish Rust imports, trait implementations, build dependencies, feature-conditioned edges, runtime calls and documentation references. Runtime feedback does not justify a cyclic foundational dependency.

A sibling requiring a canonical identity imports the owner's type. A sibling requiring a service consumes the approved contract rather than reaching into another sibling's private implementation. If two siblings require a common abstraction, identify its actual semantic owner before extracting it. Do not create a generic `common` directory solely to conceal a cycle.

The parent composition root may wire implementations to contracts; foundational children MUST NOT depend on the parent orchestration implementation. Verify feature-conditioned graphs as well as the default graph. Where an apparent cycle is legal within Rust, still assess whether it violates the architectural dependency direction.

## 19. Recursive instructions and authorization

For every affected path, enumerate root and ancestor `AGENTS.md` files and applicable component contracts. Resolve instructions according to the established governance hierarchy. Record the commit and path for each authority, including confirmed absence where relevant. A missing or inaccessible authority is not equivalent to an inspected empty file.

When a subtree is moved, compare the old and new instruction chains. A move MUST NOT be used to evade a safety rule, review requirement, scope restriction or security policy. Authorization for a parent documentation path does not automatically authorize executable children or changes to manifests, CI, generated artifacts or unrelated paths.

## 20. Resource-aware recursive traversal

Repository scanners, validators and documentation generators MUST accept explicit traversal policy and cancellation where applicable. Policy accounts for visited entries, bytes, work, memory, time and filesystem access. Use checked arithmetic and bounded work queues or streaming traversal where needed. Avoid unbounded call-stack recursion on externally controlled directory depth.

A traversal MUST distinguish complete, partial, cancelled, denied and failed outcomes. Report unread paths and continuation information when available. Never interpret a truncated tree response as a complete inventory. Deterministic reports SHOULD use a documented ordering independent of filesystem enumeration order.

Do not impose a universal directory depth or child count. Concrete filesystem path restrictions, representation bounds and security budgets are legitimate when documented and reported explicitly. Do not follow symlinks or submodule boundaries implicitly; enforce the authorized root and detect cycles when traversal is permitted. Reject ambiguous or escaping paths before effects.

## 21. File contracts and implementation sequencing

For each planned nested source file, identify its corresponding approved specification, imports, public and private interfaces, invariants, errors, resource accounting, cancellation, concurrency, security, encoding, compatibility, integration call sites and acceptance tests. A subtree inventory MUST distinguish existing, planned, partial, experimental, deprecated and unsupported entries.

Topologically order the implementation dependency graph, with foundational identities and errors preceding dependent models, algorithms and adapters. Where mutually dependent contracts exist, resolve their design together before implementing either; do not repeatedly rewrite foundations to accommodate undocumented consumers. Register modules and exports at the approved integration stage without committing knowingly broken intermediate states to protected branches.

The Danga package identity specification is an example of a documentation-to-source mapping. Its proposed source file must remain a planned path until actual source and integration evidence establish otherwise.

## 22. Portability, security and generated content

Use established repository naming conventions and assess case-folding collisions, reserved platform names, Unicode ambiguity and path-length constraints on supported platforms. Do not silently rename an existing public path. Treat repository paths as untrusted input when supplied by archives, external manifests or tools.

Keep credentials, local state, generated outputs and caches outside tracked source subtrees unless an approved contract explicitly requires a tracked artifact. Inspect ignore rules before adding fixtures. Generated files MUST identify their generator, inputs and reproducibility policy; do not edit generated output as a substitute for correcting its authority. External adapters must not leak provider-specific dependencies into canonical semantic children.

## 23. Relocation and consolidation procedure

Before moving a subtree, inventory definitions, imports, re-exports, tests, fixtures, build scripts, documentation links, feature gates, external consumers and persisted identifiers. Map old paths to new paths and classify each as private, supported public, deprecated or unsupported. Record the governing instructions at both locations.

Preserve supported public paths through explicit compatibility exports where feasible. A breaking change requires the established approval and migration procedure. Do not duplicate implementations to preserve compatibility. Check that path-based fixtures and generated artifacts remain discoverable and that no orphaned declarations or stale links remain. Prepare a reversible change plan and verify the resulting tree against the approved inventory.

## 24. Structural evidence record

The following is a documentation record, not an approved machine-readable schema. Record actual values; do not fill unknown fields with invented evidence.

```yaml
baseline_commit: <resolved commit>
parent_path: <repository-relative path>
child_path: <existing or proposed path>
status: <observed or planned>
responsibility: <owned responsibility>
non_responsibilities: <explicit exclusions>
authority_chain: <inspected paths and decisions>
canonical_definitions: <owner paths>
logical_module_paths: <verified or proposed mappings>
consumers: <observed and planned separately>
dependency_edges: <consumer/provider and feature conditions>
compatibility_impact: <assessment>
resource_policy: <applicable contract>
verification: <check, outcome, evidence>
open_decisions: <unresolved items>
```

## 25. Verification matrix

| Case | Required outcome | Evidence |
|---|---|---|
| New coherent private child | No accidental public API expansion | Declaration and visibility review |
| Nested facade | Same canonical type identity | Definition inventory and compile-time consumer test |
| Duplicate identity proposal | Rejected before implementation | Ownership review |
| Forbidden downstream dependency | Rejected or redesigned | Dependency graph and import review |
| Feature-conditioned child | Correct inclusion and exclusion | Relevant feature builds and tests |
| Deep valid subtree | No arbitrary semantic rejection | Policy-aware traversal test |
| Exhausted traversal budget | Explicit partial or denied result | Resource and cancellation test |
| Escaping path or symlink cycle | No unauthorized traversal | Negative security test |
| Public subtree relocation | Supported imports preserved or approved migration | Consumer compilation and migration evidence |
| Missing specification | Implementation blocked | Contract inventory |
| Documentation-only task | No executable or manifest changes | Exact changed-path comparison |

Run checks appropriate to the actual crate and feature configuration. For Rust changes, use the repository-approved formatting, lint, compilation and test commands; do not assume workspace membership. For documentation-only changes, inspect links, ownership mappings, terminology and changed paths. Record unexecuted checks as not run, not passed.

## 26. Acceptance and escalation

A nested structure is ready for implementation only when ownership is unambiguous, the dependency graph is approved, every nontrivial file contract is complete, required authorities are resolved, compatibility impact is assessed and resource/security obligations are explicit. Implementation completion additionally requires actual integration and verification evidence. Production readiness requires the applicable component and repository gates; structural approval alone is insufficient.

Escalate unresolved canonical ownership, contradictory instructions, missing contracts, unauthorized scope, incompatible public paths and unavailable mandatory evidence through the governance process. Record the blocker and affected downstream files. Do not weaken requirements or invent an interface to continue.

## 27. Final declaration

Nested organization exists to preserve semantic ownership and maintainability across generations of Zamani. It MUST support extension without arbitrary architectural ceilings, while respecting finite execution resources, Safe Rust, explicit authorization and POCO-REAF. No directory structure is accepted merely because it resembles a reference tree.
