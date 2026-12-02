# Zamani Contribution Standard — Regression Testing

Path: `CONTRIBUTION/testing/regression_testing.md`

Status: Proposed normative contribution standard; subject to repository-owner approval.

## 1. Purpose and authority

Regression testing MUST preserve established correct behavior across changes to source, dependencies, configuration, schemas, targets and execution environments. A regression is a violation of an applicable approved contract relative to a previously established behavior or capability, not merely a difference in output. A newly discovered historical defect is still a defect even when every previous release exhibited it. A test MUST NOT transform historical incorrectness into a permanent requirement.

Root and nested AGENTS.md, approved architectural decisions, canonical semantic specifications and public compatibility contracts govern expected behavior. This document complements testing/README.md, unit_testing.md, integration_testing.md, end_to_end_testing.md and verification/verification_evidence.md. It does not authorize implementation changes, new dependencies, disclosure of private incidents or changes to CI policy.

## 2. Inspected baseline

Repository: Benwellonedge28/Zamani. Commit: `86953f4af2459c3a3ebc598397e77fa47938c9af`. The target path was absent. AGENTS.md sections 60–64 require meaningful tests, prohibit weakening assertions and removing defect-revealing tests, require evidence-driven performance changes and prohibit misrepresenting skipped CI checks.

The inspected test module in `src/main.rs` checks source and explicit output parsing, missing source/output, unknown options and the neutral `.out` default. These tests characterize argument handling, not artifact durability or successful execution. A regression test for publication must exercise the publication boundary, not simply repeat argument parsing. The inspected test module in `src/zuir/verify/full.rs` checks error precedence, deferred findings, warning-only status and deterministic finding order. Its `default_report_is_valid_but_has_no_completed_stages` test explicitly characterizes an empty report as Valid. This MUST NOT be used as proof of completed verification. A separate admission regression MUST require the expected stages and subject binding. Changing the existing report contract requires approved reconciliation rather than silently reversing its assertion.

These are static observations, not executed tests or confirmed newly reproduced incidents. Existing tests elsewhere have not been exhaustively inventoried.

## 3. Ownership and placement

The component owning the violated contract owns the minimal regression. A consumer owns additional tests of its interpretation of that contract. Cross-component regressions belong at the nearest real integration boundary; user-visible failures require an end-to-end case when lower-level evidence cannot establish the outcome. Do not introduce a second compiler, runtime, verifier, identifier system or fixture registry solely to test a defect. Use existing test modules and approved test directories; inspect crate layout and feature gates first. Safe Rust applies to harnesses and fixtures as well as production code.

## 4. Incident-to-regression record

Each regression MUST record a stable issue reference or locally scoped incident identity, affected contract and version, affected subject revision, observed versus required behavior, input identity, configuration and environment, oracle rationale, reproduction instructions, required test boundary, resource policy, security classification and disposition. Link the correction revision and resulting evidence without replacing the original incident record. An issue number is not a proof of causation. An incident may have multiple independent causes and tests; one test may cover multiple obligations only when each is explicitly mapped.

The record is a logical contract, not a new mandatory serialized format. Do not store credentials, customer payloads, private paths or unapproved provider data in public records. A restricted incident may use a sanitized public reference and an authorized private evidence location.

## 5. Reproduction and correction sequence

1. Resolve the applicable contract and inspect the actual affected revision and dependency closure.
2. Preserve the original observation and identify the earliest known affected revision if evidence permits; do not invent a last-known-good revision.
3. Reproduce in an isolated authorized environment with explicit inputs, toolchain, features, seed and budgets. Record nonreproduction honestly.
4. Reduce the case while preserving the same violated property and failure mechanism; retain the original privately when necessary.
5. Establish an independent expected outcome from the contract, reference mathematics or reviewed fixture.
6. Execute the proposed test against the affected revision when feasible. Confirm it fails for the intended reason rather than a missing dependency or unrelated build error.
7. Correct the owning implementation under separate authorization; execute the same test against the corrected revision and relevant neighboring cases.
8. Verify the actual integration and compatibility boundaries, publish evidence, and retain the regression in the applicable suite.

When the historical revision cannot be built, record why, use an approved reconstruction or independent counterexample, and distinguish reconstructed from original reproduction. A failing old run is desirable evidence, not permission to execute vulnerable historical code outside isolation. A passing new run alone is not proof that the test detects the original defect.

## 6. Oracle and baseline discipline

A baseline MUST identify the exact artifact, source and dependency revisions, semantic contract, toolchain, target, feature set, input, comparison method and relevant environment. Distinguish normative expectations from characterization snapshots. The implementation under test MUST NOT generate its own unquestioned expected result. Golden files require independent review of their semantic content and explicit update authorization. A diff is evidence of change, not evidence that the change is wrong or correct.

