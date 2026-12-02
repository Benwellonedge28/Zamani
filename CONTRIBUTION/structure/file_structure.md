# Zamani — File Structure

## 1. Document identification

| Property | Value |
|---|---|
| Document | File Structure |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/structure/file_structure.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/structure/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define the implementation contract and organization of individual files.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope. A baseline is an identified repository revision.

## 4. Authority and scope

Resolve applicable owner instructions, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility obligations in the established hierarchy. Follow governance conflict resolution. Preserve POCO-REAF, Safe Rust and explicit resource-aware policies. This document does not authorize repository modifications.

---

## 5. File-level specification

Before implementation identify path, owner, purpose, dependencies, public and internal types, functions, invariants, error behavior, resource accounting, cancellation, serialization and tests where applicable. Mark nonapplicable items with justification.

---

## 6. Source organization

Keep imports explicit, definitions cohesive and implementation behavior traceable to the approved contract. Separate unrelated responsibilities. Follow existing formatting and module conventions; avoid arbitrary line-count ceilings.

---

## 7. Independent files first

Implement foundational identities, errors and value types before dependent algorithms and adapters. Do not invent missing contracts or use placeholders to satisfy compilation. Resolve dependency conflicts before implementation.

---

## 8. Completion evidence

Verify the file against its contract, relevant tests, consumers and module wiring. Record unexecuted checks and blockers. Documentation-only assignments MUST NOT modify source files.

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

## 13. File admission and baseline inspection

Before creating or changing a file, the contributor MUST identify the exact repository revision, authorization scope, parent module, applicable nested instructions and approved design. Inspect the existing file if present, its declarations, callers, tests and relevant manifests. Search for existing definitions of the proposed responsibility before introducing another implementation. A documented path is not evidence that a file exists.

| Finding | Required action |
|---|---|
| Existing canonical implementation | Extend it within its approved responsibility; do not duplicate it |
| Missing foundational dependency | Resolve its contract and implementation order first |
| Existing path differs from design | Record the discrepancy and resolve ownership before relocation |
| Unreadable or inaccessible source | Record the blocked inspection; do not infer contents |
| Documentation-only authorization | Describe the change without modifying executable files |

