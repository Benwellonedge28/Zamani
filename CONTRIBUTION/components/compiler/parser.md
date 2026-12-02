# Zamani — Parser

## 1. Document identification

| Property | Value |
|---|---|
| Document | Parser |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/components/compiler/parser.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/components/compiler/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define syntax construction without target-specific execution policy.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve root and nested AGENTS.md, owner authorization, approved decisions and component contracts before work. Report conflicts and unresolved interfaces. This document does not authorize source changes.

---

## 5. Inputs

Consume the canonical token stream and preserve source identity. Define grammar version and parser configuration.

---

## 6. Construction

Build syntax nodes using approved constructors; enforce precedence and structural relationships. Recovery nodes MUST be explicitly distinguishable.

---

## 7. Failure

Report expected and encountered tokens with spans. Ensure recovery advances or terminates; enforce configurable nesting and work budgets.

---

## 8. Verification

Test associativity, nested constructs, malformed input, recovery termination and parser-to-AST integration.

## 9. Integration and evidence

Record the pinned revision, applicable file contracts, producer and consumer interfaces, dependency order and verification outcomes. Preserve Safe Rust, POCO-REAF and configurable or negotiated resource budgets. Report unavailable evidence.

## 10. Prohibited practices

Do not invent repository interfaces, conceal unsupported behavior, bypass verification or introduce arbitrary architectural ceilings. Do not treat planned functionality as implemented.

## 11. Acceptance and maintenance

Review each requirement against approved component designs and map it to inspection, tests or proof. Record unresolved decisions before implementation. Update through the governance amendment process when contracts change.

---

## 12. Repository-specific authority and admission

The following register records inspected architectural evidence at commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. It is not a declaration of executable conformance. Reconcile against the current authorized revision before implementing any file.

| Authority | Responsibility | Forbidden duplication |
|---|---|---|
| `grammar/antlr/ZamaniParser.g4` | Public grammar composition and universal dispatch | Native semantic analyzer or hardware policy |
| `src/frontend/parser/mod.rs` | Parser composition and public boundary | Recognition algorithms or AST definitions |
| `src/frontend/parser/api.rs` | Service trait and entry-point facades | Grammar rules and mutable invocation state |
| `src/frontend/ast/node/mod.rs` | Canonical AST aggregation | Parser-specific competing AST |
| `crate::frontend::lexer` | Canonical tokens and spans | Parser-local lexical vocabulary |

The inspected API imports `crate::frontend::lexer::token::Token`, `ParserConfig` and `ParseResult`. Its `parse_tokens` facade accepts `&[Token<'_>]` and delegates to the supplied service; it does not re-tokenize. Associated AST types on `ParserService` are integration parameters, not permission to introduce a competing production AST. Expression, type and item entry points delegate through the same service boundary. The API explicitly defers production integration until dependent interfaces are frozen.

The module documentation assigns configuration, context, session, engine, token cursor, checkpoint and source conversion to separate owners. These assignments MUST be reconciled with the actual child files before implementation. A module declaration or comment does not establish a working implementation.

## 13. Mandatory parser file contract

Before implementation, record the exact path, owning subsystem, applicable instructions, approved grammar rule identifiers, dependencies, exported signatures, input lifetimes, output ownership, invariants, errors, resource accounting, cancellation, security, compatibility, integration and tests. Specify each of the following with evidence or mark it unresolved:

| Contract | Required decision |
|---|---|
| Recognition | Entry rule, accepted token kinds, lookahead and termination condition |
| Composition | Owning production and permitted child productions |
| Cursor | Consumption, lookahead, EOF and checkpoint behavior |
| AST | Canonical constructor, node identity, span and source provenance |
| Recovery | Synchronization set, synthetic token policy, progress measure |
| Failure | Typed diagnostic, completion state and publication eligibility |
| Resources | Accounting units, configured budget source, exhaustion behavior |
| Extensions | Registration authority, version, conflict and unsupported behavior |
| Verification | Positive, negative, boundary and differential tests |

No unresolved interface may be filled with an invented signature. A proposed contract requires approval before it becomes implementation authority. A contributor MUST identify which child files are actually present and inspect their contracts before declaring implementation readiness.

## 14. Token admission and cursor invariants

