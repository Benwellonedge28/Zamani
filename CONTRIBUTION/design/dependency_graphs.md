# Zamani — Dependency Graphs

## 1. Document identification

| Property | Value |
|---|---|
| Document | Dependency Graphs |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/design/dependency_graphs.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/design/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Make architectural and implementation dependencies explicit and verifiable.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve owner instructions, root and nested AGENTS.md, approved decisions, component specifications, file contracts and compatibility obligations in their established hierarchy. Follow governance conflict resolution. This specification does not authorize implementation or repository changes.

---

## 5. Graph model

Use nodes for actual or explicitly planned files, modules, crates and external contracts. Directed edges run from consumer to prerequisite. Label edges by compile-time, runtime, data, build, test or optional capability dependency.

---

## 6. Discovery

Inspect imports, manifests, feature conditions, module declarations and approved interfaces. Record evidence for edges; distinguish observed and proposed graphs. Include conditional edges and external version constraints.

---

## 7. Cycle analysis

Detect strongly connected components. Reject prohibited architectural cycles; resolve through shared foundational contracts, dependency inversion or approved interface extraction. Legitimate runtime feedback is not automatically a compile-time cycle.

---

## 8. Ordering

Derive implementation order from prerequisite edges. Identify independent groups and blocked nodes. Recompute affected reachability when a contract changes; review transitive consumer impact.

---

## 9. Verification

Check graph against actual compilation and feature combinations where available. Record missing nodes, unresolved edges and inaccessible evidence. Use scalable graph representations and resource-aware traversal.

## 10. Integration and evidence

Record the pinned repository revision, applicable instructions, affected contracts, review decisions and verification results. Preserve POCO-REAF, Safe Rust and configurable or negotiated resource budgets. Report unavailable evidence explicitly.

## 11. Prohibited practices

- Inventing repository state or claiming unexecuted verification.
- Introducing arbitrary architectural ceilings or unauthorized source changes.
- Treating planned capabilities as implemented or bypassing approved boundaries.

## 12. Acceptance and maintenance

The responsible reviewer MUST confirm every applicable requirement above against the relevant contract and evidence. Record failures and blockers before dependent work. Maintain this specification through authorized amendments and assess affected consumers whenever it changes.

---

## 13. Graph authority and baseline

Every graph MUST identify its scope, repository revision, applicable instructions, configuration and evidence provenance. A graph is a derived engineering record, not authority to introduce dependencies. The root AGENTS.md independent-file-first sequence is a starting point; actual prerequisite relationships determine the final order.

Maintain separate observed, approved-planned and unresolved edge sets. An observed import is evidence of a dependency, not evidence that the dependency is architecturally permitted. A planned edge requires an approved interface contract before implementation. An inaccessible file MUST remain unknown rather than being represented as dependency-free.

## 14. Graph identity and granularity

| Node class | Required identity | Ownership |
|---|---|---|
| Crate | Manifest path, package identity, version/source | Manifest owner |
| Module | Canonical qualified path and declaration location | Composition owner |
| File | Repository-relative path and revision | File contract owner |
| Interface | Canonical symbol, contract version | Defining component |
| Artifact | Format, schema, producer and target | Artifact producer |
| External service | Protocol, capability and trust boundary | Adapter owner |
| Verification | Test or proof identity and prerequisites | Verification owner |

Do not conflate a module alias with a new implementation node. Preserve a mapping from each public alias to its canonical definition. Aggregate file graphs into module and crate views without discarding the evidence for underlying edges. A coarse graph MUST NOT be used to assert absence of file-level cycles.

Each edge MUST record consumer, prerequisite, kind, activation predicate, required contract, evidence location, ownership, status and compatibility constraints. Parallel edges are legitimate when distinct dependency kinds or predicates apply. Deduplication MUST preserve their meaning.

## 15. Dependency classification and direction

All prerequisite edges point from consumer to prerequisite. A topological implementation schedule therefore emits prerequisites before consumers, not the ordinary consumer-first ordering of this edge orientation.

| Edge kind | Meaning | Ordering implication |
|---|---|---|
| Compile | Symbol, type, trait or module required for compilation | Contract and implementation prerequisite |
| Contract | Interface or semantic guarantee required for design | Contract prerequisite |
| Build | Generator, build script, macro or generated input | Build-stage prerequisite |
| Runtime | Service invocation or execution relationship | Availability and lifecycle prerequisite, not necessarily source order |
| Data | Schema or artifact interpretation | Schema compatibility prerequisite |
| Test | Fixture, harness or verification dependency | Verification prerequisite |
| Capability | Optional behavior under explicit conditions | Conditional prerequisite |
| Tool | Toolchain or external executable | Environment prerequisite |

