# Zamani — Architectural Principles

## 1. Document identification

| Property | Value |
|---|---|
| Document | Architectural Principles |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/architecture/architectural_principles.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/architecture/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define the invariant architectural properties that contributors must preserve while evolving Zamani.

---

## 3. Normative terminology

MUST and MUST NOT establish mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission, not authorization. A contract defines observable behavior and obligations at an architectural boundary. A baseline is an identified repository revision.

## 4. Authority and governing contracts

Resolve owner-authorized instructions, root `AGENTS.md`, applicable nested instructions, approved architectural decisions, component specifications, file contracts, public interfaces and contribution standards in their established order. Conflicts MUST follow governance procedures. This specification does not authorize repository writes or supersede existing approved contracts. First-party implementation MUST follow the Safe Rust policy. Operational budgets MUST be explicit and resource-aware rather than arbitrary architectural ceilings.

---

## 5. Semantic ownership

Every semantic concept MUST have one authoritative contract. Consumers MUST reference canonical identities and types instead of inventing equivalent local representations. Distinct representations are permitted only with explicit conversion and loss semantics.

---

## 6. Separation of concerns

Separate source representation, semantic analysis, intermediate representation, transformation, target mapping and execution. Parsing MUST NOT silently perform target selection. Optimization MUST preserve declared observable behavior. Runtime policy MUST NOT redefine source semantics.

---

## 7. Safety and failure

Validate untrusted inputs before use. Represent recoverable failures through typed results and preserve diagnostic context. Do not convert unsupported operations into successful no-ops. Unsafe exceptions require the constitutional approval process; dependency safety claims require evidence.

---

## 8. Resource and execution model

Derive resource budgets from invocation configuration, target capability, representation constraints and available resources. Use checked arithmetic and fallible allocation where required by the contract. Define cancellation, cleanup and partial-result semantics. Fixed protocol widths are not arbitrary limits when justified.

---

## 9. Determinism and reproducibility

Specify deterministic behavior where required and explicitly identify nondeterministic operations. Capture seeds, configuration, versions and relevant execution conditions. Quantum measurement and distributed scheduling MUST NOT be misrepresented as universally deterministic.

---

## 10. Architectural tradeoffs

Document alternatives, semantic consequences, dependency costs, security exposure and compatibility impact. A performance improvement MUST NOT silently weaken correctness. Escalate incompatible architectural requirements through approved decision procedures.

---

## 11. Verification and acceptance

Require invariant tests, boundary failure cases, resource exhaustion behavior and compatibility evidence proportional to the change. Verify that every new abstraction has a clear owner and consumer. Reject duplicated canonical identities, implicit target assumptions and undocumented semantic loss.

---

## 12. Architectural invariant register

Each component design MUST identify its invariants before implementation. An invariant is a property that remains true across every permitted state transition, not merely a desirable outcome. Assign stable requirement identifiers within the owning specification; do not invent a competing global identifier system.

| Invariant family | Required evidence | Rejection condition |
|---|---|---|
| Semantic ownership | Owner and consumer contract references | Competing authoritative definitions |
| Representation validity | Constructors, validators and invalid-input cases | Invalid state accepted as valid |
| Transformation correctness | Preconditions, postconditions and equivalence evidence | Undeclared observable change |
| Resource safety | Budget source, accounting and exhaustion tests | Silent truncation or uncontrolled growth |
| Isolation | Capability and trust-boundary analysis | Unauthorized effects |
| Compatibility | Version matrix and migration tests | Silent incompatible interpretation |

The register MUST identify the responsible owner, affected interfaces, enforcement mechanism, evidence location and unresolved exceptions. An invariant without a verification mechanism MUST remain an unresolved design requirement.

## 13. Semantic authority and representations

A canonical identity MUST be imported from its authoritative owner wherever the same identity is intended. A serialized identifier, local index, physical address and logical resource identifier are not interchangeable merely because their underlying representation is identical. Conversion contracts MUST specify namespace, lifetime, validity, collision behavior and failure conditions. Where conversion loses information, the caller MUST explicitly accept that loss under the governing semantic contract.

A component MUST NOT introduce an independent QubitId, operation identity or equivalent canonical concept solely to avoid an existing dependency. If the owner cannot be consumed without a cycle, resolve the dependency architecture through an approved decision before implementation.

## 14. Compiler stage contracts

| Stage | Owns | Must not own |
|---|---|---|
| Lexer and parser | Source recognition and syntax diagnostics | Target scheduling or execution |
| AST | Source structure and provenance | Physical resource assignment |
| Semantic analysis | Binding, typing and semantic validation | Vendor-specific pulse selection |
| ZUIR | Approved universal semantic representation | Unapproved target policy |
| Domain IR | Domain-specific semantics | Provider job management |
| Target lowering | Capability-aware translation | Silent source semantic changes |
| Runtime | Execution and resource lifecycle | Redefinition of language meaning |

