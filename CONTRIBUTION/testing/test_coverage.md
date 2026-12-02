# Test Coverage

Path: `CONTRIBUTION/testing/test_coverage.md`

Status: Proposed normative contribution standard; subject to repository approval.

## 1. Purpose and authority

Coverage MUST establish which obligations have been exercised, by which tests, under which conditions, and with what outcomes. Execution frequency is not correctness. AGENTS.md §§60–64 govern meaningful assertions, test organization, performance, diagnostics and CI. All thirteen preceding testing documents complement this standard. The owning language, public interface, mathematical and security specifications determine the required behavior. Safe Rust, canonical ownership, independent-file implementation and POCO-REAF remain mandatory. This document authorizes neither source changes nor new dependencies.

## 2. Inspected repository baseline

At commit `86953f4af2459c3a3ebc598397e77fa47938c9af` the target document was absent. The complete `.github/workflows/ci.yml` declares a coverage job dependent on the test job, running on Ubuntu stable Rust. It installs cargo-tarpaulin without an explicit version and invokes `cargo tarpaulin --out Xml --output-dir ./coverage --timeout 120` with `continue-on-error: true`. Upload runs with `if: always()` and retention of 14 days. Neither upload nor a green workflow proves that profiling succeeded or that all expected reports exist. The timeout is a campaign setting, not a language limit. The final gate depends on fmt, clippy, test, wasm and audit, but explicitly checks only fmt and test results. Coverage is not a gate dependency. The ordinary test matrix uses Linux, macOS and Windows with stable, beta and nightly except Windows nightly; it does not explicitly exercise a complete feature matrix. Documentation tests tolerate failure. WASM is a library cross-build, not a target execution test. These are static configuration observations, not measured coverage results or confirmed branch-protection settings. No workflow modification is authorized here.

Informative reference: https://doc.rust-lang.org/rustc/instrument-coverage.html describes compiler instrumentation, raw profiles and coverage mapping, and distinguishes function, instantiation, line and region metrics. Tool selection and supported metrics MUST be verified for the actual toolchain; this reference does not mandate LLVM or replacing the existing tool.

## 3. Ownership and placement

Component owners define obligation inventories and tests at existing boundaries. Integration owners define cross-component journeys and combinations. CI owns execution coordination, not the expected semantic result. Verification owners admit evidence; coverage collectors MUST NOT grant semantic validity, authorization or physical resource availability. Reuse actual test locations and canonical identifiers. A proposed shared collector or registry requires an approved design and MUST NOT create a competing test identity, domain catalog, resource manager or error hierarchy. Generated coverage artifacts are not source files; retain them according to approved evidence policy.

## 4. Coverage contract

Each campaign MUST declare subject revision and artifact digest, component and contract revision, obligation identifier, applicability predicate, expected oracle, test case identities, required environment cells, metric definition, exclusions, budget, evidence source and acceptance policy. An obligation may require more than one test or cell; an individual test may cover multiple obligations only where its assertions establish each independently. Record execution status separately from assertion outcome and measurement status. A passing test with missing coverage mapping is a passing test with unavailable structural coverage, not a fully measured obligation. A failing test may have executed every region but cannot discharge a correctness obligation.

The logical states are unplanned, planned, not executed, exercised, satisfied, failed, incomplete, unsupported and not applicable. These are documentation concepts, not a new Rust enumeration. Unsupported mandatory requirements block admission. Not applicable requires evidence and owner review; it is not inferred from absent instrumentation. A required obligation with no mapped tests is a gap. Empty required coverage inventories do not automatically satisfy completion.

## 5. Independent implementation sequence

First establish inventory and identity adapters using the owning contracts; then define applicability and metric semantics; then implement pure evidence validation and aggregation with independently derived fixtures. Implement collection adapters only after their input and output contracts exist. Integrate runners, profile materialization, quality gates and reporting last. Register modules only when files exist and contracts are established. Test each independent file before integrating dependent files. A proposed harness must document exports, invariants, errors, resource and cancellation behavior, dependency direction, compatibility, and negative tests. Do not introduce dependencies merely to display percentages.

## 6. Structural code coverage

