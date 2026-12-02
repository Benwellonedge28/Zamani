# Zamani Mathematical Correctness Specification

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Document | CONTRIBUTION/verification/mathematical_correctness.md |
| Status | Proposed normative specification; pending owner acceptance |
| Governing authority | ../../AGENTS.md |
| Parent | [Verification](README.md) |
| Baseline inspected | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Applicability | All present and future computational domains |

MUST and MUST NOT express mandatory obligations; SHOULD requires a recorded justification for deviation. This document does not authorize implementation, dependency installation, changes to language semantics, or exceptions to Safe Rust.

## 2. Purpose and ownership

Mathematical correctness means satisfying a specified mathematical relation over an explicitly defined domain under stated assumptions. Representational correctness, algorithm correctness, numerical accuracy, statistical validity and physical model adequacy are separate obligations. A correct formula is not evidence that its implementation is correct; a correct implementation of an inadequate model is not evidence that the model describes reality.

The relevant semantic authority owns meaning; the mathematical algorithm owner owns its implementation and operation-specific errors; verification owns evidence assessment; resource authorities own admission and accounting. No new universal numerical representation, solver registry or duplicate IR is established here.

## 3. Repository-grounded authority

| Inspected source | Binding integration consequence |
|---|---|
| `AGENTS.md` §51 | State property, model and assumptions; distinguish partial and verified states. |
| `src/classical/numeric/mod.rs` | Compose arithmetic, elementary, linear_algebra, statistics and reproducibility without flattening their error APIs. |
| `src/quantum/error_correction/distance.rs` | Preserve exact/lower/upper/unverified/resource-limited/cancelled distinctions. |
| `src/quantum/benchmarking/volume_estimator.rs` | Separate pure statistical calculation from experiment orchestration. |

The numerical facade identifies `crate::quantum::ir::classical::{float,integer}` as canonical numeric representation owners and `crate::classical::collections` as collection owner. Reuse their contracts; verify actual APIs before implementation. The inspected distance module uses optional invocation budgets, intersects local options with QecLimits and separates verification work from decoding work. Its `is_verified` includes bounds: callers requiring exactness must use `is_exact` and inspect applicable evidence. The volume estimator declares a two-sided Wilson interval and a separate one-sided confidence constant. Substituting that constant into a two-sided method does not implement a one-sided bound at the same nominal level. Its confidence restrictions and unit-interval epsilon require separately justified support-domain and rounding policies, not universal mathematical limits. These are static observations, not executed test results.

## 4. Mathematical operation contract

Before implementation, identify: canonical operation and version; input/output mathematical sets; representation and units; admissible domain; exact relation or objective; assumptions; exceptional cases; rounding and conversion semantics; observable effects; required error metric and bound; termination conditions; complexity and resource model; verification method; evidence identity; responsible authority. An empty or unknown assumption list MUST NOT silently mean all assumptions are satisfied.

For deterministic operation f, specify the relation R(x,y) that makes y acceptable for admissible x. For a stochastic operation specify an output distribution or permitted family of distributions, the random-source contract and relevant dependence. For an iterative method specify state transition, invariant, stopping criterion and required posterior certificate. For an optimization problem distinguish feasibility, objective value, optimality and certificate of gap. For physical models specify calibration scope, units, uncertainty and validity range.

## 5. Exact arithmetic and representation

The canonical numeric type controls width, sign, overflow, conversion and exceptional values. Arbitrary precision MUST be distinguished from unlimited resources. Fixed-width arithmetic MUST obey its declared checked, wrapping or saturating semantics; do not substitute one for another. Size and index calculations MUST use checked arithmetic irrespective of arithmetic semantics of user values. Narrowing conversions require representability checks or expressly specified rounding/truncation. Division must define quotient and remainder for negative operands and divisor zero; where Euclidean division is promised, test a=bq+r with 0<=r<|b|. Rational normalization requires nonzero denominator, canonical sign and gcd reduction where canonical form is specified. Modular inversion requires coprimality or an explicit failure. Symbolic equality cannot be inferred from identical printing; undecidable or unsupported equality remains unresolved.

