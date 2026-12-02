# Zamani — POCO-REAF

## 1. Document identification

| Property | Value |
|---|---|
| Document | POCO-REAF |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/architecture/poco_reaf.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/architecture/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Translate Program Once, Compile Once, Run Everywhere, Anywhere, Forever into verifiable portability and longevity requirements without claiming universal current execution support.

---

## 3. Normative terminology

MUST and MUST NOT establish mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission, not authorization. A contract defines observable behavior and obligations at an architectural boundary. A baseline is an identified repository revision.

## 4. Authority and governing contracts

Resolve owner-authorized instructions, root `AGENTS.md`, applicable nested instructions, approved architectural decisions, component specifications, file contracts, public interfaces and contribution standards in their established order. Conflicts MUST follow governance procedures. This specification does not authorize repository writes or supersede existing approved contracts. First-party implementation MUST follow the Safe Rust policy. Operational budgets MUST be explicit and resource-aware rather than arbitrary architectural ceilings.

---

## 5. Meaning and limits

Program Once concerns reusable source semantics; Compile Once concerns reusable portable compilation products where the approved architecture permits; Run Everywhere and Anywhere concern compatible execution environments; Forever concerns durable interpretation and migration. These are architectural objectives, not guarantees that arbitrary binaries execute on incompatible hardware.

---

## 6. Portable artifact contract

Define artifact format and version, semantic model, required capabilities, dependency identities, target assumptions, integrity metadata and provenance. Preserve enough information for compatible execution or authorized migration. Do not embed host-specific paths, credentials or undocumented machine state.

---

## 7. Capability negotiation

Before execution, compare required capabilities with the actual target profile. Distinguish supported, unsupported and unknown requirements. Reject unsupported mandatory semantics or select an explicitly authorized equivalent lowering. Never silently replace quantum execution with a classical approximation.

---

## 8. Compilation and specialization

Separate portable compilation products from target-specific lowering and linking. Record specialization inputs and resulting artifact identity. Reuse validated products when compatibility permits; report when target-specific compilation is necessary rather than claiming it did not occur.

---

## 9. Longevity and offline use

Version formats and semantic contracts. Preserve migration tools or documented interpretation rules. Resolve dependencies by stable identities and integrity evidence. Offline execution MUST fail explicitly when required dependencies are unavailable; network access must not be silently introduced.

---

## 10. Verification matrix

Test representative compatible targets, missing capabilities, version mismatch, corrupt artifacts, deterministic transformations and migration round trips. For nondeterministic semantics compare specified distributions or invariants, not arbitrary identical outputs. Record untested targets separately.

---

## 11. Acceptance

A portability claim MUST identify the artifact, target profiles, versions, verification evidence and exclusions. Reject claims of perpetual compatibility without a migration and interpretation strategy. Changes that reduce portability require an approved architectural decision.
---

## 12. Scope and claim classification

Every portability claim MUST specify whether it concerns source, semantic model, portable artifact, target artifact, execution environment or persisted state. Evidence for one classification MUST NOT establish another. A successful host build is not evidence of cross-target execution. A simulator result is not evidence of physical hardware support.

| Claim | Required evidence |
|---|---|
| Source portability | Parsing, typing and semantic validation under identified language versions |
| Portable compilation | Artifact validation and reuse across declared compatible profiles |
| Native execution | Target-specific execution and observable contract verification |
| Offline operation | Execution with network access disabled and dependencies available locally |
| Long-term readability | Versioned decoding and migration fixtures |

## 13. Program Once contract

The language-facing semantic contract MUST remain independent of incidental host architecture, operating system and provider details. Target-specific functionality MUST be expressed through explicit capabilities or approved extensions. Source-level conditional behavior MUST identify its semantic consequences. Contributors MUST NOT hide target-specific behavior behind identical interfaces with incompatible guarantees.

Acceptance requires a source fixture, declared semantic version, expected observable behavior and a record of each supported profile. Unsupported profiles MUST be reported separately.

## 14. Compile Once contract

The approved compilation architecture MUST identify the reusable compilation boundary. The artifact producer MUST document which transformations precede that boundary and which remain target-specific. The consumer MUST validate artifact identity, version, capabilities and integrity before use.

Reuse MUST be conditional on semantic compatibility, not filename equality. Target specialization, linking, relocation and hardware calibration MUST be disclosed when required. No contributor MAY represent repeated target compilation as direct reuse of an unchanged executable.

## 15. Run Everywhere contract

Execution eligibility MUST be derived from the target's actual capabilities and the artifact's requirements. The target profile MUST identify applicable instruction semantics, data representation, runtime interfaces, resource availability and execution restrictions. A profile MUST distinguish measured, declared and unknown capabilities.

