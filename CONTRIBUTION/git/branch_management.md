# Zamani Branch Management

## 1. Document identity

| Property | Value |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/git/branch_management.md |
| Parent | README.md |
| Authority | ../../AGENTS.md, ../governance/authorization.md |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Status | Proposed normative specification; approval required |
| Scope | All present and future components, human and automated contributors |

## 2. Purpose and ownership

This specification owns branch identity, selection, creation, isolation, synchronization, retirement and recovery. The parent README owns common Git lifecycle and evidence; authorization.md owns permission grants; commit_standards.md owns commit content; pull_requests.md owns PR submission; merge_requirements.md owns final integration; repository_integrity.md owns repository-wide integrity and destructive-operation recovery. Subsequent documents are planned contracts, not assumed approved policies. Root AGENTS sections 64–71 and 73–75 govern. MUST and MUST NOT retain constitutional meanings. Nothing here grants permission or weakens higher authority. Resolve conflicts before mutation.

## 3. Repository reconciliation

The read-only branch listing returned 24 entries and no next page: main, agent/production-hardening, zenith, six docs/ branches and fifteen dependabot/ branches. Main resolved to the baseline above. All returned protected flags were false; effective rulesets, organizational restrictions, required checks and actor permissions were not independently inspected. Treat protection as unknown beyond the returned field. Do not infer that zenith is obsolete or that any branch is safe to delete. CI cancels superseded runs; Docker workflow filters main for branch pushes and PR bases. These are observed configurations, not permission or proof of successful runs.

Repository Manager create_branch previews a docs/<lowercase-slug> branch from the default branch; archive_branch previews a branch at an exact source commit with expected_head; update_pull_request_branch previews synchronization of a same-repository PR. Dry runs do not write; submission to owner approval is not execution. These are connector constraints, not universal naming or architecture rules. If a requested exact baseline cannot be enforced by the available operation, stop or obtain an authorized alternative; never substitute the latest default head silently.

## 4. Identity and lifecycle model

Identify a branch by repository identity, full refs/heads name and observed commit object ID; distinguish local refs, remote tracking refs, actual remote refs, tags, detached HEAD and PR synthetic merge refs. A name is mutable and not an immutable baseline. Record source repository for forks and target repository separately. Use complete object IDs returned by the repository; do not impose a global SHA-1-only architecture (the present connector requires a 40-character SHA for expected_head). Lifecycle: proposed → authorized → created → active → integration-ready → integrated or abandoned → retired. Synchronization and recovery are transitions requiring new evidence. These are procedural labels, not a new global state schema. A branch can support multiple authorized assignments only if their scopes and dependencies are explicitly reconciled. Never infer integration from branch age or naming.

## 5. Selection, naming and authorization

Inspect actual default branch, destination, nested instructions, open assignments, existing refs, effective protections and relevant workflows. Select the authorized base by immutable commit and record its relation to intended integration target. Prefer a cohesive task branch; reuse only when ownership, scope, head and pending changes match. Names SHOULD communicate purpose, e.g. docs/ci-contracts, fix/parser-recovery, feature/target-adapter; examples are not mandatory prefixes or grants. Respect existing automation namespaces and connector constraints. Validate with git check-ref-format --branch for local branch names and provider rules; reject ambiguous, colliding or unsafe names. Avoid secrets, personal data and misleading release labels. Check case-folding and prefix collisions where relevant. No fixed branch count, name taxonomy, age or batch capacity is imposed beyond actual Git/provider constraints. Branch creation, push, sync, force update, archival and deletion are distinct authorized effects; verify grant validity and actual permission before each. Read-only or documentation drafting assignments do not authorize remote creation.

## 6. Baseline inspection and creation

In an authorized local checkout, inspect before changing state:

```sh
git rev-parse --show-toplevel
git rev-parse --verify HEAD
git status --porcelain=v1 --untracked-files=all
git branch --show-current
git worktree list --porcelain
git check-ref-format --branch "$BRANCH"
```

Verify remote identity without logging credentials; an authorized network read may use `git ls-remote --heads "$REMOTE" "refs/heads/$BRANCH"`. A fetch changes local refs and objects and requires appropriate workspace/network scope. Resolve base commit and verify object availability; record exact expected head or absence. Preserve staged, unstaged, untracked and ignored relevant data. Do not switch a dirty shared worktree or automatically stash another person's work. Use an isolated checkout/worktree when approved. For local creation, `git branch "$BRANCH" "$BASE"` creates a ref without switching; verify resulting ref with `git rev-parse --verify "refs/heads/$BRANCH"`. For remote creation use an authorized mechanism with atomic expected-absence semantics where available; if not enforceable, stop on uncertainty. A preflight read alone cannot prevent races. Verify resulting remote head and identity; if mismatched, report and stop rather than overwrite. Never claim a preview created a branch.

