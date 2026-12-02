# Zamani Contribution Standard — Property-Based Testing

Path: `CONTRIBUTION/testing/property_based_testing.md`

Status: Proposed normative contribution standard; subject to repository-owner approval.

## 1. Purpose and jurisdiction

Property-based testing MUST evaluate independently specified relations over generated inputs, not merely exercise randomly selected code paths. It complements unit, integration, end-to-end, regression, mathematical and formal verification standards. A finite successful campaign is empirical evidence for its recorded population and conditions, not a universal proof. Exhaustive enumeration establishes a finite-domain claim only when completeness of enumeration and correctness of the oracle are independently established.

Root and nested AGENTS.md, approved decisions, semantic specifications and canonical component contracts govern properties. This document does not authorize implementation, dependency, CI or public API changes. Safe Rust and POCO-REAF apply to test infrastructure as well as production code.

## 2. Repository baseline

Repository: Benwellonedge28/Zamani; commit `86953f4af2459c3a3ebc598397e77fa47938c9af`. The target document was absent. AGENTS.md sections 60–61 require meaningful property-based, boundary, negative, resource, cancellation and mathematical tests and prohibit weakening assertions. Cargo.toml declares rand 0.8 and pretty_assertions 1.4, but no dedicated property testing development dependency. This observation does not establish absence of property tests elsewhere. No framework is mandated by this document.

The tests in `src/quantum/error_correction/distance.rs` construct a three-qubit repetition stabilizer group, assert exact distance one and witness weight one, and reject zero max_weight with a typed InvalidOption. The fixture's verification budget of 1,000 is a test configuration, not an architectural ceiling. These examples establish useful seeds for generated valid groups, invalid options and independent small-instance distance oracles. They do not establish exhaustive correctness. No tests were executed during this documentation task.

## 3. Ownership and placement

The owner of a semantic contract owns its property specification. Generators construct canonical types through supported constructors; malformed wire inputs belong at decoding boundaries. A test MUST NOT create a competing production representation. Shared generators MAY be extracted after their actual reuse and dependency direction are established. Consumers own properties of their adapters, not the producer's algorithms. Cross-component properties exercise actual interfaces under integration_testing.md. Test-only utilities MUST NOT become mandatory production dependencies or global initialization requirements.

Place local properties alongside the implementation or in the approved component tests directory. Cross-crate properties belong at the appropriate integration boundary. Inspect existing module registration before introducing files. A proposed shared harness is not an existing API.

## 4. Property contract

Every property MUST identify its stable logical identity, owning requirement and revision, subject, input domain, preconditions, generator version, expected relation, oracle, comparison semantics, coverage obligations, budget, cancellation behavior and failure evidence. Record whether the property is universal over a specified model, conditional, probabilistic, metamorphic or an empirical reference comparison. Distinguish the claimed relation from the finite method used to test it.

A conditional property P(x) implies Q(x) MUST record how often P holds. Zero admitted inputs cannot satisfy a required campaign. Invalid inputs MUST have their own rejection properties; do not discard malformed cases in a negative campaign. Preconditions MUST be evaluated independently of the implementation result under test. A generator that uses the subject to decide whether its own output is correct introduces circularity unless the tested claim explicitly concerns that constructor's output and a separate oracle verifies it.

## 5. Independent implementation sequence

First freeze the approved requirement and comparison relation. Next implement or select independent reference fixtures and oracle, then generator and validation, then replay encoding and reduction, then campaign coordination, then boundary adapters and CI registration. Test the generator, oracle and shrinker independently using known positive and negative examples. Only register the campaign when its dependencies exist and compile. Do not add placeholder passing properties while waiting for later modules.

For a new production file, establish local properties before integrating dependent files. If a necessary canonical type is unavailable, record the dependency blocker instead of inventing a temporary duplicate. Every subsequent integration MUST preserve previously established local properties or undergo authorized contract migration.

## 6. Generator design

Generators MUST describe the reachable population and its limitations. Use constructive generation for constrained structures, explicit invalid mutations for rejection paths and stratified choices for rare but consequential boundaries. A graph generator MUST distinguish DAGs, cyclic graphs, disconnected graphs, self-loops and malformed references where relevant. A type generator MUST respect scope and binding for valid programs while intentionally violating those constraints in negative campaigns.

