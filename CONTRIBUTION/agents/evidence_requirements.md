# Zamani Engineering Agent Evidence Requirements

## 1. Document identity

| Field | Value |
|---|---|
| Path | `CONTRIBUTION/agents/evidence_requirements.md` |
| Repository | `Benwellonedge28/Zamani` |
| Authority | Root `AGENTS.md` and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All human-supervised and automated engineering agents, current and future |

Normative terminology inherits AGENTS.md. This document specifies evidence obligations, not an implemented evidence service or permission to execute checks.

## 2. Purpose and ownership

Agents MUST substantiate material claims with retrievable evidence bound to the actual subject and obligation. This document owns agent-side collection, attribution, reconciliation and admission of evidence for engineering claims. `../verification/verification_evidence.md` owns verification evidence semantics and strength; `../ci_cd/README.md` owns CI execution outcomes; `../governance/authorization.md` owns permission evidence; `repository_inspection.md` owns inspection coverage; `context_management.md` owns continuity; `completion_reporting.md` will own presentation of final reports. Component specifications own semantic properties and acceptance thresholds. No new canonical IR, identity type, proof format or global storage service is established here.

## 3. Repository reconciliation

At the inspected revision, AGENTS.md sections 76–79 distinguish design readiness, file completion, component completion and production readiness. Section 80 prohibits fabricated evidence and concealed incomplete work; section 81 enumerates mandatory report fields. Governance authorization sections 41, 85–88 require trusted approval evidence, pre/post-execution verification and reconciliation of partial effects. The contribution architecture requires identifiable enforcement or verification mechanisms. The preceding cumulative archive contains the verification evidence and CI governance specifications; these are prepared drafts, not proof of remote adoption.

The preceding verification evidence draft records static observations concerning ZUIR verification stage coverage and quantum code-distance status. Agents MUST NOT promote those observations into reproduced defects, nor treat a status label alone as proof of the underlying property. This assignment did not re-execute or independently reproduce those findings.

## 4. Claim and obligation inventory

Before execution, derive obligations from the resolved instructions, approved design, actual interfaces, affected dependencies and authorized task. Record each claim with its subject, scope, requirement reference, required evidence kind and strength, applicable environment and acceptance condition. Distinguish direct observations, derived conclusions, assumptions, proposals and unknowns. A claim about all files requires complete inventory and retrieval coverage; a claim about one file does not imply component completeness. A claim about a target, feature or domain MUST NOT extend to other configurations without justified transfer evidence. Missing mandatory evidence blocks the affected claim, not unrelated authorized work.

| Claim | Minimum relevant evidence |
|---|---|
| File exists | Pinned tree entry or verified local path and identity |
| File inspected | Retrieved content and coverage, not filename alone |
| Design complete | Requirement-to-contract mapping, unresolved decisions and review status |
| File implemented | Actual source bytes, interface and invariant mapping, applicable checks |
| Component integrated | Module registration, dependency closure, public interface and integration checks |
| Operation authorized | Verified applicable grant, scope and current validity |
| Operation executed | Actual execution receipt and observed effects |
| Production ready | All applicable section 79 obligations under identified operating conditions |

## 5. Evidence record contract

The following logical fields MUST be recoverable where applicable. Reuse canonical identifiers and approved serialization contracts; this table is not a new wire format.

| Group | Required information |
|---|---|
| Identity | Record identity, schema revision if serialized, producer and provenance |
| Subject | Repository, ref and exact commit/tree/blob or local content digest, artifact identity and dependency closure |
| Obligation | Requirement path/revision, property, scope, applicability and required strength |
| Method | Tool/verifier identity and version, command or procedure, configuration, environment and assumptions |
| Execution | Attempt identity, start/end or ordering evidence, exit status, raw outcome and termination reason |
| Coverage | Required versus observed cases, files, stages, targets, features and exclusions |
| Result | Observations, diagnostics, witnesses, bounds, measurements or output identities |
| Integrity | Digest algorithm and encoding, immutable references, trust and signature validation where required |
| Admission | Claim supported or unsupported, rationale, reviewer/authority where applicable, limitations and invalidation dependencies |
| Protection | Access classification, redaction record, retention and permitted recipients |

