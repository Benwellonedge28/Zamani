# Zamani — Abstract Syntax Tree

## 1. Document identification

| Property | Value |
|---|---|
| Document | Abstract Syntax Tree |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/components/compiler/ast.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/components/compiler/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Preserve source-level meaning in a domain-neutral representation.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve root and nested AGENTS.md, owner authorization, approved decisions and component contracts before work. Report conflicts and unresolved interfaces. This document does not authorize source changes.

---

## 5. Representation

Use canonical node identities, source spans, typed declarations, expressions, statements, types and extensible operations. Define identity stability and ownership.

---

## 6. Extensions

Represent effects, resources and capabilities through approved extensible contracts. Do not embed LLVM, QIR, device or provider objects in native AST.

---

## 7. Traversal

Define visitor order, mutation rules and structural validation. Preserve unknown extensions where safe or reject explicitly.

---

## 8. Verification

Test construction invariants, traversal completeness, deterministic serialization and source provenance; reject invalid trees before semantic lowering.

## 9. Integration and evidence

Record the pinned revision, applicable file contracts, producer and consumer interfaces, dependency order and verification outcomes. Preserve Safe Rust, POCO-REAF and configurable or negotiated resource budgets. Report unavailable evidence.

## 10. Prohibited practices

Do not invent repository interfaces, conceal unsupported behavior, bypass verification or introduce arbitrary architectural ceilings. Do not treat planned functionality as implemented.

## 11. Acceptance and maintenance

Review each requirement against approved component designs and map it to inspection, tests or proof. Record unresolved decisions before implementation. Update through the governance amendment process when contracts change.

---

## 12. Repository-specific authority and admission

The native AST is the canonical representation of source structure and programmer intent, not a verified semantic model. At inspected commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, the following files establish relevant contracts. This register records inspected architectural declarations, not proof of successful compilation or complete implementation.

| Authority | Responsibility | Forbidden duplication |
|---|---|---|
| `src/frontend/ast/node/mod.rs` | Node namespace composition and foundational exports | Alternative AST root or algorithms in facade |
| `src/frontend/ast/node/node_id.rs` | Syntax identity and explicit allocation | Global counters, hardware IDs, pointer identities |
| `src/frontend/ast/node/node.rs` | Common identity, classification, span and metadata | Resolved symbols, inferred types, runtime state |
| `src/frontend/ast/node/metadata.rs` | Source/tool metadata and namespaced values | Implicit semantic or backend instructions |
| `src/frontend/ast/node/types/mod.rs` | Source type composition; canonical `TypeExpr` in owning child | Competing semantic type systems |

Before changing a node family, inspect its actual definition, constructors, parser producers, structural validators, visitors, traversal, serialization and semantic consumers. Retrieve applicable nested instructions and the complete relevant dependency graph. Record missing contracts as blockers, not as permission to invent interfaces. A module declaration is not proof that all referenced files compile. Source comments are evidence of intended architecture; approved specifications govern conflicts.

## 13. File-level contract and dependency admission

Every AST file MUST have a reviewed contract before implementation. The contract MUST identify its exact path, owner, purpose, non-responsibilities, public and private types, constructor and accessor signatures, permitted imports, prohibited dependencies, ownership and lifetime behavior, validation rules, errors, resource accounting, cancellation, concurrency, serialization and compatibility. It MUST identify parser producers and semantic consumers by verified paths and specify how each consumer handles every variant. Tests MUST have explicit expected results. No unresolved architectural choice may be delegated to an implementer as an undocumented assumption.

Foundational source identity, spans, node identity, classification and metadata MUST remain independently usable. The common node container consumes these foundations. Concrete node families consume the common node and relevant source abstractions. Builders and traversal consume the concrete representations. Structural validation consumes the completed tree. Semantic analysis consumes structurally admissible ASTs and produces separate semantic facts. ZUIR lowering consumes validated semantic information. Reverse dependencies from the AST into semantic analysis, ZUIR, domain IR, optimization, backend or runtime are prohibited.

