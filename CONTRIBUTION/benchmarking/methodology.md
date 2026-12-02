# Zamani — Benchmarking Methodology

Path: `CONTRIBUTION/benchmarking/methodology.md`

Status: Proposed normative contribution standard; subject to owner approval.

## 1. Purpose and jurisdiction

A benchmark MUST answer a stated empirical question about a defined subject, workload and environment. Root `AGENTS.md` section 62 requires evidence-driven optimization and forbids sacrificing correctness, security, memory safety, verification, reproducibility, public contracts or maintainability. This procedure governs experiment design and measurement, not the semantics of a computational operation. POCO-REAF requires preservation of meaning across supported targets; it does not imply identical latency, capacity or energy consumption. A measurement on one target MUST NOT be generalized to all targets without supporting evidence.

## 2. Inspected repository baseline

Inspected revision: `86953f4af2459c3a3ebc598397e77fa47938c9af`. The destination did not exist at this revision. Root `AGENTS.md` section 62 and the first 18,000 characters of `src/quantum/benchmarking/volume_estimator.rs` were inspected. The latter is an independent mathematical estimator, not a generator, execution engine, router, scheduler or hardware client. Its configuration identifies width, depth, threshold, confidence level and interval method. Its exponent is the minimum of width and depth; theoretical volume is checked `2^m` in `usize`, not experimental achievement. The default threshold is 2/3 and the default two-sided confidence level is 0.9544997361036416. The named one-sided constant 0.9772498680518208 does not change the Wilson method into a one-sided interval. The documented strict lower-bound decision must be distinguished from raw probability. The estimator's confidence validation accepts 0.5 although the diagnostic describes a strict lower bound; this discrepancy requires separate review, not a silent methodology change. The representational shift boundary is not a physical qubit ceiling. No executable experiment or source correction was performed.

## 3. Authority and placement

The benchmarking README owns common admission and governance. This document owns experimental procedures; `reproducibility.md` will own material closure and replay; `statistical_analysis.md` will own statistical decision methods; `performance_regressions.md` will own baseline enforcement. The quantum component benchmarking specification owns protocol semantics. Testing and verification standards own correctness evidence. ZUR owns execution lifecycle, ZHAL and hardware adapters own device interaction, Danga owns build orchestration. Measurement adapters MUST consume these authorities rather than implement alternative resource, scheduling, identity or execution models. No new crate, module path or public API is authorized here.

## 4. Experiment contract

Before collecting observations, record the following logical fields. They are not a serialized schema or proposed Rust types.

| Field | Required meaning |
|---|---|
| Question | Falsifiable comparison or descriptive objective |
| Subject | Immutable revision, artifact digest, build and feature configuration |
| Workload | Input identity, generator revision, parameters and distribution |
| Population | Targets, environments and workload classes to which inference applies |
| Metric | Unit, direction, numerator, denominator, start/end events and aggregation |
| Oracle | Independent correctness criterion and required verification scope |
| Design | Factors, controls, blocking, pairing, randomization and sampling unit |
| Resources | Authorized budget, accounting scope, stopping and cancellation rules |
| Analysis | Estimator, uncertainty, practical effect threshold and multiplicity policy |
| Disposition | Failure, missingness, censoring, exclusion and publication rules |

Freeze the contract before comparative measurement. Exploratory runs MAY inform a later confirmatory contract but MUST remain distinguishable. Changing the metric after observing a result requires a new experiment identity or explicit revision and disclosure. An empty or failed campaign cannot satisfy a comparison obligation.

## 5. Independent implementation sequence

Where implementation is subsequently authorized, first identify existing canonical contracts and dependency direction. Define independent metric and workload descriptions before measurement adapters; define observation validation and error semantics before aggregators; implement injected clock/counter adapters before orchestration; implement deterministic analysis against independent reference fixtures before report generation; integrate domain execution adapters only after their contracts are verified; wire composition and CI last. Each file requires its own responsibility, inputs, outputs, invariants, resource behavior, error handling, compatibility, tests and integration contract. No placeholder implementation or speculative import may be introduced to satisfy a planned tree. Safe Rust remains mandatory under the root constitution; external instrumentation requiring exceptions must undergo the applicable approval process.

## 6. Workload selection and experimental design

