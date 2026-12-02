# Zamani — Acceptance Criteria

## 1. Document identification

| Property | Value |
|---|---|
| Document | Acceptance Criteria |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/design/acceptance_criteria.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/design/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Establish objective, traceable gates for design and implementation acceptance.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve owner instructions, root and nested AGENTS.md, approved decisions, component specifications, file contracts and compatibility obligations in their established hierarchy. Follow governance conflict resolution. This specification does not authorize implementation or repository changes.

---

## 5. Requirement mapping

Assign stable requirement identifiers within the owning specification. For each record applicability, observable expected behavior, verification method, evidence location and responsible reviewer.

---

## 6. Design gate

Require complete scope, boundaries, inventory, dependencies, signatures, invariants, failure behavior, resource policy, compatibility and tests. Unresolved architectural decisions block affected implementation.

---

## 7. Implementation gate

Verify normal, boundary and failure paths, integration, cancellation and resource exhaustion where applicable. Check Safe Rust policy, explicit errors and absence of fabricated success. Performance claims require workload and measurement evidence.

---

## 8. Result states

Use pass, fail, blocked, not run and justified not applicable. Missing evidence is not a pass. Distinguish partial verification from full acceptance; record environment, revision and commands.

---

## 9. Exceptions

Only authorized exceptions may change a requirement; record scope, rationale, risk, expiry or review condition and compensating controls. Do not weaken tests or thresholds simply to obtain a passing result.

## 10. Integration and evidence

Record the pinned repository revision, applicable instructions, affected contracts, review decisions and verification results. Preserve POCO-REAF, Safe Rust and configurable or negotiated resource budgets. Report unavailable evidence explicitly.

## 11. Prohibited practices

- Inventing repository state or claiming unexecuted verification.
- Introducing arbitrary architectural ceilings or unauthorized source changes.
- Treating planned capabilities as implemented or bypassing approved boundaries.

## 12. Acceptance and maintenance

The responsible reviewer MUST confirm every applicable requirement above against the relevant contract and evidence. Record failures and blockers before dependent work. Maintain this specification through authorized amendments and assess affected consumers whenever it changes.

---

## 13. Acceptance authority and baseline

Acceptance MUST apply to a named deliverable and immutable evidence baseline. Before evaluation, identify the repository commit, working-tree changes, governing instructions, approved architectural decisions, specification revisions, target capabilities and authorized scope. Record discrepancies between the proposed design and observed repository state. A reviewer MUST NOT resolve such discrepancies by silently selecting the easier requirement.

A contributor may produce evidence and recommend acceptance; approval remains with the authority designated by governance. A passing automated check does not grant authority to merge, publish or deploy. An approved design does not authorize unrelated implementation.

| Gate | Subject | Required outcome |
|---|---|---|
| Design | Specification | No unresolved decisions affecting the authorized implementation |
| File | Source and file contract | All applicable behaviors demonstrated |
| Integration | Producer-consumer boundary | Compatible contracts and verified interaction |
| Component | Complete scoped capability | End-to-end behavior and failure containment |
| Release | Identified artifact and environment | Authorized release evidence and operational readiness |

Each gate MUST identify its prerequisites. Passing one gate MUST NOT be represented as passing another. A documentation-only assignment may satisfy a design review gate without executing source tests; it MUST NOT claim implementation acceptance.

## 14. Requirement and criterion construction

Every mandatory requirement MUST map to one or more observable criteria. A criterion MUST contain a stable identifier, source requirement, subject, applicability predicate, initial state, input or workload, execution method, expected observation, comparison rule, evidence destination and responsible reviewer. Identify any required independence of the reviewer. Where a requirement is qualitative, define observable review questions and the evidence needed to answer them.

A criterion MUST distinguish the specified behavior from the chosen implementation. Tests SHOULD assert public semantics rather than incidental internal layout unless layout is itself an approved compatibility contract. Expected outcomes MUST be established independently of the implementation under test; deriving the expected value from the same potentially defective algorithm is insufficient.

| Weak criterion | Required replacement |
|---|---|
| Supports large programs | Declared workload, resource policy, successful processing or typed exhaustion, and accounting evidence |
| Secure | Named threat, trust boundary, prohibited effect and test or review demonstrating containment |
| Deterministic | Defined input equivalence, seed and environment, comparison method and permitted variation |
| Compatible | Named consumer, version pair, feature/target profile and preserved contract |
| Correct quantum algorithm | Mathematical specification, assumptions, independent reference or proof and declared numerical tolerance |

