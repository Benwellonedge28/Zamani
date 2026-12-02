# Zamani Documentation Governance

## 1. Document identity and authority

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/documentation/README.md |
| Classification | Repository-wide documentation procedures |
| Authority | Root AGENTS.md and applicable approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | 86953f4af2459c3a3ebc598397e77fa47938c9af |

This directory governs the creation, interpretation, review, preservation and maintenance of engineering documentation. It applies recursively to existing and future components, human contributors and automated agents. MUST, MUST NOT, SHOULD and MAY retain the meanings established by the contribution handbook. Documentation is not authorization to perform operations. An approved design is not evidence of implementation or verification.

## 2. Repository baseline and reconciliation

The inspected root AGENTS.md sections 15–17 require dependency-ordered implementation, stable foundational contracts, exact file-level specifications and comprehensive component designs. CONTRIBUTION/README.md defines the instruction hierarchy and distinguishes POCO-REAF as an architectural objective from universal binary execution guarantees. CONTRIBUTION/ARCHITECTURE.md lists this directory and its eight documents, but uses the illustrative spelling CONTRIBUTING/. The actual repository uses CONTRIBUTION/. This document follows the actual path without authorizing a rename.

The target file was absent at the inspected revision. The inspection covered the architecture inventory, the opening portion of the handbook and relevant constitutional sections; it was not an exhaustive repository audit. No implementation or executable verification is claimed. Before integration, reconcile all affected nested instructions and approved decisions against the current immutable revision.

## 3. Directory responsibility and navigation

| Document | Exclusive procedural responsibility |
|---|---|
| README.md | Common governance, admission and navigation |
| documentation_standards.md | Document structure, terminology, references and normative writing |
| design_documents.md | Architecture and implementation specification completeness |
| documentation_only_tasks.md | Scope enforcement and non-executable changes |
| source_documentation.md | Module, file and internal implementation documentation |
| api_documentation.md | Public interface and compatibility documentation |
| examples.md | Executable and illustrative example contracts |
| documentation_review.md | Review, conflict resolution and evidence-based admission |

The seven companion paths are planned by the architecture inventory; their presence and approval MUST be checked before relying on them. This overview establishes common obligations, not competing definitions of component semantics. The design, verification, testing, compatibility and governance directories retain their own responsibilities.

## 4. Authority and claim classification

Resolve owner-authorized instructions, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts, existing public interfaces and contribution procedures in the established order. A lower-level document cannot silently amend a higher-level obligation. Conflicts MUST identify both sources, affected consumers, the precise incompatible statements and the required decision authority. Block affected implementation until resolution; unaffected work may continue within scope.

Every material claim MUST identify its status: observed implementation, approved requirement, proposed requirement, illustrative example, verified result or unresolved question. Observed behavior may be defective. Approved behavior may be unimplemented. Verified results are scoped to their actual evidence. A source comment or a directory declaration is not proof of implementation. Do not promote a proposal to approved architecture through repetition.

## 5. Independent-file-first design sequence

Inventory actual paths, public exports, dependencies, nested instructions and compatibility obligations before drafting. Identify the owning component for each concept. Construct a dependency graph of contracts, including cross-component types, error boundaries and integration adapters. Resolve cycles through an approved architectural decision rather than introducing duplicated types or speculative imports.

Design foundational identities, errors, primitive types, configuration, resource policies and traits before dependent algorithms and adapters, adjusting the order to the actual graph. Specify downstream consumption requirements before freezing foundational contracts. A future consumer may be described as a planned integration, but MUST NOT be presented as an existing import. Do not add placeholder implementations to make a design appear complete. Necessary later corrections require justification, impact assessment and review; independent-first is not a prohibition on correcting defects.

## 6. Documentation contract

Every nontrivial normative document MUST identify its path, owner, governing sources, scope, non-goals, status, dependencies, obligations, enforcement mechanisms, acceptance criteria and unresolved decisions. Record the inspected revision and distinguish inspected excerpts from complete files. References MUST resolve to the intended revision or be explicitly marked planned. Use stable requirement identifiers where cross-document traceability requires them; identifier format and persistence belong to approved governance, not this overview.

A requirement must specify the responsible actor, triggering condition, required behavior, observable result and failure disposition. Avoid vague mandates such as 'handle all errors' without defining the error boundary. A recommendation must identify the conditions under which deviation is permitted. An example cannot introduce a hidden mandatory requirement.

