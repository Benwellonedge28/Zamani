# Zamani Release Pipeline Standards

## 1. Document identity

| Property | Contract |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/ci_cd/release_pipeline.md |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Authority | AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Scope | Source, binary, package, container and future artifact releases |

## 2. Purpose and ownership

This document owns release orchestration, candidate identity, promotion, publication evidence and recovery. It consumes compilation.md, testing.md, security_checks.md, feature_matrix.md and docker.md rather than replacing their verification rules. Compatibility and dependency licensing contracts own semantic compatibility and distribution obligations. Governance owns authorization. Component owners define artifact semantics and supported capabilities. MUST and SHOULD inherit constitutional meanings. Release preparation does not authorize publication, signing, tag creation, credential use or repository changes. POCO-REAF is an architectural objective, not evidence of universal executable compatibility.

## 3. Repository reconciliation

Inspected AGENTS.md, .github/workflows/release.yml, Cargo.toml, rust-toolchain.toml, CHANGELOG.md and LICENSE at the baseline. Prior same-revision CI, security and Docker inspections inform integration. The release workflow triggers on version-like tags and manual dispatch; validates Cargo version; builds five targets; uploads artifacts; creates a non-draft GitHub release; attempts crates.io publication. Root package version is 0.1.0, edition 2021, Rust 1.97; the workflow selects moving stable. Default features are empty; lsp and buildsystem gate separate binaries. Current release targets are x86_64-unknown-linux-gnu, aarch64-unknown-linux-gnu, x86_64-apple-darwin, aarch64-apple-darwin and x86_64-pc-windows-msvc. This inventory is not a permanent supported-target ceiling.

| Observation | Required reconciliation |
|---|---|
| Manual dispatch uses github.ref_name before input tag; checkout has no explicit candidate ref | Resolve approved tag and commit once; verify every checkout against that identity. |
| Version extraction uses grep and shell interpolation | Parse manifest and version with approved structured tooling; validate untrusted event inputs before use. |
| Build lacks --locked; stable moves | Bind dependency resolution and actual toolchain identity. |
| Non-Windows packaging falls back to rlib or true; strip failure tolerated | Require exact expected artifact type and validate final bytes; classify optional stripping explicitly. |
| Artifact upload uses dist/ without explicit missing-file error policy | Require complete inventory, nonempty expected files and digest validation. |
| Release depends on validate/build-release, not explicit CI/security results | Bind all applicable required verification to candidate revision and configuration. |
| Publish needs release only but references needs.validate.outputs.version | Correct dependency/output contract under separate authorization; explicitly verify prerelease policy. |
| cargo publish failure tolerated | Record actual destination outcome; never report complete publication from workflow success alone. |
| Broad workflow write permissions; no explicit signing/checksum/provenance stage | Separate privileges and require approved authenticity/integrity evidence. |
| Cargo licence Apache-2.0 OR MIT; root LICENSE MIT | Resolve distribution rights under licensing contract before affected publication; no automatic relicensing. |
| Changelog uses truncated commit summaries and historical claims | Review complete change range and validate claims; summaries are not readiness evidence. |

These are static observations, not demonstrated exploitability, actual release failures or registry state. Existing workflow changes require separate approval.

## 4. Release intent and authorization

Create a release intent before candidate construction. Record owner, authorized actor, source repository, exact commit, intended tag/version, channel, component inventory, destination, visibility, target/feature support, required evidence, approval scope and recovery authority. Validate approval through the actual authorization mechanism, not textual assertions. Distinguish local preparation, private staging, public publication, signing and revocation. Each external action must be within approved scope; tag events alone do not establish all necessary authorization. Use least-privilege job credentials, protected environments where available and isolated trusted release runners. Untrusted pull-request code must never receive publication credentials. Recheck authorization before promotion and on retries; expiry or revocation blocks further external actions. No autonomous expansion of destination or visibility.

## 5. Candidate identity and versioning