An unknown mandatory capability MUST prevent an unconditional compatibility claim. A compatible target with insufficient current resources MUST be classified as resource constrained rather than semantically unsupported.

## 16. Run Anywhere contract

Execution MUST NOT require a particular network, registry, cloud provider, geographical location or identity service unless the program explicitly requires that capability. The runtime MUST distinguish intrinsic program dependencies from optional operational services. Local execution MUST NOT silently transmit source, artifacts, execution state or diagnostics.

Offline preparation MUST enumerate required dependencies, licenses, integrity evidence and target support. Missing local material MUST produce an actionable diagnostic without silently contacting a remote service.

## 17. Forever contract

Longevity is a maintained engineering obligation, not a guarantee of infinite physical availability. Artifact interpretation MUST be versioned independently of implementation release numbers where necessary. Maintainers MUST preserve specifications, representative fixtures, migration procedures and integrity information for supported historical formats.

Removal of a reader or semantic feature MUST follow compatibility governance. Where migration cannot preserve semantics, the migration MUST refuse or explicitly report the loss and require applicable approval. Original artifacts MUST remain recoverable during migration.

## 18. Semantic preservation across compilation stages

Each transformation MUST identify its input and output contracts, preconditions, preserved observables and permitted changes. Verification MUST address the actual semantic model, including effects, exceptional behavior, resource ownership and numerical or probabilistic semantics where applicable.

The native AST MUST NOT become a target-specific execution representation. ZUIR and domain IR ownership MUST follow approved component contracts. A target adapter MUST NOT redefine source semantics. Where an equivalence proof is unavailable, the contributor MUST record the verification method and residual uncertainty rather than assert formal equivalence.

## 19. Artifact manifest contract

The following is an illustrative logical record, not an approved wire format or a new implementation interface. Existing canonical types MUST be reused.

```yaml
artifact_identity: <canonical identity>
format_version: <declared version>
semantic_contract: <versioned reference>
producer: <toolchain identity>
source_provenance: <content identity>
required_capabilities: <canonical capability references>
optional_capabilities: <canonical capability references>
dependencies: <resolved identities and integrity evidence>
target_assumptions: <declared assumptions>
verification_evidence: <references>
```

The manifest MUST NOT contain secrets or undocumented host-specific state. Integrity verification MUST use an approved mechanism. Unknown mandatory fields MUST NOT be silently discarded. A manifest alone MUST NOT establish trust in its producer.

## 20. Capability matching procedure

1. Validate the artifact and resolve its semantic contract.
2. Obtain the target profile through the authoritative capability interface.
3. Evaluate mandatory and optional requirements separately.
4. Identify approved equivalent lowerings, if applicable.
5. Evaluate invocation resource budgets and policy restrictions.
6. Produce a decision with evidence and diagnostic reasons.
7. Revalidate material assumptions when the target or artifact changes.

The procedure MUST NOT duplicate capability ownership. Optional features MAY be omitted only when the semantic contract permits omission. The decision MUST distinguish incompatible, unknown, resource-limited and policy-denied conditions.

## 21. Resource and scalability requirements

Portability MUST NOT depend on arbitrary hardcoded qubit counts, worker counts, memory capacities, program sizes or execution durations. Resource limits MUST originate from declared target capabilities, explicit invocation budgets, policy or representational constraints. Arithmetic MUST be checked where overflow could invalidate a decision.

A resource-constrained invocation MUST return a documented failure or approved partial result. It MUST NOT silently truncate a program or substitute a smaller problem. A representational limit MUST be documented with its rationale and migration implications.

## 22. Classical and numerical execution

Classical portability MUST account for integer widths, overflow semantics, floating-point behavior, byte order, alignment and external effects as applicable. The semantic contract MUST define which differences are observable and which are permitted. Numerical tolerances MUST derive from the algorithm, error analysis or approved specification, not from a convenient passing threshold.

Verification MUST include boundary values and representative incompatible assumptions. Exact arithmetic and approximate arithmetic MUST NOT be conflated.

## 23. Quantum execution

Quantum portability MUST preserve the declared quantum model, operation semantics, measurement behavior and classical feedback obligations. Hardware topology, calibration, pulse realization and scheduling belong to their approved owners. A portable circuit MUST NOT be represented as a universally executable physical pulse program.

Verification MUST distinguish ideal simulation, noisy simulation and physical execution. Statistical acceptance MUST identify the reference distribution or invariant, sampling assumptions and uncertainty. Classical substitution MUST NOT be presented as physical quantum execution.

