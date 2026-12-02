# Zamani — Toolchain Setup

## 1. Document identification

| Property | Value |
|---|---|
| Document | Toolchain Setup |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/getting_started/toolchain_setup.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/getting_started/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Define selection, installation, configuration and verification of compatible development toolchains, without imposing unnecessary platform or vendor dependencies.

---

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD denotes an expectation from which departure requires documented justification. MAY denotes permission, not authorization. A baseline is an identified repository revision; an assignment is an authorized scope of work. Readiness is demonstrated capability for that scope, not a claim of universal competence.

## 4. Authority and governing contracts

Contributors MUST resolve the owner's authorized instructions, root `AGENTS.md`, applicable nested instructions, approved architectural decisions, component specifications, file contracts, public interfaces and contribution standards in their established order. Conflicts MUST be referred to the governance procedures rather than silently resolved by convenience. This document does not grant write, publication, merge or deployment authority. All work MUST preserve Program Once, Compile Once, Run Everywhere, Anywhere, Forever (POCO-REAF). First-party implementation MUST follow the Safe Rust policy; exceptions require the approval and evidence prescribed by the constitution.

---

## 5. Responsibility and non-responsibilities

This document owns toolchain selection, provisioning, compatibility assessment and evidence. `environment_setup.md` owns environment isolation and provisioning; `repository_setup.md` owns baseline and working-tree integrity. Component designs own compiler semantics and generation contracts. This document MUST NOT authorize dependency changes, source generation, deployment or changes to CI policy. A toolchain readiness result is assignment-specific and MUST NOT be interpreted as production readiness.

---

## 6. Repository baseline and observed manifest

At commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, the retrieved root `Cargo.toml` declares package `zamani` version `0.1.0`, edition `2021`, minimum Rust version `1.97`, library `zamani_compiler` at `src/lib.rs`, and binary `zamani` at `src/main.rs`. The `zamani-lsp` and `zamani-pkg` targets require `lsp` and `buildsystem` respectively. The declared features are `default`, `lsp`, `buildsystem`, `full`, and `omniversal`, with empty feature arrays. The manifest has no workspace declaration. These are observations of declarations, not evidence that targets compile or that Rust 1.97 is installed or obtainable. Revalidate at the actual assignment baseline. No Danga workspace membership is inferred.

---

## 7. Toolchain discovery procedure

Before installing anything, identify the authorized assignment and baseline. Inspect applicable Cargo manifests, toolchain override files, Cargo configuration, lockfiles, build scripts, generator instructions and CI workflows where present. Record each inspected path and revision. Resolve minimum supported versions separately from exact reproducibility pins. If sources disagree, report the conflict under governance procedures. Missing or inaccessible files MUST remain explicit evidence gaps.

---

## 8. Assignment-specific tool inventory

Documentation requires repository access, text editing and applicable documentation validation. Rust implementation requires compatible compiler, Cargo and applicable lint/test tools. Grammar generation requires the approved generator and runtime compatibility contract. Cross-target work requires the target toolchain and verification environment. Hardware work requires authorized device interfaces. Do not install unrelated tools simply because another component uses them. For each tool record purpose, required version or compatibility range, source, host support, installation authority and verification method.

---

## 9. Rust selection and installation

Use an approved Rust distribution. Where rustup is available, inspect `rustup show`, `rustc -Vv`, and `cargo -V`. Compare the effective compiler with the manifest minimum and any actual pin. Install a compatible toolchain only within authorized environment scope. A missing required version is a blocker, not permission to lower the manifest minimum. Alternative distribution methods MAY be used if equivalent compatibility and provenance are demonstrated. Record the actual compiler commit and host triple.

---

## 10. Toolchain overrides and precedence

Inspect directory overrides, environment variables, explicit command-line selections and repository toolchain files before interpreting version output. Run version checks from the actual package working directory. A shell-wide version report may differ from the effective component toolchain. Do not create persistent overrides affecting unrelated projects without authorization. Record temporary overrides and remove them when the assignment ends unless retention is approved.

---

## 11. Cargo manifest and package selection

Use `cargo metadata --format-version 1 --no-deps` where available to inspect package targets without assuming workspace membership. Select `--manifest-path` for independent crates when appropriate. Record the selected package, target kind and feature set. Metadata success does not prove compilation. Do not alter manifests to make metadata or builds succeed during documentation-only work.

---

## 12. Feature selection and compatibility

Discover feature requirements from manifests and approved component contracts. At the observed root baseline, `cargo check --features lsp --bin zamani-lsp` and `cargo check --features buildsystem --bin zamani-pkg` are candidate commands derived from declarations, not verified successful commands. Check target paths and workflow requirements first. Do not equate `full` or `omniversal` with implemented capabilities. Do not assume `--all-features` is sufficient or compatible for every component. Record default, minimal and relevant combined feature configurations.

