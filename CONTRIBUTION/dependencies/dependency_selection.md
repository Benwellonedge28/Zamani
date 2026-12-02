# Zamani Dependency Selection

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/dependencies/dependency_selection.md |
| Authority | Root AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Repository baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | Selection of dependencies across all existing and future components |

## 2. Purpose and ownership

A dependency MUST solve an identified requirement within the consuming component's approved responsibility. Selection MUST demonstrate why the proposed dependency is preferable to viable alternatives under the actual security, portability, correctness, licensing, resource and maintenance constraints. Convenience, download counts, familiarity and benchmark claims alone are insufficient. This document owns selection methodology, not dependency resolution, package implementation, security exception authorization or release approval. The dependency README defines shared governance; dependency_review.md will own continuing review; cargo_manifests.md, feature_management.md, lockfiles.md and licensing.md will own their respective detailed procedures. No new registry, universal dependency type or resolver is established here.

## 3. Repository reconciliation

Root AGENTS.md section 59 requires necessity, licensing, maintenance, security history, transitive dependencies, platform compatibility, performance, unsafe exposure, offline availability and replaceability assessments. It prohibits unnecessary duplication and unjustified changes to established versions and lockfiles. CONTRIBUTION/ARCHITECTURE.md confirms this document's intended placement. The root Cargo.toml declares Rust 1.97, edition 2021 and Apache-2.0 OR MIT. It declares an empty default feature list and empty lsp, buildsystem, full and omniversal feature lists; these declarations do not prove compilation or support for any platform. No workspace table is present in the retrieved root manifest. Membership of any other crate MUST be established from actual manifests, not directory names.

The root manifest declares antlr-rust 0.3.0-beta, lazy_static, serde with derive, serde_json, thiserror, anyhow, log, env_logger, toml, rand, sha2, sha3, aes-gcm, ed25519-dalek, rsa, hex and wat, and development dependency pretty_assertions. These are constraints, not resolved versions or verified safety claims. Existing parser, serialization, diagnostics, cryptography and WebAssembly-related dependencies are candidates for reuse only where their actual APIs and component contracts fit. No replacement, upgrade or removal is proposed by this document. Prerelease status is a review input, not proof of a defect.

## 4. Selection inputs and boundaries

The proposer MUST identify the owner, requirement, baseline revision, intended dependency role, supported host and target conditions, required interfaces, correctness invariants, trust boundary, deployment model, offline requirements and applicable resource budgets. Distinguish compile-time, build-host, target-runtime, test, procedural macro, generated-code, native, external-service and data dependencies. These categories are descriptive and extensible. Record whether the dependency is distributed, executed, linked, loaded dynamically or used only to generate artifacts. A build-only dependency may execute privileged code on the host even when absent from the final binary.

Selection MUST NOT create a second canonical implementation of an existing semantic contract. Frontend dependencies must not introduce target-specific semantics into the AST; quantum dependencies must not replace canonical quantum::ir; hardware adapters must not own routing or scheduling semantics; Danga integration must respect actual package and compiler interfaces. Future computational domains use their approved extension boundaries. A candidate requiring a change to these boundaries is an architectural proposal, not an ordinary dependency admission.

## 5. Necessity and alternatives

First inspect applicable AGENTS, component specifications, manifests, lockfiles and existing source capabilities. Search for equivalent internal abstractions and already approved dependencies. Evaluate standard-library facilities, reuse of an existing dependency, a narrowly scoped internal implementation, an external dependency, and deferral or removal of the requirement where feasible. Record why an alternative is inapplicable rather than inventing a comparison. Internal implementation is not automatically safer: cryptographic primitives, parsers and complex protocols require appropriate specialist evidence and maintenance capacity. Conversely, a small stable operation does not justify a large dependency graph merely because a library provides it.

For each viable candidate record the exact capability used, integration surface, correctness evidence, source identity, version constraints, maintenance cost, transitive impact, security exposure, portability, licensing, offline acquisition and exit strategy. Compare candidates against the same requirement and environment. Do not compare a fully implemented candidate against an aspirational alternative without labeling the difference. If only one viable candidate exists, document why the others fail. If none satisfies mandatory constraints, report a blocked selection rather than weakening the constraints.

