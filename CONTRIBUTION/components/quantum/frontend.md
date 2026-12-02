# Quantum frontend

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. It does not authorize new implementation, relocation or public API changes. Contributors MUST inspect actual source, manifests, module declarations, tests and approved interfaces before selecting implementation paths.

## 2. Responsibility

Translate external quantum formats into canonical quantum semantics. The owning component MUST publish its boundary and MUST NOT duplicate responsibilities assigned to other components.

## 3. Interface contract

- Inputs: Source bytes, format version, import policy and source provenance.
- Outputs: Validated canonical IR or structured diagnostics.
- Preconditions, ownership, units, representation versions and capability requirements MUST be explicit.
- Invalid, unsupported, cancelled and resource-limited operations MUST remain distinguishable from successful results.
- Exact Rust signatures and imports MUST be resolved from approved file-level contracts, not invented by this handbook.

## 4. Engineering requirements

Separate lexical, syntactic, semantic and lowering stages. Preserve source spans and extension information. Export only representable constructs; report semantic loss explicitly.

First-party implementation MUST use Safe Rust unless an audited owner-approved exception applies. Canonical identities MUST be reused. Dependencies MUST follow the approved graph; adapters MUST isolate provider-specific representations.

## 5. Resources and execution

Resource-intensive operations MUST declare configurable or negotiated budgets, checked size calculations, cancellation boundaries and partial-result semantics. Arbitrary architectural ceilings are forbidden. Mathematical, protocol and representation bounds require justification. Parallel execution MUST define ordering and reproducibility guarantees; nondeterminism MUST be disclosed.

## 6. Integration and compatibility

The file-level specification MUST identify producers, consumers, exact paths, allowed imports, forbidden dependencies, failure propagation and version compatibility. Changes to shared contracts require review of all affected consumers. Unknown extensions MUST be preserved safely or explicitly rejected. Serialized artifacts MUST carry sufficient version and provenance information for their intended use.

## 7. Verification and acceptance

Round-trip supported constructs; reject malformed input, unsupported extensions and ambiguous units. Never perform physical routing or provider execution.

Acceptance requires evidence tied to the reviewed commit, including relevant positive, negative, boundary and integration tests. Mathematical assumptions and numerical tolerances MUST be justified. A proposed test is not evidence of a passing test. Unsupported functionality MUST be reported explicitly.

## 8. Implementation sequence and review

Establish identities, errors, types, configuration and traits before dependent algorithms and adapters, subject to the actual dependency graph. Review each file contract before implementation. Record unresolved decisions and block affected implementation until resolved. Documentation-only assignments MUST NOT change executable code, manifests or workflows.

## 9. Repository authority and integration register

This standard supplements, rather than replaces, root AGENTS.md sections 24, 30 and 31 and the applicable nested instructions. The inspected baseline is commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. The following register records responsibilities documented by the frontend and OpenQASM facades; it is not evidence that every child compiles or implements its advertised features.

| Owner path relative to `src/quantum/frontend/` | Required boundary |
|---|---|
| `core/source.rs` | Source identity, text and source mapping |
| `core/limits.rs` | Invocation resource admission |
| `core/errors.rs` | Structured frontend failures |
| `core/diagnostics.rs` | Source-associated diagnostic records |
| `format.rs` | Format identity, versions and capabilities |
| `importer.rs` | Generic import contract |
| `exporter.rs` | Generic export contract |
| `lowering.rs` | Controlled translation into canonical IR |
| `formats/openqasm/ast.rs` | Format-local syntax representation |
| `formats/openqasm/lexer.rs` | OpenQASM lexical analysis |
| `formats/openqasm/parser.rs` | OpenQASM syntactic analysis |
| `formats/openqasm/stdgates.rs` | Standard gate definitions |
| `formats/openqasm/validation.rs` | Format semantic checks |
| `formats/openqasm/importer.rs` | Validated import |
| `formats/openqasm/exporter.rs` | Representability checks and emission |
| `formats/openqasm/mod.rs` | Stable format facade |
| `mod.rs` | Generic composition and deliberate exports |

