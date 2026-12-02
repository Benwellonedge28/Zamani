# Input validation

Status: Proposed normative contribution standard

Authority: Root `AGENTS.md` and approved repository specifications.

## 1. Purpose and ownership

Owner: Every untrusted-input boundary owner.

Validation establishes structural and semantic admissibility; it does not confer authorization.

## 2. Applicability and authority

Contributors MUST inspect applicable instructions, actual component interfaces and approved designs before applying this standard. Conflicts MUST be reported; this document does not authorize implementation or policy changes.

## 3. Boundary checks

Treat source, IR, manifests, archives, network messages, provider results and cached artifacts as untrusted. Validate lengths, encodings, versions, discriminants, references and semantic invariants before consumption.

## 4. Resource safety

Use checked arithmetic, fallible allocation where applicable, configurable expansion and nesting budgets, and cancellation. Reject traversal paths, ambiguous normalization and unsupported extensions. Never silently truncate security-relevant data.

## 5. Validated state

Distinguish parsed, validated and verified representations. Recovery for diagnostics MUST NOT promote malformed input into executable state. Preserve useful error location without leaking sensitive payloads.

## 6. Integration and resource contracts

Use canonical types and explicit trust boundaries. Specify failure behavior, cancellation, concurrency and resource accounting where applicable. Limits MUST derive from configuration, negotiated capabilities, security policy or justified representation constraints; absence of an explicit limit does not remove physical restrictions. First-party implementation MUST use Safe Rust unless an owner-approved exception applies.

## 7. Acceptance evidence

- Malformed, oversized and adversarial inputs return structured errors.
- Fuzz tests exercise parser and decoder boundaries.
- Invalid IR cannot reach execution.
- Record exact revision, applicable requirements, test results and unresolved risks. Do not claim verification without evidence.

## 8. Review and change control

Design independent contracts before dependent implementations. Reconcile changes with authoritative component specifications, compatibility requirements and the repository instruction hierarchy. Documentation-only assignments MUST NOT modify executable code, dependencies or workflows.

---

## 9. Repository-grounded enforcement model

Baseline inspected: `86953f4af2459c3a3ebc598397e77fa47938c9af`. This extension is proposed, not evidence of implementation completeness.

`AGENTS.md` section 48 requires validation and structured security failures. `src/frontend/parser/api.rs` requires canonical tokens, complete consumption for complete programs, explicit recovery status, deterministic behavior and structured budget failures. `src/stdlib/capability.rs` distinguishes Available, Unavailable, Conditional and Unknown; absent evidence is not proof of unavailability. `src/zur/security/policy.rs` requires deny-by-default enforcement, fulfilled obligations and mandatory audit confirmation. Validation MUST NOT replace those authorities.

| Owner | Validation responsibility | Forbidden substitution |
|---|---|---|
| Lexer | Encoding, token boundaries and lexical validity | Semantic authorization |
| ParserService | Grammar recognition and complete consumption | Type/effect checking |
| AST owner | Structural invariants and source references | Target feasibility |
| Semantic layer | Names, types, effects and obligations | Physical reservation |
| ZUIR verifier | Canonical IR invariants | Provider authorization |
| Domain owners | Domain-specific mathematical and operational constraints | Duplicate universal semantics |
| Backend/artifact owner | Format, relocation and compatibility | Trust inferred from format |
| Danga | Manifest, lock, package and archive admissibility | Signature inferred from digest |
| ZHAL/provider | Observation provenance and device constraints | Permission inferred from capability |
| ZUR security | Actual protected-operation enforcement | Trust inferred from well-formed input |

The owner of each receiving boundary MUST document the exact accepted representation, dependencies, revision, preconditions and postconditions. Table entries describe responsibilities, not new module declarations.

## 10. Validation lifecycle and evidence

The conceptual states are received, decoded, structurally admissible, semantically admissible and operation-verified. They are not a mandatory shared enum. A boundary MAY combine stages only if it proves all applicable postconditions. Authentication, authorization, integrity and resource reservation are independent evidence dimensions, not automatic transitions in this sequence.

1. Admit a request under trusted transport and resource policy before buffering attacker-controlled sizes.
2. Select a supported format and schema using trusted configuration and validated framing.
3. Decode into an inert representation without execution, imports, network retrieval or provider initialization.
4. Validate required fields, discriminants, lengths, identifiers and nested values.
5. Resolve references against a revision-bound authoritative context; check cross-field invariants.
6. Verify applicable integrity, provenance, freshness and compatibility before protected use.
7. Acquire explicit authorization and actual resources from their owners at the operation boundary.
8. Publish a validated object or structured failure; discard staging resources on failure unless explicitly retained for recovery.

