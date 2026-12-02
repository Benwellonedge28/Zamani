# Quantum benchmarking

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. It does not authorize new implementation, relocation or public API changes. Contributors MUST inspect actual source, manifests, module declarations, tests and approved interfaces before selecting implementation paths.

## 2. Responsibility

Measure quantum system behavior using reproducible protocols. The owning component MUST publish its boundary and MUST NOT duplicate responsibilities assigned to other components.

## 3. Interface contract

- Inputs: Protocol, workload, execution configuration and statistical plan.
- Outputs: Metrics with uncertainty, raw observation references and provenance.
- Preconditions, ownership, units, representation versions and capability requirements MUST be explicit.
- Invalid, unsupported, cancelled and resource-limited operations MUST remain distinguishable from successful results.
- Exact Rust signatures and imports MUST be resolved from approved file-level contracts, not invented by this handbook.

## 4. Engineering requirements

Separate workload generation, execution, statistical analysis and reporting. Record calibration, seeds, sample sizes and exclusion policy. Do not compare incompatible protocols as equivalent.

First-party implementation MUST use Safe Rust unless an audited owner-approved exception applies. Canonical identities MUST be reused. Dependencies MUST follow the approved graph; adapters MUST isolate provider-specific representations.

## 5. Resources and execution

Resource-intensive operations MUST declare configurable or negotiated budgets, checked size calculations, cancellation boundaries and partial-result semantics. Arbitrary architectural ceilings are forbidden. Mathematical, protocol and representation bounds require justification. Parallel execution MUST define ordering and reproducibility guarantees; nondeterminism MUST be disclosed.

## 6. Integration and compatibility

The file-level specification MUST identify producers, consumers, exact paths, allowed imports, forbidden dependencies, failure propagation and version compatibility. Changes to shared contracts require review of all affected consumers. Unknown extensions MUST be preserved safely or explicitly rejected. Serialized artifacts MUST carry sufficient version and provenance information for their intended use.

## 7. Verification and acceptance

Validate estimators against reference datasets; test missing observations, confidence intervals and reproducibility; distinguish measured results from estimates.

Acceptance requires evidence tied to the reviewed commit, including relevant positive, negative, boundary and integration tests. Mathematical assumptions and numerical tolerances MUST be justified. A proposed test is not evidence of a passing test. Unsupported functionality MUST be reported explicitly.

## 8. Implementation sequence and review

Establish identities, errors, types, configuration and traits before dependent algorithms and adapters, subject to the actual dependency graph. Review each file contract before implementation. Record unresolved decisions and block affected implementation until resolved. Documentation-only assignments MUST NOT change executable code, manifests or workflows.

## 9. Repository evidence and authority reconciliation

Baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. Relevant excerpts of root AGENTS.md and `src/quantum/benchmarking/{mod.rs,core/mod.rs,protocols/mod.rs,volume_estimator.rs}` were inspected. Section 39 requires measured results to be distinguished from estimates and prohibits misleading comparisons. These excerpts establish documented contracts, not successful compilation or scientific validation. The root describes the estimator as the current implementation, whereas core and protocol composition files also exist. Resolve this status discrepancy through an inventory of declarations, child files, tests and actual callable interfaces before claiming coverage. Do not add modules merely because the root lists a future tree.

## 10. Ownership and integration register

All paths below are relative to `src/quantum/benchmarking/`. The root's documented architecture is the basis for this register; child existence and signatures require individual inspection. Each row establishes a contribution boundary, not authorization to create files.

