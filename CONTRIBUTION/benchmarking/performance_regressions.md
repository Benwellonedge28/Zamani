# Zamani Contribution Standards — Performance Regressions

## 1. Purpose and authority

This document governs detection, investigation, disposition and prevention of performance regressions throughout Zamani. It supplements AGENTS.md §§54, 60–64 and the contribution architecture; it does not authorize implementation, change public contracts or supersede approved component specifications. MUST denotes a mandatory requirement upon approval. SHOULD denotes a justified default whose departure requires recorded reasoning. Performance is subordinate to correctness, security, sovereignty, verification and POCO-REAF (Program Once, Compile Once, Run Everywhere, Anywhere, Forever). A faster incorrect result is a failure, not an improvement.

## 2. Inspected repository baseline

Snapshot: `Benwellonedge28/Zamani`, `86953f4af2459c3a3ebc598397e77fa47938c9af`. The destination was absent at inspection. AGENTS.md §62 requires evidence-driven optimization, measurement conditions and relevant worst-case complexity. §§63–64 require protected diagnostics and prohibit weakening checks. `.github/workflows/ci.yml` runs `cargo bench --no-fail-fast 2>&1 | tee bench_results.txt` conditionally on main or manual input, permits failure, uploads text, and omits bench from the final gate. The gate explicitly checks fmt and test only. Moving runner/toolchain labels and cache restoration are not immutable environment identities. No baseline comparison is explicit in that workflow. These are static observations, not executed failures. `src/quantum/benchmarking/mod.rs` assigns comparison, baseline and regression responsibilities to benchmarking; its documented future layout is not evidence of implementation. Do not introduce a second quantum IR, scheduler or hardware authority. No source or CI changes are authorized by this document.

## 3. Ownership and boundaries

Repository-wide policy belongs here; methodology, reproducibility and statistical inference belong to the neighboring documents. Domain benchmarking owns measurement interpretation; component owners own correctness and remediation. CI consumes dispositions, not raw speed claims. Danga owns build orchestration and cache identities, not semantic equivalence. ZHAL owns hardware capability evidence; ZUR owns managed execution and resource lifecycle. An adapter may normalize observations without changing their meaning. A proposed shared comparison service MUST reuse existing canonical identities, errors and context contracts; no competing registry or global mutable policy.

## 4. Regression obligation contract

Each obligation MUST identify a stable metric contract and version, workload identity, target and execution mode, measurement boundary, units, direction of harm, baseline eligibility, correctness oracle, comparison method, uncertainty model, practical degradation margin, resource policy and gate criticality. Record whether cold start, warm state, queue time, compilation, transfer, setup, cleanup and failed attempts are included. The owner MUST approve the margin before observing candidate results. Missing policy is an unresolved obligation, not implicit permission. Metric definitions are extensible; unknown mandatory definitions cannot be silently ignored. No universal percentage, iteration count or timeout is mandated. A zero margin requires a justified measurement model. Hard contractual deadlines are separate from statistical comparisons.

## 5. Independent implementation sequence

First inspect canonical interfaces and approved specifications. Define metric identity and observation validation independently; then baseline eligibility and comparison contracts; then pure statistical comparison using approved mathematics; then policy evaluation; then persistence and adapters; finally orchestration, CI and reporting. Each file MUST specify dependencies, invariants, error behavior, resource accounting, cancellation, tests and integration. Do not add empty future modules or dependencies merely to satisfy a directory diagram. Safe Rust is mandatory subject to the existing owner-approved exception process. No arbitrary fixed architectural ceilings. Composition files wire completed contracts without hiding behavior.

## 6. Baseline lifecycle

A baseline is an immutable evidence bundle, not merely a previous successful commit. It MUST bind source and dependency closure, artifact digest, compiler and feature configuration, workload and oracle, environment and calibration, raw observations, analysis method, policy revision and approval. Select the baseline using a predeclared rule before candidate measurements. Historical best, last approved release and paired reference builds serve different purposes and MUST be labeled. Never silently replace an approved baseline with a slower candidate. A new baseline requires review, rationale, comparison to the previous baseline where feasible and preservation of lineage. Retire stale or incompatible baselines explicitly; retain historical evidence according to approved retention and privacy policy. Missing baseline yields not evaluated, not pass. A baseline with failed correctness cannot be admitted even if historically approved.

