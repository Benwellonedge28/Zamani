# Zamani Contribution Standards — Statistical Analysis

## 1. Purpose and authority

This document establishes normative statistical admission requirements for benchmarks. It supplements benchmarking/README.md, methodology.md, reproducibility.md, testing/mathematical_testing.md and verification/mathematical_correctness.md. Root and applicable nested AGENTS.md, approved architecture and public contracts retain precedence. MUST denotes a mandatory obligation; SHOULD requires documented justification for deviation. This document specifies behavior, not newly approved Rust interfaces. POCO-REAF requires portable meaning, not identical physical measurements. Performance MUST NOT compromise correctness, security, memory safety, verification, reproducibility, public contracts or maintainability.

## 2. Inspected repository baseline

Snapshot `86953f4af2459c3a3ebc598397e77fa47938c9af`, repository `Benwellonedge28/Zamani`: root AGENTS.md §62 requires evidence-driven optimization and measurement conditions. The target document was absent. The inspected first 19,000 characters of `src/quantum/benchmarking/volume_estimator.rs` establish a pure mathematical QV boundary; no generation, hardware, routing, scheduling or global state is owned there. `ConfidenceIntervalMethod::Wilson` has identifier `wilson`; `QuantumVolumeConfig` owns dimensions, threshold, confidence and method. Default confidence is 0.9544997361036416; the named one-sided constant is 0.9772498680518208. The declared method remains two-sided. The validator permits 0.5 although its diagnostic says greater than 0.5. Record this discrepancy for separate authorized correction, not silent contract changes. Theoretical volume is checked 2^min(width,depth) in usize; representational overflow is not a platform-independent qubit limit. The inspection is static, not benchmark execution or independent certification.

## 3. Ownership and boundaries

Domain benchmarking owns protocol design, observations and statistical interpretation; canonical numerical owners supply arithmetic and numerical contracts. Hardware owns calibration; runtime owns execution lifecycle; compiler owns transformation legality. Analysis consumes immutable inputs and does not execute workloads or reserve devices. Reporting renders admitted evidence without recomputing a different result. Shared statistical machinery requires an approved owner and dependency direction; do not introduce duplicate confidence, metric or identity models. Domain-specific estimators retain their contracts until explicit migration. No mandatory cloud, unsafe Rust, hidden global initialization or external statistical dependency is authorized.

## 4. Statistical analysis contract

Every analysis MUST identify the estimand, units, population, observational unit, sampling frame, inclusion criteria, workload distribution, intervention, comparator, design, model, assumptions, method/version, configuration, missingness policy, stopping rule, uncertainty and intended decision. Distinguish empirical distribution, fitted model and theoretical distribution. A report binds raw observation identity, transformation lineage, analysis revision, effective resource budget and disposition. Report both attempted and admitted observations; distinguish number of independent experimental units from number of measurements. Unknown population or undocumented selection blocks population-level inference. These are logical fields, not a new wire schema. No field may imply evidence not actually collected.

## 5. Independent implementation sequence

Complete approved foundational observation, metric, unit and error contracts first. Then implement pure validation and descriptive statistics, independently testable distribution and quantile operations, estimation and uncertainty, comparison and decision logic, protocol adapters, serialization, reporting and CI integration in dependency order. Each file MUST document input/output types, invariants, error semantics, complexity, resource accounting, deterministic behavior, tests and later integration points. Avoid dependencies on unwritten files. Test mathematical kernels with independent references before integrating protocol adapters. A composition file exposes completed capabilities only; no fabricated results, placeholder success or blanket suppression of failures.

## 6. Observation validation and lineage

Preserve measurements with original unit, clock or instrument identity, run and trial identity, grouping keys, validity and censoring state. Normalize units only through checked conversions; preserve original values and conversion revision. Reject incompatible dimensions and invalid denominators. NaN and infinity require explicit metric semantics, not automatic deletion or substitution. Deduplicate only by established observation identity: equal values from different trials are legitimate. Record corrections as derived records with parent identities. A timeout is not a measured completion latency; a rejected task is not successful throughput. Track missingness mechanisms and sensitivity to exclusion. Validate all grouping and pairing keys before analysis; reordered input must not change pairing. Preserve failure counts even if successful-only latency is separately estimated. Never reconstruct raw observations from aggregates and label them observed.

