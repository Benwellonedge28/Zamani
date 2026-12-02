# Zamani Feature Management

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/dependencies/feature_management.md |
| Authority | Root AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Repository baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | Cargo features, conditional compilation and configuration compatibility |

## 2. Purpose and ownership

This document owns the governance of build-time feature declarations, activation, composition, conditional compilation, compatibility and evidence. It does not own language feature semantics, target capability discovery, runtime authorization, package resolution or domain algorithms. `cargo_manifests.md` owns manifest structure; `dependency_selection.md` and `dependency_review.md` own dependency eligibility; `lockfiles.md` owns resolution records; `licensing.md` owns license obligations. The CI feature matrix specification owns pipeline execution and reporting, not feature semantics. Component owners define optional functionality and its contracts. Governance owns authorization. No feature change is authorized by this document alone.

## 3. Repository reconciliation

At the inspected revision, root Cargo.toml declares `default = []`, `lsp = []`, `buildsystem = []`, `full = []`, and `omniversal = []`. The `zamani-lsp` and `zamani-pkg` binaries require `lsp` and `buildsystem` respectively. The manifest comments distinguish lightweight components from the aspirational full surface. Documentation metadata requests all features. The root manifest contains no explicit workspace table. An empty activation list may still select source code through cfg or required-features; it is neither evidence of complete implementation nor evidence of absence of functionality. The library composition root `src/lib.rs` forbids unsafe code and exposes canonical subsystem boundaries. AGENTS.md section 66 requires documented optional functionality, deliberate defaults, validation of intended combinations and explicit rejection of unsupported combinations. Minimal build success is not evidence of optional functionality. These observations do not establish that any configuration currently compiles. Use the actual CONTRIBUTION path, not the illustrative CONTRIBUTING spelling in the architecture proposal.

## 4. Feature identity and contract

Each feature MUST have a documented owning package, stable name, purpose, activation mechanism, implementation status, affected public interfaces, dependency effects, supported targets, prerequisites, incompatible combinations, security implications and verification obligations. Names must follow established package conventions; avoid aliases with indistinguishable semantics unless a compatibility transition requires them. Distinguish a Cargo feature from a language construct, runtime configuration, target capability, extension identifier and authorization grant. Record the exact manifest and source locations implementing activation. A feature declaration is not a capability certification. Aggregate names such as full must describe their actual closure, not imply universal support. A planned feature must be labeled unimplemented until evidence establishes otherwise. Do not introduce flags solely to conceal broken code or suppress required verification.

## 5. Defaults and optional dependencies

Default features MUST be intentional, documented and reviewed for footprint, portability, offline operation, security and consumer compatibility. Preserve existing defaults absent an authorized change. A minimal build must retain the invariants and functionality promised by its own contract. Disabling defaults must not silently remove mandatory validation or change the meaning of accepted programs. Optional dependencies must correspond to real optional functionality and have explicit activation paths. Review implicit optional dependency features, `dep:` activation, dependency feature forwarding and weak forwarding (`?/`) where supported by the declared toolchain. Use weak forwarding only when the dependency must not be activated by the forwarding feature alone. `default-features = false` on one dependency edge does not guarantee defaults remain disabled across the resolved graph. Inspect effective activation rather than inferring it from a single declaration. Do not add dependencies or change lockfiles as incidental documentation work.

## 6. Composition and resolution

Prefer additive feature semantics: enabling another feature should add capability without invalidating existing behavior. Cargo feature unification can combine requests from multiple consumers; design libraries to tolerate intended unions. Where combinations genuinely cannot coexist, document the reason, supported alternatives and explicit diagnostic. Do not rely on feature ordering or a last-wins convention. Resolve package identity, dependency kind, host/target context, resolver version and actual workspace membership before interpreting the feature graph. Resolver behavior can separate some host, target and development activations; do not assume a particular resolver or universal separation. Review duplicate versions, renamed dependencies, target predicates and aggregate feature closure. A feature cycle or redundant activation must be assessed against actual Cargo semantics and maintainability, not automatically classified as a compiler error. Compare effective graphs before and after changes. Do not invent a second feature resolver in the compiler or Danga.

## 7. Conditional compilation and architecture

Use conditional compilation at the smallest appropriate ownership boundary. Keep canonical types, semantic validation and public contracts coherent across supported configurations. Do not duplicate canonical IR, resource identity, capability types or security policy to satisfy feature-specific builds. Where an optional implementation is absent, expose a documented availability boundary or omit the API according to its contract; never return fabricated success. Conditional public exports require compatibility review. Validate cfg names and values using the actual toolchain; review build-script-generated cfgs and their declared values. Distinguish cfg attributes that remove code from `cfg!` expressions that produce booleans without removing branches from type checking. Review tests, examples, benchmarks, binaries and documentation under their actual activation conditions. Target dependency tables must use supported Cargo target predicates, not feature predicates masquerading as target selection. No feature may weaken crate safety lints, bypass validation or hide an unresolved architectural dependency.