Resolve tag to exact commit and verify tag provenance under approved policy. Manual dispatch must resolve the requested tag explicitly and reject inconsistent refs, absent tags and version mismatch. Validate semantic version syntax and channel policy; parse Cargo metadata rather than relying on line ordering. Component versions, protocol versions, IR/schema versions and package versions are distinct; do not force them into one version namespace. Bind candidate to source tree, lockfile, manifest, generated inputs, toolchain, matrix revision and approved release intent. Record dirty-tree state; reject undeclared modifications. Do not move an existing published tag or overwrite versioned bytes to conceal a correction. A changed candidate requires new evidence and approval as applicable. Prerelease eligibility and registry rules must be explicitly checked, not inferred from missing outputs.

## 6. Release plan and artifact inventory

Derive expected outputs from approved manifests, component contracts and feature matrix. Each entry records artifact identity, kind, target, host requirements, effective features, format/version, expected path, installation contract, dependencies, capabilities, exclusions, licence obligations and required checks. Distinguish compiler executables, libraries, LSP, package tools, source archives, OCI manifests and future domain artifacts. A library cannot satisfy an executable obligation. Do not assume all declared features work or every platform has hardware access. Explicitly classify unsupported, blocked and deferred artifacts; omissions require owner review and truthful release notes. Discover future components without fixed counts or closed hardware enumerations. A release may cover a deliberately limited supported subset only when its scope and exclusions are authorized and all requirements for that subset pass.

## 7. Controlled build and staging

Build from verified candidate in isolated environment using reviewed dependencies, exact toolchain identity, target/linker configuration and recorded generation inputs. Use locked resolution where applicable; offline builds require verified local inputs and explicit network isolation. Example local checks, not publication authorization or executed results:

```sh
cargo metadata --locked --format-version 1
cargo build --locked --release --bin zamani --target x86_64-unknown-linux-gnu
cargo package --locked --list
```

Adapt commands to actual manifest, supported tooling and approved matrix. Record exit status, logs and environment identity. Cross-build evidence is not native execution evidence. Stage artifacts privately by immutable candidate identity; prevent cache contamination across revisions, features, targets and trust boundaries. Validate expected path, file type, architecture, nonempty content, dynamic dependencies, permissions and installation behavior. Packaging must fail on missing required files, unexpected substitution or ambiguous output. Optional stripping must be recorded and final post-strip bytes verified. Include required licences, notices, metadata and installation instructions. Do not include credentials, private data or unrelated build outputs. Verify archive extraction safety and manifest completeness before promotion.

## 8. Verification and release gates

Derive obligations from actual workflows and approved component contracts. Required formatting, linting, compilation, tests, security, compatibility, feature matrix and distribution checks must have evidence bound to the exact candidate. For each obligation record passed, failed, skipped, cancelled, not executed, inconclusive or not applicable with justification. Only passed or approved not-applicable obligations satisfy required gates; exceptions require actual authority and cannot override constitutional rules. Advisory failures remain visible. Workflow success, cached results, high coverage or absence of scanner findings alone do not prove readiness. Reuse evidence only when input identity, configuration and trust scope match. Require native or explicitly qualified emulated execution for advertised runtime claims; hardware-specific claims require matching evidence. Verify security database freshness and scope, licence resolution, SBOM completeness and artifact integrity. Required missing or stale evidence blocks promotion. Aggregate gate must evaluate individual obligations, not merely print job summaries.

## 9. Integrity, authenticity and provenance

Generate a deterministic inventory of final staged bytes with approved cryptographic digest algorithm and explicit algorithm identifiers. Bind source commit, version, artifact path/type, target, feature set, size, digest, build identity, SBOM and verification record. Verify digest after every transfer. Sign the approved manifest or artifact using authorized signing identity and trust policy; never embed private keys or expose signing material in logs. Record signature scheme, key/certificate identity, trust roots and verification outcome; distinguish checksum integrity from signer authenticity. Verify signatures independently before promotion. If a required signing service is unavailable, block rather than fabricate signatures. Attest build provenance under approved format and trust policy; a signature does not prove reproducibility or correctness. Compare reproducibility at declared scope and report differences. Preserve verification material for offline users, including trust assumptions and revocation information available at verification time. No fixed algorithm choice may silently prevent future approved cryptographic migration.

