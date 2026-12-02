# Zamani Platform Compatibility Specification

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/compatibility/platform_compatibility.md |
| Parent | CONTRIBUTION/compatibility/README.md |
| Authority | Root AGENTS.md and approved component contracts |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Status | Proposed normative specification; approval required |
| Scope | All existing and future computational environments |

## 2. Purpose and boundaries

Platform compatibility is the ability to perform a specified operation on an identified environment while satisfying its approved semantic, security, resource and observable-behavior contracts. It is conditional on the actual environment, not a property inferred from a processor name, operating system, provider, package version or successful build. Normative terminology inherits AGENTS.md. POCO-REAF is an architectural objective; translation, recompilation, interpretation, virtualization or emulation MAY be necessary and MUST be disclosed. A portable source program is not necessarily a portable native binary.

This document owns contribution procedures for platform claims, target selection evidence, compatibility impact and verification. It does not own target descriptions, backend implementation, device discovery, language semantics, scheduling, package resolution, ABI definitions or runtime policy. Existing canonical owners retain those responsibilities. API stability, backward and forward compatibility, format versioning, migration and deprecation remain with their respective sibling documents. No new universal registry, platform enum, executable schema or implementation is authorized by this specification.

## 3. Repository reconciliation

Fresh retrieval at the recorded revision covered AGENTS.md, CONTRIBUTION/ARCHITECTURE.md, Cargo.toml, src/stdlib/contract.rs and src/quantum/hardware/mod.rs. The constitution explicitly distinguishes POCO-REAF from unsupported execution claims, requires discoverable backend capabilities, explicit unsupported-target diagnostics, target-independent frontend semantics and negotiated resource budgets. The architecture lists this document. The actual directory name CONTRIBUTION is preserved.

Cargo.toml declares Rust edition 2021, rust-version 1.97, empty default features and named lsp, buildsystem, full and omniversal features. These declarations are evidence of manifest intent only: feature names do not prove domain coverage, target support, toolchain availability, dependency portability or successful compilation. The release profile is not a platform guarantee. The standard-library contract owns PortabilityGuarantee and distinguishes ArchitectureIndependent, SourcePortable, BehaviorPortable, CapabilityDependent, ImplementationSpecific and Unspecified. These classifications MUST NOT be promoted into a global hardware capability model. The quantum hardware module declares provider-neutral ownership, capability checks before submission, distinct experimental capabilities, provenance and structured errors; its declarations do not prove that every listed child or provider is operational. Danga is described as consuming the public hardware API, not duplicating it. These are static observations; no build, device execution or full target inventory was performed.

## 4. Compatibility claim contract

A claim MUST identify the operation, owning interface and revision, source and artifact identities, host/build/target/execution environments, toolchain and dependencies, feature configuration, capability predicates, security policy, resource assumptions, expected observables, equivalence oracle, exclusions, evidence and verification status. Record actual environment identity rather than relying on marketing labels. Separate compile host, code generation target and execution environment even when they coincide. For distributed execution identify participating roles and links. For accelerators identify the controlling host and device separately.

| Dimension | Required evidence |
|---|---|
| Source | Acceptance and semantics under the declared edition and features |
| Build | Reproducible build procedure and toolchain/dependency compatibility |
| Binary/ABI | Object format, calling convention, layout, linkage and loader compatibility |
| Execution | Correct observable behavior under the negotiated capabilities |
| Data | Encoding, precision, ordering and schema interoperability |
| Operational | Resource, cancellation, recovery and lifecycle guarantees |
| Security | Equivalent mandatory isolation, authorization and integrity properties |

A claim MUST NOT inherit success from another dimension. A simulator result is evidence about that simulator and its model, not physical-device conformance. Cross-compilation without execution proves only the checks actually performed. Unspecified portability is not affirmative support.

## 5. Ownership and integration

The frontend owns source recognition and canonical AST production, not platform-specific restrictions. Semantic analysis and ZUIR express meaning and required capabilities. Domain IRs preserve their own canonical semantics; quantum::ir remains the quantum semantic authority, and ZQN remains the noise layer. Target mapping, lowering, routing, scheduling and backend execution retain their respective ownership. Platform adapters translate approved contracts without inventing alternate semantics. Runtime and resource owners validate operational availability and policy. Standard-library APIs declare their own portability and error contracts. Danga consumes approved package, build and target interfaces. Testing owners establish verification procedures; governance owns approval of changes to commitments.

