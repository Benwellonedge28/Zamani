# Zamani — Before Pull Request Checklist

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/checklists/before_pull_request.md` |
| Parent | [Checklist governance](README.md) |
| Authority | Root `AGENTS.md` and applicable approved subordinate contracts |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Status | Proposed normative specification; approval required |
| Applicability | All present and future components and contributors |

## 2. Purpose and boundaries

Evaluate the exact proposed pull request before submission. Consume [pull request standards](../git/pull_requests.md), [PR template](../templates/pull_request.md), [quality gates](../quality/quality_gates.md), [authorization](../governance/authorization.md), [code review](../git/code_review.md), [merge requirements](../git/merge_requirements.md), [before committing](before_committing.md) and [completion reporting](../agents/completion_reporting.md). Those authorities retain their responsibilities. This checklist does not grant permission, define a provider API, replace review or authorize merge. A draft may expose incomplete work for authorized review but MUST NOT waive security, confidentiality or scope restrictions.

## 3. Constitutional reconciliation

AGENTS sections 68–71 require scoped Conventional Commits, preservation of unrelated changes and history, identified baselines, verification, actual approval and cohesive reviewable PRs. Section 69 requires purpose, authorized scope, base revision, affected components, changed files, architectural implications, dependency changes, compatibility implications, security implications, verification performed, verification not performed, known limitations and remaining work. All thirteen categories MUST be present. Section 70 requires the full sixteen-stage workflow; prior familiarity does not waive inspection. Section 71 separates read, write, commit and merge authority. Sections 76–79 distinguish design, file, component and production readiness. No checklist result establishes any stronger claim than its evidence supports.

## 4. Evaluation record

Record assignment, repository, actual remote identity, target branch and immutable base, source repository and branch, exact head commit, comparison base, candidate tree, effective instructions, authorized paths and operations, grant reference, evaluator, time, environment and proposed draft status. For every obligation below record applicability, evidence reference, observed outcome, reason, owner and blocking consequence. Use canonical verification outcomes: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. A mandatory applicable obligation without sufficient evidence blocks its transition. Not applicable requires an evidence-based reason. A checkbox is a navigation aid, not evidence. Never store secrets in the record. Preserve previous evaluations and invalidate affected conclusions when identity, scope, policy or evidence changes.

## 5. Assignment, authority and identity

| ID | Checklist obligation | Required evidence |
|---|---|---|
| PR-01 | Confirm assignment purpose and deliverables | Authorized assignment and exact intended effects |
| PR-02 | Resolve effective instructions | Root and nested instructions, approved decisions, conflict disposition |
| PR-03 | Verify submission authorization | Actual grant covering repository, branches, scope and operation |
| PR-04 | Identify repository and target | Remote identity, target ref and observed immutable base |
| PR-05 | Identify source candidate | Source repository, ref, exact head and tree; verified commit history |
| PR-06 | Reconcile current state | Fresh remote observations, pending changes and existing PR search |

A local archive is not a remote branch. A local commit is not proof of push. A remote-tracking ref may be stale. Identify forks and stacked branches explicitly; do not substitute the default branch for an authorized target. Compare the exact intended base and head; distinguish merge-base diff from a prospective integration tree. If target advancement changes the effective comparison, repeat affected checks. No implicit synchronization, rebase, force push or scope expansion is permitted.

## 6. Change inventory and architecture

| ID | Checklist obligation | Required evidence |
|---|---|---|
| PR-07 | Verify commits and their provenance | Commit IDs, parent relationships, scoped messages and actual tree |
| PR-08 | Enumerate complete changes | Added, modified, deleted, renamed, generated and binary paths; modes and submodule changes where relevant |
| PR-09 | Reconcile authorized scope | Every changed path and effect mapped to assignment; unrelated changes excluded |
| PR-10 | Verify architectural ownership | Canonical interfaces, component contracts, dependency directions and affected consumers |
| PR-11 | Assess dependency changes | Manifest and lockfile diff, necessity, licenses, transitive exposure and offline availability |
| PR-12 | Assess compatibility | API, language semantics, IR, schema, artifact, configuration and migration impact |

Review the entire candidate, not merely the last commit or a generated summary. Inspect affected unchanged interfaces. A rename is not proof of semantic equivalence. Do not invent module registrations, dependencies or available features. Preserve canonical ZUIR and domain authorities; do not duplicate representations. POCO-REAF means preserving specified semantics on compatible targets, not promising unlimited physical resources. Record justified capability and policy constraints instead of arbitrary universal ceilings. Documentation-only assignments MUST NOT introduce implementation changes. If a necessary correction exceeds scope, request authorization before including it.

## 7. Safety, security and resource integrity

| ID | Checklist obligation | Required evidence |
|---|---|---|
| PR-13 | Verify Safe Rust and trust boundaries | Applicable lint policy, unsafe exposure review and approved exceptions where permitted |
| PR-14 | Verify confidentiality and security | Secret review, threat implications, permissions, input validation and restricted evidence handling |
| PR-15 | Verify resource and failure contracts | Resource policies, cancellation, concurrency, errors and recovery evidence |
| PR-16 | Verify generated and distributed artifacts | Authoritative generation inputs, reproducibility, integrity and publication eligibility |

Root crate prohibitions cannot be overridden by a PR description. Review dependency unsafe exposure separately from first-party safety. Do not expose credentials in commits, logs, screenshots, PR bodies or linked evidence. If a secret is found, block submission, restrict disclosure and seek authorized incident handling; deletion in a later commit does not erase historical exposure. Preserve offline-first operation where applicable, explicit consent for external processing, no hidden telemetry or remote-control mechanisms. Verify that resource bounds arise from capabilities, checked arithmetic, operational budgets and policy. Distinguish cancellation from successful completion; reconcile uncertain external effects before retrying. Never weaken security or verification to obtain a green indicator.

## 8. Verification and quality eligibility

| ID | Checklist obligation | Required evidence |
|---|---|---|
| PR-17 | Verify file and integration obligations | Applicable file/component completion records and exact candidate evidence |
| PR-18 | Execute applicable repository checks | Commands, toolchain, features, targets, inputs, raw results and exit status |
| PR-19 | Verify domain-specific behavior | Independent reference or oracle, assumptions, tolerances and operating conditions |
| PR-20 | Evaluate submission gate | Applicable quality obligations, blockers, limitations and permitted draft scope |

Use actual CI configuration and component contracts to determine the matrix. AGENTS section 65 baseline includes formatting, all-target checking, clippy, tests and release build where applicable; documentation, feature-specific, security and formal checks apply as required. A successful local run is not remote CI evidence. A workflow summary is not proof that every underlying step passed. Preserve failed attempts, distinguish tolerated failures from passes and identify skipped or unexecuted checks. Do not weaken assertions or suppress legitimate errors. Classical numerical checks require justified error bounds; quantum checks distinguish simulation from physical execution and record statistical uncertainty; HDL checks distinguish simulation, synthesis and timing evidence; AI checks identify model and dataset provenance; distributed checks exercise partial failure and reconciliation; embedded checks identify target and resource conditions. Future domains consume their approved verification contracts. A draft may be submitted with explicitly disclosed incomplete checks only where the submission gate and authorization permit; it cannot be represented as merge-ready.

## 9. Pull request description and review preparation

| ID | Checklist obligation | Required evidence |
|---|---|---|
| PR-21 | Complete mandatory description | All thirteen section 69 categories, with reasoned N/A where applicable |
| PR-22 | Ensure cohesive reviewable scope | Dependency ordering, batch boundaries, rationale and review navigation |
| PR-23 | Identify reviewers and review needs | Applicable ownership, independent review requirements and outstanding findings |
| PR-24 | Declare readiness and limitations | Draft or review-ready intent, unexecuted checks, remaining work and risks |

Use the existing PR template; do not create competing metadata requirements. Include exact base/head references, affected components, changed paths, architecture/dependency/compatibility/security implications, verification performed and not performed, known limitations and remaining work. Link immutable accessible evidence where policy permits; do not rely on private inaccessible links for required reviewer information. Record stacked prerequisites and review order. Do not silently split or combine an authorized batch to satisfy a provider limit. Do not fabricate reviewer approval, impersonate an independent reviewer or infer consent from silence. Submission eligibility does not imply review approval, merge eligibility or production certification.

## 10. Provider preflight and authorization

| ID | Checklist obligation | Required evidence |
|---|---|---|
| PR-25 | Verify provider capability and protections | Current operation contract, effective permissions and applicable rules |
| PR-26 | Bind preview to exact intended submission | Repository, base, head, title, body, draft flag and actual approval reference |

At the inspected revision the Repository Manager create_pull_request contract accepts a managed `docs/<lowercase-slug>` branch, expected 40-hex head, optional base, title, body and draft flag. Dry run defaults to true; false sends a preview to the owner-only approval dashboard and the tool states it never writes directly to GitHub. Explicitly identify the repository rather than rely on its Vimbai default. These are observed adapter restrictions, not universal branch naming or architectural limits. A preview or approval request is not an executed PR. Verify actual approval and execution through the applicable mechanism. If the operation cannot represent the authorized target, stop and report the limitation; do not relocate files, substitute branches or bypass approval. Client preflight alone is not atomic concurrency protection. Revalidate exact candidate and authorization immediately before submission and use provider-supported conditional operations where available.

## 11. Submission reconciliation and handoff

| ID | Checklist obligation | Required evidence |
|---|---|---|
| PR-27 | Plan post-submission verification and uncertain-outcome recovery | Exact lookup criteria, expected effects and reconciliation procedure |
| PR-28 | Prepare completion report and next transition | Evidence ledger, unresolved work, ownership and merge boundary |

After an authorized submission, independently retrieve the actual PR and verify repository, number, URL, source and target refs, head, base, title, body, draft status and observed comparison. Record discrepancies; do not silently amend or close a PR without permission. If the response is lost, inspect existing PRs for the exact source/target and candidate before retrying. Avoid duplicate submissions. Record observed CI and review states separately; pending is not passed, closed is not necessarily merged. If a new head arrives, invalidate affected evidence and re-evaluate. Report partial execution honestly. The next transition consumes before_merging.md once available and approved; no merge is authorized here.

## 12. Blocking conditions and scalability

Block submission when repository identity, candidate identity, scope, authorization, confidentiality, mandatory description or applicable submission gate cannot be established. A draft does not excuse those failures. Unresolved design or verification work may remain visible only within an explicitly permitted draft transition; do not mislabel it as completed. Resolve conflicts through governing authority, not an invented exception. Keep evidence proportional to the affected graph and risk; support pagination, streamed inventories, stable ordering, bounded invocation resources and resumable evaluation without arbitrary global path, commit, component, device or domain ceilings. An incomplete page is not a complete inventory. Preserve evidence across checkpoints and reconcile changed inputs before reuse. Tool limits are operational constraints, not Zamani architecture.

## 13. Acceptance criteria

Each criterion is independently evaluated against the corresponding PR obligation; passing requires its stated evidence, not a checked box.

- **AC-01:** Confirm assignment purpose and deliverables is demonstrated by Authorized assignment and exact intended effects; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-02:** Resolve effective instructions is demonstrated by Root and nested instructions, approved decisions, conflict disposition; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-03:** Verify submission authorization is demonstrated by Actual grant covering repository, branches, scope and operation; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-04:** Identify repository and target is demonstrated by Remote identity, target ref and observed immutable base; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-05:** Identify source candidate is demonstrated by Source repository, ref, exact head and tree; verified commit history; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-06:** Reconcile current state is demonstrated by Fresh remote observations, pending changes and existing PR search; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-07:** Verify commits and their provenance is demonstrated by Commit IDs, parent relationships, scoped messages and actual tree; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-08:** Enumerate complete changes is demonstrated by Added, modified, deleted, renamed, generated and binary paths; modes and submodule changes where relevant; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-09:** Reconcile authorized scope is demonstrated by Every changed path and effect mapped to assignment; unrelated changes excluded; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-10:** Verify architectural ownership is demonstrated by Canonical interfaces, component contracts, dependency directions and affected consumers; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-11:** Assess dependency changes is demonstrated by Manifest and lockfile diff, necessity, licenses, transitive exposure and offline availability; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-12:** Assess compatibility is demonstrated by API, language semantics, IR, schema, artifact, configuration and migration impact; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-13:** Verify Safe Rust and trust boundaries is demonstrated by Applicable lint policy, unsafe exposure review and approved exceptions where permitted; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-14:** Verify confidentiality and security is demonstrated by Secret review, threat implications, permissions, input validation and restricted evidence handling; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-15:** Verify resource and failure contracts is demonstrated by Resource policies, cancellation, concurrency, errors and recovery evidence; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-16:** Verify generated and distributed artifacts is demonstrated by Authoritative generation inputs, reproducibility, integrity and publication eligibility; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-17:** Verify file and integration obligations is demonstrated by Applicable file/component completion records and exact candidate evidence; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-18:** Execute applicable repository checks is demonstrated by Commands, toolchain, features, targets, inputs, raw results and exit status; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-19:** Verify domain-specific behavior is demonstrated by Independent reference or oracle, assumptions, tolerances and operating conditions; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-20:** Evaluate submission gate is demonstrated by Applicable quality obligations, blockers, limitations and permitted draft scope; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-21:** Complete mandatory description is demonstrated by All thirteen section 69 categories, with reasoned N/A where applicable; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-22:** Ensure cohesive reviewable scope is demonstrated by Dependency ordering, batch boundaries, rationale and review navigation; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-23:** Identify reviewers and review needs is demonstrated by Applicable ownership, independent review requirements and outstanding findings; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-24:** Declare readiness and limitations is demonstrated by Draft or review-ready intent, unexecuted checks, remaining work and risks; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-25:** Verify provider capability and protections is demonstrated by Current operation contract, effective permissions and applicable rules; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-26:** Bind preview to exact intended submission is demonstrated by Repository, base, head, title, body, draft flag and actual approval reference; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-27:** Plan post-submission verification and uncertain-outcome recovery is demonstrated by Exact lookup criteria, expected effects and reconciliation procedure; missing or contradictory mandatory evidence blocks the applicable transition.
- **AC-28:** Prepare completion report and next transition is demonstrated by Evidence ledger, unresolved work, ownership and merge boundary; missing or contradictory mandatory evidence blocks the applicable transition.

## 14. Verification scenarios

These are proposed procedural verification cases, not executed tests. Exercise the evaluation mechanism with controlled records and verify both decision and evidence preservation.

| Case | Input | Expected decision |
|---|---|---|
| V01 | Exact authorized candidate with complete evidence | Submission eligible; execution still requires valid permission |
| V02 | Read-only grant | Block submission |
| V03 | Wrong repository default | Block; explicitly identify intended repository |
| V04 | Stale head | Invalidate candidate evidence |
| V05 | Target advances | Reconcile comparison and affected checks |
| V06 | Unrelated file in earlier commit | Block scope mismatch |
| V07 | Truncated diff | Inventory incomplete; block |
| V08 | Unauthorized dependency | Block and escalate |
| V09 | Secret in commit history | Block and restrict incident evidence |
| V10 | Unsafe code violates crate policy | Block; no checklist exception |
| V11 | Arbitrary universal resource ceiling | Block architectural violation |
| V12 | Simulation presented as hardware evidence | Reject unsupported claim |
| V13 | CI summary green with required failed step | Record failure; evaluate gate honestly |
| V14 | Unexecuted check labeled passed | Reject evidence |
| V15 | Authorized draft with disclosed incomplete tests | Permit only if draft gate allows; no merge claim |
| V16 | Mandatory description category missing | Block until completed |
| V17 | Fabricated reviewer approval | Reject approval evidence |
| V18 | Manager preview returned | Record prepared, not submitted |
| V19 | Approval request pending | No execution claim |
| V20 | Lost submission response | Reconcile remote state before retry |
| V21 | Provider cannot represent authorized branch | Report blocker; no substitution |
| V22 | Verified PR exists but CI pending | Report actual PR; no passed CI or merge claim |

## 15. Reporting, integration and limitations

Consume the common completion report: Assignment; Repository; Base commit; Components inspected; Files inspected; Applicable instructions; Files created; Files modified; Files deleted; Design contracts satisfied; Verification performed; Verification results; Unexecuted checks; Known limitations; Outstanding work; Commit; Pull request; Repository verification status. Identify nonapplicable fields and distinguish local preparation, remote submission, review, merge and release. Preserve approval references without credentials, candidate identity, evidence ledger and outstanding owners. The preceding checklist owns commit preparation; this checklist owns PR submission eligibility; the subsequent checklist owns merge prerequisites. No duplicate authority or new runtime representation is introduced.

Authoring inspection retrieved AGENTS.md sections 68–71 at the stated revision and the current Manager create_pull_request operation description. Opening portions of the archive checklist governance, PR standards, PR template, quality gates and before-committing specifications were inspected. This is scoped inspection, not exhaustive repository review. No live PR submission, approval, CI execution, independent review, executable checklist enforcement, compilation, security scanning or hardware testing was performed. Identifiers, table layout and scenario organization are proposed editorial decisions, not ratified policy. Archive integrity verification is separate from substantive approval. Reconcile this document against the final approved contribution set before adoption.
