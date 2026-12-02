# Zamani Long-Term Maintenance

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/maintenance/long_term_maintenance.md` |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Authority | Root `AGENTS.md` and applicable approved subordinate contracts |
| Applicability | All present and future components, contributors, domains, artifacts and environments |

Normative terminology inherits AGENTS.md. This document specifies continuity obligations, not an executable archival service, new runtime subsystem, legal succession arrangement, permission grant or guarantee of indefinite operation.

## 2. Purpose and ownership

Long-term maintenance MUST preserve the ability to understand, verify, repair, operate and extend Zamani independently of the availability of its original developers, organizations, service providers and machines. POCO-REAF is pursued through explicit computational semantics, durable representations and compatible realizations. It MUST NOT be interpreted as a guarantee of unlimited physical resources, universal binary compatibility or perpetual availability of any particular service.

This document owns continuity assessment, preservation planning, replaceability, succession of engineering knowledge and periodic restoration evidence. Component owners retain authority over semantics and implementation; governance owns authorization and architectural decisions; security owns security policy; quality owns acceptance; verification owns methods; CI/CD and Git own their respective execution and repository transitions. The maintenance README owns common coordination; bug reporting and resolution own defect intake and correction; refactoring owns behavior-preserving restructuring; migration owns transition execution; incident response owns incident coordination. Long-term planning MUST reference these authorities rather than duplicate them.

## 3. Repository reconciliation

At the inspected revision, AGENTS.md section 75 requires explicit compatibility mechanisms including versioned representations, adapters, migration tools, capability negotiation, extension preservation and documented deprecation. It prohibits blind execution of historical artifacts when security assumptions conflict. Section 83 requires continuity independent of contributors, organizations, platforms, hardware generations and technological eras; architecture remains extensible, semantics explicit, resources accountable, security enforceable, verification meaningful and implementation honest.

The actual `src/lib.rs` forbids unsafe code and distinguishes the installed Cargo package version from language, grammar, compiler API, IR schema, provider API and firmware versions. It assigns frontend, compiler, ZUIR, computational domains, backend, ZHAL, ZUR, distributed infrastructure, standard library and project configuration separate responsibilities. Preservation MUST respect these boundaries. The crate root is not a replacement for any of them.

The inspected `rust-toolchain.toml` declares channel 1.97, default profile, rustfmt, clippy and rust-src, with no additional targets declared. This is configuration evidence, not proof of availability, successful compilation or future toolchain compatibility. The contribution architecture identifies this document as the seventh maintenance specification. The actual directory spelling is `CONTRIBUTION/`.

## 4. Continuity inventory and ownership

Every maintained component MUST identify its authoritative specification, implementation paths, public interfaces, semantic invariants, version authorities, dependency closure, supported configurations, verification obligations and accountable maintenance role. Roles MUST be transferable through authorized governance, not tied to a personal account or undocumented private knowledge. A role assignment does not itself grant repository, infrastructure or secret access.

The continuity inventory MUST reference source revisions, approved decisions, build and generation inputs, test fixtures and oracles, schemas, migration tools, release manifests, distribution notices and operational recovery instructions as applicable. Identify external dependencies, ownership and access requirements, replacement candidates, known limitations and evidence gaps. Distinguish assets actually preserved from assets merely listed or planned. Inventory entries MUST be updated when affected contracts change; references MUST resolve to the exact version or explicitly identify unavailable material.

Classify assets by required confidentiality, integrity, availability, legal retention and restoration obligations. Preserve public and restricted material separately. Credentials MUST NOT be stored in ordinary archives or documentation; authorized secret recovery and rotation procedures belong to the appropriate security authority. Inventory access MUST NOT expose sensitive data or confer permission to copy it.

## 5. Semantic and architectural continuity

The canonical owner MUST maintain explicit definitions of observable behavior, preconditions, postconditions, invariants, errors, effects, numerical semantics and compatibility guarantees. Language, universal IR, domain IR, target IR, artifact, runtime and physical realization boundaries MUST remain distinct. New hardware and paradigms MUST integrate through approved capabilities and extensions, not through duplicate semantic authorities or target-specific assumptions embedded in universal contracts.

Preserve representative source programs, normative examples, reference outputs and independently justified mathematical oracles. Where exact equality is not the contract, document equivalence relations, tolerances, statistical confidence and relevant execution conditions. Quantum preservation MUST distinguish logical semantics from physical noise, calibration, scheduling and measurement distributions; HDL preservation MUST distinguish functional equivalence from timing and physical implementation obligations. Distributed preservation MUST retain consistency, ordering, failure and retry semantics; AI and numerical preservation MUST identify precision, model/data identity and nondeterministic behavior where relevant.

Changes to required meaning MUST follow approved architectural and compatibility procedures. Historical defects MUST NOT become permanent requirements merely because an implementation existed. Preserve evidence of the defect and the authorized correction, and distinguish intentional semantic evolution from behavior-preserving refactoring. Unresolved conflicts MUST be routed through AGENTS.md section 73.

## 6. Dependency and toolchain replaceability

Maintain an inventory of direct, transitive, build, development, generation, native, provider and toolchain dependencies applicable to each supported configuration. Record exact versions, source identities, checksums or signatures where applicable, licenses, build prerequisites, supported targets, maintenance risks and replacement boundaries. A lockfile alone does not establish availability, security, license compliance or reproducibility.

Preservation plans MUST identify how authorized developers obtain required inputs without dependence on a single personal account or disappearing network endpoint. Where redistribution is permitted, preserve verified source or packages, required notices and offline build inputs. Where it is not permitted, document lawful acquisition or a compatible replacement path. Never bypass licensing or access restrictions. Offline operation MUST be demonstrated under the claimed network restrictions; a cached build on a connected machine is insufficient evidence.

Review toolchain and dependency evolution based on actual support, security advisories, compatibility, maintenance status, unsafe exposure, availability and operational requirements. Do not invent a universal upgrade cadence. Before replacing a dependency, compare the resolved graph, feature combinations, public behavior, security and resource implications. Preserve old build environments for authorized analysis where feasible; do not execute obsolete or compromised tools blindly. Migration and dependency governance own approval and execution of replacements.

## 7. Durable artifacts and reproducible environments

Preserve source, generation specifications, exact tool identities, dependency resolution, configuration, build commands, target descriptions, feature sets, relevant environment settings and verification inputs sufficient to reconstruct each supported release within its documented reproducibility contract. Record artifact digests, provenance, signatures where required, schema versions and distribution obligations. Distinguish bit-for-bit reproducibility from semantic reproducibility and document justified sources of variation.

Archives MUST have a manifest identifying contents, format, version, integrity evidence, dependencies, confidentiality and restoration instructions. A digest detects changes relative to a trusted reference; it does not independently authenticate origin. Preserve trust roots and verification procedures through authorized security mechanisms. Do not rely solely on an archive format, cloud account, mutable tag or provider dashboard. Use documented, replaceable formats and authorized independent copies according to risk and retention requirements.

Restoration MUST validate paths, sizes, encodings, signatures and resource requirements before materialization or execution. Reject traversal, unexpected links, conflicting entries and untrusted executable content according to the owning security contract. Verify restored identities and completeness against the manifest. A successful archive integrity check does not establish buildability or operational recovery.

## 8. Compatibility, deprecation and technological evolution

Maintain an explicit compatibility matrix covering relevant source, API, schema, artifact, runtime, target, capability and toolchain versions. Distinguish supported, conditionally supported, deprecated, unsupported and unknown combinations as procedural descriptions, not a new canonical schema. Each supported combination MUST identify its verification evidence and operating conditions. Unknown combinations MUST NOT be advertised as supported.

Deprecation MUST identify the affected contract, reason, replacement, migration path, security implications, consumer impact, evidence and approved removal conditions. No universal fixed support period is established here. Support windows MUST follow applicable approved policy, risk and obligations. Removal of a public capability requires authorization and compatibility assessment. Preserve historical documentation and migration inputs as required even after execution support ends.

Future platforms MUST negotiate capabilities explicitly. Preserve required unknown extensions when the format permits; reject unsupported mandatory semantics rather than silently discard them. Historical artifacts may require safe inspection, conversion, emulation or recompilation under approved contracts. If no trustworthy realization exists, report the limitation. Never bypass current security policy to obtain historical execution. Migration procedures are governed by `migration.md`.

## 9. Knowledge preservation and contributor succession

Every component MUST have sufficient approved design and file contracts for a qualified developer to identify ownership, dependencies, interfaces, algorithms, invariants, error handling, resources, security, integration and acceptance without relying on the original author. Record architectural rationale, rejected alternatives and conditions that would justify reconsideration. Documentation MUST distinguish implemented behavior from planned behavior and identify unresolved decisions.

Handoffs MUST identify exact baseline, applicable instructions, work completed, outstanding work, known defects, verification results and unexecuted checks, dependencies, artifact identities and authorized next steps. Preserve durable records rather than treating chat transcripts or AI context as the sole source of truth. Transfer access through approved identity and authorization mechanisms; never transfer credentials through handoff notes. A successor MUST verify the baseline and current authority before acting.

Continuity assessments SHOULD include an independent reconstruction exercise: an authorized developer unfamiliar with the component uses the preserved records to locate its contracts, reproduce applicable checks and explain its integration. Record ambiguities as documentation defects. Do not equate successful onboarding with production readiness. AI-generated explanations require the same evidence and review as human contributions.

## 10. Security, resilience and operational continuity

Maintain a risk-based continuity plan for compromised dependencies, expired trust material, unavailable infrastructure, lost maintainers, corrupted archives, obsolete hardware and operational failures. Identify recovery objectives, authorized owners, dependencies, fallback conditions, verification obligations and escalation routes. Recovery objectives MUST derive from actual operational requirements rather than arbitrary global thresholds.

Preserve least privilege, Safe Rust and confidentiality during maintenance and restoration. Do not introduce hidden telemetry, remote-control mechanisms or undocumented kill switches. External diagnostic transmission requires applicable authorization. Security policy MUST evolve through approved mechanisms; historical trust assumptions do not override current requirements. Preserve the ability to verify old signatures without treating expired or revoked credentials as current authorization.

Where recovery is required, distinguish containment, restoration, remediation and verified return to operation. Test recovery paths in authorized isolated environments, including incomplete backups, unavailable dependencies, incompatible schemas and revoked credentials. Do not automatically delete original evidence or overwrite unrelated work. Actual incident coordination follows `incident_response.md`; causal correction follows `bug_resolution.md`.

## 11. Scalability and resource continuity

Continuity mechanisms MUST scale with actual component count, dependency graph, artifact size, history, target diversity and available resources. Do not introduce arbitrary universal ceilings on processors, qubits, devices, memory, storage, tensor dimensions, participants or future domains. Representation limits MUST be explicit and justified; operational budgets MUST derive from capabilities, policy and invocation context.

Preservation and verification SHOULD support incremental inventories, streaming, partitioning, resumable work and bounded concurrency where appropriate. Validate arithmetic, allocation, storage availability and external inputs. Cancellation MUST preserve a distinguishable incomplete state and release owned resources according to contract. A partial backup, interrupted migration or incomplete verification MUST NOT be reported as complete. Checkpoints MUST bind to input identity and relevant policy; changed inputs require revalidation before resumption.

Maintain evidence of resource consumption, failure behavior and applicable performance conditions. Optimizations MUST preserve correctness, security and maintainability. Physical limits and unavailable capabilities MUST produce explicit outcomes rather than silent truncation or fabricated success. No requirement implies infinite storage or computation.

## 12. Continuity review and integration procedure

Initiate review when a material contract, dependency, platform, trust assumption, maintainer assignment, archive format or operational requirement changes, or when approved risk-based review policy requires it. Establish the exact baseline, applicable instructions and authorization. Inspect the affected dependency closure and existing evidence. Identify continuity risks and distinguish confirmed defects from suspected risks and unknowns.

Prepare a scoped plan with accountable roles, preservation obligations, replacement options, required migrations, recovery conditions, verification and outstanding decisions. Sequence independent prerequisites before dependent changes; jointly review cyclic contracts rather than inventing an order that cannot work. Write and verify individual files before integration according to existing contribution rules. Obtain separate authorization for repository changes, external storage, publication, destructive operations and remediation where required.

Revalidate affected evidence after changes to inputs, contracts, toolchains, configuration or trust policy. Apply the relevant quality gates; required failed, skipped, cancelled, not executed or inconclusive checks block acceptance unless an applicable authorized alternative satisfies the same obligation. A gate does not grant permission to execute a transition. Report exact evidence, conditions, limitations and remaining risks. Preserve prior records and unrelated changes. Escalate unresolved critical correctness or security defects rather than labeling them ordinary technical debt.

## 13. Acceptance criteria

The following criteria apply to the scoped continuity assessment; applicability and evidence MUST be recorded. They supplement, not replace, component and quality requirements.

1. Exact repository revision and effective instructions are identified.
2. Component ownership and transferable maintenance roles are documented.
3. Authoritative semantic contracts and version authorities are identified.
4. Dependency closure and supported configurations are recorded.
5. External service and personal-account dependencies are identified.
6. Preservation inventory distinguishes actual assets from planned assets.
7. Confidentiality and retention requirements are assigned.
8. Credentials are excluded from ordinary preservation records.
9. Required source and generation inputs have verified identities.
10. Toolchain acquisition or replacement procedures are documented.
11. Dependency licensing and redistribution constraints are addressed.
12. Offline claims have evidence under the stated restrictions.
13. Reproducibility claims distinguish binary and semantic guarantees.
14. Artifact manifests and integrity evidence are verifiable.
15. Restoration validates untrusted archive contents and resource requirements.
16. Compatibility matrix identifies evidence and unsupported combinations.
17. Deprecation and removal conditions are explicit and authorized.
18. Unknown mandatory semantics are rejected rather than silently discarded.
19. Historical execution respects current security requirements.
20. Reference tests preserve domain-specific semantic obligations.
21. Handoff records identify limitations and outstanding work.
22. Recovery objectives derive from approved operational requirements.
23. Safe Rust and canonical ownership remain enforced.
24. Resource budgets are justified without arbitrary architectural ceilings.
25. Interrupted preservation and verification remain explicitly incomplete.
26. Material changes invalidate affected evidence and trigger revalidation.
27. Required quality gates and authorization are independently satisfied.
28. Final reporting identifies verified conditions, unexecuted checks and residual risks.

## 14. Verification scenarios

Use approved fixtures and isolated environments. Each scenario MUST record inputs, exact configuration, expected outcome, actual outcome and evidence; these are proposed tests, not executed results.

| Scenario | Required outcome |
|---|---|
| Original maintainer unavailable | Authorized successor reconstructs responsibilities and applicable checks from durable records. |
| Personal account inaccessible | Documented authorized alternative is usable or dependency is explicitly blocked. |
| Missing generation input | Reconstruction fails explicitly; no fabricated artifact. |
| Dependency registry unavailable | Approved offline inputs work under stated conditions or missing inputs are reported. |
| Dependency license prohibits redistribution | Preservation respects restrictions and records lawful alternative. |
| Toolchain replacement | Affected feature/target and semantic obligations are reverified. |
| Archive digest mismatch | Archive is rejected or quarantined under approved policy. |
| Archive path traversal | Unsafe materialization is prevented. |
| Missing archive entry | Completeness check fails. |
| Interrupted restoration | Partial state is identified and recoverable according to contract. |
| Expired or revoked trust material | Historical evidence is distinguished from current authorization. |
| Unsupported mandatory extension | Execution or conversion is explicitly rejected. |
| Optional extension round trip | Required preservation contract is satisfied. |
| Historical artifact with obsolete security assumptions | Safe inspection or approved migration is used; blind execution is prevented. |
| Quantum backend replacement | Logical and applicable statistical obligations are independently verified. |
| HDL target replacement | Functional and applicable timing obligations are verified separately. |
| Distributed recovery | Required consistency and failure semantics remain intact. |
| Numerical precision change | Approved equivalence or tolerance contract is tested. |
| Large preservation inventory | Resource-aware processing avoids arbitrary architectural ceilings. |
| Changed input after checkpoint | Stale checkpoint is rejected or revalidated. |
| Missing required quality evidence | Continuity acceptance is blocked. |
| Proposed unrelated cleanup | Change is excluded or separately authorized. |

## 15. Evidence, limitations and handoff

This specification was prepared against the identified repository revision using fresh reads of AGENTS.md, src/lib.rs, CONTRIBUTION/ARCHITECTURE.md and rust-toolchain.toml. Portions of the preceding maintenance README, migration, incident response and quality gate drafts were inspected for ownership consistency. This was not an exhaustive repository audit. The proposed continuity inventory, review procedure, acceptance criteria and scenarios require approval; they do not establish a new canonical schema or imply deployed enforcement.

No compilation, restoration exercise, independent reconstruction, hardware verification, dependency availability test, security scan, reproducibility test or independent review was performed for this document. No repository mutation or pull request was authorized or performed. Archive integrity checks establish packaging integrity only, not implementation or production readiness.

Completion reports MUST follow the applicable agent reporting and evidence specifications. Continuity assessment results MUST remain traceable to exact inputs and conditions. Unresolved decisions, missing assets and unsupported environments MUST remain visible. The next contribution document is `CONTRIBUTION/templates/README.md`; it MUST consume existing approved contracts without creating competing requirements.