Thresholds MUST originate in approved semantic, physical, protocol, safety or operational requirements. An illustrative workload size is not a universal architectural maximum. If a threshold cannot be justified, mark the criterion blocked and obtain an approved decision rather than inventing a number.

## 15. Design readiness evaluation

For every proposed file, verify the exact path, owning component, responsibility and non-responsibilities. Confirm all required types, signatures, visibility, allowed imports, dependency edges, state transitions, preconditions, postconditions, errors, invariants, resource policies, concurrency, cancellation, security, serialization, compatibility, integration and tests. Mark genuinely irrelevant fields with a reason. An empty field is not evidence of non-applicability.

Review the complete planned inventory against the dependency graph. Every internal dependency MUST resolve to an existing verified contract or a planned contract in the authorized scope. Identify external dependencies and version constraints. Cycles MUST be resolved or explicitly justified under an approved architecture. Independent foundational files MUST be ready before their consumers; mutually dependent design decisions MUST be settled before coding.

A design gate fails if a developer must invent an observable API, choose an undocumented failure policy, introduce a competing canonical identity, decide an unresolved security boundary, or guess an integration protocol. Implementation choices that do not alter the contract MAY remain discretionary if the permitted alternatives and invariants are explicit.

## 16. Behavioral and failure acceptance

For each operation, evaluate valid input, boundary input, invalid input, unavailable capability, denied authorization, exhausted budget and cancellation wherever applicable. Verify the exact observable result category, permitted side effects and final state. Failure MUST NOT masquerade as success, leave an unauthorized committed artifact or corrupt previously valid state.

For stateful operations, enumerate legal transitions and forbidden transitions. Verify recovery after interruption at every materially distinct commit boundary. Where retry is supported, define whether it is idempotent, requires a token, or is prohibited after an ambiguous external effect. A timeout MUST NOT be assumed to prove that a remote operation did not execute.

For parsers and importers, verify malformed input, unsupported required extensions, truncation, invalid references and resource exhaustion. Diagnostics MUST retain appropriate source context without exposing secrets. For transformations, verify preservation of declared semantics and explicitly authorized approximation behavior. Unsupported operations MUST produce an explicit unsupported outcome.

## 17. Resource and scalability acceptance

Evaluate resource use under a declared invocation policy, including memory, work, storage, concurrency, external calls and domain-specific resources. Verify accounting at allocation, transfer, release and cancellation boundaries. Where reservation is required, demonstrate that work does not begin without the reservation and that unused capacity is released.

Test small budgets, exact-boundary budgets, exhausted budgets and arithmetic overflow. Exercise larger workloads where practical and record the actual environment. An absent configured limit MUST NOT be interpreted as permission to ignore physical availability, checked arithmetic or security policy. Representational bounds MUST be distinguished from operational budgets and architectural restrictions.

A resource-limited result MUST identify the exhausted resource and distinguish partial evidence from complete success. A test that cannot run due to infrastructure capacity is blocked or not run, not proof that the implementation supports arbitrary scale. Performance evidence MUST report workload, build profile, toolchain, hardware, measurement method and uncertainty where relevant.

## 18. Semantic and mathematical acceptance

The owning specification MUST define the relevant equivalence relation. Classical exact arithmetic, floating-point approximation, quantum distributions, analog evolution and hardware timing may require different comparison rules. A single universal numerical tolerance MUST NOT be imposed across domains.

For exact transformations, demonstrate equivalence using an appropriate proof, exhaustive bounded case analysis, independent reference implementation or justified combination of methods. Bounded tests MUST NOT be described as an unbounded proof. For approximate transformations, specify the error metric, budget, composition rule and conditions under which the result is rejected. For stochastic behavior, specify sampling design, seed handling where applicable, statistical method and decision rule before observing the result.

For quantum operations, distinguish logical semantics from physical execution, noise characterization and measurement uncertainty. A simulator result does not establish physical hardware fidelity. A successful hardware job does not establish semantic correctness without the required verification evidence.

## 19. Safety, security and sovereignty acceptance

Check first-party Safe Rust requirements against actual code and applicable crate attributes. Review any owner-approved exception against its exact scope and safety contract. Safe Rust does not establish authorization, cryptographic correctness or resistance to denial of service.

Verify that untrusted inputs cannot bypass validation, capability checks or resource policy. Test unauthorized effects, path traversal, malformed serialized data, secret redaction and trust failures where relevant. Verify offline behavior where promised, including absence of hidden mandatory network access. An unavailable provider MUST NOT trigger an unauthorized fallback.