Workloads MUST represent the claimed population. Include relevant small, typical, large, sparse, dense, adversarial and boundary cases when applicable; do not prescribe a fixed universal count. Record why each case is included and which cases are excluded. Use synthetic workloads for controlled factor isolation and representative workloads for external validity. Neither substitutes for the other. Preserve input semantics across candidates; changing precision, approximation, security controls or verification scope changes the contract unless explicitly permitted. Record input shape, distribution, dependency graph, locality, contention, cache state and data representation where they affect the metric.

For comparative experiments identify independent variables (implementation, configuration, target), response variables (metrics), and confounders. Hold unrelated factors constant where feasible. Block by machine, calibration epoch, input or other material variation; pair candidate and baseline on equivalent workloads when justified. Randomize or counterbalance order to reduce systematic drift, recording the seed and actual order. A fixed order may be used when required by lifecycle constraints, but its confounding risk must be disclosed. Do not use a single favorable seed to represent a population. Separate tuning data from evaluation data. If a workload is chosen after observing a favorable result, label the analysis exploratory.

## 7. Measurement boundaries and clocks

Specify whether a measurement includes parsing, verification, optimization, compilation, artifact loading, initialization, queueing, transfer, execution, synchronization, result materialization, cleanup or persistence. End-to-end measurements include all required stages of the declared journey; stage measurements must not be labeled end-to-end. Distinguish host submission completion from device completion. For asynchronous work, measure completion at the required synchronization or observation boundary; a returned future or handle is not evidence that work finished.

Use an appropriate monotonic elapsed-time source for local durations. Wall-clock timestamps identify provenance, not elapsed time where clock adjustments can intervene. Record clock resolution, calibration and uncertainty. Distributed timestamps from independent clocks cannot be subtracted without a justified synchronization model and error bound. Prefer local durations and causally correlated events when such a model is unavailable. Counter wrap, clock reversal, missing observations and overflow require typed failure or explicit invalidation. A measured zero below clock resolution is not evidence of zero cost. Use batches where appropriate to resolve short operations, accounting for batching overhead and dependencies.

## 8. Environment and state control

Record actual hardware architecture, relevant CPU/GPU/device properties, memory configuration, operating system, compiler and flags, dependency closure, feature set, runtime/provider versions, power and thermal conditions, concurrency, affinity and background activity when material. Record unavailable metadata as unknown, not an invented default. Control conditions only through authorized mechanisms; never disable security or required verification for a favorable score. Distinguish isolated laboratory results from shared production conditions. When frequency scaling, thermal throttling, virtualization or provider contention cannot be controlled, measure or disclose their effects. Repeat across environments if the claim covers them. Do not infer physical capacity from a provider descriptor or a simulator configuration.

Cold and warm states are distinct workload contracts. Define cache, process, connection, JIT and allocation state at start. Warmup MUST follow an explicit policy justified by the system: fixed work derived from prior calibration, stabilization criterion with a budget, or no warmup for a cold-start question. Preserve warmup observations separately; never remove slow measured iterations by retroactively calling them warmup. Reset or recreate state between independent trials as required. Verify reset completion; an unconfirmed remote cleanup invalidates claims requiring a fresh device state.

## 9. Instrumentation and observer effects

Instrumentation MUST measure the declared quantity and expose its own scope. Compare instrumented and uninstrumented execution where possible to characterize perturbation. Record sampling frequency, counter multiplexing, tracing, allocation hooks and profiler settings. Do not subtract an assumed constant overhead from every sample; subtraction requires a calibrated model, uncertainty and evidence that the overhead is separable. Report raw and adjusted measurements distinctly. A profiler's sampled attribution is not exact execution accounting. Memory high-water marks, live allocation bytes, resident memory and cumulative allocations are different metrics. Energy requires a defined measurement boundary and sensor or estimation method; power is not energy. Estimated energy must not be labeled measured energy. Instrumentation must not leak secrets, enable hidden telemetry or bypass capability policy.

Prevent compiler elimination of measured work using observable results and appropriate approved harness mechanisms. Verify that the intended workload actually executes; do not rely on a timing loop alone. Ensure setup and teardown are included or excluded consistently. Avoid accidental reuse of cached results in a benchmark of computation; if cache hits are the subject, record hit validation and cache identity. Instrumentation failure cannot be converted to a successful zero observation.

## 10. Correctness and admission