Before implementation, inspect the exact declarations and all affected consumers. The attempted reads of `core/mod.rs` and `formats/mod.rs` returned missing-file responses; inspect inline declarations before proposing either file. Do not manufacture aggregation files or move existing modules to satisfy a diagram. The facade describes circuit-oriented import/export; this MUST NOT restrict the universal quantum IR to circuits. Non-circuit models require an approved representation and adapter contract, or explicit unsupported-model diagnostics. Native Zamani syntax remains governed by the native grammar, AST and semantic authorities; do not create a second native parser inside an external-format adapter.

## 10. Mandatory file-level contract

Each proposed file MUST identify its exact path, owner, authority, status, public signatures, private invariants, allowed dependencies, forbidden dependencies, input and output representations, ownership and lifetimes, version and capability assumptions, validation order, failure codes, diagnostic spans, resource units, cancellation boundaries, concurrency guarantees, security effects, persistence requirements, integration consumers, tests and acceptance evidence. Mark non-applicable fields with a reason. A facade contract MUST enumerate actual declarations and deliberate re-exports; it MUST NOT claim implementation readiness from registration alone. A parser contract MUST identify its grammar and precedence authority. An importer contract MUST enumerate the mapping from each supported source construct to the canonical owner and identify the rejection path for every unsupported construct. An exporter contract MUST enumerate the inverse representability conditions. Exact signatures require review against the actual source and approved contracts; this handbook introduces no replacement API.

## 11. Format registration and capability negotiation

Format identity, version, media type, supported direction and feature support are distinct facts. Registration MUST validate descriptor consistency before publication and reject ambiguous identity/version conflicts. Format selection MUST be explicit or based on a documented deterministic detection policy that reports ambiguity. File extensions alone do not establish validity. A format adapter MUST be independently replaceable; no concrete adapter may depend on another concrete adapter or require changes to its private syntax tree. Shared helpers must have format-neutral contracts. The generic layer MUST NOT become a closed enumeration of all future formats.

The OpenQASM facade declares `OpenQasmImporter`, `OpenQasmExporter`, `ValidationConfig`, `OPENQASM_FORMAT_ID`, `OPENQASM_MEDIA_TYPE`, `OPENQASM_3_0`, `OPENQASM_3_1` and `STANDARD_LIBRARY_INCLUDE`. It documents 3.0 and 3.1 with 3.1 defaults. Treat these as declared contracts, not tested coverage. Select the requested version explicitly, validate the source declaration against it and reject unsupported versions rather than accepting every 3.x input. Capability records MUST distinguish implemented, unsupported, conditionally representable and unknown features. Do not infer QIR, Quil or any other adapter availability from architectural examples. Binary or structured formats may use a decoder instead of a text lexer; preserve the same validation and trust boundaries.

## 12. Source admission, lexical and syntactic correctness

Import MUST begin with a source identity, encoding contract, immutable input snapshot, selected format/version, resource policy and diagnostic context. Validate encoding and byte ranges before interpreting source. Spans MUST identify their source and coordinate units; byte offsets must not be mistaken for character offsets. Validate offset arithmetic and reject out-of-range spans. Preserve include provenance and expansion origin. A lexer MUST consume input or terminate with a structured failure; a parser MUST either advance, return or stop recovery under an explicit budget. Distinguish end-of-input from malformed tokens and incomplete input. Test precedence, associativity, delimiters, comments, literal ranges, escaping and Unicode according to the selected format specification. Do not silently normalize identifiers or numbers unless the format requires it. Recovery nodes are diagnostic data, not valid lowered operations. AST nodes remain format-local and MUST NOT be stored as canonical IR semantics. Parsing success establishes syntax only.

## 13. Semantic validation and controlled lowering

Resolve names, scopes, declarations, standard and custom gates, parameter types, arity, register sizes, indexing, aliasing, classical destinations and control dependencies using the selected format semantics. Validate recursive definitions and expansion cycles before expanding. Preserve symbolic expressions when the canonical representation supports them; otherwise report unsupported semantics rather than substituting a numeric constant. Gate definitions MUST be version-specific and traceable to their authority. Do not infer meaning solely from an operation spelling. Validate modifiers, inverse/control/power semantics, measurement/reset, classical feedback, timing, calibration declarations and external calls where applicable. Distinguish valid syntax, valid format semantics, representability in canonical IR and target feasibility. Only the first three are import responsibilities; target feasibility belongs downstream.

