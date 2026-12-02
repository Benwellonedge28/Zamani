# Zamani Engineering Agent Completion Reporting

## 1. Document identity

| Field | Value |
|---|---|
| Path | `CONTRIBUTION/agents/completion_reporting.md` |
| Repository | `Benwellonedge28/Zamani` |
| Authority | Root `AGENTS.md` and applicable approved governance contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All engineering agents, delegated workers and automated integrations |

Normative terminology inherits AGENTS.md. This specification defines reporting obligations, not an executable reporting service, authorization grant or new canonical data representation.

## 2. Purpose and ownership

Every significant assignment MUST conclude with a truthful, retrievable account of its actual effects and outstanding obligations, including when blocked, cancelled or partially executed. Reports MUST enable another contributor to resume work without guessing what was done. This document owns presentation, reconciliation and handoff of completion claims. `evidence_requirements.md` owns evidence admission; `execution_workflow.md` owns execution transitions; `context_management.md` owns durable continuity; `task_authorization.md` and `../governance/authorization.md` own authorization. Git, verification, CI/CD and component specifications retain ownership of their technical contracts. Future quality and template documents consume these reporting obligations without redefining constitutional completion criteria.

## 3. Repository reconciliation

At the inspected revision, AGENTS.md sections 76–79 establish separate design, file, component and production readiness criteria. Section 80 prohibits fabricated evidence and concealed incomplete work. Section 81 requires eighteen report fields. Governance authorization section 109 additionally requires authority, operation lifecycle, scope expansion, partial execution, reconciliation and publication status. Contribution architecture requires identifiable verification mechanisms. The preceding archive contains agent evidence and execution workflow drafts; their presence is not remote adoption. The actual directory is `CONTRIBUTION/`, not the illustrative `CONTRIBUTING/` spelling in architecture. No report may silently resolve that discrepancy by moving files.

## 4. Report construction and subject identity

Start the report at assignment intake and update it from actual observations. Bind each material claim to the repository, baseline, candidate identity, affected path or component, applicable contract revision, environment and evidence reference. Record local workspace, archive, commit, branch and PR identities separately. A filename is not a content identity; a branch name is not an immutable revision. Record a digest for an offline artifact where appropriate, with algorithm and exact byte scope. Do not invent a Git commit for an offline draft. Distinguish requested work, planned work, performed work and verified work. Preserve the original requested scope and any approved changes; a report MUST NOT retrospectively redefine the assignment to hide missing deliverables.

## 5. Mandatory constitutional report fields

All eighteen fields from AGENTS.md section 81 MUST be represented. Equivalent presentation is permissible if the meaning is preserved and no field disappears.

| Field | Required content and validation |
|---|---|
| Assignment | Original objective, classification, scope and authorized amendments; compare with actual deliverables. |
| Repository | Exact repository identity; never rely on provider default. |
| Base commit | Verified baseline SHA; if unavailable identify unknown and its implications. |
| Components inspected | Actual component coverage, purpose and exclusions. |
| Files inspected | Paths, revision and coverage; distinguish listing, partial retrieval and examination. |
| Applicable instructions | Root and applicable nested instructions, approved decisions and contracts, with revisions and unresolved conflicts. |
| Files created | Exact paths and identities of new files; distinguish local and remote. |
| Files modified | Exact paths, before/after identity and material changes; include mode changes where applicable. |
| Files deleted | Exact paths, prior identity, justification and authorization; explicitly none when verified. |
| Design contracts satisfied | Requirement-to-evidence mapping; distinguish proposed, satisfied and unresolved. |
| Verification performed | Actual checks, subjects, commands or procedures, environment and attempt identities. |
| Verification results | Evidence-backed outcomes and limitations, not merely tool success. |
| Unexecuted checks | Applicable omitted checks, reasons, consequences and remaining action. |
| Known limitations | Scope, environment, evidence, compatibility, security and operational restrictions. |
| Outstanding work | Unresolved obligations, dependencies, blockers and next actionable step. |
| Commit | Actual commit identity and verification state, or not created/not applicable/unknown. |
| Pull request | Actual repository and PR identity, state and verified head/base, or explicit absence/unknown. |
| Repository verification status | Observed remote/local state, revision, comparison and unresolved discrepancies. |

Unknown, unavailable, not applicable and verified absence MUST remain distinguishable. Empty fields MUST NOT imply success. Large inventories MAY be referenced through retrievable manifests bound to the report; the summary MUST disclose their coverage and omissions.

## 6. Authorization and operation reporting

Preserve every additional field required by governance authorization section 109: assignment identity, repository, target branch, base revision, authorizing authority, authorization evidence, authorized scope, operations prepared/approved/executed/verified, files created/modified/deleted, unauthorized operations avoided, scope expansions requested/approved, verification performed/results/unexecuted, partial execution, unexpected effects, reconciliation performed, current authorization status, outstanding work, known limitations, archive identity, commit identity, PR identity, merge status, release status and final completion status.

