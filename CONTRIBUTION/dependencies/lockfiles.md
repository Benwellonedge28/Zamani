# Zamani Lockfile Management

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/dependencies/lockfiles.md |
| Authority | Root AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Repository baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | Dependency resolution records, integrity, controlled updates and reproducibility |

## 2. Purpose and ownership

This document owns contribution procedures for creating, retaining, reviewing, verifying and changing dependency lockfiles. Cargo owns Cargo.lock syntax and resolution semantics; Danga owns its own package resolution contracts when implemented. Neither this document nor a Cargo lockfile defines Zamani language semantics, canonical IR, runtime capabilities or physical resource limits. `cargo_manifests.md` owns manifest configuration; `feature_management.md` owns activation contracts; `dependency_selection.md` and `dependency_review.md` own eligibility and review; `licensing.md` owns licensing obligations. CI specifications own pipeline execution. Governance owns authorization. No change to a lockfile is authorized by this specification alone.

## 3. Repository reconciliation

The inspected root Cargo.toml defines package `zamani`, edition 2021, declared Rust version 1.97, library `zamani_compiler`, three binary targets and no explicit workspace table. Root Cargo.lock declares format version 3 and contains Cargo-generated package records including registry sources, checksums and dependency edges. For example, `aes-gcm` resolves to 0.10.3 and lists its dependencies. These observations establish recorded state, not current security, successful resolution or compilation. AGENTS.md requires deliberate dependency changes, justification for established version and lockfile changes, offline availability and reproducibility. Do not infer workspace membership from directory names. Use the actual CONTRIBUTION directory rather than the illustrative CONTRIBUTING spelling. The existing format version is an observation, not a mandated permanent format.

## 4. Lockfile identity and scope

Identify the owning resolver, package or workspace root, manifest set, lockfile path, format revision, toolchain and source configuration before making any change. Discover independent packages and nested workspaces from actual manifests and resolver metadata. Do not assume every nested package shares the root lockfile. Preserve tracked lockfiles under established policy; decisions to add or remove one require documented consumer and distribution impact. A library's committed lockfile can support its own development and tests but does not force downstream consumers to use the same resolution. Distinguish lockfile format version, package version, language version, artifact version and resolver version. Do not introduce a global version identity or duplicate Cargo resolution in Zamani.

## 5. Controlled generation and update

Before updating, record the authorized task, baseline commit, manifest and lockfile digests, intended package identities, source changes, reason, expected transitive effects and relevant toolchain. Work in an isolated checkout; preserve unrelated edits. Use the owning resolver to generate the file. For Cargo, prefer a scoped `cargo update -p <package-spec>` when appropriate; use `--precise` only with an approved compatible version or revision. Resolve ambiguous package identities before executing. A scoped update can still affect other packages: inspect the complete diff. Broad regeneration or `cargo generate-lockfile` requires explicit justification because it may resolve unrelated versions. Never delete the lockfile merely to make a build pass. Do not manually edit checksums, source identities or dependency edges to force acceptance. Resolve conflicts by reconciling manifests and regenerating with the approved resolver, not by blindly choosing one side. Stop on unexpected changes and obtain authorization for expanded scope.

## 6. Resolution review and provenance

Compare old and new resolved graphs by package identity, including name, version and source, not name alone. Record additions, removals, version changes, source changes, checksum changes, dependency edges and format changes. Explain each material change, including indirect updates and duplicate versions. Inspect effective host, target, development and feature activation separately: lockfile membership does not prove a package is compiled in every configuration. Use resolver metadata and dependency-tree evidence for the intended configurations. Review source replacement, patches, path dependencies and git revisions; a local path is not an immutable source digest. Record repository revisions or content digests for local inputs when reproducibility requires them. Do not treat a registry checksum as proof of publisher trust, license compliance or absence of malicious code. Unexplained source or checksum changes block acceptance pending investigation.

## 7. Verification commands and execution boundaries

Use commands supported by the actual Cargo toolchain and package topology. For a tracked Cargo lockfile, `cargo metadata --locked --format-version 1` checks resolution without allowing lockfile changes; `cargo check --locked` and `cargo test --locked` exercise the selected configuration. Apply `--manifest-path`, package selection, target and feature arguments as appropriate. Use workspace flags only for verified workspace scope. `--locked` rejects required lockfile updates but does not prohibit network access. `--offline` restricts Cargo network access but may resolve differently when unlocked. `--frozen` combines locked and offline behavior; use it after approved inputs have been provisioned. These flags do not sandbox build scripts or external tools. Run untrusted executable build inputs only in authorized isolated environments. Record command, working directory, toolchain, target, feature set, exit status and lockfile digest before and after. Never claim commands ran when they did not.

