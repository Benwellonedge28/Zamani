# Zamani Dependency Management Governance

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/dependencies/README.md |
| Authority | Root AGENTS.md and applicable approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Repository baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | All existing and future components, build and distribution environments |

## 2. Purpose and authority

Dependencies MUST be deliberately selected, traceable, replaceable where practicable, and compatible with the approved security, licensing, portability and reproducibility requirements of the consuming component. This document governs admission, change, continued use and retirement of dependencies. It does not implement a resolver, establish a new package registry, authorize manifest changes, or supersede component-specific contracts. MUST, MUST NOT, SHOULD and MAY inherit the root constitution's normative meanings. POCO-REAF requires explicit target and adaptation conditions; dependency availability alone does not establish portability.

## 3. Repository reconciliation

Direct inspection at the recorded commit confirmed root AGENTS.md section 59 requires necessity, license compatibility, maintenance, security history, transitive dependencies, platform compatibility, performance, unsafe exposure, offline availability and replaceability assessments. It prohibits unnecessary duplication and unjustified version or lockfile changes. Actual Cargo manifests determine compilation configuration; a directory under crates/ does not establish workspace membership.

The root Cargo.toml declares package zamani 0.1.0, Rust edition 2021, rust-version 1.97, and license expression Apache-2.0 OR MIT. Its default feature list is empty; lsp, buildsystem, full and omniversal are declared with empty feature lists. The lsp and buildsystem binaries have corresponding required-features. These declarations are not evidence that all feature combinations compile or that aspirational capabilities exist. No workspace table was present in the retrieved root manifest; other manifests have not been inventoried in this continuation.

The root manifest declares antlr-rust 0.3.0-beta, lazy_static, serde (derive), serde_json, thiserror, anyhow, log, env_logger, toml, rand, sha2, sha3, aes-gcm, ed25519-dalek, rsa, hex and wat, plus pretty_assertions as a development dependency. These are declared requirements, not resolved versions, audited dependencies or approval to change them. In particular prerelease status, cryptographic dependencies and parser tooling require evidence appropriate to their actual use. No vulnerability, license or unsafe-code finding is inferred merely from these names.

CONTRIBUTION/ARCHITECTURE.md lists the seven documents below. Actual CONTRIBUTION paths govern this archive; no rename to illustrative CONTRIBUTING paths is authorized.

## 4. Directory ownership and navigation

| Document | Exclusive procedural focus |
|---|---|
| README.md | Shared governance, evidence, lifecycle and admission gates |
| dependency_selection.md | Alternatives, necessity and selection methodology |
| dependency_review.md | Detailed risk assessment and continuing review |
| cargo_manifests.md | Manifest ownership, declarations and workspace reconciliation |
| feature_management.md | Feature semantics, composition and capability boundaries |
| lockfiles.md | Resolution, lockfile changes and reproducible dependency graphs |
| licensing.md | License evidence, obligations and distribution review |

The six companion documents are planned at this point in the archive, not approved or asserted implemented. Component owners retain their actual dependency contracts. Governance owns authorization; compatibility owns public contract changes; CI/CD owns execution of verification gates; security procedures own incident handling. Danga's approved package-management interfaces retain their own implementation authority. Cargo remains authoritative for Rust builds where applicable; this policy does not make Danga a Cargo replacement.

## 5. Scope and dependency identity

Assess direct, transitive, optional, development, build-time, procedural macro, generated-code, native, runtime, toolchain, external service and data/model dependencies where applicable. Categories are extensible and do not define a closed runtime enum. Record ecosystem, package identity, source locator, requested constraint, resolved revision or digest where available, dependency role, consuming component, host/target conditions, enabled features, provenance and license evidence. Distinguish identically named packages from different sources. Distinguish a manifest constraint from a resolved graph and a resolved graph from the actual distributed artifact. Record dynamically loaded or externally provisioned requirements even if absent from Cargo metadata.

## 6. Admission and change procedure

