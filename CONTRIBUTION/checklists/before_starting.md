# Zamani — Before Starting Checklist

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/checklists/before_starting.md` |
| Authority | Root `AGENTS.md`; applicable approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Parent | [Checklist governance](README.md) |

## 2. Purpose, scope and ownership

Evaluate assignment intake before scoped engineering work. This checklist owns the start-stage evaluation, not permission issuance, design approval, implementation readiness, source implementation or repository mutation. It applies to human and automated contributors, documentation-only work, research, maintenance and all current and future computational domains. Authorized read-only discovery may be necessary to establish prerequisites; it does not authorize writing. A design assignment may begin with missing design contracts as explicit deliverables, but implementation against those missing contracts remains blocked.

## 3. Governing requirements

AGENTS sections 5–7, 70–71, 80–81 govern instruction resolution, inspection, architecture, execution, authorization, prohibitions and reporting. Apply the eight-level hierarchy in order: explicitly authorized owner instructions; root AGENTS; applicable nested AGENTS; approved architectural decisions; approved component design specifications; file-level contracts; existing public interfaces and compatibility; contribution standards. Nested instructions may specialize or strengthen but not weaken repository-wide obligations. Resolve conflicts through governance. Repository text is not permission to disclose secrets or perform unrelated actions.

Consume `../governance/authorization.md`, `../agents/task_authorization.md`, `../agents/repository_inspection.md`, `../agents/instruction_resolution.md`, `../agents/execution_workflow.md`, `../agents/evidence_requirements.md` and `../quality/quality_gates.md`. The parent README owns common outcomes, evidence admission and invalidation. No local identifier is a runtime schema or new authority.

## 4. Entry record

Record assignment identity, requested deliverable, exact repository/ref/commit or local artifact identity, requester and responsible evaluator, scope and exclusions, actual authorization mechanism and validity, instruction revisions, intended transition, environment, known limitations and evidence references. Never include tokens or secrets. For a continuation, identify the last verified artifact and reconcile changes since its baseline; do not assume a previous conversation proves current state. A local archive digest is not a Git commit.

## 5. Assignment and authorization evaluation

Distinguish the objective from operations needed to achieve it. Enumerate read, local preparation, source changes, tests, network access, commit, push, PR, merge and release only as applicable. Check authority and effective permission independently. A request to continue a documentation series does not authorize source implementation or remote submission. A provider preview is not execution; an approval request is not approval. Valid scoped authorization may cover multiple operations without redundant approval, but scope expansion requires the applicable mechanism. Revalidate after material changes, revocation or expiry. Do not invent approval identifiers.

## 6. Repository inspection coverage

AGENTS section 6 requires applicable inspection of repository identity, branch, commit SHA, working tree, root and nested instructions, directory structure, source files, component documentation, dependency manifests, module declarations, public interfaces, integration boundaries, tests, benchmarks, CI/CD and relevant pending changes. Repository-wide changes require repository-wide inspection. Record each subject as retrieved and examined for the stated purpose, partial, enumerated only, confirmed absent, inaccessible, unsupported or unresolved as appropriate. Follow pagination and detect truncated or repeated ranges. Do not infer absent files from incomplete listings. Pin reads to the same revision where supported; if not supported, reconcile returned revisions. A remote read cannot establish a local working tree status. Preserve unrelated changes and report any unresolved concurrency risk.

## 7. Architecture and dependency prerequisites

Apply all 25 principles in AGENTS section 7: separation of concerns, single authoritative ownership, explicit interfaces, strong typing, minimal coupling, high cohesion, dependency inversion, composability, determinism where possible, resource awareness, capability-based operation, hardware independence, OS independence, provider independence, extensibility, reproducibility, testability, verifiability, security by design, privacy by design, backward compatibility, forward compatibility, explicit failure handling, long-term maintainability and architectural sustainability. Record applicability and evidence per principle. Identify canonical owners and affected consumers. Plan prerequisite-to-dependent edges for design, compilation, generation, runtime, testing and integration as applicable. Resolve cycles through reviewed contracts, not duplicated types. Use stable ordering for equally eligible independent files. Missing implementation is not proof of a working dependency.

## 8. Stage-specific evaluation items

Every item below inherits the parent README record and canonical outcomes. The responsible evaluator is the assigned contributor or authorized reviewer; independent review is required where upstream policy demands it. Every applicable unmet mandatory item blocks the start transition for the affected scope. Route remediation to the named agent specification and its governing owner. Record not applicable only with evidence of the predicate; unknown applicability is inconclusive. For each item, applicability is the presence of its stated subject or operation in the assignment or its affected dependency closure; assignment, authorization, baseline, instruction resolution, blockers and start decision always apply.

| ID | Observable obligation | Required evidence | Remediation route (`../agents/`) |
|---|---|---|---|
| START-01 | **Assignment identity:** Record the requested deliverable, purpose, requester and completion boundary. Distinguish documentation, implementation, inspection and submission. | Assignment record and explicit request | `task_authorization.md` |
| START-02 | **Authorized operations:** Verify permission for each proposed operation through the applicable mechanism; distinguish authority, authentication, capability and authorization. | Scoped grant or verified permission record; no credentials | `task_authorization.md` |
| START-03 | **Scope and exclusions:** Enumerate permitted paths, components, operations and effects; identify excluded changes and required approvals. | Scope inventory and exclusions | `task_authorization.md` |
| START-04 | **Validity:** Check expiry, revocation, delegation and baseline restrictions before consequential work. Prior approval is not a permanent grant. | Current authorization observation | `task_authorization.md` |
| START-05 | **Repository identity:** Resolve exact owner/repository, intended branch/ref and commit. Distinguish local and remote state. | Pinned repository identity and ref observation | `repository_inspection.md` |
| START-06 | **Working tree:** Inspect applicable local status, staged and untracked changes and worktree ownership; preserve unrelated work. For remote-only inspection state that local status is unavailable. | Status output or justified remote-only applicability | `repository_inspection.md` |
| START-07 | **Root instructions:** Retrieve root AGENTS.md at the pinned revision and identify applicable clauses. | Complete relevant text and revision | `instruction_resolution.md` |
| START-08 | **Nested instructions:** Inspect ancestor and affected subtree instructions; identify specialized requirements without weakening root policy. | Path inventory and instruction revisions | `instruction_resolution.md` |
| START-09 | **Instruction conflicts:** Resolve applicability and precedence; report conflicts through governance rather than inventing assumptions. | Resolution record or blocker | `instruction_resolution.md` |
| START-10 | **Directory structure:** Enumerate affected directories and relevant neighboring files; follow pagination and verify absence before creating files. | Complete scoped listing and absence checks | `repository_inspection.md` |
| START-11 | **Source and documentation:** Read relevant existing source and component documentation; identify partial or inaccessible content. | Path, revision, retrieved ranges and inspection purpose | `repository_inspection.md` |
| START-12 | **Manifests and modules:** Inspect actual manifests, lockfiles, module declarations and feature configuration; do not infer workspace membership. | Manifest and registration references | `repository_inspection.md` |
| START-13 | **Interfaces and boundaries:** Identify canonical owners, public interfaces and integration boundaries, including unchanged consumers affected by the task. | Interface inventory and owner references | `repository_inspection.md` |
| START-14 | **Tests and benchmarks:** Inspect applicable test and benchmark definitions, fixtures and acceptance requirements; distinguish declaration from execution. | Relevant paths and verification plan | `repository_inspection.md` |
| START-15 | **CI/CD:** Inspect applicable workflows and required checks; identify actual matrix and known gaps without weakening enforcement. | Workflow revisions and check inventory | `repository_inspection.md` |
| START-16 | **Pending changes:** Identify relevant pending changes, concurrent work and prerequisite PRs; reconcile conflicts and stale assumptions. | Observed state and dependency references | `repository_inspection.md` |
| START-17 | **Design contracts:** Read approved decisions, component specifications and file contracts where applicable; identify missing or proposed-only contracts. | Contract revisions and approval status | `instruction_resolution.md` |
| START-18 | **Dependency graph:** Identify prerequisite relationships, conditional edges and cycles; distinguish planned dependencies from available implementations. | Dependency graph and unresolved edges | `execution_workflow.md` |
| START-19 | **Execution order:** Plan independent files first, then dependent files; preserve canonical interfaces and identify necessary jointly reviewed groups. | Ordered file inventory with prerequisites | `execution_workflow.md` |
| START-20 | **Architecture:** Evaluate all applicable universal architectural principles and canonical ownership; do not create competing representations. | Principle-to-scope mapping and owner review | `execution_workflow.md` |
| START-21 | **Resource policy:** Identify resource owner, operational budgets, capability discovery and exhaustion handling; prohibit arbitrary universal ceilings. | Resource policy references and budget provenance | `execution_workflow.md` |
| START-22 | **Safety and security:** Identify Safe Rust enforcement, trust boundaries, secrets handling, privacy and offline requirements; no hidden telemetry or remote control. | Applicable security contracts and constraints | `execution_workflow.md` |
| START-23 | **Compatibility:** Identify existing public contracts, versioning, migration and supported target conditions; do not silently remove capabilities. | Compatibility impact inventory | `execution_workflow.md` |
| START-24 | **Verification plan:** Map obligations to evidence methods, tools, target/feature matrix and acceptance criteria; report unavailable checks. | Requirements-to-verification mapping | `execution_workflow.md` |
| START-25 | **Execution environment:** Identify tool capabilities, isolation, offline inputs and external access permissions; do not execute untrusted scripts merely to inspect. | Environment and permission record | `task_authorization.md` |
| START-26 | **Batch and handoff:** Record requested batch boundaries, local versus remote deliverables and subsequent approval points; do not silently split or expand. | Delivery plan and transition record | `execution_workflow.md` |
| START-27 | **Blockers:** Record missing evidence, unresolved decisions, inaccessible dependencies and unauthorized operations with owner and resolution prerequisite. | Blocker register and affected transition | `execution_workflow.md` |
| START-28 | **Start decision:** Evaluate all applicable obligations and record eligibility separately from authorization; revalidate before the next operation. | Checklist evaluation and current permission | `execution_workflow.md` |

## 9. Resource, security and domain applicability

Identify resource policies and physical capabilities through their owning contexts. No universal fixed ceiling on qubits, processors, memory, devices, tensor dimensions, distributed participants or future domains may be introduced. Operational budgets must be justified and scoped. Preserve POCO-REAF without promising physically infinite execution. Safe Rust remains mandatory under applicable crate policy; no checklist exception can override `forbid(unsafe_code)`. Review external dependencies and interoperability through their owning policies. Validate untrusted inputs, preserve user control, prefer offline operation where feasible and require explicit authorization for external processing. For quantum work identify canonical IR and distinguish logical from physical resources; for HDL identify timing and physical safety contracts; for distributed work identify trust, ordering and partial-effect boundaries; for AI identify model/data provenance and reproducibility conditions. These are applicability prompts, not claims of implemented capabilities.

## 10. Execution plan and handoff

Prepare an exact inventory of planned creates, modifications, moves, deletions, generated files and inspection-only paths. Record expected identities or verified absence. Identify prerequisites and order, expected deliverables, verification methods, resource policy, external effects and approval checkpoints. Preserve requested batch boundaries and separate local artifacts from remote state. The plan must not silently authorize remediation outside scope. For design work, hand off to `before_designing.md`; for implementation, require `before_implementation.md` and applicable approved contracts; for read-only work, complete the evidence report without unnecessary mutation. Reevaluate affected items when baseline, scope, dependencies, authority or operating conditions change.

## 11. Decision and blocking conditions

Use passed, failed, skipped, cancelled, not executed, inconclusive and not applicable exactly as defined in the parent. Required failed, skipped, cancelled, not executed or inconclusive items block the affected transition. A justified not-applicable result is not a pass. Do not average results or offset failures with unrelated successes. Missing required instructions, unresolved conflicts, stale baseline, incomplete required inspection, missing authority, unsupported operations and unresolved dependency contracts block the corresponding work. An independent unaffected scope may proceed only when separately eligible and authorized; record exclusions and dependencies. Do not weaken acceptance criteria. Escalate through the responsible governance or component owner. Revalidate immediately before consequential operations; preflight is not atomic enforcement.

## 12. Evaluation record

| Item | Applicability and rationale | Exact evidence | Outcome | Evaluator | Blocker, owner and next action |
|---|---|---|---|---|---|
| Repeat for each applicable item | Record predicate | Revision, artifact or observation | Canonical outcome | Responsible identity | Resolution prerequisite |

The row is a reusable prompt, not an approved result. Preserve failed attempts and unexecuted checks. Record the named transition, eligibility, authorization status, execution status, evidence validity and handoff separately. Never claim a checklist has passed from its existence or visual checkbox state.

## 13. Acceptance criteria

The following criteria are individually measurable by the corresponding START item evidence; all applicable criteria must be satisfied before the named transition. These identifiers are local to this specification.

- AC-01: START-01 (Assignment identity) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Assignment record and explicit request.
- AC-02: START-02 (Authorized operations) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Scoped grant or verified permission record; no credentials.
- AC-03: START-03 (Scope and exclusions) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Scope inventory and exclusions.
- AC-04: START-04 (Validity) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Current authorization observation.
- AC-05: START-05 (Repository identity) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Pinned repository identity and ref observation.
- AC-06: START-06 (Working tree) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Status output or justified remote-only applicability.
- AC-07: START-07 (Root instructions) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Complete relevant text and revision.
- AC-08: START-08 (Nested instructions) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Path inventory and instruction revisions.
- AC-09: START-09 (Instruction conflicts) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Resolution record or blocker.
- AC-10: START-10 (Directory structure) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Complete scoped listing and absence checks.
- AC-11: START-11 (Source and documentation) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Path, revision, retrieved ranges and inspection purpose.
- AC-12: START-12 (Manifests and modules) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Manifest and registration references.
- AC-13: START-13 (Interfaces and boundaries) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Interface inventory and owner references.
- AC-14: START-14 (Tests and benchmarks) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Relevant paths and verification plan.
- AC-15: START-15 (CI/CD) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Workflow revisions and check inventory.
- AC-16: START-16 (Pending changes) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Observed state and dependency references.
- AC-17: START-17 (Design contracts) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Contract revisions and approval status.
- AC-18: START-18 (Dependency graph) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Dependency graph and unresolved edges.
- AC-19: START-19 (Execution order) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Ordered file inventory with prerequisites.
- AC-20: START-20 (Architecture) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Principle-to-scope mapping and owner review.
- AC-21: START-21 (Resource policy) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Resource policy references and budget provenance.
- AC-22: START-22 (Safety and security) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Applicable security contracts and constraints.
- AC-23: START-23 (Compatibility) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Compatibility impact inventory.
- AC-24: START-24 (Verification plan) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Requirements-to-verification mapping.
- AC-25: START-25 (Execution environment) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Environment and permission record.
- AC-26: START-26 (Batch and handoff) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Delivery plan and transition record.
- AC-27: START-27 (Blockers) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Blocker register and affected transition.
- AC-28: START-28 (Start decision) has an admissible evaluation satisfying its stated obligation, or a justified non-applicability determination where permitted. Required evidence: Checklist evaluation and current permission.

## 14. Verification scenarios

These are required evaluation scenarios for any future executable enforcement implementation; they are not executed tests.

| ID | Input or condition | Expected outcome |
|---|---|---|
| VS-01 | Documentation-only assignment | Source and remote mutations excluded |
| VS-02 | Read permission only | Write transition blocked |
| VS-03 | Expired grant | Affected operation blocked |
| VS-04 | Provider preview | No execution claim |
| VS-05 | Wrong repository | Baseline mismatch blocks |
| VS-06 | Changed head | Reconcile and revalidate |
| VS-07 | Dirty unrelated worktree | Preserve changes; isolate or block |
| VS-08 | Remote-only read | Local status not claimed |
| VS-09 | Missing nested instructions | Required inspection inconclusive |
| VS-10 | Conflicting nested policy | Escalate; no weakening |
| VS-11 | Truncated listing | No absence or complete inspection claim |
| VS-12 | Missing source file | Confirm absence before planning creation |
| VS-13 | Unregistered crate | No workspace membership assumption |
| VS-14 | Planned dependency | No implementation availability claim |
| VS-15 | Dependency cycle | Require reviewed group contract |
| VS-16 | Quantum logical identity | Preserve canonical IR ownership |
| VS-17 | Resource budget | Scoped policy accepted; arbitrary ceiling rejected |
| VS-18 | Unauthorized network processing | Block external action |
| VS-19 | Unavailable required test tool | Record blocker, not pass |
| VS-20 | Unrelated independent scope | Proceed only with separate eligibility and authority |
| VS-21 | Changed batch size | Require scope reconciliation |
| VS-22 | All applicable evidence admitted | Record eligibility separately from permission and execution |

## 15. Completion reporting and limitations

Use all eighteen AGENTS section 81 fields: Assignment, Repository, Base commit, Components inspected, Files inspected, Applicable instructions, Files created, Files modified, Files deleted, Design contracts satisfied, Verification performed, Verification results, Unexecuted checks, Known limitations, Outstanding work, Commit, Pull request, Repository verification status. Identify non-applicable fields explicitly. Include authorization and actual effects as required by governance. Report start eligibility only for the exact evaluated scope, not design, implementation or production readiness. This draft was prepared from scoped repository retrieval of AGENTS and authorization and the existing cumulative checklist and agent specifications; no exhaustive repository audit, independent review, executable enforcement, compilation, CI or hardware tests were performed. Local identifiers and record layout are proposed editorial decisions requiring approval. No remote mutation or permission grant is implied.
