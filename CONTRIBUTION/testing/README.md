# Zamani Testing Standards

Path: `CONTRIBUTION/testing/README.md`

Status: Proposed normative contribution standard — subject to repository-owner approval.

Authority: root `AGENTS.md`, applicable nested instructions, approved component specifications and public contracts.

Implementation: Safe Rust; repository-declared toolchain and edition.

Objective: Program Once, Compile Once, Run Everywhere, Anywhere, Forever (POCO-REAF).

---

## 1. Purpose and scope

Testing MUST establish observable behavior against independently specified expectations. Executing a function, compiling a test, collecting coverage or producing a green dashboard does not alone establish correctness. Every meaningful implementation MUST have verification appropriate to its obligations. This standard governs test design, admission, execution, reporting and maintenance; it does not redefine language semantics or replace formal verification. A test result applies only to the subject and conditions actually exercised. A production-readiness decision MUST consider all mandatory obligations, including those not expressible as executable tests.

The terms MUST, MUST NOT and SHOULD express requirements, prohibitions and recommendations respectively. Deviations from recommendations require a recorded rationale; mandatory requirements cannot be waived by a test author. This document proposes no new executable modules, dependencies or CI modifications.

## 2. Repository baseline and authority

Inspected commit: `86953f4af2459c3a3ebc598397e77fa47938c9af`.

| Inspected path | Established fact | Required treatment |
|---|---|---|
| `AGENTS.md` §§60–64 | Meaningful assertions, appropriate test classes, no weakening or deletion to conceal defects; inspect existing layout and workflows | Binding contribution authority |
| `Cargo.toml` | Root package `zamani`, library `zamani_compiler`, edition 2021, minimum Rust 1.97; default features empty; lsp/buildsystem/full/omniversal declared | Derive actual test selection from manifest; do not infer feature completeness from names |
| `Cargo.toml` | `zamani-lsp` requires lsp; `zamani-pkg` requires buildsystem; `compiler_bench` has harness=false | Explicitly exercise applicable binaries and benchmark contracts |
| `.github/workflows/ci.yml` | stable/beta/nightly across Linux/macOS/Windows with Windows nightly excluded; debug/release builds; ordinary cargo test and doc test | Report actual matrix and omissions, not universal support |
| `.github/workflows/ci.yml` | Clippy, doc tests, coverage, audit, minimal versions and benchmarks tolerate errors | Record actual outcomes separately from job success |
| `.github/workflows/ci.yml` | Final gate checks fmt and test explicitly, despite additional dependencies | Do not infer all required checks passed from gate alone |

The target path was absent at this commit. Inspection was limited to these files; no claim is made that every existing test or nested instruction was inspected. Before implementing a test, inspect the actual component tree, nearest instructions, manifest, fixtures and callers at a pinned revision. Resolve conflicts through governance rather than silently replacing contracts. The current workflow's four test threads, coverage timeout of 120 seconds and retention of 14 days are workflow settings, not universal language or test-system limits. No workflow change is authorized by this document.

## 3. Directory register and ownership

| Document | Exclusive primary responsibility |
|---|---|
| README.md | Shared lifecycle, selection and acceptance policy |
| unit_testing.md | Local behavior and independent file contracts |
| integration_testing.md | Real interfaces and cross-component contracts |
| end_to_end_testing.md | Complete user-visible workflows |
| regression_testing.md | Reproduction and prevention of known defects |
| property_based_testing.md | Generated inputs, properties and shrinking |
| fuzz_testing.md | Adversarial input exploration and corpus lifecycle |
| security_testing.md | Threat-driven security obligations |
| resource_testing.md | Admission, accounting, exhaustion and cancellation |
| compatibility_testing.md | Version, feature, platform and format compatibility |
| concurrency_testing.md | Interleavings, synchronization and distributed races |
| mathematical_testing.md | Independent mathematical reference methods |
| test_fixtures.md | Fixture provenance, isolation and lifecycle |
| test_coverage.md | Requirement and execution coverage interpretation |

These paths are planned handbook documents, not assertions of existing repository files. Component tests remain owned by the component under test; cross-component tests belong at the appropriate crate or repository boundary. Follow AGENTS §61: colocated unit tests are permitted; component tests may use tests/mod.rs with correctness, validation, determinism, resources, cancellation and integration children where justified. Rust crate integration tests under a root tests directory are separate compilation units; a nested component tests directory requires explicit module registration. Do not introduce a duplicate harness, directory or test framework merely to match an illustrative tree. No new module declaration may reference an absent implementation.

## 4. Requirement-to-test contract

