# Zamani — Benchmarking Governance

Path: `CONTRIBUTION/benchmarking/README.md`

Status: Proposed normative contribution standard; subject to owner approval.

## 1. Purpose and authority

Benchmarking MUST establish measurable properties of a specified workload under identified execution conditions. It MUST NOT substitute for correctness verification. Root `AGENTS.md`, applicable nested instructions, approved architectural decisions and component contracts govern this procedure. Section 62 requires evidence-driven performance improvements without sacrificing correctness, security, safety, reproducibility, public contracts or maintainability. Sections 63–64 govern diagnostics and CI integrity. POCO-REAF requires portable meaning, not identical performance on every substrate. A benchmark result is scoped evidence, not a universal hardware guarantee.

## 2. Repository baseline

Inspected commit: `86953f4af2459c3a3ebc598397e77fa47938c9af`. `CONTRIBUTION/ARCHITECTURE.md` proposes this directory and four companion procedures. Its illustrative CONTRIBUTING spelling is not a directory rename authorization. `src/quantum/benchmarking/mod.rs` identifies `volume_estimator` as the currently implemented public estimator, exports subsystem identity `zamani.quantum.benchmarking`, API version 1, and reports `Incremental`. Protocol classifications and architecture markers do not establish execution capability. The module describes a historical inline parent declaration; actual parent wiring requires separate inspection before implementation. `.github/workflows/ci.yml` conditionally runs `cargo bench --no-fail-fast 2>&1 | tee bench_results.txt` on Ubuntu, permits step failure and uploads output. The final gate does not depend on that job. A pipeline exit status must not be assumed to preserve the benchmark command's failure without verifying shell semantics. No workflow changes or benchmark execution are authorized by this document.

## 3. Directory ownership

| Document | Responsibility |
|---|---|
| README.md | Admission, boundaries, common evidence and governance |
| methodology.md | Experimental design, measurement boundaries and controls |
| reproducibility.md | Material closure, environment, replay and provenance |
| statistical_analysis.md | Estimators, uncertainty, dependence and decision rules |
| performance_regressions.md | Baselines, comparison, triage and enforcement |

These are contribution procedures, not new Rust modules. `../components/quantum/benchmarking.md` governs the quantum implementation. `../testing/README.md` governs correctness tests; `../verification/verification_evidence.md` governs verification evidence. Existing component owners retain metric semantics and implementation responsibilities. No shared benchmark crate, registry or wire format is established by this README.

## 4. Benchmark contract

Before measurement, the owner MUST specify subject revision and artifact identity, workload identity and parameters, question, metric definition and units, direction of improvement, measurement boundary, correctness oracle, target requirements, environment, sampling plan, resource budget, failure policy, comparison baseline and evidence destination. A metric MUST identify numerator, denominator, population and aggregation; throughput of attempted operations is not throughput of successful operations. Latency MUST identify start and end events. Missing values MUST remain missing, not zero. Every claim MUST identify the exact contract revision. Changes to metric meaning require compatibility review, not reuse of a historical label.

## 5. Independent implementation sequence

Where new implementation is authorized, first freeze existing owner contracts and identify gaps. Establish independent metric definitions, validation, workload identities and observation schemas before generators, execution adapters or analysis. Implement reference oracles before comparative measurements. Add bounded observation collection and explicit cancellation before orchestration. Add analysis and reporting after observation contracts are stable. Register public modules only when files and tests exist. Reuse canonical types and errors; no benchmark-specific compiler IR, scheduler, allocator, authorization engine or provider registry. Safe Rust applies to harnesses and generators; dependency exceptions require existing governance. No mandatory new dependency is implied.

## 6. Experiment lifecycle

Prepare immutable subject and workload manifests; validate requirements and authorization; acquire resources through their owners; establish environment and measurement controls; verify workload correctness; execute warmup if justified; collect observations; reconcile completion and cleanup; validate observation integrity; analyze according to the declared plan; review and publish scoped claims. Each stage MUST record its disposition. A failed setup MUST NOT produce a successful zero-duration sample. Cancellation MUST preserve permitted partial evidence and prevent further work where controllable. Unknown remote completion MUST be reconciled rather than assumed terminated. Publication is separate from execution authority.

## 7. Measurement boundaries

