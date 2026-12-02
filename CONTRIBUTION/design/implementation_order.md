# Zamani — Implementation Order

## 1. Document identification

| Property | Value |
|---|---|
| Document | Implementation Order |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/design/implementation_order.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/design/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Translate approved dependencies into stable, independently implementable work.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve owner instructions, root and nested AGENTS.md, approved decisions, component specifications, file contracts and compatibility obligations in their established hierarchy. Follow governance conflict resolution. This specification does not authorize implementation or repository changes.

---

## 5. Entry gate

Require approved file contracts and dependency graph. Verify prerequisites are present and compatible, not merely named in a plan.

---

## 6. Sequencing

Start with canonical identities, errors, primitive types, configuration, resource and capability contracts; then traits, models, validation, algorithms, execution, integration, adapters, serialization and facades as actual edges permit.

---

## 7. Independent groups

Select nodes whose prerequisites are satisfied. Parallel work requires disjoint ownership or explicit coordination. Do not force arbitrary batch sizes into architectural design.

---

## 8. Per-file workflow

Implement only the authorized file, verify its contract and consumers, record evidence, then advance. If module registration is necessary, plan it explicitly rather than inventing stubs or modifying unrelated files.

---

## 9. Change control

When a later dependency exposes a defect, stop affected work, document impact and seek approval for a correction. Preserve compatibility and reverify dependent nodes. Never conceal rework to claim completion.

## 10. Integration and evidence

Record the pinned repository revision, applicable instructions, affected contracts, review decisions and verification results. Preserve POCO-REAF, Safe Rust and configurable or negotiated resource budgets. Report unavailable evidence explicitly.

## 11. Prohibited practices

- Inventing repository state or claiming unexecuted verification.
- Introducing arbitrary architectural ceilings or unauthorized source changes.
- Treating planned capabilities as implemented or bypassing approved boundaries.

## 12. Acceptance and maintenance

The responsible reviewer MUST confirm every applicable requirement above against the relevant contract and evidence. Record failures and blockers before dependent work. Maintain this specification through authorized amendments and assess affected consumers whenever it changes.

---

## 13. Repository baseline and authority

