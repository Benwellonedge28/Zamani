# Zamani — Benchmark Report Template

## 1. Identity and authority

| Field | Required value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Template path | `CONTRIBUTION/templates/benchmark_report.md` |
| Status | Proposed normative template; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Report identity and revision | Stable identifier and exact revision of completed report |
| Subject and owner | Canonical component, interface, workload and responsible owner |
| Assignment and authority | Authorized scope and evidence reference |
| Authors and reviewers | Actual roles and review evidence, not presumed approvals |

This template governs the representation of benchmark evidence, not the implementation of benchmark protocols or the approval of performance changes. Apply the common template framework and `CONTRIBUTION/benchmarking/{README,methodology,reproducibility,statistical_analysis,performance_regressions}.md`, applicable testing, security, resource and quality contracts, root and nested AGENTS instructions and approved component specifications. MUST and SHOULD inherit their constitutional meanings. Fill each applicable field; explain non-applicability and identify unknowns. A missing required measurement cannot be replaced with a favorable estimate. The tables are human-readable record layouts, not a new runtime schema or authority registry.

## 2. Repository reconciliation and ownership

At the inspected revision, AGENTS section 62 requires evidence-driven optimization, relevant worst-case complexity and measurement conditions; correctness, security, memory safety, verification, reproducibility, public contracts and maintainability cannot be sacrificed. Section 63 prohibits secret leakage and unauthorized external diagnostics. The root Cargo manifest declares `compiler_bench` with `harness = false`, release opt-level 3, LTO, one codegen unit and stripping, and development opt-level 0 with debugging. These are observed declarations, not evidence of a successful benchmark or even of target availability. Actual build flags and effective profile must be recorded.

The inspected opening portion of `src/quantum/benchmarking/mod.rs` assigns workload generation, protocol orchestration, observations, metrics, statistical analysis, provenance and reporting to quantum benchmarking. It identifies `volume_estimator.rs` as an independent mathematical estimator and describes a future architecture; the facade documentation does not prove implementation of the planned modules. Quantum IR remains canonical; hardware calibration, routing, scheduling, QEC and simulation remain with their respective owners. A report consumes their evidence rather than redefining their semantics. No benchmark may authorize a hardware job, provider charge, external upload or source change by itself.

## 3. Question, scope and acceptance hypothesis

Complete before collecting confirmatory observations. Distinguish exploratory findings from predeclared acceptance tests. A changed hypothesis or threshold requires a new recorded analysis revision, with original results retained.

| Field | Report entry |
|---|---|
| Question | What measurable property is being evaluated and why? |
| Subject | Exact baseline and candidate identities, affected contracts |
| Workload population | Inputs, distributions, supported domain and exclusions |
| Primary metric | Definition, unit, direction of improvement, measurement boundary |
| Secondary metrics | Resource costs, correctness, stability, trade-offs |
| Acceptance rule | Approved threshold or comparison rule, uncertainty treatment, source |
| Non-goals | Claims explicitly outside the experiment |
| Risk | Confounders, possible regressions, irreversible or external effects |
| Decision use | Informational, regression investigation, or applicable quality gate |

No universal numerical performance threshold is introduced. Thresholds derive from approved contracts, operational objectives and measurement uncertainty. If none exists, report descriptive findings without claiming acceptance. Record the cost of collecting evidence and obtain authorization for external or resource-intensive work.

## 4. Candidate and baseline provenance

| Field | Baseline | Candidate |
|---|---|---|
| Repository, commit, tree, dirty changes | | |
| Artifact digest and build provenance | | |
| Toolchain, target triple, compiler flags | | |
| Manifest, lockfile and resolved graph identity | | |
| Features, profile and environment configuration | | |
| Workload generator, fixture and protocol revision | | |
| Runtime, driver, firmware, provider API | | |
| Calibration or capability snapshot | | |
| Semantic contract and verification evidence | | |

