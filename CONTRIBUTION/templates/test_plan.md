# Zamani — Test Plan Template

## 1. Identity and authority

Path: `CONTRIBUTION/templates/test_plan.md`  
Status: Proposed normative template; owner approval required.  
Repository baseline inspected: `86953f4af2459c3a3ebc598397e77fa47938c9af`.

This template records a bounded verification plan, not a test implementation, execution authorization, or certification. Root `AGENTS.md` §§60–66, applicable nested instructions, approved semantic and file contracts, `CONTRIBUTION/testing/README.md` and its companion specifications, `CONTRIBUTION/ci_cd/testing.md`, quality gates and agent evidence requirements govern its use. The template does not create a competing test registry or runtime schema. MUST and SHOULD inherit constitutional meanings. Complete the following fields for each plan; blank fields are not evidence. Mark non-applicability with a reason and reviewer; identify unresolved mandatory obligations as blockers.

| Field | Required entry |
|---|---|
| Plan identity and revision | Stable identifier and exact record revision |
| Subject | Repository, component, paths, candidate commit/tree or archive digest |
| Baseline | Exact reference revision and relevant existing behavior |
| Authority | Applicable instruction revisions, approved design and authorization reference |
| Owners | Semantic owner, test author, executor, reviewer, acceptance authority |
| Scope | Features, targets, domains, interfaces, operating conditions |
| Status | Proposed, approved or actual execution state, with evidence; use governing lifecycle |
| Exclusions | Justified exclusions and outstanding obligations |

## 2. Objectives and requirement inventory

Derive expectations from approved contracts, not from the candidate's output. Identify positive guarantees, prohibited behavior, failure semantics, observable side effects, compatibility and resource obligations. Distinguish implementation defects from specification conflicts; resolve the latter through governance before claiming correctness. A finite campaign does not prove unrestricted correctness. Record formal proof obligations separately and link their evidence.

| Requirement ID / source revision | Observable obligation | Preconditions and operating envelope | Oracle | Test IDs / other verification | Required gate |
|---|---|---|---|---|---|
| Complete for each obligation | Expected behavior and forbidden outcomes | Applicable conditions | Independent expected result | Traceable cases | Governing gate |

Review both directions of traceability: every required obligation has a verification method and every test has a purpose. Identify requirements that cannot be exercised in the available environment; do not silently remove them. Define baseline defects separately from candidate regressions without granting automatic acceptance to either.

## 3. Inspection and dependency order

Record actual paths, manifests, module registration, existing fixtures, nested instructions and workflow definitions before selecting commands or introducing test files. Listing a directory does not establish inspection of its contents. Distinguish present, planned, missing, inaccessible and unverified dependencies. Respect independent-file-first development; design dependent tests before implementation where necessary, but do not claim execution against unavailable dependencies. Specify prerequisite order, conditional edges and integration milestones; resolve cycles with approved joint contracts. Avoid duplicate canonical identities and competing test-only production abstractions.

| Path or dependency | Revision / identity | Inspection scope | Availability | Required before | Evidence / blocker |
|---|---|---|---|---|---|
| Record actual path | Exact identity | Full or partial | Observed state | Dependent case | Reference |

## 4. Test class selection

Select all applicable classes below. A case may satisfy multiple classes if its assertions and conditions establish each obligation. Record exclusions explicitly. Unit tests do not substitute for integration, and simulation does not establish physical execution behavior.

| Class | Minimum planning obligation |
|---|---|
| Unit | Isolated public or internal contract, valid and invalid inputs, observable result |
| Integration | Actual producer/consumer interface, ownership, ordering, error and resource propagation |
| End-to-end | Complete supported workflow with externally observable outcomes and cleanup |
| Regression | Reproduce the original defect, assert corrected behavior and preserve the case |
| Property-based | Domain-aware generator, invariant, shrinking, seed and replay information |
| Boundary | Representation edges, empty inputs, configured budget boundaries and overflow |
| Negative | Invalid inputs, denied operations and absence of forbidden side effects |
| Security | Threat-linked controls, trust boundaries, least privilege and failure isolation |
| Compatibility | Explicit version/feature/target combinations and supported migration semantics |
| Concurrency | Interleavings, ordering, contention, races, deadlock and progress assumptions |
| Serialization round-trip | Schema versions, semantic equality, malformed input and extension preservation |
| Resource exhaustion | Accounting, admission, backpressure, structured exhaustion and cleanup |
| Cancellation | Before admission, during work, at commit boundary and after completion as applicable |
| Mathematical reference | Independent oracle, assumptions, exactness or justified numerical uncertainty |
| Fuzz | Harness boundary, corpus, sanitizer/tool applicability, budget and reproducible failures |
| Hardware / cross-domain | Capability discovery, actual target identity, semantic preservation and safe execution |

