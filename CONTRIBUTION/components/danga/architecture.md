# Danga architecture

Status: Proposed normative contribution standard

## 1. Purpose

Maintain a portable, extensible package and build ecosystem.

## 2. Governing authority

Root AGENTS.md, applicable nested instructions and approved Danga designs govern this document. Resolve conflicts before implementation. This document does not authorize new source paths or claim existing functionality.

## 3. Boundaries

Separate command parsing, manifest interpretation, resolution, planning, execution, storage and provider adapters. CLI handlers delegate to typed application interfaces; domain logic must not depend on terminal output or a particular registry.

## 4. Dependency direction

Core identities, errors and capability contracts precede graph models and services. Provider adapters implement consumer-owned interfaces. Compiler integration uses approved invocation contracts rather than duplicating parsing or optimization.

## 5. Lifecycle

Represent discovery, planning, authorization, execution, verification and publication as explicit stages. Persist recoverable state only through versioned contracts. Offline execution must not implicitly initiate network access.

## 6. Safety and resources

First-party implementation MUST use Safe Rust unless an explicitly approved audited exception applies. Fallible operations MUST return structured errors. Operational budgets MUST derive from configuration, capabilities or policy; justified representation and protocol bounds MUST be documented. Cancellation MUST preserve consistent state.

## 7. Integration and implementation order

Before implementation, identify actual owning files, canonical types, imports, consumers, error contracts and compatibility obligations. Establish independent identities and interfaces before dependent services and adapters. Each nontrivial file requires an approved file-level contract and integration tests. Do not modify manifests, source or CI during documentation-only work.

## 8. Acceptance criteria

Dependency inspection demonstrates no prohibited cycles; alternate providers can be substituted without changing core semantics. Record the inspected commit, exact tests, results and unresolved limitations. Unsupported behavior MUST NOT be represented as success.

## 9. Repository evidence and normative precedence

Baseline: `86953f4af2459c3a3ebc598397e77fa47938c9af`. Root AGENTS sections 43–46, root Cargo.toml, master design sections and directory inventory, and core identity/package.md were inspected. The master design is a proposal; its tree is not an implementation inventory. Before implementation inspect nested instructions, complete specifications and actual dependency graph. Record approved decisions where specifications conflict. Root Cargo.toml has no workspace declaration; do not claim `cargo check -p danga` works until workspace integration is authorized and verified. Preserve existing zamani, zamani-lsp and zamani-pkg entry points and feature contracts. Decide legacy package-tool coexistence or migration through an ADR, not an implicit replacement.

## 10. Layer contracts and dependency graph

The following is a proposed logical dependency graph, not permission to create new directories. CLI and API adapters depend on application request/response contracts; application orchestration depends on domain services and consumer-owned ports; infrastructure adapters implement those ports. The composition root injects implementations. Core depends only on reviewed foundational dependencies. Domain services MUST NOT import concrete infrastructure, CLI formatting or application dispatch. A callback interface does not excuse a dependency cycle. The compiler never imports Danga. Verify actual Rust imports, feature edges, build dependencies and generated interfaces, not merely the directory tree.

| Planned namespace | Owns | Must delegate |
|---|---|---|
| core | identities, errors, units, canonical encoding | external effects |
| config | precedence and provenance | secret retrieval |
| manifest | declaration model and codec | dependency solving |
| workspace | membership and selection | build execution |
| package | package lifecycle and source abstraction | trust decisions |
| resolver | constraint solving and explanations | registry transport |
| lockfile | resolved graph persistence | candidate selection |
| build | typed DAG and incremental planning | compiler semantics |
| compiler | versioned adapter | language analysis and code generation |
| toolchain | toolchain selection and verification | installation effects |
| target | target negotiation | physical hardware allocation |
| cache | keys, lookup and invalidation | storage durability |
| artifact | staging and verification integration | canonical compiler artifact semantics |
| storage | blob, metadata, transaction and lock ports | policy decisions |
| registry | metadata, distribution and federation | cryptographic trust primitives |
| network | transport and offline guard | authorization decisions |
| execution | task dispatch and outcomes | ZUR program execution semantics |
| distributed | build worker coordination | compiler or ZUR scheduling |
| sandbox | isolation requirements and enforcement adapters | policy definition |
| security | trust, cryptography, secret handles and audit | task planning |
| policy | rule evaluation and evidence | external effects |
| contract | preconditions, postconditions and invariants | compiler semantic verification |
| resource | admission, reservation and accounting | task semantics |
| transaction | journal, commit and recovery coordination | irreversible-effect guarantees |
| api | typed application orchestration | terminal formatting |
| cli | parsing, routing and rendering | domain decisions |