| Boundary | Required responsibility and output | Forbidden ownership |
|---|---|---|
| `mod.rs` | Namespace composition and compatibility documentation | Experiment execution or statistical kernels |
| `core/errors.rs` | Structured benchmark-wide failure classification; preserve causes | Provider credential disclosure |
| `core/limits.rs` | Validated invocation guardrails | Universal machine ceilings |
| `core/dimension.rs` | Typed workload dimensions and units | Assumption that every target counts qubits |
| `core/metric.rs` | Metric identity, value, units and interpretation | Unexplained scalar results |
| `core/provenance.rs` | Evidence lineage and environment references | Hidden telemetry |
| `core/reproducibility.rs` | Versioned experiment identity and random-stream contract | Global RNG |
| `core/config.rs` | Immutable validated configuration | Hardware discovery |
| `core/workload.rs` | Workload classification and requirements | Second semantic IR |
| `core/circuit.rs` | Canonical IR references and circuit metadata | Independent gate semantics |
| `core/observation.rs` | Raw observations and validity status | Derived estimates disguised as raw data |
| `core/execution.rs` | Backend-neutral execution contract | Provider SDK |
| `core/experiment.rs` | Experiment identity and lifecycle | Hidden submission |
| `core/result.rs` | Normalized result envelope and completeness | Fabricated success |
| `core/benchmark.rs` | Lifecycle abstraction | Concrete provider implementation |
| `generators/` | Versioned workload generation using canonical IR | Protocol acceptance decisions |
| `execution/` | Requests, responses, batching, sampling, timing, cancellation | Statistical reinterpretation of observations |
| `statistics/` | Shared estimation, intervals, regression, bootstrap, hypotheses and aggregation | Protocol-specific scientific meaning |
| `metrics/` | Dimensionally correct metric derivation | Raw data mutation |
| `protocols/` | Experimental design and interpretation | Network access, provider SDKs or duplicate generators |
| `volume_estimator.rs` | Pure QV mathematical estimator | Circuit construction, IR, execution |
| `volumetric/` | Dimension sweeps, surfaces and frontiers | Unsupported extrapolation presented as measurement |
| `applications/` | Application workload definitions and success oracles | Application algorithm ownership |
| `qec/` | Physical/logical error and decoder benchmark contracts | QEC implementation |
| `hardware/` | Read-only capability, topology, calibration and timing evidence | Hardware authority |
| `analysis/` | Comparisons, baselines, regression and attribution | Rewriting raw results |
| `reporting/` | Faithful report formatting | Recomputing acceptance under hidden policy |
| `registry/` | Stable protocol discovery and compatibility | Implicit plugin execution |
| `validation/` | Independent input, statistical and physical validation | Silent correction of invalid experiments |

The canonical IR MUST NOT depend on benchmarking. Protocols consume generators and execution ports, and use shared statistics and metrics. Runtime, hardware, memory, optimization and QEC remain authoritative for their own operations. An observation adapter may translate a provider response but MUST retain original identity, units, status and provenance. Every new file contract MUST identify exact imports, callers, outputs, invariants, errors, resource admission, cancellation, serialization, tests and integration steps before implementation. Facades MUST declare only implemented files and expose only reviewed contracts.

## 11. Experiment lifecycle and evidence model

An experiment MUST be immutable after authorization. Amendments create a new version or explicitly linked experiment. Define the hypothesis, workload population, independent sampling unit, target requirements, compiler settings, metric definitions, planned sample sizes, stopping rule, exclusion criteria, confidence convention, comparison baseline and resource policy before observing outcomes. Exploratory analyses are allowed but MUST be labeled and distinguished from confirmatory claims.

Lifecycle: define → validate → negotiate → authorize → reserve → generate → verify workload → execute → normalize observations → validate completeness → estimate → verify → report. A failure at any stage MUST preserve the stage and cause. No transition may infer authorization from successful discovery. A result can be complete without passing the scientific threshold; a partial experiment can contain valid observations without establishing success. Cancellation and resource exhaustion MUST not become zero-valued metrics. A retry MUST carry an attempt identity and must not double count observations. A report MUST distinguish planned, attempted, accepted, excluded, missing and failed observations and state the denominator for each metric.

Conceptual evidence fields (not a new Rust schema): experiment identity/version, protocol identity/version, workload digest, generator identity/version, random-stream identity, target identity, calibration reference, compiler and transformation configuration, execution attempt IDs, raw observation references, observation units, analysis method/version, uncertainty, exclusion reasons, completeness, resource usage and verification status. Preserve enough evidence for independent analysis; when raw retention is restricted, state the restriction and the resulting verification limitation. A digest establishes content identity, not authenticity or scientific validity.

## 12. Quantum Volume mathematical contract

The existing `volume_estimator.rs` documents stable ID `quantum_volume`, result schema version 1, default threshold 2/3 and two-sided confidence 0.9544997361036416. Its local `QuantumVolumeError` is intended to be wrapped by core errors; do not replace it without compatibility review. The estimator is independent of IR, generators and execution. The protocol owns square circuit construction, ideal-reference calculation, heavy-set definition, execution and aggregation. For each circuit, define heavy outputs by ideal probability strictly greater than the median under the protocol's specified tie rule. Record the reference method and precision. An approximate ideal distribution requires a declared uncertainty model and cannot silently support an exact QV claim.