Evidence MUST identify the subject, input revision or digest, schema, validation ruleset, relevant context revision and outcome. A mutation invalidates affected evidence. An old validation result cannot authorize a new input with the same display name. Evidence from a remote party MUST be independently authenticated and checked against local policy. A caller-provided `validated=true` flag never establishes validity.

## 11. Representation and schema rules

A field contract MUST state type, encoding, requiredness, nullability, cardinality, unit, exact range where mathematically necessary, extension behavior and relationship to other fields. Reject ambiguous duplicate keys in security-sensitive structures; do not silently choose the first or last field. Reject missing mandatory fields and unknown mandatory variants. Optional unknown fields may be retained only when the schema allows inert round-trip preservation and their absence cannot change security interpretation.

Validate UTF-8 where required; do not repair malformed identifiers using replacement characters. Unicode normalization MUST follow the owning language or protocol specification; do not normalize source literals, paths, signatures or identifiers indiscriminately. Preserve original bytes when required for signatures and source mapping. Decode escaping according to the specified layer exactly once; no downstream reinterpretation of already validated fields without revalidation. Reject invalid offsets and integer narrowing before indexing. Distinguish absent, empty, zero and null where the schema does.

For numeric fields, validate the actual representation and mathematical domain. Nonfinite floats MUST be rejected where finite numbers are required, not globally banned from legitimate numeric semantics. Validate denominators, dimensions, units, ranges, ordering and cross-field consistency. Checked multiplication precedes tensor allocation and checked addition precedes offset computation. Platform conversions MUST return explicit errors when unrepresentable; do not clamp or wrap security-critical quantities.

## 12. Resource admission and bounded decoding

Operational limits MUST derive from effective policy, actual resource availability, negotiated protocol boundaries or justified representation limits. An untrusted input cannot raise its own budget. Document units and whether accounting is cumulative, concurrent or per request. Charge encoded bytes, decoded bytes, object overhead, graph edges, nesting, expansion steps and work as applicable. Charge before expensive allocation or work; release reservations exactly once. A declared length is not a reservation. A compressed input length cannot stand in for expanded size.

Use incremental readers and checked counters; validate frame lengths before allocation. For deep data, use iterative traversal or a justified stack-safe strategy. Shared graphs require visited-state tracking and explicit cycle rules. Avoid repeated full scans of attacker-controlled graphs; state complexity in terms of vertices, edges and payload size. Regex or parser backtracking MUST have a justified work bound or cancellation strategy. Streaming validation MUST retain cross-chunk state and reject incomplete final records. A valid prefix is not a valid complete object.

Cancellation must be checked during expensive validation, not just at entry. Distinguish cancelled, exhausted, malformed and unsupported outcomes. A deadline requires an injected clock or scheduler authority. No hidden network fetch, global timer or unlimited background task may be triggered by validating a value. Operating-system allocation failure behavior must be documented honestly; fallible APIs do not prove every allocation is recoverable.

## 13. Source, AST, IR and compiler boundaries

Source import must preserve the source identity and exact revision. Lexical and parser diagnostics must not be used as an executable fallback. Parser recovery may produce partial syntax for editor use, but complete compilation requires the canonical completion and validity checks. `ParserService::parse_tokens` consumers must not retokenize canonical tokens; validate provenance and span compatibility through the owning interfaces. Full program parsing must account for trailing input. Macro expansion and include resolution must use explicit authorized services and account for recursion, expansion and dependency cycles.

AST constructors and deserializers must enforce node identity, source span and child invariants. Semantic validity cannot be inferred from AST construction. IR importers and transformations must re-establish canonical verifier guarantees, including reference resolution, def-use and region constraints where applicable. Unknown operations cannot be assumed pure or executable. Verify again after any transformation that invalidates the relevant evidence. Backend execution must not consume recovered or unverified intermediate states. Preserve canonical diagnostics and do not invent substitute grammar rules in tooling.

## 14. Domain-specific admission

