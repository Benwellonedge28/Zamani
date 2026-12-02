# Zamani — Design Review

## 1. Document identification

| Property | Value |
|---|---|
| Document | Design Review |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/design/design_review.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/design/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Provide a repeatable review process before design approval and implementation.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve owner instructions, root and nested AGENTS.md, approved decisions, component specifications, file contracts and compatibility obligations in their established hierarchy. Follow governance conflict resolution. This specification does not authorize implementation or repository changes.

---

## 5. Review preparation

Submit pinned baseline, changed specifications, affected owners, dependency graph, decision register and requirement-to-evidence map. Identify existing behavior separately from proposed changes.

---

## 6. Review dimensions

Check authority, cohesion, ownership, semantic preservation, canonical types, Safe Rust, resource controls, security, concurrency, compatibility, portability, extensibility and testability. Review actual consumers and failure scenarios.

---

## 7. Findings

Record exact location, violated requirement, evidence, impact, proposed correction and responsible owner. Distinguish blocking defects from optional improvements; unresolved conflicts follow governance procedures.

---

## 8. Disposition

Record approved, changes required, blocked or rejected with rationale and authorized reviewer. Approval applies to the reviewed revision and scope only. Material changes require renewed review.

---

## 9. Follow-through

Verify corrections, update affected contracts and dependency order, preserve decision history and communicate readiness. Do not represent design approval as implementation or production verification.

## 10. Integration and evidence

Record the pinned repository revision, applicable instructions, affected contracts, review decisions and verification results. Preserve POCO-REAF, Safe Rust and configurable or negotiated resource budgets. Report unavailable evidence explicitly.

## 11. Prohibited practices

- Inventing repository state or claiming unexecuted verification.
- Introducing arbitrary architectural ceilings or unauthorized source changes.
- Treating planned capabilities as implemented or bypassing approved boundaries.

## 12. Acceptance and maintenance

The responsible reviewer MUST confirm every applicable requirement above against the relevant contract and evidence. Record failures and blockers before dependent work. Maintain this specification through authorized amendments and assess affected consumers whenever it changes.

---

## 13. Review baseline and admission

The review coordinator MUST establish an immutable repository revision and identify the exact proposed document revisions. Record root and applicable nested instructions, approved architectural decisions, affected interfaces, and authorization scope. A moving branch name alone is insufficient evidence. Where the proposed documents exist only in an archive, identify the archive digest and individual document digests separately from the repository commit.

Before substantive review, reconcile the planned directory tree against actual paths and module declarations. Classify each entry as existing, proposed, modified, relocated or removed. A missing source file is not evidence of an implemented capability. An illustrative tree is not permission to create files.

| Admission item | Required evidence | Failure disposition |
|---|---|---|
| Authority | Applicable instructions and approved scope | Blocked |
| Baseline | Commit and candidate document identities | Blocked |
| Ownership | Named owning component and affected consumers | Changes required |
| Inventory | Actual and proposed paths distinguished | Changes required |
| Dependencies | Typed graph and unresolved prerequisites | Changes required |
| Verification | Requirement-to-evidence mapping | Changes required |

Reviewers MUST record inaccessible evidence rather than substitute assumptions. A partial review MAY identify defects but MUST NOT certify unexamined scope.

## 14. Review roles and independence

The author prepares the design and explains its decisions. The reviewer challenges assumptions and independently examines evidence. The owning component authority resolves responsibility and interface questions. Affected consumer owners assess compatibility. The repository owner or authorized delegate decides matters reserved by governance.

One person MAY perform multiple roles where governance permits, but the record MUST identify that limitation. Automated contributors MUST NOT grant themselves authority or treat generated approval text as user consent. Independent review is required wherever the governing safety or security contract demands it. Review depth follows risk, not an arbitrary number of reviewers.

## 15. Review procedure

1. Resolve applicable instructions and authorization.
2. Freeze the candidate and repository baseline.
3. Inspect affected source, specifications, manifests, module declarations and consumers.
4. Reconcile actual state with the proposed design and identify evidence gaps.
5. Review responsibilities, non-responsibilities and canonical ownership.
6. Walk every dependency and public integration boundary in scope.
7. Review normal, exceptional, cancelled and resource-limited execution paths.
8. Trace requirements to file contracts and objective acceptance criteria.
9. Record findings and obtain authorized dispositions.
10. Reinspect corrections and affected downstream contracts.
11. Issue a scope-limited decision with explicit outstanding obligations.

