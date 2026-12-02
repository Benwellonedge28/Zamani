# Zamani CI/CD Testing Standards

## 1. Document identity

| Property | Value |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/ci_cd/testing.md |
| Authority | AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | Test execution, orchestration, evidence and CI enforcement across current and future components |

## 2. Purpose and ownership

CI MUST establish whether the exact candidate satisfies applicable behavioral verification obligations. Test execution is not test design: CONTRIBUTION/testing/README.md and its thirteen companion specifications own test construction, fixtures, coverage and test-class requirements. Component contracts own expected semantics and independent oracles. CI owns selection, execution, environment identity, outcome aggregation and evidence admission. Compilation, linting, feature_matrix.md, security_checks.md, docker.md and release_pipeline.md own their respective boundaries. Failure resolution owns remediation coordination. MUST, SHOULD and MAY inherit AGENTS.md meanings. No new implementation module, global test registry, dependency or workflow modification is authorized by this document. Safe Rust and POCO-REAF apply to test harnesses as well as production code.

## 3. Repository reconciliation

AGENTS.md sections 60–62 require meaningful assertions, appropriate test classes, preservation of defect-revealing tests and evidence-driven performance. Sections 64–66 prohibit weakening verification and require reporting unexecuted commands. Cargo.toml declares package zamani, library zamani_compiler, Rust 2021 and minimum version 1.97; default features are empty; lsp and buildsystem gate separate binaries; full and omniversal declarations do not establish implemented functionality. compiler_bench uses harness=false. No explicit workspace table was observed. The root tests directory lookup returned directory_missing; component-level and inline tests may exist and MUST be discovered rather than assumed absent.

CI configures stable, beta and nightly on Linux, macOS and Windows, excluding Windows nightly. It runs cargo test --verbose -- --test-threads=4 and cargo test --doc; the latter tolerates failure. Coverage uses cargo-tarpaulin on Ubuntu with --timeout 120 and tolerates failure. Benchmarks are conditional and pipe output through tee; their actual exit status must be preserved. Security fuzz-check only discovers directories, not fuzz execution. The CI aggregate gate checks fmt and test explicitly despite additional dependencies. The previously inspected Docker workflow runs release-profile tests. These are configuration observations, not execution evidence. Thread counts and coverage timeout are runner settings, not architectural limits. No workflow is modified here.

## 4. Discovery and test plan

Before executing, identify candidate commit, dirty state, approved task, applicable nested AGENTS, component specifications, manifests, lockfiles, toolchain, workflow revision, test locations and existing harnesses. Discover package membership through actual manifests and Cargo metadata; do not infer a workspace from crates/. Inventory unit, integration, doc, custom harness, external and hardware tests; distinguish compiled, discovered, selected and executed tests. Cargo test -- --list may execute harness code and requires the same trust boundary as execution. Record ignored tests, filters, feature predicates, target requirements, fixtures, expected failures and unsupported configurations. Derive obligations from changed behavior, affected consumers, security boundaries and mandatory baseline checks. Select the union of mandatory checks and impact-based checks; never use impact analysis to silently remove required verification. Each obligation needs an identifier, owner, expected result, applicable environment and evidence destination. Missing test design or ambiguous expectations block the affected claim rather than inviting invented assertions.

## 5. Execution commands and configuration

Use the repository-supported commands and exact approved matrix. Illustrative commands for the observed root package, subject to actual toolchain availability and scope:

```sh
cargo test --locked
cargo test --locked --doc
cargo test --locked --release
cargo test --locked --features lsp
cargo test --locked --features buildsystem
```

These are proposed reproducible invocations, not claims of execution or replacements for existing workflow requirements. Preserve required CI flags and run applicable configured checks; use --workspace only where actual workspace membership exists. Use --all-targets and explicit target selection where appropriate; documentation tests require separate attention because target selection can omit them. Do not assume --all-features is valid or exhaustive: derive compatible combinations from feature_matrix.md. Custom harness arguments must be supported by that harness; do not pass libtest flags indiscriminately. Record exact command, cwd, tool versions, target, profile, feature set, lockfile digest, environment allowlist and exit status. --locked prevents lockfile updates, not network access; --frozen combines locked and offline resolution but is not a sandbox. Missing tools or dependencies are BLOCKED, not PASS. Test compilation alone is not execution. Do not silently install tools, fetch fixtures or mutate lockfiles outside authorization.

