# Zamani — Domain Neutrality

## 1. Document identification

| Property | Value |
|---|---|
| Document | Domain Neutrality |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/architecture/domain_neutrality.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/architecture/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Preserve common language and representation contracts while permitting domain-specific semantics and execution models.

---

## 3. Normative terminology

MUST and MUST NOT establish mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission, not authorization. A contract defines observable behavior and obligations at an architectural boundary. A baseline is an identified repository revision.

## 4. Authority and governing contracts

Resolve owner-authorized instructions, root `AGENTS.md`, applicable nested instructions, approved architectural decisions, component specifications, file contracts, public interfaces and contribution standards in their established order. Conflicts MUST follow governance procedures. This specification does not authorize repository writes or supersede existing approved contracts. First-party implementation MUST follow the Safe Rust policy. Operational budgets MUST be explicit and resource-aware rather than arbitrary architectural ceilings.

---

## 5. Common semantic layer

Universal representations MUST express common identities, types, values, operations, effects, capabilities and source provenance without assuming all operations are classical or quantum. Domain-specific constraints belong to approved semantic extensions or domain representations.

---

## 6. Domain specialization

A domain extension MUST define its operation namespace, types, effects, validation, lowering and required capabilities. Quantum measurement, hardware timing and distributed communication MUST retain their distinct semantics. Do not encode them as ordinary pure arithmetic operations.

---

## 7. Extensible classification

Do not introduce a permanently closed domain enumeration merely to simplify dispatch. Where an existing closed representation is authoritative, changes require compatibility review. Unknown domains MUST be preserved where safe or rejected with explicit diagnostics.

---

## 8. Lowering boundary

Validate common semantics before specialization. Lowering MUST record required capabilities and preserve observable behavior. External format syntax belongs in its adapter, not the native AST. Target-specific mapping belongs downstream of canonical semantic representation.

---

## 9. Cross-domain composition

Define ownership transfer, synchronization, measurement feedback, effects and failure propagation at domain transitions. Specify units and numeric precision. Reject incompatible combinations before execution when they can be identified statically.

---

## 10. Acceptance

Test domain-independent operations across supported representations, extension registration, unknown domain handling, invalid compositions and semantic preservation during lowering. Record any domain-specific restriction with its technical justification and owner.


---

## 11. Architectural ownership and scope

Domain neutrality is a property of shared contracts, not a requirement that every component implement every computational model. A specialized component MAY restrict its supported operations according to its approved responsibilities. Such restrictions MUST NOT become universal language restrictions without an approved architectural decision.

| Concern | Responsible architectural layer |
|---|---|
| Source syntax and provenance | Native frontend or external format adapter |
| Meaning, typing and effects | Semantic analysis and approved semantic extensions |
| Portable semantic representation | Canonical ZUIR contracts |
| Domain-specific representation | Applicable canonical domain IR |
| Physical mapping and scheduling | Authorized target-specific passes |
| Execution and resource acquisition | Applicable runtime and hardware interfaces |

This table specifies intended responsibility boundaries, not proof that the corresponding implementation exists. Contributors MUST discover actual owners at the selected baseline, including nested instructions and public interfaces. Conflicting ownership MUST be resolved before introducing a second representation.

## 12. Domain admission procedure

Before proposing a new domain, the contributor MUST document its computational model, observable behavior, resource semantics, type and effect requirements, supported composition, validation rules and execution prerequisites. Identify existing common contracts that can express those requirements without modification. For each proposed change to a common contract, explain why an extension cannot express the requirement faithfully.

Admission MUST proceed through design review, compatibility assessment, security assessment and authorization under the applicable governance procedures. A domain proposal is not permission to implement a new subsystem. A rejected proposal MUST NOT be introduced indirectly through generic metadata or an unrelated backend.

## 13. Identity and namespace contracts

Every domain, operation, type and capability identity MUST use the applicable canonical identity mechanism. Namespaces MUST have identifiable ownership and collision handling. Display names, vendor labels and physical resource addresses MUST NOT substitute for semantic identity.

Registration MUST reject ambiguous duplicate definitions. Aliases MUST resolve unambiguously under the applicable version and scope. Identity allocation MUST NOT depend on incidental traversal order where stable identity is required. Serialized identities MUST preserve their meaning across supported readers; unresolved identities MUST produce explicit diagnostics or remain opaque under a documented preservation policy.

## 14. Type and value semantics