For independent Bernoulli observations, let n be the accepted count, k the heavy count, p=k/n, and z the normal quantile appropriate to the chosen confidence convention. The Wilson center is `(p + z²/(2n))/(1+z²/n)` and half-width is `z*sqrt(p*(1-p)/n+z²/(4n²))/(1+z²/n)`. Validate n>0, 0≤k≤n, finite inputs, finite intermediates and ordered interval endpoints. The documented decision is lower bound strictly greater than threshold; equality does not pass. Do not round the displayed bound before making the decision. A two-sided confidence C uses quantile `(1+C)/2`; a one-sided lower confidence C uses quantile C. Passing the one-sided probability into a two-sided interval routine is not equivalent. The existing comment concerning the one-sided constant requires review of actual quantile implementation and callers before integration.

Shots nested within randomly generated circuits may be correlated through circuit-level variability. A pooled binomial Wilson interval is not automatically a valid protocol-level confidence interval. The protocol MUST establish the sampling unit, aggregation weighting, independence assumptions and between-circuit uncertainty. Where necessary use a justified circuit-level estimator or clustered resampling and label the method. Do not claim standard QV conformance solely because the pure estimator passes. Width/depth metadata must correspond to the actual protocol-defined square workload, not arbitrary rectangular circuits. QV=2^m refers to the largest demonstrated passing square dimension m under the declared protocol; a single theoretical volume or untested dimension is not evidence of success. Record failed and untested dimensions separately. `usize` overflow is a representation constraint, not a language or machine-size ceiling. A portable result format must explicitly encode exponent and any representable volume without silent truncation. The documented confidence range and unit-interval epsilon are numerical policy requiring boundary analysis and justification; they are not universal scientific laws.

## 13. Protocol-specific scientific contracts

| Protocol | Required experiment and interpretation |
|---|---|
| Reference randomized benchmarking | Sample valid Clifford sequences, append verified inverse, record sequence lengths and repetitions; fit survival A*p^m+B with stated assumptions, fit uncertainty and diagnostics. Under the applicable depolarizing model dimension d, average error is (d-1)(1-p)/d; do not apply blindly to leakage or non-Markovian data. |
| Interleaved RB | Match reference and interleaved conditions, propagate uncertainty of both decay estimates and state model-dependent bounds; reject unstable denominator. |
| Simultaneous RB | Preserve parallel execution context, compare matched isolated and concurrent experiments; distinguish crosstalk indication from proven cause. |
| Purity RB | Define purity estimator and SPAM assumptions; do not equate purity decay with total gate error. |
| Leakage RB | Define computational subspace, leakage and seepage observations; do not discard leaked outcomes as ordinary missing data. |
| Cycle benchmarking | Preserve cycle composition and parallel timing; record Pauli sampling and estimator assumptions. |
| Layer fidelity | Identify layer membership, topology and simultaneous operations; do not substitute sequential execution without changing protocol identity. |
| XEB | For the applicable uniform-dimensional linear estimator use D*mean(p_ideal(x))-1, with D the outcome-space dimension. Record exact/approximate ideal probabilities and uncertainty; do not clamp negative estimates or claim universal fidelity equivalence. |
| Random circuit sampling | Define distribution, circuit ensemble, output encoding, sample count and reference validation; distinguish sampling evidence from computational advantage claims. |
| Mirror | Verify forward/inverse workload and expected output, including any randomized frames; generator owns construction. |
| SPAM | Define preparation and readout experiment, distinguish identifiable combined errors from independently characterized errors. |
| Gate/process fidelity | Specify reference channel, representation, normalization and assumptions; distinguish average gate fidelity, process fidelity and state fidelity. |
| Coherence | Record delay units, sequence, fit model and confidence; distinguish T1, Ramsey T2* and echo T2. |
| Crosstalk | Specify simultaneous operations, control conditions and confounders; report effect and uncertainty. |
| Drift | Record observation epochs and calibration changes; avoid treating nonstationary data as exchangeable. |
| Tomography | Declare measurement settings, reconstruction constraints, identifiability, uncertainty and resource growth; distinguish physical constrained estimate from raw inversion. |

Application and QEC benchmarks remain sibling namespaces. Application benchmarks MUST define a correctness oracle, problem instance distribution, success criterion and classical comparison conditions. QEC benchmarks MUST record code, distance, rounds, noise model, decoder, logical observable and failure definition; threshold estimates require multiple distances and uncertainty, not a single crossing or extrapolation. Decoder latency must distinguish compute, queue and communication time. Analog, annealing, photonic and continuous-variable experiments require their own capability-dependent observables and units; do not coerce them into gate-model bitstrings.

## 14. Statistics, numerical integrity and comparisons