| Domain | Required checks at owning boundary |
|---|---|
| Classical | Index ranges, layout arithmetic, reference lifetimes, numeric preconditions and synchronization contracts |
| Quantum | Qubit references, operation arity, parameter units, measurement destinations and model-specific channel invariants; no universal qubit maximum |
| HDL | Width and shape consistency, clock/reset constraints, elaboration dependencies and target-specific electrical safety evidence |
| AI/tensor | Shape products, datatype/layout compatibility, model format and operator support; no implicit execution of model-provided scripts |
| Distributed | Message version, binding to authenticated peer/session, replay policy, resource scope and revision |
| Hybrid | Cross-domain value conversion, synchronization and ownership boundaries |
| Future extensions | Namespaced schema, explicit semantics, validated adapters and unsupported mandatory feature handling |

A structurally valid quantum circuit is not necessarily routable or permitted; a valid HDL description is not proof of safe physical deployment. Numerical tolerances must originate in approved algorithms or configuration and carry units and justification. AI-generated source, plans and tool requests have the same validation and authorization requirements as other untrusted inputs. A model's confidence is not evidence of correctness.

## 15. Files, packages, artifacts and caches

Treat filenames, media types, manifest metadata, archive members and cached objects as untrusted. Resolve paths relative to an authorized root with platform-aware containment checks. Reject absolute or escaping paths where relative paths are required; account for symlinks, hard links, case collisions and platform-specific reserved names. Revalidate at use or employ a stable authorized handle to avoid check/use races. Do not extract a package directly into a live trusted installation. Stage under controlled ownership, verify content and manifest consistency, then commit through the transaction authority. Partial extraction must not be reported as installed.

Manifest parsing must not execute lifecycle scripts. Lockfile references must resolve to the exact intended source and artifact identities. Verify actual bytes, not merely a digest string. Signature verification, signer trust, revocation and compatibility remain distinct. Cached validation evidence must bind content and ruleset; corruption or changed policy requires revalidation or quarantine. Artifact verification must include structural and target-specific requirements before loading, linking or execution. Never fetch missing schemas, plugins or dependencies silently as part of a parser call.

## 16. Network, providers and configuration

Network decoding must validate framing and message semantics before dispatch. Enforce session identity, audience, replay policy and request correlation through existing security authorities. Do not trust remote role, tenant, ownership or capability attributes merely because they deserialize. A response must match the request identity, authority, expected schema and relevant revision. Stale observations may be retained as historical records, not treated as fresh evidence. Unknown capability availability cannot establish readiness.

Provider results require independent consistency checks against requested operations and negotiated constraints. Missing data is not zero, success or permission. Configuration validation must distinguish defaults, explicit overrides and mandatory policy; reject unknown security-critical configuration and unauthorized relaxations. Policies and credentials are not ordinary caller-controlled fields. Validation of a URL does not authorize contacting it; validate allowed schemes, destinations and redirects and enforce network policy at each actual connection. Never interpolate untrusted strings into command interpreters or executable queries; use typed argument or parameter APIs and context-specific output encoding.

## 17. Implementation and integration contracts

Each applicable component MUST record its independent implementation units in dependency order: existing identities and errors; field and schema contracts; effective validation context and limits; pure validators; bounded decoders; reference and semantic adapters; integration gates; tests. Reuse existing files when they own the responsibility. This is a responsibility ordering, not a universal new directory tree. Foundational validators must not import the execution services they protect. Composition roots expose interfaces without performing validation side effects on import.

A public constructor or builder must not bypass its type's invariants. Deserialization must use the same authoritative validation or an explicitly verified equivalent. Internal unchecked representations must remain private and cannot reach protected consumers before promotion. Avoid public mutation that invalidates evidence without changing its revision. Do not introduce unsafe code to optimize parsing. No panics, unchecked indexing or silent truncation on malformed external input. Error classification must use the canonical component error authority, preserve the causal stage, and avoid exposing raw secrets or unrestricted payloads.

Concurrent validation must operate on immutable snapshots or documented synchronization. Do not hold shared locks across untrusted provider calls. A previously validated mutable resource requires revalidation or a revision-fenced commit. Parallel results must have deterministic diagnostic ordering when required. Failure must not publish partially validated state; external effects already performed must be reconciled by their owner rather than falsely claimed rolled back.

## 18. Mandatory verification matrix

Each applicable case requires a positive control, an explicit failure oracle, and a check that forbidden downstream effects did not occur. Non-applicability requires a documented reason.