## 7. Isolation and concurrent development

Keep a task-specific workspace, explicit base/head and path inventory. Shared dependencies, generated files, manifests, schemas and public interfaces require coordinated ownership; separate branches do not eliminate semantic conflicts. Compare changed paths and contracts, not merely textual overlap. Preserve other contributors' commits and local changes. Never automatically clean, reset, stash, checkout over, or delete unrelated data. Use independent worktrees only with awareness of shared refs, object store and configuration. Record upstream branch and remote explicitly; do not rely on implicit push.default. Treat untrusted fork content, hooks, build scripts and workflows as untrusted execution; isolate credentials and use least privilege. Offline work may prepare local changes against recorded objects; disclose stale remote state and reconcile before submission. Resource budgets are invocation constraints, not architectural limits.

## 8. Synchronization and conflict resolution

Before synchronization, identify exact local head, remote head, target head, merge base, divergence, dirty state, dependent PRs and authorization. Fetch only approved refs; use `git merge-base "$HEAD_ID" "$BASE_ID"` and `git rev-list --left-right --count "$HEAD_ID...$BASE_ID"` after objects are available. Inspect both sides and detect shallow/incomplete history; deepen only with permission. Select fast-forward when applicable; merge or rebase only under applicable policy and authorization. Prefer preserving published history; rebase changes commit identities and invalidates affected approvals and evidence. Do not rebase shared/protected history without applicable authorization; protected history MUST NOT be rewritten. Do not blindly choose ours/theirs, regenerate away changes, or suppress tests. Resolve conflicts against authoritative contracts, consult owners for ambiguity, review full resulting diff, rerun affected checks and revalidate authorization. If unresolved, preserve state and report; abort only the operation you own after verifying effects. For Repository Manager PR sync, verify exact PR head/base before approval and actual resulting state afterward.

## 9. Remote updates and protection

Before push, verify repository, destination full ref, expected remote head, exact proposed commit, scope, permissions and current rules. Prefer normal fast-forward updates; reject non-fast-forward updates by default. A stale read, concurrent update, permission denial or ruleset rejection requires reconciliation, not bypass. If a non-protected history rewrite is explicitly authorized and permitted, use an exact expected-head lease rather than unconditional force; verify server support and preserve recoverable old commit. A lease is concurrency protection, not authorization. Never rewrite protected history, disable protections, impersonate a reviewer or push directly to protected branches without applicable authorization. Do not use broad mirror pushes, wildcard refspecs or implicit multi-ref updates for scoped assignments. Verify remote head after push and distinguish accepted, rejected and uncertain results. On uncertain response, read state before retrying; do not create duplicate refs or commits.

## 10. Integration and verification continuity

A branch is integration-ready only when its exact head, intended base, dependency closure, scoped diff, applicable CI evidence and known limitations are recorded. PR synthetic merge results must identify tested base/head and resulting tree; head-only checks are not proof of integration. Superseded or cancelled CI is not a pass. A base/head change invalidates evidence whose assumptions change; reassess affected matrix and reviews. No branch may hide incomplete functionality behind new feature flags or weaker checks. Preserve Safe Rust, security, compatibility and POCO-REAF contracts across all domains. Branch synchronization is not merge approval; PR creation is not release approval. Final merge decisions belong to merge_requirements.md. Verify actual resulting remote state rather than relying on a status message.

## 11. Retirement, archival and recovery

Before retirement identify branch head, unique commits, open PRs, dependent branches, release references, ownership, retention obligations and authorization. Verify integration by ancestry or reviewed equivalent changes for squash/rebase; do not infer from a closed PR. Preserve required history and evidence; archive only when authorized, at exact expected source head, and verify archived ref. Archival does not authorize source deletion. Delete only the intended ref with current expected-head protection where supported; stop if head advanced or dependencies remain unresolved. Never delete protected or unrelated refs through a bulk cleanup. Local and remote deletion are separate operations. No universal retention duration or automatic age-based deletion. Recover from known commit IDs, authorized archives, reflogs or backups where available; reflogs may expire or be absent. Verify recovered tree and history before creating a recovery ref. Never overwrite a live branch to recover another. Escalate lost history or suspected credential exposure through applicable integrity/security procedures; avoid reproducing secrets in logs.

