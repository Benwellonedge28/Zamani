# Zamani — Dependency Rules

## 1. Document identification

| Property | Value |
|---|---|
| Document | Dependency Rules |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/architecture/dependency_rules.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/architecture/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Control compile-time, runtime, build-time and conceptual dependencies without imposing arbitrary limits on repository growth.

---

## 3. Normative terminology

MUST and MUST NOT establish mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission, not authorization. A contract defines observable behavior and obligations at an architectural boundary. A baseline is an identified repository revision.

## 4. Authority and governing contracts

Resolve owner-authorized instructions, root `AGENTS.md`, applicable nested instructions, approved architectural decisions, component specifications, file contracts, public interfaces and contribution standards in their established order. Conflicts MUST follow governance procedures. This specification does not authorize repository writes or supersede existing approved contracts. First-party implementation MUST follow the Safe Rust policy. Operational budgets MUST be explicit and resource-aware rather than arbitrary architectural ceilings.

---

## 5. Dependency inventory

Inspect Cargo manifests, module declarations, imports, build scripts, feature gates and relevant runtime integrations. Distinguish direct, transitive, optional, development and external service dependencies. Record the pinned baseline and graph scope.

---

## 6. Direction and layering

Foundational identities, errors and contracts SHOULD remain independent of higher-level orchestration. Domain-neutral layers MUST NOT depend on concrete target providers merely for convenience. Place shared abstractions in the authorized owner rather than introducing reverse dependencies.

---

## 7. Cycle detection

Analyze crate and component graphs separately. Reject compile-time cycles and undocumented conceptual cycles. Runtime feedback is permitted only with explicit protocol, termination, cancellation and ownership rules. Break cycles by extracting an approved contract or inverting control.

---

## 8. External dependencies

Evaluate license, maintenance, security, platform support, feature footprint, provenance and Safe Rust implications. Do not add a dependency merely to avoid a small existing capability. Dependency changes require authorized scope and reproducible resolution.

---

## 9. Feature isolation

Optional features MUST NOT silently alter unrelated public semantics. Verify relevant feature combinations and default configuration. Record native dependencies and target constraints. Avoid assuming every feature combination is supported when the manifest or contracts say otherwise.

---

## 10. Independent implementation order

Topologically order independent contracts before consumers. Record each file’s required imports and exports. If a prerequisite is absent, report it and obtain authorization rather than inventing a temporary competing definition.

---

## 11. Acceptance

Review dependency graph differences, verify relevant builds and feature configurations, check licensing and security evidence, and document exceptions. A documentation-only task MUST NOT edit manifests or lockfiles.


---

## 12. Dependency classification and ownership

Every dependency edge MUST identify its consumer, provider, contract, direction, lifecycle phase and reason for existence. An edge is not justified merely because an import compiles. The provider MUST own the behavior being consumed; consumers MUST NOT reproduce provider-owned identities or invariants to avoid a legitimate dependency.

| Edge class | Required inspection | Acceptance evidence |
|---|---|---|
| Crate | Manifest, resolved package identity and target conditions | Resolved graph and build result |
| Module | Declarations, imports, re-exports and visibility | Source inspection and relevant compilation |
| Semantic | Representation ownership and transformation contract | Invariant and equivalence evidence |
| Build | Build scripts, generators and host tools | Reproducible generation record |
| Runtime | Service, adapter, callback or protocol | Lifecycle and failure tests |
| Data | Schema, version and interpretation | Compatibility and validation tests |
| Development | Test fixtures, harnesses and tooling | Isolation from production artifacts |

An edge MAY belong to several classes. All applicable obligations remain in force. Graphs MUST distinguish observed dependencies from proposed dependencies and unresolved references.

## 13. Baseline discovery procedure

Before proposing a dependency change, identify the immutable repository revision and applicable root and nested instructions. Enumerate manifests and relevant source trees, including standalone crates that are not members of a Cargo workspace. Inspect feature definitions, conditional compilation, generated modules, build scripts, lockfiles where present, and target-specific dependencies. Record inaccessible or truncated material as an inspection gap.

For each affected component, identify the public entry points, canonical types, private implementation details and integration adapters. Follow transitive dependencies far enough to establish the relevant ownership, compatibility, resource and trust implications. If an assignment explicitly requires complete repository inspection, a partial graph MUST NOT be substituted for that requirement.

## 14. Dependency direction decision procedure

For each proposed edge, determine whether the consumer requires semantics, a capability, a concrete implementation or merely data. Locate the authoritative provider. Prefer its approved contract; if the required contract does not exist, document the gap and seek the applicable design decision before implementation. A shared abstraction MUST have a legitimate owner and MUST NOT become an unstructured common module.

Reject the edge if it introduces a forbidden reverse dependency, duplicates canonical semantics, bypasses a security boundary, exposes private representation, or requires unauthorized changes. If an adapter can preserve the existing ownership and dependency direction, evaluate it before proposing a structural change. Record alternatives and reasons for rejection.