A review MUST be repeatable from its recorded inputs. Steps MAY be iterated when findings reveal additional dependencies. Expansion beyond authorized scope requires authorization, not silent edits.

## 16. Architectural ownership review

Every proposed responsibility MUST have exactly one authoritative owner. Reviewers MUST distinguish a semantic definition from its facade, adapter, orchestration layer and implementation strategy. Re-exporting a canonical type does not create another owner.

For example, the previously inspected `src/lib.rs` describes the frontend, ZUIR, computational domains, backend, ZHAL and ZUR as distinct authorities. The quantum composition boundary describes IR semantics separately from routing, scheduling, hardware and resilience. A candidate that places physical routing inside canonical quantum semantics, or duplicates an identity merely to simplify imports, requires correction. These examples are evidence from a previously inspected baseline, not certification of the current branch.

Check whether a proposed shared service has a precise owner, whether its consumers can depend on it without cycles, and whether it introduces hidden global state. Reject generic dumping grounds and speculative abstractions that obscure responsibility. Decomposition MUST follow cohesion and actual dependencies, not line-count targets.

## 17. File-contract and dependency review

For each nontrivial planned file, verify exact path, purpose, non-goals, imports, public and private types, signatures, trait obligations, invariants, errors, resource behavior, concurrency, cancellation, security, serialization, compatibility, integration, tests and acceptance criteria as required by AGENTS.md.

Construct or inspect the prerequisite graph. Distinguish compile-time dependencies, runtime communication, test dependencies, generated inputs and feature-dependent edges. A runtime feedback loop is not permission for a cyclic crate dependency. Every implementation batch MUST respect its actual prerequisites. A foundational contract that requires an undefined later type is not ready until that dependency is resolved or an approved boundary is established.

Reviewers MUST challenge signatures that force later changes to foundational identities or errors. Necessary changes remain permissible through documented impact analysis; independent-file-first does not prohibit justified corrections.

## 18. Behavioral and mathematical review

For each operation, identify its valid input domain, preconditions, postconditions, observable effects, state transitions and failure behavior. Confirm that all outcomes have a defined interpretation. Distinguish unsupported, denied, unavailable, cancelled, invalid and resource-exhausted outcomes. A partial result MUST NOT be presented as a complete result.

For mathematical algorithms, require definitions, assumptions, numerical representation, error tolerances with justification, termination conditions and correctness arguments appropriate to the claim. For quantum transformations, identify the semantic equivalence relation and any assumptions about measurement, noise, approximation or target capabilities. For probabilistic algorithms, specify reproducibility controls and statistical acceptance methods. Do not require exact equality when the contract explicitly permits bounded approximation; do not accept approximation without an approved bound.

Reviewers MUST trace failure cases through the actual consumer contract, including recovery and rollback where effects have occurred.

## 19. Resource and scalability review

Distinguish semantic requirements, representation bounds, physical capabilities, operational budgets and security policy. A fixed integer representation has a finite range; this does not justify a smaller arbitrary architectural ceiling. Every operational restriction MUST identify its owner, unit, source, enforcement point and exhaustion behavior.

Review allocation before reservation, checked arithmetic, bounded work under adversarial input, recursion strategy, queue backpressure, cancellation latency, cleanup and accounting across child tasks. An absent optional budget MUST NOT imply unlimited physical resources. Negotiation MUST distinguish unknown capacity from unsupported capability. Defaults require rationale and an authorized override mechanism where applicable; security policy may impose non-overridable constraints.

Reject designs that promise infinite storage, silently truncate results, retry indefinitely without policy, or impose a fixed machine size solely for implementation convenience.

## 20. Safety, security and sovereignty review

First-party implementation MUST follow the Safe Rust policy. A proposed unsafe exception requires the separate owner-approved safety contract; this review cannot grant it implicitly. Inspect trust boundaries, input validation, capability authorization, secrets, external effects, dependency provenance and isolation. Rust visibility and memory safety are not substitutes for runtime authorization.

Identify assets, actors, entry points, trust assumptions and abuse cases. For each external effect, specify authorization, destination, failure handling and audit evidence. Preserve offline operation and user control where the owning architecture requires them. Do not introduce mandatory telemetry, network dependencies or remote control contrary to approved policy. Review persistent data for confidentiality, integrity, retention and migration obligations.

## 21. Compatibility and portability review

