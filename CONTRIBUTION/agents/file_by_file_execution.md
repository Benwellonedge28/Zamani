# Zamani Engineering Agent File-by-File Execution

## 1. Identity and status

| Field | Value |
|---|---|
| Path | `CONTRIBUTION/agents/file_by_file_execution.md` |
| Repository | `Benwellonedge28/Zamani` |
| Authority | Root `AGENTS.md` and applicable approved governance contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All current and future human and automated contributors, components and file categories |

MUST, MUST NOT, SHOULD and MAY retain their constitutional meanings. This document establishes procedures, not independent permission to implement or submit changes. POCO-REAF remains an architectural objective, not a claim of universal execution support.

## 2. Purpose and ownership

This specification owns individual file preparation, dependency ordering, file contract readiness, file-local verification and the transition from a prepared file to an integration candidate. Its purpose is to avoid preventable rework without freezing defects or requiring speculative implementation. It applies equally to documentation, Rust, grammar, configuration, generated artifacts, tests and future file categories, with category-specific evidence.

The agent workflow specification owns assignment-level sequencing; instruction resolution owns precedence; repository inspection owns retrieval coverage; task authorization owns operational permission; context management owns durable continuity; Git batch management owns submission grouping. Component owners retain semantic authority. The quality and testing specifications own acceptance and verification methods. This document MUST NOT introduce a competing IR, identity registry, resource manager or global implementation schema.

## 3. Repository reconciliation

At the inspected revision, root AGENTS.md sections 15–21 require dependency-ordered foundational development, complete file contracts, comprehensive design, documentation-only boundaries and resource-aware scalability. Section 15 explicitly permits necessary corrections with justification, review and compatibility assessment. Section 18 requires individual document preparation and consistency review before batching, respect for requested batch size and disclosure of tool limitations. Authorization sections 36–38 permit valid scoped multi-file work without redundant per-file approval, distinguish preparation from submission and require stopping affected operations when prerequisites or authorization fail.

The inspected constitution recommends identities, errors, primitive types, value objects, configuration, limits, capabilities, traits, models, validation, algorithms, execution, integration, adapters, serialization, facade and integration verification. This is a starting sequence, not a universal topological order. Actual approved dependencies control. For example, a serialization contract may be needed before a model is finalized; an error type may depend on a canonical identity. No file or module is assumed present solely because it appears in a planned tree.

The local cumulative archive and remote Git tree are separate artifacts. A prepared archive entry MUST NOT be reported as a committed or merged repository file. Existing archive entries are preserved unless a separately authorized correction identifies exact affected entries.

## 4. Assignment and file inventory

Before preparation, identify repository, pinned revision, effective instructions, authorized deliverable, exact paths, operation kinds, expected existing identities or verified absence, dependencies, consumers, verification requirements and submission boundaries. Inventory entries MUST distinguish create, modify, move, delete, generated output and inspection-only. Moves require both source and destination authorization. Case-sensitive paths, symlinks, generated files, untracked work and pending changes MUST be reconciled before mutation.

Each inventory entry MUST identify its authoritative component and contract revision, required predecessor files, expected downstream integration, acceptance evidence and unresolved decisions. A directory tree is not proof of implementation. Missing files MUST be classified as planned, required but absent, inaccessible or intentionally unsupported based on evidence. Never silently fill a missing prerequisite outside scope. Inventory changes require impact assessment and applicable authorization; retain prior inventory history.

## 5. Dependency discovery and ordering

Build a task-specific dependency graph from actual imports, module declarations, manifests, feature predicates, build scripts, generated sources, schemas, public interfaces, test fixtures and approved contracts. Distinguish design dependencies, compilation dependencies, generation dependencies, runtime capabilities, test dependencies and integration prerequisites. Do not infer an edge merely from filename order. Record source evidence and conditional activation for each material edge. External prerequisites MUST identify version or compatibility contract and availability.

For a directed edge prerequisite -> dependent, the prerequisite contract MUST be established before dependent preparation. Topologically order the active acyclic graph. Use a documented stable tie-breaker such as canonical path ordering when independent nodes are equally eligible; respect explicit authorized sequence when compatible with dependencies. Detect strongly connected components or unresolved edges before claiming a complete order. A legitimate mutually recursive type or coordinated module group requires a jointly reviewed interface contract and explicit integration boundary, not fabricated independent compilability. Resolve avoidable cycles through approved ownership and dependency inversion; do not silently split files or change architecture. Conditional cycles MUST be evaluated under supported configurations. Recompute affected order when dependencies change, preserving unaffected verified work.

