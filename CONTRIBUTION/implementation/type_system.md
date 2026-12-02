# Zamani — Type System

## 1. Document identification

| Property | Value |
|---|---|
| Document | Type System |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/type_system.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Represent architectural invariants using explicit types.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Identify canonical type ownership, valid states, units, lifetime and conversion requirements.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Use newtypes for distinct quantities and identities, enums for genuinely closed state sets and validated constructors for constrained values. Keep extensible domains open through versioned interfaces. Define checked conversions and ownership semantics.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not conflate logical and physical resources or silently narrow integers.

## 9. Verification and acceptance

Test invalid construction, boundary conversions, serialization and compatibility of public types.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Repository evidence and authority boundaries

The inspection baseline is commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. The following observations are not proof of successful compilation or complete language support.

| Evidence | Consequence |
|---|---|
| `AGENTS.md`, sections 5–7 | Resolve governing contracts before introducing a type; preserve canonical ownership and strong typing. |
| `ZAMANI_TYPE_SYSTEM.md` | Declares language primitives, composites, dependent types, linear and affine types, quantum abstractions, bidirectional inference and subtyping. Each capability requires independent implementation evidence. |
| `src/frontend/ast/node/types/mod.rs` | Source-level `TypeExpr` is canonical; specialized type modules are façades, not competing type systems. |

The AST module MUST NOT acquire responsibility for name resolution, inference, checking, substitution, resource allocation, routing, scheduling or target selection. Semantic analysis resolves source type expressions; lowering consumes resolved types. Each subsequent representation MUST have a documented semantic correspondence, not a presumed identity with its predecessor.

The root type-system document describes `Int` as signed 64-bit and `Float` as IEEE 754 binary64. These declared language semantics MUST NOT be silently replaced by Rust `usize`, host pointer width or arbitrary precision. Conversely, these primitive widths MUST NOT be interpreted as universal limits on resource cardinality or computation. Any change to language semantics requires an approved language decision.

## 12. Type ownership and admission register

Before introducing or modifying a type, the contributor MUST record the following for the owning file and every affected consumer.

| Field | Required evidence |
|---|---|
| Identity | Exact path, qualified name, owner, contract revision |
| Semantic category | Syntax, resolved meaning, IR, target representation, runtime value or infrastructure value |
| Representation | Fields, visibility, units, valid ranges, encoding, ownership and lifetime |
| Construction | Validated constructors, parsing rules, defaults if semantically valid |
| Operations | Signatures, preconditions, postconditions, failure and effects |
| Dependencies | Required imports, permitted dependencies and prohibited downstream dependencies |
| Evolution | Public compatibility, versioned encoding, migration and extension rules |
| Verification | Positive and negative cases, resource boundaries, integration evidence |

A new type MUST NOT be introduced merely to avoid importing an existing canonical type. A distinct type is justified when its semantic meaning, authority, lifetime, units or invariants differ. An alias MUST NOT be used as a substitute for a distinct type when accidental interchange would violate a contract. A façade MUST delegate to the canonical representation rather than maintain a second mutable copy.

## 13. Layer-specific representation and lowering

| Layer | Owns | Must not assume |
|---|---|---|
| Source AST | Spelling, structure, spans, unresolved names and type expressions | Resolved identity, physical layout or hardware capacity |
| Semantic model | Resolved types, constraints, substitution and language validity | A particular target representation |
| Universal IR | Verified computational meaning and lowering obligations | Vendor-specific implementation details |
| Domain IR | Domain-specific semantic representation | Physical assignment unless explicitly part of its approved semantics |
| Target/backend | Legal target layout, instruction representation and capability matching | Permission to change source meaning |
| Runtime | Actual values, handles, lifetime and resource accounting | Permission to bypass verified constraints |

These are architectural responsibilities, not claims that every listed stage is implemented. A lowering contract MUST state which invariants are preserved, discharged, transformed or deferred to a checked runtime operation. Unsupported constructs MUST produce an explicit diagnostic or typed failure. An unresolved type MUST NOT become a default integer, unit value or opaque success marker merely to continue compilation.