Exact operations MUST NOT route through floating point as an undocumented shortcut. Integer-to-float conversion may lose information; document that loss and reject it when exactness is required. Test boundary values, zero, signs, conversion limits, and independently generated large operands. Do not allocate dense buffers proportional to the numerical value of a symbolic dimension before admission.

## 6. Floating-point and elementary functions

State format, rounding mode, treatment of subnormals, signed zero, infinities and NaNs, applicable exception semantics, fused operations and evaluation order. Do not assume IEEE behavior for a canonical type that excludes some values. Define supported function domain and branch conventions, including complex branch cuts. Distinguish overflow, underflow, domain violation and loss of accuracy. A non-finite result cannot be silently converted into zero or a valid finite value. A stable algorithm SHOULD avoid avoidable cancellation, overflow and underflow through scaling and algebraic reformulation only when semantics permit.

For a finite reference r and candidate y, a mixed bound may be |y-r| <= atol + rtol*|r|, provided the contract supplies the units and nonnegative tolerances. This example is not a universal comparison rule. Relative error alone is undefined at zero; ULP error requires an identified representation and special-value rules. Tolerance MUST NOT mask invalid shape, sign, dimension, NaN, authorization or domain errors. Never select tolerances retrospectively to pass failing tests. Reference uncertainty consumes the error allowance; compare against rigorous reference enclosures when claims require rigorous bounds.

## 7. Conditioning, stability and error propagation

Separate problem conditioning (sensitivity to input perturbation) from algorithm stability (sensitivity introduced by evaluation). State whether a bound is forward, backward, componentwise or normwise. A small residual is not necessarily small forward error for ill-conditioned problems. If bounds use local derivatives or Lipschitz constants, establish their validity over the relevant input range. For composed maps with verified error bounds e_i and downstream Lipschitz factors L_i, a permissible recurrence is E_i <= L_i E_(i-1)+e_i; if the factors cannot be justified, report the total bound as unknown rather than assuming one. Include representation, approximation, discretization, truncation and measurement uncertainty separately. Correlated uncertainties MUST NOT be combined as independent solely for convenience.

## 8. Linear algebra and tensor operations

Validate ranks, shapes, axis ordering, broadcasting, strides, layouts, index arithmetic and element types through canonical owners. Physical layout changes cannot change logical indexing. Distinguish inner product conjugation, transpose and adjoint. Specify norm convention and matrix multiplication order. For Ax=b report residual and any condition-dependent error guarantee separately; singular and rank-deficient systems require declared handling. Pivoting, ordering and tie breaking must obey deterministic policy when required. Eigenpairs require residual verification and, where relevant, orthogonality and multiplicity checks; a residual alone does not certify all eigenvalues were found. Decompositions must verify reconstruction and structural properties. Sparse formats must define duplicate and zero-entry semantics; do not unconditionally densify. Tensor contractions require explicit axes and permitted reassociation. Empty dimensions and zero-sized operations follow canonical semantics, not invented prohibitions.

## 9. Iterative algorithms and optimization

Specify initial state, feasible domain, transition, invariant, norm, convergence assumptions, stopping rule and maximum permitted error. Distinguish converged, feasible-but-not-optimal, iteration/resource-limited, divergent, infeasible, cancelled and unknown outcomes. A small update is not proof of convergence; stagnation must be identified. A local stationary point is not a certified global optimum. A feasible primal witness and a sound lower bound for minimization may certify an optimality gap; neither alone proves optimality. Bound direction must reverse for maximization as appropriate. A heuristic estimate must not be labeled a certified bound. Search pruning must preserve completeness under stated assumptions. A cancelled iteration must not publish partially updated state as a converged result. Checkpointing must preserve algorithm version, state, input identity, precision and relevant random state.

## 10. Probability and statistical inference

Define sample space, random variable, measure, sampling unit, dependence, weighting, missing observations and estimand. Probabilities must lie in [0,1]; normalized discrete distributions must sum to one within a justified representation bound. Do not silently normalize invalid input unless the operation explicitly specifies normalization. Distinguish empirical frequency, model probability, estimate, confidence interval, prediction interval and posterior probability. A frequentist confidence level describes procedure coverage, not a posterior probability for a realized interval. Record sample counts, exclusions, failed runs, sampling method, stopping rule and uncertainty. Repeated testing, adaptive stopping and multiple comparisons require a method valid for that design. Dependence between shots or batches invalidates naive independent-binomial inference unless justified. Randomness must be injected through the appropriate owner; replayable seeds are not cryptographic randomness or guarantees of cross-platform identical results.

