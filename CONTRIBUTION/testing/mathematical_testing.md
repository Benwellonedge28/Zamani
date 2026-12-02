# Mathematical Testing

Path: `CONTRIBUTION/testing/mathematical_testing.md`

Status: Proposed normative contribution standard; subject to repository approval.

## 1. Purpose and authority

Mathematical tests MUST establish observable correctness against the approved mathematical contract, not merely agreement with a previous implementation. AGENTS.md §§51, 54, 60–62 and the owning language, domain and public API specifications govern this work. This document complements mathematical correctness, proof requirements, property-based testing and verification evidence; it does not replace them. Safe Rust and POCO-REAF remain mandatory. A finite campaign cannot establish an unrestricted theorem.

## 2. Inspected baseline

At commit `86953f4af2459c3a3ebc598397e77fa47938c9af`, the numerical facade `src/classical/numeric/mod.rs` composes arithmetic, elementary, linear_algebra, statistics and reproducibility. It identifies `crate::quantum::ir::classical::{float,integer}` and `crate::classical::collections` as canonical representation owners. Tests MUST NOT introduce competing production representations or flatten operation-specific error APIs. The QEC distance test constructs three qubits with ZZI and IZZ generators, expects exact distance one and a weight-one witness; its 1,000-operation budget is fixture-specific. A separate test rejects zero max_weight. The quantum volume estimator tests distinguish exact raw counts from reconstructed counts, reject invalid probabilities and sample counts, and check interval ordering. These are useful reference cases, not complete coverage. This inspection is static; no tests were executed.

## 3. Ownership and placement

The mathematical operation owner defines its domain, codomain, assumptions and observable errors. Semantic analysis owns legality and conversion rules; canonical IR owns representations; optimization owns transformation legality; backend and runtime own realization. Test-only reference algorithms may use independently chosen representations with explicit conversion checks. They MUST NOT become alternative production authorities. Place local tests beside their owner or in its approved tests directory; cross-domain tests belong at the relevant integration boundary. Inspect actual module declarations before registration.

## 4. Mathematical test contract

Every obligation MUST identify operation and revision, input domain, excluded inputs, expected result relation, oracle and provenance, precision and rounding, error metric, admissible tolerance derivation, resource budget, target assumptions and failure disposition. Distinguish exact equality, bounded approximation, statistical acceptance and proof. For invalid inputs specify the expected typed failure and absence of prohibited effects. A test with no meaningful assertion is not evidence. A missing oracle or unresolved semantic choice blocks the affected claim rather than permitting invented expected values.

## 5. Independent implementation sequence

First freeze the mathematical contract and canonical types. Next implement independent reference fixtures and oracle validation; then comparison helpers and budget-aware generators; then operation-local positive, negative and boundary tests; then cross-stage and target tests; finally evidence collection and CI registration. Helpers MUST be tested before dependent tests rely on them. No module declaration may refer to a missing file. Shared infrastructure requires a separate approved design and dependency review; no new framework is mandated here.

## 6. Independent oracles

Prefer hand-derived small cases, independently implemented exact algorithms, certified reference intervals or published reference data with provenance. A second implementation sharing the same algorithmic defect is not sufficient independence. Record reference precision and rounding; converting the reference into the tested precision before comparison can conceal error. Validate fixture units, coordinate conventions, indexing and shape before comparison. Differential agreement is evidence of agreement, not correctness. Preserve disagreement and investigate rather than selecting whichever oracle makes the test pass.

## 7. Exact arithmetic

Test identities only over their valid domains. Integer division and remainder MUST satisfy the approved quotient convention, including negative operands. Verify overflow, underflow, conversions, signedness, shifts and zero divisors against canonical semantics. Arbitrary-precision reference values may exceed native widths; never truncate expected values to fit the host. Test cancellation and resource exhaustion independently from mathematical invalidity. For modular arithmetic verify modulus restrictions, inverse existence and canonical residues. Exhaustive enumeration must state its finite domain.

## 8. Floating-point and approximation

For a finite scalar comparison an approved mixed bound may take the form |actual-reference| <= atol + rtol*|reference|; this is an example, not a universal policy. Derive tolerances from conditioning, precision, algorithmic error and reference uncertainty. Near zero requires an appropriate absolute criterion; large magnitudes require overflow-safe comparison. ULP comparisons require a defined format and ordering. Test NaN, infinity, signed zero, subnormals and rounding only according to the canonical representation's supported semantics, including explicit rejection where required. Do not silently equate NaN or discard signed zero. Test cancellation-sensitive sums, extreme scaling and non-associativity. Fused operations and reassociation require the applicable semantic permission.

## 9. Linear algebra and numerical algorithms

Verify dimensions before computation and check output shape. For Ax=b, use a scaled residual with an explicit zero-denominator rule and, where promised, forward error against an independent solution. A small residual alone does not imply small forward error for ill-conditioned A. For decompositions verify reconstruction and the applicable orthogonality, triangularity or spectral conditions. Repeated eigenvalues may admit multiple valid bases; compare invariant subspaces rather than arbitrary vector signs. Test singular, rank-deficient, empty and rectangular cases according to the operation contract. Iterative solvers MUST distinguish convergence, stagnation, divergence, cancellation and budget exhaustion. An iteration cap is not proof of convergence.

