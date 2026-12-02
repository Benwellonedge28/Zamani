# Zamani — Compiler Backend

## 1. Document identification

| Property | Value |
|---|---|
| Document | Compiler Backend |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/components/compiler/backend.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/components/compiler/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Translate verified target-compatible representations into execution artifacts.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve root and nested AGENTS.md, owner authorization, approved decisions and component contracts before work. Report conflicts and unresolved interfaces. This document does not authorize source changes.

---

## 5. Capability matching

Discover target ABI, instruction set, layout, runtime and supported operations. Reject unsupported requirements before emission.

---

## 6. Translation

Define checked lowering, calling conventions, relocations and representation conversions. Keep provider-specific details behind approved adapters.

---

## 7. Failure

Return structured errors for invalid IR, unsupported features, resource exhaustion and emission failures. Do not emit falsely successful artifacts.

---

## 8. Verification

Test target conformance, ABI boundaries, differential execution where available and deterministic output under declared conditions.

## 9. Integration and evidence

Record the pinned revision, applicable file contracts, producer and consumer interfaces, dependency order and verification outcomes. Preserve Safe Rust, POCO-REAF and configurable or negotiated resource budgets. Report unavailable evidence.

## 10. Prohibited practices

Do not invent repository interfaces, conceal unsupported behavior, bypass verification or introduce arbitrary architectural ceilings. Do not treat planned functionality as implemented.

## 11. Acceptance and maintenance

Review each requirement against approved component designs and map it to inspection, tests or proof. Record unresolved decisions before implementation. Update through the governance amendment process when contracts change.

---

## 12. Repository authority and ownership register

The backend is a translation boundary, not a new language implementation. Contributors MUST inspect the actual producer and consumer interfaces at the pinned revision, including applicable nested instructions, before proposing implementation. Root AGENTS.md section 40 requires approved translation interfaces, discoverable capabilities and target compatibility information. Its prohibition on malformed IR reaching artifact generation applies to every adapter, including legacy paths.

| Authority | Contract | Prohibited duplication |
|---|---|---|
| `src/frontend/semantic/` | Established source meaning | Backend-specific source type inference |
| `src/zuir/` | Universal representation and verification | Alternative universal IR |
| `src/quantum/ir/` | Canonical quantum representation | Backend-owned logical qubit identities |
| `src/compiler/` | Compilation orchestration | Independent competing compilation pipeline |
| `src/backend/mod.rs` | Backend public boundary | Target algorithms in the facade |
| `src/zhal/` | Physical hardware evidence | Competing provider discovery authority |
| `src/zur/` | Runtime orchestration | Implicit execution during emission |

The register describes ownership, not implementation completeness. Resolve actual domain-specific contracts and dependencies before implementation. Target-specific representations MAY be introduced where approved designs establish a genuine translation requirement; they MUST NOT masquerade as canonical source or universal semantics.

## 13. Mandatory file-level design contract

Every backend source file MUST have a reviewed contract containing its exact repository path, owning subsystem, purpose, non-responsibilities, allowed and forbidden imports, public and private types, signatures, input/output ownership, lifetimes, preconditions, postconditions, invariants, errors, resource accounting, concurrency, cancellation, security, persistence, compatibility, integration and acceptance evidence. Describe the actual producer and consumer of every public value. Identify the source of every target assumption and the responsible validation stage.

A proposed interface MUST be labelled proposed until reconciled with existing code. Do not introduce a new backend registry, error type, artifact identity or target descriptor merely because an existing interface is inconvenient. Record migration requirements separately from implementation claims. A facade MUST contain composition and deliberate exports rather than target translation algorithms.

For each target adapter, the design MUST additionally specify input IR dialect and version, supported operation schemas, target architecture and ABI, data layout, calling convention, relocation model, output format, external toolchain requirements, verification oracle and failure cleanup. Specify whether output is source text, assembly, bytecode, relocatable object, executable, device configuration or another approved artifact category. An adapter cannot claim support merely because it returns a string.

## 14. Target selection and capability evidence

Target selection MUST be explicit and reproducible. A target descriptor MUST distinguish architecture, execution environment, ABI, representation version, required features and toolchain compatibility wherever applicable. The exact representation belongs to the approved owning interface. Do not infer the target from host architecture, a filename suffix or a substring in a target name. Cross-compilation MUST distinguish host, build and target environments.

Separate requirements, constraints, preferences and hints. Requirements and constraints are mandatory; preferences and hints cannot authorize semantic weakening. Capability evidence MUST identify its source, scope, validity and uncertainty. Unknown support is not supported; a provider declaration is not proof of current availability; discovery is not reservation. Reuse the canonical capability and provider contracts described by ZHAL and the standard library. Do not require hardware access for an offline compilation when a trusted static target description suffices.

Dispatch MUST resolve one compatible implementation or report an explicit ambiguity or unsupported target. No fallback to a different architecture or artifact kind is permitted without explicit policy and revalidation. Target matching MUST cover required operations, data representations, precision, memory model, concurrency, effects and ABI, not merely a nominal target identifier.

