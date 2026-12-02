# Quantum algorithms

Status: Proposed normative contribution standard

## 1. Authority and scope

Root `AGENTS.md`, applicable nested instructions and approved component designs govern this standard. It does not authorize new implementation, relocation or public API changes. Contributors MUST inspect actual source, manifests, module declarations, tests and approved interfaces before selecting implementation paths.

## 2. Responsibility

Construct and execute algorithm workflows through explicit execution interfaces. The owning component MUST publish its boundary and MUST NOT duplicate responsibilities assigned to other components.

## 3. Interface contract

- Inputs: Problem definition, parameters, objective, execution capability and budget.
- Outputs: Algorithm result with convergence status, uncertainty and provenance.
- Preconditions, ownership, units, representation versions and capability requirements MUST be explicit.
- Invalid, unsupported, cancelled and resource-limited operations MUST remain distinguishable from successful results.
- Exact Rust signatures and imports MUST be resolved from approved file-level contracts, not invented by this handbook.

## 4. Engineering requirements

Separate objective evaluation, optimizer state, circuit construction and execution. Specify stopping conditions, numerical tolerances and sampling policy. Report partial convergence rather than fabricated success.

First-party implementation MUST use Safe Rust unless an audited owner-approved exception applies. Canonical identities MUST be reused. Dependencies MUST follow the approved graph; adapters MUST isolate provider-specific representations.

## 5. Resources and execution

Resource-intensive operations MUST declare configurable or negotiated budgets, checked size calculations, cancellation boundaries and partial-result semantics. Arbitrary architectural ceilings are forbidden. Mathematical, protocol and representation bounds require justification. Parallel execution MUST define ordering and reproducibility guarantees; nondeterminism MUST be disclosed.

## 6. Integration and compatibility

The file-level specification MUST identify producers, consumers, exact paths, allowed imports, forbidden dependencies, failure propagation and version compatibility. Changes to shared contracts require review of all affected consumers. Unknown extensions MUST be preserved safely or explicitly rejected. Serialized artifacts MUST carry sufficient version and provenance information for their intended use.

## 7. Verification and acceptance

Compare small instances with analytical or independent reference solutions; test cancellation, invalid parameters and exhausted shot budgets.

Acceptance requires evidence tied to the reviewed commit, including relevant positive, negative, boundary and integration tests. Mathematical assumptions and numerical tolerances MUST be justified. A proposed test is not evidence of a passing test. Unsupported functionality MUST be reported explicitly.

## 8. Implementation sequence and review

Establish identities, errors, types, configuration and traits before dependent algorithms and adapters, subject to the actual dependency graph. Review each file contract before implementation. Record unresolved decisions and block affected implementation until resolved. Documentation-only assignments MUST NOT change executable code, manifests or workflows.

## 9. Repository authority and implementation evidence

Baseline inspected: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. The root algorithm facade and excerpts of `variational.rs`, `execution.rs`, `objective.rs`, and root instructions establish the following contracts. They do not establish that the entire tree compiles or that any algorithm has passed mathematical conformance tests. Review nested instructions and all affected implementations before freezing interfaces.

| Owning file under `src/quantum/algorithms/` | Contract and integration boundary |
|---|---|
| `error.rs` | AlgorithmError and Result; preserve typed causes from IR and execution |
| `types.rs` | ParameterVector, identities, metadata, numeric values, execution configuration and resource accounting |
| `execution.rs` | QuantumExecutor, immutable ExecutionRequest, ExecutionResult, mode and result validation |
| `objective.rs` | Objective, ObjectiveEvaluation, direction, uncertainty and evaluation accounting |
| `optimizer.rs` | Optimizer, configuration, steps, convergence and optimization results |
| `variational.rs` | Ansatz, validated VariationalProblem, orchestration and result assembly |
| `vqe.rs` | Energy estimation and variational eigensolver specialization |
| `qaoa.rs` | Cost and mixer construction and approximate optimization specialization |
| `grover.rs` | Oracle-based search construction and success analysis |
| `amplitude.rs` | Amplification and estimation contracts |
| `phase_estimation.rs` | Phase estimation construction and interpretation |
| `mod.rs` | Explicit child declarations; no algorithm implementations or wildcard exports |

The facade declares these modules; declaration is not proof of implementation. Existing `variational::Parameters` is an alias of `types::ParameterVector`, not a new type. Preserve compatibility exports until consumers have migrated under an approved change. `Ansatz::parameter_count(&self) -> Result<usize>` and `Ansatz::build(&self, parameters: &ParameterVector) -> Result<QuantumCircuit>` are observed interfaces. Do not change them by handbook fiat. The default ansatz validator rejects zero parameters; this is an existing variational contract, not a universal restriction on quantum programs. Any extension for parameter-free workflows requires an explicit compatibility decision.

