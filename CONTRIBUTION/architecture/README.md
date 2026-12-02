# Zamani — Architecture Contribution Standards

## 1. Document identification

Property| Value
---|---
Document| Architecture Contribution Standards
Repository| Benwellonedge28/Zamani
Path| CONTRIBUTION/architecture/README.md
Classification| Normative architectural contribution procedure
Authority| Root AGENTS.md
Parent document| CONTRIBUTION/README.md
Applicability| All existing and future components; human and automated contributors
Status| Proposed normative specification
Reference baseline| bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee

---

## 2. Purpose

This document establishes the entry point for architectural contribution, review and maintenance. It defines the evidence and decisions required before changing component boundaries, computational semantics, dependencies or integration contracts. Architecture MUST preserve correctness, security, portability and long-term maintainability rather than merely arrange files. Contributors MUST advance or preserve Program Once, Compile Once, Run Everywhere, Anywhere, Forever (POCO-REAF).

---

## 3. Authority and instruction hierarchy

The governing order is:

1. Repository owner's explicitly authorized instructions.
2. Root AGENTS.md.
3. Applicable nested AGENTS.md files.
4. Approved architectural decisions.
5. Approved component design specifications.
6. File-level implementation contracts.
7. Existing public interfaces and established compatibility requirements.
8. Repository contribution standards.

This document MUST NOT change that order, approve a proposal, grant execution permission or waive a repository protection. Conflicts MUST be recorded and referred through governance/conflict_resolution.md. A proposed architecture MUST remain proposed until the applicable authority approves it.

---

## 4. Normative terminology

MUST and SHALL establish mandatory obligations; MUST NOT and SHALL NOT establish prohibitions. SHOULD denotes an expected practice requiring documented justification for departure. MAY denotes a permitted choice within existing authorization. REQUIRED denotes an acceptance condition. A semantic owner defines the meaning and invariants of a concept; an adapter translates between contracts without acquiring ownership of their semantics. A baseline identifies the repository revision and relevant local changes. A boundary is a contract between independently accountable responsibilities.

---

## 5. Scope and non-responsibilities

This section applies to source code, generated artifacts, interfaces, crates, build infrastructure and future computational domains. It establishes universal review procedures, not concrete algorithms, public signatures, hardware layouts or package protocols. Component specifications own those details. The design section owns file-level specification procedures; implementation owns coding procedures; governance owns decision authority. Contributors MUST NOT use this overview to replace any of those contracts.

---

## 6. Directory organization

The planned architecture inventory is:

Document| Primary responsibility
---|---
README.md| Navigation, architecture review lifecycle and acceptance gates
architectural_principles.md| Universal architectural invariants and tradeoffs
poco_reaf.md| Portability, artifact longevity and execution adaptation
component_boundaries.md| Ownership and integration boundaries
dependency_rules.md| Dependency direction, cycles and feature isolation
domain_neutrality.md| Common semantics and domain specialization
extensibility.md| Extension registration, negotiation and evolution
interoperability.md| External representation and translation contracts

The actual handbook directory is CONTRIBUTION/. The illustrative CONTRIBUTING/ tree in CONTRIBUTION/ARCHITECTURE.md is not permission to rename it. Planned documents MUST NOT be represented as present in the remote repository until verified.

---

## 7. Architecture lifecycle

The reference lifecycle is: establish authorization → pin baseline → inspect affected architecture → identify semantic owners → describe problem and alternatives → specify boundaries and invariants → analyze dependencies, compatibility and risks → establish verification → obtain applicable decisions → prepare file contracts → implement in dependency order → verify integration → report evidence. Iteration MAY occur before approval; no iteration bypasses a mandatory gate. Documentation-only assignments stop at authorized documentation preparation and review.

---

## 8. Repository baseline and inspection

Record repository identity, branch, commit, relevant working-tree state and pending changes. Inspect root and applicable nested instructions, actual module declarations, manifests, public exports, component designs, tests, benchmarks and workflows relevant to the proposed change. Repository-wide assignments require repository-wide inspection. Record retrieval coverage, including partial files and pagination. A remote snapshot does not establish the state of an unobserved local workspace. Reconcile changes to the baseline before relying on previous analysis.