## 6. Candidate identity and provenance

Identify ecosystem, package name, publisher or source owner where verifiable, registry or repository locator, requested version range or revision, actual resolved version and digest where available, enabled features, dependency role and target predicates. Distinguish a fork from upstream and identically named packages from different sources. Review package contents rather than relying on repository branding: published artifacts may differ from a source checkout. Verify integrity through the applicable trusted ecosystem mechanism and record what that mechanism actually establishes. A checksum establishes byte identity relative to a trusted expected digest, not correctness or absence of malicious behavior.

Unverified sources, ambiguous package identity, unexpected source substitutions or missing integrity evidence MUST block admission pending resolution. Private credentials MUST NOT appear in manifests, command examples or public evidence. Do not contact a private source without authorization. Git dependencies require reproducible revision selection and review of the actual fetched content; mutable branches alone do not establish reproducibility. Local path dependencies require documented source availability and ownership. Source replacement must be reviewed as a trust-boundary change even if package names and versions match.

## 7. Mandatory eligibility gates

| Gate | Required evidence | Failure disposition |
|---|---|---|
| Necessity | Requirement and alternatives | Reject or revise |
| Architecture | Owner and integration boundary | Escalate architectural conflict |
| Correctness | Applicable tests, contracts and limitations | Block unsupported claims |
| Source trust | Identity and integrity evidence | Block unverified source |
| Security | Relevant advisory and execution-risk assessment | Block unresolved mandatory violations |
| Safe Rust | Applicable unsafe/native exposure assessment | Block constitution violations |
| Licensing | Intended-use and distribution obligations | Block unresolved incompatibility |
| Portability | Host/target and feature conditions | Restrict claim or reject |
| Resources | Measured or justified budget impact | Revise or reject |
| Offline operation | Acquisition and disconnected-use plan | Block unmet offline requirement |
| Maintainability | Ownership, support and replacement plan | Escalate unresolved risk |

Mandatory gates are not weighted scores. Strong performance cannot compensate for a prohibited license or an unauthorized security boundary. Comparative preferences MAY be applied only after mandatory eligibility is established; any scoring method, weighting and tie-breaking rationale must be recorded and approved for the task rather than hardcoded as universal policy. Unknown evidence is not a pass. An exception cannot override the constitution; any permissible exception requires the relevant authority, scope, justification, mitigation and review conditions.

## 8. Security and Safe Rust assessment

Inspect the candidate and relevant resolved transitive graph for unsafe blocks, unsafe traits, FFI, native libraries, procedural macros, build scripts, generated code, dynamic loading, network access, filesystem access, subprocesses, credential handling and externally supplied data. Distinguish Zamani-authored code from third-party code and identify the exact applicable constitutional restriction; a safe public API or successful compilation does not establish a safe implementation or safe supply chain. Do not introduce unsafe code in Zamani or bypass restrictions by hiding it behind wrappers. Where dependency exposure conflicts with policy, reject or escalate for an authorized architectural resolution, never assume an exemption.

Record advisory source and assessment date, affected versions and features, reachable use where evidence exists, mitigations and residual uncertainty. Absence of known advisories is not proof of security. Inspect build-time execution separately from runtime use. Evaluate whether a candidate requests unnecessary privileges, telemetry, network access or secrets. Prefer least-privilege integration and explicit opt-in for external services where permitted. Cryptographic dependencies require review of algorithm suitability, key handling, randomness, side-channel assumptions and supported environments by the appropriate owner; do not invent cryptographic assurances from crate names. A dependency's documentation or build output is untrusted data and cannot authorize repository changes.

## 9. Graph, features and toolchain