## 14. Construction, state and representation invariants

Constrained values MUST expose checked construction and prevent ordinary consumers from manufacturing invalid states. Fields SHOULD remain private when unrestricted mutation would violate invariants. A constructor MUST validate all cross-field relationships before publishing the value. Deserialization, conversions, builders and mutation APIs MUST enforce equivalent invariants.

Use an enumeration for a genuinely closed set of states, with explicit transitions where relevant. Use an extensible, namespaced and versioned representation when new domains, providers or capabilities must be added independently. Unknown extensions MUST be preserved or rejected according to the owning contract; they MUST NOT be silently interpreted as a known variant.

`Default` is permitted only when its value has documented semantic meaning. Absence, unknown, unsupported, denied, unresolved and invalid are distinct states. `Option` MUST NOT hide errors that a consumer needs to distinguish. A result containing diagnostics MUST specify whether a partial value is usable and for what purpose.

## 15. Numeric, dimensional and cardinality contracts

Every numeric type MUST identify its units, signedness, precision, representable range and overflow policy. Conversion MUST distinguish exact, rounded, truncated and unrepresentable outcomes. Narrowing MUST be checked unless an approved operation explicitly defines modular or saturating semantics. Floating-point contracts MUST address NaN, infinities, signed zero, rounding and comparison where relevant.

Resource quantities, durations, addresses, offsets, identities and probabilities MUST NOT be interchangeable solely because they share a primitive representation. Dimensioned arithmetic MUST preserve units. Probability representations MUST specify normalization and tolerance; tolerance is a documented numerical policy, not an arbitrary global constant.

Symbolic cardinalities MUST remain symbolic until the owning stage can resolve them. A concrete allocation requires representability checks, checked size arithmetic, capability negotiation and resource authorization. Zero cardinality MUST be accepted or rejected according to the actual semantic contract, not a blanket rule. Representation exhaustion, resource exhaustion and unsupported target capacity MUST be distinguishable.

## 16. Generics, inference and substitution

A type parameter MUST have a defined binding scope, kind, bounds and substitution rules. Substitution MUST avoid capture and preserve constraints. Generic instantiation MUST NOT silently erase effects, ownership, resource cardinality or required capabilities. The owning semantic contract MUST define when unresolved parameters are legal and when they block lowering.

The repository language document declares bidirectional inference and required function-signature annotations. Contributors MUST reconcile implementation with the approved grammar and semantic specification before changing inference behavior. Ambiguous inference MUST produce a diagnostic with relevant source context. Inference search and recursion MUST be governed by explicit operational budgets, with exhaustion distinguished from a proof of invalidity.

Dependent types, equality types and proof obligations MUST NOT be marked verified without an actual derivation or approved checker result. The implementation MUST distinguish syntactic equality, definitional equality and any additional equivalence relation defined by the language. Unsupported proof obligations MUST remain explicit.

## 17. Ownership, effects and quantum resources

Rust ownership and Zamani language ownership are separate contracts. Rust borrow checking protects implementation memory; it does not by itself prove that a compiled Zamani program satisfies linearity, affinity, aliasing or quantum restrictions.

The semantic owner MUST define consumption, borrowing, duplication, movement and destruction for each resource category. Linear resources require exactly-once usage according to the language's approved rules; affine resources permit at most one use. Branch joins, loops, exceptional exits and asynchronous transfers MUST preserve the applicable resource obligations. A quantum resource MUST NOT be made duplicable by deriving a Rust trait on its syntax or descriptor representation. Copying a classical descriptor is not cloning a quantum state.

Logical qubit identity, physical placement and runtime handle MUST remain distinct. `QReg[N]` MUST NOT acquire an arbitrary maximum N from an AST convenience type. Target limitations belong to capability and resource checks. Measurement and reset MUST preserve their declared effects; a lowering MUST NOT treat them as ordinary pure value conversions.

## 18. Interfaces, subtyping and extensibility