Record exact commands, working directory, relevant environment and exit statuses with secrets redacted. A package version is not a language, IR schema, driver or firmware version. Record generated inputs and their provenance, not merely generator names. A dirty tree requires exact diff or artifact identity; a commit alone is insufficient. Preserve the baseline rather than rebuilding it with uncontrolled dependency changes. Compare like with like or explicitly quantify the changed conditions. Do not claim bit-identical reproducibility from matching source alone.

## 5. Environment and measurement boundaries

| Dimension | Record |
|---|---|
| Physical or virtual environment | CPU architecture, topology, memory, accelerator, storage, virtualization |
| Software | OS, kernel, runtime, driver, compiler, instrumentation versions |
| Resource policy | Allocated resources, quotas, worker count, affinity, scheduling policy |
| Operating conditions | Power mode, frequency, temperature, contention, background activity |
| External services | Provider, region, queue, service version, network conditions, authorization |
| Clock and instruments | Clock type, resolution, calibration, overhead, counter availability |
| Timing boundaries | Setup, warmup, compilation, transfer, queue, execution, readout, cleanup |
| Environment drift | Observed changes, mitigation and remaining confounding |

Distinguish elapsed time, CPU time, device time and provider-reported time. Do not subtract estimated overhead without a documented method and uncertainty. Record cold and warm cache states separately. For distributed timing, identify clock synchronization assumptions; do not subtract timestamps from unrelated clocks without validation. Hardware, emulator and simulator evidence are distinct. Redact identifiers where disclosure is unnecessary, while retaining reproducible capability information. Missing instrumentation is unknown, not zero.

## 6. Workload and experimental protocol

| Workload ID | Domain | Input identity / generation | Scale dimensions | Expected semantics / oracle | Repetitions and order | Budget / stopping rule |
|---|---|---|---|---|---|---|
| Complete per workload | | | | | | |

Specify representative, boundary, adverse and scaling workloads as applicable. Describe input distributions, sparsity, graph topology, data locality, circuit width/depth, precision, concurrency and communication patterns where relevant. Preserve seed, generator version and generated artifact digest. A seed alone does not reproduce a workload when generator or PRNG behavior changes. Separate warmup, pilot and measured observations. Justify repetition count using precision, power, resource budget or protocol requirements; do not impose a universal fixed count. Randomize or interleave baseline/candidate runs when appropriate; record pairing and blocking. Define timeout, cancellation, resource exhaustion, retry and exclusion policies before execution. Retain failed and interrupted attempts. Do not retry until a favorable result appears. Resource controls are operational constraints, not architectural ceilings.

## 7. Correctness and safety prerequisites

| Obligation | Applicable contract | Verification method | Evidence identity | Outcome |
|---|---|---|---|---|
| Semantic equivalence | | | | |
| Numerical accuracy and precision | | | | |
| Security and privacy | | | | |
| Resource safety and cancellation | | | | |
| Compatibility and public interfaces | | | | |
| Reproducibility and maintainability | | | | |

A faster incorrect result is a failure. Use independent reference calculations or approved oracles where applicable; avoid validating an implementation solely against itself. Record tolerance units, absolute/relative criteria, numerical conditioning and justification. Compare equivalent outputs, precision, error budgets and guarantees. Safe Rust is mandatory within the applicable first-party boundary; do not weaken crate enforcement or bypass validation to improve a metric. Experimental unsafe interoperability requires the separately authorized audited boundary and cannot override an existing forbid attribute. Distinguish benchmark instrumentation from production behavior. If correctness or security prerequisites fail or remain unverified, performance observations may be retained for diagnosis but cannot establish an accepted improvement.

## 8. Metrics and raw observations

| Metric ID | Definition / formula | Unit | Direction | Measurement boundary | Instrument | Aggregation |
|---|---|---|---|---|---|---|
| Complete per metric | | | | | | |

| Observation ID | Candidate / baseline | Workload | Run / pair ID | Timestamp / conditions | Raw value and unit | Outcome | Evidence reference |
|---|---|---|---|---|---|---|---|
| Complete per observation or reference versioned dataset | | | | | | | |