Runtime event flow, ownership, call graphs and compile dependencies are distinct views. A runtime producer-to-consumer data-flow arrow MUST NOT silently be interpreted as a consumer-to-prerequisite compile edge. Each diagram MUST declare its direction convention.

## 16. Discovery and reconciliation procedure

1. Pin the repository revision and identify root and nested instructions.
2. Enumerate actual manifests, module roots, file declarations, feature definitions and target configurations within scope.
3. Resolve imports, qualified references, re-exports, trait bounds, macro expansions, generated inputs and build dependencies using compiler-aware evidence where available.
4. Resolve each reference to its canonical owner; record ambiguous or missing definitions explicitly.
5. Compare discovered edges against approved design and forbidden dependency rules.
6. Add proposed nodes only from authorized specifications and mark them planned.
7. Validate configuration predicates and external version constraints.
8. Record coverage, excluded paths, inaccessible evidence and tool versions.
9. Produce a deterministic graph and discrepancy register for review.

Text searches are discovery aids, not complete Rust name resolution. A successful Cargo metadata invocation describes package relationships, not every source-file relationship. A successful build under one feature set does not establish correctness under every supported feature set.

## 17. Conditional graphs

Represent activation conditions for features, target architecture, operating system, test configuration, build phase and optional dependencies. Evaluate conditions against the actual manifest and supported configuration contract. Do not invent feature names or assume all features can coexist.

The union graph is useful for impact analysis but can contain cycles impossible in any supported configuration. A cycle report MUST include the predicates and whether their conjunction is satisfiable. Where satisfiability is unknown, mark the result unresolved; do not classify the cycle as harmless.

Feature unification, target-specific dependencies, development dependencies, procedural macros and build scripts MUST receive explicit treatment. Verification MUST cover supported combinations and documented incompatible combinations, with a justified coverage strategy rather than an arbitrary fixed number of configurations.

## 18. Cycle detection and resolution

For a selected graph projection, compute strongly connected components using a documented algorithm such as Tarjan or Kosaraju. A component containing multiple nodes, or a self-loop, is a cycle candidate. Classify it against the dependency kind, abstraction level and active configuration.

Rust permits some mutually referring modules within a crate; this does not automatically authorize circular architectural ownership. Conversely, legitimate mutually recursive semantic definitions or runtime feedback need not be eliminated merely because they form a graph cycle. Require a documented invariant, termination or progress contract where applicable, and a clear owner.

Resolve prohibited cycles by removing accidental dependencies, extracting a genuinely shared canonical contract, inverting dependencies through an owned trait, or separating orchestration from domain logic. Never duplicate identities, introduce an unrestricted common module, widen visibility, or weaken verification solely to break a cycle.

Record the original cycle, selected resolution, alternatives, affected consumers, compatibility implications and approval. Recompute the graph after the approved change.

## 19. Implementation scheduling

For the active prerequisite graph, calculate each node's unresolved prerequisite count and a reverse index from prerequisite to consumers. Emit nodes with no unresolved prerequisites into a ready set. When a prerequisite is accepted, decrement the corresponding counts of its consumers. Use a documented stable ordering for equivalent ready nodes. If no ready nodes remain while unresolved nodes exist, report blockers or cycles rather than inventing an order.

Design readiness, implementation completion and verification acceptance are distinct states. A consumer may be designed against a reviewed prerequisite contract before its implementation exists; integration cannot be declared complete until the required implementation and evidence are available. Parallel work requires disjoint ownership or an explicit coordination agreement.

Independent files MUST NOT acquire dependencies on later orchestration merely to make a preliminary test convenient. Composition roots and integration adapters follow their prerequisites. Necessary foundational corrections require impact assessment and review, not a prohibition on correcting defects.

## 20. Resource-aware graph processing

Use sparse adjacency structures where appropriate. Standard adjacency-list traversal and strongly connected component analysis can run in O(V + E) time and space, subject to representation and implementation details. Do not promise this bound for name resolution, predicate solving or external dependency discovery.

Use checked counters, explicit memory and work budgets, cancellation checkpoints and bounded diagnostic retention. Avoid uncontrolled recursive traversal of untrusted or very deep graphs. Large repositories MAY use partitioned or incremental analysis with explicit boundary summaries; incomplete analysis MUST NOT be reported as complete. A resource-limited result MUST identify its covered scope and unresolved frontier.

