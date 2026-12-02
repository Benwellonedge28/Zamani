# Zamani Contribution Standard — Compatibility Testing

Path: `CONTRIBUTION/testing/compatibility_testing.md`

Status: Proposed normative contribution specification; implementation and release support policies require approval through repository governance.

## 1. Purpose and jurisdiction

Compatibility testing MUST establish whether a candidate implementation preserves an explicitly approved contract for an identified consumer, producer, environment and direction of exchange. It applies to source programs, compiler APIs, canonical representations, generated artifacts, runtime interfaces, providers, extensions, persistent data and tooling. Program_Once_Compile_Once_Run_Everywhere_Anywhere_Forever (POCO-REAF) requires preservation of meaning and explicit capability negotiation, not a promise that arbitrary machine binaries run on incompatible hardware or that physical providers remain available forever.

This standard governs verification, not the creation of new public compatibility promises. Root and applicable nested AGENTS.md, authorized decisions, normative language semantics and owning component contracts govern expected behavior. A conflict MUST be recorded and resolved before a test is adopted as a normative oracle. Historical behavior alone is not authority. Safe Rust is mandatory; tests MUST NOT introduce unsafe code to bypass public boundaries or require unapproved dependencies.

## 2. Inspected repository baseline

The inspected commit is `86953f4af2459c3a3ebc598397e77fa47938c9af`. At that revision this document path is absent. Root AGENTS.md sections 57–61 require documented format schemas, untrusted-data validation, authorized breaking changes and meaningful tests without weakened assertions. The inspected portions of `src/stdlib/contract.rs` distinguish Source, Binary, Behavioral, Semantic, Data, Serialization, Portability, Extension, Documentation and Custom dimensions. Stability is not implementation maturity. Strict is the default policy; Versioned and Managed require migration for breaking changes; Unspecified supplies no guarantee. ChangeImpact is an author declaration, not measured evidence.

`src/zur/version.rs` owns distinct runtime API, protocol, ABI and service-contract versions. Its numeric components are canonical decimal strings; ranges are inclusive; identical numeric versions do not imply interchangeable version categories or semantic compatibility. Runtime version contracts reject unknown and out-of-range versions by default and do not perform automatic migration. The implementation inspected uses ordinary Vec and String allocations in decimal increment; its documentation about allocation errors MUST NOT be treated as evidence of recovery from process-wide allocation failure. This is a static observation, not a reproduced failure.

The public Custom(String) variant in the standard-library contract permits construction without its validating constructor. A custom value equal to a built-in dimension's display name can have distinct enum identity. Tests must expose this distinction and prevent accidental loss through adapters; an approved policy is needed before imposing additional restrictions. No source changes are authorized by this document.

Informative Rust consumer compatibility reference: https://doc.rust-lang.org/cargo/reference/semver.html . It does not supersede Zamani's own semantic, security or release obligations.

## 3. Ownership and placement

Each component owns its normative compatibility expectations and local test cases. The compatibility suite composes existing canonical public interfaces, rather than copying a second version parser, IR, ABI or capability model. Cross-component producer/consumer tests belong at the appropriate crate or repository integration boundary. Historical fixtures must be immutable, identified and independently reviewed. Existing test structure and Cargo registration MUST be inspected before introducing directories or test crates.

The standard-library contract authority governs standard-library promises only; ZUR versions govern ZUR contracts only. Grammar and semantic authorities specify language behavior; ZUIR and domain owners specify representations; backend and ABI owners specify artifact and calling conventions; provider adapters specify supported environments. Danga owns package and build orchestration contracts when approved and implemented. The harness cannot approve migrations, extend supported platforms, waive security, or declare a new compatibility policy.

## 4. Compatibility obligation and matrix

Every obligation MUST identify contract owner and revision, dimension, policy, producer revision, consumer revision, direction, configuration, input fixture, environment, required observations, oracle, expected outcome, evidence and invalidation dependencies. Direction MUST distinguish old producer/new consumer, new producer/old consumer, mixed-version peers and same-version controls. Backward and forward compatibility are separate obligations. Transitivity MUST NOT be inferred from adjacent-version success.