## 8. Offline operation and reproducibility

Provision approved registry indexes, source archives, git objects, path sources, toolchains and native prerequisites before offline verification. Where vendoring is approved, use resolver-supported mechanisms, retain applicable notices and verify source replacement configuration and content integrity. Do not commit credentials, private registry tokens or machine-specific absolute paths. Verify an offline build in an isolated environment with the required inputs and network restrictions appropriate to policy. Missing inputs must produce explicit diagnostics rather than trigger an unauthorized fetch or version substitution. A lockfile alone does not guarantee bit-identical artifacts: record compiler, linker, target, build configuration, generated inputs, environment and other relevant provenance. Distinguish reproducible resolution from reproducible build and reproducible execution. Retain necessary inputs according to approved retention and licensing policy, not an arbitrary universal duration.

## 9. Security and licensing

Apply dependency review to the complete changed graph, including build dependencies, procedural macros, native libraries and generated code. Preserve Safe Rust in Zamani-owned code; assess external unsafe exposure under the binding policy rather than assuming safe wrappers establish compliance. Check applicable advisories with dated evidence, source authenticity, license obligations and maintenance status. A clean scan is not proof of security. Treat checksum mismatch, unexpected registry redirection, unapproved git revision or suspicious build behavior as a security concern; quarantine affected inputs and escalate. Never bypass verification by changing recorded hashes. Do not downgrade a dependency to a known vulnerable version without the applicable security decision and authorization. Emergency updates follow incident procedures but still require traceable scope and evidence. Avoid disclosing secrets in resolver logs or review records.

## 10. Format evolution and compatibility

A resolver upgrade may change lockfile encoding without changing the dependency graph. Separate format-only changes from resolution changes and review both. Establish reader/writer compatibility against the supported toolchains before adopting a new format. Do not force older readers to accept unsupported formats or manually rewrite the version field. Preserve the original file and migration evidence. If a format transition is incompatible, coordinate toolchain and consumer migration under compatibility specifications. Danga lockfiles must follow Danga's approved design, not inherit Cargo format version 3 or Cargo-specific semantics by assumption. Interoperability adapters must preserve source identity and required meaning or reject unsupported conversions explicitly. No lockfile may encode arbitrary limits on hardware, domains, devices or future architectures; operational resolver budgets belong to the resolver's configurable resource policy.

## 11. Failure, recovery and rollback

On resolution failure, identify whether the cause is manifest incompatibility, unavailable source, toolchain mismatch, checksum failure, unsupported format, network policy or resource exhaustion. Preserve diagnostics and the last accepted state. Do not silently relax version requirements, switch sources, disable features or weaken security. A failed update must not be published as accepted. Restore the authorized baseline manifest and lockfile together when rollback is approved; preserve unrelated work and revalidate the restored graph. If rollback reintroduces a vulnerability or unavailable source, escalate rather than claiming safe recovery. For external side effects such as publishing, distinguish local rollback from irreversible operations; follow release and incident procedures. Concurrent updates require reconciliation against the current baseline and re-review of the resulting graph.

## 12. Evidence and integration contract

A review record MUST identify task authorization, baseline and candidate revisions, owning resolver and lockfile path, toolchain and configuration, manifest/lockfile digests, intended changes, complete graph diff, source and integrity evidence, security and license review, affected configurations, commands and results, offline evidence where applicable, unresolved risks, reviewer decision and rollback plan. Store evidence through established repository procedures; this is a proposed record contract, not a new runtime schema. Redact secrets while retaining sufficient auditability. Link selection and review decisions, compatibility changes and CI evidence. Reviewers must distinguish verified, failed, not run and not applicable, with reasons. Documentation-only tasks must leave manifests and lockfiles unchanged. No approval is implied by a generated file, passing check or assistant report.

## 13. Acceptance criteria