The statistics layer MUST document estimator assumptions, domain, numerical method, complexity and failure behavior. Confidence intervals, credible intervals, standard errors and prediction intervals are distinct. State the confidence level, sidedness, sampling unit and method. For small samples or boundary probabilities use an appropriate interval rather than an unqualified normal approximation. Bootstrap resampling MUST preserve clustering or temporal structure where required and use an explicit random stream. Regression MUST report convergence, residual diagnostics, parameter identifiability and uncertainty; a failed fit cannot produce a successful metric. Multiple comparisons and adaptive stopping require an appropriate correction or sequential method. Outlier exclusion must follow a declared policy, retain excluded observations and report sensitivity where relevant. Missing data must not be silently imputed. Numerical policy must reject NaN, infinity, invalid denominators and overflow; stable summation and checked count aggregation are required where applicable. A tolerance must have a numerical or scientific rationale.

Compare only compatible protocol versions, workload populations, dimensions, execution conditions, precision, compiler settings, resource accounting and metric definitions. Where differences are intentional, identify them and qualify the conclusion. Record effect size and uncertainty, not merely a p-value. A regression gate MUST specify the direction, practical effect threshold, statistical criterion and baseline selection policy before evaluation. Inconclusive evidence is not a pass. Do not attribute a regression to hardware, compiler or decoder without controlled evidence. Keep baseline artifacts immutable and traceable; replacing a baseline to conceal a regression is forbidden.

## 15. Resource, cancellation and reproducibility contracts

No arbitrary universal limits on qubits, circuits, shots, dimensions, backends, bootstrap replicates or report sizes are permitted. Protocol mathematical constraints and explicit invocation limits are distinct. Before allocation or submission, estimate workload count, circuit storage, reference simulation cost, observation buffers, fit workspace, output size and external execution cost. Use checked products and powers; dense ideal state vectors grow as 2^n and density matrices as 4^n. Tomography and exhaustive sweeps may grow exponentially. Admit against caller, target and deployment budgets, reserve resources through owning contracts and release them on every exit. An absent policy ceiling is not infinite capacity. Stream or batch observations when the estimator supports it; preserve sufficient statistics and provenance. Approximate or subsampled analysis requires explicit authorization and accuracy disclosure. Do not silently reduce shots or change circuit ensembles to fit a budget.

Cancellation MUST be observable during generation, reference computation, submission, waiting, aggregation and fitting. A cancellation request does not prove a remote job stopped. Reconcile outstanding jobs and accounting; preserve partial observations without marking the experiment complete. Backpressure and bounded concurrency MUST be derived from policy and available resources. Record random algorithm/version, seed or authorized entropy source, stream derivation and stable workload ordering. Parallel scheduling must not change deterministic generated workloads or merge order without disclosure. Real quantum outcomes remain stochastic; reproducible experimental definitions do not guarantee identical measurements. Record calibration and environmental provenance separately from deterministic generation inputs. Timing metrics MUST identify clock source, resolution, units, warmup, queue time, compilation, execution and transfer boundaries. Throughput denominators and failure treatment must be explicit.

## 16. Security, persistence and public contracts

Treat workloads, provider observations, plugins and serialized results as untrusted. Validate schemas, sizes, counts, identities, units, finite numbers and references before use. Use Safe Rust and reviewed dependencies. No hidden network access, credentials, remote control or telemetry. Hardware execution and external reporting require explicit authorization through owning boundaries. Redact credentials, private circuit content and sensitive device metadata according to policy; never claim redacted evidence is fully independently reproducible if it is not. Version protocol identity, result schema, generator, estimator and report format separately. Preserve unknown optional extensions safely; reject unsupported required semantics. Serialization must use documented portable encoding, not native Rust memory layout or process-dependent hashing. A decoded result is not automatically verified. Registry discovery must be deterministic and must not execute arbitrary plugin code. Report exporters must preserve units, uncertainty, failure states and provenance; CSV/JSON/Markdown formatting must not change acceptance decisions. Public API changes require consumer review and approved migration.

## 17. Independent-file-first implementation and review order

Inspect actual declarations, nested instructions, manifests and existing tests before freezing any contract. The core facade documents conceptual layers: errors/limits/dimension/metric/provenance/reproducibility/config; workload/circuit/observation; execution/experiment/result; benchmark lifecycle. Resolve actual imports topologically rather than assuming that listing order is a build order. Preserve the independent QV estimator and test it before adding protocol adapters. Establish shared numerical and statistical contracts before protocol consumers. Implement generators and execution ports independently; then integrate protocol-specific orchestration, metrics, validation, analysis and reporting. Register only existing modules and approved exports. Verify each file before dependent work; use adapters rather than rewriting frozen interfaces without approval. For each file record its exact path, responsibility, allowed and forbidden dependencies, types and signatures from actual approved contracts, algorithm and complexity, errors, resource ownership, cancellation, determinism, security, versioning, tests and integration consumers. Block unresolved interface decisions instead of inventing signatures. Documentation-only work does not authorize code, dependency, manifest or workflow changes.