Compare exact values when exactness is required; compare semantic equivalence where representation is intentionally flexible; compare statistical properties only under a justified sampling model. Normalize only fields explicitly declared irrelevant, such as a temporary directory prefix in a diagnostic where path identity is not the property. Never normalize away error codes, ordering guarantees, ownership violations, missing records or security-relevant metadata. Preserve original and normalized digests where applicable.

## 7. Test sensitivity and neighboring cases

A regression MUST fail when the protected property is violated. Prefer a minimal failing input plus nearby valid and invalid cases that distinguish the root cause from an accidental special case. Where practical, demonstrate sensitivity with the original revision or a controlled mutation that reintroduces the fault; never ship the mutation. A test that asserts only absence of panic is insufficient for a wrong-result defect. Assert the result, typed error, side effects, state transitions and resource cleanup relevant to the contract. Do not catch and discard unexpected failures. A broad `is_err` assertion may be appropriate only if every error is contractually equivalent for the tested obligation; otherwise assert the stable variant or code.

## 8. Compiler and representation regressions

Preserve lexical token boundaries, source ranges, parser consumption and recovery distinctions, AST invariants, semantic resolution, ZUIR identity and verification coverage, domain lowering, optimization legality and target artifact meaning. A parser recovery result MUST NOT be promoted to a complete valid program. A transformation regression MUST compare pre/post observable semantics under the approved model, not simply graph size or successful verification. An empty ZUIR report MUST NOT satisfy a required-stage admission gate. Unknown mandatory extension semantics MUST remain unsupported or incomplete, not silently dropped. Use canonical IDs and schemas; preserve old serialized fixtures only under the declared compatibility policy.

For CLI defects distinguish argument parsing, compiler API invocation, output publication and actual execution. A stale artifact left after failed compilation MUST NOT be counted as the newly generated artifact. Publication failure tests must verify the declared atomicity and preservation contract once approved; do not claim the current CLI already provides it.

## 9. Computational domain regressions

| Domain | Required oracle and protected boundary |
|---|---|
| Classical | Exact arithmetic or operation-specific error bound; overflow, rounding, exceptional values and shape legality. |
| Quantum IR | Canonical qubit identity, parameter semantics, measurement and control context; no universal global-phase equivalence assumption. |
| QEC | Stabilizer/normalizer membership and minimality for exact distance; bounds remain bounds. |
| ZQN | Declared channel model, normalization, correlation and approximation assumptions. |
| Routing/scheduling | Legal mapping, dependencies, resource conflicts and timing; shorter makespan is not correctness. |
| HDL | Clock/reset semantics, bit widths and observable cycle behavior under the declared model. |
| AI | Model and data identity, tensor contracts, numeric tolerances and stochastic evaluation protocol. |
| Distributed | Message identity, ordering guarantees, deduplication, partition and recovery semantics. |
| Hybrid | Classical/quantum transfer, measurement feedback and ownership across domain boundaries. |
| Runtime/backend | ABI, artifact binding, actual execution disposition and resource release. |
| Danga | Dependency identity, locked resolution, cache validity and publication transaction identity. |

A simulator result is not physical-device evidence. A finite sample is not a universal proof. A hardware calibration change is not automatically a compiler regression: distinguish environment drift from violation of the promised contract.

## 10. Compatibility and long-term preservation

Maintain representative historical artifacts, schemas, manifests and public API consumers for supported compatibility windows. Record producer and consumer versions separately. Test old-to-new and new-to-old only where the corresponding direction is promised. An unsupported mandatory field MUST fail explicitly; unknown optional fields follow the approved preservation policy. Migration tests MUST verify semantic preservation, failure behavior, idempotence where promised and preservation of original data when required. Never silently rewrite historical fixtures with the current serializer. Retirement requires documented compatibility scope, replacement coverage and approval; age alone is not a reason to remove a test. POCO-REAF does not imply perpetual availability of every provider or binary compatibility across incompatible architectures.

## 11. Determinism, concurrency and intermittent failures

Capture random seeds, generator versions, scheduling decisions where available, input ordering and environment. Use injected clocks, controlled barriers and explicit events instead of arbitrary sleeps to force relevant interleavings. Test duplicate, delayed and reordered events, cancellation races, lost acknowledgments and stale revisions. A replay must identify which nondeterministic decisions were controlled and which remain external. Repeated passes do not erase an observed failure. Report all attempts, including failed and aborted attempts; do not select only successful runs. A flaky test requires diagnosis of test, environment or implementation; quarantine is an explicit temporary disposition with owner, scope, review trigger and replacement coverage, not a successful mandatory gate.

