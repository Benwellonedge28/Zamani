# Zamani — Public Exports

## 1. Document identification

| Property | Value |
|---|---|
| Document | Public Exports |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/structure/public_exports.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/structure/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define deliberate, stable and documented external API surfaces.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope. A baseline is an identified repository revision.

## 4. Authority and scope

Resolve applicable owner instructions, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility obligations in the established hierarchy. Follow governance conflict resolution. Preserve POCO-REAF, Safe Rust and explicit resource-aware policies. This document does not authorize repository modifications.

---

## 5. Export inventory

Identify public modules, types, functions, traits, constants and reexports from actual crate entry points. Record intended consumers and stability commitments. Public syntax alone does not establish an approved stability policy.

---

## 6. Canonical exports

Reexport canonical identities rather than duplicate them. Choose deliberate entry points and avoid broad glob reexports that unintentionally expose implementation details or create name collisions.

---

## 7. Compatibility contract

Document semantics, errors, units, ownership, resource behavior, feature conditions and versioning. Changes to public paths or behavior require compatibility analysis and approved migration where necessary.

---

## 8. Verification

Compile representative downstream consumers, inspect generated API documentation and test supported feature configurations. Confirm private implementation changes do not accidentally expand the public surface.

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

## 13. Export authority and baseline discovery

Before changing an export, the contributor MUST identify the authorized scope, pinned commit, actual Cargo package and target, applicable feature predicates, owning module, and all governing instructions. A directory listing is insufficient: follow `mod`, inline modules, path attributes, conditional declarations, and re-export chains to the definition. Inspect the relevant consumer paths, including examples, tests, binaries, other packages and documented external consumers. Record unavailable consumers as unknown rather than assuming none exist.

The public API inventory MUST distinguish declarations from effective reachability. A public item in an inaccessible module may become reachable through a facade; a restricted item cannot be made externally accessible merely by documenting it. Inspect macro expansions and generated interfaces where they affect the public surface. Record the configuration and toolchain under which each observation was made.

An export change is a contract change even if no algorithm changes. Documentation-only authorization does not permit editing declarations, manifests, features, lint policy or source code.

## 14. Export classification and ownership

| Class | Purpose | Required evidence |
|---|---|---|
| Canonical path | Authoritative access to a definition | Owner, definition path, semantic contract |
| Convenience export | Shorter access to an existing item | Consumer need, identical type identity |
| Compatibility alias | Preserve historical access | Previous path, replacement, migration policy |
| Prelude | Deliberately curated imports | Explicit member list, collision analysis |
| Experimental interface | Authorized provisional contract | Stability notice, feature and lifecycle policy |
| Generated interface | Schema-derived or macro-produced surface | Generator, input version, reproducible output |
| Restricted integration | Internal collaboration | Least visibility and authorized consumers |

A public path MUST have exactly one authoritative definition. Multiple paths to the same definition are permissible only when intentional. An alias MUST NOT silently become a newtype, conversion layer, duplicated trait, or alternative implementation. A wrapper with distinct semantics requires its own contract and compatibility review.

The owner of the definition owns invariants, constructors, errors, semantic behavior and representation decisions. A facade owns the selection and documentation of exports, not the underlying semantics. Where the facade promises additional behavior, that behavior MUST have a separate approved integration contract.

## 15. Repository-specific baseline examples

The following observations are from commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. They are source observations, not proof that the repository compiles or that all listed interfaces are approved for external stability.

| Observed path | Observed declaration or role | Required preservation |
|---|---|---|
| `src/frontend/mod.rs` | `pub use ast::node::program::Program` | Preserve the canonical AST program identity |
| `src/frontend/mod.rs` | Explicit semantic service and result exports | Keep semantic behavior owned by `semantic` |
| `src/frontend/ast/node/mod.rs` | Explicit exports of `NodeId`, `NodeKind`, metadata and source types | Keep foundational definitions in their owning modules |
| `src/quantum/ir/mod.rs` | `pub use quantum::qubit` and selected qubit types | Preserve identical canonical qubit identity through both paths |
| `src/quantum/ir/mod.rs` | `pub use model::circuit as circuit` | Preserve the existing circuit compatibility path |
| `src/quantum/ir/mod.rs` | `pub use hashing as hash` | Preserve historical access while preferring the canonical hashing namespace for new code |

Do not infer physical source locations from these logical paths. Follow actual declarations. Do not rename or remove these interfaces as part of adopting this handbook. Any discrepancy between source comments and declarations MUST be recorded and resolved through the owning contract and governance process.

## 16. Admission procedure