Common types MUST define their actual value sets, equality, conversion and representation obligations. Domain extensions MUST specify additional invariants rather than weaken common type guarantees. For example, a quantum resource reference is not a copyable classical value merely because both can be represented by an identifier. A hardware signal is not necessarily an instantaneous Boolean value.

Conversions MUST specify whether they are lossless, checked, approximate or forbidden. Precision, units, overflow, rounding and exceptional values MUST be explicit where relevant. A conversion that changes observable behavior requires a documented semantic rule; backend convenience alone is insufficient.

## 15. Operations, effects and control

An extensible operation contract MUST describe operands, results, parameters, attributes, regions or successors where applicable, effects, capability requirements and source provenance. The authoritative representation determines exact field names and types. Generic attributes MUST NOT bypass validation of mandatory semantic properties.

Effects MUST distinguish observable mutation, allocation, release, I/O, measurement, nondeterminism, synchronization and communication where applicable. An unknown effect MUST NOT be treated as purity. Optimization MAY reorder or eliminate an operation only when its effect and dependency contracts permit that transformation.

Control-flow validation MUST account for domain-specific restrictions, including measurement-dependent branching, timing constraints and distributed failure. A common control representation MUST NOT imply that every target supports dynamic control.

## 16. Resource and lifetime contracts

Resource identity, ownership, borrowing, aliasing, release and lifetime MUST be defined independently of physical placement. Symbolic or runtime-derived cardinalities MUST be validated against actual resource availability at the appropriate boundary. Resource requests MUST be checked for arithmetic overflow before allocation or reservation.

Operational limits MUST originate from explicit policy, discovered capabilities, representational constraints or available resources. A fixed machine word width is a representational property, not evidence of an arbitrary universal resource ceiling. Resource exhaustion MUST return an appropriate failure without silently truncating the program or corrupting state. Cancellation and partial acquisition MUST have documented cleanup behavior.

## 17. Domain-specific correctness obligations

| Domain | Required semantic distinctions | Example verification |
|---|---|---|
| Classical | Evaluation order, memory effects, numeric semantics | Reference evaluation and overflow cases |
| Quantum | State preparation, measurement, reset, non-cloning and channel semantics | Small reference circuits and effect preservation |
| Hybrid | Classical feedback and quantum resource lifetime | Measurement-dependent branch tests |
| Distributed | Message ordering, failure, consistency and ownership transfer | Partition and duplicate-delivery scenarios |
| AI and accelerators | Tensor shape, precision, layout and approximation | Shape rejection and tolerance-based comparison |
| Hardware description | Clock domains, timing and signal semantics | Timing and clock-crossing validation |
| Future domains | Explicitly declared computational and observational model | Domain-specific reference evidence |

These examples are illustrative, not a closed domain taxonomy or a claim of implemented support. Mathematical equivalence MUST use a justified domain-specific relation. Approximate equality MUST state its metric, tolerance and applicable assumptions.

## 18. Capability negotiation

A domain extension MUST declare required capabilities separately from target preferences. The capability owner MUST define discovery, version compatibility, parameter constraints and evidence freshness. Matching MUST distinguish supported, unsupported and unknown capabilities. Unknown MUST NOT be interpreted as supported.

If a target lacks a required capability, the system MUST reject the request or use an explicitly authorized alternative that preserves the declared semantics and policy. Emulation, approximation and remote execution MUST NOT be selected silently when they change observable guarantees, cost, privacy or resource use.

## 19. Lowering and verification checkpoints

Each lowering stage MUST identify its input and output contracts, supported operation set, preconditions, postconditions, diagnostic mapping and preservation obligations. A stage MUST reject invalid input before consuming it as verified representation. Verification evidence MUST be tied to the representation version and artifact identity.

Domain specialization MUST NOT introduce physical placement into a portable semantic contract. Target lowering MAY introduce target details in its own representation. If a transformation loses source provenance or cannot establish equivalence, it MUST report the limitation and follow the applicable acceptance policy.

## 20. Unknown extensions and version evolution

Readers MUST distinguish unknown optional metadata from unknown required semantics. Optional opaque data MAY be retained if size, integrity and security checks permit it. Unknown required semantics MUST block interpretation or execution until a compatible implementation is available.

Round-trip preservation MUST NOT be described as semantic understanding. Version changes MUST define compatibility, migration and rejection behavior. A migration MUST preserve required identities, effects and meaning or explicitly declare an incompatible change for approval. Never silently discard an extension to make an artifact load successfully.

## 21. Cross-domain composition procedure