Each mandatory requirement MUST have a stable reference to its owning specification, applicable subject, expected observation, verification method and acceptance rule. A test case MUST identify the initial state, input domain, configuration, dependencies, action, oracle, expected result and cleanup. Record positive and negative obligations separately. A test may cover multiple requirements only when each assertion is traceable; multiple tests may support one requirement without implying exhaustive proof.

An oracle MUST derive from the specification, independent reference calculation, validated fixture or approved observable contract. Do not compute expected results by invoking the same implementation under test. Shared dependencies between oracle and subject MUST be disclosed. A mock establishes behavior against its modeled contract only; it cannot establish provider behavior. Tests must distinguish error category, state changes, output completeness and absence of forbidden effects, not merely assert that an error occurred.

Example logical case (not a persistent schema): requirement = canonical resource admission; precondition = available budget smaller than request; action = request allocation; expected = typed resource rejection, no backend allocation, unchanged live accounting; oracle = approved resource contract and instrumented allocation boundary. This tests an observable invariant without fixing a universal resource capacity.

## 5. Test selection and risk

Select tests by changed contracts, dependency closure, affected features, supported targets, security exposure, numerical risk and failure impact. A documentation-only change requires document validation and traceability checks, not fabricated executable test results. A change to a shared identifier, encoding, error contract or resource policy requires dependent-component tests even if the local file is small. An unchanged test suite is not evidence that a newly introduced obligation is covered.

The selection record MUST identify mandatory, optional and inapplicable checks with rationale. Missing infrastructure is a blocker or incomplete result, not inapplicability. An optional test becomes mandatory when the approved component or release contract requires its property. Unknown feature interactions require investigation; pairwise selection cannot replace explicitly required combinations. A test that depends on hardware or network must have an explicit admission policy and must not silently substitute simulation.

## 6. Independent-file implementation sequence

First inspect authority and existing contracts. Define requirement and oracle before implementation. Implement independent foundational types and their local tests without importing unfinished orchestration. Add dependent behavior tests when the dependency exists. Register modules only after their files and APIs are present. Exercise public interfaces through integration tests and then full workflows. Re-run affected earlier tests when later integration changes their assumptions. This is evidence-driven maintenance, not permission to repeatedly redesign frozen contracts.

A file is not complete because a test plan exists. A file-level report MUST distinguish written tests, compiled tests, executed tests and passed tests. A component is not complete merely because each file passes local tests: cross-file invariants, lifecycle and error propagation must also be established. No placeholder test, unconditional assertion, ignored failure or invented result may satisfy a completion gate.

## 7. Test categories and boundaries

Unit tests isolate local operations and invariants. Integration tests exercise actual public contracts, ownership transfers and adapters. End-to-end tests observe complete workflows through supported entry points. Regression tests reproduce a defect and establish the corrected behavior. Property-based tests quantify a declared property over generated samples; fuzz tests explore malformed and unexpected inputs. Security tests derive from threat models and negative authorization cases. Resource tests measure accounting and cleanup under explicit constraints. Compatibility tests establish supported combinations and migration behavior. Concurrency tests explore relevant schedules and failure races. Mathematical tests compare independent references, bounds and error semantics. Coverage measures exercised obligations or implementation paths; it is not correctness evidence by itself.

Formal proof requirements remain governed by `../verification/`. A finite exhaustive test can establish a finite-domain property only when enumeration completeness and oracle correctness are established. Randomized tests cannot establish universal validity. Statistical tests require declared sampling assumptions and decision rules. Benchmark performance is governed separately and cannot override correctness.

## 8. Execution isolation and fixtures

Tests MUST use isolated state, explicitly injected dependencies and uniquely owned temporary resources. No test may rely on execution order, a developer's home directory, ambient credentials, a mutable global registry or a preexisting remote account unless the approved test contract explicitly requires and isolates it. A test must not alter repository files, user data or production services. Temporary paths must be contained and cleaned on success, failure and cancellation; cleanup failures remain visible. Avoid following untrusted links or archive paths outside the allocated fixture root.

Fixtures MUST record provenance, semantic version, content identity, expected interpretation and redistribution rights where applicable. Synthetic fixtures must be labeled synthetic. Golden outputs require independent review; regeneration must not automatically accept regressions. Secrets and personal data must not appear in fixtures or logs. Large fixtures may be generated deterministically or streamed; their absence must not silently skip required tests. Offline test suites must not perform implicit downloads. External tests require explicit authorization, isolated credentials, quotas and cleanup.

## 9. Determinism and reproducibility

