# RunId — implementation specification

Status: normative proposal for review. Baseline: ../../DANGA-MASTER-DESIGN.md (from nested specification directory, resolve via repository root).

## 1. Ownership
Source: `crates/danga/src/core/identity/run.rs`. Unique execution attempt identity independent of deterministic build fingerprints. This module owns the value contract, not persistence, network access or orchestration.

## 2. Public interface
The following signatures are normative interface sketches (not implementation code). Accessors return borrowed fields unless the field is Copy. Fields are private; constructors enforce invariants.

```text
RunId::from_bytes([u8; 32]) -> Self; as_bytes(&self) -> &[u8; 32]
```

Identity values implement Clone, Debug, Eq, Hash and Ord consistently over their canonical fields. Debug must not include credentials.

## 3. Processing and invariants
Caller allocates fresh random bytes using trusted entropy; retries creating new attempts receive new IDs and record parent in execution metadata. Resume of same attempt retains ID. No clock or global counter dependency.

## 4. Dependencies and integration
Consumers: execution, observability, recovery. Core may depend on standard library and explicitly reviewed foundational dependencies only. No dependency on CLI, registry transport, compiler adapter, database or application layer. Use sibling core types named in the interface; module declarations and re-exports belong to parent mod.rs. External input is validated before exposing a constructed value. No global mutable state.

## 5. Failure, resources and security
Fallible interfaces return DangaResult; invalid input uses core.invalid_input, representation overflow core.overflow, unsupported required semantics core.unsupported, resource denial core.resource_exhausted. No panic on malformed external input. Operations that allocate or decode untrusted variable-size data must be admitted by caller resource policy before invocation; streaming callers enforce cumulative budgets and cancellation at boundaries. No arbitrary operational ceilings, implicit network, telemetry or credential capture. Immutable values are shareable when their fields are Send + Sync; mutable operations require exclusive access. Pure value operations do not own cancellation or retry loops.

## 6. Encoding and compatibility
Persistent consumers use versioned schemas, explicit field order and canonicalization; never persist Rust memory layout or std Hash output. Unknown required semantics fail closed; unknown optional metadata is preserved where the schema permits. Changes to identity or canonical bytes require a new schema version and migration plan. No implicit normalization beyond the rules in section 3.

## 7. Verification and acceptance
Required cases: resume retains ID; distinct attempts differ with injected deterministic generator; ID not included in build cache key. For each applicable constructor test valid, invalid and boundary inputs. For comparable values test equality/hash consistency and ordering laws; for encoded values test deterministic round trips and malformed input rejection. Exercise resource denial at the decoding boundary and verify no state publication after failure. Run unit tests and consumer integration tests in debug and release. Acceptance requires all named cases to pass, no unsafe code in this module, and no forbidden dependencies. Review public signatures against sibling contracts before implementation.
