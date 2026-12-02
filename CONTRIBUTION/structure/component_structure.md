# Zamani — Component Structure

## 1. Document identification

| Property | Value |
|---|---|
| Document | Component Structure |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/structure/component_structure.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/structure/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Organize logical subsystems around single ownership and explicit contracts.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope. A baseline is an identified repository revision.

## 4. Authority and scope

Resolve applicable owner instructions, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility obligations in the established hierarchy. Follow governance conflict resolution. Preserve POCO-REAF, Safe Rust and explicit resource-aware policies. This document does not authorize repository modifications.

---

## 5. Component identity

Record canonical path, responsibility, governing design, inputs, outputs, owned identities, dependencies and consumers. Distinguish logical components from physical crates.

---

## 6. Boundary design

Keep semantic models separate from target-specific execution. Quantum IR owns operation meaning; routing owns placement; scheduling owns timing; noise and resilience remain separate concerns, subject to approved component contracts.

---

## 7. Internal decomposition

Separate foundational types, policies, algorithms, adapters and verification where justified by cohesion. Do not require identical directory trees for unrelated components.

---

## 8. Integration order

Construct dependency graph, identify independent files, define contracts and implement in dependency order. Cycles require architectural resolution rather than duplicated canonical types.

---

## 9. Integration and evidence

Record the pinned commit, affected paths, applicable instructions, owning contracts, proposed structural changes, consumer impact and verification results. Resolve missing or contradictory contracts before dependent implementation. Distinguish observed repository state from proposed organization.

## 10. Prohibited practices

- Inventing repository paths or claiming unread files were inspected.
- Bypassing ownership or visibility boundaries to make compilation succeed.
- Introducing arbitrary architectural limits or unauthorized source changes.
- Treating planned structures or unexecuted checks as completed implementation.

## 11. Acceptance criteria

The reviewer MUST verify each requirement above against the affected paths and governing contracts. Record pass, fail, blocked or not applicable with supporting evidence for each requirement. Unresolved mandatory failures block acceptance. Documentation review does not substitute for compilation or runtime verification where those checks are required.

## 12. Maintenance

Update this specification through the established governance process when approved structural contracts change. Preserve traceability, compatibility and the long-term POCO-REAF objective.

---

## 13. Repository-derived structural baseline

At inspected commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, `src/lib.rs` declares frontend, compiler, zuir, classical, quantum, hdl, ai, hybrid, distributed, backend, zhal, zur, stdlib and zamani_project_config. These declarations establish namespace intent, not proof that every child compiles or is complete. The library root forbids unsafe code and owns composition and package version access, not computational algorithms. `src/quantum/mod.rs` documents a separate quantum composition boundary and canonical quantum IR. The root manifest and Danga design inspected at the same revision establish a proposed independent Danga package, not an existing registered workspace member. Contributors MUST refresh these observations against their own assignment baseline.

## 14. Component admission procedure

Before proposing a component, identify the capability being introduced, search existing owners and their nested instructions, inspect consumers and document why extension of an existing owner is insufficient. Compare at least the applicable alternatives: existing file, new module, nested subsystem, independent package or external adapter. Select the smallest cohesive boundary that preserves semantic ownership and security. A new crate requires a separately justified package and build boundary; a directory alone does not establish one. Record the decision and obtain applicable approval before creating executable files. Unresolved ownership conflicts block admission.

## 15. Structural inventory contract

Each significant component MUST maintain an approved inventory covering every planned and existing file within its responsibility. Record exact case-sensitive paths, file kind, owning subsystem, primary responsibility, governing specification, implementation state, direct prerequisites, consumers, visibility, verification obligations and migration implications. Classify each entry as observed, proposed, implemented, partially implemented, experimental, unsupported or deprecated as applicable; distinguish existence from verified behavior. An observed file may still lack implementation evidence. Missing paths and inaccessible files MUST be reported separately. Inventory changes require impact review; a directory listing is not a content inspection.

## 16. Decomposition and placement decisions