## 10. Statistics and sampling

Declare population, sampling mechanism, estimator, null/alternative hypotheses where applicable, confidence method, sidedness, dependence assumptions, significance and power policy before observing results. Record seeds, generator versions, sample sizes and raw observations or authorized sufficient statistics. Do not retry until a favorable sample appears. Multiple comparisons and sequential stopping require an approved correction or design. For a binomial Wilson interval with n>0, p=k/n and normal quantile z, center=(p+z²/(2n))/(1+z²/n), halfwidth=z*sqrt(p(1-p)/n+z²/(4n²))/(1+z²/n). Independently evaluate these expressions at higher precision, including endpoint cases. Two-sided confidence uses z at (1+confidence)/2; a one-sided bound uses its own quantile. Do not interchange the conventions. Reconstructed counts cannot be admitted as exact observations. A confidence interval is not a universal guarantee or a probability that a fixed parameter lies inside an observed frequentist interval.

## 11. Quantum mathematical obligations

Use explicit basis order, endianness, parameter units and phase conventions. Verify unitary operations by U†U=I within justified numerical bounds; channels by the applicable complete positivity and trace-preservation conditions, with separate trace-nonincreasing contracts for conditional operations. Check measurement normalization, outcome labels and conditional states. Global phase equivalence is valid only in contexts where phase is unobservable; controlled application can expose relative phase. Test entanglement using independent joint-state or distribution references rather than marginal probabilities alone. For stabilizer distance verify witness commutation, non-membership in the stabilizer group and weight; exactness additionally requires exclusion of all smaller eligible logical operators. For ZZI and IZZ, ZII commutes with both, is outside their generated group and has weight one; nonidentity weights cannot be smaller. This establishes the small reference case without relying on the tested search. Bounds, cancellation and incomplete search must remain distinct from exact results.

## 12. Cross-domain mathematical contracts

Classical arithmetic: canonical values and documented overflow/rounding. Frontend: precedence, literals and units against source semantics. ZUIR: transformations preserve required mathematical observations and effects. Quantum IR and simulation: gate/channel/measurement semantics, basis and phase. QEC and ZQN: logical witness validity, noise normalization and declared approximation. Scheduling and routing: preserve dependency and resource constraints; cost is not legality. HDL: bit widths, signedness, timing and reset semantics under declared models. AI: tensor shapes, gradients, loss and statistical metrics; finite-difference checks require justified step sizes and differentiability. Distributed: partition/reduction correctness under declared ordering and numeric policy. Hybrid: cross-domain conversion, measurement feedback and error propagation. Backend/ZHAL/ZUR: target capability and realization evidence; simulation is not physical validation. Danga: bind mathematical fixtures to immutable toolchain and dependency identities without owning their mathematical meaning.

## 13. Error propagation and composition

Each stage MUST expose the assumptions under which its error bound applies. Compose errors using a justified bound, not an arbitrary sum or root-sum-square; the latter requires appropriate statistical assumptions. Check units and norms at every boundary. A locally acceptable approximation can violate an end-to-end requirement after amplification. Test cancellation-sensitive pipelines and mixed precision conversions. Record whether the bound is worst-case, probabilistic or empirical. Missing assumptions prevent admission of the composed guarantee.

## 14. Resources, determinism and security

Reference algorithms may be expensive; use small exact cases and scalable independent checks, with explicit configurable work, memory and time budgets. Exhaustion is incomplete evidence, never a pass. Test checked dimension products before allocation. Record actual target, precision, reduction order, seed and relevant environment. No implicit network, external solver, telemetry or private dataset export. Fixtures must be synthetic or authorized and sanitized. Use approved isolated execution for untrusted artifacts. Cancellation must preserve truthful status and release local resources according to their owner; remote cleanup requires confirmation.

## 15. Execution and evidence

A campaign record MUST bind subject digest, source revision, contract revision, oracle identity and version, fixture digest, target, features, toolchain, configuration, seeds, precision, tolerance derivation, budgets, actual observations and disposition. Distinguish passed, failed, incomplete, cancelled, unsupported and not applicable with justification. These are logical evidence categories, not a proposed Rust enum or wire format. Preserve failing inputs and original observations. A test that never executed is not passed. CI must report omitted obligations and invalidate evidence when relevant dependencies or semantics change.

## 16. Integration contracts