A facade MUST expose canonical definitions rather than duplicate them. Re-exports MUST be deliberate and documented. A new dependency MUST be justified against the actual import graph; a conceptual data-flow arrow is not proof of a Rust dependency. Cycles in conceptual references require an explicit ownership and indirection contract, not mutually dependent crates or uncontrolled recursive allocation.

## 14. Identity, source and metadata invariants

`NodeId` identifies syntax, not semantic symbols, operations, physical resources or source offsets. The inspected identity contract uses explicit caller-owned allocation and deterministic allocation order. A contributor MUST preserve its checked representation and exhaustion behavior. Finite representational capacity is not a universal language limit. Zero/reserved identities MUST be handled according to the owning constructor; conversion to a platform index MUST be checked. Identity scope MUST be declared for every tree, fragment, cache and serialized artifact. Equal numeric IDs from independent scopes do not establish equal nodes.

Cloning an existing node MAY preserve identity when it represents the same syntax object; inserting a distinct occurrence MUST follow the owning allocation/remapping contract. The inspected common-node tests explicitly expect cloning to preserve identity and metadata/span replacement not to alter identity. Therefore a clone is not an allocation operation. Combining independently constructed fragments requires collision detection, deterministic remapping where authorized, and updating every affected reference and provenance record. A default constructor MUST NOT be assumed to allocate unique identity. Verify defaults and builders before using them in a multi-node tree.

Source spans MUST preserve source identity and coordinate units, distinguish generated or synthetic origins, and be validated against the correct source revision. Byte ranges MUST not split UTF-8 code points when used to slice source text. Conversion to editor coordinates belongs to a documented adapter; byte offsets, Unicode scalar positions and UTF-16 positions are not interchangeable. Macro expansion and desugaring MUST retain the origin chain required for diagnostics. Missing source information MUST be represented explicitly, not fabricated as a real location.

Metadata keys MUST follow the canonical namespace contract. The inspected metadata design uses ordered maps and serde structural serialization; this does not by itself prove canonical wire encoding. Unknown metadata MUST be preserved when safe and required by compatibility; unknown required semantics MUST NOT be treated as inert metadata. Metadata MUST NOT authorize effects, carry live device handles, override language semantics, or expose credentials. Apply admission limits to metadata depth, aggregate bytes and collection size before expensive construction where possible. Redaction for diagnostics or export MUST be explicit and must not silently alter the original AST.

## 15. Source constructs and domain extensibility

Declarations, expressions, statements, patterns, generic parameters, annotations, effects, capabilities, resources and domain operations MUST represent source-level syntax. Preserve distinctions required by the language specification, including explicit versus inferred syntax, source ordering, modifiers and symbolic cardinality. Do not collapse absent, unknown and explicitly empty values unless the governing contract declares equivalence.

The source type family MUST use the canonical `TypeExpr` representation and its focused facades. Name resolution, inference, substitution, trait selection, ownership checking and target layout are downstream responsibilities. A source resource expression may describe a constant, symbolic or runtime-derived quantity when permitted by the language; it MUST NOT be rejected solely because an arbitrary target cannot realize it. Physical mappings, gate catalogs, topology, calibration, backend credentials and runtime handles are not AST data. A source-level operation name is not proof that a provider supports it.

Extensions MUST declare their namespace, version, owning specification, allowed syntax, structural invariants, traversal behavior, serialization policy and semantic consumer. An extension MUST NOT silently change existing syntax or create a second universal AST. Unknown optional data may be retained opaquely under explicit policy; unknown required constructs must produce a structured unsupported-feature outcome before executable lowering. External formats have their own translation boundaries and MUST NOT force QIR, LLVM, OpenQASM or vendor-specific objects into the native AST. Any translation must record information loss and reject loss of required meaning.

## 16. Construction, mutation and structural validation

Constructors and builders MUST establish local invariants or return a typed failure. Whole-tree validation MUST establish cross-node invariants that cannot be checked locally: identity uniqueness in scope, reference integrity, permitted child relationships, source range consistency, required fields, extension admission and representation integrity. The actual schema determines which references and cycles are legal; do not assume every auxiliary graph is a tree. Structural validation MUST remain distinct from name resolution, type checking and resource feasibility.

