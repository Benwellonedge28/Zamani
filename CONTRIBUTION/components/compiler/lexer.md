# Zamani — Lexer

## 1. Document identification

| Property | Value |
|---|---|
| Document | Lexer |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/components/compiler/lexer.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/components/compiler/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Specify reliable source-to-token conversion.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve root and nested AGENTS.md, owner authorization, approved decisions and component contracts before work. Report conflicts and unresolved interfaces. This document does not authorize source changes.

---

## 5. Input contract

Define encoding, source identity, offset units and invalid encoding handling. Preserve spans and trivia according to the approved token contract.

---

## 6. Tokenization

Specify maximal matching, keyword classification, literals, comments and end-of-input behavior. Every successful step MUST consume input or terminate.

---

## 7. Resources

Account for token storage and literal expansion; use checked offsets and configurable budgets. Cancellation MUST not produce a falsely complete token stream.

---

## 8. Verification

Test boundary spans, malformed literals, Unicode, empty input, recovery progress and deterministic token sequences.

## 9. Integration and evidence

Record the pinned revision, applicable file contracts, producer and consumer interfaces, dependency order and verification outcomes. Preserve Safe Rust, POCO-REAF and configurable or negotiated resource budgets. Report unavailable evidence.

## 10. Prohibited practices

Do not invent repository interfaces, conceal unsupported behavior, bypass verification or introduce arbitrary architectural ceilings. Do not treat planned functionality as implemented.

## 11. Acceptance and maintenance

Review each requirement against approved component designs and map it to inspection, tests or proof. Record unresolved decisions before implementation. Update through the governance amendment process when contracts change.

---

## 12. Repository-specific authority and ownership

