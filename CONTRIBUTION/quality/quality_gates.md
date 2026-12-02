# Zamani Quality Gates

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/quality/quality_gates.md` |
| Authority | Root `AGENTS.md` and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All current and future engineering subjects and transitions |

Normative terminology inherits AGENTS.md. This document defines procedural acceptance, not a new executable service, canonical schema, permission grant or claim that enforcement is already deployed.

## 2. Purpose and ownership

A quality gate MUST prevent a subject from advancing to a specified engineering state until applicable obligations are demonstrated. A gate is a decision boundary, not merely a command, dashboard indicator, review comment or checklist. Quality owns gate evaluation and transition eligibility; component owners own semantic requirements and justified thresholds; verification owns methods and evidence strength; CI/CD owns execution; governance owns authorization; Git owns repository transitions; agents own evidence collection and reporting. No gate may transfer those responsibilities to a competing authority.

The seven sibling quality documents define the substantive criteria consumed here. This specification MUST NOT replace their requirements with a smaller checklist. Gates apply equally to human and automated contributors and to local, offline, distributed and provider-hosted workflows. A successful gate establishes only the named transition's eligibility under its recorded conditions, never permission to execute it.

## 3. Repository reconciliation

At the inspected revision, AGENTS.md sections 64–65 prohibit disabling tests, suppressing legitimate compiler errors, weakening security checks, unconditional success, misrepresenting skipped checks, removing required verification, unauthorized removal of protections and out-of-scope workflow changes. Appropriate verification commands MUST follow actual repository configuration. Sections 76–79 establish distinct readiness and completion obligations. Authorization sections 85–87 require pre-execution verification, preservation of approved effects and post-execution reconciliation.

The inspected `.github/workflows/ci.yml` declares `ci-gate` dependencies on fmt, clippy, test, wasm and audit, but its script explicitly rejects only unsuccessful fmt and test results. Dependency audit and some other checks tolerate errors. `.github/workflows/security.yml` declares a security gate whose script writes a summary of audit, CodeQL, unsafe and secret-scan job results without explicitly rejecting unsuccessful results; secret scanning tolerates errors and fuzz discovery is not fuzz execution. These observations identify limitations in the visible enforcement, not executed failures or proof of vulnerabilities. Effective branch protections and actual run outcomes were not inspected. Any corrective workflow change requires separate authorization and validation. A green summary MUST NOT override applicable constitutional obligations.

## 4. Gate definition contract

Before use, each gate MUST identify its owner, authoritative requirement revisions, subject identity, permitted transition, applicability predicate, prerequisite gates, criterion identifiers, required evidence, evaluation method, decision authority, failure disposition, revalidation triggers and reporting destination. Define the expected artifact type and relevant environment, feature, target and capability predicates. Criteria MUST have observable success conditions and explicit treatment of missing or contradictory evidence. Where thresholds are needed, derive them from approved domain contracts, workload requirements or operational policy; specify units, measurement method and uncertainty. Do not impose arbitrary universal limits or fixed pass percentages.

The definition MUST distinguish mandatory obligations from advisory observations. A criterion cannot become advisory merely because execution failed. Changes to gate definitions MUST be versioned, reviewed and authorized; the candidate MUST NOT unilaterally redefine its own acceptance requirements. Record the trusted baseline and proposed policy revisions when a change affects enforcement itself.

## 5. Lifecycle transition matrix

| Gate | Subject and required decision | Authoritative criteria |
|---|---|---|
| Design acceptance | Specification suitable for approval | `design_readiness.md` |
| Implementation entry | Approved contract, prerequisites and environment ready | `implementation_readiness.md` |
| File acceptance | Individual implementation satisfies contract | `file_completion.md` |
| Integration entry | Candidate dependencies and interfaces ready for integration | File and component contracts; integration procedures |
| Component acceptance | Complete integrated component satisfies declared scope | `component_completion.md` |
| Production acceptance | Operational suitability within identified conditions | `production_readiness.md` |
| Commit and PR entry | Exact change set eligible for authorized submission | Git procedures and applicable quality criteria |
| Merge entry | Exact integration candidate meets required reviews and checks | Merge requirements and applicable component criteria |
| Release entry | Exact artifact eligible for authorized promotion | Release pipeline and production criteria |
| Post-operation reconciliation | Actual resulting state matches approved effects | Authorization and repository verification procedures |

These are procedural categories, not a universal state-machine type. Documentation-only assignments use applicable document criteria and do not require unrelated runtime tests; they cannot claim implementation acceptance. Parallel independent work MAY proceed when its own prerequisites are satisfied. A gate dependency cycle MUST be resolved by an approved joint assessment or corrected dependency design, not by marking a prerequisite passed without evidence.

## 6. Applicability and obligation closure

Derive obligations from effective instructions, approved design, changed files, affected unchanged consumers, dependency graph, artifact and target matrix, security boundaries and requested transition. Inspect actual configuration and distinguish declared support from verified support. Include transitive impacts, generated outputs, schema changes, optional features, build scripts, external adapters and deployment contracts where relevant. Record the reason for each exclusion; an unsupported environment cannot be silently removed from a promised support matrix.

For each criterion identify evidence or an explicit unresolved obligation. A missing test runner, unavailable device, offline dependency or exhausted budget does not establish non-applicability. Determine whether a justified alternative method satisfies the same obligation; simulation cannot establish physical hardware behavior without a validated equivalence contract. Cross-compilation cannot establish execution. Mathematical criteria require appropriate independent reference, proof or justified numerical tolerance, not only self-consistency.

## 7. Evidence admission and identity

Consume `../agents/evidence_requirements.md` and applicable verification contracts. Bind evidence to exact repository, revision or local tree identity, relevant instruction and gate revisions, configuration, toolchain, dependency resolution, target, features, input identities, environment, execution status and artifacts. For remote checks identify run/job and tested head or integration tree. For releases identify exact artifact digest, provenance and distribution target. A digest establishes content identity, not authenticity or correctness by itself.

Evidence MUST be sufficient, attributable, current for the subject, and accessible to authorized reviewers. Distinguish observation, inference and proposal. Retain relevant failed attempts and limitations; redact credentials and sensitive data without destroying essential verification context. Missing, truncated or inaccessible records remain unresolved. Evidence from another revision may be reused only after documented impact analysis establishes that the relevant assumptions and dependencies remain unchanged. Do not reuse approval as proof of correctness or correctness as proof of authorization.

## 8. Evaluation procedure

1. Resolve effective authority and identify the exact subject and requested transition.
2. Load the applicable approved gate definition and criterion set.
3. Establish dependency closure and applicable operating conditions.
4. Validate prerequisite gate decisions against the current subject.
5. Collect and validate evidence for each criterion, including contradictory evidence.
6. Normalize native verification outcomes without losing raw status or diagnostics.
7. Evaluate mandatory criteria independently; record advisory findings separately.
8. Determine transition eligibility, unresolved obligations and required escalation.
9. Obtain applicable review and operation authorization independently.
10. Revalidate subject, evidence and authority immediately before the transition; reconcile actual effects afterward.

Use the common verification outcomes passed, failed, skipped, cancelled, not executed, inconclusive and not applicable. A mandatory criterion is satisfied only by admissible passing evidence or a justified, approved non-applicability determination. Failed, skipped, cancelled, not executed and inconclusive required checks block the transition. An approved alternative verification method must actually satisfy the obligation. No weighted score, majority vote or successful unrelated check can compensate for an unmet mandatory requirement.

## 9. Enforcement and trust boundaries

Automated enforcement SHOULD implement the approved criterion set faithfully, fail closed on unknown required results and expose individual outcomes. Manual gates MUST identify the responsible reviewer, decision, evidence and exact subject. Automated evaluation cannot impersonate independent human review. Separate trusted policy evaluation from untrusted candidate code; avoid executing untrusted scripts with privileged credentials. Protect gate configuration, evidence and decision records against unauthorized modification. Use provider-supported protections where available and verify effective settings rather than assuming configuration files imply enforcement.

For workflow aggregation, inspect actual step outcomes as well as job conclusions; tolerated failures, shell pipelines, missing artifacts, skipped matrix entries and summary-only jobs can obscure failures. Required checks MUST explicitly reject missing or unacceptable results. A gate implementation change requires positive and negative tests demonstrating that required failures, cancellations and missing evidence cannot produce an eligible decision. Where atomic conditional transitions are unsupported, disclose the race and require an approved safe mechanism; preflight checks alone are not atomic enforcement.

## 10. Failure, exceptions and remediation

On an unsatisfied required criterion, stop the affected transition, preserve evidence, classify the failure and identify the responsible owner. Distinguish defects in the candidate, verification infrastructure, environment, policy definition and evidence collection. Follow CI failure resolution and technical debt procedures as applicable. Do not disable checks, broaden exclusions, edit logs, retry selectively until green, suppress errors or introduce superficial substitutes. Retry only with a justified reason and authorized resource policy; retain previous outcomes and verify the underlying cause.

Exceptions require applicable authority, exact scope, rationale, risk, compensating measures, expiry or review trigger and explicit residual obligations. An exception MUST NOT override the constitution, conceal critical correctness or security defects, fabricate passing evidence or convert an unmet mandatory requirement into a passing result. A separately authorized restricted transition, where constitutionally permissible, MUST be reported as restricted rather than full acceptance. Remediation outside the task scope requires additional authorization. Unknown remote effects require reconciliation before retry.

## 11. Revalidation, scalability and continuity

Invalidate affected decisions when material subject content, dependencies, configuration, capability assumptions, policy, toolchain, security advisories, evidence integrity or operating conditions change. Determine affected closure rather than indiscriminately invalidating unrelated evidence. Revoked authorization prevents execution even if a quality decision remains technically valid. Re-evaluate exact merge candidates when base or head changes; verify published artifact identity after promotion. Historical acceptance remains historical, not proof of current suitability.

Gate evaluation MUST support incremental, partitioned and distributed evidence processing without weakening completeness. Resource budgets, cancellation and retention follow approved operational policy, not arbitrary architectural ceilings. If evaluation cannot finish, report the unresolved scope and preserve resumable evidence. Offline evaluation MAY use trusted local inputs and record unavailable external checks; it MUST NOT claim remote verification. Preserve portable evidence references and versioned formats where required by owning contracts. Do not create a competing canonical IR, resource manager or evidence schema.

## 12. Integration and reporting

Gate decisions MUST be handed to the applicable workflow owner with subject identity, criterion set, prerequisite decisions, per-criterion outcomes, evidence references, exclusions, unresolved obligations, advisory findings, decision authority, authorization status, revalidation conditions and requested transition. Report actual execution and resulting state separately. Use `../agents/completion_reporting.md` for assignment reports and the Git and CI/CD procedures for repository and pipeline actions. A local ZIP is not a remote commit; a preview is not execution; a PR is not a merge; a release job is not proof of publication.

Where a gate is blocked, identify the next actionable remediation or required decision, without inventing deadlines or promising background work. Report known limitations and unexecuted checks. Quality owners MUST reconcile conflicting criteria through governance rather than choosing the easier requirement. Maintain traceability from requirement to criterion, evidence, decision and resulting transition.

## 13. Measurable acceptance criteria

The specification is acceptable only when review demonstrates each of the following:

1. Gate ownership is distinct from authorization and verification ownership.
2. Every gate identifies its exact subject and transition.
3. Applicable instruction and criterion revisions are traceable.
4. Mandatory and advisory criteria are distinguished before execution.
5. Each criterion has observable acceptance conditions.
6. Prerequisite gates are explicitly identified.
7. Dependency cycles have a controlled resolution procedure.
8. Applicability includes affected unchanged consumers.
9. Feature and target coverage is explicitly justified.
10. Non-applicability requires a recorded rationale.
11. Missing execution cannot be represented as non-applicability.
12. Evidence binds to exact candidate identity.
13. Raw verification outcomes remain available.
14. Required failed checks block ordinary acceptance.
15. Required skipped checks block ordinary acceptance.
16. Required cancelled and inconclusive checks block ordinary acceptance.
17. Required unexecuted checks block ordinary acceptance.
18. Advisory success cannot compensate for mandatory failure.
19. Tolerated workflow errors are evaluated substantively.
20. Manual review identity and scope are traceable.
21. Candidate changes cannot silently weaken gate policy.
22. Exceptions cannot override constitutional requirements.
23. Remediation requires applicable authorization.
24. Stale evidence triggers affected revalidation.
25. Preflight and atomic enforcement are distinguished.
26. Resource exhaustion preserves unresolved obligations without arbitrary ceilings.
27. Post-transition state is independently reconciled where supported.
28. Reports distinguish local preparation, remote execution and production acceptance.

## 14. Verification scenarios

These are required review and future enforcement test scenarios, not executed results.

| Scenario | Expected decision or behavior |
|---|---|
| QG-01 Complete approved design with admissible evidence | Design gate eligible; implementation authorization separate |
| QG-02 Design omits foundational interface | Block implementation entry |
| QG-03 Documentation-only candidate | Evaluate document criteria; no implementation claim |
| QG-04 Required test fails | Block affected transition |
| QG-05 Required job skipped | Block; do not infer pass |
| QG-06 Required run cancelled | Block; retain cancellation evidence |
| QG-07 Hardware unavailable | Record not executed; block hardware-dependent claim |
| QG-08 Simulation passes | Accept only simulation scope unless equivalence established |
| QG-09 Audit step fails but job succeeds | Evaluate raw failure; block if mandatory |
| QG-10 Security summary green with failed required scan | Reject ordinary acceptance |
| QG-11 Advisory benchmark fails | Report finding; evaluate whether any mandatory criterion is affected |
| QG-12 Candidate changes its own gate to ignore failure | Reject unauthorized weakening |
| QG-13 Approval revoked after passing checks | Do not execute protected transition |
| QG-14 Base revision changes before merge | Revalidate integration candidate and affected evidence |
| QG-15 Unchanged consumer affected by schema change | Include compatibility obligations |
| QG-16 Resource budget exhausted during evaluation | Preserve partial evidence; report unresolved criteria |
| QG-17 Evidence digest mismatches artifact | Reject evidence for candidate |
| QG-18 Critical defect labelled technical debt | Block applicable acceptance and escalate |
| QG-19 Approved alternative test method | Admit only if same obligation demonstrably satisfied |
| QG-20 Remote operation response lost | Reconcile state before retry |
| QG-21 Independent review required but only agent self-review exists | Block review-dependent transition |
| QG-22 Release upload reports success but artifact absent | Report incomplete publication; reconcile authorized recovery |

## 15. Limitations and approval

This document proposes a provider-independent procedural gate definition, evaluation sequence and transition matrix. It does not introduce a mandatory storage schema, fixed capacity, universal performance threshold or new executable component. The repository inspection was scoped to relevant AGENTS.md provisions, CI and security workflow excerpts, authorization requirements and the preceding quality README. No exhaustive repository audit, live CI execution, branch protection verification, security scan, formal proof, hardware test or independent review was performed. Static observations do not establish actual pipeline failure. The proposed procedures require approval; implementing or modifying workflows, protections or repository state requires separate authorization. Existing documents remain unchanged. Future corrections must be justified, reviewed and compatibility-assessed rather than prohibited merely to avoid rework.