Lowering MUST use canonical `quantum::ir` types and canonical qubit identities, with a checked source-to-IR identity map. Preserve operand order, parameter units, bit ordering, control-flow relationships, measurement destinations, resource lifetimes, timing intent and required metadata. Never invent operands, measurements, reset operations or classical destinations. Do not map logical qubits to physical hardware, route, schedule, optimize or execute as an incidental import effect. Explicit physical references in an external format must be represented through approved canonical semantics or rejected; they are not permission to allocate devices. Verify the resulting IR using its owning verifier before publishing a successful import. Partial lowering may be retained for diagnostics only, clearly marked non-executable. A failed conversion MUST NOT overwrite an existing verified program.

## 14. Export and round-trip equivalence

Export MUST accept a verified canonical representation and explicit format/version/options. Establish representability before emitting a successful result. Check every operation, type, parameter, control-flow edge, resource requirement, extension and observable effect against the selected format. Unknown required semantics MUST cause a structured failure. Optional metadata may be omitted only where the contract explicitly permits it and the omission is recorded. Approximation or semantic loss requires a separately authorized transformation with a defined equivalence or error model; it MUST NOT be a default exporter behavior. Preserve angle units, precision, complex values and endianness according to the format; reject values outside representable ranges. Deterministic naming must avoid collisions with reserved words and existing symbols. Escape identifiers and strings using the target grammar. Output order MUST be stable for equivalent input and configuration wherever the public contract promises determinism.

Round-trip acceptance means semantic equivalence under the declared model, not necessarily byte-identical source text. Test import-export-import against independently established expected semantics; two mutually incorrect adapters are not a sufficient oracle. Where exact canonical serialization is promised, separately test byte stability. Stage output before publication, or document a streaming sink contract that invalidates incomplete output on failure. Never label a partial file as a successful export. Export is not execution authorization.

## 15. Trust, includes and external effects

All input, extension metadata, resolver responses and serialized representations are untrusted. Parsing `include`, `extern`, pragmas or calibration declarations MUST NOT grant filesystem, network, process or hardware access. The OpenQASM facade documents an explicitly supported standard-library include policy; verify the implementation before claiming arbitrary include support. Any additional resolver belongs to an explicitly authorized integration boundary. Its contract MUST define permitted roots or identities, traversal and symlink handling, content identity, cycle detection, cumulative resource accounting, cancellation and deterministic resolution. Reject unauthorized paths and remote requests; do not silently fetch missing dependencies. Never execute calibration code or external functions during validation. Diagnostics must redact credentials and sensitive paths according to policy. No mandatory telemetry or implicit provider authentication. Safe Rust is required; it does not remove the need for denial-of-service and dependency review.

## 16. Resource admission and scalability

Use the owning `FrontendLimits` contract rather than duplicate local ceilings. Account for source bytes, tokens, AST nodes, identifier bytes, nesting, expression depth, definition expansion, includes, logical resources, emitted operations, diagnostic storage and work units as applicable. Distinguish cumulative work from live memory; rolling back a failed parse cannot refund already consumed work. Check arithmetic before allocation, indexing, range expansion or conversion to platform-sized integers. Symbolic register sizes must not trigger eager allocation merely because a declaration is syntactically valid. Use streaming, sparse or incremental strategies where justified by the actual workload and approved interfaces. A configured qubit budget is an invocation policy, not a language limit. An absent budget does not promise infinite resources. Representation bounds and mathematical constraints require explicit documentation. Use fallible allocation where available; do not promise recovery from allocator abort. Cancellation MUST stop at documented safe boundaries and must not publish unverified IR or a partial successful export. Parallel work must preserve deterministic diagnostics and identity mapping where required; workers share cumulative budgets without double-spending. Resource denial, unsupported semantics, invalid input, cancellation and internal failures remain distinguishable.

## 17. Diagnostics, provenance and compatibility

Diagnostics MUST retain stable machine-readable classification, severity, source identity, primary span, related spans and causal context where applicable. Order diagnostics deterministically under the declared policy. A warning cannot conceal a semantic error. Diagnostic truncation MUST be reported and cannot turn incomplete validation into success. Preserve format identity/version, source digest where available, configuration and extension snapshot, importer/exporter version and mapping provenance in the owning records. Do not invent a parallel persistent identity scheme. Version source formats independently of frontend APIs and canonical IR schemas. Unknown required extensions fail closed; optional extensions may be retained only through an approved representation with safe semantics. Never reinterpret old artifacts under new semantics without explicit migration. Changes to public facade exports or supported feature sets require compatibility review, affected-consumer tests and documented migration.