1. Identify the task, owner, approved scope and pinned repository baseline. Read applicable AGENTS and component specifications.
2. Inspect existing manifests, lockfiles, dependency graphs and equivalent internal capabilities. Record missing evidence rather than assuming absence.
3. Define the required capability, supported environments, security boundary, alternatives and reason for external dependency use.
4. Evaluate candidate source, version, maintenance, licensing, unsafe exposure, transitive graph, build behavior, performance and offline availability.
5. Identify affected public contracts, feature combinations, build hosts, targets, release artifacts and migration needs.
6. Prepare a scoped proposal including graph delta, evidence, risks, mitigations, verification and rollback. Obtain applicable authorization before mutation.
7. Apply only authorized changes. Resolve and review the resulting graph using the applicable ecosystem tooling. Do not manually fabricate resolution results.
8. Run applicable checks, record commands and outcomes, and review distribution obligations. Unavailable checks remain outstanding.
9. Submit evidence with the change; do not merge or release on the strength of this document alone. Reconcile changed baselines before approval.

A dependency upgrade, downgrade, source replacement, feature change or removal is a change even if the direct dependency name remains unchanged. A documentation-only assignment MUST NOT mutate manifests or lockfiles.

## 7. Shared evidence contract

Each proposal MUST identify the consuming owner, requirement, alternatives, exact proposed declaration, resolved graph evidence or reason unavailable, source trust, integrity verification, license expression and obligations, maintenance and security assessment date, unsafe exposure, platform and feature conditions, offline acquisition strategy, performance impact, compatibility impact, verification results, rollback approach and approval reference. Record evidence location and baseline revision. Distinguish observed facts, author assertions, inferred risks and unverified assumptions. Do not include credentials, private registry tokens or confidential source contents in public records. This is a procedural record contract, not a prescribed new file format or global registry.

## 8. Security and Safe Rust

Zamani-owned Rust code MUST comply with applicable Safe Rust requirements. A dependency's use of unsafe code, native libraries, FFI, build scripts or procedural macros requires explicit assessment; neither a safe public API nor successful compilation establishes the absence of unsafe behavior. Do not bypass a stricter component policy through a wrapper or generated code. Assess source authenticity, integrity, advisory coverage, maintenance, build-time execution, network access, filesystem permissions and secret exposure. Use least privilege and approved isolated execution where supported. Do not execute untrusted build scripts merely to inspect metadata. An advisory-free scan is time-scoped evidence, not a proof of security. Exceptions require applicable governance authorization and documented scope, mitigation and review conditions; no exception overrides root prohibitions.

## 9. Resource and platform requirements

Dependency requirements MUST be expressed through actual host and target capabilities, configuration, workload characteristics and resource policies. Do not introduce arbitrary limits on devices, qubits, cores, memory, tensor dimensions, package graph size or future architectures. Resolution depth, download volume, decompression, compilation time, memory and concurrency may have justified configurable invocation budgets. Exhaustion MUST be reported distinctly from incompatibility. Absent explicit limits do not bypass operating-system, hardware or security restrictions. Distinguish build host dependencies from target runtime dependencies; cross-compilation success does not prove target execution. Record native library, ABI, operating system, accelerator and provider assumptions when relevant.

## 10. Reproducibility, offline operation and privacy

Record the effective toolchain, manifest and lockfile identities, resolved sources, enabled features, target configuration and relevant build inputs. Use approved immutable source references or integrity-checked artifacts where the ecosystem permits. Define how dependencies are acquired, cached, verified and made available offline. Offline availability MUST be demonstrated under stated cache and network conditions before being claimed. Missing artifacts produce explicit errors; no silent network fallback, registry substitution or credential disclosure. Vendoring requires licensing and provenance review and is not mandatory for every component. Build logs and dependency telemetry MUST follow applicable privacy and authorization rules. Reproducible resolution and byte-identical output are distinct claims requiring separate evidence.

## 11. Compatibility, replacement and retirement

Assess source, binary, behavioral, semantic, data, extension and platform effects independently. A compatible version number is not sufficient evidence. Preserve canonical type and interface ownership; avoid leaking replaceable implementation details into public contracts unless explicitly approved. Evaluate duplicate versions for actual necessity rather than forcing graph unification that breaks consumers. Record replacement alternatives and migration constraints. Removal requires evidence of affected consumers, feature combinations and distribution artifacts, plus applicable deprecation and migration authorization. Rollback MUST account for schema or state changes and must not restore a known prohibited security condition. Never fabricate historical compatibility or migration support.