| Metric | Denominator | Required interpretation |
|---|---|---|
| Function | Eligible functions | At least one observed execution, not all instantiations |
| Instantiation | Eligible concrete instantiations | Distinct generic/macro realizations within measured scope |
| Line | Eligible executable source lines | Execution only; multiple decisions per line can remain untested |
| Region | Instrumented executable regions | Tool-defined source mapping, not semantic obligations |
| Branch | Eligible decision outcomes | Count outcomes separately; disclose unavailable metrics |
| Condition | Eligible atomic predicate outcomes | Record short-circuit behavior and feasibility |
| MC/DC | Eligible independent condition effects | Apply only where the governing safety contract requires it and metric support is established |

For each metric compute covered eligible units divided by all eligible units, using unique stable identities within a compatible mapping. Report integer numerator and denominator alongside percentage. Zero denominator is not applicable or unavailable, never automatic 100%. Excluded units and their reasons MUST be recorded separately. Unknown mapping is not zero execution. A tool that cannot measure a metric MUST NOT estimate it from line counts. Generated code, macros, generics, optimization, inlining and conditional compilation require explicit treatment. Distinguish production code, harness code and dependencies. A report MUST identify whether function instantiations were merged, whether doc tests were included and which binaries were instrumented. Never merge incompatible maps by filename and line alone.

## 7. Requirement and semantic coverage

Map each approved requirement to observable assertions and required execution cells. For a requirement to be satisfied, all mandatory mapped assertions MUST complete successfully, under applicable assumptions, with current evidence. Test enumeration alone is insufficient. Verify positive behavior, rejection, boundaries, state transitions, forbidden effects, error identities and preservation of prior state where promised. A parser accepting a token sequence does not verify its semantics; semantic success does not verify lowering; structural IR validation does not establish equivalence; successful submission does not establish execution completion. Keep the evidence chain explicit from source through lexer, parser, AST, semantics, ZUIR verification, domain matching, lowering, backend, artifact and actual target where required. A runtime-free artifact must not require ZUR just to satisfy a coverage collector.

Report satisfied/required obligations separately from executed/planned tests and structural code metrics. Where a requirement has several mandatory cells, report cell coverage and overall satisfaction; do not count one passing cell as full requirement satisfaction. Record partial evidence without promoting it. When a contract changes, invalidate mapped results affected by its semantics or evidence assumptions. Preserve evidence for unchanged obligations only when equivalent scope is demonstrated.

## 8. Decision, boundary and failure coverage

Identify each externally meaningful decision and lifecycle transition, including denial and recovery. Exercise valid transitions and invalid transitions with no unauthorized effects. Enumerate meaningful boundary classes from actual types and policies: empty, singleton, exact limit, just below and just above when representable, largest supported representation, overflow, malformed data and unknown extensions. An unreachable branch requires a justified invariant or proof under the measured configuration. Do not manufacture invalid Rust values using unsafe code to reach an impossible branch. Distinguish defensive validation from impossible states. Fault injection MUST use established interfaces and preserve the production path being evaluated. Confirm that a rejected request does not call a protected backend where the contract prohibits that effect. Check resource accounting and publication state after failures, not simply the returned error.

## 9. Feature, platform and provider matrix

Construct required cells from actual manifests, target capabilities, public support promises, ABI versions, execution mode, toolchain, provider and applicable configuration. Record exact feature resolution rather than merely the command spelling. Include default, minimal and supported nondefault combinations, incompatible combinations with expected rejection, and interactions that alter semantics or dependencies. Pairwise selection may supplement, not replace, mandatory high-risk combinations. Cross-compilation, emulation, simulation, physical execution and provider-specific execution are distinct evidence classes. Record unsupported configurations explicitly. Never report an entire operating system family or hardware technology as covered from a single target. A new platform adds obligations through its canonical capability contract, not a hardcoded closed matrix. Use configurable campaign budgets and risk-based scheduling; deferred required cells remain incomplete. No single vendor or external service may become a universal testing prerequisite.

## 10. Mathematical and statistical coverage