The matrix is derived from approved support promises and change impact, not fixed lists of vendors or release counts. A cell identifies exact build revisions, dependency closure, features, target architecture, OS or bare-metal environment, ABI, provider capabilities, applicable security policy and resource budget. Mark actual execution, emulation, simulation, compile-only and static inspection separately. A cell with missing required evidence remains incomplete; a cell excluded from scope needs an authoritative reason. An empty matrix is never proof of compatibility.

## 5. Independent implementation sequence

First freeze obligation identity and dimension adapters, then immutable fixture descriptors and provenance contracts, then matrix selection and comparison policy, then execution ports and result records, then domain-specific suites and CI composition. Each file must declare ownership, dependencies, errors, configuration, limits, cancellation, determinism, privacy, exported interfaces, tests and integration details before implementation. No new global singleton, duplicate identity type or closed inventory of future domains is permitted. Paths and Rust types for shared harness infrastructure remain proposals until approved. Tests that depend on unimplemented interfaces remain explicitly pending; placeholder bodies must not be counted as passed tests.

## 6. Baselines and consumer fixtures

Use independently authored consumers built against the supported baseline public interface, not tests rewritten to use the candidate's private implementation. Preserve source, lockfiles where applicable, feature selections, toolchain identity, fixture hashes, licensing and oracle provenance. Where binary compatibility is promised, preserve the actual baseline artifact and its loader or producer identity. Rebuilding an old consumer with candidate code is not a substitute for testing an old binary. A baseline defect must be recorded with the approved expected correction; don't enshrine it by blindly comparing outputs.

Keep fixtures synthetic or authorized and sanitized. Capture minimized cases without exposing customer programs, credentials or private provider payloads. Store the minimal dependency closure required for offline replay. If historical tooling is unavailable or unsafe to execute, use an approved isolated environment or report the obligation incomplete. Never silently substitute a different release or download executable fixtures during discovery.

## 7. Source and public API compatibility

Compile existing Zamani programs and external Rust consumers with unchanged source under each supported configuration. Include public imports, reexports, constructors, generic bounds, associated types, trait implementors, object safety where promised, exhaustive matching rules, lifetimes, ownership, Send/Sync guarantees and documented feature combinations. Negative compile tests MUST distinguish the intended rejection from unrelated compiler or dependency failure. Test source spans, stable error identifiers and documented diagnostic behavior independently of incidental message wording.

Changes to default features, minimum supported Rust versions, dependency exposure and method resolution can break consumers even without removing public functions. Compare an ownable external consumer rather than relying only on internal unit tests. Source compatibility does not prove binary or semantic compatibility; run behavioral tests whenever a behavior promise is affected.

## 8. Semantic and behavioral compatibility

Derive observations from the normative semantic model: returned values, errors, effects, ordering guarantees, ownership transitions, resource semantics, termination obligations and security decisions. Compare candidate and baseline with a separately justified oracle. Numerical comparison must follow operation-specific exactness or error bounds; stochastic outputs require a specified distribution and justified statistical method. Do not require identical generated artifacts when only semantic equivalence is promised, or accept equivalent-looking values when side effects differ.

Test both valid and invalid historical programs. An intentionally corrected language defect requires approval and migration analysis; blanket preservation of previously accepted invalid programs can perpetuate vulnerabilities. The compiler pipeline must preserve the canonical sequence and verify representations before downstream use. Source recovery, partial verification and deferred extension checks cannot be presented as evidence of executable compatibility.

## 9. Binary and ABI compatibility

Run only where a documented binary promise exists. Compare target identity, calling convention, symbol identity, parameter and return representations, alignment, size, endianness, ownership, lifetime, allocator pairing, error transfer and required services. Exercise both directions of invocation where supported. Use approved safe invocation adapters; never transmute undocumented Rust layouts or call arbitrary untrusted machine code in the test process. Inspect artifacts without executing unsupported target instructions. Run target-native or explicitly classified emulated probes in isolated environments.

The same version string cannot authorize crossing incompatible ABI boundaries. Reject mismatch before invocation or protected effects. Preserve explicit loader failures for missing required services and unsupported instructions. Runtime-free AOT artifacts must not acquire a mandatory ZUR dependency without authorized contract change. A successful link is not execution evidence; successful execution of one entry point is not proof for all ABI signatures.