## 6. Environment isolation and trust

Execute candidate code, build scripts, procedural macros, doctests and fixtures as potentially untrusted inputs. Use approved isolated runners with least privilege, scoped filesystem access, restricted network and no publication credentials. Separate trusted release jobs from untrusted pull-request execution. Never expose secrets in environment dumps, panic traces, fixture files or uploaded reports. Use per-run temporary directories and explicit cleanup; avoid dependence on shared working directories, wall-clock time, locale, ambient configuration or execution order unless that dependency is itself under test. Record effective OS, architecture, compiler, SDK, runner image, simulator or hardware identity and relevant capability snapshots. Cache keys must bind relevant inputs and trust domain; cached binaries and test reports cannot substitute for candidate execution without approved provenance and equivalence. Offline campaigns use verified local dependencies and fixtures; unavailable inputs produce explicit blocked outcomes. Preserve original evidence before cleanup, subject to privacy and retention policy.

## 7. Matrix and domain-specific execution

feature_matrix.md owns selection policy; this document requires each selected cell to identify package, features, target, host, toolchain, profile, harness and execution mode. Distinguish native execution, emulation, simulation, cross-build-only and physical hardware. A WASM library build is not a WASM behavioral test. Classical tests exercise semantics and numerical contracts; quantum tests distinguish exact simulation, statistical estimates and hardware observations, record shots and calibration where relevant, and use independently specified tolerances; HDL tests distinguish simulation, synthesis and physical timing claims; hybrid tests exercise domain transitions and feedback; distributed tests exercise partitions, retries, ordering and recovery; AI/tensor tests record model/data provenance, numerical precision and stochastic criteria; embedded and accelerator tests identify actual capabilities, memory and execution constraints. Future domains supply equivalent owner-defined evidence without modifying the common outcome contract. No fixed qubit, core, tensor, node or device ceiling may be inferred from a test fixture or runner. Unsupported combinations must be explicitly classified with owner evidence, not silently skipped. Hardware unavailability blocks hardware claims; simulation may satisfy only separately defined simulation obligations.

## 8. Determinism, concurrency and resource policy

Record random seeds, generator versions, fixture digests and replay inputs; preserve minimized failing cases. Where exact replay is impossible, record stochastic protocol, confidence method, environmental uncertainty and acceptance criteria before execution. Do not rerun until a random pass appears. Separate deterministic correctness from statistical acceptance. Test concurrency under approved schedules and stress profiles, including cancellation, contention and shutdown; a single passing schedule is not proof of race freedom. Runner budgets, parallelism, memory, timeouts and campaign sizes are configurable execution policy, selected from available resources and test obligations. Resource exhaustion tests must deliberately exercise declared boundaries and verify typed errors, cleanup and invariant preservation. A runner timeout is not evidence that a product resource-limit test passed. Record budget exhaustion separately from assertion failure. Scale by partitioning independent tests and streaming evidence; preserve obligation coverage and stable identities across shards. Never impose arbitrary product capacity limits to make CI affordable.

## 9. Test selection, sharding and retries

Construct an expected inventory before running, using actual harness discovery and owner-approved exclusions. Compare discovered and executed counts and identities against the plan; zero tests selected is not a successful verification of a nonempty obligation. Preserve test filters, ignored-test reasons and selection predicates. Shards must cover the intended set without unexplained omissions; duplicates may be intentional stress repetitions but must not inflate coverage. Aggregate by stable test identity and configuration, not by display name alone. Preserve every attempt, including failures, cancellations and infrastructure errors. Retry only under an approved policy distinguishing infrastructure faults from behavioral failures. A subsequent pass does not erase a previous failure; flaky tests require an owner, reproduction evidence and resolution or explicitly authorized disposition. Quarantine cannot silently remove mandatory coverage; alternative evidence must satisfy the same obligation and receive approval. Fail-fast cancellation of other cells leaves those cells unexecuted; rerun them where required. Superseded candidate runs cannot authorize a newer commit.