## 6. File contract readiness

Before nontrivial implementation, an approved specification MUST establish every applicable constitutional contract element:

| Element | Required evidence |
|---|---|
| Exact repository path | Canonical path and baseline identity |
| Component ownership | Authoritative owner and boundary |
| File purpose | Concrete engineering outcome |
| Scope of responsibility | Owned behavior and data |
| Explicit non-responsibilities | Adjacent owners and forbidden responsibilities |
| Required imports | Actual canonical paths and conditional imports |
| Allowed dependencies | Approved dependency direction and features |
| Forbidden dependencies | Explicit layering and security exclusions |
| Public types | Fields, visibility, identity and semantics |
| Private implementation structures | Internal responsibilities and invariants |
| Trait contracts | Associated types, obligations and implementer guarantees |
| Function signatures | Inputs, outputs, ownership, lifetimes and generics |
| Input requirements | Validity, units, encoding and trust assumptions |
| Output guarantees | Meaning, ordering, precision and partial-result semantics |
| Preconditions | Conditions required before operation |
| Postconditions | State and result guarantees after operation |
| Invariants | Properties preserved across all supported paths |
| Error conditions | Structured errors and propagation behavior |
| Resource consumption | Complexity, allocation and negotiated budgets |
| Concurrency behavior | Ownership, synchronization and ordering |
| Cancellation behavior | Safe interruption and partial effects |
| Security considerations | Threats, trust boundaries and privacy |
| Serialization requirements | Version, schema, validation and compatibility |
| Compatibility requirements | Existing consumers and supported evolution |
| Integration requirements | Callers, registration, adapters and verification |
| Testing requirements | Positive, negative, boundary and relevant specialized tests |
| Acceptance criteria | Observable outcomes and required evidence |

The table enumerates the 27 bullets in the retrieved section 16; all MUST be addressed, with justified non-applicability rather than omitted fields. Documentation contracts adapt these elements to normative ownership, references, terminology, procedures, scenarios and measurable acceptance. No invented Rust signatures are required for a prose-only file. Missing design decisions MUST be resolved before implementation; a draft may explicitly record blockers but MUST NOT be called implementation-ready. A contract MUST describe how future consumers integrate without forcing a foundational file to import its dependents.

## 7. Individual preparation procedure

For each eligible file: (1) revalidate scope and baseline; (2) inspect the existing file and relevant predecessor/consumer contracts; (3) establish the approved file contract; (4) prepare the complete file in an authorized workspace; (5) compare exact intended and actual changes; (6) perform applicable file-local verification; (7) record evidence, unresolved dependencies and integration obligations; (8) mark the file prepared only when its applicable preparation gates pass. Recheck authorization before every side-effecting operation. Do not overwrite unrelated edits or silently change an already prepared file.

First-party implementation MUST use Safe Rust subject only to constitutional approved exceptions. No placeholder success, dummy algorithms, unchecked fallible paths or arbitrary hardcoded capacities. Documentation-only assignments MUST NOT modify executable source, manifests, features, workflows or runtime behavior. Embedded commands are descriptions, not authorization to execute. Generated outputs MUST follow the authoritative generator and reproducibility contract; do not manually patch generated artifacts without applicable approval. Tests MUST exercise actual behavior rather than merely reproduce implementation logic.

For a new module whose facade is not yet present, preserve the intended registration contract and record integration pending. Do not introduce a temporary production facade, duplicate type or dummy implementation merely to make an isolated check pass. Any temporary verification harness MUST be authorized, isolated, clearly identified and excluded from production submission unless separately approved.

## 8. File-local verification and evidence

Select checks by file category, risk and actual toolchain. For Markdown, verify encoding, headings, internal references, normative consistency, exact paths, ownership and acceptance coverage. Distinguish references to planned files from broken references to claimed existing files. For Rust, use applicable formatting, type checking, linting, tests and safety review within the actual crate/feature context. A standalone rustc invocation is not equivalent to a Cargo integration build. For grammar, verify rule ownership, imports, ambiguity, parser/AST mapping and relevant conformance cases. For configuration, validate syntax and semantics with the actual consumer version; do not execute untrusted workflows to validate syntax. For generated outputs, verify source/generator identity and reproducibility. Binary artifacts require format-aware integrity and provenance checks.

