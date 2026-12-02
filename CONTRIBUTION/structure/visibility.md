# Zamani — Visibility

## 1. Document identification

| Property | Value |
|---|---|
| Document | Visibility |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/structure/visibility.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/structure/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Enforce minimum necessary access and preserve invariants.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope. A baseline is an identified repository revision.

## 4. Authority and scope

Resolve applicable owner instructions, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility obligations in the established hierarchy. Follow governance conflict resolution. Preserve POCO-REAF, Safe Rust and explicit resource-aware policies. This document does not authorize repository modifications.

---

## 5. Visibility selection

Default to private implementation details. Use pub(super), pub(in ...) or pub(crate) only when a documented consumer requires access. Use pub for approved external contracts, not convenience.

---

## 6. Invariant protection

Keep fields private when unrestricted mutation could violate invariants. Provide validated constructors and operations. Public accessors MUST NOT expose mutable state that bypasses validation or capability checks.

---

## 7. Boundary review

Inspect actual consumers before narrowing visibility. Cross-crate access requires a supported interface; do not expose internal modules merely to satisfy tests or avoid adapters.

---

## 8. Verification

Check compile-time access boundaries, public API diffs and invariant tests. Visibility changes affecting supported consumers require compatibility review.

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

## 13. Visibility authority and decision procedure

Before changing any visibility modifier, the contributor MUST identify the defining module, its effective ancestor visibility, all intended consumers, feature and target conditions, existing public paths and applicable approved contracts. Inspect declarations, re-exports, trait implementations, macros and external integration tests; a textual search alone cannot establish absence of external consumers.

| Consumer requirement | Candidate visibility | Required justification |
|---|---|---|
| Defining module and descendants | Private | Default; no wider consumer required |
| Parent subtree | `pub(super)` | Named parent or sibling integration |
| Specific ancestor subtree | `pub(in crate::path)` | Valid ancestor path and named consumers |
| Multiple internal crate components | `pub(crate)` | Approved cross-component contract |
| External crate or supported downstream caller | `pub` | Approved public interface and compatibility obligations |

Select the narrowest effective visibility that satisfies the approved contract. A restricted path MUST resolve to an ancestor module under Rust's visibility rules; it cannot designate an arbitrary friend module. `pub(self)` is equivalent to private visibility. An item declared `pub` inside a private module is not necessarily externally reachable: evaluate re-exports and the complete access path. Conversely, a public re-export can deliberately expose an item from a private implementation module.

If no supported access path exists, determine whether the consumer is misplaced, the interface is incomplete, or the dependency direction is wrong. Do not widen access until that decision is resolved. Record rejected alternatives and their architectural consequences.

## 14. Repository-grounded reference cases

Inspection baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. These observations describe inspected declarations, not verified compilation or complete implementation readiness.

| Source | Observed declaration | Structural implication |
|---|---|---|
| `AGENTS.md` | Private visibility by default | Wider access requires justification |
| `src/frontend/ast/node/node_id.rs` | `pub struct NodeId(NonZeroU64);` | Public identity with private representation |
| Same file | `pub const fn new(value: u64) -> Option<Self>` | Construction can enforce nonzero representation |
| Same file | `pub fn allocate(&mut self) -> Result<NodeId, NodeIdAllocationError>` | Allocation is exposed through an explicit fallible operation |
| `src/quantum/ir/mod.rs` | `pub use quantum::qubit;` | Public logical path need not equal physical file path |
| Same file | `pub use hashing as hash;` | Compatibility alias is an intentional public access path |

Do not infer that every existing public declaration is approved merely because it exists. Review its contract and consumers. In particular, the allocator's checkpoint and restore operations require lifecycle and identity-uniqueness review before use across independent graphs; this document does not certify those semantics.

## 15. Representation and mutation contracts

A public type MUST specify which states are valid, how they are constructed, who owns mutation, and whether references can escape. Private fields are necessary where unrestricted construction or mutation could violate invariants, but privacy alone is insufficient.

Validated constructors MUST reject invalid external values before publishing a valid instance. Mutators MUST preserve invariants on success and document state on failure. A getter returning a mutable reference, interior-mutability handle, shared collection or callback MUST be reviewed for indirect mutation and capability escalation. Do not expose a raw backing collection merely to avoid defining an iterator or validated update operation.

