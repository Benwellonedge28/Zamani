# Zamani Unit Testing Standards

Path: `CONTRIBUTION/testing/unit_testing.md`

Status: Proposed normative contribution standard — subject to repository-owner approval.

Authority: root `AGENTS.md`, applicable nested instructions, approved component specifications and public contracts.

Implementation: Safe Rust, repository-declared edition and toolchain.

Objective: Program Once, Compile Once, Run Everywhere, Anywhere, Forever (POCO-REAF).

---

## 1. Purpose and scope

A unit test MUST establish an independently specified observable property of a bounded implementation unit under controlled conditions. A unit is a responsibility boundary, not necessarily a single function. It may contain cooperating private functions, a value type, an algorithm or a state machine. The unit's actual implementation MUST execute; substituting the subject itself with a mock does not test it.

This document governs local tests and independent-file acceptance. `integration_testing.md` owns real cross-component interaction; `end_to_end_testing.md` owns complete workflows; the remaining testing documents own specialized methods. Unit testing does not establish universal mathematical proof, hardware compatibility, distributed correctness or production readiness by itself. Formal obligations remain governed by `../verification/`.

MUST and MUST NOT are mandatory requirements; SHOULD is a recommendation whose deviation requires rationale. This document does not authorize executable changes or new dependencies.

## 2. Repository baseline and authority

Inspected revision: `86953f4af2459c3a3ebc598397e77fa47938c9af`.

| Path | Observed contract | Consequence |
|---|---|---|
| `AGENTS.md` §§60–61 | Meaningful behavioral assertions; no weakening or deletion to conceal defects; colocated and component tests permitted | Select layout from actual ownership and existing conventions |
| `Cargo.toml` | Package `zamani`, library `zamani_compiler`, edition 2021, minimum Rust 1.97; empty default features; lsp/buildsystem/full/omniversal declared | Record actual feature and target selection; do not infer functionality from feature names |
| `Cargo.toml` | `pretty_assertions` development dependency | Existing assertion helper is available subject to resolved dependencies; no new framework mandated |
| `src/zuir/verify/full.rs` | Colocated tests assert default report validity, error precedence, deferred findings, warnings and deterministic sorting | Report status and completed-stage coverage are distinct |
| `src/quantum/error_correction/distance.rs` | Colocated tests build a three-qubit repetition stabilizer group, assert distance 1, exact status and witness weight; reject zero max_weight with a specific error | Preserve mathematical oracle and typed negative checks; expand coverage according to proof obligations |

The target path was absent. Relevant excerpts were inspected, not the entire repository or all nested instructions. Before implementing tests, re-read the exact subject, its nearest instructions, callers, approved specification and relevant manifest/workflow at a pinned revision.

The existing `default_report_is_valid_but_has_no_completed_stages` test is a characterization of current report semantics. It MUST NOT be cited as evidence that an empty report satisfies mandatory verification coverage. A production admission test MUST independently require the approved stage set. Any change to the public report semantics requires compatibility review, not silent replacement of the existing assertion.

The QEC repetition fixture establishes the full Pauli distance of the specified stabilizer code as 1, not a distance of 3 inferred from its name or classical bit-flip protection. The existing test does not independently prove all search paths or every code. Its local operation budget of 1,000 is a fixture parameter, not an architectural ceiling.

## 3. Ownership and organization

The implementation owner owns its unit tests. The canonical specification owns expected behavior. A test helper MUST NOT become a competing production authority for identifiers, numeric types, errors, resource accounting or semantics. Prefer `#[cfg(test)] mod tests` alongside the implementation where private invariants need observation. Larger suites MAY use the approved component `tests/` layout with a composition root. Crate-level integration tests belong at the actual crate boundary and MUST NOT be mislabeled unit tests solely because they are small.

Register a test module only when its file exists. Do not introduce a second module tree, duplicate fixtures across domains unnecessarily or expose private production state merely for convenience. A narrow test-only observation seam is preferable to weakening encapsulation. Tests and helpers MUST comply with Safe Rust; no exception follows merely from test-only compilation.

Test names SHOULD identify the subject, condition and expected outcome. Organize by contract rather than by incidental source line. A single test may assert multiple related consequences of one operation; unrelated obligations SHOULD be separated so failures remain diagnostic.

## 4. Requirement-to-test contract

Before writing the test, identify the requirement, subject, input domain, observable output, permitted effects, failure semantics and independent oracle. Record whether the case is normative, characterization, regression or exploratory. Characterization records observed or specified legacy behavior pending reconciliation; it does not grant that behavior normative authority. Exploratory observations MUST NOT satisfy mandatory acceptance gates until converted into reviewed assertions.

