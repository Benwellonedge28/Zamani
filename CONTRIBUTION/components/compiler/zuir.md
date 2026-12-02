# Zamani — Universal Intermediate Representation

## 1. Document identification

| Property | Value |
|---|---|
| Document | Universal Intermediate Representation |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/components/compiler/zuir.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/components/compiler/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Preserve universal computational semantics independently of target execution.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve root and nested AGENTS.md, owner authorization, approved decisions and component contracts before work. Report conflicts and unresolved interfaces. This document does not authorize source changes.

---

## 5. Canonical model

Define types, values, operations, regions, symbols, effects and capabilities through approved ZUIR contracts. Maintain canonical identity and provenance.

---

## 6. Lowering

Require verified semantic input and explicit mapping of source meaning. Target-specific layout, routing and provider execution belong downstream.

---

## 7. Extensions

Version extensions and serialization; preserve unknown data safely or reject unsupported semantics. Never silently erase required effects.

---

## 8. Verification

Check operand/result types, control flow, dominance where applicable, resource ownership and extension compatibility before further lowering.

## 9. Integration and evidence

Record the pinned revision, applicable file contracts, producer and consumer interfaces, dependency order and verification outcomes. Preserve Safe Rust, POCO-REAF and configurable or negotiated resource budgets. Report unavailable evidence.

## 10. Prohibited practices

Do not invent repository interfaces, conceal unsupported behavior, bypass verification or introduce arbitrary architectural ceilings. Do not treat planned functionality as implemented.

## 11. Acceptance and maintenance

Review each requirement against approved component designs and map it to inspection, tests or proof. Record unresolved decisions before implementation. Update through the governance amendment process when contracts change.

---

## 12. Authority register and admission

This supplement governs contributions to ZUIR, not the definition of new language semantics. Before editing, resolve owner authorization, root and nested instructions, approved architectural decisions and the current representation specification. Record the commit, exact paths, relevant declarations and unresolved conflicts. A module comment is evidence of intended ownership, not evidence that the implementation compiles.

| Authority | Contract | Contribution obligation |
|---|---|---|
| `grammar/specification/semantic-model.md` | Source meaning | Preserve observable semantics and declared requirements |
| `src/frontend/semantic/` | Validated semantic facts | Require completed valid analysis before ordinary lowering |
| `src/zuir/ZUIR-SPEC.md` | Universal representation | Resolve representation and verification requirements before implementation |
| `src/zuir/mod.rs` | Composition and exports | Do not place algorithms in the facade |
| `src/quantum/ir/` and other canonical domain owners | Specialized representations | Map through approved adapters; do not duplicate domain types |

If an authority cannot be retrieved, record the failure and defer approval of affected contracts. Do not fill missing normative details by inference. Source-language changes require language governance; representation changes require the relevant representation and compatibility governance.

## 13. File ownership and implementation contract

The following names describe declared subsystem boundaries in the inspected composition root; they do not assert that every child file exists or works. Resolve actual paths and nested instructions before assigning a file.

| Namespace | Owns | Must not own |
|---|---|---|
| `ir` | Program, module, function, region, block, operation structure | Backend execution |
| `values` | Value representation | Physical register allocation |
| `dialect` | Schemas, interfaces, registry | Vendor discovery |
| `dialects` | Standard dialect contracts | Competing canonical domain IR |
| `builder` | Checked construction | Bypassing verification |
| `verify` | Structural and semantic verification | Silent repair of invalid meaning |
| `analysis` | Derived facts | Unannounced mutation |
| `pass` | Pass lifecycle and invalidation | Unowned transformations |
| `transform` | Legal transformations | Target selection by default |
| `lowering` | Validated representation conversion | Silent semantic loss |
| `serialization` | Versioned encoding and decoding | Native memory dumps |
| `fingerprint` | Versioned content identity | Process-local hash identity |
| `incremental` | Dependencies and invalidation | Stale fact publication |
| `interchange` | Explicit format boundaries | Competing source semantics |
| `api` | Supported client entry points | Duplicated algorithms |

Every proposed file contract MUST identify exact path, owner, purpose, non-responsibilities, imports, permitted and forbidden dependencies, actual public signatures, private invariants, input/output states, errors, resource accounting, cancellation, concurrency, security, serialization, compatibility, integration and objective tests. Where signatures are not frozen, mark them unresolved rather than inventing them in the handbook. A facade change must enumerate affected public paths and consumers.

## 14. Identity, types and structural integrity

Use canonical owner-defined identifiers. Distinguish identity from index, cardinality, physical address, source span and content digest. State identity scope, allocation ownership, collision policy, exhaustion behavior and persistence rules. Merging independently constructed fragments requires checked identity reconciliation and reference remapping. Never assume independent allocators produce globally unique values.

