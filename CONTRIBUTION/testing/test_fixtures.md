# Test Fixtures

Path: `CONTRIBUTION/testing/test_fixtures.md`

Status: Proposed normative contribution standard; subject to repository approval.

## 1. Purpose and authority

Fixtures MUST make tests reproducible, interpretable and independently reviewable. A fixture is an input, expected observation, controlled environment description or reference dataset used to exercise an identified contract. It is not evidence that the contract has passed. AGENTS.md §§57–61 govern persistence, compatibility, dependencies and test organization. The owning semantic, domain, security and public interface contracts determine expected behavior. This standard complements regression, property-based, fuzz, mathematical and compatibility testing. Safe Rust, independent-file implementation and POCO-REAF remain mandatory. No new dependency, storage service or production interface is authorized by this document.

## 2. Inspected repository baseline

At commit `86953f4af2459c3a3ebc598397e77fa47938c9af`, the target document was absent. `src/quantum/error_correction/distance.rs` defines an inline `repetition_group()` helper constructing three qubits with stabilizers ZZI and IZZ. Its exact-distance test sets `max_verification_operations` to 1,000, expects distance one, exact status and a weight-one logical operator. Its negative test supplies `max_weight = Some(0)` and expects `InvalidOption` for that field. These are legitimate local fixture values, not architectural ceilings. The mathematical justification is that ZII commutes with both generators and is not in their generated group; no weight-zero nonidentity logical operator exists. The witness need not be ZII if another valid minimal witness is returned.

`src/quantum/benchmarking/volume_estimator.rs` includes explicit configuration, invalid probability, invalid confidence and raw sample-count cases. A case with 1,000 samples and 1,000 heavy outputs expects probability one, a passing result and volume 16 for a 4-by-4 configuration. These inputs are synthetic, not observations of a physical QPU. Preserve that distinction. Tests using implementation constants for expected defaults characterize configuration consistency but do not independently establish the correctness of the constants. The inspected excerpts do not establish the complete repository fixture inventory or the existence of a shared fixture loader. Inspect actual directories and nested instructions before implementation.

## 3. Ownership and placement

The component owning the tested contract owns fixture meaning. A local test helper SHOULD remain alongside its tests when it has no independent consumers. Cross-component fixtures SHOULD reside at an approved crate or repository test boundary. Do not create a second canonical IR, numeric representation, identity namespace or serialization schema to accommodate tests. A test-only representation may express an independent oracle but MUST be converted explicitly at the test boundary. Production code MUST NOT depend on test fixtures. Shared helpers MUST have named consumers, documented invariants and their own validation tests. Proposed paths are not declarations of existing files; inspect manifests and module registration before adding any path.

## 4. Fixture contract

Each reusable fixture MUST identify its stable logical identity, owner, tested obligation, input schema and revision, expected result or predicate, oracle provenance, applicable target and feature conditions, required resources, sensitivity classification and permitted use. Record the exact content digest and digest algorithm for externally stored immutable bytes. For generated fixtures bind generator identity, revision, parameters, randomness algorithm and seed where applicable. Record whether expected results are normative, historical characterization, synthetic, simulated or measured. An expected failure MUST specify the failure class and required absence of effects, not simply any error. Metadata MUST NOT be treated as proof of authenticity or permission to disclose.

A conceptual manifest may contain `fixture_id`, `contract_ref`, `input_digest`, `schema_version`, `oracle_ref`, `generator_ref`, `applicability`, `resource_requirements`, `classification`, `license`, `expected_observation` and `provenance`. This is a logical record, not an approved wire schema or mandatory Rust struct. Inline fixtures may express equivalent information through test names, comments and explicit assertions without a redundant manifest.

## 5. Independent implementation sequence

Before implementing shared infrastructure, inventory existing fixtures and identify the owning contracts. Define the fixture metadata and validation contract before loaders; define immutable content identity before caching; define generation and oracle interfaces before adapters; define resource and cancellation behavior before large corpus processing; define migration and retention before publishing reusable fixtures. Implement and test independent units before integration. Register modules only after actual files and public contracts exist. Reuse approved digest, error, cancellation and resource interfaces. No placeholder generator, dummy expected result or automatic golden updater may satisfy completion.

## 6. Fixture categories and selection

