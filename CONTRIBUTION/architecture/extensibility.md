# Zamani — Extensibility

## 1. Document identification

| Property | Value |
|---|---|
| Document | Extensibility |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/architecture/extensibility.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/architecture/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define safe, versioned evolution mechanisms for new domains, operations, targets, formats and components.

---

## 3. Normative terminology

MUST and MUST NOT establish mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission, not authorization. A contract defines observable behavior and obligations at an architectural boundary. A baseline is an identified repository revision.

## 4. Authority and governing contracts

Resolve owner-authorized instructions, root `AGENTS.md`, applicable nested instructions, approved architectural decisions, component specifications, file contracts, public interfaces and contribution standards in their established order. Conflicts MUST follow governance procedures. This specification does not authorize repository writes or supersede existing approved contracts. First-party implementation MUST follow the Safe Rust policy. Operational budgets MUST be explicit and resource-aware rather than arbitrary architectural ceilings.

---

## 5. Extension contract

Every extension MUST identify its namespace, version, owner, supported capabilities, data schema, validation rules, dependencies, lifecycle and compatibility policy. Registration MUST reject ambiguous identities and incompatible contracts.

---

## 6. Discovery and registration

Separate extension discovery from activation. Validate metadata before loading or invoking behavior. Do not grant filesystem, network or execution privileges merely because an extension is registered. Use approved capability and authorization boundaries.

---

## 7. Unknown extensions

Preserve opaque extension data when the format and security policy allow lossless transport. Reject execution when mandatory semantics are unknown. Distinguish optional annotations from required behavior; never silently discard required effects.

---

## 8. Version negotiation

Define compatible version ranges and migration rules. Do not infer compatibility from version ordering alone. Record the selected version and capability profile in reproducibility evidence. Preserve stable identities across compatible updates.

---

## 9. Resource isolation

Extension execution MUST honor invocation budgets, cancellation and isolation requirements. Registration capacity MUST be governed by available resources and policy, not arbitrary architectural counts. Report exhaustion and clean up partial registration.

---

## 10. Evolution procedure

Inspect existing extension mechanisms before adding another. Define the independent contract first, then adapters and consumers. Provide migration tests and rollback behavior. Changes to public extension contracts require compatibility review.

---

## 11. Acceptance

Test duplicate identity, malformed metadata, incompatible version, unknown required semantics, resource exhaustion and denied capabilities. Verify that adding a new supported extension does not require unrelated core modifications unless justified by an approved architectural decision.


---

## 12. Extension classification and ownership

| Class | Authoritative responsibility | Required verification |
|---|---|---|
| Language | Syntax and semantic contracts | Parsing, typing and lowering |
| Domain | Domain-specific semantics and invariants | Domain verifier and reference cases |
| Operation | Operands, results, effects and preconditions | Structural and semantic validation |
| Target | Capability descriptions and target lowering | Target conformance and unsupported capability rejection |
| Format | External representation and conversion | Round-trip and loss reporting |
| Runtime | Execution service contracts | Isolation, lifecycle and cancellation |
| Tooling | Development interfaces | Compatibility and failure isolation |

These classes are illustrative, not a closed enumeration. Each extension MUST identify the existing authoritative component that owns its semantics. A new extension MUST NOT establish a competing canonical identity, type system or intermediate representation merely to avoid integrating with an existing owner. Where ownership is unresolved, record the conflict and obtain an architectural decision before implementation.

## 13. Admission and baseline inspection

Before designing an extension, inspect the root and applicable nested AGENTS.md files, approved decisions, component designs, manifests, module exports, existing registries, consumers and verification facilities at an identified revision. Record inspected paths and unavailable material. Search for an existing contract that can represent the proposed functionality without modification. Compare reuse, adapter-based integration and core evolution against correctness, security, compatibility and maintenance obligations. Select the smallest justified architectural change; do not mistake an absent implementation for permission to invent a competing contract.

Admission requires a named owner, a demonstrated use case, a semantic contract, an integration path, a dependency analysis, a threat model, a compatibility plan and objective acceptance criteria. A proposed extension remains proposed until the applicable authority accepts it. Approval of design does not authorize implementation or publication.

## 14. Namespace and identity resolution

Use the canonical identity mechanism of the owning component. Separate stable identity from display names, aliases, implementation locations and version identifiers. Define normalization and equality according to the approved identity contract, including case sensitivity and encoding. Reject ambiguous aliases and collisions before activation. Never resolve a collision by silently replacing an existing registration. Namespace allocation and transfer MUST be authorized and traceable. Persist identity references without embedding process-local addresses or registry insertion order. Verify that registration order does not alter identity resolution unless ordering is an explicitly approved semantic property.

## 15. Descriptor contract

The following is a documentation record, not a new executable schema. Each field MUST be mapped to the existing owning contract or explicitly marked inapplicable with justification.