## 12. Evidence and integration contract

Use parent README evidence conventions; do not introduce a competing schema. Record task, repository, actor or mechanism, authorization reference (not secret), instruction revisions, source and destination refs, immutable base, expected and observed heads before/after, operation, timestamp, tool and outcome, relevant diff/tree identity, protection evidence, conflicts, verification results, remaining risks and recovery references. Record unavailable fields explicitly. Keep actual results separate from proposed operations; map native outcomes to passed, failed, skipped, cancelled, not executed, inconclusive or not applicable. Required missing evidence blocks dependent mutation/integration. Retain evidence under approved privacy and retention policies. Handoff to commit_standards.md includes verified branch/head and scoped changes; to pull_requests.md includes base/head and divergence; to repository_integrity.md includes history and recovery evidence. No new mandatory service, branch registry or hardcoded capacity is introduced.

## 13. Acceptance criteria

Each criterion requires inspectable evidence; failure or missing required evidence blocks the affected operation.

1. Repository identity matches assignment.
2. Applicable instructions are identified by revision.
3. Authorization covers the exact operation and scope.
4. Base commit is resolved and available.
5. Destination ref is unambiguous.
6. Branch name passes actual validation.
7. Existing ref collisions are checked.
8. Expected head or absence is recorded.
9. Effective protections are checked or uncertainty blocks mutation.
10. Unrelated workspace changes are preserved.
11. Concurrent assignments and dependencies are assessed.
12. Creation uses authorized baseline, not an implicit substitute.
13. Actual created head is independently verified.
14. Preview and execution are distinguished.
15. Local and remote states are distinguished.
16. Synchronization records both heads and divergence.
17. Conflict resolution preserves authoritative semantics.
18. Published history is preserved unless a permissible rewrite is explicitly authorized.
19. Protected history is never rewritten.
20. Remote updates reject stale preconditions.
21. Changed head/base triggers affected verification and review reassessment.
22. Cancelled/skipped checks are not represented as passed.
23. Retirement checks unique commits and dependencies.
24. Archival verifies exact source and resulting head.
25. Deletion has separate authorization and current preconditions.
26. Recovery verifies restored identity and preserves unrelated refs.
27. Evidence excludes credentials and reports limitations.
28. No arbitrary architectural branch, contributor or repository capacity is imposed.

## 14. Verification scenarios

| Scenario | Expected result |
|---|---|
| Authorized new branch at known base | Exact resulting head verified |
| Read-only assignment requests remote creation | Block mutation |
| Existing same-name branch at different head | Stop; no overwrite |
| Invalid ref or prefix collision | Reject before creation |
| Default branch advances after planning | Reconcile; no silent substitution |
| Connector cannot enforce requested base | Block or use authorized alternative |
| Dry-run preview succeeds | Report preview only |
| Dirty shared worktree | Preserve changes; isolate or stop |
| Concurrent remote update | Reject stale update and reassess |
| Offline preparation | Record stale state; reconcile before push |
| Fast-forward synchronization | Verify resulting head and affected checks |
| Divergent branch with semantic conflict | Resolve via owner/contracts or block |
| Shallow history hides merge base | Obtain authorized history or mark inconclusive |
| Shared branch rebase without permission | Reject |
| Protected history rewrite request | Reject |
| Authorized permissible rewrite with stale lease | Reject; preserve remote state |
| CI cancelled by newer commit | Not a pass; verify current revision |
| PR closed without integration | Retain branch pending retirement review |
| Squash merge lacks ancestry | Require reviewed equivalent-change evidence |
| Archive source head changed | Reject stale archive |
| Delete request after branch advances | Stop and reauthorize/reconcile |
| Recovery from known archived commit | Verify restored tree; do not overwrite live refs |

## 15. Limitations and approval

This is a proposed documentation contract, not a change to GitHub settings, permissions or workflows. Repository inspection was scoped to root constitution, authorization specification, relevant CI/Docker workflow excerpts, actual branch listing and connector operation descriptions. Effective rulesets, full branch histories, PR dependencies, local worktrees and signing settings were not exhaustively inspected. No Git commands, branch mutations, CI runs or recovery experiments were executed. The examples and lifecycle/evidence procedures are proposed engineering decisions subject to approval; they do not authorize actions. Before implementation reconcile current repository state and approved downstream contracts. No fixed branch count, retention period or connector-specific limitation may become a Zamani architectural ceiling. Preserve all prior documents unchanged.
