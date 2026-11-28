# DangaError and DangaResult — implementation specification

Status: normative proposal for review. Baseline: ../../../DANGA-MASTER-DESIGN.md. Revision 0.2; sections 8–14 supersede conflicting earlier sketches.

## 1. Ownership
Source: `crates/danga/src/core/error/result.rs`. Common fallible interface and error propagation. This module owns the value contract, not persistence, network access or orchestration.

## 2. Public interface
The following signatures are normative interface sketches (not implementation code). Accessors return borrowed fields unless the field is Copy. Fields are private; constructors enforce invariants.

```text
type DangaResult<T> = Result<T, DangaError>; DangaError::new(kind: ErrorKind, message: String) -> Self; with_context(self, context: ErrorContext) -> Self; kind(&self) -> &ErrorKind
```

Implement only traits consistent with the stated semantics; do not derive ordering or equality where it would contradict the contract.

## 3. Processing and invariants
Implement std::error::Error and Display; retain stable code and safe message, ordered context chain, optional boxed Send+Sync source only if safe to expose. No panic for expected failures. Map external errors explicitly and preserve cancellation classification. Avoid blanket From conversions losing semantics.

## 4. Dependencies and integration
Consumers: all fallible core and subsystem interfaces. Core may depend on standard library and explicitly reviewed foundational dependencies only. No dependency on CLI, registry transport, compiler adapter, database or application layer. Use sibling core types named in the interface; module declarations and re-exports belong to parent mod.rs. External input is validated before exposing a constructed value. No global mutable state.

## 5. Failure, resources and security
Fallible interfaces return DangaResult; invalid input uses core.invalid_input, representation overflow core.overflow, unsupported required semantics core.unsupported, resource denial core.resource_exhausted. No panic on malformed external input. Operations that allocate or decode untrusted variable-size data must be admitted by caller resource policy before invocation; streaming callers enforce cumulative budgets and cancellation at boundaries. No arbitrary operational ceilings, implicit network, telemetry or credential capture. Immutable values are shareable when their fields are Send + Sync; mutable operations require exclusive access. Pure value operations do not own cancellation or retry loops.

## 6. Encoding and compatibility
Persistent consumers use versioned schemas, explicit field order and canonicalization; never persist Rust memory layout or std Hash output. Unknown required semantics fail closed; unknown optional metadata is preserved where the schema permits. Changes to identity or canonical bytes require a new schema version and migration plan. No implicit normalization beyond the rules in section 3.

## 7. Verification and acceptance
Required cases: context preserves code; Display excludes secrets; source chain retained when safe; cancellation distinguishable from IO. For each applicable constructor test valid, invalid and boundary inputs. For comparable values test equality/hash consistency and ordering laws; for encoded values test deterministic round trips and malformed input rejection. Exercise resource denial at the decoding boundary and verify no state publication after failure. Run unit tests and consumer integration tests in debug and release. Acceptance requires all named cases to pass, no unsafe code in this module, and no forbidden dependencies. Review public signatures against sibling contracts before implementation.

## 8. Normative representation and API

Private fields unless enum variants; specification notation only.

```text
type DangaResult<T> = Result<T,DangaError>
DangaError { kind:ErrorKind,message:String,contexts:Vec<ErrorContext>,source:Option<Box<dyn std::error::Error+Send+Sync+'static>> }
new(kind:ErrorKind,message:String)->Self
with_context(self,context:ErrorContext)->Self
kind(&self)->&ErrorKind; message(&self)->&str; contexts(&self)->&[ErrorContext]
with_public_source(self,source:Box<dyn std::error::Error+Send+Sync+'static>)->Self
```

Implement Display as stable code, colon, space, public message. Debug emits code, public message and reviewed contexts but omits source object. Error::source returns only explicitly reviewed public source; review must cover its entire exposed chain, Display and Debug. Never attach raw external errors by default. Source replacement is explicit; context append order inner-to-outer. No Clone/Eq/Ord requirement for DangaError. Send+Sync required. Message classification is caller responsibility; renderer still escapes controls. No blanket From<io::Error> or other lossy conversions. Use explicit operation-specific mapping; preserve cancellation, resource denial and integrity classification.

## 9. Processing and consumer integration

At boundary, classify external failure, select stable kind, construct public message without raw error interpolation, optionally attach reviewed source, then propagate via ?. Add public context only after successful enrichment. Preserve original failure on enrichment failure. Cleanup failure must not silently replace primary error; owning subsystem records secondary failure through reviewed diagnostics or explicit aggregate result. Retry policy external. Error construction may allocate; allocator abort is not promised recoverable. No panic for expected failure.

## 10. Canonical encoding and compatibility

Domain danga.error v1: code and public message byte fields, context count write_u128, each context as length-delimited complete danga.error-context v1 encoding. Source object never serialized. Decode reconstructs source=None, validates context policy and public classification before exposure. Unknown valid kind preserved. Wire errors are untrusted and cannot grant retry or authorization.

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

R01: Display exact core.cancelled: operation cancelled; cancellation distinct from IO. R02: context append preserves code/message and order. R03: reviewed source accessible via Error::source; default source None; Debug omits source. R04: external secret fixture not present in mapped error. R05: wire roundtrip preserves public fields but not source. R06: compile-time Send+Sync assertion; invalid ErrorKind constructor does not recurse. R07: cleanup failure does not replace primary failure.

Assert exact codes and values, not only successful execution. Exercise malformed input, deterministic encoding, injected budgets and sink failures. Run debug/release tests; use property tests for applicable equality/ordering laws. Verify renderer and transport integration separately with secret fixtures and control characters.

## 13. Dependency and integration gate

Safe Rust only. ErrorKind trusted constructors break the runtime validation cycle with DangaError; Rust module references may be mutually declared but initialization must not recurse. Parent exports and existing identity/model callers must agree on stable codes. No dependency on CLI, compiler, registry, storage or renderer. Consumer public-field policies and transport schemas require review before integration.

## 14. Acceptance evidence

Map each named vector to a test, verify public signatures and document unresolved consumer prerequisites. No claim that implementation or tests already exist.
