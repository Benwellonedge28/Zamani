# Zamani — Engineering Checklist Governance

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/checklists/README.md` |
| Authority | Root `AGENTS.md` and applicable approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | Human and automated contributors across all current and future domains |

Normative terminology inherits the constitution. This document specifies procedural records and evaluation responsibilities, not a runtime schema, executable enforcement mechanism or permission grant.

## 2. Purpose and ownership

Checklists MUST expose applicable obligations at engineering transition boundaries and link each conclusion to admissible evidence. They MUST NOT replace design contracts, tests, independent review, quality gates or authorization. This README owns common checklist construction, applicability, evaluation, invalidation, escalation and handoff. Individual checklists own their stage-specific questions. Quality owns transition eligibility; governance owns authority and exceptions; component owners own semantics; verification owns evidence methods; Git and CI/CD own repository operations; templates own record layouts; agents own execution and reporting. No checklist may create competing canonical types or reduce an authoritative requirement to an optional recommendation.

## 3. Repository reconciliation

AGENTS.md section 70 requires the following ordered workflow: understand assignment; verify authorization; inspect repository; resolve instructions; identify affected components; read relevant design contracts; analyze dependencies; determine implementation order; prepare individual files; verify each file; verify component integration; run applicable repository checks; review complete change set; submit authorized changes; verify resulting repository state; report evidence and limitations. Previous familiarity does not excuse any step. Section 71 separates read, documentation, implementation, commit and merge authority. Section 80 prohibits fabricated evidence, invented test results, unread-file claims, arbitrary architectural limits, duplicated authoritative representations, bypassed verification, weakened security, discarded errors, out-of-scope work, unauthorized dependencies or unsafe code, hidden telemetry or remote control, committed secrets, disguised placeholders, unauthorized capability removal, unjustified compatibility breaks, overwritten unrelated changes, unauthorized merges, unsupported absolute security claims, superficial engineering, silent assumptions, presumed correctness of generated code, concealed incompleteness and sacrificed long-term integrity. Each prohibition remains binding regardless of checklist coverage.

The contribution architecture lists exactly the eight stage documents below. The actual directory is `CONTRIBUTION/`, not the illustrative alternative spelling. Archive drafts are not evidence of remote adoption. The common template framework distinguishes records from evaluation; quality gates distinguish eligibility from permission; agent execution defines the ordered work. These boundaries are preserved.

## 4. Directory and integration contracts

| File | Transition evaluated | Primary upstream contracts | Required output |
|---|---|---|---|
| `before_starting.md` | Assignment intake to scoped work | Governance authorization; agent task authorization and inspection | Identified assignment, permitted scope, baseline, blockers |
| `before_designing.md` | Scoped work to design preparation | Instruction resolution; architectural decisions; design contracts | Ownership, requirements, affected interfaces, design prerequisites |
| `before_implementation.md` | Approved design to bounded implementation | Design and implementation readiness; file-level contracts | Dependency order, exact file scope, readiness evidence, separate authorization |
| `before_integration.md` | Individual candidates to integration | File completion; integration contracts; integration testing | Candidate identities, dependency closure, integration plan and evidence |
| `before_committing.md` | Verified change set to commit | Git commit standards; repository integrity; applicable quality gates | Exact staged inventory, checks, commit-specific authority |
| `before_pull_request.md` | Verified branch to PR submission | Git pull requests; batch management; PR template | Base/head, reviewed diff, report, submission authority |
| `before_merging.md` | Reviewed PR to merge | Git merge requirements; code review; quality gates | Current head/base, required reviews/checks, merge authority |
| `before_release.md` | Release candidate to publication/deployment | Release pipeline; production readiness; security checks | Immutable artifact identities, readiness scope, publication authority |

These transitions do not require every assignment to perform every operation. A documentation-only assignment can end with a local artifact and completion report. It cannot silently become source implementation or remote submission. The before-integration checklist evaluates prerequisites for integration; post-integration verification remains mandatory before claiming integrated completion. The before-release checklist cannot grant deployment authority or substitute for post-publication verification.

## 5. Checklist construction contract

Every stage document MUST identify its exact transition, subject, scope, upstream authority, entry prerequisites, evaluation items, evidence requirements, blocking conditions, applicability rules, authorization checkpoint, output record and downstream handoff. Items MUST be independently evaluable, expressed as observable conditions, and mapped to exact governing requirements. Split compound conditions when their outcomes or evidence differ. Grouping is permitted only when every underlying obligation remains visible. Use stable local identifiers with documented meaning; identifiers are not global runtime enums. Preserve identifiers across editorial changes; material semantic changes require versioned traceability and re-evaluation.

Each item definition MUST provide the following fields:

| Field | Required content |
|---|---|
| Item identifier | Stable identifier within the stage document |
| Requirement | Observable obligation and authoritative reference |
| Applicability | Explicit predicate based on subject, domain, feature, target or operation |
| Evidence | Required artifact, observation, test or review and admissibility conditions |
| Evaluator | Responsible role and independence requirements |
| Blocking effect | Transition affected by unmet obligation |
| Remediation route | Owning specification and responsible party |

A checkbox may be used for navigation, but its visual state has no independent evidentiary value. Do not use vague items such as 'security done' without the exact applicable security contract and evidence. No item may require a universal fixed workload size, qubit count, memory ceiling, thread count or test duration unless that value is a justified, scoped operational constraint or semantic requirement. Resource policy belongs to its existing owner.

## 6. Evaluation record and evidence

Use the following human-readable record layout; repeat rows for every applicable obligation and candidate. Blank fields are prompts in a reusable form, not acceptable unresolved fields in an approved evaluation.

| Record field | Value to record |
|---|---|
| Assignment and subject | Exact task, component, file or artifact identities |
| Transition | Named stage and intended operation |
| Baseline and candidate | Repository, ref, commit/tree/blob or local artifact digest, as applicable |
| Instruction revisions | Root and nested instructions, approved contracts and decisions |
| Operating conditions | Target, features, toolchain, provider, configuration, environment and resource policy |
| Evaluator and review | Responsible identities, independence and review references |
| Authorization | Actual mechanism, scope, status and relevant expiry/revocation conditions; no secrets |
| Evaluation time | Observation time and evidence validity conditions |
| Decision and handoff | Eligibility, blockers, limitations, next owner and separately authorized operation |

| Item | Applicable and rationale | Evidence reference | Outcome | Evaluator | Blocker or remediation |
|---|---|---|---|---|---|
| Repeat per item | Record predicate and observed conditions | Exact evidence identity | Canonical outcome | Responsible role | Required action and owner |

Evidence MUST be traceable to the exact subject and operating conditions. Record command, tool version, input identity, configuration, exit status, raw output location and limitations for executed checks. Distinguish observation from inference, proposal and historical claim. Preserve failed attempts and partial results. A digest demonstrates identity/integrity under its assumptions, not authenticity or correctness. A directory listing is not a file read. A test declaration is not execution. A PR URL is not proof of merge. A provider success response is not independent confirmation of resulting state. Sensitive evidence MUST remain access-controlled and redacted where appropriate; do not store tokens, secrets or private data in checklist records. Follow `../agents/evidence_requirements.md` for admission and provenance.

## 7. Applicability and outcomes

Use the existing quality and verification outcomes: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. Passed requires admissible evidence satisfying the obligation. Failed means observed violation. Skipped means deliberately omitted execution, not success. Cancelled means interrupted execution. Not executed means no execution occurred. Inconclusive means evidence cannot support a decision. Not applicable requires an explicit predicate and evidence that the requirement does not govern this subject. Unknown applicability is inconclusive, not not applicable. A planned future test cannot satisfy a current required gate. A missing required implementation cannot be declared irrelevant merely because it is unavailable.

Required failed, skipped, cancelled, not executed or inconclusive obligations block the named transition. Advisory findings remain visible; they do not become mandatory or optional by unilateral checklist editing. An approved alternative verification method must satisfy the same obligation. Exceptions follow governance and quality policy and cannot override constitutional prohibitions. A restricted transition authorized under applicable policy must record its precise scope and residual unmet obligations; it is not full acceptance. Do not average outcomes into a score or permit unrelated passes to offset a mandatory failure.

## 8. Lifecycle and decision procedure

1. Identify the assignment and actual requested transition; resolve applicable instructions and authorization before work requiring them.
2. Pin the baseline and candidate identities; inspect affected files, contracts, dependencies and actual configuration.
3. Select the stage checklist and enumerate all applicable upstream obligations, including obligations not yet represented by an item.
4. Determine applicability, evidence methods, evaluator responsibilities and operating conditions before evaluation. Resolve missing authoritative decisions through governance.
5. Collect admissible evidence within authorized scope; evaluate each item and record its outcome without changing the acceptance criteria to match results.
6. Route failures to their owning specification and record blockers, affected dependencies, proposed remediation and required authority. Do not execute corrective mutations without permission.
7. Evaluate the named quality gate using the complete obligation set. Record eligibility separately from authorization and execution status.
8. Immediately before a consequential operation, revalidate candidate identity, authority, effective protections and evidence freshness. Use conditional operations where supported; a client preflight is not atomic enforcement.
9. Execute only the separately authorized operation; verify actual resulting state, reconcile partial effects and report limitations.
10. Preserve the record and handoff, including unexecuted checks, outstanding work and next transition. Reopen affected evaluations when evidence is invalidated.

The sequence supplements, not replaces, the sixteen-stage constitutional workflow. Stage records can overlap in time for independent work, but dependency prerequisites cannot be bypassed. A failed item must not be silently removed from subsequent reports.

## 9. Authorization, failure and recovery

The evaluator MUST distinguish permission to inspect, prepare, modify, commit, submit, merge, publish and deploy. A checklist pass does not grant any of these permissions. Verify actual authorization through the applicable mechanism, including scope and current status. Do not fabricate approval identifiers, infer permission from earlier tasks or treat a template signature as provider authorization. Repository Manager previews and approval requests are not executed mutations. Respect actual provider constraints without redefining them as architectural limits or bypassing them through relocation or silent batching.

If a candidate changes after evaluation, stop the affected transition and determine which evidence remains valid. If authorization expires or is revoked, stop further consequential actions. If execution partially succeeds or acknowledgment is lost, inspect actual resulting state before retrying; never assume rollback or duplicate submission is safe. Recovery, revert, branch deletion, credential rotation and release withdrawal require their own authority. Preserve unrelated changes and relevant history. Escalate conflicting instructions through the approved conflict-resolution process. Record unresolved critical security or correctness defects explicitly; technical debt is not a mechanism for hiding them.

## 10. Scalability, domains and security

Checklists MUST remain usable for a single file, a crate, a heterogeneous cluster or a distributed release without imposing arbitrary architectural ceilings. Evaluation may be partitioned by dependency graph, target, feature, workload or operating condition. Aggregate results only after verifying coverage, identities, dependency closure and missing partitions. Use stable ordering where reproducibility requires it. Bound evaluation resources through authorized operational budgets; report exhaustion and cancellation honestly. No fixed number of checklist rows, workers or evidence artifacts establishes a product capability limit.

Domain-specific evidence remains owned by the relevant domain. Classical correctness requires applicable reference behavior and numerical tolerances; quantum evidence must distinguish logical and physical identities, simulator and device results, statistical uncertainty and non-copyable state; HDL evidence must distinguish simulation, synthesis, timing closure and physical validation; AI evidence must identify model/data provenance and evaluation conditions; distributed evidence must cover partial failures, ordering, reconciliation and partition behavior; embedded evidence must cover actual target constraints and safety. Future domains use explicit capability negotiation and approved contracts, not a closed domain list. No cross-domain claim may exceed its verified conditions.

Safe Rust remains mandatory under the constitution and applicable crate enforcement. Security evaluation includes trust boundaries, least privilege, validated inputs, resource exhaustion, dependency exposure, secrets protection, privacy and offline behavior. Do not introduce hidden telemetry, remote disable mechanisms or unauthorized external processing to collect evidence. Use approved local alternatives where available; disclose unavoidable external dependencies. Safe Rust alone does not prove system security. POCO-REAF requires semantic preservation across compatible realizations, not literal infinite resources or universal support for unverified targets.

## 11. Invalidation and maintenance

Bind evaluations to exact candidate, baseline, governing requirements, dependency resolution, feature/target matrix, toolchain, environment and applicable authorization. A changed input invalidates evidence when it can affect the claim; document the dependency-based impact analysis rather than automatically accepting or discarding unrelated evidence. New vulnerabilities, calibration drift, changed provider capabilities, changed branch protections or expired approvals can invalidate a previously eligible transition. Revalidate at the relevant boundary; do not invent a universal expiration period.

Checklist evolution MUST trace every added, changed or removed item to its authority and preserve coverage of mandatory obligations. Review semantic changes with affected owners. Do not weaken a checklist to pass a failing candidate. Retain historical records with their original definitions and evidence references. Migrate records without rewriting historical outcomes. Maintain compatibility of local identifiers or document mappings. If the governing contract changes, identify affected stage documents and re-evaluate impacted open assignments. Store records according to approved retention, confidentiality and resource policies, not arbitrary fixed limits.

## 12. Handoff and completion reporting

Each stage hands off the exact subject, applicable obligations, evidence references, outcomes, blockers, residual risks, unresolved decisions, authorization status and next responsible role. A downstream stage must verify the upstream record's applicability and freshness; it cannot assume a previous pass covers a different candidate. Completion reports MUST retain the eighteen fields in AGENTS.md section 81: Assignment; Repository; Base commit; Components inspected; Files inspected; Applicable instructions; Files created; Files modified; Files deleted; Design contracts satisfied; Verification performed; Verification results; Unexecuted checks; Known limitations; Outstanding work; Commit; Pull request; Repository verification status. Identify nonapplicable fields explicitly. Distinguish local artifact preparation, remote submission, merge, release and deployment. Use the existing implementation and production readiness templates where applicable. No checklist completion is itself a production readiness claim.

## 13. Acceptance criteria

The following criteria govern this framework and its downstream stage documents. Each requires review against the named source and evidence, not a self-certified checkbox.

| ID | Observable acceptance condition |
|---|---|
| AC-01 | All eight stage paths match the contribution architecture. |
| AC-02 | Each stage identifies a single explicit transition and its scope. |
| AC-03 | All sixteen constitutional workflow actions remain represented or referenced. |
| AC-04 | All twenty-five absolute prohibitions remain binding. |
| AC-05 | Every item maps to an authoritative requirement. |
| AC-06 | Every item defines an observable condition and evidence method. |
| AC-07 | Applicability is explicit and unknown applicability cannot pass. |
| AC-08 | All seven canonical verification outcomes retain their meanings. |
| AC-09 | Required missing or unsuccessful evidence blocks eligibility. |
| AC-10 | Advisory findings remain visible without unauthorized policy changes. |
| AC-11 | Candidate and baseline identities are recorded without fabrication. |
| AC-12 | Evidence is bound to operating conditions and governing revisions. |
| AC-13 | Evaluator responsibility and required independence are explicit. |
| AC-14 | Authorization is verified separately from gate eligibility. |
| AC-15 | Documentation-only work cannot silently expand into implementation. |
| AC-16 | Preview, execution and resulting-state verification remain distinct. |
| AC-17 | Partial effects and lost acknowledgments require reconciliation. |
| AC-18 | Changed candidates trigger dependency-aware evidence invalidation. |
| AC-19 | No arbitrary architectural capacity limit is introduced. |
| AC-20 | Resource exhaustion and cancellation are reported accurately. |
| AC-21 | Domain-specific evidence is evaluated by existing authorities. |
| AC-22 | Safe Rust and canonical semantic ownership remain intact. |
| AC-23 | Privacy, offline operation and secrets protection remain intact. |
| AC-24 | Exceptions cannot override constitutional requirements. |
| AC-25 | Historical outcomes and failed attempts remain traceable. |
| AC-26 | All eighteen completion-report fields remain available. |
| AC-27 | Downstream handoff includes blockers, evidence and authority status. |
| AC-28 | Checklist completion cannot be misrepresented as production readiness. |

## 14. Verification scenarios

These are proposed review scenarios for the framework and stage documents, not executed tests. Use representative authorized fixtures; choose sizes and environments according to applicable contracts.

| ID | Scenario | Expected result |
|---|---|---|
| VS-01 | Compare stage inventory to architecture | Eight exact paths, no competing stage authority |
| VS-02 | Documentation-only assignment | Local preparation permitted within scope; source and remote mutation not inferred |
| VS-03 | Unread file reported as inspected | Evidence rejected; report corrected |
| VS-04 | Required test skipped | Transition blocked |
| VS-05 | Cancelled check with partial output | Cancelled recorded; no pass |
| VS-06 | Applicability unknown | Inconclusive; resolve before required transition |
| VS-07 | Proven nonapplicable target-specific obligation | Rationale and evidence retained |
| VS-08 | Mandatory failure amid many passes | Failure blocks; no averaging |
| VS-09 | Approved equivalent verification method | Same obligation demonstrated with traceable evidence |
| VS-10 | Attempted constitutional exception | Rejected regardless of checklist result |
| VS-11 | Candidate changes after review | Affected evidence invalidated and re-evaluated |
| VS-12 | Authorization revoked after eligibility | Consequential operation stopped |
| VS-13 | Provider preview succeeds | No execution or remote completion claimed |
| VS-14 | Commit acknowledgment lost | Inspect actual state before retry |
| VS-15 | Distributed evaluation partition missing | Coverage incomplete; required gate blocked |
| VS-16 | Evaluation budget exhausted | Resource-limited outcome recorded, no architectural cap inferred |
| VS-17 | Simulator result offered as physical quantum evidence | Scope mismatch rejected |
| VS-18 | HDL simulation offered as physical timing closure | Scope mismatch rejected |
| VS-19 | Evidence includes secret or unauthorized telemetry | Restricted handling and remediation; no disclosure |
| VS-20 | Checklist item removed to avoid failure | Coverage regression rejected |
| VS-21 | Merged PR offered as production certification | Production evidence still required |
| VS-22 | Handoff lacks unexecuted checks or outstanding work | Completion report incomplete; correct before acceptance |

## 15. Integration status and limitations

This foundational document MUST precede the eight dependent stage checklists. Each subsequent document MUST consume this framework, preserve existing governance and quality requirements, and identify its exact upstream contracts. The proposed local identifiers, record layout and stage descriptions are editorial decisions requiring review; they do not establish new constitutional authority. Any conflict with approved requirements MUST be resolved before adoption, not concealed by rewriting the requirement.

Repository retrieval in this drafting session covered relevant sections of `AGENTS.md` and the checklist inventory in `CONTRIBUTION/ARCHITECTURE.md` at the identified revision. Opening portions of `quality/quality_gates.md`, `templates/README.md` and `agents/execution_workflow.md` were inspected in the cumulative local archive. Exhaustive repository inspection, independent review, executable checklist enforcement, CI execution, compilation, security scanning, hardware testing and release exercises were not performed. No remote repository mutation or pull request is authorized by this document. Archive integrity verification establishes preservation of the local draft baseline only. Adoption and implementation of enforcement remain separate assignments.