## 24. Hybrid and distributed execution

Hybrid and distributed contracts MUST identify communication, synchronization, ordering, failure and consistency assumptions. Target selection MUST preserve required coordination semantics. Partial failure MUST NOT be reported as complete execution. Retries MUST respect idempotency and externally observable effects.

Portable checkpoints MUST identify compatible state formats and recovery boundaries. Migration MUST NOT imply that an arbitrary live process or unknown quantum state can be transferred without an approved mechanism.

## 25. External formats and interoperability

Importers and exporters MUST declare supported versions and semantic coverage. Translation MUST report unsupported operations, extensions and lossy conversions. External format identifiers MUST NOT replace canonical internal identities without an approved mapping.

Round-trip tests MUST compare the contractually relevant semantics rather than assume textual identity. Format-specific behavior MUST remain at the appropriate adapter boundary.

## 26. Security and sovereignty

Artifact validation MUST precede execution of untrusted content. Capability authorization MUST remain distinct from capability availability. A portable artifact MUST NOT acquire additional privileges merely because a target provides them. Dependency acquisition, remote execution and telemetry MUST follow explicit policy and authorization.

First-party implementation MUST follow the Safe Rust policy and applicable approved exception procedures. Portability MUST NOT be used to justify bypassing isolation, integrity verification or repository security requirements.

## 27. Reproducibility and dependency closure

Build evidence MUST identify the source revision, toolchain, resolved dependency identities, relevant configuration and target profile. Reproducibility claims MUST distinguish byte-identical artifacts from semantically equivalent outputs. Nondeterministic inputs MUST be identified and controlled where the contract requires it.

A cached artifact MUST be validated against its complete relevant input identity. Cache hits MUST NOT bypass required integrity or compatibility checks. Danga integration MUST consume approved package and build contracts rather than introduce competing dependency ownership.

## 28. Compatibility and migration procedure

A proposed format or semantic change MUST identify affected producers, consumers and historical artifacts. The contributor MUST prepare compatibility fixtures before claiming support. Migration MUST validate the source, produce a separately identified result, verify preserved semantics and retain the original until acceptance.

Failure MUST leave the original intact. Unsupported historical versions MUST produce explicit diagnostics. Compatibility exceptions MUST follow architectural decision and governance procedures.

## 29. Verification and negative cases

| Case | Required observable result |
|---|---|
| Missing mandatory capability | Explicit rejection or approved equivalent lowering |
| Unknown semantic version | No unconditional execution claim |
| Corrupt artifact | Integrity or structural validation failure |
| Exhausted budget | Documented resource outcome without silent truncation |
| Offline dependency absent | Explicit local dependency diagnostic |
| Incompatible migration | Original preserved and incompatibility reported |
| Unauthorized target capability | Policy denial despite technical availability |
| Changed calibration or target profile | Relevant compatibility assumptions revalidated |

Tests MUST use the actual applicable interfaces. A mocked capability profile establishes matching behavior, not hardware availability. Untested cases MUST remain visible in the evidence register.

## 30. Portability evidence register

Each contribution affecting POCO-REAF MUST record the baseline revision, affected contracts, artifact identities, target profiles, verification procedures, actual outcomes, exclusions, unresolved decisions and reviewer disposition. Evidence MUST distinguish observed results from planned tests. The register MUST NOT include credentials or unnecessary private environment details.

## 31. File-level integration obligations

Each affected file contract MUST identify its responsibility for portable semantics, target assumptions, versioning, resource behavior, errors and verification. Foundational types and interfaces MUST precede dependent implementations. Canonical types MUST be reused. If a required foundational contract is absent or contradictory, dependent work MUST be blocked or restricted pending resolution.

## 32. Acceptance gates

A contribution MUST NOT be accepted as POCO-REAF compliant until applicable semantic, capability, resource, security, compatibility and evidence gates are satisfied. A gate marked not applicable MUST include a rationale. A failed or unexecuted gate MUST NOT be recorded as passed. Reviewers MUST distinguish design readiness from implemented and verified support.

## 33. Maintenance and final declaration

Maintainers MUST reassess affected portability claims when semantic contracts, artifact formats, dependencies, target profiles or security policies change. Regression evidence MUST remain traceable to its baseline. Proposed changes MUST follow the applicable architectural decision process.

POCO-REAF is a universal architectural direction whose individual claims require bounded, reproducible evidence. No contributor, automated agent or component MAY declare universal present-day compatibility or perpetual execution merely from adherence to this document.

End of `CONTRIBUTION/architecture/poco_reaf.md`.