## 18. Independent implementation order

Confirm the actual dependency graph and nested instructions first. Establish source identity and spans, limits, errors and diagnostics before format descriptors and generic import/export/lowering contracts. Within each adapter, establish syntax and standard operation definitions before dependent lexical/syntactic/semantic algorithms; order lexer and AST according to their actual dependencies. Implement validated lowering only after canonical IR interfaces are verified. Implement representability and export after the mapping contract is frozen. Integrate the facade after its dependencies exist, then run consumer and cross-format tests. Do not modify unrelated adapters when adding a format. If an existing canonical interface cannot represent a required construct, stop and request an approved design decision rather than inventing a local competing IR. No source edits are authorized by this documentation revision.

## 19. Mandatory verification register

Each applicable case MUST have a reproducible fixture, expected outcome, independent oracle where relevant, actual test path and execution evidence tied to the reviewed commit. The following are required scenarios, not claims of passing tests.

| ID | Scenario | Required outcome |
|---|---|---|
| QF01 | Supported version declaration | Correct version-specific interpretation |
| QF02 | Unknown version | Explicit unsupported-version failure |
| QF03 | Conflicting format registration | No registry mutation |
| QF04 | Ambiguous format detection | Explicit ambiguity |
| QF05 | Invalid encoding or span | Structured rejection without panic |
| QF06 | Malformed token or incomplete source | Correct diagnostic and termination |
| QF07 | Operator precedence and associativity | Independent expected syntax tree |
| QF08 | Duplicate or unresolved name | Semantic diagnostic |
| QF09 | Gate arity or parameter mismatch | No valid IR publication |
| QF10 | Recursive definition cycle | Explicit rejection or approved bounded semantics |
| QF11 | Standard gate version difference | Correct versioned semantics |
| QF12 | Measurement and reset | Preserved operands and destinations |
| QF13 | Classical feedback | Preserved dependencies and control flow |
| QF14 | Symbolic resource quantity | No invented value or eager expansion |
| QF15 | Unsupported required extension | Explicit rejection |
| QF16 | Unauthorized include or extern | No external effect |
| QF17 | Include cycle or traversal | Resolver policy enforced |
| QF18 | Calibration declaration | No execution during import |
| QF19 | Logical identity mapping | Stable traceable canonical identities |
| QF20 | Invalid lowered IR | Verification prevents publication |
| QF21 | Unsupported export model | Explicit representability failure |
| QF22 | Numeric precision or unit boundary | Correct conversion or rejection |
| QF23 | Import-export-import | Independently checked semantic equivalence |
| QF24 | Repeated deterministic export | Stable bytes under declared contract |
| QF25 | Resource denial and arithmetic overflow | Distinct failure; no partial success |
| QF26 | Cancellation during lowering or emission | No unverified published output |
| QF27 | Failed output sink | Partial output invalidated |
| QF28 | Parallel diagnostic production | Stable ordering and shared budget |
| QF29 | Adapter added or removed | Unrelated adapters remain independent |
| QF30 | Malformed input fuzzing | No panic, hang or unauthorized effects within policy |

## 20. Acceptance, rejection and maintenance

Freeze only after actual module declarations, public signatures, supported version matrix, semantic mapping table, resource policy, trust boundaries and downstream verification contracts are reconciled. Require applicable formatting, compilation, lint, unit, integration, property, fuzz and independent semantic reference tests under the repository's approved toolchain. Record commands, commit, configuration, outcomes and limitations; skipped checks are not passes. Reject silent semantic loss, invented gate semantics, duplicate identities, unbounded expansion, unauthorized I/O, target-specific coupling, invalid IR publication, fabricated conformance claims and arbitrary machine-size ceilings. A registered format or facade alone is not production readiness. Re-review this standard when the canonical IR, source format specifications, security policy or public interfaces change. Maintain a gap register for unsupported features and unresolved authority conflicts. Final approval belongs to the authorized repository governance process.
