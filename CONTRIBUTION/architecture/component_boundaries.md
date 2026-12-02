# Zamani — Component Boundaries

## 1. Document identification

| Property | Value |
|---|---|
| Document | Component Boundaries |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/architecture/component_boundaries.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/architecture/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define ownership and integration requirements that prevent overlapping responsibilities and hidden coupling.

---

## 3. Normative terminology

MUST and MUST NOT establish mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission, not authorization. A contract defines observable behavior and obligations at an architectural boundary. A baseline is an identified repository revision.

## 4. Authority and governing contracts

Resolve owner-authorized instructions, root `AGENTS.md`, applicable nested instructions, approved architectural decisions, component specifications, file contracts, public interfaces and contribution standards in their established order. Conflicts MUST follow governance procedures. This specification does not authorize repository writes or supersede existing approved contracts. First-party implementation MUST follow the Safe Rust policy. Operational budgets MUST be explicit and resource-aware rather than arbitrary architectural ceilings.

---

## 5. Boundary inventory

For each affected component record its canonical path, governing design, owned concepts, public interfaces, dependencies and consumers. Verify actual paths at the pinned revision. Planned components MUST be distinguished from implemented ones.

---

## 6. Ownership matrix

| Concern | Intended architectural owner |
|---|---|
| Source syntax | Frontend |
| Meaning and typing | Semantic analysis |
| Portable semantic representation | Approved canonical IR |
| Quantum operation semantics | Quantum IR |
| Physical placement | Routing |
| Execution timing | Scheduling |
| Noise characterization | ZQN |
| Recovery orchestration | Resilience |
| Package and build orchestration | Danga |

This matrix describes design responsibilities; actual interfaces MUST be verified before integration.

---

## 7. Interface contracts

Specify input and output types, identity ownership, units, preconditions, postconditions, errors, resource accounting, cancellation and versioning. Define who owns buffers and external handles. Consumers MUST NOT access private internal state to bypass contracts.

---

## 8. Cross-component coordination

Use explicit requests and results or approved events. A coordinator MAY invoke routing, scheduling and recovery but MUST NOT duplicate their algorithms. Define feedback loops with termination or cancellation policy, state ownership and failure propagation.

---

## 9. Boundary changes

Inventory consumers, identify compatibility effects and obtain applicable architectural approval before moving ownership. Provide migration or adapters when necessary. Do not create competing canonical interfaces during incremental integration.

---

## 10. Acceptance

Verify contract tests at both sides of the boundary, malformed inputs, unavailable capabilities and cancellation. Confirm dependency direction and absence of unauthorized private access. Record unresolved interfaces as blockers rather than inventing signatures.


---

## 11. Boundary classification and discovery

Before designing or changing a boundary, the contributor MUST inspect the applicable module declarations, manifests, public exports, implementation files, tests and governing specifications at an identified revision. A directory name is not evidence of ownership. Classify each boundary as semantic, execution, resource, trust, persistence, deployment or presentation; multiple classifications MAY apply. Record whether the boundary exists, is proposed, is partially implemented or is deprecated. A proposed interface MUST NOT be presented as an existing API.

## 12. Ownership resolution procedure

For each concept, identify its authoritative definition, mutation authority, validation authority and consumers. These roles MAY be separated, but there MUST be exactly one authoritative interpretation for a given semantic scope and version. Where two components claim ownership, record the competing definitions and affected consumers; stop the conflicting integration until the applicable governance decision is resolved. Do not resolve the conflict by silently selecting whichever implementation is easier to import.

An adapter MAY translate an identity into an external representation. It MUST retain the mapping scope, detect collisions and reject unrepresentable values. An adapter MUST NOT establish a second canonical identity system.

## 13. Compiler stage boundaries

| Stage | Owns | MUST NOT own |
|---|---|---|
| Lexer | Tokenization and lexical diagnostics | Type resolution or execution |
| Parser | Syntax recognition and recovery | Target placement or semantic optimization |
| Native AST | Source-level structure and provenance | Physical hardware assignments |
| Semantic analysis | Meaning, binding, typing and semantic obligations | Backend-specific instruction selection |
| ZUIR | Approved portable semantic representation | Provider credentials or live device state |
| Domain lowering | Translation into approved domain representations | Silent alteration of source semantics |
| Optimization | Verified transformations under declared assumptions | Unapproved semantic changes |
| Backend | Target-specific lowering and artifact production | Redefinition of language semantics |

