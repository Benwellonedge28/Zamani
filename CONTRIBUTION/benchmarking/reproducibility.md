# Zamani — Benchmark Reproducibility

Path: `CONTRIBUTION/benchmarking/reproducibility.md`

Status: Proposed normative contribution standard; subject to owner approval.

## 1. Purpose and authority

Every benchmark claim MUST be traceable to the exact experiment that produced it. Reproduction MUST identify which property is expected to recur: workload identity, artifact identity, deterministic output, numerical equivalence, statistical agreement or performance within an approved uncertainty envelope. These are different obligations. POCO-REAF preserves approved program meaning across supported substrates; it does not promise identical physical measurements or perpetual access to a device. Root `AGENTS.md` governs all work. Section 54 requires explicit nondeterminism and recording inputs, versions, configuration and execution provenance. Section 62 requires evidence-driven performance improvements without compromising correctness or security.

## 2. Inspected repository baseline

Revision `86953f4af2459c3a3ebc598397e77fa47938c9af`: destination absent. Inspected AGENTS section 54 and the first 8,500 characters each of `src/quantum/benchmarking/mod.rs` and `src/quantum/hardware/simulator.rs`. The benchmarking facade assigns reproducibility metadata to benchmarking but calibration, simulator implementation and canonical IR to their respective owners. Its documented future `core/provenance.rs` and `core/reproducibility.rs` are not evidence of implemented APIs. The simulator documents explicit seed replay for the same circuit, configuration and version. Its process-local `AtomicU64` seed counter starts at one; implicit seed assignment can depend on invocation ordering. Its schema identifier is `zamani.quantum.hardware.simulator`, schema version 1 and implementation version 1.0.0. Default limits and numerical tolerance are simulator policy, not universal benchmark limits. No cross-platform replay experiment was executed. Historical import paths and future module declarations MUST be reconciled against actual owning interfaces before implementation.

## 3. Ownership and placement

`README.md` governs admission; `methodology.md` governs experiment design; this document governs material closure, provenance and replay; statistical analysis and regression documents govern decisions. Domain protocols own workload semantics. Danga owns build resolution and artifact identity; ZUR owns execution lifecycle; ZHAL and quantum hardware own device observations. Benchmarking consumes their records without inventing competing identities, calibration authorities or execution engines. No new crate or dependency is authorized. Keep benchmark-only instrumentation outside semantic core dependencies. Component tests verify local contracts; cross-component replay tests verify actual boundaries.

## 4. Reproduction contract

Before execution record a logical manifest containing the following fields. This is not a wire schema or a new Rust type declaration.

| Field | Required meaning |
|---|---|
| Subject | Immutable source revision, dirty-tree material digest if applicable, artifact identity |
| Workload | Protocol and generator versions, canonical input identity, parameters and fixture provenance |
| Build | Toolchain, target, resolved dependency closure, features, flags, build environment |
| Execution | Engine and provider identity, execution mode, effective configuration, resource policy |
| Randomness | Algorithm and version, seed or protected replay reference, stream partitioning |
| Environment | Relevant hardware, firmware, OS, drivers, topology, calibration and measurement conditions |
| Observations | Raw observation identity, units, clock domain, trial ordering, failures and missing samples |
| Analysis | Method version, comparison rule, uncertainty, exclusions and stopping rule |
| Authority | Authorization scope, data classification, retention and permitted destinations |
| Disposition | Completeness, limitations, integrity verification and review status |

Each field MUST distinguish known, unknown, not applicable and withheld where relevant. Unknown mandatory material prevents the corresponding reproducibility claim. Withheld secrets MUST NOT be replaced by fabricated values. A manifest is not proof that the referenced materials were used; bind execution receipts and observations to the actual subject.

## 5. Independent implementation sequence