Before implementation, resolve applicable AGENTS instructions and actual paths, inspect declarations, exports, consumers, features and target adapters, and document dependency order. Foundational identities, errors, capabilities and resource contracts precede dependent adapters. Do not create a duplicate target identity or capability registry to make a single backend easier to implement. If no canonical interface exists, record the gap and obtain architectural approval before introducing one. Illustrative names in this document are conceptual, not mandated source symbols.

## 6. Capability model and discovery

The owning contract MUST distinguish required, optional and prohibited capabilities; logical support from physical availability; advertised from verified support; experimental from stable support; and static properties from dynamic state. Capability identity, units, precision, dependency predicates, provenance, scope, validity and trust requirements MUST be explicit. Missing information is unknown, not zero, unlimited or supported. Contradictory declarations MUST be rejected or resolved by an approved authoritative rule. Extensible capability identities MUST accommodate future architectures without forcing unrelated components to change.

Discovery MUST respect authorization and privacy. Local inspection, configured manifests, provider queries and cached evidence are different sources with different trust and freshness. No hidden network calls, telemetry or remote control may be added. Offline operation MUST not pretend stale evidence is live. Where a required capability cannot be established, report an unsupported or indeterminate outcome according to the owning contract. Experimental support cannot satisfy a stable requirement merely because the operation names match.

## 7. Selection and admission procedure

1. Resolve the requested operation, its semantic contract and mandatory requirements before selecting a platform.
2. Identify the host, target, execution context and approved policy. Validate artifact and capability evidence within the invocation budget.
3. Evaluate each required predicate using the owning capability contract. Preserve distinctions among unknown, unavailable, denied and unsupported.
4. Identify only approved adaptation paths. Validate each path's prerequisites, semantic preservation, resource costs and security properties. Reject silent precision loss, weakened isolation or changed execution semantics.
5. Select among admissible paths according to the caller's authorized objectives and deterministic tie-breaking where promised. Do not silently substitute remote execution, simulation or a different target.
6. Reserve or validate resources using the canonical owner. Revalidate dynamic capabilities at the appropriate submission or commit boundary; handle changes without assuming a reservation guarantees future availability.
7. Execute only after mandatory predicates and authorization are satisfied. Record actual target, adaptation, configuration and evidence. Propagate cancellation and partial failure through existing contracts.
8. Verify operation-specific results and release resources. Report the actual outcome rather than the intended target or optimistic fallback.

Selection and retries MUST terminate under configured or negotiated budgets. No arbitrary universal attempt count is prescribed. A candidate that cannot establish mandatory semantics MUST NOT be admitted because it has better performance. If no admissible path exists, return a structured failure; do not silently truncate workloads or relax requirements.

## 8. Platform-specific obligations

| Environment | Compatibility concerns to establish when applicable |
|---|---|
| Embedded and bare metal | Memory layout, allocator availability, interrupts, timing, peripherals, startup and power constraints |
| CPU and multicore | Instruction capabilities, ABI, memory ordering, synchronization, alignment and numeric behavior |
| GPU and accelerators | Device memory, transfer semantics, supported operations, precision, synchronization and driver/runtime compatibility |
| FPGA and ASIC | Synthesis/elaboration constraints, clocks, reset, timing closure, interfaces and configuration identity |
| Quantum hardware | Model, native operations, topology, calibration, measurement, timing, logical encoding and noise assumptions |
| Simulator/emulator | Model fidelity, supported semantics, numerical precision, randomness and explicit nonphysical assumptions |
| Distributed/HPC | Node heterogeneity, transport, ordering, collective operations, failures, topology and resource coordination |
| Cloud and edge | Tenant isolation, locality, authorization, service availability, offline behavior and provider dependencies |
| Future paradigms | Explicit semantic mapping, extensible capabilities, verified adaptation and declared exclusions |

These categories are descriptive, not a closed platform taxonomy or support list. Each owner MUST derive actual predicates from its approved contracts. Quantum equivalence may require statistical or logical verification; do not compare stochastic results by arbitrary exact equality. Hardware synthesis success does not establish timing closure. GPU availability does not establish support for a requested precision. Distributed success on one node does not establish collective correctness.

## 9. Portability of representations and behavior

Use canonical representations and explicit conversions at boundaries. Where applicable declare endianness, alignment, width, encoding, numeric rounding, overflow, floating-point exceptional values, clock semantics, filesystem case sensitivity, path handling and locale dependencies. Host-native layout MUST NOT become a persistent or transferable format accidentally. Pointer-sized values MUST NOT encode portable identities unless the owning format explicitly defines the representation and conversion checks. Never assume a specific operating-system path separator, filesystem atomicity, scheduler fairness or clock monotonicity without a contract.