## 10. Mandatory per-file design dossier

Before implementing any algorithm file, record its exact path, owning component, authority revision, responsibilities and exclusions, public and private types, exact signatures, imports and dependency direction. Specify mathematical domain, basis convention, dimensions, units, parameter domains, assumptions, preconditions, postconditions, invariants and typed errors. Include complexity in problem dimensions, execution calls, shots and memory, budget admission, cancellation and partial result rules, concurrency, determinism, serialization, security, compatibility, producer/consumer integration and objective acceptance tests. A file is not independent merely because it has no imports; it must have a complete and stable contract. Resolve incompatible upstream contracts before implementing consumers. No new source paths or signatures are authorized by this handbook.

## 11. Mathematical and numerical contract

Every algorithm MUST state its mathematical problem and output interpretation. Distinguish exact symbolic results, numerical approximations, statistical estimates, heuristic candidates and proven bounds. An optimizer stopping is not a proof of optimality. A sampled bit string is not a proof of a solution. Validate dimensions before multiplication, allocation or indexing. Use checked arithmetic for counts, powers, products and cumulative work; do not compute `1 << n` without proving representation and admission. Validate finite real and complex components where required, including intermediate arithmetic. A finite input pair may yield a nonfinite difference: the observed `ObjectiveDirection::improvement` returns raw `f64`; consumers must check arithmetic before using it for convergence. Do not silently clamp NaN, infinity, invalid probabilities or negative uncertainty. Document numerical precision, summation order, conditioning, absolute and relative tolerances, units and error propagation. Mathematical constants and derived bounds are allowed; arbitrary universal iteration, qubit or shot ceilings are not.

Specify basis ordering, bit endianness, register ordering, angle units, phase conventions, controlled operation semantics and measurement decoding. Global phase equivalence is permitted only where the declared observation model makes it irrelevant; controlled operations can expose relative phase. Nonunitary operations, measurement, reset and classical feedback cannot be treated as arbitrary reversible gates. Validate normalization, unitarity or channel properties where required by the chosen model, using justified tolerances and independent reference cases. Do not claim exactness merely because floating-point arithmetic terminates.

## 12. Execution and objective boundaries

The observed execution module defines Measurement, Expectation and StatePreparation modes and owns an immutable circuit request. A mode is a logical result requirement, not a hardware choice. The executor adapter must validate canonical IR, capabilities, authorization and resource admission before dispatch. Return mode-appropriate results, validate counts and denominators, observable identity, units, request correlation, completion state and provenance. The observed optional observable string is context only; it does not define a mathematical observable. A typed observable contract or approved adapter must establish meaning. State preparation success does not imply that a statevector can be retrieved from hardware.

A deterministic request requires explicit executor confirmation in the observed contract; confirmation is necessary but not sufficient evidence of reproducibility. Record randomness source, seed, algorithm and executor version, sampling strategy, ordering and execution environment. Physical hardware outcomes are generally stochastic; reject a deterministic request if its required guarantee cannot be met. Never manufacture counts, expectation values or successful completion when a backend fails. The algorithm layer MUST NOT open provider connections, access credentials, perform physical mapping or invoke arbitrary external effects. Explicitly injected execution interfaces delegate those tasks to their owners.

ObjectiveEvaluation rather than a bare scalar is the observed objective boundary. Preserve evaluation identity, parameter identity, value, direction, execution and shot accounting, deterministic status, uncertainty and diagnostic provenance. Define whether uncertainty denotes standard deviation, standard error, confidence interval or another statistic. Unknown uncertainty is not zero. Validate comparable units and objective identity before ranking candidates. Failed evaluations consume work already performed and must not be silently replaced with favorable values. Caching requires complete keys covering parameters, objective, observable, configuration, executor conditions and applicable randomness; do not reuse stochastic samples as independent observations.

## 13. Variational orchestration and optimizer contract

Keep problem data immutable and optimization policy separate. Validate ansatz and parameter vector before building; verify dimension agreement, parameter ordering and binding completeness. Build through canonical IR and validate before execution. The generic variational layer delegates objective evaluation and optimizer steps; it does not implement a second optimizer or directly execute circuits. Optimizer state belongs to the invocation, with explicit initialization, accepted candidate, best observed candidate, accounting and termination. Record whether the returned parameters are the last iterate or best verified candidate. A failed or cancelled iteration must not publish an unvalidated candidate as final.

Declare stopping conditions (objective change, gradient norm, parameter change, confidence, budget or external cancellation), applicable tolerances, evaluation windows and precedence when several conditions coincide. Distinguish converged, exhausted, cancelled, failed and infeasible outcomes through existing result contracts or approved extensions. Do not claim global convergence from a local criterion. Gradient contracts specify analytic, parameter-shift, finite-difference or stochastic method, applicability, step size, evaluation cost and uncertainty. Parameter-shift rules depend on generator spectra; do not apply a universal two-evaluation rule to arbitrary gates. Finite differences require explicit scale and truncation/noise analysis. Preserve optimizer state and randomness in checkpoints where supported; reject incompatible resume configurations.