At baseline `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, `src/frontend/ast/node/node_id.rs` was inspected as an example of a foundational identity file. A direct read of `src/quantum/ir/qubit.rs` returned file_missing. Earlier module documentation names the logical module `quantum::ir::qubit`; its physical implementation location MUST be resolved from the actual module declarations before any edit. This observation is not a finding that the logical module is absent.

## 14. File classification and ownership

Classify each file by its primary responsibility, not its size. The following categories are illustrative, not an exhaustive list of future file kinds.

| Kind | Owns | Must not own |
|---|---|---|
| Identity | Identity semantics, construction, equality and validity | Unrelated execution or global orchestration |
| Value/model | Representation and local invariants | Provider transport or unrelated persistence |
| Error | Error taxonomy and documented context | Recovery orchestration or hidden logging effects |
| Configuration | Validated configuration and precedence contracts | Unapproved policy changes or secret capture |
| Algorithm | Specified computation and correctness guarantees | Unrelated transport, CLI or storage |
| Adapter | Translation and external boundary handling | Redefinition of canonical semantics |
| Composition | Module wiring and intentional exports | Competing domain implementations |
| Test | Verification of named requirements | Production behavior selected solely to pass tests |
| Specification | Normative contract and evidence requirements | Executable behavior in a documentation-only assignment |

A file may contain closely related types and methods when they enforce the same responsibility. Split a file when ownership, dependency direction, independent testing or change lifecycle requires separation. Do not split merely to meet a line-count threshold. A generic utility file requires a precise owner and cohesive contract.

## 15. Mandatory contract completeness

The file-level specification MUST cover every item required by AGENTS.md section 16. The following table defines the minimum review evidence for those items. A missing decision is a blocker, not permission to improvise.

| Contract area | Required detail |
|---|---|
| Identity | Exact physical path, logical module path, owning component, status, governing revision |
| Responsibility | Purpose, owned behavior, non-responsibilities and canonical authorities |
| Dependencies | Required imports, allowed and forbidden dependencies, feature conditions and consumers |
| Representation | Public types, private structures, field invariants, units, identity scope and ownership |
| Interfaces | Exact signatures, lifetimes and trait bounds where relevant, visibility, input and output contracts |
| Behavior | Preconditions, postconditions, state transitions, algorithm, termination and complexity |
| Failure | Error types, mapping, recovery responsibility, partial-result semantics and cleanup |
| Resources | Allocation and work accounting, policy source, checked arithmetic, exhaustion behavior |
| Execution | Concurrency, cancellation, ordering, determinism, side effects and synchronization |
| Security | Trust boundaries, validation, authorization, redaction and isolation |
| Persistence | Schema ownership, canonical encoding, versioning, migration and unknown-field policy |
| Integration | Parent declarations, re-exports, call sites, downstream expectations and compatibility |
| Verification | Named tests, fixtures, expected results, commands and objective acceptance criteria |

For each nonapplicable item record why it does not apply. For example, a pure identity value need not own a cancellation loop; its allocating or decoding caller may own resource admission. This distinction MUST be explicit. An interface sketch is not executable implementation and MUST be labeled accordingly.

## 16. Source-file organization

Follow the actual crate conventions and rustfmt configuration. For ordinary Rust implementation files, the preferred order is module documentation, applicable attributes, imports, constants, type and trait definitions, implementations, private helpers and tests. This is a readability convention, not a mandatory ordering that overrides Rust syntax or an approved local convention. Inner attributes MUST appear where Rust permits them. Generated files and composition roots follow their own approved contracts.

Module documentation SHOULD state the architectural role, owned and forbidden responsibilities, dependency direction, safety, invariants and integration. Public items MUST document observable behavior and applicable errors, panic conditions and compatibility. Avoid repeating obvious syntax or copying stale design claims into comments. Explain why an invariant exists and how it is enforced.

Imports MUST resolve to actual canonical definitions. Prefer explicit imports where wildcard imports obscure ownership. A file MUST NOT introduce an alias that disguises a distinct semantic type as an existing canonical type. Keep test-only dependencies and imports within their appropriate configuration boundary. Do not add lint suppressions merely to silence failures.

## 17. Foundational identity example

The inspected `src/frontend/ast/node/node_id.rs` documents an opaque `NodeId` backed by `NonZeroU64`, explicit allocation ownership and deterministic allocation. It reserves zero and distinguishes AST identity from symbols, ZUIR values, quantum resources and hardware identities. These are useful file-structure lessons, not a mandate that all identities use the same representation.

A contributor implementing an identity consumer MUST use the canonical identity and respect its scope. A deterministic allocation sequence is not proof of global identity across unrelated ASTs. A finite representation bound is not an arbitrary language ceiling; overflow MUST be handled according to the owning allocation contract. Serialization of an enclosing AST remains the responsibility of the owning serialization layer. Do not add a framework dependency to a foundational identity merely for a downstream convenience without review.

Verification for an identity contract SHOULD cover invalid reserved values, equality/hash consistency, ordering where promised, allocation exhaustion, scope separation and deterministic construction. The actual expected results MUST come from the approved identity contract, not from this example alone.

## 18. Dependency-first implementation procedure

Construct a graph whose vertices are planned or existing files and whose directed edges point from a prerequisite to its consumer. Record the required symbol or contract for every edge. Distinguish implementation dependencies, test-only dependencies, generated inputs and runtime callbacks. A runtime feedback loop does not by itself justify a compile-time dependency cycle.

Resolve missing vertices and contradictory contracts before implementation. Identify strongly connected groups; where a group cannot be implemented independently, review whether a shared contract, dependency inversion or an explicitly approved cohesive implementation unit resolves it. Do not break a cycle by duplicating types or introducing an unowned common module. Order the resulting dependency graph so prerequisites precede consumers. Among independent files use a stable documented order for review and reproducibility.

For each file: approve its contract, confirm prerequisites, implement within scope, verify local invariants, inspect integration and record evidence. Composition declarations may be needed to compile a file; include them only within authorized integration scope. Never claim an unwired file has passed crate compilation. Necessary corrections to foundational files require documented impact analysis; the independent-first rule is not a prohibition on correcting defects.

## 19. Interface and visibility contract

Use private visibility by default. Select the narrowest Rust visibility that satisfies identified consumers. Public interfaces require deliberate approval, documentation and compatibility review. A public module declaration and a public type are separate decisions. A public re-export MUST refer to the canonical definition and be recorded as a supported path where compatibility is promised.

Before changing a signature, inspect callers, trait implementations, feature-specific consumers, tests and serialized representations where applicable. Record source, behavioral and format compatibility separately. A compatibility wrapper may translate between approved contracts but MUST NOT create a second authoritative implementation. Removing an obsolete path requires the applicable migration and deprecation process.

## 20. Error, state and resource organization

Fallible operations MUST use the owning error contract and distinguish invalid input, unsupported capability, resource denial, cancellation, integrity failure and internal invariant violation where applicable. Do not invent a universal error enum that overrides component-specific contracts. Panics MUST NOT be used as ordinary external-input validation. Document any unreachable invariant and how it is established.

For mutable files define state ownership, legal transitions, failure atomicity and cleanup. Do not publish incomplete state as successful. For pure files explicitly document absence of external effects. Resource-intensive operations MUST derive budgets from configuration, available resources, policy, capability and representation constraints. Use checked arithmetic before allocation and conversion; propagate exhaustion explicitly. No arbitrary maximum file count, graph depth, qubit count or input size may be introduced as an architectural ceiling. Operational safety budgets remain mandatory where relevant.

Concurrency contracts MUST identify shared and exclusive state, synchronization ownership, ordering and cancellation boundaries. Do not claim deterministic behavior when scheduling or randomness affects observable results without a specified reproducibility contract. Randomized algorithms require explicit seed or randomness provenance where reproducibility is promised.

## 21. Security and persistence boundaries

Safe Rust is mandatory under the repository constitution. Do not introduce unsafe blocks, unchecked conversions, unauthorized foreign interfaces or dependency changes. Review external inputs at the owning trust boundary; validated internal values MUST preserve their invariants. Credentials and private data MUST NOT appear in Debug output, diagnostics, fixtures or committed configuration. Side effects require the appropriate authorization; a pure model file must not silently perform network or filesystem operations.

Persisted data MUST use an approved schema rather than Rust memory layout or implementation-dependent hash output. Define units, ordering, representation and version compatibility. Unknown required semantics MUST fail explicitly; optional extensions may be preserved only where the schema permits. Changes to identity or canonical encoding require impact review and migration. A file that does not own persistence MUST NOT invent a competing encoding.

## 22. File integration and verification matrix

| Check | Evidence | Failure handling |
|---|---|---|
| Path and owner | Pinned tree and approved contract | Block on ambiguity |
| Dependency direction | Imports, declarations and consumer review | Resolve forbidden edge before acceptance |
| Interface | Signature and visibility comparison | Review incompatible changes |
| Invariants | Positive, negative and boundary tests | Correct implementation or contract through review |
| Resource denial | Policy-controlled test and explicit failure | Reject silent truncation or success |
| Cancellation | Applicable interruption and cleanup test | Reject leaked resources or invalid publication |
| Determinism | Repeated equivalent-input test where promised | Investigate observable differences |
| Security | Trust-boundary and redaction tests | Block unresolved mandatory security failures |
| Compatibility | Consumer builds and schema fixtures as applicable | Require migration or preserve interface |
| Integration | Actual parent wiring and relevant build/test output | Mark blocked if checks cannot execute |

Select commands from the actual manifest and repository workflows. Examples for an authorized Rust implementation assignment include `cargo fmt --check`, `cargo check`, and `cargo test` with the appropriate package, target and feature arguments. Workspace-specific commands require confirmed workspace configuration. These examples are not evidence that a command ran or that every feature combination is supported. Record exact commands, revision, environment, exit status and relevant output. Documentation-only review verifies the contract and scope; it does not certify implementation.

## 23. Negative acceptance cases

Reject a file that defines a second canonical identity, imports a downstream backend into a foundational AST value, exposes a private implementation without consumer justification, swallows resource denial, uses an undocumented fixed operational ceiling, or introduces placeholder success. Reject a claimed completion when the source path was not inspected, the file is not wired into the module graph, or mandatory verification remains blocked. Reject a documentation-only change that modifies source, manifests or workflows.

Tests MUST assert the intended error or state outcome, not merely that an operation failed. For example, a denied allocation must leave the owning state consistent and must not return a fabricated valid identity. Where a requirement cannot be tested directly, record the review or proof method and its limitations.

## 24. File review record and readiness

The following fields describe a human-readable evidence record; they do not establish a new machine-readable schema: baseline commit; exact file and logical module path; authorization; governing instructions; owning design; prerequisite files; consumer paths; public API changes; invariant evidence; resource/security review; compatibility assessment; commands and outcomes; unresolved decisions; reviewer and disposition.

Distinguish design-ready, implemented, integrated and verified. These are descriptive review stages subject to the established governance definitions, not replacement governance states. Design readiness requires complete approved contracts and resolved prerequisites. Implementation requires actual source. Integration requires real wiring and consumer compatibility. Verification requires the applicable executed checks and evidence. No stage may be inferred solely from file existence or document length.

## 25. Maintenance and final declaration

When a file contract changes, update the owning specification and affected integration references through the approved governance process. Preserve historical evidence, review compatibility and identify downstream consumers before modifying foundational contracts. Keep documentation synchronized with actual behavior without treating comments as higher authority than approved specifications. The objective is stable, independently implementable, cohesive files that collectively preserve POCO-REAF, canonical ownership and Safe Rust across future computational domains.
