# Zamani Docker and Container Verification

## 1. Document identity

| Property | Contract |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/ci_cd/docker.md |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Authority | AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Scope | Current and future OCI-compatible build, test, distribution and execution environments |

## 2. Purpose and ownership

Containers are optional packaging and verification environments, not the Zamani execution architecture. POCO-REAF applies independently of container availability. This document owns container-specific construction, isolation, evidence and promotion prerequisites. Compilation, testing, security_checks and feature_matrix own their respective general verification contracts; release_pipeline owns release orchestration. Dependency licensing owns distribution obligations. Root and applicable nested AGENTS govern; no instruction here authorizes a workflow change, external publication or credential use. MUST and SHOULD inherit constitutional meanings. A successful image build is not proof of functional correctness, security, portability or production readiness.

## 3. Repository reconciliation

All seven entries in docker/ were inspected, together with .dockerignore, AGENTS.md and .github/workflows/docker.yml. The existing workflow performs native preflight builds for default, lsp and buildsystem, followed by default release tests. It builds compiler, LSP and package images for linux/amd64; PR images are loaded locally, other eligible events push to GHCR. PR smoke checks are conditional and the LSP command is empty. Trivy scans after push using :latest, tolerates failure and is not a digest-bound promotion gate. The workflow has packages:write at workflow scope. Actual token permissions depend on event and repository settings.

| File | Observation and required reconciliation |
|---|---|
| Dockerfile.compiler | Mutable Rust and Debian base tags; unlocked Cargo builds; dummy-source cache command uses a semicolon before cleanup, potentially masking build failure; copies tests/ which was absent in the prior same-revision listing; help-only health check. |
| Dockerfile.lsp | Mutable bases; unlocked build; stdio entrypoint; no workflow smoke test. |
| Dockerfile.buildsystem | Mutable bases; unlocked build; /project working directory and package entrypoint; workflow smoke command passes an executable path despite ENTRYPOINT and supplies no project mount. Validate argument and fixture handling. |
| Dockerfile.runtime / Dockerfile.stdlib | Explicit exit 1 blockers, not functional images; comments refer to future features not declared in inspected root manifest. |
| docker-compose.yml | Three active services, read-only project mount for buildsystem, stdin_open for LSP; blocked services commented out. |
| .dockerignore | Excludes LICENSE and Markdown; distribution notices need deliberate inclusion through an approved path. Exclusions alone do not establish secret-free context. |
| docker/README.md | Historical build/test and error-count claims; registry operations described as simulated. Revalidate before repeating as current facts. |

Active runtime stages have no explicit USER; effective identity must be inspected. VERSION is declared in builder stages but referenced in independent runtime stages without redeclaration; verify actual OCI metadata. No current image execution, registry digest or historical workflow success was verified. Existing exclusions and failure markers MUST remain truthful until authorized remediation establishes actual functionality.

## 4. Image contract and capability inventory

Each candidate MUST identify component owner, source revision, manifest and lockfile digests, Dockerfile and context identity, requested/effective features, build and runtime platform, executable or library identity, entrypoint/CMD, protocol, environment, writable paths, mount/network requirements, runtime identity, supported capabilities, unsupported operations and required checks. Discover components from approved manifests and contracts, not a fixed enumeration. Distinguish host architecture, OCI platform, Rust target and physical execution capabilities; an OCI platform does not imply QPU, FPGA, GPU or distributed support. Missing capability MUST yield an explicit unsupported or blocked outcome, never a simulated success. Simulators and emulators MUST be labeled. A library-only component needs an explicit distribution contract rather than a fabricated executable.

## 5. Controlled build inputs and reproducibility

Resolve base images to reviewed immutable digests, retaining human-readable version references where useful. Record platform-specific base manifests, Rust/Cargo versions, build frontend, BuildKit version, OS package sources and versions, compiler/linker, generated inputs and dependency graph. Use approved locked Cargo resolution for release candidates; --locked is not offline isolation. Offline builds require pre-provisioned verified inputs, appropriate frozen resolution and network restrictions. Missing inputs MUST block rather than trigger unauthorized fetching. Pin or otherwise verify external actions and tooling by immutable identity under supply-chain policy. Review base and package updates through dependency governance; never pin a known unacceptable vulnerability merely for repeatability.

