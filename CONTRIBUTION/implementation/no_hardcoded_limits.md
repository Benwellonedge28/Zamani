# Zamani — No Hardcoded Limits

## 1. Document identification

| Property | Value |
|---|---|
| Document | No Hardcoded Limits |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/no_hardcoded_limits.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Separate architecture from justified operational constraints.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Inventory fixed bounds and classify each as mathematical, protocol, representation, security or operational.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Derive operational bounds from configuration, negotiated capabilities and available resources. Document units, precedence, defaults and exhaustion behavior. Preserve justified constants with references and checked arithmetic.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not impose arbitrary ceilings on domains, qubits, packages, passes or workers; do not remove protective bounds without replacement.

## 9. Verification and acceptance

Exercise different configured budgets and representation boundaries; verify structured exhaustion rather than silent truncation.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Classification and authority

Every bound MUST be classified before implementation or modification. Classification is based on the behavior of the bound, not its name, storage location or whether it is declared with `const`.

| Class | Authority | Required evidence |
|---|---|---|
| Mathematical | Approved mathematical model | Derivation, assumptions and proof or reference |
| Language semantic | Approved language specification | Semantic requirement and compatibility analysis |
| Representation | Owning type or encoding specification | Width, valid range, checked conversion and exhaustion behavior |
| Protocol | Versioned external or internal protocol | Applicable version, negotiation and incompatibility handling |
| Cryptographic | Reviewed algorithm and security policy | Parameter rationale and migration strategy |
| Operational | Authorized deployment or invocation policy | Configurable value, unit, provenance and enforcement |
| Physical | Discovered or declared target capability | Capability source, validity period and target identity |
| Algorithmic | Approved algorithm contract | Preconditions, complexity and alternative or explicit unsupported result |

A deployment default MUST NOT be elevated to a semantic invariant. A mathematical or cryptographic constant MUST NOT be made arbitrarily configurable merely to eliminate literals. An unclassified bound blocks acceptance. A contributor MUST NOT change a language or protocol constraint without its owning authority's approval.

## 12. Mandatory bound register

Each nontrivial file contract MUST identify every bound it introduces, consumes or enforces, including implicit bounds arising from collection capacity, integer width, recursion, external APIs, timeouts and queue behavior. Record the following for each bound:

| Field | Required content |
|---|---|
| Location | Exact repository path and symbol |
| Ownership | Authoritative policy, type, protocol or capability owner |
| Classification | One or more classes from section 11, with rationale |
| Quantity | Resource, unit, scope and inclusive/exclusive semantics |
| Source | Configuration key, negotiated capability, representation or approved specification |
| Default | Value or absence, rationale and override authority |
| Enforcement | Admission point, accounting point and final verification point |
| Failure | Typed error or explicitly incomplete outcome; cleanup obligations |
| Compatibility | Affected APIs, encodings, migrations and target profiles |
| Evidence | Tests, analysis, review and unresolved issues |

This register is a human-readable review requirement, not a new persistent schema. A component MAY reuse an existing approved register. Repeated consumers MUST reference the canonical entry rather than invent competing defaults. Record unresolved ownership as a blocker, not as permission to select a convenient number.

## 13. Policy representation and configuration

The owning component MUST define whether zero means denial, a valid empty resource, or an invalid setting. Absence MUST be distinguished from zero and from an unknown capability. Optional bounds MAY use `Option` or another approved representation; this document does not require replacing existing public types. Sentinel representations MUST be documented and tested at every conversion boundary.

Configuration parsing MUST reject invalid units, overflow, unauthorized overrides and incompatible combinations before publishing effective policy. No implicit clamping, narrowing casts or fallback to an unrestricted policy is permitted. A documented, authorized negotiation MAY produce a lower effective budget, but the requested and effective values and the reason MUST remain observable to the authorized caller.

A default MUST be justified by deployment requirements or evidence, discoverable through the public configuration contract, and replaceable by an authorized policy within underlying constraints. A default that cannot be overridden in an intended deployment is a restriction requiring separate justification. Security ceilings imposed by an administrator are not bypassable by a less privileged caller.