---

## 13. Dependency locks and source integrity

Inspect the applicable lockfile and dependency source configuration. Use `--locked` when the assignment requires an existing valid lockfile. A lock mismatch MUST be reported; do not regenerate it without authorization. Verify registry, Git and path dependencies against approved sources. A local path dependency must resolve to the intended revision or approved working tree. Preserve dependency checksums and record any approved source replacement. Do not bypass certificate or integrity failures.

---

## 14. Cargo configuration and secrets

Inspect effective Cargo configuration, including applicable ancestor and user configuration, without exposing credentials. Distinguish build target, linker, registry, proxy and cache configuration from Zamani language project configuration. Prefer portable repository-relative configuration. Keep tokens and private registry credentials in approved credential mechanisms. Redact secrets from logs and evidence; never copy credential files into contribution archives.

---

## 15. Host compatibility

Identify operating system, host architecture, filesystem behavior, process execution support and native prerequisites. Validate actual tools on the host rather than declaring support based on platform names. Document case sensitivity, executable permissions and path handling when relevant. Host-specific adaptations MUST remain outside universal semantics unless an approved interface requires them.

---

## 16. Target and cross-compilation

Distinguish host triple, target triple, target standard library, linker, sysroot and execution environment. Discover installed and supported targets using the selected distribution. Validate target availability before provisioning. Select target-specific configuration explicitly and record it. Cross-compilation success proves artifact generation only; runtime behavior requires authorized target execution or justified emulation. Report untested targets without claiming universal support.

---

## 17. Formatting tools

Inspect repository formatting configuration and CI requirements. Verify rustfmt availability and version. `cargo fmt --all -- --check` is a candidate non-mutating check when applicable to the selected manifest. Formatting a file is a write operation and MUST stay within authorized scope. Do not format unrelated files or generated outputs merely to obtain a clean check. Record baseline formatting failures separately.

---

## 18. Linting tools

Inspect lint configuration and workflow commands. Verify Clippy availability. `cargo clippy --all-targets -- -D warnings` is a candidate command only where consistent with the actual policy and feature selection. Record diagnostics, target and exit status. Do not add blanket lint allowances or remove checks to conceal failures. Existing failures must be distinguished from regressions.

---

## 19. Compilation checks

Choose `cargo check` for applicable type and dependency checks, `cargo build` for artifact generation and the required profile for the assignment. Add actual manifest, feature and target arguments. Record whether build scripts execute and whether their execution is authorized. A successful check does not prove linking or execution; a successful build does not prove semantic correctness. Preserve compiler diagnostics and identify baseline failures.

---

## 20. Testing and documentation tools

Discover unit, integration, documentation and component-specific test targets. Use `cargo test` and `cargo doc` only with appropriate package and feature selection. Documentation-only work may require Markdown validation rather than Rust execution. Distinguish tests discovered, tests executed, tests passed, tests failed and tests skipped. Do not present a filtered test run as complete coverage.

---

## 21. Grammar and generated source tooling

The observed root manifest declares `antlr-rust = "0.3.0-beta"`; this does not identify the generator executable or prove generator compatibility. Inspect authoritative grammar files, generation scripts and version contracts before running generation. Record generator provenance, runtime version, input digests and output paths. Regenerate in an isolated authorized directory and compare outputs. Never hand-edit generated artifacts intended for regeneration or introduce a generator dependency without approval.

---

## 22. Danga toolchain boundaries

Inspect the actual Danga crate manifest, instructions and implemented command interfaces before selecting Danga tooling. Planned commands are not operational capabilities. Keep Cargo bootstrapping requirements distinct from Danga package and build semantics. Do not require Danga to build itself unless the approved bootstrap architecture establishes that dependency. Record bootstrap stage and tool provenance where applicable.

---

## 23. Specialized computational toolchains

Quantum, HDL, analog, accelerator and distributed components may require specialized simulators, SDKs, compilers or hardware interfaces. Derive requirements from approved component contracts and actual capabilities. Vendor tools MUST NOT become universal prerequisites. Hardware access, provider credentials and paid execution require separate authorization. Record supported formats, versions, device capabilities and unavailable verification paths.

---

## 24. Safe Rust and external interfaces

First-party implementation MUST follow the root Safe Rust policy. Toolchain setup MUST NOT disable safety enforcement or introduce unauthorized FFI. Inspect dependencies and generated code for relevant unsafe boundaries according to security review requirements. Compiler success is not proof of memory safety across external interfaces. Any exception requires the owner-approved safety contract and evidence prescribed by `AGENTS.md`.