Use minimal inline cases for local invariants, structured builders for valid domain objects, raw bytes for parser and decoder rejection, historical immutable artifacts for compatibility, controlled synthetic traces for concurrency, and measured datasets only when their acquisition conditions are part of the obligation. Select representative equivalence classes, boundary cases, invalid cases and interactions rather than maximizing fixture count. Empty input is valid only where the owning contract permits it. Separate malformed fixtures from valid builders so validation cannot normalize away the defect before the tested boundary receives it. A fixture that intentionally violates a constraint MUST identify the intended violation and avoid unrelated earlier failures unless those are the subject of the test.

## 7. Oracle independence and golden files

Expected results MUST be derived from approved semantics, independent reference calculations, reviewed historical contracts or justified observations. Generating both input and expected output through the same implementation under test is not independent validation. Golden files MUST identify the observable contract: byte equality for canonical encoding, structural equality for representation, semantic equivalence for permitted transformations, or a justified statistical predicate for sampled behavior. Do not freeze incidental diagnostic wording, memory addresses, temporary paths or nondeterministic ordering unless contractual. Golden changes require a reviewed semantic diff, rationale, affected consumers and compatibility disposition. Never regenerate expected outputs merely to make a failing test pass. Historical characterization is not automatically normative correctness.

## 8. Deterministic generation and replay

A deterministic generator MUST reproduce the same logical fixture from the recorded algorithm, version, seed and parameters under declared conditions. Seed alone is insufficient if the generator, iteration order or dependency version changes. Derive independent streams using an approved deterministic scheme where parallel generation is required; scheduling order MUST NOT silently change fixture identity. Preserve minimized counterexamples and their original provenance. Record any non-replayable physical observation as such. Generated cases MUST have a declared distribution or selection strategy and must not silently discard inconvenient failures. Generation exhaustion is incomplete execution, not a passing campaign.

## 9. Encoding and integrity

Persistent fixtures MUST document encoding, field semantics, numeric representations, endianness where relevant, schema version, unknown-field policy and validation. Never serialize undocumented Rust memory layout. Validate content identity against a trusted manifest before admitting immutable external data. A digest mismatch MUST prevent use; a matching digest does not establish origin, licensing or correctness. Reject ambiguous duplicate fields where the schema forbids them, invalid encodings and trailing data where complete consumption is required. Preserve unknown optional extensions only according to the owning schema; unknown mandatory semantics MUST NOT be silently discarded. Intentionally corrupt fixtures require a separate integrity identity for the corrupt bytes and an explicit expected rejection.

## 10. Storage, loading and offline operation

Keep small reviewed fixtures with their consumers when practical. Large datasets may use approved content-addressed storage with explicit local materialization. No test may silently download a fixture, execute an embedded script or require a cloud account. Missing required data MUST be reported as blocked or failed according to the approved test policy, never passed. Resolve fixture paths within an approved root; reject traversal and unauthorized symlink escapes at the actual access boundary. Archive extraction MUST account for decoded bytes, entries and nesting before uncontrolled allocation. Stream data where the format permits; avoid copying complete corpora per test. Cache entries MUST bind content and schema identity and be invalidated when their dependencies change. Concurrent tests MUST NOT mutate shared immutable fixtures.

## 11. Resources and lifecycle

Fixture sizes and campaign counts are operational choices, not language or architecture limits. Declare expected memory, storage, work and time budgets using existing authorities. Distinguish representational overflow, configured budget rejection, allocation failure, cancellation and missing resources. Check dimension products before allocation. Large-scale fixtures SHOULD use lazy or streaming generation where possible, including sparse representations for sparse problems. A small test budget may deliberately trigger exhaustion but MUST NOT become a production default. Temporary resources require isolated ownership and cleanup on success, error and cancellation; remote cleanup requires confirmed evidence. Preserve the primary failure if cleanup also fails. A test timeout is not proof of deadlock or confirmed remote termination.

## 12. Domain-specific obligations