## 7. Descriptive statistics and numerical accuracy

Define sample mean as sum(x)/n for n>0; sample variance with divisor n-1 requires n>1. Population variance is a different estimand. Use stable algorithms such as centered or mergeable variance; avoid catastrophic cancellation from subtracting large nearly equal sums of squares. Specify accumulator precision, checked count arithmetic, merge order and rounding. Exact integer counting must not silently overflow or lose precision on float conversion. Weighted means require nonnegative finite weights and positive total weight unless an explicitly different mathematical model applies. Quantiles MUST identify interpolation/rank convention, approximation error and admitted sample count. Tail estimates require enough independent data for the intended precision; do not report precise p99 from sparse observations without qualification. Geometric means require positive inputs; harmonic means require their appropriate rate/weight model. Do not average per-run percentiles as though they were pooled percentiles. Empty samples return an explicit unavailable/error disposition, never zero by default.

## 8. Experimental design and dependence

Select independent experimental units before collection. Repeated operations within one process, shots within a circuit, requests within a burst and workers on one host may share latent conditions. Use paired differences for genuine matched comparisons; randomize or counterbalance execution order, block by relevant environment and preserve group structure. Do not count technical replication as independent biological/physical/experimental replication. Explain autocorrelation, shared seeds, host contention, drift, batch effects and workload heterogeneity. Model dependence using an appropriate cluster, block, hierarchical or time-series method; state assumptions. If too few independent clusters exist, report descriptive evidence or inconclusive inference rather than pretending the shot count is the effective sample size. Larger sample sizes do not cure selection bias. Stratified aggregates must state weights and their target population. Check for reversals between pooled and stratum-level effects.

## 9. Estimation and intervals

Define confidence level and sidedness in the method contract. A frequentist confidence procedure targets repeated-sampling coverage under its assumptions, not posterior probability that the already fixed parameter lies within a realized interval. Prediction, tolerance and credible intervals require distinct labels and models. For independent identically distributed Bernoulli trials with k successes among n>0 trials, p=k/n and z=Phi^-1(1-alpha/2), Wilson center is (p+z²/(2n))/(1+z²/n); half-width is z sqrt(p(1-p)/n+z²/(4n²))/(1+z²/n). The one-sided lower bound uses Phi^-1(1-alpha) instead. Nominal coverage is not exact finite-sample coverage. Exact binomial procedures may be appropriate where required. Numerical validation MUST check finite ordered endpoints, model support and independent reference values. For a mean interval using Student t, document independence and distribution/approximation assumptions, degrees of freedom and variance estimate. Bootstrap intervals require an appropriate resampling unit, method, effective seed, replicate budget and assessment of Monte Carlo error; individual resampling is inappropriate for dependent clusters. No universal confidence level, epsilon or sample count is imposed.

Informative reference: NIST Engineering Statistics Handbook, §7.2.4.1, https://www.itl.nist.gov/div898/handbook/prc/section2/prc241.htm (Wilson and one-sided bounds). External guidance does not supersede repository contracts.

## 10. Hypothesis testing and effect sizes

Predeclare null and alternative, direction, test statistic, error policy and decision thresholds. Report effect estimate with interval and units, not p-value alone. A p-value is a tail probability under the null model, not the probability the null is true. Failure to reject is not equivalence. Equivalence requires approved margins and evidence supporting both bounds; noninferiority requires a justified directional margin. For lower-is-better latency define candidate-minus-baseline difference; negative favors candidate. For positive comparable latency define speedup as baseline/candidate; ratio of means and mean of ratios are different estimands. Reject zero denominators rather than reporting fabricated infinity. For throughput use the converse direction explicitly. Define practical effect and uncertainty separately. Example decision policy, subject to approval: for lower-is-better difference with interval [L,U] and positive margin delta, improvement requires U < -delta; regression requires L > delta; equivalence requires the entire interval inside [-delta,delta]; otherwise inconclusive. Equality at decision boundaries follows the declared policy. This example is not a default release threshold.