## 15. Verified translation and ABI correctness

Before translation, establish the applicable IR verification result and its association with the exact input revision or immutable snapshot. A stale verification result MUST NOT authorize a changed program. Validate target legality independently of structural validity. If legalization changes the input, re-establish required invariants before emission. Unsupported constructs MUST be rejected or translated through an approved semantics-preserving mapping.

Each translation rule MUST identify its source operation contract, operand and result mapping, preconditions, effects, control-flow behavior, error behavior and target instruction or representation semantics. Preserve signedness, overflow rules, floating-point behavior, alignment, endianness, address spaces, aliasing and lifetime constraints as applicable. Host pointer width and host native byte order MUST NOT silently determine target layout. Checked arithmetic and explicit conversions are mandatory at representation boundaries.

Calling conventions MUST account for argument and return classification, register/stack placement, alignment, preserved state, variadic behavior and unwind behavior where supported. External symbol names, linkage, visibility and relocation types MUST follow the selected ABI. A successful textual emission is not evidence that an assembler, linker, loader or target accepts the result. Test ABI boundaries against an independent reference where feasible.

Quantum translation MUST preserve measurement, reset, classical feedback, parameter meaning and logical resource identity. Physical mapping, scheduling and calibration remain with their owning components. HDL translation MUST preserve clocking, sequential behavior, timing contracts and signal semantics; synthesis belongs to the approved realization boundary. Distributed translation MUST preserve communication and synchronization contracts. AI and tensor translation MUST preserve shape, numerical and precision requirements. No adapter may silently substitute an approximation unless the source contract and approved policy permit it and the resulting error is established.

## 16. Artifact lifecycle and publication

Distinguish generated, validated, linked, packaged and executable states. These are conceptual lifecycle distinctions, not newly declared Rust enum variants. The owning artifact contract MUST define the actual representation. Record target identity, artifact kind, format version, ABI, required capabilities, producer/toolchain identity, input provenance and integrity information. Record validation scope and limitations. A generated artifact MUST NOT be labelled executable simply because its producer returned success.

Emission MUST use an explicitly authorized destination or return an owned result. Stage partial output separately from published output. Validate format, lengths, offsets, sections, symbols and relocations where relevant. Publish only after required checks succeed; failed or cancelled output MUST be removed, quarantined or explicitly identified as incomplete according to the owning storage policy. Do not overwrite a previously valid artifact on failure. Linking and packaging MUST preserve the target contract and provenance rather than infer compatibility from extensions.

Cache keys MUST cover all semantic inputs, target descriptors, relevant configuration, toolchain identity, extension snapshots and format versions. Cache hits require integrity and compatibility checks. A cache entry is not a substitute for verification evidence. Persistent encodings MUST NOT depend on Rust memory layout or process-local addresses.

## 17. Resource, failure and security contracts

Operational budgets MUST be configurable or negotiated through approved policy. Account for input size, emitted bytes, temporary storage, work units, external process duration and concurrent jobs where relevant. Check arithmetic before allocating or indexing. No arbitrary maximum instruction count, register count, qubit count, target count or program size may be embedded as a universal language restriction. Representation exhaustion and target-specific constraints MUST be reported distinctly from policy exhaustion. Absence of a budget does not imply infinite resources or guaranteed recoverability from allocator failure.

Distinguish invalid input, unsupported target, unavailable toolchain, incompatible ABI, resource exhaustion, cancellation, external tool failure, malformed output and internal invariant failure through structured owning error contracts. Preserve causal context without leaking secrets. Do not convert an error to empty output, fabricated success or a different target. Document whether partial results are usable and under what validation contract.

External tools MUST be invoked only through authorized adapters, with explicit arguments, controlled environment and working directory, verified tool identity where required, and bounded output handling. Never concatenate untrusted source text into a shell command. Validate paths and prevent unintended writes outside authorized destinations. Network access, device access and execution are distinct effects requiring authorization; compilation alone grants none of them. No mandatory telemetry or hidden provider calls. Safe Rust is mandatory under repository policy; dependency and foreign-interface exceptions require the applicable review and authorization.

Cancellation MUST be cooperative where possible and propagated to owned subprocesses according to their lifecycle contract. A cancellation request is not evidence of termination. Concurrent compilation MUST isolate mutable invocation state, prevent output collisions and preserve deterministic ordering where promised. Do not publish an artifact from an invocation that has not completed its required checks.

## 18. Repository-specific migration findings

Inspection at `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee` established that `src/backend/mod.rs` declares `#[path = "legacy.rs"] mod legacy;` and exports `Backend`, `CodeGenError`, `CodeGenOutput`, `CodeGenerator`, `LlvmIrBackend`, `X86Backend`, `WasmBackend`, `QasmBackend`, `NanoBackend`, `RiscVBackend`, `MtsBackend` and `NewWasmBackendAdapter`. `BACKEND_API_VERSION` is 1 and is distinct from language, IR and toolchain versions. These are declared compatibility exports, not proof of working implementations.

