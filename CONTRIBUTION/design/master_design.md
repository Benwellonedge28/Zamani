# Zamani — Master Design

## 1. Document identification

| Property | Value |
|---|---|
| Document | Master Design |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/design/master_design.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/design/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define the authoritative ecosystem architecture without confusing aspirations with delivered capabilities.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve owner instructions, root and nested AGENTS.md, approved decisions, component specifications, file contracts and compatibility obligations in their established hierarchy. Follow governance conflict resolution. This specification does not authorize implementation or repository changes.

---

## 5. Architecture inventory

Identify actual crates, modules, tools, external systems, artifacts and owners at the pinned revision. Record planned components separately. Provide directory trees and a mapping from architectural responsibility to implementation path; reconcile every mismatch.

---

## 6. Semantic pipeline

Describe source, syntax, semantic model, ZUIR, domain IR, target IR, backend and execution boundaries. Specify verification at each transformation. Preserve meaning and provenance; physical scheduling and provider details belong downstream, not in native AST.

---

## 7. Cross-cutting architecture

Define identity ownership, capability negotiation, security trust boundaries, resource policy, cancellation, compatibility, serialization and failure propagation. Explain which component owns each decision and how consumers obtain it.

---

## 8. Evolution

Document migration and interoperability strategies, version negotiation, unsupported targets and architectural decisions. POCO-REAF is a goal; record translation or runtime requirements rather than promise universal native execution.

---

## 9. Evidence

Require a responsibility matrix, dependency graph, artifact lifecycle, threat model, verification map and open-decision register. Review representative end-to-end flows including invalid inputs and unsupported capabilities.

## 10. Integration and evidence

Record the pinned repository revision, applicable instructions, affected contracts, review decisions and verification results. Preserve POCO-REAF, Safe Rust and configurable or negotiated resource budgets. Report unavailable evidence explicitly.

## 11. Prohibited practices

- Inventing repository state or claiming unexecuted verification.
- Introducing arbitrary architectural ceilings or unauthorized source changes.
- Treating planned capabilities as implemented or bypassing approved boundaries.

## 12. Acceptance and maintenance

The responsible reviewer MUST confirm every applicable requirement above against the relevant contract and evidence. Record failures and blockers before dependent work. Maintain this specification through authorized amendments and assess affected consumers whenever it changes.

---

## 13. Repository evidence and design authority