1. Identify the consumer and operation that requires the export. Determine whether an existing canonical path is sufficient.
2. Resolve the definition, its dependencies, current visibility and existing aliases. Reject duplicate ownership.
3. Choose the narrowest appropriate boundary. Prefer restricted visibility for internal consumers; external exposure requires a documented external contract.
4. Describe the proposed public path, feature conditions, signature, invariants, failure behavior, resource obligations and stability class.
5. Compare the effective API before and after the change, including trait implementations, generic bounds and public associated items.
6. Review naming, collisions, dependency direction, security, portability and compatibility. Resolve missing design decisions before implementation.
7. Obtain the required authorization. Implement the canonical definition before dependent facade changes, unless an approved integration sequence requires a coordinated change.
8. Execute applicable verification and record evidence. Do not claim successful integration merely because the declaration exists.

## 17. Explicit facade and prelude contracts

Composition roots SHOULD use explicit `pub use` declarations or explicitly named groups. A glob export requires documented justification and a review of its effective expansion under every supported configuration. Convenience does not justify exporting all descendants. Private test imports are not public glob exports and must be evaluated according to their actual scope.

A prelude MUST remain a curated contract, not an inventory of the entire crate. Adding a trait to a prelude may change method resolution for existing consumers; adding a type may introduce ambiguous names. Review both wildcard-import consumers and explicit-import consumers. A prelude MUST NOT introduce competing names for different semantic concepts without deliberate disambiguation.

A facade MUST NOT initialize hardware, load credentials, contact providers, allocate global resources or perform execution merely to make types reachable. Any exported initialization function must have an explicit lifecycle and authorization contract.

## 18. Public interface completeness

For each exported item, the owning specification MUST establish the following where applicable:

- Exact signature, generic parameters, associated types, trait bounds and lifetime relationships.
- Valid inputs, output guarantees, units, ownership and borrowing, invariants, equality and ordering semantics.
- Error classification, cancellation, partial results, retry and idempotency behavior.
- Allocation and resource accounting, concurrency and synchronization obligations, determinism and reproducibility.
- Security and capability requirements, privacy, external effects, serialization and schema compatibility.
- Feature predicates, supported platforms, stability status, examples, consumers and verification cases.

A public signature MUST NOT expose an inaccessible type or a dependency-specific representation accidentally. Review associated types, returned iterators, callbacks, error payloads, public fields, trait implementations and macro-generated items. An intentional external dependency type in a public contract requires dependency and compatibility review.

Public traits require review of downstream implementability, object safety where trait objects are promised, coherence, blanket implementations and extension strategy. Adding required trait methods or tightening bounds may break downstream implementations. Do not seal an existing open trait without compatibility assessment.

## 19. Domain neutrality and resource contracts

Universal exports MUST express semantic requirements independently of incidental target capacity. Hardware-specific APIs belong to their owning target or provider boundaries. Canonical AST and IR exports MUST NOT depend on concrete provider clients, credentials, physical execution or downstream optimization implementations.

No public interface may impose arbitrary fixed ceilings on qubits, nodes, operations, devices, packages, workers or extensions. Representation bounds and protocol constants require documented justification; checked conversion failures MUST be explicit. Operational budgets MUST come from applicable resource policy and capabilities. A public constructor must not bypass resource admission when constructing untrusted variable-size values.

Resource-intensive exports MUST document cancellation and failure behavior. Where an operation is pure and bounded by its representation, document why no cancellation or external resource manager is required. Do not impose irrelevant runtime dependencies on foundational value types.

## 20. Feature, platform and version contracts

Record the complete effective feature predicate for each conditional export, including enclosing modules. A feature must represent documented optional functionality, not conceal a broken mandatory interface. Supported combinations MUST be derived from actual manifests and approved compatibility policy; do not assume that all features are mutually compatible or that a named feature implements its advertised capability.

The public API version, package version, language version, IR schema version and protocol version are separate contracts. The observed frontend and AST node module schema constants illustrate this separation. A version increment MUST follow the owning compatibility policy; it does not by itself repair a breaking change.

Platform-dependent exports MUST identify supported targets and explicit unsupported behavior. A target-specific omission must not be mistaken for a universal semantic restriction. Where portability is promised, test representative supported targets and document unavailable environments.

## 21. Compatibility and migration procedure

Compare the baseline and candidate effective API. Classify additions, removals, renames, visibility changes, signature changes, trait changes, feature changes and behavioral changes. Even additions can break wildcard imports, exhaustive matching, inference or trait resolution. Evaluate actual consumer contracts rather than assuming all additions are compatible.

