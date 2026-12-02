# Zamani CI/CD Security Checks

## 1. Document identity

| Property | Value |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/ci_cd/security_checks.md |
| Authority | AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | Security verification execution, evidence and enforcement across all components and delivery channels |

## 2. Purpose and ownership

CI MUST verify the security obligations applicable to the exact candidate and distribution artifact. CONTRIBUTION/security/ owns threat models, capability security, input validation, cryptography, dependency security, supply-chain security, secrets, privacy, sovereignty, unsafe exceptions and vulnerability reporting. This document owns execution selection, isolation, scanner evidence, aggregation and admission to CI gates; it does not redefine those policies. dependencies/licensing.md owns legal obligations; dependencies/dependency_review.md owns dependency admission; ci_cd/testing.md owns test execution; docker.md and release_pipeline.md own delivery operations. Component owners define security invariants and threat-specific tests. MUST, SHOULD and MAY inherit AGENTS.md meanings. No workflow, source, dependency, security exception or publication is authorized by this document alone.

## 3. Repository reconciliation

At the inspected revision AGENTS.md requires security by design, safe defaults, no unauthorized telemetry, appropriate dependency review and explicit owner approval for exceptional unsafe interoperability boundaries. src/lib.rs forbids unsafe_code and denies unsafe_op_in_unsafe_fn and unused_must_use. Existing unsafe code requires review; it is not precedent for new exceptions.

security.yml schedules weekly checks and runs on push, pull request and manual dispatch. Cargo Audit commands suppress failure with `|| true`; Cargo Deny, CycloneDX and Gitleaks steps tolerate errors. CodeQL is configured for Rust with a release build. The unsafe scan counts textual matches under src/ and warns above 20; a SAFETY comment is not authorization and the count is not a semantic safety check. Fuzz-check only inspects directory presence. The security gate summarizes four job results, omits other jobs from its dependencies and does not explicitly reject failed results. ci.yml also tolerates audit failure and its aggregate gate checks only fmt and test explicitly. These are static observations, not evidence of actual successful or failed scans.

Root deny.toml declares vulnerability and unlicensed denial, an explicit license allowlist, warnings for unmaintained/yanked/notice advisories, copyleft, duplicate versions and unknown sources; advisory ignore and git allow lists are empty. Its confidence threshold is 0.8, a scanner policy parameter, not proof of licensing or an architectural limit. Validate syntax against the actual cargo-deny version before use; do not assume historical configuration keys remain supported. Do not silently change policy to make a scanner pass. Earlier CI/CD inspection identified post-publication container scans against mutable latest tags; docker.md must reconcile this. Existing security contracts in the archive remain authoritative within their approved scope.

## 4. Security obligation planning

Identify candidate commit, dirty state, applicable AGENTS, threat models, changed interfaces, manifests, lockfiles, target/features, artifact types, runner trust and distribution channels. Construct the union of mandatory baseline and impact-derived obligations. Each obligation records stable identity, owner, policy revision, applicable inputs, expected evidence, gate class and justified exclusions. Include source, generated code, build scripts, procedural macros, dependencies, native libraries, toolchains, CI actions, container bases, fixtures and external assets where applicable. Discover actual package and target membership; do not infer a workspace from directory names. A default build or all-features scan does not automatically cover every supported configuration. Missing threat model or policy blocks the affected claim. Advisory checks may supplement but never replace mandatory obligations.

## 5. Trusted execution and isolation

Treat candidate code, macros, build scripts, scanner inputs and reports as untrusted. Use least-privilege isolated runners, explicit network and filesystem policies, approved tool versions and verified tool provenance. Separate pull-request execution from publication credentials and privileged workflows. Never execute untrusted checkout content in a privileged context merely because the event is trusted. Bind cache entries to input digests, toolchain and trust domain; prevent untrusted writes to trusted caches. Use read-only source where feasible and isolated output directories. Restrict artifact access and redact secrets before upload. External analysis or telemetry requires authorization and approved data scope. Offline checks use verified local tools and advisory snapshots; missing or stale required data is BLOCKED, not clean. Record tool version, configuration digest, advisory database identity and freshness policy, runner identity and network mode. Do not silently fetch tools or transmit source outside authorized scope.

## 6. Dependency vulnerability and policy checks

Resolve the exact dependency graph for each relevant package, target, feature set and build/distribution mode. Bind it to manifest and lockfile digests. Include transitive, build, dev, optional, procedural macro and native dependencies as applicable; distinguish runtime distribution from build-time exposure. Execute configured Cargo Audit and Cargo Deny with version-compatible arguments. Illustrative commands, subject to approved configuration and installed versions:

```sh
cargo metadata --locked --format-version 1
cargo audit --deny warnings
cargo deny check
```

