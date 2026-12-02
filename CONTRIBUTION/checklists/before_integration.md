# Zamani — Before Integration Checklist

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/checklists/before_integration.md` |
| Parent | [Checklist governance](README.md) |
| Authority | Root `AGENTS.md` and applicable approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All present and future computational domains, components and contributors |

## 2. Purpose and boundaries

This checklist evaluates whether an identified set of implementation candidates may enter a bounded integration activity. It does not grant permission, define new semantic authorities, replace integration tests, certify component completion or authorize a commit. Integration includes module registration, linking, cross-crate composition, serialization boundaries, process communication, provider adapters, physical devices and distributed participants where applicable. An integration candidate can have outstanding integration-dependent file obligations; these MUST remain explicitly pending until demonstrated. Requiring those obligations to pass before the activity that establishes them would create a circular gate. All independently verifiable prerequisites MUST nevertheless be satisfied. No pending obligation may be represented as completed.

## 3. Governing contracts

Consume [before implementation](before_implementation.md), [integration contracts](../design/integration_contracts.md), [integration testing](../testing/integration_testing.md), [file completion](../quality/file_completion.md), [component completion](../quality/component_completion.md), [quality gates](../quality/quality_gates.md), [authorization](../governance/authorization.md), [evidence requirements](../agents/evidence_requirements.md) and [integration contract template](../templates/integration_contract.md). Resolve effective root and nested instructions and approved decisions. The constitution's sections 77–79 govern completion distinctions. Producers own guarantees; consumers own correct interpretation; canonical subsystem owners resolve semantic disagreements. Neither a test harness nor an adapter may become a competing semantic authority. The checklist does not introduce a new runtime schema or global identifier registry.

## 4. Evaluation record

Record assignment, repository, branch, immutable base revision, candidate tree or archive digest, exact files and component versions, effective instructions, approved contracts, dependency graph, integration environment, evaluator, authorization reference and evidence references. For each item record applicability, rationale, expected observation, actual observation, evidence identity, outcome, outstanding action and responsible party. Use the common governance outcome vocabulary: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. A required item without sufficient evidence blocks the applicable transition. An inapplicable item requires a contract-based explanation, not convenience. Distinguish evidence of prerequisite satisfaction from evidence to be collected during integration. The latter is a plan, not a passing result.

## 5. Candidate identity and scope

| ID | Required observation | Evidence |
|---|---|---|
| INT-01 | Assignment and integration operations are authorized for exact affected paths and environments. | Verified grant, permitted effects and validity |
| INT-02 | Baseline and every candidate are identified immutably; unrelated changes are preserved. | Commit/tree or archive identity, inventory and diff |
| INT-03 | Effective instructions and approved interface contracts are resolved. | Pinned references and conflict disposition |
| INT-04 | Every candidate has independently verified file obligations; integration-dependent obligations are explicitly pending. | File assessment and evidence ledger |

Do not integrate a different revision merely because it has the same filename or package version. Reconcile dirty trees and concurrent changes before proceeding. A local integration workspace is not permission to push or operate a live service. For generated artifacts identify the authoritative generator, inputs and reproducibility evidence; never treat generated output as inherently correct.

## 6. Dependency closure and composition

| ID | Required observation | Evidence |
|---|---|---|
| INT-05 | Required dependency edges and their direction are established. | Approved graph with actual imports and manifests |
| INT-06 | Required module declarations, exports, features and registrations are planned or verified at the proper composition root. | Exact paths and registration diff |
| INT-07 | Dependency versions, lockfiles, licenses, platform support and unsafe exposure are reviewed. | Resolved dependency inventory and applicable review |
| INT-08 | Integration order respects prerequisites and justified mutually dependent groups. | Ordered increments and cycle disposition |

Distinguish compile-time, generation-time, runtime, test and optional capability dependencies. Verify conditional edges under supported feature configurations. A directory does not establish workspace membership. Missing providers must be identified as unavailable; do not invent interfaces or introduce a production stub. For a legitimate cyclic implementation group, verify the approved joint contract and integrate the smallest coherent group without creating forbidden architectural cycles. Register each authority once at its owning composition boundary. Preserve unrelated exports and supported feature combinations.

## 7. Interface and semantic compatibility

| ID | Required observation | Evidence |
|---|---|---|
| INT-09 | Producer and consumer agree on exact types, identities, units, ownership, lifetimes and versions. | Boundary contract and conformance evidence |
| INT-10 | Canonical representations remain authoritative and conversions preserve required meaning. | Mapping specification and independent reference cases |
| INT-11 | Errors, partial results, ordering and cancellation have consistent observable semantics. | Contract matrix and negative-case plan |
| INT-12 | Compatibility, migration and capability negotiation are defined for affected versions. | Compatibility matrix and migration/rejection criteria |

Do not silently truncate values, reinterpret units, substitute physical identifiers for logical identities or erase unknown extensions where preservation is required. Unsupported semantics MUST be rejected explicitly. Provider-specific types remain in authorized adapters. Serialization contracts define schema, encoding, numeric representation, validation, resource behavior and unknown-field policy; undocumented Rust memory layout is not a wire format. Validate untrusted input before constructing trusted representations. An API that compiles can still violate its semantic contract. Document behavioral changes and obtain required approval before changing public guarantees.

## 8. Resource, concurrency and security prerequisites

| ID | Required observation | Evidence |
|---|---|---|
| INT-13 | Resource ownership, accounting, admission, backpressure and release are consistent across boundaries. | Resource contract and budget provenance |
| INT-14 | Concurrency, cancellation, deadlines and recovery responsibilities are defined. | State transitions and failure-injection plan |
| INT-15 | Safe Rust and applicable dependency safety requirements are preserved. | Lint policy, source review and approved exception evidence if applicable |
| INT-16 | Trust boundaries, capability authorization, privacy and secret handling are defined. | Threat analysis and security review |

No arbitrary universal ceiling may be introduced for qubits, processors, registers, devices, tensor dimensions, storage or participants. Physical constraints, negotiated capabilities, checked arithmetic and invocation budgets are legitimate when explicit and enforced. Account for aggregate resource use across independently correct components; avoid double reservation, unbounded queues, leaked handles and cancellation races. Define whether an operation is atomic, compensatable or partially effective. A lost acknowledgement is not proof that an operation failed; reconcile actual state before retry. Preserve offline-first operation where possible, explicit consent for external processing and no hidden telemetry or remote-disable mechanisms. Root crate prohibitions on unsafe code cannot be overridden by a checklist or an exception in another component.

## 9. Domain-specific integration prerequisites

| ID | Required observation | Evidence |
|---|---|---|
| INT-17 | Cross-domain lowering and execution preserve specified semantics. | Canonical mapping and domain reference oracle |
| INT-18 | Target and provider capability constraints are explicit and validated. | Capability snapshot, target configuration and unsupported-case plan |
| INT-19 | Physical and simulated evidence are distinguished. | Environment identity and limitations |
| INT-20 | Distributed and heterogeneous failure boundaries are defined where applicable. | Fault model, consistency contract and recovery plan |

Classical boundaries require numeric, memory and control-flow correctness. Quantum integration preserves canonical quantum IR ownership, logical identities, measurement semantics and explicit noise assumptions; simulator results cannot certify physical fidelity. HDL integration distinguishes elaboration, simulation, synthesis and physical timing evidence. AI and tensor integration records shape, dtype, layout, numerical tolerance, model identity and reproducibility conditions. Embedded integration identifies actual device capabilities, memory, timing and safety constraints. Distributed integration defines ordering, consistency, partitions, duplicate delivery and recovery. Hybrid boundaries explicitly identify ownership of classical feedback and cross-domain resource transfers. Future domains use extensible contracts rather than a closed list of supported machines. POCO-REAF requires semantic preservation on compatible targets, not unsupported guarantees of unlimited physical capacity.

## 10. Integration verification plan

| ID | Required observation | Evidence |
|---|---|---|
| INT-21 | Actual producer-consumer tests exercise each affected boundary. | Test inventory and contract traceability |
| INT-22 | Negative, boundary, regression, resource and cancellation cases are planned. | Test cases with meaningful expected outcomes |
| INT-23 | Mathematical or statistical claims have appropriate independent reference methods. | Oracle, tolerance, sampling assumptions and uncertainty |
| INT-24 | Applicable build, feature, platform, security and CI checks are identified. | Actual workflow and command matrix |

Use the lowest existing test boundary capable of exercising both actual components. Mocks may isolate failures but cannot prove real interoperability. Include malformed inputs, unsupported versions, resource exhaustion, interrupted operations and error propagation. Test both producer guarantees and consumer interpretation. For probabilistic systems record seed or sampling method, confidence procedure and acceptance threshold justified by the approved contract. Do not weaken assertions, suppress errors or remove defect-revealing tests to obtain passing results. Inspect actual workflows rather than assuming a universal command matrix. Record unexecuted checks and why they remain outstanding. Required external or hardware tests must use authorized environments; never substitute a live production system without permission.

## 11. Execution and recovery planning

| ID | Required observation | Evidence |
|---|---|---|
| INT-25 | Integration increments, expected effects and checkpoints are defined. | Ordered plan and exact affected inventory |
| INT-26 | Failure containment, rollback or compensation is feasible and authorized where required. | Recovery contract and state reconciliation plan |
| INT-27 | Evidence invalidation triggers and revalidation scope are defined. | Dependency-aware impact rules |
| INT-28 | Post-integration acceptance and handoff are explicit. | Component obligations and completion report plan |

Prepare individual files before combining them. Preserve the prior baseline and use an authorized isolated workspace where appropriate. Do not assume rollback is always possible: migrations, physical actions and distributed effects can be irreversible. Identify safe stopping boundaries and escalation paths. On unexpected effects, stop the affected operation, preserve evidence, reconcile actual state and obtain authorization for additional corrective actions. No destructive cleanup or automatic retry is implied. Changes to candidate bytes, contracts, dependency resolution, feature sets, toolchain, capability snapshots or relevant environment conditions invalidate affected evidence. Re-evaluate impacted obligations and dependent conclusions, not unrelated verified work without reason.

## 12. Transition decision and post-integration gate

The pre-integration decision is eligible only when applicable prerequisite items pass, planned integration-dependent obligations have concrete methods and acceptance criteria, and separate execution authorization is valid. If a mandatory prerequisite fails or is unresolved, block the affected scope. A smaller coherent increment may proceed only when its own prerequisites and authorization are established. Do not classify a failed mandatory obligation as optional or use an exception to override the constitution.

After integration, verify all eleven individual-file completion conditions: responsibility, implementation, types/interfaces, invariants, errors, resources, security, tests, documentation, integration and applicable verification. Then evaluate all fourteen component conditions: required files, module registration, public interface integration, dependency boundaries, absence of required placeholders, configuration validation, resource policies, error contracts, security controls, passing tests, matching documentation, compatibility, required performance and applicable CI/CD. Record unverified files explicitly. Passing the pre-integration checklist is not evidence that these post-integration conditions passed. Production readiness additionally requires functional and integration correctness, operational reliability, security, resource safety, compatibility, recovery, performance, maintainability, documentation and deployment suitability under identified verified operating conditions. Do not infer production readiness from compilation or a merged PR.

## 13. Acceptance criteria

Each criterion is satisfied only by an admissible record for the exact candidate and scope. These criteria evaluate use of the checklist, not the existence of this document.

| ID | Observable acceptance criterion |
|---|---|
| AC-01 | Every proposed operation maps to a valid authorization reference. |
| AC-02 | Every candidate has a reproducible immutable identity. |
| AC-03 | Effective instructions and conflicts are recorded. |
| AC-04 | Independently verifiable file obligations have evidence and pending integration obligations are visible. |
| AC-05 | Actual dependency edges match approved direction. |
| AC-06 | Registration inventory identifies every affected composition boundary. |
| AC-07 | Dependency review covers resolved versions and applicable safety risks. |
| AC-08 | Integration order respects all required prerequisites. |
| AC-09 | Both sides of every affected interface have matching contract references. |
| AC-10 | Canonical identities and semantic conversions have explicit verification methods. |
| AC-11 | Error and cancellation outcomes are distinguishable from success. |
| AC-12 | Affected compatibility combinations have acceptance or explicit rejection criteria. |
| AC-13 | Resource budgets have documented provenance and aggregate accounting. |
| AC-14 | Concurrency and recovery transitions identify ownership and observable effects. |
| AC-15 | Applicable Safe Rust requirements are verified without weakening lint policy. |
| AC-16 | Trust boundaries and external data processing permissions are documented. |
| AC-17 | Every affected domain has a semantic verification method. |
| AC-18 | Unsupported target capabilities have explicit rejection behavior. |
| AC-19 | Simulation evidence is not represented as physical evidence. |
| AC-20 | Distributed failure assumptions and reconciliation methods are identified where applicable. |
| AC-21 | Actual-boundary tests are traceable to interface obligations. |
| AC-22 | Negative and regression cases retain meaningful assertions. |
| AC-23 | Mathematical and statistical methods have justified acceptance conditions. |
| AC-24 | Applicable workflow checks are enumerated with actual execution status. |
| AC-25 | Each integration increment identifies expected effects and checkpoints. |
| AC-26 | Recovery actions identify feasibility, authorization and verification. |
| AC-27 | Material candidate or environment changes invalidate affected evidence. |
| AC-28 | Handoff distinguishes prerequisite eligibility, actual integration, component completion and production readiness. |

## 14. Verification scenarios

These are required checklist evaluation scenarios where applicable, not claims of executed tests. A future enforcement implementation must demonstrate equivalent behavior without inventing a new architectural authority.

| Scenario | Input condition | Expected evaluation |
|---|---|---|
| VS-01 | Valid scoped candidates with complete prerequisites | Eligible for authorized integration only |
| VS-02 | Read permission but no integration permission | Block execution |
| VS-03 | Candidate changed after review | Invalidate affected evidence |
| VS-04 | Missing required file | Block affected increment |
| VS-05 | File integration test cannot run before composition | Track pending obligation; require concrete post-integration check |
| VS-06 | Unapproved dependency cycle | Block and escalate |
| VS-07 | Approved coherent mutually dependent group | Evaluate joint contract and ordered prerequisites |
| VS-08 | Feature declared but required module absent | Block affected configuration |
| VS-09 | Producer and consumer use different units | Reject until contract reconciled |
| VS-10 | Adapter silently drops required extension | Fail semantic compatibility |
| VS-11 | Unknown unsupported capability | Require explicit rejection |
| VS-12 | Arbitrary global qubit or device ceiling | Reject architectural violation |
| VS-13 | Aggregate resource budget exceeded | Require admission or explicit resource failure |
| VS-14 | Cancellation leaves ownership ambiguous | Block until release/recovery contract resolved |
| VS-15 | Unauthorized unsafe implementation | Block and report |
| VS-16 | Hidden telemetry introduced by adapter | Block security acceptance |
| VS-17 | Simulator-only evidence for physical claim | Mark physical claim unverified |
| VS-18 | Distributed operation acknowledgement lost | Reconcile state before retry |
| VS-19 | Mock-only test for actual boundary | Actual integration remains unverified |
| VS-20 | Required CI check skipped | Do not report pass |
| VS-21 | Integration fails after partial external effects | Contain, preserve evidence and seek authorized recovery |
| VS-22 | All integration tests pass but operational evidence absent | Assess component completion separately; no production certification |

## 15. Reporting, handoff and limitations

Use the mandatory completion report fields: Assignment; Repository; Base commit; Components inspected; Files inspected; Applicable instructions; Files created; Files modified; Files deleted; Design contracts satisfied; Verification performed; Verification results; Unexecuted checks; Known limitations; Outstanding work; Commit; Pull request; Repository verification status. Identify nonapplicable fields explicitly. Include candidate identities, checklist outcomes, blocked items, evidence references, integration-dependent obligations, actual effects, recovery status and separate authorization status. Hand off verified integration results to component completion and the applicable before-committing checklist. Do not represent a prepared archive as a remote commit or a proposed specification as approved policy.

Preparation of this document used fresh retrieval of relevant AGENTS.md sections 77–79 and scoped inspection of the prior archive's checklist governance, integration contracts, integration testing, component completion and before-implementation specifications. It did not establish exhaustive repository inspection, live integration behavior, executable checklist enforcement, independent approval, compilation, CI results, security scans or physical hardware results. Local item identifiers, record layout and scenario organization are proposed editorial decisions subject to approval. No remote repository mutation or pull request is authorized by this document.