Build context MUST be derived from the exact authorized revision plus explicitly recorded generated inputs. Review ignore rules and effective context; exclude secrets, private keys, unrelated local state and stale outputs. Include required manifests, fixtures and generation inputs deliberately. Do not invent empty directories to hide missing sources. Multi-stage builds MUST copy only verified outputs and required runtime assets; builder tools and credentials MUST NOT leak into final layers. Use explicit stage-local arguments for metadata and validate values. Reproducibility claims MUST identify comparison scope: dependency graph, executable digest, filesystem content or complete OCI manifest; timestamps, provenance and compression may differ. Record differences instead of asserting bit identity without evidence.

## 6. Build execution and cache integrity

Perform native preflight for the relevant feature/target contract, then build the exact container candidate. Example commands from repository root (adapt to authorized platform and actual available tools):

```sh
docker buildx build --platform linux/amd64 --load -f docker/Dockerfile.compiler -t zamani/compiler:verification .
docker image inspect zamani/compiler:verification
docker run --rm --network none zamani/compiler:verification /usr/local/bin/zamani --help
```

These are local illustrative checks, not executed results or publication authorization. --load is appropriate for a single platform; multi-platform candidates require an approved OCI export or staging mechanism. A local tag is not immutable evidence; capture image ID and exported/registry manifest digest as applicable. Check exit status for every required step, including pipelines and cleanup. Dummy-source caching MUST NOT substitute for real source compilation. Cache keys must include relevant source, toolchain, target, features, lockfile, base identity and build configuration; untrusted PR caches must not contaminate privileged releases. Cache misses are valid; corrupted or mismatched cache entries must be discarded and investigated. Build secrets use approved ephemeral mechanisms, never ARG, ENV, copied files or logged command lines. Isolate untrusted build scripts and macros from credentials and privileged host resources.

## 7. Runtime isolation and privacy

Default to least privilege: explicit non-root identity where supported, minimal capabilities, no privileged mode, no host Docker socket, no unnecessary devices, read-only root filesystem where compatible, explicit writable temporary paths and narrowly scoped mounts. Validate UID/GID and permissions on supported platforms rather than assuming a universal numeric identity. Network access is denied for offline-capable verification and explicitly authorized for necessary external operations. No hidden telemetry, credential transmission or automatic registry contact. LSP stdio must preserve protocol framing and keep diagnostics off protocol stdout. Package tooling must distinguish local resolution from real registry access and simulation. Mount user projects read-only unless authorized output paths are required. Hardware passthrough requires explicit capability and security review; never silently elevate privileges. Resource limits derive from invocation policy and available resources, not hardcoded Zamani capacity ceilings. Container health-check intervals and runner budgets are operational configuration, not language limits.

## 8. Functional verification and platform matrix

Derive matrix obligations from feature_matrix.md, image contract and supported platforms. Verify actual entrypoint/CMD semantics, executable architecture, dynamic dependencies, permissions, startup, exit codes, signal handling, cleanup and representative behavior. Compiler smoke must include a known valid input and a negative diagnostic case beyond --help. LSP smoke must exchange framed initialize/shutdown messages with a deterministic fixture and check protocol output and exit. Package smoke must use an explicit fixture manifest and mount, pass subcommands correctly to ENTRYPOINT, verify expected dependency results and reject malformed input; simulated registry behavior must remain labeled. Runtime and stdlib remain blocked until real build and behavior evidence exists. Compose validation must inspect resolved configuration, mounts, profiles and service selection without exposing secrets. Native execution, emulated execution and cross-build-only evidence are distinct. For each advertised platform, verify the matching image manifest and required runtime behavior or disclose the gap. Do not extrapolate linux/amd64 success to other platforms.