This extension is a proposed contribution standard, not approval of a new ecosystem architecture. Evidence inspected at commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee` includes `src/lib.rs`, the design requirements in `AGENTS.md`, and the proposed Danga master design. Inspection of these files does not establish that all declared modules compile or that all proposed capabilities exist.

A master design MUST identify its baseline commit, scope, accountable owner, approval state, governing decisions, superseded revisions and affected consumers. Resolve nested instructions for every affected subtree. An approved master design constrains subordinate specifications but does not override the engineering constitution or authorize implementation. Conflicting approved contracts MUST be escalated through governance before dependent work begins.

## 14. Mandatory architecture package

The author MUST deliver the following mutually consistent views. A diagram alone is insufficient.

| View | Required content | Acceptance evidence |
|---|---|---|
| Context | Actors, external systems, trust and ownership boundaries | Every external interaction has an owner and authorization policy |
| Logical | Components, responsibilities, non-responsibilities, canonical contracts | No competing semantic authority |
| Physical | Actual and proposed crates, directories, nested directories, files and module paths | Pinned inventory and explicit reconciliation |
| Dependency | Typed edges, feature predicates, build and runtime relationships | No unauthorized reverse dependency or unresolved build cycle |
| Behavioral | Success, failure, cancellation, recovery and concurrency flows | Defined state transitions and terminal outcomes |
| Data | Identities, schemas, units, provenance, retention and migration | Canonical encoding and version contracts |
| Deployment | Supported targets, adapters, isolation and capability negotiation | Explicit compatibility and unsupported cases |
| Assurance | Threat model, invariants, verification methods and acceptance criteria | Requirement-to-evidence mapping |
| Evolution | Migration, deprecation, extension and preservation | Consumer impact and rollback strategy |

Every view MUST distinguish observed, proposed, approved, implemented and verified facts. An observed module declaration is not evidence of a working implementation.

## 15. Ecosystem responsibility baseline

The following logical ownership is grounded in the inspected library composition root. It MUST be reconciled against actual subordinate contracts before implementation.

| Namespace | Responsibility | Prohibited ownership expansion |
|---|---|---|
| `frontend` | Native source processing and frontend contracts | Physical target decisions |
| `compiler` | Compilation coordination and target-independent planning | Duplicate domain semantics |
| `zuir` | Universal IR boundary | Provider execution and credentials |
| `classical`, `quantum`, `hdl`, `ai`, `hybrid` | Respective computational-domain contracts | Unapproved replacement of universal semantics |
| `distributed` | Distributed computation infrastructure | Implicit ownership of every domain's semantics |
| `backend` | Target-specific artifact generation | Native source interpretation |
| `zhal` | Physical hardware abstraction and integration | Reinterpretation of program intent |
| `zur` | Runtime orchestration and execution | Unverified semantic changes |
| `stdlib` | Shared language and platform contracts | Hidden provider coupling |
| `zamani_project_config` | Project configuration | Undeclared operational effects |
| Danga (proposed separate crate) | Software lifecycle orchestration | Compiler semantic duplication |

Danga's proposed workspace membership MUST NOT be represented as registered until the actual Cargo manifests and build graph establish it. The master design MUST reconcile manifest ownership, toolchain adapters and artifact interfaces with the existing project configuration component before authorizing integration.

## 16. Semantic transformation contracts

For each supported compilation route, specify the source representation, target representation, transformation owner, semantic preconditions, preserved observables, permitted refinements, required capabilities, failure outcomes and verification procedure. Do not require all computational domains to use an identical physical execution model.

The native frontend MUST preserve source intent independently of backend topology. Universal and domain representations MUST expose semantic requirements without encoding arbitrary device capacities. Target lowering MUST explicitly negotiate implementation capabilities. Physical scheduling, routing and provider integration MUST occur at their authorized boundaries. Unsupported required semantics MUST fail explicitly; no silent approximation is permitted. Approximate transformations require a declared error model, acceptance tolerance and authorization appropriate to the program contract.

For hybrid execution, specify classical/quantum or other domain exchange types, ordering, synchronization, measurement or observation semantics, ownership transfer, failure propagation and recovery boundaries. A master design MUST not assume that every operation is reversible, replayable or deterministic.

## 17. Dependency and integration procedure

1. Inventory actual manifests, module declarations, re-exports, feature predicates, generated sources and external interfaces at the baseline.
2. Map each node to its authoritative owner and subordinate specification. Mark unresolved paths and missing files explicitly.
3. Classify each edge as build, type, semantic, runtime, data, configuration or external effect. Record direction and conditions.
4. Validate build dependency acyclicity. For legitimate runtime feedback loops, specify the protocol, state ownership, termination or cancellation and deadlock prevention.
5. Identify shared foundational contracts; extract them only when ownership and compatibility justify it. Never introduce a generic shared dumping ground to conceal cycles.
6. Establish independent-file-first implementation order from the actual graph, including verification and integration dependencies.
7. Review every changed public interface against existing consumers. Record migration requirements and blocking decisions.

The graph MUST distinguish a public alias from a second implementation and a proposed dependency from an existing one. A graph traversal MUST use checked resource accounting and cancellation when operating on untrusted or large inputs. No arbitrary ecosystem-wide depth or node ceiling is authorized.

## 18. Cross-cutting decision ownership

| Concern | Master design obligation |
|---|---|
| Identity | Define scope, equality, canonical owner, lifetime, collision handling and persistence; do not equate AST, IR, physical device and runtime identities |
| Resources | Identify policy owner, admission, reservation, consumption, release, exhaustion and nested budget propagation |
| Configuration | Define precedence, validation, provenance, trust constraints and distinction between absent, unknown and denied |
| Capabilities | Define discovery, negotiation, required versus optional semantics and unsupported outcomes |
| Errors | Define typed failure boundaries, diagnostic provenance, redaction, retry eligibility and preservation of causes |
| Concurrency | Define state ownership, ordering, synchronization, cancellation and publication guarantees |
| Security | Identify trust roots, effect authorization, isolation, dependency review and secret handling |
| Persistence | Define versioned schemas, canonical bytes, migration, integrity and recovery |

Each concern MUST have a named responsible component and a consumer contract. Cross-cutting policy MUST not be implemented independently by every consumer where an approved shared authority exists. Conversely, shared policy MUST NOT erase domain-specific invariants.

## 19. Resource and portability architecture

Distinguish semantic requirements, representation bounds, physical capacity and operational policy. A finite integer representation is not an arbitrary architectural ceiling; overflow behavior and migration implications MUST be documented. Operational limits MUST be configurable or negotiated, validated and propagated to consumers. An absent policy limit does not authorize unchecked allocation or indefinite execution.

For each execution route identify resource units, accounting authority, reservation lifetime, cancellation points, partial-result rules and exhaustion outcomes. Large graphs, artifacts and datasets require streaming or partitioning where justified. Distributed work requires aggregate accounting and explicit behavior when a worker disappears or reports inconsistent consumption.

POCO-REAF requires preservation of specified semantics across compatible realizations, not identical machine code or unlimited physical resources. Document whether portability uses a stable artifact, interpreter, recompilation, translation or emulation; identify required versions and capability constraints. Never promise execution on incompatible hardware.

## 20. Security and lifecycle architecture

The master design MUST map every external effect to an authorization boundary, including network discovery, filesystem writes, process execution, package publication and provider submission. Design-only approval does not authorize those effects. Safe Rust is the default binding implementation policy; exceptions, if permitted by governing authority, require separate explicit approval and audit. Dependency safety cannot be inferred from crate-level lint attributes alone.

For Danga, the inspected proposed design explicitly separates local trust, effect authorization, resource reservation, execution, verification and transactional publication. Preserve these distinctions in subordinate designs; do not claim their implementation from the proposal. Offline operation, trust freshness, artifact integrity and remote authorization requirements MUST be specified per operation. Secrets MUST NOT enter diagnostics, cache keys or persistent manifests in plaintext.

Define lifecycle states and legal transitions for each persistent artifact. Specify how interrupted writes are detected, what can be rolled back, what external effects cannot be undone and how partial results are identified. Successful publication MUST follow required verification, not merely process completion.

## 21. Architecture review scenarios

The master design MUST include end-to-end traces for applicable scenarios, with responsible components, input and output contracts, policy decisions and expected terminal outcomes.

| Scenario | Required evidence |
|---|---|
| Valid source to compatible target | Semantic preservation at each declared boundary |
| Malformed source or artifact | Typed rejection before unsafe or unauthorized effects |
| Unsupported required capability | Explicit failure without silent semantic substitution |
| Resource exhaustion | Correct accounting, cleanup and no false success |
| Cancellation during execution | Propagation, documented partial state and release |
| Provider or worker failure | Recovery only where safe; no duplicate irreversible effects |
| Offline package/build operation | No network effects; explicit missing dependency or stale trust outcome |
| Older persisted schema | Supported migration or explicit incompatibility |
| New computational domain | Extension through approved contracts without modifying unrelated semantics |
| Conflicting subordinate design | Escalation and blocked dependent implementation |

Scenario applicability MUST be justified. Test plans MUST specify fixtures, expected observations, oracle and reproducibility conditions; a scenario description alone is not executed verification.

## 22. Requirement traceability and readiness

Assign stable requirement identifiers using the approved project convention. Each requirement MUST map to its authority, owner, subordinate specification, affected source paths, verification method, acceptance criterion and evidence status. Proposed record fields are illustrative until an approved schema exists.

A master design is ready for approval only when the inventory is reconciled, ownership and dependency decisions are closed, affected contracts agree, required resource and security policies are defined, migration is feasible and verification plans are objective. Implementation readiness additionally requires approved subordinate and file-level contracts for the selected scope. Production readiness requires executed evidence; approval of this document is insufficient.

Unresolved decisions MUST identify affected requirements, alternatives, accountable decision authority and dependent work that remains blocked. Nonblocking future enhancements MUST be distinguished from missing mandatory behavior. No contributor may silently choose an architectural alternative merely to finish an assignment.

## 23. Change control and preservation

A master design amendment MUST identify the prior baseline, changed requirements, rationale, affected consumers, compatibility impact, migration sequence, verification obligations and approval authority. Preserve historical versions and decision records. Reassess subordinate specifications before implementation and update them through authorized changes rather than allowing contradictory contracts to coexist.

The design MUST specify how source, schemas, toolchain identity, artifacts and verification evidence can be preserved and interpreted over time. Preservation must not depend on an undocumented vendor service or an assumed permanent network connection. Cryptographic algorithm evolution and schema migration require explicit version and trust policies.

## 24. Final acceptance checklist

- [ ] Baseline and governing instructions verified for the full affected scope.
- [ ] Actual and proposed architecture inventories separated and reconciled.
- [ ] Every component has a canonical owner and explicit non-responsibilities.
- [ ] All required views and cross-cutting contracts agree.
- [ ] Dependency graph and independent-file-first sequence reviewed.
- [ ] No arbitrary architectural limits, unchecked resource assumptions or unauthorized effects.
- [ ] Compatibility, security, failure and recovery behavior specified.
- [ ] Requirements traceable to objective acceptance evidence.
- [ ] Blocking decisions resolved by the appropriate authority.
- [ ] Approval state and unexecuted verification reported accurately.

## 25. Final declaration

The master design is the coordinated engineering baseline for subordinate designs, not a substitute for them. Contributors MUST preserve canonical ownership, Safe Rust, semantic integrity, resource-aware scalability and POCO-REAF throughout the lifecycle. No planned feature, illustrative interface or unexecuted test may be reported as implemented or verified. Where evidence or authority is missing, dependent implementation remains blocked until the deficiency is resolved.
