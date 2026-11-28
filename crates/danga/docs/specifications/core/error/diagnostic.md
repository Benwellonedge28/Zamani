# Diagnostic — implementation specification

Status: normative proposal for review. Baseline: ../../../DANGA-MASTER-DESIGN.md. Revision 0.2; sections 8–14 supersede conflicting earlier sketches.

## 1. Ownership
Source: `crates/danga/src/core/error/diagnostic.rs`. Structured human-facing diagnostic independent of terminal rendering. This module owns the value contract, not persistence, network access or orchestration.

## 2. Public interface
The following signatures are normative interface sketches (not implementation code). Accessors return borrowed fields unless the field is Copy. Fields are private; constructors enforce invariants.

```text
Diagnostic::new(code: ErrorKind, severity: Severity, message: String) -> Self; add_note(&mut self, note: String); add_span(&mut self, span: SourceSpan) -> DangaResult<()>
```

Implement only traits consistent with the stated semantics; do not derive ordering or equality where it would contradict the contract.

## 3. Processing and invariants
Severity enum Info, Warning, Error; span uses logical source identifier and half-open UTF-8 byte offsets, start <= end; source boundary validation by producer with source bytes. Notes retain insertion order. No ANSI or localization logic in model; renderers escape control characters.

## 4. Dependencies and integration
Consumers: compiler adapter, CLI, API. Core may depend on standard library and explicitly reviewed foundational dependencies only. No dependency on CLI, registry transport, compiler adapter, database or application layer. Use sibling core types named in the interface; module declarations and re-exports belong to parent mod.rs. External input is validated before exposing a constructed value. No global mutable state.

## 5. Failure, resources and security
Fallible interfaces return DangaResult; invalid input uses core.invalid_input, representation overflow core.overflow, unsupported required semantics core.unsupported, resource denial core.resource_exhausted. No panic on malformed external input. Operations that allocate or decode untrusted variable-size data must be admitted by caller resource policy before invocation; streaming callers enforce cumulative budgets and cancellation at boundaries. No arbitrary operational ceilings, implicit network, telemetry or credential capture. Immutable values are shareable when their fields are Send + Sync; mutable operations require exclusive access. Pure value operations do not own cancellation or retry loops.

## 6. Encoding and compatibility
Persistent consumers use versioned schemas, explicit field order and canonicalization; never persist Rust memory layout or std Hash output. Unknown required semantics fail closed; unknown optional metadata is preserved where the schema permits. Changes to identity or canonical bytes require a new schema version and migration plan. No implicit normalization beyond the rules in section 3.

## 7. Verification and acceptance
Required cases: inverted span rejected; zero-length span valid; rendering cannot inject terminal controls. For each applicable constructor test valid, invalid and boundary inputs. For comparable values test equality/hash consistency and ordering laws; for encoded values test deterministic round trips and malformed input rejection. Exercise resource denial at the decoding boundary and verify no state publication after failure. Run unit tests and consumer integration tests in debug and release. Acceptance requires all named cases to pass, no unsafe code in this module, and no forbidden dependencies. Review public signatures against sibling contracts before implementation.

## 8. Normative representation and API

Private fields unless enum variants; specification notation only.

```text
Severity = Info | Warning | Error
SourceSpan { source:String, start:u64, end:u64 }
SourceSpan::new(source:String,start:u64,end:u64)->DangaResult<Self>
source(&self)->&str; start(&self)->u64; end(&self)->u64
validate_against(&self,source:&str)->DangaResult<()>
Diagnostic { code:ErrorKind,severity:Severity,message:String,notes:Vec<String>,spans:Vec<SourceSpan> }
new(code:ErrorKind,severity:Severity,message:String)->Self
add_note(&mut self,note:String)
add_span(&mut self,span:SourceSpan)->DangaResult<()>
code(&self)->&ErrorKind; severity(&self)->Severity; message(&self)->&str
notes(&self)->&[String]; spans(&self)->&[SourceSpan]
```

