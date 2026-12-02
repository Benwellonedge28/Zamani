# Zamani — Interoperability

## 1. Document identification

| Property | Value |
|---|---|
| Document | Interoperability |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/architecture/interoperability.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/architecture/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Establish explicit and verifiable translation contracts between Zamani and external languages, formats, runtimes and hardware providers.

---

## 3. Normative terminology

MUST and MUST NOT establish mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission, not authorization. A contract defines observable behavior and obligations at an architectural boundary. A baseline is an identified repository revision.

## 4. Authority and governing contracts

Resolve owner-authorized instructions, root `AGENTS.md`, applicable nested instructions, approved architectural decisions, component specifications, file contracts, public interfaces and contribution standards in their established order. Conflicts MUST follow governance procedures. This specification does not authorize repository writes or supersede existing approved contracts. First-party implementation MUST follow the Safe Rust policy. Operational budgets MUST be explicit and resource-aware rather than arbitrary architectural ceilings.

---

## 5. Adapter ownership

External parsers, serializers and provider-specific interfaces MUST remain in their authorized adapter boundaries. Canonical representations MUST NOT import external syntax or vendor-specific types solely to simplify conversion. Verify actual adapter paths and supported versions.

---

## 6. Mapping specification

Document source and destination versions, type mapping, identities, units, numeric precision, operation semantics, effects, control flow, capabilities and unsupported constructs. Define whether each mapping is exact, conditional, lossy or unsupported.

---

## 7. Import procedure

Validate input size and structure against configured budgets; parse using the appropriate format contract; resolve symbols and types; validate semantics; lower into the canonical representation; verify the result and retain provenance. Report unsupported constructs with source context.

---

## 8. Export procedure

Validate canonical input and target capabilities before translation. Require explicit authorization for semantic loss. Preserve identifiers and metadata where supported. Emit a structured report of transformations, unsupported features and compatibility assumptions.

---

## 9. External execution

Negotiate provider capabilities, authentication and resource policy before submission. Separate job identity from program identity. Define cancellation, retries, partial results and result validation. Never expose secrets in artifacts or diagnostics.

---

## 10. Verification strategy

Use independently established reference fixtures, malformed inputs, version mismatches and round-trip tests. Compare semantic equivalence rather than textual equality where formatting differs. For lossy mappings verify the declared loss report; for unsupported mappings verify rejection.

---

## 11. Acceptance

Every adapter MUST have an identified owner, supported-version matrix, explicit loss policy, resource contract and reproducible verification evidence. Do not claim compatibility with untested external formats or providers. Changes to canonical semantics require separate architectural approval.

---

## 12. Interoperability classification and baseline

Before designing an adapter, the contributor MUST identify the exact source and destination contracts, their versions, applicable nested instructions, canonical owners, existing adapters and verification fixtures at an immutable repository revision. Record inspected paths and unresolved access restrictions. A proposed adapter is not evidence of an implemented adapter.

| Boundary | Required contract | Forbidden shortcut |
|---|---|---|
| Source language | Grammar, semantics and diagnostics | Treating syntax similarity as semantic equivalence |
| Intermediate representation | Types, effects, operations and invariants | Introducing foreign types into canonical IR |
| Artifact format | Encoding, version, integrity and dependencies | Assuming a successful decode establishes validity |
| ABI | Calling convention, layout, ownership and error propagation | Assuming identical host layouts |
| Hardware provider | Capabilities, execution and result semantics | Assuming all devices implement the same operations |
| Package ecosystem | Identity, dependency resolution and trust | Executing imported build scripts implicitly |

An adapter MUST declare its supported direction independently. Import support does not establish export support; format support does not establish execution support. Record each direction as proposed, implemented, verified, unsupported or blocked, with evidence for the claimed state.

## 13. Mapping inventory and semantic obligations

Each supported construct MUST have an identifiable mapping record containing source version and construct, destination contract, preconditions, transformation, preservation obligations, failure conditions and verification references. The record MUST identify the responsible canonical owner. The following classification applies to each mapping, not merely to the adapter as a whole.

| Classification | Required behavior |
|---|---|
| Exact | Preserve all observable semantics under the stated contract |
| Conditional | Check every required precondition before accepting the mapping |
| Lossy | Identify observable loss and obtain explicit applicable authorization before conversion |
| Unsupported | Reject with a structured diagnostic; do not fabricate a substitute |

A conditional mapping with an unsatisfied precondition MUST NOT silently become lossy. Unknown constructs MUST NOT be discarded if they may affect behavior. Preserving opaque data for later round trips is distinct from understanding or executing that data. A successful conversion MUST carry sufficient provenance to identify the mapping version and applicable assumptions.

