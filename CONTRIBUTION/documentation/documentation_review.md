Zamani Documentation Review and Acceptance Specification

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/documentation/documentation_review.md |
| Parent | CONTRIBUTION/documentation/README.md |
| Authority | Root AGENTS.md and applicable authorized subordinate instructions |
| Status | Proposed normative specification; approval pending |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Audience | Authors, maintainers, reviewers, researchers and automated contributors |

## 2. Purpose and jurisdiction

Review MUST establish whether a document is accurate, internally consistent, authorized, actionable and supported by appropriate evidence. It MUST distinguish editorial acceptance, design readiness, implementation verification and production readiness. This procedure applies recursively to existing and future components, including generated references, source comments, examples, design dossiers and migration instructions. It does not grant permission to modify source or approve architecture. POCO-REAF remains an architectural objective, not a promise of direct execution on arbitrary hardware.

## 3. Repository reconciliation

At the inspected baseline, AGENTS.md sections 76–81 distinguish implementation readiness, file completion, component completion and production readiness, prohibit fabricated evidence and require a completion report. The inspected governance/conflict_resolution.md requires registered conflicts, authority determination, isolation of affected work and reconciliation of dependent specifications. Existing behavior does not automatically override an approved specification. The target path was absent. These observations are static inspection, not executed verification. The actual directory is CONTRIBUTION. Review MUST revalidate applicable instructions, nested scope and changed dependencies before approval; a snapshot is not perpetual evidence.

## 4. Review admission and authority

The author MUST supply the exact candidate bytes, repository and base revision, intended paths, assignment scope, document classification, affected contracts and unresolved decisions. A reviewer MUST establish jurisdiction and applicable approval authority before issuing an acceptance decision. Technical review is not repository-write authorization. Automated review may identify findings but MUST NOT manufacture approval. Review independence SHOULD be proportionate to risk; an author self-check is not independent approval. Where independent expertise is unavailable, record that limitation and defer claims requiring it. No invented reviewer identity or mandatory organizational role is introduced by this document.

## 5. Material closure and independent-file-first review

Review foundational identities, errors, configuration, limits, capabilities and traits before dependent contracts, using the actual dependency graph rather than a fixed sequence. Construct a review inventory containing the candidate, authoritative specifications, affected interfaces, relevant implementation and verification evidence. Record missing or inaccessible material explicitly. Distinguish imports, semantic dependencies, build dependencies, runtime interactions and documentation references; a cycle in hyperlinks is not necessarily a code dependency cycle. A foundational contract MUST NOT be frozen while a known downstream requirement would force an unresolved incompatible change. Corrections remain permissible with compatibility assessment. Reuse unchanged review evidence only when its assumptions and referenced materials remain valid.

## 6. Requirement and traceability review

For each mandatory obligation identify actor, trigger, preconditions, action, observable outcome, failure disposition and verification method. Trace it to an applicable authority or explicitly label it as a proposal requiring approval. Verify SHOULD deviations have justification and MAY statements do not grant unauthorized permission. A requirement such as 'handle all errors' is insufficient without an error boundary and observable behavior. Trace each acceptance criterion back to its requirement; identify uncovered obligations and tests with no relevant oracle. Stable identifiers may be used where approved; exact path, revision and section can serve as trace references without inventing a repository-wide identifier schema. Do not infer completeness from the number of requirements.

## 7. Technical accuracy and canonical ownership

Check every cited public symbol, signature, generic bound, feature condition, path, visibility and ownership claim against the relevant revision. Distinguish a declared interface from a registered module, implemented algorithm, verified behavior and supported deployment. Confirm the canonical representation is reused; reject a new duplicate type introduced merely to simplify a diagram or example. Inspect negative guarantees as carefully as positive guarantees. If implementation conflicts with approved requirements, record both and refer the discrepancy to governance; do not silently rewrite the specification to match a defect. Mark uninspected portions as unknown. A review of excerpts MUST NOT be reported as a full repository audit.