Record source revision and dirty-state identity, toolchain, dependency resolution, features, target, profile, relevant environment, fixture identity, seed, algorithm version and test selection. Randomness must be injected or reproducibly recorded; a seed alone does not guarantee identical sequences across RNG versions. Parallel execution must not change assertions or shared state. Use explicit synchronization rather than sleeps to establish ordering; deadlines are failure bounds, not proof of an event. Tests involving clocks should use an injected clock where the contract permits. Real timing tests must identify clock and uncertainty.

A flaky test is a defect or unresolved evidence problem. Preserve failing observations, isolate environmental causes and reproduce with recorded inputs. Retrying may gather evidence but must not erase the initial failure. Quarantine requires authorized scope, reason, owner, expiry or review condition and compensating evidence; mandatory obligations remain incomplete unless independently satisfied. Deterministic replay does not establish all possible schedules.

## 10. Resource and cancellation policy

No arbitrary fixed architectural maximum may be introduced through a test fixture or harness. Use explicit invocation budgets for memory, operations, time, workers, output, recursion, disk, network and external jobs as applicable. Distinguish representational bounds, mathematical constants, target capacities and operational policies. Test just below, at and above a configured boundary using checked arithmetic; avoid overflow in constructing the test itself. Test aggregate consumption, not only per-item limits. Resource exhaustion must produce the documented disposition and preserve invariants; do not deliberately exhaust a shared machine to test a local limit.

Cancellation tests MUST cover before admission, during work, during publication and after completion where applicable. A cancelled operation must not be reported as completed; a completed operation must not be retroactively erased by a late cancellation. Remote cancellation requests are not confirmation of remote termination. Ensure cleanup, reservation release and uncertainty reconciliation according to the owning contract. Harness timeouts must be recorded distinctly from subject-level timeouts. A budget-limited run cannot claim unexecuted cases passed.

## 11. Compiler and representation contracts

| Boundary | Required observations |
|---|---|
| Source/lexer | Exact source revision, token identity, spans, invalid input and complete consumption rules |
| Parser/AST | Structure, recovery versus success, source provenance and configurable nesting |
| Semantic analysis | Names, types, effects, ownership, requirements and incomplete analysis distinction |
| ZUIR | Canonical identity, structural and semantic verification coverage, unknown dialect rejection |
| Domain lowering | Preservation of declared meaning or explicit unsupported result |
| Optimization | Valid input, semantic equivalence/refinement obligation, analysis invalidation and rejected candidate isolation |
| Target lowering/backend | Capability evidence, ABI and artifact identity, explicit incompatibility |
| Execution | Correct result, effects, cancellation, resource lifecycle and provider uncertainty |

Test each boundary independently and in composition. A parser recovery result must not enter production compilation as a fully valid program without the required validation. A clean structural report is not complete SSA or semantic correctness. Verify required stage coverage independently of default or empty reports. An optimizer's descriptor is not proof of semantic preservation. Use the canonical pipeline in AGENTS rather than introducing alternate representation owners. Compare source-level observables, not accidental physical identities or textual IR equality unless the contract requires those.

## 12. Computational domain contracts

Classical computation: cover exact arithmetic, overflow policy, rounding, exceptional values, aliasing, memory ownership, control flow and reproducibility. Numerical tests must use a justified metric and tolerance, not a global epsilon. Quantum: cover state/channel validity, measurement distributions, reset, feedback, logical identity and context-sensitive equivalence; simulation is not hardware evidence. QEC: verify stabilizer membership and minimality separately; a witness weight or status label alone does not establish exact distance. Noise and benchmarking: identify calibration, model, sampling dependence, confidence convention and uncertainty; never promote statistical agreement into proof.

HDL: exercise elaboration, clock/reset behavior, widths, temporal properties and synthesis correspondence; simulation is not physical timing closure. AI/tensor: verify shapes, dtype, broadcasting, numerical error, model identity and reproducibility; quality metrics require independent evaluation data. Distributed: exercise partitions, duplicate messages, reordering, fencing, retries, uncertain effects and recovery under declared consistency assumptions. Hybrid: test cross-domain ownership, feedback, synchronization, conversion and error propagation. Runtime-free AOT: test absence of mandatory runtime services when promised. Danga: test dependency identity, resolution, locked/offline behavior, artifact integrity and transactional recovery without assuming planned interfaces already exist. Future domains MUST supply equivalent obligation mappings through approved extension contracts; this list is not a closed domain enumeration.

## 13. Security, privacy and sovereignty