Each mandatory local obligation MUST map to at least one meaningful case or a documented alternative verification method. A case MUST specify preconditions, fixture construction, operation, expected result, relevant post-state, and evidence of forbidden effects where applicable. If a contract is ambiguous, stop and resolve it rather than choosing whichever expected result matches current implementation.

For a constructor, verify accepted values, canonical representation, rejected values and absence of partial publication. For a transition, verify legal and illegal predecessor states, resulting state, emitted effects and invariant preservation. For a query, verify result and nonmutation. For a transformation, verify output and required preservation properties. For a fallible operation, verify error identity, cause where contractual, and cleanup or recoverable state.

## 5. Independent-file implementation order

1. Inspect canonical types, public contracts, dependency direction and nearest instructions.
2. Resolve missing semantics and define testable obligations before introducing executable changes.
3. Implement independent foundational units and their local tests using existing authorities only.
4. Compile and execute the relevant tests in the actual crate context when available. A filtered command still compiles the selected target and may encounter unrelated repository blockers.
5. Record any blocked execution separately from assertion failure; never fabricate a pass.
6. Integrate dependent units only after their prerequisite contracts are established and local evidence is sufficient for the intended gate.
7. Run applicable integration and broader regression suites; preserve prior tests unless an approved contract migration requires a reviewed change.

A standalone temporary harness may establish narrowly scoped behavior when the repository cannot compile, provided it uses the exact subject and accurately records substituted dependencies and limitations. It MUST NOT be reported as a successful repository build. Do not create placeholder production modules or bypass compiler checks to enable a test.

## 6. Oracles and assertions

An oracle MUST derive from an approved contract, independent mathematical derivation, independently validated reference implementation, reviewed fixture or an explicitly justified metamorphic relation. Computing expected output using the same algorithm under test is circular. A golden file generated by the subject is not independent evidence until reviewed against its contract.

Assert exact values for exact semantics; use justified comparison relations for approximate semantics. Verify stable typed errors or codes rather than parsing human-readable messages unless message text is itself a public contract. Check all relevant fields, order where guaranteed, and absence of unauthorized effects. A broad `is_err()` is insufficient when distinct failure categories determine recovery or security behavior. A broad `is_ok()` is insufficient when the returned value carries completeness, bounds or status.

Assertions MUST fail when the relevant contract is violated. Never discard a result, use unconditional success, compare a value to itself, swallow a panic, or replace a precise expectation with a weaker predicate to obtain green CI. `expect` in test setup may be appropriate when fixture failure must fail the test; it does not justify unchecked production behavior. Panic assertions are appropriate only for explicitly contractual panic behavior; malformed external input should ordinarily produce typed failure.

## 7. Input partitions and boundary design

Select representative equivalence classes based on semantics rather than arbitrary sample counts. Cover valid ordinary inputs, minimal and empty inputs where defined, singleton cases, duplicates, ordering, invalid encoding, unknown mandatory extensions, representational boundaries and policy boundaries. Distinguish zero as a legal value, zero as an invalid configuration and zero as an exhausted budget according to the actual contract.

For a configured limit L, exercise below, at and above L where representable. Construct boundary values with checked arithmetic; do not overflow test setup or allocate enormous objects merely to demonstrate overflow detection. Use symbolic dimensions, small configurable budgets or injected accounting seams when the production contract permits. A fixed fixture size is acceptable; a fixed production ceiling inferred from that fixture is not.

Test Unicode, byte boundaries, source spans and canonical encodings when applicable. Distinguish malformed values from valid but unsupported capabilities. Unknown is not automatically false, zero, empty or unlimited. Verify rejection occurs before protected effects and before allocation where the contract requires admission first.

## 8. Failure paths and state transitions

Enumerate each public error category and the reachable state transitions. Inject failures at the actual dependency boundary, not by replacing the code that must handle the failure. Verify failed construction publishes no valid object; failed mutation either preserves prior state or exposes the explicitly specified recoverable state. Check cleanup, ownership transfer, accounting and retry eligibility independently.

For transactional operations, test preparation failure, effect failure, commit failure and uncertain outcome where meaningful. A local error does not prove a remote operation had no effect. Do not assume rollback can undo an irreversible operation. Use controlled provider responses to exercise uncertainty without performing real remote effects.

Test repeated calls, duplicate identities, stale revisions and invalid transitions. Where idempotency is contractual, verify the same intent does not duplicate effects and conflicting intent is rejected. Where idempotency is not guaranteed, do not invent it in tests. Preserve known violations even when another obligation is deferred.

## 9. Isolation and dependency doubles