The source entry point MUST use the canonical lexer. The token entry point MUST consume the provided canonical tokens without reconstructing source by joining spellings. Validate token ordering, source identity, span validity, channel policy and EOF according to the owning token contract. Do not assume that byte offsets are character indices. Do not accept a token stream assembled from incompatible lexical editions without a validated conversion.

Lookahead MUST NOT consume input. A successful consuming operation advances exactly according to its documented rule. End-of-input behavior MUST be explicit and stable; malformed streams with trailing tokens after EOF MUST NOT be accepted as complete programs. A complete-program entry point MUST consume all required input. Fragment entry points MUST specify whether trailing tokens are rejected or returned as an explicit remainder. Do not infer that every entry point has the same completion policy.

A speculative checkpoint MUST capture all rollback-relevant state, including cursor position, temporary diagnostics, provisional AST construction and identity allocation where applicable. Rollback MUST NOT refund already expended work budgets in a manner that permits unlimited repeated speculation. Committed diagnostics MUST NOT disappear through unrelated rollback. No checkpoint may escape its source revision or session.

## 15. Recognition and ambiguity

The normative syntax specification determines legal productions, precedence and associativity. A parser implementation MUST NOT resolve a language-level ambiguity by silently choosing whichever branch happens to be registered first. Document the grammar-authorized disambiguation rule and demonstrate it with distinguishing AST assertions. Where authority is unresolved, report the conflict instead of adding undocumented syntax.

Operator binding, prefix/postfix interaction, grouping, generic arguments, nested delimiters and declaration/expression boundaries require explicit conformance cases. Tests MUST inspect tree structure, not merely parse success. Any intentional difference between native parsing and generated ANTLR recognition requires an approved explanation and a regression test. Grammar actions MUST NOT perform semantic evaluation or external effects.

A registered domain extension MUST declare its namespace, supported syntax version, entry points, token requirements, precedence interactions, AST mapping and failure behavior. Extensions MUST NOT override common syntax or introduce an independent universal parser without approved language change. Unknown syntax must be diagnosed; opaque preservation is allowed only where an approved syntax contract defines it.

## 16. AST construction and publication

Use the canonical AST constructors and identity authority. Preserve source-level intent, grouping where required, literal spelling where required, annotations, effects, capabilities and symbolic resource expressions. The parser MUST NOT resolve physical qubits, allocate hardware, select providers, perform type inference or lower directly to backend IR.

Node spans MUST refer to the correct source revision and follow the owning span convention. Synthetic or recovered nodes MUST carry distinguishable provenance through an approved representation. Do not fabricate a source span for missing input. Node identity allocation MUST be deterministic under the declared invocation policy; avoid global counters and address-derived identifiers. Do not reuse an identity for a different live semantic object.

A complete syntax result is not proof of structural or semantic validity. Recovered, incomplete, cancelled, unsupported and resource-limited outcomes MUST be distinguishable from complete results through the actual result contract. These are conceptual outcome categories, not invented Rust variants. Downstream admission MUST reject invalid or incomplete executable inputs. Tooling may inspect partial trees under explicit recovery contracts. Publication must be atomic at the declared boundary: a failed parse must not replace a previously verified artifact with an unmarked partial result.

## 17. Diagnostics and recovery

Diagnostics MUST identify the source, span, stable classification where supported, encountered token and useful expected alternatives. Expected-token sets MUST be bounded by explicit diagnostic policy and ordered deterministically. Avoid exposing unrelated source text, secrets or internal memory addresses. Preserve the primary error when recovery also fails.

Every recovery loop MUST either consume input, reduce a documented finite recovery measure, or terminate. Repeated insertion of synthetic tokens at the same position without progress is prohibited. Synchronization boundaries MUST be grammar-aware; recovery MUST NOT swallow unrelated declarations simply to report success. Recovery diagnostics and AST markers MUST remain consistent after rollback. A diagnostic cap MUST be reported as truncation of diagnostics, not successful parsing.

## 18. Resource, concurrency and security contracts

Parser budgets are operational controls, not language capacity. Account for source bytes, tokens visited, AST allocations, nesting, lookahead, speculation, diagnostics and recovery work where applicable. The owning configuration defines units and admission policy. Use checked arithmetic and fallible allocation where available; do not promise recovery from every allocator failure. Distinguish configured exhaustion from malformed syntax and unsupported capabilities. Never silently truncate input.

