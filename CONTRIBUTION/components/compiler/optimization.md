# Zamani — Compiler Optimization

## 1. Document identification

| Property | Value |
|---|---|
| Document | Compiler Optimization |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/components/compiler/optimization.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/components/compiler/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Improve measurable objectives while preserving required semantics.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve root and nested AGENTS.md, owner authorization, approved decisions and component contracts before work. Report conflicts and unresolved interfaces. This document does not authorize source changes.

---

## 5. Pass contracts

Declare preconditions, preserved analyses, invalidated analyses, transformations and postconditions. Recompute invalidated analyses before reuse.

---

## 6. Correctness

Respect effects, aliasing, numerical contracts, control flow and capability requirements. Approximate transformations require explicit authorization and error bounds.

---

## 7. Planning

Select passes through configured objectives and target capabilities; account for work, memory and cancellation. Record pass order and provenance.

---

## 8. Verification

Compare original and transformed behavior under declared equivalence, test adversarial inputs and verify IR after transformations at required boundaries.

## 9. Integration and evidence

Record the pinned revision, applicable file contracts, producer and consumer interfaces, dependency order and verification outcomes. Preserve Safe Rust, POCO-REAF and configurable or negotiated resource budgets. Report unavailable evidence.

## 10. Prohibited practices

Do not invent repository interfaces, conceal unsupported behavior, bypass verification or introduce arbitrary architectural ceilings. Do not treat planned functionality as implemented.

## 11. Acceptance and maintenance

Review each requirement against approved component designs and map it to inspection, tests or proof. Record unresolved decisions before implementation. Update through the governance amendment process when contracts change.

---

## 12. Repository-specific authority and ownership

The compiler coordinates optimization; it does not own source meaning or replace domain IRs. The following register records inspected declarations at revision `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. It is not evidence that the declared implementations compile.

| Authority | Contribution obligation |
|---|---|
| Root AGENTS.md | Never bypass IR verification; performance claims require evidence. Quantum transformations require an approved equivalence model. |
| src/compiler/mod.rs | Coordinate verified compilation, analysis, transformations, optimization, feasibility, lowering and artifact validation. |
| src/zuir/pass/mod.rs | Preserve canonical contracts, deterministic policy, invalidation, registry and manager boundaries. |
| src/zuir/transform/mod.rs | Keep canonicalization, simplification, inlining, control-flow transformation and legalization in their owning modules. |
| src/quantum/optimization/mod.rs | Optimize canonical logical quantum IR; do not own routing, scheduling, hardware, QEC or execution. |

Resolve nested instructions and authoritative specifications before implementation. Grammar syntax does not authorize a rewrite. Source semantic contracts and canonical IR operation definitions establish meaning. The compiler may coordinate target-aware planning, but an optimizer cannot claim physical feasibility from a logical cost estimate.

The inspected pass facade documents duplicate pass contracts in manager.rs and contracts.rs and registry imports from manager. Treat this as a migration blocker; verify actual definitions and consumers before changing them. New consumers must use the canonical contract owner, not introduce a third representation. Legacy aliases require explicit compatibility and removal criteria. The quantum optimization facade documents an older physical source path for QubitId; verify the actual module declaration and canonical re-export rather than creating a duplicate identity. These are source-document observations, not independently reproduced build failures.

## 13. Mandatory optimization file contract

Before implementing any optimization file, record the exact path, governing instructions, owner, approved design, status, dependencies and consumers. Each file contract MUST identify:

| Contract element | Required specification |
|---|---|
| Representation | Exact canonical input/output types, versions and dialects; no substitute IR. |
| Applicability | Supported operation schemas, preconditions, required analyses, extension and target assumptions. |
| Transformation | Match conditions, replacement construction, traversal order, identity/provenance handling and termination argument. |
| Correctness | Equivalence relation, observable behavior, numerical assumptions, proof obligations and counterexamples. |
| State | Mutation ownership, transaction boundary, rollback, analysis invalidation and publication rules. |
| Resources | Work accounting units, memory admission, configurable limits, cancellation checkpoints and failure outcomes. |
| Objective | Metric units, direction, baseline, uncertainty, tie-breaking and acceptance policy. |
| Integration | Exact verified imports, signatures, caller obligations, downstream validation and compatibility. |
| Evidence | Positive, negative, boundary, property, regression and integration tests with independent oracles. |

Document private helpers and public interfaces separately. No guessed signature may be presented as an existing API. A missing contract is a blocker to implementation, not permission to invent one. Use Safe Rust; do not weaken crate-level safety or lint policy to admit a pass.

## 14. Semantic preservation and legality

A rewrite is admissible only if the applicable equivalence model establishes that all required observable behavior remains within the approved source and IR contracts. Define the input domain and assumptions before claiming equivalence. Structural validity alone is insufficient.

Preserve value and type relationships, SSA dominance, use-def chains, control-flow edges, symbol resolution, termination behavior where observable, error behavior, ownership, linear and affine constraints, effects, synchronization, capability requirements and resource contracts. Preserve relevant provenance and extension metadata. Never infer purity from an operation name, absence of an effect annotation, or lack of a registered analysis. Unknown effects require conservative handling or explicit rejection.

For example, eliminating an unused result does not authorize eliminating the operation that produced it. A measurement, volatile access, externally visible communication, potentially trapping operation or resource release may have observable behavior independent of its result. Reordering independent-looking instructions requires proof that aliasing, effects, exceptions, ordering and synchronization permit the change.

Numerical transformations must honor the declared arithmetic model: overflow, rounding, precision, NaN, signed zero, exceptional values and evaluation order where relevant. Algebraic identities over mathematical real numbers do not automatically hold for finite-precision arithmetic. Constant folding must use the language's semantics, not accidental host arithmetic behavior. Approximation is permitted only under an explicit approved contract identifying the error metric, bound, composition rule and required confidence or proof. Do not silently convert an exact requirement into a preference.

## 15. Pass lifecycle and dependency management

The following lifecycle is a contribution requirement, not a claim of existing API signatures:

```text
admit verified input and immutable configuration
  -> resolve pass descriptors and required analyses
  -> validate dependencies, applicability and determinism policy
  -> reserve operational resources
  -> execute within declared mutation boundary
  -> validate candidate and equivalence obligations
  -> invalidate or refresh dependent analysis facts
  -> commit verified result and record provenance
  -> release resources and report outcome