Type contracts must distinguish source-level type expressions, validated universal types, specialized domain types and target layouts. A conversion must state representability, precision, units, ownership, lifetime and effect implications. Unknown or unresolved types cannot be silently replaced with a convenient concrete type. Numeric widths that are semantic properties are legitimate; host pointer width is not a universal semantic default.

For each operation specify operand/result arity and types, attributes, region and successor contracts, effects, required capabilities, resource relationships and extension schema. Builders must either establish local invariants or explicitly return an unpublished construction state. Verification must reject dangling references, duplicate identities within scope, invalid parent-child relationships and malformed terminators where the representation requires them. A successful local constructor does not certify an entire program.

## 15. Control flow, SSA and symbol contracts

Document which regions use SSA and which use another approved model. For SSA regions, check definition uniqueness, use-def consistency, dominance under the region's control-flow rules, block argument and successor correspondence, and type compatibility at joins. Do not impose SSA on an unrelated representation without an approved conversion contract.

Symbol lookup must respect visibility, scope, linkage and declared external references. Distinguish unresolved external dependencies allowed by a particular artifact contract from malformed references. A verifier must not accept a missing symbol merely because later linking might repair it. Control-flow analysis must account for exceptional, asynchronous or domain-specific edges where required by the applicable schema. Unreachable blocks are not exempt from structural verification.

## 16. Dialects, effects and resource semantics

Dialect registration must define namespace, version, operation schemas, supported interfaces, dependency requirements and compatibility policy. Detect conflicting registrations before use. Registry snapshots used by a compilation must be explicit and reproducible. Unknown operations may be retained as opaque data only when the applicable representation contract permits it; opaque retention is not authorization to execute or transform unknown semantics.

Separate effects, capabilities, requirements, constraints, preferences and hints. An optimization hint cannot authorize changing observable behavior. Preserve ordering constraints, measurement semantics, ownership transfers, external effects and resource obligations. Logical resource identity must not become a physical allocation decision in universal IR. Symbolic quantities remain symbolic until the responsible stage can legally resolve them. No closed vendor or device catalogue may determine the universal language's expressiveness.

## 17. Verification and publication lifecycle

Each producer must state whether its output is under construction, structurally checked, semantically verified, incomplete or rejected using the actual owner-defined state contract. These descriptions are not proposed Rust enum variants. The publication gate must bind verification evidence to the exact representation revision, configuration, schema and extension snapshot. Mutation invalidates affected evidence. A stale verification record must not authorize lowering or execution.

Verification shall check structural integrity, types, symbol references, control-flow constraints, ownership, effects, capabilities, resource semantics and dialect obligations applicable to the artifact. Report unsupported verification explicitly. A verifier that cannot finish because of cancellation, budget exhaustion or unavailable extension knowledge must not report success. Diagnostics must distinguish malformed input, unsupported semantics, policy denial, resource exhaustion and internal failures. Do not hide failure behind an empty diagnostic list.

## 18. Analysis, passes and transformations

A pass contract must specify required input invariants, analyses consumed, mutation scope, preserved and invalidated facts, output invariants, semantic justification, resource budget and failure behavior. Derived facts must be tied to the input revision and relevant configuration. Cache reuse requires matching dependencies, not merely matching a program name.

Transformations must preserve observable behavior under their documented preconditions, including effects and domain-specific mathematical obligations. Approximation is allowed only under an explicit semantic permission and documented error contract. Reordering operations requires evidence that dependencies and effects permit it. Removing an operation requires proof that its observable consequences are preserved or absent. Failure or cancellation must leave the previously published artifact intact or mark the working representation unusable until repaired and verified. Never publish a partially transformed artifact as verified.

## 19. Lowering and interchange

Each adapter must document source and destination versions, supported operations, type and identity mappings, effect and resource preservation, provenance mapping, unsupported cases and verification responsibilities. Lowering from the semantic model requires valid completed semantic input; lowering from ZUIR requires the applicable verification gate. Domain IR owners remain authoritative for their specialized invariants. Quantum lowering must preserve measurement, logical resource identity and applicable quantum semantics without inventing physical mappings or a competing quantum IR.

A target may lack a required capability. Return an explicit unsupported or infeasible outcome unless an approved alternative preserves the required meaning. Do not silently substitute simulation, approximation, a different provider or a weaker contract. Importers must validate untrusted input before publication. Exporters must reject unrepresentable required semantics rather than dropping them. Round trips must preserve the properties promised by the format contract; byte equality is required only for a defined canonical encoding.

## 20. Persistence, compatibility and operational safety