Every performance comparison MUST use the approved semantic contract and a suitable oracle. Validate inputs before execution, validate results at the required boundary, and retain verification evidence tied to the measured artifact. For nondeterministic workloads use approved statistical or semantic acceptance rather than byte equality where inappropriate. A faster incorrect result is a failed workload, not an improvement. If validation is outside the timed region, disclose that fact and verify the same output, not a different execution. If validation itself is the workload, include its required operations. Never disable checks, silently reduce precision, discard required outputs or substitute an easier workload. Failed attempts contribute to reliability and attempted-work metrics, but not successful-work throughput. Preserve failure costs where the question concerns end-to-end service behavior.

## 11. Sampling and stopping

Identify the independent experimental unit: process, machine, circuit, calibration epoch, dataset, job or other justified unit. Repeated observations inside a unit may be correlated. Repetition count, duration, shot count and stopping rules MUST derive from the question, uncertainty target, resources and approved protocol; no universal hardcoded count is introduced. A pilot MAY estimate variability and measurement overhead; confirmatory inference must account for any pilot reuse. Predeclare whether the design uses fixed sampling or a valid sequential method. Repeatedly checking an ordinary fixed-sample interval and stopping on success is not automatically valid. Record attempted, completed, failed, excluded and censored observations. Retain timeout information rather than dropping it; a timeout may establish a lower bound on latency, not an exact latency. Report incomplete campaigns with their actual coverage. Statistical confidence is not proof of correctness or universal performance.

## 12. Scaling and resource methodology

Vary workload dimensions independently where practical and identify coupled factors. Report strong scaling (fixed total work) separately from weak scaling (work per resource held fixed). Define speedup against a comparable baseline, and efficiency relative to the actual resource count and model; heterogeneous resources require a justified normalization. Report saturation, queueing, throughput and tail latency under specified offered load and concurrency. Distinguish open-loop arrival processes from closed-loop clients; a closed-loop client can hide queueing under overload. Report completed work, failures and backlog, not only peak throughput. Worst-case complexity analysis and empirical scaling are complementary; finite observations do not prove asymptotic complexity.

Use checked accounting for bytes, operations, shots, tasks and durations. Configurable budgets must be enforced before or during expensive work as appropriate. Physical capacity, representation limits, policy limits and observed exhaustion are distinct. Do not extrapolate beyond observed ranges without an explicit model and uncertainty. Cancellation stops admission of new work and follows the canonical lifecycle; remote completion or release must be confirmed separately. Preserve partial evidence without marking the experiment complete. No fixed maximum problem size, number of devices or execution duration is established by this procedure.

## 13. Domain-specific measurement obligations

| Domain | Required distinctions and controls |
|---|---|
| Frontend/compiler | Input bytes, tokens, AST/IR shape, diagnostic mode, cold/warm compilation, verification and artifact emission boundaries; compare equivalent outputs. |
| ZUIR/optimization | Pass analysis versus transformation versus verification; record pipeline and input revision, preserve semantic equivalence, account for invalidated analyses. |
| Classical | Numeric precision, algorithm, vectorization, memory locality, thread count and output correctness; separate allocation from arithmetic when claimed. |
| Quantum | Circuit family, width/depth, compilation/routing/scheduling, shots, calibration epoch, device versus simulation, measurement and mitigation policy. |
| QEC/ZQN | Code family, distance evidence, noise model, decoder budget, logical versus physical error, syndrome distribution and correlated faults. |
| HDL/accelerators | Synthesis versus simulation versus physical execution, clock constraints, timing closure, transfer and synchronization, area/energy measurement source. |
| AI | Model and weights identity, precision, batch/sequence shape, prefill/decode, quality criterion, warm state and successful tokens or requests. |
| Hybrid | Classical/quantum boundary transfers, feedback latency, iteration convergence, total resource cost and equivalent objective. |
| Distributed | Topology, message sizes, consistency semantics, partitions, offered load, retry and replication cost, local versus global time. |
| ZUR/ZHAL | Admission, queue, dispatch, execution and cleanup separately; capability evidence and actual reservation, provider identity and lifecycle outcomes. |
| Danga/tooling | Dependency resolution versus fetch/build/cache, offline policy, workspace state, cache integrity, editor response versus completed analysis. |

Future domains MUST define equivalent measurement contracts without changing existing domain semantics. No universal metric is required to rank incomparable substrates.

## 14. Quantum volume reference procedure

