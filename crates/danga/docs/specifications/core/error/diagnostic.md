# Diagnostic — implementation specification

Status: normative proposal for review. Baseline: ../../DANGA-MASTER-DESIGN.md (from nested specification directory, resolve via repository root).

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
