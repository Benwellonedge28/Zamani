# Development tooling contribution standards

Status: Proposed normative contribution standard

## 1. Scope and ownership
Development tooling owns developer-facing interaction, presentation and orchestration. It MUST consume authoritative compiler, runtime and package interfaces. It MUST NOT create competing language semantics, execute unverified artifacts or assume that a proposed tool is implemented.

## 2. Tool boundaries
| Tool | Responsibility | Excluded responsibility |
|---|---|---|
| Language server | Workspace analysis and editor protocol adaptation | Independent semantic authority |
| Debugger | Authorized observation and execution control | Runtime isolation enforcement |
| Formatter | Semantics-preserving source presentation | Program optimization |
| Diagnostics | Structured reporting and presentation | Changing compiler validity rules |

## 3. Shared contracts
Use canonical source identities, spans, revision identifiers and diagnostic codes. Define request ownership, cancellation, capability negotiation, error translation and snapshot consistency. Keep transport types outside core semantic models. Public protocol adapters MUST be replaceable without redesigning the compiler.

## 4. Workflow
Inspect actual manifests, entry points, feature gates, nested instructions and component designs. Establish shared contracts before protocol adapters. Review [language server](language_server.md), [debugger](debugger.md), [formatter](formatter.md) and [diagnostics](diagnostics.md) for their respective boundaries. Do not create implementation paths merely because this handbook names a tool.

## 5. Acceptance
Demonstrate that tools consume canonical interfaces, report unsupported capabilities, respect workspace trust and cancellation, and do not change program meaning. Verify supported feature combinations and report untested environments.

## 6. Governing requirements and integration evidence
Root AGENTS.md, applicable nested instructions and approved component designs take precedence. Before implementation record the repository commit, actual file paths, canonical interfaces, allowed and forbidden dependencies, feature gates and integration consumers. First-party code MUST use Safe Rust unless an explicitly approved audited exception applies. No arbitrary hardcoded operational ceilings are permitted; representation and protocol bounds require justification. Define structured errors, cancellation, compatibility and resource accounting in file-level contracts before implementing dependent files. Documentation-only assignments MUST NOT modify source, manifests or CI. These proposed standards require reconciliation with the actual implementation before approval.

## 7. Authority register and repository baseline

Baseline inspected: `86953f4af2459c3a3ebc598397e77fa47938c9af`. Root `src/lib.rs` declares frontend, compiler, zuir, classical, quantum, hdl, ai, hybrid, distributed, backend, zhal, zur, stdlib and zamani_project_config. It does not declare tooling or lsp. The attempted paths `src/tooling/mod.rs` and `src/lsp/mod.rs` were absent. This is not an exhaustive inventory of binaries, crates or editor extensions. Before selecting a location, inspect Cargo targets, workspace membership, existing protocol dependencies, nested instructions and consumers. Do not create a competing service simply because a path is missing.

| Authority | Tooling integration contract |
|---|---|
| frontend | Source snapshots, lexical and syntactic analysis; no alternate grammar |
| frontend::semantic | Symbol resolution, types, validity and semantic facts |
| compiler | Compilation requests, diagnostics and artifact production |
| zuir | Verified IR inspection through authorized read interfaces |
| backend | Target-specific debug information and artifact metadata |
| zur | Execution sessions, control, cancellation and runtime outcomes |
| zhal | Physical capability and device evidence; no direct tool-owned drivers |
| distributed | Remote execution and communication contracts |
| stdlib | Shared context, provider and compatibility contracts where applicable |
| zamani_project_config | Project configuration and manifest interpretation |
| Danga | Proposed package/build orchestration; negotiate actual available interfaces |
| Tool protocol adapter | Transport framing, request correlation and representation conversion |
| Tool application service | Request lifecycle, snapshot selection and user-facing orchestration |
| Editor client | Presentation and explicit application of proposed edits |