Derive negative cases from the approved threat model. Verify deny-by-default behavior, authorization at effect boundaries, identity binding, isolation, malformed input handling and rejection of stale evidence. A successful authentication test is not authorization evidence. A mock permit is not provider enforcement. Test missing, expired, revoked and mismatched grants without using production secrets. External effects must be instrumented or executed in authorized isolated environments. No automatic telemetry or upload of crash dumps, traces, corpora or private source. Redact diagnostics before export while retaining stable codes and necessary evidence. Test offline behavior explicitly; a network-disabled environment should fail only where the contract requires network capability. Never weaken safety lints or introduce unsafe Rust for convenience; separately authorized exceptions follow the existing safety policy.

## 14. Feature, platform and toolchain matrix

Derive matrix from actual manifest, supported platform contract and affected dependency graph. At the inspected baseline, candidate local commands include `cargo fmt --all -- --check`, `cargo check`, `cargo test`, `cargo test --doc`, `cargo test --no-default-features`, `cargo test --features lsp`, `cargo test --features buildsystem`, and `cargo test --all-features`. These are proposed selections, not executed commands or a guarantee that all feature combinations are supported. Check the minimum declared Rust version explicitly with an installed approved toolchain; stable alone is insufficient. Verify debug/release behavior where overflow, optimization or configuration differs. Test target compilation separately from target execution; WASM cross-compilation does not establish runtime behavior. Use locked resolution when the approved lockfile policy applies; offline execution requires already available dependencies. Do not mutate lockfiles or install tools without scope authorization. If workspace membership changes, rederive package selection rather than assuming a planned crate exists.

## 15. Outcome and evidence semantics

| Disposition | Meaning |
|---|---|
| Passed | Executed required assertions met under recorded conditions |
| Failed | Assertion or required behavior violated |
| Error | Harness, infrastructure or execution failure prevents a valid decision |
| Not run | Selected or relevant case was not executed |
| Skipped | Explicitly omitted with reason; not passed |
| Cancelled | Execution stopped by cancellation |
| Resource limited | Budget prevented completion |
| Inapplicable | Approved scope analysis establishes obligation does not apply |

These are logical reporting categories, not an existing Rust enum or wire schema. Record each attempt, actual exit status, test counts, selection/filter, ignored cases, assertion outcome, relevant diagnostics and evidence identity. A zero-test successful process cannot satisfy a nonempty obligation set. Aggregate failure takes precedence over incomplete coverage; a mandatory missing or skipped check blocks acceptance even if other checks pass. Optional failures remain visible. A report must distinguish test failure from product failure when attribution is unknown. Bind evidence to exact source and configuration; changed dependencies, fixtures or toolchain require impact assessment and re-execution where affected. Follow verification_evidence.md for storage and trust rules.

## 16. Integration contracts

| Producer → consumer | Contract | Rejection behavior |
|---|---|---|
| Specification owner → test author | Stable obligation and oracle | Ambiguous requirement blocks acceptance; escalate |
| Fixture owner → harness | Versioned identity and isolated data | Reject mismatched or untrusted fixture |
| Harness → component | Explicit inputs, context and budgets | Typed admission failure; no hidden fallback |
| Component → oracle | Observable result and effects | Compare declared semantics; preserve counterexample |
| Resource authority → harness | Scoped accounting and cancellation | Stop safely; report incomplete work |
| Harness → evidence collector | Attempt-level results and coverage | Missing evidence cannot become pass |
| CI → acceptance gate | Actual mandatory check outcomes | Reject failed, skipped or absent mandatory checks |
| Reviewer → maintenance | Traceability, disposition and defect ownership | Return incomplete changes for correction |

No integration may create a competing canonical error, identity, capability or resource model. Adapters translate without losing meaning; unknown mandatory fields are rejected. Establish independent contracts before orchestration. Actual interfaces must be inspected before implementation; this table does not prescribe new Rust symbols.

## 17. CI enforcement and review

Inspect applicable workflows before preparing changes. Required checks must be selected from approved policy, not inferred solely from a green job. `continue-on-error` cannot satisfy a mandatory check without separately verified actual success. A gate must account for every required job and relevant matrix cell, including cancellation and skip states. Pipeline shell commands must preserve underlying failure status; a successful log-writing command cannot conceal a failed benchmark. Changes to CI, branch protection, lint settings or test selection require explicit authorization. Never add unconditional success, remove failing assertions or change expected output solely to obtain green CI.

