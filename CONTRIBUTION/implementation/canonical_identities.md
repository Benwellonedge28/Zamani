# Zamani — Canonical Identities

## 1. Document identification

| Property | Value |
|---|---|
| Document | Canonical Identities |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/canonical_identities.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Preserve identity across compiler and execution boundaries.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Locate authoritative identity definitions and establish namespace, allocation, persistence and equality semantics.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Reuse owning-layer identifiers; define explicit mapping for logical to physical and cross-layer translation. Detect collisions and exhaustion; retain provenance and distinguish ephemeral from persistent identities.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not create competing identifiers or silently reuse stale identities.

## 9. Verification and acceptance

Test uniqueness within scope, exhaustion, mapping round trips and stale-reference rejection.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Repository evidence and authority boundaries

The following observations are pinned to commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. Reconcile them against the implementation baseline before changing code.

| Evidence | Ownership | Status |
|---|---|---|
| `src/frontend/ast/node/node_id.rs` | Native AST syntax identity and explicit allocation | Retrieved source; execution not verified |
| `src/quantum/ir/core/identity.rs` | Quantum IR object identity and IR version contract | Retrieved source; execution not verified |
| `quantum::ir::qubit` | Logical and physical qubit identity | Ownership documented by retrieved IR source; owning implementation not inspected in this revision |
| `crates/danga/docs/specifications/core/identity/package.md` | Resolved package identity | Proposed specification, not verified implementation |

The AST identity MUST NOT become a semantic symbol, ZUIR value or physical resource identity. The quantum core identity module MUST NOT redefine qubit identities. Danga package identity MUST distinguish source, name and version under its approved canonicalization rules. These examples establish separation of authority, not a requirement that every identity use the same representation.

## 12. Identity admission register

Before introducing or changing an identity, the contributor MUST provide a reviewable register containing every field below. This register is a documentation contract, not a mandated machine-readable schema.

| Field | Required evidence |
|---|---|
| Concept and owner | Exact owning source path, canonical type and public import path |
| Scope | Graph, module, session, tenant, provider, artifact or other explicit namespace |
| Equality | Complete canonical fields and equivalence relation |
| Representation | Width, encoding, invalid values, construction and conversion rules |
| Allocation | Authority, uniqueness mechanism, concurrency and exhaustion behavior |
| Lifetime | Creation, publication, retirement, reuse and stale-reference behavior |
| Persistence | Schema version, canonical bytes, migration and unknown-version handling |
| Security | Trust boundary, authorization, disclosure and collision threat model |
| Consumers | Actual imports, mappings, indexes and persistent references |
| Verification | Named tests and expected outcomes, including failure cases |

A missing owner, unresolved equality relation or unspecified lifetime blocks implementation admission. An identity already provided by an owning component MUST be reused rather than recreated. A new wrapper around an existing identity is permissible only when it represents a genuinely distinct concept with an approved conversion contract.

## 13. Representation and equality

Identity types MUST distinguish identifiers from counts, offsets, capacities, addresses and collection indexes. Use opaque validated values when invalid states would otherwise be constructible. A numeric identity MUST NOT be interpreted as proof that a resource exists. A finite representation has a finite addressable namespace; this is not authorization to impose an unrelated language-level resource ceiling.

Equality MUST be reflexive, symmetric and transitive. Hashing MUST agree with equality. If total ordering is exposed, comparison MUST agree with equality and satisfy transitivity. Canonicalization MUST occur before equality where the owning contract requires it. Do not silently fold case, strip namespace information or normalize Unicode without an approved policy. Rust memory layout and process-dependent hash output MUST NOT become persistent identity encodings.

The AST's reserved zero representation is an example of a representation invariant, not a universal rule for every identifier. Conversions MUST preserve the owning type's actual valid domain and report invalid or unrepresentable values without truncation, wrapping or substitution.

## 14. Allocation and exhaustion

Allocation MUST be controlled by the owning graph, builder, session or explicitly authorized distributed authority. The contract MUST define the uniqueness scope and whether allocation is deterministic, random, content-derived or externally assigned. Deterministic allocation MUST specify ordering and origin; random allocation MUST specify collision handling and appropriate entropy where security requires it.

Before publishing an identity, validate namespace membership and reserve it atomically within the relevant authority. Failed reservation MUST NOT expose a usable identity. Checked exhaustion MUST return the owning error contract; no wraparound, implicit namespace reset or silent reuse is permitted. Resource policy MUST account for allocation tables and mapping storage separately from representation exhaustion. A cancelled allocation may leave a gap if the contract permits gaps; it MUST NOT create an ambiguous published object.

## 15. Lifecycle and stale references

The owner MUST define permitted transitions from creation through publication, retirement and any authorized reuse. A reference is usable only when its namespace, lifetime and object state satisfy the consumer contract. Removal MUST invalidate dependent references or preserve an explicitly documented historical lookup. Reuse requires a mechanism that prevents an old reference from resolving to a different object, such as a generation or non-reused namespace; the choice belongs to the approved component design.

Cloning a handle MUST NOT be confused with creating an independent semantic object. Copying an AST or IR fragment into another graph requires explicit identity preservation or remapping rules. Moving an object between containers MUST NOT renumber it solely because its storage index changes. Checkpoint restoration MUST reconcile allocator state with all restored live identities before admitting new allocations.

