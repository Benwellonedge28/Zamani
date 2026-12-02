# Zamani Contribution Standard — Integration Testing

Path: `CONTRIBUTION/testing/integration_testing.md`

Status: Proposed normative contribution standard; subject to repository-owner approval.

## 1. Purpose and jurisdiction

Integration tests MUST establish that independently implemented authorities cooperate through their actual contracts. Compilation, isolated unit success, and successful construction of a mock object are necessary in some circumstances but insufficient to establish interoperability. This standard governs in-process, cross-crate, process, serialized, provider, hardware and distributed boundaries. It complements `unit_testing.md`, the testing README and the verification directory. End-to-end tests own complete user journeys; integration tests isolate a meaningful boundary or bounded chain of boundaries. Neither replaces formal proof where required.

## 2. Repository baseline and authority

Inspected commit: `86953f4af2459c3a3ebc598397e77fa47938c9af` of `Benwellonedge28/Zamani`. The target path was absent. AGENTS.md sections 60–61 require meaningful assertions and inspection of existing test organization; weakening assertions or removing defect-revealing tests is prohibited. The inspected excerpts of `src/zuir/verify/full.rs` and `src/zur/execution/executor.rs` establish concrete integration boundaries below. This is not a claim that all repository files or nested instructions were inspected. Before implementation, resolve applicable nested instructions, actual module registrations, approved specifications and public APIs at the implementation revision. Conflicts require owner resolution rather than silently selecting a convenient interpretation.

## 3. Ownership and test placement

The consumer owns tests of its interpretation of the producer contract; the producer owns conformance tests of its guarantees. Shared cross-component scenarios belong at the lowest existing boundary able to exercise both actual components without dependency inversion. Use existing component test modules for internal composition and crate integration targets for public interfaces. Do not introduce a production dependency on a test harness, a second canonical type, or a cyclic crate dependency merely to facilitate testing. A shared fixture may construct canonical values but MUST NOT redefine their semantics. A test-only adapter MUST be clearly distinguished from a production adapter and never registered by default in production.

## 4. Integration contract register

Before writing a scenario, record the requirement identifier and revision, producer and consumer paths, interface and schema versions, input ownership, output ownership, error mapping, lifecycle, resource authority, trust boundary, observable effects, required evidence and expected behavior. Record supported and unsupported configurations. Identify whether the test exercises real implementations, a reference implementation, a controlled double or external infrastructure at each boundary. A test name or path alone does not identify the contract. A proposed logical record is not a new serialized schema or mandatory Rust type.

For every mandatory requirement, map at least one applicable positive scenario and the meaningful negative cases. If a negative case is impossible through safe construction, test the untrusted decoding or conversion boundary where it can arise, or document the type-level guarantee and its assumptions. Do not bypass safe constructors using unsafe Rust to manufacture invalid values.

## 5. Independent implementation sequence

Establish independent canonical types, errors, configuration and interfaces first. Verify each with unit tests. Implement producers and consumers against the approved contract; use explicit injected dependencies when necessary. Write conformance scenarios against the real producer as soon as it exists. Add adapters only when both sides are understood; test lossless conversion or documented rejection before registering the adapter. Then exercise actual composition, failure propagation and cleanup. Register modules and features only when their dependencies exist. A temporary double may unblock independent development but cannot close a real integration obligation. Do not freeze an interface on the strength of tests that exercise only the double. Missing implementations are blockers, not authorization to add placeholders.

## 6. Boundary admission and canonical identity

At every crossing, verify identity, revision, schema, units, representation, ownership and context. IDs from different namespaces are not interchangeable because their primitive representations match. Test valid identity preservation, mismatched identity, duplicate identity, unknown references, stale revision, unsupported required extension and explicit conversion failure. Test empty input according to the actual contract; absence of findings is not evidence of completed work. Preserve source locations and provenance through transformations. When a representation intentionally loses information, prove that the lost information is outside the promised observable semantics or reject the conversion. Round-trip equality alone is insufficient: two mutually incorrect codecs can round-trip the same wrong value. Include independent known representations and malformed external inputs.

## 7. Real interfaces and controlled dependencies

Exercise actual public methods and actual adapters, not copies of their logic inside tests. Use controlled doubles at external boundaries to produce deterministic time, entropy, transport, provider failures and resource denial. A double must implement the canonical interface and obey its documented guarantees except where deliberately injecting a contract violation. Label deliberate violations. Verify call arguments, ordering only where contractual, and effects; do not couple tests to private implementation details. A mock returning success unconditionally is not an oracle. For external protocols, test real encoding and decoding with a controlled peer, and separately test supported real provider environments where authorized. No default network access, paid hardware invocation, credential discovery or external mutation is permitted merely because a test is run.