Derived or manually implemented deserialization, `Default`, conversions, builders, cloning and trait methods MUST preserve the same invariants as ordinary constructors. Where automatic deserialization bypasses validation, use a separate wire representation and validated conversion. A public enum's variants and payloads are part of its construction surface; do not assume they are private merely because a module contains them.

For canonical identities, distinguish representation validity, uniqueness within an allocation scope, and persistent identity. A private integer representation cannot establish global uniqueness. Overflow MUST be handled explicitly rather than silently wrapping or reusing identities.

## 16. Public interface closure

For each public function, trait, associated item or type, enumerate the types appearing in its signatures, bounds, associated types, return values and documented errors. Ensure intended consumers can name or otherwise legitimately use those contracts. Review effective reachability, not only the modifier on the defining item.

Do not expose a private implementation type in a supported interface when consumers require its concrete identity. An opaque return type MAY hide implementation details when its public bounds fully describe supported behavior. Its hidden implementation MUST NOT become a promised compatibility contract accidentally.

Public traits MUST specify whether downstream implementations are supported. If implementation is intentionally restricted, use an approved sealing strategy and document its compatibility consequences. Do not use sealing as a substitute for runtime validation of untrusted inputs. Trait implementation changes, new blanket implementations and public associated types require coherence and downstream compatibility review.

## 17. Composition roots and facade boundaries

A composition root MUST expose only approved module paths and selected contracts. Re-export canonical definitions instead of copying them. A private implementation module MAY support a public facade without becoming independently public. Re-exporting a type does not transfer ownership of its invariants or implementation.

For quantum IR, preserve the canonical identity vocabulary and existing compatibility paths until an approved migration changes them. Routing, scheduling, resilience and hardware adapters MUST consume the owning contracts rather than introduce a competing identity type to avoid visibility restrictions. For native AST, downstream stages MUST use supported AST interfaces rather than access parser or builder internals.

Public preludes MUST be reviewed as API surfaces. Wildcard exports can widen reachability when unrelated child modules gain new items; avoid them where ownership or compatibility becomes ambiguous. A private test module's imports do not establish a production API.

## 18. Runtime authorization is separate

Rust visibility is a compile-time language property, not a security sandbox. `pub(crate)` does not authenticate callers, prevent malicious dependencies, protect secrets in memory, or authorize hardware execution. Public methods that perform effects MUST enforce applicable capability, identity, policy and resource checks regardless of how callers reach them.

| Boundary | Required control |
|---|---|
| Compiler semantic API | Validated input and invariant preservation |
| Hardware/provider adapter | Explicit capabilities, scoped credentials and authorization |
| Runtime execution | Admission, isolation and effect policy |
| Danga package publication | Trust verification, authorization and transactional commit |
| Serialized input or IPC | Schema validation, authentication where required and resource admission |

Secrets MUST NOT become accessible through debug formatting, errors, telemetry, serialization or public accessors. Private fields alone do not prevent these disclosures. Do not export credential-bearing internal objects when a scoped handle is sufficient.

## 19. Resource and concurrency boundaries

Visibility MUST NOT force callers to allocate an entire collection when streaming or bounded iteration is the appropriate contract. Expose fallible operations, iterators or paginated interfaces where justified by workload and ownership. Resource policies MUST derive from invocation constraints, available capacity, target capabilities and security policy; do not introduce arbitrary universal ceilings on items, consumers, devices or extension counts.

A public API MUST document ownership transfer, borrowing, synchronization, cancellation and failure atomicity where applicable. `Send` and `Sync` are not authorization guarantees. Avoid exposing locks or mutable shared internals that allow consumers to violate lock ordering, hold resources across unbounded work or bypass cancellation. For pure value types, explicitly mark nonapplicable execution controls rather than inventing unnecessary mechanisms.

## 20. Conditional visibility and generated surfaces

Review effective public reachability for every supported feature and target configuration. Conditional declarations, conditional re-exports, macro expansions and generated code MUST agree with the documented API matrix. A feature MUST NOT be used solely to hide a broken or unauthorized interface. Do not assume an all-features build is meaningful when features are explicitly incompatible.

Generated bindings MUST have an identified generator, input authority and regeneration procedure. Review their exported symbols and wrappers; do not hand-edit generated files without an approved workflow. FFI or external ABI exposure is a separate contract requiring explicit approval and safety review. Rust privacy does not control all exported linker symbols or external protocol endpoints.