| Authority | Fixture obligations |
|---|---|
| Frontend | Preserve exact source bytes, encoding, spans, grammar revision and expected diagnostics; distinguish recovered parsing from complete parsing. |
| Semantic analysis and ZUIR | Bind complete immutable graph snapshots, types, effects, ownership and dialect definitions; include missing-stage and malformed-reference cases. |
| Classical | Record numeric width, signedness, rounding, overflow semantics, shapes and independently derived expected values. |
| Quantum | Record qubit order, basis, gate conventions, parameter units, measurement mapping and global-phase equivalence scope. |
| QEC and noise | Record stabilizer group, channel assumptions, logical witnesses, bounds, calibration and exact versus sampled provenance. |
| HDL | Record clock/reset semantics, signal widths, timing units and unknown-state conventions; distinguish simulation from physical timing evidence. |
| AI | Bind model and tokenizer versions, input preprocessing, output contract, randomness and dataset rights; prevent evaluation leakage. |
| Hybrid | Record cross-domain conversions, synchronization, measurement feedback and effect boundaries. |
| Distributed | Record logical message identities, causal constraints, injected faults and clock assumptions; do not assume global wall-clock order. |
| ZUR and ZHAL | Distinguish simulated providers, capability snapshots, actual reservations and physical execution observations. |
| Danga and tooling | Bind manifests, lockfiles, source digests, toolchain, target and feature settings; preserve offline and workspace containment. |

## 13. Privacy, security and licensing

Use synthetic or appropriately licensed public inputs by default. Do not copy credentials, private source, production customer data, personal identifiers or proprietary provider traces into fixtures without explicit authority and a documented handling policy. Redaction MUST preserve the property being tested and MUST be reviewed for residual disclosure, including metadata, filenames and embedded content. Record redistribution and derivative-work rights for imported datasets; public accessibility is not a license. Restricted security reproductions MUST remain in an approved access-controlled environment. Logs, crash dumps and CI artifacts inherit the sensitivity of their inputs. Do not use real credentials for negative authentication tests. Test doubles MUST be incapable of accidentally reaching production endpoints under ordinary test configuration.

## 14. Compatibility and long-term retention

Historical fixtures MUST preserve original bytes and provenance when testing old readers, writers or migration. Do not rewrite a historical artifact into the current format and call it backward compatibility. Maintain directional reader/writer and migration obligations according to approved release support. Version fixture metadata separately from the artifact schema and generator version. Retain original and migrated identities; verify semantic preservation and required extension handling. Retirement requires review of dependent obligations, replacement evidence and retention restrictions. POCO-REAF requires durable meaning and explicit migration, not a promise that obsolete hardware or proprietary services remain available forever.

## 15. Execution and evidence

Bind each run to repository revision, test identity, fixture identity and digest, oracle version, configuration, target, feature set and actual execution disposition. Record which cases were selected, skipped, blocked, failed or completed and why. A passing loader test does not establish the tested algorithm's correctness. A synthetic trace does not establish real provider enforcement. A missing fixture cannot be replaced with fabricated sample data. Evidence MUST identify actual observations and comparison policy; record relevant resource consumption and cancellation. Reuse cached evidence only under approved dependency-closure and invalidation rules. Do not infer full coverage from fixture count.

## 16. Integration contracts

| Boundary | Producer obligation | Consumer obligation |
|---|---|---|
| Contract owner → fixture author | Identify semantics, scope and valid equivalence | Bind cases to the exact obligation; report ambiguity |
| Generator → loader | Supply reproducible inputs and versioned provenance | Validate schema, digest and budgets before use |
| Loader → test harness | Return validated input or typed failure | Never substitute defaults for missing or corrupt inputs |
| Oracle → assertion | Supply independent expected observation and comparison rule | Check the required property and preserve mismatch evidence |
| Resource authority → fixture processing | Supply applicable budget and cancellation contract | Account for actual work and release owned resources |
| Security authority → storage | Supply classification, access and retention policy | Enforce policy at access and publication boundaries |
| Compatibility owner → historical corpus | Supply supported directions and schema revisions | Preserve original bytes and test required migrations |
| Harness → CI/evidence | Supply actual case disposition and provenance | Reject missing mandatory evidence; never count skips as passes |

## 17. Review and maintenance

Review fixture changes with the owning component. Inspect provenance, oracle independence, schema, licensing, sensitivity, resource cost, target applicability and failure specificity. A new shared helper must demonstrate meaningful reuse rather than speculative abstraction. When a fixture fails, determine whether the implementation, contract, oracle, environment or fixture is defective before changing expected values. Preserve regression sensitivity and record any approved change in meaning. Invalidate affected evidence when input, oracle, generator, schema, contract or execution conditions change. Remove obsolete duplicates only after confirming coverage and compatibility obligations remain satisfied.

## 18. Mandatory acceptance scenarios

Each applicable scenario MUST have executable evidence before the corresponding infrastructure is declared complete. The following are obligations, not claims of executed tests.