This table describes architectural responsibilities, not a claim that every stage exists or is complete. Each transition MUST specify accepted input version, validated output, diagnostics, provenance, unsupported cases and verification obligations. Invalid or unsupported inputs MUST NOT become valid empty programs.

## 15. Domain-specific separation

Quantum routing owns mapping decisions; scheduling owns ordering and timing; hardware interfaces expose target capabilities; noise characterization owns noise representations; resilience coordinates recovery rather than replacing these owners. Error correction owns its approved code and decoder contracts. The canonical quantum IR expresses computation semantics rather than provider execution policy. Classical, distributed, AI and HDL components MUST likewise distinguish semantic operations from physical execution decisions. Actual owner paths and interfaces MUST be confirmed against the applicable component specifications before use.

## 16. Dependency direction and independent foundations

Construct a directed graph of required interfaces, types, features, build-time generators and runtime services. Identify strongly connected groups and distinguish intentional runtime communication from forbidden compile-time dependency cycles. Foundational types and contracts MUST be implemented and verified before dependent consumers. A contributor MUST NOT introduce placeholder dependencies or repeatedly rewrite a foundational file to accommodate consumers whose contracts were never reviewed. If a foundational defect is discovered, document the impact and obtain the required authorization for correction rather than preserving a known defect.

## 17. POCO-REAF obligations

Program Once, Compile Once, Run Everywhere, Anywhere, Forever is an architectural objective, not evidence of universal execution support. Every portability claim MUST identify the artifact format, semantic profile, runtime contract, required capabilities and supported target set. Native machine code is not inherently portable across instruction sets. Where target-specific lowering or runtime adaptation is necessary, identify it explicitly and preserve the source-level semantic contract. Unsupported capabilities MUST produce a typed incompatibility result or an explicitly authorized equivalent lowering; silent substitution is forbidden.

## 18. Capability negotiation

Capabilities MUST describe actual supported behavior, including relevant version, constraints and required permissions. A target name alone MUST NOT imply capability support. Distinguish supported, unsupported and unknown capabilities; unknown MUST NOT be treated as supported. Negotiate before irreversible execution. Record the selected profile and any fallback, and revalidate if the capability snapshot changes. An adapter MUST NOT advertise a capability it cannot verify or implement.

## 19. Extensibility and domain neutrality

Universal layers MUST avoid closed assumptions about the complete set of future domains. Extension identifiers MUST have an owning namespace and documented versioning, validation and collision rules. Unknown extensions MUST be rejected or preserved opaquely according to the format contract; they MUST NOT be executed as trusted operations. A domain-neutral representation MUST still enforce its invariants and MUST NOT become an untyped container that delegates all correctness to consumers.

## 20. Resource architecture

Distinguish representation bounds, physical constraints, protocol limits, policy budgets and implementation defaults. Every limit MUST have a documented origin and enforcement owner. Policy budgets MUST be supplied or derived through the approved configuration and resource-management contracts. Absence of a policy ceiling does not authorize unbounded allocation. Resource acquisition MUST account for overflow, concurrent reservations, cancellation, partial allocation and release. Exhaustion MUST produce an explicit outcome without corrupting state. Tests MUST exercise exact-boundary, over-budget and arithmetic-overflow cases without requiring impractical physical allocations.

## 21. Safe Rust and trust boundaries

First-party executable implementation MUST use Safe Rust unless an exception is approved under the constitution. A safe public wrapper does not establish that its dependencies or foreign interfaces are safe. Designs MUST identify foreign calls, generated code, external processes, device drivers and untrusted serialized inputs. Validate lengths, identities, capabilities and state before crossing a boundary. Do not bypass validation for a fast path without equivalent evidence. This document grants no unsafe-code exception.

## 22. Effects and authority

Separate semantic permission to express an operation from runtime authority to execute its effects. Filesystem, network, device, process and credential access MUST be mediated by the applicable capability policy. A parsed or deserialized operation MUST NOT confer authority. An optimization MUST preserve required effect ordering and MUST NOT duplicate, erase or speculate externally visible effects without proof that the contract permits it.

## 23. Failure, cancellation and recovery

Each stateful boundary MUST define successful completion, invalid input, unsupported capability, resource exhaustion, cancellation and internal failure. Distinguish retryable failures from permanent ones. Retries MUST respect invocation budgets and idempotency contracts. Cancellation MUST identify safe observation points, cleanup obligations and whether partial results are valid. Recovery MUST NOT claim rollback of irreversible measurements or external effects. Record uncertainty when the outcome cannot be established.

