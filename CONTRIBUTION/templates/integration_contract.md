# Zamani — Integration Contract Template

## 1. Identity and authority

Path: `CONTRIBUTION/templates/integration_contract.md`  
Status: Proposed normative template; approval required.  
Repository: `Benwellonedge28/Zamani`  
Inspected revision: `86953f4af2459c3a3ebc598397e77fa47938c9af`

This template records an integration boundary; it does not establish a competing semantic authority, runtime schema, permission system or test framework. Apply root and nested AGENTS.md, approved decisions, component and file specifications, and the contribution design/integration_contracts.md and testing/integration_testing.md procedures. Resolve conflicts before implementation. MUST, SHOULD and MAY inherit constitutional meanings. Fill every applicable field with a concrete contract or evidence reference; mark unresolved obligations explicitly. A blank template is not an approved contract.

| Record field | Required entry |
|---|---|
| Contract identity and revision | Stable identifier and exact record revision |
| Repository and baseline | Repository, commit, affected artifact identities |
| Owners and reviewers | Producer, consumer, semantic authority, authorized reviewers |
| Governing contracts | Exact paths, versions, decisions and nested instructions |
| Lifecycle and authorization | Actual status, approval evidence, permitted scope |
| Related records | File specifications, ADRs, test plans, migration records |

## 2. Purpose, scope and exclusions

State the observable outcome, boundary kind (in-process, crate, process, wire, device, provider or distributed), supported configurations, existing behavior and proposed change. Distinguish implemented, planned, experimental, unsupported and deprecated behavior. Record what the boundary explicitly does not own. A new adapter must not become a second compiler, scheduler, resource manager or semantic model. Identify every affected caller, including indirect consumers, and explain how the inventory was obtained. Record incomplete inspection as a limitation.

| Requirement ID | Observable obligation | Authority | Applicability | Evidence or unresolved decision |
|---|---|---|---|---|

## 3. Ownership and composition

Record the producer's guarantees, consumer's obligations, authoritative type owner, validation owner, resource owner, and failure/recovery owner. Specify who may mutate each value, when ownership transfers, and who releases resources. Shared ownership must have explicit synchronization and lifetime rules. The composition root registers and exposes approved modules; it must not duplicate implementation. At the inspected revision src/lib.rs identifies frontend, compiler, zuir, domain modules, backend, zhal, zur, distributed, stdlib and project configuration as distinct authorities. Inspect actual module registrations and public contracts for each use; declarations alone do not prove implementation readiness.

| Boundary endpoint | Exact path and symbol | Owned responsibilities | Exclusions | Ownership/lifetime | Registration |
|---|---|---|---|---|---|

## 4. Dependencies and implementation order

List compile-time, runtime, generation, test, configuration and conditional dependencies. Record direction from prerequisite to dependent, feature and target predicates, approved version, and forbidden dependencies. Check for cycles; where mutually dependent contracts are unavoidable, resolve the joint design before implementing and avoid illegal module or crate cycles. Determine actual topological order rather than applying a fixed sequence. Independently implement foundational identities, errors and contracts before dependent adapters when the graph permits. Do not create temporary duplicate types to unblock consumers. Review necessity, licensing, maintenance, security, transitive exposure, platform compatibility, performance, unsafe exposure, offline availability and replaceability before changing dependencies. Actual manifests govern registration.

| Prerequisite | Dependent | Dependency kind | Condition | Contract revision | Verification |
|---|---|---|---|---|---|

## 5. Interface and canonical types

For each operation record exact signature, visibility, generic bounds, associated types, lifetime constraints, calling convention if relevant, preconditions, postconditions, invariants and error type. Identify the canonical owner of each parameter and result; distinguish logical and physical identities and define checked conversions. Specify units, numeric precision, overflow, aliasing, mutability, ordering and ownership. Avoid exposing private implementation structures. Do not introduce unsafe Rust or bypass crate safety policy. For external interoperability, identify the approved boundary and validate untrusted results; a safe wrapper alone is not proof of external safety.

| Operation | Signature and version | Input contract | Output guarantee | Invariants | Errors | Side effects |
|---|---|---|---|---|---|---|

| Value | Canonical owner/type | Units/representation | Lifetime | Conversion and validation | Failure |
|---|---|---|---|---|---|

## 6. Data exchange and semantic preservation

Describe the transformation from input to output with an algorithm or precise mapping. Identify preserved information, permitted approximation, rejected information and provenance. Lossy conversions require an explicitly authorized semantic contract and observable indication; unknown required semantics must not be silently discarded. Record numerical tolerance and independent oracle where applicable, including rounding and reproducibility conditions. Preserve logical identities across routing and physical mapping. Quantum contracts must distinguish classical measurement records from quantum state and respect non-cloning, measurement effects and target capabilities; HDL contracts must preserve timing, clock/reset and signal semantics as applicable; distributed contracts must state consistency and failure assumptions; AI/tensor contracts must state shape, dtype, layout and numerical semantics. These are applicability prompts, not new domain semantics. Canonical domain specifications remain authoritative.