## 7. Comparable experiments

Apply methodology.md and reproducibility.md. Match workload semantics, input distribution, feature set, target, execution mode, optimization and instrumentation unless the declared experiment intentionally varies one of them. Record differences and causal limits. Prefer randomized interleaved or paired baseline/candidate runs on controlled resources when appropriate. Account for thermal state, frequency scaling, background contention, cache state, allocator, operating system, network and hardware calibration. Do not compare simulated hardware with physical hardware as equivalent measurements. Cross-platform comparison is permitted only for a defined portable metric and justified normalization. Rebuild both revisions with the same toolchain when isolating source changes; preserve separate historical toolchain comparisons when evaluating upgrades. Never discard inconvenient environments after observing results.

## 8. Statistical decision procedure

Use statistical_analysis.md for assumptions, dependence, intervals, multiple comparisons and stopping. Define harm D = candidate minus baseline for lower-is-better metrics, and baseline minus candidate for higher-is-better metrics, in compatible units. For an approved nonnegative margin M and an appropriate interval [L,U] for D, a proposed noninferiority rule admits no material regression when U <= M; confirms material regression when L > M; otherwise remains inconclusive. This rule is conditional on valid evidence and approved interval construction; it is not a universal test. Example: M=5 ms, interval [6,9] ms confirms regression; [-2,4] ms supports noninferiority; [2,8] ms is inconclusive. These are synthetic examples, not measurements. Relative harm requires a meaningful nonzero denominator; near-zero baselines require an absolute or otherwise justified metric. Failure to reject a null hypothesis is not proof of equivalence. Improvement claims require their own direction, margin and uncertainty. Preserve paired structure, cluster dependence and multiplicity. Do not repeatedly sample until a favorable result appears.

## 9. Correctness and admission

Before comparison, verify workload completion and independently justified output correctness under the applicable exact, approximate or statistical contract. Compare equivalent quality: equal numerical accuracy, security settings, verification coverage and requested effects. Do not admit faster results produced by skipped work, reduced precision, weaker error correction, omitted cleanup or changed semantics. Record partial, cancelled, timed-out and failed observations separately; do not treat them as zero latency or omit them from reliability metrics. A timeout may be censored data under a declared method, not an observed completion time. Validate measurement units, finite values and count arithmetic. Preserve raw evidence even when the comparison is rejected.

## 10. Resource and scaling regressions

Measure peak and live memory, allocation count, retained resources, work, latency, throughput, energy where available, communication and storage separately. Distinguish process RSS from allocator-accounted bytes and device memory. Record workload dimensions, concurrency, topology and actual capacity. Use scaling curves and relevant worst-case complexity rather than one small input. A candidate that improves median latency while worsening peak memory or tail latency MUST expose the tradeoff. Physical capacity and configured budgets are not language limits. Budget exhaustion and cancellation are typed outcomes; no fabricated success. Use bounded streaming aggregation where valid, checked arithmetic and explicit resource accounting for the analysis itself. A resource-limited comparison cannot satisfy a required gate unless the approved policy explicitly accepts the scoped evidence.

## 11. Domain obligations

| Domain | Required comparison boundary |
|---|---|
| Frontend | Same source/token semantics, diagnostics and recovery; separate lexing, parsing and semantic work. |
| ZUIR | Same verified meaning and required stages; record pass pipeline, graph size and invalidation. |
| Classical | Same numeric contract, precision, data layout and algorithmic workload; report tail and scaling. |
| Quantum | Same logical circuit/protocol, shots, calibration and fidelity requirements; distinguish physical and simulated observations. |
| QEC | Same code, noise model, decoder success criterion and logical error target; report resource overhead. |
| HDL | Same functional and timing constraints; distinguish synthesis estimates from measured hardware. |
| AI | Same model, data, quality criterion, precision and batch regime; distinguish training and inference. |
| Hybrid | Preserve cross-domain semantics; include transfer and synchronization when in scope. |
| Distributed | Record topology, consistency, failure model, replication and network; do not hide failed nodes. |
| ZUR/ZHAL | Separate queue, dispatch, execution and cleanup; confirm provider effects and resource lifecycle. |
| Danga/tooling | Separate cold and warm builds, cache hits, dependency resolution and editor latency; verify artifact identity. |