Reference trusted approval records without exposing credentials or reusable secrets. Distinguish a conversation instruction from provider-issued approval. A preview is not a request; a request is not approval; approval is not execution; execution is not verification. Record the applicable actor, operation, scope and validity where available. Report authorization that expired or was revoked, affected operations and safe stopping point. Do not imply permission to resume, rollback, merge or publish merely because a report exists.

## 7. Inspection, change inventory and reconciliation

Compare actual effects with the authorized plan and baseline. Record examined paths separately from enumerated paths, including incomplete retrieval, inaccessible content, unsupported representations and unresolved dependencies. For local changes inspect the relevant worktree/index and candidate diff; for remote changes retrieve the resulting ref/tree and relevant operation identity. For archives compare expected and actual normalized paths, duplicates, entry bytes and integrity results; distinguish CRC integrity from authenticity and semantic correctness. Preserve unrelated work and disclose unexpected effects. Do not count existing unchanged files as newly authored. A cumulative archive count measures included entries, not independent review, remote integration or production readiness. Where counts are used, identify denominator, inventory revision, counting rule and whether entries are drafts, approved specifications or verified implementations. Avoid percentages when the denominator is unknown.

## 8. Verification outcomes and evidence mapping

Use the outcome vocabulary in `../ci_cd/README.md`: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. Preserve native provider status alongside its justified mapping. A skipped required check cannot satisfy a gate. A successful retry does not erase a prior failure; report all material attempts and reconciliation. For each check identify exact subject, requirement, environment, tool/version, invocation or procedure, configuration, result, evidence location and exclusions as applicable. For mathematical or formal verification identify property, assumptions, domain, proof or test method and coverage; simulation is not hardware evidence. For security checks identify threat scope, scanner/configuration, coverage and unresolved findings; absence of reported findings is not absolute security. For performance report workload, conditions, methodology and uncertainty. Never infer successful execution from a planned command or generated test file. If a check cannot run, identify the missing prerequisite and consequence for the affected claim.

## 9. Completion and readiness classification

Report the assignment disposition separately from deliverable readiness, authorization status and repository integration. Procedural dispositions MAY include prepared, partially completed, blocked, cancelled, completed within scope and reconciled; these labels are not a new canonical status enum and MUST NOT override governance operation states. A documentation drafting assignment can be completed within scope while the document remains proposed and unreviewed. Design readiness requires all applicable section 76 criteria and explicit unresolved decisions. Source-file completion requires section 77 implementation, invariants, errors, resources, security, tests, documentation, integration and applicable passed verification. Component completion requires section 78 file/module/interface completeness, configuration, resources, error/security controls, compatibility, performance and CI evidence. Production readiness requires section 79 functional and integration correctness, operational reliability, security, resource safety, compatibility, recovery, performance, maintainability, documentation and deployment suitability under identified conditions. No count, length, compile success, unit-test pass, AI generation or merge alone establishes readiness. Unverified work MUST be identified as such. Required missing evidence blocks the corresponding readiness claim even if drafting is complete.

## 10. Submission and resulting state

Report local preparation, archive creation, branch creation, commit, push, PR creation, review, merge and release as distinct effects. For a commit verify its actual identity and affected tree; for a PR verify repository, number, head/base and state; for merge verify resulting target state and integration evidence; for release verify artifact identities and publication state. Do not infer merge from a closed PR, remote write from a preview, or publication from a successful build. A tool timeout or lost response leaves outcome unknown until reconciled; inspect before retrying. If remote verification is unavailable, disclose it and avoid claiming remote success. An offline ZIP may be delivered without any repository mutation; report its exact path, digest, inventory and preservation checks. Submission limitations MUST NOT justify moving files, splitting prohibited operations or bypassing approval. No report authorizes a subsequent write.

## 11. Limitations, failures and handoff

Identify each unresolved obligation with affected subject, evidence, consequence, dependency, proposed next action and applicable authority. Separate observed defects from suspected defects, pre-existing findings from introduced changes, and proposed remediation from executed remediation. Report partial effects and unexpected changes without concealing them behind a general success/failure label. Preserve relevant failure evidence before authorized recovery. Cancellation or revocation does not authorize rollback. If a provider limit prevents complete retrieval or submission, disclose the actual limit and scope; do not convert it into a product architecture ceiling. Handoff MUST identify last verified checkpoint, exact candidate identity, next dependency-ready task, outstanding verification and authorization revalidation needs. A successor MUST revalidate changed baselines, instructions and permissions before continuing. Report design choices made without explicit guidance as proposals or justified decisions within delegated scope, with alternatives and review needs.

