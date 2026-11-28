# CanonicalWriter — implementation specification

Status: normative proposal for review. Baseline: ../../../DANGA-MASTER-DESIGN.md. Revision 0.2; sections 8–14 refine and supersede conflicting earlier sketches.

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

## 8. Normative representation and API

```text
CanonicalWriter<W: std::io::Write> { writer: W, poisoned: bool }
new(writer: W, domain: &str, version: u32) -> DangaResult<Self>
write_bytes(&mut self, bytes: &[u8]) -> DangaResult<()>
write_u128(&mut self, value: u128) -> DangaResult<()>
finish(self) -> DangaResult<W>
```

Fields private. No mutable access to underlying sink before successful finish. No Clone requirement. Domain must be nonempty ASCII dot-separated segments containing lowercase letters, digits and hyphens, each starting with a lowercase letter; existing danga.* domains satisfy this. Version is nonzero u32. Schema owner defines supported versions; writer does not maintain a registry. Reject invalid header before any sink write.

## 9. Byte protocol v1

Header: 16-byte unsigned big-endian domain byte length, exact domain bytes, 4-byte unsigned big-endian schema version. No magic, padding, terminator or implicit nested header. write_bytes: 16-byte unsigned big-endian byte length followed by exact bytes. write_u128: exactly 16 bytes unsigned big-endian, no length prefix. All lengths count bytes, collection counts count elements. Strings are UTF-8 with no normalization unless schema explicitly defines it. Signed integers and smaller fixed-width values use schema-defined byte fields; do not reinterpret write_u128 as a signed encoder. Empty byte field is sixteen zero bytes. Variant tags are explicit schema values, not Rust enum discriminants.

Composite schema owns field order, optional presence tags, counts and nesting. Generic map default is lexicographic order of complete canonical key encodings; schema may explicitly select raw UTF-8 key ordering (metadata and error-context do so). This exception supersedes the unqualified map rule in section 3. Reject duplicate semantic keys and duplicate canonical key encodings; no last-wins decode. Do not sort lists unless schema says they are sets. A standalone record decoder rejects trailing bytes; embedded record consumes exactly its declared fields.

## 10. Streaming algorithm and failure semantics

Validate header, then write its three components in order using Write::write_all. For each public write, first reject poisoned state as core.io without touching sink. Convert length to u128 losslessly, form fixed stack prefix, write prefix and payload in order. write_all handles short writes and Interrupted according to standard library semantics; WriteZero and other errors map to core.io with reviewed public message, never raw external error text. On any write failure mark poisoned before returning. No retry of an entire field after partial write. finish consumes writer, rejects poisoned state, flushes sink, returns sink only on success; flush failure maps core.io. No automatic flush on Drop. Flush is not durability or transaction commit. Constructor failure consumes sink and may leave partial header; caller must stage externally. No rollback guarantee for arbitrary Write. Caller must discard partial bytes or digest and never publish them as valid identity. Cancellation and budget denial at caller boundaries also require discarding unfinished output.

## 11. Decoder and resource contract

Writer owns no decoder API in v1. Schema-specific readers must read fixed prefixes exactly, check declared length against remaining bounded input where known, convert to usize only when allocating/indexing, use checked aggregate arithmetic and caller admission before reservation. Stream large payloads when schema permits. Reject truncated prefix/payload, invalid UTF-8, wrong domain, unsupported version, duplicate or noncanonical map order and trailing bytes. Map wrong domain to core.invalid_input, unsupported version to core.unsupported, truncated bounded record to core.invalid_input, external read failure to core.io, representation overflow to core.overflow, admission denial to core.resource_exhausted. No arbitrary size/depth/count ceilings. Caller supplies budgets and cancellation; generic synchronous Write cannot guarantee interruptibility of blocked sink. Writer O(n) bytes, O(1) auxiliary memory excluding sink; sorting and nested traversal belong to schema codec. Digest provider owns cryptography and verification. No global state or platform-dependent layout.

## 12. Cross-contract schema register

Notation B(x)=write_bytes(x), U(x)=write_u128(x); all rows have their own header unless embedded explicitly.

| Domain | Ordered payload |
|---|---|
| danga.project-id / danga.run-id / danga.transaction-id | B(raw 32-byte ID) |
| danga.package-id | B(algorithm), B(raw digest), B(name), B(canonical version) |
| danga.artifact-id / danga.target-id / danga.toolchain-id | B(algorithm), B(raw digest) |
| danga.task-id | B(project raw ID), B(task name) |
| danga.version | B(canonical version text) |
| danga.digest | B(algorithm), B(raw digest) |
| danga.timestamp | B(signed seconds BE8), B(nanos BE4) |
| danga.bytes / danga.duration-nanos | U(quantity) |
| danga.capability | B(namespace), B(name), B(canonical revision) |
| danga.metadata | U(root count), ordered key/value pairs; tags 0..6 as B(one byte), payload per metadata schema |
| danga.error-kind | B(code) |
| danga.error-context | B(operation), U(count), raw UTF-8 ordered B(key), B(value) |
| danga.diagnostic | B(code), B(severity tag), B(message), U(note count), notes, U(span count), spans per diagnostic schema |
| danga.error | B(code), B(message), U(context count), B(each complete context record); no source |

Register is an integration checklist, not authority to silently change sibling schemas. Descriptor fingerprint schemas remain separate from identifier wrapper schemas. Verify exact domain and embedded field definitions against sibling specifications before implementation. Any discrepancy blocks implementation until reviewed.

## 13. Golden vectors and failure injection

Hex notation Z(n) means exactly n zero bytes; concatenation is literal, no separators.

| ID | Input | Expected bytes/result |
|---|---|---|
| W01 | header domain danga.x version 1 | Z(15) 07 64616e67612e78 00000001 |
| W02 | write_bytes empty | Z(16) |
| W03 | write_bytes ASCII ab | Z(15) 02 6162 |
| W04 | write_u128(1) | Z(15) 01 |
| W05 | write_u128(u128::MAX) | sixteen ff bytes |
| W06 | B(a),B(bc) vs B(ab),B(c) | distinct length prefixes and byte streams |
| W07 | identical payload different domain/version | distinct streams |
| W08 | sink short writes then success | exact W01–W04 concatenation |
| W09 | sink fails after prefix or payload byte | core.io; poisoned; later writes make no sink calls; finish fails |
| W10 | flush fails | core.io; no returned sink |
| W11 | invalid domain or version zero | core.invalid_input; zero writes |
| W12 | metadata keys z.a and a.long | raw UTF-8 order a.long then z.a regardless of length |
| W13 | duplicate key, truncated length, oversized declared field | decoder rejects before publication; admission checked before allocation |
| W14 | identical logical record on 32/64-bit, little/big endian | identical bytes |

For W09 inject failure at every byte boundary in a small record, including header. For W08 inject Interrupted followed by progress. Verify no partial digest publication. Test default map canonical encoded-key ordering separately from schema-specific raw ordering. Test schema version rejection and trailing bytes. No runtime tests executed by this specification.

## 14. Integration and acceptance gate

Safe Rust only. Depends on standard Write and core error types. No dependency on digest provider, storage, compiler or individual schema types. Parent exports writer; schema owners call it with declared domains and versions. Verify all register rows against actual sibling documents, resolve any discrepancy explicitly, and map W01–W14 to tests before declaring implementation ready. Schema revisions and migration require review; no implicit normalization or compatibility fallback.
