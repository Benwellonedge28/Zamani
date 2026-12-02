# Formatter contribution standards

Status: Proposed normative contribution standard

## 1. Ownership
The formatter owns source presentation under an explicit formatting policy. Grammar and parser contracts remain authoritative. Formatting MUST NOT perform semantic optimization, rename symbols or silently repair invalid programs.

## 2. Preservation contract
For valid input, formatted output MUST parse to an equivalent syntax representation under a documented equivalence relation that excludes only nonsemantic presentation. Preserve comments, documentation, directives, literal meaning and significant whitespace. Preserve unknown extension syntax or report unsupported formatting. Do not discard tokens during parser recovery.

## 3. Configuration and edits
Resolve formatting policy from documented configuration precedence. Define line endings, indentation and width preferences as configuration rather than architectural limits. Range formatting MUST produce edits confined to the requested or explicitly expanded syntactic region. Edits MUST refer to the original source revision. Check mode MUST NOT write files; write mode must report failures and avoid partial replacement.

## 4. Determinism and resources
Identical input, configuration and formatter version MUST produce identical output. Formatting MUST be idempotent. Bound traversal, buffering and expansion by actual resource policy, with structured failure or cancellation rather than truncated output. Do not rely on host locale or filesystem iteration order.

## 5. Verification
Test parse equivalence, idempotence, comments, Unicode, directives, literals, extensions, malformed input, range edits and cancellation. Include generated fixtures and regression cases. Verify that check mode leaves files unchanged and that failed writes preserve recoverable original content.

## 6. Governing requirements and integration evidence
Root AGENTS.md, applicable nested instructions and approved component designs take precedence. Before implementation record the repository commit, actual file paths, canonical interfaces, allowed and forbidden dependencies, feature gates and integration consumers. First-party code MUST use Safe Rust unless an explicitly approved audited exception applies. No arbitrary hardcoded operational ceilings are permitted; representation and protocol bounds require justification. Define structured errors, cancellation, compatibility and resource accounting in file-level contracts before implementing dependent files. Documentation-only assignments MUST NOT modify source, manifests or CI. These proposed standards require reconciliation with the actual implementation before approval.

## 7. Repository evidence and authority resolution

Baseline: `86953f4af2459c3a3ebc598397e77fa47938c9af`. The inspected canonical grammar root is `grammar/Zamani.g4`; it composes lexer and parser grammars rather than duplicating their productions. `src/frontend/lexer/mod.rs` identifies token kinds, channels, spans, metadata, dialects, whitespace and comment recognition as lexer-owned responsibilities. `src/frontend/parser/api.rs` defines `ParserService`, with source and canonical-token entry points and associated AST types. The production service is an integration prerequisite, not a capability established by the trait alone. Root AGENTS.md section 47 requires authoritative compiler interfaces, cancellation and user intent for modifications. `src/formatter/mod.rs` was absent at this baseline; this is not evidence that no formatting implementation exists elsewhere. Locate all existing consumers, nested instructions and tooling before selecting a source location.

| Authority | Formatter obligation |
|---|---|
| grammar/Zamani.g4 and imported grammars | Consume normative syntax; do not copy productions into a second parser. |
| frontend::lexer::token_kind | Preserve canonical token identities. |
| frontend::lexer::token | Preserve values and channels; verify trivia availability. |
| frontend::lexer::span | Convert coordinates through checked adapters. |
| frontend::lexer::comment | Preserve comment and documentation semantics. |
| frontend::lexer::whitespace | Distinguish significant from replaceable whitespace. |
| frontend::lexer::dialect | Bind activated extensions to each request. |
| frontend::lexer::config and limits | Respect lexical policy and budgets. |
| frontend::parser::api::ParserService | Delegate syntax recognition. |
| frontend::parser::result | Preserve completeness and recovery status. |
| frontend::ast | Compare source structure using approved equivalence. |
| frontend::semantic | Establish meaning where syntax alone is insufficient. |
| project configuration | Resolve approved formatting settings through explicit integration. |
| editor/CLI adapter | Own transport, user intent and application of edits. |

No authority is transferred by this table. Public interfaces, actual child files and dependency direction MUST be checked before implementation. Historical diagrams that bypass ZUIR do not authorize pipeline changes.

## 8. Proposed decomposition and independent implementation order

The following are logical file responsibilities, not an approved physical directory tree. Reuse existing files when found. Each file contract MUST specify exact signatures, dependencies, invariants, errors, complexity, tests and integration consumers before implementation.