These are responsibility contracts, not assertions about the existence of particular Rust modules. Each lowering boundary MUST specify representability, preserved invariants, unsupported constructs, diagnostic provenance and verification obligations. A failed lowering MUST NOT silently omit operations. A target limitation MUST be reported as a target limitation rather than rewritten as a universal language restriction.

## 14. Quantum subsystem boundaries

| Subsystem | Owns | Consumes or delegates |
|---|---|---|
| Quantum frontend | External format interpretation and translation | Canonical quantum IR validation |
| Quantum IR | Quantum program semantics and canonical identities | Target capabilities through explicit contracts |
| Algorithms | Algorithm construction and algorithm-specific objectives | Execution and optimization interfaces |
| Error correction | Code, syndrome and decoder semantics | Hardware and scheduling constraints |
| ZQN | Noise models, uncertainty and characterization | Calibration evidence and simulation interfaces |
| Hardware | Device capabilities, topology and provider interaction | Approved job and execution contracts |
| Routing | Logical-to-physical mapping and routing transformations | Hardware topology and IR |
| Scheduling | Timing, ordering and resource reservations | Routing output and target constraints |
| Resilience | Detection, diagnosis and recovery coordination | Routing, scheduling, QEC and execution services |
| Simulation | Model-based execution and observations | IR and noise models |
| Benchmarking | Experiment protocols, observations and statistical analysis | Execution and simulation services |

The quantum IR MUST NOT become a provider-specific job description. Routing MUST NOT silently change logical operation semantics. Scheduling MUST NOT assume ownership of canonical qubit identities. ZQN MUST distinguish measured calibration data from assumed noise models. Resilience MUST request transformations through their owners rather than reproduce their algorithms. Simulation results MUST NOT be represented as physical hardware measurements.

## 15. Classical, hybrid and future domains

Classical computation owns its approved domain semantics, not the universal language definition. Hybrid coordination MUST declare data dependencies, synchronization, measurement feedback and failure propagation across domain boundaries. Cross-domain conversion MUST specify precision, units, representation, lifetime and unsupported cases. Future domains MUST be integrated through approved extension and capability contracts; existing domain implementations MUST NOT be made mandatory dependencies of the universal frontend merely to accommodate a new domain.

## 16. Runtime and hardware separation

Runtime execution owns invocation state, resource acquisition and execution lifecycle under approved contracts. Hardware adapters own translation to provider or device operations and their observable results. The compiler MUST NOT depend on live runtime sessions to establish portable semantics. Runtime policy MUST NOT silently redefine compiled semantics. Device discovery, authentication, queueing and calibration availability MUST be treated as fallible operations. A missing device capability MUST produce a typed or otherwise contract-defined failure before incompatible execution.

## 17. Danga and development tooling

Danga owns package and build orchestration according to its approved design. It MUST invoke compiler functionality through supported interfaces rather than duplicate parsing, semantic analysis or target lowering. Registry, cache and package-resolution decisions MUST remain distinguishable from language semantics. Language servers, debuggers and formatters MUST consume authoritative syntax, diagnostic and execution contracts where applicable. A tooling-specific approximation MUST be labelled and MUST NOT become a competing semantic authority. The existence of these responsibilities does not establish that the corresponding features are implemented.

## 18. Boundary contract register

Every proposed or modified boundary MUST have an identifiable contract record. The following is an illustrative documentation schema, not an approved wire format:

```yaml
boundary:
  id: <stable contract reference>
  baseline: <repository revision>
  provider: <authoritative component>
  consumers: [<verified consumer>]
  governing_contract: <approved reference>
  inputs: <types, units, validation and ownership>
  outputs: <types, guarantees and provenance>
  failures: <error taxonomy and retry conditions>
  effects: <mutation, I/O and external effects>
  resources: <budget source and accounting>
  cancellation: <safe interruption and cleanup>
  compatibility: <version and migration policy>
  verification: <test or proof references>
  unresolved: []
```