These are not execution claims. Record database snapshot, resolved package identity including source, advisory identifiers, affected versions, reachability evidence where available, policy decision and remediation owner. A scanner warning is not automatically a vulnerability denial; apply the approved policy without weakening it. An advisory absence is not proof of safety. Review unknown sources, yanked versions, maintenance and unsafe exposure under the dependency contracts. Preserve exit status even when generating JSON or summaries. Tool failure, malformed reports and incompatible configuration must not be mistaken for zero findings. No arbitrary graph size cap; partition or stream analysis while preserving completeness. Do not alter Cargo.lock merely to silence a scanner.

## 7. Static analysis and Safe Rust enforcement

Execute configured SAST and compiler-level checks for the applicable crate roots, targets and features. Record analysis coverage and unsupported languages or generated regions. CodeQL execution success does not itself establish that findings satisfy policy. Evaluate results and severity using approved rules. Enforce first-party Safe Rust with actual compiler policy, including separately compiled binaries, tests, build scripts and generated code as applicable. Textual grep may support discovery but cannot establish semantic absence of unsafe operations; comments, strings, macros and conditional compilation complicate counting. No numeric allowance for unauthorized unsafe code is permitted. Verify exceptional interoperability boundaries against CONTRIBUTION/security/unsafe_code_exceptions.md: exact scope, owner authorization, invariants, audited isolation and applicable tests. Do not weaken forbid attributes to accommodate an exception without explicit authorization. Third-party unsafe exposure is reviewed separately, not falsely described as first-party safety proof. Missing target coverage remains visible. Static analysis is not a proof of complete system security.

## 8. Secrets, privacy and reporting

Scan candidate changes and the history scope required by policy; record scope, scanner/rules version and exclusions. Include configuration, generated artifacts and relevant binary/container metadata where supported. A confirmed exposed credential requires restricted incident handling, revocation or rotation by authorized owners, impact assessment and approved history remediation where necessary. Never print the credential in CI logs, PR comments, reports or reproduction fixtures. Redact findings while preserving stable fingerprints and restricted evidence references. False positives require documented review; broad path exclusions cannot hide real exposure. Use synthetic credentials for tests. Do not upload sensitive source, proprietary fixtures, customer data or hardware credentials without authorization. Separate local diagnostics from external telemetry. Retention and access policies derive from approved sensitivity and operational needs, not arbitrary universal periods.

## 9. Supply-chain integrity and SBOM

Generate and validate the approved SBOM format for each relevant distribution graph and artifact; CycloneDX is currently configured. Record schema version, generator version, package identities, sources, dependency relationships, license evidence references, artifact digest and graph scope. A missing, empty, invalid or unrelated SBOM is not success. Reconcile generated SBOM with resolved graph and actual packaged contents, including native and container dependencies where applicable. Record build provenance, toolchain, action revisions, base image digests and dependency verification evidence. Pin or otherwise verify executable inputs according to approved supply-chain policy; mutable tags alone are insufficient identity. Verify signatures and attestations against trusted identities and policy where required. A checksum proves integrity relative to a trusted expected value, not authorship. Scan the exact immutable artifact intended for release before promotion; post-publication scans supplement rather than replace pre-release gates. No signing or publication credentials in untrusted jobs.

## 10. Dynamic verification and domain coverage

Execute security tests and fuzz campaigns under ci_cd/testing.md and component threat models. Directory discovery is not fuzz execution. Record target, corpus, seed/replay, tool version, instrumentation, budget, executed campaign and crash disposition. Preserve minimized failures securely. Exercise malformed inputs, authorization denial, resource exhaustion, cancellation, concurrency and recovery invariants. Classical compiler checks cover parser/IR validation and code generation boundaries; quantum checks cover untrusted circuits, calibration and provider inputs; HDL checks cover malformed designs and tool interfaces; distributed checks cover identity, replay and partition behavior; AI checks cover untrusted models/data and execution boundaries; embedded/accelerator checks cover capability and device interfaces. Future domains provide owner-defined obligations. Simulator evidence does not certify physical hardware security. Resource budgets derive from approved policy, available capacity and threat models; budget exhaustion is explicit and cannot impose product architecture ceilings. No fixed qubit, node, tensor, device or input size ceiling is introduced here.

## 11. Outcome and gate enforcement

Use ci_cd/README.md outcome vocabulary. PASS requires valid execution evidence and satisfied policy for the exact obligation. FAIL means a violated obligation; BLOCKED means missing prerequisites or invalid evidence; CANCELLED means interrupted execution; SKIPPED/NOT_RUN means no execution; NOT_APPLICABLE requires justified exclusion. Preserve native exit status, step outcome and job conclusion separately. Required checks fail closed for missing, stale, incomplete, failed or cancelled evidence. Evaluate every required matrix cell and scanner finding, not merely a successful job or uploaded SARIF file. Capture producer exit status through pipes and report-generation steps. Advisory findings remain visible. Do not use unconditional success, continue-on-error or warning thresholds to bypass mandatory policy. Existing workflow weaknesses require authorized remediation; this specification does not claim they are already fixed. Merge and release gates must bind the exact candidate and artifact, with independent authorization where required.

