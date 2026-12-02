# Dependency security

Status: Proposed normative contribution standard

Authority: Root `AGENTS.md` and approved repository specifications.

## 1. Purpose and ownership

Owner: Dependency and manifest owners.

Dependency review governs selection and updates; it does not authorize unrequested manifest changes.

## 2. Applicability and authority

Contributors MUST inspect applicable instructions, actual component interfaces and approved designs before applying this standard. Conflicts MUST be reported; this document does not authorize implementation or policy changes.

## 3. Selection

Document necessity, license, maintenance, provenance, transitive graph, unsafe code, build scripts and enabled features. Prefer minimal privileges and dependency surface; assess platform-specific dependencies.

## 4. Updates

Review lockfile and feature changes, advisories and behavioral compatibility. Record source identity and integrity evidence. Do not assume absence of known advisories establishes safety.

## 5. Response

Map affected versions and reachable functionality to remediation. Quarantine or replace compromised dependencies through authorized changes. Document temporary exceptions with expiry and compensating controls.

## 6. Integration and resource contracts

Use canonical types and explicit trust boundaries. Specify failure behavior, cancellation, concurrency and resource accounting where applicable. Limits MUST derive from configuration, negotiated capabilities, security policy or justified representation constraints; absence of an explicit limit does not remove physical restrictions. First-party implementation MUST use Safe Rust unless an owner-approved exception applies.

## 7. Acceptance evidence

- Dependency review includes transitive and build-time dependencies.
- Unexpected source or integrity changes block acceptance.
- Record exact revision, applicable requirements, test results and unresolved risks. Do not claim verification without evidence.

## 8. Review and change control

Design independent contracts before dependent implementations. Reconcile changes with authoritative component specifications, compatibility requirements and the repository instruction hierarchy. Documentation-only assignments MUST NOT modify executable code, dependencies or workflows.

---

## 9. Repository baseline and authority

Proposed normative extension; not a report of completed security verification. Inspected revision: `86953f4af2459c3a3ebc598397e77fa47938c9af`.

| Authority | Responsibility |
|---|---|
| Root AGENTS.md §59 | Necessity, licensing, maintenance, security, transitive exposure, portability, performance, unsafe exposure, offline availability and replaceability |
| Cargo.toml | Actual Rust package declarations, feature selection and version requirements |
| Cargo.lock, where applicable | Resolved package identities and source checksums, subject to verification |
| .github/workflows/ci.yml | Actual automated checks and execution environment |
| Danga approved package and resolver contracts | Future Zamani package resolution and source identity; not a replacement for Cargo's Rust dependency semantics |
| Component owners | Functional necessity, compatibility and integration evidence |
| Security reviewers | Threat assessment and remediation recommendations |
| Repository owner | Authorization of changes and residual-risk exceptions |

The inspected root manifest declares a single package, Rust 2021, rust-version 1.97, empty default features, and lsp/buildsystem/full/omniversal feature declarations. It contains antlr-rust 0.3.0-beta, serde with derive, serde_json, thiserror, anyhow, lazy_static, log, env_logger, toml, rand, sha2, sha3, aes-gcm, ed25519-dalek, rsa, hex and wat; pretty_assertions is a development dependency. These are declared requirements, not verified resolved versions. A directory under crates/ is not evidence of workspace membership. No dependency is declared vulnerable or safe on this evidence alone.

The inspected CI installs cargo-audit without an explicit version and runs `cargo audit --deny warnings` with `continue-on-error: true`. Its final ci-gate depends on fmt, clippy, test, wasm and audit but explicitly checks only fmt and test results. Therefore a successful gate alone does not establish successful dependency audit. The minimal-versions check is also advisory. These are static findings, not observed CI failures. Changes to workflows require separate authorization.

## 10. Dependency admission contract

Before proposing a dependency, the contributor MUST record the operation it enables, the existing canonical implementation considered, alternatives (including no dependency), the reason for selection, exact requested source and version requirement, enabled and default features, supported targets, licensing obligations, maintenance and security evidence, build-time execution, unsafe and native code exposure, and replacement strategy. A convenience wrapper does not justify duplicating an existing authority. Cryptographic primitives MUST use reviewed implementations rather than being reinvented to reduce dependency counts.

