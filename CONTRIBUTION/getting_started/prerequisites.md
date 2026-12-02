# Zamani — Contributor Prerequisites

## 1. Document identification

| Property | Value |
|---|---|
| Document | Contributor Prerequisites |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/getting_started/prerequisites.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/getting_started/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Establish the knowledge, access, resources and verification capabilities necessary to undertake a particular authorized contribution. Requirements MUST be derived from the assignment rather than imposing universal hardware or expertise requirements.

---

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD denotes an expectation from which departure requires documented justification. MAY denotes permission, not authorization. A baseline is an identified repository revision; an assignment is an authorized scope of work. Readiness is demonstrated capability for that scope, not a claim of universal competence.

## 4. Authority and governing contracts

Contributors MUST resolve the owner's authorized instructions, root `AGENTS.md`, applicable nested instructions, approved architectural decisions, component specifications, file contracts, public interfaces and contribution standards in their established order. Conflicts MUST be referred to the governance procedures rather than silently resolved by convenience. This document does not grant write, publication, merge or deployment authority. All work MUST preserve Program Once, Compile Once, Run Everywhere, Anywhere, Forever (POCO-REAF). First-party implementation MUST follow the Safe Rust policy; exceptions require the approval and evidence prescribed by the constitution.

---

## 5. Assessment inputs

Record the repository identity, baseline, authorized paths, intended deliverables, component contracts, execution needs and acceptance evidence. Inspect the parent onboarding document and applicable governance documents. Unknown requirements MUST remain unresolved until inspected.

---

## 6. Foundational knowledge

Every contributor MUST understand scope boundaries, instruction precedence, component ownership, evidence reporting and the difference between preparation and publication. Demonstrate the ability to locate governing contracts and identify conflicts. Documentation contributors MUST understand Markdown and the subject being documented; implementation contributors MUST understand the applicable language and interfaces.

---

## 7. Assignment-specific capability matrix

| Assignment | Required capability | Evidence |
|---|---|---|
| Documentation | Interpret contracts and verify references | Reviewed source inventory |
| Rust implementation | Ownership, lifetimes, error handling, traits and tests | Compatible toolchain and baseline checks |
| Compiler | Grammar, semantics, IR and lowering boundaries | Relevant fixtures and design review |
| Quantum | Applicable mathematical model, measurement and numerical assumptions | Reproducible reference cases |
| Runtime/distributed | Resource ownership, cancellation, failure and concurrency semantics | Relevant integration tests |
| Security | Threat model and authorized evidence handling | Approved scope and isolated environment |
| Benchmarking | Workload design and statistical interpretation | Recorded measurement protocol |
| Release | Artifact provenance and signing policy | Explicit release authorization |

The matrix is extensible; combined assignments inherit all applicable requirements.

---

## 8. Hardware and resource assessment

Determine memory, storage, compute, network, device and execution requirements from the actual workload. Record available capacity and configured budgets. No arbitrary minimum hardware specification or fixed architectural ceiling SHALL be introduced. Distinguish unavailable resources from unsupported capabilities. Specialized hardware MAY be replaced by an approved simulator only when the acceptance contract permits it.

---

## 9. Software prerequisites

Discover required tools from manifests, workflows and component contracts. Verify Git or an equivalent repository interface, a UTF-8 capable editor, and any required build and test tools. Documentation-only assignments MUST NOT require unrelated compiler or hardware installations. Installation and version selection belong to `toolchain_setup.md`.

---

## 10. Security and access prerequisites

Verify read access and separately establish authorization for writes. Use least privilege and approved credential storage. Never embed tokens in files, commands recorded in logs or remote URLs. Sensitive fixtures MUST be synthetic or explicitly authorized. Untrusted build scripts and dependencies require appropriate isolation.

---

## 11. Verification prerequisites

Identify the expected behavior, relevant tests, reference data, execution environment and evidence format before implementation. A missing test harness MUST be reported, not replaced by an invented passing result. Mathematical claims require stated assumptions and reproducible derivations or reference checks.

---

## 12. Automated contributor assessment

An agent MUST identify its actual read, write, execution and retrieval capabilities. It MUST report inaccessible files, truncated results and missing pagination. Repository access does not imply compilation capability. Approval parameters generated by an agent do not constitute owner consent.

---

## 13. Readiness decision

Classify each requirement as satisfied, not applicable with rationale, blocked, or unverified. An assignment is ready only when all mandatory prerequisites for its next operation are satisfied. Partial readiness permits only independent authorized work. Escalate missing prerequisites with the affected operation and proposed remedy.

---


---

## 14. Assessment procedure

For each authorized deliverable, derive prerequisites from its governing specification and the operations necessary to produce evidence. Record the source of each requirement, its applicability, the observed capability and the evidence location. Evaluate prerequisites before dependent work begins. Reassess when scope, baseline or environment changes. An unknown requirement is not a satisfied requirement.

---

## 15. Knowledge assessment

The contributor MUST demonstrate understanding through assignment-specific evidence rather than a universal examination. For a file contract, identify its owner, inputs, outputs, dependencies, invariants and failure paths. For a review, identify the governing requirements and the method used to test compliance. Where knowledge is missing, obtain authoritative references or request specialist review before making decisions that depend on it.