First define the approved logical record and validation rules using existing canonical identities. Next implement deterministic encoding and material verification, then local manifest construction, observation binding, replay planning, execution adapters, analysis comparison and report admission. Each unit MUST have an independent test contract and explicit integration dependencies. Do not introduce placeholder APIs for future modules. A replay planner MUST be testable without hardware, network or process-global initialization. Register completed modules only after their dependencies and verification are ready. Any persistent format requires separate versioning approval.

## 6. Material closure and identity

Record exact source content, including generated inputs, submodules, patches and build scripts when relevant. A branch or mutable tag is not an immutable revision. A clean commit does not identify externally generated files. Resolve aliases before identity comparison. Record the effective dependency graph and compiler binary identity, not merely package names. Use approved digest algorithms and canonical encodings; verify bytes before use. A digest establishes content identity, not authorization or authenticity. Record trust evidence separately. Missing material MUST produce a typed incomplete or unavailable disposition rather than silently resolving a newer version. Preserve source-to-artifact linkage and distinguish host tools from target artifacts. Never hash credentials into publicly visible identifiers. Canonical encoding MUST reject ambiguous duplicate keys and unsupported mandatory fields. A changed manifest field invalidates only claims whose dependencies include that field; absent dependency evidence requires conservative invalidation.

## 7. Environment and measurement conditions

Capture CPU architecture and relevant instruction features, accelerator model, memory configuration, OS/kernel, runtime and driver versions, compiler flags, clock source, power policy, thermal state, concurrency, affinity and contention where material. Record actual rather than requested configuration. Distinguish cold start, warm state, cache hit and cache miss. Capture setup, transfer, queue, execution and teardown boundaries separately when claimed. Unknown temperature or frequency is not zero. Environment snapshots MUST be associated with trial intervals; a later snapshot cannot establish earlier conditions. Host and device clocks MUST NOT be subtracted without an approved synchronization model and uncertainty. Physical calibration snapshots are observations, not reservations or guarantees of future behavior. Record measurement overhead and instrument resolution. Avoid collecting machine identifiers unrelated to the claim.

## 8. Randomness and deterministic replay

Explicitly inject randomness through approved interfaces. Record generator algorithm/version and actual effective seed, not only the requested seed. For parallel generation derive streams from stable logical trial identities using a documented scheme rather than worker arrival order. Preserve stream separation between workload generation, sampling, noise and analysis. Reusing a seed with a changed generator or traversal order does not establish identical inputs. Record canonical generated workload digests; preserve actual workload material when regeneration cannot be guaranteed. Do not expose cryptographic secrets or use benchmark seeds as security entropy. For real quantum measurements preserve observed counts and trial identity; a replay of recorded observations is analysis replay, not a new hardware experiment. The simulator's implicit atomic counter is not a portable experiment identity. Where actual seed recovery is unavailable, mark seed-based replay unavailable rather than guessing it. Numerical differences from floating-point implementation or reduction order require a declared equivalence policy.

## 9. Replay classes and admission

| Class | Acceptance rule |
|---|---|
| Material replay | All required immutable inputs verified against recorded identities |
| Build replay | Artifact bytes match when byte reproducibility is claimed; otherwise approved semantic evidence |
| Workload replay | Canonical generated inputs match, including ordering where semantic |
| Deterministic execution | Outputs match under declared equivalence and conditions |
| Analysis replay | Same observations and method yield equivalent reported statistics |
| Statistical replication | Independent observations satisfy predeclared comparison and uncertainty rules |
| Physical replication | Device conditions and protocol satisfy declared comparability criteria |

Do not collapse these into one boolean. A successful analysis replay does not imply execution replay. A different device may support a valid replication but not identical environment reproduction. Statistical agreement is not equality of individual samples. A failed replication is evidence to investigate, not automatic proof of an implementation defect. Report scope and uncertainty separately for each claim.

## 10. Replay lifecycle

