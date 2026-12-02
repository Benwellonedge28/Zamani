# Zamani Migration Governance

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/maintenance/migration.md` |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Authority | Root `AGENTS.md` and applicable approved subordinate contracts |
| Applicability | All current and future components, formats, platforms, domains and contributors |

Normative terminology inherits AGENTS.md. This document defines engineering procedures, not an executable migration service, new canonical schema, permission grant or assertion of existing compatibility.

## 2. Purpose and ownership

Migration MUST preserve required meaning while transitioning between explicitly identified contracts or environments. POCO-REAF requires durable semantics and compatible realizations, not unconditional execution of every historical binary on every future machine. Migration MUST NOT silently reinterpret a program, erase extensions, weaken security or substitute an unsupported capability.

This document owns migration planning, transition sequencing, execution integrity, recovery and migration-specific acceptance. Component owners retain authority over semantics, schemas and supported versions. Governance owns authorization and architectural decisions; quality owns gate acceptance; security owns security policy; verification owns evidence methods; CI/CD owns execution orchestration; Git owns repository transitions. `README.md` owns common maintenance coordination, `refactoring.md` owns behavior-preserving restructuring, `bug_resolution.md` owns defect correction, and `incident_response.md` owns incident coordination. A migration may accompany any of these activities but MUST retain its distinct obligations. Reference authoritative records rather than creating competing registries.

## 3. Repository reconciliation

At the inspected revision, AGENTS.md section 57 requires documented schemas, encoding, field semantics, numeric representations, endianness where relevant, validation, compatibility, unknown-field handling, extension preservation and resource constraints. External serialized input is untrusted; undocumented Rust memory layout is not a persistence contract. Migration MUST preserve required meaning. Section 58 treats public APIs as architectural contracts and requires intentional, documented, authorized breaking changes. Section 75 requires explicit long-term compatibility mechanisms and prohibits blindly executing older artifacts when their assumptions conflict with current security requirements.

`src/lib.rs` forbids unsafe Rust and explicitly distinguishes installed Cargo package version from language, grammar, compiler API, IR schema, provider API and firmware versions. Its canonical ownership boundaries MUST survive migrations. `Cargo.toml` declares package version 0.1.0, edition 2021, Rust version 1.97, library `zamani_compiler`, compiler binary and feature-gated LSP and package binaries. Default features are empty; `lsp`, `buildsystem`, `full` and `omniversal` are declared. These declarations do not establish that any feature combination builds or that any migration is implemented. No explicit workspace table appears in the inspected manifest. Workspace migration procedures apply only where actual manifests establish workspace membership.

## 4. Migration classification and authority

Classify each transition by source and destination contract, affected owners, persistent state, observable behavior, reversibility and deployment effects. Distinguish source-language evolution, grammar/AST changes, semantic and IR schema evolution, API/ABI changes, package and artifact conversion, configuration migration, dependency and toolchain upgrades, target or provider changes, and operational state migration. Multiple classifications may apply. Do not infer compatibility from a shared version number or a successful parser invocation.

An authorized inspection or design task does not authorize conversion, deployment, data transfer, deletion, dependency replacement or publication. Obtain applicable authorization for the exact transition, paths, data, environments, external destinations, resource budgets and destructive effects. Material changes require revalidation before execution. Breaking changes require the applicable architectural and compatibility decision. Preserve unrelated changes. Emergency conditions do not establish unrestricted authority. A migration that cannot satisfy a binding security or semantic requirement MUST be blocked, not waived through a maintenance label.

## 5. Inventory and compatibility contract

Establish the exact repository revision, source and destination versions in each relevant version namespace, artifact digests, schema identifiers, feature sets, dependency graph, toolchain, target, provider capabilities, configuration, state ownership and supported operating conditions. Enumerate producers, consumers, adapters, persisted artifacts, caches, checkpoints, generated outputs, documentation, tests and deployment dependencies. Distinguish confirmed absence, inaccessible inputs and uninspected inputs. Inspect applicable nested instructions and historical decisions.

For each affected contract record the supported direction: old reader/new writer, new reader/old writer, mixed-version interaction, upgrade, downgrade, or no supported transition. Compatibility in one direction does not imply the reverse. Separate syntactic acceptance, semantic equivalence, binary compatibility, protocol interoperability and operational suitability. Record required invariants, permitted differences, unsupported capabilities, loss conditions and security restrictions. Unknown compatibility is not compatibility. Define how a consumer detects and rejects unsupported versions before interpreting or executing their content.

## 6. Transition planning and dependency order

Construct a dependency graph of migration obligations, including schema readers and writers, canonical types, generators, adapters, consumers, configuration, tests, state transformations and deployment dependencies. Identify prerequisite relationships and conditional feature/target edges. Prefer independently verifiable foundational contracts before dependent files; jointly specify strongly connected groups where independent compilation is impossible. Do not invent missing interfaces or assume that a planned dependency is already implemented.

For each transition identify source preconditions, transformation, destination postconditions, verification, failure behavior and recovery route. Select direct or staged conversion only where each edge is supported. A sequence of individually supported edges is not proof that the composed transformation preserves all required invariants; verify the composition. Resolve ambiguous paths through approved policy, not arbitrary version ordering. Record whether mixed-version operation is supported and for which operations. Where appropriate use expand/transition/contract sequencing: introduce compatible readers and adapters, transition writers and state, then retire old interfaces only after verified consumer migration and separate applicable authorization. Do not mandate this pattern where the actual protocol cannot support it.

Prepare each affected file under its approved implementation contract. Identify the baseline, expected identities, exact modifications and integration dependencies. Necessary corrections to earlier files require justified review; avoiding rework never justifies retaining a known defect. Define checkpoints, acceptance gates, recovery prerequisites and ownership before execution. No arbitrary maximum migration chain length or graph size may become an architectural limit; operational budgets may bound a particular invocation with explicit failure and continuation behavior.

## 7. Semantic, schema and artifact preservation

Map every required source field, operation, effect, type, resource identity, reference and invariant to its destination representation. Distinguish unchanged meaning, equivalent representation, explicitly authorized semantic change, unsupported mapping and unknown mapping. Preserve extension payloads and unknown fields according to the authoritative schema; opaque preservation does not authorize interpreting or executing unknown semantics. If a destination cannot preserve required meaning, reject the transition or obtain an explicit decision for a separately classified lossy conversion. Never silently truncate, substitute defaults, coerce precision, discard metadata or collapse distinct identifiers.

Validate input before transformation and validate output independently against the destination contract. Numeric conversion MUST account for range, signedness, precision, rounding, overflow, NaN and infinity where applicable. Define encoding and endianness rather than relying on host layout. Preserve reference integrity, ordering where meaningful, identity relationships, ownership and lifecycle semantics. Detect malformed, cyclic or adversarial structures according to the owning format. Bound parsing and allocation through approved resource policy, not arbitrary universal ceilings. Preserve original bytes where required for provenance, signatures or recovery; transformed bytes require new integrity evidence and MUST NOT inherit the original signature as if unchanged.

For source-language and IR migration preserve binding, typing, evaluation order, effects, control flow, memory semantics and domain-specific meaning. Canonical AST, ZUIR and domain representations remain owned by their respective components; do not create a parallel semantic authority. For target artifacts distinguish portable semantic representations from target-specific machine code and provider-specific execution artifacts. Recompile or regenerate through authorized canonical paths when required; never claim binary portability merely because a semantic representation is portable. Generated files MUST derive from the authoritative generation inputs and be verified against those inputs.

## 8. Cross-domain and platform transitions

Classical migration MUST preserve integer and floating-point contracts, memory ordering, ABI obligations and observable effects. Quantum migration MUST preserve logical resource identity, operation ordering, measurement semantics, classical feedback and applicable channel or timing constraints. Where equivalence is statistical, define the approved metric, confidence, sampling conditions and independent reference; exact byte equality or a single successful shot is insufficient. Do not claim arbitrary unknown quantum states can be copied, backed up or restored. Hardware calibration and physical mappings must be revalidated for the destination; logical meaning is not a guarantee of identical physical behavior.

HDL migration MUST preserve clock/reset semantics, signal widths, timing constraints, state transitions and synthesis assumptions; simulation does not establish physical timing closure. AI and tensor migration MUST preserve shape, layout, dtype, quantization semantics, model/operator versions and applicable numerical tolerances; retraining or lossy conversion is a distinct authorized change. Distributed migration MUST preserve protocol compatibility, identity, consistency, ordering, durable state, fencing and failure semantics; a mixed-version cluster is supported only when its contracts and tests establish that support. Embedded and accelerator transitions MUST validate actual memory, instruction, device, power and timing capabilities. Hybrid transitions MUST verify cross-domain boundaries and resource coordination, not just each isolated domain.

Capability discovery and target selection belong to their canonical owners. Do not hardcode device counts, tensor ranks, qubit counts, processor widths, topology or future domain enumerations as universal architectural maxima. Use declared capabilities, checked representation bounds, resource availability and approved operational budgets. Unsupported hardware or provider features MUST produce explicit diagnostics rather than silent emulation or fallback that changes semantics, privacy, cost or execution conditions.

## 9. Dependencies, toolchains, APIs and configuration

For dependency or toolchain transitions inspect actual manifests, lockfiles, build scripts, generated code, feature unification, target support, licenses, security advisories, unsafe exposure, offline availability and reproducibility. Record exact before/after resolved graphs and justify changes. Do not alter unrelated dependencies or edit checksums to force acceptance. Verify relevant configurations under the actual supported toolchains; a moving channel name is not a reproducible toolchain identity. Missing offline inputs block offline migration rather than silently enabling network access. Do not execute untrusted build scripts or procedural macros outside the approved execution environment.

For public APIs preserve signatures, types, trait obligations, error semantics and documented behavior unless an approved breaking change explicitly supersedes them. Use versioned adapters and deprecation guidance where appropriate; do not expose private structures merely to simplify conversion. Verify downstream consumers and applicable ABI or protocol compatibility independently. Configuration migration MUST distinguish absent, explicit, inherited and default values; preserve user intent, secret references and precedence. Never turn a previously disabled telemetry, network or remote-control capability on through an implicit default. Validate destination configuration before activation. Document changed defaults and unsupported settings with actionable diagnostics.

## 10. Execution integrity and resource safety

Execute only against the approved source identity and destination scope. Revalidate source revisions, state generations, expected destination conditions, authorization, capabilities and resource availability before mutation. Plan read-only discovery and dry runs separately from writes; a preview is not proof of execution. A dry run MUST disclose any side effects it actually performs. Prefer isolated staging, verified backups where technically possible, and atomic promotion where the storage or deployment substrate supports it. Do not claim atomicity across systems without a proven transaction protocol. For non-atomic transitions define durable progress, fencing, reconciliation and compensation or forward recovery.

Use checked arithmetic, bounded allocations, streaming or partitioned conversion where appropriate, backpressure, cancellation and explicit resource accounting. Resource budgets derive from policy and actual capacity. Cancellation MUST have documented safe boundaries, cleanup and resumability; it MUST NOT leave an unreported partially activated state. Resume only after validating checkpoint identity, source consistency, transformation version and destination state. Idempotency MUST be established for operations claimed safe to retry; lost responses require inspection before retrying non-idempotent operations. Concurrent writers require an approved consistency strategy such as quiescence, snapshots with change capture, generation checks or protocol-specific fencing. A client-side preflight alone is not atomic concurrency control.

Preserve Safe Rust throughout applicable code. Do not introduce unsafe blocks, hidden network access, secret exposure or unapproved external processing to make migration easier. Authenticate and validate external artifacts as required by their security contracts. Integrity digests establish byte identity, not trust by themselves. Restrict sensitive logs and migration records; preserve necessary provenance without storing secrets. No external transmission without applicable authorization.

## 11. Recovery, rollback and retirement

Define recovery before execution. Identify which operations are reversible, conditionally reversible, irreversible or require forward repair. A downgrade is not a rollback unless the old reader and state contract can consume the resulting data without violating required meaning or security. Validate backups by an applicable restoration exercise; mere existence is insufficient. Protect backups and checkpoints with access controls, retention policy and integrity verification. Do not promise restoration of state that cannot be captured, including arbitrary live quantum state or external irreversible effects.

On failure stop affected promotion, preserve evidence, classify partial effects, and reconcile actual source and destination state. Do not blindly rerun, delete originals or revert unrelated changes. Recovery actions require applicable authorization. If rollback would restore a known security vulnerability or invalidate newly written state, use an approved containment or forward-recovery route instead. Escalate incidents to `incident_response.md` when applicable. Keep the original failure and subsequent attempts traceable; a successful retry does not erase the failure.

Retire compatibility adapters, old schemas, data copies and deprecated interfaces only after evidence establishes the approved retirement conditions, consumer readiness, recovery obligations and applicable retention requirements. Do not impose a universal deprecation interval. Deletion, key destruction, remote publication and release remain separately authorized operations. Preserve historical contracts and migration guidance needed for future maintainers.

## 12. Verification and acceptance procedure

Derive obligations from approved source and destination contracts, affected consumers, security policy and actual operating conditions. Verify original artifacts and fixtures, transformation correctness, destination validation, semantic equivalence, integration, resource behavior, concurrency, cancellation, recovery, compatibility directions and applicable performance requirements. Use independent mathematical or semantic references where relevant. Round trips are required only where reversibility is promised; they cannot alone establish correctness because inverse transformations may share a defect. Use historical fixtures with known expected meaning and negative cases for unsupported versions, malformed data and missing capabilities. Verify mixed-version operation and interruption at meaningful transition boundaries where supported.

Run applicable formatting, compilation, lint, tests, documentation, security and formal verification under the actual repository configuration. Record commands, tool versions, target/features, inputs, raw outcomes and limitations. Distinguish simulation, emulation, cross-compilation and physical execution. Verify the exact destination artifact and actual activated state separately from build success. Use canonical evidence outcomes: passed, failed, skipped, cancelled, not executed, inconclusive and not applicable. A required missing, failed or inconclusive obligation blocks acceptance; not applicable requires justification. Gate success is eligibility, not execution authorization. Invalidate evidence when relevant contracts, inputs, transformation, dependencies, target, policy or destination state change. Do not weaken tests or security controls to obtain a passing result.

## 13. Migration record and handoff

Maintain a traceable record containing assignment and authorization references; repository and exact source/destination identities; owners; version namespaces; affected paths, artifacts, consumers and environments; classification; compatibility matrix; mapping and invariants; approved differences; dependency order; resource and security policies; execution plan; recovery and retirement conditions; verification obligations and evidence; actual effects; outstanding risks; and final disposition. Reference existing canonical records rather than duplicating them. Proposed procedural dispositions are planned, blocked, executing, interrupted, awaiting verification, accepted, recovered without acceptance, and abandoned. These are not a new runtime enum or substitute for verification outcomes.

Report the actual commit, PR, deployment or publication identity only when verified. Local draft or archive preparation is not remote execution. Distinguish successful conversion from successful activation and production readiness. Provide operators and future developers with supported paths, prerequisites, commands or interfaces, expected diagnostics, recovery guidance and known limitations. Preserve evidence of approved lossy changes and unsupported directions. Unresolved critical defects remain blockers, not technical debt exemptions. Handoff MUST enable another authorized contributor to resume without inventing missing decisions.

## 14. Acceptance criteria and verification scenarios

### Acceptance criteria

1. Exact source and destination identities are recorded and independently checked.
2. Each version namespace is identified separately.
3. Applicable instructions and authoritative owners are resolved.
4. Transition classification and authorized scope are explicit.
5. Affected producers, consumers and persistent state are inventoried.
6. Compatibility directions and unsupported cases are documented.
7. Required semantic invariants and permitted differences are approved.
8. Every required field and operation has a validated mapping or explicit rejection.
9. Unknown fields and extensions follow the owning schema.
10. Numeric and encoding conversions preserve required meaning.
11. Dependency ordering and conditional edges are verified.
12. Each affected file has an approved implementation contract.
13. Canonical architectural ownership and Safe Rust remain intact.
14. Target capabilities and domain-specific obligations are validated.
15. Dependency, toolchain and feature changes are justified and verified.
16. Configuration migration preserves user intent and security defaults.
17. Resource accounting and cancellation behavior are explicit and tested.
18. Concurrent mutation and partial effects have defined controls.
19. Retry and resume behavior is verified against actual state.
20. Recovery feasibility and irreversible effects are documented before execution.
21. Sensitive inputs and evidence remain protected.
22. Historical fixtures and independent reference tests verify required meaning.
23. Unsupported versions and malformed inputs are rejected safely.
24. Applicable integration, security, performance and compatibility checks pass.
25. Exact destination artifacts and activation state are verified separately.
26. Stale evidence is invalidated and required missing checks block acceptance.
27. Retirement and destructive operations retain separate authorization.
28. Handoff and final disposition accurately identify verified scope and limitations.

### Verification scenarios

| Scenario | Required result |
|---|---|
| Package version matches but IR schema differs | Negotiate schema independently; reject unsupported interpretation |
| Old artifact violates current security policy | Block execution; use approved safe conversion if available |
| Unknown extension is encountered | Preserve or reject according to schema; never silently discard |
| Destination cannot represent a required integer | Reject or apply separately authorized conversion; no silent truncation |
| Endianness differs | Decode and encode explicitly; verify expected numeric meaning |
| Two migration edges lose information in composition | Block composed path despite individual edge acceptance |
| Consumer has not adopted new schema | Prevent incompatible writer activation |
| Source changes after approval | Revalidate identity and authorization before mutation |
| Resource budget is exhausted | Return explicit failure or safe checkpoint without hidden partial promotion |
| Cancellation occurs during staging | Preserve source and reconcile staged state according to contract |
| Response is lost after a non-idempotent write | Inspect actual state before retry |
| Concurrent writer changes state generation | Detect conflict and prevent stale promotion |
| Backup exists but restoration fails | Block reliance on that recovery route |
| Downgrade cannot read newly written data | Reject rollback; select authorized forward recovery |
| Quantum target has different calibration | Revalidate physical mapping and applicable statistical obligations |
| Live unknown quantum state cannot be captured | Disclose recovery limitation; do not claim snapshot restoration |
| HDL simulation passes but timing closure is absent | Do not claim physical target readiness |
| Tensor conversion changes precision beyond tolerance | Reject unless separately authorized semantic change |
| Mixed-version distributed protocol fails fencing | Block mixed-version activation |
| Offline dependency is unavailable | Report blocked; do not silently fetch |
| CI passes while required migration test is skipped | Withhold acceptance and report missing evidence |
| Deprecated adapter still has supported consumers | Prevent retirement until approved conditions are verified |

## 15. Verification status and limitations

This proposed document was prepared against the inspected revision using fresh reads of AGENTS.md, src/lib.rs and Cargo.toml, plus scoped inspection of the preceding maintenance README, refactoring and quality gates documents in the cumulative archive. It does not establish that all repository files were read, that any migration implementation exists, or that any compatibility claim has been verified. No compilation, executable conformance testing, migration exercise, recovery exercise, hardware execution, security scan or independent review was performed. The proposed record fields, procedural dispositions and acceptance procedure require approval; component-specific contracts and applicable governance remain authoritative. No source code, remote repository state, release or pull request was changed. Archive integrity verification is distinct from technical conformance and production acceptance.
