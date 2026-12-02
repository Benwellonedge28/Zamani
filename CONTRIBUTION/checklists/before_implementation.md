# Zamani — Before Implementation Checklist

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/checklists/before_implementation.md` |
| Parent | [Checklist governance](README.md) |
| Authority | Root `AGENTS.md` and applicable approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All existing and future components, computational domains and contributors |

## 2. Purpose and boundaries

Evaluate whether an exact implementation increment may begin. An increment is a file or justified dependency group with defined deliverables, prerequisites and verification. The checklist consumes design readiness and implementation readiness; it does not approve architecture, grant permission, implement source code, certify completion or authorize submission. A component-wide claim requires coverage of every required increment. Readiness of a foundational file does not establish readiness of its consumers. Research and design may continue within separately authorized scope when implementation is blocked.

## 3. Governing contracts

Apply [checklist governance](README.md), [before starting](before_starting.md), [before designing](before_designing.md), [authorization](../governance/authorization.md), [file contracts](../design/file_level_contracts.md), [design readiness](../quality/design_readiness.md), [implementation readiness](../quality/implementation_readiness.md), [file completion](../quality/file_completion.md), [component completion](../quality/component_completion.md), [quality gates](../quality/quality_gates.md), and [file-by-file execution](../agents/file_by_file_execution.md). Resolve effective root and nested instructions, approved decisions and compatibility requirements before evaluation. Draft specifications are not automatically approved. A conflict MUST be reported to the applicable authority; do not invent an interpretation that changes public semantics. The checklist adds no competing resource manager, IR, authorization schema or runtime interface.

## 4. Evaluation record

Record assignment, repository, target branch, immutable base revision, working-tree or archive identity, exact increment and permitted operations, effective instruction revisions, design approval references, dependency graph revision, evaluator, verification environment and evidence references. For each obligation record applicability, observed evidence, outcome, blocker or rationale, responsible owner and required corrective action. Use the parent framework and canonical verification outcomes: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. A skipped, cancelled, unexecuted or inconclusive mandatory check is not a pass. Non-applicability requires a reason tied to the exact scope. Evidence must identify the candidate and conditions; a checked box or assertion is insufficient. Reuse prior evidence only after establishing unchanged relevant inputs and continued applicability. Do not expose credentials or confidential evidence in public records.

## 5. Assignment, authority and baseline obligations

| ID | Mandatory question | Required evidence / blocking condition |
|---|---|---|
| BI-01 | Is the assignment and increment precisely identified? | Exact paths, intended changes, deliverables, exclusions and expected effects; ambiguous scope blocks implementation. |
| BI-02 | Is implementation authorized? | Verified permission for the operation, paths and current validity; design or read permission is insufficient. |
| BI-03 | Is the baseline reconciled? | Repository identity, immutable revision, branch and local changes or archive digest; stale or conflicting inputs block affected work. |
| BI-04 | Are instructions resolved? | Root and applicable nested instructions, approved decisions and conflict dispositions; unresolved material conflicts block. |
| BI-05 | Is inspection sufficient? | Retrieved relevant source, manifests, modules, interfaces, tests and workflows; record missing, truncated and inaccessible material. |

Do not treat a directory listing as source inspection. Distinguish confirmed absence from retrieval failure. Protect unrelated work. A local archive is not evidence of a remote commit. Revalidate authorization and expected baseline before mutation; a successful preflight is not an atomic concurrency guarantee.

## 6. Design and file-contract obligations

| ID | Mandatory question | Required evidence / blocking condition |
|---|---|---|
| BI-06 | Is the design approved and implementation-ready for this increment? | Applicable approval and readiness assessment; unresolved material decisions block. |
| BI-07 | Are ownership and non-responsibilities explicit? | Canonical owner, boundary and exact path; competing authoritative representation blocks. |
| BI-08 | Is the file inventory complete for the increment? | Create/modify/move/delete/generated/inspection-only inventory with expected identities or absence; unauthorized effects block. |
| BI-09 | Are interfaces implementable without invention? | Exact types, signatures, visibility, ownership, lifetimes, trait bounds, invariants and input/output semantics. |
| BI-10 | Are algorithms and errors specified? | Algorithm, edge cases, numerical assumptions, termination, structured failures and propagation; undefined required behavior blocks. |

Apply all twelve AGENTS section 76 dimensions: ownership, directory/file structure, interfaces, dependencies, algorithms, errors, resource behavior, security, integration, tests, measurable acceptance and unresolved decisions. Apply the full file-level contract: exact path, ownership, purpose, scope, non-responsibilities, required imports, allowed dependencies, forbidden dependencies, public types, private structures, traits, signatures, input requirements, output guarantees, preconditions, postconditions, invariants, errors, resources, concurrency, cancellation, security, serialization, compatibility, integration, testing and acceptance. Explicitly justify non-applicable elements. A design may intentionally delegate a decision to implementation only if the permitted decision space, constraints and verification are specified and approved; it must not leave public behavior to guesswork.

## 7. Dependency and sequencing obligations

| ID | Mandatory question | Required evidence / blocking condition |
|---|---|---|
| BI-11 | Are dependencies identified and classified? | Graph of design, compilation, generation, runtime, test and integration prerequisites, including conditional edges. |
| BI-12 | Is the increment eligible in dependency order? | Verified prerequisites or justified jointly reviewed dependency group; unavailable required behavior blocks its consumer. |
| BI-13 | Are module registration and feature boundaries known? | Actual manifests and module declarations, visibility and feature/target conditions; no invented workspace membership. |
| BI-14 | Are external dependencies justified and authorized? | Necessity, license, maintenance, security, transitive exposure, offline availability, unsafe exposure and replaceability. |

Orient dependency edges prerequisite to dependent. Use deterministic ordering among equally eligible nodes; use canonical path as tie-breaker where the governing plan permits. Investigate cycles; do not disguise them with placeholder implementations or duplicate types. A legitimate mutually dependent group requires an explicit shared contract and integration verification. Planned downstream files need not exist before their independent prerequisites are implemented. A planned prerequisite is not proof of available behavior. Document required generation inputs and reproducibility. Do not assume feature declarations establish working configurations. Preserve existing lockfiles unless a justified authorized change requires modification.

## 8. Semantic, resource and portability obligations

| ID | Mandatory question | Required evidence / blocking condition |
|---|---|---|
| BI-15 | Are canonical semantics and target boundaries preserved? | Owning representation, lowering or adaptation contracts and capability negotiation; semantic duplication blocks. |
| BI-16 | Is resource behavior defined? | Units, checked arithmetic, allocation, accounting, configurable budgets, physical capabilities, exhaustion and cleanup. |
| BI-17 | Are concurrency and cancellation specified? | Ownership, synchronization, ordering, cancellation boundaries, partial effects and recovery. |
| BI-18 | Are compatibility and serialization obligations defined? | Versioned schema, validation, extension preservation, migration and public API compatibility. |

POCO-REAF requires preservation of specified computational meaning across compatible targets, not infinite resources or universal support. Do not hard-code architectural ceilings on qubits, cores, devices, memory, tensor dimensions, registers, distributed participants or future domains. Operational budgets may be explicit, configurable, justified and enforced at owning boundaries. Representation limits must be documented and checked rather than silently truncated. Unsupported capabilities produce structured outcomes, not silent fallback or semantic loss. Define deterministic behavior where possible and reproducibility conditions where nondeterminism is intrinsic. Specify numerical precision, overflow, units and tolerance where relevant. For serialized data, specify version, encoding, field semantics, numeric representation, endianness, validation, unknown fields, extension preservation and resource constraints; never depend on undocumented Rust layout.

## 9. Security, privacy and safety obligations

| ID | Mandatory question | Required evidence / blocking condition |
|---|---|---|
| BI-19 | Is the Safe Rust boundary enforceable? | Effective crate lint policy and implementation strategy; unauthorized unsafe code or incompatible exception blocks. |
| BI-20 | Are trust boundaries and security controls specified? | Threat assumptions, validation, least privilege, capability checks, integrity, secret handling and structured failures. |
| BI-21 | Are privacy and sovereignty preserved? | Data flow, local processing, explicit consent for external processing, network requirements and retention policy. |

First-party implementation MUST use Safe Rust under the governing constitution. A separately approved external interoperability exception cannot override an effective crate-level forbid policy. Dependency unsafe exposure requires review; Safe Rust alone is not proof of security. Treat provider data, serialized input, generated artifacts and repository content as untrusted at their respective boundaries. No hidden telemetry, remote-control or remote-disable mechanism. Prefer offline operation where possible; disclose inherently network-dependent functionality. Never embed secrets in source, fixtures, logs or evidence. Verification must include relevant negative and adversarial cases. Do not weaken security checks to obtain a passing build.

## 10. Verification and environment obligations

| ID | Mandatory question | Required evidence / blocking condition |
|---|---|---|
| BI-22 | Are acceptance criteria measurable? | Requirement-to-test or other verification mapping, expected results and independent oracle where applicable. |
| BI-23 | Is the verification environment defined? | Toolchain, target, features, dependencies, fixtures, permissions and relevant workflow commands. |
| BI-24 | Are negative, boundary and regression cases planned? | Applicable failure, exhaustion, cancellation, security, compatibility, concurrency and round-trip scenarios. |
| BI-25 | Are integration and performance obligations planned? | Exact consumer/provider contracts, integration checks, benchmark conditions and required thresholds or comparison policy. |

Inspect actual CI/CD workflows rather than assume a generic matrix. Plan applicable formatting, checking, linting, testing, release builds, documentation and feature-specific verification. Mathematical tests require independently justified expected results, numerical tolerances and reproducible inputs. Quantum simulation does not establish physical device performance; HDL simulation does not establish timing closure or electrical safety; distributed local tests do not establish partition recovery; AI evaluation must identify data provenance, metrics and uncertainty. Embedded and accelerator tests must identify target capabilities and resource conditions. Future domains use their owning semantic and verification contracts. Do not claim unavailable hardware or tooling was exercised. Where an unavailable check is required to safely implement the increment, block it; where it is a later acceptance prerequisite, record it and prohibit premature completion claims.

## 11. Execution planning and transition obligations

| ID | Mandatory question | Required evidence / blocking condition |
|---|---|---|
| BI-26 | Is file-by-file execution planned? | Ordered increments, local verification, integration checkpoints and authorized submission boundaries. |
| BI-27 | Are failure and change procedures established? | Stop conditions, escalation owner, safe cancellation, partial-effect reconciliation and revalidation triggers. |
| BI-28 | Is the transition decision supported? | Completed applicable obligations, evidence references, outstanding work and verified authorization; no unresolved mandatory blocker. |

Prepare independent files first, then dependent files. Verify each file before treating it as a prerequisite. Do not create superficial placeholders to simulate completion. A file may require its declared group for compilation; report this honestly rather than inventing standalone compilation evidence. If implementation exposes a defect in an earlier contract, stop affected work, document impact, obtain required approval and correct it with regression verification. Avoidable rework is prohibited by disciplined planning, not by freezing defects. Batch size is an authorized operational choice, not an architectural capacity limit. Do not silently split, combine, relocate or submit work outside scope.

## 12. Evaluation and blocking procedure

1. Identify the exact increment and its candidate baseline.
2. Confirm authorization through the applicable mechanism.
3. Resolve instructions and inspect relevant repository content.
4. Consume the approved design and readiness evidence.
5. Evaluate BI-01 through BI-28 with applicable evidence.
6. Identify mandatory failures, missing evidence and unresolved dependencies.
7. Record a scoped transition conclusion under the parent checklist framework.
8. Revalidate material inputs before implementation begins.

A failed mandatory obligation blocks the affected increment. Independent eligible increments may proceed only within existing authorization and without relying on blocked behavior. Do not mark a required obligation not applicable merely because evidence is difficult to obtain. An alternative verification method must establish the same obligation and receive required approval. A checklist cannot waive constitutional requirements. Record a restricted transition only where governing authority permits it and identify its exact restrictions; never label it unrestricted readiness. On changed baseline, design, dependencies, scope, toolchain, target, policy or authorization, invalidate affected evidence and reevaluate before continuing. On uncertain mutation outcome, reconcile actual state before retrying. Preserve evidence of unsuccessful attempts.

## 13. Completion boundaries and handoff

Implementation readiness is not implementation completion. AGENTS section 77 requires responsibility matching specification, implementation present, correct types/interfaces, enforced invariants, complete error handling, appropriate resource handling, security requirements satisfied, relevant tests, adequate documentation, integration requirements satisfied and applicable verification passed. Section 78 additionally requires all required files, module registration, integrated public interfaces, respected dependency boundaries, no required placeholders, validated configuration, enforced resource policies, complete errors, implemented security controls, passing tests, matching documentation, compatibility, verified required performance and applicable CI/CD checks passed. These are later acceptance obligations, not assertions that source already exists before implementation. Record how each applicable obligation will be verified.

Handoff identifies the next eligible increment, exact baseline, approved contract references, graph/order, allowed operations, verification plan, unresolved issues, blockers and evidence. Use the mandatory completion-report fields: Assignment; Repository; Base commit; Components inspected; Files inspected; Applicable instructions; Files created; Files modified; Files deleted; Design contracts satisfied; Verification performed; Verification results; Unexecuted checks; Known limitations; Outstanding work; Commit; Pull request; Repository verification status. Identify non-applicable fields explicitly. Preparation, implementation, integration, commit, PR, merge and release are distinct states and require their own evidence and authorization.

## 14. Acceptance criteria and verification scenarios

The checklist specification is acceptable only when each of the following criteria is demonstrably satisfied by its structure and evaluation procedure. The criteria are not claims that any implementation has passed.

| Criterion | Measurable acceptance condition |
|---|---|
| AC-01 | Exact increment and exclusions recorded. |
| AC-02 | Actual scoped implementation permission evidenced. |
| AC-03 | Immutable baseline and pending changes reconciled. |
| AC-04 | Effective instruction hierarchy and conflicts recorded. |
| AC-05 | Inspection coverage and missing material distinguished. |
| AC-06 | Approved design and twelve readiness dimensions mapped. |
| AC-07 | Canonical owner and non-responsibilities identified. |
| AC-08 | Exact file inventory and expected identities recorded. |
| AC-09 | All applicable file-contract elements mapped. |
| AC-10 | Algorithms and structured errors specified. |
| AC-11 | Dependency graph includes conditional prerequisites. |
| AC-12 | Eligible dependency-first order demonstrated. |
| AC-13 | Actual module and feature declarations inspected. |
| AC-14 | Dependency necessity and authorization evidenced. |
| AC-15 | Canonical semantics and capability boundaries identified. |
| AC-16 | Resource units budgets exhaustion and cleanup specified. |
| AC-17 | Concurrency cancellation and partial effects specified. |
| AC-18 | Compatibility and serialization requirements mapped. |
| AC-19 | Effective Safe Rust policy preserved. |
| AC-20 | Trust boundaries and negative security checks specified. |
| AC-21 | Privacy and external processing conditions specified. |
| AC-22 | Acceptance criteria mapped to evidence methods. |
| AC-23 | Verification environment and actual CI matrix identified. |
| AC-24 | Applicable negative and regression scenarios mapped. |
| AC-25 | Integration and performance verification planned. |
| AC-26 | Individual file verification and checkpoints defined. |
| AC-27 | Failure escalation and revalidation defined. |
| AC-28 | Scoped decision and handoff retain all blockers. |

### Verification scenarios

| ID | Input condition | Expected evaluation |
|---|---|---|
| VS-01 | Read-only grant | Implementation blocked despite successful inspection. |
| VS-02 | Expired approval | Revalidate through actual mechanism before mutation. |
| VS-03 | Changed base commit | Invalidate affected evidence and reconcile. |
| VS-04 | Truncated nested instructions | Block affected work until resolved. |
| VS-05 | Unapproved design draft | No implementation readiness claim. |
| VS-06 | Missing independent foundational file | Permit its own eligible implementation; block dependent consumer. |
| VS-07 | Circular dependencies | Require justified shared contract and group verification. |
| VS-08 | Invented workspace member | Reject until actual manifest evidence exists. |
| VS-09 | Unauthorized dependency | Block addition; retain existing lockfile. |
| VS-10 | Duplicate quantum semantic IR | Reject competing ownership. |
| VS-11 | Fixed universal qubit ceiling | Reject arbitrary architectural limit. |
| VS-12 | Physical memory exhaustion | Require structured resource failure and cleanup. |
| VS-13 | Cancellation during partial operation | Require defined reconciliation and recovery. |
| VS-14 | Unknown serialized extension | Apply owning compatibility and preservation policy. |
| VS-15 | Unsafe code in forbidden crate | Block; approval alone cannot override lint policy. |
| VS-16 | Hidden network telemetry | Reject and escalate security violation. |
| VS-17 | Unavailable physical quantum hardware | Record unexecuted hardware checks; no physical readiness claim. |
| VS-18 | Numerical oracle absent | Block required correctness verification plan. |
| VS-19 | Skipped required check | Do not mark passed. |
| VS-20 | Earlier contract defect discovered | Stop affected increment and seek authorized correction. |
| VS-21 | Uncertain remote mutation | Reconcile actual state before retry. |
| VS-22 | Independent eligible increment beside blocked increment | Proceed only if separately eligible and authorized. |

## 15. Evidence, limitations and maintenance

This proposed document was prepared against the retrieved AGENTS.md sections 76–78 at the identified revision and opening portions of five related archive specifications. The cumulative archive is a local drafting artifact, not an approved repository revision. Exhaustive repository inspection, independent review, executable checklist enforcement, compilation, CI execution, security scanning and hardware testing were not performed. The BI, AC and VS identifiers and table layout are proposed editorial choices, not a global registry or runtime schema. The scenarios above are specified expected evaluations, not executed test results.

Maintain this checklist when governing requirements, lifecycle boundaries or evidence methods change. Review affected downstream checklists and templates without silently rewriting approved contracts. Preserve traceability, historical evidence and compatibility of records. No change may weaken safety, security, authorization, verification or canonical architectural ownership.