Size, depth, density, magnitude, distribution weights and feature combinations MUST be configurable and validated. No fixed test size may become a production limit. Generate zero, singleton, repeated, extreme, sparse and dense cases when meaningful. A distribution that never produces an important class cannot establish coverage of that class. Sampling probabilities MUST NOT be inferred from generator labels; record actual admitted categories. Avoid modulo bias when uniformity is required, and account for rejection sampling work.

Generate semantic values first when possible, then serialize using a separately tested encoder. For malformed encoding tests, mutate bytes directly rather than relying on constructors that reject the defect before the tested boundary. Preserve exact source bytes when lexical distinctions matter. Generators MUST NOT invoke real providers, network discovery, production credentials or external side effects without separate authorization.

## 7. Oracles and comparison

Expected results MUST derive from approved semantics, independent reference calculations, exhaustive small models, known witnesses or justified relations. Comparing an implementation with itself through two wrappers is not independent differential testing. Shared dependencies and assumptions MUST be disclosed. A reference implementation's disagreement is a finding requiring diagnosis, not automatic proof that Zamani is wrong.

Use exact equality for exact arithmetic, canonical identifiers and specified canonical bytes. Floating comparisons MUST define absolute/relative or other justified error bounds, scale, rounding, special values and conditioning. Do not use a universal epsilon. For stochastic outputs, define the null or acceptance model, sampling assumptions, confidence/error rates, stopping rule and treatment of multiple comparisons before observing results. A single random measurement need not equal an expectation value. A failed statistical test MUST retain evidence and follow the approved disposition rather than rerunning until it passes.

An oracle MUST distinguish a known violation from inability to evaluate. An oracle exception, resource exhaustion or missing reference data cannot be converted into success. Test oracle sensitivity with deliberately incorrect examples, including wrong sign, missing effects, invalid status and incorrect identity as applicable.

## 8. Metamorphic relations

Metamorphic tests compare outputs under a justified transformation of inputs. The transformation, its preconditions and expected relation MUST be explicit. Examples include alpha-renaming of bound identifiers without capture; permutation of independent map entries where ordering is not semantic; insertion of a true identity operation where effects and resource observations permit; and composition with a valid inverse on its declared domain.

Do not assume arbitrary operation commutation, floating-point reassociation, global-phase equivalence in controlled contexts, or arbitrary reorderings of concurrent effects. A round-trip property MUST specify whether it preserves exact bytes, canonical bytes, semantic values or extension data. A normalization property MUST distinguish idempotence from semantic preservation; an implementation that maps everything to a constant can be idempotent yet incorrect. Pair metamorphic relations with discriminating reference examples.

## 9. Randomness and deterministic replay

Randomness MUST be explicit and injected. Record seed, generator algorithm and version, case identity, generator configuration, feature selection, toolchain and subject revision. A seed alone is insufficient if generation algorithms or dependency versions change. Persist a minimal replayable input or a lossless reference to it where authorized. Separate random streams by stable case identity when parallel execution is supported; thread scheduling MUST NOT silently alter the case set for a deterministic campaign.

Replay MUST reproduce the relevant failure under declared conditions or explicitly report divergence. For concurrency, record a schedule or controlled event sequence where feasible; for physical devices record calibration and provider context, not a promise of identical measurements. A replay MAY require a specific target or external fixture; unavailable prerequisites are blocked, not passed. Do not use cryptographic production entropy or secrets as test seeds.

## 10. Counterexample reduction

A shrinker MUST preserve the failure's relevant preconditions and distinguish failure classes. Reduce structure, size, magnitude and irrelevant metadata while retaining the same violated requirement. For graph and IR cases, repair dependent references only when the property permits it; for malformed inputs preserve the malformed condition being tested. A smaller case that fails for an unrelated reason is not a valid reduction of the original defect.

Reduction MUST be bounded by explicit work, memory and cancellation policy, with deterministic ordering where required. Detect repeated candidates and avoid cycles. Preserve the original failing input and best confirmed reduced case; interruption MUST NOT erase the original evidence. Claim minimality only relative to the explored reduction relation and completed search, not global minimality. Verify the reduced case independently before promoting it to a regression fixture. Sensitive cases require approved redaction or synthetic reproduction, never uncontrolled publication.

