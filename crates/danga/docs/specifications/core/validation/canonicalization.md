# CanonicalWriter — implementation specification

Status: normative proposal for review. Baseline: ../../DANGA-MASTER-DESIGN.md (from nested specification directory, resolve via repository root).

## 1. Ownership
Source: `crates/danga/src/core/validation/canonicalization.rs`. Versioned deterministic byte encoding for fingerprints and identities. This module owns the value contract, not persistence, network access or orchestration.

## 2. Public interface
The following signatures are normative interface sketches (not implementation code). Accessors return borrowed fields unless the field is Copy. Fields are private; constructors enforce invariants.

```text
CanonicalWriter<W: std::io::Write>::new(writer: W, domain: &str, version: u32) -> DangaResult<Self>; write_bytes(&mut self, bytes: &[u8]) -> DangaResult<()>; write_u128(&mut self, value: u128) -> DangaResult<()>; finish(self) -> DangaResult<W>
```

Implement only traits consistent with the stated semantics; do not derive ordering or equality where it would contradict the contract.

## 3. Processing and invariants
Prefix length-delimited domain and big-endian u32 version. Encode bytes as big-endian u128 length then raw bytes; integers fixed 16-byte big endian. Composite schemas define field order and explicit variant tags; maps sorted by canonical key bytes; reject duplicate keys. Stream to caller sink, propagate partial-write errors and discard incomplete digest. No locale or platform dependence.

## 4. Dependencies and integration
Consumers: digest providers, build fingerprints, descriptor identity. Core may depend on standard library and explicitly reviewed foundational dependencies only. No dependency on CLI, registry transport, compiler adapter, database or application layer. Use sibling core types named in the interface; module declarations and re-exports belong to parent mod.rs. External input is validated before exposing a constructed value. No global mutable state.

## 5. Failure, resources and security
Fallible interfaces return DangaResult; invalid input uses core.invalid_input, representation overflow core.overflow, unsupported required semantics core.unsupported, resource denial core.resource_exhausted. No panic on malformed external input. Operations that allocate or decode untrusted variable-size data must be admitted by caller resource policy before invocation; streaming callers enforce cumulative budgets and cancellation at boundaries. No arbitrary operational ceilings, implicit network, telemetry or credential capture. Immutable values are shareable when their fields are Send + Sync; mutable operations require exclusive access. Pure value operations do not own cancellation or retry loops.

## 6. Encoding and compatibility
Persistent consumers use versioned schemas, explicit field order and canonicalization; never persist Rust memory layout or std Hash output. Unknown required semantics fail closed; unknown optional metadata is preserved where the schema permits. Changes to identity or canonical bytes require a new schema version and migration plan. No implicit normalization beyond the rules in section 3.

## 7. Verification and acceptance
Required cases: golden byte vectors for empty and nonempty fields; ambiguous concatenations differ; sink failure propagates; map permutations identical. For each applicable constructor test valid, invalid and boundary inputs. For comparable values test equality/hash consistency and ordering laws; for encoded values test deterministic round trips and malformed input rejection. Exercise resource denial at the decoding boundary and verify no state publication after failure. Run unit tests and consumer integration tests in debug and release. Acceptance requires all named cases to pass, no unsafe code in this module, and no forbidden dependencies. Review public signatures against sibling contracts before implementation.