---

## 9. Evidence classification

Classify each material claim as observed implementation, approved contract, proposed contract, inference or unknown. Cite a repository-relative path and revision for observations; include a symbol or section when useful. An existing file name does not prove its behavior. A design document does not prove implementation. An inferred dependency MUST be verified before it becomes an implementation requirement. Unknowns that affect mandatory contracts block the affected work.

---

## 10. Architectural ownership

For every affected concept, identify the authoritative component, its representation, invariants, permitted producers and consumers, and the owner of validation. If two representations exist, distinguish translation from duplicate ownership. For example, logical and physical qubit identities MUST remain distinct; routing consumes logical semantics and produces target mapping, rather than redefining the canonical quantum program. An ownership transfer requires an approved decision and migration analysis.

---

## 11. Boundary inventory

Prepare a boundary inventory with producer, consumer, contract version, data ownership, lifetime, error semantics, capability requirements and verification obligations. Identify synchronous, asynchronous, persistent and external boundaries separately. A consumer MUST NOT access private state to bypass a missing interface. If a boundary is absent or insufficient, record the design gap instead of inventing a public API during implementation.

---

## 12. Dependency analysis

Construct a directed graph whose nodes represent the affected files, modules or crates and whose edges identify actual dependencies. Distinguish compile-time imports, runtime calls, build-time generation, test-only dependencies and external services. Check cycles at the appropriate granularity; runtime feedback is not automatically a compile-time cycle. Resolve prohibited edges through an approved interface or dependency inversion. Verify the graph against actual declarations and feature combinations before implementation.

---

## 13. Canonical identities and representations

Reuse the authoritative identifier and type at each architectural layer. Document conversion rules, collision handling, exhaustion, persistence and version semantics. Do not conflate an AST node with an IR value or a logical resource with a physical address. Translation MAY introduce a new layer-specific identity if provenance and mapping obligations are explicit. Reject unchecked narrowing and ambiguous identity reuse.

---

## 14. Compiler stage separation

The conceptual flow is source → lexical analysis → parsing → AST → structural validation → semantic analysis → semantic model → ZUIR → verification → domain and capability matching → domain IR → optimization → target IR → backend → artifact. Actual pass ordering MUST follow approved compiler contracts. Frontend code MUST NOT depend on physical scheduling or provider execution. Each transformation declares accepted input, produced output, preserved semantics and verification requirements. This conceptual flow is not evidence that all stages currently exist.

---

## 15. Domain neutrality and specialization

Universal representations MUST express shared computational meaning without assuming that all domains share identical state, effects or execution models. Domain-specific rules belong to their authoritative domain layer. Extensions MUST be namespaced and versioned where appropriate; an unknown required semantic extension MUST be rejected rather than discarded. Domain matching MUST distinguish unavailable capability from invalid program semantics.

---

## 16. Quantum architectural separation

Quantum frontend owns external format translation; canonical quantum IR owns computational semantics; routing owns target mapping; scheduling owns ordering and timing; hardware integration owns device contracts; noise modelling owns uncertainty representation; error correction owns applicable coding and decoding contracts; resilience coordinates adaptation and recovery. These are responsibility boundaries, not assertions of implemented functionality. A resilience policy MUST NOT silently replace a failed computation with an unverified result. Component-specific contracts determine actual interfaces.

---

## 17. Classical, runtime and tooling boundaries

Classical optimization MUST preserve the applicable numerical, memory and effect semantics. Runtime execution consumes verified artifacts and explicit capabilities; it MUST NOT silently redefine language semantics. Language servers, formatters and debuggers consume authoritative compiler contracts rather than create competing grammars. Tooling recovery MAY represent invalid intermediate states for diagnostics but MUST NOT label them executable.

---

## 18. Danga and package boundaries