For the inspected QV estimator, preserve the declared strict lower-bound > threshold criterion. With n>0, p=k/n, and z the appropriate normal quantile, Wilson endpoints are (p+z²/(2n) ± z sqrt(p(1-p)/n+z²/(4n²)))/(1+z²/n). Two-sided confidence 1-alpha uses quantile 1-alpha/2; a one-sided lower bound uses 1-alpha. Validate counts and quantile support before evaluation. A zero-sample result is not zero measured success probability. The mathematical estimator alone cannot establish that circuit generation, device execution or sampling satisfies the protocol. Informative statistical reference: NIST Engineering Statistics Handbook, https://www.itl.nist.gov/div898/handbook/prc/section2/prc241.htm . No external runtime dependency is implied.

## 11. Quantum mathematical correctness

Use canonical quantum IR and domain mathematical owners. For declared pure states establish normalization; for density operators establish Hermiticity, trace one and positive semidefiniteness with a justified exact or approximate method. A unitary operation must satisfy U†U=I; approximate unitarity must state norm and error. Channel validity requires the appropriate complete positivity and trace-preservation contract; for Kraus trace-preserving channels verify sum K†K=I and dimensions. Trace-nonincreasing instruments must not be rejected merely because a single outcome is not trace preserving. Measurement probabilities and conditional post-measurement states must follow the declared instrument, including zero-probability outcomes. Global phase equivalence is contextual; controlled application can make a formerly global phase observable. Noise-free simulation agreement is not evidence of actual device fidelity. Approximation of amplitudes or channels needs an authorized error metric and composition rule.

For stabilizer-code distance, use the phase-quotiented Pauli interpretation appropriate to the stabilizer model, with nontrivial logical operators in the normalizer outside the stabilizer. Validate code assumptions and treatment of codes without logical degrees of freedom. A witness of weight w establishes an upper bound; exhaustive exclusion below w establishes a lower bound of w. Exactness requires both or an independently sound proof of minimality. A search budget exhausted without a witness is not evidence of infeasibility. Preserve bounded evidence already established, without converting cancellation or resource limitation into exact success. Decoder performance does not itself prove code distance or fault tolerance.

## 12. Other domains and cross-domain contracts

| Domain | Required mathematical obligations |
|---|---|
| Classical | Exact/rounded arithmetic and observable exceptions |
| AI/ML | Objective, gradients, estimator assumptions, precision and declared evaluation metrics; finite-difference checks do not prove all gradients |
| HDL | Bit widths, signedness, clock/reset semantics, four-state behavior where specified, temporal and combinational equivalence |
| Distributed | Valid aggregation, duplicate handling, ordering, consistency and failure model |
| Hybrid | Explicit conversions and propagation of classical/quantum uncertainty |
| Embedded/accelerator | Quantization, scaling, saturation, units and target arithmetic behavior |
| Cryptographic | Algorithm-specific mathematical assumptions, valid domains and independent security obligations |
| Future | Registered semantic and verification contracts; unknown mandatory obligations block acceptance |

A mathematical result cannot grant permissions, establish target capacity or waive isolation. Hardware-specific approximations must preserve required semantic guarantees. If target capabilities are insufficient, report explicit inability or use an expressly permitted alternative; never silently lower precision.

## 13. Resource management and scalability

Derive resource estimates from actual input dimensions and algorithm representation using checked arithmetic; account for intermediates, scratch, reference calculations, certificates and diagnostics. Admit and reserve through the existing resource authority before expensive expansion. Bound actual work rather than just declared sizes. An omitted optional budget does not imply unlimited capacity. Distinguish mathematical constants (e.g. probability bounds), protocol thresholds, representational limits and operational policies. Every numerical support restriction requires a documented reason, scope and alternative or explicit unsupported result. Fixed benchmark parameters are not universal language limits. Use sparse, streaming, blocked or symbolic methods where sound; report complexity and worst-case behavior, including exponential exact searches. Cancellation must be cooperatively observable; a timeout does not prove an external computation has stopped. Release resources exactly once and reconcile uncertain external effects.

