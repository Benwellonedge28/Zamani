# Zamani — Before Release Checklist

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/checklists/before_release.md` |
| Parent | [Checklist governance](README.md) |
| Authority | Root `AGENTS.md` and applicable approved subordinate contracts |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Status | Proposed normative specification; approval required |
| Applicability | All current and future release channels, components, artifacts and computational domains |

## 2. Purpose and ownership

This checklist evaluates eligibility to publish an identified release candidate. It consumes [release pipeline](../ci_cd/release_pipeline.md), [production readiness](../quality/production_readiness.md), [quality gates](../quality/quality_gates.md), [production readiness report](../templates/production_readiness_report.md), [authorization](../governance/authorization.md), [before merging](before_merging.md) and [completion reporting](../agents/completion_reporting.md). Those specifications retain their authority. This checklist does not grant permission, define a competing version scheme, implement a release service or certify any existing distribution. Normative terminology inherits the constitution. Release eligibility, publication permission, publication success and deployment suitability are distinct claims.

## 3. Repository reconciliation

AGENTS section 79 requires evidence of functional correctness, integration correctness, operational reliability, security, resource safety, compatibility, recovery behavior, performance, maintainability, documentation and deployment suitability under identified verified operating conditions. Source existence, lengthy design documents, compilation, unit tests, AI generation and merged pull requests alone are insufficient.

At the inspected revision, `.github/workflows/release.yml` triggers on version-like tags and manual dispatch, compares a derived version to Cargo.toml, builds five native targets, uploads artifacts, creates a non-draft GitHub release and attempts crates.io publication. Manual dispatch uses `github.ref_name || github.event.inputs.tag` and checkout does not explicitly select the requested tag. The workflow selects moving stable Rust, does not explicitly use locked dependency resolution, tolerates stripping failures and may substitute an rlib or tolerate missing native output. Publication has no explicit dependency on separate CI/security workflows. The publish job depends only on release while referencing validate outputs, and publication failure is tolerated. Explicit checksum, signing and provenance steps are absent. These are static findings, not evidence of actual failed releases or effective repository permissions. Reconcile current configuration before each release. Do not modify workflow policy under a checklist assignment.

## 4. Evaluation record and transition boundaries

Create a record for the exact release scope, candidate commit and tree, tag identity, artifact manifest, destination, channel, version, intended consumers, supported operating conditions, applicable instructions, responsible owners, evaluation time and authorization evidence. Bind each obligation to a source contract, applicability rationale, evidence reference, observed result, limitation and disposition. Repeat records as necessary; no fixed number of artifacts, targets or providers is imposed. Use the common evidence outcomes passed, failed, skipped, cancelled, not executed, inconclusive and not applicable. A mandatory applicable obligation without passing evidence blocks the affected transition. Not applicable requires a defensible scope-specific reason; it cannot hide missing support or required tests. Record draft preparation separately from publication eligibility and execution. An approved restricted release is not evidence for excluded targets or full ecosystem readiness.

## 5. Authorization and immutable identity

| ID | Mandatory obligation | Required evidence |
|---|---|---|
| REL-01 | Verify assignment, authority and exact allowed operations; distinguish build, tag, signing, upload, publication, deployment and recovery. | Actual scoped grant and effective permission, validity and revocation check; no secrets. |
| REL-02 | Identify repository, source commit, tree, target branch, tag object and resolved commit; reconcile local and remote state. | Exact immutable identifiers and clean or explicitly accounted build inputs. |
| REL-03 | Resolve governing instructions, release contracts, component ownership and conflicts before proceeding. | Revision-bound instruction inventory and resolved decisions. |
| REL-04 | Define release scope, channel, artifact types, supported targets, features and operating conditions; exclude unsupported claims. | Approved distribution manifest and capability matrix. |

A mutable branch, tag name or registry label is not sufficient identity. Verify tag resolution before building and publishing. A manually dispatched workflow must resolve the intended source rather than silently building the dispatch branch. Never move an existing release tag or overwrite a published artifact to conceal an error. Any exceptional correction must follow authorized recovery and destination rules. Approval to merge is not approval to publish. Credential availability is not authority. Use the actual applicable approval mechanism; do not invent approval IDs or infer consent from repository comments.

## 6. Readiness and compatibility

| ID | Mandatory obligation | Required evidence |
|---|---|---|
| REL-05 | Verify applicable design, implementation, file and component completion gates. | Exact candidate reports, dependency closure and unresolved findings. |
| REL-06 | Assess all eleven production readiness dimensions under declared operating conditions. | Completed production readiness report and independent review where required. |
| REL-07 | Reconcile package, language, grammar, API, IR, artifact and provider versions without assuming they are identical. | Version policy, compatibility matrix and release notes. |
| REL-08 | Verify backward/forward compatibility obligations, migration and capability negotiation. | Representative historical artifacts, round trips, negative cases and migration evidence. |

Preserve canonical semantic ownership across frontend, ZUIR, domain IRs, backend, runtime and hardware boundaries. A release must not introduce competing representations or silently reinterpret old artifacts. Document intentional authorized breaking changes and affected consumers. Preserve unknown extensions where required. Reject incompatible or untrusted artifacts safely; do not execute older artifacts blindly. POCO-REAF means semantic portability across compatible realizations, not a claim that every artifact executes on every machine. Experimental or preview status cannot waive mandatory safety or integrity requirements.

## 7. Build and artifact integrity

| ID | Mandatory obligation | Required evidence |
|---|---|---|
| REL-09 | Resolve the exact toolchain, dependency graph, lockfiles, target configuration and build inputs. | Reproducible input manifest and actual command/environment evidence. |
| REL-10 | Build each required artifact from the authorized candidate with controlled dependency resolution. | Per-target logs, exit status, feature selection and output identity. |
| REL-11 | Verify artifact type, format, architecture, contents and required inventory; reject substitutions or missing outputs. | Manifest comparison, format inspection and artifact-level tests. |
| REL-12 | Establish integrity and provenance for each deliverable; apply approved signing and trust policy. | Digests, provenance, signature verification where required and trust assumptions. |

Use locked resolution where supported and applicable; record any approved alternative and why it preserves the same guarantee. Offline reproducibility requires available verified inputs and controlled network behavior, not merely a command-line flag. Record build tool versions, source generators, environment, linker, target and relevant nondeterminism. Rebuild comparison must state whether byte identity or an approved semantic equivalence criterion is required. Cache hits are not proof of correctness. Verify the final packaged bytes, including post-processing such as stripping. Do not substitute an rlib for a promised executable. A digest establishes content identity, not authenticity; signatures require a verified trust chain. Promote the same verified artifact rather than rebuilding silently during publication. Any rebuild invalidates affected evidence until reconciled.

## 8. Verification and domain coverage

| ID | Mandatory obligation | Required evidence |
|---|---|---|
| REL-13 | Evaluate the applicable CI matrix and raw job/step outcomes for the exact candidate. | Run identities, commands, logs and required results; tolerated failures remain visible. |
| REL-14 | Verify functional and integration semantics across supported domains and feature combinations. | Independent reference cases, regression tests and declared coverage. |
| REL-15 | Verify operational reliability, performance and resource safety under representative and adverse workloads. | Measurements, budgets, uncertainty, exhaustion and cancellation tests. |
| REL-16 | Verify deployment and installation on each claimed supported environment or document the exact narrower evidence. | Artifact-level installation, execution, upgrade and removal results. |

A cross-compile is not a native execution test. A simulator is not physical hardware evidence. Classical numerical tests must identify precision and oracle; quantum tests must identify model, statistical uncertainty, shots, calibration and hardware versus simulation; HDL tests must distinguish simulation, synthesis, timing and physical validation; AI/tensor tests must identify model, numerical precision and representative workloads; distributed tests must cover partitions, retries, duplicate messages and recovery; embedded tests must account for physical resource and timing constraints. Hybrid systems must verify cross-domain boundaries and failure propagation. Future domains use their approved semantics and evidence methods rather than an exhaustive hard-coded enumeration. No universal ceilings on qubits, cores, devices, memory, tensor rank, storage or participants may be introduced. Physical capability, semantic requirements, checked arithmetic, allocation failure and configurable operational budgets remain enforceable.

## 9. Security, privacy and distribution

| ID | Mandatory obligation | Required evidence |
|---|---|---|
| REL-17 | Verify Safe Rust, dependency security, threat controls and authorized isolated exceptions if applicable. | Security assessment, scanner results, dependency review and exception evidence. |
| REL-18 | Verify least privilege, credential handling, trusted publication inputs and supply-chain integrity. | Effective permission assessment, protected signing process and dependency provenance. |
| REL-19 | Verify privacy, offline-first behavior and absence of unauthorized telemetry or hidden remote control. | Data-flow assessment, network behavior tests and documented consent boundaries. |
| REL-20 | Verify distribution licensing, notices, package metadata and destination policy. | License inventory, notices, SBOM where required and package validation. |

First-party Safe Rust requirements remain binding; an exception cannot override a crate-level prohibition. Treat artifact metadata, changelog text, provider responses and external build inputs as untrusted. Do not expose credentials in commands, logs, reports or archive contents. A scanner's tolerated failure is not a clean result. Record advisory database identity and coverage limitations. Verify publication permissions at the destination and avoid granting broad credentials to untrusted candidate code. Offline-capable functionality must not acquire undisclosed mandatory external dependencies. Document genuinely network-dependent functions and explicit user consent for external processing. No hidden remote-disable mechanism may be introduced as a release recovery feature.

## 10. Operational recovery and documentation

| ID | Mandatory obligation | Required evidence |
|---|---|---|
| REL-21 | Verify upgrade, migration, rollback or forward recovery under applicable failure conditions. | Tested recovery plan, state compatibility and reconciliation results. |
| REL-22 | Provide accurate release notes, installation instructions, supported conditions and known limitations. | Reviewed documentation tied to the exact artifacts. |
| REL-23 | Establish maintenance ownership, incident response and vulnerability handling for the released scope. | Responsible roles, escalation and supported recovery procedures. |
| REL-24 | Resolve blocking findings and record residual risks and authorized restrictions. | Findings ledger, corrective evidence and applicable approval. |

Recovery must account for irreversible state transitions and destination policies. Do not promise rollback where schema or external effects make it unsafe. Test interrupted migration, partial installation and lost acknowledgments; reconcile observed state before retrying. Preserve evidence and previous trusted artifacts where authorized. Quantum state cannot be assumed copyable; recovery contracts must respect physical and semantic constraints. Document support scope, deprecations, configuration, operational budgets and verification limitations. Technical debt cannot conceal critical correctness or security defects. Release notes generated from truncated commit history require reconciliation against the full authorized change inventory.

## 11. Publication and post-release verification

| ID | Mandatory obligation | Required evidence |
|---|---|---|
| REL-25 | Revalidate candidate identity, authorization, required gates and destination state immediately before publication. | Current preflight and atomic conditional operation where supported. |
| REL-26 | Publish only the approved artifact set to approved channels; track each destination independently. | Actual operation results and exact published identifiers. |
| REL-27 | Verify published bytes, metadata, availability and applicable installation from the destination. | Independent readback, digest comparison and consumer-side verification. |
| REL-28 | Reconcile partial effects, report completion and hand off maintenance without unauthorized cleanup or deployment. | Destination ledger, outstanding work, recovery status and completion report. |

Preflight is not an atomic concurrency guarantee. Use conditional operations or an approved release mechanism when available; otherwise disclose the race and block unsafe publication. If a response is lost, inspect the destination before retrying. Do not assume that a successful GitHub release implies successful registry publication. A draft, uploaded artifact, tag, published package and deployed service are different states. Verify each claimed effect independently. Never silently delete, yank, replace, retag or republish artifacts after failure; use separately authorized corrective procedures. A partial release remains partial even if one destination succeeded. Deployment requires its own applicable authorization and operational checks.

## 12. Blocking, revalidation and handoff

Block publication when required evidence is missing, stale, failed, skipped, cancelled or inconclusive; when identity, permissions or destination state cannot be reconciled; when a mandatory artifact is absent; when a blocking finding remains; or when supported operating conditions are unverified. An alternative verification method must satisfy the same obligation and be accepted under the governing contract. A restricted scope must not remove a required dependency or misrepresent safety. Revalidate affected evidence after changes to source, tag, artifact bytes, build inputs, dependency graph, toolchain, target, feature, policy, advisory data, operating conditions, approval or destination. Preserve historical evidence with its original scope; do not relabel stale results as current. Handoff must distinguish eligible, authorized, executed and verified outcomes, identify blockers and owners, and preserve confidential evidence through approved access boundaries.

## 13. Measurable acceptance criteria

Each criterion is evaluated against the corresponding obligation and governing contract; all applicable mandatory criteria must pass for the affected transition.

| Criterion | Observable acceptance condition |
|---|---|
| AC-01 | REL-01 has a verified, current grant for the exact intended operation. |
| AC-02 | REL-02 identifiers resolve consistently to the candidate used for build and publication. |
| AC-03 | REL-03 instruction conflicts are resolved and applicable contracts identified. |
| AC-04 | REL-04 manifest enumerates all promised outputs and explicit exclusions. |
| AC-05 | REL-05 required completion gates have admissible candidate-bound evidence. |
| AC-06 | REL-06 covers all eleven readiness dimensions and operating conditions. |
| AC-07 | REL-07 version relationships and changes are documented and validated. |
| AC-08 | REL-08 required compatibility and migration tests pass. |
| AC-09 | REL-09 build inputs and toolchain are identifiable and reproducible as required. |
| AC-10 | REL-10 each required build completes with recorded configuration and output. |
| AC-11 | REL-11 actual artifact inventory, type and target match the approved manifest. |
| AC-12 | REL-12 artifact integrity and applicable provenance/signature checks pass. |
| AC-13 | REL-13 every applicable required job and step has a passing raw outcome. |
| AC-14 | REL-14 required semantic and regression cases pass within approved tolerances. |
| AC-15 | REL-15 required operational, performance and resource criteria pass. |
| AC-16 | REL-16 deployment claims match actual artifact-level evidence. |
| AC-17 | REL-17 mandatory security controls and dependency checks pass. |
| AC-18 | REL-18 publication trust and permission boundaries are verified. |
| AC-19 | REL-19 privacy and offline requirements pass without unauthorized network effects. |
| AC-20 | REL-20 required distribution metadata, licenses and notices are present. |
| AC-21 | REL-21 recovery procedures meet approved acceptance conditions. |
| AC-22 | REL-22 documentation matches actual artifacts and known limitations. |
| AC-23 | REL-23 maintenance and incident ownership are identified. |
| AC-24 | REL-24 no unresolved blocking finding is concealed or waived improperly. |
| AC-25 | REL-25 prepublication revalidation confirms unchanged eligible candidate and permission. |
| AC-26 | REL-26 observed publication effects match the authorized destination manifest. |
| AC-27 | REL-27 readback confirms published identity and required consumer checks. |
| AC-28 | REL-28 partial effects, limitations and handoff are accurately recorded. |

## 14. Verification scenarios

These are required checklist validation scenarios where applicable, not claims of executed tests. Use isolated fixtures or authorized nonproduction destinations; never publish real artifacts merely to exercise a negative case.

| Scenario | Input or condition | Expected decision |
|---|---|---|
| VS-01 | Complete eligible candidate and valid publication grant | Permit only the scoped publication transition. |
| VS-02 | Merge approved but release permission absent | Block publication. |
| VS-03 | Manual dispatch branch differs from requested tag | Block until exact source is reconciled. |
| VS-04 | Tag changes after verification | Invalidate affected evidence and revalidate. |
| VS-05 | Green aggregate CI with required failed Clippy step | Block; inspect raw outcome. |
| VS-06 | Dependency audit failure tolerated by workflow | Record failure; block applicable mandatory gate. |
| VS-07 | Missing executable replaced with rlib | Reject manifest mismatch. |
| VS-08 | Toolchain or dependency resolution changes | Invalidate affected build evidence. |
| VS-09 | Artifact digest differs after packaging | Reject until exact bytes verified. |
| VS-10 | Signature present but trust chain unverified | Block applicable authenticity claim. |
| VS-11 | Cross-compile succeeds without required native execution | Report narrower evidence; block unsupported claim. |
| VS-12 | Quantum simulation offered as physical device validation | Reject hardware claim. |
| VS-13 | Resource exhaustion produces silent truncation | Block resource safety gate. |
| VS-14 | Unauthorized telemetry discovered | Block security/privacy gate. |
| VS-15 | Historical artifact fails required migration | Block affected compatibility claim. |
| VS-16 | Required distribution notice missing | Block affected distribution. |
| VS-17 | Registry publication fails after GitHub succeeds | Record partial release; reconcile before retry. |
| VS-18 | Publication response lost | Read destination before any retry. |
| VS-19 | Published bytes differ from approved digest | Escalate incident; no unauthorized replacement. |
| VS-20 | Approval revoked during preparation | Stop before next unauthorized operation. |
| VS-21 | Required recovery test inconclusive | Block affected release eligibility. |
| VS-22 | New domain or additional target introduced | Extend applicable evidence matrix without arbitrary architectural ceiling. |

## 15. Completion reporting and limitations

Use the constitutional completion report fields: Assignment; Repository; Base commit; Components inspected; Files inspected; Applicable instructions; Files created; Files modified; Files deleted; Design contracts satisfied; Verification performed; Verification results; Unexecuted checks; Known limitations; Outstanding work; Commit; Pull request; Repository verification status. Include release candidate and artifact identities, actual authorization state, destination-specific publication results, verified operating conditions, residual risks and maintenance handoff. Identify not applicable fields explicitly. Never fabricate a commit, PR, release, signature, deployment or test result.

This proposed checklist was prepared from fresh scoped reads of AGENTS.md and `.github/workflows/release.yml` at the identified revision and relevant opening portions of five archive specifications. The local identifiers, table layout and scenario organization are proposed editorial decisions. Exhaustive repository inspection, independent review, executable checklist enforcement, live permissions, branch protection, CI execution, compilation, security scans, hardware tests, signing, publication and deployment were not performed. Static workflow findings remain unresolved; no source or workflow changes are authorized by this document. The cumulative archive is a local documentation candidate, not a remote commit, merged contribution or production release. Reconcile the current repository and approved instructions before importing it. The checklist sequence ends here; subsequent maintenance follows the governing maintenance and incident contracts rather than treating release as the end of engineering responsibility.
