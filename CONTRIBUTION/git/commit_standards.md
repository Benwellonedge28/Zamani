# Zamani Commit Standards

## 1. Document identity

| Property | Value |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/git/commit_standards.md |
| Parent | README.md |
| Authority | ../../AGENTS.md; ../governance/authorization.md |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Status | Proposed normative specification; approval required |
| Applicability | All present and future components, human and automated contributors |

## 2. Purpose, authority and ownership

This specification owns commit scope, content, message, identity, authorship, preparation, validation and submission evidence. The parent README owns the common lifecycle; branch_management.md owns branch transitions; governance/authorization.md owns grants; pull_requests.md owns PR submission; batch_management.md owns batch boundaries; repository_integrity.md owns repository-wide recovery. References to later documents describe planned ownership, not approved policy. AGENTS sections 64–71 and 73–75 govern. MUST and MUST NOT retain their constitutional meanings. Nothing here grants permission to write, push, merge, publish, rewrite history or modify protections. Resolve conflicts before mutation.

## 3. Repository reconciliation

The first page of main history pinned to the inspected baseline contains Conventional Commits such as `docs: add Danga master architecture` and `docs: expand Danga core validation specifications`, alongside `Create AGENTS.md`, `Create authorization.md`, `Delete mts.rs` and provider-generated merge messages. The page has a continuation; this is a sample, not a full history audit. Section 68 mandates Conventional Commits. Apply the requirement prospectively; do not rewrite existing history to normalize messages. Provider-generated merge messages require reconciliation with approved merge policy, not an invented blanket exception.

The Repository Manager exposes inspect_commit, list_commit_history and commit_files. The latter previews an atomic commit of 1–12 Markdown files under docs/ on a manager-owned docs/<lowercase-slug> branch, with expected_head and expected_blob_sha (null for creation). Its dry run is not a write; submission for owner approval is not execution. The current contract does not establish support for CONTRIBUTION/ paths. Never route around this restriction by relocating documents or misrepresenting paths. Obtain an authorized compatible mechanism if submission is required. These are current connector limits, not Zamani architecture limits. The root .gitignore was previously inspected in the parent specification; ignore rules are not a credential or integrity boundary.

## 4. Commit identity and scope

A commit records a tree, parent identities, author/committer metadata and message. Identify repository, exact base, expected branch head, proposed tree or complete path/blob/mode inventory, task and resulting commit ID. Distinguish content equality from commit identity: metadata, parents or message changes can produce a different commit with identical file bytes. Use complete object IDs supported by the repository; the present connector's 40-character SHA restriction does not define future object formats. Distinguish local commit, remote ref update, approval preview, approved request and observed execution. A commit MUST express one cohesive engineering purpose with an independently reviewable diff and documented dependency closure. Multiple files may be necessary for atomic correctness; file-by-file preparation does not require one commit per file. No fixed file count, byte count or architectural capacity is imposed. Actual provider limits and authorized task budgets apply. Split only at coherent boundaries; never leave an intermediate commit falsely represented as buildable or complete.

## 5. Conventional Commits and message semantics

Use `type(scope): description` or `type: description`; a breaking change uses `!` before the colon and/or a `BREAKING CHANGE:` footer in accordance with Conventional Commits. `feat` denotes new functionality and `fix` a correction; `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `style`, `chore` and `revert` are illustrative additional types subject to approved repository conventions. Do not classify a semantic change as formatting or a security fix as harmless maintenance. Scope SHOULD identify the affected component or contract, not a machine-specific limit. Description SHOULD be concise, specific and action-oriented; no arbitrary mandatory character cap is introduced. Separate body and footers with blank lines. Body explains why, material behavior, dependencies and verification limitations when relevant; footers may reference actual authorized tasks, issues and breaking-change details. Do not invent issue numbers, approvals, signatures or co-authors. Examples:

```text
docs(contribution): specify commit verification contracts

fix(parser): preserve source spans during recovery

feat(ir)!: revise serialized operation identity