## 12. Findings, exceptions and integration evidence

For each finding record identifier, affected revision/artifact, scanner/rule/database identity, location or dependency, policy classification, sanitized evidence, impact, owner and disposition. Distinguish confirmed defect, false positive, accepted residual risk and unresolved finding. Exceptions require explicit authorized scope, rationale, compensating controls, review/expiry conditions and evidence; they cannot override constitutional prohibitions or hide critical unresolved defects. Revalidate on affected dependency, policy, toolchain, target or artifact changes. Route defects to vulnerability_reporting.md and failure_resolution.md; protect sensitive evidence. The CI evidence record includes candidate and artifact digests, obligation IDs, commands, configuration and tool versions, graph and matrix identity, timestamps, raw status, normalized outcome, report digests, exclusions, approvals and unresolved findings. Store in approved evidence destinations with access and retention controls. Release consumes validated evidence; dependency review consumes findings; security owners own policy; no duplicate global security registry is mandated. Scheduled scans may identify new risks in old artifacts; do not rewrite historical results, record new evidence and initiate authorized remediation.

## 13. Acceptance criteria

1. Candidate identity and dirty state recorded.
2. Applicable instructions and threat models identified.
3. Mandatory and impact-derived obligations enumerated.
4. Each obligation has owner and gate classification.
5. Tool versions and provenance recorded.
6. Scanner configuration validated against installed versions.
7. Advisory snapshot identity and freshness recorded.
8. Exact dependency graph bound to lockfile and configuration.
9. Relevant build and distribution dependencies included.
10. Dependency findings evaluated against approved policy.
11. Raw scanner exit statuses preserved.
12. Invalid or absent reports classified as blocked.
13. Static analysis coverage and exclusions recorded.
14. First-party safety enforcement verified across applicable crate roots.
15. Unsafe exceptions checked against explicit approval and scope.
16. Secret scanning scope and rule versions recorded.
17. Sensitive evidence redacted and access controlled.
18. SBOM schema and graph completeness validated.
19. SBOM and provenance bound to artifact digest.
20. Required artifact scans occur before promotion.
21. Fuzz execution distinguished from target discovery.
22. Domain-specific security obligations verified or explicitly blocked.
23. Runner trust, credentials and cache isolation verified.
24. Offline missing inputs classified without silent network fallback.
25. Required gate rejects failed, missing, cancelled or stale evidence.
26. Exceptions and residual risks recorded with authorization.
27. Resource budgets do not become architectural ceilings.
28. Completion report distinguishes actual execution from proposed procedures and unresolved remediation.

## 14. Verification scenarios

| Scenario | Expected result |
|---|---|
| Audit detects denied vulnerability | Required gate fails; finding preserved |
| Audit command crashes | BLOCKED; no clean report claimed |
| Advisory snapshot stale under policy | BLOCKED pending approved refresh |
| Deny configuration incompatible with tool | BLOCKED; no policy weakening |
| Unknown source warning | Apply approved policy and record disposition |
| Optional dependency introduces finding | Affected feature cell evaluated |
| Build-only dependency compromised | Build trust obligation fails |
| Text grep matches comment | Discovery only; semantic verification required |
| Unauthorized unsafe operation | Safety obligation fails regardless of count |
| Approved exception changes ABI | Re-review required before acceptance |
| Generated code violates safety policy | Gate fails; no generated-code exemption |
| Credential found in history | Restricted incident handling; no secret in logs |
| False positive credential finding | Scoped reviewed disposition retained |
| SBOM missing or malformed | Required evidence blocked |
| SBOM belongs to another artifact | Reject evidence |
| Mutable image tag changes after scan | Digest mismatch blocks promotion |
| Fuzz directory exists without campaign | NOT_RUN for fuzz execution |
| Fuzz campaign exhausts runner budget | Record incomplete coverage and applicable gate outcome |
| Untrusted PR requests publication credential | Deny access; preserve isolation |
| Scanner failure tolerated by workflow | Raw failure remains visible; required gate rejects |
| Required matrix cell cancelled | No aggregate pass until obligation satisfied |
| Offline advisory data unavailable | BLOCKED; no unauthorized fetch |

## 15. Limitations and approval boundary

This document is a proposed normative draft based on scoped static inspection of AGENTS.md, security.yml, ci.yml, deny.toml, src/lib.rs and existing contribution contracts. Earlier Docker observations are inherited from the CI/CD overview. No exhaustive source audit, branch-protection inspection, scanner execution, advisory database validation, fuzz campaign, SBOM generation, artifact scan or workflow history review was performed. Existing workflow weaknesses remain unresolved. The proposed evidence structure, gate classifications and remediation procedures require approval; they do not authorize changes to workflows, policy, source, dependencies or external systems. No claim of absolute security, complete coverage or production readiness is made. Reconcile with current repository revision before implementation.