Each owner publishes a file contract defining inputs, outputs, invariants, failure semantics, concurrency, resource admission, serialization and consumers. Composition modules register existing children only. Do not flatten private implementations into public APIs. Extensions use negotiated contracts rather than closed provider inventories.

## 11. Foundational identity and data contracts

Use the proposed core PackageId contract only after ratification: private source Digest, name String and Version fields. Source digest identifies the canonical source without credentials. Preserve exact name bytes after source naming policy validation; reject empty names, controls and path separators. Distinct sources must not alias. Lockfile records content digest separately; conflicting immutable content under one identity is an integrity failure. Master design's broader identity description must be reconciled by an ADR before freezing the API. Do not add a second identity in package/model/identity.rs; that file may adapt or re-export canonical identity only if justified. Canonical encoding follows the specified domain danga.package-id v1, length-delimited algorithm, digest bytes, name and version. Never persist Rust Hash output. Equality, ordering and hashing must agree; version precedence is not necessarily total identity order. Apply caller budgets before variable-sized decoding. A failed canonical write invalidates staged output. Identity is not authorization.

## 12. Application lifecycle and effect boundaries

Normalize typed request, discover authorized workspace, merge configuration, evaluate trust and policy, resolve dependencies, negotiate capabilities, construct immutable plan, authorize effects, reserve resources, execute DAG, verify outputs, commit transaction, report provenance. Discovery and resolution may themselves need effects: authorize each before invocation, not only the final execution plan. Offline forbids network even during discovery. Dry-run must not mutate state or initiate unauthorized discovery; report missing evidence rather than fabricate a complete plan. Plans bind inputs, policy revision, target, toolchain and expected outputs. Revalidate mutable evidence at dispatch. A changed input invalidates the affected plan; do not silently replan a protected operation. Separate planned, admitted, submitted, completed, verified and committed states. Cancellation before publication prevents success; cancellation after commit reports committed state truthfully.

## 13. Configuration, workspace and manifest integration

Zamani.toml owns package declarations; Danga.toml owns workspace orchestration. Specialized policy, contract, trust, deployment and reproduction manifests retain their respective ownership. Merge defaults, user, workspace, project and invocation in declared precedence subject to non-overridable trust constraints. Track origin of every effective value. Reject contradictory mandatory constraints rather than treating precedence as permission. Includes require explicit root, cycle detection and authorized reads. Resolve symlinks at the actual filesystem boundary; lexical normalization alone cannot prevent escape. Unknown required fields fail; optional extensions are preserved when safe. Environment variables are explicit inputs, not ambient hidden configuration. Secrets are opaque handles and never serialized into manifests or cache keys. Schema migration requires preview, authorization, validation and transactional replacement.

## 14. Ports, adapters and compiler integration

Define consumer-owned interfaces before adapters. Each port specifies capability negotiation, supported versions, input ownership, cancellation, deadlines, error mapping, idempotency and evidence. A fake test adapter must be clearly scoped to tests and never used as production fallback. Compiler adapter exposes discovery, negotiation, compile request, diagnostics, artifact manifest and cancellation. Preserve compiler diagnostics and distinguish process exit from verified artifact production. Danga must not reconstruct ZUIR or perform independent semantic optimization. External tool invocation uses typed arguments, explicit environment and authorized working directory, not shell interpolation. Unknown target capability is not supported capability. Provider registration does not establish availability or trust. New adapters must pass the same conformance suite without changing domain semantics.

## 15. Resource, concurrency and cancellation architecture

Resource demands use explicit units and checked arithmetic. Admission considers cumulative memory, storage, CPU, accelerator and worker demand, not merely individual request size. No arbitrary package, task, worker or graph size ceilings. Deployment quotas and protocol bounds are explicit and versioned. Use sparse adjacency and incremental traversal where appropriate; report complexity and allocation behavior. Reject cycles before dispatch. Ready tasks may execute concurrently only with compatible effects and resource reservations. Stable tie-breaking is independent of hash iteration. Do not hold global locks across provider calls. Cancellation propagates through child operations and prevents new dispatch; request is not termination confirmation. Keep leases until authoritative release or reconciliation. Bound retries by policy and remaining budget; uncertain external effects require reconciliation before retry. Resource denial must not publish partial results as complete.

## 16. Persistence, trust and security

Separate project state, configuration, content store, transient state and secrets. Storage ports expose durability, atomic replacement, compare-and-swap and lease semantics explicitly; unsupported atomicity is a failure where required. Journal intent before effects, verify outputs before commit, reconcile after restart. Fencing prevents stale writers committing. Remote publication is not automatically reversible. Cache entries require complete keys, digest checks and compatible provenance; quarantine untrusted entries. Signatures prove only the applicable cryptographic statement, not safety. Source pinning prevents dependency confusion. Sandbox requirements fail closed if unavailable; no untrusted build scripts by default. All network and data export requires scoped authorization. Offline trust freshness must be reported. No mandatory telemetry, AI, centralized registry, remote authorization for locally trusted artifacts or remote kill switch. AI proposals are untrusted and use ordinary authorization. Safe Rust is required for Danga-owned targets; dependency review remains necessary.