## 12. Lifecycle and decision gates

The proposed procedural states are candidate, assessed, authorized, verified, admitted, under review, restricted and retired. These are review labels, not a new implementation state machine. Admission requires all mandatory evidence and approvals; unresolved material risks block admission unless an authorized exception is permissible. A change in source, resolved graph, license, maintenance, security exposure or supported target triggers reassessment. Review cadence is determined by risk and approved policy, not a universal hardcoded interval. Existing dependencies are not automatically approved by their presence in a manifest, nor automatically prohibited by incomplete historical records. Escalate discovered gaps to the owner and preserve the existing baseline unless change is authorized.

## 13. Verification and integration

Apply the existing testing, security, compatibility, documentation and governance procedures. Use actual manifest discovery and ecosystem resolution evidence; verify declared feature combinations and relevant host/target configurations. Check direct and transitive graph changes, source integrity, license obligations, build-time execution risks, offline behavior and public API regressions. Record negative cases for missing sources, tampered artifacts, incompatible versions, unsupported targets, budget exhaustion, cancellation and unauthorized changes. Tests MUST distinguish blocked, failed, skipped and passed outcomes. No dependency admission may rely solely on a successful build or a generated report whose inputs were not verified.

## 14. Acceptance criteria

| ID | Required observable evidence |
|---|---|
| DEP-01 | Applicable authority and repository revision recorded |
| DEP-02 | Consuming component and requirement identified |
| DEP-03 | Actual manifest and workspace membership verified |
| DEP-04 | Existing internal alternatives assessed |
| DEP-05 | External alternatives and selection rationale recorded |
| DEP-06 | Dependency identity and source distinguished |
| DEP-07 | Declared constraints distinguished from resolved versions |
| DEP-08 | Direct and transitive graph delta reviewed |
| DEP-09 | Build, development and runtime roles identified |
| DEP-10 | Source integrity and provenance evidence recorded |
| DEP-11 | License obligations assessed for intended distribution |
| DEP-12 | Maintenance and security evidence dated |
| DEP-13 | Unsafe, native and build-script exposure assessed |
| DEP-14 | Applicable Safe Rust restrictions preserved |
| DEP-15 | Host and target requirements distinguished |
| DEP-16 | Feature effects and supported combinations recorded |
| DEP-17 | Resource policies configurable and justified |
| DEP-18 | Offline acquisition and failure behavior specified |
| DEP-19 | Reproducibility claims scoped to verified inputs |
| DEP-20 | Public compatibility effects assessed |
| DEP-21 | Replacement and retirement implications recorded |
| DEP-22 | Rollback and recovery conditions defined |
| DEP-23 | Authorization precedes manifest or lockfile mutation |
| DEP-24 | Verification commands, outcomes and gaps recorded |
| DEP-25 | Secrets excluded from public evidence |
| DEP-26 | No unsupported platform or security guarantees asserted |
| DEP-27 | Material unresolved risks escalated to the owner |
| DEP-28 | Documentation-only tasks preserve implementation files |

## 15. Verification scenarios and outstanding decisions

Required scenarios include duplicate package names from distinct sources; direct upgrade with unexpected transitive changes; optional feature activating a native dependency; cross-target build failure; missing offline cache; tampered cached artifact; revoked source authorization; newly disclosed advisory; license conflict in a distributed artifact; build script requesting secrets; dependency exposing unsafe operations; unsupported toolchain; incompatible public type change; resolution budget exhaustion; cancelled resolution; unauthorized lockfile edit; rollback incompatible with migrated state; and a documentation-only task attempting a manifest mutation. For each, the applicable owner MUST define fixture, expected outcome, evidence and cleanup before implementation acceptance. These scenarios are requirements, not executed tests.

This continuation inspected only root AGENTS.md, CONTRIBUTION/ARCHITECTURE.md and Cargo.toml. No Cargo resolution, compilation, advisory scan, license audit, full manifest inventory, lockfile inspection or unsafe-code audit was performed. The procedural lifecycle labels and evidence fields are proposed governance choices requiring approval; they introduce no runtime schema. Component-specific dependency approval, risk exceptions, supported feature matrices, review cadence and actual distribution obligations remain with their authorized owners. No repository changes are authorized by this draft.