Partition mathematical spaces according to preconditions, algebraic structure, conditioning, singularities, representation and algorithmic branches. Test exact results using independent references; approximations require justified error metrics and operation-specific tolerances. Exercise cancellation, overflow, rounding, nonfinite values and convergence according to actual semantic contracts. Record generator distribution and explored input classes; a random seed or iteration count is not a measure of complete mathematical coverage. For statistical claims specify sample design, confidence procedure, independence assumptions and decision criteria before observing results. Coverage of code that computes an interval is not coverage probability of the interval estimator. Quantum tests distinguish logical semantics, simulator observations and physical samples; measurement probability, noise, calibration and uncertainty cannot be replaced by structural code coverage. Formal proof obligations remain separately admitted and must identify assumptions and verified properties.

## 11. Security, privacy and resource coverage

Map threat-model assets, trust boundaries, authorization decisions, isolation controls, integrity checks, data flows and recovery obligations to assertions. Cover both allowed and denied requests, missing or stale evidence, invalid credentials and uncertain provider state. No successful security test grants permission to a later request. Test secret non-disclosure in logs, reports, crash dumps, corpus files and coverage artifacts. Profile metadata may reveal paths, symbols and environment identifiers; protect it according to classification. External telemetry or artifact upload requires appropriate authorization. Use synthetic fixtures without real credentials. Cover budget admission, accounting overflow, allocation failure, cancellation before and during work, rollback, reclamation, and uncertain remote release. Test exact operation-scoped limits without transforming fixture values into architecture ceilings. Absence of allocation failure in a normal run does not exercise failure handling.

## 12. Concurrency and distributed coverage

Describe concurrency coverage by relevant ordering classes, synchronization events, cancellations, task lifecycle transitions and fault schedules, not just thread count. Controlled schedules and replay MUST distinguish explored schedules from unexamined schedules. Test competing reservation and release, duplicate delivery, lost acknowledgments, partitions, stale identities, retry and recovery. Check invariants across observers and conservation of ownership. Instrumentation may perturb timing; use complementary uninstrumented tests where timing or scheduling is material. A successful finite stress run establishes only its observed conditions. Do not claim absence of deadlocks or starvation without the applicable proof or evidence. Record scheduler policy, clock assumptions and trace provenance. A timeout is a diagnostic or budget outcome, not proof of a deadlock without supporting evidence.

## 13. Domain-specific obligations

| Authority | Required coverage classes |
|---|---|
| Frontend | Syntax alternatives, token boundaries, recovery, source locations, complete consumption and invalid semantics |
| ZUIR | Operation schemas, control and data dependencies, verification stages, deferred findings and pass preservation obligations |
| Classical | Numeric laws, collections, aliasing, ownership, reductions, concurrency and conversion legality |
| Quantum | Gate/control semantics, measurement, noise, QEC witness and bound distinctions, routing and timing constraints |
| HDL | Clock/reset behavior, event ordering, width/sign semantics and target-specific synthesis constraints |
| AI | Shape/dtype, operator semantics, numerical stability, preprocessing and model provenance |
| Hybrid | Cross-domain binding, effect ordering, feedback, data conversion and partial failure |
| Distributed | Protocol versions, authentication, ordering, idempotency, partitions and recovery |
| Backend/ZHAL | Target mapping, capability rejection, ABI, artifact validation and physical versus simulated evidence |
| ZUR/stdlib | Service contracts, policy enforcement, lifecycle, resource leases, compatibility and optional runtime boundaries |
| Danga/tooling | Dependency graph and manifest validation, cache identity, offline operation, transactional publication and diagnostics |

These classes are not a closed domain enumeration. The actual owning specifications supply applicable obligations and stable identities. No domain may be marked ready simply because its facade or module declarations are executed.

## 14. Instrumentation and evidence integrity

Collect profiles in isolated campaign directories. Bind profiles to exact binaries and source maps, toolchain, flags, features, target, collector version, test invocation and environment. Reject mismatched, corrupt or stale profiles; distinguish partial collection after a crash or cancellation. Use unique profile identities across processes and shards. Merge only compatible units with documented mapping and deduplication. When comparing different revisions, preserve each denominator and map changed obligations explicitly; use semantic mappings where available. Do not add percentages across shards. Protect path resolution and treat report input as untrusted; bound decoded report size, graph traversal and aggregation by configured budgets. Use checked arithmetic for counts and ratios, streaming aggregation where appropriate and deterministic ordering of results. No hidden network, automatic package installation or global cache mutation is authorized by this specification.

