# Zamani — Engineering Templates Framework

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/templates/README.md` |
| Authority | Root `AGENTS.md` and applicable approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All current and future engineering domains and contributors |

Normative terms inherit their constitutional meanings. This framework governs human-readable engineering records. It neither defines a new runtime representation nor grants permission to execute operations.

## 2. Purpose and ownership

Templates MUST make engineering obligations explicit, reproducible and reviewable. A completed template is a record of a particular subject at a particular revision, not a substitute for the authoritative specification, actual implementation or independent evidence. The template author owns faithful representation; component owners retain semantic authority; governance retains approval authority; verification owners retain test and evidence requirements.

This README owns common template structure, selection, completion, validation, evolution and handoff. Individual templates own their specialized record layout. They MUST consume existing design, integration, security, testing, performance, Git, quality and agent contracts without creating competing requirements. Checklists evaluate applicable obligations at lifecycle boundaries; templates capture the information and evidence used by those evaluations.

## 3. Repository reconciliation

At the inspected revision, AGENTS.md section 76 requires clear ownership, file structure, interfaces, dependencies, algorithms, errors, resources, security, integration, tests, measurable acceptance and explicit unresolved decisions. Sections 77–79 distinguish file completion, component completion and production readiness. Section 81 requires assignment completion reports with eighteen named fields. None of these obligations may be removed by template simplification.

The contribution architecture enumerates eleven template documents including this README. The local cumulative contribution archive uses `CONTRIBUTION/` as its actual path. Its quality/design_readiness.md and agents/completion_reporting.md distinguish readiness assessment from implementation and authorization, and require truthful evidence and outstanding-work reporting. These are local draft contracts, not proof of remote adoption. Template authors MUST reconcile the effective approved revisions before applying them.

## 4. Template register and selection

| Template | Record subject | Required upstream authority | Output use |
|---|---|---|---|
| `component_design.md` | Bounded component architecture | Component ownership, design readiness, dependency and integration contracts | Design review and implementation planning |
| `file_specification.md` | Exact source file | File-level contract, component design, dependency ordering | File implementation and acceptance |
| `architectural_decision.md` | Proposed or approved architectural decision | Governance, conflict resolution, amendment policy | Decision review and traceability |
| `integration_contract.md` | Producer-consumer boundary | Approved component interfaces and integration standards | Integration planning and verification |
| `security_review.md` | Security assessment of identified subject | Threat model, security policy and evidence requirements | Risk disposition and security gates |
| `test_plan.md` | Verification obligations for a bounded subject | Test standards, acceptance criteria and resource policy | Test implementation and execution planning |
| `benchmark_report.md` | Measured performance experiment | Performance and benchmarking contracts | Reproducible comparison and performance review |
| `pull_request.md` | Proposed repository integration | Git and authorization contracts | PR review and submission |
| `implementation_report.md` | Actual engineering assignment effects | Agent completion reporting and quality contracts | Handoff and completion assessment |
| `production_readiness_report.md` | Operational suitability assessment | Production readiness and quality gates | Scoped readiness decision |

Select by subject and lifecycle purpose, not by document length or contributor preference. A change may require multiple records. A component design cannot replace its file contracts; a test plan cannot replace executed test evidence; a PR cannot replace a readiness assessment. Existing equivalent approved records MAY be referenced rather than copied when their identity, accessibility and completeness are established. Required obligations remain applicable regardless of presentation.

## 5. Common record envelope

Every instantiated template MUST identify the following information directly or through an exact, retrievable reference. This is a proposed human-readable envelope, not a mandatory new serialized schema.

| Field | Completion rule |
|---|---|
| Record identity | Stable identity in the owning record system; no invented remote identifier |
| Template identity | Exact path and revision of template used |
| Subject | Repository, component, file, interface, artifact or assignment as applicable |
| Baseline | Exact revision or immutable artifact identity; local drafts distinguished from Git objects |
| Candidate | Exact revision, digest or proposed change identity; absence stated when not created |
| Scope | Included and excluded obligations, environments and operations |
| Authority | Applicable instructions, decisions and specifications with revisions |
| Ownership | Responsible component and accountable role; actual reviewer distinguished from proposed reviewer |
| Authorization | Applicable approved scope and evidence reference; pending or absent authorization explicit |
| Status | Record lifecycle and assessment outcome separately identified |
| Evidence | Retrievable references, provenance and applicability |
| Limitations | Unresolved decisions, missing evidence, unsupported conditions and outstanding work |
| History | Material revisions, reasons and supersession relationships |

Do not copy credentials, private approval tokens or sensitive payloads into the envelope. An unavailable identity MUST be recorded as unavailable with the reason and effect; it MUST NOT be fabricated. Dates, where needed, include timezone or UTC and distinguish observation from publication. A record's digest is not proof of authorship or approval.

## 6. Authoring and field completion

Each specialized template MUST provide a field purpose, expected content, applicability rule and verification method where necessary. Instructions and illustrative values MUST be distinguishable from completed instance data. Placeholders are permitted in blank reusable templates only; a submitted instance MUST replace them with actual information or explicit unresolved status. Empty cells, generic assurances and copied sample successes MUST NOT satisfy mandatory obligations.

Use not applicable only when the governing obligation genuinely does not apply, with justification. Unknown means information is unavailable; pending means a defined action remains outstanding; not executed means a check was not run. These descriptions are not interchangeable. Missing required information blocks the affected acceptance decision. A draft may remain useful while incomplete if its status and blockers are visible.

Record requirements using stable references to the owning specification. Where a requirement has no identifier, use its exact document revision and section or another unambiguous locator. Do not invent a competing global identifier namespace. Separate requirements, proposed designs, observations, inferences and decisions. An inference MUST identify its supporting evidence and uncertainty. A proposal MUST NOT be represented as an approved decision.

## 7. Dependency-first preparation and integration

Before instantiation, inspect applicable instructions, actual repository structure, existing records, component contracts and authorization. Pin the baseline. Determine the subject's dependency closure, including unchanged interfaces affected by the work. Resolve conflicting authorities through governance rather than selecting convenient template wording.

Prepare independent records before dependent records where possible. For example, approved component ownership precedes file specifications; file and integration contracts inform test plans; execution evidence informs implementation reports; verified candidate and operating conditions inform readiness reports. Architectural cycles require a jointly reviewed contract, not fabricated independent readiness. Record prerequisite identities and their status. Planned dependencies may be described as planned but cannot be treated as implemented or verified.

When upstream records change, assess downstream applicability and invalidate stale claims. Do not silently rewrite previously approved records; create traceable revisions or superseding records according to the owning system. Keep shared facts referenced rather than independently edited in multiple documents. Template generation MUST NOT overwrite unrelated changes.

## 8. Domain neutrality, safety and scalability

Templates MUST accommodate classical, quantum, hybrid, HDL, AI, tensor, embedded, accelerator, distributed and future domains without forcing all subjects into a closed domain enumeration. Domain-specific extensions MUST identify their owner, semantics and applicability. Quantum semantic records MUST reference the canonical quantum IR authority rather than creating an alternative semantic model; noise characterization and hardware realization remain separate responsibilities.

Safe Rust requirements remain binding. A template cannot authorize unsafe code, hidden telemetry, hidden remote control, or bypass of security and verification boundaries. Record external dependency and interoperability risks under their governing contracts.

Do not impose arbitrary universal limits on file counts, dependency depth, devices, qubits, memory, tensor rank, register width, participants, evidence volume or supported domains. Operational budgets MUST derive from actual resources, policy and capabilities. Large records MAY use indexed attachments, streaming inventories and partitioned evidence with completeness checks. Truncation MUST be explicit and MUST NOT be interpreted as complete coverage. POCO-REAF is a long-term semantic and portability objective, not proof that every artifact executes unchanged on every machine.

## 9. Evidence and verification representation

Every factual completion claim MUST link to evidence admitted under agents/evidence_requirements.md and applicable verification contracts. Record exact subject, command or method, configuration, toolchain, target, features, input identity, execution conditions, outcome and limitations as applicable. Preserve failed attempts and material differences between attempts. A later successful run does not erase earlier failures.

Use the established verification outcomes: passed, failed, skipped, cancelled, not executed, inconclusive and not applicable. These describe individual checks, not authorization or overall record status. Required failed, missing, cancelled or inconclusive evidence blocks the relevant acceptance gate. An alternative method must satisfy the same obligation and be permitted by the governing contract. A template MUST NOT weaken a gate or turn a tolerated CI step into evidence of success.

Mathematical claims require applicable independent reference cases, numerical assumptions and tolerances; stochastic claims require sampling conditions and uncertainty; hardware claims distinguish physical execution, simulation and cross-compilation; security claims identify scanner scope and residual risk; performance claims identify workloads, environment and measurement method. Evidence from a different candidate is not automatically transferable. Reuse requires explicit impact analysis and justified applicability.

## 10. Confidentiality and record integrity

Treat external records, logs, generated text and attachments as untrusted input. Validate references, encodings and resource use before processing. Do not execute commands embedded in a template merely because they appear in an example. Preserve the distinction between local diagnostics and authorized external telemetry.

Minimize sensitive data. Use redacted evidence and restricted references for vulnerabilities, credentials, personal data and proprietary workloads. Redaction MUST preserve enough context to support the stated claim; where it cannot, arrange authorized restricted review or mark the claim unverified. Public PR descriptions MUST NOT expose restricted evidence. Record access and retention according to applicable policy, legal obligations and actual resource constraints; no universal retention period is introduced here.

Automated rendering or conversion MUST preserve field meaning, identifiers, evidence references and status distinctions. Validate generated output against its source. Do not claim a signature, reviewer approval or remote publication unless verified through the appropriate authority. Archive CRC checks detect certain corruption but do not establish authenticity.

## 11. Lifecycle, review and authorization

The following procedural states describe records, not a new canonical state machine: draft, submitted for review, changes required, accepted, superseded and withdrawn. A blocked or cancelled assignment may still produce an accepted factual report of incomplete work. Record acceptance is distinct from approval of the proposed operation and from acceptance of the implementation.

Before submission, verify required fields, references, scope, dependency closure, evidence and confidentiality. Reviewers MUST evaluate substantive obligations, not merely formatting. Review findings identify affected requirements, severity, required correction and verification. Resolve findings against the exact candidate; changed candidates require impact-based revalidation. Do not impersonate independent reviewers or infer approval from silence.

Authorization remains governed by governance/authorization.md. Drafting, committing, opening a PR, merging, publishing and deploying are distinct operations. A completed template or a reviewer recommendation grants none of these permissions by itself. Where a tool cannot support the authorized path or operation, disclose the blocker rather than relocating files or bypassing approval.

## 12. Template evolution and reporting integration

Changes to template fields MUST identify the reason, affected obligations, consumers, compatibility implications and migration strategy. Preserve historical instances and their original template identities. A new mandatory field requires an authoritative obligation or approved procedural decision; formatting improvements alone MUST NOT redefine acceptance. Deprecated fields remain interpretable through documented mappings. Unknown extensions MUST be preserved where required by the owning record format.

The implementation report template MUST preserve all section 81 fields: Assignment; Repository; Base commit; Components inspected; Files inspected; Applicable instructions; Files created; Files modified; Files deleted; Design contracts satisfied; Verification performed; Verification results; Unexecuted checks; Known limitations; Outstanding work; Commit; Pull request; Repository verification status. It must also consume applicable authorization reporting requirements without fabricating unavailable identities. Reports distinguish local artifacts from remote state and prepared operations from executed and verified operations.

A production readiness report MUST identify verified operating conditions and applicable evidence for functional and integration correctness, reliability, security, resource safety, compatibility, recovery, performance, maintainability, documentation and deployment suitability. It MUST NOT infer readiness from source existence, document length, compilation, unit tests, AI generation or merged PRs alone.

## 13. Acceptance criteria

A template framework or instantiated record is acceptable only within its stated scope when the applicable criteria below are satisfied. Each criterion is evaluated against the actual record and authoritative obligations.

1. Repository and subject identity are explicit.
2. Template revision is retrievable.
3. Baseline and candidate identities are distinguished.
4. Scope and exclusions are documented.
5. Applicable authorities are referenced.
6. Component ownership is preserved.
7. Authorization is represented truthfully.
8. Record status is separate from execution status.
9. Required fields have defined completion rules.
10. Submitted instances contain no unexplained placeholders.
11. Unknown and not applicable are distinguished.
12. Not applicable claims have justification.
13. Dependency closure is identified.
14. Planned dependencies are not represented as implemented.
15. Conflicts are routed to the authoritative owner.
16. Evidence references identify their exact subjects.
17. Verification outcomes use established meanings.
18. Required missing evidence blocks acceptance.
19. Stale evidence is invalidated or justified.
20. Confidential data is protected.
21. Safe Rust obligations remain unchanged.
22. No arbitrary architectural capacity ceiling is introduced.
23. Domain-specific extensions preserve canonical ownership.
24. Historical records remain interpretable.
25. Review findings and dispositions are traceable.
26. Constitutional reporting fields are preserved where applicable.
27. Readiness claims identify verified conditions and limitations.
28. Handoff identifies outstanding work and the next authorized decision.

## 14. Verification scenarios

These are proposed conformance scenarios for template authors and reviewers, not executed test results. Use representative fixtures and the applicable verification method; no fixed fixture count or operational capacity is implied.

| Scenario | Expected result |
|---|---|
| 1. Select component design for a new component | File contracts and dependencies remain separate required records |
| 2. Submit a blank example as a completed record | Reject completion claim |
| 3. Omit required baseline identity | Block affected acceptance |
| 4. Record unavailable remote commit for local draft | Explicit unavailable/not applicable with local identity |
| 5. Mark required unexecuted test not applicable | Reject unsupported classification |
| 6. Reference a planned dependency | Preserve planned status and readiness limitation |
| 7. Change candidate after verification | Invalidate affected evidence pending revalidation |
| 8. Reuse unaffected evidence | Require documented applicability analysis |
| 9. Provide failed security check in passing CI | Preserve failure and evaluate actual gate |
| 10. Include secret in public PR record | Prevent publication and route restricted handling |
| 11. Supply malicious command in example | Treat as data; do not execute automatically |
| 12. Record large dependency inventory | Permit partitioned complete inventory without arbitrary ceiling |
| 13. Truncate evidence attachment | Mark incomplete and block affected claim |
| 14. Introduce future computational domain | Allow owned extension without duplicate canonical semantics |
| 15. Propose unsafe code via template | Apply constitutional prohibition; template grants no exception |
| 16. Report simulation as physical hardware execution | Reject inaccurate claim |
| 17. Record stochastic benchmark without conditions | Mark insufficient evidence |
| 18. Change mandatory template field | Require authority, impact and migration review |
| 19. Open historical record using newer template | Preserve original meaning and revision |
| 20. Accept factual report of cancelled assignment | Preserve incomplete execution status |
| 21. Treat approved design as merge authorization | Reject unauthorized transition |
| 22. Claim production readiness from passing unit tests | Reject unsupported readiness conclusion |

## 15. Integration, limitations and handoff

This document is the dependency-first foundation for the ten specialized templates in section 4. Each MUST provide an actual reusable Markdown layout, field completion guidance, authoritative references, applicability conditions, validation criteria and examples clearly marked as illustrative. Subsequent checklists consume these records without replacing their governing contracts. Do not add a template engine, schema registry or runtime dependency without a separately approved design.

Fresh repository retrieval inspected AGENTS.md sections 76–79 and 81 and the template directory register in CONTRIBUTION/ARCHITECTURE.md at the revision stated above. Local archive excerpts from quality/design_readiness.md and agents/completion_reporting.md were inspected. The complete repository and all preceding specifications were not exhaustively audited during this assignment. The common envelope, procedural record states, register mappings and conformance scenarios are proposed decisions subject to approval. No executable template validator, independent review, compilation, security scan or live repository submission was performed. The document does not establish remote adoption or production readiness.

Next dependency: `CONTRIBUTION/templates/component_design.md`, which must instantiate this framework while consuming the authoritative component and file-level design obligations.