| Logical unit | Inputs and outputs | Dependency restriction |
|---|---|---|
| error | Structured classification, phase, optional source range and cause | No layout or transport dependency |
| config | Validated immutable policy | No filesystem discovery |
| limits | Admission and accounting contracts | No hidden global counters |
| request | Immutable source snapshot, policy, range and revision | No mutation of workspace |
| source adapter | Canonical tokens, spans and lossless source slices | No lexical rules |
| trivia | Ordered comment/whitespace associations | No semantic rewriting |
| syntax adapter | Canonical parser results and approved structural boundaries | No competing AST |
| layout model | Text, breaks, indentation and groups | No parser or provider calls |
| layout engine | Layout model and policy to candidate text | No file writes |
| edit planner | Original and candidate to validated edits | No application side effects |
| verifier | Original/candidate evidence and equivalence result | Independent of layout decisions |
| service | Orchestrates the preceding units | No direct editor protocol |
| adapters | CLI/editor request conversion and authorized application | No independent formatting rules |
| facade/tests | Explicit exports and integration verification | No initialization on import |

Implement independent errors, configuration and accounting first; then immutable request and layout types, adapters, trivia, layout, edit planning, verification, orchestration and external integration. A dependency cycle is a design defect, not permission to add a global singleton. No empty modules or placeholder implementations count as complete.

## 9. Request and result contracts

A request MUST bind exact source bytes, canonical source identity, immutable revision, language edition, dialect/extension snapshot, formatter contract version, resolved policy, requested scope, resource budget and cancellation observation. Source identity is not a path string alone; editor overlays and disk contents may differ. Do not manufacture canonical identities or assume every URI is a local file.

A result MUST distinguish unchanged, verified edits, unsupported syntax, invalid input, incomplete verification, cancellation, resource exhaustion and operational failure. These are conceptual outcomes; reuse existing error and status types where applicable rather than inventing a competing public enum. A successful empty edit list means verified no change, not failure disguised as success. Diagnostics carry original revision and source range. A candidate that has not passed verification MUST NOT be returned as applicable edits.

The pure formatting service returns a proposal. Check mode compares and reports without writing. Write mode and editor application are separate authorized operations. A request for formatting does not authorize execution, dependency installation, external processing or unrelated refactoring.

## 10. Lossless source and trivia contract

The canonical lexer is authoritative for token recognition. A formatter MUST retain the original source snapshot and associate each token with checked byte ranges. Where the token stream omits trivia, request a lossless frontend interface or an approved adapter that recovers gaps from source spans without implementing independent lexical recognition. Do not infer comment syntax by scanning arbitrary substrings.

Validate monotonic ranges, UTF-8 boundaries, source identity, coverage and EOF convention. Synthetic/recovered tokens MUST be distinguished from original bytes. No synthetic token may be emitted as if it appeared in the source. A token gap that cannot be classified safely blocks formatting of the affected region.

Comments require stable association with surrounding syntax. Preserve their content, order, documentation attachment and directive scope. Moving a comment across a declaration, macro boundary or conditional compilation region may change meaning. Preserve raw strings, escapes, numeric spellings, quantum-state literals and embedded foreign-language text unless an independently approved equivalence contract explicitly permits changes. Preserve BOM, final newline and line endings according to documented policy only where nonsemantic. Do not normalize Unicode identifiers or string contents.

## 11. Syntax and semantic preservation

Parse the original with the canonical service and the exact active configuration. Complete parsing requires complete input consumption and no recovery that compromises equivalence. A recovered tree is not a complete representation. If a valid lossless fragment contract is unavailable, decline formatting invalid input rather than silently repairing it.

Define structural equivalence before implementing the verifier. Compare node kinds, child ordering, operator identities, precedence structure, declaration and binding structure, literal meaning, annotations, macro token trees, effects, resource requirements and domain extensions. Exclude source offsets and revision-local node IDs only where their exclusion is justified; preserve meaningful identity relationships. Do not compare raw AST serialization as a substitute for an equivalence definition.

When whitespace or token spelling affects macro expansion, documentation, source-sensitive constructs or external tooling, preserve the relevant source representation or require stronger evidence. Semantic verification MUST use canonical semantic services when required by the construct. A partial model or truncated diagnostic collection is not a validity certificate. If the original is semantically invalid but syntactically complete, the policy may permit presentation-only changes only with a defined diagnostic-preservation contract; otherwise decline. No formatting operation may claim target feasibility or successful execution.

## 12. Layout engine and deterministic decisions

Construct a presentation model from canonical syntax and lossless tokens. Represent literal text, soft and mandatory breaks, indentation and grouping without embedding language grammar in the generic layout engine. Every layout rule MUST identify the syntax owner and the token adjacency constraints it preserves. A width preference is not a hard maximum: indivisible tokens and preserved opaque regions may exceed it.