Enumerate affected public paths, types, traits, serialized formats, protocols, feature combinations and target assumptions. Assess source, behavioral and data compatibility separately. An alias may preserve a Rust import path while leaving a behavioral or serialized-format incompatibility unresolved.

POCO-REAF requires preservation of declared computational meaning across compatible realizations; it does not guarantee execution on incompatible hardware. Review capability discovery, target selection, unsupported cases, explicit fallback policy and semantic preservation. Do not silently substitute a weaker operation. Distinguish proposed support from tested support.

Breaking changes require the applicable approval, migration plan, affected consumer analysis and verification. Version identifiers MUST be tied to their actual contracts rather than incremented indiscriminately.

## 22. Evidence and verification matrix

| Review dimension | Design evidence | Later executable evidence |
|---|---|---|
| Ownership | Responsibility matrix and inspected paths | Import and integration checks |
| File contracts | Complete signatures and invariants | Compilation and unit tests |
| Semantics | Equivalence definition and proof obligations | Property tests or appropriate formal checks |
| Resources | Budget and accounting model | Exhaustion and cleanup tests |
| Concurrency | Ownership and synchronization model | Race-sensitive and cancellation tests |
| Security | Threat model and authorization rules | Negative authorization and input tests |
| Compatibility | Consumer inventory and migration contract | Supported feature/target and format tests |
| Persistence | Schema and transaction rules | Round-trip and interrupted-write tests |

Record each applicable check as passed, failed, blocked, not run or not applicable with rationale. Design evidence cannot substitute for executable evidence. A documentation-only assignment MUST NOT modify implementation, dependencies or CI merely to obtain a passing result. Proposed commands MUST be checked against actual manifests before execution; record command, toolchain, configuration, exit status and relevant output when executed.

## 23. Findings and correction protocol

A finding MUST identify the candidate revision, exact location, requirement, evidence, impact, severity, correction owner and closure evidence. Classify findings as blocking (mandatory requirement violated or essential evidence absent), nonblocking (improvement without mandatory violation), or informational. Severity is determined by impact and governing obligations, not author preference.

The author MUST address each blocking finding or obtain an authorized governance disposition. Reviewers MUST NOT close a finding merely because text was added; verify that the correction resolves the underlying defect and does not introduce contradictions. Reopen findings when evidence becomes invalid. Record dissent and escalate unresolved authority conflicts under governance procedures.

## 24. Decision and review record

The following is a proposed human-review record, not an approved machine-readable schema:

```yaml
review:
  candidate: exact-document-revision-or-digest
  repository_baseline: exact-commit
  scope: explicitly-reviewed-paths
  authority: applicable-instructions-and-authorization
  reviewers: identified-roles
  evidence: inspected-inputs-and-check-results
  findings: identified-open-and-closed-findings
  decision: changes-required
  rationale: evidence-based-explanation
  outstanding: unverified-obligations
  implementation_authorized: false
```

An approved design decision requires closure of all applicable blocking findings and authorized review. Changes required means corrections are possible; blocked means essential evidence, authority or prerequisite is unavailable; rejected means the candidate cannot proceed in its present architectural form. Approval MUST identify scope and baseline and MUST NOT imply authorization to implement, merge or release.

Material changes to interfaces, invariants, dependencies, security, resource policy or acceptance criteria invalidate affected review conclusions. Editorial changes MAY receive proportionate review if they do not change normative meaning.

## 25. Negative acceptance cases and final declaration

The reviewer MUST reject or block a candidate that:

- Claims repository-wide inspection from a partial sample.
- Treats a proposed directory or feature as implemented.
- Leaves a required signature, invariant or failure behavior to developer invention.
- Duplicates canonical identities or reverses approved dependency direction.
- Introduces arbitrary operational ceilings or unbounded resource consumption.
- Conceals unsupported behavior behind successful return values.
- Weakens security or compatibility without authorized review.
- Claims tests passed when they were not executed.
- Treats document length, generated approval text or compilation alone as production readiness.

Final acceptance requires traceable authority, a pinned candidate, complete applicable contracts, resolved blocking findings, documented evidence gaps, consumer impact assessment and an authorized disposition. The review record MUST remain available to subsequent implementers. Implementation and production acceptance remain separate gates.

This document supplements, and does not supersede, AGENTS.md, approved architectural decisions or governance procedures. Its expanded review procedure remains proposed until ratified.
