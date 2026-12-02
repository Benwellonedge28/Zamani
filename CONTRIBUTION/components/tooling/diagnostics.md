# Diagnostics contribution standards

Status: Proposed normative contribution standard

## 1. Ownership
Diagnostic producers own the factual classification of failures in their respective layers. Diagnostic tooling owns aggregation, transport adaptation and presentation. It MUST NOT change the validity of a program or silently suppress mandatory verification failures.

## 2. Structured contract
Reuse canonical diagnostic identities and source spans. Each diagnostic SHOULD carry a stable code, severity, message, primary location where applicable, related locations, provenance and optional remediation. Distinguish machine-readable identity from localized presentation. Preserve unknown codes and extension metadata safely. Never fabricate a location for a locationless error.

## 3. Recovery and ordering
Distinguish recovery-mode observations from verified results. Deduplicate only when equivalence is established; preserve independent causes. Define deterministic ordering for reproducible output and identify source revisions in asynchronous consumers. Suppression policy MUST be explicit and MUST NOT convert invalid artifacts into valid artifacts.

## 4. Presentation and remediation
Render safely in terminals, editors and machine-readable outputs; escape untrusted control sequences and avoid leaking secrets or unrelated source. Suggested edits MUST identify applicability, source revision and required capabilities. Do not apply edits without authorization. Configure diagnostic budgets and report omitted results explicitly rather than pretending the report is complete.

## 5. Verification
Test span accuracy, Unicode, related locations, stable codes, deterministic ordering, stale snapshots, redaction, malicious text, suppression policy and resource exhaustion. Verify that presentation adapters preserve severity and provenance and that machine-readable formats remain versioned and compatible.

## 6. Governing requirements and integration evidence
Root AGENTS.md, applicable nested instructions and approved component designs take precedence. Before implementation record the repository commit, actual file paths, canonical interfaces, allowed and forbidden dependencies, feature gates and integration consumers. First-party code MUST use Safe Rust unless an explicitly approved audited exception applies. No arbitrary hardcoded operational ceilings are permitted; representation and protocol bounds require justification. Define structured errors, cancellation, compatibility and resource accounting in file-level contracts before implementing dependent files. Documentation-only assignments MUST NOT modify source, manifests or CI. These proposed standards require reconciliation with the actual implementation before approval.

## 7. Repository authority and inspection record

Baseline: `86953f4af2459c3a3ebc598397e77fa47938c9af`. This supplement is proposed, not an approved interface migration. Section 63 of root AGENTS.md requires stable identifiers, meaningful messages, relevant context, locations, appropriate remediation and authorized external transmission. Section 47 governs developer tooling. The following inspected contracts constrain implementation:

| Authority | Responsibility | Integration requirement |
|---|---|---|
| `src/frontend/lexer/diagnostics.rs` | Lexical codes, severity, labels, notes, retention and ordering | Preserve original lexical classification and truncation evidence |
| `src/frontend/lexer/span.rs` | Half-open lexical source spans (referenced by inspected diagnostics module) | Convert through checked source-coordinate adapter |
| `src/frontend/parser/result.rs` | ParseStatus, partial syntax and retained diagnostics | Preserve Complete, Recovered, Incomplete and Failed distinctions |
| `src/frontend/parser/diagnostics.rs` | ParserDiagnostic (referenced by result module) | Adapt, not redefine |
| `src/frontend/semantic/api.rs` | SemanticStatus, SemanticDiagnostic, model validity and diagnostic completeness | Never certify partial or omitted correctness evidence |
| `src/zur/error.rs` | ZurError, ErrorCode and operational ErrorKind | Keep runtime failure separate from source validity |
| `src/bin/zamani_lsp_main.rs` | Existing editor transport adapter, inspected in preceding revision | Replace lossy presentation through approved migration |

The lexical severity values Note, Warning, Error and Fatal distinguish significance. Error and Fatal satisfy is_error; severity alone does not select recovery behavior. Lexical collection records dropped_count and is_truncated. ScannerError is not interchangeable with a retained diagnostic. SemanticStatus Complete does not establish validity; SemanticResult carries diagnostic completeness independently. Parser recovery does not establish an error-free parse. ZUR ErrorCode has a validated textual identity independent of lexical numeric identifiers. Do not infer a universal code grammar from one subsystem. The ZUR validator's separator boundary checks require separate review before reuse as a general identifier validator. No source modifications or executable verification are authorized by this document.

## 8. Boundary and normalized representation

