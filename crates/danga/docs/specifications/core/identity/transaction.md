# TransactionId — implementation specification

Status: normative proposal for review. Baseline: ../../../DANGA-MASTER-DESIGN.md. Revision 0.2; sections 8–14 refine earlier sketches.

## 1. Ownership
Source: `crates/danga/src/core/identity/transaction.rs`. Stable identifier for one durable mutation transaction. This module owns the value contract, not persistence, network access or orchestration.

## 2. Public interface
The following signatures are normative interface sketches (not implementation code). Accessors return borrowed fields unless the field is Copy. Fields are private; constructors enforce invariants.

```text
TransactionId::from_bytes([u8; 32]) -> Self; as_bytes(&self) -> &[u8; 32]
```

Identity values implement Clone, Debug, Eq, Hash and Ord consistently over their canonical fields. Debug must not include credentials.

## 3. Processing and invariants
Allocate before journal prepare using injected entropy; retain across recovery and idempotent retry. Distinct logical mutation receives fresh ID. Journal must reject reuse with different intent.

## 4. Dependencies and integration
Consumers: transaction journal, recovery. Core may depend on standard library and explicitly reviewed foundational dependencies only. No dependency on CLI, registry transport, compiler adapter, database or application layer. Use sibling core types named in the interface; module declarations and re-exports belong to parent mod.rs. External input is validated before exposing a constructed value. No global mutable state.

## 5. Failure, resources and security
Fallible interfaces return DangaResult; invalid input uses core.invalid_input, representation overflow core.overflow, unsupported required semantics core.unsupported, resource denial core.resource_exhausted. No panic on malformed external input. Operations that allocate or decode untrusted variable-size data must be admitted by caller resource policy before invocation; streaming callers enforce cumulative budgets and cancellation at boundaries. No arbitrary operational ceilings, implicit network, telemetry or credential capture. Immutable values are shareable when their fields are Send + Sync; mutable operations require exclusive access. Pure value operations do not own cancellation or retry loops.

## 6. Encoding and compatibility
Persistent consumers use versioned schemas, explicit field order and canonicalization; never persist Rust memory layout or std Hash output. Unknown required semantics fail closed; unknown optional metadata is preserved where the schema permits. Changes to identity or canonical bytes require a new schema version and migration plan. No implicit normalization beyond the rules in section 3.

## 7. Verification and acceptance
Required cases: replay retains ID; mismatched intent rejected by journal; distinct transaction does not alias. For each applicable constructor test valid, invalid and boundary inputs. For comparable values test equality/hash consistency and ordering laws; for encoded values test deterministic round trips and malformed input rejection. Exercise resource denial at the decoding boundary and verify no state publication after failure. Run unit tests and consumer integration tests in debug and release. Acceptance requires all named cases to pass, no unsafe code in this module, and no forbidden dependencies. Review public signatures against sibling contracts before implementation.

## 8. Normative representation and public API

Private fields; contract notation, not source implementation.

```text
TransactionId([u8;32])
from_bytes(bytes:[u8;32])->Self; as_bytes(&self)->&[u8;32]; parse_hex(input:&str)->DangaResult<Self>; to_hex(&self)->String
```

Implement Clone, Debug, Eq, PartialEq, Ord, PartialOrd and Hash over the same identity fields. No cross-type conversions. Debug contains only public identity data. ProjectId hex grammar; separate domain danga.transaction-id v1. All patterns valid; compare raw bytes. No conversion from RunId or ProjectId. Identity equality is not intent equality.

## 9. Integration algorithm and ownership

Journal binds ID to canonical intent digest before effects. Same ID and intent resumes or returns recorded outcome; different intent core.conflict. Recovery retains ID; never allocate replacement for existing transaction. Entropy failure core.io. Durable transitions and fsync belong to transaction subsystem.

## 10. Canonical encoding procedure

Use core/validation/canonicalization.rs writer contract: domain byte length as unsigned 128-bit big endian, domain UTF-8 bytes, schema version as unsigned 32-bit big endian; each specified byte field is preceded by its unsigned 128-bit big-endian byte length. Write fields in section 8 order. No implicit Unicode normalization, locale or platform path conversion. Digest values use algorithm text and raw digest bytes, not display string. A failed write invalidates the output; caller must discard staged bytes or incomplete hash. Domain/version changes require explicit migration, never reinterpret old IDs.

## 11. Resource, concurrency and security contract

Fixed-size values require no policy allocation or cancellation. Variable-size input is admitted by caller budget before parsing or allocation; use checked accounting and fallible reservation where supported. No arbitrary operational ceiling. Immutable values are Send + Sync when constituent types are; no global state or locks in identity module. Entropy, filesystem mutation, provider verification and cancellation belong to consumers. Identity is not authorization. No credentials in canonical fields or diagnostic output. Allocation failure outside recoverable allocator interfaces is a platform limitation.

## 12. Failure and publication matrix

| Condition | Required outcome |
|---|---|
| Malformed external representation | core.invalid_input; no constructed value |
| Caller budget denial | core.resource_exhausted; no publication |
| Unsupported required encoding revision | core.unsupported; no fallback |
| Sink write failure | core.io; discard partial output |
| Identity conflict or integrity failure | Consumer returns specific code in section 9; preserve existing durable state |

## 13. Concrete verification vectors

Crash after prepare retains ID; repeated intent does not duplicate effects; changed intent rejected; malformed hex fails; recovery after commit returns recorded outcome.

Assert exact expected values and stable error codes. Property tests verify Eq/Ord/Hash consistency and deterministic canonical bytes across platforms. Inject sink failures at each byte boundary and ensure no partial digest publication. Consumer tests exercise failure before and after durable publication. Test malformed input without panics in debug and release. No real network or entropy dependency in deterministic tests.

## 14. Implementation gate

Require Safe Rust, parent module export review, sibling Digest/Version/ErrorKind/CanonicalWriter contracts where applicable, and named tests for every vector above. Consumer descriptor and persistence schemas must be ratified before end-to-end integration; this document does not invent their unspecified fields or claim implementation exists. No forbidden dependencies or hidden defaults.
