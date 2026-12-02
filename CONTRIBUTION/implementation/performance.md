# Zamani — Performance

## 1. Document identification

| Property | Value |
|---|---|
| Document | Performance |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/performance.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Require evidence-based efficiency improvements.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Establish representative workloads, correctness oracle, baseline and measurement environment.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Measure latency, throughput and resource use with appropriate statistics; distinguish algorithmic complexity from observed behavior. Preserve semantics and report tradeoffs.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not weaken verification or use fabricated benchmark results to claim speedups.

## 9. Verification and acceptance

Compare reproducible baseline and candidate results, including correctness and resource regressions.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Performance authority and scope

This expansion is subordinate to AGENTS.md, particularly sections 19–21, 54, 60 and 62. It applies to existing and future compiler, runtime, quantum, classical, HDL, AI, distributed, standard library and Danga components. Applicability does not establish that any of these capabilities are implemented. The component owner defines semantic equivalence and acceptable resource tradeoffs; deployment authorities define operational budgets. A benchmark author cannot authorize weaker semantics, new dependencies, telemetry, hardware expenditure or public API changes. Conflicts require governance resolution before acceptance.

Performance is a property of an operation under specified conditions, not an intrinsic universal rating of a component. A faster invalid result is not an improvement. A successful microbenchmark is not evidence of end-to-end production readiness. Preserve independent foundational modules: measurement infrastructure consumes their interfaces rather than making foundational types depend on benchmark harnesses.

## 12. Mandatory performance contract

Every resource-intensive file contract MUST record the following, or explicitly justify non-applicability. This register is a review instrument, not a new runtime schema.

| Field | Required content |
|---|---|
| Authority | Exact path, owning component, approved semantic contract and baseline revision |
| Work unit | Validated input, completed output, operation boundaries and correctness oracle |
| Dimensions | Input sizes, shapes, sparsity, topology, precision, concurrency and relevant distributions |
| Complexity | Time and space bounds, assumptions, worst case and amortized behavior where applicable |
| Metrics | Units, measurement method, scope, aggregation and uncertainty |
| Resources | Budget source, accounting owner, admission, peak and retained consumption |
| Environment | Target, toolchain, features, build profile, hardware and execution conditions |
| Failure | Invalid, unsupported, exhausted, cancelled, timeout and partial outcome classification |
| Concurrency | Worker policy, queueing, contention, ordering and cancellation effects |
| Acceptance | Approved comparison method, thresholds, required evidence and reviewer |

No field may silently default to a claimed guarantee. Thresholds MUST originate from approved requirements or measured deployment needs, not arbitrary universal constants. A missing threshold means acceptance is unresolved, not automatically passed.

## 13. Workload construction and correctness

Define a workload family, not just a single convenient example. Include representative normal cases, adversarial but valid cases, boundary inputs and relevant malformed inputs. Parameterize size, density, nesting, distribution and repetition where relevant. Fixture values MAY be fixed for reproducibility; they MUST NOT constrain the production implementation. Record fixture provenance, generator version and explicit seed where stochastic generation is appropriate. Keep fixture generation outside the timed interval unless generation is the operation being measured.

Validate each workload against the authoritative grammar, semantic model or component input contract. Establish an independent reference, invariant, equivalence check or approved statistical oracle before measuring. For compilation, distinguish lexing, parsing, validation, lowering, optimization, artifact generation and execution. Define whether setup, allocation, copying, validation and cleanup are included. A failed compilation MUST NOT enter the successful latency population. Expected rejection workloads form a separate population with their own correctness assertions. Never discard Result with .ok() merely to make a benchmark continue.

## 14. Measurement semantics

| Metric | Required interpretation |
|---|---|
| Latency | Elapsed time from defined start to defined completion; separate queue and service time where relevant |
| Throughput | Verified completed work per unit time; exclude failed or incomplete work unless explicitly labeled |
| Peak memory | Maximum observed consumption within stated accounting boundary; distinguish allocator and process measurements |
| Retained memory | Live or reserved memory after defined cleanup; identify caches and ownership |
| CPU work | CPU time or work counters, distinguished from elapsed time |
| Storage and network | Bytes read/written/transferred, including retries and relevant overhead |
| Hardware work | Device-specific units, calibration context and host/device transfer costs |
| Quality | Fidelity, approximation error or other domain-approved correctness measure |

Report measurement resolution and unavailable counters. Do not substitute zero for missing measurements. Do not combine incompatible units or compare metrics from different scopes without normalization justified by the contract. Measure both cold and warm paths when cache state materially affects results. Explicitly separate startup, steady state and teardown. Instrumentation overhead MUST be assessed; instrumentation MUST NOT become an implicit production dependency.