## 18. Mandatory verification scenarios

The following are required test specifications, not executed tests. Each test MUST identify fixture, oracle, tolerance where relevant, expected status and resource accounting.

| ID | Scenario | Required oracle |
|---|---|---|
| B01 | Zero samples | Structured invalid input |
| B02 | Heavy count exceeds samples | Reject before calculation |
| B03 | NaN/infinite probability | Reject |
| B04 | All heavy or no heavy | Reference Wilson endpoints within justified tolerance |
| B05 | Lower bound equals threshold | Not passed |
| B06 | Two-sided vs one-sided confidence | Independent quantile reference; distinct conventions |
| B07 | Confidence near documented bounds | Defined rejection or finite valid interval |
| B08 | Volume exponent exceeds representation | Overflow without wrap |
| B09 | Rectangular workload | No unsupported square-QV claim |
| B10 | Tied median probabilities | Declared heavy-set rule reproduced |
| B11 | Clustered shots | Appropriate circuit-level uncertainty or explicit limitation |
| B12 | Approximate ideal reference | Approximation propagated, no exact label |
| B13 | RB synthetic known decay | Recover parameter within stated statistical tolerance |
| B14 | RB nonidentifiable fit | Inconclusive or structured failure |
| B15 | Interleaved RB unstable denominator | No fabricated error estimate |
| B16 | Simultaneous layer metadata lost | Reject incompatible protocol |
| B17 | XEB uniform reference | Linear estimator zero within numerical tolerance |
| B18 | Negative XEB estimate | Preserve signed estimate |
| B19 | Leakage observations | Retain explicit leakage category |
| B20 | Mirror inverse incorrect | Workload validation fails |
| B21 | Tomography budget exceeded | Reject before large allocation/submission |
| B22 | Unsupported measurement capability | Structured unsupported, no silent substitution |
| B23 | Duplicate remote response | Count observation once |
| B24 | Missing batch | Partial status and correct denominator |
| B25 | Cancellation during generation | No new submissions, release reservations |
| B26 | Cancellation during remote job | Reconcile status, no false stopped claim |
| B27 | Count aggregation overflow | Structured failure |
| B28 | Same seed and version | Identical generated workload identity |
| B29 | Parallel merge | Deterministic order under declared policy |
| B30 | Different calibration epochs | Qualified comparison or rejection |
| B31 | Incompatible metric units | Reject comparison |
| B32 | Excluded outlier | Retained evidence and reason |
| B33 | Failed experiment | No success metric fabricated |
| B34 | Unknown required schema extension | Structured unsupported |
| B35 | Report round trip | Preserve status, uncertainty and units |
| B36 | Secret in provider diagnostic | Redacted output without loss of failure classification |
| B37 | Regression with inconclusive interval | Inconclusive, not automatic pass |
| B38 | Unauthorized external export | Denied with no external side effect |

## 19. Acceptance gates and evidence requirements

A contribution is reviewable only when ownership, actual file inventory, dependency graph and compatibility effects are recorded. Scientific acceptance requires independent mathematical reference cases, protocol conformance evidence, negative and boundary tests, reproducibility checks and explicit uncertainty. Operational acceptance requires resource admission, cancellation, partial failure, security and integration tests. Performance claims require measured conditions, workload sizes, repeated trials and uncertainty. Report exact commit, configuration, commands, test results, unexecuted checks, limitations and evidence artifacts. Apply the actual CI matrix and root AGENTS.md; never weaken tests or substitute a nonempty invariant string for enforcement. A successful estimator test is not proof of a complete protocol, a protocol test is not proof of every backend, and a benchmark pass is not proof of production readiness. No final approval may be inferred from document length.

## 20. Outstanding decisions and maintenance

Reconcile root implementation-status documentation with actual core/protocol declarations and child implementations. Inspect estimator quantile implementation, confidence bounds, integer representation, numerical tolerance and aggregation assumptions. Confirm whether shared statistics already implement Wilson intervals and whether adapters preserve existing estimator API. Resolve historical runtime and simulator references against actual module paths. Verify nested instructions, manifests, tests, provider capabilities and full protocol implementations before implementation approval. The proposed ownership register and implementation sequence are contribution guidance, not a restructuring decision. This revision inspected excerpts only; no executable tests or compilation were performed. Maintain this standard alongside approved architectural decisions, and update evidence when the repository changes.