## 5. Environment and execution matrix

Record exact candidate, toolchain, lockfile, dependency graph, build profile, target triple, OS, hardware/provider/simulator identity, firmware/calibration when relevant, feature set, configuration and resource policy. Record environmental assumptions, network policy, locale, time source and random seed where they influence behavior. Secrets must not appear in the plan or logs. Use the actual manifest and workflow matrix; do not assume a workspace or feature support from a directory name. Distinguish native execution, cross-compilation, emulation, simulation and physical hardware.

| Matrix ID | Target / execution kind | Toolchain / features / profile | Capabilities and configuration | Required cases | Evidence / availability |
|---|---|---|---|---|---|
| Stable local ID | Exact environment | Resolved settings | Verified assumptions | Case references | Actual state |

Do not reduce a required matrix to a convenient default build. Unsupported combinations must be explicitly rejected according to the owning contract. Missing equipment or credentials is a blocker or unexecuted check, not a pass. External execution and network access require appropriate authorization; offline-first tests must not silently fetch inputs.

## 6. Reusable individual test case record

Repeat this record for each case or parameterized family. For a family, define the generator and each relevant equivalence partition; retain the actual executed inputs or reproducible derivation. Case identifiers are local record references, not an architectural capacity limit.

| Field | Required entry |
|---|---|
| Case ID and requirement links | Stable references |
| Test location and owner | Exact planned or existing path and responsible owner |
| Class and matrix | Applicable classes and environment IDs |
| Setup and prerequisites | State, fixtures, capabilities, dependency versions |
| Input | Typed values, domain constraints, seed or corpus reference |
| Procedure | Ordered actions, synchronization and observation points |
| Expected result | Independently derived value, invariant or error |
| Forbidden effects | Mutations, leaks, unauthorized actions or resource retention |
| Comparison rule | Exact equality or justified tolerance/statistical decision rule |
| Resource policy | Admission, work budget, timeout semantics, cleanup |
| Cancellation / recovery | Applicable interruption points and expected terminal state |
| Evidence | Command, raw observations, result and artifact references |
| Acceptance | Explicit predicate and governing requirement |

A test that merely invokes a function, asserts success without checking the contract, or compares output to itself is insufficient. Verify the relevant error category and state after failure, not merely that an error occurred. Test cleanup must preserve evidence and avoid unauthorized deletion of shared state.

## 7. Fixtures, generators and reproducibility

Record fixture provenance, schema, license, integrity digest, expected meaning and permitted use. Prefer synthetic or appropriately sanitized data. Preserve required historical fixtures and unknown extensions; do not regenerate expected outputs from the candidate without independent review. For generated cases record generator version, seed, distribution, constraints, shrink strategy and minimized counterexample. For fuzz campaigns record corpus identity, harness, tool version, actual executed work and stop reason. A seed alone may not reproduce nondeterministic scheduling; capture relevant event order or explicitly disclose the limitation.

| Fixture ID | Source / digest | Schema / license | Expected semantics | Generation / replay | Confidentiality and retention policy |
|---|---|---|---|---|---|
| Stable reference | Provenance | Applicable versions | Independent expectation | Reproduction instructions | Authorized handling |

Use isolated temporary state and injectable clocks, randomness or providers where the approved contract permits. Do not introduce test-only bypasses that alter production security guarantees. Record any nondeterminism that cannot be controlled and the method used to evaluate it.

## 8. Mathematical and cross-domain verification

Identify domain, codomain, units, precision, assumptions, invariant and independent reference method. Exact discrete results require exact comparison unless the contract says otherwise. Approximate results require justified absolute/relative error, conditioning, precision, confidence and treatment of NaN, infinity and signed zero where applicable. Choose statistical thresholds before observing candidate results; document sample selection, uncertainty, multiple comparisons and stopping rules where relevant. Do not confuse empirical evidence with a proof.

| Domain / operation | Semantic contract | Independent oracle | Error / uncertainty rule | Counterexamples | Evidence |
|---|---|---|---|---|---|
| Applicable operation | Versioned authority | Analytic, reference or formal method | Justified rule | Boundary and invalid cases | Actual results |

Classical tests cover arithmetic, memory and ordering semantics. Quantum tests use canonical quantum IR, valid state/channel constraints, measurement distributions and appropriate reference circuits; simulator results are not physical-device evidence and unknown quantum states cannot be copied for comparison. HDL tests distinguish simulation, synthesis, timing and physical validation; avoid unsafe physical actions. AI/tensor tests record shapes, numerical precision, model/data provenance and stochastic uncertainty. Distributed tests cover partitions, duplicates, reordering, lost acknowledgements and recovery according to the actual consistency model. Hybrid tests verify translations, classical feedback, resource ownership and cross-domain error propagation. Extend the matrix for future domains through their approved semantic contracts, not a closed list of targets.