## 14. Algorithm-family requirements

### 14.1 VQE

Specify Hermitian Hamiltonian, basis, coefficients, units, encoding and ansatz domain. Energy is the expectation of the declared Hamiltonian in the prepared state. For Pauli decompositions preserve coefficients and identity terms, validate observable grouping and measurement basis changes. Account for every group and shot; report uncertainty including covariance when relevant. The ideal variational upper-bound property assumes a normalized state and exact expectation of the intended Hamiltonian; noisy or finite-shot estimates need not satisfy it. Do not label an estimated energy a certified ground-state energy without proof. Test one-qubit diagonal Hamiltonians, noncommuting terms, identity offsets and independently diagonalized small systems.

### 14.2 QAOA

Specify cost function, encoding, feasible domain, initial state, mixer, layer count, parameter ordering, sign conventions and objective direction. Validate that the chosen mixer preserves required constraints or document authorized penalties and feasibility checking. Distinguish expected cost from the best sampled feasible solution. Report approximation ratios only when the reference optimum, sign and denominator permit a meaningful ratio. No universal layer count or graph-size ceiling. Verify small enumerated instances, isolated vertices, weighted terms and invalid encodings. A heuristic result is not a proof of optimality.

### 14.3 Grover search and amplitude amplification

Specify search space, preparation, oracle action, marked-state convention, reflection and iteration policy. The ideal uniform-search success probability after k iterations is sin²((2k+1)θ), with sin²θ=M/N for M marked states among N basis states. State the assumptions before using this formula. Handle no marked states, all marked states, unknown marked fraction, non-power-of-two domains and overshooting. A padding state must not become a valid answer. Oracle construction and verification are explicit costs; do not assume a free oracle or claim end-to-end speedup solely from query complexity. Verify returned candidates against the problem predicate when available.

### 14.4 Amplitude estimation

Specify the preparation and inverse/control requirements, good-state predicate, estimation method, confidence target, query budget and output interval. Different methods have different circuit and coherence requirements. Distinguish statistical coverage from deterministic error bounds. Reject invalid probabilities and incompatible executor capabilities. Test amplitudes zero, one, and intermediate known values, with independent reference distributions and justified statistical acceptance criteria.

### 14.5 Phase estimation

Specify unitary, eigenstate assumptions, controlled powers, phase convention modulo one, precision register, inverse transform and bit order. For non-eigenstate inputs describe the resulting phase distribution rather than promising a single eigenphase. Compute controlled-power resource costs with checked arithmetic; do not expand exponentially without admission. Distinguish phase resolution from statistical confidence and from energy conversion. Verify exactly representable phases, wraparound, non-grid phases and superpositions using small independent reference cases.

## 15. Resource accounting, cancellation and concurrency

Budget dimensions include logical qubits, operations, parameters, evaluations, iterations, shots, execution calls, oracle queries, time, memory, communication and retained history as applicable. Separate request limits from backend capabilities and actual availability. Reserve before dispatch, account actual consumption, release unused reservations, and retain charges for work already performed. Use cumulative checked counters across nested objective calls and retries. A per-call limit does not bound a whole optimization. No hidden fallback to unlimited work. Missing policy must be resolved at the admission boundary. A representation maximum is not a universal architectural capacity.

Support streaming results, bounded queues, lazy construction, batching and sparse representations when semantics permit. Parallel evaluations require explicit independence, stable result correlation, deterministic reduction where promised and synchronized budget admission. Do not assume a trait is Send or Sync without its actual contract. Cancellation must distinguish request from acknowledged termination, stop new submissions, reconcile outstanding jobs and retain verified partial evidence. Retry only when authorized and safe under the execution contract; a timeout does not prove that a remote job did not run. Avoid double counting or double submission. Checkpoint only at valid boundaries; do not promise cloning arbitrary unknown quantum states. Report allocation failure where recoverable and document allocator/platform limitations.

## 16. Compatibility, provenance and security

Keep algorithm version, IR schema, executor API and artifact schema distinct. Persist stable identity, problem digest, parameter ordering, objective definition, policy, randomness, executor evidence, numerical method and result status under approved versioned codecs. Never persist native Rust layout or std Hash output as a portable format. Unknown required semantics fail closed. Optional metadata is preserved only where supported by the schema. Redact credentials and sensitive workload data from diagnostics and provenance; no mandatory telemetry or network access. Treat provider results, checkpoints, plugin objectives and serialized parameters as untrusted. Validate before use. Do not execute arbitrary code embedded in a problem description. Safe Rust is mandatory under the root policy; review dependencies and external effect boundaries separately.