Validate manifest and authority before accessing materials. Resolve and verify local content first; network retrieval requires explicit permission. Check compatibility and resource feasibility before acquiring resources. Bind actual acquired resource and execution identity to the new run. Execute using the recorded plan or an explicitly approved adaptation; record deviations before interpreting results. Preserve raw observations, including failed trials. Compare using the original approved analysis policy or clearly label a new analysis. Publish a new immutable report linked to the original, never overwrite the original record. Cancellation stops new work, preserves completed observations and records uncertain remote state. Release confirmation is distinct from local handle disposal. A replay request does not authorize remote execution, billing, upload or access to protected data.

## 11. Quantum reference contract

Record canonical circuit identity, generator version, width/depth, logical-to-physical mapping, routing and schedule identity, gate set, shot plan, measurement basis, noise model and calibration provenance where applicable. For simulation record engine/schema/version, effective configuration, seed, numerical precision and initial state. Distinguish simulated, emulated and physical observations. For quantum volume preserve per-circuit identities, heavy-output reference method, observed counts, confidence method and threshold. The independent estimator consumes statistical inputs; it does not certify circuit generation or device execution. Its theoretical volume is not measured achievement. A changed calibration or noise model is a new experimental condition. Never claim exact physical measurement replay from a seed. For QEC preserve code, decoder, syndrome source, noise assumptions and logical-error denominator; a changed decoder is a changed subject. Unknown physical calibration MUST NOT be replaced with simulator defaults.

## 12. Domain-specific obligations

| Domain | Reproduction material and oracle |
|---|---|
| Frontend/compiler | Source bytes, grammar and pass pipeline versions, flags, diagnostics and artifact identity; verify semantic contract |
| ZUIR | Canonical IR snapshot, dialect registry, verifier and pass versions; verify coverage and equivalence |
| Classical | Numeric types, precision, rounding, reduction order, input shape; compare using operation-specific oracle |
| Quantum | Circuit, shots, mapping, calibration, engine and protocol; distinguish observed and derived data |
| HDL | Design, constraints, synthesis tools, device, timing model, testbench and clock assumptions; distinguish simulation from silicon |
| AI | Model and tokenizer identities, preprocessing, precision, batch shape, decoding and dataset provenance; verify quality as well as speed |
| Hybrid | Partition and transfer boundaries, feedback and synchronization, component identities; verify end-to-end result |
| Distributed | Topology, membership, consistency policy, message/fault schedule, clock assumptions; distinguish replayed from live network |
| ZUR | Execution mode, service versions, resource lease and cancellation outcomes; verify lifecycle evidence |
| ZHAL | Device capability and actual configuration, firmware and adapter version; verify observation origin |
| Danga/tooling | Dependency closure, cache state, host tools, target and workspace snapshot; verify output identity and correctness |

Future domains MUST define their own material closure and equivalence criteria without changing existing canonical representations or introducing a closed universal domain list.

## 13. Resources and scalability

Replay MUST obey effective invocation budgets for memory, storage, work, time, concurrency, shots and provider usage. Limits are configurable policy or actual capacity, not architectural ceilings. Use checked arithmetic and bounded streaming for large manifests and observations; account for decoded size and temporary copies. Verify material before allocation or execution where practical. Distinguish unavailable resources, unsupported features, invalid input, cancellation and exhaustion. A smaller workload chosen to fit resources is a different experiment; never silently substitute it. Partial evidence MUST identify completed trials and missing material. Budget exhaustion cannot become a passing comparison. Do not require every historical artifact to fit in memory simultaneously. A replay plan should estimate required resources and explain uncertainty without claiming reservation.

## 14. Security, privacy and sovereignty

Treat manifests, artifacts and observations as untrusted input. Validate schema, identity, path containment, archive expansion and mandatory extensions before use. No automatic execution of scripts or downloaded artifacts. Use scoped authorization at each protected effect. Store secrets separately; record only approved references and nonsecret configuration. Redact private paths, identifiers and data without hiding material limitations. Offline reproduction MUST not silently contact registries, telemetry services or providers. Export requires explicit authority and data classification. Preserve provenance of redacted derivatives and distinguish their digest from the original. A signature does not establish semantic correctness. A stale trust record is not current permission. If a historical toolchain is unsafe to execute, preserve inert material and use approved isolation or analysis-only replay. Retention and deletion must follow applicable authority; no indefinite retention assumption.