## 9. Resource, concurrency and cancellation plan

Derive budgets from configuration, actual capabilities, representation, algorithmic requirements and security policy. Fixture-specific sizes are not product ceilings. Record memory, CPU, storage, network, queue, recursion, hardware and elapsed-work constraints where relevant. An absent explicit limit does not mean unlimited physical resources. Test admission below, at and beyond applicable boundaries, arithmetic overflow, partial allocation failure, cleanup, backpressure and accounting reconciliation. Distinguish budget exhaustion from invalid input and cancellation.

| Resource / concurrency obligation | Configured or negotiated policy | Stress or interleaving | Expected state and error | Measurement / oracle |
|---|---|---|---|---|
| Actual resource | Source and units | Reproducible scenario | Invariant and cleanup | Evidence method |

Specify synchronization and ownership, deterministic ordering when required, progress assumptions and observable commit points. Avoid sleep-only race assertions. Test cancellation before work, during work and around irreversible effects; a lost response does not prove that an effect did not occur. Reconcile state before retry. Partial results must be explicitly identified and satisfy their own contract. Test harness limits and timeouts are operational controls, not universal Zamani limits.

## 10. Security, privacy and compatibility

Map threat and control identifiers from the security review to negative tests, malformed inputs, capability denial, isolation, secret handling, integrity checks and resource abuse. Safe Rust applies to first-party test code; the root crate's forbid policy cannot be bypassed by a test. Dependency unsafe exposure and external interoperability require applicable review. Use authorized isolated environments; no real credentials, unauthorized telemetry, undisclosed network activity or uncontrolled destructive tests. Record redaction and evidence access policy.

Test versioned schemas, encoding, field semantics, numeric representation, endianness, unknown fields, extension preservation, invalid data and migration meaning. Verify API compatibility against the approved support matrix; do not infer compatibility from package version alone. Historical artifacts must be validated against current security assumptions before execution. Record unsupported capabilities and verify explicit rejection. Link security and compatibility evidence rather than inventing a new approval mechanism.

## 11. Execution procedure and commands

Before execution verify authorization, exact candidate, dependency availability, environment and expected effects. Record the actual command, working directory, environment identity, arguments, exit status, raw output reference and test counts when available. Inspect applicable workflows and manifests. AGENTS.md §65 provides the following baseline where applicable; it is not a claim that these commands were run:

```sh
cargo fmt --all -- --check
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test --all
cargo build --release
cargo doc
cargo test --doc
```

Select feature-specific, target-specific, locked/offline, formal verification and security commands according to the approved matrix. `--locked` does not enforce offline operation; offline flags are not a sandbox. Do not execute untrusted build scripts or tests outside an authorized environment. Record test discovery separately from execution; compilation and discovery are not passes. Capture all attempts, including failed or cancelled runs. Never weaken assertions, remove defect-revealing tests, suppress legitimate failures or rerun until a green result hides instability.

| Run ID | Case / matrix IDs | Exact command and candidate | Start/end or work accounting | Exit / raw evidence | Outcome |
|---|---|---|---|---|---|
| Actual run | Scope | Reproducible invocation | Observed values | Reference | Governing outcome |

## 12. Evidence, coverage and failure handling

Use canonical outcomes: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. A required missing, failed, cancelled or inconclusive obligation blocks acceptance; skipped is not passed. Non-applicability requires justified scope and review. Record advisory failures separately without hiding them. A permitted alternative method must satisfy the same obligation; exceptions cannot override superior requirements. Coverage is evidence of exercised structure, not correctness; identify untested branches, errors, features and targets and justify the coverage strategy rather than inventing a universal percentage.

| Finding ID | Requirement / case | Observed versus expected | Reproduction / evidence | Severity and owner | Resolution / retest |
|---|---|---|---|---|---|
| Stable reference | Traceability | Actual discrepancy | Exact conditions | Governing classification | Authorized action |

Preserve original failure evidence, distinguish environmental failure from product defect, and route remediation through the authorized workflow. Retest the original failure and affected dependencies; revalidate evidence after changes to candidate, oracle, fixture, configuration, toolchain or applicable contract. Do not treat a passing retry as root-cause resolution. Record residual risks, unresolved defects and unexecuted checks explicitly.

## 13. Acceptance criteria

The following are template review predicates, not claims that any test has passed. Each must have an evidence reference or justified non-applicability.