## 11. Multiple comparisons and stopping

Identify the family of confirmatory claims before inspection of results. Control the relevant family-wise error or false discovery rate with a justified method; do not confuse the two. Holm adjustment is an example for family-wise control: sort m p-values ascending, compare each to alpha/(m-i+1) in order and stop rejecting at the first failure. Preserve identities and adjusted values. Exploratory results must remain labeled exploratory and be independently confirmed before admission. Repeatedly checking fixed-sample intervals and stopping when favorable invalidates nominal error guarantees; use a planned fixed design or justified sequential inference with recorded boundaries. Define minimum meaningful effect, power target and variance assumptions when planning sample size; budget exhaustion is inconclusive unless the approved stopping rule has been met. Never rerun until pass or choose the most favorable seed.

## 12. Outliers, missingness and censoring

Define exclusion rules before observing candidate outcomes; retain original records and reasons. Investigate anomalies without assuming that slow requests are measurement errors. Report sensitivity with and without justified exclusions. Robust estimates (median, trimmed mean, robust regression) describe different estimands and require their own configuration. Preserve right-censored durations from timeouts; survival methods require a justified censoring model. Failed and cancelled workloads remain visible in completion and reliability metrics. Distinguish instrumentation dropout from workload failure. Imputation, if scientifically justified, MUST identify its model and uncertainty; imputed values are not observations. Do not hide treatment-dependent missingness by complete-case analysis alone. Baseline and candidate use symmetric eligibility unless an approved scientific reason requires otherwise.

## 13. Quantum volume reference contract

The inspected estimator uses a strict lower-bound comparison and a two-sided Wilson method; a configured confidence of 0.9772498680518208 does not switch to a one-sided interval. For a one-sided 2-sigma lower bound, z is approximately 2; the default two-sided 0.9544997361036416 also yields z approximately 2 for its lower endpoint. Passing the named one-sided constant to the two-sided method instead yields a larger z. Protocol adapters MUST record actual method and nominal confidence, not the name of a constant. Do not silently alter the estimator. Independently test n=100,k=0 and k=100 with z=2: bounds are respectively [0,4/104] and [100/104,1]. For n=100,k=50 the interval is approximately [0.4019419,0.5980581]. These are theoretical fixture values, not benchmark measurements. A lower endpoint exactly at threshold fails the strict rule. A pooled shot interval cannot by itself establish a protocol-level result across randomly generated circuits; circuit selection, independent units, correlations, heavy-set construction, execution and protocol-specific acceptance belong to the protocol. Theoretical dimension alone is not achieved QV. Keep actual hardware, ideal reference simulation and noisy simulation distinguishable. Confidence configuration bounds and machine-width overflow remain local implementation constraints, not universal science or architecture limits.

## 14. Domain-specific obligations

| Area | Required statistical boundary |
|---|---|
| Frontend/compiler | Separate cold/warm builds, input corpus strata and completed artifacts; correctness gate precedes speed comparison. |
| ZUIR/optimization | Pair equivalent inputs; report verified transformations and invalid outputs separately from pass duration. |
| Classical | Separate vector sizes, precision, cache regime and thread count; numerical error is a co-metric. |
| Quantum/QEC | Distinguish circuits, shots, calibration windows, logical failure rates and decoder latency; rare-event upper bounds require an explicit model. |
| HDL | Record simulation versus synthesis versus physical measurements, clock constraints and workload activity. |
| AI | Separate training/inference, model/data versions, quality, seeds, batch size, token length and leakage controls. |
| Hybrid | Preserve correlated component timings and critical paths; do not sum overlapping latency distributions. |
| Distributed | Group by topology, node and failure domain; distinguish retries, successful work and duplicate effects. |
| ZUR | Separate queue, startup, execution and cleanup; uncertain remote outcomes cannot become successful samples. |
| ZHAL | Record actual device, calibration and measurement uncertainty; provider claims are not observations. |
| Danga/tooling/future domains | Separate cache hits, misses and dependency states; extensions declare estimands and grouping semantics without closing the domain set. |

