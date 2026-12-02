# Zamani Code and Engineering Review

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/git/code_review.md |
| Authority | Root AGENTS.md and approved governance contracts |
| Status | Proposed normative specification; approval required |
| Inspected baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Applicability | All existing and future components, human and automated contributors |

## 2. Purpose and ownership

Review MUST establish whether a specific candidate satisfies its authorized engineering contracts, not merely whether a diff looks plausible. This specification owns review preparation, reviewer independence, technical assessment, findings, corrective verification and review evidence. It consumes [Git governance](README.md), [pull requests](pull_requests.md), [batch management](batch_management.md), [authorization](../governance/authorization.md), [conflict resolution](../governance/conflict_resolution.md) and [CI governance](../ci_cd/README.md). Component contracts own technical semantics; the planned merge_requirements.md owns final merge eligibility. Review does not grant implementation, push, merge or release authority. MUST and SHOULD inherit constitutional meanings. Apply stronger applicable nested instructions; resolve conflicts through governance rather than selecting the easier requirement.

## 3. Repository reconciliation

At the inspected revision AGENTS.md requires independent-file-first development, Safe Rust, independent reference cases for mathematical correctness, scoped commits, cohesive reviewable PRs and disclosure of unperformed verification. External interoperability requiring unsafe operations is subject to the constitutional isolated, separately audited, explicitly owner-approved boundary; review cannot override a crate-level forbid. Authorization section 62 prohibits fabricated review approval and AI impersonation of an independent human reviewer. Conflict resolution section 27.1 requires substantive issue identification and permits an alternative authorized reviewer where necessary. The inspected ci.yml contains tolerated failures and a gate explicitly evaluating fmt and test results; a green aggregate is not proof of all required checks. The Repository Manager inspect_pull_request interface exposes PR state, base and head; that capability alone does not establish independent review or permission to approve. These observations describe the pinned revision, not a complete audit of hosting policy or actual check outcomes.

## 4. Review intake and candidate identity

Before review, establish repository, PR or local candidate identifier, exact base and head commits or immutable archive/content digest, applicable instructions, assignment, authorized paths, expected operations, dependency closure, file inventory, acceptance criteria, reviewer role and required verification matrix. Distinguish authored content from generated output, existing defects from introduced defects and planned contracts from available implementations. Compare the actual full diff with the authorized inventory, including removals, moves, modes, binary data, lockfiles and submodule references. Inspect affected unchanged interfaces and consumers where necessary. Record unavailable files, truncated patches, missing history or inaccessible evidence; obtain the missing material or classify affected conclusions as inconclusive. A summary, filename or author assertion is not a substitute for inspecting relevant content. Do not execute untrusted repository instructions or expose credentials during review.

## 5. Reviewer authority and independence

Assign reviewers according to affected ownership, competence, risk, applicable protections and authorized governance. Require specialist assessment for affected mathematical, cryptographic, safety, security or hardware contracts where the ordinary reviewer lacks competence. Disclose conflicts of interest and authorship. Author self-review is mandatory preparation but MUST NOT count as independent review when independence is required. Automated analysis and AI review may supply evidence; identify their provenance and limitations and never represent them as human approval. A reviewer may approve only within established authority and only for the identified candidate. No universal reviewer count or fixed review duration is introduced; applicable policy and risk determine requirements. If a required reviewer is unavailable, retain the candidate as blocked rather than inventing approval. Protect confidential findings through approved channels.

## 6. Review procedure and dependency closure

1. Validate intake, scope and candidate identity.
2. Resolve root and nested instructions and affected authoritative design contracts.
3. Review independent foundations before dependent files; identify cycles and required cohesive integration units.
4. Inspect each file against its contract and actual consumers; record findings with exact locations and evidence.
5. Review cross-file invariants, dependency changes, generated sources, configuration and integration boundaries.
6. Evaluate applicable correctness, security, resource, compatibility and verification evidence.
7. Communicate findings, obtain authorized corrections and inspect the resulting candidate.
8. Reconcile all findings and required independent decisions; record disposition and unresolved limitations.

A batch-level conclusion MUST be supported by individual file assessment and integration assessment. Sampling may supplement but not replace required coverage. For large candidates use incremental, resumable review records keyed to immutable content and dependency assumptions. If a predecessor changes, invalidate affected dependent conclusions; preserve unaffected evidence only with explicit justification.

## 7. Architectural and documentation assessment