Fields that do not apply MUST be identified as such; unknown required fields MUST NOT be filled with invented values. An agent-generated identifier is not a provider-issued approval or attestation. A digest establishes content identity under its algorithm, not truth or authorization.

## 6. Inspection, authorization and design evidence

Record pinned repository identity, requested and resolved ref, relevant working-tree state where accessible, applicable instruction revisions, listing pages, retrieval ranges and inaccessible or truncated content. Distinguish local, remote and archive inventories. Verify each retrieved path against the intended snapshot; reconcile branch movement rather than mixing revisions silently. Preserve exact source references and enough coverage information to reproduce the inspection. Do not claim a clone from API retrieval.

Authorization evidence MUST originate from the applicable trusted mechanism and bind participant, repository, paths, operations, baseline constraints and validity. Preview, request, approval, execution and verification remain separate. Do not retain raw credentials in evidence. A conversation approval cannot substitute for a required provider-issued grant.

Design evidence MUST identify approved decisions, planned file inventory, ownership, dependencies, algorithms, interfaces, invariants, errors, resources, security, compatibility and measurable acceptance criteria. Record unresolved decisions and distinguish proposed from approved contracts. A design document's length or presence does not establish implementation readiness. For documentation-only assignments, verify changed paths and actual document content without implying source implementation.

## 7. Implementation and integration evidence

For each authorized file, record pre-change identity or confirmed absence, resulting identity, exact path and mode, governing contract, dependency edges, changed responsibilities, and relevant verification. Map every mandatory contract element to implementation and checks or an explicit unresolved obligation. Inspect actual module registration, exports, feature predicates and downstream consumers; do not infer integration from a file's presence. Include unchanged affected interfaces when evaluating compatibility. Record generated-source provenance and regeneration procedure where applicable. Review the complete change set for unrelated edits, placeholders, unauthorized unsafe code, hidden telemetry and arbitrary architectural ceilings. A static review is not an executed compiler or test result.

Independent-file-first preparation MUST retain individual evidence even when files are submitted in a batch. If a foundational contract changes, identify affected dependents and invalidate or re-establish their evidence. Necessary corrections require justification, review and compatibility assessment rather than concealment to preserve an apparent completion count.

## 8. Executable verification and CI evidence

Derive the check matrix from actual manifests, workflows, applicable contracts and authorized environment. Record exact commands, working directory, toolchain, target, features, dependency resolution, relevant configuration, environment restrictions and input revision. Capture exit status and substantive output, including test counts, filters, ignored cases, skipped stages and failures. Redact secrets without changing the meaning of the result. Record whether a check was actually executed, whether it completed and whether its acceptance condition was satisfied. A compile-only check cannot establish runtime correctness; a cross-build cannot establish target execution. A green aggregate gate cannot establish checks that were tolerated or omitted.

Use the established procedural outcomes: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. Preserve native tool statuses separately. A required check that is skipped, cancelled, inconclusive or not executed is not a pass. Not applicable requires a reason grounded in the contract. Preserve failed attempts and the corrective change before a retry; do not erase failures or rerun until green without diagnosis. Required verification that cannot be performed MUST be disclosed and blocks the corresponding completion claim unless an applicable authorized exception permits a narrower claim without weakening the constitution.

## 9. Mathematical, semantic, security and resource evidence

For formal or mathematical claims, identify property, quantification, semantic model, assumptions, proof method, checker and trusted base. Distinguish exact results, bounds, statistical estimates, witnesses, counterexamples, resource-limited and cancelled results. A witness for an upper bound is not a proof of optimality. A finite test suite does not prove an unbounded theorem. Required verification stage coverage MUST be established independently of a success label. For quantum, classical, hybrid, HDL and future domains, use the owning semantic contracts and actual capability constraints; simulation evidence MUST NOT be presented as physical hardware evidence.