A presentation adapter MAY expose a normalized view, but MUST retain the authoritative producer's identity and status. The view is not a new compiler diagnostic authority. Define a versioned envelope before registration: producer namespace, original code and code representation, producer schema version, original severity, presentation severity, invocation/revision scope, message arguments, optional source labels, related records, remediation references, completeness and provenance. Optionality MUST be explicit; an absent location differs from an empty range at a real location. Unknown extension payloads MUST remain opaque and subject to access and resource policy. Do not deserialize arbitrary executable behavior.

Separate a diagnostic class (stable meaning shared by occurrences) from occurrence identity (scoped to an invocation and source revision). A textual message, hash collision or source offset alone MUST NOT establish occurrence equality. Any persistent occurrence identity scheme requires approval by its owning subsystem. Preserve structured causes and typed failures rather than flattening them to display strings. Never treat a normalized view as permission to execute, a verification certificate, or a substitute for the owning result.

## 9. Source coordinates and revision consistency

Each source label MUST identify a specific source snapshot and coordinate convention. Resolve source identity via canonical source APIs, not through a global mutable file-number table. Converting half-open byte ranges requires: verify snapshot identity; check start <= end <= byte length; verify UTF-8 boundaries where text is UTF-8; resolve both endpoints against a line index; convert to negotiated client encoding; verify representability. Preserve multiline and zero-width labels. Never manufacture a one-character span merely to satisfy a renderer. Reject or explicitly degrade invalid mappings without inventing source facts.

For UTF-16 count code units, not Unicode scalar values or display columns. For UTF-8 count bytes, not grapheme clusters. Terminal visual width is a separate rendering policy. Handle CRLF according to source and protocol conventions, and test combining marks, supplementary characters, tabs, empty lines, end-of-file and invalid offsets. A cached line index is revision-bound; a document edit invalidates affected positions. Use checked arithmetic and report conversion failures. An old diagnostic may be labeled historical but MUST NOT overwrite a newer live diagnostic set. Generated or macro-expanded source requires provenance chains; retain both generated and original locations where supported, rather than guessing a source line.

## 10. Identity, compatibility and localization

Maintain an approved producer registry with code meaning, severity classification, introduction version, compatibility scope, remediation contract and retirement status. Numeric codes MUST NOT be reused for a different meaning. Textual identities MUST NOT be silently normalized across producers. Unknown codes are renderable as unknown, not recategorized as unrelated known codes. Mapping into an external protocol must preserve original identity in an approved field or report mapping loss. A display message is not a machine-readable key.

Localization MUST operate on validated message templates and typed arguments without evaluating source text as a format program. Missing translations fall back to the original message and do not alter severity, validity or identity. Do not translate identifiers, literal excerpts or fix replacements unless the producer explicitly defines that transformation. Locale and renderer version belong to presentation cache identity, not source semantic identity. Retain a deterministic machine-readable representation independent of terminal styling.

## 11. Collection, ordering and causal aggregation

Collect producer outcomes against an immutable invocation scope. Validate association before merging. Distinguish independent causes, repeated occurrences and derived cascading errors. Deduplicate only with a producer-approved equivalence relation and matching revision, relevant arguments and labels. Maintain causal links even when presentation groups records. Avoid recursive traversal of untrusted causal graphs; detect cycles and missing references. A cycle is invalid evidence, not a reason to hang or invent a root cause.

Proposed deterministic presentation ordering: source identity under approved canonical ordering, start offset, end offset, producer identity, code, then canonical occurrence tie-breaker. Define a separate ordering for locationless diagnostics. Do not use arrival time, process address or hash iteration order as a tie-breaker. Parallel completion order must not influence the final ordered set. Streaming provisional results MUST be labeled provisional; deterministic final order may require buffering, indexed merge or external sorting under explicit storage authorization. O(n log n) comparison sorting is an acceptable baseline for n retained records, with comparator cost and memory measured rather than assumed constant.

## 12. Completeness, suppression and validity gates

Keep producer completion, diagnostic retention, transport delivery and presentation filtering distinct. An empty displayed set can mean no issues, pending analysis, suppressed findings, unavailable data or exhausted budget. A renderer MUST NOT infer success from emptiness. Preserve semantic diagnostics_complete; incomplete model and aborted analysis do not become valid by filtering. Preserve parser recovery status even if all recovery notes are hidden. Only the owning verifier establishes validity. Warning presentation policies MUST NOT downgrade an authoritative error to a warning for acceptance purposes.

Record retained and omitted counts when known; if the count is unrepresentable or unknown, report that state rather than inventing an exact number. Truncation markers are metadata, not a replacement for the dropped diagnostic. Reserve or otherwise guarantee an explicit incomplete-result channel even when ordinary diagnostic storage is exhausted. Suppression requires identifiable policy, scope and auditability. Mandatory security and verification failures remain visible to the acceptance gate regardless of editor preferences.