Record latency distribution, throughput, peak and sustained resource use, allocations, storage, network traffic, energy and cost when relevant and measurable. Define denominators: completed valid operations, requested operations, bytes, shots or other units must not be interchanged. Distinguish peak memory from cumulative allocation, resident memory from allocator estimates, and device memory from host memory. Report unsuccessful operations separately and include their cost when evaluating end-to-end efficiency. Preserve raw data, units, timestamps, missing values and instrument limitations. Do not silently convert missing or censored values to zero. Protect raw records with access control, provenance and integrity checks; avoid exporting confidential workload contents.

## 9. Statistical analysis and uncertainty

| Metric / workload | Sample size and effective independent units | Baseline estimate | Candidate estimate | Effect size | Interval and method | Assumptions / exclusions | Interpretation |
|---|---|---|---|---|---|---|---|
| Complete per comparison | | | | | | | |

Use an estimator appropriate to the distribution and decision. State mean, median, quantile or other statistic explicitly. Quantile estimates require sufficient tail observations and an uncertainty method appropriate to the sampling design. For paired runs analyze paired differences or ratios with the pairing preserved. Repeated measurements within a single circuit, machine or batch may be correlated; identify independent sampling units and use appropriate clustered or hierarchical analysis. Document confidence level, interval method, resampling seed and algorithm, multiple-comparison handling and stopping rules. Do not equate statistical significance with practical importance or absence of significance with equivalence. Equivalence requires a justified margin and suitable method. Report outliers and exclusions with predeclared rules and sensitivity analysis; preserve all raw attempts.

For a lower-is-better positive metric, relative reduction is `(baseline - candidate) / baseline` and speedup is `baseline / candidate`. For higher-is-better positive metrics, relative gain is `(candidate - baseline) / baseline`. State percentage conversion and denominator. Zero or invalid denominators require a defined alternative, not infinity presented as a measured improvement. Report absolute differences as well. Do not average ratios across workloads without a justified weighting and aggregation method. Distinguish measured confidence intervals from prediction intervals and theoretical bounds.

## 10. Complexity, resources and scalability

| Dimension | Input variable / unit | Theoretical time / space bound | Assumptions | Measured range | Observed behavior | Limits / failure behavior |
|---|---|---|---|---|---|---|
| Complete per relevant dimension | | | | | | |

State worst-case complexity where relevant, including preprocessing, auxiliary storage, communication and output size. Identify average-case or amortized assumptions separately. Empirical scaling is not proof of asymptotic complexity. Report tested ranges, saturation, backpressure, partitioning, streaming, cancellation and resource exhaustion behavior. For parallel scaling distinguish strong scaling (fixed total work) and weak scaling (fixed work per worker); define speedup and efficiency relative to the actual baseline worker count. Record overhead and work inflation. Do not extrapolate beyond measured conditions without labeling the model and uncertainty. No arbitrary universal ceilings on qubits, cores, devices, nodes, tensor dimensions, memory or workload size may be introduced. Physical, representation, algorithmic, security and negotiated budget constraints must be explicit and justified. POCO-REAF preserves meaning across compatible targets, not identical performance or unlimited resources.

## 11. Domain-specific evidence extensions

Complete only applicable extensions; reference owning specifications rather than creating duplicate protocols.

| Domain | Required additional context |
|---|---|
| Classical / compiler | Input program and IR identity, pass configuration, compilation versus execution, optimization level, generated artifact, correctness oracle |
| Quantum | Protocol and version, circuit ensemble, width/depth, shots, independent circuits, backend identity, calibration time, routing/scheduling and mitigation configuration, raw counts, uncertainty |
| HDL / embedded | Synthesis and timing constraints, target device, toolchain, clock, area/power estimates versus measurements, timing closure and functional verification |
| AI / tensor | Model and dataset identity, precision, batch/sequence dimensions, quality metric, preprocessing, accelerator, training versus inference, transfer costs |
| Distributed | Topology, node heterogeneity, network, replication/consistency, failure conditions, queue and communication overhead, clock assumptions |
| Hybrid / future | Domain boundary, transfer and synchronization costs, capability negotiation, semantic equivalence and extension-specific evidence |