## 10. Coverage, fuzzing and performance campaigns

CONTRIBUTION/testing/test_coverage.md owns coverage interpretation. Record instrumentation tool/version, denominator, excluded regions, features, target and report validity. A missing or corrupt report is not zero coverage and not a pass. Do not invent universal percentage thresholds; use approved obligation-based criteria. Fuzz execution requires actual target invocation, corpus identity, seed or replay inputs, sanitizer/tool configuration where applicable, campaign budget and crash disposition; directory discovery is not fuzz evidence. Preserve failing inputs safely, with access controls for sensitive data. Benchmark execution must record workload, hardware, profile, warmup and measurement method; benchmark output piped through a logger must retain the producer exit status (for example approved Bash pipefail or explicit status capture). Do not weaken correctness for performance. Treat optional campaigns as advisory only when explicitly classified; required campaigns cannot be relabeled optional to obtain a green gate. Statistical thresholds and resource budgets must originate in the owning contract, not be tuned after observing results.

## 11. Outcomes and gate enforcement

Use the CI/CD README outcome vocabulary and map native runner conclusions without losing detail. PASS requires execution, valid evidence and satisfied assertions for the exact cell. FAIL denotes a violated obligation; BLOCKED denotes missing prerequisites or unusable evidence; CANCELLED denotes interrupted execution; SKIPPED/NOT_RUN denotes absence of execution; NOT_APPLICABLE requires justified scope exclusion. Preserve raw exit status and step outcome separately from job conclusion, including continue-on-error. Expected negative tests pass only when the specified rejection and invariants are observed; a crash is not a valid substitute. Required checks must fail closed when evidence is missing, stale, incomplete, failed or cancelled. Aggregate the entire required matrix, including doc tests and other applicable obligations, not merely job names or a green dashboard. Advisory failures remain visible and cannot certify readiness. Do not add unconditional success, swallow pipeline errors, disable tests, lower assertions or change branch protections. Where current workflow behavior conflicts, record and request authorized remediation rather than claiming the gate already enforces this standard.

## 12. Evidence and integration contract

For each run retain candidate commit and tree identity, workflow revision, run/attempt identity, owner, obligation identifiers, matrix cell, exact invocation, effective toolchain, dependency and fixture digests, start/end or duration, selection inventory, actual results, raw exit status, normalized outcome, failure diagnostics, report digests and limitations. Record resource budgets, seeds, replay references, target capability and hardware/simulator distinction where applicable. Evidence must bind to the candidate and be machine-readable where supported by existing tooling; this document does not mandate a new schema implementation. Validate report completeness and provenance before aggregation. Retain redacted logs and artifacts according to authorized policy; do not publish sensitive inputs. Pass compilation identity to testing, test outcomes to quality and release gates, security findings to security owners, and unresolved failures to failure_resolution.md. Changes to expected behavior require the owning contract and authorization; tests must not redefine language semantics. Record unresolved licensing or dependency issues separately; a test pass cannot waive them.

## 13. Measurable acceptance criteria

