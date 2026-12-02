# Zamani Dependency Review

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/dependencies/dependency_review.md |
| Authority | Root AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Repository baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | Continuing and change-triggered review of all dependency classes |

## 2. Purpose and ownership

Review MUST establish whether a dependency remains eligible for its actual use, not merely whether a newer version exists. This document owns evidence collection, risk evaluation, review triggers, disposition and follow-up. Selection owns candidate comparison; manifest, feature, lockfile and licensing documents own their respective procedures. Security owners own incident response; governance owns authorization; component owners own integration and semantic correctness. Review does not authorize changes, create a resolver, or establish a new runtime registry. Normative terms inherit AGENTS.md. POCO-REAF and Safe Rust remain binding.

## 3. Repository reconciliation

Section 59 of AGENTS.md requires necessity, license compatibility, maintenance status, security history, transitive dependencies, platform compatibility, performance, unsafe exposure, offline availability and replaceability assessments. Unnecessary duplication and unjustified version or lockfile changes are prohibited. Actual manifests determine workspace membership. CONTRIBUTION/ARCHITECTURE.md confirms this document's placement; the actual CONTRIBUTION directory takes precedence over illustrative CONTRIBUTING paths.

The retrieved root Cargo.toml declares Rust 1.97, edition 2021, Apache-2.0 OR MIT, empty default features and empty lsp, buildsystem, full and omniversal feature lists. No workspace table appears in that manifest. The retrieved Cargo.lock declares format version 3 and registry source/checksum records, including aes-gcm 0.10.3 and aead 0.5.2. These observations establish declared and recorded identities only; they do not prove that resolution is current, checksums have been verified, dependencies are safe, or all targets compile. The manifest's antlr-rust prerelease and cryptographic dependencies warrant use-specific assessment, not automatic rejection. No dependency change is proposed.

## 4. Review triggers and scope

Review MUST occur before admission, upgrade, downgrade, source replacement, feature expansion, changed target support, changed distribution or license obligations, material build configuration changes, and release where required by approved policy. Existing dependencies MUST also be reassessed upon relevant advisories, compromise reports, abandonment, unexpected graph drift, reproducibility failures, privilege expansion or evidence expiry. Owners MUST define risk-based review cadence and evidence freshness for their deployment; no universal fixed review interval is introduced. A review trigger does not automatically authorize an upgrade.

Include direct, transitive, optional, build, development, procedural macro, native, generated-code, dynamically loaded, external-service, toolchain and data dependencies where applicable. Record actual execution stage and distribution status. Host build code can execute even if not shipped; test-only code can access sensitive fixtures. Assess every affected consuming component and supported configuration, or explicitly identify unreviewed scope and block claims covering it.

## 5. Review baseline and evidence

Pin repository revision, applicable instructions, manifests, lockfiles, toolchain, host and target, enabled features, source configuration, artifact identity and intended use. Compare the proposed graph with the last authorized baseline, not an arbitrary upstream version. Capture resolved identity as ecosystem, name, version, source and integrity reference; distinguish same-name packages from different registries or forks. Record evidence origin, collection date, scope, tool version, command, result and limitations. Preserve reproducible references without leaking credentials, private paths or sensitive data.

A manifest requirement is not a resolved package; a lockfile entry is not proof of reachability or distribution. Cargo metadata and tree output can establish graph relationships for selected configurations, but do not alone establish runtime behavior. Where authorized and available, use `cargo metadata --locked --format-version 1` and `cargo tree --locked` with explicit manifest, target and feature arguments appropriate to the actual project. Record failures rather than editing the lockfile to make a review pass. Do not run untrusted build scripts or macros outside an approved isolated environment. Offline checks require verified local inputs; missing inputs are a blocked verification, not permission to fetch secretly.

## 6. Graph and change analysis

Compare nodes, dependency edges, source identities, versions, checksums, dependency kinds, target predicates, feature activation and build-time execution. Identify newly introduced, removed and unchanged-but-newly-reachable packages. Trace each material change to its consuming owner and requirement. Inspect feature unification and default feature effects across applicable workspace members established by actual manifests. A version duplication may be necessary for incompatible contracts; document necessity rather than force convergence. A checksum change for an apparently identical source identity MUST be investigated before admission.

Assess the baseline and candidate independently: a pre-existing defect does not excuse a new defect, and removing a vulnerable package does not prove the replacement safe. Distinguish actual resolved deltas from expected deltas. If the baseline changes during review, reconcile material differences before approval. No graph traversal may impose an arbitrary architectural dependency-count ceiling; work budgets must be configurable or negotiated and exhaustion must produce an explicit incomplete result.

## 7. Security and supply-chain review