Review must examine oracle independence, meaningful assertions, boundary coverage, negative effects, resource cleanup, determinism, fixture provenance and compatibility. Report exact commands and results, including unavailable toolchains or infrastructure. A reviewer must distinguish source inspection from execution. A documentation-only task may validate Markdown structure and cross-references, but cannot claim compiler tests ran. Performance claims require separately recorded conditions and must not justify weakening correctness.

## 18. Mandatory acceptance scenarios

The following are required design-review scenarios; they are not claims of implemented or executed tests.

| ID | Stimulus | Required observation |
|---|---|---|
| T01 | Empty suite with successful exit | Mandatory nonempty obligations remain incomplete |
| T02 | Assertion deliberately weakened | Review rejects change |
| T03 | Known defect test removed | Reject unless authorized replacement preserves obligation |
| T04 | Expected value computed by subject | Oracle independence review fails |
| T05 | Invalid input produces wrong error category | Test fails |
| T06 | Rejected operation performs external effect | Test fails despite expected error |
| T07 | Fixture digest differs | Admission rejects fixture |
| T08 | Fixture contains secret | Reject and contain exposure |
| T09 | Offline test attempts network | Detect forbidden effect |
| T10 | Test order reversed | Independent results unchanged |
| T11 | Random failure replayed | Seed, algorithm and input preserved |
| T12 | Retry passes after failure | Both attempts retained; no silent green |
| T13 | Budget exceeded before allocation | No allocation or accounting leak |
| T14 | Aggregate budget exceeded by small requests | Correct rejection and accounting |
| T15 | Cancellation before work | No work admitted |
| T16 | Cancellation during publication | No falsely complete artifact |
| T17 | Remote cancellation unconfirmed | Uncertain state retained |
| T18 | Harness timeout | Distinct from subject timeout |
| T19 | Parser recovered result | Not treated as complete valid parse |
| T20 | Empty ZUIR report | Required coverage not established |
| T21 | Optimization changes observable effect | Candidate rejected |
| T22 | Unsupported target capability | Explicit failure, no silent semantic change |
| T23 | Floating-point approximation exceeds bound | Numerical test fails |
| T24 | QEC witness lacks minimality evidence | Exactness claim rejected |
| T25 | Correlated samples treated as independent | Statistical evidence rejected or qualified |
| T26 | HDL simulation passes without timing evidence | No physical timing claim |
| T27 | Distributed duplicate request | Contract-defined effect count maintained |
| T28 | Expired authorization | Protected effect denied |
| T29 | Mock provider passes | No real-provider success claim |
| T30 | Feature-gated binary omitted | Applicable obligation incomplete |
| T31 | WASM builds but never executes | Compilation-only evidence recorded |
| T32 | Minimum toolchain unavailable | Compatibility check incomplete |
| T33 | Mandatory CI step tolerated failure | Acceptance blocked |
| T34 | Matrix cell cancelled | Missing coverage visible |
| T35 | Changed fixture with old evidence | Revalidate affected obligations |
| T36 | Cleanup fails | Failure reported; no concealed resource leak |
| T37 | Unknown mandatory schema field | Explicit rejection |
| T38 | Documentation-only task | No fabricated executable results |
| T39 | Benchmark faster but incorrect | Reject optimization |
| T40 | New domain extension | Explicit obligation mapping required |

## 19. Completion and maintenance gates

A test specification is ready when every applicable requirement has a defined oracle, setup, observation, acceptance rule and owner; unresolved architectural decisions are recorded. Implementation readiness additionally requires real interfaces, dependencies and fixture contracts. File completion requires relevant tests actually executed or explicit blockers; component completion requires integration and lifecycle evidence. Production readiness requires all mandatory obligations satisfied under the approved support matrix and current evidence. No percentage threshold alone can establish readiness. Maintain requirement mappings as specifications evolve; preserve regression cases and retire obsolete cases only through documented compatibility review. Track defects by stable identity and affected scope. A changed test expectation must identify the authoritative semantic change or corrected oracle, not merely the new implementation output.

## 20. Outstanding decisions and final declaration

The repository owner must approve the required feature/platform matrix, evidence retention policy, permitted external test environments, test tooling dependencies, quarantine governance and any changes to CI enforcement. Actual nested test layouts and existing test coverage require component-by-component inspection before implementation. This document introduces no mandatory third-party harness and no universal numeric threshold. The detailed companion documents will refine their respective responsibilities without duplicating this shared policy. The seven verification documents remain authoritative for proof and evidence distinctions. All tests must preserve Safe Rust, canonical ownership, semantic portability, explicit resource management and truthful reporting. No source code, workflow or repository state is modified by this documentation proposal.

End of `CONTRIBUTION/testing/README.md`.