## 15. Compiler dependency boundaries

The following table describes intended responsibility boundaries, not evidence that all stages currently exist or are integrated. Actual module names and interfaces MUST be discovered at the baseline.

| Consumer | Permitted conceptual input | Forbidden coupling |
|---|---|---|
| Lexer | Source and lexical definitions | Backend or device state |
| Parser | Tokens and grammar contracts | Target scheduling decisions |
| Native AST | Source-level identities and syntax | Vendor SDK representation |
| Semantic analysis | AST and language contracts | Concrete hardware control |
| ZUIR lowering | Verified semantic model | Provider-specific job state |
| Domain lowering | Canonical IR and declared capabilities | Hidden source reinterpretation |
| Backend | Target-compatible verified representation | Reverse ownership of source semantics |

Diagnostics MUST cross stages through approved diagnostic contracts. A later stage MUST NOT mutate earlier-stage representations outside an explicitly owned transformation interface. Optimization MUST preserve the applicable semantic contract; compilation success alone is insufficient evidence.

## 16. Quantum dependency boundaries

Quantum IR owns its canonical representation, not physical placement, timing, provider jobs or noise characterization. Routing consumes logical operations and topology contracts; scheduling consumes applicable dependencies, mapping and timing/resource contracts. Hardware adapters expose capabilities and execution interfaces without forcing vendor types into canonical IR. ZQN owns noise-related contracts; error correction owns its mathematical and decoding responsibilities; resilience coordinates recovery and adaptation through approved interfaces rather than duplicating these subsystems.

A feedback path from execution observations to resilience, optimization or scheduling MUST be represented as a runtime protocol, not an implicit compile-time cycle. Mathematical identities and qubit references MUST use their authoritative definitions or explicit checked conversions. Verify that a new backend can be added without modifying unrelated canonical semantics. Unsupported capabilities MUST produce explicit outcomes rather than silent substitution.

## 17. Runtime, Danga and tooling boundaries

Runtime services MUST consume approved artifact and execution contracts. Host services, memory allocation, transport and device integrations MUST be isolated behind their authorized interfaces where portability requires it. Danga MAY orchestrate compilation, package resolution and verification through approved contracts; it MUST NOT become the owner of compiler semantics. Compiler foundations MUST NOT require a concrete registry, network service or interactive tool merely to interpret source.

Language servers, debuggers and formatters MUST consume authoritative language and diagnostic contracts rather than implement incompatible language interpretations. Tooling-specific caches MUST NOT become canonical program state. Optional online functionality MUST NOT introduce an undisclosed network dependency into a supported offline workflow.

## 18. Cycle analysis and remediation

Construct directed graphs for relevant dependency classes. Use strongly connected component analysis or an equivalent auditable method to identify cycles, including self-edges where meaningful. For a compile-time graph, evaluate actual build configurations rather than conflating mutually exclusive target edges. For a conceptual graph, inspect ownership and required initialization order even when the language permits mutually referring modules.

For each cycle record the participating nodes, edge reasons, configuration, observed impact and proposed resolution. Remediation MAY use dependency inversion, an approved foundational contract, event protocols or separation of orchestration from implementation. Moving imports without removing the underlying ownership cycle is not remediation. Runtime cycles require explicit progress, backpressure, cancellation, failure propagation and termination conditions; they MUST NOT be accepted merely because compilation succeeds.

## 19. Feature and target resolution

Discover the actual supported feature combinations from manifests, component contracts and CI configuration. Distinguish default, no-default, individual feature, supported combination and target-specific builds. Do not assume that a feature named `full` enables every component. A feature MUST NOT silently change unrelated public semantics or weaken validation. Feature-dependent public APIs MUST document availability and failure behavior.

Where Cargo is applicable, `cargo metadata --format-version 1`, `cargo tree -e features`, and target-specific `cargo check` invocations MAY provide evidence. Select manifest paths, features, targets and lockfile flags from the actual baseline. These commands are examples, not unconditional execution instructions. Record commands, toolchain, exit status and untested configurations. A successful host build does not establish cross-target compatibility.

## 20. External dependency evaluation

Before introducing or upgrading a third-party package, record the required capability, existing alternatives, package identity, source, resolved version, license obligations, maintenance status, security findings, transitive footprint, target support, build-time execution, native code and unsafe-code exposure. Evaluate whether the dependency preserves offline operation, deterministic behavior, resource constraints and public compatibility where required.

First-party Safe Rust requirements MUST NOT be evaded by moving prohibited behavior into a dependency. Third-party unsafe code and native boundaries MUST be evaluated under applicable security and exception policies; their existence does not automatically establish either approval or prohibition. Unavailable security or licensing evidence MUST remain an explicit unresolved condition.

## 21. Reproducibility and provenance

