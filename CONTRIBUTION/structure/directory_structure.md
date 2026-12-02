# Zamani — Directory Structure

## 1. Document identification

| Property | Value |
|---|---|
| Document | Directory Structure |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/structure/directory_structure.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/structure/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define physical directory organization and discoverability.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope. A baseline is an identified repository revision.

## 4. Authority and scope

Resolve applicable owner instructions, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility obligations in the established hierarchy. Follow governance conflict resolution. Preserve POCO-REAF, Safe Rust and explicit resource-aware policies. This document does not authorize repository modifications.

---

## 5. Directory creation

A new directory MUST have an identifiable responsibility and owner. Inspect sibling conventions and governing design before creation. Avoid generic dumping grounds and duplicate directories for the same concern.

---

## 6. Directory documentation

Provide navigation documentation where required by the approved handbook or component design. Describe actual contents separately from planned contents. Do not create empty placeholder directories as evidence of completion.

---

## 7. Filesystem portability

Check case collisions, reserved names, path separators and symlink behavior across supported environments. Use repository-relative paths in contracts and avoid machine-specific absolute paths.

---

## 8. Generated and temporary files

Separate generated artifacts and local build output from authoritative source. Follow existing ignore and generation policies; do not commit caches or credentials.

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

The following observations refer to commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. They are evidence of the inspected files, not certification of the entire tree. Revalidate them at the assignment baseline.

| Inspected source | Structural implication |
|---|---|
| `src/frontend/mod.rs` | The native frontend composes AST, lexer, parser and semantic analysis; an intentional path attribute exposes the existing AST node implementation without duplication. |
| `src/quantum/ir/mod.rs` | Canonical semantic ownership is separated from target execution; explicit compatibility exports preserve historical paths. |
| `.gitignore` | Root target/dist, several artifact extensions, environment files and local reports are ignored; ignore status is not a classification of semantic ownership. |
| `AGENTS.md`, sections 11–18 (previously inspected at this commit) | Justified decomposition, minimum visibility, dependency order and documentation-only scope govern directory changes. |

The quantum IR composition documentation describes groups including core, quantum, classical, control, program, model, pulse, resources, scheduling, metadata, analysis, validation, hashing, dialect and compatibility. These descriptions MUST NOT be used as proof that every corresponding file exists or compiles. Inspect declarations and actual paths before changing them. The IR scheduling representation does not transfer ownership of physical scheduling algorithms to IR.

## 14. Directory classification and placement

| Classification | Placement decision | Required evidence |
|---|---|---|
| Semantic source | Under the canonical semantic owner | Existing type and operation definitions, dependency graph |
| Execution implementation | Under the responsible runtime or backend | Execution contract and target capabilities |
| Adapter | At the consumer/provider integration boundary | Interface, trust boundary, error translation |
| Specification | Approved documentation hierarchy | Governing design and exact implementation path |
| Test or fixture | Existing owner-specific test boundary | Tested contract, fixture provenance and discovery mechanism |
| Generated source | Approved generation destination | Generator, inputs, regeneration procedure and review policy |
| Local artifact | Configured output location outside authoritative source | Ignore policy, cleanup ownership and resource budget |

A directory MAY contain multiple related files, but MUST have one coherent primary purpose. Classification is not permission to create paths. When two locations appear plausible, compare canonical ownership, import direction, public compatibility and lifecycle before requesting an architectural decision. Do not create parallel trees to defer the decision.

## 15. Discovery and change procedure

1. Resolve the repository and immutable baseline; record whether the working tree differs from it.
2. Identify the nearest existing owning component and all applicable ancestor instructions. Read nested instructions for every affected subtree.
3. Enumerate the proposed parent, siblings and affected descendants. Follow pagination; record inaccessible entries and distinguish tree listing from content inspection.
4. Read relevant manifests, composition roots, design documents, existing file contracts and consumers. Include path attributes, conditional modules, generated includes and test discovery.
5. Classify the proposed change as creation, decomposition, relocation, consolidation, retirement or documentation correction. Identify the authorized paths and effects.
6. Prepare a before/after tree and a mapping from each old path to its retained, moved, replaced or retired destination. Record why unchanged alternatives are insufficient.
7. Resolve ownership and compatibility conflicts before implementation. Obtain any required decision and authorization separately.
8. Implement independent files before dependent files, then integrate composition roots. Documentation-only work stops before executable changes.
9. Verify actual path resolution, dependency direction, visibility, consumers and applicable build/test configurations. Report results and residual blockers.