| Field | Required meaning |
|---|---|
| Identity and owner | Canonical identifier and accountable authority |
| Contract version | Semantic and representation compatibility information |
| Extension class | Responsibilities and forbidden responsibilities |
| Required capabilities | Mandatory capabilities and their constraints |
| Optional capabilities | Negotiable behavior and fallback semantics |
| Dependencies | Versioned contracts, direction and activation prerequisites |
| Effects | Observable state changes, I/O and nondeterminism |
| Resource requirements | Estimation, accounting and cancellation behavior |
| Validation | Structural, semantic and domain-specific checks |
| Trust requirements | Provenance, authorization and isolation policy |
| Lifecycle | Registration, activation, retirement and recovery |
| Compatibility | Migration, unknown-field and deprecation rules |
| Evidence | Baseline, conformance results and unresolved limitations |

Descriptors MUST be validated before their contents influence executable behavior. Metadata claims are not proof of capability, trustworthiness or conformance.

## 16. Lifecycle and atomicity

Discovery obtains candidate descriptors without executing extension behavior. Validation checks identity, schema, compatibility, provenance and dependency closure. Registration publishes a validated contract without granting execution permission. Activation resolves capabilities and authorization for a particular environment. Invocation binds a specific contract version and resource context. Deactivation stops admission of new invocations and resolves existing work according to the approved lifecycle policy. Retirement preserves required compatibility and audit information.

Each transition MUST define preconditions, observable outcomes, failure behavior and cleanup. A failed registration MUST leave the previously visible registry consistent. Concurrent readers MUST NOT observe partially validated entries. An activation failure MUST release acquired resources and MUST NOT invalidate unrelated active extensions. Retirement MUST NOT silently invalidate outstanding references; define draining, rejection or migration according to the owning contract. These lifecycle labels are conceptual and do not prescribe a new enum.

## 17. Dependency resolution

Construct the extension dependency graph from declared and discovered contract references, including optional dependencies that become active under selected capabilities. Detect unresolved references and cycles before activation. Distinguish runtime feedback from compile-time dependency cycles; a feedback path does not authorize circular source dependencies. Report the conflicting identities and constraints when resolution fails. Do not choose a different version silently to satisfy an incompatible dependency. Resolution MUST be reproducible for the same inputs, policy and available contracts, or explicitly record nondeterministic inputs. Independent identity, descriptor and validation contracts precede registry integration and consumers.

## 18. Semantic extension and lowering

An operation extension MUST specify operand and result constraints, effects, resource ownership, preconditions, postconditions, error semantics and any legal transformations. An extension that changes language meaning MUST enter the appropriate frontend and semantic-analysis contracts before lowering to canonical ZUIR. Domain-specific lowering MUST preserve the established universal semantics and enforce domain invariants. Target mapping, scheduling and device calibration MUST remain in their authoritative downstream components. Optimization MUST treat unknown required effects conservatively; it MUST NOT reorder, duplicate or eliminate operations without evidence of semantic validity. A representation that cannot express a required semantic property MUST reject the conversion or report an explicitly authorized loss, never fabricate equivalence.

## 19. Capability negotiation

Distinguish advertised, validated, available, authorized and selected capabilities. Evaluate mandatory requirements against actual target and runtime capabilities, including resource feasibility and policy. Optional behavior may be selected only when its fallback semantics are defined. An unavailable mandatory capability produces a structured incompatibility result; it MUST NOT silently select an approximation or a different computational model. Bind the negotiated profile to the invocation or artifact and revalidate when relevant capabilities change. A successful negotiation does not guarantee successful execution under later resource or hardware failures.

## 20. Domain-specific integration

Quantum extensions MUST preserve canonical qubit identities, measurement and classical-feedback semantics, and the separation of circuit meaning from routing, scheduling, noise, calibration and hardware execution. Classical extensions MUST specify numeric behavior, memory effects and applicable overflow and floating-point semantics. Distributed extensions MUST specify failure, ordering, retry and consistency assumptions. AI and accelerator extensions MUST declare model or device dependencies and numerical tolerances where applicable. HDL extensions MUST preserve timing and concurrency semantics through the appropriate domain contracts. These examples do not certify that the corresponding implementation exists. New domains MUST provide equivalent domain-specific verification rather than weakening universal invariants.

## 21. Trust and isolation

Treat external descriptors, serialized artifacts and extension output as untrusted input. Validate lengths, references, recursion, encoding and declared effects before use. Registration MUST NOT imply permission to execute native code, access credentials, contact external services or modify the repository. Enforce least privilege through existing capability and isolation mechanisms. First-party implementation follows Safe Rust; an extension mechanism MUST NOT become an indirect bypass for prohibited unsafe code. Dynamic loading, foreign execution and privileged adapters require applicable architectural and security authorization. If no approved isolation mechanism exists for a proposed extension, reject activation and report the missing prerequisite.

## 22. Resource accounting and cancellation