Dependency resolution MUST be reproducible under the applicable artifact contract. Record source identities and resolved versions, applicable lockfile state, toolchain and feature selection. Git dependencies require an immutable revision or another approved reproducible mechanism. Local path dependencies require an identified source baseline. Registry mirrors and caches MUST preserve integrity verification and MUST NOT silently substitute unrelated content.

Where a lockfile is authoritative, verify that the selected operation does not unexpectedly rewrite it. Offline verification MUST use a prepared dependency closure; a cache miss is a blocker, not permission to disable integrity checks or contact an unauthorized service. Documentation-only assignments MUST NOT regenerate manifests or lockfiles.

## 22. Resource and scalability obligations

Dependency analysis, resolution and loading MUST respect caller-provided or environment-derived resource budgets. No arbitrary fixed number of crates, graph nodes, edges, nesting levels or supported targets may become an architectural ceiling. Actual representation bounds, platform constraints and security budgets MUST be documented with checked failure behavior.

Graph algorithms MUST account for time and memory complexity, cancellation and potentially adversarial input. Partial analysis caused by resource exhaustion MUST report incomplete coverage rather than a successful absence of cycles. Optional capabilities SHOULD avoid imposing unnecessary build or runtime costs on unrelated components.

## 23. File-level implementation contract

Before implementing a file, record its owning component, canonical types consumed, required imports, public exports, permitted dependency directions, feature and target conditions, error propagation, resource ownership and verification obligations. Identify each prerequisite file and whether its contract is approved and available. Independent foundations MUST precede dependent consumers. Module registration and public re-exports MUST follow the applicable integration plan.

If a missing prerequisite prevents implementation, classify the affected file as blocked and identify the exact missing contract. Do not invent a temporary duplicate type, dummy provider or unapproved interface. If integration reveals a foundational defect, follow authorized change control; independent-files-first does not prohibit necessary reviewed corrections.

## 24. Dependency evidence register

The following illustrative record is a documentation aid, not a new executable schema or authorization grant. Use actual identifiers and evidence rather than example values.

```yaml
baseline: <immutable revision>
assignment: <authorized scope>
consumer: <canonical component or file>
provider: <canonical component or package>
edge_classes: [<applicable classes>]
contract: <authoritative reference>
configuration: <features and target>
reason: <required capability>
ownership_review: <result and evidence>
cycle_review: <result and evidence>
security_review: <result and evidence>
compatibility_review: <result and evidence>
resource_review: <result and evidence>
verification: <commands, tests or inspection records>
inspection_gaps: <unresolved coverage>
decision: <accepted, rejected, blocked or proposed>
```

Records MUST distinguish observed facts from proposed decisions. Credentials, private tokens and sensitive environment values MUST NOT be included. Evidence MUST be traceable to the reviewed baseline and invalidated or rechecked when relevant dependencies change.

## 25. Verification matrix and negative cases

| Requirement | Verification | Failure disposition |
|---|---|---|
| Canonical ownership | Compare imports and definitions against owner contracts | Reject duplicate or unauthorized ownership |
| Direction | Review graph edges and layer contracts | Reject forbidden reverse edge |
| Cycle freedom | Analyze relevant configured graphs | Block affected integration |
| Feature isolation | Build/test supported configurations | Record failure or unsupported configuration |
| Dependency integrity | Compare resolved identities and provenance | Block unverified substitution |
| Offline operation | Exercise prepared offline workflow | Report missing closure or unauthorized network use |
| Resource behavior | Exercise budget exhaustion and cancellation | Reject false success or uncontrolled allocation |
| Compatibility | Verify public contracts and migration evidence | Require approved compatibility resolution |

Negative cases MUST include applicable missing provider, unsupported capability, incompatible version, malformed graph input, cancellation and forbidden dependency direction. Tests MUST NOT be disabled or weakened to conceal a violation. A documentation review MUST NOT be reported as a successful executable verification.

## 26. Acceptance gates and maintenance

A proposed dependency change is ready for review only when its scope is authorized, relevant instructions and contracts are identified, the baseline graph and proposed differences are recorded, ownership and direction are justified, applicable security and compatibility assessments are complete, and required verification evidence is available. Missing evidence MUST be reported as blocked or unverified. Acceptance requires the applicable reviewer or decision authority; technical success alone does not establish approval.

Reassess affected edges when a provider changes its public contract, feature set, license, security posture, target support or resource behavior. Retire obsolete dependencies through authorized changes and verify that removal does not break supported consumers. Exceptions MUST identify scope, rationale, authority, compensating controls and review conditions; they MUST NOT silently become universal precedent.

## 27. Final declaration

Dependency management exists to preserve architectural integrity while allowing Zamani to evolve across computational domains and platforms. Contributors MUST establish actual ownership, explicit contracts, reproducible resolution and verifiable dependency direction before declaring affected work complete. This document remains a proposed contribution specification subordinate to the engineering constitution and approved architectural decisions.

End of `CONTRIBUTION/architecture/dependency_rules.md`.