| Mapping | Source meaning | Destination meaning | Preserved invariants | Permitted loss and evidence | Rejection |
|---|---|---|---|---|---|

## 7. Capability negotiation and configuration

Record required, optional and prohibited capabilities, discovery authority, negotiation procedure, version constraints, configuration precedence and validation. Distinguish absent, unknown, unsupported and temporarily unavailable capabilities. Reject missing required capabilities before effects where feasible. Fallbacks must preserve required semantics and security; record selection and degraded guarantees explicitly. Never silently select a remote provider or disclose data to compensate for missing local capability. Specify whether negotiated capabilities are snapshots, leases or live observations, and how changes invalidate work. Keep target facts in the owning capability context rather than hardcoding them in universal interfaces.

| Capability/configuration | Source | Required condition | Negotiation/validation | Fallback or rejection | Revalidation trigger |
|---|---|---|---|---|---|

## 8. Resources and scalability

Identify allocation, reservation, accounting, transfer, release and reconciliation responsibilities for memory, compute, storage, network, queues, device time and other applicable resources. Define units, budget source, checked arithmetic, admission, backpressure and exhaustion behavior. Derive restrictions from configuration, actual resources, policy, security, protocol, algorithm or verified representation constraints. Document justified constants; do not impose arbitrary universal ceilings. An absent configured limit does not imply unlimited physical resources. State complexity assumptions, streaming or partitioning opportunities, bounded buffering and partial-result semantics. Specify cleanup on failure, cancellation and lost acknowledgements; avoid double release or unaccounted reservations.

| Resource | Owner | Accounting unit | Budget source | Admission/release | Exhaustion and recovery |
|---|---|---|---|---|---|

## 9. Concurrency, ordering and cancellation

State permitted concurrent callers, thread-safety requirements, synchronization, ordering, fairness where promised, reentrancy, and visibility of effects. Define linearization or transaction boundaries where relevant; do not promise atomicity across independent providers without evidence. Describe cancellation propagation, observation points, cleanup, deadlines and the race between cancellation and completion. A cancelled request may already have produced effects; report confirmed effects separately from uncertain effects. Distinguish deterministic semantic outcomes from nondeterministic scheduling and specify replay requirements. Document backpressure and shutdown behavior; do not introduce blocking or unbounded work into a contract that promises otherwise.

| Event/state | Preconditions | Allowed transition | Observable effects | Cancellation/race behavior | Evidence |
|---|---|---|---|---|---|

## 10. Errors, recovery and partial results

Map producer errors into the consumer's canonical error contract without losing actionable cause, retryability or provenance. Distinguish invalid input, unsupported capability, resource exhaustion, authorization failure, timeout, cancellation, integrity failure and uncertain outcome as applicable. Define atomicity, idempotency scope, duplicate detection, retry eligibility, configurable budgets and recovery ownership. After a lost acknowledgement, reconcile actual effects before retrying non-idempotent operations. Partial results must identify completeness, validity, provenance and safe continuation conditions; never report them as full success. Recovery and compensation are separate effects subject to authorization. Do not conceal defects through retries or default values.

| Failure | Detection | Error mapping | Effects known/unknown | Retry/recovery policy | Caller obligation |
|---|---|---|---|---|---|

## 11. Security, privacy and trust

Identify assets, principals, trust boundaries, threats, authorization checks, validation points and confidentiality/integrity requirements. Specify authentication and least privilege where applicable, input expansion controls, replay protection, secret handling and diagnostic redaction. External data is untrusted even when authenticated. Define behavior when authorization is revoked or validation fails. Preserve offline operation where required; no hidden telemetry or remote control. Record external dependency exposure and isolation requirements. Evidence must not contain credentials or unnecessary personal data. Security policy cannot be weakened by an adapter, compatibility mode or experimental path.

| Asset/boundary | Threat | Control and owner | Failure behavior | Verification evidence |
|---|---|---|---|---|

## 12. Serialization and compatibility

For persistent or transferable data, identify authoritative schema, version, encoding, field semantics, numeric representation, endianness where relevant, validation, unknown-field handling, extension preservation and resource constraints. Do not depend on undocumented Rust memory layout. Distinguish package, language, grammar, API, IR, provider and firmware versions. Record supported producer/consumer combinations and negotiation outcomes. Specify migration, deprecation, rollback feasibility and compatibility adapters. Breaking changes require intentional documentation and authorization. Preserve historical artifacts without blindly executing them under incompatible security assumptions. POCO-REAF requires explicit compatibility mechanisms, not promises of universal binary execution.

| Producer version | Consumer version | Capability condition | Compatibility result | Adapter/migration | Evidence |
|---|---|---|---|---|---|

## 13. Integration verification plan

