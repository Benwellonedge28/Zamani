# Zamani Technical Debt Governance

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/quality/technical_debt.md` |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Authority | Root `AGENTS.md`, applicable approved subordinate contracts |
| Applicability | All current and future components, domains, artifacts and contributors |

Normative terminology inherits AGENTS.md. This procedure neither authorizes a compromise nor creates a mandatory software service, database or canonical runtime type.

## 2. Purpose and ownership

Technical debt is a traceable, bounded engineering compromise or accumulated maintainability obligation whose correction requires future work. A debt record MUST NOT redefine required semantics, authorize a violation or substitute for missing verification. Quality owns classification, admission, tracking and retirement assessment. Component owners define the correct architectural solution; governance owns authorization; security owns vulnerability handling; maintenance owns authorized remediation execution; verification owns methods; agents own evidence collection and reporting. The quality gate specification owns transition enforcement. Existing authoritative records SHOULD be referenced rather than duplicated.

Debt management MUST support independent-file-first development and POCO-REAF. It MUST NOT freeze defective foundations merely to avoid rework, nor introduce a second canonical representation as a shortcut. Safe Rust requirements remain binding. No debt approval can override a constitutional prohibition.

## 3. Repository reconciliation

AGENTS.md section 73 requires identifying affected contracts, determining authority, inspecting historical decisions, evaluating compatibility, documenting conflicts, proposing resolutions, obtaining applicable authorization and verifying approved corrections. Section 74 requires reason, scope, risk, affected components, removal strategy and verification requirements for temporary compromises. It prohibits undocumented architectural precedents and concealing unresolved critical correctness or security defects. Section 75 requires explicit compatibility mechanisms. Sections 76–79 establish distinct readiness and completion obligations; section 80 prohibits concealment and superficial implementations.

Fresh inspection of the authorization specification confirms that verification permission does not automatically authorize remediation and material scope expansion requires additional authorization. The inspected CI gate depends on fmt, clippy, test, wasm and audit but explicitly tests only fmt and test results. This is a static observation requiring assessment, not proof of a failed run, an accepted exception or a confirmed vulnerability. The actual required checks and their outcomes MUST be evaluated independently of aggregate status.

The preceding quality README assigns debt ownership to this document. The local cumulative archive is not evidence of remote integration. No remote debt register, enforcement mechanism or approved exception is asserted to exist.

## 4. Identification and classification

A contributor MUST identify a candidate debt when an observed implementation, design, process or operational practice creates a demonstrable future correction obligation. Record the expected contract, actual behavior, affected revision, evidence and uncertainty. Distinguish existing debt from newly introduced debt and suspected debt from confirmed debt. A suspected finding MUST remain explicitly unconfirmed until evidence establishes it.

Classify by affected obligation rather than by directory alone: architectural coupling or duplicated authority; implementation maintainability; dependency or toolchain lifecycle; test or verification infrastructure; documentation drift; compatibility or migration burden; operational reliability; performance or resource efficiency; security-related maintenance. These categories are descriptive, extensible and may overlap. Security findings MUST follow applicable restricted reporting procedures. A critical defect remains a defect even when its correction also entails debt removal.

Planned optional capability, unsupported target, legitimate configuration choice, mathematical representation constraint and ordinary backlog item are not inherently debt. Missing required functionality, invalid semantics, unverified mandatory checks and unauthorized changes MUST retain their actual classifications. Do not relabel them to obtain acceptance. Distinguish a genuine operational budget from an arbitrary architectural ceiling; the latter is prohibited, not an admissible optimization debt.

## 5. Admission and authority

Before introducing a deliberate compromise, identify alternatives including implementing the correct solution now, reducing explicitly approved scope, or deferring the affected transition. Compare lifecycle cost, security, semantic correctness, compatibility, dependency impact, resource behavior and reversibility. Record why the proposed compromise is necessary and why safer alternatives are insufficient. Existing debt may be recorded without granting permission to perpetuate or remediate it.

Admission requires applicable component review, verified authorization for the actual operation, a bounded scope, an accountable owner, a feasible removal strategy, verification requirements and explicit impact on readiness claims. Approval MUST identify the exact proposal and baseline, not merely an issue number or generic consent. Changes in scope, risk, affected contracts or operating conditions require reassessment and applicable renewed approval. No agent may self-authorize an exception or fabricate an approval identifier.

Reject admission when the compromise violates a non-waivable requirement, conceals a critical defect, removes required functionality without authorization, weakens mandatory verification, introduces hidden telemetry or remote control, or violates Safe Rust policy. If the applicable authority or risk is uncertain, block the affected admission and escalate. Recording rejected proposals is permitted subject to confidentiality and scope.

## 6. Debt record contract

Each confirmed obligation MUST have a stable reference within the approved tracking authority. The following logical fields are required where applicable; they do not prescribe a serialization schema or identifier width.

| Field | Required content |
|---|---|
| Identity and provenance | Stable reference, repository, baseline, discovery source, evidence references |
| Reason | Actual constraint and why the compromise exists |
| Scope | Exact affected paths, interfaces, capabilities, configurations and exclusions |
| Risk | Failure modes, impact, likelihood or uncertainty, exposure and residual risk |
| Affected components | Owners, direct and transitive consumers, deployment boundaries |
| Removal strategy | Correct target state, prerequisites, migration, rollback and ownership |
| Verification requirements | Measurable criteria, methods, environments, negative and regression cases |
| Authority | Applicable decision, approval scope, conditions and current validity |
| Lifecycle | Disposition, review triggers, dependencies, progress and closure evidence |
| Readiness effect | Blocked or affected claims and permitted operating conditions |

Unknown values MUST be explicit, with a resolution owner and impact; they cannot be treated as satisfied obligations. A record MUST preserve history of material changes and link superseding records. References MUST remain resolvable by authorized maintainers. Sensitive details belong in restricted evidence, not public logs. Do not store credentials or private payloads in debt records. A source comment may reference the authoritative record but MUST NOT become the only tracking mechanism for a significant compromise.

## 7. Risk assessment and prioritization

Assess correctness, security, safety, availability, confidentiality, integrity, compatibility, maintainability, resource consumption, performance, recoverability and affected users or downstream components. Identify the triggering conditions and propagation paths. Distinguish observed consequences from hypothetical consequences. Use the approved component risk method; do not invent a universal numerical score or fixed severity threshold. Where uncertainty could conceal a critical consequence, escalate for assessment rather than assume low risk.

Prioritize mandatory blockers and active incidents through their governing procedures. For admissible debt, consider exposure, dependency centrality, increasing remediation cost, upcoming compatibility transitions, support expiry, operational burden and available resources. A low-effort correction is not automatically more important than a high-impact obligation. A risk acceptance decision does not establish correctness or authorize release. Record prioritization rationale and reassess when evidence or dependencies change.

## 8. Architectural containment and scalability

A temporary implementation MUST preserve canonical ownership and public contracts within its approved scope. Isolate the compromise behind the existing owning boundary where feasible; do not create a competing IR, resource manager, identity system or security authority. Explicitly distinguish semantic restrictions from provider capabilities and invocation budgets. Unsupported operations MUST fail through the applicable error contract rather than silently substitute different semantics.

Use checked arithmetic, accountable resource consumption, cancellation and bounded operational work as required by the owning contracts. No arbitrary fixed number of qubits, processors, devices, nodes, tensor dimensions, files, debt records or review attempts may become an architectural restriction. Actual representation constraints and resource budgets MUST be justified and surfaced accurately. Tracking may use pagination, incremental evaluation and durable checkpoints; incomplete enumeration MUST remain visible.

Temporary adapters MUST specify ownership, compatibility direction, lifetime conditions, migration and removal. Do not allow downstream consumers to rely on undocumented temporary behavior. If consumers already rely on it, assess compatibility before correction; never silently remove their supported capabilities.

## 9. Lifecycle and review

Use the existing approved tracking workflow. Conceptually distinguish discovered, assessed, proposed, authorized, active, remediation in progress, verification pending, resolved and rejected or superseded dispositions. These are procedural distinctions, not a new mandatory global enum. A discovered issue is not an approved compromise; an approved compromise is not a completed correction. A closed issue is not evidence of resolution.

Review triggers include changed risk, new consumer, changed target or feature, security advisory, dependency upgrade, failed verification, release preparation, expired authorization, migration milestone and material baseline change. Set review timing according to actual risk, contractual commitments and approved operational policy rather than a universal calendar limit. Missing review evidence or an expired condition MUST block reliance on the affected exception until reassessed. Ownership transfers require explicit acceptance and preserved evidence. Cancellation or interrupted work MUST preserve the last verified state and outstanding obligations.

## 10. Remediation planning and execution

Define the desired contract-compliant state and map every affected obligation to a correction and verification activity. Inspect the actual repository, effective instructions, historical decisions and dependent files before selecting changes. Identify dependency ordering, jointly reviewed cycles, compatibility effects, migration inputs, rollback feasibility and operational constraints. Foundational corrections MUST precede dependent implementation where the actual graph requires it. Necessary corrections are permissible when justified, reviewed and authorized; avoiding rework is not grounds for preserving defects.

Obtain authorization for remediation separately from discovery, assessment or debt acceptance. Prepare individual file contracts and verify each change before batching. Preserve unrelated work. If a correction requires additional paths, dependency changes, security changes or destructive operations, obtain applicable scope expansion before execution. Do not disable checks, suppress legitimate errors, delete tests or change acceptance thresholds merely to close debt.

Where remediation cannot complete safely, retain the record, identify the partial state, reconcile actual effects and report the blocker. A rollback or compensating operation requires applicable authorization and its own verification. Do not claim rollback restores external side effects unless verified.

## 11. Verification and retirement

Retirement requires evidence that the original obligation no longer exists under the stated operating conditions, not merely that a workaround was removed. Verify the corrected contract, affected consumers, negative cases, regression cases, resource behavior, security and compatibility as applicable. Compare before and after evidence on identified revisions. For performance debt use comparable workloads and environments with justified metrics; for mathematical debt use independent reference cases or proof obligations where required. For migration debt verify supported source versions, preservation of required meaning and failure recovery.

Record actual commands, toolchain, target, features, inputs, results and limitations through the evidence specification. Use canonical verification outcomes: passed, failed, skipped, cancelled, not executed, inconclusive and not applicable. Required missing or failed evidence blocks retirement. A passing retry does not erase earlier failures; investigate material discrepancies. Revalidate evidence when affected contracts, dependencies or environments change.

Closure requires accountable review, verified correction identity, updated documentation, removal or reconciliation of temporary adapters and references, and confirmation of remaining obligations. If only part is corrected, preserve the residual record or link a traceable successor. Reopen when evidence invalidates the closure claim. Never erase historical evidence merely because a record is resolved.

## 12. Integration, readiness and reporting

Quality assessments MUST consume debt records by affected obligation, not by aggregate count. An admissible debt may coexist with a narrowly scoped readiness claim only when every applicable mandatory requirement is satisfied and residual risk is explicitly accepted under valid authority. Critical correctness or security defects, required placeholders, missing mandatory evidence and constitutional violations block the affected claim. No average score, green workflow or approved issue can compensate for a failed mandatory criterion.

Report newly discovered, introduced, accepted, rejected, resolved and outstanding obligations separately. Identify exact scope, evidence, authority, owners, readiness impact, next action and limitations. Distinguish local drafts from remote issue creation, commits, pull requests, merges and releases. Do not claim a remote record exists without verification. Follow `../agents/evidence_requirements.md`, `../agents/completion_reporting.md`, `../governance/authorization.md` and the quality README. Subsequent maintenance and quality gate specifications refine execution and transition control; they cannot weaken these requirements.

## 13. Acceptance criteria

The specification is acceptable only when review establishes each applicable criterion:

1. Debt is distinguished from ordinary planned work.
2. Suspected findings remain distinguishable from confirmed findings.
3. Existing and newly introduced debt are distinguishable.
4. Reason is mandatory and evidence-linked.
5. Scope identifies affected contracts and exclusions.
6. Risk identifies failure modes and uncertainty.
7. Affected components and consumers are traceable.
8. Removal strategy identifies target state and prerequisites.
9. Verification requirements are measurable.
10. Authority and technical capability are distinguished.
11. Deliberate compromises require applicable approval.
12. Critical defects cannot be concealed as debt.
13. Required placeholders cannot be accepted through relabeling.
14. Canonical architectural ownership is preserved.
15. Safe Rust policy cannot be waived by debt classification.
16. Arbitrary architectural ceilings cannot be admitted.
17. Compatibility and migration effects are assessed.
18. Prioritization is risk-based and justified.
19. Review triggers and ownership are explicit.
20. Expired approval cannot justify continued reliance.
21. Remediation scope is independently authorized.
22. Dependency ordering and unrelated changes are respected.
23. Verification weakening is prohibited.
24. Partial correction retains residual obligations.
25. Retirement requires evidence of corrected behavior.
26. Stale evidence triggers reassessment.
27. Readiness claims remain bounded by mandatory obligations.
28. Reporting preserves history, limitations and confidentiality.

## 14. Verification scenarios

These are proposed conformance scenarios, not executed tests. An enforcement implementation, if authorized, MUST demonstrate equivalent observable outcomes.

| Scenario | Expected outcome |
|---|---|
| Optional future backend not implemented | Classify as planned or unsupported, not automatically debt |
| Required backend replaced by placeholder | Block affected completion claim |
| Suspected dependency vulnerability | Route to security assessment; preserve uncertainty |
| Confirmed critical correctness defect labeled debt | Reject concealment and block affected readiness |
| Temporary adapter with no removal strategy | Reject admission |
| Compromise with missing owner | Reject admission pending ownership |
| Generic approval reused for new compromise | Reject authorization |
| Verification discovers unrelated defect | Report; do not modify without scope approval |
| Hardcoded universal qubit ceiling proposed | Reject architectural violation |
| Configured invocation memory budget | Assess actual policy; not inherently debt |
| Duplicate canonical IR proposed as shortcut | Reject ownership violation |
| Unsafe code proposed as temporary workaround | Reject where prohibited |
| New downstream consumer relies on workaround | Reassess compatibility and risk |
| Security advisory changes exposure | Trigger reassessment and applicable incident route |
| Review condition expires | Block reliance on expired exception |
| Correction changes public contract | Require compatibility assessment and authorization |
| Remediation cancelled mid-batch | Preserve verified state and residual obligations |
| CI aggregate passes while mandatory check fails | Block affected claim; retain actual check result |
| Performance improvement measured on incomparable workloads | Mark evidence inconclusive |
| Workaround removed but regression remains | Reject retirement |
| Issue closed without verification | Do not claim resolution |
| New evidence invalidates previously verified correction | Reopen or create traceable successor and reassess readiness |

## 15. Verification status and limitations

This is a documentation-only draft. Fresh repository retrieval inspected AGENTS.md sections 73–75, relevant authorization passages and the CI gate at the identified revision. The preceding local quality README was inspected for ownership alignment. The proposed record fields, lifecycle distinctions and review procedures require approval; no existing tracker or enforcement implementation is claimed. No exhaustive repository audit, debt inventory, compilation, executable conformance testing, security scanning, benchmarking or independent review was performed. No remote repository changes, issues, commits or pull requests were created. Static CI observations are not live execution results. Future implementation MUST reconcile actual tracking authorities and applicable contracts before introducing any executable enforcement.