A partial inventory MAY support a bounded proposal but MUST NOT support a claim of complete structural verification.

## 16. Directory admission contract

Before admitting a directory, record its exact repository-relative path, parent owner, primary responsibility, explicit non-responsibilities, expected file inventory, applicable instructions, dependency edges, public module path (if any), data and resource ownership, security classification, integration mechanism, verification procedure and lifecycle. Record whether each entry is observed, proposed, approved, implemented or verified. These states are independent of authorization to modify the repository.

A directory with no justified contents MUST remain a proposed path in the design rather than a fabricated implementation milestone. A documentation directory can be complete independently of its proposed executable counterpart. Git does not track empty directories; do not add meaningless placeholder files solely to simulate implementation progress.

## 17. Physical paths and Rust module paths

A filesystem directory is not automatically a Rust module, and a Rust module need not correspond to a directory. Inspect `mod` declarations, `#[path]`, feature conditions, crate targets and generated includes. The native frontend's intentional AST path mapping illustrates why directory names alone are insufficient evidence of module ownership.

New path mappings MUST have a documented reason, resolve unambiguously and preserve canonical identity. Do not compile the same source as separate modules merely to expose alternative paths. Use intentional compatibility re-exports where approved. Do not introduce both competing module entry files for the same declaration. A composition root SHOULD contain declarations, documentation and deliberate integration entry points, not unrelated algorithms.

## 18. Decomposition and recursive structure

Split a directory when distinct responsibilities have different dependencies, verification obligations, security boundaries or maintenance lifecycles. Keep related implementation together when splitting would create artificial coupling or unnecessary navigation. Evaluate the actual dependency graph, not file counts or line counts. No universal maximum nesting depth or mandatory number of children is imposed. Operational traversal limits remain explicit, configurable and justified by available resources and security policy.

For example, a canonical IR directory may separate identity, program representation and validation; a provider adapter directory may separate transport and credential handling. These are illustrative placement decisions, not mandates to create those exact directories. Do not move provider transport into semantic IR to simplify imports. Do not duplicate a canonical identifier to avoid a dependency edge.

## 19. Filesystem safety and portability

Use repository-relative paths with exact tracked spelling. Check case-folding collisions, Unicode normalization ambiguity, reserved platform names, trailing dots/spaces and path length constraints of supported deployment environments. Report unsupported environments rather than asserting universal filesystem compatibility. Preserve existing public paths unless migration is approved.

For tools consuming external paths, validate containment using the owning filesystem abstraction; lexical prefix checks alone are insufficient. Define symlink policy, reject unauthorized escapes and account for race conditions where the platform permits them. Never recursively follow untrusted links by default. Treat archive entry names as untrusted; reject absolute paths, traversal and conflicting destinations before extraction. Do not overwrite unrelated files. Safe Rust does not remove filesystem authorization obligations.

## 20. Generated files, fixtures and ignore rules

The inspected `.gitignore` includes `*.qasm`, `*.wasm`, `*.ll`, `*.s`, `.env` and `.env.*` (with an exception for `.env.example`), among other patterns. A legitimate source fixture may therefore be ignored by an existing broad pattern. Inspect actual tracked state and use `git check-ignore -v -- <path>` for an intended new fixture. If a policy change is needed, request authorization; do not force-add secrets or silently weaken ignore rules. Existing tracked files are not made untracked by an ignore rule.

Generated files MUST identify their generator, input versions, reproducibility expectations and authoritative source. Separate transient outputs from reviewed generated source. Test fixtures MUST record provenance, licensing and whether they contain synthetic or sensitive data. Never place provider credentials, local machine settings or confidential traces in a tracked directory. Cleanup MUST target owned outputs only and respect cancellation and retention policy.

## 21. Resource-aware directory operations