Account for descriptor parsing, dependency traversal, validation, activation, invocation, retained state and cleanup against the applicable resource context. Derive budgets from policy, caller constraints and available resources; do not introduce arbitrary global counts of extensions, versions, operations or domains. Representation bounds and hardware limits MUST be documented separately from operational budgets. Use checked arithmetic and report overflow distinctly from resource exhaustion. Cancellation MUST propagate to owned work, prevent new work where required and leave consistent state. A failed or cancelled invocation MUST report whether externally observable effects occurred and whether recovery is possible. Do not promise rollback for irreversible effects.

## 23. Compatibility and migration

Assess compatibility separately for source, semantic, API, artifact and execution contracts. Adding an optional field is compatible only if existing readers can safely interpret its absence and ignore its presence. Changing a required effect, identity meaning or invariant requires explicit compatibility analysis even when the serialized layout is unchanged. Define migration direction, preconditions, validation, provenance and failure recovery. Preserve original artifacts where authorized and avoid destructive in-place migration without an approved recovery strategy. Verify old-reader/new-writer and new-reader/old-writer combinations against the declared support matrix. Unsupported combinations MUST fail explicitly.

## 24. Offline operation and POCO-REAF

Portable artifacts MUST identify required extension contracts without depending on mutable remote registry state for their meaning. Record selected versions, integrity evidence and capability requirements. Offline execution MUST be possible when the required authorized artifacts, dependencies and capabilities are locally available; missing prerequisites MUST be reported without silent network access. Target-specific materialization may occur through approved mechanisms without changing portable program semantics. Long-term readability requires documented representations and migration paths, not a claim that every future device can execute every extension.

## 25. File-level implementation obligations

For each proposed file, identify its path, owner, purpose, public contract, canonical imported types, allowed dependencies, forbidden dependencies, configuration, errors, resource accounting, concurrency assumptions, cancellation, serialization obligations, tests and integration consumers. Implement independent contracts before registries, adapters and orchestration. Do not create speculative placeholder modules to satisfy an inventory. A file is not complete merely because it compiles; verify its contract and integration obligations. Changes discovered during integration MUST follow authorized correction procedures rather than silently redefining foundational contracts.

## 26. Conformance verification matrix

| Scenario | Required observable result |
|---|---|
| Duplicate identity | Reject without replacing existing registration |
| Malformed descriptor | Structured validation failure; no activation |
| Missing mandatory dependency | Identify unresolved contract; no partial activation |
| Dependency cycle | Report cycle; preserve registry consistency |
| Unknown required effect | Reject execution or semantic transformation |
| Unknown optional annotation | Preserve or report loss under approved policy |
| Incompatible version | Explicit compatibility failure |
| Denied capability | No privileged effect |
| Exhausted budget | Resource-specific failure and cleanup |
| Cancellation during activation | No partially visible active extension |
| Concurrent registration | Consistent identity resolution |
| Offline missing dependency | Explicit missing prerequisite; no unauthorized fetch |
| Compatible migration | Preserved semantics and recorded provenance |
| Incompatible target | No silent approximation |
| New supported extension | No unrelated core changes without approved justification |

Each test MUST identify the baseline, input, expected outcome, actual outcome and evidence location. Tests MUST exercise the authoritative interfaces rather than only a mock registry. Where hardware or external services are unavailable, distinguish simulated conformance from actual target verification. Do not weaken assertions or disable mandatory checks to obtain a passing result.

## 27. Acceptance gates and evidence

Design acceptance requires resolved ownership, dependency direction, semantic contract, threat model, compatibility policy and file-level integration plan. Implementation acceptance requires authorized changes, independent-contract verification, positive and negative conformance cases, resource and cancellation evidence, and integration results. Release acceptance additionally requires applicable artifact compatibility, provenance, security and target verification. A blocked or unexecuted check MUST remain visible and MUST NOT be recorded as passed.

The extension review record MUST identify the repository revision, extension identity, affected paths, governing decisions, selected capabilities, dependency closure, verification commands and results, evidence locations, unresolved risks and reviewer disposition. This record is illustrative documentation and does not establish a new serialization format or approval mechanism.

## 28. Maintenance and retirement

Reassess extension contracts when their owning component, dependency, capability profile, trust policy or supported format changes. Deprecation MUST identify affected consumers, migration options and compatibility consequences. Retirement requires authorization and evidence that applicable retention and migration obligations are satisfied. Security revocation may restrict activation according to approved policy without silently changing artifact semantics. Preserve historical contract descriptions needed for interpreting retained artifacts. Escalate unresolved architectural conflicts through governance rather than creating undocumented exceptions.

## 29. Final declaration

Extensibility is the ability to admit new verified behavior through stable, governed contracts. It does not authorize arbitrary code execution, semantic weakening, duplicated ownership or unlimited resource consumption. Every extension MUST preserve the engineering constitution, POCO-REAF obligations and the invariants of its owning computational domain.

End of `CONTRIBUTION/architecture/extensibility.md`.