Source identifier is nonempty logical identifier without control characters; producer must ensure it is not an absolute path or secret. Constructor checks start<=end. validate_against converts offsets to usize with checked conversion, checks end<=source byte length and both offsets at UTF-8 character boundaries. Empty spans valid including EOF. Producer resolves logical source ID to exact source snapshot before validation; this method cannot verify source identity by itself. add_span checks structural validity and reserves storage before append where recoverable; actual source boundary validation remains producer obligation. Notes and spans retain insertion order. Severity is descriptive, not process exit code. No terminal styling, localization or source loading in model.

## 9. Processing and consumer integration

Compiler adapters translate external diagnostics into logical source IDs and byte offsets; line/column conversions use exact snapshot and explicit coordinate convention. Unavailable source permits structural span only, not claim of verified bounds. Messages and notes must be reviewed public or redacted before construction. Renderer escapes control characters, applies localization and selects output format. Caller admits aggregate notes/spans and message bytes; add_note infallible interface requires preadmission, allocator abort not recoverable.

## 10. Canonical encoding and compatibility

Domain danga.diagnostic v1: code byte field, severity one-byte field (0 Info,1 Warning,2 Error), message field, note count u128 and note fields, span count u128 and each source field plus start/end as 8-byte BE fields. Unknown severity fails core.unsupported. Reject malformed UTF-8, invalid spans and trailing bytes in standalone decoder. Preserve insertion order.

Use CanonicalWriter header: domain length u128 BE, domain bytes, version u32 BE. Byte fields use u128 BE length; write_u128 is fixed 16-byte BE. Schema-specific raw key ordering is explicit. Reject unsupported required revisions and trailing bytes in standalone records. Never serialize Rust memory layout or standard Hash output. Partial sink failure invalidates staged output. Changes require explicit schema revision and migration.

## 11. Resource and failure contract

Caller admits variable-size input, aggregate allocation and traversal before processing; use checked arithmetic and fallible reservation where supported. No arbitrary operational limits. Fixed representation constraints are not quotas. No global mutable state or implicit network/telemetry. Immutable values shareable when fields Send+Sync; mutation exclusive. No recursive error construction on invalid error code. Allocation failure outside recoverable interfaces remains platform limitation.

| Condition | Outcome |
|---|---|
| Invalid external syntax or invariant | core.invalid_input; reject before publication |
| Representation overflow | core.overflow; no truncation |
| Admission denial | core.resource_exhausted; preserve previous valid state |
| Cancellation | core.cancelled; no generic IO substitution |
| Unsupported required revision | core.unsupported; no silent fallback |
| Sink failure | core.io; discard partial encoding |

Only applicable conditions belong to this module; consumer owns IO, retry and policy. Error reporting is best effort under allocation exhaustion.

## 12. Concrete acceptance vectors

D01: on é, 0..2 valid, 0..1 invalid, 2..1 invalid, 2..2 valid. D02: end beyond source fails; oversized offset fails checked conversion on applicable platforms. D03: notes and spans preserve insertion order. D04: renderer neutralizes ESC and newline injection. D05: unknown severity rejected; malformed span does not append. D06: source snapshot mismatch rejected by adapter.

Assert exact codes and values, not only successful execution. Exercise malformed input, deterministic encoding, injected budgets and sink failures. Run debug/release tests; use property tests for applicable equality/ordering laws. Verify renderer and transport integration separately with secret fixtures and control characters.

## 13. Dependency and integration gate

Safe Rust only. ErrorKind trusted constructors break the runtime validation cycle with DangaError; Rust module references may be mutually declared but initialization must not recurse. Parent exports and existing identity/model callers must agree on stable codes. No dependency on CLI, compiler, registry, storage or renderer. Consumer public-field policies and transport schemas require review before integration.

## 14. Acceptance evidence

Map each named vector to a test, verify public signatures and document unresolved consumer prerequisites. No claim that implementation or tests already exist.
