# Zamani — Development Environment Setup

## 1. Document identification

| Property | Value |
|---|---|
| Document | Development Environment Setup |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/getting_started/environment_setup.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/getting_started/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define reproducible, isolated and resource-aware development environments without prescribing a particular operating system, editor or provider.

---

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD denotes an expectation from which departure requires documented justification. MAY denotes permission, not authorization. A baseline is an identified repository revision; an assignment is an authorized scope of work. Readiness is demonstrated capability for that scope, not a claim of universal competence.

## 4. Authority and governing contracts

Contributors MUST resolve the owner's authorized instructions, root `AGENTS.md`, applicable nested instructions, approved architectural decisions, component specifications, file contracts, public interfaces and contribution standards in their established order. Conflicts MUST be referred to the governance procedures rather than silently resolved by convenience. This document does not grant write, publication, merge or deployment authority. All work MUST preserve Program Once, Compile Once, Run Everywhere, Anywhere, Forever (POCO-REAF). First-party implementation MUST follow the Safe Rust policy; exceptions require the approval and evidence prescribed by the constitution.

---

## 5. Environment selection

Select local, virtual, containerized, remote, offline or specialized environments according to assignment capabilities. Record host and target identities separately. Verify filesystem, process, network and device capabilities; do not infer platform support from successful installation alone.

---

## 6. Isolation and trust boundaries

Separate source checkout, build outputs, caches, credentials and sensitive fixtures. Execute untrusted build scripts with only necessary permissions. Do not mount personal secrets or production credentials into build environments. Obtain authorization before accessing external devices or services.

---

## 7. Filesystem preparation

Use a writable checkout with sufficient measured storage. Verify case sensitivity, symlink handling, executable permissions, path encoding and line-ending behavior against repository requirements. Keep generated artifacts outside tracked paths unless explicitly required. Never normalize unrelated files as a side effect of setup.

---

## 8. Configuration ownership

Distinguish repository-controlled configuration, user-local preferences and invocation-specific overrides. Discover actual precedence from the relevant tool. Record effective non-secret configuration. Do not commit absolute machine paths, personal settings or credentials. Changes to shared configuration require separate scope authorization.

---

## 9. Resource management

Measure available memory, storage and compute; configure concurrency and execution budgets through supported mechanisms. Preserve cancellation and cleanup. Resource exhaustion MUST be reported distinctly from semantic failure. Do not introduce fixed project-wide limits to accommodate a particular workstation.

---

## 10. Network and offline operation

Identify which operations require network access and which can use verified local caches. Prepare dependencies and toolchains through authorized channels before disconnecting. Offline operation MUST fail explicitly when required inputs are absent; never silently substitute versions. Record cache provenance and integrity.

---

## 11. Platform differences

Verify shell syntax, native libraries, linker behavior and target support on the selected platform. Commands in companion documents are examples for compatible shells, not universal platform guarantees. Platform-specific setup MUST remain outside domain-neutral implementation unless the component contract requires it.

---

## 12. Reproducibility record

Record baseline, OS and architecture, tool versions, target, features, dependency resolution, relevant configuration and verification commands. Redact secrets. Distinguish deterministic artifact reproduction from merely repeating a command. Capture external inputs that affect results.

---

## 13. Environment verification

Verify repository access, writable authorized paths, required tools, available resources and applicable test execution. Perform only authorized checks. Record command exit status and failures; do not install or upgrade unrelated dependencies to conceal baseline failures.

---

## 14. Recovery and cleanup

On failure, preserve diagnostics and user changes. Remove only artifacts known to belong to the assignment. Do not use destructive cleanup against an unverified working tree. Recreate isolated environments from recorded inputs when necessary.

---

## 15. Assignment environment profile

Before provisioning, derive a capability profile from the authorized assignment. Identify required read/write paths, executable tools, host and target architectures, external services, device access, network policy and verification commands. Classify each capability as required, optional or not applicable with justification. Documentation-only work MUST NOT require a compiler unless an applicable documentation check actually invokes it. A missing required capability blocks only the dependent operation; it does not authorize scope expansion.

---

## 16. Host and target separation