The existing estimator consumes a mathematical test point; it cannot attest to the experiment that produced the observations. A higher-level protocol MUST identify circuit generation algorithm and version, seed or materialized circuit identities, ideal heavy-output classification method, execution target and calibration, compiler/routing/scheduling settings, shot counts per circuit, missing outcomes and analysis method. Independently validate heavy-output classification and distinguish observed counts from probabilities or reconstructed counts. The estimator's theoretical volume is not an achieved device score. A passing point is evidence only under its declared protocol and assumptions; selecting the largest successful point requires a separately specified search and multiplicity policy. Non-square inputs require explicit justification under the protocol rather than silently equating all circuits with the same minimum dimension. The two-sided Wilson interval's lower endpoint uses a quantile at `(1 + confidence_level)/2`; a one-sided lower interval uses a different convention. Do not pass a one-sided nominal confidence into a two-sided method and label the result a one-sided interval. Correlated shots and circuits require an analysis that accounts for dependence; the estimator alone cannot establish independence. The conventional threshold and representational bounds are protocol and numeric properties, not general architectural limits. Changes to estimator semantics require separate authorization and compatibility review.

## 15. Comparison, evidence and publication

Compare only compatible metric definitions, workloads, correctness requirements and environment scopes. For positive elapsed times, speedup is baseline time divided by candidate time; for throughput, report candidate divided by baseline if the work unit is identical. Zero or missing denominators make ratios undefined. Report absolute quantities alongside ratios, uncertainty and sample counts. Do not average incompatible ratios or silently weight by favorable workloads. Distinguish practical improvement from statistical significance. A descriptive result without a comparison baseline may be valid but cannot establish a regression or improvement. Preserve raw observations, contract revision, actual environment, execution outcomes, analysis version, exclusions, verification evidence and review disposition. Record commands and exit statuses; CI log upload does not prove successful execution. External publication requires authorization and data classification. No secrets, private workloads or provider credentials may enter public reports. Retention and persistent schemas remain separately governed.

## 16. Integration contracts

| Boundary | Producer obligation | Consumer obligation | Failure behavior |
|---|---|---|---|
| Workload to harness | Immutable identity, parameters, oracle and material availability | Validate and bind before measurement | Reject missing or mismatched input |
| Compiler to benchmark | Artifact identity, configuration and verification outcome | Measure declared stages only, preserve meaning | Invalid result cannot be admitted |
| Execution to observation | Correlated identity, lifecycle outcome and actual completion evidence | Separate submission, queue and completion | Preserve incomplete or uncertain state |
| Instrumentation to analysis | Units, scope, calibration, raw values and errors | Validate finite values and compatible units | Mark invalid, never fabricate zero |
| Resource authority to harness | Authorized budgets and acquisition outcomes | Account, stop and reconcile lifecycle | Resource-limited or cancelled disposition |
| Oracle to comparison | Subject-bound correctness evidence | Require applicable evidence before improvement claim | Reject incorrect or unverified result |
| Domain protocol to reporting | Protocol version, assumptions, metric semantics | Preserve domain meaning and provenance | Unsupported or incomparable disposition |
| CI to review | Actual commands, outcomes, artifacts and revision | Distinguish skipped, failed and passed checks | Missing required evidence blocks admission |

These contracts describe responsibilities, not new Rust interfaces. Reuse canonical identities, errors, cancellation and resource authorities. Do not introduce dependency cycles or mandatory global initialization.

## 17. Review and maintenance

Reviewers MUST inspect the experiment contract, workload representativeness, oracle, instrumentation, confounders, sampling design, actual observations and comparison logic. Recompute a representative result independently where practical. Verify that baseline and candidate use the same approved contract or that differences are explicitly justified. Any change to workload, metric, environment, analysis, compiler, provider or correctness scope that affects interpretation requires evidence invalidation or a documented comparability assessment. Preserve historical results as historical evidence, not current proof. Do not overwrite unfavorable observations or silently update a baseline. Report limitations and unresolved decisions. A benchmark suite is not production-ready merely because it compiles or exposes a protocol enumeration.

## 18. Mandatory acceptance scenarios

The following scenarios define expected evidence for future authorized implementations. They are not claims of executed tests.