## 21. Tests and diagnostic access

Unit tests MAY exercise private implementation details from permitted module scopes. Integration tests MUST exercise the intended external contract. Do not make production fields public solely for tests. Test-only helpers MUST be scoped to test configurations and must not silently become production exports. Where a test needs a capability unavailable through the public interface, review whether the contract is incomplete or the test belongs within the owner module.

Compile-fail tests SHOULD demonstrate forbidden access where a supported harness exists. Include a positive control that compiles through the supported path, so a missing module or unrelated compiler error cannot be mistaken for successful privacy enforcement. Diagnostics MUST not expose secret or sensitive internal state merely to assist debugging.

## 22. Visibility migration procedure

1. Pin the repository baseline and identify applicable instructions and approved public contracts.
2. Inventory defining paths, aliases, signatures, internal consumers, known external consumers, feature conditions and documentation.
3. Classify the proposed change as widening, narrowing, relocation, facade introduction or compatibility alias removal.
4. Assess source, behavioral, serialization, ABI and security impact separately; Rust visibility changes do not automatically change wire formats, but associated representation changes may do so.
5. Obtain approval for breaking changes or new public contracts. Where appropriate, preserve old paths through explicit aliases or deprecation with a documented migration policy.
6. Implement only within authorized scope, update owning specifications and examples, and verify supported configurations.
7. Record evidence and unresolved consumer risks. Do not claim compatibility solely because repository-local callers compile.

An urgent security correction MAY require immediate narrowing under the established incident and authorization procedure. Document the compatibility impact; do not leave an insecure bypass merely to preserve an old path.

## 23. Verification matrix

| Requirement | Positive evidence | Negative or failure evidence |
|---|---|---|
| Minimum visibility | Named consumer compiles through approved path | Unauthorized module cannot access restricted item |
| Private representation | Valid constructor produces valid value | Invalid construction or unchecked mutation rejected |
| Canonical re-export | Old and new paths resolve to same type | No duplicate identity definition |
| Feature consistency | Supported configuration exposes documented API | Disabled feature does not expose unavailable contract |
| Runtime policy | Authorized operation succeeds | Unauthorized invocation denied even through public API |
| Resource admission | Valid bounded operation completes | Resource denial leaves documented state |
| Compatibility | Existing supported consumer fixture compiles | Breaking path removal is detected and reviewed |
| Secret protection | Approved redacted diagnostics | Credentials absent from debug, error and serialized output |

Use the actual manifest and CI configuration to select checks. Candidate commands for the observed root package include `cargo check --lib`, `cargo test --lib`, `cargo test --doc`, and `cargo doc --no-deps`; feature-specific commands MUST follow the approved matrix. These commands are examples, not evidence of execution. Public API comparison MAY use an approved tool or reviewed rustdoc/interface inventory; adding tooling requires separate authorization where applicable.

## 24. Review record and acceptance gate

The following fields define a human-review record, not an approved serialization schema:

- Baseline commit, governing instructions and authorized scope.
- Defining file and logical module path; current and proposed effective visibility.
- Named consumers, feature conditions, canonical owner and public aliases.
- Invariants, construction and mutation paths, runtime authorization and resource implications.
- Compatibility assessment, rejected alternatives and approval references.
- Exact verification commands, configurations, results and evidence locations.
- Remaining risks, blockers, reviewer decision and follow-up ownership.

A visibility change MUST NOT be accepted if it introduces an undocumented public contract, bypasses invariants, duplicates canonical types, exposes secrets, reverses dependency direction, or leaves mandatory checks unresolved. Mark unexecuted checks as not run or blocked; never report them as passed. Documentation-only work MUST NOT change source modifiers, Cargo features or CI configuration.

## 25. Long-term maintenance

Treat public reachability as a maintained architectural contract. Review it when adding a consumer, moving a module, introducing a feature, changing a trait, generating bindings or revising a serialized interface. Prefer stable semantic interfaces over exposure of incidental representation. Preserve POCO-REAF by allowing future implementations and targets to evolve behind approved boundaries without requiring callers to depend on private machinery.

This specification supplements the repository constitution and the approved component and file contracts; it does not independently approve any existing or proposed public API. Conflicts and unresolved design decisions MUST be resolved through governance before dependent implementation.
