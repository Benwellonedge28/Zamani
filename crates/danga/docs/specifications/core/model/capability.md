# Capability — implementation specification

Status: normative proposal for review. Baseline: ../../../DANGA-MASTER-DESIGN.md. Revision 0.2; sections 8–14 refine and supersede conflicting earlier sketches.

## 1. Ownership
Source: `crates/danga/src/core/model/capability.rs`. Extensible namespaced capability requirement or offer. This module owns the value contract, not persistence, network access or orchestration.

## 2. Public interface
The following signatures are normative interface sketches (not implementation code). Accessors return borrowed fields unless the field is Copy. Fields are private; constructors enforce invariants.

```text
Capability::new(namespace: String, name: String, revision: Version) -> DangaResult<Self>; namespace(), name(), revision()
```

Implement only traits consistent with the stated semantics; do not derive ordering or equality where it would contradict the contract.

## 3. Processing and invariants
Validate namespace and name as nonempty dot-separated ASCII identifiers with letters, digits, underscore or hyphen; no empty segments. Exact tuple equality; compatibility and negotiation owned by policy/target subsystem. Unknown capability is representable but not automatically satisfied.

## 4. Dependencies and integration
Consumers: target, sandbox, policy, extensions. Core may depend on standard library and explicitly reviewed foundational dependencies only. No dependency on CLI, registry transport, compiler adapter, database or application layer. Use sibling core types named in the interface; module declarations and re-exports belong to parent mod.rs. External input is validated before exposing a constructed value. No global mutable state.

## 5. Failure, resources and security
Fallible interfaces return DangaResult; invalid input uses core.invalid_input, representation overflow core.overflow, unsupported required semantics core.unsupported, resource denial core.resource_exhausted. No panic on malformed external input. Operations that allocate or decode untrusted variable-size data must be admitted by caller resource policy before invocation; streaming callers enforce cumulative budgets and cancellation at boundaries. No arbitrary operational ceilings, implicit network, telemetry or credential capture. Immutable values are shareable when their fields are Send + Sync; mutable operations require exclusive access. Pure value operations do not own cancellation or retry loops.

## 6. Encoding and compatibility
Persistent consumers use versioned schemas, explicit field order and canonicalization; never persist Rust memory layout or std Hash output. Unknown required semantics fail closed; unknown optional metadata is preserved where the schema permits. Changes to identity or canonical bytes require a new schema version and migration plan. No implicit normalization beyond the rules in section 3.

## 7. Verification and acceptance
Required cases: unknown capability retained; malformed segments rejected; distinct namespaces never alias. For each applicable constructor test valid, invalid and boundary inputs. For comparable values test equality/hash consistency and ordering laws; for encoded values test deterministic round trips and malformed input rejection. Exercise resource denial at the decoding boundary and verify no state publication after failure. Run unit tests and consumer integration tests in debug and release. Acceptance requires all named cases to pass, no unsafe code in this module, and no forbidden dependencies. Review public signatures against sibling contracts before implementation.

## 8. Normative representation and public API

Private fields unless explicitly identified as enum variants. Contract notation, not implementation source.

```text
Capability { namespace:String, name:String, revision:Version }
new(namespace:String,name:String,revision:Version)->DangaResult<Self>; namespace(&self)->&str; name(&self)->&str; revision(&self)->&Version
```

Both names consist of nonempty dot-separated segments of ASCII letters, digits, underscore and hyphen. Preserve case, no wildcard interpretation or implicit normalization. Validate each byte in linear scan; reject empty segments. Eq/Hash/Ord tuple namespace,name,revision using Version total identity order. Revision compatibility is not equality.

## 9. Canonical encoding and consumer integration

Domain danga.capability v1, namespace, name, canonical revision as three byte fields. Negotiation matches requirements against offers via registered compatibility rules; exact match is safe default only for identical tuple. Unknown required capability fails closed. Namespace ownership enforced by extension registry. Capability describes ability, not authorization; sandbox policy separately grants authority.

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

a..b invalid; a.b valid; A differs from a; build metadata changes identity; unknown required capability fails negotiation; unknown offer cannot authorize sandbox action.

Assert exact values and stable error codes. For comparable types verify Eq/Ord/Hash consistency and ordering laws. For encodings verify golden bytes and round trips across platforms, malformed/truncated input and failure injection. Use deterministic injected budgets rather than real memory exhaustion. Run debug and release tests.

## 13. Dependency and integration gate

Safe Rust only. Review parent exports and sibling error, canonicalization and identity contracts. Existing merged identity specifications require Version total identity order, canonical version text, and Digest algorithm/raw-byte fields. No dependency on resolver, CLI, transport, database or compiler implementation. Consumer schemas and resource-provider interfaces must be ratified before end-to-end integration; no hidden defaults.

## 14. Acceptance evidence

Map each named vector to a test, record schema revision and verify public signatures against consumers. Record unresolved integration prerequisites rather than claiming production readiness without tests. This document specifies behavior only; no source implementation or test execution is implied.