Use actual pure dependencies when inexpensive and stable. Inject doubles at existing approved ports for time, entropy, storage, transport, provider execution and resource admission. A stub supplies controlled values; a fake implements a limited contract; a spy records effects; a mock asserts interactions. Choose the smallest double that establishes the property without encoding incidental call order.

Doubles MUST expose their limitations and be tested against shared contract cases when feasible. They MUST NOT silently accept invalid inputs that real providers reject or return successful outcomes for unsupported operations. A fake authorization provider must distinguish denial, missing context and permitted effects. No unit test may require live credentials, a paid QPU, network access or a cloud account by default.

Tests MUST NOT mutate process-global environment, current directory or shared registries without an approved isolation mechanism. Use unique temporary paths and owned state. Avoid changing global logging or panic hooks. Cleanup must be scoped to test-owned resources and must not delete caller files. Parallel execution must not cause hidden fixture coupling.

## 10. Determinism and reproducibility

Inject seeds, clocks and scheduling decisions where the contract supports them. Record seed and generator version for randomized cases. A deterministic seed establishes replay under specified conditions, not cross-version or cross-platform equivalence. Do not use current time, filesystem iteration order or uncontrolled hash iteration as an expected result.

For canonical serialization and ordered diagnostics, construct equivalent inputs with different insertion orders and compare canonical outputs. For intentionally unordered results, compare the specified set or multiset, preserving multiplicity where meaningful. Do not sort away an ordering defect when order is contractual.

Test numerical reproducibility according to its declared scope: exact bytes, exact values, bounded difference or statistical behavior. Never require identical random samples from unrelated algorithms unless the contract guarantees the sequence. Flaky tests MUST be investigated; automatic retries do not convert an intermittent failure into proof of correctness.

## 11. Resource and cancellation behavior

Use caller-configured small budgets and injected resource authorities to exercise exhaustion without exhausting the host. Verify admission, checked size computation, reservation, consumption, release and failure cleanup according to the owner contract. Test aggregate live usage rather than only individual allocations where aggregate accounting is required.

Exercise cancellation before work, at controlled checkpoints, during partial progress and before publication. Cancellation MUST remain distinguishable from success, invalid input and resource exhaustion. Verify retained partial evidence only covers completed obligations. A cancelled local handle does not establish remote termination.

Avoid timing assertions based on arbitrary sleeps. Use controlled clocks or synchronization events; a harness watchdog is an operational protection, not a semantic deadline. Test zero, finite and unspecified limits according to the owning policy. Unspecified must not bypass an enclosing mandatory resource authority. No test framework shall impose universal program-size, qubit-count, tensor-rank or worker-count ceilings.

## 12. Compiler and representation obligations

| Boundary | Required local assertions |
|---|---|
| Lexer | Token kind, exact source span, channel, malformed input and termination |
| Parser | Node shape, precedence, token consumption, recovery status and diagnostics |
| AST | Identity, source provenance, child relationships, structural invariants and extension preservation |
| Semantic analysis | Resolution, type/effect legality, ownership constraints and incomplete analysis distinction |
| ZUIR | Canonical IDs, operation contracts, CFG relationships, type/effect checks and stage coverage |
| Passes | Preconditions, actual transformation, preserved properties, invalidated analyses and rejection without partial publication |
| Backend | Target legality, explicit unsupported requirements, artifact identity and metadata binding |

Use the canonical frontend and IR owners. Do not introduce local grammar rules or alternative ID types to simplify tests. A parser recovery test must not claim valid complete syntax merely because an AST exists. A pass descriptor's declaration of preservation is not an oracle. A clean verification report without mandatory completed stages must not satisfy an admission test.

## 13. Computational domain obligations

| Domain | Representative local obligations |
|---|---|
| Classical | Exact integer semantics, overflow policy, floating-point exceptional values, shape checks, stable reductions |
| Quantum IR | Canonical qubit references, gate arity, parameter legality, measurement and reset effects |
| Quantum algorithms | Small analytically solvable cases, objective evaluation, explicit convergence and failure |
| QEC | Stabilizer membership, commutation, witness validity, exact versus bounded distance, resource-limited search |
| Noise and simulation | Normalization, channel constraints, reproducible sampling, unsupported models and numerical error |
| Routing and scheduling | Mapping consistency, dependency ordering, interval overlap, dynamic feedback and unknown capacity |
| HDL | Width and signedness, reset semantics, clock-domain assumptions, state transitions and timing constraints |
| AI | Tensor shapes, model identity, deterministic preprocessing, numerical policy and unsupported operators |
| Distributed | Message identity, duplicate handling, stale epochs, state transitions and explicit uncertain outcomes |
| Hybrid | Domain boundary conversion, effect ordering, resource ownership and capability requirements |
| Runtime and Danga | Lifecycle, authorization, artifact binding, cache invalidation, transaction identity and cleanup |