## 14. Representation and identity

Adapters MUST distinguish source identifiers, canonical identities, external handles and execution identifiers. A source identifier may map to a canonical identity only through the authoritative identity contract. Scope, aliasing, symbol resolution and reference lifetimes MUST survive conversion or produce an explicit failure. Identity collision detection MUST precede publication of the converted artifact.

An adapter MUST NOT create an alternative canonical AST, ZUIR or domain IR merely because an external format uses a different representation. External ASTs and transport structures MAY exist inside the appropriate adapter. Their lifetime and visibility MUST be bounded by the translation contract. External names and numeric handles MUST NOT be assumed globally unique.

## 15. Classical and numerical interoperability

Mapping contracts MUST specify integer widths, signedness, overflow behavior, floating-point representation, rounding, exceptional values, ordering, units, alignment and endianness wherever observable. Conversion MUST distinguish exact representation from numerical approximation. Tolerances MUST derive from the applicable numerical contract and workload, not arbitrary universal constants.

For arrays and tensors, specify shape, stride, layout, indexing, aliasing and ownership. A layout conversion MUST account for allocation and copying costs. For control flow, preserve evaluation order, short-circuit behavior, exception semantics and externally visible effects. Test boundary values, nonrepresentable values, empty collections and incompatible shapes.

## 16. Quantum interoperability

Quantum format adapters MUST use the authoritative quantum IR and its verified integration with ZUIR where applicable. They MUST distinguish logical qubits from physical device identifiers. Mapping MUST account for register ordering, gate parameters and units, control modifiers, measurement basis, classical feedback, reset, global versus relative phase, timing and noise assumptions when those properties are observable.

OpenQASM, QIR and other external formats MUST be handled according to their actual supported versions and component contracts. Naming a format here does not establish existing implementation or conformance. A circuit adapter MUST NOT invent calibration, routing or scheduling data. Provider-specific physical instructions MUST be interpreted by the responsible hardware or target boundary.

Verification MUST use appropriate independent mathematical references: exact small-system comparisons where feasible, invariant checks and statistically justified comparisons for sampled outputs. Statistical agreement alone MUST NOT be represented as a proof of general semantic equivalence. Unsupported dynamic control, nonunitary behavior or hardware capabilities MUST be rejected or handled through an explicitly approved mapping.

## 17. ABI and foreign execution boundaries

An ABI adapter MUST declare calling convention, representation, alignment, allocation ownership, lifetime, thread safety, error transport and version compatibility. Foreign pointers and handles MUST NOT be interpreted as trusted Rust references without a valid safety contract. First-party code MUST comply with the Safe Rust policy; any required exception MUST follow the governing approval and audit procedure rather than being concealed in generated glue.

An ABI contract MUST specify which party allocates and releases each resource, whether borrowing is permitted, how cancellation affects outstanding calls and how failures are reported. Unwinding MUST NOT cross a boundary that does not support it. Test invalid handles, incompatible versions, ownership transfer and cleanup on failure.

## 18. Capability negotiation and target admission

The adapter MUST derive required capabilities from validated semantics and compare them against an authoritative target capability description. Capability evidence MUST identify its source, version and validity conditions. Unknown capability status MUST NOT be treated as support.

The admission sequence MUST establish semantic requirements, discover target capabilities, check compatibility, evaluate resource feasibility, resolve authorized transformations, and verify the resulting target contract before execution. A rejected target MAY be replaced by another authorized target, but fallback MUST preserve declared semantics and policy. Simulation MUST NOT be reported as physical hardware execution.

## 19. Resource accounting and cancellation

Import, export and execution MUST account for input bytes, decoded structure, recursion, intermediate representations, memory, computation, output size, concurrency and external requests as applicable. Limits MUST come from caller policy, negotiated capability or measured resource availability. Absence of a policy limit MUST NOT imply infinite physical resources. Arithmetic used for size and allocation calculations MUST be checked.

Streaming adapters MUST define ordering, backpressure, incomplete-record handling and publication boundaries. Cancellation MUST propagate through owned work and release resources according to their contracts. A partially converted artifact MUST NOT be published as complete. Resource exhaustion MUST be distinguishable from malformed input and unsupported semantics.

## 20. Security, privacy and sovereignty

External inputs and provider responses MUST be treated as untrusted. Validate structure before semantic interpretation and enforce authorization before external effects. Parsing MUST NOT execute embedded code, fetch remote references or disclose local files implicitly. External communication MUST be explicitly permitted by applicable policy; offline conversion MUST remain available wherever dependencies and semantics permit it.