## 24. Mathematical and numerical correctness

Mathematical components MUST specify their domain, assumptions, representation, precision and valid parameter ranges. Numerical approximations MUST disclose error bounds or the method used to estimate uncertainty. Quantum transformations MUST preserve the relevant semantic equivalence relation, including measurement behavior and classical feedback where applicable; global-phase equivalence alone is not a universal criterion for all contexts. Classical arithmetic MUST respect overflow, rounding and exceptional-value semantics. Statistical evidence MUST NOT be represented as a formal proof.

## 25. Concurrency and distributed execution

Define ownership, synchronization, ordering, communication failure and consistency requirements. A distributed operation MUST identify which effects can be repeated and how duplicate or stale messages are handled. Do not assume synchronized clocks, reliable delivery or identical hardware. Deterministic replay MUST state which events and inputs are recorded and which external effects cannot be reproduced. Verification MUST cover cancellation races, partial failure and resource release.

## 26. Artifact longevity and compatibility

Persistent artifacts MUST identify format and semantic versions, required capabilities and provenance. Readers MUST validate compatibility before interpretation. Unknown fields MUST follow the declared preservation or rejection policy. Migration MUST define source and destination versions, semantic preservation, failure behavior and recovery. A successful parse MUST NOT be reported as successful execution compatibility. Long-term support claims require a maintained specification and evidence, not a promise that future hardware will execute current binaries unchanged.

## 27. Performance and scalability

Performance changes MUST identify the workload, baseline, measurement method, resource conditions and correctness checks. Complexity claims MUST state the relevant input dimensions. An optimization that improves throughput while violating memory budgets or semantic guarantees MUST be rejected. Prefer scalable representations and streaming where contracts permit; do not impose one representation on all workloads. Benchmark evidence MUST distinguish measured results from estimates.

## 28. Architectural decision procedure

Before changing a public contract, canonical owner, dependency direction, persistent format or security boundary, identify the applicable approved decision and affected consumers. If no decision resolves the change, prepare a proposal under governance/architectural_decisions.md. Include alternatives, compatibility, migration, resource costs, security implications, verification and rollback feasibility. A proposal MUST NOT be treated as approved merely because it is documented. Unaffected authorized work may proceed only when it does not depend on the unresolved decision.

## 29. File-level integration contract

Every implementation file MUST identify its responsibility, authoritative dependencies, exported interfaces, consumers, invariants, configuration, resource behavior, errors, cancellation where applicable, security boundary and tests. Explicitly mark non-applicable fields with reasons. A file MUST NOT be declared complete solely because it compiles independently. Verify its integration obligations against the approved design and record any deferred consumer verification.

## 30. Architectural evidence record

The following illustrative YAML is a documentation record, not a new executable schema or authorization grant. Use the approved repository evidence format when one exists.

```yaml
baseline: <verified commit>
assignment: <authorized assignment identity>
component: <confirmed component path>
contract: <authoritative specification reference>
invariants:
  - requirement: <owner-defined identifier>
    enforcement: <validator, test, proof or review>
    evidence: <actual evidence reference>
    outcome: <passed, failed, blocked or not_run>
compatibility: <assessed profiles and migration impact>
resource_policy: <budget source and enforcement owner>
open_decisions: []
```

Do not populate evidence references with invented results. Record incomplete inspection and unavailable verification separately from failures.

## 31. Acceptance gates

| Gate | Required outcome |
|---|---|
| Authority | Applicable instructions and decisions resolved |
| Ownership | Canonical owner and consumer boundaries identified |
| Semantics | Preconditions, effects and equivalence obligations defined |
| Dependencies | No unresolved prohibited cycles or hidden dependencies |
| Safety | Trust boundaries and failure behavior verified |
| Resources | Budget provenance and exhaustion behavior established |
| Compatibility | Supported profiles and migration impact documented |
| Evidence | Actual verification results and remaining blockers recorded |

A failed mandatory gate blocks acceptance. A blocked or unexecuted gate is not a pass. Reviewers MUST NOT weaken tests, suppress diagnostics or redefine acceptance to obtain a successful result.

## 32. Maintenance and final declaration

Reassess this specification when the constitution, canonical ownership, supported artifact contracts or architectural decisions change. Update affected documents through authorized review, preserving traceability and compatibility. The architecture handbook MUST remain subordinate to AGENTS.md and applicable approved decisions. This proposed specification does not establish implementation completeness, production readiness or authorization to modify source files.

End of `CONTRIBUTION/architecture/architectural_principles.md`.