## 8. Compiler pipeline integration

Follow the approved AGENTS pipeline: source, lexical analysis, parsing, AST, structural validation, semantic analysis, semantic model, ZUIR, verification, capability/domain match, domain IR, optimization, target IR, backend, artifact and execution. Test each adjacent boundary with representative valid and invalid input and test bounded chains where a guarantee depends on several stages. Preserve canonical token spans, AST identity, type and effect meaning, diagnostics, source provenance and target requirements. A recovered parse is not a complete valid program. An invalid or incomplete semantic result MUST NOT silently become an executable artifact. A transformation must preserve the approved relation, invalidate stale analyses and obtain required output verification. Test unsupported targets and explicit authorized alternatives; no silent semantic fallback.

The inspected ZUIR full verifier borrows a program and separate slices of regions, blocks, operations, type definitions, effect definitions, ownership, resource intents, dialect registry and operation schemas. All must describe the same snapshot. Test the caller's snapshot assembly against actual verification stages, including missing or contradictory context. `FullVerificationReport` distinguishes Error, Deferred and Warning and exposes completed stages. Its default report can return Valid without completed stages; admission tests MUST independently check required stage coverage and snapshot binding. Dominance alone is not complete SSA legality. Do not invent a current SSA checker API or treat a clean report as proof of arbitrary extension correctness.

## 9. Execution lifecycle integration

The inspected ZUR executor consumes canonical ExecutionEngine and ExecutionWaiter contracts and OperationContext. The engine owns artifact and plan validation, ABI compatibility, authorization, provider availability, acquisition, invocation and release. Test the executor against a controlled engine through those real contracts and separately test actual engine adapters. Verify accepted handle identity against requested execution, artifact and plan; an accepted handle is not completion. Exercise pending observations, terminal results, observation errors, partial results, cancellation requests and confirmation. Waiting is injected; test that pending observations do not imply fabricated progress or busy polling. `ExecutionOutcome::new` checks execution ID equality; that check alone does not establish provenance or authority. Test those guarantees at the owning boundary. On an indeterminate remote submission, preserve uncertainty and reconcile before any retry that might duplicate effects. Local cancellation or cleanup is not remote confirmation.

## 10. Transactional and failure semantics

For each stateful integration, identify prepare, effect, commit and observation boundaries. Test failure before preparation, after preparation, during an effect, after an effect but before acknowledgement, during verification and during cleanup. Assert durable state and observable effects rather than merely the returned error. Where atomicity is promised, verify old or new state without partial publication; where not promised, verify explicit partial outcomes and reconciliation. Retry only when the owning contract permits it; use the same intent identity for idempotent recovery and distinguish new attempts. Do not assume rollback of irreversible effects. Preserve the primary error and cleanup failure separately. Test that invalid inputs cannot produce protected effects before validation and authorization.

## 11. Resource management and cancellation

Use caller-provided limits and canonical resource authorities. Test admission, reservation, consumption, release and failure at each boundary. Distinguish declared capability, feasibility, availability and actual reservation. Verify checked arithmetic on dimensions, bytes, counts and conversions before allocation; use injected allocation denial and small budgets instead of exhausting the host. A finite test fixture or timeout is not an architectural ceiling. Test cancellation before admission, during work, during publication and after a remote effect. Ensure cancellation does not become successful completion and does not discard valid partial evidence. Test shared budgets across concurrent consumers so each cannot independently spend the same remaining capacity. Assert cleanup with observable accounting, not elapsed time alone.

## 12. Domain-specific boundary obligations

| Domain | Required integration focus |
|---|---|
| Classical | Canonical numeric types, overflow policy, ownership transfer, ABI layout, reproducible reductions |
| Quantum | Canonical qubit identities, gate parameters, measurement feedback, routing mapping, schedule timing, backend capability |
| QEC | Stabilizer identity, decoder syndrome mapping, exact versus bounded distance, resource and cancellation status |
| Noise and simulation | Channel semantics, explicit randomness, calibration revision, simulator versus physical evidence |
| HDL | Clock/reset semantics, bit widths, timing constraints, synthesis equivalence and unsupported constructs |
| AI | Tensor shape, dtype, layout, model identity, numerical policy and provider result provenance |
| Hybrid | Classical/quantum or accelerator boundary effects, feedback ordering and resource lifetime |
| Distributed | Peer identity, authorization, message schema, duplicate delivery, partitions and uncertain effects |
| Runtime and ZHAL | Artifact/ABI/provider identity, capability admission, leases and result correlation |
| Danga | Package/source identity, dependency closure, toolchain/target binding, cache and publication integrity |
| Future domains | Registered semantic contracts, explicit unsupported behavior, no closed domain enumeration |

