# Zamani Contribution Standard — End-to-End Testing

Path: `CONTRIBUTION/testing/end_to_end_testing.md`

Status: Proposed normative contribution standard; subject to repository-owner approval.

## 1. Purpose and jurisdiction

An end-to-end (E2E) test MUST establish an observable user or system outcome through a declared, supported entry point and the complete production path necessary to deliver that outcome. It MUST identify where that path begins and ends. A compiler invocation ending at artifact publication is a compilation journey, not an execution journey. A successful simulation is a simulation journey, not physical-device evidence. A test MUST NOT claim broader coverage than the path actually exercised.

This standard complements `README.md`, `unit_testing.md`, `integration_testing.md` and the verification standards. It does not replace mathematical proof, security review, performance measurement or component-specific conformance. POCO-REAF requires preserving meaning across supported execution environments; it does not require pretending that every artifact is executable on every physical architecture without a compatible target or translation mechanism.

## 2. Repository baseline and authority

Inspected repository: `Benwellonedge28/Zamani`, commit `86953f4af2459c3a3ebc598397e77fa47938c9af`. The target document was absent. The inspected `src/main.rs` implements a thin CLI over `CompilerApi`, constructs a `CompilationRequest::from_file` using `production_config`, invokes compilation and writes `response.output.bytes` using `fs::write`. Its default output path replaces the source extension with `.out`. Help and version are separate invocations. Empty arguments return exit code 2; other parsing or compilation failures return failure. The inspected unit tests exercise argument parsing and default output naming, not actual artifact execution.

The direct file write does not itself establish atomic publication or preservation of a pre-existing output on write failure. Output-path aliasing with the source is a scenario requiring review. These are static observations, not reproduced failures. Do not claim an atomic writer or an executable artifact format based on the `.out` extension.

The inspected `src/zur/execution/executor.rs` delegates submission to the canonical `ExecutionEngine`, injects an `ExecutionWaiter`, checks cancellation before submission and checks returned execution, artifact and plan identities. `ExecutionOutcome::new` checks execution identity between handle and result. These checks do not alone establish provider authenticity, physical execution or full result correctness. The AGENTS retrieval in this inspection did not isolate the intended pipeline section; its exact wording MUST be rechecked before implementation. The established testing standards and applicable nested instructions remain authoritative. No executable test was run in preparing this document.

## 3. Ownership and placement

The public entry-point owner owns invocation semantics; the compiler owns compilation; backend owns artifact generation; target and provider authorities own compatibility and execution capabilities; runtime owns managed coordination. The E2E harness owns orchestration, observations and assertions only. It MUST NOT implement an alternate parser, IR, scheduler, allocator, execution engine or policy engine to make a journey pass. Place tests at the existing crate or repository boundary capable of exercising the entire declared journey. Inspect existing test targets and nested instructions before adding a directory or crate. Test-only dependencies MUST NOT become mandatory runtime dependencies. Shared fixtures MUST use canonical interfaces, not parallel production models.

## 4. Journey contract

Every journey MUST have a stable test identity, requirement reference, entry point, source or input identity, dependency closure, environment and feature requirements, target contract, expected observable result, allowed effects, forbidden effects, oracle, resource budget, cleanup procedure and evidence requirements. A journey with an unsupported prerequisite MUST be classified before execution; missing prerequisites are not passes. Distinguish required from optional environments through approved policy, not a local test decision.

The following logical record is illustrative, not a new wire schema:

```yaml
journey: <stable test identity>
requirement: <approved contract revision>
entry: <public CLI or API>
subject: <source and dependency digests>
configuration: <resolved features, policy and target>
environment: <host, toolchain, provider and isolation evidence>
expected: <observable outcome and oracle>
resources: <approved budget and accounting scope>
effects: <permitted and prohibited effects>
cleanup: <verification and reconciliation procedure>
```

The record MUST be resolved before invoking the journey. Expected outcomes MUST NOT be generated from the output under test unless the contract explicitly defines an independently justified metamorphic relation. A golden output MUST have reviewable provenance and a regeneration procedure that cannot silently accept regressions.

## 5. Independent implementation and admission order

First establish independent identity, fixture, oracle and outcome contracts using existing canonical authorities. Next validate local harness isolation, resource accounting and cleanup. Then exercise public entry points against actual compiled components. Add complete compilation journeys before claiming execution journeys; add target execution only when the relevant loader, ABI and execution authority are available. Extend to provider and distributed paths after their own integration contracts pass. Register tests in the existing harness only when dependencies exist. A missing downstream component MUST remain an explicit blocker; do not add a dummy implementation, placeholder success or speculative public interface. This order governs dependency readiness, not an arbitrary fixed count of files or test cases.