Use a deterministic traversal and tie-break rule independent of hash iteration, thread completion, locale, clock and host terminal width. Define display-width treatment for tabs, combining marks and wide characters separately from byte offsets and editor protocol units. If width computation is unavailable, use an explicitly documented conservative policy rather than changing source text.

Avoid exponential layout search and repeated whole-document copying. The selected algorithm MUST document worst-case time and space, cancellation boundaries and accounting for speculative layouts. Use checked arithmetic for indentation, column positions and output growth. Prefer iterative traversal for untrusted nesting; any recursion must have an explicit resource strategy. Output is staged until verification completes; partial buffers are not successful results.

## 13. Full-document and range formatting

Full-document formatting operates on the complete immutable snapshot. Range formatting first validates the requested coordinate encoding and converts it to checked source byte boundaries. Select a complete syntactic region using the canonical parser; do not cut a token, comment, literal or macro body. If the region must expand, report the actual affected range and require the applicable user intent. If expansion cannot be authorized, return unsupported scope.

Preserve surrounding indentation and token adjacency. Validate the candidate in its original surrounding context; parsing an isolated fragment alone does not establish equivalence of the full document. On-type formatting follows the same rules and may decline when syntax is incomplete. It MUST NOT silently perform full-document formatting. Multiple ranges require deterministic normalization and explicit handling of overlap.

## 14. Edit construction and application

Construct edits against the original revision, with sorted nonoverlapping half-open byte ranges and replacement text. Check boundaries and arithmetic before converting to protocol coordinates. Define insertion ordering at equal offsets or merge such edits deterministically. Applying edits in reverse byte order is one possible adapter strategy; the actual algorithm must prove equivalence to simultaneous application.

Reconstruct the candidate from the edits and compare it byte-for-byte with the verified candidate. Verify unchanged regions remain unchanged. Bind the proposal to the exact original revision; if the editor or disk changes, reject stale application and recompute on request. Never silently overwrite newer edits.

For file writes, validate authorized path and containment at use time, including symlink policy. Stage output using a platform-supported safe replacement procedure; preserve required permissions and report durability separately from visibility. Do not promise atomic replacement on unsupported filesystems. A failed write must preserve original or recoverable content and report uncertain outcomes explicitly. Multi-file formatting reports per-file results; do not imply atomic workspace commit without an actual transaction contract.

## 15. Configuration and compatibility

Proposed precedence for ratification: built-in documented defaults, user settings, workspace settings, project settings, explicit invocation overrides, subject to mandatory policy. Reuse project configuration authority rather than inventing a second discovery system. Record effective values and origins. Validate unknown keys and unsupported combinations; do not silently substitute defaults for invalid values.

Indentation style, indentation width, preferred line width, newline policy and final-newline preference are presentation settings, not language limits. Edition and dialect are semantic inputs and cannot be overridden merely to obtain prettier output. Configuration parsing must be bounded by operational policy. Version the formatting contract independently of grammar, compiler, package and editor protocol versions. Changes in deterministic output may affect reproducibility and require documented migration even when semantics remain unchanged.

## 16. Resource management, cancellation and security

Account for source snapshots, token and trivia indexes, AST references, layout nodes, speculative buffers, candidate bytes, edit records and verification work. Reserve or admit work before expensive allocation where supported; propagate allocation failures through established contracts. Optional budgets may be supplied by callers; absent budgets do not imply infinite resources. No universal maximum source size, token count, indentation depth or domain count may be introduced.

Poll cancellation at token batches, syntax traversal, layout decisions, edit construction and verification boundaries. Check again before publication and before authorized application. Cancellation after an external write begins is not proof the write was prevented. Report actual outcome. Do not hold workspace locks during expensive parsing or callbacks; immutable snapshots permit concurrent analysis. Bound queued work and discard stale results using revision checks.

Formatting untrusted source MUST NOT execute macros, build scripts, plugins or external commands without separately authorized isolation and policy. Do not send source, configuration or diagnostics to external services by default. No telemetry, hidden network calls or mandatory remote formatter. Redact secrets from errors and logs; avoid recording entire source in routine diagnostics. Safe Rust is required, but does not by itself prove resource safety or semantic correctness.

## 17. Integration and verification gate

Required sequence: validate request; acquire immutable snapshot; resolve policy and budget; obtain canonical tokens and parse result; establish lossless coverage; select scope; construct layout; render candidate; re-lex and reparse under identical language configuration; establish approved equivalence and required semantic evidence; construct edits; reconstruct candidate; verify revision and cancellation; publish proposal; apply only under separate authorized adapter control.