For a relocation, retain the old path as an explicit re-export when the approved compatibility policy requires it. Verify that old and new paths refer to the same definition. For a behavioral replacement, document conversion semantics and error mapping; do not label a wrapper as a transparent alias if it changes identity or behavior.

Deprecation requires an approved replacement, migration instructions, applicable support policy and verification of existing consumers. No arbitrary removal deadline is established by this document. Removal requires separate authorization and evidence that applicable compatibility obligations have been satisfied.

If a baseline already fails compilation, record the baseline failure and distinguish it from candidate regressions. Do not weaken tests, hide modules behind features or broaden visibility to manufacture a passing result.

## 22. Verification matrix

| Check | Required method | Acceptance condition |
|---|---|---|
| Canonical identity | Compile a consumer passing a value between canonical and alias paths without conversion | Same type, no duplicate definition |
| External reachability | Compile a separate consumer or integration test using the intended public path | Intended items accessible |
| Restricted access | Approved compile-fail fixture attempting access from outside the boundary | Failure for the expected privacy reason |
| API delta | Compare effective baseline and candidate public surfaces under matching configurations | Every change classified and authorized |
| Feature isolation | Compile and test applicable supported configurations | No missing exports or unintended exposure |
| Trait compatibility | Compile representative downstream implementations and method calls | Required compatibility preserved |
| Documentation | Generate and inspect applicable public API documentation and examples | Paths, signatures and stability claims agree |
| Resource behavior | Exercise applicable policy denial, overflow and cancellation | Explicit failure, no unauthorized effects |
| Dependency direction | Inspect imports and dependency graph | No forbidden reverse dependency |
| Compatibility | Compile historical supported import paths and consumer fixtures | Approved migration obligations satisfied |

Use actual repository commands and toolchain. For the observed root package, candidate checks include `cargo check --lib`, `cargo test --lib`, `cargo test --doc`, and `cargo doc --no-deps`, with applicable feature arguments. These are proposed verification commands, not executed results. Discover workspace membership before using workspace-specific commands. Use an approved API comparison tool if available; do not introduce dependencies or nightly requirements without authorization.

A test inside the defining module is insufficient to establish external reachability because it may access private items. A size comparison is insufficient to establish type identity. A compile-fail test must verify the expected diagnostic rather than accepting unrelated compilation failure.

## 23. Export review record

The following human-review fields are mandatory for a nontrivial export change. This is a proposed documentation record, not an executable schema or a new repository file requirement.

```yaml
baseline_commit: <verified commit>
package_and_target: <actual manifest identity>
authorization: <scope and reference>
owner_definition: <resolved source and symbol>
public_paths_before: <observed paths>
public_paths_after: <proposed paths>
classification: <canonical/convenience/compatibility/prelude/etc>
consumer_contracts: <references>
feature_and_target_predicates: <actual predicates>
compatibility_impact: <assessment>
resource_and_security_contract: <references or justified not applicable>
verification: <commands, configuration, results, evidence>
open_decisions: <unresolved items>
review_status: <pass/fail/blocked/not applicable per requirement>
```

Record unknown values explicitly. A missing mandatory decision blocks implementation readiness. Evidence MUST identify the revision and configuration to which it applies. A source inspection result is not interchangeable with a compiler result.

## 24. Negative acceptance cases

Reject a candidate when it creates a second `QubitId` to satisfy an import; replaces an existing alias with an incompatible wrapper without approval; exposes an internal mutable field to avoid writing a validated constructor; exports an entire provider implementation through a universal semantic facade; adds a prelude trait without collision review; removes a historical path solely to simplify the directory tree; hides a failing mandatory export behind a new feature; or declares a planned Danga interface as an implemented public crate API.

Reject claims that a public API is stable solely because rustdoc generated successfully, or that all consumers are compatible solely because unit tests in the owner module passed. Record the missing evidence and required corrective action. No mandatory failure may be converted to not applicable without a reason tied to the actual contract.

## 25. Completion and long-term maintenance

An export change is ready for implementation only when ownership, scope, interface, feature conditions, compatibility and verification requirements are resolved. It is implemented only when the authorized source change exists. It is verified only when the required checks have executed successfully or an authorized, documented disposition exists for each unavailable check. Final approval belongs to the established governance process.

Maintain canonical paths and historical compatibility according to approved policy. Keep API documentation and examples aligned with actual behavior. Reassess the surface when dependencies, generators, features, targets or component boundaries change. Preserve POCO-REAF by keeping semantic contracts independent of incidental implementation details while explicitly versioning contracts that must evolve.

End of `CONTRIBUTION/structure/public_exports.md`.