Security evidence MUST identify threat model, tested boundaries, scanner versions/configuration, dependency graph, findings and unresolved exposure. Safe Rust and absence of scanner findings do not prove absolute security. Do not execute untrusted repository commands merely to obtain evidence. Resource and performance claims require workload identity, environment, measurement method, budgets, observed consumption, uncertainty where relevant and acceptance criteria. No arbitrary universal capacity, test count, timeout or performance threshold may be introduced by this document. Resource exhaustion produces an explicit partial or inconclusive outcome, not success.

## 10. Artifact and remote-state evidence

For archives, record exact entry inventory, duplicate/path validation, content digests, integrity check results and preservation of prior entries where required. CRC checks detect accidental corruption but do not authenticate an archive; a digest is not a signature. Verify the new entry against the prepared file. Do not infer repository import from archive preparation. For commits and PRs, bind evidence to actual repository, base/head, resulting commit/tree, changed paths and provider identifiers. Verify the resulting state after an authorized mutation; distinguish local commit, pushed commit, opened PR, merged PR and published release. A preview or pending approval is not a mutation. If a response is lost, inspect resulting state before retrying. Do not claim remote verification from a local artifact alone.

For release evidence, bind the verified artifact digest, build provenance, target, dependency closure and applicable security/distribution checks to the exact promoted artifact. A rebuilt artifact requires its own evidence or justified equivalence. Publication and acceptance remain separate authorization decisions.

## 11. Evidence admission and invalidation procedure

1. Resolve the claim, subject identity and applicable obligation.
2. Retrieve the evidence and verify provenance, integrity and access authorization.
3. Confirm subject, revision, dependency closure, environment and method applicability.
4. Compare observed coverage and strength with required coverage and strength.
5. Inspect raw outcome, diagnostics, exclusions, assumptions and termination conditions.
6. Reconcile conflicting evidence; preserve both records and escalate unresolved material discrepancies.
7. Determine whether evidence supports the claim, supports only a narrower claim, or is insufficient.
8. Record the rationale and applicable review/approval separately from the technical outcome.
9. Invalidate affected claims when source, contract, dependency, configuration, verifier, trust policy or relevant environment changes.
10. Re-run affected checks or document a justified transfer argument accepted by applicable authority.

Unchanged evidence MAY be reused when its full dependency and assumption boundary remains valid. Time alone does not establish validity or invalidity; use applicable freshness policy. Unknown dependencies require conservative invalidation. Never mutate historical evidence to make it appear current. Retain supersession relationships and distinguish an original observation from a later interpretation.

## 12. Storage, scalability, recovery and integration

Evidence storage MUST respect authorized destinations, least privilege, privacy and sovereignty. Store sensitive logs only where permitted; redact secrets, personal information and unnecessary internal details before sharing. Preserve meaningful diagnostics and document redaction. Retention, encryption, access control and deletion follow approved policy and actual capabilities, not fixed universal durations. Do not claim persistent storage exists without verification.

Support streaming, pagination, chunked records, immutable references, incremental verification and bounded resource use where appropriate. Checkpoint evidence collection with subject identity, completed ranges, outstanding obligations and attempt state. Resume only after revalidating baseline and authorization. Cancellation preserves completed evidence and marks unfinished obligations. Provider restrictions remain adapter constraints. If evidence is inaccessible, corrupted or contradictory, preserve available records, mark affected claims unsupported, and obtain authorized recovery; never reconstruct missing results from expectation.

`execution_workflow.md` consumes admission outcomes at transition gates; `context_management.md` retains references and invalidation dependencies; `file_by_file_execution.md` consumes per-file evidence; `repository_manager.md` supplies operation receipts and remote observations. `../verification/verification_evidence.md` remains authoritative for proof/evidence semantics. `completion_reporting.md` consumes the admitted claims, limitations and outstanding obligations. Future quality and checklist documents MUST reference these obligations rather than invent weaker substitutes.