AGENTS.md sections 15–17 establish dependency-first development, mandatory file contracts and design completeness. The recommended sequence in section 6 is not a fixed universal pipeline. Actual prerequisites govern. At the previously inspected repository revision `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, `src/frontend/ast/node/node_id.rs` provides a canonical identity with controlled construction; `src/frontend/ast/node/mod.rs` aggregates foundational exports; `src/quantum/ir/mod.rs` exposes canonical types and compatibility aliases. These are examples of ownership boundaries, not evidence that all consumers compile.

Before each assignment, resolve the current commit, applicable nested instructions, approved design revisions, existing implementations, manifest membership, feature predicates and relevant tests. Record any divergence from the historical examples. Never substitute a planned path for a verified path. A documentation-only assignment MUST NOT change implementation, manifests or CI.

## 14. Work inventory and dependency semantics

Each work item MUST identify its exact path, owner, contract revision, required symbols, prerequisite work items, consumers, feature conditions, verification obligations and authorization scope. Distinguish source dependencies, design dependencies, integration dependencies and verification dependencies. A source dependency requires an available compatible implementation; a design dependency requires a settled contract; an integration dependency may require coordinated registration; a verification dependency may require a fixture or target environment. Do not confuse execution feedback loops with source import cycles.

Record existing files as inspected, not automatically complete. Classify missing, partial, incompatible and verified prerequisites separately. A missing prerequisite blocks its consumers unless an approved interface permits independent implementation and the remaining integration obligation is explicit.

## 15. Readiness state machine

| State | Entry evidence | Permitted transition |
|---|---|---|
| Inventoried | Exact path and owner | Contract review |
| Contract-ready | Approved complete contract and resolved design dependencies | Prerequisite review |
| Ready | Compatible required prerequisites and authorized scope | Implementation |
| In progress | Recorded baseline and exclusive or coordinated ownership | Local verification or blocked |
| Locally verified | Applicable file-level checks actually executed | Integration |
| Integrated | Registration and consumer checks executed | Acceptance review |
| Accepted | Required evidence and authorized review | Maintenance |
| Blocked | Specific unmet requirement and affected consumers | Reassessment after resolution |

A state is a claim about evidence, not elapsed time. An unexecuted check cannot advance a verification gate. A changed prerequisite invalidates affected evidence; reassess its consumers before resuming. A documentation revision does not advance source implementation state.

## 16. Deterministic sequencing procedure

Use the approved dependency graph with edges directed from prerequisite to consumer. Validate identities and endpoints, evaluate the selected feature/target profile, and detect strongly connected components. Resolve genuine prerequisite cycles through approved ownership or interface decisions before scheduling. Initialize the ready set with authorized nodes whose prerequisites meet their required states. Select by documented priority, then a stable canonical path ordering when priorities tie. After each accepted prerequisite transition, update the affected consumer readiness. Stop when no eligible node remains; report blocked nodes and causal edges rather than declaring success.

The procedure MAY use incremental graph traversal, streaming inventories or partitioned analysis when justified. It MUST account for graph storage, arithmetic overflow, cancellation and configured budgets. Resource exhaustion produces an explicit incomplete result; it MUST NOT be interpreted as proof of acyclicity. No fixed maximum file count, graph depth or batch size belongs to the architecture.

## 17. Foundational contract closure

Before implementing an identity, error, primitive or trait, inspect its anticipated consumers and approved integration contracts. Resolve identity scope, equality, ordering, representation, checked construction, ownership, lifetime, error propagation, extension behavior and persistence requirements where applicable. Do not import higher-level consumers merely to anticipate their needs. Instead expose the minimal stable contract that satisfies approved requirements.

For example, the inspected AST NodeId uses a private NonZeroU64 representation and controlled construction. Its consumers should use that identity rather than define another AST identifier. Representation exhaustion must be handled explicitly; it is not permission to impose an unrelated universal node-count ceiling. A proposed change to its representation requires compatibility assessment, including serialized forms where relevant.

## 18. Integration checkpoints and composition roots

A Rust source file may be written before its module is registered, but an unregistered file is not thereby compiled or verified. Plan registration explicitly. Where the authorized scope permits only one file, record registration as a separate blocked integration item; do not modify the parent module without authorization. Where an approved atomic change requires a source file and its registration together, identify both paths and verify the combined change. Never introduce dummy modules to make a premature facade compile.

Composition roots MUST aggregate existing authoritative definitions, preserve intended visibility and avoid duplicate implementations. A compatibility re-export is not a second canonical type. Verify public paths from consumer contexts, not merely from a unit test inside the defining module.

## 19. Conditional and cross-domain sequencing

Evaluate target and feature predicates against actual Cargo manifests and approved capability contracts. A successful default-feature check does not establish optional-feature readiness. Test supported combinations, including intentionally unsupported combinations where the contract requires a diagnostic. Do not assume all features can be enabled together.

For quantum compilation, semantic IR contracts precede consumers requiring their meaning; routing owns mapping, scheduling owns ordering and timing, and hardware adapters own provider translation. Resilience may coordinate feedback without creating cyclic ownership. A runtime capability may be unavailable even when its interface compiles. Separate compile-time availability, runtime discovery, authorization and physical feasibility.

## 20. Parallel work and batch admission

Parallelize only items with satisfied prerequisites and nonconflicting ownership. Shared public interfaces, manifests, generated artifacts and composition roots require coordinated changes. Record baseline commits and reconcile concurrent modifications before integration. Batch size is an assignment constraint, not an architectural limit. A batch MUST NOT contain unauthorized paths or hide incomplete items behind an aggregate success claim. Preserve per-file evidence and reviewability even when delivery is grouped.

## 21. Failure, cancellation and recovery

On a failed prerequisite check, stop dependent work and record the failure, reproduction command, affected graph nodes and required decision. Independent authorized work may continue only when its prerequisites and isolation remain valid. Cancellation must stop new work admission and preserve a truthful inventory of completed, partial and unstarted items. Do not publish partial outputs as accepted implementations. Preserve user changes; rollback only authorized changes and never use destructive repository operations as routine recovery.

## 22. Verification matrix

| Gate | Required evidence | Rejection example |
|---|---|---|
| Contract | Approved signatures, invariants, errors and dependencies | Unresolved ownership |
| Source | Relevant formatting, compilation and lint results | File never registered |
| Behavior | Contract-derived positive and negative tests | Dummy success path |
| Integration | Consumer checks and canonical type compatibility | Duplicate identity |
| Resources | Boundary, exhaustion and cancellation tests where applicable | Hidden fixed operational ceiling |
| Portability | Supported target/feature evidence | Default build treated as universal |
| Security | Safe Rust policy and relevant threat checks | Unauthorized unsafe exception |

Select actual commands from the inspected repository and applicable CI policy. Cargo metadata, check, test, fmt and clippy are candidate tools, not proof of execution. Record command, target, features, toolchain, exit status and relevant output. Distinguish not applicable, unavailable, failed and passed. Do not weaken tests or lint policy to obtain a passing result.

## 23. Change impact and rework

When a later file reveals an incomplete foundational contract, identify the exact violated requirement and transitive consumers. Compare preserving the interface, adding a compatible extension and making a breaking amendment. Obtain the required approval before changing the contract. Update design, graph, migration and verification records together. Reopen affected accepted items when evidence no longer applies. Independent-file-first development minimizes avoidable rework; it does not prohibit justified corrections or imply that future requirements are knowable in advance.

## 24. Review record and acceptance

The following fields constitute a proposed human-review record, not an approved serialization schema: baseline commit; instruction paths; contract revisions; graph profile; selected file; prerequisite evidence; authorization; changed paths; local checks; integration checks; unresolved blockers; compatibility impact; reviewer decision. Each record MUST distinguish observed repository facts from proposed changes. Reject a work item if a required prerequisite is merely planned, a dependency cycle is unresolved, a public contract is invented, an unregistered file is claimed compiled, or verification is fabricated.

## 25. Final declaration

Implementation order follows verified dependencies, approved contracts and authorized scope. No universal batch size, resource ceiling or target assumption may replace these requirements. Preserve Safe Rust, canonical ownership and POCO-REAF through explicit capability and resource contracts. Completion means evidenced satisfaction of the applicable gates, not simply the presence of a file or a successful pull request.