Future domains MUST register their own metric semantics and oracle rather than force conversion into an unrelated domain metric.

## 12. Quantum reference boundary

Quantum benchmarking owns baseline interpretation, not physical calibration, routing or simulation. Quantum volume theoretical size is not achieved performance. Compare heavy-output observations only with compatible protocol and confidence semantics; preserve circuit-level dependence and actual shot counts. A faster decoder with degraded logical error probability is not automatically an improvement. Record logical and physical qubit counts, topology, routing overhead, schedule and calibration revision where applicable. Hardware drift can invalidate causal attribution; a paired or contemporaneous reference may be necessary. No claim of universal hardware superiority follows from one protocol. Preserve the pure estimator's independence from execution adapters.

## 13. Investigation and remediation

On suspected regression, preserve evidence and freeze baseline identity. Validate measurement and correctness first; reproduce using approved resources; isolate environmental changes; narrow affected workloads and revisions; inspect profiles, allocation traces and algorithmic complexity; identify a causal hypothesis and test it independently. Bisect only with a reliable classifier that can return inconclusive; never force noisy observations into binary labels. Record affected contracts and proposed remediation. Correct the owning component, not the benchmark to hide the effect. Add a regression test or campaign with a justified oracle and scope. Re-run correctness, security and relevant performance obligations. A temporary exception MUST identify risk, owner, scope, expiry/review trigger and compensating controls; it does not change the historical result or authorize a merge by itself.

## 14. CI and gate semantics

A required comparison MUST run for the exact candidate artifact or revision and policy. Distinguish passed, regressed, inconclusive, invalid, unavailable, cancelled, resource-limited and not evaluated; these are conceptual dispositions, not a new Rust enum. Required missing or inconclusive evidence blocks admission unless an explicitly authorized exception applies. Optional campaigns remain labeled optional. Capture actual process exit status through pipelines and verify report completeness; a successful `tee` or artifact upload is not benchmark success. Do not use continue-on-error to claim a mandatory check passed. CI MUST validate evidence identity and all required obligations, not only job color. Select impacted campaigns using dependency closure; unknown impact requires conservative expansion. No workflow modification is authorized here. Branch protection and mandatory campaign policy require owner approval.

## 15. Evidence, security and sovereignty

Preserve a logical evidence record containing obligation identity, baseline and candidate digests, workload and oracle revision, environment, raw observation references, exclusions with reasons, method and parameters, effect estimate and uncertainty, resource usage, disposition, limitations and review. This is a logical contract, not a wire schema. Authenticate provenance where required; a digest alone does not prove truth. Validate untrusted reports, reject stale or mismatched evidence, protect secrets and private workloads, and authorize external transfer explicitly. Offline comparison MUST remain possible when required materials are available. No mandatory telemetry or cloud service. Cancellation must preserve incomplete evidence without publishing a completed result. Retention and deletion follow approved policy; redaction must not silently change statistical meaning.

## 16. Integration contracts

| Consumer / authority | Contract and failure behavior |
|---|---|
| Methodology | Supplies measurement boundaries and experimental design; incompatible conditions reject comparison. |
| Reproducibility | Supplies immutable material and environment identities; missing closure marks evidence incomplete. |
| Statistical analysis | Supplies validated effect and uncertainty; invalid assumptions prevent admission. |
| Testing / verification | Supplies correctness evidence bound to candidate; failed or stale oracle blocks performance claims. |
| Domain benchmarking | Supplies metric semantics and observations; unknown mandatory metric is unsupported. |
| ZUR / ZHAL | Supplies lifecycle and capability observations; uncertain remote completion remains uncertain. |
| Danga / build system | Supplies artifact and cache provenance; mismatched artifacts invalidate evidence. |
| CI / governance | Consumes scoped dispositions and approved policy; absent required evidence cannot pass. |

Dependencies point toward canonical authorities. Adapters translate errors without losing causes. No consumer may fabricate evidence or silently broaden authorization.

## 17. Review and maintenance