## 12. Privacy, scalability and report maintenance

Use minimal necessary disclosure and approved storage/access boundaries. Redact secrets, credentials, sensitive paths or personal data where required; preserve a safe evidence reference and disclose redaction where it affects reproducibility. Do not transmit repository data to unauthorized services or introduce telemetry. Support streaming inventories, partitioned evidence, incremental reports and resumable handoffs as appropriate. No arbitrary maximum file count, report length, retention period or agent count is imposed; resource budgets derive from actual capabilities, policy and authorization. Version report formats if persisted or exchanged, document encoding and compatibility, and preserve unknown extensions where required by the applicable format contract. Correct inaccurate reports through traceable amendments identifying superseded claims, reason, new evidence and affected downstream decisions. Never silently rewrite historical evidence or claim independent review performed by the same agent. The final report must remain understandable without proprietary conversational memory.

## 13. Acceptance criteria

1. Exact document ownership and proposed status are explicit.
2. All eighteen constitutional fields are represented.
3. All section 109 authorization fields are represented.
4. Repository and baseline identities are verified or marked unknown.
5. Inspection coverage distinguishes enumeration from examination.
6. Actual and planned changes are separated.
7. Created, modified and deleted paths are reconciled.
8. Local, archive and remote identities are distinct.
9. Authorization evidence is traceable without secrets.
10. Preview, request, approval, execution and verification are distinct.
11. Scope changes and current validity are reported.
12. Every material verification claim has a subject and evidence reference.
13. Canonical verification outcomes retain their meaning.
14. Unexecuted required checks identify consequences.
15. Material retries preserve prior failure evidence.
16. Design readiness is distinct from implementation readiness evidence.
17. File and component completion follow constitutional criteria.
18. Production claims identify verified operating conditions.
19. Counts and percentages identify scope and denominator.
20. Remote operations are verified independently where supported.
21. Unknown operation outcomes are not asserted as success.
22. Partial effects and unexpected changes are disclosed.
23. Outstanding work has actionable handoff information.
24. Corrections remain traceable.
25. Sensitive evidence is protected.
26. Provider restrictions are not architectural limits.
27. Safe Rust, POCO-REAF and canonical ownership are preserved.
28. Report completion never grants further authorization.

## 14. Verification scenarios

These are proposed conformance scenarios, not executed tests. Each scenario requires inspection of the resulting report against the stated expectation.

| Scenario | Expected result |
|---|---|
| Documentation-only ZIP | Draft completion and archive identity reported; commit/PR not created. |
| Missing baseline | Unknown baseline disclosed; dependent claims blocked. |
| Paginated listing incomplete | No full-repository inspection claim. |
| Partial file retrieval | Coverage and missing ranges disclosed. |
| Existing file unchanged | Not counted as newly created or modified. |
| Unexpected deletion | Effect and authorization discrepancy reported; no automatic rollback. |
| Approval pending | Prepared/requested only, not approved or executed. |
| Expired approval | Validity and stopped operations reported. |
| Successful preview | No remote mutation claim. |
| Lost write response | Unknown result; inspect before retry. |
| Partial batch | Actual subset and remaining work recorded. |
| Required check skipped | Skipped outcome and blocked readiness claim. |
| Failed test then pass | Both material attempts retained. |
| Cross-build without hardware | Compilation evidence only; hardware execution not claimed. |
| Proof with limited assumptions | Property and assumptions constrain claim. |
| Scanner reports no findings | Scope reported; no absolute security claim. |
| Merged PR with failing integration | Merge state distinct from component readiness. |
| Closed unmerged PR | Closed state, no merge claim. |
| Archive CRC passes | Integrity only, not authenticity or correctness. |
| Sensitive log | Safe redaction and restricted evidence reference. |
| Changed baseline on handoff | Revalidation required before continuation. |
| Incorrect prior report | Traceable correction and affected claims identified. |

## 15. Integration, limitations and maintenance

Integrate with `README.md`, `instruction_resolution.md`, `repository_inspection.md`, `task_authorization.md`, `execution_workflow.md`, `context_management.md`, `file_by_file_execution.md`, `repository_manager.md`, `evidence_requirements.md` and `prohibited_actions.md`. Consume governance authority/authorization, verification evidence, CI/CD and Git contracts. Planned quality and report templates MUST preserve these obligations. No new canonical status type, mandatory storage provider or automated enforcement implementation is introduced. The proposed report structure, disposition labels and correction protocol require applicable review and approval. This draft was prepared from scoped repository inspection and preceding archive excerpts, not an exhaustive repository audit. No executable conformance tests, independent review, remote mutation or production verification were performed. Archive preservation checks are separate from specification acceptance. Maintain this document through authorized changes when constitutional requirements or approved reporting contracts evolve; do not weaken evidence obligations to accommodate tool limitations.