Choose recursive, iterative or hybrid recognition according to measured stack and work requirements. Deep valid nesting must not trigger an uncontrolled stack overflow. Streaming or incremental parsing requires an explicit state and invalidation contract; the inspected slice-based API alone does not prove streaming parser support. Incremental reuse MUST include source revision, grammar/edition, lexical configuration and extension identity. Validate equivalence with a clean parse.

Mutable state belongs to the invocation session. Shared services must obey their documented synchronization and lifetime contracts. Parallel parsing MUST preserve deterministic observable ordering where required. Cancellation must be observed at documented safe points and must not publish a complete result after an incomplete invocation. Do not invent a cancellation API where the owning contract is unresolved.

Treat source and token input as untrusted. No parsing operation may implicitly execute macros, access the network, read unrelated files, discover hardware or disclose source. Any separately authorized preprocessing stage must retain provenance and effect boundaries. First-party parser code MUST remain Safe Rust under the crate policy.

## 19. Independent-file-first sequencing and integration

Construct the actual dependency graph before writing. Start with independently defined error classifications, configuration and limits, source contracts and cursor/checkpoint primitives as their verified dependencies permit. Then establish result and service contracts, context/session state, AST adaptation and individual grammar productions. Integrate orchestration and domain dispatch only after the relevant contracts are stable. Register facade exports and verification last where feasible. This is a dependency-driven procedure, not authorization to rename files or assume that every named module exists.

For each file, record producer and consumer signatures, allowed imports, ownership of borrowed source data, failure conversion, resource charging, test commands and expected observations. Freeze the file only after its independent tests and integration obligations are satisfied. Reopening an approved contract requires a recorded reason and compatibility review; never conceal a necessary correction to preserve a nominal one-pass workflow.

## 20. Verification matrix

The following scenarios are mandatory where applicable. Each test must identify its fixture, configuration, oracle and observed outcome. A test that was not run is not a pass.

| Scenario | Required oracle |
|---|---|
| Canonical token input | No re-tokenization; correct AST and spans |
| Complete source | All required input consumed |
| Trailing tokens | Rejected or explicit fragment remainder |
| Malformed EOF | Structured failure; no complete artifact |
| Precedence | Exact expected tree shape |
| Associativity | Exact expected nesting |
| Nested delimiters | Correct matching and source provenance |
| Unicode input | Valid source offsets and no invalid slicing |
| Speculative rollback | Cursor and provisional state restored |
| Repeated speculation | Work accounting cannot be bypassed |
| Recovery | Progress or termination; marked partial output |
| Diagnostic budget | Explicit truncation status |
| Resource exhaustion | Typed failure without silent truncation |
| Deep nesting | Controlled outcome without stack overflow |
| Cancellation | No false complete publication |
| Unknown extension | Approved rejection or preservation |
| Domain syntax | Common AST and no target coupling |
| Determinism | Equivalent results under identical declared inputs |
| Incremental edits | Equivalence to clean parse when supported |
| ANTLR/native comparison | Equivalent accepted syntax under matching edition |
| Malformed input fuzzing | No panic or uncontrolled resource use within test policy |
| Semantic rejection | Syntactically valid but invalid program rejected downstream |

## 21. Repository findings and acceptance

The inspected parser facade test references `dyn ParserService` without binding associated AST types; the API declares associated types. It also uses `PARSER_MODULE_SCHEMA_VERSION` in a `size_of` type argument even though that name is declared as a constant. These are apparent compile-time defects, not observed compiler diagnostics. The API test module explicitly leaves its mock implementation unfinished pending result constructors. A future authorized implementation task MUST verify these findings using the actual toolchain, correct them in the owning files without weakening tests, and exercise the real service contract. A documentation task MUST NOT modify those files.

Acceptance requires resolved grammar authority, actual file dependency inspection, approved contracts, complete token and AST mappings, recovery progress evidence, resource and security tests, compatibility review, and successful applicable compilation and conformance checks. A facade reachability test alone is insufficient. A grammar file existing alone is insufficient. Record command, commit, toolchain, configuration, exit status and any skipped or non-blocking check. Distinguish design-ready, implemented, verified and approved states. Reject fabricated evidence, duplicate AST models, hidden syntax changes, unsafe shortcuts and incomplete results presented as valid.

This revision is proposed contribution guidance. Child implementations, nested instructions, full transitive grammar imports and executable tests have not been comprehensively verified by this revision. Final approval belongs to repository governance.
