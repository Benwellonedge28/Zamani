# ErrorContext — implementation specification

Status: normative proposal for review. Baseline: ../../../DANGA-MASTER-DESIGN.md. Revision 0.2; sections 8–14 supersede conflicting earlier sketches.

## 1. Ownership
Source: `crates/danga/src/core/error/context.rs`. Structured nonsecret failure context. This module owns the value contract, not persistence, network access or orchestration.

## 2. Public interface
The following signatures are normative interface sketches (not implementation code). Accessors return borrowed fields unless the field is Copy. Fields are private; constructors enforce invariants.

```text
ErrorContext::new(operation: String) -> Self; with_field(self, key: String, value: String) -> DangaResult<Self>
```

Implement only traits consistent with the stated semantics; do not derive ordering or equality where it would contradict the contract.

## 3. Processing and invariants
Store operation and ordered allowlisted public fields; reject credential-bearing keys and require caller to classify values as safe before insertion. Never capture environment, command arguments or absolute paths automatically. Context order stable; duplicate keys explicitly replace.

## 4. Dependencies and integration
Consumers: error result, diagnostics, observability. Core may depend on standard library and explicitly reviewed foundational dependencies only. No dependency on CLI, registry transport, compiler adapter, database or application layer. Use sibling core types named in the interface; module declarations and re-exports belong to parent mod.rs. External input is validated before exposing a constructed value. No global mutable state.

## 5. Failure, resources and security
Fallible interfaces return DangaResult; invalid input uses core.invalid_input, representation overflow core.overflow, unsupported required semantics core.unsupported, resource denial core.resource_exhausted. No panic on malformed external input. Operations that allocate or decode untrusted variable-size data must be admitted by caller resource policy before invocation; streaming callers enforce cumulative budgets and cancellation at boundaries. No arbitrary operational ceilings, implicit network, telemetry or credential capture. Immutable values are shareable when their fields are Send + Sync; mutable operations require exclusive access. Pure value operations do not own cancellation or retry loops.

## 6. Encoding and compatibility
Persistent consumers use versioned schemas, explicit field order and canonicalization; never persist Rust memory layout or std Hash output. Unknown required semantics fail closed; unknown optional metadata is preserved where the schema permits. Changes to identity or canonical bytes require a new schema version and migration plan. No implicit normalization beyond the rules in section 3.

## 7. Verification and acceptance
Required cases: secret fields rejected; context order deterministic; adding context retains original failure code. For each applicable constructor test valid, invalid and boundary inputs. For comparable values test equality/hash consistency and ordering laws; for encoded values test deterministic round trips and malformed input rejection. Exercise resource denial at the decoding boundary and verify no state publication after failure. Run unit tests and consumer integration tests in debug and release. Acceptance requires all named cases to pass, no unsafe code in this module, and no forbidden dependencies. Review public signatures against sibling contracts before implementation.

## 8. Normative representation and API

Private fields unless enum variants; specification notation only.

```text
PublicContextValue(String)
PublicContextValue::from_reviewed_public(value:String)->Self
ErrorContext { operation:String, fields:BTreeMap<String,String> }
new(operation:String)->Self
with_field(self,key:String,value:PublicContextValue)->DangaResult<Self>
try_insert(&mut self,key:String,value:PublicContextValue)->DangaResult<Option<String>>
operation(&self)->&str
fields(&self)->&BTreeMap<String,String>
```

The typed public-value parameter supersedes the raw String parameter in section 2. It records caller classification, not proof of redaction. Operation is a caller-defined public label; never raw command or user data. Default allowed keys: operation_id, subsystem, phase, reason_code, logical_resource_id. To support future subsystems without changing core, add try_insert_with_policy(&mut self,key:String,value:PublicContextValue,policy:&dyn PublicFieldPolicy)->DangaResult<Option<String>>, where PublicFieldPolicy::allows(&self,key:&str)->bool. Extension keys use namespaced ErrorKind grammar; policy may admit only reviewed public fields, never credentials. Reject all other keys before mutation. Duplicate insertion explicitly replaces and returns previous value. try_insert preserves original context on validation failure; consuming with_field may discard context on error, so callers needing preservation use try_insert. No automatic capture of environment, args, paths, URLs or external error strings.

## 9. Processing and consumer integration

Classify values at subsystem boundary before constructing wrapper; redact or omit secrets and personal data. Allowlist keys alone cannot prevent secret leakage in values. Renderer escapes control characters, including terminal escapes and line breaks, for its output context. Debug must not print unreviewed inputs. Context enrichment failure must not replace original DangaError; use try_insert on a staged context and attach only on success. No automatic telemetry.

## 10. Canonical encoding and compatibility

Domain danga.error-context v1: operation byte field, field count write_u128, then key/value byte fields sorted by raw UTF-8 key bytes. Decode rejects duplicates and noncanonical order, applies same public-field policy and trust review before publication. Remote input is not trusted merely because it uses this schema.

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

C01: reviewed phase=resolve accepted; password rejected; extension key rejected without policy. C02: duplicate phase replaces and returns old value. C03: invalid insertion leaves map unchanged. C04: insertion permutations produce identical bytes. C05: raw ESC and newline rendered inert; no secret fixture appears in output. C06: failed enrichment preserves original failure code and message.

Assert exact codes and values, not only successful execution. Exercise malformed input, deterministic encoding, injected budgets and sink failures. Run debug/release tests; use property tests for applicable equality/ordering laws. Verify renderer and transport integration separately with secret fixtures and control characters.

## 13. Dependency and integration gate

Safe Rust only. ErrorKind trusted constructors break the runtime validation cycle with DangaError; Rust module references may be mutually declared but initialization must not recurse. Parent exports and existing identity/model callers must agree on stable codes. No dependency on CLI, compiler, registry, storage or renderer. Consumer public-field policies and transport schemas require review before integration.

## 14. Acceptance evidence

Map each named vector to a test, verify public signatures and document unresolved consumer prerequisites. No claim that implementation or tests already exist.