## 15. Experimental protocol and statistics

Before execution, register baseline and candidate revisions, workload matrix, correctness criteria, sampling method, environment, stopping rule and comparison policy. Select repetition and warm-up according to variability, timer resolution, available resources and the approved experimental design. Do not tune stopping rules after observing favorable results. Record independent trials and raw observations or a reproducible retained summary when raw data cannot be retained. Report sample count, central tendency, dispersion and relevant tail quantiles with uncertainty where supported by sample size. Do not present an unsupported extreme quantile as reliable.

Interleave or randomize baseline/candidate trials where drift matters; record order and seed. Record thermal throttling, background load, clock changes, cache state, compiler flags and device calibration where relevant. Define outlier policy in advance; retain excluded observations and reasons. A failed or interrupted trial is a recorded outcome, not a silently removed sample. If uncertainty overlaps the approved decision boundary, classify the comparison as inconclusive and request further evidence rather than claim improvement. Compare equivalent verified work, not merely equal input byte counts.

## 16. Complexity and algorithm selection

Identify independent dimensions (for example nodes, edges, operands, samples, qubits, tasks and workers) and avoid collapsing them into one size where behavior differs. Document time, auxiliary space, output size and communication complexity where applicable. Explain amortization, sparsity assumptions, recursion depth, numerical precision and worst-case adversarial behavior. Distinguish theoretical complexity from empirical scaling. Exponential simulation cost is a property of an algorithm, not permission to encode a universal qubit ceiling.

Select algorithms through explicit capabilities, resource estimates and approved policies. Adaptive thresholds require documented origin, validity range and tests around the switching boundary. No hidden fallback may change exactness, security or semantic guarantees. Approximate methods require an explicit accuracy contract and labeled results. If no suitable method fits the budget, return a structured failure or explicitly authorized partial result. Avoid speculative allocation based solely on unchecked estimates.

## 17. Resource and scalability integration

Consume canonical component limits and resource managers. Distinguish requested, admitted, reserved, consumed and released resources. Use checked arithmetic for size and work estimates; never wrap counters or silently truncate. Bound queues and apply backpressure according to configured policy. A benchmark budget is independent of production resource policy and cannot weaken it. Exercise multiple authorized budget settings and demonstrate that a deployment default is not a semantic ceiling.

Where applicable, evaluate streaming, sparse representations, incremental processing, partitioning and lazy evaluation against dense or eager alternatives. Measure peak and retained memory, allocation churn and I/O amplification. Include cleanup and cancellation costs where material. Record allocator abort and external termination as observed failures; do not promise recovery from all platform allocation failures. Do not deliberately exhaust shared infrastructure without authorization. Scalability claims require measured ranges or mathematical analysis with explicit assumptions.

## 18. Concurrency and heterogeneous execution

Measure worker count, queue capacity, contention, scheduling overhead, fairness, synchronization and useful work. Worker count MUST be configurable or derived from admitted capabilities, not a universal constant. Compare single-worker and parallel behavior where appropriate; identify serial bottlenecks and oversubscription. Verify deterministic output or the approved nondeterministic equivalence relation before reporting speedup. Include cancellation and task cleanup under contention. Avoid benchmarks that count submission as completion.

For accelerators and quantum hardware, separate host preparation, transfer, queueing, device execution, measurement and postprocessing. Report target identity, capability snapshot, calibration age, shots and uncertainty where applicable. Physical measurement variability MUST NOT be described as deterministic latency or fidelity. Compare simulators and devices only under an explicit equivalence and quality contract. Distributed measurements MUST account for retries, partitions, duplicate work, network variability and clock uncertainty. No implicit remote calls or paid device usage are authorized by this document.

## 19. Build, cache and reproducibility

Record actual Cargo package, target, features, lockfile identity, compiler version, profile, optimization flags and relevant environment. Compare equivalent profiles; debug-to-release comparison is a profile comparison, not evidence of an algorithmic improvement. Record incremental and clean build conditions, dependency availability and cache state. Danga cache hits MUST be validated against complete authorized keys and artifact integrity; cache misses, invalidation and corrupted entries require separate tests. Do not count stale or incorrect artifacts as successful accelerated builds.

Generated code must be reproducible from its authoritative sources. Benchmark harness changes and production changes SHOULD be independently reviewable. Preserve stable identities and deterministic serialization. Benchmark timing metadata must not enter canonical artifact identity unless explicitly part of the approved schema. No requirement here mandates a particular third-party benchmark framework.