Review metric relevance, oracle independence, comparability, uncertainty, exclusions, resource accounting, privacy and baseline lineage. Invalidate evidence when workload, artifact, policy, measurement boundary, toolchain or required environment changes materially. Preserve old evidence as historical rather than rewriting it. Periodically review baseline relevance under an approved cadence, not an arbitrary fixed interval. Changes to margins or methods require separate rationale and approval; do not retroactively apply them to conceal failures. Maintain links to regression incidents and remediation evidence. A documentation review does not certify executable implementation.

## 18. Mandatory acceptance scenarios

The following are required design-level scenarios; executable evidence is required before implementation completion. Fixture numbers are illustrative, not universal policy.

| ID | Scenario | Required outcome |
|---|---|---|
| PR-01 | Missing baseline | No pass; report not evaluated |
| PR-02 | Wrong candidate digest | Reject evidence |
| PR-03 | Changed workload semantics | Reject comparison |
| PR-04 | Different units | Convert only with validated compatible units |
| PR-05 | Changed measurement boundary | Reject or declare distinct experiment |
| PR-06 | Failed oracle | Block performance admission |
| PR-07 | Skipped verification | Reject faster result |
| PR-08 | Lower precision | Require approved equivalent quality |
| PR-09 | Synthetic versus physical data | Label separately |
| PR-10 | Unrecorded calibration | Mark hardware comparison incomplete |
| PR-11 | Moving toolchain | Record actual version and reassess comparability |
| PR-12 | Cold versus warm cache | Separate regimes |
| PR-13 | Paired observations | Preserve pairing in analysis |
| PR-14 | Correlated shots | Use justified dependence model |
| PR-15 | Zero baseline | Do not divide by zero |
| PR-16 | Margin 5 ms, interval [6,9] | Confirm regression under declared rule |
| PR-17 | Margin 5 ms, interval [-2,4] | Support noninferiority under declared rule |
| PR-18 | Margin 5 ms, interval [2,8] | Inconclusive |
| PR-19 | Upper bound equals margin | Apply declared inclusive noninferiority boundary |
| PR-20 | NaN observation | Reject invalid observation |
| PR-21 | Timeout | Record censoring or failure, not completion |
| PR-22 | Cancelled run | Preserve partial evidence |
| PR-23 | Budget exhaustion | Report resource-limited |
| PR-24 | Faster median, worse tail | Report both obligations |
| PR-25 | Higher peak memory | Expose resource tradeoff |
| PR-26 | Scaling deterioration | Report affected dimensions and complexity |
| PR-27 | Missing energy meter | Unavailable, not zero |
| PR-28 | Remote uncertain completion | Do not claim success |
| PR-29 | Unapproved baseline replacement | Reject promotion |
| PR-30 | Changed policy after results | Require separate review and preserve original decision |
| PR-31 | Outlier exclusion | Require predeclared rule and retain raw data |
| PR-32 | Repeated favorable stopping | Reject unsupported inference |
| PR-33 | Multiple metrics | Apply declared multiplicity policy |
| PR-34 | Benchmark command fails but log uploads | Do not pass gate |
| PR-35 | Required campaign skipped | Block admission |
| PR-36 | Optional campaign skipped | Label not evaluated |
| PR-37 | Expired exception | Reassess required gate |
| PR-38 | Private workload in report | Prevent unauthorized disclosure |
| PR-39 | Offline missing material | Report unavailable without hidden network access |
| PR-40 | Unknown extension metric | Reject unsupported mandatory obligation |

## 19. Completion gates

A file is complete only when its approved contract, independent implementation, integration, tests and evidence satisfy AGENTS.md. A regression campaign is complete only when all required obligations have valid current dispositions and unresolved cases are visible. A component is not production-ready merely because one benchmark improves. Reviewers MUST verify correctness, resource and security gates independently. No fabricated observations, blanket retries, suppressed failures, hardcoded architectural limits or unauthorized source changes. Documentation completion is distinct from implementation completion.

## 20. Outstanding decisions and final declaration

Owner approval remains necessary for shared report schema, baseline storage and retention, risk-specific margins, required campaign matrix, statistical method registry, runner isolation and exception authority. This specification does not select a benchmark dependency or modify CI. The inspected source excerpts do not establish repository-wide implementation completeness. No benchmarks were executed. The permanent requirement is evidence-driven performance preservation without sacrificing semantics, safety, sovereignty or portability.

Path: `CONTRIBUTION/benchmarking/performance_regressions.md`.