## 11. Resources and cancellation

Campaign configuration MUST distinguish generated attempts, admitted cases, rejected cases, oracle work, shrink attempts, live memory, elapsed time and external resource usage. Limits are invocation policy, not architectural maxima. Use checked accounting and validate representability before allocation. Charge discarded generation attempts and reduction work; do not hide unbounded retries behind a case count. Budget intersection MUST respect caller and environment constraints. Missing limits do not imply unlimited physical capacity.

Cancellation MUST propagate through generation, subject execution, oracle and reduction. A cancelled or exhausted campaign MUST preserve completed observations and mark unmet coverage. No partial campaign may be promoted to complete success. A known counterexample remains a failure even if later reduction is cancelled. Remote cancellation requested is not confirmed termination; record outstanding effects and reconcile through the owning execution authority. Cleanup MUST NOT erase the original failure or leak resources.

## 12. Compiler and representation properties

Lexer: token spans MUST refer to the exact source revision, valid boundaries and declared coordinate system. Generated Unicode and newline cases MUST preserve source coverage under the lexical contract; comments and trivia follow the canonical token model. Parser: valid generated syntax MUST satisfy complete consumption where required; recovered output is not equivalent to complete success. Negative mutations MUST assert relevant diagnostics, not merely any error.

AST: generated trees MUST preserve node identity, source ranges and structural invariants; extension payloads MUST survive approved round trips. Semantic analysis: capture-avoiding renaming and equivalent declarations MAY preserve meaning under explicit scope, visibility and effect conditions. ZUIR: generated graphs MUST use canonical identifiers and same-snapshot context; verifier admission MUST check required stage coverage independently of status. Optimization: properties MUST compare observable semantics under the approved model, not only graph size or verifier success. Backend: artifact identity, target compatibility and actual output semantics MUST be checked independently; successful emission is not successful execution.

## 13. Computational domain obligations

| Domain | Required property families and oracle boundaries |
|---|---|
| Classical | Exact integer identities within declared overflow semantics; numerical residuals and conditioning; shape and bounds preservation; independent reference computations. |
| Quantum IR | Operand arity, parameter validity, resource identity, serialization and supported operation semantics; do not equate syntactic validity with physical feasibility. |
| Quantum simulation and noise | Normalization, trace preservation or declared non-preserving behavior, positivity under the specified model, independent small-system reference; statistical sampling separate from state evolution. |
| Quantum error correction | Valid stabilizer commutation, witness membership and exclusion of smaller weights for exact distance; bounds and resource-limited outcomes distinct. |
| Routing and scheduling | Mapping consistency, directed connectivity, dependency order, resource non-overlap and timing alignment; cost improvement cannot override legality. |
| HDL | Width and signedness, reset behavior, cycle-accurate or explicitly abstract semantics; simulation does not establish physical timing closure. |
| AI | Tensor shape, dtype, masking and numerical bounds, deterministic modes where supported; no universal prediction accuracy property without model/data assumptions. |
| Hybrid | Cross-domain value conversions, measurement and feedback ordering, explicit synchronization and effect preservation. |
| Distributed | Identity and message integrity, duplicate handling, authorized state transitions, partition and recovery semantics; no unconditional liveness under arbitrary partitions. |
| ZUR/ZHAL | Capability negotiation, handle binding, resource accounting, lifecycle and failure propagation; mock provider behavior does not prove real hardware behavior. |
| Danga/tooling | Canonical identity, dependency constraints, deterministic resolution for fixed inputs, cache invalidation, path containment and transaction recovery; no implicit network or publication. |

Each component MUST refine applicable families into concrete properties with preconditions and oracles. This table is not evidence that all listed capabilities are implemented. Unknown future domains MUST register their own contracts rather than being forced into a closed enumeration.

## 14. Security, privacy and sovereignty

Generated inputs are untrusted even when produced locally. Decode under the same validation and resource policies as other inputs. Use isolated temporary storage, synthetic credentials and explicit permissions. Do not generate tests against live accounts, real funds, private repositories or external hardware without authorization. Prevent path traversal, symlink escape and unintended subprocess execution at the actual effect boundary. Test authorization failures with both a denied result and evidence that the protected effect did not occur.