## 6. Source-to-artifact journeys

Exercise the approved source, lexical, parse, AST, structural validation, semantic, semantic model, ZUIR, verification, capability/domain matching, domain lowering, optimization, target lowering and backend path as applicable to the supported compilation contract. Record actual stage coverage when claiming stage-specific verification. A successful process exit cannot prove every internal stage executed. Use canonical evidence interfaces where available; otherwise narrow the claim to observed behavior and record missing instrumentation. Negative source fixtures MUST establish rejection at the appropriate boundary, meaningful diagnostics and absence of unauthorized artifact publication. Do not bypass semantic analysis by substituting prebuilt IR in a test claiming source compilation.

For CLI journeys, invoke the actual built binary, not its argument parser alone. Capture exit status, stdout and stderr separately. Validate the actual output file against the artifact contract, not merely existence, filename, length or a success message. Check explicit and default output paths, missing input, malformed input, invalid arguments, inaccessible output and conflicting destination policy. A pre-existing output MUST be distinguished from newly generated output by an isolated destination or verified identity. Verify failure does not expose a partial artifact as a successful publication. Where atomicity is required, test replacement failure and preservation of the previously committed artifact; current direct writes are not evidence of that guarantee.

## 7. Artifact and runtime-free AOT journeys

For an execution claim, load or invoke the exact artifact produced by the compilation journey. Bind digest, target, format, ABI, entry point, required imports and execution environment. A compatible emulator may establish emulated behavior but MUST NOT be labeled native hardware execution. Runtime-free AOT tests MUST verify absence of mandatory ZUR initialization or service dependency where the approved artifact contract promises runtime independence. Inspect actual linkage/import requirements and run in an environment without the excluded services; a successful run on a host with all services installed is insufficient. Distinguish ordinary platform libraries from ZUR-specific dependencies. Test target incompatibility, missing required imports, malformed artifacts and unsupported ABI without silent fallback. No test may infer portability from an extension or from successful cross-compilation alone.

## 8. Managed execution journeys

Use the canonical execution request, handle, observation and result contracts. Bind the submitted artifact and plan to the observed execution. Test accepted-but-not-started, running, terminal success, partial completion, failure, timeout and cancellation as distinct cases where supported. Observe actual terminal evidence and independently validate result contents. An injected waiter MUST be exercised without requiring arbitrary sleeps. An accepted handle is not a successful result; a cancellation request is not confirmation. A mismatched execution, artifact or plan MUST NOT be admitted. When submission or observation fails after an external effect may have occurred, preserve the uncertain outcome and reconcile through the authorized execution authority before retrying. Cleanup MUST NOT assume local handle destruction terminates remote work.

## 9. Classical and numerical journeys

Use representative source programs covering control flow, values, memory ownership, effects, errors and supported concurrency. Compare observable output and side effects against independent expected results. For exact arithmetic require exact equality; for approximate arithmetic specify the norm, scale, rounding model and justified error bound before execution. Test invalid dimensions, overflow policy, nonfinite inputs and unsupported operations where applicable. A target-specific floating-point difference is neither automatically a defect nor automatically acceptable: evaluate the declared numerical contract. Verify optimized and unoptimized paths against the same semantic oracle, not merely against each other. Record target-specific exceptions and do not silently reduce precision.

## 10. Quantum and hybrid journeys

Separate circuit construction, simulation, hardware execution and statistical acceptance. Verify canonical qubit identity and measurement ordering across lowering, routing, scheduling and result decoding. A deterministic simulator fixture MUST use an explicit reproducibility policy. For stochastic outputs, predeclare sample design, expected distribution, confidence method, error control and acceptance rule; do not retry until a favorable sample appears. Physical execution evidence MUST bind provider, device, calibration context where relevant, submitted workload and actual returned observations. Simulator results cannot certify physical fidelity. For hybrid journeys verify classical feedback, measurement dependencies, parameter updates and termination conditions. Test unsupported dynamic control, unavailable capabilities, cancellation and partial measurement results. Never reconstruct an unknown quantum state as a generic rollback operation. QEC bounds and exact distances remain distinct evidence classes.

## 11. HDL, AI, distributed and extensible domains

HDL journeys MUST distinguish elaboration, simulation, synthesis, timing analysis and physical deployment. Test reset and clock assumptions, signal semantics and observable traces; a successful synthesis is not proof of timing closure. AI journeys MUST bind model, preprocessing, numerical policy, inference configuration and evaluation data; verify output schema and approved quality criteria without assuming deterministic text or predictions. Distributed journeys MUST identify participants, topology, trust boundaries and consistency model; test partitions, duplicate messages, stale observations and recovery using controlled fault injection. A single-process simulation does not establish real network interoperability. Future domains MUST register their own observable outcomes, compatibility constraints and evidence criteria without changing a closed domain enumeration merely to admit a test. Unsupported domains remain explicitly unsupported.

