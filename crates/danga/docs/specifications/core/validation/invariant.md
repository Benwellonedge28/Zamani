# Invariant — implementation specification

Status: normative proposal for review. Baseline: ../../../DANGA-MASTER-DESIGN.md. Revision 0.2; sections 8–14 refine and supersede conflicting earlier sketches.

## 1. Ownership
Source: `crates/danga/src/core/validation/invariant.rs`. Reusable explicit validation outcome and invariant identity. This module owns the value contract, not persistence, network access or orchestration.

## 2. Public interface
The following signatures are normative interface sketches (not implementation code). Accessors return borrowed fields unless the field is Copy. Fields are private; constructors enforce invariants.

```text
Invariant::new(code: ErrorKind, description: String) -> Self; check(&self, condition: bool) -> DangaResult<()>
```

Implement only traits consistent with the stated semantics; do not derive ordering or equality where it would contradict the contract.

## 3. Processing and invariants
Return Ok for true and DangaError with stable invariant code for false; no debug-only checks for untrusted input. Caller computes condition with checked operations. Do not panic, mutate input or perform IO. Descriptions must be safe for diagnostics.

## 4. Dependencies and integration
Consumers: constructors, schema validation, verification. Core may depend on standard library and explicitly reviewed foundational dependencies only. No dependency on CLI, registry transport, compiler adapter, database or application layer. Use sibling core types named in the interface; module declarations and re-exports belong to parent mod.rs. External input is validated before exposing a constructed value. No global mutable state.

## 5. Failure, resources and security
Fallible interfaces return DangaResult; invalid input uses core.invalid_input, representation overflow core.overflow, unsupported required semantics core.unsupported, resource denial core.resource_exhausted. No panic on malformed external input. Operations that allocate or decode untrusted variable-size data must be admitted by caller resource policy before invocation; streaming callers enforce cumulative budgets and cancellation at boundaries. No arbitrary operational ceilings, implicit network, telemetry or credential capture. Immutable values are shareable when their fields are Send + Sync; mutable operations require exclusive access. Pure value operations do not own cancellation or retry loops.

## 6. Encoding and compatibility
Persistent consumers use versioned schemas, explicit field order and canonicalization; never persist Rust memory layout or std Hash output. Unknown required semantics fail closed; unknown optional metadata is preserved where the schema permits. Changes to identity or canonical bytes require a new schema version and migration plan. No implicit normalization beyond the rules in section 3.

## 7. Verification and acceptance
Required cases: false fails in release builds; true succeeds; code stable; no side effects. For each applicable constructor test valid, invalid and boundary inputs. For comparable values test equality/hash consistency and ordering laws; for encoded values test deterministic round trips and malformed input rejection. Exercise resource denial at the decoding boundary and verify no state publication after failure. Run unit tests and consumer integration tests in debug and release. Acceptance requires all named cases to pass, no unsafe code in this module, and no forbidden dependencies. Review public signatures against sibling contracts before implementation.

## 8. Normative representation and interface

```text
Invariant { code: ErrorKind, description: String }
new(code: ErrorKind, description: String) -> Self
code(&self) -> &ErrorKind
description(&self) -> &str
check(&self, condition: bool) -> DangaResult<()>
```

Private fields. Clone and Debug are permitted for reviewed public descriptions; Send + Sync required. No equality or ordering requirement: code classifies a failure, not a globally unique predicate. Descriptions are caller-reviewed public messages, not interpolated raw input. Multiple predicates may share core.invalid_input. Extension-specific codes may identify a predicate more precisely; registry owns namespace assignment.

## 9. Processing algorithm

1. Caller obtains a consistent input snapshot and admits required work.
2. Caller evaluates predicate using checked arithmetic and fallible access; propagate evaluation errors unchanged. Do not convert overflow, cancellation or missing required semantics to false.
3. Invoke check with the evaluated boolean. True returns Ok(()) without cloning description or code. False returns DangaError::new(cloned code, cloned description).
4. Caller publishes constructed state only after all required predicates pass. For mutation validate staged state before replacing original.
5. For multiple checks use schema-defined stable order and stop at first failure. Aggregated diagnostics are a separate consumer responsibility.

No predicate callbacks, hidden evaluation, IO, mutation, retry or panic. A check is not a proof of future state; concurrent consumers must maintain snapshot or transaction validity. Do not use debug_assert as substitute.

## 10. Failure classification and integration

| Predicate or evaluation | Result |
|---|---|
| Valid external input | Ok |
| Malformed input predicate false | core.invalid_input or documented extension code |
| Trusted persisted data integrity predicate false | core.integrity |
| Internal impossible state predicate false | core.internal |
| Conflicting valid state | core.conflict |
| Checked arithmetic fails before predicate | propagate core.overflow |
| Resource admission denied | propagate core.resource_exhausted |
| Cancellation observed | propagate core.cancelled |
| Unsupported required semantics | propagate core.unsupported |

The caller selects classification based on trust boundary, not predicate syntax. Constructors validate structural invariants; schema decoders validate syntax, version and structure; consumers validate semantic and authorization requirements. No invariant check grants authority. An unknown required predicate is not success. Keep validation independent of CLI, compiler, storage and provider implementations.

## 11. Resource and compatibility contract

True path O(1) and no allocation; false path O(code bytes + description bytes) for owned data cloning. Caller admits description and error allocation; platform allocator abort remains a limitation. No arbitrary operational limits. No global mutable state. No persistent encoding for Invariant itself in v1: persist public failure code and message through danga.error schema if needed. Predicates are not serializable executable objects. A future persisted predicate language requires separate schema and security review. Stable code semantics cannot be silently reassigned.

## 12. Acceptance vectors

| ID | Input | Expected |
|---|---|---|
| I01 | true with core.invalid_input | Ok, no allocation on check path |
| I02 | false with core.invalid_input and message invalid field | exact code and message |
| I03 | false with vendor.schema.missing | extension code preserved |
| I04 | checked u128::MAX + 1 before check | core.overflow, no predicate substitution |
| I05 | cancellation before check | core.cancelled, no publication |
| I06 | staged invalid mutation | original value unchanged |
| I07 | two failing predicates in declared order | first documented code |
| I08 | false in release and debug | identical failure |
| I09 | reviewed description and secret input fixture | secret absent from error |
| I10 | concurrent read-only check | same result, no shared mutation |

Verify compile-time Send+Sync, no unsafe, no IO and no forbidden dependencies. Use injected allocation admission and cancellation in consumers, not actual exhaustion.

## 13. Integration gate

Depends on core/error/kind.rs and result.rs only, plus standard library. Error constructors must not depend on Invariant to validate their own code; trusted constructors prevent recursion. Parent module owns exports. Identity/model constructors may use check but must retain exact documented classifications. Validation does not depend on canonicalization; codecs may call validation after parsing.

## 14. Acceptance evidence

Map I01–I10 to unit or integration tests, document predicate order for each consumer, and review public signatures and error messages. No implementation or executed tests are implied.