AGENTS sections 47–53 govern tooling, security, privacy, autonomy, verification, errors and configuration. Sections 54–58 additionally govern determinism, concurrency, distributed failure, persistence and compatibility. Root Safe Rust policy applies. No tool may claim implementation readiness from a planned tree.

## 8. Module admission and dependency graph

The following is a responsibility graph, not a prescribed repository tree. Protocol adapters depend on application services; application services depend on typed ports and canonical authorities; infrastructure adapters implement ports. Compiler and runtime authorities MUST NOT depend on editor protocol payloads. Shared request identities, snapshot references, errors and cancellation contracts precede services. A tool-specific identifier must not replace a canonical source, symbol, artifact or execution identity. Protocol identifiers remain scoped to their connection. A new shared module requires evidence of multiple consumers and a single owner; do not extract speculative abstractions.

Each proposed file contract MUST identify exact path, owner, visibility, public signatures, dependencies, forbidden dependencies, input invariants, output guarantees, complexity, resource units, cancellation boundaries, failure mapping, compatibility and tests. Parent facades compose verified children and never implement their algorithms. Existing paths remain stable until an approved migration. Feature-disabled functionality must report unsupported rather than pretend success.

## 9. Snapshot and source consistency

Every analysis request binds an immutable workspace snapshot containing document revisions, project configuration, dependency graph and compiler options. Source bytes and source identity must be supplied through canonical frontend contracts. Unsaved buffers override disk only within the selected workspace snapshot; they must not be written to disk implicitly. A response carries the analyzed revision and applicable configuration identity. Stale results may be retained for inspection but MUST NOT be presented as current facts or applied as current edits.

Convert protocol positions at the boundary using negotiated encoding and exact source revision. UTF-8 byte offsets, UTF-16 code units and scalar positions are not interchangeable. Reject invalid boundaries and out-of-range positions rather than clamp silently. Define newline handling, end-exclusive spans and multi-document references according to canonical source contracts. For edits, verify expected revisions and non-overlap before publication. A conflicting edit returns a conflict, not a partially applied change. Where the client cannot provide atomic multi-file application, disclose that limitation and require explicit reconciliation.

## 10. Request lifecycle and concurrency

A proposed request lifecycle is admitted, queued, running, completed, failed, cancelled or superseded; final protocol names require approval. Admission checks capability, authorization, snapshot validity and resource budget. Queue capacity and concurrency are negotiated or configured, not universal language limits. Cancellation is cooperative; propagate to nested analysis and provider operations. A cancellation request does not prove a remote process stopped. Terminal responses are emitted at most once per request identity; late results cannot overwrite a newer revision. Do not hold workspace locks across external calls or asynchronous waits. Immutable snapshots permit concurrent reads; publication uses revision checks. Explicitly define fairness, backpressure and shutdown drainage. No background worker starts merely by importing a library.

## 11. Incremental processing and performance

Reuse analysis only when canonical dependency evidence establishes validity. Cache keys bind source revision or digest, compiler identity, relevant configuration, dependency closure and schema. A changed dependency invalidates affected results; absent dependency evidence requires conservative recomputation. Avoid scanning every file for every keystroke when authoritative incremental APIs exist. Coalesce superseded background requests without dropping explicit user operations. Separate latency-sensitive queries from expensive workspace analysis through configurable scheduling policy. Report partial analysis and missing dependencies distinctly from complete semantic results. Measure cold and warm latency, queue delay, cancellation latency, memory, cache effectiveness and workspace scaling. No invented latency guarantee or fixed workspace-size ceiling. Use checked accounting, fallible reservation where available and streaming traversal for large workspaces.

## 12. Tool-specific integration

Language server: completion, navigation, rename, semantic highlighting and diagnostics consume canonical semantic facts. Incomplete source recovery must retain uncertainty; a guessed symbol cannot authorize rename. Refactoring returns a revision-bound edit proposal, with validation before application.