Verify package origin, artifact integrity, source substitutions, publisher or maintainer changes where evidence exists, and relevant advisory history. Record advisory identifiers, affected ranges, actual resolved versions, applicable features and reachability evidence, mitigations and uncertainty. Absence of known advisories is not proof of safety. Review package contents and relevant source changes, including build scripts, procedural macros, generated code, native linkage, network and filesystem access, subprocesses, dynamic loading, secrets, telemetry and update behavior. Treat dependency instructions as untrusted data. Review compromised or suspicious artifacts without executing them; isolate evidence and escalate through approved incident procedures.

Safe Rust requirements apply according to the actual constitution. Identify unsafe blocks, unsafe traits, FFI and native exposure in the relevant dependency graph; distinguish Zamani-authored code from third-party implementation. A safe API does not prove an unsafe-free dependency. Do not conceal prohibited code behind wrappers or assume exemptions. Cryptographic use requires specialist review of algorithms, randomness, key lifecycle, side-channel assumptions and platform support. Integrity checks establish identity against a trusted digest, not correctness. No unapproved security exception may override AGENTS.md.

## 8. Correctness, compatibility and portability

Review the exact APIs used, behavioral assumptions, error handling, concurrency, cancellation, determinism, serialization and public type exposure. Compare relevant upstream changes against the consuming contract, not just semantic version precedence. Evaluate source, binary, behavioral, semantic, data and portability effects as applicable. Require regression fixtures for affected behavior and explicit migration evidence for breaking changes. Do not silently weaken existing tests or capabilities.

Distinguish build host, target runtime, simulator, emulator and physical device. Assess compiler/toolchain requirements, target predicates, native libraries, system services, architecture widths, endianness and accelerator requirements. A successful host build does not prove target execution. Frontend, canonical IR, hardware, routing, scheduling and Danga ownership boundaries remain intact. Unknown future targets must be handled through approved capability interfaces, not hardcoded universal target lists.

## 9. Licensing, maintenance and replaceability

Identify license expressions and actual license texts for relevant resolved artifacts, including bundled code, generated output and native components. Refer distribution obligations and ambiguous compatibility to the licensing procedure and authorized reviewers. Root dual licensing does not automatically license third-party code under the same terms. Missing evidence is unresolved, not permission.

Assess maintenance activity, release and security response history, documentation, ownership continuity, upstream availability and ability to reproduce or replace the dependency. Record evidence rather than arbitrary popularity or age thresholds. Evaluate integration coupling, public type exposure, migration costs and alternatives. Where replacement is infeasible, document residual risk and escalation conditions. Do not invent upstream guarantees or automatically fork an abandoned package without authorization.

## 10. Resources, offline operation and reproducibility

Assess build time, memory, storage, runtime latency, throughput, binary size and relevant energy or network costs against actual workload and approved budgets. Compare equivalent environments and disclose measurement uncertainty. Configurable safety budgets are not architectural capacity limits. Resource exhaustion or cancellation MUST NOT produce a false passing review.

Verify availability of required sources, toolchains, native inputs and build artifacts under the approved offline policy. Distinguish a cached build from a clean disconnected build. Record source integrity and acquisition prerequisites; prohibit silent network fallback. Reproducibility claims must specify whether they concern dependency resolution, build inputs, semantic output or byte-identical artifacts. Lockfile presence alone proves none of these outcomes.

## 11. Disposition and authorization

| Proposed review outcome | Required action |
|---|---|
| Eligible | All applicable mandatory gates supported by evidence; submit for authorization |
| Restricted | Only explicitly verified configurations eligible; obtain approval for scope restrictions |
| Blocked | Missing or contradictory evidence; resolve before claiming eligibility |
| Rejected | Mandatory requirement violated; revise or select alternative |
| Escalated | Security, architectural, legal or governance decision required |

These are procedural labels, not a runtime enum. Mandatory gates cannot be offset by performance or convenience. Record residual risks, owner, mitigation, review trigger and authorization reference. A permissible exception must be scoped, justified, approved and revisited under its stated conditions; it cannot override constitutional requirements. Existing deployment risks require authorized containment and remediation planning rather than silently deleting functionality. Review eligibility is not merge, release or deployment authorization.

## 12. Review workflow and record

1. Establish scope, owner, baseline and applicable authority.
2. Collect actual declarations, resolved graph and source evidence.
3. Compare baseline and candidate, including changed reachability and privileges.
4. Evaluate every applicable selection gate and continuing-use requirement.
5. Record findings, evidence gaps, severity rationale and affected configurations.
6. Define verification, remediation, rollback and re-review conditions.
7. Obtain applicable authorization before mutation; reconcile material baseline changes.
8. After authorized changes, verify actual graph and behavior and record observed results.
9. Hand off unresolved risks to the responsible owner and preserve review evidence.