A record MUST identify actual source locations when implementation exists. Unresolved signatures, ownership conflicts and missing verification MUST be recorded explicitly. A completed record is not itself proof that implementation conforms.

## 19. Resource, lifetime and concurrency contracts

The allocating component MUST declare who releases resources and when ownership transfers. Borrowed data MUST NOT outlive its owner. Shared state MUST identify its synchronization and mutation authority. Resource budgets MUST be obtained from approved policy, caller context or discovered capacity; arbitrary fixed architectural ceilings are prohibited. Exhaustion MUST be distinguishable from invalid input and unsupported capability. Cancellation MUST define the disposition of partial results, outstanding reservations and external operations. A timeout MUST NOT be treated as proof that a remote operation never occurred.

## 20. Trust and security boundaries

Every crossing from untrusted input, external provider, package, plugin or persisted artifact MUST identify validation and authorization responsibilities. Consumers MUST NOT assume that upstream parsing establishes trust. Authentication, authorization and technical capability MUST remain separate. Credentials MUST NOT be embedded in semantic representations, diagnostics or evidence records. External effects MUST be authorized at the boundary that performs them. First-party code MUST comply with the governing Safe Rust policy; an exception MUST follow the applicable approval procedure.

## 21. Dependency and integration procedure

1. Pin the baseline and resolve applicable instructions.
2. Inventory providers, consumers and transitive dependencies, including feature-dependent edges.
3. Identify the canonical owner and the smallest necessary public contract.
4. Resolve ownership and dependency conflicts before implementation.
5. Establish independent foundational contracts before dependent files.
6. Implement and verify each authorized file against its contract.
7. Integrate through approved exports and adapters; verify both sides.
8. Recheck the dependency graph and record residual risks.

A circular runtime interaction is not necessarily a circular compile-time dependency. Feedback MUST nevertheless have explicit state ownership, progress or cancellation conditions and failure handling. Moving a dependency behind an interface MUST NOT conceal an unauthorized architectural dependency.

## 22. Compatibility and boundary migration

A boundary change MUST identify affected callers, persisted representations, feature combinations and external integrations. Classify changes as compatible, conditionally compatible or breaking under the applicable contract. Provide a migration sequence with verification and rollback or recovery conditions. Temporary adapters MUST have an identified owner and removal condition. During migration, the authoritative semantic owner MUST remain unambiguous. Unknown extension data MUST be preserved or rejected according to the approved format contract, never silently discarded.

## 23. Verification matrix

| Condition | Required evidence |
|---|---|
| Canonical ownership | Definition and consumer references; collision or mapping tests where relevant |
| Valid interaction | Provider and consumer contract tests |
| Invalid input | Rejection without unauthorized mutation |
| Missing capability | Explicit unsupported-capability outcome |
| Resource exhaustion | Bounded failure and cleanup evidence |
| Cancellation | Defined partial-result and reservation disposition |
| Dependency direction | Manifest, module and feature graph inspection |
| Semantic translation | Equivalence evidence under declared assumptions |
| Compatibility | Applicable version and migration tests |
| External failure | Error propagation and retry/idempotency evidence |

Verification MUST distinguish executed checks from planned checks. A skipped or unavailable check MUST NOT be reported as passed. Documentation-only assignments MUST NOT modify executable tests or enforcement configuration without separate authorization.

## 24. Acceptance and escalation

A boundary is design-ready only when ownership, interfaces, dependencies, effects, resources, errors, compatibility and verification obligations are resolved or explicitly excluded by an authorized decision. Implementation-ready status additionally requires approved file-level contracts and dependency availability. Integration acceptance requires actual verification evidence at the relevant baseline. Conflicting ownership, unknown semantics, missing authorization or unverifiable mandatory invariants MUST block affected acceptance. Unrelated authorized work MAY continue if it does not depend on the blocked boundary.

## 25. Maintenance and final declaration

Boundary records MUST be reviewed when ownership, public interfaces, features, persistence formats, trust assumptions or resource policies change. Reviewers MUST compare the proposed change against actual consumers and applicable governance. This specification supplements, and does not supersede, the engineering constitution, approved architectural decisions or component contracts. No component MAY claim authority solely because it can technically access another component's state.

End of `CONTRIBUTION/architecture/component_boundaries.md`.