## 12. Resource and performance regressions

Test resource accounting before allocation, checked arithmetic, aggregate budgets, cleanup on error and cancellation, and progress under supported input growth. Use caller-configured limits and injected resource failures; small fixture sizes are not architectural ceilings. Do not require exhausting host memory to test allocation refusal. Distinguish policy exhaustion from physical failure and invalid input. Record peak and cumulative quantities according to the owning contract. A resource-limited test must not be reported as complete mathematical verification.

Performance regression thresholds require approved workload, metric, measurement protocol, baseline and uncertainty treatment. Compare like-for-like configurations and report hardware, toolchain, optimization settings and sampling. Do not silently relax correctness, security or verification to restore throughput. Performance tests complement, not replace, correctness regressions. Avoid universal wall-clock thresholds in functional tests; use explicit watchdog policy for harness safety and distinguish watchdog expiration from a product timeout.

## 13. Security, privacy and sovereignty

Security regression fixtures MUST be minimized, inert by default and handled under the applicable disclosure policy. Use synthetic credentials and isolated local targets; no real account, payment, provider job or external network effect without specific authorization. Verify denial at the protected effect boundary, not merely an error message. Test stale authorization, cross-tenant identity, tampered artifact, malformed input and mandatory audit failure as applicable. Do not expose raw private incident payloads in logs, snapshots or public CI artifacts. Redaction must preserve the defect mechanism and be independently reviewed. Restricted evidence may remain local; absence of permission to export is not permission to fabricate a public substitute. No mandatory cloud service or telemetry dependency is introduced.

## 14. Failure, cancellation and transaction regressions

Inject faults at each meaningful commit boundary: before preparation, after durable intent, during external effect, after effect but before acknowledgement, during verification and during publication. Assert the owning transaction contract rather than assuming every external effect can be rolled back. An uncertain remote outcome requires reconciliation before retry; cancellation requested is not cancellation confirmed. Verify identity and intent binding, duplicate suppression where promised, fencing and recovery after restart. Preserve partial results with explicit completeness status. Ensure local cleanup does not falsely certify remote release. A retry that succeeds does not erase the original failure record.

## 15. Execution and evidence

Select the narrowest real test boundary that detects the defect and add broader cases when necessary. Record exact command, working directory, commit and dirty state, toolchain, features, target, dependency lock identity, fixture digest, test selection, actual counts and outcome. For Rust tests, inspect Cargo targets and use the appropriate `cargo test` filter or `--test` target only when it exists; verify that the intended test actually ran. A zero-test filter is not a pass for a required case. Record ignored, skipped, unsupported, failed, cancelled and infrastructure-blocked outcomes separately. Use verification evidence contracts for subject binding and retention; do not invent a second evidence authority. Static review and compilation are not test execution.

## 16. Integration contracts

| Producer | Consumer | Required handoff |
|---|---|---|
| Incident owner | Component test owner | Contract, sanitized reproducer, observed failure and scope. |
| Semantic authority | Oracle author | Approved property, assumptions and expected result. |
| Fixture owner | Harness | Immutable fixture identity, schema, classification and resource needs. |
| Component harness | Integration harness | Actual boundary result, typed errors and uncovered obligations. |
| Integration harness | E2E harness | Supported journey and unresolved cross-boundary risks. |
| Execution environment | Evidence collector | Actual attempts, configuration, outcomes and resource observations. |
| Evidence collector | CI/reviewer | Subject-bound evidence, coverage and explicit missing checks. |
| Compatibility owner | Maintenance owner | Supported versions, approved migration and retirement decisions. |

Implement independent contracts and fixture validation first, then component tests, boundary tests and journey orchestration. Reuse canonical errors, context, cancellation and identity types. No global mutable registry or new mandatory harness dependency is authorized by this document.

## 17. Review and maintenance

Reviewers MUST verify the oracle independently, confirm the regression detects the intended defect, inspect changed assertions and fixtures, and reconcile affected compatibility obligations. A deliberate contract change requires approved decision, migration analysis and replacement tests; retain historical evidence without treating obsolete behavior as current law. A baseline update MUST show the meaningful diff and rationale, not a blanket snapshot acceptance. Duplicate tests may be consolidated only after demonstrating equivalent protected obligations and sensitivity. Keep restricted evidence under its retention policy. Reopen incidents when the same property fails; distinguish a recurrence from a different cause with similar symptoms. CI enforcement changes require separate authorization. No unconditional success commands, hidden retries, suppressed errors or fabricated pass counts.