This table is open to future domains. It is not a closed type enumeration. Unit tests establish local contracts only; actual hardware behavior, network partitions and cross-domain execution require complementary evidence. For quantum state comparisons, global-phase equivalence is allowed only under the approved observation model; controlled contexts may require stronger relations. For mathematical bounds, assert direction and validity, not merely a generic verified flag.

## 14. Security, privacy and sovereignty

Test deny-by-default behavior, missing or stale authorization, invalid identities, malformed untrusted inputs, forbidden effects and redaction. A successful authentication test does not establish authorization; a policy receipt does not prove provider enforcement. Verify that denied requests do not invoke protected effect ports. Use synthetic secrets and assert their absence from diagnostic output without printing them on failure.

Fixtures MUST contain no real credentials, personal records or proprietary data without explicit approved handling. Local tests must remain offline-capable where their subject permits. Network-dependent tests require separate classification and authorization. Test output and artifacts must not be transmitted merely because a harness supports telemetry.

Treat serialized fixtures, proof objects and generated inputs as untrusted. Validate before allocation and use. Test path containment, malformed lengths and duplicate fields where relevant. Avoid unsafe code, shell execution of untrusted input and uncontrolled external effects. A test failure must not weaken production security policy.

## 15. Commands, features and execution evidence

For the inspected root package, illustrative commands are `cargo test --lib`, `cargo test --lib <filter>` and `cargo test --lib --features lsp`. These are examples, not executed results. Replace `<filter>` with the actual test name or namespace. Use `-- --exact` only with the actual full harness test name. Confirm selected tests with the harness list when selection is uncertain; zero matching tests is not success for a mandatory case.

Inspect current manifests before choosing package or workspace flags. The inspected manifest is a root package; do not assume Danga is a registered workspace member. Exercise feature-specific tests under the actual feature combination and target. A default-feature run cannot establish feature-gated behavior. Record compiler version, target, feature set, profile, command, source revision, dependency resolution identity, selected cases and actual outcome. Record ignored, filtered, skipped and blocked cases separately.

Where locked or offline execution is required, use the applicable Cargo flags and pre-provision approved dependencies; failure to obtain dependencies is a blocked run, not a passed test. Do not silently change lockfiles or download tools outside authorized scope. CI policy remains owned by the CI/CD documents.

## 16. Integration contracts

| Consumer or owner | Contract |
|---|---|
| Component specification | Supplies authoritative obligations and allowed behavior; test does not redefine them |
| Independent-file workflow | Supplies prerequisite availability and records local evidence before integration |
| Canonical types and errors | Supplies actual constructors, representations and typed failure identities |
| Resource and cancellation authorities | Supply controllable admission and cancellation seams without duplicating policy |
| Fixture owner | Supplies reviewed, versioned, isolated inputs and independent expectations |
| Verification evidence | Binds results to exact subject, obligation, environment and coverage; no fabricated proof |
| Integration testing | Consumes local readiness evidence but verifies real interfaces separately |
| CI and quality gates | Consume actual selected outcomes, distinguish skips and enforce mandatory obligations |

Implement test foundations before dependent suites: obligation mapping, local fixtures and oracles, controlled dependency seams, positive and negative cases, boundary and state tests, resource and cancellation cases, then evidence aggregation. These are responsibility stages, not mandatory new source files. Existing module organization takes precedence unless an approved change is required.

## 17. Review, disposition and maintenance

A local test run may pass, fail, be blocked, be cancelled, be skipped or remain unexecuted. These are logical dispositions, not a proposed Rust enum. A passed case establishes only its stated observation under recorded conditions. A compile failure is not an assertion failure; an ignored test is not a pass; a timeout is not proof of algorithmic incorrectness without a contractual deadline.

Reviewers MUST verify oracle independence, assertion strength, fixture provenance, selected coverage, isolation, negative behavior and resource cleanup. Where practical, demonstrate that a representative defect would fail the test through a controlled mutation or independent counterexample; do not alter repository source without authorization. A test change that relaxes a requirement must identify the approved contract change and migration impact. Never remove a test merely because it exposes a defect.

When a defect is found, preserve the failing case and record expected versus observed behavior. Quarantine, if approved, must identify owner, reason, affected gate and remediation; it cannot silently satisfy mandatory verification. Revalidate tests when semantics, dependencies, fixtures, features or supported targets change. Evidence from a prior revision may be reused only under the verification evidence policy.