---

## 25. Toolchain provenance and supply chain

Obtain tools from approved distribution channels. Verify signatures or checksums where supplied and retain version and source evidence. Treat installation scripts, build scripts and plugins as executable code requiring trust assessment. Do not execute unreviewed downloads or grant elevated privileges unnecessarily. If verification is unavailable, document the risk and seek authorized resolution before relying on the tool.

---

## 26. Offline preparation

Identify all required compiler components, target libraries, dependency archives, generator inputs and verification fixtures before disconnecting. Verify cached artifacts and their provenance. Where appropriate use Cargo offline mode with the applicable lock policy. Offline mode MUST NOT silently substitute dependencies or imply that missing artifacts are available. Record the exact missing input and affected operation when offline preparation fails.

---

## 27. Resource budgets and cancellation

Estimate disk, memory, CPU, network and execution requirements from the selected workload and environment. Configure concurrency and time budgets using supported mechanisms. Do not impose arbitrary universal hardware or worker limits. Distinguish cancellation from failure and success. Preserve diagnostic evidence and identify incomplete artifacts after interruption. Clean only authorized temporary outputs; never delete shared caches indiscriminately.

---

## 28. Reproducibility and artifact evidence

Record repository revision, effective tool versions, host and target, feature set, lockfile digest where applicable, commands, relevant sanitized configuration and artifact digests. Separate deterministic output requirements from environment-dependent outputs. Where reproducibility is required, repeat in an equivalent isolated environment and compare according to the approved artifact contract. Explain differences rather than silently normalizing them away.

---

## 29. Baseline verification and regression isolation

Before changing implementation, run applicable baseline checks where authorized and feasible. Record the baseline result independently from post-change checks. If baseline fails, identify the affected target and diagnostics; do not attribute failure to new changes without evidence. Missing baseline execution MUST remain explicit. Re-run affected checks after changes to toolchain, dependencies, configuration or target.

---

## 30. Readiness states and blockers

Classify each required tool as unassessed, available-unverified, compatible-verified, incompatible, unavailable or not applicable with justification. A mandatory unavailable or incompatible tool blocks only work depending on it. Documentation may proceed when its own gates pass. Report blocked operation, requirement source, observed result, impact and authorized remediation. Never fabricate execution results.

---

## 31. Evidence record

Maintain an assignment-specific record containing baseline commit, inspected requirement paths, tool name, required compatibility, observed version, provenance, host, target, feature set, command, exit status, sanitized diagnostic reference, resource policy and readiness decision. This is a conceptual record, not a mandatory new serialization format. Unknown fields MUST remain unknown; unexecuted commands MUST be marked not run.

---

## 32. Change management and recovery

Toolchain upgrades, overrides, source replacements and target changes require scope review. Record prior configuration and restoration procedure before material changes. Revalidate affected checks after a change. Do not roll back unrelated user configuration or delete unrelated files. Escalate unresolved compatibility conflicts through governance rather than modifying requirements to fit the environment.

---

## 33. Prohibited practices

Forbidden practices include invented version pins, unsupported claims of tool availability, unauthorized installation or privilege escalation, silent lockfile changes, disabled integrity checks, fabricated build results, unapproved generator execution, leaked credentials, arbitrary resource ceilings and claims of universal portability from a single host build. Documentation-only assignments MUST NOT modify executable implementation, manifests or CI workflows.

---

## 34. Acceptance gates

Toolchain readiness requires verified assignment scope, identified baseline, inspected applicable requirements, compatible required tools, approved provenance, explicit target and feature selection, dependency availability, appropriate resource policy, documented verification plan and resolved mandatory blockers. Each gate requires evidence or justified non-applicability. A gate cannot pass merely because this document describes a procedure. Repository-wide review remains necessary before handbook approval.

---

## 35. Integration and maintenance

Integrate with `prerequisites.md`, `environment_setup.md`, `repository_setup.md` and `first_contribution.md`. Follow root `AGENTS.md` and the existing getting-started README. Planned handbook sections for dependencies, CI/CD, security and verification provide specialized procedures once their existence and approval are verified. Update revision-specific observations when manifests change; do not silently amend governance. Preserve POCO-REAF without claiming unsupported execution.

---

## 36. Final normative declaration

Every contributor MUST establish the actual toolchain capabilities necessary for the authorized assignment. Tool installation, compilation and test execution are distinct evidence categories. No toolchain convenience justifies weakening correctness, security, authorization or compatibility. Program Once, Compile Once, Run Everywhere, Anywhere, Forever remains the architectural objective.

End of `CONTRIBUTION/getting_started/toolchain_setup.md`.

---