## 8. POCO-REAF and runtime capabilities

Build-time availability is one input to runtime capability negotiation, not a replacement for it. An enabled backend does not prove a device exists, that a provider is reachable, that resources are sufficient or that execution is authorized. The owning runtime and hardware boundaries must validate actual capabilities and policy before execution. Distinguish compilation host, artifact target and execution device. Preserve semantic meaning across compatible realizations; unsupported functionality must be diagnosed rather than silently approximated. Features must not encode arbitrary universal limits on qubits, cores, threads, accelerators, memory, tensor dimensions, network participants or future architectures. Operational budgets remain configurable under their canonical owners. New computational domains must be extensible without requiring a closed global feature taxonomy. Do not promise execution on every target merely because an aggregate feature compiles.

## 9. Security, licensing and offline operation

All supported configurations MUST preserve Safe Rust, input validation, authorization, integrity checks and applicable security invariants. A feature must not disable mandatory checks for performance, debugging or convenience. Assess direct and transitive unsafe exposure, native linkage, build scripts, procedural macros, generated code and provider integrations under the actual activation graph. A safe wrapper does not establish compliance of its dependencies. Review licenses and distribution obligations for each relevant resolved configuration. Features that enable networking or external services must document explicit operational requirements and must not silently introduce telemetry or unauthorized network access. Offline claims require the necessary sources, toolchain and artifacts to be available under the approved policy; an offline flag cannot manufacture missing dependencies. Record unavailable inputs and fail explicitly. Build untrusted dependencies only in authorized isolated environments; never disclose credentials in diagnostics or evidence.

## 10. Compatibility matrix design

The owning component MUST document supported, unsupported and unverified configurations. Each matrix row identifies package and revision, feature request, effective activation, target, host where relevant, toolchain, profile, target kind, expected result and required checks. Include default and no-default builds, each independently supported feature, meaningful unions, aggregate features, relevant dependency forwarding, target-specific configurations and explicitly unsupported combinations. Include consumer-driven unification cases when a library exposes features. All-features is a useful test only with a defined expected result; it may be unsupported if the documented contract genuinely excludes a union. Do not claim exhaustive coverage from pairwise sampling. When exhaustive enumeration is impractical, derive coverage from interaction risks, constraints and equivalence classes; document omissions and residual risk. Use configurable verification budgets and report incomplete exploration. No fixed universal feature-count ceiling is permitted. Matrix generation must not silently omit newly declared features. CI implementation belongs to the CI owner.

## 11. Change procedure and lifecycle

1. Establish revision, applicable instructions, package owner and authorized scope.
2. Inventory manifest declarations, cfg sites, consumers, targets, effective graph and existing evidence.
3. Define the intended functionality and alternatives, including whether a feature is necessary at all.
4. Assess compatibility, default changes, dependency effects, security, licensing, offline behavior and target coverage.
5. Specify supported combinations, negative cases, diagnostics and migration obligations before implementation.
6. Obtain required authorization; apply only scoped manifest and source changes in an implementation task.
7. Validate the effective graph and execute the agreed matrix using the approved toolchain and environment.
8. Compare baseline and candidate behavior, record limitations and obtain review before merge or release.
9. Preserve rollback instructions and evidence; re-evaluate if the baseline changes.

Renaming, removing or changing feature semantics or defaults requires compatibility and deprecation review. Preserve existing consumers through documented transitions where required. An alias must not silently activate additional incompatible behavior. Removal requires separate authorization; a deprecation notice is not permission to remove. Documentation-only work stops before step 6 and does not modify manifests, cfgs, lockfiles or CI.

## 12. Verification and diagnostics

Use explicit package and manifest selection based on actual repository configuration. Illustrative commands, to be adapted to the approved matrix, include `cargo metadata --locked --format-version 1`, `cargo tree --locked -e features`, `cargo check --locked --no-default-features`, `cargo check --locked --features lsp`, and `cargo test --locked --features lsp,buildsystem`. Run all-features only with its documented expected result. Use `--offline` when verifying offline availability with prepared sources; use `--target` for applicable cross-builds. Do not use workspace-specific flags on the assumption that a workspace exists. Commands are examples, not evidence of execution. Compile, link, test and target execution are distinct verification levels. Verify feature-specific binaries and documentation, including the actual required-features contract. Negative tests must assert the intended diagnostic or rejection, not accept unrelated build failure. Record command, revision, toolchain, host, target, profile, requested and resolved features, result, and evidence location. Redact secrets. Classify missing toolchains, sources, hardware or credentials as blocked verification, not successful tests. A failed configuration must not be hidden by deleting the feature or weakening the expected contract.

