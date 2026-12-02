# Language server contribution standards

Status: Proposed normative contribution standard

## 1. Ownership
The language server owns editor-facing request handling, document synchronization, workspace indexing and presentation of compiler-derived analysis. Parsing, type checking and name resolution remain authoritative compiler responsibilities.

## 2. Protocol and snapshots
Negotiate protocol capabilities and position encoding. Convert protocol positions to canonical source spans using the exact document revision; reject invalid offsets and handle Unicode and line endings explicitly. Apply incremental edits in protocol order. Each analysis result MUST identify its source snapshot. Stale results MUST NOT overwrite newer diagnostics or edits.

## 3. Analysis and requests
Completion, hover, navigation, references, rename and code actions MUST derive from verified or explicitly recovery-mode semantic information. Distinguish incomplete analysis from authoritative results. Rename MUST validate scope, collisions, affected revisions and edit applicability before offering changes. Unsupported requests MUST return protocol-appropriate failures.

## 4. Workspace and resources
Index incrementally where supported. Use configured budgets for indexing, concurrent requests and caches; support cancellation and backpressure. Workspace roots, dependency discovery and file watching MUST respect authorization and filesystem boundaries. Opening a workspace MUST NOT implicitly authorize build scripts, network access or execution. Do not transmit source or telemetry without explicit authorization.

## 5. Verification
Test incremental versus full analysis equivalence, Unicode position round trips, stale results, cancellation races, malformed requests, multi-root workspaces and denied capabilities. Verify rename against shadowing and cross-module references. Record protocol versions and feature combinations. No successful response may conceal an analysis failure.

## 6. Governing requirements and integration evidence
Root AGENTS.md, applicable nested instructions and approved component designs take precedence. Before implementation record the repository commit, actual file paths, canonical interfaces, allowed and forbidden dependencies, feature gates and integration consumers. First-party code MUST use Safe Rust unless an explicitly approved audited exception applies. No arbitrary hardcoded operational ceilings are permitted; representation and protocol bounds require justification. Define structured errors, cancellation, compatibility and resource accounting in file-level contracts before implementing dependent files. Documentation-only assignments MUST NOT modify source, manifests or CI. These proposed standards require reconciliation with the actual implementation before approval.

## 7. Repository baseline and migration authority

Inspection baseline: `86953f4af2459c3a3ebc598397e77fa47938c9af`. The existing executable is `src/bin/zamani_lsp_main.rs`, declared in root Cargo.toml as `zamani-lsp`, requiring feature `lsp`. Preserve this entry point until an authorized migration establishes compatibility. The feature currently has an empty dependency list; that does not prove independent compilation. Do not introduce a second executable or assume a new crate is approved.

| Authority | Required integration |
|---|---|
| grammar/ | Syntax and normative language meaning; never infer grammar from editor heuristics |
| frontend::lexer | Canonical tokens and lexical diagnostics |
| frontend::parser | Canonical parse result and recovery |
| frontend::ast::node | Source structure, identity and spans |
| frontend::semantic::api | SemanticService, SemanticResult and validity gates |
| frontend::semantic | Symbol resolution, types, effects, domain rules and incremental analysis |
| zamani_project_config | Project configuration and manifest interpretation |
| compiler | Compilation orchestration and authoritative compilation requests |
| stdlib::context | Shared operation context and cooperative cancellation observation |
| zur | Runtime execution, not implicitly invoked by editor analysis |
| Danga | Package/build integration through approved contracts, not a second resolver |
| LSP transport adapter | Framing, protocol validation, negotiated capabilities and request correlation |
| Workspace service | Authorized roots, document snapshots, dependency observation and invalidation |
| Presentation adapter | Canonical facts converted to negotiated protocol representations |

The inspected executable imports legacy `zamani_compiler::lexer`, `parser`, and `source_map`, which are not declared by the inspected crate root. Treat this as a migration and potential compilation blocker, not a reproduced build failure. Verify all consumers and feature combinations before changing imports. Existing full-document synchronization must not be relabeled incremental until actual incremental behavior is implemented and tested. The current advertised diagnosticProvider is not matched by a pull-diagnostic handler in the inspected dispatch. Correct advertisement or implement the corresponding contract under authorization.