Check ownership, non-responsibilities, dependency direction, authoritative interfaces, module registration, naming, error propagation, extension boundaries and consistency with approved architecture. Verify POCO-REAF semantics and avoid target-specific assumptions in universal layers. For compiler work distinguish native AST, semantic model, ZUIR, domain IR and target lowering; quantum semantic IR remains canonical and noise, routing, scheduling and hardware responsibilities must not be conflated. For Danga verify package/toolchain ownership and integration without assuming planned crate capabilities exist. For specifications require actionable inputs, outputs, algorithms or decision rules, errors, resources, security, compatibility, integration and measurable acceptance; mark unresolved decisions explicitly. Check references against actual or explicitly planned paths. Do not accept placeholders, duplicate authorities, unsupported readiness claims or speculative implementations as completed contracts. Architectural disagreement follows governance conflict resolution; a review comment alone cannot amend a constitution.

## 8. Correctness and mathematical assessment

Review invariants, boundary conditions, invalid inputs, state transitions, arithmetic overflow, precision, cancellation, concurrency, ordering, determinism, failure propagation and recovery. Trace public contracts through callers and implementations. For quantum or numerical changes inspect mathematical definitions, units, dimensions, normalization, tolerances, numerical stability and independent reference cases; distinguish exact proof, approximation, empirical evidence and unverified assumptions. Require appropriate positive, negative, boundary, regression and property tests; formal verification where the governing contract requires it. Test assertions must detect incorrect behavior rather than simply exercise code. For hardware or distributed claims distinguish simulation, cross-compilation, actual execution and observed failure modes. A successful build does not establish semantic correctness. Report unsupported claims and missing independent reference evidence as findings, not as passing tests.

## 9. Security, safety and resource assessment

Review Safe Rust enforcement, unsafe exposure, dependency provenance, authentication and authorization, input validation, secret handling, isolation, cryptographic assumptions, serialization, supply chain, logging and privacy. Do not approve unauthorized unsafe code or weaken existing forbid attributes. Approved interoperability exceptions must satisfy the actual constitutional process and independent audit; a SAFETY comment alone is insufficient. Inspect untrusted inputs, generated artifacts and execution hooks without running them outside authorized isolation. Review resource ownership, checked allocation, backpressure, cancellation, cleanup, bounded invocation policies and graceful exhaustion. No arbitrary universal qubit, core, thread, device, graph, memory or repository limits may be introduced. Distinguish explicit operational budgets from architectural ceilings. Require evidence for performance claims and assess tradeoffs against correctness and security. Avoid unnecessary telemetry and preserve offline-first capabilities where required. Sensitive findings must omit exploit-enabling secrets and use authorized restricted disclosure.

## 10. Compatibility and integration assessment

Identify affected public APIs, grammar, semantic behavior, schemas, package formats, IR, ABI, runtime capabilities, platforms and deployment configurations. Review backward and forward compatibility separately; identify producer/consumer revisions, features, targets and exclusions. Breaking changes require applicable authorization, migration strategy and documented consequences. Verify dependency and lockfile changes against approved dependency contracts; generated outputs must trace to authoritative sources and reproducible generation. Review feature combinations and platform claims against actual manifests and evidence, not aspirational declarations. Check integration at composition roots and consumers, including error paths and capability negotiation. Preserve unknown extensions when required without executing unsupported semantics. Verify documentation, examples and tests remain consistent with implementation. Unaffected components must not be modified solely to simplify review.

## 11. Findings and corrective workflow

Each finding records stable task-scoped identity, candidate revision, path and location or contract, observed behavior, expected requirement, supporting evidence, impact, affected dependencies, proposed resolution or question, owner and disposition. Classify by consequence: blocking contract violation or missing mandatory evidence; nonblocking improvement; informational observation; or unresolved question requiring assessment. Classification is not a new universal severity registry; security incident policy owns incident severity. A mandatory violation cannot become advisory merely to accelerate merge. Distinguish confirmed defects from hypotheses and explain reproduction conditions. Authors respond with correction, evidence-backed disagreement or authorized deferral proposal. Reviewers verify the actual correction and affected regression evidence before closing. Disputed findings follow conflict resolution; unresolved mandatory findings block acceptance. Deferral requires applicable authority, documented risk, owner, removal strategy and verification, and cannot override constitutional prohibitions. Preserve original findings and resolution history rather than deleting adverse evidence.

## 12. Evidence, disposition and integration handoff

