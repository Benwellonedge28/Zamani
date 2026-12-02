# Danga contribution standards

Status: Proposed normative contribution standard

## 1. Purpose

Coordinate package lifecycle responsibilities without absorbing compiler or runtime semantics.

## 2. Governing authority

Root AGENTS.md, applicable nested instructions and approved Danga designs govern this document. Resolve conflicts before implementation. This document does not authorize new source paths or claim existing functionality.

## 3. Ownership

Danga owns package workflows, dependency planning, build orchestration, registry interaction and publication policy. Compiler semantics remain with the compiler; execution semantics remain with the runtime.

## 4. Navigation

Read architecture.md before changing interfaces; consult package_management.md and dependency_resolution.md for package graphs, build_orchestration.md and caching.md for execution, registry.md and publishing.md for distribution, and reproducibility.md for evidence.

## 5. Contribution workflow

Inspect the actual crate manifest, nested instructions, approved designs and module exports. Identify affected contracts and implement independent foundations first. Do not infer implemented capabilities from this handbook.

## 6. Safety and resources

First-party implementation MUST use Safe Rust unless an explicitly approved audited exception applies. Fallible operations MUST return structured errors. Operational budgets MUST derive from configuration, capabilities or policy; justified representation and protocol bounds MUST be documented. Cancellation MUST preserve consistent state.

## 7. Integration and implementation order

Before implementation, identify actual owning files, canonical types, imports, consumers, error contracts and compatibility obligations. Establish independent identities and interfaces before dependent services and adapters. Each nontrivial file requires an approved file-level contract and integration tests. Do not modify manifests, source or CI during documentation-only work.

## 8. Acceptance criteria

A contribution identifies its owning subsystem and demonstrates that no unrelated subsystem contract is changed. Record the inspected commit, exact tests, results and unresolved limitations. Unsupported behavior MUST NOT be represented as success.

---

## 9. Repository baseline and normative precedence

This supplement expands sections 1–8; it does not ratify the proposed master design or authorize implementation. Inspection baseline: `86953f4af2459c3a3ebc598397e77fa47938c9af`. Root AGENTS.md sections 43–45 establish Danga independence, lifecycle responsibilities and package integrity. The first 15,000 characters of `crates/danga/docs/DANGA-MASTER-DESIGN.md` were inspected. The crate-local AGENTS.md and Cargo.toml were absent. Before integration, inspect the complete current master design, applicable specifications, root manifest, nested instructions and actual source inventory. Record discrepancies as blockers, not assumed approvals. A proposed file inventory is not evidence of implementation. Existing approved contracts take precedence over this supplement.

## 10. Authority and dependency register

| Authority | Owns | MUST NOT absorb |
|---|---|---|
| CLI/API | Typed request translation and presentation | Policy decisions or solver logic |
| Application | Authorized workflow composition | Compiler semantics |
| Core identity | Scoped canonical identities | Registry transport |
| Core model | Units, digest and version contracts | Physical resource discovery |
| Core error | Typed failure and diagnostic contracts | CLI exit rendering |
| Configuration | Precedence and provenance | Secret persistence |
| Manifest | Package and workspace declarations | Resolved dependency graph |
| Workspace | Membership and root boundaries | Package authenticity |
| Package | Package lifecycle and source contracts | Solver decisions |
| Resolver | Candidate constraints and solution | Network transport |
| Lockfile | Exact resolved graph persistence | Mutable registry truth |
| Build orchestration | Task DAG and execution coordination | Compiler optimization |
| Compiler adapter | Versioned compilation requests and results | Source-language interpretation |
| Cache | Verified reuse and invalidation | Authorization grants |
| Registry adapter | Metadata and package exchange | Trust policy definition |
| Publishing | Authorized publication transaction | Registry implementation internals |
| Infrastructure ports | Storage, transport and execution contracts | Domain policy |
| Trust services | Evidence and scoped decisions | Cryptographic invention |
| ZUR | Operational runtime coordination | Package resolution |
| ZHAL | Hardware/provider abstraction | Build manifest interpretation |

Dependency direction is CLI/API → application → domain services → ports. Concrete infrastructure implements ports and is injected at composition. The compiler MUST NOT import Danga. Shared canonical types MUST be reused through approved boundaries; do not create duplicate identity systems merely to avoid an adapter. Any proposed dependency that reverses this direction requires architectural review.

## 11. Crate and file integration gate

The intended initial topology is one independent Cargo workspace member with library and CLI binary. It is not yet established by the inspected crate manifest. Do not create a nested workspace or change the root manifest during documentation work. Before proposing integration, establish actual root package/workspace configuration, dependency feature ownership, MSRV, lockfile ownership and CI commands. The proposed commands `cargo check -p danga`, `cargo test -p danga`, and `cargo run -p danga -- --help` become valid acceptance commands only after workspace membership is established. A missing manifest is a readiness blocker, not a reason to fabricate passing commands.

