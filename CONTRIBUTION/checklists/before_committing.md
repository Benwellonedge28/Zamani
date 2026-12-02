# Zamani — Before Committing Checklist

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/checklists/before_committing.md` |
| Parent | [Checklist governance](README.md) |
| Authority | Root `AGENTS.md` and applicable approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All present and future components and contributors |

## 2. Purpose and boundaries

Evaluate the exact candidate before creating a commit. A commit records a change; it does not establish integration, production readiness, permission to push, or permission to merge. This checklist consumes [commit standards](../git/commit_standards.md), [repository integrity](../git/repository_integrity.md), [authorization](../governance/authorization.md), [quality gates](../quality/quality_gates.md), [evidence requirements](../agents/evidence_requirements.md) and [before integration](before_integration.md). It does not establish a new runtime schema, approval mechanism or semantic authority. Documentation-only assignments MUST NOT expand into source implementation.

## 3. Constitutional reconciliation

AGENTS sections 65 and 68 require applicable verification, identified baselines, preservation of unrelated changes, meaningful branch names, scoped commits, Conventional Commits, changed-file verification, repository protections and relevant history preservation. Unauthorized force pushes, protected history rewriting, unrelated deletion, discarding others' changes, committed credentials, unnecessary build artifacts, unexamined file moves and unauthorized direct protected-branch pushes are prohibited. Section 71 separates read, write, commit and merge permissions. Section 69 governs subsequent PR evidence, not commit authorization. Resolve applicable nested instructions and approved decisions before staging. Never reinterpret an inconvenient requirement as optional.

## 4. Evaluation record

Record assignment, repository identity, actual branch or detached state, immutable base commit, expected parent, candidate tree identity, effective instructions, authorized paths and operations, approval evidence reference, evaluator, toolchain, environment, and evaluation time. For each obligation record applicability, exact evidence location and identity, outcome, unresolved issue, responsible owner and required resolution. Use governance outcomes: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. A justified not-applicable determination requires a scope-based explanation; skipped and unexecuted mandatory checks do not pass. Protect sensitive evidence and retain failed attempts. Record offline archive identity separately from Git identity. Never invent a commit SHA for an archive.

## 5. Assignment, permission and baseline obligations

| ID | Mandatory question | Required evidence |
|---|---|---|
| BC-01 | Is the assignment and exact commit purpose identified? | Assignment reference, intended deliverable and scope |
| BC-02 | Is commit creation authorized through the applicable mechanism? | Verified grant covering operation, repository and paths; current validity |
| BC-03 | Is the repository and intended branch identified? | Repository identity, actual ref and expected parent; detached state explicitly reconciled |
| BC-04 | Are instructions and architectural decisions current? | Root and nested instruction revisions, applicable contracts, resolved conflicts |
| BC-05 | Is the baseline reconciled with pending changes? | Working-tree/index status, relevant remote state where applicable, ownership of unrelated edits |
| BC-06 | Is the complete candidate inventory within scope? | Exact paths, operations, old/new identities, reasons and affected components |

Read permission does not authorize staging, writing or committing. A grant for one branch or path does not imply another. Revalidate authorization and expected parent immediately before mutation. A client-side preflight is not an atomic concurrency guarantee. Where the mechanism cannot enforce required preconditions, stop and obtain an authorized compatible method.

## 6. Candidate construction and preservation

| ID | Mandatory question | Required evidence |
|---|---|---|
| BC-07 | Are unrelated staged, unstaged and untracked changes preserved? | Before/after inventory and isolation method |
| BC-08 | Does the staged tree contain exactly the intended changes? | Full staged diff, path/mode inventory and candidate identity |
| BC-09 | Are additions, deletions, renames and generated files justified? | Old/new path mappings, ownership, generation source and integration impact |
| BC-10 | Are binary files, symlinks and submodule changes reviewed where applicable? | Object identities, mode changes, provenance and boundary review |
| BC-11 | Are dependencies and lockfile changes necessary and approved? | Manifest diff, dependency review and resolution evidence |
| BC-12 | Are secrets and unnecessary artifacts excluded? | Candidate-specific security inspection and justified artifact inventory |

Use read-only Git inspection where available: `git rev-parse --show-toplevel`, `git rev-parse --verify HEAD`, `git status --porcelain=v1 --untracked-files=all`, `git diff --cached --name-status`, `git diff --cached --summary`, `git diff --cached --check` and full staged diff. These examples are not permission grants. Inspect path quoting, file modes and binary changes; a textual diff alone is insufficient. Stage only authorized paths in an appropriately isolated index. Do not use broad staging, destructive reset, clean, stash or automatic conflict resolution to conceal unrelated work. Do not assume ignored files are safe or tracked files disposable. Review generated output against its authoritative generator. If staging or hooks change the candidate, invalidate affected evidence and re-evaluate.

## 7. Architecture, semantics and safety

| ID | Mandatory question | Required evidence |
|---|---|---|
| BC-13 | Does each change satisfy its applicable file or documentation contract? | Contract-to-change mapping and explicit incomplete obligations |
| BC-14 | Are canonical ownership and dependency boundaries preserved? | Interface and dependency analysis; module registration where applicable |
| BC-15 | Are compatibility and semantic effects understood? | API/schema/version impact, migration and compatibility evidence |
| BC-16 | Is Safe Rust and security policy preserved? | Applicable lint policy, dependency exposure, trust-boundary review and authorized exceptions if any |
| BC-17 | Are resource, cancellation and error contracts preserved? | Relevant resource policies, failure-path tests and accounting evidence |
| BC-18 | Are privacy, sovereignty and POCO-REAF preserved? | Data-flow review, capability negotiation, offline behavior and semantic preservation evidence |

Do not duplicate authoritative IRs, introduce arbitrary universal resource ceilings, silently truncate values, hide errors or add unauthorized telemetry or remote-disable mechanisms. Physical capacities and invocation budgets MUST derive from validated capabilities and policy. Safe Rust restrictions remain effective; an exception cannot override a crate-level prohibition. For documentation changes, assess normative conflicts, path references, examples and unsupported claims instead of pretending source tests establish documentation correctness. For domain-specific changes, select appropriate independent mathematical or operational oracles: quantum simulation does not establish physical device behavior, HDL simulation does not establish timing closure, and distributed unit tests do not establish partition recovery. Preserve declared semantics across compatible targets, not fictional universal hardware availability.

## 8. Verification and candidate binding

| ID | Mandatory question | Required evidence |
|---|---|---|
| BC-19 | Is the applicable verification matrix identified? | Actual workflow and component requirements at the candidate baseline |
| BC-20 | Were required checks performed on the exact candidate? | Commands, environment, feature/target selection, exit status, logs and tree identity |
| BC-21 | Are failures and unexecuted checks accurately recorded? | Raw outcomes, causal analysis, outstanding work and gate disposition |
| BC-22 | Are regressions and affected unchanged consumers considered? | Impact analysis, regression tests and integration evidence |
| BC-23 | Is the complete change set reviewed? | Review record, findings, resolutions and independent review where required |

The constitutional baseline includes, where applicable:

```sh
cargo fmt --all -- --check
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test --all
cargo build --release
```

Use `cargo doc`, `cargo test --doc`, feature-specific checks, workspace-specific commands when configured, security audits and formal verification where required. Actual repository workflows determine the required matrix. A passing test against unstaged fixes is not evidence for the staged candidate. Use an authorized isolated realization of the candidate tree when necessary. Record generated inputs, dependency resolution, compiler versions and relevant external conditions. Do not weaken assertions, disable checks, suppress legitimate failures or bypass hooks to obtain success. A failed or missing mandatory gate blocks the applicable transition; a separately authorized intermediate checkpoint may only be recorded where governing policy permits it, with outstanding obligations explicit and no readiness claim.

## 9. Commit message and identity

| ID | Mandatory question | Required evidence |
|---|---|---|
| BC-24 | Is the message a truthful Conventional Commit? | Proposed message and actual diff correspondence |
| BC-25 | Are authorship, attribution and signing accurate? | Actual configured identity, consent and signing policy evidence where applicable |
| BC-26 | Is the commit cohesive and consistent with authorized batching? | File grouping, dependency order and assignment scope |

Use `type(scope): description` or `type: description` according to commit standards. Explain non-obvious rationale, compatibility impact and breaking changes in the body/footer where relevant. Do not invent issue references, co-authors, signatures or sign-offs. Do not rewrite history merely to normalize historical messages. Preserve individual-file preparation and verification evidence even when an authorized batch is committed together. A connector batch limit is not an architectural limit; never silently split or relocate work to circumvent approval.

## 10. Final preflight and transition

| ID | Mandatory question | Required evidence |
|---|---|---|
| BC-27 | Are candidate identity, expected parent, permission and gates still valid? | Immediate preflight and current approval status |
| BC-28 | Is post-commit verification and handoff defined? | Expected parent/tree/message, verification method and separate push/PR boundary |

Evaluate all applicable obligations before execution. If the index, parent, effective instructions, scope, approval or relevant environment changes, revalidate affected conclusions. The pre-commit result permits only the transition allowed by the governing quality and authorization contracts. A dry run or approval request is not execution. The Repository Manager contract previously inspected in commit standards limits its managed commit operation to Markdown under `docs/`; support for `CONTRIBUTION/` is not established by that contract. Reinspect current capability before use; do not move these files to bypass it.

## 11. Post-commit verification and failure handling

After authorized execution, inspect the actual resulting commit identity, parent, tree, message, changed paths and relevant status. Compare with the approved candidate; account for hook effects. If the response is lost, reconcile actual repository state before retrying. Do not assume failure means no mutation. Preserve evidence of unexpected effects, stop dependent operations, and seek authorized remediation. Do not automatically amend, reset, revert, force-push or delete branches. A local commit is not proof of remote publication. A remote commit is not proof of PR creation, merge or release. Record actual state and limitations independently. Re-evaluate later transitions against their own checklists.

## 12. Blocking conditions and escalation

Block when authorization is absent, expired, revoked or mismatched; repository or parent identity is unresolved; unrelated changes cannot be isolated; candidate inventory is incomplete; a mandatory contract or gate fails; sensitive content is present; compatibility impact is unresolved; required evidence is missing; or tool capability cannot enforce the approved operation. Record the exact condition, affected paths, evidence, owner, consequence and resolution prerequisite. Do not invent approval, mark skipped checks passed, or weaken governing requirements. Preserve legitimate work without performing unauthorized recovery. Escalate architectural conflicts through governance and technical failures through their owning component. Revalidate only evidence whose assumptions remain demonstrably unchanged.

## 13. Acceptance criteria

Each BC identifier is a local procedural reference, not a global registry. Acceptance requires the following observable conditions:

- **AC-01 (BC-01):** Assignment and purpose match the authorized deliverable.
- **AC-02 (BC-02):** Actual grant covers commit creation and remains valid.
- **AC-03 (BC-03):** Repository, ref and expected parent are unambiguous.
- **AC-04 (BC-04):** Effective instruction revisions and conflicts are recorded.
- **AC-05 (BC-05):** Pending changes and baseline are reconciled.
- **AC-06 (BC-06):** Every changed path and operation is authorized.
- **AC-07 (BC-07):** Unrelated changes remain byte-identical or otherwise demonstrably preserved.
- **AC-08 (BC-08):** Reviewed candidate identity matches the exact staged tree.
- **AC-09 (BC-09):** Moves, deletions and generated changes have verified justification.
- **AC-10 (BC-10):** Non-text object and mode changes have appropriate evidence.
- **AC-11 (BC-11):** Dependency changes have necessity, compatibility and security review.
- **AC-12 (BC-12):** No detected secret or unjustified artifact remains in the candidate.
- **AC-13 (BC-13):** Applicable file contracts are mapped to evidence and outstanding obligations.
- **AC-14 (BC-14):** Canonical ownership and module/dependency boundaries are preserved.
- **AC-15 (BC-15):** Compatibility effects and required migrations are explicit.
- **AC-16 (BC-16):** Applicable Safe Rust and security requirements are satisfied.
- **AC-17 (BC-17):** Resource, error and cancellation behavior is verified where relevant.
- **AC-18 (BC-18):** Privacy and semantic portability requirements are preserved.
- **AC-19 (BC-19):** Actual required check matrix is recorded.
- **AC-20 (BC-20):** Executed checks are bound to the exact candidate and conditions.
- **AC-21 (BC-21):** Failed, skipped and unexecuted checks are not represented as passed.
- **AC-22 (BC-22):** Affected consumers and regressions are assessed.
- **AC-23 (BC-23):** Required review findings are resolved or explicitly blocking.
- **AC-24 (BC-24):** Commit message accurately describes the scoped change.
- **AC-25 (BC-25):** Attribution and signing claims are verifiable.
- **AC-26 (BC-26):** Grouping respects authorized batch and dependency boundaries.
- **AC-27 (BC-27):** Final preflight detects invalidated assumptions and blocks stale execution.
- **AC-28 (BC-28):** Post-commit reconciliation and separate publication boundaries are defined.

## 14. Verification scenarios

These are proposed checklist evaluation tests, not executed results. Exercise them using isolated fixtures or authorized test repositories; never induce destructive failures in a live repository.

| Scenario | Expected outcome |
|---|---|
| Expired approval | Block commit; request valid authorization. |
| Wrong repository | Block before staging or mutation. |
| Parent changed after review | Reconcile and revalidate affected evidence. |
| Unrelated staged edit | Isolate authorized candidate without discarding the edit. |
| Untracked user file | Preserve it; exclude unless explicitly authorized. |
| Unexpected symlink | Inspect target semantics and mode; block unresolved risk. |
| Generated output differs | Verify authoritative generator and reproducibility. |
| Unauthorized lockfile change | Block and obtain scoped resolution. |
| Credential in staged content | Block; restrict evidence and seek authorized remediation. |
| Tests passed only with unstaged fix | Reject evidence for staged tree; verify exact candidate. |
| Required CI check skipped | Record skipped; do not mark passed. |
| Hook mutates candidate | Invalidate affected review and test evidence. |
| Breaking API without migration | Block unresolved compatibility obligation. |
| New fixed qubit ceiling | Reject arbitrary architectural restriction. |
| Unsafe code conflicts with crate forbid | Block; no checklist exception overrides lint policy. |
| Hidden telemetry added | Block and escalate security violation. |
| Documentation-only task includes source edits | Exclude unauthorized changes without destroying user work. |
| Misleading commit message | Correct proposed message before execution. |
| Fabricated co-author | Remove unsupported attribution; verify actual identity. |
| Connector rejects CONTRIBUTION path | Stop; obtain compatible authorized mechanism. |
| Commit response lost | Inspect actual state before any retry. |
| Commit succeeds but push not authorized | Report local commit only; do not push. |

## 15. Reporting, integration and limitations

Consume the preceding integration checklist and pass the verified commit record to `before_pull_request.md` when that activity is authorized. Report all eighteen AGENTS section 81 fields: Assignment; Repository; Base commit; Components inspected; Files inspected; Applicable instructions; Files created; Files modified; Files deleted; Design contracts satisfied; Verification performed; Verification results; Unexecuted checks; Known limitations; Outstanding work; Commit; Pull request; Repository verification status. Distinguish prepared candidate, authorized execution, observed commit and verified remote state. Record not applicable fields explicitly.

This document was prepared against scoped retrieval of AGENTS sections 65 and 68–69 and relevant portions of the cumulative archive checklist governance, commit standards and before-integration specifications. The local identifiers, table layout and scenario organization are proposed editorial decisions. Exhaustive repository inspection, independent review, live commit execution, connector mutation, executable checklist enforcement, compilation, CI, security scanning and hardware testing were not performed. No claim of production readiness or remote modification is made.