For quantum volume, use the owning protocol and estimator contracts; report heavy-output observations, threshold, confidence method and independent circuit sampling assumptions. Do not infer quantum volume from width alone, confuse shots with independent circuits, or report a mathematical estimator as a completed hardware experiment. Distinguish ideal simulation, noisy simulation and physical execution. Preserve logical versus physical qubit identities. Calibration and mitigation may change the comparability of runs. For HDL distinguish estimated timing/power from measured physical operation. For AI compare quality at equivalent accuracy or explicitly report trade-offs. Domain-specific numerical constants require protocol or mathematical justification, not a universal limit.

## 12. Regression disposition and decision record

| Finding ID | Contract / metric | Evidence | Effect and uncertainty | Classification | Owner | Required action / verification |
|---|---|---|---|---|---|---|
| Complete per finding | | | | | | |

Classify according to the applicable performance regression procedure. Distinguish verified regression, suspected regression, environmental change, measurement defect and inconclusive result; these descriptive labels do not replace canonical verification outcomes. Compare against approved thresholds and equivalent workloads. Identify regressions in secondary metrics even when primary performance improves. Record whether a trade-off is allowed by the governing contract; do not approve it through a report alone. Preserve unfavorable runs and baseline history. A failed or missing required gate blocks acceptance unless the governing policy permits a separately authorized alternative satisfying the obligation. No weakened assertions, disabled checks, hidden telemetry or unsupported claims. Remediation, reruns and threshold changes require applicable authorization and new evidence.

## 13. Reproduction and evidence handoff

| Artifact | Exact identity / digest | Storage reference | Access and retention policy | Reproduction instructions |
|---|---|---|---|---|
| Source and build inputs | | | | |
| Workloads and fixtures | | | | |
| Raw observations and failed attempts | | | | |
| Analysis code and configuration | | | | |
| Environment and calibration metadata | | | | |
| Verification logs and report | | | | |

Record commands in executable order, prerequisites, expected outputs, tool versions and resource policy. Offline reproduction should be supported where technically possible; identify unavoidable provider dependencies and authorized access. A digest detects content mismatch but does not alone establish authenticity. Record signatures or trusted provenance when required. Preserve original observations and derived analysis separately. Record whether reproduction means identical artifacts, deterministic outputs, numerical equivalence or statistical agreement. Do not promise future hardware availability. If exact reproduction is impossible, document the closest valid alternative and limitations. Retention derives from approved evidence, privacy and operational policies, not an arbitrary universal duration. Do not execute historical artifacts blindly. Report all verification outcomes using passed, failed, skipped, cancelled, not executed, inconclusive or not applicable, with reasons and evidence.

## 14. Acceptance criteria and verification scenarios

The following local identifiers are proposed template review aids, not a global schema. Every applicable criterion requires a concrete evidence reference. Missing mandatory evidence blocks acceptance.

| ID | Acceptance criterion |
|---|---|
| AC-01 | Report identity, revision, subject and owner are unambiguous. |
| AC-02 | Governing contracts and authorized scope are recorded. |
| AC-03 | Empirical question and non-goals are explicit. |
| AC-04 | Primary and secondary metrics have definitions and units. |
| AC-05 | Acceptance rule is predeclared or report is labeled descriptive. |
| AC-06 | Baseline and candidate source/artifact identities are exact. |
| AC-07 | Toolchain, dependencies, features and effective profiles are recorded. |
| AC-08 | Hardware/software environment and resource policy are identified. |
| AC-09 | Timing boundaries and instrument limitations are explicit. |
| AC-10 | Workload identity, generator and scale dimensions are reproducible. |
| AC-11 | Sampling, warmup, ordering and stopping rules are justified. |
| AC-12 | Failed, cancelled and excluded attempts remain traceable. |
| AC-13 | Correctness prerequisites have applicable independent evidence. |
| AC-14 | Security, privacy and Safe Rust obligations are preserved. |
| AC-15 | Raw observations are available or access limitations documented. |
| AC-16 | Aggregation and denominator definitions are consistent. |
| AC-17 | Statistical assumptions and uncertainty are documented. |
| AC-18 | Correlation, multiplicity and exclusions are handled where applicable. |
| AC-19 | Effect sizes and practical significance are distinguished. |
| AC-20 | Relevant complexity bounds and assumptions are stated. |
| AC-21 | Measured scaling range and resource exhaustion behavior are explicit. |
| AC-22 | Domain-specific protocol and capability evidence is supplied. |
| AC-23 | Simulator, emulator, estimates and hardware results are distinguished. |
| AC-24 | Regressions and trade-offs are visible with owners and actions. |
| AC-25 | Reproduction instructions and artifact integrity are recorded. |
| AC-26 | No arbitrary architectural limits or unsupported guarantees are introduced. |
| AC-27 | Required gates and unexecuted checks are truthfully reported. |
| AC-28 | Review, authorization, limitations and final disposition are traceable. |