## 15. Evidence and long-term preservation

Keep immutable original observations, analysis inputs and derived reports linked by identities. Record exact commands or equivalent structured invocation, exit status, tool versions, trial outcomes and effective settings. Preserve failed and excluded trials with reasons. A report MUST state whether reproduction was attempted, completed, incomplete or not attempted. Do not label a planned replay as executed. Preserve format versions and migration history; retain original bytes when authorized. Validate migrated records against independent fixtures and identify any loss. A report should remain interpretable without access to the original provider. If material becomes unavailable, downgrade the replay claim without erasing the historical observation. CI artifacts with finite retention are not a durable archive by themselves. Publication MUST be atomic where supported; otherwise record incomplete publication and reconcile. Never publish a partial record as complete.

## 16. Integration contracts

| Boundary | Producer obligation | Consumer obligation | Failure behavior |
|---|---|---|---|
| Workload generator | Versioned inputs and actual workload identity | Verify material and order | Reject mismatch |
| Danga/build | Resolved closure and artifact identity | Verify artifact and target | Mark missing material |
| Compiler/IR | Semantic snapshot and verification scope | Preserve canonical identity | Reject stale evidence |
| ZUR execution | Actual execution identity and lifecycle | Bind observations to run | Preserve uncertainty |
| ZHAL/hardware | Device and calibration observations | Record freshness and origin | Mark unknown conditions |
| Statistics | Versioned method and assumptions | Compare declared estimand | Inconclusive if unsupported |
| Security/storage | Authorized access and integrity evidence | Verify before use/export | Fail closed |
| CI/reporting | Actual job outcome and evidence references | Distinguish skipped/failed/complete | No false success |

These are responsibility contracts, not new interfaces. Each adapter MUST document canonical types, ownership, error mapping, cancellation, resource accounting and tests before implementation.

## 17. Review and maintenance

Reviewers MUST check material closure, claim class, oracle independence, actual configuration, seed handling, environment comparability, privacy and completeness. Reproduction evidence is revision-bound. Changes to generator, compiler, runtime, calibration, metric definition, analysis method or relevant environment require reassessment. Preserve old baselines rather than rewriting them to match new results. Approve any exclusion or migration explicitly. Do not weaken comparisons to obtain a passing replay. An independent reviewer should be able to reconstruct the claim from the record without private undocumented knowledge. Record unresolved material and responsible authority. Review does not authorize source changes or external effects.

## 18. Mandatory acceptance scenarios

The following are required design scenarios, not executed test results. Each applicable implementation MUST map them to executable tests or approved alternative evidence.