## 8. Transport and protocol lifecycle

The transport MUST distinguish clean EOF between messages, truncated header, truncated body, invalid length, unsupported encoding, malformed JSON, invalid request and transport failure. Parse framing incrementally; account for header bytes before buffering and validate length before allocation. Content-Length is a byte count, not a Unicode character count. Reject conflicting length headers and arithmetic overflow. Do not use lossy UTF-8 decoding for protocol messages. A failed frame MUST NOT permit arbitrary resynchronization into untrusted body bytes. Define whether the connection can safely continue for each failure class.

Use a typed protocol adapter with explicit supported revision and capability negotiation. Preserve request IDs without coercion between strings and numbers. Distinguish requests from notifications; a notification receives no response. Unsupported requests return the applicable method-not-found error. Malformed requests and parse failures use the negotiated protocol's error semantics. Transport write and flush failures are observable; never discard them with `.ok()`. Serialize output through a single owner so concurrent responses cannot interleave frames. Stdout is reserved for framed protocol output in stdio mode; diagnostic logs use an explicitly configured separate sink.

Lifecycle states MUST distinguish pre-initialize, initialized, shutdown requested/completed and exited. Define admissible messages per state, duplicate initialization behavior, cancellation of outstanding work, and exit behavior before versus after shutdown. Do not claim successful shutdown until local work has been reconciled. No hidden network listener, background update or remote execution is authorized by initialization.

## 9. Document and workspace snapshots

Maintain a workspace-scoped document identity distinct from URI spelling, filesystem identity and AST NodeId. Preserve the original URI for protocol responses; canonicalize only through an authorized filesystem/URI adapter. Non-file URI schemes require explicit support and must not be treated as local paths. Reject ambiguous aliasing or reconcile it with documented identity rules. Unsaved editor content is authoritative for its open-document snapshot, not necessarily for disk or build execution.

Each immutable snapshot binds document identity, session generation, client version where supplied, internal revision, content, position index and effective analysis configuration. A workspace snapshot additionally binds project graph, dependency inputs, compiler/grammar revisions and semantic extension snapshot. Reopening a document creates a new generation; old work cannot publish into the new generation even if client version numbers repeat. Version arithmetic MUST be checked and protocol-defined numeric restrictions honored.

Full synchronization replaces the document only after validation. Incremental synchronization applies each edit to the result of its predecessor, not to the original text. Validate all ranges against the corresponding intermediate snapshot; commit the resulting revision atomically or retain the prior revision and request supported resynchronization. Never apply the last change only to an incremental batch. Closing a document releases editor ownership and invalidates outstanding publications; disk analysis is a separate authorized operation. Define behavior for deleted, renamed, externally modified and unsaved documents, multiple roots and overlapping roots. Workspace enumeration MUST be bounded by authorization, not just URI prefix checks; account for symlinks and races at actual access time.

## 10. Position and range conversion

Canonical source offsets remain owned by the frontend. The protocol adapter converts negotiated position units using the exact immutable text revision. Establish whether canonical spans use byte offsets or other units by inspecting their actual definitions. Do not assume lexer columns equal UTF-16 code units. UTF-8, UTF-16 and UTF-32 position encodings have distinct units; advertise only implemented encodings and follow the selected protocol's default when no negotiation occurs.

Build a line index over the original bytes, retaining CRLF and LF distinctions. Convert line and character to canonical boundaries by checking the line extent and walking or indexing code-unit boundaries. Reject or normalize out-of-range positions only as explicitly required by the negotiated protocol and operation contract; edits MUST NOT split a UTF-8 scalar or UTF-16 surrogate pair. Grapheme clusters are not protocol code units. Convert both endpoints independently, including multiline ranges and zero-width diagnostics at EOF. Never fabricate an end column from byte length or force every span to one character. Preserve half-open ranges and validate ordering. Cache line indexes by exact snapshot; update affected lines with checked arithmetic or rebuild conservatively. Test round trips for ASCII, supplementary-plane characters, combining marks, mixed newline sequences and empty final lines.

## 11. Analysis and incremental invalidation