## 7. Component and file specification admission

A component design MUST describe purpose, non-goals, boundaries, complete planned directory and file inventory, dependency graph, public interfaces, data models, algorithms, configuration, resource policies, security, failure handling, integration, verification, compatibility and maintenance. Every listed file needs an owner and a reason to exist. Separate current paths from proposed paths and identify migration consequences.

For each nontrivial source file, the approved contract MUST provide the exact path; ownership; purpose; responsibilities and non-responsibilities; required imports; allowed and forbidden dependencies; public types; private structures; traits; signatures; input and output contracts; preconditions and postconditions; invariants; errors; resources; concurrency; cancellation; security; serialization; compatibility; integration; tests; acceptance criteria. An inapplicable item requires a reason, not silent omission. Resolve exact type ownership and signature details before implementation. A document with unresolved decisions affecting a signature is not implementation-ready for that signature.

## 8. Source and API documentation boundaries

Module documentation describes architectural ownership, dependencies, invariants and public composition. Item documentation describes observable behavior, input constraints, outputs, errors, side effects, resource requirements and applicable lifecycle rules. Private comments explain non-obvious reasoning and safety invariants, not merely restate syntax. Public documentation must match actual visibility and feature conditions. A documented public guarantee requires compatibility assessment before alteration.

For asynchronous operations, distinguish creation of a future from submission, completion and cancellation. For resource handles, distinguish local ownership from external reservation or release. For verification results, distinguish a status label from evidence of required stage coverage. Document the actual contract rather than inferring stronger guarantees from names.

## 9. Examples and executable evidence

Classify examples as executable, compile-only, illustrative pseudocode or intentionally failing. Executable examples MUST identify their supported toolchain, feature set, dependencies, environment, inputs and expected observable result. Compile-only examples cannot establish runtime behavior. Pseudocode must not be represented as compilable Rust. Negative examples require a specific expected failure, not arbitrary compilation failure.

Use synthetic, licensed or explicitly authorized data. No real credentials, private workloads or unapproved network operations. Tests of examples must preserve their actual assertions; do not mark failing examples ignored merely to obtain a successful documentation build. Record skipped and unsupported examples separately from passed examples.

## 10. Documentation-only scope

A documentation-only assignment authorizes only the specified documentation changes. It does not authorize implementation, manifest edits, module registration, CI modifications, generated executable artifacts, branch creation, commits or PRs unless separately authorized. Code snippets within a specification are proposed contracts or examples, not implemented source. When a documentation review exposes a source defect, record the location, observed behavior, expected contract, impact and reproduction status; do not repair it outside scope.

Review the actual changed-path set before publication. Preserve existing unrelated documents byte-for-byte where the assignment requires it. A local archive is a proposed deliverable, not a repository mutation. Do not claim a commit, merge, test or approval without evidence.

## 11. POCO-REAF and domain neutrality

Documentation must preserve computational intent and distinguish source, semantic model, ZUIR, domain IR, target IR, artifact and execution contracts. Portability may require translation, interpretation, recompilation, capability negotiation or adaptation. Never promise direct execution of arbitrary binaries on all future hardware. Domain-specific examples must not impose their assumptions on the universal layer.

| Area | Required documentation distinction |
|---|---|
| Frontend | Syntax acceptance versus semantic validity |
| ZUIR | Canonical representation versus target feasibility |
| Classical | Exact arithmetic versus approximate numerical behavior |
| Quantum | Logical semantics versus physical mapping, timing and calibration |
| Hybrid | Cross-domain transfer, ownership and synchronization |
| AI | Model identity, numerical precision and statistical evaluation |
| HDL | Simulation, synthesis and physical timing evidence |
| Distributed | Local success versus remote outcome and consistency |
| ZUR | Managed execution versus runtime-free AOT |
| ZHAL | Capability declaration versus actual availability and reservation |
| Danga/tooling | Build intent versus resolved materials, artifacts and publication |

Future domains must be admitted through extensible contracts, not a closed enumeration imposed by this table.

## 12. Resources, safety and security

Document physical capacity, representation limits, algorithmic complexity and configurable operational budgets separately. Do not introduce arbitrary architectural ceilings. Specify defaults as policy, their source, validation and override rules. Unbounded configuration does not promise unlimited physical resources. Identify checked arithmetic, allocation failure behavior, cancellation observation points, cleanup ownership and uncertain external outcomes.