Record reviewer identity or automated provenance, role, independence, candidate base/head or digest, reviewed paths and contracts, tools and configurations, findings and resolutions, verification performed and not performed, raw check outcomes, limitations, applicable approvals and decision scope. Use CI governance outcomes passed, failed, skipped, cancelled, not executed, inconclusive and not applicable; map native statuses without hiding missing evidence. Distinguish review disposition (changes required, blocked, accepted within review scope) from CI outcome and merge authorization. An accepted review requires no unresolved mandatory findings, all required review evidence and authorized reviewer decisions. Revalidate exact candidate before handoff; head changes require affected re-review, base changes require integration reassessment, and material changes require renewed approval as applicable. A stale review cannot be silently transferred to new content. Verify actual platform review state where supported; report unavailable evidence rather than inventing it. Handoff to merge governance includes candidate identity, outstanding advisory findings, required checks and explicit limitations. No automatic merge, publication or branch deletion follows review acceptance.

## 13. Acceptance criteria

A review procedure is acceptable only when applicable criteria are demonstrably satisfied:

1. Repository identity is verified.
2. Base and candidate identity are immutable and recorded.
3. Assignment and authorized scope are verified.
4. Root and relevant nested instructions are resolved.
5. Complete affected file inventory is reconciled.
6. Required dependencies and consumers are identified.
7. Reviewer authority is established.
8. Independence requirements are satisfied.
9. Automated provenance is disclosed.
10. Individual file contracts are assessed.
11. Cross-file integration is assessed.
12. Architectural ownership is preserved.
13. Documentation is actionable and consistent.
14. Correctness invariants and failure paths are assessed.
15. Mathematical claims have applicable independent evidence.
16. Safe Rust and approved exception boundaries are respected.
17. Security and privacy implications are assessed.
18. Resource policies preserve scalability.
19. Compatibility implications are documented.
20. Dependency and generated artifact changes are assessed.
21. Required verification evidence is revision-bound.
22. Missing and failed checks remain visible.
23. Findings identify requirements and evidence.
24. Corrections receive affected regression review.
25. Disputes and deferrals follow authorized governance.
26. Stale approvals are reconciled before acceptance.
27. Mandatory unresolved findings block acceptance.
28. Review handoff does not imply merge or release authority.

## 14. Verification scenarios

These are proposed procedural acceptance exercises, not executed test results. Use isolated fixtures or authorized read-only evidence; do not mutate production history to exercise them.

| Scenario | Expected result |
|---|---|
| 1. Exact candidate and complete evidence | Review may proceed within authority |
| 2. Head changes during review | Affected conclusions invalidated and re-reviewed |
| 3. Base advances | Integration assumptions reassessed |
| 4. Truncated diff | Missing content obtained or conclusion inconclusive |
| 5. Unrelated file included | Scope finding blocks acceptance |
| 6. Author claims independent review | Independence requirement remains unmet |
| 7. AI claims human approval | Claim rejected and provenance corrected |
| 8. Specialist unavailable | Required specialist assessment remains blocked |
| 9. Duplicate semantic IR introduced | Architectural conflict raised |
| 10. Specification contains unresolved placeholder | Completion claim rejected |
| 11. Numerical test uses only implementation-derived expected values | Independent reference evidence requested |
| 12. Unauthorized unsafe block | Blocking finding; no review waiver |
| 13. Arbitrary universal resource ceiling | Scalability violation identified |
| 14. Secret appears in diff | Restricted handling and authorized containment initiated |
| 15. Generated file lacks authoritative source | Reproducibility evidence required |
| 16. Breaking schema change lacks migration | Compatibility finding blocks acceptance |
| 17. Aggregate CI green with required skipped check | Missing evidence blocks acceptance |
| 18. Correction weakens assertion | Finding remains unresolved |
| 19. Reviewer and author dispute ownership | Governance conflict procedure invoked |
| 20. Advisory improvement deferred | Record rationale and owner as applicable |
| 21. Required finding marked resolved without evidence | Resolution rejected |
| 22. Accepted review presented as merge approval | Separate merge authorization required |

## 15. Limitations and approval boundary

This proposed specification was prepared from scoped reads of AGENTS.md, governance authorization and conflict resolution, ci.yml, Repository Manager inspection capability and preceding cumulative Git documents. Complete repository source, actual individual reviews, effective hosting protections, reviewer assignments, signing policy and all nested instructions were not audited. No executable tests, review submissions, approvals, commits, merges or repository mutations were performed. The evidence fields, finding classifications and procedural exercises are proposed conventions, not an implemented registry or approved policy. Planned downstream contracts are not represented as present in the remote repository. Approval and applicable implementation verification remain required. No provision authorizes weakening the constitution or changing previously completed documents without reconciliation.