## 18. Mandatory acceptance scenarios

These are specification-level acceptance cases, not claims of executed tests. Apply each relevant case to its owning unit; record justified nonapplicability for others.

| ID | Stimulus | Required observation |
|---|---|---|
| UT-01 | Valid ordinary input | Exact contractual result and relevant post-state |
| UT-02 | Empty input | Defined empty behavior or specific rejection |
| UT-03 | Singleton input | Correct minimal behavior without indexing failure |
| UT-04 | Duplicate identity | Contractual duplicate handling; no silent replacement if forbidden |
| UT-05 | Malformed encoding | Typed rejection before protected effects |
| UT-06 | Unknown mandatory extension | Explicit unsupported or incomplete outcome |
| UT-07 | Representational overflow | Checked failure, no unintended wrapping |
| UT-08 | Limit minus one | Admission according to policy |
| UT-09 | Exact limit | Boundary semantics preserved |
| UT-10 | Limit plus one | Explicit rejection or resource disposition |
| UT-11 | Zero policy value | Actual zero semantics, not assumed unlimited |
| UT-12 | Missing local limit | Enclosing mandatory policy remains enforced |
| UT-13 | Failed constructor | No valid object published |
| UT-14 | Failed mutation | Prior state or specified recoverable state retained |
| UT-15 | Illegal transition | Typed rejection without unauthorized effect |
| UT-16 | Duplicate retry | Contractual idempotency or explicit conflict |
| UT-17 | Stale revision | Rejected or revalidated according to contract |
| UT-18 | Injected dependency failure | Correct cause and cleanup |
| UT-19 | Uncertain provider outcome | No fabricated rollback or success |
| UT-20 | Cancellation before work | No work beyond contractual admission |
| UT-21 | Cancellation during work | Incomplete outcome and accounted cleanup |
| UT-22 | Exhausted aggregate budget | No overcommit or leaked reservation |
| UT-23 | Equivalent insertion orders | Canonical output where required |
| UT-24 | Replayed seed | Reproducibility within declared scope |
| UT-25 | Unordered duplicate values | Correct multiplicity preserved |
| UT-26 | Invalid source boundary | Correct rejection without lossy offset conversion |
| UT-27 | Recovered parse | Recovery not mislabeled complete |
| UT-28 | Empty verification report | Mandatory coverage admission fails independently of status |
| UT-29 | Error plus deferred finding | Known violation remains visible |
| UT-30 | Exact-distance requirement with bound only | Bound not accepted as exact proof |
| UT-31 | Floating-point exceptional value | Declared NaN/infinity/zero behavior |
| UT-32 | Unauthorized operation | No protected port invocation |
| UT-33 | Synthetic secret in failure context | No disclosure in output |
| UT-34 | Parallel fixture execution | No shared-state contamination |
| UT-35 | Filter selects zero cases | Mandatory obligation remains unexecuted |
| UT-36 | Feature-gated case omitted | Coverage gap explicitly reported |
| UT-37 | Deliberately wrong expected behavior | Meaningful assertion fails |
| UT-38 | Fixture setup failure | Case fails or is blocked; no false pass |
| UT-39 | Changed artifact revision | Stale evidence rejected or revalidated |
| UT-40 | Unsupported hardware requirement | Explicit unsupported outcome; no invented provider success |

## 19. Completion gates

A unit is locally ready only when its approved obligations are mapped, relevant cases exist, assertions are independently justified, required executions actually complete successfully, failures and omissions are disclosed, and evidence identifies the exact subject and environment. Applicable formal, integration, security, compatibility and resource obligations remain separate gates. A documentation-only task may define these gates but cannot claim executable readiness from their existence.

Review the test and implementation together without weakening the contract. Confirm no arbitrary architectural limits, duplicate canonical authorities, unsafe test-only bypasses, hidden external dependencies or unauthorized changes. Record remaining blockers with their owners and required resolution. Preserve the existing repository layout and public contracts unless a separately approved migration applies.

## 20. Outstanding decisions and final declaration

The repository owner must approve any new shared test harness, mandatory feature matrix, evidence persistence schema, quarantine policy or change to public verification-report semantics. The inspected excerpts do not establish the full test inventory or actual execution results. No executable tests were run for this document. The existing empty-report characterization requires coverage-aware consumer review; the QEC tests require complementary witness and minimality evidence where exactness is mandatory.

This standard requires meaningful, isolated, reproducible and contract-driven local verification while preserving POCO-REAF, Safe Rust, canonical ownership and independent-file implementation. It does not authorize source changes, CI changes, dependency additions or pull requests.

End of `CONTRIBUTION/testing/unit_testing.md`.