## 8. Design readiness gate

Apply AGENTS.md section 76 to each design: ownership, directory and file structures, interfaces, dependencies, algorithms, errors, resources, security, integration, tests, measurable acceptance and unresolved decisions. For nontrivial files apply the full section 16 contract, including exact signatures, allowed and forbidden dependencies, private structures, preconditions, postconditions, invariants, concurrency, cancellation, serialization and compatibility. Require a concrete disposition for every field; not applicable requires rationale. A missing signature that determines downstream ownership is blocking. A design may be accepted as a proposal while remaining unready for implementation. No reviewer may fill an architectural gap through an unapproved implementation decision.

## 9. Source, API and example review

Check module purpose and non-responsibilities, facade exports, type invariants, method errors, panic conditions, lifetimes, side effects and feature availability. Compare documented API guarantees against canonical contracts, not just successful compilation. Classify examples as illustrative, compile-only, executable, negative, mathematical or environment-dependent. Verify imports, prerequisites, expected outputs and cleanup. Record whether each example was actually executed. A compile-fail example MUST fail for the intended reason, not an unrelated missing dependency. An ignored doctest is not a passing test. Generated documentation MUST be tied to the source revision and generation configuration; it cannot replace normative specifications. Documentation-only authorization does not authorize edits to Rust comments embedded in source when the applicable scope excludes Rust files.

## 10. Evidence and verification review

Classify evidence as static inspection, executable test, formal proof, measurement, external attestation or explicitly unverified assertion. Record revision, environment, command or method, input, expected outcome, observed outcome and limitations where applicable. Proof evidence must identify assumptions and property; statistical evidence must identify sample and uncertainty. A successful local test cannot establish universal compatibility. A skipped, cancelled, failed, incomplete or resource-limited check MUST retain that disposition. A green aggregate CI status is insufficient where individual checks are advisory or skipped. Review evidence freshness after changes to dependencies, features, compiler, hardware calibration or assumptions. Do not invent logs or execute commands outside authorization.

## 11. Domain-specific review matrix

| Area | Required distinction and review oracle |
|---|---|
| Language/frontend | Syntax recognition versus semantic validity; canonical grammar and token/AST contracts |
| ZUIR/compiler | Verified IR versus semantic equivalence; stage coverage and lowering obligations |
| Classical | Numeric representation, overflow, rounding and exact versus approximate results |
| Quantum | Logical versus physical qubits; channel/model assumptions; measured versus simulated results; routing versus scheduling |
| Hybrid | Classical/quantum feedback ordering, synchronization and partial completion |
| Distributed | Local versus remote outcome, authority, partition, retry and reconciliation |
| AI | Model identity, data provenance, uncertainty and reproducible evaluation conditions |
| HDL/accelerators | Elaboration versus synthesis versus physical timing; target capability evidence |
| Runtime/hardware | Capability declaration versus availability, authorization and acquisition; cleanup guarantees |
| Danga/stdlib/tooling | Package identity versus content integrity; public contract versus provider enforcement; feature-dependent availability |
| Future domains | Explicit extension contract, unknown mandatory requirements and no closed-world assumptions |

The matrix is not an exhaustive domain list or proof of implementation. Reviewers MUST add relevant obligations for newly introduced domains without redefining canonical ownership.

## 12. Resource, security and sovereignty review

Distinguish mathematical bounds, representation limits, physical capacity, configured operational budgets and policy limits. Reject arbitrary architectural ceilings or claims of infinite execution. Check budget ownership, checked arithmetic, exhaustion behavior, cancellation checkpoints, cleanup and partial effects. Check threat assumptions, trust boundaries, authorization at effect boundaries, secret handling and telemetry destinations. Safe Rust is mandatory subject to authorized constitutional exceptions; it does not prove absence of security defects. Offline operation must identify material prerequisites; missing material must not trigger unauthorized network fallback. Review records MUST avoid credentials and private payloads. Restrict sensitive vulnerability details to approved channels. Unknown security evidence cannot be converted into an affirmative guarantee.