These are obligation families, not claims that all implementations exist. Select concrete tests from actual approved component contracts. Quantum statistical agreement must not substitute for exact equivalence where exactness is required. Hardware simulation is not evidence of physical device timing or fidelity. AI inference tolerances require a defined metric and input scope. HDL functional simulation does not establish timing closure.

## 13. Concurrency and distributed integration

Use controlled barriers, event sequences and injected clocks to exercise relevant interleavings. Do not depend on arbitrary sleeps to establish happens-before. Test simultaneous reservation, cancellation racing completion, stale lease release, duplicate delivery, reordered observation, partition and reconnection. Distinguish local process state from remote durable state. Assert invariants at defined observation boundaries; do not require a deterministic ordering where the contract permits multiple legal orders. Record schedule or seed when available, and retain failing traces. Test that authorization is re-evaluated at protected effect boundaries when required, not inferred from discovery or a prior unrelated permit. A finite interleaving suite is not a proof of race freedom.

## 14. Security, privacy and sovereignty

Use synthetic identities, keys and payloads; do not embed live credentials or personal data. Test malformed and adversarial boundary data, cross-tenant identity mismatch, missing authorization, expired or revoked grants, path containment, unsupported mandatory controls and denied external export. Verify that logs and evidence omit secrets, including error chains. Test fail-closed behavior for unknown security-critical evidence. An authentication receipt is not authorization; authorization is not isolation; isolation declaration is not enforcement. Exercise offline paths without hidden network dependencies. External testing requires explicit scope, isolated resources, approved destinations and cleanup. Never use production accounts as default fixtures. Safe Rust remains mandatory; dependency safety and external code require separate review.

## 15. Reproducibility, compatibility and execution

Record commit, dirty state, toolchain, target, feature set, dependency resolution, configuration, fixture digest, test selection and actual execution result. Derive the matrix from approved supported combinations and actual manifests; do not assume all features are compatible or that default features cover optional binaries. Use the repository's applicable Cargo commands after inspecting manifests and CI. A filtered `cargo test` invocation may select zero tests; verify discovery and execution counts. Cross-compilation is not execution. Distinguish native, emulated, simulated and physical environments. Preserve deterministic inputs and compare contractual outputs; for statistical results record sampling assumptions and decision rule. Do not claim cross-platform bitwise equality unless required and demonstrated. No new mandatory test dependency without review.

## 16. Integration interfaces and handoff

| Boundary | Producer evidence | Consumer acceptance |
|---|---|---|
| Canonical types to adapters | Valid identity and representation | Preserve or reject explicitly |
| Frontend to semantic analysis | Source revision and structural status | Reject invalid or incomplete required input |
| Semantic model to ZUIR | Types, effects and provenance | Verify same-snapshot context |
| ZUIR to domain lowering | Required verification coverage | Admit only applicable verified properties |
| Domain to backend | Target requirements and semantic relation | Validate capability and artifact binding |
| Runtime to engine | Request, context and plan | Validate acceptance and actual observations |
| Provider to runtime | Identity, status and resource evidence | Reject mismatches and preserve uncertainty |
| Test runner to CI/review | Actual execution and coverage record | Enforce required checks without silent skips |

Each owner must document its concrete interface and errors before implementation. Integration tests MUST NOT introduce parallel authorities or mandate speculative paths. Where a consumer cannot obtain required evidence from an existing API, record the missing contract and seek approval for a compatible change. Do not fabricate an adapter success to avoid that change.

## 17. Evidence and disposition

Maintain separate outcomes for passed, failed, not run, skipped with reason, unsupported, resource limited, cancelled and infrastructure failure. These are logical dispositions, not a prescribed enum. An expected rejection is a passed test only when the asserted rejection and absence of prohibited effects are observed. A failed setup is not a passed negative test. Retain first failure even if a retry passes; classify nondeterminism and investigate. A required check with no current evidence blocks completion unless an explicitly authorized policy exception applies; an exception is not a pass. Bind evidence to exact tested revisions and invalidate on relevant contract, dependency, configuration, environment or fixture changes. Store sanitized diagnostics and preserve enough information to reproduce failures. Do not parse human-readable messages when stable typed errors are available.