Package resolution, build orchestration, caching and publishing have distinct responsibilities. Build tooling consumes compiler and artifact contracts rather than replacing their semantics. A package manifest MUST NOT implicitly authorize network access, arbitrary build execution or publishing. Cache reuse requires validated identity and relevant input provenance. Discover actual crate structure and applicable instructions before proposing integration.

---

## 19. POCO-REAF review

For each portability claim identify the artifact representation, required runtime, target capabilities, adaptation mechanism, compatibility version and verification evidence. Distinguish source portability, portable IR, native binary portability and execution through translation or emulation. Unsupported targets MUST fail explicitly. Long-term portability requires versioned semantics and migration paths, not a claim that one native binary runs on every device.

---

## 20. Extensibility and interoperability

Extension points MUST define ownership, namespace, version negotiation, validation, failure handling and lifecycle. Unknown optional metadata MAY be preserved if doing so is safe; unknown required semantics MUST NOT be executed. External adapters MUST declare lossless and lossy mappings, unsupported features and provenance. Round-trip claims require tests against the declared representable subset. External formats MUST NOT become accidental canonical internal representations.

---

## 21. Security and trust boundaries

Identify untrusted inputs, external providers, execution privileges, credentials and persistent artifacts. Define capability checks at the owning boundary and failure behavior for denied access. First-party implementation MUST follow Safe Rust unless an explicitly approved audited exception applies. Safe Rust does not eliminate logic errors or authorization failures. An architecture proposal MUST NOT introduce an unreviewed unsafe boundary or hidden external dependency.

---

## 22. Resource policies and scalability

Identify memory, compute, storage, network, concurrency and expansion costs. Budgets MUST derive from configuration, actual capabilities, deployment policy or justified algorithmic and representation constraints. An absent optional limit is not permission to exhaust physical resources. Define exhaustion, cancellation, backpressure and partial-result semantics. Consider streaming, sparse representations or incremental processing where workload analysis justifies them. Do not mandate arbitrary universal maximums.

---

## 23. Failure and recovery contracts

Identify validation failure, unsupported capability, resource exhaustion, cancellation, external failure and invariant violation where applicable. Specify which failures are recoverable, which results are invalid and who owns retry decisions. A retry MUST respect authorization, resource budgets and side-effect semantics. Partial outputs MUST be explicitly classified and MUST NOT masquerade as verified complete artifacts.

---

## 24. Concurrency and determinism

Document shared state ownership, synchronization, ordering, cancellation and shutdown obligations. Deterministic behavior MUST be preserved where required by the contract; probabilistic algorithms and hardware measurements MUST disclose their variability. A reproducible seed does not establish deterministic hardware behavior. Concurrency optimizations MUST NOT change observable ordering or effects unless the approved semantics permit it.

---

## 25. Compatibility and migration

Identify affected public APIs, serialized formats, artifact readers, extension versions and downstream consumers. Classify changes as compatible, conditionally compatible or breaking with evidence. For breaking changes establish approved migration, failure handling, rollback feasibility and deprecation policy. Do not silently reinterpret previously valid persisted data. Compatibility claims MUST specify the versions and configurations tested.

---

## 26. Architectural alternatives and decisions

Describe the problem, constraints, alternatives, expected consequences, rejected options and unresolved risks. Refer decisions affecting ownership, public contracts, security or compatibility to the applicable governance process. A proposal MUST identify its status and decision reference. The absence of a decision record MUST NOT be replaced with a fabricated approval. Existing defects are not authority to violate approved architecture.

---

## 27. File-level design transition

Before implementing a nontrivial file, establish its exact path, owner, purpose, non-responsibilities, imports, allowed and forbidden dependencies, types, signatures, invariants, errors, resource behavior, concurrency, cancellation, security, serialization, compatibility, integration, tests and acceptance criteria. Resolve foundational contracts before dependent files. The actual dependency graph determines order; a generic sequence MUST NOT override it. Corrections to foundational files require justification and impact review.

---

## 28. Verification planning