Each file contract MUST specify its exact path, authority, inputs, outputs, visibility, canonical imports, downstream consumers, invariants, error mapping, effects, cancellation, resource accounting, versioning, compatibility and executable acceptance cases. Implement foundational files independently before composition. Register modules only when their implementations exist. Preserve public names unless a reviewed migration authorizes changes.

## 12. Workflow and transaction boundaries

The application MUST normalize requests, discover workspace boundaries, load configuration, evaluate trust, resolve dependencies, negotiate capabilities, construct an immutable plan, authorize effects, reserve resources, execute the DAG, verify outputs, commit and report provenance. This is a dependency model, not permission to perform discovery before authorizing its effects. Network discovery, filesystem mutation, process launch, credential access and remote submission require applicable authorization at their own boundary. Dry-run MUST NOT execute planned effects; any permitted discovery must be separately declared and scoped. Offline mode MUST prevent network access including fallback and plugin paths.

Record intent before externally visible mutations. Distinguish prepared, executing, verifying, committed, aborted and recovery-required states. A failed or cancelled workflow MUST NOT publish partial outputs as successful. Local atomic replacement requires platform support; remote effects require receipts and reconciliation. An uncertain remote commit MUST NOT be retried blindly. Fencing tokens prevent stale lease holders from committing. Recovery MUST preserve unrelated user modifications and require authorization for destructive actions.

## 13. Configuration, identities and persistent contracts

`Zamani.toml` owns package identity, entry points, language features and dependencies. `Danga.toml` owns workspace orchestration, tasks, profiles and targets. Specialized policy, contract, trust, deployment and reproduction manifests are optional proposed contracts. `Danga.lock` records exact graph, source, digest, feature and schema/resolver identities. These names describe the master design; verify actual parser contracts before claiming support.

Configuration precedence is defaults, user, workspace, project, invocation, constrained by non-overridable trust policies. Preserve provenance for every effective value. Unknown required fields fail; safe optional extensions may be preserved. Includes require explicit boundaries and cycle detection. No plaintext secrets in manifests, lockfiles, cache keys or diagnostics.

Canonical identities MUST specify scope, equality, encoding and version. Content identity includes digest algorithm and bytes; it does not prove authenticity, authorization or compatibility. Normalize paths relative to a declared root, reject traversal and verify symlink boundaries at effect time. Use checked arithmetic and explicit units. Distinguish absent, unknown, unsupported and denied. Do not persist Rust native memory layout or hash iteration order as a wire contract.

## 14. Package and build integrity

Resolution MUST be deterministic for a fixed candidate universe and equivalent inputs. Version semantics are ecosystem-specific. Explain unsatisfiable constraints using dependency paths. Locked mode preserves the graph; offline mode forbids network access; frozen combines both. Updates require explicit scope and a graph diff. Verify metadata and content against configured trust roots; signatures do not establish package safety. Reject ambiguous identities, archive escapes and decompression exhaustion. Yanking and revocation inform policy without silently deleting local artifacts.

Build plans MUST declare task dependencies, inputs, outputs, tools and effects. Reject cycles before dispatch. Resource admission uses negotiated capacity, not fixed worker counts. Cache keys include source digests, resolved graph, compiler identity, target, flags, relevant environment and policy-sensitive inputs. Function-level reuse requires compiler-provided invalidation evidence; otherwise use compilation-unit granularity. Verify cached content and provenance before reuse. Quarantine invalid entries. Garbage collection MUST respect active leases and reachability.

## 15. Compiler, runtime and target interoperability

Compiler adapters MUST negotiate versions and capabilities, submit typed compilation requests, preserve diagnostics, validate artifact manifests and propagate cancellation. Danga MUST NOT own ZUIR semantics, compiler optimization, quantum routing or scheduling, HDL synthesis or physical device control. Target descriptors are extensible; new domains must not require a closed enumeration update when existing contracts suffice. A declared target does not establish availability or feasibility. Quantum execution requires appropriate capability, calibration and authorization evidence; stochastic outcomes require declared statistical acceptance rather than fabricated bitwise equality. Native artifacts require compatible execution environments; portable artifacts may require explicit translation or recompilation. Runtime-free artifacts MUST NOT gain a mandatory ZUR dependency through Danga.

## 16. Security, sovereignty and resource policy