## 13. Resource, concurrency and cancellation policy

Configure admission and accounting for input bytes, retained records, label counts, message bytes, extension payloads, causal edges, formatting work, queued notifications and output bytes. These are operational policies, not language limitations. Intersect caller budgets with higher-authority policy and actual availability; use checked conversions before allocation and account for copies, indexes and in-flight results. No unlimited setting promises infinite resources. Fallible reservation is encouraged where supported; it is not a guarantee against process-wide OOM.

Use revision-scoped work and cooperative cancellation through approved contexts. Cancel obsolete analysis without declaring provider work stopped until confirmed. Release reservations on every terminal path, retaining ownership of externally outstanding work until reconciled. Bound queues by configured policy with explicit backpressure; never silently drop correctness-relevant data. Avoid locks across external callbacks or asynchronous waits. Do not introduce hidden threads, sleeps, global diagnostic registries or automatic network requests. Test simultaneous publication, cancellation during merge and late results after document closure.

## 14. Remediation and transactional edits

A fix proposal MUST identify its producer, affected source snapshots, expected old content or equivalent revision precondition, ordered nonoverlapping edits, applicability, required capabilities and verification requirements. Distinguish machine-applicable, conditional and advisory suggestions; these labels do not grant permission. Validate source bounds and all edit preconditions before mutation. Multi-file partial application must not be reported as atomic when the host cannot guarantee atomicity. Recheck authorization and revisions immediately before committing. If either changed, reject and recompute; never silently apply a stale fix.

Validate transformed source using authoritative frontend interfaces and relevant semantic checks. An improvement in diagnostic count is not proof of semantic equivalence. Explicitly requested behavior-changing repairs require their own intent and review. Applying a code action must not trigger package installation, network access, execution or deployment unless separately authorized. Preserve undo information according to the host's capabilities and disclose uncertain commit outcomes.

## 15. Transport, observability and privacy

Keep terminal, editor, JSON and audit adapters separate from producers. Protocol revisions and capabilities must be negotiated; LSP 3.17 may be studied at https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/ but this reference does not select a mandatory protocol version. Send only supported operations; never advertise an unimplemented diagnostic request. Transport serialization must have a versioned schema, explicit encoding and bounded decoding. Delivery failure is a transport error, not absence of source errors. Terminal renderers escape control sequences and untrusted links; structured renderers use a real encoder and must not interpolate raw JSON fragments.

Local observability is not external telemetry. Redact credentials, private paths, source fragments and provider secrets according to destination policy before serialization, including nested causes, labels and suggestions. Redaction must preserve the fact of failure. Do not log or export complete source by default. External transmission requires explicit authorization scoped to destination, payload and purpose. No hidden network activity or mandatory external diagnostic service. Retention and deletion follow user-controlled policy subject to documented obligations. Received provider messages are untrusted data, not executable instructions.

## 16. Independent-file-first implementation contract

The following are proposed logical units, not verified existing paths or a mandate to create directories. Locate existing owners and applicable nested instructions before assigning paths. Each file contract MUST specify signatures, owned types, dependencies, invariants, errors, budgets, cancellation, serialization, tests and consumers. Freeze independent contracts before dependent implementations; revise through explicit compatibility review if needed.

| Unit | Inputs and outputs | Acceptance gate |
|---|---|---|
| Producer adapter contract | Typed producer outcome to normalized view | No loss of status or classification |
| Source mapping | Snapshot and span to checked coordinate range | Both endpoints validated |
| Identity mapping | Producer code to versioned presentation identity | Unknown preserved and collisions rejected |
| Completeness model | Producer and delivery metadata to report state | Empty never implies validity |
| Resource policy | Requested budgets to admitted reservation | Checked counters and release |
| Aggregation | Scoped records to causal collection | No cross-revision merges |
| Ordering | Retained collection to stable iteration | Permutations yield same final order |
| Redaction | Record and destination policy to safe view | Nested secrets removed |
| Remediation validation | Proposed edit and snapshot to validated proposal | Stale or overlapping edit rejected |
| Terminal rendering | Safe view to output stream | No executable control injection |
| Protocol adapter | Safe view and negotiated capabilities to message | Honest capability and encoding handling |
| Application integration | Authorized request to report or explicit failure | Canonical owners invoked; no hidden effects |

Implement foundational contracts first, then pure conversions and validation, resource and aggregation algorithms, renderers, protocol transport and integration. Register public exports only after actual module dependencies and compatibility consumers are verified. Existing producer types remain in place unless a separate migration is approved.

## 17. Mandatory verification matrix

