# Zamani — Repository Structure

## 1. Document identification

| Property | Value |
|---|---|
| Document | Repository Structure |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/structure/repository_structure.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/structure/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define repository-level placement and prevent competing roots.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope. A baseline is an identified repository revision.

## 4. Authority and scope

Resolve applicable owner instructions, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility obligations in the established hierarchy. Follow governance conflict resolution. Preserve POCO-REAF, Safe Rust and explicit resource-aware policies. This document does not authorize repository modifications.

---

## 5. Root ownership

Keep repository-wide governance at the root. Preserve the actual CONTRIBUTION/ handbook path; the illustrative CONTRIBUTING/ tree in its architecture document is not authorization to rename it. Root manifests and entry points MUST remain discoverable.

---

## 6. Source and package placement

Inspect src/, crates/ and their actual manifests before choosing a location. A crate is not implied to be a workspace member merely because it is under crates/. Danga placement MUST follow its approved design and manifest.

---

## 7. Repository inventory

Record tracked paths, manifests, entry points, generated outputs, tests, workflows and applicable AGENTS.md files at a pinned commit. Distinguish missing, inaccessible, generated and planned paths.

---

## 8. Structural migration

Provide old-to-new path mapping, consumer inventory, compatibility strategy and rollback plan. Moving files MUST NOT silently change their public module paths or build membership.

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

## 13. Observed repository baseline

The following observations were obtained through Repository Manager at commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. They are evidence of a particular revision, not a permanent directory allowlist.

| Observed path | Structural responsibility | Required qualification |
|---|---|---|
| `AGENTS.md` | Universal engineering constitution | Discover applicable nested instructions before changing any path. |
| `CONTRIBUTION/` | Detailed engineering handbook | Preserve the actual spelling; the proposed tree in ARCHITECTURE.md is not a migration approval. |
| `CONTRIBUTING.md` | Root contributor entry point | Reconcile navigation only under explicit authorization. |
| `Cargo.toml` | Root Rust package and target declarations | No workspace table was present in the inspected manifest. |
| `Cargo.lock` | Resolved dependency record | Presence does not prove offline dependency availability. |
| `.github/workflows/` | CI, Docker, release and security workflows | Inspect workflow contents before asserting enforcement or changing path filters. |
| `benches/compiler_bench.rs` | Declared benchmark source | Presence does not prove successful execution. |
| `crates/danga/docs/` | Danga design and file specifications | Do not infer a functioning crate or workspace membership from documentation. |
| `Dockerfile`, `docker/`, `deny.toml` | Build and policy infrastructure | Inspect consumers and actual configuration before modifying. |

The root manifest declares package `zamani`, library `zamani_compiler` at `src/lib.rs`, binary `zamani` at `src/main.rs`, and feature-gated binaries `zamani-lsp` and `zamani-pkg`. These are manifest declarations, not verified build results. The `lsp` and `buildsystem` features gate the respective binaries; `full` and `omniversal` names do not establish implementation completeness.

Inspection coverage for this revision is partial: the first two snapshot pages, root constitution structural provisions and root manifest were examined. The remaining snapshot pages, nested instructions, source contents and workflow contents require inspection before a repository-wide structural certification.

## 14. Repository inventory procedure

1. Resolve the authorized repository and immutable commit; record the branch separately.
2. Enumerate the tracked tree, following every continuation cursor until completion. Record inaccessible entries and tool truncation.
3. Classify entries by Git mode and role. Distinguish regular files, directories, symbolic links and submodule references; do not follow links outside authorized scope.
4. Retrieve applicable root and nested instructions and all manifests governing affected paths.
5. Build a mapping from physical paths to logical owners, compilation targets, consumers and governing specifications.
6. Compare the proposed tree with the observed tree. Classify every difference as addition, move, deletion, replacement or unchanged.
7. Resolve conflicts and obtain required authorization before executing any change.
8. Repeat the inventory against the resulting revision and compare the expected and actual change sets.

A listing is not a content inspection. A partial listing MUST NOT be represented as complete. A local working tree MUST NOT be assumed identical to a remote snapshot. Record untracked and modified local files separately; never delete them merely to simplify an inventory.

## 15. Placement decision contract

| Proposed responsibility | Placement decision | Rejection condition |
|---|---|---|
| Repository-wide policy | Existing governance root or handbook owner | Competing constitutional authority |
| Compiler implementation | Existing compiler component identified by module and manifest inspection | Parallel compiler root without approved decision |
| Independently maintained package | Approved crate boundary and manifest | Directory name alone used as proof of build membership |
| Component-specific specification | Existing component documentation hierarchy | Duplicated normative contract with conflicting ownership |
| Shared interface | Canonical owning component | Convenience utility directory concealing domain coupling |
| Tests and benchmarks | Existing test or benchmark owner and target | Tests orphaned from applicable execution path |
| Generated artifact | Approved generation and output boundary | Untracked provenance or manual modification of generated source |
| External adapter | Approved integration boundary | External types becoming universal canonical semantics |