## 10. Publication and destination verification

Promote only verified staged bytes, never rebuild silently during promotion. For registries that package independently, validate the actual package archive and bind its digest and contents before authorized submission. Separate GitHub release, package registry and OCI publication outcomes. Use destination-specific credentials only in the publication stage, avoid secrets in command arguments or logs where supported, and restrict privileges to authorized repository/package. Validate exact tag, channel, visibility, artifact set and destination identity before action. Do not publish prereleases to prohibited channels. Verify remote artifact names, sizes, digests and metadata after publication; for OCI use immutable manifest digest. If remote bytes cannot be independently retrieved, mark verification incomplete. Publication success requires destination acknowledgment and required verification, not a tolerated exit status. Record partial publication explicitly; do not pretend cross-registry atomicity. Retry only after reconciling remote state; never overwrite conflicting bytes or publish under a different version without authorization.

## 11. Release notes, compatibility and distribution

Review full authorized change range and component changes; distinguish additions, fixes, breaking changes, migrations, security changes, known defects and unsupported capabilities. State exact supported target/feature combinations and evidence limitations. Document artifact formats, installation and verification instructions, migration prerequisites, downgrade restrictions and known security assumptions. Do not repeat historical test counts or claims without current evidence. Apply compatibility/api_stability.md, backward_compatibility.md, forward_compatibility.md, platform_compatibility.md, format_versioning.md, migration.md and deprecation.md as applicable. Preserve required notices and resolve licence discrepancies through dependencies/licensing.md. No promise of perpetual compatibility without mechanisms and evidence. Provide offline distribution where technically possible; disclose inherently network-dependent operations. Never claim simulated registry behavior is operational publication.

## 12. Failure, recovery and operational resources

Model release progression as intent, candidate, staged, verified, authorized promotion, published, remotely verified, or blocked/partial/revoked/superseded as appropriate. Persist transitions with actor, time, evidence and reason; these are procedural states, not a mandated runtime enum. On failure preserve candidate and logs, classify underlying cause, stop dependent promotion and reconcile destination state. Recovery may resume verified unchanged artifacts after reauthorization; changed inputs invalidate affected evidence. Never delete releases, yank packages, move tags, revoke signatures or change channel pointers without applicable authority. Published packages may be immutable; use authorized corrective releases, advisories, yanking or channel rollback according to destination rules. Verify rollback compatibility, data migration and security assumptions; never restore vulnerable artifacts blindly. Resource budgets, parallelism, retention and retry policy derive from approved operational configuration and available resources, not hardcoded language capacity. Cancellation must leave recoverable state and no misleading success. Protect logs and evidence from secret disclosure; external telemetry requires authorization.

## 13. Evidence and integration contract

Maintain a release record containing intent/approval reference, candidate commit/tag/version, component and target inventory, toolchain and dependency identities, commands and outcomes, gate decisions, exceptions, artifact digests, signatures, SBOM/provenance references, licence assessment, compatibility evidence, release notes, destination receipts and remote verification. Record missing evidence explicitly. Preserve integrity and access control; retention follows approved policy and long-term verification needs, not arbitrary universal duration. Use existing artifact and governance authorities; this document does not mandate a new schema, service or repository directory. Handoff to failure_resolution.md for incident diagnosis and to future git/release checklists for approval orchestration. CI/CD README owns common outcome semantics; docker.md owns container-specific checks. Resolve contradictions before implementation rather than weakening higher authority.

## 14. Acceptance criteria and verification scenarios

### Acceptance criteria

