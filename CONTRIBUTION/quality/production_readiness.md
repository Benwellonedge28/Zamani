# Zamani — Production Readiness

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/quality/production_readiness.md` |
| Authority | Root `AGENTS.md` and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All current and future components, distributions, execution environments and computational domains |

Normative terminology inherits AGENTS.md. This specification establishes assessment obligations, not an implemented certification service, release authorization or declaration that Zamani is currently production-ready.

## 2. Purpose and ownership

Production readiness is a bounded claim that an identified implementation and its deliverable artifacts satisfy approved operational requirements under explicitly verified conditions. Design readiness, implementation readiness, file completion and component completion are prerequisites for the applicable scope, not substitutes for operational evidence. An approved scope may be narrower than the entire ecosystem; exclusions MUST be visible and MUST NOT conceal required dependencies or functionality.

The quality README owns common assessment policy; design_readiness.md and implementation_readiness.md own prerequisites; file_completion.md and component_completion.md own implementation acceptance; this document owns operational suitability; technical_debt.md owns debt disposition; quality_gates.md owns gate policy. Component owners define semantics and thresholds. Verification and testing own methods, CI/CD owns execution and release orchestration, governance owns authorization, agents own evidence collection and reporting, and maintenance owns ongoing incident and lifecycle procedures. No competing canonical IR, resource manager, capability registry or evidence schema is introduced.

## 3. Repository reconciliation

AGENTS.md section 79 requires evidence in eleven dimensions: functional correctness, integration correctness, operational reliability, security, resource safety, compatibility, recovery behavior, performance, maintainability, documentation and deployment suitability. Sections 77–78 distinguish file and component completion; sections 80–81 prohibit fabricated claims and require truthful reports. Source existence, lengthy designs, compilation, passing unit tests, AI generation and merged pull requests are individually insufficient.

The inspected src/lib.rs declares forbid(unsafe_code), deny(unsafe_op_in_unsafe_fn) and deny(unused_must_use), canonical component ownership and no arbitrary universal ceilings. These declarations establish policy and composition boundaries, not proof of runtime correctness or dependency safety. Physical resources, semantic requirements, capabilities and operational budgets remain real constraints.

The inspected ci.yml gate depends on fmt, clippy, test, wasm and audit but explicitly checks only fmt and test. Doc tests, coverage and dependency audit include tolerated failures. WASM cross-compilation is not WASM execution evidence. The inspected release.yml builds five native target configurations; non-Windows packaging permits an rlib fallback or tolerated copy failure, strip failure is tolerated, and cargo publish uses continue-on-error. Release depends on validate and build-release; no explicit CI/security dependency is shown in the inspected release job. These are static observations, not executed failure results. A successful aggregate status MUST NOT override missing required evidence. Corrective workflow changes require separate authorization; none are made here.

## 4. Assessment subject and operating envelope

Before assessment, identify repository, exact source revision and tree, approved contract revisions, resolved dependency graph and lockfile, toolchain, build configuration, target and features, artifact digest, distribution channel, runtime configuration, capability predicates, deployment topology and relevant external service or hardware versions. Identify the intended users, workloads, data sensitivity, trust boundaries, supported lifecycle and failure assumptions. Record the applicable instructions and authorization separately from technical evidence.

The envelope MUST distinguish native execution, cross-compilation, emulation, simulation and physical hardware execution. A claim for one target, feature combination, provider, workload or artifact MUST NOT be extended to another without justified equivalence and supporting evidence. Optional functionality excluded from a claim MUST be documented and rejected or negotiated correctly when requested. A required capability cannot be excluded merely to obtain acceptance. A production claim for a library identifies its integration assumptions; a compiler identifies accepted language and target contracts; a service identifies deployment and operational dependencies; a hardware-facing component identifies physical capabilities and calibration assumptions. Unknown future targets require explicit compatibility mechanisms, not blanket guarantees.

Use the existing evidence and capability authorities. The assessment record is a procedural mapping, not a mandatory new Rust type or fixed serialization schema. Large matrices MAY be partitioned using justified equivalence classes, dependency impact and risk-based coverage, with uncovered combinations explicitly identified. Sampling cannot establish universal correctness without an appropriate proof or justified coverage argument.

## 5. Functional and integration correctness

Map every applicable approved requirement to implementation and verification evidence. Confirm required files, module registration, public interfaces, error contracts, invariants, configuration validation and component acceptance. Trace actual end-to-end paths through owning boundaries, including frontend, semantic analysis, canonical ZUIR, domain lowering, target generation and runtime where applicable. Validate both successful and rejected inputs, boundary values, unsupported capabilities and failure propagation. No required behavior may be replaced with a placeholder, unconditional success, silent fallback or fabricated result.

For mathematical algorithms, identify the property, independent reference or proof, assumptions, numerical precision, tolerance derivation and reproducible input generation. Test representative and adversarial cases; distinguish exact results, bounded approximations and statistical estimates. Quantum simulation does not establish physical QPU performance; HDL simulation does not establish timing closure or physical implementation suitability; AI evaluation does not establish correctness for every input. Use domain-specific contracts to define equivalence, uncertainty and acceptance. Verify that cross-domain adapters preserve required semantics and do not duplicate authoritative representations.

Exercise real integration boundaries with compatible versions and representative dependencies. Mock-based tests establish only the behavior exercised by their model. Verify serialization round trips, invalid payload rejection, ownership and lifetime transitions, cancellation, error translation and resource accounting as applicable. Record actual integration failures even if isolated unit tests pass.

## 6. Operational reliability and recovery

Define reliability objectives from approved use cases, including service availability where relevant, correctness under sustained workload, failure detection, recovery time and data loss tolerance. No universal numerical objective is imposed. For libraries and tools, evaluate repeatable execution, termination, deterministic behavior where promised, cleanup and failure diagnostics. For long-running services, evaluate lifecycle transitions, restart, graceful shutdown, dependency degradation, backpressure and operational observability.

Derive failure scenarios from the component failure model: invalid input, exhausted resources, cancellation, unavailable dependencies, interrupted writes, process restart, network partition, device loss, stale calibration and partial distributed execution where applicable. Inject failures in authorized isolated environments. Verify that state transitions preserve invariants, recovery does not repeat irreversible effects, retries respect operation semantics and budgets, and ambiguous outcomes are reconciled before retry. Verify checkpoint integrity and compatibility, restore procedures and recovery of required state. Recovery success requires demonstrated restored behavior, not merely existence of a backup or restart command.

For distributed components, identify consistency and availability assumptions, partition behavior, ordering, duplicate delivery and clock uncertainty. For hardware-facing components, verify safe failure behavior and capability loss handling using authorized hardware or explicitly scoped substitutes. No test may deliberately expose production users or devices to uncontrolled hazards. Record recovery limitations and untested failure modes; required missing recovery evidence blocks the affected claim.

## 7. Security, privacy and resource safety

Assess the approved threat model, trust boundaries, authentication and authorization where applicable, untrusted input validation, dependency and supply-chain exposure, secret handling, isolation, artifact integrity and security update procedures. Verify Safe Rust policy at the applicable crate boundary; a lint declaration alone does not establish third-party safety. Any external interoperability exception must follow existing constitutional and approval requirements and cannot override forbid(unsafe_code). Review generated code and build-time execution as applicable. No hidden telemetry, remote control, secret disclosure or verification weakening is permitted.

Security evidence MUST identify scanner versions, advisory data revisions, scope, configuration, raw outcomes and limitations. A tolerated scanner failure is not a clean scan. Assess relevant findings and verify remediation; unresolved critical security or correctness defects cannot be disguised as technical debt. No claim of absolute security is authorized by this assessment.

Verify checked arithmetic and conversions, allocation and deallocation, bounded operational work, admission control, resource ownership, concurrency, cancellation, cleanup and accounting. Resource constraints MUST derive from semantic requirements, representational bounds, actual capabilities, configuration or authorized operational budgets. Do not hardcode arbitrary universal ceilings on qubits, devices, processors, memory, storage, tensor dimensions or participants. Exhaustion must produce the documented error or controlled degradation, not silent truncation or semantic corruption. Evaluate behavior near real limits using safe test environments, and distinguish resource-limited results from mathematical or functional failure. Offline operation and privacy claims require evidence under the actual network and storage policy; an offline flag alone is insufficient.

## 8. Compatibility and long-term evolution

Identify supported language, API, ABI, IR, package, artifact, protocol, configuration and data format versions as applicable. Test relevant producer-consumer directions, upgrade and downgrade behavior where supported, unknown extensions, capability negotiation and migration. Preserve required meaning, identity and extension data; unsupported semantics must be rejected rather than silently executed. Distinguish source, binary, behavioral, wire and storage compatibility. A successful build does not establish runtime compatibility.

Evaluate the actual supported target matrix and dependency combinations. Document unsupported configurations and the mechanism that prevents accidental use. Historical artifacts with obsolete security assumptions must not execute blindly. Migration evidence includes representative old data, integrity checks, interruption behavior, recovery and documented irreversible changes. Breaking changes require applicable authorization and compatibility assessment. POCO-REAF requires explicit semantic portability mechanisms and evidence for claimed targets, not literal infinite computation or guaranteed compatibility with unknown future systems.

## 9. Performance and scalability

Derive measurable performance requirements from approved workloads and operating conditions. Identify metric definitions, units, workload distribution, input sizes, target hardware, software versions, build mode, concurrency, warmup, measurement method, baseline and uncertainty. Include latency, throughput, memory, storage, energy, compilation time, fidelity or other domain-relevant metrics only where applicable. Record raw observations and justified aggregation; distinguish measured values from estimates. Compare equivalent conditions or disclose differences and their effects.

Evaluate scaling across representative resource and workload ranges, including saturation, backpressure, cancellation and resource exhaustion. Use analytical complexity bounds where appropriate and identify assumptions. A benchmark on one machine cannot prove universal scalability. No arbitrary fixed sample count, performance threshold or hardware capacity is established by this document; component owners justify criteria and statistical sufficiency. Performance improvements must not weaken semantics, safety, security, compatibility or verification. Required missed targets block the affected readiness claim unless a legitimate approved contract change is made and reassessed; thresholds must not be changed merely to manufacture a pass.

## 10. Maintainability and documentation

Verify architectural ownership, dependency direction, stable public contracts, module organization, meaningful diagnostics, reproducible development and build instructions, and traceability from requirements to implementation and tests. Identify maintainers or accountable roles, supported lifecycle, dependency update and security response procedures, and known limitations. Documentation must match actual behavior and distinguish implemented, planned, experimental, unsupported and deprecated functionality.

Provide user and operator instructions appropriate to the deliverable: installation, configuration, supported environments, usage, errors, resource requirements, upgrade, recovery and removal where applicable. Validate examples against the identified version. Record technical debt with reason, scope, risk, affected components, removal strategy and verification requirements. Noncritical debt may remain only when compatible with approved readiness criteria and transparently accepted by applicable authority. No required functionality or critical defect may be hidden by a debt label. Avoid dependence on a particular contributor, provider or undocumented manual procedure; preserve transferable operational knowledge.

## 11. Deployment and artifact suitability

Identify the exact artifact intended for deployment, its expected kind, target, version, digest, build provenance, dependency and license obligations, configuration and distribution channel. Verify the actual artifact, not merely its source or a similarly named build. Validate packaging contents, executable or library identity, installation, startup or integration, required runtime dependencies, permissions, configuration and removal as applicable. A library fallback cannot satisfy an executable requirement unless the approved deliverable contract explicitly permits it. Cross-built artifacts require appropriate target execution evidence when runtime suitability is claimed.

Assess deployment prerequisites, secure defaults, secrets provisioning, storage and network policies, isolation, health and readiness checks, upgrade and rollback or forward recovery. Use representative staging environments when authorized. Verify recovery from interrupted deployment and partial publication. Record artifact digests and provenance; hashes establish byte identity, not publisher authenticity by themselves. Apply signature and attestation requirements from the approved distribution contract. Promote the verified artifact without unverified substitution; any rebuild or transformation requires impact assessment and applicable re-verification.

Release approval, publication and production deployment are separate operations. Verify actual remote artifact identity and availability after authorized publication; a successful workflow, tag or PR merge is insufficient. Do not publish or deploy as part of a documentation-only assessment. Partial publication must remain visible and be reconciled under separate authorization. Do not assume a provider's approval mechanism, availability or enforcement from a specification alone.

## 12. Assessment procedure, evidence and disposition

1. Resolve applicable instructions and authorized scope; identify exact subject and operating envelope.
2. Confirm applicable design, implementation and component completion evidence; identify unresolved dependencies and required capabilities.
3. Derive obligations from approved contracts and the eleven constitutional dimensions. Record requirement identity, applicability, criterion, method, evidence identity, outcome, limitations and accountable owner. Explain every non-applicable determination.
4. Establish an authorized verification plan covering relevant targets, features, artifacts, failure modes and operating conditions. Identify required versus advisory checks using approved policy, not convenience.
5. Collect actual evidence through existing verification and agent procedures. Preserve attempts, raw outcomes, command/environment identities and relevant logs with secret minimization. Use passed, failed, skipped, cancelled, not executed, inconclusive and not applicable as procedural outcomes; map provider-specific statuses without hiding failures.
6. Evaluate evidence identity, freshness, coverage, independence where required and criterion satisfaction. Missing, stale, failed, cancelled, skipped or inconclusive required evidence blocks the affected claim. A later passing retry does not erase an earlier unexplained failure.
7. Reconcile contradictions, unexpected effects and outstanding defects. Corrective changes require authorization and invalidate affected evidence. Reassess dependent obligations and artifact identities; reuse unaffected evidence only with documented impact justification.
8. Obtain required technical review and applicable acceptance authorization. Agent self-assessment is not independent human review. Approval cannot manufacture evidence or override constitutional prohibitions.
9. Report the bounded disposition: readiness demonstrated for the stated envelope, readiness not demonstrated, or assessment incomplete. These are procedural descriptions, not a new global status enum. Narrower accepted scopes require explicit boundaries and dependency closure. Report actual release and deployment status separately.
10. Hand off the evidence, operational limitations, remaining work and reassessment triggers. Changes to source, dependencies, toolchain, artifact, configuration, environment, threat assumptions, calibration or applicable requirements trigger impact-based reassessment. Operational incidents and new vulnerabilities may invalidate earlier claims. No arbitrary universal expiry interval is imposed.

The report MUST include the constitutional completion fields, subject and envelope, obligation matrix, evidence references, unexecuted checks, unresolved findings, accepted noncritical debt, reviewer and authorization provenance where applicable, artifact identities and verified remote state. Sensitive evidence remains access-controlled; reports must not expose secrets or private data. Progress percentages are drafting or coverage metrics only, never substitutes for readiness.

## 13. Measurable acceptance criteria

| ID | Criterion | Required evidence |
|---|---|---|
| PR-01 | Exact assessment subject identified | Source, contract and artifact identities |
| PR-02 | Operating envelope explicit | Target, features, workload and environment record |
| PR-03 | Scope dependency closure established | Dependency and capability mapping |
| PR-04 | Prerequisite completion established | Applicable quality assessment records |
| PR-05 | Eleven dimensions mapped | Obligation matrix with applicability rationale |
| PR-06 | Functional requirements satisfied | Requirement-linked verification results |
| PR-07 | Required invariants enforced | Positive and negative verification evidence |
| PR-08 | Mathematical claims justified | Proof/reference, assumptions and tolerance evidence |
| PR-09 | Integration paths verified | Cross-boundary execution results |
| PR-10 | Reliability objectives evaluated | Workload and lifecycle evidence |
| PR-11 | Recovery demonstrated | Fault and restore results |
| PR-12 | Partial execution reconciled | State and retry evidence |
| PR-13 | Threat model assessed | Security review and applicable tests |
| PR-14 | Safe Rust policy preserved | Crate policy and applicable verification |
| PR-15 | Dependency risks assessed | Resolved graph and security evidence |
| PR-16 | Privacy and offline claims verified | Network/storage policy evidence |
| PR-17 | Resource safety demonstrated | Accounting, exhaustion and cleanup tests |
| PR-18 | No arbitrary architectural ceilings | Contract and implementation review |
| PR-19 | Compatibility claims bounded | Version and target matrix results |
| PR-20 | Migration behavior verified | Applicable upgrade/recovery tests |
| PR-21 | Performance criteria satisfied | Reproducible measurements and thresholds |
| PR-22 | Scalability claims justified | Scaling evidence and assumptions |
| PR-23 | Maintenance obligations satisfied | Ownership, lifecycle and debt records |
| PR-24 | Documentation matches behavior | Version-bound documentation verification |
| PR-25 | Deliverable identity and suitability verified | Artifact digest and installation/integration results |
| PR-26 | Deployment and recovery procedures evaluated | Authorized staging or applicable equivalent evidence |
| PR-27 | Required evidence complete and current | Reviewed outcomes and invalidation assessment |
| PR-28 | Truthful bounded disposition reported | Completion report, limitations and applicable approval |

Each criterion is evaluated against applicable approved requirements. Non-applicability requires a recorded rationale; an unavailable environment is not non-applicability. Required unmet criteria block the corresponding claim. These criteria assess the subject, not the mere presence of this document.

## 14. Verification scenarios

The following are specification-level acceptance scenarios for future assessment tooling and human review; they are not executed tests.

| ID | Input or condition | Expected assessment behavior |
|---|---|---|
| V-01 | Source exists but required implementation is absent | Reject component and production completion |
| V-02 | Unit tests pass but integration fails | Block affected readiness claim |
| V-03 | CI gate green with required audit failure tolerated | Preserve audit failure and block claim |
| V-04 | Required test skipped or cancelled | Record actual outcome; do not pass |
| V-05 | Evidence belongs to earlier source revision | Require impact assessment and re-verification |
| V-06 | Artifact rebuilt after verification | Reconcile identity and verify affected obligations |
| V-07 | Executable expected but rlib packaged | Reject artifact suitability |
| V-08 | Cross-compilation succeeds without target execution | Restrict claim to compilation evidence |
| V-09 | Simulator passes but hardware is untested | Do not claim physical hardware readiness |
| V-10 | Approximation exceeds approved tolerance | Fail applicable mathematical criterion |
| V-11 | Unsupported capability requested | Require documented rejection or negotiation |
| V-12 | Resource exhaustion silently truncates results | Fail resource and semantic criteria |
| V-13 | Arbitrary qubit ceiling introduced | Reject architectural violation |
| V-14 | Cancellation leaks owned resources | Fail cleanup and reliability criteria |
| V-15 | Recovery repeats irreversible operation | Fail recovery; require reconciliation |
| V-16 | Critical vulnerability labeled debt | Block readiness; escalate under governance |
| V-17 | Offline claim tested only with network available | Mark offline evidence insufficient |
| V-18 | Migration loses required extension data | Fail compatibility criterion |
| V-19 | Benchmark uses incomparable environments | Reject unsupported comparison |
| V-20 | Publication step tolerated failure | Verify actual remote state; do not claim publication |
| V-21 | New advisory affects accepted dependency | Reassess impacted security obligations |
| V-22 | Narrow target scope fully verified, other targets excluded | Report bounded claim only if scope and dependencies are approved |

## 15. Limitations and integration handoff

This document was drafted against the inspected AGENTS.md sections 77–81, src/lib.rs, ci.yml and release.yml at the revision recorded above. Relevant portions of quality/README.md, component_completion.md and agents/evidence_requirements.md were inspected in the cumulative local archive. Repository observations are scoped static inspection, not an exhaustive audit or execution result. No compilation, security scan, benchmark, physical hardware test, deployment, independent review or production certification was performed. No remote mutation or release is authorized or claimed.

The proposed assessment record, bounded disposition wording and procedure require approval. They do not create a new canonical schema, fixed resource ceiling, universal performance threshold, fixed retention period or new authorization mechanism. Future technical_debt.md and quality_gates.md must preserve the ownership boundaries and constitutional obligations described here. Maintenance procedures must consume the accepted operating envelope and reassessment triggers; reporting templates must preserve actual evidence and limitations. Any discovered inconsistency requires justified, authorized correction rather than silently weakening this specification or rewriting unrelated files.