## 20. Repository-specific evidence and remediation

Inspection baseline: bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee. The following are source observations, not executed results.

| Path | Observation | Required follow-up before performance acceptance |
|---|---|---|
| AGENTS.md | Section 62 requires evidence-driven optimization and preservation of correctness, security, verification, reproducibility, contracts and maintainability | Trace each performance claim to evidence and correctness checks |
| benches/compiler_bench.rs | Uses Instant, black_box, fixed small/medium/large fixtures and fixed repetitions; reports elapsed averages | Validate fixtures, parameterize experiment policy, retain samples and uncertainty |
| benches/compiler_bench.rs | compile_full discards error classification via .ok(); parse result is passed to black_box without an explicit correctness oracle | Assert expected outcome before accepting a successful-work sample; separately measure rejection |
| benches/compiler_bench.rs | Imports root lexer, parser and source_map paths | Verify against current public exports and actual benchmark compilation; do not assume stale imports work |
| Cargo.toml | compiler_bench registered with harness=false; release profile opt-level=3, LTO, one codegen unit, stripping | Record effective bench profile and actual invocation; do not infer benchmark results from profile declarations |

No source, manifest, dependency or CI modification is authorized by this documentation revision. The existing fixed fixture counts are experimental parameters, not evidence of a production architectural ceiling. Criterion is mentioned in a source comment but is not an established dependency in the inspected manifest. Adding it requires ordinary dependency review and authorization.

## 21. Implementation order and integration boundaries

Follow the actual dependency graph: canonical units and identities; error and outcome vocabulary; policy and resource contracts; workload definitions and correctness oracles; measurement interfaces; instrumentation adapters; workload execution; statistical analysis; reporting; integration verification. Reuse existing owners rather than creating a parallel metric system. This is a dependency ordering guideline, not authorization to create directories or files. Pure value modules MUST NOT acquire clocks, spawn workers, perform I/O or collect telemetry merely to support benchmarking. Inject measurement at the appropriate orchestration boundary. Keep benchmark-only dependencies outside production interfaces unless separately justified.

## 22. Verification matrix

| ID | Scenario | Acceptance evidence |
|---|---|---|
| P01 | Valid workload | Oracle passes and completed work counted exactly |
| P02 | Invalid workload | Rejection classified; excluded from success metrics |
| P03 | Baseline/candidate equivalence | Same work and quality contract verified |
| P04 | Size scaling | Multiple dimensions and measured range recorded |
| P05 | Budget boundary | Admission and exhaustion structured; no hidden clamp |
| P06 | Arithmetic overflow | Checked failure; no wrapped resource estimate |
| P07 | Cold/warm cache | Separate populations and documented state |
| P08 | Cache corruption | Invalid artifact rejected, never counted as hit |
| P09 | Concurrency | Completion, contention and resource cleanup verified |
| P10 | Cancellation | Partial work labeled; reservations reconciled |
| P11 | Statistical noise | Uncertainty and inconclusive outcome handled |
| P12 | Environment change | Incompatible comparison rejected or labeled |
| P13 | Instrumentation | Overhead and measurement scope documented |
| P14 | Hardware variability | Calibration and uncertainty recorded where applicable |
| P15 | Privacy | No secrets or unauthorized external telemetry |
| P16 | Regression | Approved threshold applied without weakening correctness |
| P17 | Missing counter | Unavailable explicitly reported, not zero |
| P18 | Reproduction | Independent authorized run follows recorded protocol |

Execute applicable repository-supported checks and benchmark commands, including cargo bench --bench compiler_bench where the actual target builds and execution is authorized. Record exact commands, exit status, revision, environment and artifacts. A source inspection, compilation-only check or skipped benchmark is not a measured performance result. Any failed or blocked check remains visible.

## 23. Acceptance, rejection and maintenance

A performance change is acceptable only when correctness and security gates pass, measurement conditions and uncertainty are recorded, the approved comparison policy is satisfied, resource regressions are disclosed, and compatibility and maintenance impacts are reviewed. Reject fabricated results, selective omission of failures, hidden semantic weakening, unapproved unsafe code, arbitrary architectural ceilings, uncontrolled task creation, unauthorized telemetry and unsupported universal speed claims. If evidence is incomplete, classify the work as proposed, blocked or inconclusive rather than accepted. Preserve the baseline and evidence references under approved retention and privacy policy. Reassess on toolchain, target, algorithm, schema or workload changes. No automatic approval follows from this specification.

End of `CONTRIBUTION/implementation/performance.md`.