## 15. Resources, security and evidence

Analysis MUST account for decoded data, grouping indexes, sorting, model fitting, resampling, concurrent workers, storage and output. Use streaming summaries where mathematically sufficient; exact quantiles may require retained samples or external sorting under explicit storage authorization. Approximate algorithms disclose error and merge semantics. Reject overflow before allocation; respect cancellation and deadlines at safe boundaries. Partial analysis must not masquerade as completed inference. Deterministic replay records reduction order, algorithm versions, seeds and effective configuration; numerical reproducibility is scoped to stated conditions. Protect raw data, workload identities and hardware metadata under classification and retention policy. No implicit uploads, credentials in reports or unauthorized materialization. Access to results does not authorize release of raw observations. Evidence MUST bind source observations, rejected records, analysis plan, method implementation, assumption checks, uncertainty, decision and reviewer to the same immutable revision. Distinguish missing, invalid, resource-limited, cancelled, descriptive-only, inconclusive and admitted inferential outcomes; these are conceptual dispositions, not a new enum. CI MUST not turn unavailable mandatory evidence into success. Report all mandatory metrics and failed experiments, not selected wins.

## 16. Integration contracts

| Boundary | Inputs and outputs | Failure and verification |
|---|---|---|
| Observation owner → validation | Immutable observations, units, identities and lifecycle → admitted records plus exclusions | Reject malformed or inconsistent identities; reconcile counts. |
| Protocol → analysis | Approved estimand, design, groups and stopping rule → method selection | Unsupported assumptions or missing design yield inconclusive/unsupported status. |
| Numerical owner → estimator | Canonical numeric values and precision policy → estimates and error bounds | Checked arithmetic, independent reference fixtures, no duplicate types. |
| Execution/hardware → provenance | Actual execution and calibration identities → bound environmental strata | Missing or stale evidence limits claims; no fabricated hardware result. |
| Resource authority → analysis | Effective budgets, cancellation context → accounted work and disposition | Exhaustion preserves evidence and cannot admit incomplete inference. |
| Analysis → comparison | Estimates, intervals, direction and compatible baseline → effect and decision | Reject incompatible estimands and unjustified pooling. |
| Analysis → reporting | Immutable evidence and disposition → faithful report | No recalculated favorable result; redact only according to policy. |
| Evidence → CI/review | Revision-bound required claims and dispositions → explicit gate decision | Missing, invalid or stale mandatory evidence blocks admission. |

## 17. Review, maintenance and invalidation

Reviewers MUST independently check design, units, experimental units, model assumptions, numerical references, stopping, multiplicity, exclusions and practical decision criteria. Changes to observation definitions, workload generation, calibration, numeric method, confidence policy, implementation or dependency closure invalidate affected claims unless revalidated. Preserve historical reports with original method versions; reanalysis creates a new record. Never overwrite raw data or silently update expected results. Reconcile conflicts with canonical source contracts before implementation. A statistical reviewer and domain owner must be identified by approved governance, not invented here.

## 18. Mandatory acceptance scenarios

These are test specifications, not executed results. Each case requires the relevant fixture, independent oracle and recorded actual disposition.