| Responsibility | Candidate placement | Required justification |
|---|---|---|
| Canonical identities and values | Foundational owner | Stable semantics and independent dependencies |
| Algorithms | Cohesive algorithm module | Mathematical contract and resource complexity |
| Policy | Policy module | Explicit decision inputs and authority |
| External integration | Adapter boundary | Trust, translation and failure contracts |
| Validation | Owning semantic boundary | Invariants and invalid-input behavior |
| Verification | Independent checker where feasible | Evidence and independence from implementation |
| Serialization | Representation boundary | Versioning and canonical round trips |
| Composition | Module root or approved facade | Explicit declarations and controlled exports |

These placements are candidates, not required directory names. Do not create empty trees to satisfy a reference diagram. Split files when responsibilities diverge, not at an arbitrary line count. Avoid generic utility dumping grounds; shared code requires a precise owner and dependency contract. If a proposed split introduces cycles or exposes private implementation, revise the design before implementation.

## 17. Composition root contract

A composition root MUST identify the component's purpose, owned and forbidden responsibilities, child modules, intended public surface and integration entry points. It SHOULD contain declarations, deliberate re-exports and module documentation rather than algorithms. Any initialization or orchestration at the root requires an explicit contract and must not duplicate child logic. Visibility is private by default; broader visibility requires an identified consumer. Public wildcard exports require justification. Verify that declared modules resolve under each supported configuration and that exports do not create competing identities. Do not claim successful resolution without compilation evidence.

## 18. Quantum structural conformance

The inspected quantum root establishes the following ownership constraints. Quantum IR owns computational meaning and canonical qubit identity; frontend lowers into IR and IR MUST NOT import frontend ASTs. Algorithms construct computations without owning hardware execution. Optimization transforms IR; routing owns mapping; scheduling owns timing and resource conflicts. Hardware owns provider-neutral capabilities and provider adapters. ZQN owns noise and fault semantics, not a second computation IR. Error correction owns encoding, decoding and correction; resilience coordinates adaptation without duplicating these mechanisms. Memory owns state-resource management without redefining qubit identity. Benchmarking observes behavior without becoming a semantic dependency. Any proposed simulation or additional subsystem MUST be reconciled with actual declarations and approved designs before placement.

Use `crate::quantum::ir::qubit` as the canonical identity owner where the required types exist. A distinct identifier is permissible only for distinct semantics with an explicit mapping contract. Runtime feedback from resilience to routing or scheduling does not justify a compile-time dependency cycle: use approved orchestration interfaces and verify the dependency graph separately from the execution graph.

## 19. Cross-domain and runtime integration

Universal frontend and ZUIR contracts MUST remain independent of incidental provider details. Domain-specific validation belongs to the relevant domain owner; target artifact generation belongs to backend contracts; physical discovery and access belong to hardware integration; execution lifecycle belongs to runtime. The relationship between common ZHAL and quantum hardware MUST be specified at their integration boundary rather than inferred from similar names. Hybrid and distributed coordination MUST preserve domain-specific invariants and resource ownership. Danga orchestrates compiler and runtime services through approved interfaces without duplicating compiler semantics. External formats and vendor SDKs remain behind authorized adapters. These rules do not assert that all interfaces already exist.

## 20. Dependency and implementation planning

Construct a directed graph with an edge from each dependent file to its prerequisite. Include type references, trait implementations, module declarations, generated inputs, feature predicates and build-time dependencies. Record runtime calls separately. Identify strongly connected groups; resolve unintended cycles through ownership correction, dependency inversion or an approved cohesive boundary. Do not duplicate canonical types to break a cycle. Produce a prerequisite-first implementation order and verify that every prerequisite is either implemented and verified or explicitly scheduled earlier. For each file, review anticipated consumers before freezing the contract. Necessary later corrections remain permissible through documented compatibility and impact review.

## 21. File-level contract handoff