## 9. Container security and distribution compliance

Scan the exact candidate digest before public promotion using approved scanner, policy and advisory snapshot. Capture scanner version, database identity/freshness, platform, scope, exit status and findings. Scan OS packages, application dependencies and applicable embedded assets; inspect layers, configuration and history for secrets. Generate and validate SBOM for each applicable platform and aggregate index; reconcile against resolved graph and actual runtime filesystem. Include required license texts, attribution, notices and other obligations through approved packaging even if .dockerignore excludes originals. The manifest/license discrepancy recorded in dependencies/licensing.md remains a release review issue. Safe Rust checks remain required for applicable first-party crates; container isolation is not a substitute. Missing, stale, failed or inconclusive required scans block promotion. Findings follow security_checks.md triage and authorized exception policy; no blanket suppressions or arbitrary warning counts. Never disclose credentials in reports.

## 10. Artifact identity and authorized promotion

Build once for each verified candidate and promote the same immutable artifact; do not rebuild under a release tag and assume equivalence. Record OCI manifest/index digest and each platform manifest, config and relevant layer identity. Bind test reports, SBOM, provenance and signatures/attestations where required to those identities and source revision. Verify signatures against approved trust policy, not mere presence. Mutable tags are aliases only; resolve and compare digest before and after authorized promotion. A staging registry may be used only with explicit scope, restricted access and retention policy; public push is not a staging substitute. PR jobs MUST NOT obtain publication credentials or publish release artifacts. Separate read-only verification from minimal privileged promotion jobs, with protected environments and authorization. Verify destination namespace, tag policy, artifact completeness and license/security clearance. Release_pipeline owns final release coordination. Partial push or digest mismatch blocks completion; quarantine or rollback under authorized incident procedures, preserving evidence and avoiding unauthorized destructive deletion.

## 11. Scalability, offline operation and failure handling

Discover available builders, platforms, resources and capability constraints at planning time. Stream or shard matrix work with stable candidate IDs and deterministic aggregation; provider quotas are scheduler constraints, never architectural limits. Budget exhaustion, cancellation, unavailable emulation, missing offline inputs and scanner outages remain explicit incomplete outcomes. Preserve logs and candidate identities for safe retry; retry transient infrastructure errors only under approved policy and retain original outcomes. Do not retry until green to conceal defects. Diagnose source, dependency, toolchain, context, platform, runtime, scanner or registry failures at their owner boundary. Do not weaken tests, replace real artifacts with stubs, remove blocked components from declared obligations or add unconditional success. Offline export/import must verify digest, required metadata and trust evidence before use; no implicit network fallback. Resource cleanup must be scoped to the invocation, not shared images or caches without authorization.

## 12. Evidence and integration contract

Each candidate record MUST contain: source revision and dirty-state declaration; component/owner; manifest, lockfile, context and Dockerfile identities; requested/effective features; build/target/runtime platform and capability evidence; toolchain, base and package identities; command and environment policy; cache provenance; output digest(s); functional test results; scanner and advisory identities; SBOM and license review references; exceptions and authorizations; publication destination and observed digest if applicable; start/end, exit status, cancellation and diagnostics; unresolved obligations. Redact secrets while retaining auditability. Use existing approved evidence schemas where present; this is a logical contract, not a new global registry or mandatory serialization type. Required results distinguish PASS, FAIL, BLOCKED, CANCELLED, NOT_RUN and approved NOT_APPLICABLE according to CI governance. Only applicable passing evidence (or explicitly authorized policy dispositions where permitted) satisfies a gate. Missing or duplicate candidate records fail aggregation; a report-only job is not enforcement. Integrate with formatting/linting/compilation/testing/security_checks/feature_matrix, dependency review/licensing, compatibility and release_pipeline without taking ownership of their policies. Preserve evidence according to approved retention and privacy rules.

## 13. Measurable acceptance criteria