| ID | Stimulus | Required outcome |
|---|---|---|
| BM-01 | Missing workload identity | Reject before measurement |
| BM-02 | Candidate changes precision without permission | Incomparable or invalid result |
| BM-03 | Candidate produces incorrect output faster | No improvement admission |
| BM-04 | Warmup exceeds budget | Explicit incomplete disposition |
| BM-05 | Slow measured trial relabeled warmup | Review rejects undisclosed exclusion |
| BM-06 | Cold and warm samples mixed | Separate populations or reject aggregation |
| BM-07 | Clock moves backward | Invalid duration, no fabricated zero |
| BM-08 | Duration below resolution | Report resolution limitation |
| BM-09 | Counter wraps | Checked handling or invalid observation |
| BM-10 | Device handle returned before completion | Not counted as completed execution |
| BM-11 | Distributed clocks unsynchronized | No unjustified cross-clock duration |
| BM-12 | Instrumentation fails | Explicit measurement failure |
| BM-13 | Profiler changes execution materially | Disclose perturbation and scope |
| BM-14 | Optimizer eliminates workload | Harness validation fails |
| BM-15 | Cache hit replaces intended computation | Reject or classify as cache workload |
| BM-16 | Baseline and candidate run under different thermal states | Block, adjust with justified model or disclose incomparability |
| BM-17 | Seed selected after favorable result | Exploratory label required |
| BM-18 | Repeated correlated observations | Do not treat as independent without justification |
| BM-19 | Fixed-sample interval used for opportunistic stopping | Reject confirmatory inference |
| BM-20 | Timeout occurs | Preserve censored observation and failure |
| BM-21 | Resource budget exhausted | Partial evidence, not full success |
| BM-22 | Remote cancellation unconfirmed | Preserve uncertain remote state |
| BM-23 | Zero baseline denominator | Undefined ratio, no invented speedup |
| BM-24 | Failed requests included in successful throughput | Reject metric calculation |
| BM-25 | Open-loop and closed-loop workloads compared | Identify different load models |
| BM-26 | Strong scaling mislabeled weak scaling | Reject interpretation |
| BM-27 | Estimated energy labeled measured | Reject claim |
| BM-28 | Resident memory equated with live allocations | Reject metric substitution |
| BM-29 | Simulator result labeled physical device | Reject provenance claim |
| BM-30 | Theoretical quantum volume labeled achieved | Reject experimental claim |
| BM-31 | One-sided confidence passed to two-sided Wilson method | Preserve actual interval convention |
| BM-32 | QV raw probability exceeds threshold but lower bound does not | No passing point under strict criterion |
| BM-33 | QV lower bound equals threshold | No passing point |
| BM-34 | QV exponent exceeds representation | Typed numeric failure, not architectural ceiling |
| BM-35 | Missing calibration identity for calibration-dependent claim | Mark evidence insufficient |
| BM-36 | CI benchmark step skipped | No successful benchmark evidence |
| BM-37 | Log uploaded after failed benchmark | Preserve failure disposition |
| BM-38 | Report contains credential | Block publication and handle securely |
| BM-39 | Metric definition changes after collection | New contract or disclosed revision |
| BM-40 | Future substrate provides a new metric | Admit through approved extension without redefining existing metrics |

## 19. Completion gates

A methodology is design-ready only when its question, subject, population, workload, oracle, measurement boundary, environment controls, sampling, resource policy, analysis and failure dispositions are specified and reviewable. Implementation readiness additionally requires approved canonical interfaces, dependency review, independent file contracts and test plans. Experiment completion requires actual observations and lifecycle outcomes, not merely a configured harness. Comparative admission requires valid correctness evidence and justified comparability. Production readiness requires the applicable repository quality gates and independent review. No missing evidence, skipped check or unresolved mandatory obligation may be represented as passed. No benchmark result may authorize a change outside the approved task scope.

## 20. Outstanding decisions and final declaration

Shared harness placement, instrumentation dependency selection, clock and counter adapters, persistent evidence schemas, protocol-specific sampling policies, CI enforcement and retention require architectural approval. The estimator's confidence diagnostic discrepancy and one-sided convention require separate review. This document does not modify the estimator, CI or any source file. It does not claim a complete repository audit or executed benchmarks. All human and automated contributors MUST preserve Safe Rust, canonical ownership, independent implementation, configurable resource management, correctness and POCO-REAF when designing or executing benchmarks. No fabricated measurements, arbitrary architectural ceilings, weakened verification or unauthorized publication are permitted.