## 10. Serialization and persistent data

Test old writer/new reader and new writer/old reader separately using independently captured bytes. Verify mandatory fields, numeric encoding, endianness, canonical ordering where specified, identity preservation, extension handling, length checks, duplicate fields and malformed input. Unknown optional fields follow the owning schema's preservation or discard rule; unknown mandatory semantics prevent admission. A same-implementation round trip can hide paired encoding and decoding defects, so include cross-version and reference vectors.

All external bytes are untrusted. Reject oversized declarations before allocation and charge decoded material and work to configured budgets. Failed decoding and migrations must not replace a valid existing artifact. Never infer schema compatibility from Rust struct layout or package version. Test signatures and hashes over the actual specified representation, and reverify after any authorized transformation.

## 11. Version policies and negotiation

Test exact identity, inclusive endpoints, immediately adjacent representable values, reversed ranges, unsupported future versions, malformed components and distinct runtime version categories. Exercise decimal components larger than fixed-width integer ranges; ordering must follow numeric significance, not lexicographic text alone. Leading zeroes, empty components and non-decimal input follow the owning runtime parser contract. Do not apply package prerelease semantics to the normalized ZUR version type.

Test Strict, Versioned, Managed and Unspecified standard-library policies against declared impacts. A migration requirement is not proof that a migrator exists or ran. An author-supplied compatible impact is not independent evidence. Custom dimensions with display-name collisions must remain distinguishable or be rejected under an approved adapter policy. Deprecation removal versions must have strictly greater semantic precedence than the deprecation version, rather than merely different build metadata. Stability classifications cannot replace execution or compatibility evidence.

## 12. Platform, provider and extension compatibility

Resolve requirements, capabilities, constraints, preferences and feasibility through canonical authorities. Test capability absence, unknown evidence, unsupported mandatory extensions, supported optional extensions and changed provider behavior. Registration is not availability, availability is not reservation, and compatibility is not authorization. Use injected provider doubles for contract tests and separately admitted real-provider evidence for supported platform claims. No silent host substitution for unavailable target hardware; no network fallback from explicit offline policy.

For cross-compilation record host and target separately. Verify the target artifact with target-specific evidence; host compilation alone does not certify execution. Include supported word widths, endianness, filesystem behavior, locale, clock assumptions and concurrency primitives when contractually relevant. Preserve unknown extension data only where the schema permits it, never execute or silently erase mandatory unknown semantics. Test negotiation downgrade resistance and explicit incompatibility disclosure. Do not introduce closed lists of hardware, vendors or computation models.

## 13. Domain-specific obligations

| Authority | Required observable compatibility evidence |
|---|---|
| Frontend and semantic model | Historical valid programs retain meaning; malformed inputs and unsupported syntax retain explicit disposition. |
| ZUIR | Versioned graph, identity, ownership, effects, resources and dialect invariants survive approved representation changes; independent required-stage coverage is verified. |
| Classical | Integer width and overflow policy, floating behavior, memory ownership, ordering and interoperability preserve declared contracts. |
| Quantum | Gate parameters, measurement ordering, logical identity and controlled-context phase semantics remain valid; QEC exact distance is not confused with a bound. |
| HDL | Signal widths, unknown states, timing and reset semantics remain within declared simulation or synthesis equivalence. |
| AI | Model and tensor schemas, preprocessing, numerical policy and output contracts are tested; statistical comparisons identify dataset and assumptions. |
| Hybrid | Cross-domain value transfer, effects, synchronization and resource lifetime retain meaning at both boundaries. |
| Distributed | Mixed-version peers negotiate safely; ordering, retries, idempotency, partition behavior and authorization remain valid. |
| ZHAL | Provider capabilities and explicit unsupported outcomes survive adapter evolution without fabricated physical availability. |
| ZUR | API, protocol, ABI and service version contracts are checked separately; session and lease state are not confused with remote completion. |
| Danga and tooling | Manifest, lockfile, package identity, cache keys, CLI and protocol contracts preserve approved reproducibility and migration semantics. |

