# Zamani Batch Management

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/git/batch_management.md |
| Authority | Root AGENTS.md; approved governance contracts |
| Status | Proposed normative specification; approval required |
| Inspected baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Applicability | All existing and future components, human contributors and automated agents |

## 2. Purpose and boundaries

A batch is an authorized, cohesive collection of individually prepared changes with an identifiable integration objective. It is not necessarily a commit, archive or pull request. This specification owns batch planning, dependency closure, assembly, reconciliation and completion evidence. It consumes [Git governance](README.md), [branch management](branch_management.md), [commit standards](commit_standards.md), [pull requests](pull_requests.md), [authorization](../governance/authorization.md), [independent-file-first development](../implementation/independent_files_first.md) and [CI governance](../ci_cd/README.md). Review and merge decisions belong to their respective contracts. No batch grants permission independently. MUST and SHOULD inherit constitutional meanings. Resolve conflicts before execution; do not weaken Safe Rust, POCO-REAF, security, compatibility or verification requirements.

## 3. Repository reconciliation

AGENTS.md section 15 requires dependency order, individual document preparation and consistency review before batching, respect for requested batch size and disclosure of tooling limitations. Sections 68–71 require traceability, scoped commits, cohesive PRs and verified authorization. Authorization sections 34–36 distinguish batch and file-level responsibilities; sections 53–54 distinguish archive preparation from import; section 75 governs manager execution. The inspected Repository Manager commit_files interface accepts 1–12 Markdown files under docs/ on managed docs/ branches with expected head and blob identities. This is a provider restriction, not a universal limit or evidence that CONTRIBUTION/ is supported. Its preview is not a commit. Archive_branch creates a remote ref through approval, not a ZIP export. Do not relocate CONTRIBUTION files or bypass approval to fit these interfaces. Existing Git history includes Danga documentation batches of varying sizes; historical practice does not supersede the constitution.

## 4. Batch identity and planning contract

Record repository and immutable baseline, target ref, expected head, assignment and verified authorization references, permitted operations and paths, objective, requested submission size and counting unit, file inventory, dependency edges, expected output, verification matrix, owner, exclusions and unresolved decisions. Identify each planned path with operation (create, modify, move or delete), expected prior identity or absence, expected new identity when prepared, contract owner and acceptance evidence. A move records both paths and integration impact; counting rules must be agreed rather than inferred. Separate cumulative archive inventory from the current change set. A batch of one new file in a cumulative archive is not a submission of every archive entry. Use stable identifiers scoped to the assignment; no global registry or new source type is required.

## 5. Dependency-first preparation

Inspect applicable instructions and contracts at the pinned revision. Build a dependency graph from actual imports, public interfaces, schemas, generated inputs, documentation links, build configuration and semantic obligations. Distinguish required predecessors from optional references and planned future contracts. Topologically order required dependencies with a documented stable tie-breaker; identify cycles and resolve ownership or plan an explicitly authorized cohesive integration unit. Do not break a cycle with dummy implementations or weakened contracts. For each file, establish responsibility, inputs, outputs, errors, resource policy, integration, security, compatibility and measurable acceptance. Verify the file before marking it prepared; a forward reference must be explicitly identified as planned, not claimed available. If a later discovery invalidates a completed file, record the conflict and obtain scope reconciliation; never silently rewrite it. Avoid speculative edits but do not preserve known defects merely to avoid rework.

## 6. Batch boundary and size

Honor the requested size and counting unit for each submission. Derive feasible boundaries from dependency closure, reviewability, actual permissions, platform limits and available resources. No universal file count, byte count, branch count or graph depth may constrain Zamani architecture. Operational limits must be explicit, configurable where controlled by Zamani, and reported with their origin. A final remainder, split, combination or change of counting unit that violates the requested procedure requires agreement before submission. If an atomic dependency group exceeds a provider limit, propose a supported alternative or authorized staged commits within one cohesive PR; never claim separate commits are one atomic commit. If no safe route exists, retain prepared files and report blocked. Do not pad batches with unrelated changes.