1. Every image maps to an approved component and owner.
2. Source revision and context identity are recorded.
3. Base image digests are verified for every platform.
4. Toolchain and OS package identities are recorded.
5. Required Cargo resolution is locked and graph evidence retained.
6. Offline builds cannot silently fetch missing inputs.
7. Context inspection excludes unauthorized secrets and local state.
8. Required source and generated inputs are present.
9. Build failures cannot be masked by cleanup or pipelines.
10. Cache identity covers relevant build inputs.
11. Untrusted caches cannot contaminate privileged builds.
12. Final layers exclude build credentials and unnecessary tools.
13. Effective runtime identity and privilege policy are verified.
14. Mount and network permissions match the approved contract.
15. Entrypoint, CMD and OCI metadata are validated.
16. Compiler positive and negative smoke tests pass where required.
17. LSP protocol smoke passes where required.
18. Package fixture behavior and simulation status are verified.
19. Blocked components are not advertised as working.
20. Each advertised platform has matching evidence or explicit gap.
21. Required security scans bind to exact candidate digests.
22. SBOMs reconcile with platform artifacts and dependency evidence.
23. Distribution obligations are reviewed and required notices included.
24. Required signatures/provenance verify under approved trust policy.
25. PR verification has no release publication authority.
26. Promotion preserves the verified digest and authorized destination.
27. Missing, failed or cancelled required checks cannot produce a passing gate.
28. No arbitrary architectural capacity ceiling or unauthorized workflow change is introduced.

## 14. Verification scenarios

| ID | Scenario | Expected evidence/outcome |
|---|---|---|
| V01 | Exact compiler source and valid fixture | Verified candidate digest and expected compilation result |
| V02 | Invalid compiler input | Structured diagnostic and expected failure |
| V03 | LSP initialize/shutdown | Correct framing and clean termination |
| V04 | Package fixture with read-only mount | Expected graph; no unauthorized writes or network |
| V05 | Missing fixture or wrong entrypoint arguments | Failure, not smoke success |
| V06 | Runtime/stdlib blocker | Explicit blocked status; no publish |
| V07 | Missing tests/ build input | Context failure routed to owner |
| V08 | Dummy build fails before cleanup | Non-success preserved |
| V09 | Mutable base tag changes | Digest mismatch or reviewed update required |
| V10 | Lockfile mismatch | Locked build fails without rewriting lockfile |
| V11 | Offline cache miss | Blocked without network fallback |
| V12 | Cache poisoned by untrusted PR | Rejected or isolated; trusted rebuild evidence |
| V13 | Secret in build context/layer | Block, redact report, initiate authorized response |
| V14 | Runtime requests privileged host access | Reject unless separately authorized and reviewed |
| V15 | Wrong architecture image | Reject target claim |
| V16 | Emulated execution only | Label evidence; native requirement remains open |
| V17 | Scanner fails or database stale | Required gate blocked |
| V18 | latest tag points to different digest | Reject scan/promotion evidence |
| V19 | Missing SBOM or license notice | Distribution gate blocked |
| V20 | PR attempts public push | Denied by permission boundary |
| V21 | Partial publication or digest mismatch | Incomplete release, scoped recovery and audit record |
| V22 | Matrix cancellation or resource exhaustion | Explicit incomplete obligations; no false pass |

## 15. Limitations and unresolved decisions

This is a documentation-only proposal based on scoped static repository inspection at the stated revision and the cumulative contribution contracts. No Docker build, Compose execution, registry access, vulnerability scan, SBOM generation, runtime test, reproducibility experiment or workflow run was performed. Branch protection, effective runner permissions, registry state, complete source inventory and actual base-image digests were not verified. Historical README test counts and compilation error counts are not current verified results. Existing workflow weaknesses, missing context inputs, metadata scope, smoke-test invocation, runtime identity and blocked components require authorized remediation. Exact supported platform matrix, approved base images, scanner freshness policy, trust/signing mechanisms, staging destination, retention and resource budgets require owner decisions using existing governance. This document does not approve those decisions, alter licensing, modify workflows, introduce implementation files or authorize publication. No production-readiness claim follows from drafting completion.