A domain-specific oracle must be approved by its owner. The table does not assert that every listed capability is currently implemented or supported.

## 14. Migration and security

Migration is an explicit authorized operation pinned to input and output schemas, migrator revision, expected semantics and destination policy. Validate input before transformation; stage output separately, verify and publish atomically where promised. Preserve the original on failure; if remote effects are ambiguous, record uncertainty and reconcile rather than reporting rollback. Test idempotency where the contract promises it and interruption at each durable transition. Downgrade support is separate; lossy reverse conversion must not be described as lossless.

Compatibility does not override authentication, authorization, isolation, current trust policy or vulnerability remediation. Historical fixtures and adapters must not grant privileges, reenable disallowed cryptography, or leak data. An authorized security break requires documented scope and safe migration guidance. Retain evidence locally by default; external telemetry, artifact uploads and access to real providers require explicit authorization. Do not use live secrets in replay fixtures.

## 15. Resources, execution and evidence

Provide configurable limits for matrix work, fixture bytes, decoded sizes, workers, storage, elapsed time and external operations through existing resource authorities. Missing budgets do not imply infinite capacity. Check arithmetic before allocation; charge aggregate concurrent work; stop cooperatively on cancellation; retain typed incomplete outcomes. A failed environment setup or exhausted budget is not an incompatibility finding unless the tested contract specifically establishes that behavior. Record the distinction between observed incompatibility and inability to test.

Evidence MUST bind the exact subject revision, baseline fixture digest, contract identity, direction, environment, toolchain, dependencies, features, oracle, observed output, comparison disposition, resource consumption and missing coverage. A proposed logical record contains obligation, producer, consumer, environment, fixture, oracle, observation, disposition, provenance and review; this is not a new wire schema. Reuse existing evidence authorities. Decisions include satisfied, refuted, incomplete, unsupported, cancelled and not applicable with justification; these are descriptive dispositions, not new runtime enums. Store sanitized logs, preserve failing cases and distinguish skipped checks from successful checks.

## 16. Integration contracts

| Contract | Producer → consumer | Admission and failure rule |
|---|---|---|
| CT-01 | Contract owner → matrix planner | Explicit dimension, direction and promise; missing policy prevents normative acceptance. |
| CT-02 | Fixture authority → execution harness | Immutable digest, licensing and provenance; mismatch quarantines fixture. |
| CT-03 | Build authority → consumer probe | Exact revision, locked inputs and configuration; build failure classified independently. |
| CT-04 | Target/provider adapter → execution harness | Verified target/capability context and authorized sandbox; unsupported or unknown remains explicit. |
| CT-05 | Schema/ABI owner → comparator | Version-specific representation and oracle; reject unknown mandatory semantics before use. |
| CT-06 | Migration authority → verification gate | Authorized transformation and verified output; no automatic publication on failure. |
| CT-07 | Resource/security authorities → campaign runner | Scoped budget, cancellation and permission; no fallback that weakens either. |
| CT-08 | Evidence producer → CI/release reviewer | Revision-bound results and required matrix coverage; stale or missing evidence blocks relevant claims. |

Each integration must define ownership, input/output, failure atomicity, identity binding, resources and cancellation before implementation. Test both success and rejection paths with observable side effects. No parallel compatibility engine is authorized.

## 17. Review, maintenance and invalidation

Change authors identify impacted contracts and consumers, and reviewers independently examine the matrix and oracle. Selection must conservatively include dependent interfaces when impact is uncertain. Version, schema, target, dependency, provider, trust policy, toolchain, fixture or oracle changes invalidate affected evidence. Keep unchanged historical fixtures and approved normative expectations separate from candidate output. Never automatically refresh goldens to pass a broken change. Any quarantined test needs an owner, reason, scope, corrective issue and explicit non-passing disposition. Retiring a baseline requires approved support policy and migration guidance, not storage convenience.

## 18. Mandatory acceptance scenarios

These are test specifications, not claims that tests have run. Apply where the owning contract declares the relevant promise.