The review MUST include the resolved graph for each supported build profile and target affected by the change. Distinguish normal, development, build, procedural macro, optional, target-specific and native dependencies. A build dependency executes on the host even when the artifact targets another machine. A dev dependency can compromise test evidence or developer credentials. A package name is not an identity: source, resolved version and integrity evidence must accompany it. Record dependency paths to each changed transitive package, including feature activation paths. Do not infer enabled features from a manifest alone.

Admission outcomes are proposed as accepted, rejected, evidence-incomplete or exception-required. Only the authorized review process can accept a change; a scanner cannot grant approval. Missing evidence is not a negative finding and is not approval. Review records MUST be tied to the candidate manifest and lockfile digests, target/profile and tool versions. Any relevant change invalidates the affected review.

## 11. Resolution, sources and integrity

Use the actual package manager's resolution semantics. Cargo version requirements are not exact resolved versions. Danga source identities and version rules must not be projected onto Cargo. Resolve aliases through the owning resolver; do not silently substitute a similarly named package, registry, git source or mirror. Review source replacement, patch sections, local paths and configuration inherited from the environment. Git branches and tags can move; record the resolved commit. Local paths require a defined source snapshot and containment policy. Registry checksums verify bytes against an expected digest, not publisher authorization or correctness.

For a locked build, reject unexpected graph changes rather than rewriting the lockfile. Offline and locked are independent properties; an offline build must not contact a registry or advisory service implicitly. A frozen build combines the relevant restrictions where supported by the tool. Preserve exact dependency inputs for reproducible builds. Missing cached content must produce a structured failure, not an undisclosed network request. Review registry and mirror trust independently of cache identity. Never accept a replacement source merely because a package name and version match.

## 12. Build-time trust and isolation

Treat build scripts, procedural macros, native build tools and dependency-provided generators as executable untrusted inputs. Identify their host filesystem, process, environment, network and credential access. Use explicitly authorized isolated build environments, read-only inputs where feasible, scoped writable outputs and no ambient production secrets. A package manager's successful resolution does not establish isolation. Where required isolation cannot be established, stop the protected operation. Do not claim Cargo itself provides a sandbox.

Record toolchain and generator identities, generated outputs and provenance. Review compiler plugins and native link inputs even when Rust source contains no unsafe blocks. Restrict build-time network access separately from dependency acquisition. Review executable outputs before promotion. Cancellation of a build is not evidence that every child process or remote task stopped; reconcile through the execution authority before releasing protected resources.

## 13. Unsafe exposure and portability

First-party Safe Rust requirements remain governed by AGENTS.md and approved exceptions. Dependencies may contain unsafe Rust, foreign code or assembly; assess the actual reachable feature and target configuration, safety contracts, maintenance and known failure modes. A count of unsafe blocks is not a safety proof. A dependency's absence of unsafe blocks does not establish security. Record transitive native libraries, platform assumptions, CPU features, entropy sources and external tool requirements. Do not claim cross-platform support from a successful host build alone.

Assess resource behavior under adversarial inputs, including decompression, parsing, recursion, allocation, concurrency and cryptographic work. Apply configurable budgets and checked arithmetic at owning boundaries. Do not impose arbitrary global package-count, graph-depth or feature-count ceilings. Finite execution requires admission and cancellation; budget exhaustion is distinct from an invalid graph or vulnerability.

## 14. Advisory evaluation and remediation

Record advisory source, database revision or freshness, scan tool version, resolved package identity, affected version range, relevant target and feature conditions, reachable operations, available fixes and uncertainty. A stale or unavailable database cannot establish absence of known vulnerabilities. An advisory-free result is not proof of safety. Do not suppress findings solely because the dependency is transitive or a development dependency. Distinguish confirmed exposure, potential exposure, demonstrated non-applicability and incomplete assessment.

For each finding, identify an owner and propose upgrade, removal, replacement, isolation, feature restriction or other justified mitigation. Verify the changed graph and behavioral compatibility before acceptance. A temporary exception MUST identify exact scope, rationale, compensating controls, residual risk, authorized approver, review trigger and expiry. Expiry must be evaluated using an authoritative time source where applicable; uncertainty cannot silently extend authorization. Exceptions do not erase findings. Emergency remediation must preserve change authorization and evidence, and must not introduce an unauthorized remote-disable mechanism.

## 15. Update and release workflow