Separate compilation, optimization, artifact loading, initialization, queue wait, data transfer, execution, synchronization, verification and teardown where measurable. End-to-end measurements MUST identify included stages and MUST NOT be compared directly with kernel-only measurements. Asynchronous submission completion is not execution completion. Device and host clocks MUST NOT be subtracted without a justified mapping and uncertainty. Measure elapsed time using an appropriate monotonic source; record resolution and overhead. Energy MUST identify measurement boundary and integration interval. Memory MUST distinguish peak live allocation, reserved capacity and process resident memory. Instrumentation overhead MUST be measured or disclosed; instrumentation MUST NOT silently alter the property being compared.

## 8. Workloads and scaling

Workloads MUST identify input distribution, shape, size, complexity, data locality, expected effects and valid result criteria. Synthetic, recorded, generated and production-derived workloads MUST remain distinguishable. Record generator version and seed where relevant; seed alone is insufficient if algorithm or input order changes. Include representative and adverse cases justified by the component contract. Scaling studies MUST identify varied dimensions and controlled dimensions, including strong versus weak scaling where applicable. Report representational overflow, unsupported targets, physical capacity and operational budget exhaustion separately. No fixed number of workers, qubits, nodes, dimensions or samples becomes an architectural maximum. Extrapolation MUST be labeled as a model, with its range and assumptions.

## 9. Correctness admission

A benchmark MUST verify the result or identify a justified verification strategy before admitting performance claims. Exact, approximate and statistical contracts require different oracles. Numerical tolerances MUST derive from the operation and error model; do not widen them to admit a faster implementation. Verify required effects, ordering and resource cleanup as applicable. Compare equivalent work and equivalent guarantees, not a verified baseline against an unchecked candidate. A failed correctness check invalidates the affected performance claim even if timing is available. Preserve diagnostic measurements as failed observations. Formal proof obligations remain with verification owners. Benchmarking does not establish absence of vulnerabilities or universal semantic equivalence.

## 10. Statistical discipline

Declare sampling unit, independent replication, warmup, stopping rule, estimator and uncertainty method before observing comparative results. Repeated measurements within one process or device session may be dependent. Do not treat correlated shots, batches or requests as independent without justification. Record failures, timeouts and censored observations; exclusion requires a predeclared rule or documented review. Report sample count and dispersion with central estimates; tail quantiles require adequate support. Distinguish practical effect size from statistical significance. Multiple comparisons and adaptive stopping require appropriate controls. An inconclusive result is not proof of equivalence. Statistical methods and thresholds belong to approved protocol-specific policies, not a universal constant.

## 11. Domain-specific obligations

| Domain | Required boundary and evidence |
|---|---|
| Frontend/compiler | Separate parsing, semantic analysis, verification, lowering and code generation; bind source and artifact revisions; verify diagnostics and output semantics. |
| ZUIR/optimization | Measure pass work and representation growth; preserve legality and equivalence evidence; count actual transformations, not merely visited operations. |
| Classical | Identify numeric precision, rounding, input conditioning, vectorization and reduction ordering; verify output error and memory use. |
| Quantum | Distinguish ideal simulation, noisy simulation and hardware; identify circuit, shots, calibration, compilation and protocol; retain raw counts and uncertainty. |
| QEC/ZQN | Identify code, noise model, decoder, physical/logical error metrics and confidence; distinguish exact distance from bounds and estimates. |
| HDL | Separate synthesis, simulation and physical timing; identify clock constraints, target and tool versions; verify functional behavior. |
| AI | Identify model, weights, tokenizer, precision, batch and context; distinguish prefill, generation and total latency; verify quality and disclose stochasticity. |
| Hybrid | Include classical feedback, synchronization, transfers and quantum execution boundaries; preserve causal ordering. |
| Distributed | Identify topology, consistency guarantees, failures, network conditions and successful work; do not count duplicates as completed work. |
| ZUR/ZHAL | Separate dispatch, queue, acquisition and actual execution; verify provider identity and lifecycle outcomes; distinguish capability from availability. |
| Danga/tooling | Separate cold and warm caches, dependency materialization, compilation and editor response; verify cache validity and output equivalence. |

Future domains MUST supply their own metric semantics and adapters without changing existing domain meanings or requiring a closed global enumeration.

## 12. Quantum reference boundary