## 14. Effective admission and accounting

For each resource dimension, admission MUST satisfy all applicable constraints: caller authorization, deployment policy, remaining parent budget, representation capacity, algorithmic prerequisites and actual target availability. Only comparable quantities with identical units and scope may be combined by a minimum operation. Unknown capacity MUST NOT be treated as unlimited or zero without an explicit contract.

Before resource-consuming work, validate input and estimate or reserve the required resources where feasible. Use checked addition, multiplication, subtraction and conversions. When a cost cannot be predicted, charge incrementally before each resource-consuming step. Account for temporary buffers, retries, concurrent reservations and retained output, not just the final object count. Reservation and publication MUST be atomic with respect to competing consumers where required by the concurrency contract.

On denial, release uncommitted reservations and report the limiting dimension, requested amount and applicable policy where disclosure is authorized. Never publish a partial object as complete. Distinguish representation overflow, policy denial, physical exhaustion, unsupported semantics and cancellation. A retry MUST NOT silently increase authority or reset cumulative accounting.

## 15. Representation and algorithmic boundaries

Fixed-width integers, address spaces and finite encodings have real limits. Identity width MUST NOT be interpreted as a hardware capacity or a collection size. Host-dependent `usize` MUST NOT silently become a portable wire format. Checked conversion MUST reject values that cannot be represented by the receiving layer. Exhausted identities MUST NOT wrap or alias existing identities.

An algorithm that uses a machine word as a bitset MUST declare its representable domain. Where larger workloads are within the component's approved scope, evaluate sparse, multiword, chunked or alternative algorithms. If no supported alternative exists, report the actual algorithmic limitation; do not declare the language incapable of representing the workload. Exponential complexity MUST be acknowledged even when no fixed ceiling is imposed. Resource policy cannot make an infeasible algorithm feasible.

## 16. Extensibility and scalability

Registries of targets, extensions, passes, packages and providers MUST NOT use arbitrary fixed cardinalities. Use the approved extensible registration mechanism, explicit identity validation and resource admission. Closed enums MAY represent genuinely closed semantic vocabularies; they MUST NOT be used to claim that all future computational domains are known.

Queues MUST support backpressure or explicit rejection; worker counts MUST derive from authorized configuration and available execution resources. Recursive processing MUST have an appropriate stack-safety strategy, such as iterative traversal or explicit depth admission. Streaming and partitioning MUST preserve ordering, identity, semantics and cumulative budgets. Chunk size is an operational tuning parameter unless the format or algorithm requires a specific size. No chunking scheme may silently drop a remainder.

## 17. Repository-specific evidence and reconciliation

Evidence baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. The following observations describe retrieved source, not executed verification.

- Root `AGENTS.md`, sections 19–22, prohibits arbitrary architectural ceilings, requires configurable or negotiated budgets, distinguishes representation bounds, and requires explicit exhaustion handling.
- `src/quantum/ir/core/limits.rs` defines `QuantumIrLimits::unbounded()` using `usize::MAX` and `u128::MAX`. This is a representational sentinel policy, not infinite resources. `deny_all()` sets most fields to zero but permits one validation and analysis step; consumers MUST respect the actual documented contract rather than assume all fields are zero. The explicit `new` constructor documents no silent clamping and requires validation after external construction. Review consumers for that validation and for unauthorized use of `unbounded()`.
- The same policy module contains numerical deployment defaults, including 4,096 logical qubits and 1,000,000 operations. Their classification as defaults does not prove that all callers can override them or that every consumer enforces them. Audit constructors, adapters and call sites before declaring compliance.
- `src/frontend/ast/node/node_id.rs` defines `NodeId(NonZeroU64)`, reserves zero, uses checked successor arithmetic and checked conversion to `usize`. This is a representation boundary, not an AST-size policy. Preserve identity ownership and distinguish allocation exhaustion from host indexing failure.