## 18. Mandatory acceptance scenarios

These are requirements for future executable tests and review, not claims of executed results. Each applicable scenario MUST be linked to an actual test and evidence; inapplicability requires a reason.

| ID | Stimulus | Required observation |
|---|---|---|
| R01 | Original affected revision and reproducer | Intended contract violation detected, or reproduction explicitly blocked. |
| R02 | Corrected revision, same reproducer | Approved outcome and relevant side effects verified. |
| R03 | Controlled reintroduction of defect | Regression fails for protected property. |
| R04 | Neighboring valid input | Valid behavior remains accepted. |
| R05 | Neighboring invalid input | Correct typed rejection, no silent success. |
| R06 | Historical revision unavailable | Reconstruction labeled; no fabricated original run. |
| R07 | Golden file changed without approval | Review gate rejects update. |
| R08 | Characterization conflicts with approved contract | Conflict recorded; normative authority prevails after reconciliation. |
| R09 | Empty ZUIR report | Required-stage admission rejects insufficient coverage. |
| R10 | Deferred verifier finding | Incomplete verification remains distinguishable. |
| R11 | Error and deferred findings | Known violation retained. |
| R12 | Reordered equivalent diagnostic input | Declared deterministic order preserved. |
| R13 | Parser recovery | Not admitted as complete valid input. |
| R14 | Unknown mandatory extension | Explicit unsupported/incomplete result. |
| R15 | Optimization changes observable effect | Semantic oracle detects violation. |
| R16 | Failed compilation with stale output | Stale bytes not accepted as new artifact. |
| R17 | Publication interruption | Approved preservation/atomicity contract checked. |
| R18 | Exact numeric overflow | Declared overflow behavior preserved. |
| R19 | Floating-point boundary | Operation-specific tolerance and exceptional behavior checked. |
| R20 | QEC witness without minimality | Exact-distance claim not admitted. |
| R21 | Simulator-only result | No physical hardware success claim. |
| R22 | Statistical sample below required coverage | Incomplete evidence, not universal proof. |
| R23 | Old supported serialized artifact | Approved compatibility behavior preserved. |
| R24 | Unknown mandatory schema field | Explicit rejection. |
| R25 | Migration interrupted | Original/recovery state follows approved contract. |
| R26 | Same seed and controlled environment | Declared replay guarantee verified. |
| R27 | Concurrent cancellation and completion | Valid terminal disposition; no fabricated cancellation. |
| R28 | Duplicate external request | Deduplication contract or explicit unsupported status. |
| R29 | Lost acknowledgement | Reconciliation before unsafe retry. |
| R30 | Budget exhausted before allocation | Typed resource refusal and accounting preserved. |
| R31 | Counter overflow | Checked failure, no wrapped accounting. |
| R32 | Cancellation during resource ownership | Local cleanup and remote uncertainty distinguished. |
| R33 | Stale authorization | Protected effect denied. |
| R34 | Tampered artifact | Integrity failure before execution. |
| R35 | Restricted fixture in public export | Export denied or approved sanitized substitute. |
| R36 | Test filter matches zero cases | Required regression remains unexecuted. |
| R37 | First attempt fails, retry passes | Both attempts retained; no hidden success. |
| R38 | Performance improves but correctness fails | Change fails correctness gate. |
| R39 | Quarantined mandatory test | Gate reports unresolved coverage unless approved alternative exists. |
| R40 | Retirement of historical fixture | Approved compatibility and equivalent coverage evidence required. |

## 19. Completion gates

A regression task is complete only when the applicable contract is identified, the reproduction disposition is honest, the oracle is reviewed, the correction is authorized and tested, neighboring and integration obligations are covered, resource and security policies are respected, and evidence is bound to the corrected subject. A documentation-only task may complete its specification without executable tests but MUST NOT claim the corresponding implementation or regression suite is complete. Unresolved mandatory obligations block production readiness. Record the exact remaining blockers and owners where known. Do not claim full repository coverage from selected tests.

## 20. Outstanding decisions and final declaration

Repository-owner approval is required for any new shared harness, persistent incident schema, quarantine governance, compatibility retention window, mandatory CI matrix or artifact publication contract. Existing characterization tests and the empty-report admission boundary require reconciliation at the owning component; this document does not modify them. No arbitrary architectural limit, fixed provider list, mandatory cloud service, unsafe implementation or duplicated canonical type is introduced. Regression testing protects approved semantics and evidence across generations, not accidental historical behavior. Preserve the ability to Program Once, Compile Once, Run Everywhere, Anywhere, Forever within declared compatibility and capability contracts, without promising unsupported execution or concealing failure.
