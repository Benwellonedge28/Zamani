# Zamani — Component Engineering

## 1. Document identification

| Property | Value |
|---|---|
| Document | Component Engineering |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/components/README.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Establish ownership and integration rules for every computational component.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve root and nested AGENTS.md, owner authorization, approved decisions and component contracts before work. Report conflicts and unresolved interfaces. This document does not authorize source changes.

---

## 5. Ownership

Maintain an inventory of components, authoritative contracts, public interfaces and responsible maintainers. Distinguish implemented, planned and unsupported capabilities.

---

## 6. Boundaries

Assign each semantic concept one owner. Consumers MUST use canonical types or explicit checked translations. Shared services MUST NOT absorb domain-specific policy.

---

## 7. Lifecycle

Require approved designs, dependency ordering, file contracts and evidence before implementation. New domains inherit these requirements without requiring changes to unrelated components.

---

## 8. Review

Review dependency direction, capability negotiation, resource accounting and compatibility across every affected interface.

## 9. Integration and evidence

Record the pinned revision, applicable file contracts, producer and consumer interfaces, dependency order and verification outcomes. Preserve Safe Rust, POCO-REAF and configurable or negotiated resource budgets. Report unavailable evidence.

## 10. Prohibited practices

Do not invent repository interfaces, conceal unsupported behavior, bypass verification or introduce arbitrary architectural ceilings. Do not treat planned functionality as implemented.

## 11. Acceptance and maintenance

Review each requirement against approved component designs and map it to inspection, tests or proof. Record unresolved decisions before implementation. Update through the governance amendment process when contracts change.

---

## 12. Component authority register