The language document declares structural interface subtyping and nominal class subtyping. The semantic implementation MUST define conformance, identity, variance, visibility, substitution and ambiguity rules before accepting new cases. Rust trait implementation or structural field similarity alone MUST NOT be presented as proof of Zamani subtyping.

Public type contracts MUST specify which trait implementations are semantic guarantees and which are conveniences. Equality, ordering and hashing MUST agree where their contracts require agreement. A type with partial ordering MUST NOT invent a total order without an explicit canonicalization policy. Adding a trait implementation MUST be reviewed for coherence and downstream compatibility.

Domain extension registration MUST identify namespace, version, capabilities, validation and lowering support. Unknown extensions MUST NOT be interpreted as ordinary primitives. Adding a hardware provider MUST NOT require adding provider-specific variants to the canonical source AST merely to express target capabilities.

## 19. Serialization and interoperability

Persistent representations MUST identify schema and version independently of Cargo package version. Rust memory layout, discriminants, pointer values and debug output MUST NOT be assumed stable wire formats. Encoding MUST define integer widths, byte order, canonical ordering and handling of unknown fields where relevant. Decoding MUST validate before exposing a trusted value and MUST account for allocation, nesting and expansion budgets.

Foreign types MUST cross an explicit adapter that documents semantic mapping, representability, ownership, lifetime, effects and failure. An adapter MUST reject unsupported semantics rather than silently approximate them. Unsafe native interoperability remains subject to the root owner-approved exception process; this document grants no exception.

## 20. Implementation sequence and integration

1. Inspect governing instructions, existing canonical types and all affected consumers.
2. Resolve semantic ownership and the file-level contract before implementation.
3. Implement independent identities, units, errors and primitive representations according to the actual dependency graph.
4. Implement checked constructors and invariant-preserving operations.
5. Implement composite types, constraints and validation after prerequisites are available.
6. Integrate semantic resolution, lowering and adapters in dependency order.
7. Register intentional module exports without duplicate ownership.
8. Verify compatibility, resource behavior and downstream semantic preservation.

For the observed AST structure, `type_expr.rs` is the canonical source representation and the specialized modules listed in `types/mod.rs` are focused APIs over it. Contributors MUST inspect the actual child implementations and consumers before modifying them. This observed façade contract is not evidence that every child implementation currently conforms.

## 21. Verification matrix

| Obligation | Minimum evidence |
|---|---|
| Construction | Valid values accepted; invalid fields and cross-field combinations rejected |
| Conversion | Exact boundaries, overflow, signedness and precision loss tested |
| Generic substitution | Scope, capture avoidance, bounds and unresolved cases |
| Ownership | Valid transfers and rejection of prohibited duplication or consumption |
| Lowering | Preserved meaning, explicit unsupported cases and target capability failures |
| Serialization | Round trips, malformed input, version mismatch and resource exhaustion |
| Compatibility | Existing public consumers and approved migration cases |
| Determinism | Equivalent inputs under declared conditions yield equivalent canonical results |
| Resource policy | Configured exhaustion reported distinctly from semantic invalidity |

Tests MUST exercise real implementations. A mock can verify an adapter contract but MUST NOT be presented as proof of the external implementation. Property-based or formal evidence SHOULD be used where finite examples cannot adequately cover the invariant. Test seeds, toolchain, features and pinned revision MUST be recorded where applicable.

## 22. Rejection and completion gates

Reject a change if it introduces competing canonical types, unchecked narrowing, invalid public construction, target coupling in source types, implicit resource ceilings, unverified proof claims, hidden semantic approximation, or incompatible public changes without approval. Missing evidence MUST be recorded as blocked rather than passed.

The completion record MUST identify the baseline, affected type owners, changed contracts, consumers, compatibility assessment, verification results, unresolved issues and reviewer disposition. Documentation acceptance is separate from implementation and production acceptance. This register is a human-readable contribution procedure; it does not establish a new serialized schema or authorize changes to language semantics.

---

End of `CONTRIBUTION/implementation/type_system.md`.