## 13. Verification scenarios

| ID | Scenario | Required observation |
|---|---|---|
| FM-V01 | Default build | Matches documented default closure |
| FM-V02 | No-default build | Required invariants remain intact |
| FM-V03 | Independent feature | Actual optional functionality verified |
| FM-V04 | Required-feature binary | Availability follows declared requirement |
| FM-V05 | Supported union | Both contracts remain valid |
| FM-V06 | Unsupported union | Explicit intended rejection |
| FM-V07 | Aggregate feature | Actual closure matches documentation |
| FM-V08 | Consumer feature unification | Effective union reviewed and tested |
| FM-V09 | Conflicting default requests | Effective defaults correctly identified |
| FM-V10 | Weak dependency forwarding | No unintended activation |
| FM-V11 | Host build dependency | Host and target contexts distinguished |
| FM-V12 | Target-specific feature | Supported target builds; unsupported case diagnosed |
| FM-V13 | Conditional public export | Consumer compatibility verified |
| FM-V14 | Disabled implementation | No fabricated success |
| FM-V15 | Enabled backend without hardware | Runtime capability failure reported |
| FM-V16 | Security-sensitive combination | Mandatory checks and Safe Rust preserved |
| FM-V17 | Offline prepared environment | Required build inputs resolve without network |
| FM-V18 | Offline missing source | Explicit failure without hidden fetch |
| FM-V19 | Feature deprecation | Existing consumers receive documented transition |
| FM-V20 | Documentation configuration | Advertised APIs match actual availability |
| FM-V21 | Matrix budget exhausted | Incomplete coverage explicitly recorded |
| FM-V22 | New feature declaration | Matrix and ownership inventory updated |

## 14. Acceptance criteria

- FM-A01: Every changed feature has a named package owner and documented purpose.
- FM-A02: Applicable repository revision and instruction chain are recorded.
- FM-A03: Actual manifest and source activation sites are identified.
- FM-A04: Declared and effective feature activation are distinguished.
- FM-A05: Default changes have explicit justification and authorization.
- FM-A06: Optional dependency activation is traceable.
- FM-A07: Dependency forwarding and default propagation are reviewed.
- FM-A08: Resolver and membership assumptions are verified against actual configuration.
- FM-A09: Supported unions preserve documented contracts.
- FM-A10: Unsupported combinations have explicit rejection behavior.
- FM-A11: Aggregate features make no unsupported completeness claims.
- FM-A12: Conditional public interfaces receive compatibility review.
- FM-A13: Canonical subsystem ownership is preserved.
- FM-A14: Mandatory security checks remain active in all supported configurations.
- FM-A15: Safe Rust policy is not weakened.
- FM-A16: Transitive and native exposure is assessed for affected graphs.
- FM-A17: Licensing obligations are reviewed for affected configurations.
- FM-A18: Runtime capabilities and authorization are independently validated.
- FM-A19: No arbitrary architectural capacity ceiling is introduced.
- FM-A20: Offline requirements and missing-input behavior are documented.
- FM-A21: Matrix rows identify expected results and relevant environments.
- FM-A22: Negative tests verify intended rejection rather than unrelated failure.
- FM-A23: Minimal build evidence is not generalized to optional functionality.
- FM-A24: Unverified configurations and residual coverage gaps are recorded.
- FM-A25: Feature lifecycle changes follow compatibility and deprecation governance.
- FM-A26: Baseline and candidate graph differences are reviewed.
- FM-A27: Evidence and rollback instructions are retained without secrets.
- FM-A28: Documentation-only work leaves source, manifests, lockfiles and CI unchanged.

## 15. Evidence, limitations and integration readiness

This proposed document is based on scoped static inspection of AGENTS.md, Cargo.toml, src/lib.rs and CONTRIBUTION/ARCHITECTURE.md at the recorded revision, and the preceding cumulative contribution contracts. The repository observations are not a full inventory of cfg sites, nested manifests, effective dependency graphs or feature consumers. Cargo metadata, feature resolution, compilation, cross-compilation, executable tests, security scans, licensing audits and offline builds were not performed. No current feature is certified production-ready by this document. The proposed record fields, scenario identifiers and matrix procedures require approval; they are documentation contracts, not a new runtime schema or implementation. Existing manifest values and source code remain unchanged. Integrate with the later CI feature matrix document through the ownership and evidence requirements above; do not duplicate its pipeline implementation. If a later repository revision changes these observations, reconcile the evidence before implementation rather than silently rewriting established policy.
