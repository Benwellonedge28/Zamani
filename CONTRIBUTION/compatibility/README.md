# Zamani Compatibility Governance

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/compatibility/README.md |
| Authority | Root AGENTS.md and applicable approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | All existing and future components |

## 2. Purpose and boundaries

Compatibility MUST preserve the approved meaning and observable guarantees of an interface under explicitly identified conditions. This directory governs how compatibility commitments are declared, assessed, evolved, verified and retired. It does not establish new language semantics, implement version negotiation, authorize breaking changes or promise indefinite availability of external hardware and services. MUST, MUST NOT, SHOULD and MAY inherit the root handbook's normative meanings. POCO-REAF is a long-term architectural objective: adaptation, interpretation, translation or recompilation may be necessary, and their conditions MUST be disclosed.

## 3. Repository reconciliation

The Repository Manager confirmed the pinned CONTRIBUTION directory inventory and the absence of its compatibility subtree at the recorded baseline. Root AGENTS.md sections 57, 58 and 75 establish schema evolution, intentional authorized API changes and long-term compatibility. The recovered cumulative archive contains the existing documentation and compatibility-testing specifications. Those specifications record observations of src/stdlib/contract.rs and src/zur/version.rs: distinct compatibility dimensions and runtime version categories must not be conflated. These are inherited inspection observations, not a new source audit. Direct source retrieval in this continuation was unsuccessful; the underlying contracts MUST be rechecked before integration. The architecture inventory uses illustrative CONTRIBUTING paths; actual CONTRIBUTION paths govern this work. No rename is authorized.

## 4. Directory navigation and ownership

| Document | Procedural responsibility |
|---|---|
| README.md | Shared governance, claim admission and coordination |
| api_stability.md | Public API commitments and evolution |
| backward_compatibility.md | Older consumers, inputs and artifacts |
| forward_compatibility.md | Newer inputs, unknown extensions and negotiation |
| platform_compatibility.md | Target capabilities, portability and environment constraints |
| format_versioning.md | Persistent and transferable schema evolution |
| migration.md | Authorized transition, validation and recovery |
| deprecation.md | Notice, replacement, retirement and support policy |

Companion documents are planned, not asserted to exist or be approved. Each owns its specific procedure; this overview owns shared admission requirements. Component owners retain authority over their actual interfaces. Testing/compatibility_testing.md owns testing procedures; documentation/api_documentation.md owns presentation of public contracts. Governance owns authorization and conflicts. No new global version type, compatibility registry or representation is introduced.

## 5. Compatibility claims

A claim MUST identify the owning interface, contract revision, producer and consumer revisions, direction, dimensions, supported environment, feature predicates, required capabilities, security assumptions, expected equivalence, known exclusions and evidence. A claim MUST distinguish a design promise from measured conformance. A declaration of stability is not a proof of implementation maturity. Matching version strings alone do not establish compatible semantics. Compatibility MUST NOT be inferred transitively without evidence that intermediate assumptions compose. A claim without a defined consumer and observable contract is incomplete.

## 6. Dimensions and direction

Assess applicable source, binary, behavioral, semantic, serialized-data, platform, extension and documentation contracts independently. The list is descriptive and extensible, not an exhaustive runtime enumeration. Source compatibility does not imply binary compatibility; successful decoding does not imply semantic equivalence; successful compilation does not imply correct execution. ABI layout, calling conventions, ownership and lifetime obligations require their own evidence. Backward and forward compatibility MUST identify which producer emits data and which consumer receives it; terms such as old and new without roles are insufficient. Round-trip preservation is a distinct claim from successful import. Unknown extensions MUST NOT be silently discarded when preservation is required; unsupported semantics MUST NOT be executed as if understood.

## 7. Authority and admission workflow

Before change preparation, resolve instructions, record an immutable baseline, inspect the canonical declaration, implementation, public exports, consumers, serialization, features, targets and existing verification. Identify affected commitments and proposed changes. Compare observable behavior under equivalent assumptions. Classify each affected dimension and record the evidence or unknown status. If a mandatory guarantee would change, isolate the affected work and follow governance authorization and architectural conflict procedures. Review migration and security consequences before requesting approval. Technical approval, repository write authorization and release approval are separate. Absence of a discovered consumer does not prove absence of downstream reliance.

## 8. Independent-file-first design

Compatibility requirements MUST be incorporated into foundational contracts before dependent files are implemented: identities, errors, version semantics, configuration, limits, capabilities, traits and data representations as dictated by the actual dependency graph. Do not create a second canonical identity or version parser to simplify a downstream adapter. Identify future extension points without inventing their semantics. If a later requirement conflicts with a foundational contract, record the conflict and compatibility assessment before changing it. The goal is stable engineering contracts, not prohibition of justified corrections.

## 9. Capability and resource boundaries