A recovered or incomplete parse MAY yield an AST for diagnostics or tooling if its status is explicit. It MUST NOT be promoted to a valid compilation input merely because a root node exists. Structural errors MUST prevent successful publication at the verified boundary. Mutation MUST preserve invariants or invalidate the corresponding validation evidence. A failed transformation MUST NOT leave a partially updated tree marked valid. Where transactions or immutable replacement are used, define the commit point and cleanup behavior. Side tables keyed by node identity MUST be invalidated or remapped when a transformation changes their assumptions.

## 17. Visitors, traversal and transformations

Each node family MUST specify child enumeration, ordering, optional children, collection ordering, extension dispatch and treatment of non-owning references. Visitors MUST cover every relevant variant; a wildcard that silently skips a newly added semantic child is unacceptable. Preorder and postorder traversal MUST have defined entry/exit behavior, including early termination and error propagation. Shared references MUST not cause accidental repeated mutation. Traversal over graphs MUST define cycle detection or visited-state policy where applicable.

Mutable visitors and folds MUST state whether identities are retained, replaced or remapped; preserve source provenance according to the transformation contract. A transformation MUST not silently reorder source constructs where order is meaningful. A no-op fold SHOULD preserve structural equality and required metadata. Structural equality, identity equality and semantic equivalence are distinct; an AST equality test cannot certify semantic equivalence. Any transformation claiming semantic preservation needs evidence at the appropriate semantic boundary.

## 18. Resource management, determinism and safety

Use Safe Rust under repository policy. Avoid panic, unchecked indexing, unchecked arithmetic and unbounded recursion on malformed input. Explicitly distinguish implementation budgets from language semantics and target capacities. The absence of a configured limit does not promise unlimited memory or stack space. Define accounting for nodes, edges, metadata, recursion or work depth, serialized bytes and traversal work as appropriate. Charge work before expansion, cloning or allocation where feasible. Return structured resource exhaustion rather than truncating a valid tree and calling it complete. Do not claim recovery from allocator aborts that the implementation cannot intercept.

Use iterative or explicitly bounded traversal where deep untrusted input can exhaust the stack; consider destruction and serialization depth as well as construction. Large inputs SHOULD support incremental or partitioned processing when the actual architecture permits it. Parallel fragment construction MUST use explicit identity scopes and deterministic merge ordering. Immutable sharing is permitted subject to actual field types and ownership; do not assert thread safety without verifying trait bounds. Cancellation MUST be cooperative, checked at documented work boundaries, and must not publish incomplete output as valid. Record partial progress only with an explicit incomplete status. Determinism requires identical input, configuration, extension versions and allocation sequence; it does not imply stable IDs across arbitrary edits.

## 19. Serialization and compatibility

Persistent AST formats MUST identify schema version, source identity scope, node representation, extension policy and required metadata. Use the owning serialization contract; serde derives alone do not establish a stable protocol. Specify canonical ordering, integer widths, text encoding, optional values and unknown-field handling. Never serialize native pointers, memory layout, process-local handles or platform-dependent indices as portable identity. Decode untrusted input under explicit budgets, validate invariants before publication, and reject incompatible required versions. Round-trip tests MUST compare the declared preservation contract rather than merely checking that decoding returns success.

Distinguish local metadata version, AST schema, module API, language edition and compiler package version. A migration MUST state supported source and destination versions, identity/provenance mapping, information loss, validation and failure behavior. Compatibility aliases MUST point to the canonical representation. Removal or modification of public variants, fields, serialization tags or visitor methods requires impact review and approved migration where applicable. Do not silently reinterpret old serialized data.

## 20. Integration and independent-file-first sequence

Use the actual dependency graph to schedule work: source primitives and identity; classification and metadata; common node; independent concrete leaf types; composite node families; builders; traversal and visitors; structural validation; serialization; parser adapters; semantic integration; composition and cross-boundary tests. This is a recommended dependency order, not authorization to create unverified paths or modify unrelated files. Freeze foundational interfaces only after their producer/consumer contracts and tests are reviewed. If a later file reveals a genuine contract defect, report it and obtain scoped authorization for correction; never preserve an incorrect contract merely to avoid reopening a file.