Safe Rust is mandatory subject to the existing constitutional exception process. Documentation cannot authorize unsafe code or waive dependency review. Explain threat boundaries, trusted inputs, authorization at effect boundaries, data classification, offline behavior and permitted external transfers. Avoid exposing secrets in examples, logs, diagrams, fixtures or review records. A security claim requires evidence of the actual control, not just its configuration.

## 13. Versioning and preservation

Bind normative contracts to their approved revisions and relevant schema or API versions. Record changes to meaning separately from editorial corrections. A changed example, default, error guarantee or resource policy may affect consumers even when no signature changes. Preserve historical contracts and migration guidance according to approved retention policy. Never silently rewrite historical evidence to match current behavior.

Use relative repository references where suitable and stable revision references for historical claims. External references are informative unless explicitly adopted through governance. Record edition or version when interpretation depends on it. Missing external material must not force unauthorized network access. Preserve necessary licensed materials through approved offline mechanisms.

## 14. Evidence and traceability

The following logical record is a documentation checklist, not a mandated wire schema or new Rust type:

```yaml
subject: exact repository path and revision
claim: precise statement and classification
source: governing contract or observed implementation
coverage: inspected files, ranges, features and environments
verification: method, expected result, actual result, disposition
limitations: omissions, unsupported cases, unresolved decisions
review: authorized reviewer and decision reference when available
```

A verification field must remain unperformed when no check occurred. A successful syntax check cannot establish semantic correctness. A valid archive cannot establish approval or completeness of its contents. Bind evidence to the exact subject; invalidate affected evidence when requirements, source, dependencies, environment or oracle change. Keep private evidence in approved storage and disclose only necessary information.

## 15. Review and publication lifecycle

Draft against a pinned baseline; perform self-review; reconcile cross-document ownership; verify references and examples where authorized; submit the precise changed-path set and unresolved decisions for review; obtain approval through the existing governance process; integrate only within authorization; record the accepted revision; maintain through controlled amendments. These are procedural stages, not a new persistent state machine.

Reviewers MUST distinguish editorial quality, design completeness, implementation readiness and production readiness. A polished document can still be blocked by an unresolved architectural decision. A design-ready document does not establish executable behavior. A production-readiness claim requires the applicable implementation and verification evidence. No automatic approval follows from a completed checklist.

## 16. Integration contracts

| Consumer or authority | Required handoff | Rejection condition |
|---|---|---|
| Governance | Conflict record and decision authority | Unresolved mandatory conflict |
| Architecture | Ownership and dependency graph | Duplicate canonical authority |
| Design | Exact file contracts and downstream needs | Missing implementation-affecting decision |
| Implementation | Approved signatures and invariants | Proposed contract treated as approved |
| Testing/verification | Requirements, oracle and acceptance conditions | Unobservable or circular assertion |
| Compatibility | Changed guarantees and migration impact | Silent breaking change |
| Security | Threat boundaries and classified evidence | Unauthorized disclosure or weakened control |
| CI/release | Scoped checks and actual dispositions | Skipped or failed mandatory check reported as passed |

Each handoff MUST preserve source identity, scope, status and limitations. Consumers must not require upstream components to depend on documentation tooling or test harnesses. Any proposed shared tooling requires an independently approved design.

## 17. Maintenance and conflict handling

Assign ownership for each normative document through existing governance. Review affected documentation when a public contract, architecture, dependency, feature, resource policy or verification obligation changes. Detect stale paths and contradictory claims through review and approved automation. Do not resolve contradictions by deleting the stricter requirement. Preserve the previous approved revision and record the reason for the change.

For a missing or inaccessible source, record the blocker and avoid inventing its contents. For a mismatch between source and approved specification, identify whether the discrepancy is a defect, an approved migration or an unresolved decision. For an unapproved design, keep the proposed status visible. Do not let generated documentation overwrite authoritative human-reviewed contracts without review.

## 18. Mandatory acceptance scenarios

These are review obligations, not claims that tests have been executed. Apply relevant scenarios to the changed document and record non-applicability with justification.

