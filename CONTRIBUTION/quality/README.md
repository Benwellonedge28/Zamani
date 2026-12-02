# Zamani Quality Governance

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/quality/README.md` |
| Authority | Root `AGENTS.md` and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All current and future components, domains, artifacts and engineering participants |

Normative terminology inherits AGENTS.md. This document defines common quality obligations, not an implemented quality service, an authorization grant or a new canonical data model.

## 2. Purpose and ownership

Quality MUST be demonstrated through observable compliance with applicable contracts, not inferred from effort, document length, file count, model confidence or a successful submission. This directory owns the evaluation and acceptance procedures for engineering maturity. Component owners retain authority over semantics, algorithms, interfaces and justified acceptance thresholds. Governance owns authority and permission; verification owns methods and evidence strength; CI/CD owns execution orchestration; agents own collection and reporting; Git procedures own repository transitions. Quality evaluation consumes these contracts without duplicating their authoritative representations.

Quality applies to classical, quantum, hybrid, HDL, embedded, distributed, AI, networking and future computational domains. A target-specific limitation MUST NOT become a language-wide restriction. POCO-REAF is an architectural objective whose individual compatibility claims require evidence, not a blanket guarantee of execution on unknown hardware.

## 3. Repository reconciliation

At the inspected revision, AGENTS.md section 74 requires explicit technical debt and prohibits concealing critical correctness or security defects. Section 75 requires explicit compatibility mechanisms. Sections 76–79 distinguish implementation-ready designs, completed source files, completed components and production readiness. The architecture enumerates the eight quality documents below. These are planned procedures; their presence in a local archive does not establish remote integration or automated enforcement.

| Document | Exclusive procedural responsibility |
|---|---|
| `README.md` | Shared quality vocabulary, evaluation boundaries and cross-document obligations |
| `design_readiness.md` | Completeness and consistency of architectural specifications |
| `implementation_readiness.md` | Preconditions for commencing implementation against approved contracts |
| `file_completion.md` | Individual source-file acceptance and evidence |
| `component_completion.md` | Component inventory, integration and component-level acceptance |
| `production_readiness.md` | Operational suitability under identified conditions |
| `technical_debt.md` | Identification, approval, tracking and retirement of justified compromises |
| `quality_gates.md` | Gate definition, evaluation, enforcement and transition control |

The seven subsequent documents are planned in the cumulative sequence, not asserted to exist remotely. They MUST refine these responsibilities without relaxing the constitution. Actual repository paths use `CONTRIBUTION/`; the illustrative `CONTRIBUTING/` spelling in architecture does not authorize relocation.

## 4. Quality subjects and claim boundaries

Every evaluation MUST identify its subject: document revision, file content, component tree, configuration, build, artifact, deployment or other explicitly bounded unit. Record repository, baseline and candidate identity, applicable instructions, contract revisions, target and feature conditions, relevant dependencies, acceptance criteria and evidence references. A local archive digest identifies archive bytes, not a Git commit. A commit identifies source history, not necessarily the deployed artifact. A release tag alone does not establish immutable artifact identity.

Claims MUST state what was assessed and what was excluded. Distinguish planned, experimental, partially implemented, implemented, unsupported and deprecated capabilities. A feature declaration is not an implementation. A simulator result is not hardware verification. A cross-build is not execution on its target. An accepted specification is not an accepted implementation. Quality assessment does not grant permission to modify, publish or merge.

## 5. Readiness and completion framework

| Assessment | Required decision basis | Does not establish |
|---|---|---|
| Design readiness | Complete, consistent architecture and file contracts; explicit decisions and measurable acceptance | Authorization or source implementation |
| Implementation readiness | Section 76 design conditions, approved applicable contracts, dependencies, scope and feasible verification | Completed implementation |
| File completion | All section 77 conditions for exact file and relevant integration | Whole-component completion |
| Component completion | All section 78 conditions, including registration, interfaces, configuration, tests and required performance | Deployment suitability |
| Production readiness | Section 79 evidence for declared operating conditions | Universal suitability or absolute security |

These assessments are distinct and MUST NOT be collapsed into a percentage or a single green indicator. A later assessment consumes valid earlier evidence where applicable, but may require additional evidence. Readiness can regress when its assumptions change. Documentation-only work may satisfy a drafting or design assessment without claiming implementation completion. An unresolved decision MUST be recorded; if it affects the proposed implementation, it blocks the affected work until resolved through applicable authority. Unrelated work may proceed only if independence is demonstrated.

## 6. Quality ownership and decision authority

Identify the applicable owner for each criterion and the authorized decision maker before acceptance. Do not invent a quality board, mandatory reviewer count or organizational role absent from governance. Contributors prepare evidence; reviewers assess it within their authority; acceptance is recorded by the applicable authorized mechanism. An agent MUST NOT impersonate an independent reviewer or self-approve a reserved decision. Delegated authority MUST be verified and bounded. If ownership is unclear, use governance authority and conflict resolution procedures before making the affected decision.

Where an existing workflow permits a result that the constitution prohibits, record the discrepancy and request authorized correction. Do not treat workflow behavior as an amendment. Where criteria conflict, preserve both requirements and escalate rather than selecting the easiest one. Review independence and separation of duties MUST follow applicable policy and risk, without fabricating approvals.

## 7. Criteria and quality evaluation procedure

For each assessment: identify the subject and baseline; resolve instructions; enumerate applicable criteria from authoritative contracts; identify evidence and verification methods; determine required versus advisory obligations from approved policy; assess evidence identity, coverage and freshness; record each outcome and rationale; identify blocking gaps; obtain applicable acceptance; record limitations and handoff. A criterion MUST be testable or assessable by a documented method with a meaningful expected result. Numerical thresholds MUST derive from approved requirements, mathematical or protocol constraints, measured resource capabilities or justified operational objectives. Do not invent thresholds to make an assessment pass.

Criteria SHOULD identify prerequisites, relevant failure modes, negative cases, expected evidence and the consequence of failure. A requirement with no feasible verification method is an unresolved specification issue, not an automatic pass. A missing requirement cannot be silently replaced with an agent assumption. Record a proposed criterion separately from an approved one.

## 8. Evidence admission and outcomes

Use `../verification/verification_evidence.md` for evidence semantics, `../agents/evidence_requirements.md` for agent evidence obligations and `../ci_cd/README.md` for execution outcomes. Record the exact subject, method, tool and version where applicable, inputs, environment, configuration, result, provenance, coverage, limitations and relevant artifact identity. Preserve contradictory evidence and prior failed attempts. Evidence from another revision MAY be reused only after establishing that its assumptions and affected dependencies remain valid.

Use the existing execution outcome vocabulary: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. Map provider-native statuses explicitly. Not applicable requires a reason and applicable authority; it is not a substitute for missing capability. A required skipped, cancelled, unexecuted, inconclusive or failed check does not establish acceptance. Advisory findings remain visible. An exception requires applicable authority and MUST NOT override constitutional prohibitions. A successful retry does not erase earlier failure or establish root-cause resolution.

## 9. Cross-domain quality dimensions

| Dimension | Required assessment approach |
|---|---|
| Functional and semantic correctness | Verify declared behavior, invariants, errors and negative cases against the owning contract |
| Mathematical correctness | Use appropriate independent reference cases, proof or numerical error analysis; state assumptions and tolerance justification |
| Integration | Verify actual module registration, dependency direction, interface compatibility and cross-component behavior |
| Security and privacy | Verify threat-relevant controls, Safe Rust policy, secret handling, authorized data flows and absence of hidden telemetry or control |
| Resource safety | Verify budget enforcement, overflow, exhaustion, cancellation, backpressure and partial-result semantics where applicable |
| Reliability and recovery | Exercise failure, interruption, restart and recovery under declared conditions |
| Compatibility | Verify direction, versions, capability predicates, migrations and unsupported cases |
| Performance | Measure approved workloads and environments; disclose variability and avoid correctness tradeoffs |
| Maintainability and documentation | Verify ownership, contract clarity, reproducibility, traceability and documentation fidelity |
| Deployment | Verify artifact identity, configuration, platform suitability, operational controls and authorized distribution |

Domain-specific requirements remain authoritative. Quantum semantic IR ownership stays with the canonical quantum IR; noise characterization does not create another semantic IR. No quality rule authorizes duplication of canonical identities or representations. Safe Rust requirements remain binding; an external interoperability exception, where constitutionally permitted, requires separately approved isolation and audit and cannot override a crate-level prohibition.

## 10. Gates and transition control

A gate is a decision about an identified transition, not merely a CI job. Examples include starting implementation, accepting a file, integrating a component, submitting a change, merging and promoting a release. The applicable gate MUST identify prerequisites, required evidence, decision authority, outcome and blocked actions. `quality_gates.md` will define the detailed procedure; Git and release specifications retain their own transition contracts.

A gate MUST NOT pass because a required check was removed, weakened, silently skipped or configured to return success unconditionally. A green CI summary MUST be reconciled with actual required job outcomes and the exact tested candidate. Do not modify workflows as a workaround. A blocked gate prevents the affected transition, not necessarily unrelated authorized work. An approved exception, where permissible, MUST be scoped, traceable and accompanied by residual risk and required follow-up. A critical correctness or security defect cannot be hidden as debt or accepted as production-ready.

## 11. Technical debt and controlled correction

Every temporary compromise MUST record reason, scope, risk, affected components, removal strategy and verification requirements as required by section 74. Also identify responsible ownership, applicable approval, dependencies and conditions for reevaluation. Do not impose a universal deadline or debt quota; derive urgency from risk, obligations and approved plans. Debt MUST NOT become undocumented precedent or substitute for missing required functionality. `technical_debt.md` will govern detailed lifecycle and retirement.

Independent-file-first development requires stable foundational contracts and consideration of downstream needs before implementation. Necessary corrections remain permissible when justified, reviewed and assessed for compatibility. Record affected evidence and invalidate it where assumptions change. Do not rewrite unrelated files or suppress failing tests to preserve a nominal completion status. Distinguish pre-existing defects from introduced defects without ignoring either when relevant to acceptance.

## 12. Scalability, continuity and integration

Quality procedures MUST scale with actual repository size, dependency graph and execution resources. Use incremental assessment, partitioned evidence, streaming inventories and dependency-aware invalidation where appropriate. Operational limits MUST be derived from configuration, capability, authorization, security or justified representation constraints; provider page sizes and model context windows are not architectural ceilings. Exhausted resources produce explicit incomplete or inconclusive assessments, never invented passes. Offline work MUST preserve evidence and disclose unavailable checks; network access and external execution require applicable authorization.

Integrate with `../agents/execution_workflow.md`, `../agents/context_management.md`, `../agents/completion_reporting.md`, `../governance/authorization.md`, `../governance/authority.md`, `../ci_cd/README.md`, `../git/code_review.md`, `../git/merge_requirements.md` and the verification and compatibility specifications. Handoffs MUST preserve candidate identity, accepted criteria, outstanding obligations and invalidation conditions. On changed baseline, reconcile affected contracts and evidence before resuming. Record actual effects separately from planned actions. Reports MUST include all constitutional fields and distinguish draft, reviewed, accepted, submitted, merged and verified states. No new global schema, provider dependency or retention period is mandated here.

## 13. Specification acceptance criteria

1. Repository identity and inspected revision are recorded.
2. Constitutional authority and proposed status are explicit.
3. All eight quality documents have distinct ownership.
4. Quality assessment does not grant execution authorization.
5. Design readiness is distinct from implementation readiness.
6. File completion preserves all section 77 requirements.
7. Component completion preserves all section 78 requirements.
8. Production readiness preserves all section 79 dimensions.
9. Claims identify exact subjects and operating conditions.
10. Planned capabilities are distinguishable from implemented capabilities.
11. Acceptance authority is verified rather than invented.
12. Independent review is not impersonated.
13. Criteria have identifiable assessment methods.
14. Thresholds have justified authoritative sources.
15. Evidence provenance and coverage are recorded.
16. Execution outcomes use existing vocabulary.
17. Missing required evidence blocks affected acceptance.
18. Advisory findings remain visible.
19. Evidence invalidation follows changed assumptions and dependencies.
20. Mathematical and domain-specific verification retain their ownership.
21. Safe Rust and privacy requirements remain binding.
22. Resource safety and cancellation are assessable.
23. Compatibility claims are explicitly bounded.
24. Gates cannot be bypassed by weakening verification.
25. Technical debt preserves all section 74 obligations.
26. Critical correctness and security defects cannot be concealed as debt.
27. Scalability and provider independence are preserved.
28. Reporting, handoff and outstanding verification are traceable.

## 14. Verification scenarios

These are proposed specification review and conformance scenarios, not executed test results.

| Scenario | Expected outcome |
|---|---|
| Long design lacks error contracts | Design assessment fails affected criterion |
| Unresolved interface decision affects implementation | Implementation start blocked for affected files |
| Source file exists but tests not run | File identified as unverified |
| All files exist but module registration missing | Component completion blocked |
| Unit tests pass but recovery untested | Production readiness not established |
| Simulator passes without hardware execution | Claim limited to simulator conditions |
| Feature declared but placeholder remains | Capability not reported as implemented |
| CI summary green while required security check failed | Gate blocked and discrepancy recorded |
| Required check cancelled | No passing acceptance inferred |
| Check genuinely inapplicable | Rationale recorded and evaluated |
| Advisory benchmark regresses | Finding remains visible and assessed |
| Retry succeeds after unexplained failure | Prior failure retained; causal gap reported |
| Candidate changes after review | Affected evidence and approval revalidated |
| Dependency changes without source changes | Dependent evidence assessed for invalidation |
| Agent claims independent approval | Claim rejected absent actual independent evidence |
| Critical defect labelled debt | Production acceptance blocked |
| Temporary compromise lacks removal strategy | Debt record incomplete |
| Foundational correction justified by defect | Authorized correction and compatibility assessment required |
| Tool imposes batch limit | Operational limitation disclosed, no architectural ceiling |
| Offline environment lacks required scanner inputs | Check not executed or inconclusive as appropriate |
| Archive verified but not submitted | Local integrity reported, remote submission not claimed |
| New computational domain introduced | Applicable common criteria plus approved domain-specific requirements |

## 15. Verification limitations and maintenance

This draft is based on scoped retrieval of AGENTS.md sections 74–79 and the quality tree in CONTRIBUTION/ARCHITECTURE.md at the stated revision, and inspection of preceding archive evidence, reporting and CI governance documents. It does not establish an exhaustive repository audit, executable quality enforcement, independent review, actual production readiness or remote integration. The proposed assessment procedure, ownership partition and criterion record fields require applicable approval. The seven planned sibling documents must be reconciled against this framework and the constitution before acceptance. Validate references and applicable criteria at integration time. Changes to this framework require authorized review, impact analysis and evidence reconciliation; no amendment may weaken AGENTS.md through a subordinate procedure.

Quality is a continuing evidence obligation, not a permanent label. Preserve the ability of future contributors to understand, verify, maintain and extend Zamani without dependence on a particular provider, contributor or hardware generation.