## 17. Extension and compatibility boundaries

Version API, protocol, manifest, lockfile, cache key and artifact schemas independently. Negotiate required capabilities and reject unknown mandatory semantics. Preserve optional extensions only where safe. Never reinterpret existing canonical bytes under a new identity scheme. Migrations preserve original data until verified commit. CLI, library, RPC, IDE, MCP and ABI adapters share application contracts and cannot bypass policy. Plugins run in suitable isolation with scoped permissions and explicit lifecycle. Remote workers receive only authorized inputs and short-lived credentials. Portable artifact intent is distinct from native binary compatibility. Preserve compiler and runtime authority for adaptation. Long-term reconstruction requires verified inputs, toolchain identity, target constraints and provenance, not a promise of universal execution.

## 18. Independent-file-first implementation sequence

This order is proposed and must be checked against complete file specifications before implementation. First ratify workspace and identity ADRs. Then establish core error/result, units, version, digest and canonicalization contracts in actual dependency order; establish identity values and validation. Next define configuration and manifest models, storage and provider ports, policy and resource contracts. Implement pure graph models, resolver constraints and DAG validation before solver and scheduler. Add lockfile codecs and transaction contracts before publication. Implement compiler request/response and adapter contracts before build orchestration. Add local infrastructure and sandbox enforcement before effectful commands. Add cache, registry and remote workers only after trust and transaction boundaries pass conformance. Compose application service and CLI after domain services; expose only implemented functionality. Each file must compile with its approved dependencies, document integration paths and tests, and avoid placeholders. A later discovery of incompatible contracts blocks dependent work until resolved; do not silently edit approved foundational files.

## 19. Mandatory verification matrix

| Scenario | Required evidence |
|---|---|
| Core imports CLI | dependency check rejects edge |
| Compiler imports Danga | dependency check rejects edge |
| Adapter substitution | same domain outcomes with equivalent evidence |
| Missing workspace membership | no successful workspace build claim |
| Legacy package command | compatibility test before migration |
| Same package name from distinct sources | distinct identities |
| Same identity with conflicting content | integrity failure |
| Failed canonical write | no staged publication |
| Unknown required schema | explicit unsupported error |
| Optional extension round trip | preserved when permitted |
| Include cycle | diagnostic with cycle path |
| Symlink escape | denied at filesystem boundary |
| Conflicting trust policy | fail closed |
| Offline discovery | no network invocation |
| Dry-run mutation | no state change |
| Missing discovery evidence | incomplete plan explicitly reported |
| Plan input changed | revalidation failure |
| Unknown capability | no dispatch |
| Provider unavailable | structured failure |
| Unauthorized external tool | no process start |
| Malicious shell argument | literal argument or rejection |
| Build graph cycle | no task execution |
| Aggregate resource denial | no overcommit |
| Concurrent conflicting outputs | serialized or rejected |
| Cancellation before dispatch | no new task |
| Remote cancellation unconfirmed | uncertain state retained |
| Retry of uncertain effect | reconciliation required |
| Stale fencing token | commit rejected |
| Crash before commit | recoverable journal |
| Crash after remote effect | receipt reconciliation |
| Corrupt cache blob | quarantine, no hit |
| Incomplete cache key | regression fixture detects invalid reuse |
| Missing mandatory isolation | no execution |
| Secret in diagnostic | redaction test |
| Unapproved export | no transfer |
| Unsupported ABI | no invocation |
| Compiler success without artifact | verification failure |
| Partial task completion | no full success |
| Migration failure | original state retained |
| Plugin permission escalation | denied |
| Disabled AI | core workflow still functions |
| Runtime-free artifact | no mandatory Danga runtime dependency |

## 20. Completion and review gate

A contribution is acceptable only when its scope, inspected commit, authoritative file contracts, dependency edges, compatibility impact, threat model, resource accounting, failure behavior and verification evidence are recorded. Run applicable unit, integration, property, adversarial, offline and crash-recovery tests in supported configurations. Record exact commands and outcomes; do not claim unrun tests pass. Require explicit approval for workspace changes, new dependencies, public contract changes and source implementation. This revision is documentation only. The full master design, nested instructions, individual specifications and actual implementation graph require further review. No source, manifest, CI or repository mutation is authorized by this document. POCO-REAF remains the long-term objective, constrained by verified compatibility and available resources.
