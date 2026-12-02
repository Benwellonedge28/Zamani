# Zamani — Repository Setup

## 1. Document identification

| Property | Value |
|---|---|
| Document | Repository Setup |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/getting_started/repository_setup.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/getting_started/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Establish a traceable repository baseline and safe contribution workspace while preserving existing history, user changes and authorization boundaries.

---

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD denotes an expectation from which departure requires documented justification. MAY denotes permission, not authorization. A baseline is an identified repository revision; an assignment is an authorized scope of work. Readiness is demonstrated capability for that scope, not a claim of universal competence.

## 4. Authority and governing contracts

Contributors MUST resolve the owner's authorized instructions, root `AGENTS.md`, applicable nested instructions, approved architectural decisions, component specifications, file contracts, public interfaces and contribution standards in their established order. Conflicts MUST be referred to the governance procedures rather than silently resolved by convenience. This document does not grant write, publication, merge or deployment authority. All work MUST preserve Program Once, Compile Once, Run Everywhere, Anywhere, Forever (POCO-REAF). First-party implementation MUST follow the Safe Rust policy; exceptions require the approval and evidence prescribed by the constitution.

---

## 5. Canonical identity

The canonical repository is `https://github.com/Benwellonedge28/Zamani`. Verify owner, repository, remote and default branch from actual repository metadata. A local folder name is not proof of identity. Forks MUST identify their upstream separately.

---

## 6. Clone and inspect

For an authorized local checkout, the following commands illustrate initial inspection:

```sh
git clone https://github.com/Benwellonedge28/Zamani.git
cd Zamani
git remote -v
git status --short --branch
git rev-parse HEAD
git remote show origin
```

Do not embed credentials in clone URLs. For an existing checkout, inspect it instead of cloning over it. Shallow or sparse checkouts MUST disclose omitted history or paths.

---

## 7. Fork and remote configuration

Where a fork is required, verify the fork owner and upstream identity before configuring remotes. Fetching and pushing MUST be treated as separate operations. Never redirect a remote or change shared configuration without authorization. Inspect remote URLs without exposing embedded secrets.

---

## 8. Baseline and working tree integrity

Record the full commit SHA, branch, remote identity and working tree status. Identify staged, unstaged and untracked changes. Preserve changes not created by the assignment. Do not reset, clean, stash or overwrite another contributor’s work without explicit authorization.

---

## 9. Instruction and component inspection

Resolve root and nested AGENTS files for every target path. Inspect component contracts, module declarations, manifests, public interfaces, relevant tests and workflows. Repository-wide work requires repository-wide inspection. Continue paginated retrieval and report inaccessible or binary content; never claim unread content was inspected.

---

## 10. Branch preparation

Discover the actual contribution target and branch naming policy. Create a new branch from the reviewed baseline only when authorized. Verify branch identity before committing. Branch creation does not authorize pushing or merging. Avoid force pushes and history rewriting unless separately approved.

---

## 11. Synchronization and conflicts

Fetch authorized remote updates and compare the new base with the reviewed baseline. Re-resolve instructions and affected contracts after changes. Stop on conflicts involving scope, semantics or user changes. Never automatically choose one side of a conflict without understanding its consequences.

---

## 12. Connector-based workflows

When using a repository connector instead of a checkout, pin reads to a commit SHA, record blob identities, inspect complete pagination and use expected-head and expected-blob preconditions where supported. A connector preview is not a commit. Verify actual resulting commit and pull request independently after approval.

---

## 13. Submission integrity

Review the exact changed paths and diff before submission. Reject unrelated formatting, generated files, secrets and scope expansion. Preserve Markdown bytes when submitting previously approved documents. Verify the remote commit contents against the prepared artifact.

---

## 14. Repository access assessment

Before acquisition, establish whether the assignment requires public read access, authenticated read access, local execution or remote mutation. Record the actual capability and the authorization separately. A contributor with read-only access MAY prepare a local documentation artifact but MUST NOT report a remote change. Authentication failure MUST NOT be resolved by borrowing credentials, weakening access controls or switching to an unapproved repository. Verify access to required submodules and dependency sources independently.

---

## 15. Baseline selection procedure

Resolve the intended integration branch using repository metadata and owner instructions. Obtain its full commit identifier. Inspect the commit and its parent relationship where history matters. Record the selected revision before reading design contracts. All subsequent reads SHOULD use that immutable revision. If the branch advances, retain the original evidence and reconcile against the new revision before submission. A branch name alone is insufficient because its target can change.

---

## 16. Local checkout acquisition