The inspected quantum facade exports `QuantumVolumeConfig`, `QuantumVolumeResult`, `QuantumVolumeEstimator`, confidence interval types and protocol constants. These establish estimator interfaces, not circuit generation, hardware execution or calibration evidence. A result constructed from supplied probabilities is not a hardware observation. The mathematical estimator MUST be tested independently of protocol orchestration. Quantum-volume claims require the approved protocol's circuit ensemble, ideal heavy-set definition, sampling design, statistical method and execution provenance. The strict threshold decision and confidence convention MUST match the protocol; a named confidence constant alone does not establish one-sided interval semantics. Existing `BenchmarkProtocol` variants are classifications, not a capability registry. Unknown future protocols require explicit identity and validated contracts, not silent mapping to an existing protocol.

## 13. Resources and cancellation

Use invocation-scoped budgets for memory, observations, execution time, shots, tasks, storage and authorized provider consumption as applicable. Account for generators, warmup, analysis and cleanup, not only timed work. Check arithmetic and conversions. Bound concurrent in-flight work through resource owners. A configured test budget is not a language limit. Resource exhaustion MUST be distinguishable from algorithm failure and unsupported capability. Do not discard incomplete samples to improve reported throughput. A timeout MUST identify the measured boundary and whether underlying work remains active. Ordinary unit tests MUST NOT require hardware access. Hardware campaigns require explicit authorization and feasible resource acquisition.

## 14. Security, privacy and sovereignty

Treat workload data, artifacts, generators and provider responses as untrusted. Validate before execution; isolate according to threat model. Do not run arbitrary downloaded benchmark scripts implicitly. Use synthetic or approved minimized data; record license and provenance. Never publish credentials, private workloads, raw customer prompts or sensitive provider identifiers. Local observation is not permission for external telemetry. Offline execution MUST remain possible for applicable local benchmarks using verified local materials; unavailable external hardware is reported unavailable, not simulated silently. Remote expenditure and data transfer require separate authorization. Redaction MUST preserve the ability to interpret evidence or mark the affected claim unverifiable.

## 15. Evidence and CI admission

A report MUST bind subject, baseline, workload, metric contract, environment, observations, correctness evidence, statistical plan, analysis version, exclusions, resource outcomes and reviewer disposition. Preserve raw observations or a justified verifiable reference. Report skipped, failed, cancelled, unsupported and incomplete campaigns separately. A missing artifact cannot satisfy an evidence gate. The current CI benchmark job is conditional and nonblocking; its output is advisory unless an approved policy establishes a mandatory gate. Do not infer a pass from artifact upload or overall workflow success. Required campaigns MUST enforce their own exit status and validate report completeness. No workflow change is authorized here. Retention and tool versions require approved policy. Local evidence and remote CI evidence must identify their different environments.

## 16. Integration contracts

| Producer → consumer | Required exchange and rejection rule |
|---|---|
| Component owner → benchmark planner | Versioned workload and correctness contract; reject unresolved semantics. |
| Compiler → execution adapter | Artifact identity, target and verification evidence; reject mismatched artifact. |
| Resource owner → campaign | Confirmed reservation and budget; reject uncertain or expired authority. |
| Generator → executor | Validated workload and reproducibility inputs; reject unsupported mandatory requirements. |
| Executor → collector | Identity-bound observations and completion disposition; reject mismatched or duplicate observations under the declared policy. |
| Collector → analysis | Units, raw observations, missingness and sampling metadata; reject incompatible population or incomplete required data. |
| Analysis → regression review | Effect, uncertainty, baseline compatibility and correctness disposition; reject unsupported comparisons. |
| Review → CI/reporting | Approved scoped claim and evidence references; reject stale, unauthorized or incomplete mandatory evidence. |

Adapters MUST preserve canonical errors and identities; conversions MUST be documented and tested. A benchmark report does not grant execution or publication authority.

## 17. Review and maintenance

Reviewers MUST check the question, measurement boundary, oracle, sample design, environment comparability, raw evidence and uncertainty. A baseline MUST be immutable and attributable; historical performance is not automatically acceptable performance. Changes to workloads, instrumentation, compiler flags, hardware, calibration, dependencies or analysis invalidate comparisons unless compatibility is justified. Maintain historical reports without silently rewriting results. Investigate regressions before updating baselines. Do not remove adverse workloads merely to improve aggregate results. Document intentional tradeoffs and obtain approval for changed guarantees. Preserve failed campaigns for diagnosis under retention and privacy policies.