The following register describes ownership declared by `src/lib.rs` at repository revision `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. A declaration is not proof that every subordinate feature builds or executes. Contributors MUST reconcile this register with the target revision before relying on it.

| Authority | Declared responsibility | Prohibited competing ownership |
|---|---|---|
| `frontend` | Source processing and frontend contracts | Target instruction selection, physical allocation |
| `compiler` | Compilation coordination and planning | Replacement language semantics or runtime |
| `zuir` | Universal intermediate representation | Provider-specific execution state |
| `classical` | Classical computation | Quantum or HDL semantic ownership |
| `quantum` | Quantum computation and hardware integration | Independent universal runtime |
| `hdl` | Hardware description and realization | General compiler orchestration |
| `ai` | AI and machine-learning computation | Unrestricted authority over other domains |
| `hybrid` | Cross-domain computation | Redefinition of participating domain semantics |
| `distributed` | Distributed computation infrastructure | Silent weakening of local security policy |
| `backend` | Target-specific artifact generation | Source-language semantic authority |
| `zhal` | Common physical hardware abstraction | Source parsing or package resolution |
| `zur` | Runtime orchestration and execution | Second compiler or hardware abstraction |
| `stdlib` | Shared language and platform contracts | Provider-specific policy imposed on all users |
| `zamani_project_config` | Project configuration | Hidden global execution policy |

The crate root owns composition, package version access and crate-wide safety policy. It MUST NOT absorb implementations belonging to the declared authorities. A public module declaration establishes reachability, not production readiness. Danga is separately described by its proposed master design under `crates/danga/docs/`; its proposed workspace membership MUST be checked against actual manifests before commands or integration claims are made.

## 13. Handbook navigation and coverage

The paths below are relative to this handbook directory. They identify contribution procedures, not source module declarations. Each listed document MUST be reconciled with its owning component before approval.

| Group | Documents |
|---|---|
| Compiler | `compiler/README.md`, `grammar.md`, `lexer.md`, `parser.md`, `ast.md`, `semantic_analysis.md`, `zuir.md`, `optimization.md`, `backend.md`, `artifact_generation.md` |
| Quantum | `quantum/README.md`, `frontend.md`, `ir.md`, `algorithms.md`, `error_correction.md`, `zqn.md`, `hardware.md`, `optimization.md`, `routing.md`, `scheduling.md`, `resilience.md`, `simulation.md`, `benchmarking.md`, `verification.md` |
| Classical | `classical/README.md`, `computation.md`, `optimization.md`, `execution.md` |
| Runtime | `runtime/README.md`, `execution.md`, `memory.md`, `isolation.md`, `portability.md` |
| Danga | `danga/README.md`, `architecture.md`, `package_management.md`, `dependency_resolution.md`, `build_orchestration.md`, `registry.md`, `caching.md`, `reproducibility.md`, `publishing.md` |
| Standard library | `stdlib/README.md`, `module_design.md`, `public_contracts.md` |
| Tooling | `tooling/README.md`, `language_server.md`, `debugger.md`, `formatter.md`, `diagnostics.md` |

This index covers the current proposed handbook inventory, not every declared source authority. HDL, AI, hybrid, distributed, ZHAL and project configuration remain subject to root governance and their applicable component specifications. Missing dedicated handbook coverage MUST be recorded as a documentation gap; it MUST NOT be interpreted as permission to invent interfaces or exempt those components. New handbook paths require the applicable governance process. The historical `CONTRIBUTION/ARCHITECTURE.md` uses the illustrative spelling `CONTRIBUTING/`; this document uses the actual `CONTRIBUTION/` path and does not authorize a rename.

## 14. Mandatory component dossier

Before implementation, the contributor MUST establish a reviewable dossier for the affected component. The following is a human-readable evidence register, not a new persistent format or Rust type.

| Required field | Acceptance evidence |
|---|---|
| Identity and owner | Exact repository path, owning layer and applicable authority |
| Revision | Branch, commit, relevant pending changes and inspected source paths |
| Scope | Supported responsibilities and explicit non-responsibilities |
| Status | Implemented, partially implemented, proposed, unsupported or unknown, with evidence per capability |
| Contracts | Exact public signatures, canonical types, invariants and error classifications |
| Dependencies | Direct and transitive architectural dependencies, permitted directions and prohibited imports |
| Resources | Units, policy source, admission, accounting, release and exhaustion behavior |
| Security | Trust boundaries, effects, authorization, privacy and dependency review |
| Execution | Concurrency, cancellation, determinism, failure and recovery contracts |
| Compatibility | API and schema versions, target requirements, migration and extension behavior |
| Verification | Requirement-to-test or proof mapping, commands, outcomes and limitations |
| Implementation sequence | Actual dependency graph, independent files first, integration gates |

A missing field MUST be explicitly marked unresolved or inapplicable with justification. Unknown ownership or incompatible public contracts block implementation of the affected boundary. An unrelated unresolved item need not block independently authorized work if isolation is demonstrated.

## 15. Dependency and integration protocol

For each proposed dependency edge, identify producer, consumer, exact contract, ownership of conversion, failure propagation and verification evidence. Distinguish source imports, build dependencies, runtime calls, data flow and documentation references: a data-flow arrow does not establish a permitted Rust import. A consumer MUST NOT introduce a reverse dependency merely to obtain a convenience method. Shared contracts belong to their approved owning layer; moving a type to break a cycle requires architectural review, not an automatic relocation.

The conceptual flow is source → frontend → semantic model → universal IR → domain/target transformations → backend artifact → runtime or hardware. Actual pass order and feedback paths follow approved component contracts. Runtime observations may trigger replanning through explicit interfaces; they do not authorize runtime mutation of canonical language semantics. Danga may coordinate compiler invocation through a versioned adapter under its proposed design; the compiler MUST NOT depend on Danga to define source meaning. Tools consume public language services rather than create competing parsers or semantic models without an approved interoperability contract.

At each boundary validate required input invariants, negotiate capabilities, admit resources, execute, verify outputs and publish only valid results. An adapter MUST preserve identity, units, error meaning and required provenance. Unsupported required semantics MUST be rejected; optional extensions may be preserved only under their declared compatibility rules. No silent fallback to a semantically different target or algorithm is permitted.

## 16. Component-specific review gates

| Area | Required review question | Evidence expected |
|---|---|---|
| Grammar and frontend | Is source meaning preserved without target coupling? | Grammar provenance, spans, parser and semantic tests |
| Universal IR | Are transformations verified and domains extensible? | Invariant checks, semantic equivalence evidence |
| Quantum | Are logical semantics separated from physical mapping, timing and uncertainty? | Mathematical reference cases, capability and verification contracts |
| Classical | Are numeric, memory and effect semantics preserved? | Reference execution and boundary tests |
| Runtime and ZHAL | Are execution effects authorized and target capabilities negotiated? | Lease lifecycle, failure isolation and provider conformance |
| Danga | Are resolution and artifact publication reproducible and authorized? | Locked/offline behavior, digest checks, transaction evidence |
| Standard library | Are public contracts portable and versioned? | Cross-target conformance and compatibility tests |
| Tooling | Are edits and diagnostics faithful to source and user intent? | Source mapping, cancellation and authorized edit tests |
| Additional domains | Are ownership and cross-domain semantics explicit? | Approved design and domain-specific reference evidence |

These gates supplement, not replace, the file-level contracts. No group is automatically accepted merely because its composition root compiles.

## 17. Resource and capability integration

Every resource-consuming boundary MUST distinguish requested work, available capabilities, authorized budgets and actual consumption. Counts and identities are different types of information. Memory, time, queue capacity, storage, network, accelerator resources and domain-specific resources MUST be admitted according to the owning policy. A missing explicit application limit is not unlimited physical capacity. Checked conversions and arithmetic MUST prevent overflow and truncation. Nested operations MUST reconcile reservations and release resources on failure or cancellation. Large workloads SHOULD use streaming, sparse representations, partitioning or incremental execution when their semantics permit it. The component MUST report unsupported capability, policy denial, resource exhaustion and invalid input distinctly according to its approved error vocabulary.

## 18. Security and operational authority

Safe Rust is required under the root constitution; the library root explicitly forbids unsafe code. An exception cannot override an existing crate-level prohibition without separately authorized architectural change. External inputs, provider responses, artifacts and plugin metadata are untrusted until validated. External effects require appropriate authorization; local execution MUST NOT silently introduce mandatory network access, telemetry or external trust dependencies. Secrets MUST NOT appear in diagnostics, fixtures or provenance. Capability negotiation is not authorization to exercise a capability. Component failure MUST NOT weaken another component's trust policy. Dependency review MUST consider unsafe transitive code, licensing, offline availability and supply-chain integrity.

## 19. Independent-file-first execution and change control

Construct the actual dependency graph before selecting a file. Prefer foundational identities, errors, units, configuration, limits and capability contracts before dependent models and algorithms. Add adapters, serialization and composition facades when their prerequisites are available. This sequence is conditional on the actual graph, not a mandate to create empty directories or speculative abstractions. For each file, record exact path, imports, public signatures, invariants, failure behavior, resources, integration and tests before implementation. Verify the file and its consumers before marking it complete. If a later dependency exposes an earlier contract defect, stop and obtain the required change authorization; do not silently rewrite a completed interface or preserve a known defect merely to avoid rework.

Documentation-only assignments MUST NOT change implementation, manifests, workflows, branch protections or repository state beyond the authorized documentation scope. Proposed architecture is not permission to implement it. Batch boundaries do not remove the requirement for individual file review.

## 20. Verification and acceptance matrix

| ID | Required scenario | Pass condition |
|---|---|---|
| C01 | Authority lookup | Each changed responsibility maps to one approved owner |
| C02 | Dependency inspection | No unexplained cycle or forbidden reverse import |
| C03 | Canonical identity translation | Required identity and scope preserved; overflow rejected |
| C04 | Unsupported target | Explicit failure without semantic substitution |
| C05 | Resource denial | No unauthorized work or invalid publication |
| C06 | Cancellation | Terminal status reflects actual completion; leases reconciled |
| C07 | Malformed external input | Structured rejection without uncontrolled panic |
| C08 | Deterministic input | Declared reproducibility guarantee satisfied |
| C09 | Compatibility | Required versions and extension behavior verified |
| C10 | Security boundary | Unauthorized effects rejected and secrets not exposed |
| C11 | Partial implementation | Unsupported capabilities not reported as functional |
| C12 | Integration failure | Producer and consumer preserve failure meaning |
| C13 | Evidence integrity | Failed, skipped and non-blocking checks reported distinctly |
| C14 | Documentation scope | No unauthorized source or workflow modification |
| C15 | New computational domain | Existing canonical contracts remain valid or approved migration exists |

Each applicable case requires concrete fixtures, expected results and actual verification evidence in the owning component. Inspection alone cannot establish runtime correctness. Inapplicability requires a recorded rationale. Do not weaken assertions or suppress failures to achieve acceptance.

## 21. Completion and maintenance

A component is ready for implementation only when its applicable designs, dependency graph, file contracts and acceptance criteria are sufficiently resolved. It is implemented only to the extent supported by actual source and verification. Production readiness requires separate evidence of operational correctness, security, resource behavior, compatibility and recovery under declared conditions. These statuses MUST NOT be conflated. Record unresolved evidence, review ownership and migration impact whenever a public boundary changes. The handbook MUST evolve through authorized amendments rather than silently superseding root governance or approved component contracts.

This revision is a proposed contribution procedure. It records source declarations and proposed Danga design boundaries from the pinned revision; it does not establish whole-repository inspection, executable conformance or approval of any new component interface.