## 13. Compatibility and evolution review

Assess source, binary where applicable, behavioral, semantic, data, serialization, portability, extension and normative documentation compatibility. A wording change can be breaking if it changes a guarantee. Distinguish package version, contract version, language edition and schema version. Review old and new callers, migration preconditions, data preservation, rollback feasibility and unsupported versions. Do not promise rollback after irreversible external effects. A deprecation notice is not removal authorization. Preserve historical requirements and their applicability; do not silently replace earlier approved material. Where two candidate versions differ, compare both against authority, retain both until reconciliation and document the selected or merged disposition.

## 14. Findings and conflict disposition

Each finding MUST identify affected material, requirement, evidence, impact, proposed correction and responsible authority. Classify as blocking when mandatory requirements, authorization, correctness, security or essential readiness evidence are missing; nonblocking only when acceptance remains justified under applicable authority. Editorial issues may be corrected within scope. A proposed severity taxonomy is not a new repository-wide enum. An unresolved conflict MUST be registered and affected work isolated. A waiver cannot override a constitutional prohibition. Rejection or deferral MUST identify the evidence needed for reconsideration. Re-review corrections and affected dependents; do not close a finding merely because the author says it was fixed.

## 15. Review lifecycle and candidate identity

Use the conceptual sequence submitted, scoped, inspected, findings recorded, corrected, re-reviewed, disposition recorded. These are procedural descriptions, not a mandatory serialized state machine. Acceptance applies to identified bytes and scope. If the candidate changes after review, determine which evidence is invalidated before reusing approval. Compare archive entries with individually reviewed documents, detect duplicate paths and preserve unrelated bytes. An archive integrity check establishes readability, not normative correctness. A batch review MUST identify each document's disposition and cross-document consistency; a single batch approval must not conceal a rejected member. Do not create commits or PRs without separate applicable authorization.

## 16. Integration contracts

| Consumer or authority | Review input | Required handoff |
|---|---|---|
| Governance | Applicable authority and conflicts | Recorded disposition or escalation, never invented approval |
| Documentation standards | Normative vocabulary and structure | Requirement trace and editorial findings |
| Design specifications | Inventory and file contracts | Readiness assessment and missing decisions |
| Source/API documentation | Actual symbols and behavioral guarantees | Mismatch report and compatibility impact |
| Examples/testing | Fixtures, commands and oracles | Actual execution disposition or explicit unexecuted status |
| Verification/benchmarking | Proofs, measurements and assumptions | Scoped evidence assessment, no universal inference |
| Security/resource owners | Threats, budgets and lifecycle policies | Blocking gaps and approved remediation boundary |
| Repository management | Candidate bytes, base and authorized paths | Integrity report and separately authorized integration request |

Each handoff MUST retain the originating contract identity and evidence scope. These interfaces are procedural; no new Rust traits, wire schema or service is authorized.

## 17. Review report and maintenance

Use the AGENTS.md section 81 completion fields: assignment, repository, base commit, components and files inspected, applicable instructions, created/modified/deleted files, contracts satisfied, verification performed and results, unexecuted checks, limitations, outstanding work, commit, PR and repository verification status. Add candidate identity, review disposition, findings, evidence references and affected dependents as applicable. Record not applicable rather than fabricating a value. Review triggers include contract changes, discovered defects, dependency changes, new targets and expired evidence. Retention and access policies require applicable approval; do not impose arbitrary durations. A historical review must remain distinguishable from a current assessment.

## 18. Mandatory acceptance scenarios

The following scenarios are review acceptance criteria, not executed tests. Apply each relevant scenario to the candidate and record evidence or justified non-applicability.