- TP-AC-01: Exact candidate and baseline identified.
- TP-AC-02: Applicable instructions and authorization identified.
- TP-AC-03: Scope and exclusions justified.
- TP-AC-04: Every mandatory requirement mapped to verification.
- TP-AC-05: Every case mapped to a requirement.
- TP-AC-06: Independent expected results specified.
- TP-AC-07: Actual dependency and test layout inspected.
- TP-AC-08: Dependency order and unavailable prerequisites recorded.
- TP-AC-09: All applicable test classes selected.
- TP-AC-10: Feature and target matrix justified.
- TP-AC-11: Execution kinds distinguished.
- TP-AC-12: Fixture provenance and integrity recorded.
- TP-AC-13: Generator and replay information specified.
- TP-AC-14: Mathematical assumptions and comparison rules justified.
- TP-AC-15: Statistical decision rules defined before execution.
- TP-AC-16: Cross-domain semantics preserved.
- TP-AC-17: Resource budgets sourced and exhaustion behavior specified.
- TP-AC-18: Concurrency and ordering obligations specified.
- TP-AC-19: Cancellation and irreversible effects addressed.
- TP-AC-20: Security and privacy controls mapped to tests.
- TP-AC-21: Compatibility and migration obligations mapped.
- TP-AC-22: Actual commands and environment recorded.
- TP-AC-23: Raw outcomes and all attempts preserved.
- TP-AC-24: Coverage limitations explicitly identified.
- TP-AC-25: Failures and regression obligations tracked.
- TP-AC-26: Required missing evidence blocks acceptance.
- TP-AC-27: Evidence invalidation and retest triggers defined.
- TP-AC-28: Completion report distinguishes plan, execution and verified acceptance.

## 14. Verification scenarios

These scenarios validate the completed plan and its evidence handling. They are proposed review cases, not executed tests.

| ID | Condition | Expected disposition |
|---|---|---|
| TP-VS-01 | Missing requirement mapping | Reject incomplete plan |
| TP-VS-02 | Case without independent oracle | Require contract-derived expectation |
| TP-VS-03 | Unavailable dependency | Mark blocked or not executed |
| TP-VS-04 | Default build only | Do not accept untested feature combinations |
| TP-VS-05 | Cross-build without execution | Report compilation evidence only |
| TP-VS-06 | Simulator-only quantum test | Do not claim hardware verification |
| TP-VS-07 | Invalid input accepted | Record failure and regression obligation |
| TP-VS-08 | Budget boundary exceeded | Verify structured failure and cleanup |
| TP-VS-09 | Overflow during accounting | Reject silent wraparound |
| TP-VS-10 | Cancellation before admission | Verify no unauthorized effects |
| TP-VS-11 | Cancellation after commit | Reconcile committed state |
| TP-VS-12 | Lost acknowledgement | Reconcile before retry |
| TP-VS-13 | Concurrent interleaving violation | Preserve schedule evidence |
| TP-VS-14 | Unknown schema extension | Verify approved preservation or rejection |
| TP-VS-15 | Historical insecure artifact | Reject blind execution |
| TP-VS-16 | Seeded property failure | Preserve seed and minimized counterexample |
| TP-VS-17 | Fuzz harness discovered but not run | Record not executed |
| TP-VS-18 | Flaky retry passes | Retain failed attempt and investigate |
| TP-VS-19 | Required CI step skipped | Block acceptance |
| TP-VS-20 | Secret appears in evidence | Restrict exposure and follow incident process |
| TP-VS-21 | Candidate changes after testing | Invalidate affected evidence |
| TP-VS-22 | All applicable obligations verified | Submit evidence for authorized acceptance, not automatic production certification |

## 15. Completion, approval and limitations

Complete the following record before handoff. Preserve the mandatory AGENTS.md §81 reporting fields where applicable; link the implementation report rather than duplicate conflicting status.

| Field | Entry |
|---|---|
| Assignment, repository, base commit | Exact scope and baseline |
| Components and files inspected | Paths, extent and evidence |
| Applicable instructions | Revision and authority |
| Files created, modified, deleted | Exact inventory |
| Design contracts satisfied | Requirement references |
| Verification performed and results | Run and evidence references |
| Unexecuted checks | Reason, affected obligation, next action |
| Known limitations and outstanding work | Owner and blocker |
| Commit, pull request, repository verification status | Actual verified identities or not applicable |
| Plan approval and acceptance authority | Actual authorization evidence, not a model-generated assertion |

A completed plan is not proof of execution, implementation completeness or production readiness. Approval of the plan is not permission for arbitrary external effects. Required verification remains governed by the actual repository workflows and approved component contracts.

Preparation evidence for this template: fresh retrieval of AGENTS.md §§60–66 at the stated revision; opening portions of the archive testing README, mathematical testing, CI/CD testing and templates README inspected. The template structure and local TP identifiers are proposed conventions subject to approval. No exhaustive repository audit, live test execution, compilation, security scanning, hardware testing, independent review or executable template validation was performed. No repository mutation is authorized or performed by this template.