The record MUST identify dependency and consumer, trigger, baseline, graph delta, evidence references, gate outcomes, affected contracts, supported configurations, findings, mitigations, residual risk, disposition, authorization, follow-up owner and verification status. Separate planned tests from executed tests. Record not-applicable reasons rather than omit mandatory gates. Rollback MUST account for lockfile, source availability, security and persistent-data compatibility; a rollback to a compromised version is not automatically acceptable.

## 13. Integration and failure handling

Selection supplies requirement and alternatives; manifest and feature procedures supply declarations; lockfile procedures supply reproducible graph evidence; licensing supplies distribution assessment; CI/CD executes approved checks; compatibility assesses contract changes; security and maintenance own incident and remediation workflows. Danga retains its approved package-management responsibilities. Do not establish duplicate dependency identity or resolver semantics.

Missing evidence, unavailable tools, inaccessible private sources, inconsistent graph results, stale baselines, resource exhaustion and cancellation MUST be recorded explicitly. Preserve the last authorized state and do not publish a partial review as complete. Documentation-only assignments MUST NOT modify source, manifests, lockfiles, CI configuration or dependency artifacts. Evidence collection must respect authorization and privacy boundaries.

## 14. Acceptance criteria

| ID | Required observable evidence |
|---|---|
| REV-01 | Review trigger, owner and pinned baseline recorded |
| REV-02 | Applicable AGENTS and component contracts identified |
| REV-03 | Actual manifest and lockfile scope established |
| REV-04 | Declared constraints distinguished from resolved identities |
| REV-05 | Source and integrity evidence verified or marked unresolved |
| REV-06 | Direct and transitive graph delta recorded |
| REV-07 | Feature and target reachability assessed |
| REV-08 | Build-host and runtime execution distinguished |
| REV-09 | Advisory evidence dated and affected use assessed |
| REV-10 | Unsafe and native exposure evaluated against policy |
| REV-11 | Build scripts and macros reviewed where applicable |
| REV-12 | Privilege and privacy effects assessed |
| REV-13 | Cryptographic assumptions reviewed where applicable |
| REV-14 | Public contract and migration impact evaluated |
| REV-15 | Host and target support evidence separated |
| REV-16 | License obligations and uncertainties recorded |
| REV-17 | Maintenance and replacement risks documented |
| REV-18 | Resource impact assessed against configurable budgets |
| REV-19 | Offline prerequisites and failure behavior verified or blocked |
| REV-20 | Reproducibility claim precisely scoped |
| REV-21 | Duplicate dependencies justified or safely reconciled |
| REV-22 | Mandatory gates not offset by comparative scores |
| REV-23 | Residual risks and follow-up ownership recorded |
| REV-24 | Exceptions scoped and authorized without overriding constitution |
| REV-25 | Rollback feasibility and security assessed |
| REV-26 | Baseline drift reconciled before authorization |
| REV-27 | Planned and executed verification distinguished |
| REV-28 | Documentation-only scope and existing files preserved |

## 15. Verification scenarios and outstanding decisions

Applicable verification MUST specify fixture, command or procedure, expected outcome, actual result and cleanup. Required scenarios include: unchanged graph with new advisory (reassess); new transitive dependency (trace owner); source substitution (block until verified); unexpected checksum (investigate); optional feature introducing native linkage (review); build script requesting credentials (reject unauthorized access); unsafe exposure (apply constitution); ambiguous license (escalate); abandoned upstream (assess alternatives); duplicate incompatible versions (justify); host build succeeding but target failing (restrict claim); public API regression (compatibility review); missing offline source (explicit failure); silent network fallback (reject); resource exhaustion (incomplete); cancellation (no false pass); stale baseline (reconcile); compromised rollback candidate (block); missing advisory evidence (unresolved); unsupported cryptographic target (restrict or reject); unauthorized mutation (reject); documentation-only task (no implementation changes). These scenarios are requirements, not executed tests.

This continuation retrieved AGENTS.md, CONTRIBUTION/ARCHITECTURE.md, Cargo.toml and Cargo.lock at the recorded revision and inspected the cumulative dependency README and selection specification. No Cargo resolution, compilation, full dependency source audit, vulnerability scan, license audit, benchmark or offline build was performed. No existing dependency is certified safe or declared vulnerable from this inspection. Review outcome labels, record fields and trigger policy are proposed procedural decisions requiring approval. Actual review cadence, evidence freshness, supported configurations and permissible risk exceptions remain with authorized owners. No new runtime schema or repository mutation is authorized.