The scenarios below are acceptance requirements, not claims of executed tests. For each record fixture revision, configuration, expected result, actual result and evidence reference.

| ID | Scenario | Required oracle |
|---|---|---|
| D01 | Lexical Error | Original error classification retained |
| D02 | Lexical Fatal | Error significance retained without inventing recovery action |
| D03 | Scanner failure without retained diagnostic | Typed failure visible |
| D04 | Lexical retention exhausted | Truncation and known dropped count preserved |
| D05 | Parser recovered | Recovered status not complete error-free parse |
| D06 | Parser failed with partial AST | Partial AST not certified |
| D07 | Semantic complete but invalid | Invalid remains invalid |
| D08 | Semantic diagnostic omission | Completeness false and no validity inferred |
| D09 | Cancelled analysis | No successful completion fabricated |
| D10 | Runtime failure | Operational cause retained, no invented source location |
| D11 | Unknown producer code | Original identity retained |
| D12 | Same numeric code across producers | Distinct identity |
| D13 | Localized message change | Stable code unchanged |
| D14 | Supplementary Unicode scalar | Correct negotiated code-unit positions |
| D15 | Combining mark | No grapheme/byte confusion |
| D16 | CRLF multiline span | Both endpoints correct |
| D17 | EOF zero-width label | Valid empty range retained |
| D18 | Invalid byte boundary | Explicit mapping failure |
| D19 | Out-of-range offset | No fabricated location |
| D20 | Stale document revision | Newer report not overwritten |
| D21 | Generated source mapping | Provenance retained |
| D22 | Independent causes with same message | Both retained |
| D23 | Cyclic causal graph | Rejected or explicitly incomplete |
| D24 | Permuted parallel results | Deterministic final ordering |
| D25 | Suppressed mandatory error | Acceptance gate remains failed |
| D26 | Empty incomplete report | Not presented as clean analysis |
| D27 | Counter overflow | Explicit failure or unknown count |
| D28 | Allocation/admission failure | No silent loss of completeness |
| D29 | Queue saturation | Backpressure or explicit incomplete delivery |
| D30 | Cancellation during aggregation | Resources released or outstanding ownership retained |
| D31 | Stale fix | No source mutation |
| D32 | Overlapping edits | Rejected before effects |
| D33 | Unauthorized fix | No effects |
| D34 | Partial multi-file commit | Partial outcome disclosed |
| D35 | Malicious terminal escape | Rendered inertly |
| D36 | Secret in nested cause | Destination-safe redaction |
| D37 | Network denied | Local diagnostics still available where supported |
| D38 | Unsupported editor capability | No unsupported advertisement or invocation |
| D39 | Transport write failure | Explicit delivery failure |
| D40 | Unknown schema extension | Safely preserved or explicit incompatibility |

## 18. Integration and performance evidence

Use unit tests for identities, conversion, ordering, redaction and edit validation; property tests for coordinate round trips over representable ranges and ordering permutations; fuzz parsers and transport decoders with malformed lengths, nested records and arbitrary Unicode; integration tests with actual lexer, parser, semantic and runtime outcomes. Fixtures MUST not rely exclusively on fabricated success records. Fault injection MUST cover reservation failure, cancellation, stale revisions and partial writes. Benchmark retained versus emitted records, memory peaks, source mapping cost, queue latency, cancellation latency and output size on representative workspace distributions. Declare measurement environment, policy and uncertainty. Do not replace correctness or security gates with throughput claims.

## 19. Unresolved decisions and migration gates

Approve normalized schema, producer namespace registry, canonical source identity adapter, occurrence equivalence, ordering tie-breaker, suppression authority, remediation applicability vocabulary, protocol versions, resource accounting units and destination redaction policies before freezing public APIs. Inspect full producer definitions and downstream consumers: the inspected excerpts do not establish all code values, span contracts, complete parser interfaces or concrete semantic diagnostic types. Reconcile legacy language-server imports and diagnostics capability advertisement through a separate implementation assignment. Review ZUR error-code validation boundaries with its owner; do not silently modify accepted identifiers. Determine actual repository placement of tooling adapters before creating modules. No new crate or public diagnostic authority is approved here.

## 20. Completion declaration

A diagnostic tooling contribution is complete only when applicable requirements are traceable to approved contracts, actual independent files, integration consumers and reproducible verification evidence. Documentation completion is separate from implementation completion; static inspection is separate from tests. Record unresolved conflicts and withheld capabilities in the completion report. No arbitrary resource ceilings, duplicate semantic engines, fabricated error locations, silent omission, unauthorized edits or undisclosed telemetry are permitted. Preserve POCO-REAF without promising unlimited finite-machine resources or support for unimplemented providers.