Before implementation, the component design MUST identify each file's exact path, purpose, non-responsibilities, imports, allowed and forbidden dependencies, public types and signatures, private structures, preconditions, postconditions, invariants, errors, resource complexity, concurrency, cancellation, security, serialization, compatibility, call sites, tests and acceptance criteria. Where a field is inapplicable, record the reason. A file with unresolved semantic or ownership decisions is not implementation-ready. Composition and integration files follow their prerequisites. Documentation-only assignments MUST NOT create executable files or alter manifests to make proposed structures appear operational.

## 22. Resource and security boundaries

Resource-intensive components MUST declare accounting ownership, budget sources, reservation and release behavior, cancellation propagation, backpressure and structured exhaustion outcomes. Derive effective constraints from available capacity, configuration, capability, policy, authorization and verified representation or algorithmic bounds. Do not impose arbitrary universal ceilings on files, modules, qubits, workers, graph size or computational domains. Justify mathematical and protocol constants separately. Reject invalid or unauthorized inputs at the owning trust boundary; never silently downgrade required isolation. External adapters must not leak credentials into canonical models or diagnostics. Safe Rust is mandatory under the governing constitution; dependency safety requires separate supply-chain review.

## 23. Structural change and compatibility procedure

Classify a change as internal decomposition, public interface change, ownership transfer, package boundary change or retirement. Identify affected imports, exports, manifests, generated artifacts, feature combinations, documentation, serialized identities and downstream consumers. For public changes, define compatibility and migration requirements before implementation. Preserve existing public names where required; use approved compatibility adapters rather than duplicated implementations. Record rollback or recovery strategy and verification obligations. Obtain applicable architectural and assignment authorization. Do not delete or relocate unrelated files to simplify integration.

## 24. Verification matrix

| Check | Required evidence | Failure disposition |
|---|---|---|
| Ownership | Path inventory and authoritative contracts | Block conflicting placement |
| Module composition | Declaration and export review; applicable compilation | Correct unresolved or excessive exports |
| Dependency direction | Graph and import review across relevant features | Resolve unauthorized cycles |
| File readiness | Approved file contracts and prerequisite order | Block speculative implementation |
| Canonical identities | Owner references and mapping tests | Reject duplicate semantics |
| Resource policy | Budget source and exhaustion/cancellation tests | Reject arbitrary limits or unaccounted work |
| Security | Trust-boundary review and applicable negative tests | Block unsafe or unauthorized integration |
| Compatibility | Consumer impact and migration tests | Resolve incompatible changes |
| Documentation scope | Exact changed-path diff | Remove unauthorized modifications |

Negative cases MUST include a missing prerequisite, competing canonical identity, forbidden reverse dependency, unsupported feature combination, unauthorized export, exhausted resource budget and cancelled integration where applicable. Use actual manifests to select commands; do not assume workspace-specific commands are valid. Record command, revision, configuration, exit status and evidence location. Unexecuted checks remain unexecuted.

## 25. Component review record

The following fields define a documentation record, not an approved executable schema:

```yaml
baseline: <commit>
component: <canonical owner>
observed_paths: []
proposed_paths: []
applicable_instructions: []
inspection_gaps: []
ownership_decisions: []
prerequisite_graph: <reference>
file_contracts: []
public_surface_changes: []
resource_policy: <reference>
security_review: <reference>
compatibility_review: <reference>
verification_results: []
unresolved_decisions: []
authorization: <verified reference>
review_state: <actual state>
```

Do not include credentials or fabricate authorization references. Record evidence for each result and distinguish observed facts from proposals. The reviewer MUST reject a record that represents missing inspection or unexecuted checks as successful.

## 26. Readiness gates and maintenance

A component is structurally design-ready only when ownership, inventory, decomposition, dependency graph, integration boundaries and open decisions are reviewed. Implementation readiness additionally requires approved file contracts and prerequisites. Integration readiness requires applicable compilation, tests, compatibility and security evidence. Production readiness requires the applicable repository quality gates; directory existence or document completeness alone is insufficient. Reopen the relevant gate when a governing contract, dependency, public interface or resource policy changes. Maintain the inventory and evidence at the new baseline, preserve historical decisions and disclose unresolved failures. This specification remains subordinate to AGENTS.md and approved governance decisions.