Inventory, copy, generation, indexing and migration operations MUST use explicit resource policies. Account for entry count, path bytes, metadata, open handles, storage, traversal depth and elapsed work as appropriate. Derive effective budgets from invocation configuration, environment capabilities and security policy; distinguish unknown capacity from unlimited capacity. Use incremental traversal and cancellation checkpoints where appropriate. Report incomplete enumeration as partial, with a continuation or recovery procedure. Never silently truncate an inventory and certify it complete.

Directory structure MUST NOT encode hardware ceilings (such as one directory per fixed maximum number of qubits or devices). Dynamic identities belong to canonical data models, not a fixed filesystem taxonomy. Portable source and artifact layout MUST remain independent of incidental host paths.

## 22. Relocation and compatibility

Before moving a directory, identify Rust imports, manifest paths, documentation links, scripts, workflow references, fixture paths, serialized identifiers and external consumers. Distinguish internal paths from public module paths and persisted contracts. A move MUST preserve behavior or explicitly document an approved compatibility break. Where required, retain a facade or migration mapping rather than a duplicate implementation. Case-only renames MUST be verified on applicable filesystems. Never delete an old directory until its contents, ownership and consumers have been reconciled and deletion is authorized.

If integration fails, preserve unrelated working-tree changes and report the failure. Revert only changes owned by the assignment when authorized. Do not use destructive repository-wide cleanup as a structural recovery mechanism.

## 23. Verification matrix

| Requirement | Evidence | Negative case |
|---|---|---|
| Ownership | Parent contract and path inventory | Duplicate canonical representation in sibling tree |
| Module integration | Declarations and applicable compilation checks | Directory exists but is not reachable from target |
| Portability | Exact spelling and supported filesystem checks | Case-folding collision |
| Security | Containment and symlink policy tests for path-consuming tools | Archive entry escapes destination |
| Generation | Reproduction record and tracked/ignored classification | Generated fixture silently omitted |
| Compatibility | Consumer mapping and relevant tests | Historical public import breaks |
| Resource policy | Budget and cancellation evidence | Partial traversal reported complete |
| Authorization | Scoped change set | Documentation assignment modifies manifest |

For local Git inspection, `git ls-tree -r --name-only <commit>`, `git status --short`, `git diff --name-status` and `git check-ignore -v -- <path>` are illustrative commands. Resolve placeholders before use. These commands do not prove semantic correctness or replace repository-specific checks. Use manifest-appropriate Cargo commands only for authorized executable verification. Record exact commands, configuration, exit status and relevant output; distinguish not run from passed.

## 24. Review record and acceptance gates

The following fields describe an illustrative review record, not an approved wire schema: baseline commit; assignment identity; inspected paths and coverage gaps; directory classification; owner; before/after mapping; governing contracts; module and consumer impact; security and resource policies; compatibility decision; verification results; unresolved decisions; reviewer and disposition.

Acceptance requires all applicable mandatory checks to pass with evidence: scope authorized, ownership unambiguous, placement justified, affected paths inventoried, integration resolved, compatibility assessed, security reviewed and required verification completed. A blocked check is not a pass. Not-applicable requires justification. A proposed documentation contract may be reviewed independently but MUST NOT be reported as verified executable integration. Escalate contradictions through governance rather than weakening the checks.

## 25. Integration with adjacent specifications

`repository_structure.md` governs repository-level placement; `crate_structure.md` governs package and target boundaries; `component_structure.md` governs component decomposition; `subdirectory_structure.md` governs recursive child responsibilities; `file_structure.md` governs individual file contracts; `module_declarations.md`, `visibility.md` and `public_exports.md` govern Rust integration. This document does not redefine those authorities. When a change affects several contracts, review them together and resolve conflicts before dependent work.

## 26. Final declaration

Directory organization is an engineering contract, not a cosmetic tree. Every admitted directory MUST serve an identifiable owner, preserve semantic and security boundaries, and support verifiable integration and long-term POCO-REAF evolution. No illustrative tree constitutes authorization, implementation evidence or an arbitrary architectural limit.

End of `CONTRIBUTION/structure/directory_structure.md`.