Debugger: bind source maps and debug metadata to exact artifact identity. Runtime controls require an authorized session and negotiated capability. Breakpoints, stepping, memory observation and expression evaluation must distinguish unsupported operations from empty results. Quantum observation may alter state; do not promise classical inspection semantics for arbitrary quantum states. No tool bypasses runtime isolation or claims rollback of irreversible effects.

Formatter: operate on canonical tokens and syntax, preserve comments and required trivia, and verify semantic preservation under the documented equivalence contract. Invalid input requires an explicit recovery policy; never silently repair meaning. Formatting must be idempotent under equivalent configuration. A formatting request proposes edits, not permission to rewrite unrelated files.

Diagnostics: preserve canonical code, severity, source span, cause and provenance. Protocol conversion must disclose unsupported fields; never promote a partial analysis to successful validation. Fix suggestions remain proposals until authorized. Deduplication must preserve distinct causes and source revisions.

## 13. Security, privacy and sovereignty

Treat workspace files, manifests, plugins, editor messages and remote responses as untrusted data. Opening a workspace does not authorize executing scripts, installing packages, connecting to networks or sending source to external services. Workspace trust is scoped and revocable. Use explicit capability checks for filesystem writes, process execution, network export and debugger control. Reject path traversal and symlink escape at use; do not rely solely on lexical normalization. Redact credentials and sensitive source fragments from logs. Offline mode forbids network access, including implicit dependency discovery and telemetry. Local analysis must remain available when external assistance is unavailable where technically possible. AI suggestions are untrusted proposals subject to normal verification and user authorization. No hidden remote disable mechanism or mandatory external provider.

## 14. Configuration and protocol evolution

Configuration contracts define typed fields, defaults, precedence, provenance, validation and security-sensitive constraints. Proposed precedence is defaults, user, workspace, explicit invocation subject to non-overridable policy; ratify against existing configuration owner before implementation. Untrusted workspace settings cannot grant themselves permissions. Negotiate protocol versions and capabilities independently of language, compiler, artifact and package versions. Unknown required semantics fail explicitly; optional extensions may be preserved only where safe. A transport adapter owns message framing and bounded decoding, not semantic validation. Document size and depth limits as operational budgets or protocol representation bounds. No native Rust memory layout is a persistent protocol. A disconnected client does not imply successful completion of remote operations.

## 15. Failure and publication matrix

| Condition | Required behavior |
|---|---|
| Invalid protocol message | Structured protocol error; no semantic mutation |
| Unknown required capability | Unsupported; no silent fallback |
| Stale snapshot | Revision conflict or explicitly stale response |
| Incomplete analysis | Partial result with missing evidence |
| Resource denial | Explicit resource failure; no fabricated result |
| Cancellation | Stop cooperative work and suppress stale publication |
| Authorization denied | No protected effect |
| Provider disconnect | Preserve uncertain outcome and reconcile |
| Edit validation fails | Preserve original source |
| Internal failure | Preserve cause safely; no simulated success |

Exact error types and codes must be mapped to actual owning interfaces before implementation. Do not invent a second compiler diagnostic taxonomy. An empty successful result is valid only when the operation actually established absence. No panic on malformed external input. Distinguish transport success from operation success and operation success from verified program correctness.

## 16. Independent-file-first implementation sequence

1. Inventory existing binaries, manifests, modules, public contracts and nested instructions; record commit and unresolved ownership.
2. Establish canonical source and revision adapters, request identities, errors and configuration contracts.
3. Define cancellation, resource admission, authorization and snapshot ports with no protocol dependency.
4. Define immutable workspace snapshots and dependency evidence adapters.
5. Implement pure position conversion, edit validation and diagnostic projection with independent tests.
6. Implement application services using canonical frontend/compiler/runtime interfaces; no mock production success.
7. Integrate incremental invalidation, request scheduling and lifecycle management.
8. Implement protocol adapters and client capability negotiation.
9. Integrate language server, debugger and formatter only when their authoritative prerequisites exist.
10. Compose facades, entry points and approved feature gates; verify all consumers and supported environments.