1. AC-01: Owning resolver and lockfile scope are identified from actual configuration.
2. AC-02: Baseline revision and input digests are recorded.
3. AC-03: Change authorization and rationale are traceable.
4. AC-04: Existing lockfiles are retained unless removal is authorized.
5. AC-05: Resolver-generated output is used without fabricated entries.
6. AC-06: Targeted updates identify unambiguous package identities.
7. AC-07: All material direct and transitive graph changes are explained.
8. AC-08: Source and checksum changes receive explicit review.
9. AC-09: Duplicate versions are assessed without forced unsafe consolidation.
10. AC-10: Host, target and feature activation are distinguished from lockfile membership.
11. AC-11: Local and git inputs have appropriate provenance.
12. AC-12: Toolchain and format compatibility are verified for supported readers.
13. AC-13: Locked resolution checks do not modify the accepted lockfile.
14. AC-14: Relevant build and test configurations are exercised or marked unverified.
15. AC-15: Offline claims have provisioned-input and restricted-network evidence.
16. AC-16: Missing inputs fail explicitly without unauthorized substitution.
17. AC-17: Build scripts and other executable inputs receive appropriate isolation.
18. AC-18: Security and license evidence covers the affected graph.
19. AC-19: Safe Rust and security invariants are not weakened.
20. AC-20: No secrets are included in evidence or source configuration.
21. AC-21: Format-only changes are distinguished from graph changes.
22. AC-22: Danga ownership is preserved without assumed Cargo equivalence.
23. AC-23: Failure and rollback procedures preserve unrelated work.
24. AC-24: Concurrent changes are reconciled and re-reviewed.
25. AC-25: Resolution reproducibility is distinguished from artifact reproducibility.
26. AC-26: No arbitrary architectural capacity limits are introduced.
27. AC-27: Documentation-only work leaves manifests and lockfiles unchanged.
28. AC-28: Unverified claims and unresolved risks are explicitly disclosed.

## 14. Verification scenarios

| ID | Scenario | Expected evidence or outcome |
|---|---|---|
| VS-01 | Unchanged manifest and accepted lockfile | Locked resolution succeeds without digest change |
| VS-02 | Manifest requires new resolution | Locked command fails rather than rewriting |
| VS-03 | Approved targeted update | Complete graph diff explains all affected identities |
| VS-04 | Ambiguous package name | Exact package identity required before update |
| VS-05 | Unrelated transitive change | Review stops until explained and authorized |
| VS-06 | Registry checksum mismatch | Input rejected and incident escalated |
| VS-07 | Source changes with same name/version | Source identity difference reviewed |
| VS-08 | Git revision changes | Approved revision and provenance recorded |
| VS-09 | Local path content changes | Content provenance distinguishes builds |
| VS-10 | Offline inputs complete | Frozen verification succeeds under declared policy |
| VS-11 | Offline input missing | Explicit failure; no unauthorized fetch |
| VS-12 | Build script attempts network access | Isolation enforces policy and reports violation |
| VS-13 | Optional feature activation differs | Effective graph evidence reflects configuration |
| VS-14 | Cross-target dependency differs | Target-specific evidence distinguishes graph activation |
| VS-15 | Independent nested package | Actual owning lockfile discovered |
| VS-16 | Format upgrade with unchanged graph | Reader compatibility and format-only diff recorded |
| VS-17 | Unsupported lockfile format | Explicit diagnostic; no manual version spoofing |
| VS-18 | Concurrent manifest updates | Reconciled resolution reviewed against new baseline |
| VS-19 | Rollback would restore vulnerable version | Escalation instead of automatic acceptance |
| VS-20 | License obligation changes transitively | Distribution review blocks unresolved obligations |
| VS-21 | Documentation-only assignment | Manifest and lockfile bytes remain unchanged |
| VS-22 | Danga interoperability request | Canonical Danga contract used; unsupported conversion rejected |

## 15. Completion status and limitations

This is a proposed normative contribution document, not an implementation or authorization to modify dependencies. Repository inspection was scoped to AGENTS.md, Cargo.toml, Cargo.lock and CONTRIBUTION/ARCHITECTURE.md at the stated revision; the preceding feature management specification was consulted from the cumulative archive. No Cargo resolution, compilation, vulnerability scan, licensing audit, offline build, nested workspace inventory or executable verification scenario was performed. The acceptance criteria and scenarios specify future evidence obligations, not passed tests. The proposed review record and procedures require approval. No manifest, lockfile, source file or previous contribution document is intentionally changed. No pull request is authorized by this document.