Map each architectural requirement to a review, static check, executable test, mathematical argument or other applicable evidence. Verify dependency direction, ownership, semantics, resource behavior, security and compatibility. Compilation alone does not prove architectural compliance. A proof or benchmark MUST identify assumptions, scope and reproducibility conditions. Missing evidence MUST remain outstanding rather than be recorded as a pass.

---

## 29. Architecture review gates

Gate| Required evidence
---|---
Authority| Applicable instructions and authorized scope
Baseline| Identified revision and inspection coverage
Ownership| Boundary inventory and canonical owners
Dependencies| Verified graph and justified direction
Semantics| Invariants and transformation contracts
Portability| Capability and adaptation analysis
Security| Trust boundaries and controls
Resources| Budget and failure policies
Compatibility| Impact and migration analysis
Design| Complete applicable file contracts
Verification| Requirement-to-evidence mapping
Decision| Applicable approvals or explicit pending status

A failed mandatory gate blocks dependent work. A not-applicable gate requires a reason. A gate MUST NOT pass solely because a document contains its heading.

---

## 30. Architecture evidence record

An architecture review record SHOULD contain the assignment identifier, repository revision, inspected paths, applicable decisions, affected owners, dependency edges, invariants, alternatives, security and resource assessments, compatibility impact, verification plan, unresolved questions and review disposition. This is an information contract, not a mandatory new serialization format or infrastructure implementation. Evidence MUST be traceable and distinguish planned checks from executed checks.

---

## 31. Change control and integration

Re-evaluate affected contracts when a baseline, dependency, capability or decision changes. Re-run affected verification after material changes. Documentation-only assignments MUST NOT change Rust files, manifests, lockfiles, workflows or executable configuration. Review the complete proposed diff before submission. Remote writes, pull requests and merges require their applicable authorization; preparation does not grant publication permission.

---

## 32. Prohibited architectural practices

Contributors MUST NOT invent repository paths or interfaces, duplicate canonical ownership, bypass verification, silently discard required semantics, hardcode arbitrary architectural ceilings, introduce unauthorized unsafe code, hide external dependencies, fabricate approvals, claim unsupported portability, or report unexecuted checks as successful. They MUST NOT create a directory merely because it appears in an illustrative tree or weaken an existing requirement to make a contribution pass.

---

## 33. Integration with handbook sections

Governance owns authority and decisions; getting_started owns readiness; structure owns organization; design owns specification completeness; implementation owns coding requirements; components own specialized contribution procedures; security and verification own their detailed checks; compatibility owns evolution procedures; quality owns acceptance classification. Refer to the actual available documents before applying specialized procedures. A missing planned document does not waive the root constitution.

---

## 34. Document acceptance criteria

- [ ] Path and inventory match the handbook architecture.
- [ ] Authority hierarchy remains unchanged.
- [ ] Specialized documents have distinct responsibilities.
- [ ] Existing and proposed capabilities are distinguished.
- [ ] Review inputs, outputs and blocking conditions are explicit.
- [ ] Ownership, dependency and semantic verification are actionable.
- [ ] Security, resource and compatibility obligations are preserved.
- [ ] References and revision-specific observations are checked.
- [ ] Remaining inspection limitations are disclosed.
- [ ] Applicable review and authorization are obtained.

Document acceptance does not establish implementation or production readiness.

---

## 35. Maintenance and future domains

Maintain this overview when approved architecture, governance, component inventory or review procedures change. Future domains inherit the same ownership, dependency, capability, security and verification requirements without being forced into an inappropriate existing execution model. Update specialized contracts rather than duplicate them here. Changes affecting governing authority follow amendment procedures.

---

## 36. Final normative declaration

Every architectural contribution MUST preserve explicit ownership, verified semantics, authorized scope, resource awareness, security, interoperability and long-term maintainability. Architectural ambition MUST remain distinguishable from demonstrated capability. No contributor or automated system may bypass a mandatory architectural boundary for convenience.

Program Once. Compile Once. Run Everywhere. Anywhere. Forever.

End of CONTRIBUTION/architecture/README.md.
