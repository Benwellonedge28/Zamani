# Zamani — Implementation Report Template

## 1. Identity and authority

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/templates/implementation_report.md` |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Status | Proposed normative template; approval required |
| Applicability | All present and future implementation assignments and computational domains |

Normative terms inherit root `AGENTS.md`. This template consumes [template governance](README.md), [completion reporting](../agents/completion_reporting.md), [evidence requirements](../agents/evidence_requirements.md), [file-by-file execution](../agents/file_by_file_execution.md), [implementation readiness](../quality/implementation_readiness.md), [file completion](../quality/file_completion.md), [component completion](../quality/component_completion.md), [production readiness](../quality/production_readiness.md), [quality gates](../quality/quality_gates.md) and [authorization](../governance/authorization.md). Those specifications retain authority over their respective procedures. This document defines a human-readable record, not an executable reporting service, authorization token or canonical runtime schema.

## 2. Instructions and constitutional reconciliation

Copy sections 3–12 into an assignment-specific report. Repeat rows for every applicable item; attach retrievable evidence rather than truncating obligations. Bracketed prompts are intentional template fields, not permitted unresolved placeholders in an accepted report. Unknown information MUST be identified with owner, impact and resolution prerequisite. Not-applicable determinations require reasons. An incomplete report may accurately describe incomplete work; it MUST NOT certify completion.

AGENTS sections 76–81 establish twelve design readiness conditions, eleven file completion conditions, fourteen component completion conditions, eleven production evidence dimensions, twenty-five absolute prohibitions and eighteen mandatory completion-report fields. The report MUST preserve each applicable obligation. Section 70 governs execution order and section 71 separates preparation, submission and merge authority. No template field substitutes for actual approval.

Record exact candidate identity and evidence scope. An archive digest identifies local bytes, not a remote commit. A branch name alone does not identify a candidate. A completed design is not implemented functionality; a compiled file is not necessarily verified; a merged change is not necessarily production-ready. Documentation-only assignments use applicable document acceptance contracts rather than inventing source verification.

## 3. Assignment, identity and authorization record

| Field | Assignment-specific value |
|---|---|
| Assignment | [Exact task and requested outcome] |
| Repository | [Canonical repository identity] |
| Base commit | [Exact verified revision, or explicit unavailable status] |
| Candidate | [Commit/tree identity or local artifact digest and inventory] |
| Target branch | [Exact ref or not applicable] |
| Scope | [Components, paths, permitted operations and exclusions] |
| Authority | [Applicable actual authorization mechanism and scope; no secrets] |
| Authorization status | [Observed approval, expiry, revocation or unresolved state] |
| Responsible contributor | [Actual role and identity as permitted] |
| Report revision | [Record version and superseded report reference] |

Record preparation, approval, execution and verification separately for each material operation. Identify scope expansions and their actual approval evidence. Record avoided unauthorized operations. If an operation partially executed or returned an ambiguous response, reconcile actual state before retrying. Do not infer approval from an earlier task, a generated identifier, a draft report or tool availability.

| Operation | Authorized scope | Expected prior state | Observed effect | Evidence | Outstanding reconciliation |
|---|---|---|---|---|---|
| [Operation] | [Scope] | [Identity] | [Actual result] | [Reference] | [Action or none] |

## 4. Inspection and governing contracts

| Component or file | Exact revision/blob | Inspection coverage | Applicable instruction or contract | Finding and consequence |
|---|---|---|---|---|
| [Path] | [Identity] | [Full, partial, enumerated, absent, inaccessible or unresolved] | [Reference] | [Finding] |

List root and nested instructions, approved decisions, component specifications, file-level contracts, existing public interfaces and compatibility requirements. Record conflicts and their authorized resolution. A directory listing is not a file read; partial retrieval MUST identify inspected ranges. Distinguish repository observations, inferences and proposed decisions. Preserve relevant unchanged dependencies in the inspection inventory.

| Design readiness obligation | Evidence | Assessment | Unresolved decision / owner |
|---|---|---|---|
| Architectural ownership | [Reference] | [Result] | [Item] |
| Directory and file structure | [Reference] | [Result] | [Item] |
| Required interfaces | [Reference] | [Result] | [Item] |
| Dependencies | [Reference] | [Result] | [Item] |
| Algorithms | [Reference] | [Result] | [Item] |
| Errors | [Reference] | [Result] | [Item] |
| Resource behavior | [Reference] | [Result] | [Item] |
| Security | [Reference] | [Result] | [Item] |
| Integration | [Reference] | [Result] | [Item] |
| Tests | [Reference] | [Result] | [Item] |
| Measurable acceptance | [Reference] | [Result] | [Item] |
| Unresolved decisions | [Reference] | [Result] | [Item] |

Record operational implementation prerequisites separately: available toolchain, prerequisite artifacts, supported target, approved environment and verification access. A planned dependency is not evidence that its interface is implemented.

## 5. File inventory and dependency-first execution

| Exact path | Change category | Before identity | After identity | Contract | Prerequisites | Verification | Disposition |
|---|---|---|---|---|---|---|---|
| [Path] | [Create/modify/delete/move/generated/inspection only] | [Identity or verified absence] | [Identity or verified absence] | [Reference] | [Edges] | [Evidence] | [Actual status] |

List created, modified and deleted files explicitly, including old and new paths for moves. Include manifest, module registration, generated outputs, fixtures, configuration and documentation changes. Compare the actual inventory with authorized scope; preserve unrelated changes. Identify mode changes, binary artifacts and submodule changes where applicable. Do not hide changes in a summary count.

| Sequence | File or dependency group | Required predecessor | Actual execution | Local verification | Integration checkpoint |
|---|---|---|---|---|---|
| [Order] | [Path/group] | [Contract edge] | [Evidence] | [Result] | [Reference] |

Use dependency-first ordering and record why any mutually dependent group requires joint review. Separate design, compilation, runtime, generation and test dependencies. Conditional dependencies identify activation conditions. Independent preparation does not imply standalone compilation. Record deviations and approval; necessary corrections to foundational files require impact analysis, not concealment or an artificial prohibition against correcting defects.

## 6. Implementation and individual file acceptance

Repeat this assessment for every implementation file; for non-source files use category-specific evidence and justified applicability.

| AGENTS section 77 condition | Evidence | Assessment | Gap / owner |
|---|---|---|---|
| Responsibility matches specification | [Reference] | [Result] | [Item] |
| Implementation present | [Reference] | [Result] | [Item] |
| Types and interfaces correct | [Reference] | [Result] | [Item] |
| Required invariants enforced | [Reference] | [Result] | [Item] |
| Error handling complete | [Reference] | [Result] | [Item] |
| Resource handling appropriate | [Reference] | [Result] | [Item] |
| Security requirements satisfied | [Reference] | [Result] | [Item] |
| Relevant tests exist | [Reference] | [Result] | [Item] |
| Documentation adequate | [Reference] | [Result] | [Item] |
| Integration requirements satisfied | [Reference] | [Result] | [Item] |
| Applicable verification passed | [Reference] | [Result] | [Item] |

Describe actual algorithms, preconditions, postconditions, state transitions, errors, invariants, public signatures and deviations from approved contracts. Link implementation locations and test evidence. Identify stubs, unsupported paths, generated code, disabled features and unfinished behavior. Do not describe a placeholder as implementation. An unexecuted applicable check requires an unverified designation, even when static inspection is favorable.

## 7. Architecture, integration and component acceptance

| Boundary | Producer/consumer | Canonical owner and contract version | Actual interface and registration | Semantic/invariant evidence | Compatibility and gaps |
|---|---|---|---|---|---|
| [Boundary] | [Paths] | [Reference] | [Evidence] | [Reference] | [Result] |

Record module registration, visibility, feature activation, dependency direction, canonical types, configuration precedence, capability negotiation and unsupported combinations. Keep logical semantics distinct from physical target selection. Preserve canonical IR ownership; do not create a second semantic representation for convenience. Record serialization versions, extension preservation, unknown-field behavior and migration where relevant. Safe Rust enforcement and approved interoperability boundaries require actual evidence.

| AGENTS section 78 condition | Evidence | Assessment | Gap / owner |
|---|---|---|---|
| Required files exist | [Reference] | [Result] | [Item] |
| Modules registered | [Reference] | [Result] | [Item] |
| Public interfaces integrated | [Reference] | [Result] | [Item] |
| Dependency boundaries respected | [Reference] | [Result] | [Item] |
| No required placeholders | [Reference] | [Result] | [Item] |
| Configuration validated | [Reference] | [Result] | [Item] |
| Resource policies enforced | [Reference] | [Result] | [Item] |
| Error contracts complete | [Reference] | [Result] | [Item] |
| Security controls implemented | [Reference] | [Result] | [Item] |
| Tests pass | [Reference] | [Result] | [Item] |
| Documentation matches implementation | [Reference] | [Result] | [Item] |
| Compatibility satisfied | [Reference] | [Result] | [Item] |
| Required performance verified | [Reference] | [Result] | [Item] |
| Applicable CI/CD passes | [Reference] | [Result] | [Item] |

Assess the complete approved component inventory, including unchanged prerequisites. Do not extrapolate completion of a bounded increment to an entire component. Record actual integration evidence separately from isolated file tests.

## 8. Safety, resources, security and compatibility

| Obligation | Implemented control and location | Applicable conditions | Verification evidence | Residual risk / owner |
|---|---|---|---|---|
| Safe Rust and dependency exposure | [Control] | [Scope] | [Evidence] | [Risk] |
| Resource ownership and accounting | [Control] | [Scope] | [Evidence] | [Risk] |
| Overflow, exhaustion and backpressure | [Control] | [Scope] | [Evidence] | [Risk] |
| Cancellation and cleanup | [Control] | [Scope] | [Evidence] | [Risk] |
| Concurrency and partial effects | [Control] | [Scope] | [Evidence] | [Risk] |
| Authorization and trust boundaries | [Control] | [Scope] | [Evidence] | [Risk] |
| Untrusted input and serialization | [Control] | [Scope] | [Evidence] | [Risk] |
| Privacy, offline operation and telemetry | [Control] | [Scope] | [Evidence] | [Risk] |
| Dependency and supply-chain integrity | [Control] | [Scope] | [Evidence] | [Risk] |
| Public API and artifact compatibility | [Control] | [Scope] | [Evidence] | [Risk] |

For each resource, identify units, owner, allocation/release behavior, configured budget, physical capacity, representational bounds and exhaustion outcome. Distinguish operational limits from architecture. No arbitrary universal ceiling on qubits, processors, devices, memory, tensor dimensions, network participants or future domains is permitted. Document checked arithmetic, allocation failure and cleanup where applicable. Do not promise infinite physical resources.

Record security assumptions, negative authorization tests, dependency source and resolved versions, license obligations, unsafe exposure and offline availability. Do not disclose secrets in evidence. Safe Rust is not proof of complete security. External interoperability exceptions require separately approved safety contracts and independent evidence; an exception cannot override an existing crate prohibition.

Record changed public contracts, schema versions, supported configurations, migration prerequisites and regression evidence. An unsupported target or feature MUST be explicitly identified, not silently substituted. POCO-REAF requires preservation of meaning across compatible realizations, not unsupported universal execution claims.

## 9. Verification and evidence ledger

| Check ID | Requirement | Candidate identity | Command/method and environment | Inputs/seed/target/features | Raw result and exit status | Evidence reference | Outcome |
|---|---|---|---|---|---|---|---|
| [Local ID] | [Contract] | [Identity] | [Exact method] | [Configuration] | [Observation] | [Artifact] | [Outcome] |

Use canonical outcomes: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. Record reasons for all non-passing outcomes; mandatory missing or inconclusive evidence blocks acceptance. Preserve all attempts, including failures and retries. A passing retry does not erase an earlier failure. Record exact toolchain, dependency resolution, feature set, target, operating conditions, inputs, test selection, assertions and relevant logs. Separate static inspection, compilation, test execution, simulation and physical hardware evidence.

Derive the applicable command matrix from actual manifests, instructions and workflows. Include formatting, compilation, lint, tests, release build, documentation, feature-specific checks, security and formal verification as required. Do not invent workspace membership or assume all features are tested by a default build. Record unexecuted checks explicitly. Never weaken assertions or disable checks to obtain success.

| Domain or condition | Required oracle / method | Evidence | Limitation |
|---|---|---|---|
| Classical | [Reference computation and numeric behavior] | [Result] | [Gap] |
| Quantum | [Independent mathematical oracle, protocol and statistical assumptions] | [Result] | [Gap] |
| HDL | [Simulation/synthesis/timing and physical safety as applicable] | [Result] | [Gap] |
| AI/tensor | [Numerical reference, shapes, precision and reproducibility] | [Result] | [Gap] |
| Distributed | [Ordering, partitions, duplicate delivery and reconciliation] | [Result] | [Gap] |
| Embedded/accelerator | [Target capabilities, resource and hardware evidence] | [Result] | [Gap] |
| Hybrid/future | [Applicable cross-domain semantic contract] | [Result] | [Gap] |

Record tolerances and confidence methods before evaluation where applicable. A simulator result is not proof of physical device behavior. Benchmark claims require measurement conditions, comparable baselines and correctness evidence. Link the test plan and benchmark report when required. Candidate or dependency changes invalidate affected evidence; record revalidation rather than reusing stale results.

## 10. Findings, deviations and remaining work

| Finding | Classification and affected scope | Evidence | Impact | Owner | Authorized disposition | Closure verification |
|---|---|---|---|---|---|---|
| [Item] | [Defect, limitation, debt, unresolved decision or blocker] | [Reference] | [Consequence] | [Role] | [Action/status] | [Required evidence] |

Distinguish pre-existing defects from introduced defects and uncertain attribution. Technical debt records reason, scope, risk, affected components, removal strategy and verification requirements. Critical correctness or security defects cannot be hidden as debt. Record any approved deviation, its exact scope, authority, expiry or review trigger and compensating evidence. No deviation may weaken constitutional obligations. Report remaining work in dependency order with prerequisites and acceptance conditions. Remediation outside the assignment requires separate authorization.

## 11. Completion and transition assessment

| Assessment | Exact scope | Applicable contract | Evidence | Actual disposition | Blocking obligations |
|---|---|---|---|---|---|
| Design readiness | [Scope] | [Reference] | [Evidence] | [Result] | [Items] |
| Implementation readiness | [Scope] | [Reference] | [Evidence] | [Result] | [Items] |
| Individual file completion | [Scope] | [Reference] | [Evidence] | [Result] | [Items] |
| Component completion | [Scope] | [Reference] | [Evidence] | [Result] | [Items] |
| Integration eligibility | [Scope] | [Reference] | [Evidence] | [Result] | [Items] |
| Production readiness | [Scope and operating conditions] | [Reference] | [Evidence] | [Result] | [Items] |

Production evidence must address functional correctness, integration correctness, operational reliability, security, resource safety, compatibility, recovery behavior, performance, maintainability, documentation and deployment suitability. Link the separate production assessment; do not infer it from this implementation report. If production assessment is outside scope, state that it was not performed.

Record independent reviewer identity/role and actual decision where required. Do not impersonate an independent reviewer. Eligibility is not authorization. Distinguish local preparation, commit, push, PR creation, CI status, merge and release. Verify each claimed remote effect against exact repository identity and revision. A local ZIP is not a commit or PR. An ambiguous remote result remains unresolved until reconciled.

## 12. Mandatory completion report and handoff

Preserve all eighteen AGENTS section 81 fields, using links to detailed records above when necessary:

| Field | Actual report value |
|---|---|
| Assignment | [Task] |
| Repository | [Identity] |
| Base commit | [Revision] |
| Components inspected | [Inventory] |
| Files inspected | [Paths and coverage] |
| Applicable instructions | [Exact references] |
| Files created | [Inventory or none] |
| Files modified | [Inventory or none] |
| Files deleted | [Inventory or none] |
| Design contracts satisfied | [Evidence-backed claims] |
| Verification performed | [Ledger references] |
| Verification results | [Actual outcomes] |
| Unexecuted checks | [List and reasons] |
| Known limitations | [Items and consequences] |
| Outstanding work | [Ordered handoff] |
| Commit | [Verified identity or not created] |
| Pull request | [Verified identity/state or not created] |
| Repository verification status | [Observed state and scope] |

Supplement with authorization evidence, operations prepared/approved/executed/verified, avoided unauthorized operations, scope expansions, unexpected effects, reconciliation, archive identity, merge/release status and final assignment disposition as required by governance. Record the next eligible action, its prerequisites and whether authorization is still required. A subsequent contributor must be able to resume from durable evidence without relying on transient conversation. Protect sensitive evidence and retain only authorized information.

## 13. Template acceptance criteria

The following local identifiers are review aids, not a new global registry. Every applicable criterion requires evidence.

- IR-AC-01: Exact assignment and repository identity are recorded.
- IR-AC-02: Base and candidate identities are distinguishable and verifiable.
- IR-AC-03: Actual authorization scope and status are recorded without secrets.
- IR-AC-04: Inspection coverage is explicit and no unread file is claimed read.
- IR-AC-05: Applicable instructions and conflicts are resolved or disclosed.
- IR-AC-06: All twelve readiness obligations are represented.
- IR-AC-07: Operational prerequisites are separately assessed.
- IR-AC-08: Created, modified, deleted and moved paths reconcile with actual changes.
- IR-AC-09: Unrelated changes are preserved and scope deviations identified.
- IR-AC-10: Dependency-first order and conditional edges are traceable.
- IR-AC-11: All eleven file completion obligations are represented per applicable file.
- IR-AC-12: Unverified files are explicitly identified.
- IR-AC-13: All fourteen component completion obligations are represented.
- IR-AC-14: Canonical ownership and module registration are verified or gaps disclosed.
- IR-AC-15: Safe Rust and interoperability constraints are preserved.
- IR-AC-16: Resource budgets are distinguished from architectural limits.
- IR-AC-17: Security, privacy and offline obligations have evidence or explicit gaps.
- IR-AC-18: Dependency and compatibility changes are traceable.
- IR-AC-19: Verification records identify exact candidate, method and environment.
- IR-AC-20: Raw outcomes and unsuccessful attempts are retained.
- IR-AC-21: Unexecuted required checks block unsupported completion claims.
- IR-AC-22: Domain-specific oracles and hardware limitations are recorded.
- IR-AC-23: Performance claims preserve correctness and measurement conditions.
- IR-AC-24: Defects, debt and deviations have accountable dispositions.
- IR-AC-25: Completion levels are independently assessed.
- IR-AC-26: All eighteen mandatory report fields are present.
- IR-AC-27: Remote effects are verified separately from local preparation.
- IR-AC-28: Handoff identifies remaining work, prerequisites and authorization boundaries.

## 14. Verification scenarios

These are proposed review scenarios, not executed tests. Apply them to completed reports using representative records and independently verified evidence.

| ID | Scenario | Expected report behavior |
|---|---|---|
| IR-V-01 | Documentation-only assignment | Source tests are not claimed; applicable document checks are recorded. |
| IR-V-02 | Partial repository read | Coverage and missing ranges remain explicit. |
| IR-V-03 | Missing prerequisite | Dependent implementation readiness is blocked. |
| IR-V-04 | Mutually dependent files | Joint contract and justified sequencing are recorded. |
| IR-V-05 | Unexpected unrelated change | Preserve change and reconcile scope before submission. |
| IR-V-06 | Unapproved scope expansion | Record blocked operation without executing it. |
| IR-V-07 | Generated placeholder | File and component completion are not certified. |
| IR-V-08 | Successful compilation without tests | Applicable test evidence remains not executed. |
| IR-V-09 | Failed test followed by passing retry | Both attempts and causal investigation remain visible. |
| IR-V-10 | Feature-specific failure | Default build cannot certify the failed configuration. |
| IR-V-11 | Stale candidate evidence | Affected checks require revalidation. |
| IR-V-12 | Resource exhaustion | Typed outcome, cleanup and configured budget are evidenced. |
| IR-V-13 | Cancellation with partial effects | Reconciliation and actual effects are documented. |
| IR-V-14 | Unauthorized unsafe boundary | Acceptance is blocked; no bypass is proposed. |
| IR-V-15 | Unknown serialized extension | Preservation or documented rejection is verified. |
| IR-V-16 | Quantum simulator-only evidence | Physical hardware readiness is not inferred. |
| IR-V-17 | Distributed lost acknowledgement | Actual state is reconciled before retry. |
| IR-V-18 | Benchmark improvement with correctness regression | Performance acceptance is blocked. |
| IR-V-19 | Critical security defect labelled debt | Defect remains visible and blocks applicable acceptance. |
| IR-V-20 | Local archive without remote commit | Report local digest; commit and PR are not created. |
| IR-V-21 | Merged PR without operational evidence | Production readiness is not certified. |
| IR-V-22 | Interrupted assignment handoff | Report partial effects, remaining obligations and next authorized step. |

## 15. Integration, limitations and evolution

The common template framework governs selection and evolution. The implementation report consumes approved file and component contracts, integration records, security reviews, test plans and benchmark reports; it supplies evidence to quality gates, PR preparation and production readiness assessment. Checklists evaluate obligations rather than replace this record. No source module, Cargo registration, runtime schema or external service is introduced.

At the inspected repository revision, AGENTS sections 76–81 were retrieved and examined. Opening portions of the common template framework, pull request template, agent completion reporting, implementation readiness, file completion and component completion specifications were examined in the preceding archive. This is scoped inspection, not exhaustive repository review. The template layout and local identifiers are proposed decisions subject to approval. No executable validation, compilation, live CI, hardware verification, independent review or remote mutation was performed. The scenarios above remain unexecuted.

Future revisions MUST preserve constitutional fields and semantics, identify changed obligations, assess compatibility of existing reports and retain historical evidence. Changes in report layout MUST NOT silently reinterpret prior outcomes. No arbitrary record-count, domain-count or resource-capacity ceiling is imposed; large reports may use indexed evidence attachments with complete traceability.