| ID | Setup and action | Required observation |
|---|---|---|
| F01 | Load an immutable fixture with matching trusted digest | Exact intended bytes admitted |
| F02 | Alter one byte after manifest creation | Integrity failure before use |
| F03 | Remove a required fixture | Explicit blocked/failure disposition; no substitute |
| F04 | Run with networking disabled and local fixtures present | No network dependency |
| F05 | Supply a path escaping fixture root | Access denied before external read |
| F06 | Supply symlink escaping authorized root | Containment enforced at access |
| F07 | Supply archive exceeding decoded-byte budget | Typed resource rejection; no uncontrolled extraction |
| F08 | Supply duplicate forbidden schema field | Validation failure, not last-value wins |
| F09 | Supply unknown mandatory extension | Unsupported/rejected; no semantic loss |
| F10 | Supply permitted optional extension | Preserved or handled per schema |
| F11 | Append bytes to complete-consumption format | Rejected where contract requires EOF |
| F12 | Load historical bytes with current reader | Required backward behavior verified |
| F13 | Migrate historical fixture | Original retained; semantic comparison recorded |
| F14 | Change generator version with unchanged seed | Identity/evidence invalidated unless equivalence established |
| F15 | Replay same deterministic generator configuration | Same declared logical input |
| F16 | Vary worker completion order | Fixture identity independent of scheduling where promised |
| F17 | Cancel streaming generation | Incomplete/cancelled; no success claim |
| F18 | Exhaust generation budget | Explicit resource disposition |
| F19 | Run two consumers concurrently | Immutable shared bytes unchanged |
| F20 | Fail after temporary file creation | Owned temporary resources cleaned or failure recorded |
| F21 | Change golden output without contract rationale | Review gate rejects update |
| F22 | Compare semantically equivalent noncanonical representations | Correct semantic predicate used |
| F23 | Change canonical serialized bytes | Byte-level mismatch detected where promised |
| F24 | Feed malformed raw input through rejection test | Intended boundary receives unnormalized bytes |
| F25 | Supply unrelated earlier error in negative fixture | Test fails sensitivity check |
| F26 | Construct ZZI/IZZ three-qubit stabilizer fixture | Exact distance one with valid minimal witness |
| F27 | Supply zero max_weight to distance options | InvalidOption identifies max_weight |
| F28 | Use fixture-specific 1,000-operation QEC budget | No inference of universal architectural ceiling |
| F29 | Use 1,000 synthetic heavy outputs from 1,000 samples | Probability one; synthetic provenance retained |
| F30 | Reconstruct counts from probability | Not labeled exact observed counts |
| F31 | Supply dimension product exceeding representation | Checked failure before allocation |
| F32 | Use synthetic provider fixture | Evidence labeled simulated, not physical |
| F33 | Include secret-bearing fixture metadata | Publication blocked or approved redaction applied |
| F34 | Import dataset without redistribution rights | Distribution blocked pending license review |
| F35 | Change oracle revision | Dependent evidence invalidated |
| F36 | Skip unsupported target case | Explicit applicability and reason, not pass |
| F37 | Supply corrupt bytes intentionally | Corrupt fixture identity valid; tested decoder rejects |
| F38 | Test remote cleanup with lost acknowledgement | Uncertain state retained, not confirmed release |
| F39 | Change fixture schema without migration | Compatibility gate rejects unsupported use |
| F40 | Run no mandatory fixtures | Campaign cannot claim successful coverage |

## 19. Completion gates

A fixture is ready only when its owner, obligation, provenance, expected observation, applicability, integrity, rights and resource requirements are established. Shared infrastructure additionally requires validated loading, deterministic generation where promised, failure handling, isolation, cancellation, compatibility and actual acceptance evidence. Reviewers MUST distinguish fixture readiness from test execution and production readiness. Mandatory cases that are blocked, skipped without approved applicability, or incomplete prevent a complete verification claim. No source implementation or new dependency is authorized merely by accepting this document.

## 20. Outstanding decisions and final declaration

The repository owner must approve shared fixture paths and metadata schema, large-corpus storage and retention, digest policy, restricted reproduction handling, supported historical release windows and CI materialization policy before those mechanisms are implemented. Existing local fixtures may continue under their owning contracts. No universal corpus size, seed count, timeout, storage provider or numerical tolerance is imposed. This document does not certify existing tests, and the inspected source excerpts were not executed. All future fixture work MUST preserve Safe Rust, canonical ownership, explicit resource management, offline sovereignty, compatibility and independently justified correctness.