The editor pipeline is snapshot admission, canonical lexing, parsing, structural validation where applicable, semantic analysis, fact extraction, protocol conversion and revision-checked publication. Reuse the canonical frontend service rather than copy its algorithms. `SEMANTIC_API_VERSION` is independent of LSP version. SemanticStatus Complete means requested passes completed, not that the program is valid. Incomplete, Aborted and Failed must remain distinguishable. SemanticResult may contain a partial model; use it only for explicitly recovery-safe operations. Diagnostic completeness must remain false where correctness-relevant diagnostics may be omitted. An empty diagnostic list is not proof of validity. Require the canonical validity gate and model lifecycle evidence for correctness-sensitive transformations.

Maintain dependency edges supplied by the owning semantic/project services, including imports, exported symbols, configuration, extension revisions and generated inputs. On change, invalidate affected facts transitively; reuse only facts whose dependencies and revisions remain valid. If dependency evidence is unavailable, conservatively rerun the affected analysis. Do not invent a function-level invalidation contract. Publish immutable results only after checking workspace generation and document revision against current state. A stale result may be retained in a bounded cache if policy permits, but cannot replace current diagnostics or edits. Incremental and clean analysis MUST agree on authoritative facts for identical inputs; recovery-mode differences must be specified.

## 12. Feature contracts and source modifications

Completion uses canonical scope, types and contextual grammar expectations; recovery candidates must not imply verified validity. Define ranking, stable tie-breaks, pagination/incomplete results and edit ranges. Hover uses authoritative symbol/type information and sanitized documentation. Definition, declaration, implementation and references resolve canonical symbol identities, not text equality. Preserve multiple valid targets and disclose incomplete indexing. Semantic highlighting maps canonical token classifications to negotiated legends; delta responses bind a prior result ID and exact snapshot. Unsupported domain constructs are not silently classified as ordinary classical operations.

Rename is a transaction-like edit proposal, not automatic mutation. Resolve the canonical symbol and its scope, validate the new name against grammar and semantic rules, identify all affected references, check shadowing/collisions and verify workspace authorization. Produce versioned edits with nonoverlapping ranges and deterministic ordering. Reanalyze the proposed changed snapshots where necessary to establish semantic preservation. If a complete reference set or required evidence is unavailable, refuse the correctness-sensitive rename rather than silently perform a partial one. Code actions and refactorings identify their applicability and required permissions; distinguish suggestions from applied changes. Client acceptance of an edit does not authorize unrelated file writes, shell commands or external processing. Formatting delegates to the formatter authority; do not reconstruct source from an AST that loses comments or trivia.

## 13. Diagnostics and presentation

Preserve canonical severity, code, message, source span, related locations and causal context. Protocol severity is a projection; it cannot downgrade semantic errors. Distinguish source errors, analysis incompleteness, unsupported capabilities, configuration failures and internal errors. Redact credentials and unnecessary paths. Use deterministic ordering for equivalent snapshots; deduplicate only by a documented equivalence key. Push diagnostics must clear obsolete entries only for the correct document generation. Pull diagnostics, if supported, bind result IDs to input and configuration revisions and implement the negotiated full/unchanged contract. Do not advertise pull diagnostics merely because push notifications exist.

## 14. Scheduling, cancellation and resource accounting

Interactive work must not monopolize the transport loop. Separate framing, request admission, analysis scheduling and publication through explicit interfaces. Use bounded-by-policy queues with backpressure; never spawn unbounded work per edit. Prioritize current interactive requests over obsolete indexing without starving admitted background work; document fairness and tie-break rules. Cancellation requests target the exact request identity and propagate to nested analysis via canonical adapters. Cancellation is cooperative and does not prove a worker has stopped. Release reservations on confirmed completion, cancellation cleanup or failure; retain accounting for unresolved external work. A cancellation race must produce at most one terminal response and no stale publication.

Budget header bytes, message bytes, document storage, snapshot retention, index entries, analysis work, concurrent requests, queued responses and diagnostic output using explicit configuration and checked accounting. Reserve before allocation where supported, handle allocator and representation limits honestly, and return structured resource exhaustion or incomplete results. No fixed universal file size, workspace count, symbol count, processor count or thread count is introduced. Deployment defaults require justification and must not become language restrictions. Avoid full workspace scans per keystroke; measure latency, peak memory, invalidation breadth and cancellation latency across workload scales. No hidden retry loops or busy waiting.