ABI claims require explicit ownership and versioning of layout, calling convention, ownership, lifetime, alignment and error behavior. Rust source compatibility alone is not evidence of stable Rust ABI. Foreign boundaries MUST follow approved Safe Rust and security policy; no unsafe exception is authorized here. If an integration cannot satisfy that policy, report the architectural blocker rather than introducing an unapproved bypass.

Determinism claims MUST state inputs, configuration, seed, ordering, concurrency and numeric assumptions. Where bitwise equivalence is not promised, define semantic or statistical equivalence with an approved oracle and justified tolerances. Do not weaken the oracle for a failing target. Distinguish documented platform variation from accidental divergence.

## 10. Resource and scalability contracts

No fixed architecture-wide ceiling may be introduced for qubits, cores, threads, devices, accelerators, memory, registers, vector widths, tensor dimensions, cluster size or topology. Physical limits, representational bounds and protocol constants are legitimate when owned and justified; mutable operational budgets MUST derive from configuration, policy, actual capabilities and available resources. An absent configured limit does not remove physical or security constraints.

Resource estimates MUST identify units, scope, assumptions and uncertainty. Checked conversions and arithmetic MUST precede allocation, transfer and reservation. Account for adaptation overhead, intermediate artifacts, host/device copies, concurrent operations and distributed aggregation. Resource exhaustion MUST be distinguishable from unsupported semantics, invalid input and denied authorization. Partial execution MUST follow the owning atomicity, checkpoint and cancellation contracts; never report complete success after silent truncation. Streaming or partitioning MAY be used only when it preserves required semantics and is authorized by the relevant owner.

## 11. Security and privacy

Treat target descriptors, device responses, build artifacts, capability manifests and remote metadata as untrusted until validated under policy. Verify identity and provenance where required. Capability discovery does not confer permission to execute. Do not downgrade cryptographic, isolation, access-control or integrity requirements to accommodate a target. Remote execution requires explicit authorization and applicable data locality and confidentiality guarantees. A fallback MUST NOT transmit local data without authorization. Secrets MUST NOT appear in compatibility evidence, logs or fixtures. Preserve least privilege and safe failure during driver errors, device resets, network partitions and interrupted migration.

## 12. Build and dependency compatibility

Record actual compiler/toolchain versions, target configuration, enabled features, dependency resolution and relevant build environment. Inspect target-specific dependencies, build scripts, native libraries and feature interactions. Distinguish build-host dependencies from target dependencies. Do not claim no_std, bare-metal or offline support from a feature name or absence of a direct dependency. Build scripts and generated artifacts MUST respect reproducibility and security policy. A target-specific dependency MUST remain behind its approved boundary rather than leak into canonical frontend or IR contracts.

The supported matrix MUST derive from approved claims and actual component requirements; it is not a Cartesian product of every conceivable platform. Record excluded and unverified combinations with reasons. CI sampling MAY supplement exhaustive checks only where justified by equivalence classes and risk; it MUST NOT silently replace mandatory coverage. A skipped check is not a pass. Changes to toolchain requirements, feature defaults or dependencies require compatibility impact assessment and authorization where commitments change.

## 13. Failure and recovery semantics

The following are conceptual dispositions, not new error variants. Map them to the canonical owning error taxonomy: invalid descriptor, unknown capability, unsupported operation, temporarily unavailable resource, exhausted budget, denied authorization, incompatible artifact, failed adaptation, execution failure, cancellation and indeterminate evidence. Preserve actionable context and causal information without leaking secrets. Retry only when the owner identifies the failure as retryable and policy permits it. Revalidate capabilities and authorization before retries or migration. If an operation has irreversible effects, recovery MUST follow its idempotency, checkpoint or compensation contract; no generic replay is presumed safe. A degraded result requires explicit acceptance under the owning policy and MUST remain distinguishable from full success.

## 14. Verification and evidence matrix