## 17. Independent implementation and integration sequence

Use the actual dependency graph: error vocabulary, shared validated types, execution and objective contracts, optimizer, variational orchestration, VQE/QAOA, independent Grover/amplitude/phase-estimation modules, then facade integration and cross-module verification. Independent branches may proceed after their own prerequisites are frozen. Each file must include the exact producer and consumer paths, test fixtures and integration evidence. The observed circuit-oriented interfaces do not prove support for all ZQIR models; broader program execution requires an approved extension rather than silent conversion. Historical `quantum::transpiler` references in objective documentation require path reconciliation. Do not edit unrelated files to satisfy speculative imports. Do not claim readiness from a facade declaration or from source comments.

## 18. Mandatory verification register

The following are required test designs, not executed results. Each test records the reviewed commit, input, configuration, independent oracle, expected result/status, actual result and resource accounting.

| ID | Scenario | Acceptance oracle |
|---|---|---|
| A01 | Parameter dimension mismatch | Typed error before execution |
| A02 | NaN or infinite parameter | Rejected before construction |
| A03 | Zero-parameter ansatz under current contract | Explicit validation failure |
| A04 | Finite objective values whose difference overflows | No nonfinite convergence decision |
| A05 | Invalid canonical circuit | No backend submission |
| A06 | Unsupported execution mode | Explicit unsupported outcome |
| A07 | Result mode or request mismatch | Reject result |
| A08 | Measurement count overflow or inconsistent totals | Typed failure |
| A09 | Missing uncertainty | Not interpreted as zero |
| A10 | Deterministic request with nondeterministic executor | Determinism violation |
| A11 | Seeded reference simulator replay | Declared reproducibility guarantee holds |
| A12 | Shot budget exhausted across evaluations | No extra submission |
| A13 | Cancellation with in-flight execution | Accurate terminal/partial status |
| A14 | Timeout with uncertain remote completion | No blind duplicate submission |
| A15 | Optimizer iteration limit reached | Not reported as convergence |
| A16 | Minimization and maximization | Correct ranking and improvement direction |
| A17 | Gradient method inapplicable | Explicit rejection or authorized alternative |
| A18 | VQE diagonal Hamiltonian | Independent analytical energy |
| A19 | VQE noncommuting terms and identity offset | Independent matrix reference |
| A20 | Noisy VQE estimate below ideal bound | No false certification |
| A21 | QAOA small weighted instance | Enumerated reference cost and feasible decoding |
| A22 | QAOA invalid mixer/constraint combination | Rejection or approved policy |
| A23 | Grover known marked fraction | Analytical success distribution |
| A24 | Grover zero/all marked states | Defined boundary behavior |
| A25 | Non-power-of-two search | No padded candidate accepted |
| A26 | Amplitude estimation endpoints | Valid endpoint estimate and stated uncertainty |
| A27 | Amplitude estimation intermediate value | Reference distribution and coverage test |
| A28 | Phase estimation exact grid phase | Correct phase and bit ordering |
| A29 | Phase wraparound and non-grid phase | Correct modular interpretation |
| A30 | Controlled-power resource overflow | Denial before expansion |
| A31 | Parallel evaluation and budget race | No oversubscription; correct correlation |
| A32 | Incompatible checkpoint or cache key | Reject reuse without corrupting prior state |

Statistical tests MUST predeclare sample size, confidence method, significance or coverage target and handling of repeated trials. Avoid flaky assertions of exact sampled counts. Use independent mathematical reference implementations or analytically derived vectors rather than comparing an algorithm to itself. Test debug and release behavior, relevant features, cancellation and resource denial. Record unavailable hardware separately from simulated conformance.

## 19. Acceptance and rejection gate

Accept a file only when its design dossier is approved, dependencies are verified, canonical identities are reused, mathematical assumptions and error bounds are documented, all applicable tests pass, resource accounting and cancellation are demonstrated, and compatibility and security reviews are complete. Reject fabricated convergence, hidden execution, unchecked dimensional arithmetic, hardcoded universal capacity, unsupported semantic conversion, duplicated IR types, provider coupling and unverified claims of speedup or optimality. Record residual risks and explicitly unsupported capabilities. Documentation completion is distinct from implementation readiness, executable verification and production approval.

## 20. Maintenance and review

Changes to objective, optimizer or execution contracts require consumer review across all algorithm families. Update mathematical references, fixtures, compatibility records and provenance schemas together with approved changes. Maintain the one-way dependency graph and avoid broad facade exports. This revision is documentation only; no source, manifest, workflow, branch or pull request changes are authorized. Repository excerpts establish observed contracts, not full conformance. Complete nested instruction inspection, full implementation review and executable tests before final approval.