Credentials MUST remain outside serialized artifacts, diagnostics and replay records. Provider responses MUST be validated against the expected job, artifact and result contract. Integrity verification does not replace semantic validation. External extensions MUST NOT gain authority merely by declaring a capability.

## 21. Versioning and migration

The supported-version matrix MUST distinguish input syntax, semantic contract, adapter implementation, destination format and provider protocol versions. Version ranges MUST be justified by conformance evidence. Unknown major versions MUST NOT be accepted through optimistic parsing. Forward-compatible opaque fields MAY be retained when the governing format permits this and their interpretation is not required for safe execution.

Migration MUST identify the source and destination versions, transformations, irreversible losses, validation and rollback or recovery strategy. Preserve the original artifact when conversion is irreversible unless authorized policy explicitly provides otherwise. Deprecation MUST identify affected consumers and a supported migration path.

## 22. POCO-REAF and reproducibility

Interoperability MUST preserve portable semantics independently of a particular provider, host or network service. Target-specific lowering MAY occur after portable compilation when required by the target contract. Record the adapter version, source artifact identity, target capabilities, mapping policy, dependency identities and reproducibility conditions. Nondeterministic results MUST identify the relevant randomness or external state where available.

Offline replay MUST distinguish reproducible translation from external execution that cannot be reproduced without the original environment. Do not claim perpetual compatibility with an unavailable provider. Long-term preservation SHOULD retain versioned specifications, portable artifacts and verification fixtures under the applicable retention policy.

## 23. Integration and implementation order

Before implementation, identify the existing canonical types, diagnostics, resource policy, capability interfaces and verification contracts. Independent mapping descriptors, validation rules and error contracts SHOULD precede dependent conversion and execution orchestration. Actual file paths MUST be derived from the inspected repository and approved design, not invented by this handbook.

Each file-level contract MUST state its responsibility, public interfaces, dependencies, invariants, ownership, failure behavior, resource obligations, compatibility and tests. Registration and module exports MUST follow the applicable component instructions. An adapter MUST NOT modify unrelated canonical contracts to simplify its implementation; necessary changes require separate architectural review.

## 24. Verification matrix

| Scenario | Required observable result |
|---|---|
| Supported exact mapping | Verified destination semantics and provenance |
| Conditional mapping, failed precondition | Structured rejection without publication |
| Lossy mapping, no authorization | Rejection before irreversible transformation |
| Unknown semantic extension | Rejection or explicitly non-executable preservation |
| Invalid reference or identity collision | Diagnostic identifying affected construct |
| Incompatible target capability | Admission failure before submission |
| Resource exhaustion or cancellation | Typed outcome and verified cleanup |
| Malformed provider response | Rejection without accepting unverified results |
| Offline operation | No unauthorized network access |
| Version migration | Verified transformation and declared loss report |

Fixtures MUST include independently established expected outcomes. Round-trip tests MUST distinguish textual, structural and semantic equivalence. A pair of mutually incorrect converters can pass a round-trip test; independent reference checks are therefore required. Record skipped tests and their reasons. Do not weaken assertions to obtain a passing result.

## 25. Evidence register

The following is an illustrative review record, not a mandated executable schema. The authoritative evidence format MUST be used where one exists.

```yaml
adapter_review:
  repository_revision: required
  owner: required
  inspected_paths: []
  source_contract: required
  destination_contract: required
  direction: required
  supported_versions: []
  mapping_records: []
  capability_evidence: []
  resource_policy: required
  loss_authorizations: []
  verification_results: []
  unresolved_blockers: []
  acceptance_state: pending
```

Evidence MUST identify the exact revision and scope tested. Empty evidence fields MUST NOT be interpreted as successful checks. Secrets and confidential external data MUST be excluded or redacted according to policy.

## 26. Acceptance gates and maintenance

An adapter design is ready for implementation only when ownership, mapping inventory, capability requirements, resource contracts, security boundaries, compatibility and verification procedures are complete and unresolved architectural decisions are disclosed. Implementation acceptance additionally requires actual verification evidence for the claimed supported scope. Production acceptance requires applicable integration, security, compatibility and operational gates; a documentation review alone cannot establish production readiness.

Changes to external specifications, provider capabilities, canonical semantics or dependencies MUST trigger impact assessment. Revalidate affected mappings and update the supported-version matrix. Report regressions, unsupported behavior and stale evidence without silently expanding compatibility claims. Retire adapters through approved migration and deprecation procedures.

## 27. Final declaration

Interoperability is an explicit, verified translation between independently governed contracts. It MUST NOT compromise Zamani's canonical architecture, security, resource accountability or semantic correctness. This proposed specification remains subordinate to the engineering constitution and applicable approved component contracts.

End of `CONTRIBUTION/architecture/interoperability.md`.