Choose a destination that does not contain unrelated work. Confirm storage and filesystem capabilities under `environment_setup.md`. Clone from the verified canonical repository or authorized fork. Inspect the resulting remote configuration, current branch and commit. Do not automatically execute repository scripts, hooks or dependency installation as part of acquisition. If acquisition is interrupted, inspect the partial directory before retrying; never recursively delete an unknown destination.

---

## 17. Read-only inspection commands

The following commands are illustrative for an existing Git checkout. They do not authorize network access or mutations.

```sh
git rev-parse --show-toplevel
git rev-parse --verify HEAD
git status --porcelain=v1 --branch
git diff --stat
git diff --cached --stat
git ls-tree -r --name-only HEAD
```

Inspect actual diff contents where relevant, not merely statistics. Redact credentials and sensitive local paths from evidence. A successful command proves only its observed result; it does not prove complete repository readiness.

---

## 18. Working tree ownership

Classify each existing modification as assignment-owned, pre-existing user work, generated output or unresolved ownership. Unresolved ownership MUST be treated as protected. Where the intended file overlaps protected changes, stop that edit and obtain a reconciliation decision. An isolated checkout or worktree MAY permit independent work when authorized. Never use a clean status from another checkout as evidence that the original workspace is clean.

---

## 19. Sparse, shallow and partial acquisition

Record omitted paths, history and unavailable objects. Sparse acquisition MAY satisfy a narrowly scoped assignment only when governing instructions and dependency boundaries remain accessible. Shallow history is insufficient for tasks requiring ancestry, historical compatibility or regression investigation unless the missing history is obtained. Partial clone object retrieval MUST respect network and resource policies. Repository-wide inspection MUST NOT be certified from an incomplete tree.

---

## 20. Submodules and external repositories

Inspect tracked submodule declarations before initialization. Verify each required external repository, pinned revision and authorization. A submodule is a separate repository boundary; parent access does not imply write authority. Do not update pinned revisions during documentation-only work. Missing submodule contents MUST be reported if they affect the assignment. Apply equivalent provenance requirements to externally acquired source trees.

---

## 21. Instruction discovery algorithm

For every intended path, enumerate ancestor directories from repository root to its parent. Retrieve applicable instruction files at the selected revision, including root `AGENTS.md`. Resolve their scope using the constitutional hierarchy. Record missing, inaccessible and conflicting instructions distinctly. For a new path, inspect existing ancestor directories and the approved design that authorizes its creation. Do not infer permission from an absent nested instruction file.

---

## 22. Inspection inventory and coverage

Build an inventory from the actual tree, including tracked documentation, manifests, module declarations, source, tests and workflows. For each relevant entry record whether it was retrieved fully, partially, not applicable or inaccessible. A directory listing is evidence of names, not file contents. Inspect binary assets with appropriate authorized methods where their contents matter. Continue pagination until exhaustion. Record the reason for any exclusion and its effect on readiness.

---

## 23. Repository-specific contract discovery

Inspect the root manifest and applicable component manifests to establish actual crate boundaries, features and targets. Follow module declarations and public exports to identify integration surfaces. Consult approved design documents before inferring ownership from directory names. The illustrative tree in `AGENTS.md` is not evidence that a path exists. For documentation assignments, compare the existing handbook inventory and sibling documents before introducing a new document.

---

## 24. Branch and worktree preparation

Create a contribution branch only when authorized and only from the reviewed base. Verify that the selected name does not unintentionally reuse an existing branch. Where a worktree is used, verify its path, branch and shared repository identity. Do not switch branches in a workspace containing unrelated modifications if doing so could disturb them. Record branch creation separately from push authorization.

---

## 25. Synchronization procedure

Fetch only approved remotes. Compare the reviewed base and newly observed target using commit ancestry and affected paths. Classify divergence as unrelated, affecting instructions, affecting contracts, or affecting the proposed change. Re-read affected files and repeat relevant verification. Do not automatically merge or rebase merely because a branch is behind. The chosen integration strategy MUST preserve history and comply with repository policy.

---

## 26. Conflict and stale-base handling

If the expected head or blob differs from the observed value, stop the affected write. Preserve the prepared artifact and record both revisions. Determine whether the discrepancy is an independent edit, a changed requirement or an overlapping change. Resolve conflicts through applicable governance procedures. Recompute the diff against the reconciled baseline. Never retry a stale write by removing its preconditions.

---

## 27. Repository Manager operation contract

An automated contributor MUST discover actual supported operations before use. Establish repository identity, immutable read revision, assignment scope, allowed paths and permitted operations. For paginated or chunked reads, retain offsets and verify completion. Before a mutation, confirm approval applies to the exact assignment and current baseline. After mutation, retrieve the resulting commit and compare intended paths and contents. An approval request, preview or queued operation is not evidence of a successful write.

---

## 28. Documentation artifact staging