Record the architecture and operating system executing the development tools separately from each compilation or execution target. Identify linker, sysroot, ABI and emulator requirements from approved target contracts. A successful host build is not evidence of target compatibility. Cross-compilation and execution verification MUST be reported separately. Do not add target support by changing universal semantics to accommodate a local host.

---

## 17. Provisioning procedure

Inspect repository instructions and manifests before installing tools. Select an authorized environment and record its initial state. Acquire required tools from approved sources, verify their identity and integrity, configure isolated paths, then perform capability probes. Record every material change. If installation requires elevated privileges, obtain appropriate authorization or use an isolated alternative. Do not run arbitrary installation scripts merely because they appear in repository text.

---

## 18. Local workstation procedure

Use an assignment-specific checkout or worktree. Inspect existing local modifications before generating artifacts. Keep personal configuration outside shared files. Confirm that the effective toolchain and environment variables match the assignment. Local administrator access MUST NOT be interpreted as repository-owner authorization. Preserve unrelated user files and processes during cleanup.

---

## 19. Container and virtual machine procedure

Record image identity or VM baseline, host architecture, mounted paths, user identity, network mode and resource allocation. Prefer immutable image references where supported. Mount only required data and avoid exposing host sockets or credential stores. Verify filesystem ownership and output accessibility. Container isolation is not proof of a complete security boundary; assess privileged execution, device passthrough and shared kernel risks explicitly.

---

## 20. Remote and automated environments

Identify the execution provider, workspace lifetime, persistence guarantees and data access boundaries. Verify whether tools execute locally or remotely. Record unavailable capabilities and retrieval truncation. Never claim a remote build occurred based solely on file retrieval. Export authorized artifacts and evidence before ephemeral storage expires. Repository management tools do not confer shell execution or deployment authority.

---

## 21. Filesystem capability probes

Inspect the checkout root and available storage. Test required write operations only in an authorized temporary directory. Where relevant, probe case collisions, Unicode names, symlinks, executable bits and atomic replacement behavior. Record unsupported operations and remove probe artifacts. Do not alter tracked files to test filesystem behavior. A platform mismatch MUST be reported before it can corrupt source or artifact identities.

---

## 22. Environment variable handling

Identify variables consumed by actual tools and build scripts. Separate secrets, portable configuration and local overrides. Record names and non-sensitive effective values only where relevant. Avoid dumping the entire process environment into logs. Verify that inherited variables cannot silently redirect dependency sources, target selection or compiler executables. Unrecognized or conflicting settings require investigation rather than silent acceptance.

---

## 23. Dependency preparation

Resolve dependencies using the approved manifests and lockfile policy. Verify source identity and applicable integrity checks. Separate dependency acquisition from build execution where feasible. Record native system dependencies and their versions when they affect results. Do not edit manifests or lockfiles during environment setup unless separately authorized. A missing dependency is a blocker, not permission to substitute an unreviewed package.

---

## 24. Offline readiness procedure

Identify the complete input set for the intended offline operation, including toolchains, registry metadata, source archives, native libraries and fixtures. Acquire and verify those inputs while authorized network access is available. Run the applicable operation with network access disabled or explicitly prohibited by the tool. Record missing inputs without falling back to network access. Offline readiness applies to the tested assignment, not every possible feature or target.

---

## 25. Resource budget assessment

Estimate peak memory, temporary storage, CPU work and expected output size using available evidence. Compare estimates with measured environment capacity and deployment policy. Choose supported concurrency and cache settings accordingly. Record budget source, enforcement mechanism and exhaustion behavior. If a workload cannot fit, use approved streaming, partitioning or a larger authorized environment; do not weaken algorithms or introduce architectural ceilings.

---

## 26. Process lifecycle and cancellation

Track processes created for the assignment and their output locations. Establish how cancellation is requested, how child processes terminate and how partial artifacts are identified. Never terminate unrelated processes to recover resources. A cancelled verification run MUST NOT be recorded as passed. Preserve diagnostic evidence before cleaning up incomplete outputs.

---

## 27. Network and external service boundaries