| Boundary | Required exchange and acceptance |
|---|---|
| Semantic analysis → numerical owner | Validated operation, types and conversion policy; reject illegal domains before evaluation. |
| Canonical representation → oracle adapter | Lossless conversion or explicit bounded loss; reject unsupported values without truncation. |
| Oracle → comparator | Expected value or relation, precision and uncertainty; reject missing comparison policy. |
| Optimization → verification | Before/after subject identities and required observation relation; reject stale or incomplete evidence. |
| Quantum model → estimator | Basis, sampling protocol, raw counts and assumptions; distinguish estimated counts. |
| Resource manager → test runner | Authorized budgets and cancellation; report exhaustion separately from correctness failure. |
| Target adapter → evidence collector | Actual capabilities, execution conditions and results; never substitute simulated evidence silently. |
| Evidence collector → CI/review | Complete obligation inventory and revision-bound dispositions; mandatory missing evidence blocks admission. |

## 17. Review and maintenance

Reviewers MUST independently inspect the oracle, assumptions, comparator and negative cases. A tolerance increase requires a documented mathematical justification and compatibility review, not a failing CI run. Preserve prior regression cases unless superseded by an approved semantic change with migration evidence. Test reference helpers against known counterexamples. Invalidate affected results after changes to numeric representation, compiler passes, precision policy, sampling procedure, dependency or target. Record known limitations rather than claiming universal correctness.

## 18. Mandatory acceptance scenarios

The following scenarios are required where applicable. Each uses the approved operation contract and explicit fixture budgets; none imposes a universal architectural ceiling.

| ID | Stimulus | Required observation |
|---|---|---|
| M01 | Exact integer addition beyond native width where supported | Exact canonical result, no truncation. |
| M02 | Fixed-width overflow | Contract-defined error or arithmetic behavior. |
| M03 | Negative division and remainder | Approved quotient convention and reconstruction. |
| M04 | Zero divisor | Typed failure, no fabricated value. |
| M05 | Out-of-range conversion | Explicit rejection or documented conversion. |
| M06 | Noninvertible modular element | No fabricated inverse. |
| M07 | Near-zero reference | Justified absolute comparison. |
| M08 | Large finite magnitudes | Overflow-safe comparison. |
| M09 | Unsupported NaN input | Canonical rejection. |
| M10 | Signed zero where observable | Preserve required distinction. |
| M11 | Subnormal boundary | Approved rounding or explicit unsupported result. |
| M12 | Cancellation-sensitive sum | Error within declared bound. |
| M13 | Reordered floating reduction | Preserve required reproducibility or reject transformation. |
| M14 | Mismatched matrix shapes | Reject before invalid indexing. |
| M15 | Known linear system | Residual and promised forward accuracy satisfied. |
| M16 | Ill-conditioned system | No accuracy claim from residual alone. |
| M17 | Singular system | Contract-defined singular disposition. |
| M18 | Repeated eigenvalue | Compare valid invariant subspace. |
| M19 | Iterative stagnation | Not reported as convergence. |
| M20 | Exhausted iteration budget | Incomplete or resource-limited result. |
| M21 | Zero statistical samples | Typed rejection. |
| M22 | Heavy count exceeds sample count | Typed rejection. |
| M23 | Reconstructed probability count | Exact-count flag remains false. |
| M24 | Wilson endpoint k=0 or k=n | Independent reference interval agreement. |
| M25 | One-sided versus two-sided confidence | Correct quantile for declared method. |
| M26 | Correlated observations | No unsupported independence claim. |
| M27 | Threshold equality | Strict or inclusive comparison follows protocol. |
| M28 | Known unitary | Correct basis and unitarity check. |
| M29 | Invalid channel | Reject according to channel contract. |
| M30 | Bell-state measurement | Correct joint correlations, not only marginals. |
| M31 | Controlled phase transformation | Detect observable relative-phase change. |
| M32 | ZZI/IZZ distance reference | Exact distance one and valid witness. |
| M33 | Incomplete distance search | No exact-distance claim without exclusion evidence. |
| M34 | HDL signed-width boundary | Correct documented bit semantics. |
| M35 | Smooth gradient reference | Agreement within derived finite-difference error. |
| M36 | Distributed partition reduction | Required mathematical and ordering semantics preserved. |
| M37 | Hybrid conversion chain | End-to-end error budget respected. |
| M38 | Dimension product overflow | Reject before allocation. |
| M39 | Cancellation during reference computation | Incomplete evidence, truthful cleanup. |
| M40 | Changed oracle or subject digest | Prior evidence invalidated. |

## 19. Completion gates

A mathematical test contribution is complete only when its owning contract is identified, reference provenance is recorded, comparisons are justified, applicable negative and boundary cases execute, failures are preserved, resource behavior is tested, and integration evidence is reviewed. Mandatory obligations cannot be waived by aggregate pass percentage. Formal proof obligations remain separate. Documentation completion does not establish executable test completion or production readiness.

## 20. Outstanding decisions and final declaration

The shared oracle infrastructure, approved precision libraries, target matrix, statistical campaign policy, persistent evidence schema and retention policy require separate approval. No dependency, fixed global tolerance, universal sample count or architectural ceiling is introduced by this document. Existing repository tests were inspected, not executed. All implementation must preserve canonical ownership, Safe Rust, explicit resource management and POCO-REAF. Mathematical correctness claims MUST remain limited to the verified property, assumptions, domain and evidence.