A local archive MAY stage individually prepared documents when remote submission is not authorized or available. Archive entries MUST use exact repository-relative paths. Reject duplicate entries, absolute paths and parent traversal. Verify that files outside the authorized edit remain byte-identical. Record the archive inventory and distinguish local artifact verification from repository integration. Existing repository documents MUST NOT be overwritten merely because an archive contains similarly named entries.

---

## 29. Credential and remote security

Use approved credential storage and least-privilege access. Never place tokens in Markdown, command transcripts, archive names, committed configuration or remote URLs. Inspect output before sharing it. If a credential is exposed, stop affected operations and follow authorized revocation and incident procedures. Verify remote identity before sending credentials or source material. Do not disable transport verification to overcome connectivity errors.

---

## 30. Offline repository readiness

An offline checkout MAY support work against a recorded baseline if required files and dependencies are available. Record the last verified remote revision and the absence of current remote status. Do not claim the checkout is current. Before remote integration, reconnect through an authorized channel, reconcile the target revision and repeat affected checks. Offline preparation does not grant permission to publish.

---

## 31. Pre-submission comparison

Compare the complete proposed change against the reviewed base. Verify path scope, content, file modes, renames and deletions. Documentation-only work MUST contain no executable source, manifest, feature or workflow modifications. Confirm each document is individually reviewed and that batch size matches authorization. If exact byte preservation is required, compare file digests or bytes rather than rendered Markdown. Do not stage unrelated changes.

---

## 32. Readiness evidence record

The following illustrative record defines information to retain, not a required new file format.

```yaml
repository: Benwellonedge28/Zamani
baseline_commit: <observed full SHA>
branch: <observed branch>
access: <observed capability>
authorized_paths: []
inspected_paths: []
partial_reads: []
inaccessible_paths: []
protected_changes: []
conflicts: []
verification_results: []
submission_authorization: <observed status>
```

Evidence MUST distinguish observations from planned actions. Do not populate unavailable fields with invented values. Sensitive values MUST be omitted or redacted.

---

## 33. Repository readiness gates

| Gate | Evidence | Failure response |
|---|---|---|
| Identity | Verified owner and repository | Stop acquisition |
| Baseline | Full observed commit SHA | Stop baseline-dependent work |
| Instructions | Applicable files retrieved | Resolve missing or conflicting rules |
| Scope | Authorized paths and operations | Stop out-of-scope changes |
| Integrity | Protected changes identified | Isolate or reconcile |
| Coverage | Required files fully inspected | Retrieve missing evidence |
| Submission | Current base and valid approval | Retain local artifact |

A gate MAY be not applicable only with a recorded reason. Partial readiness MUST identify exactly which work may proceed.

---

## 34. Prohibited practices

Contributors MUST NOT fabricate repository paths, commit identifiers, inspection results or pull requests; overwrite user changes; bypass protected branches; silently redirect remotes; remove stale-write safeguards; conceal partial retrieval; commit secrets; or treat a local ZIP as proof of a remote update. No arbitrary maximum repository size, file count or history depth SHALL be introduced. Resource restrictions MUST derive from actual configuration, capabilities or security requirements.

---

## 35. Integration with onboarding and governance

`prerequisites.md` owns capability assessment; `environment_setup.md` owns environment preparation; this document owns repository acquisition and integrity; `toolchain_setup.md` owns toolchain preparation; `first_contribution.md` owns the transition into authorized contribution. The existing governance documents retain authority over authorization, architectural decisions, conflicts and amendments. Planned sibling documents MUST be identified as planned until their presence is verified. No procedure here overrides root or nested instructions.

---

## 36. Acceptance criteria

- [ ] Canonical identity and intended target verified.
- [ ] Immutable baseline recorded.
- [ ] Applicable instructions and contracts inspected.
- [ ] Retrieval coverage and limitations recorded.
- [ ] Protected changes preserved.
- [ ] Branch and remote operations separately authorized.
- [ ] Stale-base and conflict procedures applied where needed.
- [ ] Proposed changes match authorized paths and operation type.
- [ ] Verification evidence is traceable and secrets are excluded.
- [ ] Remote integration, if performed, independently verified.

Unmet mandatory criteria MUST block dependent work. Local preparation MAY remain valid within explicitly documented limitations.

---

## 37. Maintenance and final declaration

Review this procedure when repository topology, governance, integration tooling or access policies change. Revision-specific observations MUST be refreshed before reuse. Changes to governance require the applicable amendment procedure. Repository readiness is an evidence-based state, not a consequence of cloning or authentication. All contributors MUST preserve repository integrity, authorization boundaries and the POCO-REAF objective.

---

End of `CONTRIBUTION/getting_started/repository_setup.md`.

---

