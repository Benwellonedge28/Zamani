# ErrorKind — implementation specification

Status: normative proposal for review. Baseline: ../../../DANGA-MASTER-DESIGN.md. Revision 0.2; sections 8–14 supersede conflicting earlier sketches.

## 1. Ownership
Source: `crates/danga/src/core/error/kind.rs`. Stable machine-readable failure classification. This module owns the value contract, not persistence, network access or orchestration.

## 2. Public interface
The following signatures are normative interface sketches (not implementation code). Accessors return borrowed fields unless the field is Copy. Fields are private; constructors enforce invariants.

```text
ErrorKind::new(code: String) -> DangaResult<Self>; code(&self) -> &str
```

Implement only traits consistent with the stated semantics; do not derive ordering or equality where it would contradict the contract.

## 3. Processing and invariants
Use namespaced ASCII codes; reserve core.invalid_input, core.overflow, core.resource_exhausted, core.cancelled, core.unsupported, core.integrity, core.conflict, core.io, core.internal. Construction validation must use an internal trusted invalid-input constructor to avoid recursion. Unknown codes remain representable.

## 4. Dependencies and integration
Consumers: all subsystems, CLI mapping. Core may depend on standard library and explicitly reviewed foundational dependencies only. No dependency on CLI, registry transport, compiler adapter, database or application layer. Use sibling core types named in the interface; module declarations and re-exports belong to parent mod.rs. External input is validated before exposing a constructed value. No global mutable state.

## 5. Failure, resources and security
Fallible interfaces return DangaResult; invalid input uses core.invalid_input, representation overflow core.overflow, unsupported required semantics core.unsupported, resource denial core.resource_exhausted. No panic on malformed external input. Operations that allocate or decode untrusted variable-size data must be admitted by caller resource policy before invocation; streaming callers enforce cumulative budgets and cancellation at boundaries. No arbitrary operational ceilings, implicit network, telemetry or credential capture. Immutable values are shareable when their fields are Send + Sync; mutable operations require exclusive access. Pure value operations do not own cancellation or retry loops.

## 6. Encoding and compatibility
Persistent consumers use versioned schemas, explicit field order and canonicalization; never persist Rust memory layout or std Hash output. Unknown required semantics fail closed; unknown optional metadata is preserved where the schema permits. Changes to identity or canonical bytes require a new schema version and migration plan. No implicit normalization beyond the rules in section 3.

## 7. Verification and acceptance
Required cases: invalid code rejected without recursion; unknown code round trips; no localized strings used as identifiers. For each applicable constructor test valid, invalid and boundary inputs. For comparable values test equality/hash consistency and ordering laws; for encoded values test deterministic round trips and malformed input rejection. Exercise resource denial at the decoding boundary and verify no state publication after failure. Run unit tests and consumer integration tests in debug and release. Acceptance requires all named cases to pass, no unsafe code in this module, and no forbidden dependencies. Review public signatures against sibling contracts before implementation.

## 8. Normative representation and API

Private fields unless enum variants; specification notation only.

```text
ErrorKind { code: Cow<'static,str> }
new(code:String)->DangaResult<Self>
code(&self)->&str
invalid_input()->Self; overflow()->Self; resource_exhausted()->Self
cancelled()->Self; unsupported()->Self; integrity()->Self
conflict()->Self; io()->Self; internal()->Self
```

Codes contain at least two dot-separated segments, each matching ASCII [a-z][a-z0-9_]*. Scan once without allocating; reject empty segments, uppercase, non-ASCII and whitespace. Move validated owned String into Cow::Owned; built-ins use Cow::Borrowed trusted static literals. Invalid construction returns DangaError::new(ErrorKind::invalid_input(), public fixed message), never recursively calls new. Eq, Ord and Hash compare code bytes regardless of storage variant. Clone, Debug, Display and Send+Sync required. No numeric ordinal or localized text as identity.

## 9. Processing and consumer integration

| Code | Meaning |
|---|---|
| core.invalid_input | Malformed or invalid caller input |
| core.overflow | Arithmetic or representation cannot fit |
| core.resource_exhausted | Explicit resource admission denied |
| core.cancelled | Cancellation observed |
| core.unsupported | Required semantics unavailable |
| core.integrity | Verification mismatch or corrupt trusted state |
| core.conflict | Incompatible existing state or identity collision |
| core.io | External input/output failure |
| core.internal | Unexpected internal invariant failure |

Classification is independent of severity, retryability and exit status. Consumer policy decides those separately. Unknown valid codes remain representable and are treated as generic failure by consumers without registered mapping. Reserve core namespace for foundational taxonomy; extension ownership belongs to registry. Never reuse a published code for different semantics.

## 10. Canonical encoding and compatibility

Domain danga.error-kind v1; one length-delimited ASCII code field. Embedded error/diagnostic schemas write code bytes directly, without nested header. Decode through new; unknown valid code survives.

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

K01: core.invalid_input accepted; Core.x, core..x, x, core.1x and core.x newline rejected. K02: all nine trusted constructors produce distinct exact codes; invalid construction terminates without recursion. K03: owned and borrowed same code compare/hash equally. K04: vendor.future round trips unchanged; unknown code maps to generic failure. K05: changing localization never changes code.

Assert exact codes and values, not only successful execution. Exercise malformed input, deterministic encoding, injected budgets and sink failures. Run debug/release tests; use property tests for applicable equality/ordering laws. Verify renderer and transport integration separately with secret fixtures and control characters.

## 13. Dependency and integration gate

Safe Rust only. ErrorKind trusted constructors break the runtime validation cycle with DangaError; Rust module references may be mutually declared but initialization must not recurse. Parent exports and existing identity/model callers must agree on stable codes. No dependency on CLI, compiler, registry, storage or renderer. Consumer public-field policies and transport schemas require review before integration.

## 14. Acceptance evidence

Map each named vector to a test, verify public signatures and document unresolved consumer prerequisites. No claim that implementation or tests already exist.