The following register is grounded in the inspected snapshot `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. A declaration in a composition root establishes intended ownership, not proof that the child implementation compiles or conforms. Contributors MUST revalidate paths and applicable nested instructions against the revision being changed.

| Authority | Responsibility | Forbidden duplication |
|---|---|---|
| `grammar/specification/lexical.md` and `grammar/spec/lexical.md` | Normative lexical contracts referenced by the native lexer | Scanner-specific language rules |
| `grammar/antlr/ZamaniLexer.g4` | Public ANTLR lexer boundary, imports `lexer` | Independent token vocabulary |
| `grammar/lexer/lexer.g4` | Internal orchestration, imports `ZamaniTokens` | Leaf token definitions |
| `grammar/lexer/tokens.g4` | Composition of lexical families | Competing definitions of emitted tokens |
| `src/frontend/lexer/mod.rs` | Native Safe Rust composition and public exports | Scanning algorithms and semantic analysis |

The token composition imports ZamaniKeywords, ZamaniOperators, ZamaniPunctuation, ZamaniIdentifiers, ZamaniLiterals, ZamaniAnnotations, ZamaniComments, ZamaniWhitespace and ZamaniLexerErrors. Import resolution and the existence and correctness of all transitive leaf files MUST be verified before claiming ANTLR conformance. The token root references legacy `src/lexer.rs` and `src/parser.rs`; this is a migration reconciliation item, not permission to create or remove those paths. Native and generated implementations MUST share a language contract rather than share implementation internals by assumption.

## 13. Mandatory file-level lexical contracts

The following names are declared or documented in the inspected native composition root. Their individual implementations were not audited in this revision. Before implementation, each owning file MUST have a reviewed contract with exact imports, signatures, visibility, types, lifetimes, errors, invariants, resource accounting, cancellation, compatibility, test oracles and integration points. The table specifies responsibility and required evidence, not invented signatures.

| File | Required contract and evidence |
|---|---|
| `token_kind.rs` | Canonical token identity and category; exhaustive mapping to approved grammar vocabulary; stable identity rules independent of enum layout |
| `span.rs` | Source identity association, offset units, endpoint convention, checked range construction and slicing; boundary tests |
| `token.rs` | Kind, value and channel ownership; valid span and payload combinations; no duplicate token vocabulary |
| `token_metadata.rs` | Provenance, stability and lifecycle; explicit treatment of synthetic and recovered tokens |
| `cursor.rs` | UTF-8-safe traversal, lookahead, progress and end-of-input; checked position arithmetic |
| `config.rs` | Explicit lexical policy and budget configuration; distinguish absent, zero and finite limits |
| `limits.rs` | Checked accounting, admission and resource exhaustion; no semantic restrictions disguised as budgets |
| `diagnostics.rs` | Structured lexical diagnostics, severity, source attribution, stable ordering and redaction |
| `keyword_registry.rs` | Approved reserved/contextual spellings and conflict detection; no provider-specific reservation |
| `operator_registry.rs` | Approved operators, maximal matching and deterministic ties; no parser precedence decisions |
| `dialect.rs` | Explicit extension identity, compatibility and collision policy; no implicit activation |
| `identifier.rs` | Normative character classes and normalization policy; Unicode boundary evidence |
| `number.rs` | Lexical numeric forms, separators, radix and suffix recognition; preserve exact source meaning |
| `string.rs`, `character.rs` | Delimiters, escapes and termination; decoded payload policy and malformed input evidence |
| `comment.rs`, `whitespace.rs` | Trivia recognition, newline handling and channel policy; nested comments only if specified |
| `quantum.rs` | Source-level quantum literal recognition; no gate catalog, physical identity or execution |
| `annotation.rs` | Annotation marker recognition; no authorization or effect evaluation |
| `recovery.rs` | Deterministic synchronization, progress and bounded diagnostic recovery |
| `scanner.rs` | Coordination, dispatch, terminal state and structured failure propagation |
| `api.rs` | Streaming consumer contract, collection semantics and completion status |
| `mod.rs` | Explicit composition and stable reexports; no recognition logic |

The observed facade exports `Lexer`, `TokenSource`, `collect_tokens`, `LexerConfig`, `LexerConfigBuilder`, `LexerLimits`, `ResourceLimit`, `Cursor`, `CursorPosition`, `DiagnosticSeverity`, `LexicalDiagnostic`, `Token`, `TokenChannel`, `TokenCategory`, `TokenKind`, `Span`, `Scanner`, `ScannerError` and `ScannerErrorKind`. Contributors MUST inspect actual signatures before using them. No second facade or parallel canonical token type may be introduced to avoid integration work.

## 14. Source and Unicode admission

Source admission MUST declare encoding, source revision, ownership and lifetime. If the interface accepts Rust `str`, invalid UTF-8 is excluded by that type; byte-oriented adapters MUST validate before conversion and report invalid input according to their own contract. Lossy conversion MUST NOT silently alter program text. The scanner MUST distinguish byte offsets, Unicode scalar positions and display columns. Conversion to UTF-16 editor coordinates belongs to an explicit adapter, not an undocumented change to span units. Every source-backed span MUST be within its source revision and on valid boundaries when used to slice UTF-8. Synthetic spans MUST be distinguishable from source-backed spans.

Unicode identifier classes, normalization, case sensitivity, combining marks, escaped identifiers, line endings and byte-order marks MUST follow the approved lexical specification. A contributor MUST NOT select a Unicode version or normalization form merely because a library defaults to it. Confusable and bidirectional-control diagnostics MAY supplement the language policy but MUST NOT silently change identifier equality. Preserve raw spelling for diagnostics and provenance. Tests MUST include multibyte scalars, combining sequences, mixed newline forms, empty input and end-of-source boundaries. Unsupported encoding or policy MUST be reported, not interpreted as valid empty input.

## 15. Recognition and token identity

Recognition MUST implement the approved longest-match and tie-breaking rules. Keyword classification MUST occur at the correct identifier boundary: a reserved spelling embedded in a longer valid identifier MUST NOT be split unless the specification explicitly requires it. Operator matching MUST handle overlapping prefixes and incomplete operators without losing input. Parser precedence and associativity remain parser/specification responsibilities. Registry iteration order, locale, host platform and random seeds MUST NOT affect token selection.

Numeric recognition MUST distinguish malformed syntax from later semantic range or type errors. Preserve radix, separators, exponent, suffix and exact spelling where required by the token contract. Do not convert every numeric literal to a machine-sized integer or floating-point number simply to recognize it. A resource quantity or quantum register size is source meaning, not a scanner capacity limit. String and character recognition MUST specify delimiter and escape handling, raw versus decoded payload, unterminated input and diagnostic attribution. Expansion MUST be admitted before allocation where feasible; no silent truncation or replacement. Quantum-state literals MUST follow source syntax without checking physical qubits or vendor capabilities. Annotation recognition MUST NOT authorize actions.

Every emitted token MUST have one canonical identity and an approved channel. Trivia preservation or omission MUST be explicit, including its consequences for formatting and diagnostics. ANTLR-generated numeric token indices MUST NOT be assumed identical to Rust discriminants; any mapping MUST be explicit, versioned where persisted, complete and tested. Unknown required tokens MUST fail explicitly. Optional extension handling MUST preserve required information and never silently reinterpret a token as another kind.

## 16. Streaming, progress and recovery

The scanner contract MUST distinguish a token, normal end of input, recoverable lexical diagnostic, terminal failure, cancellation and resource exhaustion. Actual public result types MUST be inspected before selecting their representation. A successful nonterminal recognition step MUST advance the cursor or consume a previously admitted finite pending token; zero-width synthetic tokens require an explicit finite progress invariant. Repeated calls after terminal state MUST follow a documented stable policy. No error path may loop indefinitely on the same input position.

Streaming token production MUST NOT be confused with streaming source ingestion: a token iterator over an in-memory string does not prove support for arbitrarily chunked input. If chunked ingestion is supported, incomplete UTF-8 sequences, escape sequences, operators and delimiters at chunk boundaries MUST be retained until resolved or terminal input is declared. Chunked and contiguous input MUST yield equivalent observable tokens and diagnostics under equivalent policy. Incremental lexing MUST associate cached tokens with source revisions and invalidate affected lexical state; edits inside multiline constructs may invalidate subsequent tokens. Full relexing is a valid fallback if explicitly documented.

Recovery MUST preserve source attribution and guarantee progress. It MUST NOT fabricate valid tokens to conceal malformed input. A recovered token stream may serve editor diagnostics but MUST NOT be treated as verified executable input without downstream validation. Collection MUST report whether the stream completed successfully; partial collections must not masquerade as complete. Consumers MUST propagate terminal failure and cancellation rather than converting either into ordinary EOF.

## 17. Resource and security obligations

Account for source retention, lookahead, token count, decoded literal bytes, registry entries, pending tokens, diagnostic storage and recovery work where applicable. Budgets MUST be configurable through the owning policy and checked before growth or arithmetic overflow. Distinguish logical budget exhaustion, representational overflow and allocator failure; Safe Rust does not guarantee recoverability from every allocator abort. Do not promise unlimited memory when a budget is absent. No arbitrary universal ceiling on source size, identifiers, qubits, tensor rank or target resources may be introduced. Explicit language-defined lexical restrictions and finite representation bounds MUST be documented separately from invocation policy.

Prefer borrowed source slices or bounded owned payloads when compatible with lifetimes and consumer requirements. Avoid repeated copying of long literals, repeated rescanning of prefixes and uncontrolled diagnostic amplification. Document worst-case time and memory in terms of input bytes, registry size, nesting where supported and emitted tokens. Cancellation MUST be checked at documented safe points, including long token recognition when feasible, and must not publish a complete stream. Concurrent sessions MUST isolate mutable scanner state and use immutable or explicitly synchronized registry snapshots. No implicit filesystem, network, environment, hardware discovery or telemetry effects are permitted during lexical recognition. Diagnostics MUST avoid disclosing unrelated source or secrets; untrusted input must not trigger uncontrolled logging or terminal control sequences.

## 18. Integration and conformance protocol

The parser MUST consume the canonical native token contract or an explicitly reviewed compatibility adapter. Source identity, span units, channel behavior, terminal status and diagnostics MUST agree across the boundary. AST construction and semantic validation are downstream; the lexer MUST NOT resolve names, infer types, negotiate capabilities, allocate hardware or lower IR. Formatter and language-server consumers MUST use the same lexical authority and declare their trivia and recovery needs. External formats may have their own lexers within their owning translation boundary; they MUST NOT silently redefine native Zamani syntax.

For each vocabulary change, record the normative rule, owning grammar leaf, native recognizer, token identity, parser consumer, diagnostic behavior, compatibility impact and positive/negative fixtures. Run the approved ANTLR generation command with pinned generator and runtime versions, import paths and configuration. Record actual command and output digests. Do not assume ANTLR generation is available or that generated Rust satisfies the crate safety policy. Compare generated and native token streams using an explicit normalization of token identities, spans, channels and terminal errors; normalization MUST NOT hide semantic differences. Record unsupported features and discrepancies individually. Changes to reserved spellings, token splitting, normalization or channels require language compatibility review before release.

## 19. Independent-file-first execution order

First inspect the actual dependency graph and nested instructions. Resolve normative lexical rules and source contracts before changing implementation. Establish foundational identities, spans, configuration, errors and metadata before dependent token representations and cursor operations, subject to the actual graph. Implement registry and recognizer contracts independently where dependencies permit. Integrate recovery and scanner coordination only after their dependencies are verified. Complete streaming API and composition exports after their contracts are stable. Then validate parser, formatter and editor integration. This sequence is a dependency principle, not authorization to reorder or rewrite existing files. If a foundational contract is incomplete, report the blocker instead of inventing an interface in a dependent file. A frozen file may change only through approved compatibility and governance procedures.

## 20. Verification matrix

Every applicable case MUST have an executable oracle or a justified alternative evidence method. Test parameters are fixtures, not production limits. Record actual commands, toolchain, commit, configuration and outcome. A skipped or nonblocking failure is not a pass.

| Case | Required observable result |
|---|---|
| Empty input | Normal terminal state, no fabricated source token |
| Single and multibyte characters | Valid source spans and exact spelling |
| Invalid byte encoding at adapter | Explicit admission failure |
| Combining marks and Unicode classes | Approved lexical classification and equality policy |
| CRLF and other specified newlines | Correct offsets and line mapping |
| Keyword prefix in identifier | Correct boundary classification |
| Overlapping operators | Approved maximal match and tie resolution |
| Numeric radix, exponent and separators | Exact lexical form or structured malformed-literal diagnostic |
| Large numeric spelling | No machine-width semantic rejection unless specified; budget failure distinct |
| String and character escapes | Approved payload and source attribution |
| Unterminated literal or comment | Diagnostic, progress and documented terminal behavior |
| Trivia and comments | Correct channels and preservation policy |
| Quantum and annotation literals | Source recognition without hardware or authorization effects |
| Dialect collision | Explicit rejection or approved resolution |
| Budget zero and boundary | Documented admission outcome, no unchecked growth |
| Cancellation during long recognition | Distinct cancellation, no false complete stream |
| Repeated malformed input | Bounded recovery work and deterministic progress |
| Chunk boundary if supported | Equivalent result to contiguous input |
| Incremental edit if supported | No stale source spans or token cache reuse |
| Native versus ANTLR corpus | Equivalent approved token contract or tracked discrepancy |
| Concurrent sessions | No shared mutable state leakage or ordering dependence |
| Parser integration | Correct token mapping and propagation of terminal failure |

Property tests SHOULD establish span validity, monotonic progress, deterministic output and absence of panics for admitted arbitrary input. Fuzzing MUST retain reproducible seeds or minimized cases and record resource policy. Performance tests MUST distinguish successful recognition from early failure and measure representative valid and adversarial inputs. No benchmark or test execution is asserted by this documentation revision.

## 21. Acceptance, rejection and maintenance

A lexer contribution is acceptable only when the relevant normative rules, actual file contracts, dependencies, resource behavior, error and recovery semantics, consumer compatibility and verification evidence are complete and reviewed. Reject duplicate vocabulary, undocumented Unicode policy, unchecked source slicing, silent loss of malformed input, unbounded recovery, hidden target assumptions, unsafe first-party code, fabricated completion or undocumented changes to token identity. Any exception must follow the repository authority hierarchy; this handbook grants none.

Maintain a traceable record of rule ownership, grammar and native implementation revisions, compatibility decisions, generation provenance, test corpus and unresolved issues. Reassess downstream consumers whenever lexical behavior changes. The inspected composition files establish architectural intent and declared exports only. Individual native lexer child files, lexical specification contents, nested instructions, transitive ANTLR imports and executable tests remain to be inspected before implementation approval. This document is proposed contribution guidance, not a claim that the lexer is production-ready.

End of `CONTRIBUTION/components/compiler/lexer.md`.