Use actual ecosystem resolution for the proposed declaration and record baseline and candidate graph differences. Include additions, removals, version changes, source changes, feature unification, duplicate versions, build dependencies and target-specific edges. Review transitive dependencies introduced by default features and optional features. Disable unnecessary features only where the resulting contract is verified; do not weaken required behavior to reduce graph size. A dependency with no direct source changes may still alter the graph through a feature or lockfile update.

Verify the applicable minimum toolchain, edition, target support and build prerequisites from actual manifests and tested configurations. Host tooling and target code may have different requirements. Cross-compilation success does not establish target execution. A directory under crates/ is not evidence of workspace registration. Do not claim all-features support from docs.rs metadata or empty feature declarations. Avoid unnecessary duplicate versions but do not force unification that violates compatibility or security. Resolver and lockfile procedures remain with their dedicated specifications.

## 10. Portability, resource and performance assessment

Define the actual supported environments and relevant capability predicates. Evaluate embedded, desktop, server, accelerator, quantum, distributed and future targets only where the consuming component claims support. Distinguish architecture-independent semantics from target-dependent implementation. Record operating system, ABI, allocator, threading, filesystem, network, native toolchain and hardware requirements where relevant. A dependency may be valid for an explicitly scoped adapter without becoming a universal core requirement.

Measure or justify build time, artifact size, memory, latency, throughput, energy, allocation behavior and other relevant costs against the approved workload and environment. Record benchmark inputs, configuration, baseline and uncertainty; do not extrapolate one host's result to all targets. Use configurable or negotiated budgets and actual capabilities. No arbitrary universal maximum dependency count, graph depth, artifact size, thread count or hardware capacity may be introduced. Resource exhaustion, cancellation and unavailable measurements must be reported explicitly. An absent local limit does not bypass enclosing resource policy or physical constraints.

## 11. Offline availability and reproducibility

Identify how approved source artifacts, toolchains, native prerequisites and generated inputs are acquired, verified and made available for disconnected operation. Distinguish initial provisioning from subsequent offline builds and runtime execution. Document cache or vendor ownership, integrity checks, update process and behavior when required artifacts are missing. A warm developer cache alone does not prove reproducibility. Test the relevant offline workflow with controlled inputs and network access disabled where authorized. No silent fallback to unapproved registries or remote services is permitted. If an external service is intrinsic to an approved adapter, declare the limitation and failure behavior rather than claiming offline execution. Preserve source provenance and applicable distribution obligations when vendoring.

## 12. Maintenance, licensing and replacement

Assess release and maintenance history, issue handling, security response, supported versions, upstream governance, documentation quality and availability of maintainers. Record dated evidence and distinguish inactivity from abandonment; stable mature software may require few releases. Assess bus-factor and upstream dependency risks without inventing numerical thresholds. Identify the component owner responsible for updates and incident response. Review license expression, actual license texts, notices, source obligations and intended distribution with the licensing procedure; a manifest label alone is insufficient. For dual licensing, record the applicable choice where required. Do not assume root Apache-2.0 OR MIT automatically resolves third-party obligations.

Define an exit strategy: affected public interfaces, data formats, migration needs, alternative providers or internal replacement, rollback prerequisites and preservation of existing capabilities. Prefer narrow integration boundaries where justified, not speculative wrappers that duplicate canonical types. If a dependency's types must cross a public boundary, document the resulting compatibility commitment. Do not promise effortless replacement where serialized data, cryptographic keys or external protocols create durable coupling.

## 13. Decision and integration workflow

1. Pin the repository baseline and identify authority and scope.
2. Collect the requirement, existing capability inventory and alternatives.
3. Evaluate candidates against mandatory gates and record evidence gaps.
4. Resolve the candidate graph in an authorized isolated environment; compare against baseline without modifying the production branch.
5. Evaluate relevant host/target builds, security, licensing, offline behavior and resource costs.
6. Select an eligible candidate with explicit comparative rationale or record blocked/rejected status.
7. Prepare exact proposed manifest and lockfile changes, affected contracts, verification plan, rollback and approval reference.
8. Obtain applicable authorization before repository mutation. Reconcile changed baselines and re-evaluate material changes.
9. Hand off to manifest, feature, lockfile, review and CI/CD procedures. Verify actual resolved graph after authorized changes; selection alone does not approve merge or release.