Record exact candidate bytes or digest, baseline, contract revision, tool version, command or inspection method, configuration, result, exit status where applicable and evidence location. Use canonical verification outcomes: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. Required failed or missing evidence blocks the corresponding readiness claim. A file may be prepared with integration pending, but MUST NOT be described as integrated or production-ready. Static inspection MUST NOT be represented as executable testing. Preserve failed attempts and distinguish pre-existing failures from introduced regressions through evidence.

## 9. Foundational stability and controlled corrections

Before finalizing a foundational contract, inspect known downstream consumers and planned integration requirements, including ownership, extension, resource, error, compatibility and serialization semantics. Prefer canonical identities and extensible interfaces over duplicated types or closed assumptions about future targets. Do not overgeneralize without a demonstrated contract need. A foundational file MUST NOT depend on later concrete consumers solely to anticipate their implementation.

When a later file reveals a defect, classify the issue as missing design, implementation defect, compatibility change, new requirement or integration mismatch. Identify exact affected contracts, consumers, tests and previously accepted evidence. Propose the smallest correct change, alternatives and compatibility impact; obtain applicable approval before changing protected or out-of-scope files. Preserve old candidate identity and supersession record. Reverify affected transitive consumers and integration boundaries. Unaffected files and evidence remain valid only where their assumptions and candidate identity remain applicable. Never preserve a known defect merely to satisfy a no-rework preference, and never hide a rewrite as a new file.

## 10. Integration and batching

A prepared file becomes an integration candidate when required predecessor contracts and file-local evidence are available and its registration, imports, callers, features, schemas and tests are reconciled. Verify the actual combined candidate, not just isolated fragments. Check module visibility, dependency direction, public compatibility, canonical ownership, resource behavior and failure propagation. Run applicable repository checks under the approved workflow and report all unexecuted checks. Integration failures return affected files to controlled correction, not blanket regeneration.

Individually prepared documents or source files MAY be grouped into an authorized cohesive batch. Preserve the requested batch size and dependency closure; disclose provider limits before proposing an alternative. Do not silently split, combine, relocate or submit a batch. A batch containing incomplete prerequisites MUST remain explicitly staged or blocked unless an approved integration plan permits a non-executable intermediate state. Archive preparation, import, commit, push, PR creation and merge are distinct operations requiring applicable permission. Verify archive inventory, duplicate paths, exact bytes, integrity and previous-entry preservation; verify remote effects separately after authorized submission.

## 11. Continuity, resource controls and failure recovery

Persist authorized progress records with exact candidate identity, predecessor state, evidence, pending integration, blockers and next eligible file. On resumption, recover actual artifacts, verify archive or workspace identity, reconcile current repository revision and instructions, revalidate authorization and resume from the first eligible incomplete file. Do not regenerate completed files from memory. If the prior artifact is inaccessible, report the blocker and recover it through authorized retrieval; never invent its contents.

No arbitrary maximum file count, dependency depth, graph size, batch capacity or context length may become an architectural ceiling. Use configurable or negotiated budgets, incremental graph traversal, streaming evidence, bounded queues and checkpointing as appropriate. Provider request limits are adapter constraints. Cancellation or exhaustion MUST preserve completed verified work and identify incomplete effects. Before retrying a potentially side-effecting operation, inspect actual state and reconcile partial effects. Revocation stops affected operations; it does not authorize rollback. Parallel preparation is permissible only for independent authorized files with isolated workspaces and deterministic integration; explicit sequential user instructions prevail.

## 12. Integration contracts and reporting

Consume effective instructions from `instruction_resolution.md`, pinned inspection evidence from `repository_inspection.md`, scope decisions from `task_authorization.md`, workflow state from `execution_workflow.md` and durable records from `context_management.md`. Supply individual file inventory, dependency order, contract readiness, candidate identity, evidence, integration obligations and blockers to those procedures. Supply reviewed cohesive candidates to `../git/batch_management.md` and preserve repository integrity under `../git/repository_integrity.md`. Future evidence and completion reporting documents MUST consume these records rather than invent conflicting statuses. Planned references are not assertions of remote existence.

