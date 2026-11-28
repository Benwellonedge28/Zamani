# ByteCount and DurationNanos — implementation specification

Status: normative proposal for review. Baseline: ../../../DANGA-MASTER-DESIGN.md. Revision 0.2; sections 8–14 refine and supersede conflicting earlier sketches.

## 1. Ownership
Source: `crates/danga/src/core/model/units.rs`. Dimension-safe resource quantities. This module owns the value contract, not persistence, network access or orchestration.

## 2. Public interface
The following signatures are normative interface sketches (not implementation code). Accessors return borrowed fields unless the field is Copy. Fields are private; constructors enforce invariants.

```text
ByteCount::new(u128) -> Self; DurationNanos::new(u128) -> Self; checked_add(self, rhs: Self) -> DangaResult<Self>; checked_mul(self, factor: u128) -> DangaResult<Self>
```

Implement only traits consistent with the stated semantics; do not derive ordering or equality where it would contradict the contract.

## 3. Processing and invariants
Use integer bytes and nanoseconds; checked arithmetic and explicit conversions; reject fractional quantities unless caller supplies rounding policy. Representation overflow is error, not operational limit. Never mix dimensions or silently saturate.

## 4. Dependencies and integration
Consumers: resource budgets, metrics, scheduling. Core may depend on standard library and explicitly reviewed foundational dependencies only. No dependency on CLI, registry transport, compiler adapter, database or application layer. Use sibling core types named in the interface; module declarations and re-exports belong to parent mod.rs. External input is validated before exposing a constructed value. No global mutable state.

## 5. Failure, resources and security
Fallible interfaces return DangaResult; invalid input uses core.invalid_input, representation overflow core.overflow, unsupported required semantics core.unsupported, resource denial core.resource_exhausted. No panic on malformed external input. Operations that allocate or decode untrusted variable-size data must be admitted by caller resource policy before invocation; streaming callers enforce cumulative budgets and cancellation at boundaries. No arbitrary operational ceilings, implicit network, telemetry or credential capture. Immutable values are shareable when their fields are Send + Sync; mutable operations require exclusive access. Pure value operations do not own cancellation or retry loops.

## 6. Encoding and compatibility
Persistent consumers use versioned schemas, explicit field order and canonicalization; never persist Rust memory layout or std Hash output. Unknown required semantics fail closed; unknown optional metadata is preserved where the schema permits. Changes to identity or canonical bytes require a new schema version and migration plan. No implicit normalization beyond the rules in section 3.

## 7. Verification and acceptance
Required cases: overflow fails; zero valid; conversion round trips; dimensions cannot be added at compile time. For each applicable constructor test valid, invalid and boundary inputs. For comparable values test equality/hash consistency and ordering laws; for encoded values test deterministic round trips and malformed input rejection. Exercise resource denial at the decoding boundary and verify no state publication after failure. Run unit tests and consumer integration tests in debug and release. Acceptance requires all named cases to pass, no unsafe code in this module, and no forbidden dependencies. Review public signatures against sibling contracts before implementation.

## 8. Normative representation and public API

Private fields unless explicitly identified as enum variants. Contract notation, not implementation source.

```text
ByteCount(u128); DurationNanos(u128)
For each type: new(value:u128)->Self; get(self)->u128; checked_add(self,rhs:Self)->DangaResult<Self>; checked_sub(self,rhs:Self)->DangaResult<Self>; checked_mul(self,factor:u128)->DangaResult<Self>; try_usize(self)->DangaResult<usize>
```

Use checked primitive arithmetic; underflow/overflow core.overflow. No wrapping or saturating operators or implicit dimension conversion. Derive Copy, Clone, Eq, Ord, Hash, Debug. Conversion to usize uses checked TryFrom. Duration conversion to std::time::Duration, if provided by adapter, divides by 1e9 and checks seconds fit u64; never truncates. Fixed width is representation not operational quota.

## 9. Canonical encoding and consumer integration

Domains danga.bytes and danga.duration-nanos v1, each one write_u128 field. Resource manager owns admission, reservations and release; None means unspecified budget, not numeric sentinel. No default maximum, and no implicit conversion of duration to wall timestamp.

CanonicalWriter header is domain length as u128 big endian, domain bytes, version u32 big endian. write_bytes emits u128 big-endian length then bytes; write_u128 emits fixed 16 bytes. Never serialize native memory layout or standard Hash output. Reject unsupported required schema versions; migration must be explicit. Partial sink failure invalidates output and caller discards staged bytes or incomplete digest.

## 10. Resource and concurrency contract

No arbitrary operational ceilings. Variable-size parsing and encoding must be admitted by caller resource policy before allocation; checked size accounting and fallible reservation where supported. Cancellation is checked at streaming or traversal boundaries by caller or codec. Fixed-size pure operations need no cancellation or resource allocation. No global mutable state; immutable values shareable when fields are Send + Sync, mutations require exclusive access. Platform allocator abort is not a promised recoverable error. No implicit network, telemetry or external service.

## 11. Failure matrix

| Condition | Required result |
|---|---|
| Invalid external syntax or invariant | core.invalid_input, no constructed value |
| Arithmetic or representation overflow | core.overflow, no truncation |
| Admission denied | core.resource_exhausted, no publication |
| Cancellation at processing boundary | core.cancelled, discard partial result |
| Unsupported required semantics | core.unsupported, no fallback |
| Sink failure | core.io, discard incomplete encoding |

Only applicable conditions need implementation in this value module; provider, storage and policy failures belong to their owning consumers. No silent retry. Failed mutation preserves previous valid state.

## 12. Concrete acceptance vectors

0 valid; u128::MAX+1 and 0-1 fail; 3*4=12; usize overflow fails on platforms where applicable; compile-fail mixing dimensions; canonical value 1 is fifteen zero bytes then 01 after header.

Assert exact values and stable error codes. For comparable types verify Eq/Ord/Hash consistency and ordering laws. For encodings verify golden bytes and round trips across platforms, malformed/truncated input and failure injection. Use deterministic injected budgets rather than real memory exhaustion. Run debug and release tests.

## 13. Dependency and integration gate

Safe Rust only. Review parent exports and sibling error, canonicalization and identity contracts. Existing merged identity specifications require Version total identity order, canonical version text, and Digest algorithm/raw-byte fields. No dependency on resolver, CLI, transport, database or compiler implementation. Consumer schemas and resource-provider interfaces must be ratified before end-to-end integration; no hidden defaults.

## 14. Acceptance evidence

Map each named vector to a test, record schema revision and verify public signatures against consumers. Record unresolved integration prerequisites rather than claiming production readiness without tests. This document specifies behavior only; no source implementation or test execution is implied.