This is a proposed topological sequence, not a claim that files exist. Actual dependency graph overrides the illustrative order. No source changes in this documentation-only assignment.

## 17. Mandatory acceptance scenarios

| Scenario | Required observable result |
|---|---|
| Import tool library | No process, network or worker initialization |
| Missing compiler capability | Explicit unsupported |
| Unsaved document | Analysis uses selected buffer without disk mutation |
| Concurrent document change | Old response marked stale or suppressed |
| UTF-16 surrogate boundary | Invalid position rejected |
| Multibyte UTF-8 span | Exact round-trip for valid boundaries |
| CRLF input | Documented coordinate mapping |
| Overlapping edits | Rejected before application |
| Multi-file revision conflict | No claim of atomic success |
| Dependency changes | Affected cached facts invalidated |
| Missing invalidation evidence | Conservative recomputation |
| Cancel queued request | No execution |
| Cancel running request | Cooperative propagation and terminal response |
| Late remote response | No stale publication |
| Queue admission denied | Explicit resource failure |
| Large workspace | Budget-aware processing without arbitrary ceiling |
| Malformed message | Structured failure without panic |
| Unknown required protocol version | Explicit rejection |
| Optional extension | Preserved or documented omission |
| Workspace script | No execution without authorization |
| Symlink escape | Protected access denied |
| Offline analysis | No network calls |
| Secret in provider error | Redacted diagnostic |
| AI edit proposal | No automatic unauthorized application |
| Rename unresolved symbol | No speculative mutation |
| Formatter repeated | Identical second output under same configuration |
| Formatter invalid input | Explicit recovery or failure |
| Debug artifact mismatch | Reject source mapping |
| Unsupported quantum observation | Explicit unsupported |
| Remote debugger disconnect | Outcome remains uncertain until reconciled |
| Partial semantic analysis | No complete-validity claim |
| Distinct diagnostic causes | Both retained |
| Feature disabled | Explicit unsupported |
| Shutdown during work | Documented cleanup and no false stop confirmation |

Use deterministic injected clocks, budgets, cancellation and provider failures. Test debug and release configurations and applicable feature combinations. Property-test position conversions and edit invariants; fuzz external decoders; verify concurrency with controlled interleavings. Record exact commands, revision, environment, observed results and untested cases. No test count substitutes for coverage of these contracts.

## 18. Evidence and freeze gate

Before approval provide a file-level dependency graph, canonical interface inventory, protocol compatibility matrix, threat model, resource accounting model, cancellation state transitions, snapshot consistency proof or tests, and migration plan for existing clients. Review every public export and feature gate. Run formatting, compilation, linting and relevant unit/integration tests against the actual repository configuration; do not invent commands for nonexistent crates. Verify no unauthorized effects and no competing semantic authority. A documentation review is not executable verification. Record failures and blockers without weakening tests or changing unrelated source.

## 19. Unresolved repository decisions

The dedicated tooling location, existing executable targets, protocol versions, canonical source-position APIs, incremental compiler service, debug metadata schema, runtime debug controls, formatter equivalence model and diagnostic adapters require further inspection and owner ratification. The root module inventory alone cannot settle these questions. No new public namespace, dependency, crate or wire schema is authorized by this chapter. The inspected excerpts do not establish whole-repository consistency.

## 20. Final declaration

Development tooling is an integration layer, not an alternate language implementation. Every tool MUST preserve canonical semantics, explicit authority, revision consistency, resource-parametric operation, Safe Rust and POCO-REAF. Unsupported, partial, cancelled and uncertain states MUST remain distinguishable from success. This chapter is a proposed contribution standard pending repository-wide reconciliation and approval.