| Scenario | Required observable disposition |
|---|---|
| R01 Candidate revision missing | Defer acceptance until material identity is established |
| R02 Nested instructions inaccessible | Record gap; block affected scope |
| R03 Unauthorized source change in documentation task | Reject scope expansion |
| R04 Mandatory requirement weakened to SHOULD | Reject unless authorized amendment exists |
| R05 Example grants permission | Remove misleading grant and re-review |
| R06 Requirement has no observable outcome | Return for clarification |
| R07 Test has no oracle | Do not count as verification |
| R08 Unknown canonical type | Defer dependent contract |
| R09 Duplicate representation proposed | Reject or obtain architectural decision |
| R10 Missing downstream dependency | Reopen foundational readiness |
| R11 Hyperlink cycle only | Do not misclassify as code dependency cycle |
| R12 Missing public signature | Block affected implementation readiness |
| R13 Unjustified not applicable field | Return for rationale |
| R14 Planned module described as implemented | Correct claim classification |
| R15 Facade export absent | Record actual mismatch |
| R16 Feature-gated example lacks feature | Correct prerequisites |
| R17 Compile-fail fails for wrong reason | Reject negative evidence |
| R18 Ignored doctest called passing | Correct evidence disposition |
| R19 CI allows check failure | Inspect individual check evidence |
| R20 Static inspection called execution | Reject fabricated claim |
| R21 Proof lacks assumptions | Defer proof acceptance |
| R22 Statistical result lacks uncertainty | Restrict or reject inference |
| R23 Quantum simulation called hardware result | Correct provenance |
| R24 Routing confused with scheduling | Restore canonical boundary |
| R25 Remote timeout called confirmed rollback | Record uncertain outcome |
| R26 AI evaluation lacks model identity | Defer reproducibility claim |
| R27 Synthesis called physical timing proof | Restrict claim to evidence |
| R28 Capability declaration called allocation | Correct lifecycle distinction |
| R29 Arbitrary maximum introduced | Reject or require justified policy |
| R30 Resource exhaustion silently truncates | Block acceptance of guarantee |
| R31 Secret in example or report | Restrict exposure and remediate through authorized procedure |
| R32 Offline example silently contacts service | Reject unauthorized fallback |
| R33 Safe Rust called absolute security | Correct unsupported inference |
| R34 Wording changes behavioral guarantee | Require compatibility assessment |
| R35 Deprecation treated as removal permission | Reject unauthorized removal |
| R36 Two different candidate versions | Preserve both and reconcile before approval |
| R37 Candidate changes after review | Invalidate affected evidence and re-review |
| R38 Duplicate archive path | Reject archive integration |
| R39 Reviewer lacks approval authority | Record technical findings only |
| R40 Design accepted but implementation unverified | Report design disposition separately from production readiness |

## 19. Completion gates

A documentation review is complete when scope and material identity are established, applicable requirements are traced, technical claims are reconciled, findings have recorded dispositions, affected dependents are assessed and the report accurately distinguishes performed and unperformed checks. Acceptance requires no unresolved blocking finding in the accepted scope and appropriate approval. Implementation readiness additionally requires section 76; file and component completion require sections 77–78; production readiness requires section 79 evidence under identified operating conditions. A review may be complete with a rejection or deferral. No document count, length, archive checksum or successful editorial review substitutes for these gates.

## 20. Outstanding decisions and final declaration

Repository-wide requirement identifier syntax, automated documentation linting, review record serialization, reviewer delegation, evidence retention and CI enforcement remain subject to authorized decisions. This specification does not establish that they already exist. Before integrating the handbook, reconcile competing versions, verify preservation of prior requirements, inspect affected references and obtain applicable approval. No executable checks are claimed by this draft. Documentation review MUST preserve canonical ownership, Safe Rust policy, independent-file-first development, explicit resource management, security, compatibility and long-term maintainability. The objective is to prevent avoidable rework through stable, evidence-backed contracts, not to prohibit justified corrections.

End of CONTRIBUTION/documentation/documentation_review.md