## 15. Execution, thresholds and CI admission

Before running, freeze the required inventory, scope, exclusion policy, metric type, baseline, approved threshold if any, commands and environment. Record successful commands, failures, skips, filtered tests, cancellations and collector failures independently. A threshold is a versioned policy for a specified metric, scope and risk class, not a universal architecture constraint. New or modified critical obligations require direct evidence regardless of aggregate percentage. Review regression in both numerator and denominator; deleting code or excluding files may raise percentages without improving verification. A mandatory check whose collector fails is incomplete or failed according to policy, never pass. Optional measurement failure remains visible. The observed CI configuration must not be described as enforcing coverage admission until an authorized change and successful execution establish that property. Evidence uploaded by CI must be validated for completeness and identity; the retention period alone does not establish historical reproducibility.

## 16. Integration contracts

| Boundary | Inputs and outputs | Failure and ownership rule |
|---|---|---|
| Contract owner → inventory | Versioned obligations, applicability, oracle references | Missing or conflicting contract blocks mapping; owner resolves |
| Test owner → runner | Stable test IDs, fixtures, assertions, required cells | Missing fixture or disabled test remains incomplete; runner cannot invent a pass |
| Runner → collector | Subject identity, commands, binaries, profiles, outcomes | Preserve failure/skip/cancel; reject incompatible profiles |
| Collector → aggregator | Metric-specific eligible units, hits, mapping identity | Deduplicate only compatible units; reject malformed or undefined denominator |
| Domain verifier → admission | Assertion outcomes and independent evidence | Structural coverage cannot override rejected semantic evidence |
| Resource/security authority → campaign | Budgets, permissions, isolation and data policy | Stop or defer without bypassing authorization or leaking data |
| Aggregator → CI gate | Required cell status, gaps, exclusions, evidence references | Missing mandatory evidence blocks admission; no empty success |
| Evidence store → reviewer | Immutable subject-bound report, provenance, retention status | Stale or unavailable evidence invalidates dependent claims; no automatic approval |

Each integration must preserve canonical errors and identities. The table defines logical exchange contracts, not new public Rust signatures or a persistence schema. Adapters must be implemented only after their actual owners and interfaces have been inspected.

## 17. Review, maintenance and invalidation

Review obligation coverage on changes to semantics, tests, features, toolchains, dependencies, target descriptors, provider versions, fixtures, exclusions and instrumentation. Recompute affected mappings or justify reuse. Record risk and disposition of uncovered areas. Exclusions require exact scope, technical justification, authorization and review triggers; never introduce blanket exclusions for inconvenient failures. Mutation testing may assess assertion sensitivity where approved; surviving mutants require interpretation, and equivalent mutants must be justified, not counted as faults automatically. Never alter production behavior to improve a report. Maintain historical evidence and migration fixtures under approved retention and privacy policies. Review test discovery to identify accidentally unregistered or ignored tests. A report should expose regressions even when overall percentages improve. Coverage obligations remain open until all required evidence is verified or the governing contract is explicitly amended.

## 18. Mandatory acceptance scenarios

The following are required scenarios for applicable coverage infrastructure; they are specifications, not executed results. Fixture quantities are illustrative and impose no production limits.

