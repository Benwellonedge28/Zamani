# Zamani Bug Resolution

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/maintenance/bug_resolution.md` |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Authority | Root `AGENTS.md` and approved subordinate contracts |
| Applicability | All current and future components, domains, targets, artifacts and contributors |

Normative terminology inherits the constitution. This document defines the corrective engineering procedure, not an executable defect tracker, permission grant, new runtime subsystem or certification of existing implementations.

## 2. Purpose and ownership

Bug resolution MUST restore the approved contract, prevent recurrence and establish evidence of the correction. A symptom disappearing is insufficient. A correction MUST NOT introduce competing canonical representations, unauthorized dependencies, unsafe Rust, arbitrary architectural ceilings or undocumented semantic changes.

`bug_reporting.md` owns intake and initial evidence; this document owns causal investigation, correction planning, implementation coordination and defect closure. `incident_response.md` owns active incident coordination and containment; security procedures own restricted vulnerability handling; `refactoring.md` owns behavior-preserving restructuring; `migration.md` owns migration execution; quality owns acceptance and debt admission; governance owns authorization; CI/CD owns verification execution and pipeline failure handling; Git owns repository transitions. Component owners retain authority over semantic contracts. Use references to existing evidence instead of duplicating canonical records.

## 3. Repository reconciliation

At the inspected revision, AGENTS sections 60–65 require meaningful tests, preservation of assertions, repository-specific testing organization, evidence-driven performance, confidential diagnostics, CI integrity and applicable verification. Section 73 requires identification of affected contracts, authoritative owners, historical decisions and compatibility consequences before authorized correction. Section 74 requires explicit technical debt and prohibits concealing critical defects. Section 75 requires explicit compatibility mechanisms and prohibits blind execution of older artifacts whose assumptions conflict with current security requirements.

Authorization section 25 permits bounded maintenance including bug, documentation, compatibility, dependency, performance, resource, security and test corrections. It does not authorize unrelated improvements. The contribution architecture assigns this file to maintenance. The cumulative archive's maintenance README, bug reporting, quality gates and CI/CD failure resolution documents establish complementary responsibilities; they remain proposed specifications, not evidence of deployed enforcement.

## 4. Resolution intake and baseline

Accept a report by stable reference, retaining original observations, affected revisions, reproduction inputs, expected behavior and uncertainty. Record whether the report is confirmed, suspected, duplicate, incompatible with the approved contract, or insufficiently evidenced. These are procedural descriptions, not mandatory global enumerations. A duplicate MUST link to the original investigation and retain materially distinct evidence. A report lacking reproduction MUST NOT be dismissed solely for that reason, particularly for intermittent failures or security defects.

Identify the exact repository, commit/tree, affected artifact digest, component owner, relevant instructions, target, feature set, toolchain, dependencies, configuration, provider and execution conditions. Distinguish local modifications from committed state. Preserve unrelated work. Determine whether the defect affects source, specification, generated output, integration, deployment, external dependency or environmental assumptions. A failure in an external provider does not automatically establish a defect in Zamani, but incorrect handling of that failure may do so.

Before executing reproduction commands, inspect their effects and obtain applicable authority for network access, hardware execution, data access, expenditure and mutation. Use isolated environments and synthetic or authorized sanitized inputs. Do not execute arbitrary commands embedded in reports. Preserve original evidence securely; redact derived records without changing their meaning. Escalate active harm to incident response and restricted vulnerabilities to security procedures. Do not delay containment while waiting for a complete causal analysis.

## 5. Reproduction and causal investigation

Establish the expected result from the authoritative contract, not from current implementation behavior alone. If contracts conflict or are incomplete, identify the owner and resolve the design decision through governance before selecting a correction. Distinguish a contract violation from an unsupported feature, invalid input, environmental failure or enhancement request.

Reproduce the failure against the identified baseline where safe and feasible. Capture commands, inputs, outputs, exit status, configuration, seed, scheduling assumptions, artifact identity and environmental conditions. Minimize the reproduction while retaining the same failure mechanism. Preserve the original case; a minimized case is additional evidence. Use controlled comparisons to isolate variables. Historical bisection MAY be used in an authorized isolated checkout, accounting for changing dependencies, generated artifacts and incompatible historical build environments. Do not rewrite history or modify shared branches to investigate.

Document causal hypotheses, supporting and contradicting observations, experiments and remaining uncertainty. Identify the triggering condition, violated invariant, propagation path, missing prevention or detection control, and affected outputs. Distinguish root cause from contributing conditions. A crash site, stack trace, last changed line or successful retry is not sufficient proof of cause. Multiple causes MAY require separately verified corrections. If causality cannot be established, record the investigation as inconclusive and define the next evidence needed; mitigation may be justified but MUST NOT be represented as verified resolution.

For intermittent failures, use controlled schedules, replay records, event ordering, fault injection and statistical evidence appropriate to the contract. Preserve failed and successful attempts. Do not repeatedly rerun until a pass and discard failures. For mathematical or numerical defects, establish independent reference results, precision assumptions, tolerances and applicable invariants. Quantum hardware sampling requires justified statistical confidence, calibration and execution conditions; simulator evidence MUST NOT be represented as physical hardware verification.

## 6. Impact and dependency analysis

Map the violated contract to its authoritative component, file contracts, public interfaces, consumers, producers, adapters, serialization formats, resource policies, security boundaries and deployment artifacts. Inspect actual imports, registrations, manifests, feature conditions and integration paths. Include reverse dependencies, generated sources, tests, documentation, examples and compatibility fixtures where affected. Distinguish confirmed impact, plausible impact requiring investigation and verified unaffected scope.

Evaluate historical versions and supported configurations according to evidence, not assumed universal support. Identify affected stored artifacts and in-flight operations where applicable. Determine whether correction requires invalidation, regeneration, migration, advisory, rollback or recovery. Do not assume recompilation repairs persisted state or previously emitted incorrect results. Record uncertainty about deployed versions and external consumers rather than claiming complete coverage.

Assess severity from consequences, exposure, exploitability where applicable, recoverability, semantic corruption, affected users and operational conditions. Prioritize with component and security owners; do not use arbitrary universal scoring thresholds. A silent wrong result may be more consequential than an explicit failure. Resource exhaustion, cancellation failure and deadlock MUST be evaluated for their actual safety and availability effects. Critical correctness and security defects MUST remain visible and block affected acceptance where required; debt classification cannot waive them.

## 7. Corrective design and authorization

Prepare a correction plan referencing the report, causal evidence, baseline, affected contracts, exact paths and operations, dependency order, expected behavior, compatibility impact, security impact, resource implications, test obligations and acceptance criteria. Compare feasible alternatives, including correction at the owning boundary, explicit rejection of invalid input, adapter repair, dependency correction, migration and authorized containment. Explain why the selected approach addresses the cause without introducing unnecessary architectural change.

A correction MUST enforce the approved invariant at the responsible boundary rather than scatter redundant checks or duplicate authority. If the existing contract itself is defective, obtain the applicable architectural decision and update dependent specifications coherently. Preserve public contracts unless an authorized compatibility change is necessary. Do not silently reinterpret valid historical inputs. Temporary mitigations require explicit scope, reason, risk, affected components, removal strategy and verification under technical debt governance; critical defects remain unresolved until their required correction is verified.

Obtain applicable authorization before mutation. Read access, report intake, verification permission and prior approval of another defect do not authorize correction. Scope expansion, dependency changes, public API changes, migrations, publication, rollback and destructive operations require their own applicable authorization. Emergency authority remains bounded. If the baseline or approved plan changes materially, revalidate before execution. Do not bundle unrelated improvements. Record rejected alternatives and unresolved decisions sufficiently for future maintainers.

## 8. Corrective implementation

Follow independent-file-first execution: establish the approved file contract, identify prerequisites, implement and verify each eligible file, then verify dependent integration. Where a genuine dependency cycle requires coordinated implementation, document the group contract and verify it together; do not fabricate isolated compilation. Preserve existing correct behavior and unrelated modifications. Update authoritative generation inputs rather than hand-editing generated outputs unless explicitly authorized. Regenerate and verify affected outputs reproducibly.

Use Safe Rust and enforce crate-level safety policy. Do not bypass ownership, lifetime, validation, error propagation or capability checks to suppress a failure. Preserve canonical identifiers, IRs, resource and configuration authorities. In particular, domain adapters MUST NOT invent a second semantic authority to repair a translation defect. Apply checked arithmetic, validated conversions and explicit errors where required; do not silently truncate, saturate or substitute defaults unless the approved semantics require it.

Resource corrections MUST account for allocation, release, reservations, cancellation, partial failure, backpressure and concurrency where applicable. Derive operational limits from actual capabilities, configured policy, representation constraints and available resources. Do not introduce arbitrary universal ceilings on devices, qubits, processors, tensor dimensions, memory, participants or future domains. Document complexity and failure behavior. Correct resource leaks and inconsistent accounting at their owning boundary; increasing a timeout or capacity alone is not proof of correction.

Maintain confidentiality and explicit authorization for external diagnostic transmission. Do not introduce hidden telemetry, remote control or credential exposure. Dependency remediation MUST follow dependency review, licensing, lockfile and compatibility procedures. Security corrections MUST preserve evidence in restricted channels and avoid publishing exploit-sensitive details before authorized disclosure. Corrected documentation MUST match actual behavior, not intended future functionality.

## 9. Regression prevention and test design

Create a meaningful regression test for the violated contract where feasible. Demonstrate that it detects the original failure on the affected baseline or through a justified equivalent controlled experiment. Record when historical execution is unavailable or unsafe. A test that passes both before and after the change without distinguishing the defect is insufficient as sole regression evidence. Use independent oracles, explicit assertions and negative controls. Do not encode the incorrect implementation as expected behavior.

Cover the triggering input, neighboring valid and invalid cases, boundary conditions, relevant features and targets, failure paths, cancellation, concurrency, serialization and resource exhaustion as applicable. Test the prevention boundary and affected consumers. For stochastic behavior, use a justified statistical method and record uncertainty; do not choose seeds or tolerances solely to make tests pass. For numerical changes, document precision, rounding, stability and error bounds where required. For distributed defects, exercise partitions, retries, duplicate messages, ordering and partial failure as applicable to the actual contract.

Preserve existing tests and assertions. If a test is itself incorrect, identify its violated contract and obtain applicable authorization for correction, preserving meaningful coverage. Do not delete a failing test merely to pass CI. Test fixtures MUST be safe, reproducible, appropriately licensed and free of unauthorized sensitive data. Follow existing test organization and applicable testing specifications. If a regression cannot be directly automated, document the alternative verification, its limitations and the applicable acceptance decision; do not silently waive mandatory evidence.

## 10. Compatibility, migration and recovery

Evaluate source, API, ABI where promised, language semantics, IR, package, artifact, configuration, protocol and persistent-state compatibility. Distinguish correction of behavior outside the contract from a breaking change to supported behavior. Even a justified bug fix may affect consumers relying on historical behavior; document the impact and obtain applicable approval. Use versioned formats, adapters, explicit capability negotiation and documented deprecation where appropriate. Preserve unknown extensions when required by the owning schema.

If persisted data or emitted artifacts may be corrupted, identify affected versions and safe detection mechanisms. Do not automatically execute or migrate untrusted historical artifacts. Migration MUST follow the migration specification, including validation, recovery and evidence of preserved meaning. A source fix does not establish recovery of previously corrupted state. Where recovery is impossible, disclose loss and affected scope rather than claiming restoration.

Plan rollback or forward recovery according to compatibility and security constraints. A rollback MUST NOT restore a known exploitable version or incompatible data format without an authorized risk decision that respects mandatory safety requirements. Verify recovery on representative authorized conditions; distinguish simulated recovery from actual deployment. Publication and operational changes remain separately authorized. Preserve provenance and communicate affected versions and limitations through approved channels.

## 11. Verification and acceptance

Verify the exact correction candidate, including relevant unchanged dependencies and integration boundaries. Execute applicable formatting, compilation, linting, tests, documentation, feature-specific, security, formal and performance checks according to actual repository configuration and approved component contracts. Use workspace-specific commands only when the repository is configured accordingly. Record exact commands, environment, inputs, artifact identities, outcomes and evidence. Map native tool results to passed, failed, skipped, cancelled, not executed, inconclusive or not applicable; justify applicability. A tolerated failure is not a substantive pass.

Verify the original failure no longer occurs under the recorded conditions, the invariant is enforced, valid behavior remains intact and affected integrations satisfy their contracts. Test adverse paths and recurrence prevention. For performance corrections, compare equivalent workloads and conditions with justified measurement methods; do not trade correctness, security, safety, reproducibility or maintainability for speed. Hardware and provider claims require evidence for the actual claimed conditions. Cross-compilation alone does not demonstrate execution.

Evaluate file and component completion obligations and applicable quality gates. A missing mandatory check, unresolved failure or inconclusive required evidence blocks the affected acceptance. Record unexecuted checks and known limitations explicitly. Do not infer successful verification from a merged PR, green dashboard, generated code, compilation or unit tests alone. Changes to source, dependencies, configuration, target, policy or artifact identity invalidate affected evidence; re-evaluate before submission and closure. Obtain appropriate review without fabricating independent approval.

## 12. Closure, recurrence and handoff

Maintain a resolution record referencing the report, causal analysis, affected contracts, authorization, correction inventory, tests, compatibility decisions, evidence, residual risk and outstanding work. Distinguish correction prepared, locally verified, submitted, merged, released and deployed; none implies the next. Verify resulting repository and artifact state independently where supported. A successful tool response alone does not establish intended effects.

Close as resolved only for the explicitly identified scope when the cause is addressed, applicable regression and integration evidence passes, required review and repository transitions are verified, and remaining obligations are either satisfied or explicitly outside the closure scope. If deployment or data recovery is required for the claimed resolution, verify it separately. A workaround, temporary mitigation, deferred correction, duplicate report or inability to reproduce MUST NOT be represented as a verified fix. Link outstanding work and retain ownership. Reopen when recurrence, invalidated evidence or newly affected conditions undermine the closure claim.

Provide a handoff containing reproduction instructions, causal explanation, corrected contract, affected versions, verification conditions, migration or recovery requirements and residual uncertainty. Follow AGENTS task reporting requirements, including assignment, repository, base commit, inspected components and files, applicable instructions, created/modified/deleted files, contracts satisfied, verification performed and results, unexecuted checks, limitations, outstanding work, commit, PR and repository verification status. Use not applicable where appropriate; never invent remote identities. Preserve sensitive evidence with authorized access and retention. Do not require a particular tracker, fixed record capacity or arbitrary retention period.

## 13. Measurable acceptance criteria

A resolution assessment MUST establish the following applicable obligations with traceable evidence. These criteria supplement, not replace, the owning quality and component contracts.

1. Report identity and original observations are retained.
2. Repository, baseline and affected artifact identities are recorded.
3. Expected behavior is traced to an authoritative contract.
4. Conflicting or incomplete contracts are resolved or explicitly block correction.
5. Reproduction conditions and outcomes are recorded, including unsuccessful attempts.
6. Causal hypotheses are supported or rejected by recorded evidence.
7. Trigger, violated invariant and propagation path are identified or uncertainty disclosed.
8. Affected dependencies and reverse consumers are assessed.
9. Affected versions, configurations and deployment scope are identified or marked unknown.
10. Severity and escalation decisions are justified by consequences.
11. Sensitive evidence is protected and external transmission authorized.
12. Correction alternatives and selected design are justified.
13. Exact correction scope and applicable authorization are recorded.
14. File contracts and dependency order are established before implementation.
15. Canonical ownership and Safe Rust policy remain intact.
16. Resource handling and limits derive from approved policy and actual constraints.
17. Error, cancellation and partial-failure behavior satisfy applicable contracts.
18. Regression evidence distinguishes the original defect from corrected behavior.
19. Existing meaningful assertions and coverage are preserved.
20. Applicable negative, boundary and integration tests pass.
21. Mathematical or stochastic claims use justified independent verification where applicable.
22. Compatibility impact and required migration or recovery are assessed.
23. Applicable security, performance and feature-specific evidence is recorded.
24. Required quality gates pass for the exact candidate and claimed conditions.
25. Missing, failed or stale evidence is disclosed and blocks affected acceptance.
26. Review and authorized repository transitions are independently verified where required.
27. Closure distinguishes correction, merge, release, deployment and recovery scope.
28. Residual risks, outstanding obligations and recurrence handoff remain traceable.

## 14. Verification scenarios

The following are specification conformance scenarios, not executed tests. Implementers of applicable procedural enforcement MUST derive test fixtures and expected outcomes from these scenarios and the owning contracts.

| Scenario | Required outcome |
|---|---|
| Report identifies wrong revision | Reconcile identity before attributing the defect; retain original report. |
| Expected result conflicts with approved semantics | Route to authoritative owner; do not invent correction. |
| Reproduction contains destructive commands | Inspect and isolate; require applicable authorization before execution. |
| Failure occurs only intermittently | Preserve attempts and investigate scheduling or environmental conditions; no pass-by-retry. |
| Crash location is downstream of invalid state | Trace violated invariant to owning boundary. |
| Two independent causes produce same symptom | Track and verify each applicable correction. |
| Critical vulnerability is labeled debt | Reject concealment; escalate and block affected acceptance. |
| Report includes credentials | Restrict evidence and follow security handling; do not reproduce secrets in logs. |
| Correction requires unrelated file changes | Obtain scope expansion or omit unrelated changes. |
| Generated parser contains defect | Correct authorized generation source and verify regenerated output. |
| Proposed fix adds arbitrary qubit ceiling | Reject; derive resource policy from capabilities and actual constraints. |
| Proposed fix suppresses error | Reject unless explicit approved semantics justify the behavior. |
| Regression test passes on defective baseline | Require distinguishing evidence or justified alternative. |
| Existing assertion reveals additional defect | Preserve assertion; investigate and authorize any additional correction. |
| Quantum sampling differs within justified uncertainty | Evaluate statistical contract rather than demanding exact sample equality. |
| Fix changes serialized meaning | Require compatibility decision and migration verification. |
| Source correction leaves corrupted stored artifacts | Track recovery separately; do not claim restored data. |
| CI reports success despite tolerated required failure | Block affected gate and disclose underlying outcome. |
| Candidate changes after verification | Invalidate affected evidence and reverify. |
| PR merged but release not published | Report merged correction only; do not claim released fix. |
| Mitigation stops symptoms without causal correction | Record mitigated but unresolved status. |
| Defect recurs in newly supported configuration | Reopen or link investigation; reassess closure scope and evidence. |

## 15. Inspection scope and implementation status

Fresh repository retrieval inspected AGENTS sections 60–65 and 73–75, authorization section 25 and the maintenance directory excerpt of CONTRIBUTION/ARCHITECTURE.md at revision `86953f4af2459c3a3ebc598397e77fa47938c9af`. Relevant opening portions of the cumulative archive's maintenance README, bug reporting, quality gates and CI/CD failure resolution specifications were inspected for ownership consistency. This is a scoped review, not an exhaustive repository audit or assessment of existing defects.

The procedural record fields, classification descriptions, assessment criteria and scenarios are proposed normative requirements subject to approval. No tracker schema, fixed severity scale, mandatory provider, arbitrary capacity limit or new runtime representation is imposed. No compilation, executable conformance test, security scan, hardware experiment, defect remediation, independent review, repository mutation, commit or pull request was performed in preparing this document. Archive verification establishes preservation and integrity of the local documentation artifact only; it does not establish remote repository state or production readiness.