---

## 16. Compiler prerequisites

Identify the stage being changed and the authoritative input and output representations. Grammar work requires knowledge of lexical ambiguity, precedence, recovery and source spans. Semantic work requires the relevant scope, type, effect and ownership rules. IR work requires the applicable structural and semantic invariants. Backend work requires the target contract and artifact verification procedure. Do not require backend expertise for unrelated frontend documentation.

---

## 17. Quantum prerequisites

Identify the computational model, state representation, measurement convention, parameter units and numerical assumptions applicable to the assignment. Distinguish logical from physical resources. Establish reference examples with independently derived expected results. Hardware-specific assignments require device capabilities and calibration provenance; simulator-only assignments MUST NOT claim hardware validation. Statistical results require a declared sampling and uncertainty method.

---

## 18. Classical and numerical prerequisites

Establish arithmetic semantics, overflow behavior, precision, rounding and exceptional values from the applicable contract. Identify whether exact or approximate results are required. Reference workloads MUST exercise boundary cases, not merely nominal inputs. Numerical tolerances MUST be justified by the algorithm and representation rather than chosen to make failing tests pass.

---

## 19. Runtime and distributed prerequisites

Identify execution ownership, isolation boundaries, resource accounting, failure propagation and cancellation semantics. Distributed assignments additionally require a declared communication and failure model. Establish which operations can be retried safely and which require idempotency or compensation. Verify access to representative execution environments before claiming integration readiness.

---

## 20. Danga prerequisites

Identify the authoritative package, manifest, dependency, registry and build contracts relevant to the assignment. Establish whether network access, package credentials or signing authority is actually required. Offline preparation MUST remain distinct from publishing. Dependency resolution evidence MUST identify inputs, selected versions and applicable target or feature constraints.

---

## 21. Tooling prerequisites

Identify the authoritative parser, semantic model or diagnostic interface consumed by the tool. Establish protocol versions and supported client capabilities where applicable. Editor integration MUST NOT introduce a competing language definition. Tests SHOULD include incomplete source, stale document revisions and cancellation when relevant.

---

## 22. Resource feasibility procedure

Estimate workload demand using observed input sizes, algorithmic complexity and representative measurements. Compare demand against available memory, storage, compute and time budgets. Where estimates are uncertain, use an authorized bounded pilot or analytical upper bound. Record the budget source and failure behavior. A failed feasibility check blocks the affected operation, not unrelated documentation work.

---

## 23. Offline and restricted environments

Identify which dependencies, references and tools are already available locally. Record missing artifacts and their provenance requirements. Do not silently enable network access or substitute unverified downloads. An offline environment MAY support source review while lacking dependency resolution or hardware access. Record that distinction in the readiness decision.

---

## 24. Evidence classification

Use observed evidence for retrieved files, tool versions and executed checks; use analytical evidence for justified mathematical or resource bounds; use declared evidence for owner-provided scope. Mark assumptions separately. A generated narrative is not proof of an executed operation. Evidence MUST identify the baseline and applicable environment.

---

## 25. Prerequisite register

Maintain a record for each material prerequisite containing requirement identifier, source contract, affected operation, mandatory or conditional classification, evidence, observed state, remediation and reviewer where required. The representation is not prescribed. A conditional requirement becomes mandatory when its applicability condition holds. Missing evidence remains unverified.

---

## 26. Readiness gate evaluation

Evaluate authority, baseline, knowledge, access, environment, resources, security, design and verification separately. A gate passes only when its applicable requirements have evidence. Not-applicable decisions require rationale. A blocked mandatory gate prevents dependent work. Re-evaluate affected gates after remediation; do not transfer a passing result from a different baseline without justification.

---

## 27. Remediation and escalation

Report the missing prerequisite, affected deliverable, impact and proposed authorized remedy. Remedies MAY include obtaining a specification, arranging specialist review, provisioning a compatible environment or narrowing the assignment with owner authorization. Do not weaken acceptance criteria or modify dependencies solely to make the environment appear ready.

---

## 28. Acceptance criteria

Before declaring prerequisite assessment complete, verify that every intended operation has a documented requirement source; every mandatory prerequisite has evidence or a blocker; every conditional requirement has an applicability decision; authorization is separate from technical access; resource estimates are justified; and unsupported verification claims are absent. The reviewer MUST be able to reproduce the readiness decision from the record.

---

## 29. Maintenance and integration

Reassess this procedure when governance, component contracts, toolchains or verification requirements change. Environment provisioning belongs to environment_setup.md, repository preparation to repository_setup.md, tool installation to toolchain_setup.md and contribution execution to first_contribution.md. This document MUST NOT duplicate their authority or prescribe unapproved infrastructure. Proposed sibling documents remain proposed until integrated.

---

## 30. Final normative declaration

No contributor SHALL begin an operation whose mandatory prerequisites remain unresolved. Readiness is assignment-specific, evidence-based and revocable when conditions change. Preserve POCO-REAF, Safe Rust, explicit authorization and repository integrity throughout assessment.

---

End of `CONTRIBUTION/getting_started/prerequisites.md`.