Version language, API, representation schema, dialect and encoding independently where their owners require it. Document canonical ordering, integer encoding, unknown-field policy and migration behavior. Fingerprints must identify their algorithm and canonicalization version; they must not depend on memory addresses, unordered iteration or process-randomized hashes. Distinguish content equivalence from semantic equivalence. Migration must preserve required semantics or reject explicitly, and must reverify migrated output.

Use Safe Rust. Untrusted serialized lengths, nesting, graph edges, extension payloads and decompression must be admitted under explicit operational budgets with checked arithmetic. No arbitrary language-wide limits on nodes, operations, qubits, tensor dimensions or target capacity may be introduced. An absent policy budget is not infinite physical capacity. Prefer streaming, sparse representations, iterative traversal and bounded working sets when justified by the workload. Account for retained analysis and cache memory as well as primary IR storage. Cancellation must be observed at documented safe boundaries. Concurrent analysis requires immutable snapshots or explicit synchronization and deterministic publication; concurrent transformations must not race to publish incompatible revisions. No implicit network access, telemetry or hardware discovery belongs in foundational representation operations.

## 21. Independent-first integration and evidence

Derive the actual dependency graph before implementation. Prefer independent identity, error, configuration and primitive contracts before types, values, structural entities, dialect schemas, builders, verification, analysis, transformations, lowering, persistence adapters and public composition. This is a suggested dependency order, not authorization to create missing modules. Resolve cycles through approved ownership decisions rather than adding facade imports or duplicate types. Freeze a file only after its dependencies, consumers, invariants and acceptance evidence are complete. Record any necessary reopening of an earlier contract.

At pinned commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, inspected portions of `src/zuir/mod.rs` declare `ZuirApi`, `ZuirConfig`, `ZuirError`, `ZuirErrorCode`, `ZuirErrorKind` and `ZuirResult` as selective exports. Their definitions and signatures have not been independently inspected in this revision. The root explicitly records that `dialects/mod.rs` requires repair before compilation; reproduce and resolve this through an authorized implementation assignment, not a documentation edit. Retrieval of `src/zuir/ZUIR-SPEC.md` failed due to the repository manager text-size limit. Root AGENTS retrieval did not yield the requested section excerpt in this revision; prior inspection is not a substitute for fresh full instruction resolution. No compilation or tests were run. These limitations block final specification approval.

## 22. Verification matrix and acceptance

The following are required evidence scenarios, not claims of executed tests. Map each to an actual test or proof and record the command, revision, configuration, expected result and observed outcome.

| ID | Scenario | Required result |
|---|---|---|
| Z01 | Duplicate scoped identity | Rejected before publication |
| Z02 | Identity allocation exhaustion | Structured failure, no wraparound |
| Z03 | Fragment merge with collisions | Checked remapping or rejection |
| Z04 | Dangling operand | Verification failure |
| Z05 | Operand/result type mismatch | Verification failure |
| Z06 | SSA use without dominating definition | Rejected where SSA applies |
| Z07 | Successor argument mismatch | Verification failure |
| Z08 | Invalid symbol visibility | Structured diagnostic |
| Z09 | Conflicting dialect registration | Rejected deterministically |
| Z10 | Unknown required operation semantics | No verified execution publication |
| Z11 | Effectful operation elimination | Rejected absent preservation evidence |
| Z12 | Resource ownership violation | Verification failure |
| Z13 | Symbolic resource quantity | Preserved without hardware assumptions |
| Z14 | Incomplete semantic input | Lowering gate refuses publication |
| Z15 | Mutation after verification | Affected evidence invalidated |
| Z16 | Cancelled transformation | No partial verified publication |
| Z17 | Exhausted verification budget | Explicit incomplete/failure outcome |
| Z18 | Unsupported target capability | Explicit failure or authorized equivalent |
| Z19 | Quantum domain lowering | Canonical domain invariants preserved |
| Z20 | Malformed serialized length | Checked rejection before excessive allocation |
| Z21 | Canonical encoding repeated | Identical bytes under same encoding contract |
| Z22 | Schema migration | Required semantics preserved and reverified |
| Z23 | Incremental dependency change | Stale analysis invalidated |
| Z24 | Parallel equivalent analysis | Equivalent results and required deterministic ordering |
| Z25 | Import/export unsupported required property | Explicit rejection, no silent loss |
| Z26 | Public facade and dialect registration | Actual compilation and conformance evidence |

Acceptance requires resolved authorities, approved file contracts, complete dependency mapping, applicable tests and proofs, compatibility evidence, resource and security review, and honest reporting of remaining gaps. Reject contributions that bypass verification, invent unsupported interfaces, conceal incomplete analysis, duplicate canonical representations or claim universal execution regardless of capability. Documentation-only acceptance does not certify implementation readiness. Maintain this standard through the approved governance process and update affected consumer contracts when representation authority changes.