## 13. Acceptance criteria

The specification is acceptable only when review establishes that:

1. Constitutional sections 76–81 are preserved.
2. Evidence ownership does not duplicate semantic verification ownership.
3. Claims bind exact subjects and obligations.
4. Observations and assumptions are distinguishable.
5. Inspection coverage is reproducible.
6. Missing and truncated retrieval is disclosed.
7. Authorization evidence is independently verifiable.
8. Preview and execution remain distinct.
9. Design and implementation completeness remain distinct.
10. Individual file evidence survives batching.
11. Integration claims require actual integration evidence.
12. Commands and execution environments are recorded.
13. Native outcomes and procedural outcomes remain distinguishable.
14. Skipped and unexecuted checks cannot count as passed.
15. Failed attempts remain traceable.
16. Mathematical evidence strength is preserved.
17. Simulation and hardware evidence remain distinct.
18. Security claims are scoped and nonabsolute.
19. Resource claims use justified measurements and constraints.
20. Archive integrity and authenticity remain distinct.
21. Remote mutations require resulting-state verification.
22. Conflicting evidence has an escalation procedure.
23. Changed dependencies trigger evidence invalidation.
24. Evidence reuse requires justified applicability.
25. Sensitive evidence is protected.
26. Recovery and cancellation preserve honest partial results.
27. Provider independence and resource-aware scalability are preserved.
28. Proposed mechanisms and unperformed verification are explicitly disclosed.

## 14. Verification scenarios

These are required conformance scenarios for future implementations or procedural review; they were not executed in this assignment.

| Scenario | Expected outcome |
|---|---|
| Complete pinned file retrieval | Inspection claim supported for that file only |
| Missing listing page | Repository-wide coverage claim blocked |
| Branch moves during retrieval | Reconcile or restart affected snapshot inspection |
| Approval text without required provider grant | Execution remains unauthorized |
| Preview reports success | No remote mutation claim |
| Long design omits error contract | Implementation-readiness claim blocked |
| File exists but module is unregistered | Integration claim blocked |
| Foundational interface changes | Dependent evidence invalidated or re-established |
| Compiler succeeds but tests not run | Compilation claim only |
| CI gate green with tolerated failed scanner | Scanner failure remains visible |
| Required test cancelled | No passing test claim |
| Retry passes after correction | Both attempts and correction retained |
| Proof witness lacks minimality argument | Exact optimum claim rejected |
| Verifier returns valid without required stage coverage | Full verification claim rejected |
| Simulator succeeds | No physical device execution claim |
| Scanner reports no findings | Scoped observation, not absolute security |
| Resource budget exhausted | Partial/inconclusive result recorded |
| Archive CRC passes but digest differs | Expected artifact identity not established |
| Local ZIP created without import | No remote submission claim |
| Mutation response lost | Inspect remote state before retry |
| Evidence contains a credential | Restrict access and follow authorized incident procedure |
| Context resumes with stale evidence | Revalidate dependencies and authorization before reuse |

## 15. Limitations and maintenance

This proposed document was prepared against the retrieved AGENTS.md sections 76–83, authorization excerpts and contribution architecture at the stated revision, and reconciled with the preceding archive's verification evidence and CI governance drafts. It does not establish exhaustive repository inspection, actual agent enforcement, independent review, formal proof, compiler/test execution, security scanning or remote mutation. The logical record fields and admission procedure are proposed engineering decisions subject to approval; no storage backend, retention duration, digest algorithm mandate or new canonical type is imposed. Review the specification when governing contracts, verification methods or integration capabilities change. Preserve previous evidence and approved compatibility obligations. POCO-REAF remains an architectural objective, not a claim of verified universal execution.