1. AC-01: Release intent identifies owner, scope, destinations and visibility.
2. AC-02: Actual authorization is verified before external actions.
3. AC-03: Tag, version and exact commit agree across all jobs.
4. AC-04: Manual dispatch rejects mismatched or absent tag identity.
5. AC-05: Manifest version is parsed structurally and channel validated.
6. AC-06: Candidate inputs and toolchain identity are recorded.
7. AC-07: Expected artifacts derive from approved component contracts.
8. AC-08: Unsupported and blocked combinations are disclosed.
9. AC-09: Locked dependency resolution is verified where applicable.
10. AC-10: Build and cache trust boundaries are enforced.
11. AC-11: Missing or substituted required artifacts block staging.
12. AC-12: Final packaged bytes and architecture are validated.
13. AC-13: Required verification evidence matches candidate identity.
14. AC-14: Failed, skipped or inconclusive required checks block promotion.
15. AC-15: Advisory failures remain visible.
16. AC-16: Licence and notice obligations are resolved.
17. AC-17: SBOM and provenance scope match distributed artifacts.
18. AC-18: Digest manifest covers all expected final artifacts.
19. AC-19: Required signatures verify against approved trust policy.
20. AC-20: Reproducibility claims state measured scope.
21. AC-21: Publication credentials are isolated and least privilege.
22. AC-22: Prerelease and destination policies are enforced.
23. AC-23: Remote publication receipts and integrity are verified.
24. AC-24: Partial publication cannot be reported as complete.
25. AC-25: Retries reconcile remote state and preserve immutable identity.
26. AC-26: Release notes disclose compatibility, exclusions and limitations.
27. AC-27: Recovery and cancellation preserve evidence and authorization.
28. AC-28: No arbitrary architectural capacity limits or unauthorized changes are introduced.

### Verification scenarios

| ID | Scenario | Expected outcome |
|---|---|---|
| VS-01 | Valid authorized tag and matching manifest | Candidate identity established. |
| VS-02 | Dispatch input differs from checkout ref | Reject before build/publish. |
| VS-03 | Version mismatch or malformed tag | Validation fails. |
| VS-04 | Authorization expired before promotion | Block external action. |
| VS-05 | Missing executable but rlib exists | Required artifact failure. |
| VS-06 | Empty upload directory | Staging fails. |
| VS-07 | Wrong target architecture | Artifact rejected. |
| VS-08 | Lockfile would change | Locked build fails; investigate. |
| VS-09 | Required test skipped | Gate blocks. |
| VS-10 | Scanner failure tolerated by workflow | Evidence remains failed/inconclusive; block if required. |
| VS-11 | Stale evidence from another commit | Reject reuse. |
| VS-12 | Digest changes during transfer | Quarantine and investigate. |
| VS-13 | Signature from unapproved identity | Reject promotion. |
| VS-14 | Signing service unavailable | Block required signing. |
| VS-15 | Licence discrepancy unresolved | Block affected distribution. |
| VS-16 | Prerelease routed to forbidden channel | Reject publication. |
| VS-17 | GitHub succeeds, registry fails | Record partial publication. |
| VS-18 | Retry finds identical remote bytes | Reconcile receipt without duplicate mutation. |
| VS-19 | Retry finds conflicting remote bytes | Stop and escalate. |
| VS-20 | Cancellation during staging | Preserve recoverable record; no promotion. |
| VS-21 | New future target added | Derive new obligations without fixed architecture ceiling. |
| VS-22 | Rollback would restore incompatible or vulnerable artifact | Reject unsafe rollback; require approved corrective plan. |

## 15. Completion, limitations and handoff

This is a proposed documentation contract, not an implemented release pipeline. Static inspection covered the listed repository files at the stated revision; nested release configurations, actual tags, registry permissions, branch/environment protection, signing infrastructure and workflow history were not exhaustively inspected. No builds, package commands, signing, publication, remote verification or rollback were executed. Proposed state classifications, evidence fields, promotion rules and trust policy requirements require approval before implementation; exact signing provider, retention policy and destination-specific authorization remain owner decisions. Existing workflow weaknesses and licensing discrepancy remain unresolved. Completion of this document does not establish production readiness. Next document: CONTRIBUTION/ci_cd/failure_resolution.md. Preserve all previous documents and do not modify source, workflow or registry state under this documentation assignment.
