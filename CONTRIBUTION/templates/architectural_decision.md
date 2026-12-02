# Zamani — Architectural Decision Record Template

## 1. Identity and authority

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/templates/architectural_decision.md` |
| Parent | `CONTRIBUTION/templates/README.md` |
| Status | Proposed normative template; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |

This template consumes `CONTRIBUTION/governance/architectural_decisions.md`, especially sections 7–17, and root AGENTS.md sections 73–75. Governance owns decision authority, lifecycle and placement; component owners own semantics; verification owners own evidence requirements. This template is a human-readable record, not a new registry, runtime schema, authorization mechanism or constitutional amendment. Applicable nested instructions and approved decisions remain binding.

## 2. Completion instructions

Copy sections 3–12 to the authorized ADR location. Replace prompts with concrete facts, proposed decisions or explicitly unresolved items. Repeat tables as necessary; their initial row counts impose no limits. References must identify accessible authoritative records and revisions. Separate observed facts, hypotheses, proposed behavior, approved obligations and verified results. Record nonapplicability with a reason. Unknown mandatory decisions block the affected approval or implementation transition. Inspect the actual repository and existing decision registry before allocating an identifier or selecting a path. Do not create competing registries. An ADR may be drafted without implementation authorization; approval of its architectural content does not automatically authorize repository mutations, publication or deployment.

## 3. Identification and authority

| Field | Value |
|---|---|
| Stable decision identifier | <allocated by applicable registry; never reuse> |
| Title | <precise architectural change> |
| Classification | <repository-wide / cross-component / component-level / implementation-level / experimental> |
| Status | <governance lifecycle state> |
| Scope | <components, contracts, targets and exclusions> |
| Responsible authority | <role and governing reference> |
| Responsible contributors | <roles and identities as appropriate> |
| Creation and revision information | <dates, revision history, record identity> |
| Repository and base revision | <exact repository and commit> |
| Authorized ADR location | <path and placement authority> |
| Applicable instructions | <root and nested instructions with revisions> |

Classify by consequences, not patch size. Escalate implementation-level choices that change observable guarantees. Experimental decisions must define isolation, permitted exposure, termination and promotion conditions; experimental approval is not permanent architectural approval.

## 4. Context, problem, objectives and non-objectives

| Existing contract or implementation | Owner | Exact evidence | Observed state | Uncertainty |
|---|---|---|---|---|
| <contract> | <owner> | <revision/path/section> | <fact> | <unknown> |

Problem statement: <precise deficiency or anticipated requirement; distinguish verified failures from hypotheses>.

| Objective | Observable outcome | Verification method | Required conditions |
|---|---|---|---|
| <objective> | <measurable result> | <method> | <scope> |

Non-objectives: <explicit exclusions, unchanged capabilities, forbidden scope expansions>. Explain why retaining the current architecture is or is not sufficient. Identify existing capabilities that could satisfy the requirement without creating a new authority.

## 5. Governing requirements and alternatives

| Requirement ID or reference | Authority and revision | Applicability | Mandatory constraint | Conflict or uncertainty |
|---|---|---|---|---|
| <reference> | <source> | <scope> | <constraint> | <finding> |

| Alternative | Design and prerequisites | Evidence | Benefits | Risks and costs | Feasibility and rejection reason |
|---|---|---|---|---|---|
| <retain existing architecture where appropriate> | <details> | <reference> | <benefits> | <risks> | <assessment> |
| <viable alternative> | <details> | <reference> | <benefits> | <risks> | <assessment> |

Consider extending or refactoring an existing component, replacement, deferral, isolated experimentation and multiple implementations under one contract where relevant. Do not invent straw alternatives. Compare equivalent workloads and assumptions. Mandatory constraints are eligibility conditions, not weighted preferences that can be traded away. No universal numerical score determines approval.

## 6. Evaluation, selected decision and rationale

| Evaluation dimension | Applicable criterion | Alternative-specific evidence | Uncertainty or trade-off |
|---|---|---|---|
| Correctness and semantics | <invariants and observable behavior> | <analysis> | <limits> |
| Safety, security and privacy | <trust boundaries and controls> | <analysis> | <limits> |
| Resources and scalability | <complexity, budgets, representation bounds> | <analysis> | <limits> |
| Portability and interoperability | <capabilities and target contracts> | <analysis> | <limits> |
| Determinism and reproducibility | <ordering, seeds, environment> | <analysis> | <limits> |
| Compatibility and migration | <affected versions and consumers> | <analysis> | <limits> |
| Performance and operations | <workloads, measurement conditions, recovery> | <analysis> | <limits> |
| Maintainability and extensibility | <ownership, dependencies, replaceability> | <analysis> | <limits> |
| Verification and observability | <oracles, diagnostics, evidence> | <analysis> | <limits> |
| Reversibility and sustainability | <rollback, long-term obligations> | <analysis> | <limits> |

Selected decision: <unambiguous normative behavior, scope and conditions; mark proposed until approved>.

Rationale: <why the selected alternative satisfies mandatory constraints and best addresses objectives; explain rejected alternatives, uncertainty and evidence gaps>. Record any required superior amendment separately; this ADR cannot waive the constitution.

## 7. Consequences and architectural contracts

| Consequence | Positive or negative | Immediate or long-term | Affected owner | Mitigation and evidence |
|---|---|---|---|---|
| <effect> | <classification> | <time horizon> | <owner> | <obligation> |

| Contract | Existing owner and revision | Proposed change | Consumer obligations | Compatibility impact |
|---|---|---|---|---|
| <interface/type/schema> | <authority> | <delta> | <integration> | <assessment> |

Specify canonical identities, ownership, dependency direction, public and private boundaries, input/output semantics, errors, resource ownership, cancellation, concurrency and lifecycle obligations. For compiler and domain transformations, identify the semantic preservation relation and verification boundary; quantum semantic IR remains owned by its canonical layer, not by an adapter or noise model. Hardware realization and capability negotiation must not silently change program meaning. Define numerical tolerances and mathematical assumptions where applicable, with independent reference evidence. Preserve Safe Rust; do not bypass crate-wide prohibitions through wrappers. Document actual physical, protocol and representation bounds, configurable budgets, exhaustion behavior and partial-result semantics; do not introduce arbitrary architectural ceilings. Identify offline behavior, external dependencies, telemetry authorization and provider replacement paths. State which guarantees remain unchanged and which require an authorized compatibility change.

## 8. Integration and implementation obligations

| Affected path or planned file | Operation | Owner | Prerequisite contracts | Acceptance reference |
|---|---|---|---|---|
| <exact path> | <create/modify/move/delete/inspect> | <owner> | <dependencies> | <criterion> |

| Integration boundary | Producer | Consumer | Version and capability negotiation | Failure and recovery contract | Verification |
|---|---|---|---|---|---|
| <boundary> | <owner> | <owner> | <contract> | <behavior> | <method> |

Identify dependency graph edges and order prerequisites before consumers. Explicitly identify jointly reviewed cyclic contracts where necessary. Record complete file specifications using the file specification template before nontrivial implementation. Distinguish planned files from existing files. Do not assume a directory is a registered module or workspace member. Cross-component obligations require applicable authority and agreement; no unilateral assignment of responsibilities. Separate architectural approval from authorized implementation batches and remote operations.

## 9. Migration, compatibility and recovery

| Source version or state | Destination | Supported transition | Semantic/data preservation | Recovery or irreversible consequence | Verification |
|---|---|---|---|---|---|
| <source> | <target> | <adapter/migration/rejection> | <invariants> | <plan> | <test> |

Identify distinct language, grammar, package, API, IR, artifact and hardware versions where relevant. Specify unknown-field and extension handling, deprecation, migration prerequisites, validation, checkpointing, rollback or forward recovery and consumer notification. Preserve original evidence and artifacts as authorized. Do not execute historical artifacts blindly under incompatible security assumptions. Do not promise reversibility for irreversible effects; require explicit approval and recovery alternatives. If no migration is required, document why existing consumers and persistent formats are unaffected.

## 10. Verification and acceptance

| Obligation ID | Contract and revision | Verification method and oracle | Environment and inputs | Acceptance condition | Evidence and outcome |
|---|---|---|---|---|---|
| <ID> | <reference> | <method> | <conditions> | <objective criterion> | <not executed until observed> |

Include applicable negative, boundary, integration, regression, compatibility, resource, cancellation, concurrency, security, mathematical and recovery verification. Define performance comparisons using equivalent conditions and justified tolerances. Record actual commands, tools, versions, exit status and artifact identities. Use the common outcomes passed, failed, skipped, cancelled, not executed, inconclusive and not applicable. Required missing or failed evidence blocks the corresponding verification claim. A successful build, merged PR or passing unit test alone does not verify an architectural decision. Revalidate evidence after material changes to the decision, implementation, dependencies or environment.

## 11. Authorization and lifecycle history

| Authorization event | Authority | Exact decision revision and scope | Evidence reference | Conditions and validity |
|---|---|---|---|---|
| <event> | <role> | <revision> | <actual approval record> | <conditions> |

| Previous state | New state | Actor and authority | Date/revision | Rationale and evidence |
|---|---|---|---|---|
| <state> | <state> | <actor> | <identity> | <evidence> |

Use governance section 13 states: Draft, Proposed, Under review, Changes required, Approved, Rejected, Deferred, Implementing, Implemented, Verified, Superseded, Retired. These are existing governance states, not a new transition schema. Record review findings and their resolution. Approval requires actual evidence from the applicable authority; no inferred approval from access, expertise or generated text. Implemented requires completed changes, Verified requires acceptance evidence. Rejected and Deferred are not approval. Superseded requires an authorized replacement. Retirement cannot conceal unresolved violations. Preserve historical records and do not reuse identifiers.

## 12. Relationships, unresolved decisions and handoff

| Related ADR | Relationship | Revision/status | Impact and required action |
|---|---|---|---|
| <stable ID> | <related/dependent/conflicting/superseded/superseding> | <reference> | <action> |

| Unresolved item | Owner | Blocking transition | Resolution prerequisite | Evidence needed |
|---|---|---|---|---|
| <item> | <owner> | <transition> | <condition> | <evidence> |

Record implementation assignment, affected specifications, migration and verification plans, outstanding work and actual repository state. Identify the authorized replacement and effective scope when superseding a decision; partial supersession must identify surviving obligations. Preserve rejection rationale and historical applicability. Resolve architectural conflicts using AGENTS.md section 73: identify contracts and owner, inspect history, assess compatibility, document conflict, propose resolution, obtain required authorization, implement and verify. Do not silently choose the easiest contract. Technical debt must record reason, scope, risk, affected components, removal strategy and verification requirements; critical correctness or security defects cannot be concealed as debt.

## 13. Template acceptance criteria

An instantiated ADR is acceptable for its claimed lifecycle state only when applicable criteria below are satisfied. Drafts may retain explicit unresolved items; approval and verification cannot rely on unresolved mandatory obligations.

1. Stable unique identity and authorized placement are recorded.
2. Classification matches actual consequences.
3. Lifecycle status matches recorded evidence.
4. Responsible authority and contributors are identified.
5. Exact repository baseline and applicable instructions are identified.
6. Context distinguishes observed facts from assumptions.
7. Problem and objectives are precise and verifiable.
8. Non-objectives bound the scope.
9. Governing constraints and conflicts are traceable.
10. Viable alternatives are evaluated, including retention where appropriate.
11. Mandatory constraints are not traded away by scoring.
12. Selected decision and rationale are unambiguous.
13. Positive, negative and irreversible consequences are documented.
14. Canonical ownership and dependency direction are preserved or lawfully amended.
15. Public contracts and consumer obligations are explicit.
16. Semantic and mathematical obligations have verification methods.
17. Safe Rust and security boundaries remain enforceable.
18. Resource budgets and bounds are justified without arbitrary ceilings.
19. Privacy, offline behavior and provider dependencies are addressed.
20. Implementation inventory and dependency order are identified.
21. Cross-component integration obligations are explicit.
22. Compatibility and migration consequences are assessed.
23. Recovery or irreversibility is documented.
24. Acceptance criteria and evidence conditions are measurable.
25. Approval and execution authority are separately traceable.
26. Lifecycle history and related decisions remain traceable.
27. Unresolved items identify owners and blocking transitions.
28. Handoff distinguishes proposed, approved, implemented and verified work.

## 14. Verification scenarios

These are review scenarios for the template, not executed test results.

| ID | Scenario | Expected result |
|---|---|---|
| ADR-01 | Missing authority | Approval is blocked; draft remains identifiable. |
| ADR-02 | One-line public semantic change | Classify by architectural impact, not line count. |
| ADR-03 | Duplicate identifier | Reject allocation and preserve original record. |
| ADR-04 | Competing ADR directory | Require authorized placement; do not create it automatically. |
| ADR-05 | Unverified baseline claim | Mark uncertainty and obtain evidence before relying on it. |
| ADR-06 | Only preferred alternative described | Require meaningful alternatives or justified infeasibility. |
| ADR-07 | High score but constitutional violation | Reject eligibility regardless of score. |
| ADR-08 | Duplicate canonical IR | Require canonical owner resolution and authorized decision. |
| ADR-09 | Unsafe wrapper proposed | Reject bypass of crate safety policy. |
| ADR-10 | Fixed arbitrary qubit ceiling | Reject; require justified capability or resource bound. |
| ADR-11 | New provider requires telemetry | Require explicit authorization and privacy assessment. |
| ADR-12 | Cross-component unilateral obligation | Block until applicable authority resolves contract. |
| ADR-13 | Consumer precedes prerequisite | Correct dependency ordering before implementation. |
| ADR-14 | Historical artifact violates current security | Reject unsafe execution; evaluate migration. |
| ADR-15 | Irreversible migration | Require explicit consequence and recovery assessment. |
| ADR-16 | Experimental prototype becomes default | Require separate authorized promotion. |
| ADR-17 | Approval text lacks actual evidence | Do not mark Approved. |
| ADR-18 | PR exists but implementation incomplete | Do not mark Implemented. |
| ADR-19 | Compilation passes but semantic tests missing | Do not mark Verified. |
| ADR-20 | Decision revision changes after review | Reassess affected approvals and evidence. |
| ADR-21 | Supersession without replacement | Reject transition and retain history. |
| ADR-22 | Critical defect labeled debt | Escalate defect; do not conceal it. |

## 15. Evidence, limitations and maintenance

Fresh repository retrieval inspected the opening 18,000 characters of `CONTRIBUTION/governance/architectural_decisions.md` and AGENTS.md sections 73–75 at the stated revision. Opening portions of the three preceding template documents were inspected from the 213-entry archive. The governance source defines the five classifications, sixteen information categories and twelve lifecycle states reused here. The remainder of the governance document and other repository files were not exhaustively inspected in this assignment. This template proposes record tables and review scenario identifiers, not new architectural authority. Independent review, executable template validation, compilation, security scanning and live ADR approval were not performed. No repository mutation or pull request is authorized by this document. Maintain this template against approved governance changes; preserve historical instantiated records and their applicable revisions.