First-party Danga Rust targets MUST forbid unsafe code under the master design. Dependency review is independent of first-party memory safety. Sandbox enforcement MUST fail closed when required isolation is unavailable. Untrusted scripts MUST NOT receive ambient filesystem, network or credential access. Use typed process arguments, not shell interpolation of untrusted input. Remote workers require authentication, capability negotiation, isolation, scoped credentials and explicit data-export authorization. Registered workers are not automatically trustworthy. Plugins and AI advice remain subject to normal policy and verification. No hidden telemetry, mandatory AI, central authorization dependency or remote kill switch.

Operational budgets derive from configuration, negotiated capacity and policy. Distinguish semantic constraints, protocol bounds, representational bounds and invocation limits. Account for cumulative memory, storage, network, tasks and time; a per-object limit alone is insufficient. Check admission before expensive work, propagate cancellation through child tasks and reconcile reservations on all exits. Missing limits do not imply infinite resources. Record nondeterministic inputs and outcomes honestly.

## 17. Independent-first implementation sequence

The following is a proposed ordering, subject to actual file specifications and dependency graph inspection:

1. Core errors, identity primitives, units, version and digest contracts.
2. Canonicalization and invariant validation; independent codecs.
3. Configuration source models, precedence and provenance.
4. Manifest models, parsing and semantic validation.
5. Workspace boundaries and package source contracts.
6. Resolver constraints, candidate ordering, graph and explanation.
7. Lockfile model, canonical codec and verification.
8. Storage, trust, execution and transport ports; transactional primitives.
9. Build DAG, resource admission, cache and compiler adapter.
10. Registry and publication workflows; recovery and provenance.
11. Application composition, CLI/API adapters and integration verification.

Do not treat this sequence as an approved source inventory. If a later file requires a foundational contract change, stop and reconcile the design rather than introducing a local duplicate or editing an unrelated completed file without review.

## 18. Mandatory acceptance scenarios

| Scenario | Required observable outcome |
|---|---|
| Missing crate manifest | Integration blocked; no fabricated cargo result |
| Unknown required schema field | Typed rejection before effects |
| Optional extension round trip | Safe unknown data preserved |
| Conflicting configuration | Effective value and provenance reported |
| Trust constraint override | Denied despite invocation precedence |
| Include cycle | Diagnostic with cycle path |
| Workspace escape | Rejected before external access |
| Symlink changed after validation | Effect-time boundary check prevents escape |
| Ambiguous package source | No silent substitution |
| Unsatisfiable dependency graph | Constraint paths reported |
| Equivalent shuffled candidates | Same canonical solution |
| Locked graph differs | Failure without lockfile mutation |
| Offline missing dependency | Explicit failure without network fallback |
| Frozen graph mismatch | No network or graph mutation |
| Corrupt package digest | Quarantine or rejection |
| Valid signature but denied policy | No installation |
| Archive expansion exceeds budget | Stop and reconcile temporary storage |
| Untrusted build script | No ambient execution privilege |
| Cyclic task graph | No task dispatch |
| Resource reservation fails | No dependent execution |
| Cancelled child task | Cancellation propagated; no success publication |
| Cache digest mismatch | No cache hit returned |
| Compiler invalidation unavailable | No unsupported function-level reuse |
| Remote worker untrusted | No credential or source export |
| Required sandbox unavailable | Protected operation denied |
| Unsupported target | Actionable incompatibility report |
| Native artifact incompatible | No execution claim |
| Stochastic result | Declared statistical acceptance evidence |
| Dry-run publication | No upload or metadata commit |
| Lost publication response | Reconcile receipt before retry |
| Stale transaction lease | Commit rejected |
| Interrupted local commit | Recover journal without destroying user edits |
| Active cache lease | GC preserves leased content |
| Secret in diagnostic input | Redacted output |
| AI suggests unauthorized command | No execution |
| Local trusted offline workflow | No mandatory central service |

These are required tests, not executed results. Every test must name the owning contract, fixture, expected state transition and prohibited side effects. Use injected test doubles for failure paths and real adapter integration tests for claims about external enforcement.

## 19. Evidence and review dossier

A contribution MUST identify the inspected commit, approved specification revisions, changed paths, canonical authorities, dependency graph, implementation order, effect authorization, resource policy, compatibility impact, threat model, test commands and actual results. Include negative tests, recovery tests and evidence that unrelated components remain unchanged. Report skipped tests and missing prerequisites explicitly. Documentation review does not establish executable readiness. A proposed interface must not be described as shipped merely because its design is detailed. Record unresolved discrepancies between the master design and file-level contracts for owner review.

## 20. Final declaration

Danga is an independent, extensible and sovereign lifecycle toolchain, not a second compiler or runtime. Contributors MUST preserve the authority boundaries, explicit effects, verified integrity, resource-aware scalability and POCO-REAF compatibility objectives established above. This revision is documentation only. No source, manifest, CI, branch or pull request change is authorized by this document. Ratification and implementation readiness require the applicable repository review and evidence gates.
