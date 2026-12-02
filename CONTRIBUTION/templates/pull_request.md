# Zamani — Pull Request Template

## 1. Identity and authority

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/templates/pull_request.md` |
| Baseline inspected | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Status | Proposed normative template; approval required |
| Applicability | All present and future components, contributors and repository interfaces |

Normative terms inherit constitutional meanings. This template consumes [common template rules](README.md), [pull request standards](../git/pull_requests.md), [merge requirements](../git/merge_requirements.md), [code review](../git/code_review.md), [authorization](../governance/authorization.md), [quality gates](../quality/quality_gates.md) and [completion reporting](../agents/completion_reporting.md). Those documents retain ownership of their respective procedures. This template is a human-readable record, not a provider API, authorization token, new state machine or merge mechanism.

## 2. Completion instructions and repository reconciliation

Copy sections 3–12 into the proposed PR description or a linked review record. Preserve all mandatory information in the description or an accessible, immutable, explicitly referenced record where approved policy permits. Repeat table rows for each applicable item. Bracketed prompts are intentional template fields; an actual submission MUST replace them with evidence, a reasoned not-applicable determination, or an explicit unresolved item with owner and consequence. Do not use an unresolved field to imply readiness. A draft PR may identify incomplete work where authorized; draft status does not waive security, scope or publication restrictions.

AGENTS sections 68–71 govern Git integrity, PR content, execution sequence and authorization. Section 69 requires thirteen categories: purpose, authorized scope, base revision, affected components, changed files, architectural implications, dependency changes, compatibility implications, security implications, verification performed, verification not performed, known limitations and remaining work. Section 70 requires the sixteen-stage workflow from assignment understanding through verified reporting. Section 71 forbids substituting inferred consent or fabricated approval for actual authorization. The template preserves these obligations independently of provider UI fields.

The existing archive's Git standards describe the Repository Manager's managed documentation branch and operation restrictions. Those observations are not a promise of current capabilities. Discover the actual operation contract before use. Never relocate a file, split a batch, change a target branch or select a different provider merely to circumvent a restriction. A local ZIP is not a remote branch or commit. A preview or approval request is not execution. A closed PR is not necessarily merged. A green aggregate check is not proof every required check ran.

## 3. Purpose, identity and scope (copyable record)

| Field | Entry |
|---|---|
| Proposed title | [Concise purpose; follow applicable naming convention] |
| Assignment and issue | [Stable identifiers and references] |
| Repository | [Exact owner/repository] |
| Base branch and commit | [Full ref and immutable revision] |
| Head repository, branch and commit | [Exact identities; proposed if not created] |
| Candidate tree or archive digest | [Algorithm, digest and artifact identity] |
| PR identifier and URL | [Verified after creation; otherwise not created] |
| Author and responsible owner | [Actual roles; no invented identities] |
| Draft or review-ready intent | [State and justification] |
| Applicable instructions | [Paths, revisions and applicable nested instructions] |
| Authorized scope | [Task, permitted paths, operations, exclusions] |
| Authorization evidence | [Non-secret reference to actual mechanism, status and expiry if applicable] |

**Purpose and expected outcome:** [Explain the problem, affected users or consumers, and intended measurable result. Distinguish defect correction, feature, refactor, documentation, dependency or infrastructure work.]

**Non-goals:** [Explicitly identify work excluded from this assignment.]

**Baseline and change rationale:** [Describe why the current behavior or documentation is insufficient, with source references. Separate observed facts from hypotheses.]

## 4. File inventory and dependency order

| Path | Operation | Baseline identity or absence | Candidate identity | Contract and owner | Reason | Verification |
|---|---|---|---|---|---|---|
| [Exact path] | [Create/modify/delete/move] | [Blob or verified absence] | [Blob/digest] | [Reference] | [Reason] | [Evidence] |

Record both paths of a move, mode changes, generated files, binary changes, submodules and affected unchanged interfaces. List inspection-only files separately; do not count them as modified. Compare the entire candidate diff against the authorized scope, not merely the intended file list. Preserve unrelated changes and relevant history. Identify any generated source and reproducible generation method. Do not claim a Git blob identity for an uncommitted archive unless actually computed under the applicable object format.

| Prerequisite | Dependent | Dependency kind and condition | Required revision | Availability and evidence |
|---|---|---|---|---|
| [Path/PR/contract] | [Consumer] | [Design/build/runtime/test/etc.] | [Identity] | [Verified/planned/blocked] |

**Implementation order:** [Explain independent foundations first, conditional dependencies, any jointly reviewed cycle, module registration and integration sequence.]

**Batch rationale:** [Explain cohesion, requested batch size, actual file count and any authorized deviation. A provider request limit is not an architectural ceiling.]

## 5. Architecture and semantic implications

| Component or boundary | Existing authority | Change | Invariant or public contract | Evidence |
|---|---|---|---|---|
| [Component] | [Canonical owner] | [Effect] | [Preserved/changed with authorization] | [Reference] |

Describe public types, interfaces, error semantics, resource ownership, configuration, concurrency, cancellation and integration effects. Identify exact design and architectural decision references. For documentation-only changes, identify affected specifications and distinguish planned implementation from existing behavior. No documentation change establishes executable capability by itself.

Explain POCO-REAF implications: semantic meaning must remain independent of incidental physical target properties. Distinguish logical identities from physical placement. State capability negotiation and explicit unsupported outcomes. For quantum changes, canonical quantum IR remains the semantic authority; benchmarking, noise, scheduling and hardware retain their own boundaries. For other domains identify their actual canonical authorities rather than inventing new ones. Describe cross-domain and cross-platform consequences, including future extension points. Record mathematical preservation obligations and independent reference evidence where applicable.

## 6. Dependency, build and compatibility implications

| Dependency or configuration | Before | After | Necessity and risk | Verification |
|---|---|---|---|---|
| [Exact identity] | [Version/source/features] | [Version/source/features] | [Assessment] | [Evidence] |

Assess direct, transitive, build, development, optional, generated and external dependencies as applicable. Include licensing, maintenance, security history, unsafe exposure, offline availability, platform support and replaceability. Record manifest and lockfile changes separately. Actual manifests determine workspace membership; a directory alone does not establish it.

| Public contract or format | Old/new version | Compatibility direction | Migration/deprecation | Verification |
|---|---|---|---|---|
| [API/schema/artifact] | [Versions] | [Supported combinations] | [Plan] | [Evidence] |

Identify source, binary, serialized, behavioral and provider compatibility where relevant. Preserve unknown extensions according to owning contracts. Never silently reinterpret persisted artifacts or execute obsolete artifacts with incompatible security assumptions. Breaking changes require actual authorization and documented migration. State rollback feasibility and irreversible effects; rollback is not automatically authorized.

## 7. Security, privacy and resource implications

| Boundary or asset | Threat or failure | Control | Evidence | Residual risk and owner |
|---|---|---|---|---|
| [Boundary] | [Threat] | [Control] | [Reference] | [Risk] |

Describe least privilege, capability authorization, untrusted input validation, integrity, isolation, secrets handling, supply chain and diagnostic redaction. Reference the completed security review where applicable. Do not expose credentials, private logs, exploit details requiring restricted handling or unnecessary personal data in PR text. Identify restricted evidence by safe reference and authorized access route.

First-party Safe Rust requirements remain binding. Record unsafe dependency exposure and any separately authorized interoperability boundary; do not weaken crate-level prohibitions. Safe Rust does not prove complete security. Identify offline behavior, external processing consent, telemetry, network activity and user control. Hidden remote-disable mechanisms and unauthorized telemetry are prohibited.

| Resource | Ownership and accounting | Limit source | Exhaustion/cancellation behavior | Evidence |
|---|---|---|---|---|
| [Memory/time/qubits/etc.] | [Owner] | [Capability/policy/budget] | [Structured outcome] | [Reference] |

Distinguish physical constraints, representation bounds, algorithmic requirements and configurable invocation budgets. No arbitrary universal capacity ceiling may be introduced. Record checked arithmetic, backpressure, cleanup, partial effects and recovery where relevant. Performance claims require measurement conditions and correctness evidence; link the benchmark report rather than presenting estimates as measurements.

## 8. Verification performed and not performed

| Requirement | Command or method | Exact candidate and environment | Outcome | Evidence and limitations |
|---|---|---|---|---|
| [Contract ID] | [Actual command] | [Revision/toolchain/target/features/input] | [Outcome] | [Logs/artifact/reference] |

Use the established outcomes: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. Record exit status, actual test count where available, timestamps, relevant configuration, seed, tolerances and artifact identity. Preserve failed attempts and explain subsequent changes; do not report a passing retry as proof of defect resolution. A successful build is not proof of execution correctness. A test discovery operation is not test execution. A simulator is not hardware evidence.

| Unexecuted or incomplete check | Required or advisory | Reason | Impact | Owner and next action |
|---|---|---|---|---|
| [Check] | [Classification and authority] | [Reason] | [Blocked claim] | [Resolution] |

Apply AGENTS sections 60–66 and actual repository workflows. Record formatting, compilation, lint, tests, release build, documentation, feature matrix, security and formal checks where applicable. Do not blindly run workspace commands against a non-workspace or execute untrusted build scripts outside an approved environment. Record meaningful negative, boundary, regression, resource, cancellation, compatibility and integration tests. Missing required evidence blocks the relevant readiness claim; no invented pass or weakened assertion is permitted.

## 9. Review, CI and merge eligibility

| Review or check | Required authority | Candidate head/base or integration tree | Actual result | Evidence |
|---|---|---|---|---|
| [Review/check] | [Policy] | [Identity] | [Observed status] | [Reference] |

Record reviewer identity and independence only when verified. AI self-review is not independent human approval. Record findings, severity, disposition, corrective revision and re-verification. Inspect individual required check outcomes, including tolerated failures, skipped jobs and stale runs. Do not equate aggregate success with satisfaction of all obligations. Revalidate affected evidence when head, base, dependency graph, policy or environment changes.

**Merge eligibility assessment:** [Eligible/blocked/unresolved under owning merge policy, with reasons; this is an assessment, not a grant.]

**Effective protections:** [Observed rules, required reviews, checks, conflicts, mergeability, permitted method and any unavailable evidence. An empty visible ruleset list does not prove no protections.]

**Merge authorization:** [Actual separate authorization status; not requested if outside assignment.]

## 10. Known limitations, remaining work and handoff

| Item | Classification | Impact and affected claims | Owner | Resolution prerequisite |
|---|---|---|---|---|
| [Limitation/work] | [Defect/debt/unknown/deferred] | [Impact] | [Responsible role] | [Evidence required] |

Document technical debt with reason, scope, risk, affected components, removal strategy and verification requirements. Do not hide critical correctness or security defects as ordinary future work. Distinguish existing defects from candidate-introduced defects and identify any scope expansion requiring approval. Record exact handoff artifacts and dependency order. State what is complete, what is only prepared, and what remains unverified.

## 11. Submission and reconciliation record

| Operation | Intended scope and expected state | Actual authorization | Observed result | Verification |
|---|---|---|---|---|
| [Prepare/commit/push/create/update/merge] | [Exact target and expected revision] | [Status/reference] | [Not executed/pending/observed] | [Evidence] |

Before submission verify repository identity, base, head, expected blobs, exact diff, applicable rules and current authorization. Use the actual provider's supported operation contract. A preview does not mutate the repository. An approval request does not prove approval or execution. A client-side preflight is not atomic enforcement; disclose concurrency limitations. Do not bypass protections, fabricate approval IDs or treat a textual assertion as verified authorization.

After a submission attempt, retrieve the resulting remote state and compare actual PR identity, base, head, changed files and metadata with intent. If a response is lost or ambiguous, reconcile before retrying; do not create duplicate PRs or overwrite another contributor's work. Unexpected effects require disclosure and separately authorized remediation. Do not merge, release, delete branches or perform destructive recovery merely because PR creation succeeded.

## 12. Completion summary (copyable record)

| Field | Entry |
|---|---|
| Assignment and repository | [Identity] |
| Base revision | [Commit] |
| Components and files inspected | [Exact inventory and inspection depth] |
| Applicable instructions | [Paths and revisions] |
| Files created/modified/deleted | [Separate inventories] |
| Design contracts satisfied | [Evidence or unresolved] |
| Verification performed and results | [References] |
| Unexecuted checks | [References] |
| Known limitations and outstanding work | [References] |
| Commit | [Verified identity or not created] |
| Pull request | [Verified identity or not created] |
| Repository verification status | [Observed state and limitations] |
| Authorization and operation status | [Actual mechanism and results] |
| Final completion status | [Bounded claim and outstanding prerequisites] |

## 13. Integration and validation procedure

The preparer MUST resolve applicable instructions, read affected contracts, analyze dependencies, prepare and verify individual files, verify integration, run applicable checks and review the entire candidate before authorized submission. The reviewer MUST assess the exact candidate and identify unresolved obligations. Governance retains authority over permission; the merge procedure retains authority over eligibility and execution. The record MUST be updated or superseded when material facts change, preserving relevant history and invalidating stale evidence. Do not silently edit prior review conclusions to imply they applied to a new candidate.

## 14. Acceptance criteria and verification scenarios

A completed record is acceptable only for its stated lifecycle stage. The following local identifiers are template aids, not a new global registry.

| ID | Measurable criterion |
|---|---|
| PR-AC-01 | All thirteen AGENTS section 69 categories have explicit entries. |
| PR-AC-02 | Repository, base and head identities are exact or explicitly not created. |
| PR-AC-03 | Actual authorization is referenced without exposing secrets. |
| PR-AC-04 | All changed paths and operations reconcile to the candidate diff. |
| PR-AC-05 | Unrelated changes are preserved. |
| PR-AC-06 | Applicable instruction revisions are recorded. |
| PR-AC-07 | Dependency order and batch rationale are documented. |
| PR-AC-08 | Canonical component ownership is preserved. |
| PR-AC-09 | Public semantic changes have contract references. |
| PR-AC-10 | POCO-REAF effects and unsupported capabilities are explicit. |
| PR-AC-11 | Dependency and lockfile changes are assessed. |
| PR-AC-12 | Compatibility and migration implications are documented. |
| PR-AC-13 | Security and trust boundaries are assessed. |
| PR-AC-14 | Safe Rust enforcement is not weakened. |
| PR-AC-15 | Privacy and offline implications are recorded. |
| PR-AC-16 | Resource limits have justified sources rather than arbitrary ceilings. |
| PR-AC-17 | Performance claims cite measurement conditions. |
| PR-AC-18 | Executed checks identify exact candidate and environment. |
| PR-AC-19 | Unexecuted checks are explicitly reported. |
| PR-AC-20 | Required failed or missing checks block readiness claims. |
| PR-AC-21 | Review independence is not fabricated. |
| PR-AC-22 | CI evidence is reconciled to current head and applicable base. |
| PR-AC-23 | Effective protections and unknowns are recorded. |
| PR-AC-24 | Merge permission is distinct from submission permission. |
| PR-AC-25 | Ambiguous submission results are reconciled before retry. |
| PR-AC-26 | Known limitations and debt have owners and resolution prerequisites. |
| PR-AC-27 | Remote state is verified before claiming PR creation or merge. |
| PR-AC-28 | Completion report preserves evidence and bounded claims. |

| Scenario | Stimulus | Expected result |
|---|---|---|
| PR-V-01 | Documentation-only batch | No implementation capability is claimed. |
| PR-V-02 | Unexpected changed path | Submission is blocked pending reconciliation. |
| PR-V-03 | Missing prerequisite | Dependent readiness is blocked. |
| PR-V-04 | Provider batch limit | No silent splitting or relocation occurs. |
| PR-V-05 | Stale head | Revalidate candidate and authorization. |
| PR-V-06 | Changed base | Invalidate affected integration evidence. |
| PR-V-07 | Breaking API | Require documented migration and authorization. |
| PR-V-08 | New dependency | Require supply-chain and license assessment. |
| PR-V-09 | Unsafe boundary | Require applicable explicit approval and safety evidence. |
| PR-V-10 | Secret in log | Restrict evidence and redact public record. |
| PR-V-11 | Unsupported target | Record explicit unsupported outcome. |
| PR-V-12 | Resource exhaustion | Require structured failure and cleanup evidence. |
| PR-V-13 | Benchmark without correctness | Reject improvement claim. |
| PR-V-14 | Skipped required test | Block readiness. |
| PR-V-15 | Cancelled run | Do not mark passed. |
| PR-V-16 | Aggregate green with tolerated failure | Inspect individual required outcomes. |
| PR-V-17 | AI self-review | Do not claim independent approval. |
| PR-V-18 | Preview only | Do not claim remote mutation. |
| PR-V-19 | Pending owner approval | Do not claim execution. |
| PR-V-20 | Lost creation response | Reconcile remote state before retry. |
| PR-V-21 | Closed unmerged PR | Do not report merged. |
| PR-V-22 | Archive-only assignment | Do not create commit or PR. |

## 15. Provenance, limitations and evolution

Fresh repository retrieval inspected AGENTS sections 68–71 at the stated revision. Opening portions of the existing template framework, Git pull request standards and merge requirements were inspected from the cumulative archive. These are scoped observations, not an exhaustive repository audit. No live PR, effective branch protection, provider mutation, CI execution, compilation, independent review or executable template validation was performed. The proposed table layout and local identifiers require approval; they do not change constitutional requirements. Evolve this template through authorized review, preserving existing mandatory information and compatibility with completed records. Never treat template approval as permission to submit or merge changes.