These observations do not authorize changing existing defaults, signatures, identity widths or source files. Reconcile any discrepancy with the owning component contract and applicable nested instructions. Do not impose a repository-wide replacement representation merely because a different component uses optional limits.

## 18. Independent-file-first implementation contract

Before implementation, identify canonical quantity types, units, errors, configuration and policy owners. Establish their contracts before resource-consuming algorithms. The actual dependency graph determines the sequence. Foundational policy modules MUST NOT import higher-level algorithms or hardware implementations solely to enforce counts. Adapters translate discovered capabilities into the owning policy vocabulary without duplicating it.

Each consuming file MUST document which policy instance it receives, who validates it, when accounting occurs, how child work inherits budgets, and which failure is returned. Composition roots register existing owners; they MUST NOT become hidden policy authorities. Changes to shared policy signatures require consumer inventory and compatibility review before implementation.

## 19. Security and failure containment

Untrusted inputs MUST be admitted before expensive decoding, expansion, allocation or execution. Validate lengths and arithmetic before reserving memory. Bound decompression, nested structures, symbolic expansion, diagnostic accumulation and externally initiated work through authorized policy. A missing application limit does not waive operating-system, sandbox, hardware or security constraints.

Do not expose sensitive capacity, tenant usage or deployment details to unauthorized callers. Preserve machine-readable failure classification while redacting sensitive context. Cancellation and timeout handling MUST release resources according to the owning lifecycle contract. A resource-exhaustion diagnostic MUST itself avoid unbounded allocation or recursive error construction. No telemetry or network discovery is implicitly authorized by this standard.

## 20. Verification matrix

| Case | Required observable result |
|---|---|
| Below, at and above an inclusive bound | Correct admission and typed denial at the documented boundary |
| Zero and absent policy | Distinct behavior matching the owning contract |
| Authorized override | Effective value changes without altering semantic identity |
| Unauthorized override | Rejection without policy publication |
| Maximum representable value and overflow | No wrap, truncation or identity reuse |
| Host-width conversion | Checked rejection when value cannot fit |
| Concurrent reservations | Aggregate consumption cannot exceed effective budget |
| Nested or streaming workload | Cumulative accounting cannot be bypassed by partitioning |
| Cancellation or failed allocation | Cleanup and consistent accounting |
| Unknown or stale capability | Explicit negotiation, refresh or unsupported outcome |
| Workload above historical default | Admission when authorized and feasible, or precise independent failure |
| Serialization and migration | Policy semantics preserved; incompatible encodings rejected |

Use small injected budgets and synthetic counters to test boundary behavior without exhausting the test host. Test real allocation failure through approved fallible allocation or fault-injection interfaces where feasible. A test that merely constructs a large numeric identifier does not demonstrate the ability to allocate or execute that many resources. Record actual commands, platform, policy values and results; unexecuted tests remain pending.

## 21. Review and acceptance gates

Reject a contribution when a bound lacks classification or authority, a default is silently enforced as a universal maximum, an unchecked conversion changes meaning, a caller can bypass security policy, or resource exhaustion is hidden. Reject claims of unlimited capacity, unsupported hardware execution or verified scalability without evidence. Reject removal of protective limits without an approved replacement and verification.

Acceptance requires a complete bound register for the affected scope, reviewed dependency and policy ownership, verified boundary behavior, documented configuration and compatibility, and explicit outstanding issues. Static searches for numeric literals, `MAX_*`, fixed arrays, casts and allocation sites are discovery aids, not proof of compliance. Review semantic behavior and call paths. Do not weaken tests or lint settings to obtain acceptance.

## 22. Completion declaration

The absence of arbitrary hardcoded limits is an architectural requirement, not a promise of infinite computation. Zamani MUST preserve semantic portability while making finite resource restrictions explicit, justified, configurable where appropriate, and safely enforced. This specification remains subordinate to root governance and approved component contracts. Repository-wide compliance requires repository-wide evidence; this document alone establishes no implementation or production-readiness claim.