If multiple locations appear plausible, identify the semantic owner, dependency direction and consumers. Prefer the existing approved owner. If no owner exists, submit a structural decision proposal; do not create a competing root as an expedient workaround.

## 16. Root and crate integrity

The root package and any independent crate MUST retain distinct manifest authority. Determine workspace membership using actual Cargo configuration and, where authorized and available, `cargo metadata --format-version 1 --no-deps --manifest-path <manifest>`; record the command result and working directory. Do not add a workspace table, path dependency, feature, lockfile or package merely to make a documentation tree appear executable.

Danga's observed documentation includes `crates/danga/docs/DANGA-MASTER-DESIGN.md` and file specifications under `crates/danga/docs/specifications/core/` for error, identity, model and validation. These paths establish a documentation hierarchy only. Implementation placement and dependency direction MUST be reconciled against the approved Danga design and actual manifests before source creation. A documentation-only assignment MUST leave all manifests and executable files unchanged.

## 17. Structural change impact analysis

For each affected path, inspect direct and indirect consumers: Rust module declarations and re-exports, Cargo target paths, path dependencies, feature conditions, documentation links, scripts, workflow path filters, Docker copy instructions, packaging rules, test fixtures and generated-source inputs. Record consumers even when they require no modification. Where a consumer cannot be inspected, mark its impact unresolved rather than assume compatibility.

A move MUST preserve semantic ownership, public compatibility and artifact identity where required. A change in physical location MUST NOT automatically imply a new public namespace. Case-only renames MUST account for case-insensitive filesystems; path separators and encoding MUST be portable within the supported platform contract. No absolute developer-machine paths may enter portable specifications.

## 18. Recursive structure and resource policy

Directory depth, file counts, path traversal work and inventory size MUST NOT be constrained by arbitrary architectural ceilings. Actual filesystem, Git, platform and invocation limits MUST be discovered or explicitly configured. Traversal MUST support cancellation, structured errors and resumable progress where applicable. A resource-limited inventory MUST identify its coverage and continuation state. Symlink cycles and inaccessible paths MUST be handled explicitly. These requirements do not mandate unlimited memory or unbounded execution.

## 19. Structural evidence record

The following is an illustrative review record, not an approved machine serialization format:

```yaml
repository: Benwellonedge28/Zamani
baseline_commit: <resolved commit>
assignment: <authorized scope>
inventory:
  coverage: <complete or partial>
  continuation: <remaining cursor or none>
  inaccessible_paths: []
changes:
  - path: <repository-relative path>
    operation: <add, move, delete, replace>
    owner: <authoritative component>
    governing_contracts: []
    consumers: []
    compatibility_impact: <assessment>
    verification: <pass, fail, blocked, not applicable>
```

Evidence MUST be traceable to actual observations. Do not include credentials or private absolute paths. A missing value MUST remain explicitly unresolved; examples MUST NOT be submitted as completed evidence.

## 20. Verification matrix

| Check | Method | Acceptance condition |
|---|---|---|
| Scope integrity | Compare authorized path set with actual diff | No unauthorized change |
| Ownership | Inspect governing design and module declarations | One authoritative owner per responsibility |
| Inventory coverage | Follow pagination and record failures | Coverage sufficient for the claim made |
| Build membership | Inspect manifests and applicable metadata | Membership established, not inferred |
| Link integrity | Resolve affected relative links against actual tree | No unexplained broken links |
| Portability | Check path casing, separators and platform restrictions | No unsupported path assumptions |
| Migration | Compare old/new consumer mappings | Compatibility preserved or approved migration documented |
| Documentation-only boundary | Inspect complete change set | No executable, manifest or CI changes |

Negative cases MUST include an invented workspace member, a proposed path mistaken for an existing path, a partial inventory reported as complete, an unauthorized manifest edit and a move that breaks a public module path. Each MUST be rejected or explicitly blocked. Compilation, tests and workflow execution are separate evidence and MUST NOT be reported as passed unless actually executed.

## 21. Acceptance and maintenance

Before submission, the contributor MUST establish baseline identity, inspection coverage, applicable authority, canonical ownership, consumer impact, authorized scope and verification evidence. A reviewer MUST reject unresolved mandatory failures. If inspection is blocked, restrict the contribution to claims supported by available evidence and report the remaining work. Structural acceptance does not establish production readiness of the underlying implementation.

Update the observed baseline section when a later authorized structural revision changes its facts. Preserve historical evidence separately from current normative requirements. Changes to ownership, workspace boundaries or constitutional policy require the applicable architectural decision and governance process. This document MUST NOT independently authorize such changes.