## 15. Security, privacy and sovereignty

Treat protocol input, workspace content, manifests, dependency metadata, extension output and documentation as untrusted. Validate shapes, lengths, ranges and identities before effects. Workspace access is least privilege; opening a project does not authorize build scripts, compiler plugins, shell commands, network discovery, package downloads or debugging. Use explicit capability grants for those operations and verify trust at the effect boundary. Unknown or stale authorization fails closed. Do not execute commands embedded in diagnostics, Markdown or source comments. Sanitize rich hover content and external links according to client trust policy. Never log source text, secrets or credentials by default. Offline analysis remains available where local inputs suffice; missing dependencies produce explicit incomplete analysis rather than undisclosed fetching. No mandatory telemetry, cloud analysis, hidden remote-disable mechanism or AI service. Any optional external analysis requires explicit consent, scoped data transfer and validation of returned facts.

## 16. Configuration and compatibility

Document precedence across defaults, user settings, workspace settings and request options, subject to non-overridable security policy. Validate configuration before replacing an active snapshot; invalid settings preserve the previous valid configuration and emit actionable diagnostics. Changes affecting analysis invalidate dependent results. Distinguish package version, language version, frontend API version, protocol revision and extension contract revision. Negotiate client capabilities and advertise only tested implemented features. Preserve existing stdio executable and full-sync clients during migration unless an approved compatibility decision specifies otherwise. Do not expose private compiler implementation types in protocol messages. Unknown extensions are handled according to their negotiated schema, not interpreted as authority. Persisted indexes require explicit schema, provenance, integrity checks and migration or safe rebuild; never deserialize process-local pointers or native memory layouts.

## 17. Independent-file-first implementation sequence

The following is a proposed responsibility sequence, not an assertion that new paths exist. Inspect nested AGENTS.md, actual module graph and approved designs before assigning paths. Each file contract MUST identify exact public signatures, canonical imports, ownership, invariants, failure behavior, resource units, cancellation boundaries, compatibility, consumers and acceptance tests. Implement and verify independent leaves before dependent files; do not create empty directories or placeholder implementations.

| Order | Responsibility | Prerequisites |
|---|---|---|
| 1 | Protocol error classifications and validated identifiers | Negotiated protocol specification |
| 2 | Configuration, resource policies and lifecycle state | Error and identity contracts |
| 3 | Framing and typed message codec | Transport limits and protocol schema |
| 4 | Immutable document snapshots and line index | Canonical source identity and offset contract |
| 5 | Position conversion and atomic edit validation | Snapshot and encoding contracts |
| 6 | Workspace graph and authorization ports | Project configuration and filesystem policy |
| 7 | Analysis request/result adapters | Canonical lexer/parser/semantic APIs |
| 8 | Invalidation and result publication | Dependency evidence and snapshot identity |
| 9 | Cancellation and request scheduling | Context and resource accounting contracts |
| 10 | Diagnostics and read-only language features | Analysis facts and protocol conversion |
| 11 | Rename, code actions and formatting integration | Complete references and edit validation |
| 12 | Lifecycle orchestration and executable integration | Verified preceding contracts |
| 13 | End-to-end protocol and compatibility verification | Actual executable and feature graph |

No implementation may bypass a missing prerequisite by inventing compiler facts or returning dummy success. If canonical incremental interfaces are not implemented, a correct full-analysis adapter is acceptable with explicit limitations. File placement and protocol dependency selection require approval, including any new crate or third-party LSP library.

## 18. Mandatory verification scenarios

Each scenario requires an actual fixture, observable expected result and recorded command or harness. A passing parser-only test is not proof of semantic or protocol correctness.