| Scenario | Required oracle |
|---|---|
| Native supported target | Build and execution satisfy declared observables |
| Cross-compiled artifact not executed | Build-only evidence; execution remains unverified |
| Unsupported instruction or precision | Structured rejection before dependent execution |
| Unknown mandatory capability | No admission until established |
| Experimental capability offered for stable requirement | Reject unless approved contract explicitly permits it |
| Capability changes after selection | Revalidate or fail safely at execution boundary |
| Host/target architecture mismatch | Explicit validated adaptation or rejection |
| Simulator substituted for physical device | Explicit authorization and distinct provenance |
| Endianness or layout differs | Canonical conversion or structured incompatibility |
| Numeric behavior differs | Approved equivalence oracle, no silent loss |
| Resource estimate overflows | Checked failure before allocation |
| Resource exhaustion during transfer | Correct partial-result and cleanup semantics |
| Offline discovery with stale cache | Disclose freshness; do not claim live availability |
| Remote fallback would expose local data | Deny without authorization |
| Distributed node fails mid-operation | Owning recovery and consistency invariants preserved |
| New target extension | Existing canonical semantics unchanged; unsupported cases explicit |
| Feature combination not tested | Mark unverified, never supported by inference |
| Dependency lacks target support | Explicit build incompatibility, no hidden workaround |

Tests MUST use actual supported configurations and canonical oracles. Include positive, negative, boundary, regression, mixed-environment, cancellation, security and resource scenarios as applicable. Record immutable revision, commands, toolchain, target identity, feature set, inputs, expected results, actual results and skipped checks. Device evidence MUST include relevant calibration or firmware state where required. Statistical tests MUST declare sample policy, uncertainty and acceptance rule. Benchmark results do not replace semantic verification. Do not weaken CI or tests to manufacture compatibility.

## 15. Change assessment and release gates

Before changing a platform commitment, inventory affected consumers and artifacts, compare baseline and candidate behavior, identify changed capability predicates, evaluate security and resource implications, and record affected dimensions. A change to supported targets, minimum toolchain, precision, ABI, feature availability or fallback behavior may be breaking even when source signatures are unchanged. Coordinate with api_stability.md, backward_compatibility.md, forward_compatibility.md and the planned migration and deprecation specifications. Obtain required governance approval before implementing a breaking change. Technical approval does not grant repository write or release authorization.

Release evidence MUST distinguish supported, conditionally supported, unsupported and unverified combinations. Documentation MUST identify prerequisites and actual limitations. Do not remove a target from the matrix merely to conceal a regression. Where a security issue requires withdrawing support, follow the authorized security and migration process. Keep historical evidence with its original revision and environment; do not retroactively label historical failures as passes.

## 16. Acceptance criteria

- PC-01: Every claim identifies operation, revision, environment and observable contract.
- PC-02: Host, build, target and execution roles are distinguished.
- PC-03: Source, binary, execution and security claims are independently evidenced.
- PC-04: Canonical ownership and dependency boundaries remain intact.
- PC-05: Capability identities permit approved extensions without a closed architecture list.
- PC-06: Unknown capabilities never imply support or unlimited resources.
- PC-07: Experimental and stable capabilities are distinguished.
- PC-08: Discovery records provenance and freshness and respects offline policy.
- PC-09: All mandatory predicates are evaluated before dependent execution.
- PC-10: Dynamic state is revalidated at the owning execution boundary.
- PC-11: Adaptation preserves required semantics and security.
- PC-12: Remote or simulated execution is never silently substituted.
- PC-13: Selection and retries obey operational budgets.
- PC-14: No arbitrary architecture-wide resource ceiling is introduced.
- PC-15: Arithmetic and conversions are checked before resource commitment.
- PC-16: Resource exhaustion is distinguishable from incompatibility.
- PC-17: Representation and ABI assumptions are explicit and versioned where applicable.
- PC-18: Numeric and stochastic equivalence use approved oracles.
- PC-19: Safe Rust and authorization policies are preserved.
- PC-20: Toolchain, dependency and feature evidence is recorded.
- PC-21: Unsupported and unverified combinations are explicitly identified.
- PC-22: Cancellation, partial effects and recovery preserve owning invariants.
- PC-23: Security downgrade and unauthorized disclosure are rejected.
- PC-24: Tests cover applicable positive, negative, boundary and regression scenarios.
- PC-25: Cross-compilation and simulation evidence are not overstated.
- PC-26: Breaking platform changes receive required approval and migration assessment.
- PC-27: No test or CI gate is weakened to obtain a passing result.
- PC-28: Evidence records actual outcomes and unresolved gaps.

## 17. Completion status and handoff

This document is a proposed contribution specification, not certification of platform support. The five repository files listed in section 3 were inspected at the pinned revision. No exhaustive target inventory, dependency audit, compilation, hardware execution, CI run or security assessment was performed. Component-specific target matrices, actual capability contracts, supported toolchains and measurable equivalence thresholds remain owned by their respective approved specifications and MUST be verified before implementation or release claims. No source changes or repository writes are authorized. The next planned compatibility document is format_versioning.md; it owns persistent and transferable representation evolution and MUST preserve the boundaries established here.