Compatibility does not require executing work beyond authorized or available resources. Budgets MUST derive from policy, negotiated capabilities, input representation, security requirements and actual resources rather than arbitrary architectural ceilings. Distinguish representational bounds and protocol constants from mutable operational limits. A resource-limited outcome MUST remain distinguishable from incompatibility, invalid input and successful completion. Resource checks MUST occur before irreversible effects where possible; cancellation and partial results MUST retain their documented semantics. Older clients MUST NOT bypass current safety policies merely because their original environment permitted an operation.

## 10. Security and privacy

Treat version identifiers, manifests, serialized inputs, migration artifacts and capability declarations from external parties as untrusted. Validate before use. Negotiation MUST NOT silently downgrade required security properties. Authentication is not authorization. Compatibility adapters MUST preserve isolation, confidentiality, integrity and least privilege; no hidden network calls, telemetry or remote control may be introduced. A previously accepted insecure behavior is not automatically a permanent obligation. Security-driven incompatible changes require the relevant governance process and clear communication of affected consumers. Never use an unsafe code exception as an implicit compatibility mechanism.

## 11. Domain-specific reconciliation

Compiler changes MUST distinguish grammar acceptance, AST and semantic representation, ZUIR and domain lowering, verified target translation and execution. Quantum compatibility MUST distinguish circuit semantics, measurement distributions, noise assumptions, logical encoding, hardware capabilities and timing; statistical evidence must declare its oracle and conditions. Runtime contracts MUST distinguish API, ABI, protocol and service versions. Danga changes MUST consider package metadata, dependency resolution, lockfiles, artifact provenance, offline access and reproducible builds. Distributed systems MUST account for mixed-version nodes, ordering, retries, duplicate messages and partial failures. Accelerator and HDL claims MUST identify physical and target-specific assumptions. Future domains inherit these obligations through approved extension boundaries, not by forcing new closed enums or fixed architecture limits.

## 12. Change assessment record

Each assessment MUST record candidate and baseline revisions, affected paths, owning contracts, observed current behavior, proposed behavior, compatibility dimensions, producer/consumer pairs, supported conditions, security and resource effects, evidence, migration needs, approval disposition and unresolved dependencies. Record unknowns rather than assigning false compatibility. A local path/revision/section reference is sufficient until an approved global identifier scheme exists. Do not introduce new executable formats or registries through documentation-only work. A change that preserves one dimension but breaks another MUST identify both outcomes.

## 13. Migration and retirement coordination

Where a change requires migration, define admissible source and destination versions, prerequisites, conversion invariants, validation, loss policy, failure handling and recovery before release. Preserve originals where the approved policy allows and verify durable output before irreversible replacement. Repeated migration and interrupted migration MUST have defined behavior. Retirement MUST identify affected consumers, replacement availability, supported transition conditions and approved notice obligations. No universal support duration or migration deadline is invented by this overview. An unsupported capability MUST be explicitly rejected instead of being simulated as success.

## 14. Verification and evidence

Use the actual supported feature and target matrix and the owning specification's oracle. Tests MUST include positive, negative, boundary and regression behavior as applicable, including mixed versions, unknown fields, invalid encodings, capability mismatches, exhausted budgets and cancellation. Historical fixtures MUST identify provenance and remain immutable unless deliberately superseded. Compare semantic behavior separately from bytes where canonical serialization is not promised. Statistical outcomes require justified tolerances and decision rules. A successful compile or one passing test is not proof of every compatibility dimension. Record exact commands, toolchain, revisions, conditions, outcomes and unexecuted checks. Do not weaken assertions or CI to obtain a pass.

## 15. Acceptance matrix

| Scenario | Required disposition |
|---|---|
| Version strings match but semantics differ | Reject equivalence claim |
| Old consumer receives supported new encoding | Verify documented direction and semantics |
| Unknown mandatory extension | Reject unsupported execution |
| Unknown preservable optional extension | Verify round-trip preservation |
| Same source compiles but behavior changes | Assess behavioral and semantic impact |
| Binary lacks required target capability | Reject or use explicitly approved adaptation |
| Budget exhausted during conversion | Report resource-limited outcome, preserve required invariants |
| Security negotiation weakens mandatory policy | Reject downgrade |
| Migration is interrupted | Verify documented recovery and original-data policy |
| Compatibility test skipped | Record unverified claim |
| Unapproved breaking change | Block acceptance and escalate |
| New component proposes duplicate canonical version type | Require ownership reconciliation |
| Planned companion document is absent | Do not treat it as approved authority |
| Historical fixture differs from approved contract | Register conflict; do not silently redefine oracle |

## 16. Completion and outstanding decisions

This overview is documentation-ready when its authority, navigation, boundaries, shared claims, verification obligations and unresolved decisions are reconciled. It does not confer implementation or production readiness. Repository-wide support windows, release compatibility matrices, migration policies and automated gates require separate approved decisions. Complete source-level inspection and cross-document validation remain outstanding. No executable tests, source modifications, commits or pull requests were performed in this assignment. Any changed baseline requires impact review before integration.

Compatibility exists to preserve meaning and maintainability across generations, not to conceal unsupported behavior. Zamani MUST evolve through explicit contracts, accountable resources, verified transitions and authorized decisions.

End of CONTRIBUTION/compatibility/README.md.