## 16. Cross-layer mapping and provenance

| Boundary | Required mapping obligation |
|---|---|
| AST to semantic model | Preserve syntax provenance while allocating semantic identities in their own scope |
| Semantic model to ZUIR | Record source-to-lowered correspondence, including eliminated and synthesized objects |
| Universal to domain IR | Preserve semantic meaning; allocate domain identities under the domain owner |
| Logical to physical qubits | Bind mapping to target, mapping revision and applicable execution interval |
| Runtime to provider | Preserve local job identity and explicitly scope provider-issued handles |
| Danga resolution to artifacts | Distinguish resolved package identity from artifact content identity and build invocation |

Mappings MUST specify direction, cardinality, validity interval and failure behavior. One-to-many and many-to-one transformations MUST NOT be forced into a bijection. Reverse lookup MUST be offered only when the contract defines its meaning. Missing, ambiguous, expired and unauthorized mappings MUST be distinguishable where relevant. Mapping updates MUST be published consistently with the objects they reference; partial updates must not masquerade as a verified mapping.

## 17. Distributed and concurrent identity

A local allocator MUST NOT be assumed globally unique. Distributed merging requires explicit namespace assignment, coordinated allocation or collision-checked reconciliation. The protocol MUST define behavior during partition, retry, duplicate delivery, restart and conflicting allocation. Retries of an idempotent creation request MUST return the same committed identity or a documented conflict, not silently create another object. Deterministic replay MUST record the inputs and ordering necessary to reproduce allocation decisions. Synchronization MUST preserve uniqueness without introducing undocumented global mutable state.

## 18. Persistence, migration and interoperability

Persistent identities MUST have a versioned encoding with explicit field order, widths, byte order and normalization where applicable. Decode MUST validate representation, namespace and schema before publication. Unknown required semantics MUST be rejected; optional extensions may be retained only under the owning format contract. A change to equality or canonical bytes requires compatibility assessment, migration and collision detection. Migration MUST preserve referential integrity and record old-to-new correspondence; failures MUST leave the previous valid state recoverable. External identifiers MUST be treated as untrusted scoped values rather than cast into local identity types.

## 19. Security and resource policy

Possession of an identifier MUST NOT imply authorization. Resolve access through the owning capability or policy boundary. Logs and diagnostics MUST NOT expose credentials, private tenant information or sensitive provider handles unnecessarily. Content digests MUST identify their algorithm and canonical input; ordinary hashes MUST NOT be represented as cryptographic authenticity. Untrusted identifier strings, mapping tables and decoded collections MUST be subject to explicit caller budgets, checked allocation and cancellation where applicable. Exhaustion, malformed input, collision, stale reference and access denial MUST NOT be silently converted into successful lookup.

## 20. Independent-file-first integration

1. Inspect root and nested instructions, owning definitions, actual imports and consumer contracts.
2. Resolve identity semantics, scope, error behavior and representation before implementation.
3. Implement foundational identity values and their local invariants before dependent models, following the actual dependency graph.
4. Implement allocation and mapping at the authorized owning layer; avoid reverse dependencies into consumers.
5. Register deliberate module exports and migrate consumers without creating competing types.
6. Verify persistence, concurrency and cross-layer behavior before declaring integration complete.

A later consumer requiring a different identity MUST trigger contract review, not an unreviewed foundational rewrite. Existing public aliases may be retained for compatibility only when they refer to the same authoritative type.

## 21. Verification matrix

| Case | Expected evidence |
|---|---|
| Valid and invalid construction | Valid values accepted; invalid representations rejected |
| Equality, hash and ordering | Algebraic laws hold over canonical fields |
| Allocation boundary | Exhaustion reported; no wraparound or duplicate publication |
| Scope separation | Identical raw values in distinct namespaces cannot alias accidentally |
| Deterministic replay | Same declared inputs and ordering yield same allocation sequence |
| Concurrent creation | Unique committed identities; consistent cancellation and retry outcomes |
| Graph copy and merge | Explicit remapping; references resolve to intended objects |
| Stale lookup | Retired references cannot resolve to unrelated objects |
| Persistence | Canonical round trip and rejection of malformed or unsupported encodings |
| Migration | Collision detection, reference preservation and recoverable failure |
| Authorization | Valid identity without permission does not grant access |
| Resource denial | No partial publication or unaccounted allocation |

Tests MUST exercise actual owning implementations and consumers, not only illustrative mocks. Use the applicable repository test targets and record exact commands, toolchain, feature set, commit and results. Missing targets or blocked checks MUST remain visible. Documentation review alone cannot establish runtime uniqueness or distributed correctness.

## 22. Rejection and completion

Reject changes that duplicate canonical types, conflate identifiers with indexes, assume global uniqueness without evidence, silently truncate conversions, reuse stale identities, persist unstable hashes, bypass authorization, or introduce arbitrary resource ceilings. Reject undocumented changes to equality, namespace or serialization semantics. Completion requires an approved identity register, reviewed dependency direction, compatibility assessment, requirement-to-test traceability and actual verification evidence. This proposed contribution standard does not itself approve new identity formats or change existing source contracts.