The repository manager reported `src/backend/legacy.rs` missing at this commit. The root documentation requires migration from the former `src/backend.rs`; the former file's existence and contents were not verified in this inspection. Do not fabricate the missing implementation or remove compatibility exports to hide the issue. Resolve the actual module layout, identify consumers and preserve authorized behavior through a separately reviewed migration. The root also documents architecture misdispatch and misleading LLVM artifact output; those defects were not independently reproduced. They require regression fixtures and verified correction in the owning implementation before release.

The ZHAL root explicitly distinguishes provider evidence, capability, requirement, preference, constraint, hint and feasibility. It does not own backend code generation. Its documented references to both `crate::zur` and `crate::runtime` require reconciliation against actual crate declarations before adding imports. The backend root references historical paths including `src/compiler_types.rs`, `src/ir_gen.rs` and `src/ir_verify.rs`; their current existence and authority must be checked, not assumed.

## 19. Independent-file-first implementation sequence

Derive the actual dependency graph from approved file contracts. Begin with independent identities, error contracts and target/format descriptors; then configuration, resource accounting, capability and ABI contracts; then translation interfaces, validation and artifact metadata; then target-specific lowering and emission; then toolchain adapters, dispatch and orchestration; finally facade integration and end-to-end verification. This is an ordering rule, not authorization to create speculative directories or duplicate existing types.

Each file MUST be locally complete before dependent files are implemented. Freeze its public contract only after producer and consumer compatibility is established. If a later file reveals a genuine contract defect, reopen through documented review rather than adding an undocumented adapter or weakening validation. Preserve legacy interfaces only through explicit migration contracts with removal criteria.

## 20. Mandatory verification scenarios

The following scenarios define required evidence where applicable. Record fixture, target, toolchain, expected oracle, actual result and limitations. An unavailable target is not a passing test.

| ID | Scenario | Acceptance oracle |
|---|---|---|
| BE01 | Malformed IR | Rejected before emission |
| BE02 | Changed IR after verification | Stale evidence rejected |
| BE03 | Unknown target | Structured unsupported outcome |
| BE04 | Ambiguous dispatch | No silent selection |
| BE05 | Architecture mismatch | No wrong-architecture artifact |
| BE06 | Cross-compilation | Target layout independent of host |
| BE07 | Unknown capability | Not treated as supported |
| BE08 | Missing mandatory feature | Explicit rejection |
| BE09 | Integer boundary conversion | Source overflow semantics preserved |
| BE10 | Floating-point edge cases | Declared numerical contract preserved |
| BE11 | ABI arguments and returns | Independent reference agrees |
| BE12 | Relocation and symbol resolution | Valid target-specific references |
| BE13 | Unsupported operation | No fabricated replacement |
| BE14 | Quantum measurement and feedback | Approved equivalence oracle agrees |
| BE15 | HDL sequential behavior | Timing and state contract preserved |
| BE16 | Distributed synchronization | Required ordering preserved |
| BE17 | Artifact kind mismatch | Text not certified as executable |
| BE18 | Malformed tool output | Validation rejects publication |
| BE19 | Budget exhaustion | Structured failure, no valid partial artifact |
| BE20 | Cancellation during emission | Lifecycle and cleanup contract honored |
| BE21 | Tool invocation with hostile input | No unauthorized command or path effect |
| BE22 | Offline compilation | No undeclared network dependency |
| BE23 | Repeated identical compilation | Declared reproducibility contract met |
| BE24 | Changed target or toolchain | Cache invalidated or revalidated |
| BE25 | Concurrent output destinations | No corruption or collision |
| BE26 | Missing legacy module | Integration gate fails explicitly |
| BE27 | Compatibility migration | Existing authorized consumers verified |
| BE28 | Unavailable execution target | No fabricated execution evidence |

## 21. Acceptance and maintenance gates

Before approval, reviewers MUST establish that every backend file has one owner; all imports resolve; canonical IR and capability types are reused; target dispatch is correct; artifact kind and lifecycle are explicit; verification cannot be bypassed; error and cancellation paths preserve integrity; resource budgets are configurable; and supported targets have evidence appropriate to their advertised capabilities. Require actual build, lint, test and target-conformance results under repository policy. Distinguish inspection from executed verification and planned support from verified support.

Reject undocumented semantic weakening, hidden fallback, invented target support, duplicate canonical identities, arbitrary ceilings, unsafe exceptions without approval, missing module integration, fabricated artifact validity and unauthorized side effects. Documentation approval alone does not certify backend implementation. Changes to ABI, target compatibility, artifact formats or public contracts require governance review and migration evidence. Maintain a traceable record of unresolved issues and their owning components.

The backend's permanent invariant is verified meaning in, explicitly compatible and validated representation out. Execution remains a separate authorized lifecycle stage.