| ID | Scenario | Required outcome |
|---|---|---|
| DOC-01 | Target path already exists | Reconcile rather than overwrite blindly |
| DOC-02 | Architecture inventory uses illustrative directory name | Use actual path and record discrepancy |
| DOC-03 | Nested instruction strengthens root rule | Preserve both applicable obligations |
| DOC-04 | Lower document weakens root safety rule | Reject and escalate |
| DOC-05 | Owner authorization is absent for source edit | Leave source unchanged |
| DOC-06 | Proposed design is described as implemented | Correct claim classification |
| DOC-07 | Source behavior contradicts approved contract | Record conflict and impact |
| DOC-08 | Only excerpts inspected | Disclose scope accurately |
| DOC-09 | Source revision changes before integration | Revalidate affected claims |
| DOC-10 | Future file listed as existing import | Mark planned and resolve dependency |
| DOC-11 | Two files own same canonical identity | Block duplicate ownership |
| DOC-12 | Dependency cycle introduced | Require approved resolution |
| DOC-13 | File contract lacks exact signature | Block affected implementation |
| DOC-14 | Error behavior unspecified | Require typed failure contract |
| DOC-15 | Resource policy omitted | Require budget and failure semantics |
| DOC-16 | Cancellation declared without observation points | Require lifecycle contract |
| DOC-17 | Private structure has no justification | Review responsibility and necessity |
| DOC-18 | Serialization irrelevant to file | Record reason for non-applicability |
| DOC-19 | Public default changes | Assess behavioral compatibility |
| DOC-20 | Example requires undeclared feature | Declare feature and verify supported case |
| DOC-21 | Compile-only example succeeds | Do not claim runtime success |
| DOC-22 | Negative example fails for unrelated reason | Reject evidence |
| DOC-23 | Pseudocode shown as executable | Relabel or supply verified example |
| DOC-24 | Example includes credential | Remove exposure and follow security procedure |
| DOC-25 | Example requires external service | Declare authorization and offline alternative where supported |
| DOC-26 | Arbitrary fixed architectural ceiling proposed | Reject or justify actual representation boundary |
| DOC-27 | Configured budget described as physical capacity | Correct distinction |
| DOC-28 | Quantum simulator result called hardware observation | Correct provenance |
| DOC-29 | Local handle drop called remote release | Require external confirmation |
| DOC-30 | Capability declaration called reservation | Correct lifecycle distinction |
| DOC-31 | POCO-REAF interpreted as universal binary compatibility | Document adaptation requirements |
| DOC-32 | Test result missing | Mark unperformed, not passed |
| DOC-33 | CI check skipped | Preserve skipped disposition |
| DOC-34 | Historical evidence edited to fit new behavior | Preserve original and create new evidence |
| DOC-35 | External reference inaccessible offline | Record limitation without unauthorized retrieval |
| DOC-36 | Unrelated archive entry changed | Reject preservation check |
| DOC-37 | Duplicate archive path | Reject ambiguous deliverable |
| DOC-38 | Design reviewed but not approved | Retain proposed status |
| DOC-39 | Source defect discovered in docs-only assignment | Report separately without implementation |
| DOC-40 | PR requested only after full archive | Do not create premature PR |

## 19. Completion gates

A document is ready for review when its scope, authority, ownership, requirements, references, acceptance conditions and limitations are explicit. It is implementation-ready only when all decisions necessary for its affected implementation are approved and complete. Integration requires current-revision reconciliation, authorized changes, applicable checks, reviewer disposition and preservation of unrelated content. Production readiness requires separate evidence under the quality and verification standards.

Reject empty placeholders, fabricated references, unsupported guarantees, circular oracles, arbitrary limits, duplicated canonical types, concealed conflicts, unauthorized implementation and premature publication. Document length and section count are not acceptance criteria. A short precise contract may be sufficient; a long document with unresolved mandatory decisions is not.

## 20. Outstanding decisions and final declaration

The seven companion specifications remain to be written and reconciled. Persistent requirement identifier formats, document metadata schemas, automated link and example checking, historical retention and review tooling require approval where not already governed by an applicable contract. This overview does not select a dependency, mandate a new source directory, alter CI or grant repository permissions.

The governing objective is durable, actionable documentation that allows independent implementation without avoidable redesign while preserving the ability to correct justified defects. All claims must remain proportionate to evidence. All implementation must remain within approved scope. All future components inherit the applicable documentation obligations.

End of document — CONTRIBUTION/documentation/README.md.