Producer conformance tests verify guarantees; consumer tests verify interpretation; shared integration tests exercise actual cooperating components at the lowest suitable boundary without introducing production dependency cycles. Mock and simulator evidence must be identified and cannot substitute for required real provider or hardware evidence. Record exact revisions, configuration, features, target, toolchain, fixtures, commands, expected results, independent oracle, observed results and evidence location. Use outcomes passed, failed, skipped, cancelled, not executed, inconclusive and not applicable; justify non-applicability. Missing mandatory evidence blocks acceptance. Preserve failed attempts and do not weaken assertions. Test scenarios below are applicability prompts; derive concrete inputs and expected outcomes from the filled contract.

| Scenario | Required assertion |
|---|---|
| S01 Valid exchange | Actual producer and consumer satisfy postconditions |
| S02 Invalid input | Rejected at owning validation boundary without unauthorized effects |
| S03 Identity collision | Explicit failure or approved collision handling |
| S04 Numeric boundary | Checked conversion and declared precision |
| S05 Unsupported semantics | No silent loss or reinterpretation |
| S06 Missing capability | Explicit rejection or approved fallback |
| S07 Capability change | Stale negotiation invalidated |
| S08 Resource exhaustion | Structured failure or declared partial result |
| S09 Backpressure | No unaccounted buffering or loss |
| S10 Concurrent callers | Declared ordering and invariants preserved |
| S11 Cancellation before effect | No unauthorized effect |
| S12 Cancellation during effect | Effects and cleanup accurately reported |
| S13 Lost acknowledgement | Reconcile before unsafe retry |
| S14 Duplicate request | Declared idempotency behavior |
| S15 Malformed encoding | Reject safely within resource policy |
| S16 Unknown extension | Preserve or reject according to schema |
| S17 Version mismatch | Negotiated compatibility or explicit rejection |
| S18 Migration | Required meaning and provenance preserved |
| S19 Unauthorized access | Denied without protected data disclosure |
| S20 Offline operation | Required local behavior without hidden network access |
| S21 Target/domain variation | Required semantics preserved under verified conditions |
| S22 Regression | Prior supported behavior retained or authorized migration verified |

## 14. Acceptance criteria

For each criterion record applicability, evidence identity, reviewer and outcome. Design acceptance requires a complete, approved contract; implementation acceptance additionally requires applicable executed verification. Do not infer production readiness from either alone.

| ID | Acceptance condition |
|---|---|
| A01 | Exact repository baseline and contract revision recorded |
| A02 | Applicable governing instructions resolved |
| A03 | Producer and consumer identified by exact paths and symbols |
| A04 | Canonical semantic authority and exclusions explicit |
| A05 | Affected callers and inspection limitations recorded |
| A06 | Dependency directions and conditions enumerated |
| A07 | Cycles resolved and implementation order justified |
| A08 | Public signatures and visibility specified |
| A09 | Canonical types and identity conversions specified |
| A10 | Preconditions, postconditions and invariants measurable |
| A11 | Mapping and permitted semantic loss explicitly defined |
| A12 | Numerical assumptions and oracle identified where applicable |
| A13 | Required capabilities and rejection behavior specified |
| A14 | Configuration precedence and revalidation specified |
| A15 | Resource owners, accounting and release defined |
| A16 | Limits justified without arbitrary architectural ceilings |
| A17 | Concurrency and ordering guarantees explicit |
| A18 | Cancellation and completion races addressed |
| A19 | Error mapping and partial-result semantics defined |
| A20 | Retry, idempotency and reconciliation obligations defined |
| A21 | Trust boundaries and authorization checks specified |
| A22 | Safe Rust and privacy obligations preserved |
| A23 | Schema and unknown-field behavior specified where applicable |
| A24 | Compatibility matrix and migration obligations recorded |
| A25 | Producer, consumer and actual integration verification planned |
| A26 | Applicable required verification passed for implementation acceptance |
| A27 | Unresolved decisions, risks and limitations explicitly recorded |
| A28 | Authorization and completion evidence independently traceable |

## 15. Authorization, limitations and handoff

Complete the record with assignment, repository, base commit, components inspected, files inspected, applicable instructions, files created/modified/deleted, design contracts satisfied, verification performed/results, unexecuted checks, known limitations, outstanding work, commit, pull request and repository verification status as required by AGENTS.md section 81. Include approval identity and scope, actual effects, and any unresolved conflicts. A template, review or passing test does not authorize repository mutation. Revalidate evidence when interfaces, dependencies, policy, schemas or operating conditions change. Preserve superseded records and link authorized replacements. No fixed retention or record count is imposed by this template.

Draft preparation evidence: fresh retrieval of AGENTS.md sections 57–59 and the opening src/lib.rs excerpt at the stated revision; opening portions of design/integration_contracts.md, testing/integration_testing.md and templates/README.md inspected from the 214-document archive. The tables and scenario identifiers are proposed human-readable record structures, not a new global schema. Exhaustive repository inspection, independent review, executable template validation, compilation, hardware tests and security scanning were not performed. No implementation, commit or pull request is authorized by this draft. The next template is security_review.md.