Persist only authorized evidence. Redact secrets before logs or replay artifacts are written; hashing a low-entropy secret is not sufficient anonymization. Restrict access to vulnerability counterexamples and follow the approved private reporting process. Offline campaigns MUST NOT silently fetch dependencies or upload telemetry. Dependency introduction requires review under the dependency and supply-chain standards, including test-only dependencies. Safe Rust does not remove the need to review unsafe transitive dependencies or external tooling.

## 15. Campaign execution and evidence

A campaign MUST bind the exact source revision, dirty state, dependency resolution, toolchain, target, feature set, generator and oracle versions, policy and environment. Record attempted, admitted, discarded, completed, failed and unresolved cases with unambiguous counting rules. Coverage categories and required minimum observations MUST be declared before execution; a count of attempts alone is insufficient. If a mandatory category is absent, the campaign is incomplete even if all admitted cases passed.

A conceptual evidence record contains property identity, requirement revision, subject digest, domain and preconditions, generator identity and configuration, seed and case identifiers, oracle identity, comparison policy, coverage observations, budget consumption, outcome, original and reduced counterexample references, replay instructions and limitations. This is a logical contract, not an approved serialization format. Evidence MUST be bound to the tested subject and invalidated when relevant dependencies or assumptions change. Do not fabricate a command transcript or claim execution from source inspection.

## 16. Integration contracts

| Boundary | Producer obligation | Consumer obligation |
|---|---|---|
| Requirement to property | Supply approved relation, scope and assumptions | Reject ambiguous or vacuous claims; retain revision binding |
| Generator to subject | Supply canonical or intentionally malformed inputs and provenance | Validate at the actual boundary; preserve failure class |
| Subject to oracle | Supply observable results and typed status | Compare independently; distinguish incomplete evaluation |
| Campaign to resource authority | Request scoped budgets and cancellation context | Account for all work; preserve exhaustion and cancellation |
| Failure to reducer | Preserve original case and violated requirement | Confirm same failure and retain original evidence |
| Reducer to regression suite | Supply reproducible authorized fixture | Independently confirm expected behavior and register test |
| Campaign to CI | Supply actual counts, required coverage and disposition | Reject missing mandatory evidence; do not treat skip as pass |
| Evidence to review | Supply subject binding, limitations and replay information | Verify applicability and invalidate stale evidence |

No integration may invent a second canonical error, identity, cancellation or resource system. Adapt existing contracts through explicit, reviewed interfaces. Proposed logical dispositions do not mandate new Rust enums.

## 17. Review and maintenance

Review MUST examine generator reachability, precondition acceptance, oracle independence, comparator soundness, shrinker correctness, resource accounting, deterministic replay, security and integration placement. A reviewer SHOULD challenge a property with plausible incorrect implementations to establish sensitivity. Mutation testing MAY assist where approved, but mutation score is not a correctness proof. A failing seed MUST NOT be deleted, blacklisted or replaced merely to obtain a green build.

Changes to generator distributions or budgets MUST document impact on coverage and replay. Changes to an expected relation require approved contract evidence. Preserve historical failing cases through regression_testing.md. Quarantine requires explicit approval, tracked defect, bounded review policy and accurate reporting; a quarantined mandatory property remains an unresolved gate. CI configuration MUST be inspected before changes; this document does not authorize weakening existing checks.

## 18. Mandatory acceptance scenarios

The following scenarios define required behavior where applicable. They are specification obligations, not executed results. A component MUST document non-applicability with evidence and obtain required review.