## 14. Reproducibility and concurrency

Specify whether the requirement is bitwise identity, deterministic ordering, bounded numerical agreement or statistical reproducibility. Record implementation version, numeric environment, rounding, reduction tree, target, configuration, seeds and data revisions as applicable. Floating addition is not generally associative; parallel reduction needs a fixed order or an authorized bounded-error policy. Compensated summation improves certain errors but is not an automatic proof of exactness. Use immutable input snapshots and deterministic partitions where required. Concurrent workers must not mutate shared mathematical state without the owning synchronization contract. Merge only compatible partial results; reject duplicate partitions and missing coverage. Cancellation and resumption must not duplicate samples or silently omit work. Preserve stable diagnostic codes independently of completion order.

## 15. Verification methods and independent oracles

Choose methods proportional to claims: algebraic derivation, inductive proof, rigorous interval arithmetic, exact reference computation, exhaustive finite enumeration, property testing, differential testing or statistical experiments. Tests support only tested properties and inputs; finite samples do not prove universal correctness. A reference implementation must not merely invoke the same algorithm under test. Record reference precision, rounding, algorithm and uncertainty. Verify interval enclosure with outward rounding or other sound error bounds. Numerical derivative tests must account for truncation and roundoff. Construct adversarial inputs near singularities, branch cuts, cancellation points and representation limits. Metamorphic relations must be valid under the declared arithmetic, not blindly imported from real-number algebra. Validate proof assumptions, solver scope and certificate checking according to [formal verification](formal_verification.md).

## 16. Integration and implementation order

| Authority | Consumer obligation |
|---|---|
| Canonical semantic model and IR | Supply operation meaning and legal conversions |
| Canonical numeric/collection owners | Supply representations and shape contracts |
| Mathematical algorithm owner | Supply checked result, error and method metadata |
| QEC stabilizer owner | Supply membership predicates and code assumptions |
| Benchmark protocol | Supply sampling design and counts to estimator |
| Resource/cancellation authority | Admit work and report exhaustion/cancellation |
| Verification/evidence owners | Assess claims, bind evidence and invalidate stale results |
| Backend/runtime | Establish actual target support and preserve semantics |

Implement independent mathematical definitions and operation-specific contracts first, then checked primitive algorithms, independent reference fixtures, property and boundary tests, composition and error propagation, target adapters, and integration gates. Each source file requires its own approved contract; this handbook does not invent module paths or require a new shared numeric error type. Existing public APIs must be preserved or migrated through approved compatibility procedures. Never implement grammar, target discovery or physical resource allocation inside a pure mathematical kernel.

## 17. Evidence and failure disposition

A proposed evidence record contains operation identity/version, input snapshot digest, domain and assumptions, representation, method/version, observed result, claimed property, metric and bound, reference identity, coverage, termination reason, resource usage, diagnostic codes and reviewer disposition. Bind all evidence to exact relevant revisions and policies; invalidate it when any dependency changes unless preservation is established. Exact, certified bounded, approximate, empirical, disproved, incomplete, unsupported and not-run claims must be distinguishable. These are conceptual dispositions, not proposed replacements for existing Rust enums. A known violation remains a violation even when other checks are incomplete. A successful numerical return or empty diagnostic list does not establish required coverage. No secrets or private input should enter unrestricted logs or evidence exports; use approved redaction and local processing, and authorize external proof tools separately. Evidence authenticity does not establish mathematical soundness.

## 18. Mandatory acceptance scenarios