For every composition boundary, identify the producer and consumer, exchanged values or resources, conversion rules, ownership transition, ordering constraints, capability requirements, failure behavior and cancellation semantics. Specify whether the transition is synchronous, asynchronous or conditional.

For example, quantum measurement produces a classical observation under the measurement contract; classical control consumes that observation only when it becomes available. The scheduler may determine legal timing but MUST NOT redefine the measurement result or its semantics. A distributed transfer MUST define whether ownership moves, is shared, or remains local; retry behavior MUST account for non-idempotent effects.

## 22. Security and isolation

Extension registration, parsing and execution MUST respect the applicable trust boundary. An extension identifier MUST NOT grant privileges. Capability requests MUST be checked against authorization and resource policy independently of semantic validity. Untrusted metadata MUST NOT trigger arbitrary code loading, network access or device acquisition.

Validation MUST account for malformed payloads, namespace collisions, excessive nesting, resource amplification and incompatible versions. First-party implementation MUST comply with Safe Rust requirements. Offline operation MUST remain possible where the declared domain and target permit it; unavailable external services MUST produce explicit diagnostics rather than hidden fallback.

## 23. File-level implementation contract

Before implementation, every affected file specification MUST identify its canonical owner, provided and consumed contracts, allowed dependencies, invariants, error behavior, resource policy, compatibility obligations and verification cases. Foundational identities, types and errors MUST be established before dependent operations and adapters, subject to the actual dependency graph.

A domain extension MUST NOT create local duplicates of common types merely to avoid an integration dependency. If an existing common contract is insufficient, record the deficiency and obtain the necessary design decision before implementation. Module registration and public exports MUST follow the applicable repository structure rules.

## 24. Evidence and review record

The following is an illustrative review record, not an approved serialization schema. Use the authoritative evidence format where one exists.

```yaml
domain_review:
  baseline: <immutable revision>
  assignment: <authorized scope>
  domain_identity: <canonical identity>
  common_contracts: []
  specialized_contracts: []
  ownership_evidence: []
  required_capabilities: []
  composition_boundaries: []
  compatibility_findings: []
  resource_and_security_findings: []
  verification_results: []
  unresolved_decisions: []
  disposition: <review outcome>
```

Each evidence item MUST identify the inspected artifact or executed check, relevant version, outcome and limitations. A missing check MUST be recorded as not performed, not passed. A proposed domain MUST NOT be described as implemented or production-ready solely because its design record is complete.

## 25. Verification matrix

| Requirement | Positive evidence | Negative evidence |
|---|---|---|
| Namespace integrity | Distinct registered extensions resolve | Duplicate or ambiguous identity rejected |
| Common representation | Valid operations retain meaning | Invalid operands or effects rejected |
| Capability matching | Compatible target selected | Missing or unknown requirement blocks execution |
| Composition | Valid transfer preserves ownership and ordering | Illegal alias or incompatible conversion rejected |
| Version handling | Supported round trip preserves required fields | Unknown required semantics cannot execute |
| Resource policy | Feasible symbolic request resolves | Overflow, exhaustion and cancellation handled |
| Lowering | Domain-specific equivalence evidence | Unsupported transformation fails explicitly |

Tests MUST cover applicable boundary conditions and regression cases. Test fixtures MUST NOT establish architectural ceilings. A skipped hardware test MUST identify its missing prerequisite; simulation evidence MUST NOT be represented as physical-device verification.

## 26. Acceptance gates

A domain-neutral design is ready for implementation only when ownership, semantic contracts, extension mechanisms, dependency direction, capability requirements, security and verification obligations are resolved or explicitly excluded from the authorized scope. A blocking ambiguity MUST prevent acceptance of the affected contract.

Implementation acceptance additionally requires applicable compilation, tests, integration checks and evidence of semantic preservation. Reviewers MUST distinguish design readiness, implementation readiness and production readiness. No gate may be weakened to obtain a passing result. Exceptions require the applicable authority and documented scope; this document grants none.

## 27. Maintenance and final declaration

Changes to shared semantics MUST trigger impact analysis across registered consumers and supported artifact versions. Maintain regression evidence for previously discovered domain coupling. Deprecation and migration MUST follow approved compatibility procedures. New computational domains MUST inherit the same governance, security and verification obligations.

Domain neutrality MUST preserve the ability to extend Zamani without imposing one computational model on all others. It MUST NOT erase meaningful domain distinctions, promise universal target support without evidence, or permit unverified semantics to enter execution.

End of `CONTRIBUTION/architecture/domain_neutrality.md`.