BREAKING CHANGE: consumers must migrate operation identity records
```

Examples are not implementation or permission grants. Breaking changes require approved compatibility assessment, migration and verification; punctuation alone does not authorize them. A revert message identifies the reverted commit and reason, with conflicts or residual effects documented. Do not expose sensitive data in messages, which persist in history. Validate against actual approved tooling when available; do not invent a mandatory hook or global type registry.

## 6. Baseline and workspace preparation

Before staging, inspect exact repository, branch, HEAD, worktree state, applicable nested instructions, task scope, dependencies and existing changes. Use an authorized isolated workspace when necessary. Illustrative read-oriented commands in an existing checkout:

```sh
git rev-parse --show-toplevel
git rev-parse --verify HEAD
git status --porcelain=v1 --untracked-files=all
git diff --stat
git diff --cached --stat
```

Inspect complete relevant diffs and modes, not just statistics. Git status may refresh local index metadata; use appropriate read/workspace permissions. Preserve staged, unstaged, untracked and relevant ignored files belonging to others. Never automatically reset, clean, stash or overwrite shared changes. Resolve shallow history, sparse checkout, submodules, filters and symlink boundaries before claiming complete inspection. Offline preparation records the last observed remote baseline; reconcile before remote submission. A changed head or changed blob requires comparison and revalidation, not silent replacement. Record exact expected absence for new files. If the available interface cannot enforce necessary preconditions, stop or obtain an authorized alternative.

## 7. File preparation and staging

Prepare independent files before dependents using actual design contracts. For each file record purpose, path, prior identity or absence, resulting identity, integration dependencies and applicable checks. Preserve unrelated bytes, encoding, line endings, executable bits, symlink targets and generated-source authority unless an authorized change requires otherwise. Inspect additions, deletions, renames, mode changes and binary changes explicitly; rename detection is heuristic, not proof of semantic continuity. Do not stage broad globs or `git add -A` in a shared workspace. In an authorized isolated index, stage exact reviewed paths using `git add -- "$PATH"`; handle deletions explicitly and review staged content. Git attributes and clean filters may transform bytes; verify staged blobs, not merely working files. Never use forced inclusion of ignored files to bypass policy. A tracked ignored file remains tracked. Deliberate fixture inclusion requires documented necessity and review, not global ignore removal. Do not follow untrusted symlinks outside scope. Verify no unrelated staged changes remain before committing; if present, stop and isolate rather than discarding them.

## 8. Content integrity, dependencies and generated artifacts

Commit source and its necessary contract updates together when required for consistency. Preserve canonical IR ownership, capability boundaries, Safe Rust and POCO-REAF; no commit may conceal broken functionality through feature flags or arbitrary machine ceilings. Manifest and lockfile changes must follow dependency governance; inspect resolved graph, features, source and license effects. Generated artifacts require authoritative inputs, generator identity, reproducible procedure and validation. Do not manually edit generated output unless explicitly permitted. Include generated output only where approved distribution or source policy requires it; otherwise exclude transient build products. Do not commit credentials, private logs, cache files, unrelated binaries or unapproved personal data. Inspect binary assets and nested archives with appropriate tools; absence of textual matches is not proof of safety. Submodule gitlinks and external object pointers require exact referenced identity, availability and authorization; a pointer alone does not establish content integrity. Preserve required notices and license obligations. Unresolved licensing conflicts block affected distribution, not automatically authorize relicensing.

## 9. Verification before commit

Review staged diff against exact base, including `git diff --cached --check`, `git diff --cached --name-status`, `git diff --cached --summary` and complete relevant patches. These checks do not establish correctness or secret absence. Verify staged content against reviewed file identities; ensure tests actually evaluate the proposed tree, not unrelated unstaged fixes. Prefer isolated exact-tree verification or demonstrate equivalence of tested inputs. Execute applicable formatting, linting, compilation, tests, security, compatibility and formal checks under ../ci_cd/ contracts. Record exact command, environment, feature/target matrix, toolchain, inputs, result and limitations. Documentation-only changes still require path, link, authority, consistency and content checks; do not claim Rust tests were run when not applicable or not executed. Required missing, failed, cancelled or inconclusive evidence blocks readiness under applicable policy. Do not weaken checks, add unconditional success, suppress diagnostics or rerun until a failure disappears. Preserve attempts and resolve underlying causes. Local verification is not remote CI success.

## 10. Authorship, signatures and commit execution

Use actual authorized author and committer identities; do not impersonate maintainers, fabricate co-authorship or alter dates to misrepresent history. Attribution of automated assistance follows approved policy and actual contribution; do not invent a sign-off. A Signed-off-by trailer is not a cryptographic signature and may carry a contribution certification; add it only when the signer can legitimately make that certification. Where signing is required, use authorized keys and approved trust policy; verify signature against exact commit and expected signer. A valid signature does not prove correctness or approval. Protect keys and credentials from logs and untrusted hooks. Inspect applicable hooks/configuration before execution; hooks may execute code and mutate files or index. Do not bypass required hooks with --no-verify. In an authorized isolated workspace, commit the reviewed index with an approved message, then inspect actual commit and parent/tree identities. Do not use `git commit -a` or path arguments to bypass reviewed staging. If hooks change the tree, re-evaluate and report; do not silently publish. For connector execution, bind expected head and blob preconditions, exact content and message to the approval. Verify actual execution result and resulting commit independently. A preview, approval request or local commit is not a remote push.

## 11. Submission, concurrency and recovery

Remote submission requires applicable push authorization and branch_management.md preconditions. Verify expected remote head and exact proposed commit; prefer fast-forward updates. A stale head, changed blob, rejected hook, permission denial or ambiguous response requires reconciliation. Read resulting state before retrying; if the intended commit already exists at the expected ref, do not duplicate it. If only some batch commits exist, record exact accepted prefix and reconcile remaining dependency closure. Never force-push or amend published history merely to improve message style; protected history MUST NOT be rewritten. For unpublished commits, amendment or reordering requires appropriate scope, preservation of unrelated changes and renewed verification of changed identities. For published defects prefer an authorized corrective or revert commit, assess dependent changes and verify resulting tree. Reverting does not erase leaked secrets; initiate authorized incident response and credential rotation without repeating the secret. Destructive history remediation belongs to repository_integrity.md and governance; do not execute it automatically. Preserve recoverable state and stop on uncertain authority.

## 12. Evidence and integration contract

Use parent Git lifecycle evidence rather than a competing global schema. Record task and grant reference (not secret), repository, baseline, expected head, actual parent/tree/commit identities, message, author/committer and signature status where applicable, changed path/blob/mode inventory, dependencies, verification outcomes and unexecuted checks, limitations, approval/execution status, remote ref observation and remaining work. For an offline draft record proposed content identities separately from Git object IDs; do not fabricate a commit SHA. Preserve exact bytes and evidence for each prepared file. A digest proves byte identity under its algorithm, not semantic correctness or authorization. Link PR evidence to exact commit range and current base; changes invalidate affected reviews and checks. Keep evidence access-controlled and redact credentials. Retention and resource budgets follow approved policies; no arbitrary architectural limit on commits, paths or history. Handoff to pull_requests.md includes cohesive purpose, authorized scope, exact head/base, changed files, dependency/security/compatibility implications and verification gaps. A completed commit does not imply component readiness, merge or release.

## 13. Acceptance criteria

1. Repository and exact baseline identified.
2. Applicable instructions resolved.
3. Task scope and actual authorization verified.
4. Expected head and prior blob identities or absence recorded.
5. Unrelated workspace changes preserved.
6. Commit purpose cohesive and reviewable.
7. Dependency-first file preparation recorded.
8. Atomic boundary justified.
9. Conventional Commit syntax validated.
10. Message accurately describes semantic effect.
11. Breaking changes identified and authorized.
12. No fabricated issue, approval or attribution.
13. Exact staged paths reviewed.
14. File modes, renames and deletions assessed.
15. Generated source and output contracts preserved.
16. Dependency and lockfile changes reviewed.
17. Credential and sensitive-content checks performed as applicable.
18. Safe Rust and architectural invariants preserved.
19. Applicable verification evaluated against proposed content.
20. Unexecuted and inconclusive checks explicitly recorded.
21. Required hooks and signing policy respected.
22. Actual author and committer identities verified where available.
23. Resulting commit parent and tree verified.
24. Remote submission separately authorized and verified.
25. Stale head or blob conflicts safely rejected or reconciled.
26. Retries do not duplicate commits or discard unrelated changes.
27. Evidence and limitations handed off to PR or next authorized stage.
28. No arbitrary architectural limits or unauthorized history rewriting introduced.

## 14. Verification scenarios

These are required procedural validation cases for an approved implementation or process; they are not executed results.

| Scenario | Expected outcome |
|---|---|
| Documentation-only scoped commit | Conventional docs message; exact path and content verified |
| Semantic correction labeled style | Reject misleading classification |
| Breaking serialized format change | Require compatibility approval and migration evidence |
| Historical non-conventional message | Preserve history; apply prospective policy |
| Unrelated staged file | Stop or isolate without discarding it |
| Dirty shared worktree | Preserve all unrelated changes |
| Generated output without source | Block until provenance and regeneration verified |
| Lockfile changes outside scope | Reconcile or obtain authorization |
| Secret detected in staged content | Block; redact evidence and remediate |
| Ignored but tracked fixture | Preserve unless authorized change requires removal |
| Symlink escapes workspace | Reject out-of-scope access |
| Clean filter changes staged bytes | Compare actual blob and revalidate |
| Tests pass only with unstaged fix | Do not accept as exact-tree evidence |
| Required hook fails | Diagnose; no bypass |
| Required signature missing | Block acceptance under signing policy |
| Connector preview returned | Record preview only; no commit claim |
| Connector rejects CONTRIBUTION path | Stop; use authorized compatible mechanism |
| Concurrent remote head change | Reject stale submission and reconcile |
| Timeout after remote write | Inspect state before retry |
| Published message typo | Preserve history; no unauthorized amend |
| Revert conflicts with dependent changes | Resolve under approved scope and reverify |
| Offline draft without remote access | Record draft and stale baseline; no push claim |

## 15. Limitations and approval boundary

This proposed specification is based on the pinned AGENTS.md, authorization contract, sampled commit history and current Repository Manager tool descriptions. Full history, effective rulesets, signing configuration, hooks, nested attributes, actor permissions and actual connector enforcement were not exhaustively audited. No commit, push, hook, test or recovery operation was executed. The proposed evidence fields, illustrative commit types and procedural validation cases require approval; they do not establish new mandatory infrastructure or override the constitution. No existing source, repository history or workflow is modified by this draft. Subsequent documents must consume this contract without duplicating its ownership. Any unresolved conflict must follow governance before implementation.