## 18. Mandatory acceptance scenarios

The following are required scenario families when the corresponding boundary exists. Each scenario must identify its fixture, actual components, expected observations and evidence. Not-applicable decisions require justification.

| ID | Stimulus | Required observation |
|---|---|---|
| IT-01 | Valid producer output | Consumer accepts without semantic loss |
| IT-02 | Wrong namespace identity | Explicit rejection |
| IT-03 | Duplicate identity | Contract-defined conflict; no silent overwrite |
| IT-04 | Stale snapshot | No current admission |
| IT-05 | Missing mandatory context | Incomplete or rejected, never fabricated success |
| IT-06 | Unknown required extension | Unsupported or rejected |
| IT-07 | Optional extension | Contract-defined preservation or omission |
| IT-08 | Malformed serialized input | Typed failure before effects |
| IT-09 | Independent known encoding | Correct decoded semantics |
| IT-10 | Recovered parse | No unconditional executable admission |
| IT-11 | Semantic error | No valid artifact publication |
| IT-12 | Mixed ZUIR snapshots | Rejection or incomplete evidence |
| IT-13 | Empty verifier report | Required coverage not established |
| IT-14 | Deferred verification | No verified admission |
| IT-15 | Changed IR after verification | Stale evidence invalidated |
| IT-16 | Unsupported target | Explicit failure or approved alternative |
| IT-17 | Accepted execution handle | Acceptance only, not completion |
| IT-18 | Wrong execution/artifact/plan | Rejected at owning boundary |
| IT-19 | Pending observation | Injected wait; no fabricated terminal state |
| IT-20 | Partial result | Partial disposition retained |
| IT-21 | Cancellation requested | Not represented as confirmed |
| IT-22 | Remote acknowledgement lost | Uncertain outcome retained |
| IT-23 | Duplicate retry | No duplicate effect where idempotency promised |
| IT-24 | Failure before commit | No unauthorized publication |
| IT-25 | Failure after effect | Reconciliation required where uncertain |
| IT-26 | Allocation denied | Typed resource failure and cleanup |
| IT-27 | Dimension arithmetic overflow | Rejected before allocation |
| IT-28 | Concurrent budget requests | Aggregate policy preserved |
| IT-29 | Cancel during publication | Atomic or explicitly partial outcome |
| IT-30 | Wrong tenant identity | Protected effect denied |
| IT-31 | Revoked authorization | No new unauthorized effect |
| IT-32 | Offline execution | No implicit network use |
| IT-33 | Secret-bearing provider error | Sanitized evidence |
| IT-34 | QEC bound supplied as exact | Stronger claim rejected |
| IT-35 | Quantum feedback dependency | Ordering preserved or unsupported |
| IT-36 | Tensor layout mismatch | Explicit conversion or rejection |
| IT-37 | Partition and reconnection | No invented remote state |
| IT-38 | Feature-gated test not selected | Not-run evidence, not pass |
| IT-39 | Test double only | Real integration obligation remains open |
| IT-40 | Changed dependency revision | Relevant evidence invalidated |

## 19. Review and completion gates

Before accepting an integration change, verify the actual dependency graph, canonical ownership, contract versions, meaningful positive and negative assertions, real interface coverage, isolation, resource cleanup, cancellation, compatibility and evidence completeness. Review every changed test against the requirement rather than assuming existing behavior is correct. Characterization tests preserve observed behavior but cannot override a normative contract. If correcting a defective behavior requires updating a test, document the approved semantic change and retain a regression that would fail on the defect. Never remove or weaken a test merely to obtain green CI. A component cannot be called production-ready while required real integrations are unimplemented or unverified. Report exact commands, results, skipped checks and blockers. Documentation-only work does not establish executable test success.

## 20. Outstanding decisions and maintenance

The shared harness structure, concrete fixture APIs, mandatory feature matrix, evidence serialization, provider sandbox environments and retention policies require approval against actual repository contracts. This document does not authorize new dependencies, CI edits, source changes or external execution. Reinspect applicable instructions and interfaces before implementing each test file. Maintain traceability when contracts change, retire obsolete tests only with documented replacement or approved removal, and preserve historical evidence without representing it as current. POCO-REAF requires portability without silent semantic degradation, not proof that every future target already works. The standard is complete as a proposed contribution policy; executable conformance remains to be established.