## 12. Danga, tooling and packaging journeys

Where implemented, package journeys MUST exercise actual manifest interpretation, dependency resolution, locked/offline behavior, build orchestration, artifact verification and authorized publication. A local test registry does not establish external registry conformance. No publication to a real registry may occur without explicit scope and authorization. Verify source identity, dependency closure and output digests; an unchanged cache key is not proof of valid cached content. Tooling journeys MUST exercise actual protocol messages, document revisions and diagnostic mapping through supported public interfaces. A successful editor handshake is not proof of semantic analysis or compilation. Do not invent commands or manifest features absent from the implementation revision.

## 13. Environment, portability and sovereignty

Declare host OS, architecture, toolchain version, target, feature configuration, provider class, relevant dependency identities and isolation controls. Derive the required matrix from approved support contracts. Do not equate all-features compilation with all supported feature combinations or target execution. Test minimum supported toolchain separately from rolling stable where required. Offline journeys MUST enforce network denial or equivalent observable isolation; merely omitting network calls in the harness is insufficient. No hidden cloud fallback, telemetry, external credential lookup or provider selection is permitted. Test data MUST be synthetic or explicitly authorized. External execution requires approved account, destination, data handling, spending and cleanup scope. Missing credentials or hardware produce blocked or skipped evidence, never simulated success under a real-provider label.

## 14. Resources, cancellation and fault injection

Budgets MUST be supplied through approved configuration and intersected with applicable environment and component policies. Account for aggregate subprocesses, memory, storage, output capture, network traffic, provider jobs and test concurrency where relevant. Use checked arithmetic and bounded streaming for untrusted output. A small fixture size is not an architectural maximum. Timeout of the harness is distinct from program timeout and remote cancellation. Terminate or reconcile descendants through supported authorities; retain evidence of cleanup failure. Inject faults at documented boundaries with deterministic triggers where possible: before effect, after effect before acknowledgment, during publication and during cleanup. Do not inject production faults into unrelated workloads. Verify no resource leak, unauthorized retry or duplicate committed effect. Where physical release cannot be observed, report unknown rather than assert release.

## 15. Oracles, reproducibility and evidence

Choose an independent oracle appropriate to the requirement: exact output, structured semantic comparison, reference implementation, mathematical witness, statistical acceptance or externally observable effect. Avoid matching incidental log wording, elapsed time or nondeterministic order unless contractually required. Preserve seeds, input identities, toolchain, commands, resolved configuration, exit status, output digests, observations and oracle result. Record retries individually and retain original failures. Separate execution result from test verdict: a program failure can be the expected outcome of a negative test. A test infrastructure failure cannot establish the expected application rejection. Evidence MUST identify the exact revision and artifact tested; changes to source, dependencies, target, policy or oracle invalidate affected claims unless preservation is independently justified. No universal tolerance or fixed retry count is introduced.

## 16. Integration contracts

| Boundary | Required observation | Rejection or blocker |
|---|---|---|
| CLI to compiler API | Actual invocation and declared output or typed failure | Parser-only test labeled compilation |
| Compiler to verification | Required stage coverage and subject binding | Empty or incomplete report used as full admission |
| Backend to artifact consumer | Format, digest, target and ABI agreement | File existence substituted for validity |
| Artifact to native/AOT host | Actual observable execution and dependency contract | Cross-build labeled native execution |
| ZUR to execution engine | Request, handle, observation and result correlation | Acceptance labeled completion |
| Domain to provider | Capability, authorization and actual workload evidence | Simulator labeled physical provider |
| Danga to build/registry | Resolved closure, artifact identity and authorized effects | Unapproved external publication |
| Harness to evidence authority | Complete disposition, cleanup and revision binding | Missing evidence labeled pass |

These are logical handoff obligations, not new Rust interfaces. Existing owners MUST be reused. Any missing interface or contradictory contract requires an approved design decision before implementation.

## 17. CI admission and maintenance

Required journeys MUST be registered in the applicable CI or release gate with explicit environment selection. A green aggregate status is insufficient when required jobs were skipped, tolerated, cancelled or never scheduled. Distinguish infrastructure failure, unsupported environment, blocked prerequisite, failed assertion and passed journey. Optional exploratory runs cannot replace mandatory release evidence. Quarantine requires authorized scope, defect reference, expiry or review trigger and a replacement evidence plan; it MUST NOT silently remove a required gate. Changes to expected output require semantic justification and review. Preserve failing reproductions. A test suite MUST be maintainable without depending on a particular developer's machine, personal credentials or mutable remote fixture. Do not modify CI in a documentation-only assignment.