## 18. Mandatory acceptance scenarios

The following are design acceptance obligations, not executed test results. Each applicable scenario MUST have a reproducible setup, observable assertion and evidence reference.

| ID | Setup and required observation |
|---|---|
| B01 | Missing workload identity: admission rejects before execution. |
| B02 | Metric lacks units: report cannot be admitted. |
| B03 | Different metric boundaries: comparison is rejected or explicitly separated. |
| B04 | Incorrect candidate output: faster timing does not pass correctness admission. |
| B05 | Missing baseline: report describes absolute measurement only. |
| B06 | Changed artifact digest: old evidence cannot attach to new artifact. |
| B07 | Generator version changes with same seed: replay identity changes. |
| B08 | Failed setup: no successful zero-duration observation. |
| B09 | Asynchronous submission returns early: execution latency remains unmeasured until completion. |
| B10 | Unmapped device clock: cross-clock duration is not fabricated. |
| B11 | Warm cache versus cold cache: results remain separate. |
| B12 | Instrumentation changes output: affected claim rejected. |
| B13 | Failed requests: successful throughput excludes them and failure count remains visible. |
| B14 | Duplicate distributed completion: no double-counted successful work. |
| B15 | Correlated samples: independence assumption rejected or corrected. |
| B16 | Insufficient tail observations: tail claim marked unsupported. |
| B17 | Timeout: censoring and unresolved work recorded. |
| B18 | Cancellation during collection: partial evidence labeled incomplete. |
| B19 | Remote release uncertain: no confirmed cleanup claim. |
| B20 | Budget exhausted in generator: typed resource disposition before execution. |
| B21 | Size arithmetic overflows: explicit rejection, no wrapped workload. |
| B22 | Larger representable workload within budget: no arbitrary architectural rejection. |
| B23 | Unsupported provider capability: no silent substitute. |
| B24 | Offline local workload: no implicit network access. |
| B25 | Unapproved remote workload transfer: blocked before effect. |
| B26 | Secret-bearing observation: protected from publication. |
| B27 | Unlicensed dataset: excluded from distributable corpus. |
| B28 | Synthetic quantum counts: never labeled hardware observations. |
| B29 | Quantum protocol enum variant alone: no implementation claim. |
| B30 | QEC lower bound: never reported as exact distance. |
| B31 | HDL simulation result: never labeled physical timing measurement. |
| B32 | AI model weights differ: comparison identifies changed subject. |
| B33 | Changed consistency guarantee: distributed throughput comparison not equivalent. |
| B34 | Changed numeric precision: accuracy and performance tradeoff disclosed. |
| B35 | Benchmark command fails: required gate cannot pass through successful output capture. |
| B36 | Conditional CI job skipped: report explicitly skipped. |
| B37 | Report upload succeeds with missing observations: no evidence admission. |
| B38 | Inconclusive confidence interval: no equivalence claim. |
| B39 | Baseline update without review: rejected by approved governance. |
| B40 | Future metric/domain: extension retains existing metric semantics and validates its own contract. |

## 19. Completion gates

A benchmark specification is ready only when its owner, workload, measurement boundary, oracle, metric, sampling, resources, failure handling, evidence and integration contracts are resolved. An implementation is ready only after applicable executable tests, independent reference checks, reproducibility checks and integration verification succeed. A performance claim is admissible only when its evidence is complete, current, comparable and reviewed. A component is not production-ready merely because its benchmark passes. Required gates cannot be weakened to admit a result. Report actual commands, revisions, outcomes and outstanding limitations. Documentation-only work MUST NOT claim implementation or execution completion.

## 20. Outstanding decisions and final declaration

Owner approval remains required for shared harness placement, dependency selection, persistent report schema, retention, mandatory campaign matrix, risk-specific regression thresholds, statistical policies and provider test environments. Companion documents will elaborate procedures without introducing competing authorities. Existing CI enforcement gaps require separately authorized remediation. The inspected quantum facade's maturity statement and parent wiring require verification against actual integration before implementation claims. This document does not authorize source changes, paid hardware execution, telemetry, new dependencies or pull requests.

All benchmarking contributions MUST preserve Safe Rust, canonical ownership, independent-file implementation, explicit resource management, correctness and POCO-REAF. Performance evidence must be honest, scoped, reproducible where possible and independently reviewable.