| ID | Setup and action | Required observation |
|---|---|---|
| COV-01 | Eligible function invoked once with two feasible branches | Function covered; unexecuted branch remains uncovered |
| COV-02 | Execute one instantiation of a generic function | Function coverage does not imply all instantiations covered |
| COV-03 | Short-circuit a compound predicate | Unobserved condition outcomes remain explicitly unobserved |
| COV-04 | Collector cannot measure branch outcomes | Branch metric unavailable, not inferred from lines |
| COV-05 | Scope has zero eligible regions | Undefined/not applicable ratio, no automatic full coverage |
| COV-06 | Two compatible shards hit same unit | Union counts unit once |
| COV-07 | Merge profiles from different binary digests | Reject incompatible merge or keep separate scopes |
| COV-08 | Profile file truncated | Structured measurement failure, no fabricated zero hits |
| COV-09 | Test crashes before profile flush | Preserve failure and incomplete profiling |
| COV-10 | Passing test lacks profile | Test pass retained; coverage unavailable |
| COV-11 | Failing assertion executes every region | Structural hits recorded; obligation failed |
| COV-12 | Required test filtered out | Required cell remains not executed |
| COV-13 | Ignore annotation added to failing regression | Gap disclosed; required admission blocked |
| COV-14 | Contract obligation has no tests | Unmapped requirement reported |
| COV-15 | Required inventory accidentally empty | No vacuous completion |
| COV-16 | One of two required target cells passes | Overall obligation incomplete |
| COV-17 | Nonapplicability claim lacks justification | Exclusion rejected pending review |
| COV-18 | Cross-build succeeds without execution | Build evidence only; target execution not covered |
| COV-19 | Provider simulator passes | No physical provider claim without physical evidence |
| COV-20 | Default feature tests pass; required optional feature omitted | Optional-feature obligation remains incomplete |
| COV-21 | Unsupported combination deliberately tested | Expected rejection verified without claiming support |
| COV-22 | Parser accepts program with invalid semantic type | Syntax coverage separate from semantic rejection coverage |
| COV-23 | IR structural report succeeds; required semantic check deferred | Semantic obligation incomplete |
| COV-24 | Numeric test checks only finite output | Accuracy obligation not discharged without justified oracle |
| COV-25 | Statistical sample independence not established | Statistical confidence claim not admitted |
| COV-26 | QEC witness found without excluding smaller weights | Upper-bound evidence not labeled exact-distance proof |
| COV-27 | Unauthorized request rejected but backend invoked | Security obligation fails despite correct error code |
| COV-28 | Coverage metadata contains private path | Apply approved redaction/access policy before disclosure |
| COV-29 | Budget rejection before allocation | Verify backend call count and unchanged accounting |
| COV-30 | Cancel during profile aggregation | Incomplete report; prior admitted evidence preserved |
| COV-31 | Remote operation acknowledgment lost | Uncertain lifecycle retained, not reported complete |
| COV-32 | Stress test passes one interleaving | Unexplored schedules remain unverified |
| COV-33 | Instrumented timing changes behavior | Record limitation and require applicable uninstrumented evidence |
| COV-34 | Exclude uncovered source to inflate percentage | Report denominator change and reject unauthorized exclusion |
| COV-35 | Remove a requirement from inventory without approval | Admission detects missing obligation/revision conflict |
| COV-36 | Collector returns failure but CI upload succeeds | Mandatory measurement remains failed/incomplete |
| COV-37 | Coverage report retained for older committee-approved baseline only | Do not apply old results to incompatible current subject |
| COV-38 | Count aggregation exceeds representation | Checked failure; no wrapping or saturated success |
| COV-39 | New domain introduces new obligation category | Register via approved extensible contract, no closed catalog restriction |
| COV-40 | All structural metrics meet thresholds but required security test fails | Release admission blocked by failed obligation |

## 19. Completion gates

A coverage implementation is complete only after scope and metric definitions are approved, test discovery and mapping validated, required obligations inventoried, collector and aggregation errors exercised, evidence identity checked, security and resource policies verified, and applicable acceptance scenarios executed with recorded outcomes. Required gaps prevent corresponding readiness claims. Reports MUST distinguish actual measurements from proposed goals and expose excluded or unsupported cells. A documentation change alone cannot establish these gates. Coverage evidence is one input to component and production readiness, not a replacement for correctness, compatibility, security, proof or operational verification.

## 20. Outstanding decisions and final declaration

The approved collector/toolchain versions, required metric thresholds by risk class, persistent evidence schema, full feature/target/provider matrix, historical retention, exclusion approval mechanism and mandatory CI enforcement require owner decisions. Existing CI observations are not permission to change workflows. No executable coverage campaign was run for this document. Relevant repository files were inspected; this is not a repository-wide source audit. This standard preserves Safe Rust, canonical authority, extensibility, configurable resource limits, offline operation, independent implementation and Program Once, Compile Once, Run Everywhere, Anywhere, Forever (POCO-REAF). All coverage claims MUST remain bounded by actual evidence.