1. Capture baseline revision, manifests, lockfiles and effective configuration.
2. Obtain authorization for the proposed scope; documentation-only work stops before mutation.
3. Resolve candidate changes in an isolated environment using approved sources.
4. Compare exact graph identities, source changes, features, checksums and licenses.
5. Review added and removed executable build paths and unsafe exposure.
6. Run applicable advisory and compatibility checks with recorded tool identities.
7. Run component tests, supported target checks and relevant performance/security tests.
8. Record incomplete checks and residual risks; obtain required approvals.
9. Commit manifest and lockfile changes coherently through the repository workflow.
10. Verify release inputs match the reviewed candidate; preserve evidence for future reconstruction.

No unrelated lockfile churn, dependency upgrade or workflow weakening is permitted. A security fix must not silently disable tests or change supported semantics. A rollback must itself be reviewed against current security policy; restoring a previously vulnerable version is not automatically authorized.

## 16. Evidence and CI integration

A review dossier MUST identify the repository revision, candidate digest, resolved graph, effective features, target/profile, source and integrity evidence, advisory snapshot, license review, unsafe/build-time review, test results, exceptions and approval references. Store secrets separately; do not include registry tokens, authentication headers or private environment values. Evidence serialization must be versioned and deterministic through the approved canonical encoding authority. Unknown mandatory fields fail closed. Large graphs should use sparse edges and incremental analysis with explicit invalidation; partial results must be labeled incomplete.

Recommended Cargo inspection commands, subject to actual toolchain availability and authorization: `cargo metadata --locked --format-version 1`, `cargo tree --locked -e features`, and `cargo audit --deny warnings`. Run target-specific inspections as required; use offline mode where applicable. These commands are not proof of source authenticity, isolation or complete security. Tool installation and advisory database refresh may require network access and must be separately authorized. Record exit status and output; distinguish tool failure from a clean scan. Required gates must consume actual check outcomes rather than merely job completion. The current advisory CI behavior must not be represented as a blocking audit.

## 17. Mandatory acceptance scenarios

| Scenario | Required outcome |
|---|---|
| New direct dependency | Necessity and canonical alternatives documented |
| New transitive dependency | Source and activation path reviewed |
| Default feature expansion | Effective graph diff reviewed |
| Target-specific dependency | Affected target explicitly assessed |
| Build script introduced | Host execution and isolation reviewed |
| Procedural macro introduced | Compile-time privileges reviewed |
| Native library introduced | ABI and unsafe exposure reviewed |
| Registry source changes | Explicit trust review required |
| Git reference moves | Resolved commit change detected |
| Checksum mismatch | Reject content |
| Same name/version from different source | Distinct identity retained |
| Missing offline cache | Explicit failure without network |
| Locked graph mismatch | Reject unexpected resolution change |
| Advisory database stale | Freshness uncertainty recorded |
| Scanner fails | No clean-scan claim |
| Advisory affects disabled feature | Non-applicability requires evidence |
| Development dependency compromised | Build/test threat assessed |
| License incompatibility | Reject or obtain authorized resolution |
| Unmaintained dependency | Replacement and residual risk assessed |
| Expired exception | No continued implicit approval |
| Changed candidate after review | Affected evidence invalidated |
| Unbounded graph traversal | Configured budget and cancellation enforced |
| Cancellation during scan | Incomplete result, not success |
| Audit step allowed to fail | Gate cannot claim audit passed |
| Unrelated lockfile churn | Reject or justify separately |
| Unsupported target | Explicit compatibility limitation |
| Secret in diagnostic | Redact and prevent disclosure |
| Dependency update changes semantics | Compatibility review and tests required |
| Compromised cached package | Quarantine through owning cache authority |
| Future package ecosystem | Explicit adapter and source semantics |

## 18. Completion and unresolved decisions

Before implementation, ratify dossier storage and schema, required CI gates, advisory freshness policy, exception approval roles, supported target/profile matrix and isolation provider contracts. These proposals do not authorize dependency, workflow or source changes. Verify the actual lockfile, full dependency graph and nested instructions before making claims about resolved packages. This revision inspected the root manifest, CI workflow and AGENTS.md §59; it did not execute Cargo, download dependencies or run an advisory scan. No production security certification follows from this document.

End of `CONTRIBUTION/security/dependency_security.md`.