| ID | Input or condition | Required result |
|---|---|---|
| SA01 | Empty sample | Explicit unavailable estimate, no zero mean. |
| SA02 | One sample, sample variance requested | Undefined variance reported. |
| SA03 | Values 1,2,3 | Mean 2 and sample variance 1. |
| SA04 | Large common offset, small spread | Stable variance agrees with independent centered reference. |
| SA05 | Count addition exceeds representation | Typed overflow, no wrap. |
| SA06 | Mixed seconds and milliseconds | Checked normalization before comparison. |
| SA07 | Mixed seconds and bytes | Reject dimensional mismatch. |
| SA08 | NaN in finite-only metric | Reject or classify invalid with count retained. |
| SA09 | Equal values, distinct observation IDs | Both retained. |
| SA10 | Duplicate observation ID | Reconcile or reject; no double count. |
| SA11 | Zero total weights | Undefined weighted mean. |
| SA12 | Quantile method changes | Method identity changes and affected evidence invalidates. |
| SA13 | Matched trials reordered | Same pairing and scoped result. |
| SA14 | Missing pair member | Apply declared policy, never fabricate match. |
| SA15 | Many shots in one circuit | No inference of independent circuits from shot count. |
| SA16 | Cluster-dependent bootstrap | Resample appropriate clusters, not individual records. |
| SA17 | Seeded resampling repeated | Replay agrees under declared numeric conditions. |
| SA18 | Wilson n=100,k=0,z=2 | Lower 0, upper 4/104 within justified numerical tolerance. |
| SA19 | Wilson n=100,k=100,z=2 | Lower 100/104, upper 1 within justified numerical tolerance. |
| SA20 | Wilson n=100,k=50,z=2 | Endpoints agree with independent analytic reference. |
| SA21 | k>n | Reject invalid counts. |
| SA22 | n=0 in proportion | Reject undefined estimand. |
| SA23 | Two-sided vs one-sided confidence configuration | Distinct quantiles and correctly labeled method. |
| SA24 | QV lower bound equals threshold | Strict acceptance is false. |
| SA25 | QV theoretical dimension without execution | No achieved QV claim. |
| SA26 | Confidence 0.5 at inspected validator | Characterize accepted boundary and flag diagnostic discrepancy. |
| SA27 | Non-significant difference, wide interval | No equivalence claim. |
| SA28 | Statistically significant but negligible effect | No automatic meaningful improvement. |
| SA29 | Positive baseline, zero candidate duration | Ratio undefined unless metric explicitly defines otherwise. |
| SA30 | Holm family with first ordered test failing | No later rejection by Holm step-down. |
| SA31 | Unplanned repeated looks | Confirmatory admission denied absent valid correction. |
| SA32 | Candidate timeout | Censored/failure record, not completion latency. |
| SA33 | Slow valid measurement | Retained unless approved exclusion applies. |
| SA34 | Resource exhaustion during resampling | Explicit incomplete disposition and accounted work. |
| SA35 | Cancelled analysis | No complete statistical admission. |
| SA36 | Synthetic quantum result | Never relabeled physical measurement. |
| SA37 | Changed calibration between groups | Stratify or deny unsupported comparison. |
| SA38 | Missing mandatory evidence in CI | Gate fails or explicitly remains incomplete. |
| SA39 | Sensitive raw data in report request | Apply access/redaction policy, do not export implicitly. |
| SA40 | Historical report reanalyzed under new method | New evidence identity; original preserved. |

## 19. Completion gates

A file is complete only when its approved mathematical contract, error behavior, resource accounting, complexity, reproducibility, independent oracles and integration details are implemented and verified. A campaign is admissible only when its planned observation universe is reconciled, design and assumptions are justified, required estimates and uncertainty are available, correctness gates pass, and evidence is current and reviewed. A partial statistical result may be scientifically useful but cannot substitute for a mandatory gate. No universal iteration ceiling, significance level, tolerance or minimum sample count is authorized. No claim of production readiness follows from this documentation alone.

## 20. Outstanding decisions and final declaration

Architectural approval remains necessary for shared statistics ownership and paths, method registry/schema, precision backend and dependencies, approved interval and sequential methods, multiplicity and margin policies, storage/retention, and CI enforcement. The existing QV confidence-bound diagnostic discrepancy and sidedness wording require separate review. Do not change source code in this documentation task. This specification remains subject to final governance approval. Every future domain MUST support defensible statistical claims without requiring existing domains to change their canonical semantics. Preserve Safe Rust, explicit dependencies, independent files first, offline operation, sovereignty and POCO-REAF.