## 18. Mandatory acceptance scenarios

The following scenarios are obligations for applicable supported journeys, not claims of executed tests. Each MUST have a requirement, oracle and observed disposition; nonapplicability requires documented justification.

| ID | Stimulus | Required observation |
|---|---|---|
| E2E-01 | Valid source through actual CLI | Successful exit and validated new artifact |
| E2E-02 | Missing source argument | Documented nonzero exit; no publication |
| E2E-03 | Unknown CLI option | Rejection without compilation side effects |
| E2E-04 | Missing source file | Failure distinguished from invalid syntax |
| E2E-05 | Invalid syntax | Relevant diagnostic; no successful artifact |
| E2E-06 | Semantic violation | Rejection without bypassing semantics |
| E2E-07 | Missing verification context | No verified admission claim |
| E2E-08 | Default output path | Correct destination and validated content |
| E2E-09 | Explicit output path | Correct destination; no unintended output |
| E2E-10 | Source/output alias | Approved safe behavior; no unintended source loss |
| E2E-11 | Write failure | No successful publication claim |
| E2E-12 | Existing artifact and failed replacement | Contractual preservation or explicit failure evidence |
| E2E-13 | Stale output from previous run | Not accepted as current artifact |
| E2E-14 | Wrong target or ABI | Explicit compatibility rejection |
| E2E-15 | Corrupt artifact | Integrity rejection before invocation |
| E2E-16 | Native execution | Actual expected observable result |
| E2E-17 | Runtime-free AOT | Execution without excluded mandatory services |
| E2E-18 | Cross-compilation only | No native execution claim |
| E2E-19 | Accepted managed submission | Acceptance distinct from completion |
| E2E-20 | Mismatched returned handle | Compatibility failure |
| E2E-21 | Partial result | Partial status retained |
| E2E-22 | Cancellation requested | No confirmed cancellation without evidence |
| E2E-23 | Lost submission acknowledgment | Uncertain outcome reconciled before retry |
| E2E-24 | Exact classical arithmetic | Independent exact oracle matches |
| E2E-25 | Approximate arithmetic | Justified predeclared bound satisfied |
| E2E-26 | Optimized execution | Semantic oracle satisfied |
| E2E-27 | Seeded quantum simulation | Declared replay contract satisfied |
| E2E-28 | Stochastic quantum output | Predeclared statistical rule applied |
| E2E-29 | Unavailable QPU | Blocked hardware journey; no silent simulation |
| E2E-30 | Hybrid feedback | Correct dependency and observable result |
| E2E-31 | HDL synthesis only | No physical timing-closure claim |
| E2E-32 | AI model mismatch | Rejection or explicit incompatible result |
| E2E-33 | Distributed partition | Contractual consistency and recovery |
| E2E-34 | Offline package build | No unauthorized network access |
| E2E-35 | Unauthorized provider effect | Denied before effect |
| E2E-36 | Aggregate budget exhaustion | Typed limitation and verified cleanup |
| E2E-37 | Harness timeout | Infrastructure outcome distinct from program result |
| E2E-38 | Required CI job skipped | Release evidence incomplete |
| E2E-39 | Changed artifact digest | Prior evidence not silently reused |
| E2E-40 | Cleanup failure | Failure or uncertainty retained in final verdict |

## 19. Completion gates

A journey is implementation-ready only when its actual entry point, dependency contracts, oracle, isolation, budget and cleanup are specified. It is complete only when required scenarios execute on the declared supported matrix, all required assertions pass, evidence is attributable to the tested revision, and unresolved effects are reconciled or explicitly block admission. Component completion does not imply complete end-to-end coverage. Release readiness requires all applicable required journeys plus independent verification and security gates. No test count, coverage percentage or successful build alone establishes readiness. Reviewers MUST verify that tests cannot pass by skipping the production path, accepting stale outputs, suppressing errors or weakening assertions.

## 20. Outstanding decisions and final declaration

The exact shared harness location, mandatory target/feature matrix, artifact publication atomicity contract, provider sandbox policies, evidence persistence format and release gate registration require repository-specific approval and inspection. This document does not authorize source changes or introduce new canonical types. The direct CLI write and source/output alias scenarios require future implementation review. The inspected excerpts do not constitute a repository-wide audit. Safe Rust, independent-file implementation, explicit ownership, privacy, sovereignty, configurable resource policy and POCO-REAF remain mandatory. End-to-end success MUST mean the declared observable journey actually succeeded, with no fabricated evidence or concealed unsupported behavior.