Operational budgets derive from invocation policy and available resources. No universal maximum number of files, crates, edges, graph depth or computational domains is permitted merely for convenience. Representation bounds and algorithmic limitations MUST be disclosed separately.

## 21. Zamani boundary examples

The following examples are based on previously inspected repository declarations at commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`; they are not a complete extracted dependency graph.

| Observed declaration or design | Required interpretation |
|---|---|
| `src/frontend/mod.rs` re-exports `ast::node::program::Program` | The facade depends on the canonical AST definition; no duplicate Program type |
| `src/quantum/ir/mod.rs` re-exports `quantum::qubit` and its types | Compatibility paths resolve to the canonical nested owner |
| `src/lib.rs` declares frontend, compiler, zuir, domain, backend, zhal and zur modules | Composition declarations alone do not establish every intercomponent dependency |
| Quantum resilience feedback requests rerouting or rescheduling | Runtime feedback does not authorize a circular compile dependency |
| Danga master design proposes a compiler adapter | Planned integration, not proof of an implemented Cargo workspace member |

For quantum IR, preserve semantic ownership independently of physical routing, scheduling and hardware execution. For native AST, avoid backend-specific types in foundational source-language contracts. For Danga, keep lifecycle orchestration separate from compiler semantics. Any exception requires the applicable architectural decision procedure.

## 22. Impact analysis and evolution

When a prerequisite changes, traverse reverse edges to identify direct and transitive consumers under relevant configurations. Classify effects on signatures, invariants, behavior, serialized formats, resource consumption, security and target support. Include generated artifacts and external consumers where evidence exists; absence of known consumers is not proof that none exist.

Compare baseline and proposed graphs by canonical node and edge identity. Report added, removed, redirected and conditionally changed edges. A relocation preserving a public alias still requires source, build and compatibility checks. An approved change MUST update affected file contracts, implementation schedules and verification plans in a coordinated manner.

## 23. Verification matrix

| Check | Required evidence | Failure handling |
|---|---|---|
| Inventory completeness | Pinned scope and enumerated paths | Mark missing coverage |
| Canonical resolution | Definition and alias evidence | Block ambiguous contract |
| Dependency direction | Approved boundary and observed edge | Reject unauthorized edge |
| Conditional cycles | SCC and predicate evidence | Resolve or document permitted recursion |
| Implementation order | Prerequisite-first schedule | Report blocked nodes |
| Manifest graph | Actual Cargo metadata for supported scope | Record command failure |
| Compilation | Relevant cargo check results | Do not claim compilation success |
| Integration | Consumer tests and contract assertions | Block integration acceptance |
| Resource behavior | Large/deep graph and cancellation tests | Report incomplete analysis |
| Reproducibility | Same inputs and deterministic graph output | Investigate unstable ordering |

Select commands only after confirming the manifest, package and feature names. Illustrative commands include `cargo metadata --format-version 1`, `cargo check --locked`, and `cargo test --locked`; their presence in this document is not evidence of execution. Do not assume Danga package commands work until its actual manifest and registration are confirmed.

## 24. Negative acceptance cases

Reject a graph or schedule that:

- Treats an unread file as having no dependencies.
- Counts re-exported canonical identities as separate implementations.
- Schedules a consumer before its required foundational contract.
- Ignores a build-script or generated-source prerequisite.
- Reports an impossible feature-union cycle as an unconditional build failure.
- Suppresses a real architectural cycle by widening visibility or duplicating types.
- Claims a runtime feedback loop proves a compile-time cycle.
- Reports a cancelled traversal as exhaustive.
- Uses arbitrary graph-size limits as language or architecture constraints.
- Claims a proposed component or unexecuted verification exists in production.

## 25. Review record and final declaration

The review MUST retain the baseline revision, scope, instruction sources, graph representation and direction, extraction method, configuration coverage, node and edge evidence, unresolved references, cycle classifications, approved resolutions, prerequisite-first schedule, impact analysis, resource policy, verification results and reviewer decision. This is a human-review contract, not an approved serialized schema.

A graph is design-ready only when all required prerequisite contracts are identified and prohibited cycles are resolved or explicitly blocked. It is implementation-verified only when the relevant observed dependencies and executable checks support that conclusion. Partial evidence MUST remain partial. Dependency graphs serve canonical ownership, independent-file-first development, Safe Rust and POCO-REAF; they do not supersede the engineering constitution or authorize repository modifications.