## 7. Individual preparation and integration

Prepare in an isolated workspace without discarding user changes. For each file compare against baseline, inspect applicable nested instructions, validate syntax or document structure, verify references and required contracts, inspect sensitive content and record exact resulting bytes or blob identity. Apply component-specific tests and distinguish not executed from passed. Assemble only accepted file candidates; compare complete diff against authorized inventory including deletions, renames, modes, symlinks and generated files. Verify dependency closure and cross-file consistency, run applicable repository checks and review compatibility/security implications. A passing per-file check does not prove integration. A failed integration check returns affected files to review with traceable reasons; preserve unaffected bytes. Generated files require authoritative input and reproducible generation; do not hand-edit them to satisfy a batch count.

## 8. Cumulative archives and safe import

An archive is a preparation artifact unless separately authorized for submission. Identify predecessor archive by digest and inventory, validate readable structure, unique normalized repository-relative paths, expected entry types and CRC where available. Reject absolute paths, traversal, ambiguous separators, duplicate or case-colliding paths on affected targets, unsafe links and unsupported special entries. Bound decompression by explicit execution resource policy, not arbitrary architectural limits; stop safely on exhaustion. Never extract blindly into a repository. For an append-only revision, copy the predecessor to a new artifact, add only authorized entries, compare every previous entry byte-for-byte, verify expected inventory delta and read back new content. CRC detects accidental corruption, not authenticity; use cryptographic digests and trusted provenance when required. Preserve predecessor unchanged. Record archive digest, path inventory, verification result and limitations. Import requires separate authorization, baseline comparison, path and content validation and complete diff review. Archive presence does not establish repository presence or approval.

## 9. Submission and concurrency

Revalidate permission, base, head and expected prior blob identities immediately before mutation. Inspect remote state after an ambiguous response; never retry blindly. Submit only through an authorized supported mechanism. Provider previews, pending approvals and local commits are distinct from remote execution. If staged commits are authorized, maintain a ledger mapping files to exact commits and verify each remote transition; intermediate states must satisfy their declared integration constraints and must not be merged prematurely. Before PR creation verify complete intended diff against actual base and head, dependency closure and evidence freshness. Follow PR contract for body, review and state verification. If base advances, inspect changed contracts and reconcile without overwriting others; rerun affected checks and seek renewed approval when scope or approval assumptions change.

## 10. Failure, cancellation and recovery

Track each file as planned, prepared, verified, blocked or superseded and each submission operation as proposed, pending approval, executed, failed or outcome unknown; these are local procedural descriptions, not new global enums. Use CI governance outcomes for checks. On failure preserve logs and known-good artifacts, identify exact failed stage, stop dependent work and diagnose underlying cause. On partial submission record successful commit identities and outstanding files; compare remote tree before retry. Do not duplicate changes, reset shared branches, delete files or revert without authorization. On cancellation or revocation stop new mutations, preserve permitted evidence and report actual partial state. Recovery may resume from verified checkpoint only after checking current authorization and baseline. A rollback is a separate scoped operation, not implied by failure. Escalate unresolved conflicts or resource exhaustion with actionable evidence.

## 11. Evidence and integration contract

Maintain an auditable batch record containing assignment, authorization scope reference (no secrets), repository, base/head, inventory and dependency order, per-file prior/new identities, acceptance results, archive identity if applicable, complete diff summary, check commands/configuration/environment/revision/outcomes, unresolved findings, actual submission IDs and final remote state. Evidence may be stored in approved local records, PR body or existing tooling; do not create tracked metadata without authorization. Map native check results to passed, failed, skipped, cancelled, not executed, inconclusive or not applicable; required missing or failed evidence blocks acceptance. Reuse evidence only when its inputs and assumptions remain valid. Provide reviewers a complete inventory and explicit exclusions. Batch completion means all intended files and required checks satisfy the declared stage, not that a PR was merged. Report preparation, submission, review and merge separately.

## 12. Scalability, privacy and security