Review dependency and supply-chain evidence at the pinned revision. Record unavailable scans and unresolved findings. Do not weaken policy, disable checks or exclude failing paths merely to obtain a passing report.

## 20. Integration and compatibility acceptance

For every affected producer-consumer boundary, identify both contract revisions, canonical types, ownership, lifecycle, error mapping and resource responsibility. Verify actual consumer usage, not only a producer's isolated tests. Check feature and target predicates and distinguish supported configurations from untested configurations.

Verify old and new serialized formats according to the approved compatibility policy. Test unknown optional extensions, unsupported required extensions, migration failure and preservation of existing data. A format version increment alone is not evidence of compatibility. Public aliases MUST resolve to the canonical type rather than a competing representation.

Where a change affects downstream consumers, record the affected inventory and evidence for each relevant compatibility class. If a required consumer is unavailable, record the blocked gate. Do not infer compatibility from successful compilation of the producer alone.

## 21. Evidence execution and provenance

Before running a command, verify that its target, package, feature and working directory actually exist. Typical Rust checks may include cargo metadata, cargo fmt --check, cargo check, cargo test, cargo clippy and cargo doc; the exact commands MUST be selected from actual manifests and applicable repository policy. Do not assume a planned crate is already registered.

Record command arguments, working directory, revision, toolchain, target, feature set, relevant configuration, exit status and evidence location. Capture the distinction between test discovery and test execution. A command returning success with zero relevant tests does not satisfy a behavioral criterion. Record skipped and ignored tests with reasons. Evidence MUST be reproducible to the extent permitted by the declared environment and MUST exclude credentials and unnecessary personal data.

## 22. Acceptance result aggregation

Use the result vocabulary in section 8 consistently. A mandatory criterion that fails prevents acceptance. A blocked or not-run mandatory criterion prevents an unconditional pass. A justified not-applicable result requires an applicability explanation and reviewer agreement. A criterion may be superseded only through an authorized requirement change, with traceability retained.

The aggregate result MUST be computed from applicable criteria rather than an average score. A high test coverage percentage cannot compensate for a failed safety invariant. Report the exact accepted scope and excluded configurations. Conditional acceptance, if permitted by governance, MUST identify the condition, residual risk, authorized reviewer and prohibited downstream actions until closure.

## 23. Illustrative acceptance register

The following human-review record is illustrative, not a new repository serialization schema. Adapt identifiers to the owning specification and do not invent evidence.

| Field | Example |
|---|---|
| Criterion | ID-VALID-01 |
| Requirement | Node identity excludes zero |
| Subject | src/frontend/ast/node/node_id.rs |
| Input | Zero and representative nonzero values |
| Expected | Zero rejected; nonzero identity round-trips |
| Method | Constructor and accessor tests |
| Evidence | Actual test output at pinned revision |
| Result | Not run until executed |

The example is grounded in the previously inspected NodeId private NonZeroU64 representation and fallible constructor. It does not assert that tests were executed or that the complete allocator contract has passed. Additional criteria are required for allocation exhaustion, deterministic allocation, ranges and checkpoint behavior according to the actual approved contract.

## 24. Rejection, correction and re-verification

Reject an acceptance submission when it contains fabricated evidence, missing mandatory criteria, undocumented limits, contradictory ownership, unauthorized changes, weakened tests or unsupported success claims. Record the precise failed requirement and affected scope. Correct the underlying defect or obtain an authorized specification amendment; do not modify expected results merely to match incorrect behavior.

After correction, rerun affected criteria and regression checks selected through dependency impact analysis. Preserve prior evidence and mark it superseded where appropriate. A changed baseline MUST NOT inherit acceptance automatically. Record unresolved blockers and stop dependent work where the failed prerequisite is mandatory.

## 25. Final acceptance declaration

The reviewer MUST confirm that the evaluated baseline is identified, requirements are traceable, applicable criteria are objective, evidence is genuine, mandatory failures and blockers are resolved, exceptions are authorized, and the reported acceptance scope matches the demonstrated capability. Verify Safe Rust, POCO-REAF, canonical ownership and resource-aware scalability within that scope. Record the decision and authority separately from the evidence producer.

No document, file, component or release SHALL be declared production-ready solely because its design is comprehensive, its archive is intact, its compilation succeeds or its tests pass in one configuration. Acceptance is a bounded, evidence-supported decision under the governing repository constitution.