| ID | Acceptance condition |
|---|---|
| T01 | Candidate commit and workflow revision recorded. |
| T02 | Applicable AGENTS and component contracts identified. |
| T03 | Actual package and harness inventory recorded. |
| T04 | Every mandatory obligation mapped to a test or approved evidence method. |
| T05 | Impact-based selection does not remove mandatory checks. |
| T06 | Exact commands and working directories recorded. |
| T07 | Effective toolchain, profile, target and features recorded. |
| T08 | Dependency resolution identity preserved. |
| T09 | Untrusted execution isolated from publication credentials. |
| T10 | Offline missing inputs classified as blocked. |
| T11 | Discovered, selected and executed inventories reconciled. |
| T12 | Zero-test selections cannot satisfy nonempty obligations. |
| T13 | Documentation tests explicitly accounted for. |
| T14 | Feature-gated binaries explicitly accounted for. |
| T15 | Cross-build distinguished from target execution. |
| T16 | Simulator evidence distinguished from physical evidence. |
| T17 | Seeds and replay inputs retained where applicable. |
| T18 | Statistical acceptance defined before execution. |
| T19 | Runner budgets do not become product limits. |
| T20 | Shard completeness verified. |
| T21 | All retry attempts and flaky failures retained. |
| T22 | Coverage report validity checked independently of upload. |
| T23 | Fuzz discovery not represented as execution. |
| T24 | Benchmark producer exit status preserved. |
| T25 | Raw step outcomes distinguished from tolerated job conclusions. |
| T26 | Required missing or failed evidence blocks gate success. |
| T27 | Reports bound to candidate and redacted appropriately. |
| T28 | Unexecuted checks and unresolved limitations disclosed without readiness claims. |

## 14. Verification scenarios

These are proposed acceptance scenarios for the procedure and future automation, not executed tests.

| ID | Stimulus | Expected evidence/outcome |
|---|---|---|
| V01 | Candidate changes after successful run | Prior evidence rejected for new candidate. |
| V02 | Root tests directory absent, inline tests present | Actual discovery used; absence not treated as no tests. |
| V03 | Filter matches zero tests for mandatory obligation | Gate blocked or failed; no pass. |
| V04 | Default tests pass but LSP tests fail | LSP cell failure retained; affected claim blocked. |
| V05 | Doctest fails with continue-on-error | Raw failure visible; required gate rejects it. |
| V06 | WASM cross-build succeeds without execution | Build evidence only. |
| V07 | Quantum simulator passes, hardware unavailable | Hardware claim blocked; simulator result preserved. |
| V08 | Statistical result outside approved interval | Failure retained; no post-hoc tolerance adjustment. |
| V09 | Random failure followed by pass | Both attempts retained and flakiness investigated. |
| V10 | Missing offline dependency | Blocked without unauthorized network fetch. |
| V11 | Untrusted test attempts credential access | Isolation prevents access; security incident recorded. |
| V12 | Runner timeout | Budget/infrastructure outcome recorded, not assertion pass. |
| V13 | Product resource exhaustion test rejects input correctly | Expected typed rejection and cleanup verified. |
| V14 | Shard missing from aggregate | Required coverage incomplete; gate blocked. |
| V15 | Duplicate shard report | Deduplicate by identity; no inflated coverage. |
| V16 | Coverage upload succeeds but report invalid | Coverage evidence rejected. |
| V17 | Fuzz directory exists without campaign | Discovery only; required fuzz execution not satisfied. |
| V18 | Benchmark fails while tee succeeds | Producer failure preserved. |
| V19 | Required test cancelled by newer run | Cancelled status; no reuse for newer commit. |
| V20 | Unsupported feature combination | Explicit owner-backed exclusion or rejection; no silent skip. |
| V21 | Negative test crashes instead of returning required error | Test fails despite rejection of input. |
| V22 | All selected mandatory tests pass with valid bound evidence | Testing gate eligible; other quality and release gates still required. |

## 15. Limitations, authorization and completion

Static inspection covered AGENTS.md, Cargo.toml, CI and security workflow testing excerpts and root tests directory lookup at the stated revision, plus existing cumulative testing and CI/CD contracts. Earlier Docker workflow observations were reused from the same baseline. Nested test inventories, all source files, actual runner configurations, branch protections, workflow history and test reports were not exhaustively inspected. No Cargo tests, fuzz campaigns, coverage collection, benchmarks, hardware tests or executable verification were performed. Proposed evidence fields, classifications and gate remediation require approval and reconciliation with actual automation. No source, workflow, manifest, lockfile or existing contribution document is changed. This specification is a draft for review, not a certification of implementation or production readiness. Future contributors must reconcile against the then-current repository and report any unresolved discrepancy before execution.