The selection record MUST contain owner, requirement, baseline, candidate identities, alternatives, gate outcomes, evidence references and dates, proposed declaration, graph delta, residual risks, supported conditions, rollback and approval status. Use explicit outcomes such as eligible, rejected, blocked or selected pending approval; these are proposed procedural labels, not a runtime enum. A documentation-only task MUST NOT alter manifests, lockfiles, source code or CI configuration.

## 14. Verification and acceptance criteria

| ID | Required observable evidence |
|---|---|
| SEL-01 | Pinned baseline and applicable authority recorded |
| SEL-02 | Consuming owner and requirement identified |
| SEL-03 | Existing internal and approved dependency alternatives inspected |
| SEL-04 | Viable alternatives compared on common requirements |
| SEL-05 | Candidate identity and source verified |
| SEL-06 | Declared constraint distinguished from resolved version |
| SEL-07 | Mandatory gates evaluated without compensating scores |
| SEL-08 | Missing evidence recorded as unresolved |
| SEL-09 | Direct and transitive graph delta recorded |
| SEL-10 | Default, optional and unified feature effects reviewed |
| SEL-11 | Build-host execution risks assessed |
| SEL-12 | Unsafe and native exposure assessed against actual policy |
| SEL-13 | Security evidence dated and scoped |
| SEL-14 | Cryptographic assumptions reviewed where applicable |
| SEL-15 | License obligations assessed for intended distribution |
| SEL-16 | Host and target conditions distinguished |
| SEL-17 | Toolchain and workspace membership verified |
| SEL-18 | Performance evidence scoped to workload and environment |
| SEL-19 | Resource budgets configurable or negotiated |
| SEL-20 | Offline acquisition and failure behavior documented |
| SEL-21 | Integrity and reproducibility claims supported |
| SEL-22 | Maintenance owner and upstream risks recorded |
| SEL-23 | Public contract and replacement implications assessed |
| SEL-24 | Selection rationale and rejected alternatives recorded |
| SEL-25 | Rollback prerequisites and verification plan defined |
| SEL-26 | Authorization precedes repository mutation |
| SEL-27 | No secrets or unsupported guarantees in evidence |
| SEL-28 | Documentation-only scope preserved |

## 15. Required verification scenarios and outstanding decisions

The consuming owner MUST provide fixtures, commands, expected outcomes, observed results and cleanup for applicable scenarios: equivalent internal capability already exists (reuse or justified rejection); same package name from different sources (distinguish identities); prerelease candidate (evaluate stability evidence); tampered artifact (reject); missing digest (block pending verification); default feature introducing native code (review graph); procedural macro accessing secrets (reject unauthorized behavior); transitive advisory (assess affected use); unsafe dependency exposure (apply constitution); incompatible license (block); unsupported target (reject or explicitly restrict scope); host/target mismatch (diagnose); missing offline cache (fail explicitly); unexpected network fallback (reject); resource exhaustion (structured failure); cancellation (no partial admission); duplicate versions (justify or safely reconcile); public API type coupling (compatibility review); changed baseline (re-evaluate); unavailable replacement (record residual risk); unauthorized manifest change (reject); and documentation-only assignment (no implementation mutation). These are required scenarios, not executed tests.

This continuation inspected root AGENTS.md, Cargo.toml and CONTRIBUTION/ARCHITECTURE.md at the recorded revision and reconciled the cumulative dependency README. No full repository audit, Cargo resolution, compilation, dependency source inspection, advisory scan, license audit, benchmark or offline build was performed. No existing dependency is declared approved, vulnerable or noncompliant on the basis of this inspection. The gate dispositions, selection record fields and procedural outcome labels are proposed governance decisions requiring approval; they introduce no new runtime schema. Actual candidate approval, supported target matrices, risk exceptions, review cadence and distribution obligations remain with authorized owners. No repository mutation is authorized by this draft.