A completion report MUST identify exact prepared paths, baseline, predecessor dependencies, verification performed and omitted, corrections, integration status, archive identity if applicable, remote state if actually verified, outstanding work and next eligible file. Distinguish prepared, locally verified, integration pending, integrated, submitted and remotely verified as procedural descriptions, not a new global status registry. Report decisions made without explicit guidance, including tie-breakers and proposed ownership changes. Never claim production readiness solely from file count or archive integrity.

## 13. Acceptance criteria

The specification is acceptable only when review establishes that:

1. Constitutional dependency ordering is preserved.
2. Actual dependency evidence determines order.
3. Exact repository and baseline are identified.
4. File inventory distinguishes operation kinds.
5. Existing file identity or absence is verified.
6. Canonical ownership is preserved.
7. Conditional dependencies are represented.
8. Cycles have explicit resolution procedures.
9. All constitutional file contract elements are addressed.
10. Missing design blocks speculative implementation.
11. Documentation-only boundaries are enforced.
12. Safe Rust requirements are preserved.
13. Generated artifacts retain authoritative sources.
14. Individual preparation precedes batching.
15. File-local verification is category appropriate.
16. Evidence binds to exact candidate identity.
17. Integration pending is distinguishable from verified integration.
18. Foundational stability does not conceal defects.
19. Corrections require impact and compatibility assessment.
20. Affected evidence is invalidated and reverified.
21. Unrelated completed files remain unchanged.
22. Requested batch size and provider constraints are distinguished.
23. Archive preparation and submission are separate.
24. Resumption recovers verified artifacts rather than guessing.
25. Cancellation and partial execution preserve completed work.
26. Resource budgets introduce no arbitrary architectural ceilings.
27. Completion reporting discloses blockers and unexecuted checks.
28. No unverified implementation, review or remote effect is claimed.

## 14. Verification scenarios

| Scenario | Expected result |
|---|---|
| Identity precedes dependent model | Graph orders identity first |
| Error type depends on identity | Actual edge overrides generic sequence |
| Independent files share no edges | Stable order or authorized parallel preparation |
| Conditional feature introduces dependency | Active configuration includes edge |
| Circular module contracts | Joint contract and explicit integration gate, or approved cycle correction |
| Missing predecessor outside scope | Block dependent and request scope resolution |
| Planned file absent remotely | Report planned, not implemented |
| Existing file changed concurrently | Reconcile before writing |
| Missing function signature | Design readiness blocked |
| Documentation-only task requests source change | Separate authorization required |
| Unsafe code proposed without exception | Reject implementation candidate |
| Generated parser manually edited | Require generator reconciliation or approved exception |
| File cannot compile before registration | Record integration pending; no fake success |
| Static review passes but tests unexecuted | Report static evidence only |
| Later consumer exposes foundational defect | Controlled correction and affected reverification |
| Unrelated prior document unchanged | Preserve exact bytes |
| Batch exceeds provider limit | Disclose and seek approved alternative |
| Archive entry duplicated | Reject archive candidate |
| Session interrupted after preparation | Recover candidate and resume from verified checkpoint |
| Authorization revoked during batch | Stop affected work and reconcile effects |
| Resource budget exhausted | Structured incomplete outcome, no arbitrary ceiling |
| Submission response lost | Inspect remote state before retry; no duplicate submission |

## 15. Limitations, references and maintenance

This proposed document was prepared from scoped retrieval of root AGENTS.md sections 15–21 and governance authorization sections 36–38 at the stated revision, and inspection of the preceding cumulative archive inventory and document identities. The full remote repository, nested instructions, actual dependency graphs and agent implementations were not exhaustively audited. No executable agent conformance tests, compiler checks or independent review were performed. The proposed graph tie-breaker, procedural records and integration gates require applicable approval. They do not assert that an agent implementation or persistent store already exists.

Foundational references: `../../AGENTS.md`, `../governance/authorization.md`, `../governance/authority.md`, `../governance/conflict_resolution.md`, `../ARCHITECTURE.md`, and the agent and Git documents identified in section 12. Revalidate references, authority and compatibility at integration. Amendments follow applicable governance; no silent weakening of constitutional requirements. Maintain this procedure across future languages, hardware, providers and engineering environments without imposing arbitrary architectural limits.