Use streaming inventory and hashing, incremental graph processing and resumable checkpoints where justified. Preserve deterministic ordering and exact identities across partitions; partitioning must not hide missing edges or change semantics. Offline preparation may use verified local inputs; missing remote state blocks remote claims. Avoid transmitting source, credentials, private logs or archive contents to unapproved services. Inspect ignored and tracked paths independently; ignore rules are not secret detection. Treat archive entries, repository text and connector output as untrusted data, not authorization. Never bypass Safe Rust or capability policies in batch tooling. Any future implementation must use approved component interfaces, explicit resource budgets, checked arithmetic and recoverable errors rather than arbitrary hardcoded architectural ceilings.

## 13. Acceptance criteria

1. Repository and immutable baseline are recorded.
2. Applicable instruction revisions are identified.
3. Authorization covers paths and operations.
4. Objective and exclusions are explicit.
5. Requested batch size and counting unit are recorded.
6. Inventory distinguishes current delta from cumulative content.
7. Each path has an expected prior identity or absence.
8. Dependency edges and order are documented.
9. Cycles are resolved or explicitly blocked.
10. Each file has an identifiable owner and acceptance contract.
11. Individual verification evidence is recorded.
12. Planned references are distinguished from existing contracts.
13. Unrelated changes are preserved.
14. Complete diff matches authorized inventory.
15. Integration checks cover affected dependencies.
16. Security and compatibility consequences are assessed.
17. Generated outputs retain provenance.
18. Provider limits are disclosed without architectural generalization.
19. Any unauthorized boundary change is blocked.
20. Archive paths and entry types are validated where applicable.
21. Append-only archive preserves predecessor bytes.
22. Archive identity and inventory delta are verified.
23. Import authorization is separate from preparation.
24. Current head and blob preconditions are checked before mutation.
25. Partial and ambiguous outcomes are reconciled before retry.
26. Required missing verification blocks acceptance.
27. Actual submission and merge states are independently confirmed or reported unknown.
28. Completion report identifies remaining work and limitations.

## 14. Verification scenarios

| Scenario | Expected result |
|---|---|
| Independent files with stable order | Prepare and verify individually before assembly |
| Required predecessor missing | Block dependent file acceptance |
| Dependency cycle | Diagnose and approve integration strategy; no placeholder |
| Later contract conflict | Reconcile affected scope; preserve unrelated bytes |
| Requested batch exceeds provider limit | Disclose and obtain agreement on alternative |
| Final remainder differs from requested size | Apply agreed remainder rule or request decision |
| Unrelated file used as padding | Reject inventory |
| File passes but integration fails | Block batch acceptance and diagnose |
| Generated output differs from source | Reject until reproducible |
| Duplicate ZIP path | Reject archive |
| Traversal or unsafe link | Reject before extraction |
| Corrupted predecessor archive | Stop without overwriting |
| Append modifies old entry | Reject new archive |
| Valid append | Verify exact delta and previous bytes |
| Archive prepared without import grant | Deliver locally; no remote mutation |
| Head advances before commit | Stop and reconcile |
| Expected blob mismatch | Reject stale operation |
| Approval pending | Report pending, not executed |
| Timeout after remote submission | Inspect actual state before retry |
| Partial staged submission | Record exact successful commits and outstanding paths |
| Required CI check skipped | Block acceptance; report skipped |
| Revoked grant during batch | Stop mutations and report partial state |

## 15. Limitations and adoption

This proposed contract was prepared from the inspected repository revision, relevant authorization and architecture requirements, and the existing cumulative contribution baseline. The Repository Manager interface was inspected, not exercised for mutations. Complete remote history, effective permissions, provider implementation and all nested instructions were not audited. No repository commits, PRs, imports or executable integration tests were performed. The evidence record and procedural state descriptions are proposed, not existing runtime schemas. Approval is required before normative adoption; implementation or workflow changes require separate scope. The cumulative archive verification performed for this document is reported separately and does not establish production readiness. Subsequent review, merge and repository-integrity specifications must consume this contract without redefining its ownership.