| ID | Scenario | Required observable result |
|---|---|---|
| P01 | Same generator version, seed and configuration | Same deterministic case sequence under declared environment |
| P02 | Parallel workers change scheduling | Stable case identities and deterministic population where promised |
| P03 | Generator version changes | Old seed alone not accepted as exact replay evidence |
| P04 | No admitted cases | Incomplete campaign, not pass |
| P05 | Required boundary class never generated | Coverage deficiency recorded and gate unmet |
| P06 | Valid graph generation | All independently checked structural preconditions hold |
| P07 | Deliberately cyclic graph | Relevant cycle rejection or supported cycle semantics asserted |
| P08 | Invalid wire encoding | Actual decoder rejects or handles according to contract |
| P09 | Duplicate identifier | Canonical duplicate handling verified without silent overwrite |
| P10 | Exact arithmetic mismatch | Failure retained without tolerance masking |
| P11 | Floating special value | Declared NaN/infinity/signed-zero policy applied |
| P12 | Ill-conditioned numerical input | Justified error bound or explicit unsupported result |
| P13 | Incorrect constant normalization | Discriminating semantic oracle detects failure |
| P14 | Alpha-renaming with capture | Transformation rejected as invalid metamorphic premise |
| P15 | Reordering effectful operations | No unjustified equivalence claim |
| P16 | Controlled quantum phase difference | Comparator respects observable controlled behavior |
| P17 | QEC witness with smaller valid witness | Exact-distance claim rejected by independent oracle |
| P18 | QEC budget exhaustion | Bound or incomplete status retained, not exact success |
| P19 | Statistical threshold failure | Original observations retained; no rerun-until-pass |
| P20 | Correlated samples | Independence assumption rejected or justified model used |
| P21 | Oracle unavailable | Explicit unresolved evaluation, not success |
| P22 | Deliberately wrong reference result | Oracle sensitivity test detects discrepancy |
| P23 | Shrink candidate violates precondition | Candidate rejected without replacing original |
| P24 | Shrink changes failure class | Candidate not accepted as same counterexample |
| P25 | Shrink cycle | Repeated work detected or bounded; termination preserved |
| P26 | Cancellation during reduction | Original and best confirmed counterexample retained |
| P27 | Rejection sampling exhausts budget | Resource-limited outcome and attempt count reported |
| P28 | Allocation size overflows | Checked rejection before allocation |
| P29 | Cancellation during subject execution | Partial evidence retained; no complete pass |
| P30 | Remote cancellation unconfirmed | Outstanding execution recorded, not claimed terminated |
| P31 | Empty ZUIR verification report | Required stage coverage independently rejects admission |
| P32 | Mixed-revision IR context | Snapshot mismatch detected before admission |
| P33 | Duplicate distributed delivery | Declared idempotency or conflict semantics verified |
| P34 | Denied provider effect | Denial and absence of protected effect verified |
| P35 | Generated path escapes sandbox | Effect prevented at actual filesystem boundary |
| P36 | Sensitive failing input | Authorized restricted evidence or synthetic reproduction only |
| P37 | Offline campaign attempts network | Unauthorized effect blocked and reported |
| P38 | Changed dependency or oracle revision | Prior evidence re-evaluated for applicability |
| P39 | Mandatory campaign skipped in CI | Unmet gate reported, not successful verification |
| P40 | Reduced counterexample promoted | Replay confirms same defect and regression oracle is independent |

## 19. Completion gates

A property specification is design-ready only when its owner, approved requirement, domain, generator, oracle, comparison, coverage, budgets, replay, reduction and integration boundaries are defined. Implementation-ready status additionally requires actual canonical interfaces and approved dependencies. A property implementation is complete only when generator and oracle tests, relevant negative cases, campaign execution and evidence review are satisfied. A component cannot claim production readiness solely from property campaign success; all applicable verification and integration gates remain mandatory.

The review record MUST distinguish proposed, implemented, executed and accepted obligations. Unexecuted scenarios, unavailable environments and unresolved assumptions MUST remain visible. Do not weaken assertions, remove defect-revealing cases or convert incomplete evidence to success. Documentation-only tasks do not establish executable compliance.

## 20. Outstanding decisions and final declaration

Shared harness location, dependency selection, seed/replay wire format, required campaign profiles, statistical policies, quarantine governance and evidence retention require approved decisions before implementation. Component-specific properties and numeric tolerances require their owning semantic contracts. This document deliberately does not prescribe universal case counts, maximum input sizes, confidence thresholds or a particular external framework.

Property-based testing MUST remain extensible, reproducible, resource-aware and independent of implementation shortcuts. The objective is evidence of correct behavior across supported domains without arbitrary architectural ceilings, duplicate authorities or fabricated verification. Future changes MUST preserve POCO-REAF and follow the applicable contribution and governance standards.

End of `CONTRIBUTION/testing/property_based_testing.md`.