| ID | Scenario | Required observation |
|---|---|---|
| LSP-01 | Fragmented header/body | Exactly one valid decoded message |
| LSP-02 | EOF between frames | Clean termination |
| LSP-03 | EOF inside frame | Structured truncation failure |
| LSP-04 | Conflicting lengths | Rejected before body allocation |
| LSP-05 | Length overflow | No wraparound or allocation |
| LSP-06 | Budget exceeded | Explicit admission failure |
| LSP-07 | Invalid UTF-8 | No lossy source substitution |
| LSP-08 | Invalid JSON | Protocol-appropriate parse failure |
| LSP-09 | Unknown request | Method-not-found response |
| LSP-10 | Unknown notification | No response |
| LSP-11 | Write/flush failure | Observable transport failure |
| LSP-12 | Concurrent responses | No frame interleaving |
| LSP-13 | Request before initialization | Lifecycle-compliant rejection |
| LSP-14 | Shutdown and exit | Correct state and cleanup |
| LSP-15 | Full document replacement | Exact new snapshot |
| LSP-16 | Multiple incremental edits | Sequential intermediate ranges respected |
| LSP-17 | Invalid second edit | No partial snapshot commit |
| LSP-18 | Reopen with reused version | Old generation cannot publish |
| LSP-19 | Supplementary Unicode | Correct UTF-16 conversion |
| LSP-20 | Combining characters | Correct code-unit positions |
| LSP-21 | CRLF and multiline span | Both endpoints correct |
| LSP-22 | EOF zero-width range | No fabricated character |
| LSP-23 | Split surrogate/scalar edit | Rejected safely |
| LSP-24 | Stale analysis completion | Current diagnostics unchanged |
| LSP-25 | Cancel/complete race | At most one terminal response |
| LSP-26 | Incomplete semantic model | No validity certificate |
| LSP-27 | Truncated diagnostics | Completeness false |
| LSP-28 | Dependency export changes | Dependent facts invalidated |
| LSP-29 | Incremental vs clean analysis | Equivalent authoritative facts |
| LSP-30 | Shadowed rename | Only correct symbol references edited |
| LSP-31 | Rename collision | Rejected without mutation |
| LSP-32 | Incomplete references | No unsafe partial rename |
| LSP-33 | Unauthorized root/symlink escape | Access denied |
| LSP-34 | Offline missing dependency | Explicit incomplete result, no network |
| LSP-35 | Untrusted build script | Not executed on workspace open |
| LSP-36 | Queue pressure | Backpressure and bounded accounting |
| LSP-37 | Unsupported client capability | Not advertised or invoked |
| LSP-38 | Pull diagnostics absent | No pull capability advertisement |
| LSP-39 | Configuration revision changes | Dependent cache invalidated |
| LSP-40 | Large workspace cancellation | Measured responsiveness and cleanup |
| LSP-41 | Legacy full-sync client | Compatible supported behavior |
| LSP-42 | Secret in provider error | Redacted protocol and log output |

## 19. Integration gates and evidence register

Before claiming readiness, verify the actual `lsp` feature graph and canonical frontend migration. Candidate commands, subject to repository toolchain availability and authorized CI policy: `cargo check --bin zamani-lsp --features lsp`, `cargo test --features lsp`, `cargo clippy --bin zamani-lsp --features lsp -- -D warnings`, and `cargo fmt --all -- --check`. Run an actual stdio protocol harness against the built executable, including initialization, synchronization, diagnostics, cancellation, shutdown and malformed frames. Record commit, toolchain, feature set, protocol revision, fixtures, expected and observed outcomes, failures, skipped tests and resource measurements. A command listed here is not evidence it was executed. Do not weaken tests or suppress errors to obtain a passing result.

Open decisions: canonical source-offset adapter, protocol revision and dependency selection, workspace identity schema, semantic incremental interface, scheduling policy and resource units, compatibility migration of legacy imports, and location of reusable tooling modules. The existing executable is evidence of source code, not of successful compilation or complete LSP compliance. No repository source or Cargo configuration is changed by this documentation revision.

## 20. Final normative declaration

The language server is an editor-facing consumer of canonical language meaning. It MUST preserve snapshot identity, explicit uncertainty, source fidelity, user authorization, cancellation and resource accountability. It MUST NOT fabricate semantic facts, conceal analysis failures, advertise unimplemented capabilities or introduce arbitrary architectural ceilings. POCO-REAF requires extensible domain support and portable interfaces, not a promise that every feature is available on every target. Final approval requires repository-wide dependency reconciliation, applicable nested instructions, approved file-level contracts and reproducible verification evidence.

End of `CONTRIBUTION/components/tooling/language_server.md`.