| ID | Scenario | Required outcome |
|---|---|---|
| IV-01 | Valid complete source | Canonical complete parse |
| IV-02 | Valid prefix with trailing invalid tokens | No complete success |
| IV-03 | Recovered AST | No execution admission |
| IV-04 | Invalid UTF-8 | Structured decoding failure |
| IV-05 | Invalid source offset | No out-of-bounds access |
| IV-06 | Duplicate mandatory key | Reject ambiguity |
| IV-07 | Missing required field | Reject |
| IV-08 | Unsupported mandatory version | Reject without fallback |
| IV-09 | Permitted inert extension | Preserve without execution |
| IV-10 | Unknown mandatory extension | No executable promotion |
| IV-11 | Integer length overflow | Reject before allocation |
| IV-12 | Shape multiplication overflow | Reject before allocation |
| IV-13 | Truncated frame | No complete record |
| IV-14 | Excess decoded bytes | Budget failure and cleanup |
| IV-15 | Deep nested input | Bounded work or explicit exhaustion |
| IV-16 | Invalid graph cycle | Reject under owning graph rules |
| IV-17 | Allowed cyclic representation | Terminating traversal |
| IV-18 | Cancellation during decoding | Cancelled, no publish |
| IV-19 | Admission budget exhaustion | No hidden retry |
| IV-20 | Path escaping authorized root | Reject before write |
| IV-21 | Symlink changes after check | Prevent unauthorized access |
| IV-22 | Archive name collision | No ambiguous installation |
| IV-23 | Corrupted cached artifact | Reject or quarantine |
| IV-24 | Correct digest but untrusted signer | No trust promotion |
| IV-25 | Unresolved IR reference | Verifier failure |
| IV-26 | Changed IR after verification | Re-establish evidence |
| IV-27 | Invalid quantum operand | Domain validation failure |
| IV-28 | Inconsistent tensor shape | Domain validation failure |
| IV-29 | Incorrect provider response identity | Reject mismatch |
| IV-30 | Stale capability observation | No fresh availability assertion |
| IV-31 | Forged authorization attribute | No permit |
| IV-32 | Valid request with denied policy | No protected effect |
| IV-33 | Secret in malformed payload | Redacted diagnostic |
| IV-34 | Concurrent revision change | Reject stale evidence or restart |
| IV-35 | AI-generated unreviewed tool command | No implicit execution |
| IV-36 | Valid input at representational boundary | Accept if policy and state permit |
| IV-37 | Untrusted configuration budget override | No policy relaxation |
| IV-38 | Network redirect outside allowed scope | No unauthorized connection |
| IV-39 | Repeated identical input and context | Equivalent deterministic findings |
| IV-40 | Fuzzed decoder input | No unexpected panic or unauthorized effect |

Fuzzing must record corpus revision, configuration, seed where applicable and reproducible failures. Property tests must exercise round-trip invariants and reject mutations that invalidate verified structure. Benchmark validation work and peak resource use against representative adversarial and legitimate inputs. No fixed universal size requirement is inferred from fixtures.

## 19. Readiness and review dossier

For every boundary provide its owner and caller, accepted schema and revision, data provenance, trust classification, field rules, cross-field invariants, validation stages, resource units, cancellation behavior, failure taxonomy, side-effect gates, concurrency model and test evidence. Record exact repository revision and dependency versions. Demonstrate that all consumers require the applicable evidence, including alternate constructors, importers, caches, recovery and remote adapters. Reviewer must check for bypasses and stale proof reuse. An unresolved mandatory invariant blocks production readiness for the affected operation. Documentation approval does not certify executable behavior.

Open decisions: portable evidence schema and storage location, per-format unknown-field policy, canonical limits adapters, validation revision propagation, and compatibility mapping of existing security interfaces require owner review. Repository inspection covered relevant excerpts, not all implementations; the historical `src/runtime/` reference in capability documentation needs reconciliation with ZUR. No runtime tests were executed for this documentation revision.

## 20. Informative reference and final declaration

OWASP Input Validation Cheat Sheet: https://cheatsheetseries.owasp.org/cheatsheets/Input_Validation_Cheat_Sheet.html . Its distinction between structural and contextual acceptance and independent security controls informs this proposal; it does not replace Zamani's canonical specifications or establish compliance.

All future domains MUST preserve these boundary guarantees without requiring modifications to unrelated core validators. POCO-REAF does not imply accepting unknown semantics, unlimited resources or bypassing security checks. The document remains proposed until architectural review and approval.

End of `CONTRIBUTION/security/input_validation.md`.