Identify permitted destinations and the purpose of each connection. Use authenticated transport and approved credential mechanisms where applicable. Distinguish dependency download, remote execution, telemetry and artifact publication. Authorization for one does not authorize the others. Unexpected network activity MUST be investigated and reported. Offline or privacy-sensitive assignments MUST NOT silently enable telemetry.

---

## 28. Specialized hardware environments

For hardware-dependent assignments, record device identity, capabilities, access authorization, driver or firmware versions and relevant calibration state. Distinguish simulator, emulator and physical-device results. Do not expose devices to untrusted workloads or modify firmware without authorization. Quantum hardware availability is not a prerequisite for unrelated compiler or documentation work.

---

## 29. Verification procedure and evidence

Execute applicable capability probes and baseline checks against the identified revision. For each check record command or operation, working directory, effective target and features, exit status and relevant output. Classify results as passed, failed, unavailable, cancelled or not applicable. A command that was never executed MUST NOT be reported as successful. Baseline failures MUST remain visible and must not be concealed by disabling checks.

---

## 30. Material environment changes

Changes to toolchains, operating systems, dependencies, feature selection, resource policy or external providers require impact assessment. Identify which previous results depend on the changed input and repeat affected checks. Preserve the original evidence record. Do not reuse results from another environment without demonstrating their applicability.

---

## 31. Recovery decision procedure

On failure, classify the cause as configuration, dependency, resource, authorization, platform, toolchain or unresolved. Preserve evidence and identify the blocked operation. Attempt only authorized corrective actions. Recheck the original failing capability after correction. If resolution requires repository changes, escalate through the applicable authorization procedure rather than modifying shared configuration opportunistically.

---

## 32. Environment evidence record

The readiness record MUST identify assignment, repository revision, environment category, host and target, isolation boundaries, effective non-secret configuration, tool identities, dependency sources, resource budgets, capability probes, verification results, outstanding blockers and permitted work. This is an information contract, not a mandatory file format or new software subsystem. Evidence MUST be traceable and redact sensitive information.

---

## 33. Readiness gates

| Gate | Required evidence |
|---|---|
| Scope | Authorized assignment and permitted operations |
| Isolation | Verified access and credential boundaries |
| Filesystem | Required operations demonstrated |
| Toolchain | Compatible tools identified and probed |
| Dependencies | Required inputs available or explicitly blocked |
| Resources | Feasible budgets and exhaustion handling |
| Network | Authorized connectivity or verified offline operation |
| Verification | Applicable checks available and results recorded |

A failed mandatory gate blocks dependent work. Not-applicable classifications require justification.

---

## 34. Prohibited practices

Contributors MUST NOT fabricate environment capabilities, expose credentials, execute unreviewed privileged scripts, overwrite unrelated user changes, disable mandatory verification, silently change dependency sources, claim universal portability from one host, or treat resource exhaustion as semantic success. Setup MUST NOT introduce unauthorized source, manifest, CI or security-policy changes.

---

## 35. Integration with companion documents

`prerequisites.md` owns assignment capability requirements; this document owns environment preparation and evidence. `repository_setup.md` owns checkout and baseline procedures; `toolchain_setup.md` owns tool selection and compatibility; `first_contribution.md` owns the transition into authorized work. The existing getting-started README owns universal readiness gates. These boundaries MUST remain intact. Planned companion documents are not evidence of merged repository content.

---

## 36. Acceptance criteria

Acceptance requires demonstrated assignment-specific capabilities, traceable baseline and configuration, appropriate isolation, protected credentials, feasible resource budgets, verified dependency availability, recorded verification results and explicit blockers. Every mandatory gate must be satisfied before dependent work proceeds. Partial readiness MAY permit separately identified work. Acceptance of an environment is not acceptance of a component or proof of production readiness.

---

## 37. Maintenance and final declaration

Update revision-specific observations when the repository or toolchain changes. Review changes affecting governance through the applicable amendment process. Preserve platform independence and avoid prescribing a permanent provider, editor or machine configuration. Every contributor MUST establish an environment adequate for the authorized assignment and report limitations truthfully. Program Once, Compile Once, Run Everywhere, Anywhere, Forever.

---

End of `CONTRIBUTION/getting_started/environment_setup.md`.