| ID | Scenario | Stimulus | Required outcome |
|---|---|---|---|
| BR-01 | Mutable branch | Resolve the same branch after its head changes | Reject identity substitution; preserve original revision |
| BR-02 | Dirty source | Change an uncommitted input | Material identity changes |
| BR-03 | Generated input | Omit a generated source required by build | Material replay incomplete |
| BR-04 | Dependency drift | Resolve a different dependency version | Reject original build claim |
| BR-05 | Compiler drift | Replace compiler binary with same display version | Detect binary identity mismatch |
| BR-06 | Artifact corruption | Alter artifact bytes | Reject before execution |
| BR-07 | Alias | Use two aliases for same verified material | Resolve canonical identity without duplicate authority |
| BR-08 | Missing offline material | Disable network and remove required fixture | Return unavailable without network access |
| BR-09 | Unknown field | Supply unknown mandatory schema extension | Reject unsupported contract |
| BR-10 | Duplicate key | Decode ambiguous manifest keys | Reject ambiguous record |
| BR-11 | Seed replay | Repeat same generator and explicit seed | Verify workload digest |
| BR-12 | Generator drift | Change generator version with same seed | Require new workload identity verification |
| BR-13 | Parallel order | Reorder worker arrival | Stable logical streams remain bound to trials |
| BR-14 | Implicit seed | Run simulator without recoverable effective seed | Do not claim exact seed replay |
| BR-15 | Randomness separation | Change analysis seed only | Workload identity unchanged; analysis provenance changes |
| BR-16 | Quantum shots | Repeat physical circuit with same seed | Treat as independent observations |
| BR-17 | Simulator origin | Submit simulated counts as hardware data | Reject origin claim |
| BR-18 | Calibration drift | Use changed calibration snapshot | Mark changed conditions |
| BR-19 | QV theoretical | Provide only theoretical volume | Reject achieved-volume claim |
| BR-20 | Clock domains | Subtract unsynchronized device and host timestamps | Reject unsupported duration |
| BR-21 | Warm state | Compare cold run with warm cache | Separate strata or reject comparison |
| BR-22 | Unknown sensor | Omit thermal observation | Record unknown, not zero |
| BR-23 | Precision change | Change numerical precision | Apply approved equivalence or reject comparison |
| BR-24 | Analysis replay | Recompute same statistic from same observations | Verify analysis only |
| BR-25 | Statistical replication | Use independent samples with declared interval | Evaluate predeclared rule, not sample equality |
| BR-26 | Failed trial | Inject provider failure mid-run | Preserve failure and completed observations |
| BR-27 | Cancellation | Cancel after remote submission | Record uncertainty until confirmed |
| BR-28 | Budget | Set insufficient memory budget | Reject or incomplete without silent workload reduction |
| BR-29 | Overflow | Supply unrepresentable observation size | Typed failure before unsafe allocation |
| BR-30 | Streaming | Process corpus larger than memory budget | Bound live memory or report resource limit |
| BR-31 | Path escape | Manifest references outside authorized root | Reject access |
| BR-32 | Secret | Include credential in metadata | Reject or authorized redact before publication |
| BR-33 | Export denial | Attempt unauthorized report upload | No external effect |
| BR-34 | Stale trust | Replay using expired trust evidence | Require current authorization |
| BR-35 | Migration | Convert historical record with lost field | Preserve original and declare loss |
| BR-36 | Retention | Remove expired CI artifact | Downgrade replay availability, retain authorized history |
| BR-37 | Skipped CI | Skip benchmark job | Report not executed |
| BR-38 | Partial publication | Interrupt report write | No complete report claim |
| BR-39 | Baseline change | Alter metric definition | Invalidate direct comparison |
| BR-40 | Future domain | Add new substrate with independent oracle | Extend via approved contracts without redefining existing identities |

## 19. Completion gates

A reproducibility implementation is complete only when its approved file contract, canonical integration, validation, resource and cancellation behavior, deterministic encoding, privacy review, applicable acceptance scenarios and actual verification evidence are complete. A benchmark report is admissible only for the reproduction classes supported by its material and evidence. Missing required evidence MUST block the corresponding claim. No universal numerical tolerance, sample count, retention duration or hardware ceiling is established here. Required CI checks MUST distinguish execution failure, skip, cancellation and success. The current documentation task does not implement or run these checks.

## 20. Outstanding decisions and final declaration

Owner approval is required for persistent manifest schema, digest and signature policies, shared replay infrastructure, dependency selection, historical artifact retention, provider access policy, statistical replication criteria and mandatory CI enforcement. The inspected simulator's implicit seed mechanism requires explicit provenance handling; whether existing results expose the actual seed was not established by the inspected excerpt. Do not silently change that interface. This document does not authorize modifications to source, CI, dependencies or repository branches. It establishes a proposed contribution procedure consistent with the engineering constitution. Every reproducibility claim MUST remain limited to its actual evidence, and future implementations MUST preserve Safe Rust, independent-file completion, canonical ownership and POCO-REAF.