| ID | Stimulus | Required observation |
|---|---|---|
| COMP-01 | Old consumer imports public item | Candidate builds unchanged or reports authorized break |
| COMP-02 | External trait implementation | Required methods and bounds remain usable |
| COMP-03 | Exhaustive enum match | New variant impact detected |
| COMP-04 | Feature disabled/enabled | Promised public surface preserved |
| COMP-05 | Declared minimum toolchain | Actual supported build verified |
| COMP-06 | Historical valid source | Normative meaning preserved |
| COMP-07 | Historical malformed source | Explicit rejection or approved recovery |
| COMP-08 | Recovered parse | Not admitted as complete execution evidence |
| COMP-09 | Changed effect ordering | Comparator detects contract violation |
| COMP-10 | Floating numerical result | Operation-specific tolerance applied |
| COMP-11 | Stochastic output | Predeclared statistical oracle applied |
| COMP-12 | Old binary with new loader | ABI and services checked before invocation |
| COMP-13 | Wrong architecture artifact | Rejected before execution |
| COMP-14 | Wrong allocator ownership | Contract mismatch detected safely |
| COMP-15 | Runtime-free AOT | No unapproved mandatory runtime service |
| COMP-16 | Old writer/new reader | Required meaning preserved |
| COMP-17 | New writer/old reader | Independent forward direction verified |
| COMP-18 | Unknown mandatory field | Rejected before semantic admission |
| COMP-19 | Optional extension | Owning preservation policy followed |
| COMP-20 | Malformed length | Rejected within budget |
| COMP-21 | Duplicate serialized keys | Schema-defined disposition |
| COMP-22 | Failed migration | Original retained where promised |
| COMP-23 | Interrupted migration | Durable outcome reconciled |
| COMP-24 | Lossy downgrade | Loss explicitly disclosed or rejected |
| COMP-25 | Runtime range endpoints | Both admitted according to policy |
| COMP-26 | Out-of-range runtime version | Explicit incompatibility |
| COMP-27 | Leading-zero runtime component | Typed validation failure |
| COMP-28 | Huge decimal component | Numeric ordering without fixed-width truncation |
| COMP-29 | Same numeric ABI and protocol version | No implicit interchange |
| COMP-30 | Strict breaking impact | Incompatible without approved replacement contract |
| COMP-31 | Versioned breaking impact | Migration requirement distinct from completion |
| COMP-32 | Unspecified dimension | No guarantee inferred |
| COMP-33 | Custom dimension display collision | No silent identity merge |
| COMP-34 | Deprecation same precedence | Removal version rejected |
| COMP-35 | Provider capability unknown | No fabricated supported outcome |
| COMP-36 | Offline provider unavailable | No unauthorized network fallback |
| COMP-37 | Mixed-version partition | No duplicate protected effect or false completion |
| COMP-38 | Revoked historical credential | Compatibility does not grant authorization |
| COMP-39 | Campaign budget exhausted | Incomplete evidence recorded |
| COMP-40 | Missing required matrix cell | Release compatibility claim blocked |

## 19. Completion gates

A compatibility test file is complete only when its authority, immutable baseline, target contract, observable oracle, failure cases, resource policy and integration are documented and executable for its declared scope. A campaign is complete only when all required cells are accounted for, observations are tied to the candidate revision, and unresolved results are explicitly reviewed. A release cannot claim compatibility beyond the evidence and approved policy. CI must not disable required verification, suppress errors, or turn skipped jobs into success. Reproducible local execution should remain possible without mandatory cloud services. Passing test suites do not establish universal mathematical equivalence or perpetual physical availability.

## 20. Outstanding decisions and final declaration

Repository governance must approve supported release windows, historical fixture retention, target and provider matrices, mandatory CI coverage, migration publication boundaries, custom-dimension serialization, shared test-harness interfaces and evidence retention. No arbitrary release count, platform count, maximum version value, fixture count or universal timeout is prescribed. Actual representational and physical limits remain explicit. The inspected source excerpts do not establish that all tests or interfaces exist, and no executable compatibility campaign was performed during preparation of this document.

Compatibility is an independently verified, scoped engineering claim. Zamani MUST preserve authorized contracts, reject unsupported claims explicitly and make evolution deliberate, reviewable and reproducible. No test may fabricate compatibility or conceal an unauthorized break.