For each parser-to-AST mapping, record the grammar production, token/span origin, node constructor, identity allocation owner, error/recovery behavior, structural validator, visitor and semantic consumer. For semantic handoff, record validation status, source revision, identity scope, required extensions and diagnostic provenance. Semantic side tables MUST remain owned by the semantic layer; AST metadata is not a substitute. For ZUIR handoff, verify that the semantic model—not raw syntax or recovered nodes—establishes required meaning. A compiler integration test MUST exercise the actual canonical interfaces rather than a duplicate fixture AST.

## 21. Verification register

The following are required acceptance scenarios where applicable. Each test MUST record fixture, configuration, expected outcome, observed outcome, commit and toolchain. Not-run tests remain pending; source inspection does not establish execution success.

| ID | Scenario | Required oracle |
|---|---|---|
| AST01 | Repeat identical allocation sequence | Identical IDs within declared scope |
| AST02 | Reserved identity and representation exhaustion | Checked rejection, no wrap or duplicate |
| AST03 | Merge independently allocated fragments | Collision handled explicitly; references consistent |
| AST04 | Clone versus distinct occurrence | Clone preserves identity; new occurrence obeys allocator |
| AST05 | Replace span or metadata | Identity unchanged under owning contract |
| AST06 | Invalid UTF-8 slicing boundary or wrong source revision | Structured rejection, no panic |
| AST07 | Generated/desugared source | Required origin chain preserved |
| AST08 | Unknown optional metadata | Preserved or explicitly handled by approved policy |
| AST09 | Unknown required extension | Rejected before executable lowering |
| AST10 | Duplicate identity or invalid child relationship | Structural validation fails |
| AST11 | Recovered parse | Incomplete status cannot become verified input |
| AST12 | All node variants and optional children | Visitor coverage and documented order |
| AST13 | No-op fold | Required structure, identity and metadata preserved |
| AST14 | Failed mutation | No valid partial publication or stale evidence |
| AST15 | Deep or oversized untrusted tree | Budget outcome without silent truncation |
| AST16 | Cancellation during traversal | Explicit cancellation/incomplete status |
| AST17 | Parallel fragment merge | Deterministic output under declared conditions |
| AST18 | Serialization round trip | Required fields, identities and provenance preserved |
| AST19 | Incompatible schema or malformed payload | Structured failure before publication |
| AST20 | Symbolic resource across targets | AST unchanged by incidental target capacity |
| AST21 | Dependency audit | No reverse dependency into semantic/backend/runtime layers |
| AST22 | Parser-to-semantic integration | Canonical nodes consumed; invalid trees rejected |
| AST23 | Metadata redaction and export | No unauthorized secret disclosure; original unchanged |
| AST24 | Public API migration | Approved compatibility behavior verified |

## 22. Acceptance, evidence and maintenance

Acceptance requires complete relevant repository inspection, approved file contracts, verified ownership, dependency review, applicable Safe Rust checks, structural and integration tests, resource and cancellation tests, compatibility evidence and documented unresolved risks. Record exact commands and outcomes; do not substitute a module-surface test for full behavior. The inspected source contains tests for identity ordering, clone behavior, metadata ordering and type facade reachability; their presence is not evidence that they passed. No compiler execution was performed during this handbook revision. The five inspected AST files are not the entire AST subsystem. Nested instructions, concrete validators, serializers, builders, parser adapters and semantic consumers require further inspection before implementation or freeze.

Reject competing ASTs, target-specific fields, implicit global identity allocation, unchecked identity conversion, undocumented traversal omissions, silent extension loss, arbitrary hardware ceilings, unvalidated deserialization and unsupported readiness claims. Record deviations through the repository governance process. Maintain the register when canonical paths or interfaces change. This handbook does not authorize source modifications or establish a new AST API. Final approval remains with the authorized repository governance process.