| ID | Scenario | Required observation |
|---|---|---|
| M01 | Exact integer beyond float precision | Exact result or explicit unsupported representation; no silent rounding |
| M02 | Checked arithmetic overflow | Structured failure, no wrapped result |
| M03 | Declared wrapping arithmetic | Correct modular result |
| M04 | Negative Euclidean division | Specified quotient/remainder identity |
| M05 | Zero divisor | Defined exceptional outcome |
| M06 | Noninvertible modular element | No fabricated inverse |
| M07 | Invalid narrowing | Explicit conversion disposition |
| M08 | Signed zero | Declared observation preserved |
| M09 | Nonfinite input | Canonical semantics or explicit rejection |
| M10 | Near-zero reference | Justified absolute bound used |
| M11 | Catastrophic cancellation | Error measured against independent reference |
| M12 | Ill-conditioned linear solve | Residual not promoted to forward guarantee |
| M13 | Singular matrix | Declared singular handling |
| M14 | Complex inner product | Correct conjugation |
| M15 | Incompatible tensor axes | Rejected before computation |
| M16 | Sparse duplicate entries | Declared duplicate semantics |
| M17 | Dimension product overflow | Rejected before allocation |
| M18 | Zero-sized shape | Canonical semantics preserved |
| M19 | Stagnating iteration | No unsupported convergence claim |
| M20 | Local optimum | No unsupported global-optimality claim |
| M21 | Budget-limited search | Partial evidence and termination reason |
| M22 | Cancelled iteration | No converged-success status |
| M23 | Zero samples | No fabricated probability |
| M24 | Count exceeds trials | Structured invalid-input failure |
| M25 | One/two-sided Wilson comparison | Correct quantile for declared convention |
| M26 | QV bound equals threshold | Does not pass strict criterion |
| M27 | Correlated samples | Appropriate dependence model or incomplete inference |
| M28 | Invalid probability normalization | Rejected or explicitly authorized normalization |
| M29 | Nonunitary matrix declared unitary | Verification failure or justified bounded disposition |
| M30 | Nonpositive density operator | Invalid or unresolved positivity, never silently valid |
| M31 | Zero-probability measurement | No fabricated conditional state |
| M32 | Controlled phase transformation | Observable relative phase preserved |
| M33 | QEC witness without minimality | Upper bound only |
| M34 | Exhaustive lower-weight exclusion | Correct lower bound |
| M35 | QEC exact witness plus exclusion | Exact claim only with validated assumptions |
| M36 | Parallel reduction order change | Required deterministic or numerical contract preserved |
| M37 | Duplicate distributed partition | Duplicate rejected or explicitly reconciled |
| M38 | Changed input or numeric policy | Prior evidence invalidated |
| M39 | Reference uncertainty exceeds allowance | Incomplete or failed verification |
| M40 | Unsupported target precision | Explicit inability or authorized alternative |
| M41 | External verification denied | No unauthorized export or execution |
| M42 | Empty verification coverage | No complete correctness claim |

These are required test specifications, not executed results. Each applicable scenario needs concrete fixtures, expected typed outcomes and reproducible evidence in its owning component. Nonapplicability requires a reason and reviewer acceptance.

## 19. Review and completion gates

Before implementation, review semantic authority, model assumptions, error metric, operation domains, resource complexity, reference method and failure taxonomy. Before integration, establish boundary and adversarial tests, applicable proof obligations, reproducibility policy, compatibility and evidence completeness. Before acceptance, verify all mandatory obligations against exact artifact identity; unresolved required claims block acceptance. Tests and benchmarks cannot substitute for a required formal proof. Independent reviewers must be able to reproduce or check the evidence without access to unauthorized data. Record commands actually executed, tool versions and failures. No placeholder algorithms, arbitrary ceilings, fabricated results or silent fallback. Regression review must include changed assumptions and numeric policies, not just changed source files.

## 20. Open decisions and final declaration

Owner approval is required for persistent evidence schema, relation/metric identities, component-specific numerical error budgets, supported reference methods, aggregate uncertainty policies and any public API migration. The inspected estimator's confidence-domain limits and epsilon require targeted review; no change is authorized by this document. Concrete QEC proof methods beyond inspected declarations require separate validation of implementations. Relevant repository excerpts were inspected; this is not a whole-repository audit or executable verification report.

Related handbook authorities: [invariants](invariants.md), [semantic equivalence](semantic_equivalence.md), [formal verification](formal_verification.md), [verification overview](README.md), ../implementation/no_hardcoded_limits.md and ../components/quantum/error_correction.md. Planned proof_requirements.md and verification_evidence.md must refine, not duplicate, their respective responsibilities. Maintain this document when authoritative semantics change, using approved governance procedures. Mathematical correctness is a scoped, evidence-supported claim, never an unconditional promise of universal correctness.