```

Pass registration must validate identity, descriptor and compatibility before modifying the registry. Pipeline planning must reject missing dependencies, ambiguous identities and dependency cycles unless an explicitly defined iterative algorithm owns the cycle. Registration order is not proof of dependency order. Determinism assessment must not reorder a pipeline implicitly. Reordering requires explicit dependency and effect evidence.

Each pass declares whether it is read-only, mutating, iterative, target-dependent or nondeterministic. These classifications are descriptive requirements; use actual canonical contract types rather than inventing enums. Record prerequisites, provided facts, invalidated facts and preserved invariants. Pass outcomes must distinguish unchanged, changed, unsupported, resource-limited, cancelled and failed work as supported by the canonical result contract. An unchanged result is not evidence that a pass executed successfully if it was never admitted.

## 16. Analysis ownership and invalidation

Analysis facts must be tied to the exact IR revision, relevant configuration, dialect semantics and dependency snapshot. A fact established for an earlier program cannot be reused merely because a node ID survived a rewrite. Record the scope of each fact and its dependency set. Mutation of a block can invalidate function-wide dominance, liveness, alias, effect or resource facts.

Preservation declarations require justification. If preservation cannot be established, invalidate conservatively. Invalidation policy computes affected facts; the manager owns mutation of analysis state, consistent with the inspected pass facade. Do not allow a transform to independently maintain a competing global cache. Transitive invalidation must reach dependent facts before their next consumer executes.

Incremental reuse requires evidence that all relevant dependencies are unchanged. Cache keys must distinguish semantic versions, operation schemas, pass configuration, target assumptions and input fingerprints. Cache hits must not bypass required verification. A cancelled or failed analysis cannot publish partial facts as complete. Test both over-invalidation (performance impact) and under-invalidation (correctness defect), prioritizing correctness.

## 17. Transaction, cancellation and publication

Each pass must specify whether a rewrite, batch or entire pass is atomic. If earlier verified rewrites may survive a later failure, the result must identify the committed prefix and its validity; it must not claim completion of the original pipeline. If rollback is required, reserve its resources and define what happens when rollback itself fails. Never expose a structurally inconsistent candidate to downstream consumers.

Cancellation is cooperative and checked at bounded work intervals justified by the algorithm and policy. A cancellation request is not proof that work has stopped. Stop publishing new results after the cancellation boundary, release reservations, and preserve the last verified state only when its contract permits reuse. Infrastructure failures remain distinct from unsupported transformations and invalid input. Do not suppress verification errors to return an apparently optimized artifact.

## 18. Cost models and multi-objective planning

A cost model is a prediction or measurement contract, not semantic authority. Define metric units, direction, scope, baseline, estimator version, assumptions and uncertainty. Distinguish estimated from measured values. Compare candidates under the same workload and conditions. Unknown cost is not zero cost. Incomparable units must not be added without an approved normalization and weighting policy.

Hard requirements are feasibility constraints; preferences rank feasible alternatives. A weighted objective cannot override a mandatory constraint. For multi-objective optimization, specify Pareto dominance, tie-breaking and selection policy. Keep objective weights and target profiles configurable. Record why a candidate was rejected, including infeasibility, unsupported semantics, uncertain benefit or exhausted resources.

A pass that increases a local cost may be admissible when a declared global objective improves and all constraints remain satisfied. Conversely, reduced operation count alone does not prove faster execution. Benchmark end-to-end behavior when making end-to-end claims. Report regressions, variance, resource consumption and verification cost, not just the best observed result.

## 19. Domain-specific and heterogeneous correctness

| Domain | Required preservation considerations |
|---|---|
| Classical | Arithmetic, aliasing, memory effects, traps, ownership, control flow and synchronization. |
| Quantum | Approved unitary/channel/instrument equivalence as applicable, measurement outcomes, reset, classical feedback, logical resource identity and phase observability. |
| HDL | Clock/reset semantics, signal dependencies, sequential behavior, timing contracts and observable interface behavior. |
| AI/tensor | Shape and layout contracts, precision, accumulation order, randomness, state updates and approved approximation. |
| Distributed | Communication ordering, failure assumptions, consistency, synchronization and externally visible effects. |
| Hybrid | Cross-domain dependencies, transfer effects, measurement feedback, capability constraints and boundary provenance. |

Quantum equivalence must specify whether global phase is unobservable in the actual context; controlled operations can make a phase difference observable. Measurement-bearing programs require an appropriate instrument or observable distribution contract, not merely unitary matrix comparison. Sampling evidence alone cannot establish exact equivalence. Noise-aware objectives must consume authorized noise models without redefining logical semantics. Routing, physical scheduling and QEC remain owned by their respective subsystems.

Cross-domain transformations must establish compatibility at every affected interface. Do not assume that a classical optimization law applies to quantum resources, HDL signals or distributed operations. Unknown dialect operations must be preserved safely or rejected; do not delete or reinterpret them based on a string name.

## 20. Resource-aware algorithms and scalability

No arbitrary universal maximum on passes, operations, qubits, tensor dimensions, nodes or devices is permitted. Explicit budgets may govern work units, memory, time, rewrite attempts, analysis storage, search frontier, e-graph growth, verification and output size. Define units, scope, admission, accounting, exhaustion and release. An absent budget is not infinite memory or time. Representation overflow must be detected with checked arithmetic.

Iterative simplification needs a termination argument or an explicit bounded search policy. Detect rewrite cycles or lack of progress; never claim a fixed point merely because a budget expired. E-graph saturation must distinguish completed saturation from truncated exploration. Extraction must preserve legality and verify the chosen result independently of cost. Exponential search and dense quantum verification require explicit resource admission; do not silently replace exact verification with a heuristic.

Use sparse, incremental, partitioned or streaming techniques where the algorithm and correctness contract permit. Partition boundaries must preserve cross-partition dependencies and effects. Parallel execution requires deterministic merge or an explicitly approved nondeterminism policy, isolated mutable state, bounded queues and cancellation propagation. Avoid unbounded recursion on untrusted IR. Document worst-case complexity and realistic memory behavior; scalability claims require measurements or mathematical evidence.

## 21. Independent-file-first integration order

The following is a dependency-driven contribution sequence, not a mandate to create new files. Inspect the actual dependency graph and nested instructions before selecting a file.

1. Freeze canonical pass identities, descriptors, errors and result contracts.
2. Establish configuration, limits, objective units and immutable context contracts.
3. Establish analysis fact identities, dependency and invalidation contracts.
4. Implement independently testable legality predicates and rewrite rules.
5. Implement analysis algorithms and verified construction helpers.
6. Implement local transformations and domain adapters using canonical types.
7. Integrate registry, planner and manager after their dependencies are verified.
8. Integrate verification, provenance, cancellation and resource accounting.
9. Register public facades and run integration and compatibility suites.

Do not freeze a foundational file with unresolved consumers or rely on future edits to supply missing invariants. Do not modify unrelated files merely to make a test pass. Resolve the documented manager/registry migration through an authorized compatibility plan, not a silent alias substitution.

## 22. Verification and acceptance matrix

Every applicable scenario requires an executable test or justified proof with an independent oracle. The identifiers below are handbook evidence labels, not runtime limits or error codes.

| ID | Scenario | Required result |
|---|---|---|
| OPT01 | Malformed input IR | Reject before transformation. |
| OPT02 | Missing required analysis | Compute through authorized path or reject. |
| OPT03 | Duplicate pass identity | Registry unchanged; structured failure. |
| OPT04 | Cyclic pass dependencies | Explicit cycle outcome. |
| OPT05 | Unknown operation | Preserve safely or reject. |
| OPT06 | Unused effectful result | Observable effect retained. |
| OPT07 | Aliasing memory accesses | No unauthorized reordering. |
| OPT08 | Overflow and floating-point edge cases | Declared arithmetic preserved. |
| OPT09 | Invalid SSA replacement | Verification rejects candidate. |
| OPT10 | Control-flow rewrite | Dominance and successor invariants preserved. |
| OPT11 | Linear resource duplication | Reject candidate. |
| OPT12 | Stale analysis after mutation | Invalidate before reuse. |
| OPT13 | Transitive cache dependency change | Dependent facts invalidated. |
| OPT14 | Exact quantum rewrite | Approved equivalence established. |
| OPT15 | Controlled phase-sensitive operation | Observable phase preserved. |
| OPT16 | Measurement and feedback | Instrument/feedback semantics preserved. |
| OPT17 | HDL sequential transformation | Timing and state contract preserved. |
| OPT18 | Distributed effect ordering | Required ordering retained. |
| OPT19 | Approximation without permission | Reject. |
| OPT20 | Conflicting objective and hard requirement | Hard requirement prevails. |
| OPT21 | Search budget exhaustion | Explicit incomplete outcome; no false fixed point. |
| OPT22 | Cancellation during mutation | Declared transaction policy honored. |
| OPT23 | Verification failure after rewrite | Invalid candidate not published. |
| OPT24 | Repeated identical pipeline | Deterministic outcome under declared policy. |
| OPT25 | Parallel partition boundary | Cross-partition dependencies preserved. |
| OPT26 | Large adversarial workload | Resource policy enforced without silent truncation. |
| OPT27 | Legacy contract migration | Canonical type identity and consumer compatibility verified. |
| OPT28 | Claimed performance improvement | Reproducible baseline, correctness oracle and uncertainty evidence. |

Acceptance requires a pinned revision, resolved authority chain, complete file contracts, verified canonical dependencies, explicit equivalence model, resource policy, passing applicable tests, documented failure behavior and evidence for performance claims. Reject any contribution that weakens verification, silently drops semantics, creates duplicate IR or pass identities, conceals incomplete work or treats a target estimate as a guarantee. Review documentation and executable evidence separately. No module declaration, test source, or handbook revision establishes that tests passed.

This contribution procedure remains proposed until authorized governance review. It does not authorize implementation, migration, dependency changes or repository writes. Maintain the authority register and evidence matrix when approved contracts change.