| ID | Review scenario | Expected disposition |
|---|---|---|
| VS-01 | Candidate commit unknown | Block comparative acceptance. |
| VS-02 | Debug baseline compared with release candidate | Reject causal claim unless profile difference is intended and controlled. |
| VS-03 | Changed dependency graph | Identify confounder and isolate or qualify comparison. |
| VS-04 | Faster incorrect output | Fail correctness prerequisite. |
| VS-05 | Security validation disabled | Reject improvement claim. |
| VS-06 | Missing timing boundary | Require definition before comparison. |
| VS-07 | Zero baseline denominator | Report absolute difference or justified alternative. |
| VS-08 | Warm versus cold cache | Separate conditions or control them. |
| VS-09 | Failed attempts discarded | Require full attempt history. |
| VS-10 | Timeout treated as zero latency | Reject aggregation. |
| VS-11 | Correlated observations treated as independent | Reanalyze with appropriate sampling units. |
| VS-12 | Threshold changed after observing results | Preserve original analysis; label revised exploratory decision. |
| VS-13 | No significant difference claimed as equivalence | Require equivalence method or mark inconclusive. |
| VS-14 | Unmeasured memory reported as zero | Mark unknown. |
| VS-15 | Scaling beyond tested range asserted as measured | Restrict claim to evidence; label extrapolation. |
| VS-16 | Simulator result labeled physical hardware | Correct provenance and reject hardware claim. |
| VS-17 | Quantum shots treated as independent circuits | Correct sampling model. |
| VS-18 | HDL estimated power labeled measured | Correct evidence classification. |
| VS-19 | AI throughput improves with degraded quality | Report trade-off and evaluate governing contract. |
| VS-20 | External upload lacks authorization | Do not upload; record blocked operation. |
| VS-21 | Required benchmark skipped by CI | Record skipped, not passed. |
| VS-22 | Historical report superseded | Preserve original and link revised evidence. |

## 15. Completion, limitations and review

Complete the applicable AGENTS section 81 assignment report: Assignment; Repository; Base commit; Components inspected; Files inspected; Applicable instructions; Files created; Files modified; Files deleted; Design contracts satisfied; Verification performed; Verification results; Unexecuted checks; Known limitations; Outstanding work; Commit; Pull request; Repository verification status. Include the benchmark decision, exact evidence revision, operating conditions, residual risks, responsible reviewer, actual authorization and follow-up requirements. A report is not a production-readiness certificate or authorization to merge, release, deploy or execute a provider job.

Template preparation baseline: fresh retrieval of AGENTS sections 62–63, root Cargo.toml and the opening 7,000 characters of quantum benchmarking mod.rs at the stated revision. Opening portions of the five existing benchmarking contribution specifications and common template README were inspected from the 217-document archive. This is scoped inspection, not a full repository audit. No benchmark, build, test, hardware job, security scan, independent review or executable template validation was performed. The proposed tables and local identifiers require approval. Blank table cells are intentional reusable entry fields, not claims of completed evidence. No source or remote repository mutation is authorized by this document.