Verification MUST reject unknown or indeterminate evidence. The verifier must not trust a layout engine's assertion that output is equivalent. Idempotence is a required property: formatting verified output under identical policy and version produces no further edits. Test this independently; do not repeatedly format until convergence to conceal a non-idempotent algorithm. Preserve original source on every pre-application failure.

CLI integration must distinguish unchanged, changes needed, unsupported, invalid input and operational failure through documented exit behavior. Editor integration must negotiate supported position encoding and formatting capabilities, return edits rather than write behind the editor, and suppress stale responses. Danga integration may orchestrate the formatter through approved command/service contracts, not duplicate formatting logic. No exact executable or module path is approved by this proposal.

## 18. Mandatory acceptance scenarios

Each scenario requires input fixture, effective configuration, expected result, oracle and reproducible evidence. These are requirements, not executed tests.

| ID | Scenario | Required oracle |
|---|---|---|
| F01 | Already formatted source | Verified empty edits |
| F02 | Irregular spacing | Equivalent syntax and expected layout |
| F03 | Second formatting pass | No edits |
| F04 | Operator precedence | Same canonical expression structure |
| F05 | Adjacent operators | No token fusion or splitting |
| F06 | Raw string | Exact literal bytes preserved |
| F07 | Escaped literal | Meaning and required spelling preserved |
| F08 | Unicode identifier | No normalization |
| F09 | Combining character | Correct coordinate conversion |
| F10 | Supplementary Unicode scalar | Correct negotiated editor units |
| F11 | CRLF source | Documented newline policy |
| F12 | BOM | Explicit preservation policy |
| F13 | Documentation comment | Same attachment |
| F14 | Trailing comment | Same order and scope |
| F15 | Directive | Same effective scope |
| F16 | Macro token tree | No unauthorized transformation |
| F17 | Quantum literal | Canonical token meaning preserved |
| F18 | HDL construct | Equivalent canonical structure |
| F19 | Unknown extension | Preserve opaque region or decline |
| F20 | Malformed input | No silently repaired output |
| F21 | Recovered synthetic token | Never emitted as original |
| F22 | Truncated diagnostics | No false verification |
| F23 | Range bisects token | Reject or authorized expansion |
| F24 | Range affects neighbor | Full-context verification |
| F25 | Overlapping edits | Reject or deterministic normalization |
| F26 | Stale document revision | No application |
| F27 | Cancellation during layout | No successful partial output |
| F28 | Cancellation during verification | No applicable edits |
| F29 | Exhausted memory budget | Structured failure |
| F30 | Deep nesting | No uncontrolled stack failure |
| F31 | Very long indivisible token | Width preference not rejection |
| F32 | Parallel requests | Isolated snapshots and deterministic results |
| F33 | Check mode | No filesystem changes |
| F34 | Failed staged write | Original/recoverable content retained |
| F35 | Unauthorized path | No write |
| F36 | Offline execution | No external request |
| F37 | Invalid configuration | Explicit diagnostic |
| F38 | Candidate/edit mismatch | Verification failure |
| F39 | Semantic change despite parse success | Reject candidate |
| F40 | Different locale or hash seed | Identical output |

## 19. Evidence and unresolved decisions

Before implementation approval, establish the actual formatter location, existing formatter consumers, lossless trivia availability, canonical source identity and span conversion, syntax-equivalence rules for all supported constructs, macro/source-sensitive behavior, configuration schema and precedence, protocol revision, edit/result types and filesystem replacement guarantees. The proposed decomposition and precedence are not ratified architecture. Verify nested AGENTS.md and dependency graph against a pinned snapshot. Record gaps as blockers, not as implemented functionality.

Before release, attach formatting, compilation, Clippy, unit, integration, property, fuzz, resource, cancellation and compatibility evidence with exact commands, commit, configuration and outcomes. Benchmark large and adversarial documents with input sizes, elapsed time, peak memory and cancellation latency; do not infer scalability from small fixtures. Verify supported platforms and feature combinations. No executable tests were performed in this documentation revision.

## 20. Completion declaration

A formatter file is complete only when its approved contract, implementation, tests, integration and evidence agree. A formatter component is complete only when the canonical frontend integration, lossless preservation, verification gate, deterministic layout, idempotence, authorization and resource policies are demonstrated across its declared support matrix. Unsupported constructs remain explicitly unsupported. A documentation revision is not proof of implementation or production readiness. No repository source, manifest or CI changes are authorized by this document.
