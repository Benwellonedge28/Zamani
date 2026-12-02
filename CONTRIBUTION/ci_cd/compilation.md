# Zamani Compilation Standards

## 1. Document identity

| Property | Value |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/ci_cd/compilation.md |
| Authority | AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | Current and future packages, build targets, profiles, features and compilation evidence |

## 2. Purpose and ownership

Compilation verification MUST establish that the selected source revision can be checked and built under its declared configuration. This document owns build discovery, execution, output validation and compilation evidence. Formatting and linting own their respective checks; testing owns behavioral verification; feature_matrix.md owns matrix selection; security_checks.md owns security checks; release_pipeline.md owns publication; docker.md owns container-specific verification; dependency documents own resolution and admission. The compiler architecture owns Zamani language semantics, ZUIR and downstream lowering; this contribution procedure does not redefine those contracts. MUST, SHOULD and MAY inherit AGENTS.md meanings. A successful Rust build is not proof that Zamani programs execute correctly or that every target is supported.

## 3. Repository reconciliation

AGENTS.md sections 64–66 prohibit suppressing errors, removing verification and misrepresenting skipped checks. Section 65 includes cargo check --all-targets and cargo build --release where applicable. Cargo.toml declares edition 2021, rust-version 1.97, library zamani_compiler, binary zamani, and feature-gated binaries zamani-lsp (lsp) and zamani-pkg (buildsystem). Default features are empty; full and omniversal are declared but their names do not establish implemented functionality. No explicit workspace table was observed. The root rust-toolchain.toml selects channel 1.97; CI selects moving stable, beta and nightly. The root .cargo/config.toml lookup returned file_missing; other configuration locations remain possible.

CI builds debug and release across its OS/toolchain matrix and separately builds the library for wasm32-unknown-unknown. Docker preflight builds default, LSP and buildsystem release binaries. Release targets include x86_64 and aarch64 Linux GNU, x86_64 and aarch64 macOS, and x86_64 Windows MSVC. These are configured jobs, not verified support claims. The inspected build commands do not consistently require --locked. The CI aggregate gate explicitly checks fmt and test but not wasm. Release packaging can fall back to an rlib or tolerate missing outputs, and stripping can tolerate failure. Record these gaps and seek authorized remediation; do not change workflows under this document-only assignment. No build was executed.

## 4. Discovery and authority

Before execution identify the exact candidate commit, dirty state, authorized scope, nested AGENTS, manifests, lockfiles, toolchain and Cargo configuration, environment overrides, build scripts, generators, native linkers, SDKs and applicable workflows. Discover actual package membership and target kinds using manifests and approved cargo metadata --locked --format-version 1; do not assume crates/ implies workspace membership. Inspect legacy .cargo/config as well as config.toml, parent and Cargo home configuration and explicit command-line overrides. Resolve contradictory policies through governance; do not select the least restrictive policy. Record host and target separately, including target specification identity for custom targets. Do not expose secrets in captured configuration.

## 5. Build matrix and commands

Select the constitutional baseline and actual applicable workflow commands, recording differences. Example root checks (subject to actual configuration and approved lockfile policy):

```sh
cargo check --locked --all-targets
cargo build --locked
cargo build --locked --release
cargo build --locked --release --features lsp --bin zamani-lsp
cargo build --locked --release --features buildsystem --bin zamani-pkg
cargo build --locked --target wasm32-unknown-unknown --release --lib
```

These are proposed verification commands, not executed results. Use --manifest-path for independent packages and --workspace only where membership is established. --all-targets covers Cargo target kinds, not all target triples or all features. Check default, no-default, individual and supported combined features according to feature management and feature_matrix.md. Do not blindly require --all-features when combinations are explicitly incompatible; verify intended rejection. Check and build are distinct: check does not establish successful final linking. Debug, release and approved custom profiles require separate evidence when their behavior or artifact contracts differ. Include host-side build scripts and procedural macros in coverage analysis. A moving toolchain job supplements, not replaces, the declared minimum toolchain check.

## 6. Execution procedure

1. Establish revision, clean or explicitly recorded dirty state, task scope and approved environment; preserve user changes.
2. Record rustc --version --verbose, cargo --version, active toolchain, target, linker and relevant SDK versions; record effective flags and profile.
3. Resolve approved dependencies and generated inputs, recording manifest and lockfile digests. Missing offline inputs block execution rather than silently enabling network access.
4. Run each selected check and build in an isolated environment appropriate to the trust level of build scripts, macros and external tools. Capture command, working directory, timestamps, exit status and diagnostics.
5. Validate expected outputs using Cargo artifact messages where appropriate, then inspect artifact type, target, identity and digest. Reject missing or substituted outputs.
6. Diagnose failures at their root cause, correct only authorized files, review the diff and rerun affected checks. Reconcile evidence against the final candidate revision.
7. Report every matrix cell, including failed, cancelled, blocked, skipped and unexecuted cells. Never convert an incomplete run into a pass.

## 7. Toolchain and dependency reproducibility

Use the approved toolchain and record exact resolved versions, not only channel aliases. Reconcile minimum supported Rust with CI's moving channels and dependency requirements. Use locked resolution for verification where an authoritative lockfile exists; unexpected lockfile changes require separate authorization. Use --offline with prepared inputs or --frozen where both locked and offline behavior are required. These flags do not sandbox build scripts or other subprocesses; enforce network policy independently. Record source identities, generator versions, native dependencies, environment inputs and build flags. Distinguish reproducible dependency resolution, repeatable build success and byte-identical artifacts; each stronger claim requires separate evidence. Cache keys MUST account for relevant toolchain, target, profile, feature and input identity, or validate restored outputs before use. Cache hits are not verification results.

## 8. Cross-compilation and portability

Distinguish build host, compiler host, artifact target and execution environment. Discover target availability and required linkers, sysroots, SDKs and native dependencies from authoritative configuration. Validate target-specific cfg paths, ABI, architecture, endianness and required capabilities. A cross-built binary is not evidence of successful execution; use authorized target hardware, emulation or simulation where required and report the distinction. A WASM library build does not establish browser, WASI or native executable support. Never substitute a host build for a required target build. Unsupported targets require explicit diagnostics or documented exclusion; future targets are admitted through extensible capability contracts, not a permanently closed list.

## 9. Generated code and integration boundaries

Identify generator-owned files and authoritative inputs, including grammar and parser generation contracts. Verify generation reproducibility and source provenance before compiling generated outputs. Correct generator defects at their owner rather than hand-editing outputs to hide errors. Preserve canonical AST, ZUIR, domain IR and backend boundaries. Build success cannot justify duplicate semantic authorities, placeholder modules, fake provider responses or bypassed verification. Danga's build orchestration must respect Cargo's actual package contracts and must not invent a competing Rust dependency resolver for these checks. External toolchains and generated artifacts require explicit identity, trust and compatibility evidence.

## 10. Safety, resources and scalability

Safe Rust remains binding across all first-party crate roots, binaries, tests, build scripts and feature combinations within constitutional scope. Compiler flags, cfg gates and profile overrides MUST NOT bypass safety or semantic validation. Review external unsafe exposure through dependency and security procedures. Resource budgets for CI workers, memory, storage, parallelism and timeouts MUST be derived from execution policy and available resources; they are not Zamani architectural ceilings. Report exhaustion, cancellation and infrastructure failures distinctly from compiler defects. Do not hardcode universal limits on qubits, processors, accelerators, tensor dimensions, distributed participants or future targets. POCO-REAF requires portable semantic contracts, not an unsupported promise that one native binary executes on every machine.

## 11. Diagnostics and failure handling

Preserve original compiler diagnostics, exit codes and relevant source locations. Classify failures as source/type/borrow errors, configuration, feature mismatch, dependency resolution, generator failure, linker/ABI, target availability, resource exhaustion, cancellation, toolchain incompatibility or infrastructure. Assign ownership and remediation; do not add unconditional success, suppress errors, disable targets, weaken tests or silently change profiles. A pipeline through tee or another command must preserve the build command's failure status. Retry only transient failures under approved policy, retaining earlier attempts. Escalate out-of-scope defects. Do not claim a passing aggregate gate establishes individual success when workflow conditions mask failures.

## 12. Artifact and evidence contract

For each build record candidate revision and dirty state, manifest/lockfile identity, command and working directory, toolchain and host/target, features and profile, relevant configuration, dependency/generator provenance, runner identity, start/end, exit status, diagnostics, expected outputs, actual artifact paths/types/digests and disposition. Record evidence storage and access policy; redact credentials without hiding material errors. A required executable must exist, be nonempty and match its expected target and kind; an rlib is not a substitute. Record stripping/signing/packaging as separate transformations with input/output identity. Required cells pass only with successful execution and validated outputs where applicable. A check-only cell has no executable-output requirement. Evidence from another revision is stale unless an approved equivalence procedure establishes applicability. Release and security owners consume this evidence but retain their own independent gates.

## 13. Acceptance criteria

- C01 Exact candidate revision and dirty state recorded.
- C02 Applicable AGENTS and nested policy discovered.
- C03 Actual manifests and package membership identified.
- C04 Effective toolchain and compiler versions recorded.
- C05 Host and target distinguished.
- C06 Effective build flags and profiles recorded.
- C07 Applicable workflow commands reconciled.
- C08 Constitutional check and build baseline covered or explicitly blocked.
- C09 Required lockfile identity preserved.
- C10 Offline input availability and network policy recorded.
- C11 Untrusted build execution isolated appropriately.
- C12 Default and no-default coverage distinguished.
- C13 Supported optional feature cells covered.
- C14 Unsupported combinations explicitly diagnosed.
- C15 Check-only and linked-build evidence distinguished.
- C16 Debug and release coverage recorded separately.
- C17 Host-side build tools and macros considered.
- C18 Cross-target linker and SDK identity recorded.
- C19 Cross-build and target execution claims separated.
- C20 Generated inputs have authoritative provenance.
- C21 Safe Rust and semantic invariants preserved.
- C22 Resource exhaustion and cancellation classified accurately.
- C23 Original exit status and diagnostics retained.
- C24 Required artifacts validated by type, target and digest.
- C25 Missing outputs and substituted artifacts rejected.
- C26 Final revision evidence reconciled after changes.
- C27 All incomplete cells disclosed; no fabricated pass.
- C28 No unauthorized source, workflow, dependency or policy changes.

## 14. Verification scenarios

| ID | Scenario | Expected outcome |
|---|---|---|
| V01 | Default check succeeds | Check pass only; no link claim |
| V02 | Check passes but linker fails | Build fails with linker evidence |
| V03 | Release build succeeds | Expected artifact validated |
| V04 | LSP binary omitted without lsp | Not covered; no LSP support claim |
| V05 | LSP feature build fails | Required cell fails |
| V06 | Unsupported feature combination | Explicit rejection verified |
| V07 | Workspace flag on standalone package | Configuration corrected, no invented membership |
| V08 | Lockfile requires update | Locked check fails; authorization sought |
| V09 | Offline cache missing dependency | Blocked; no silent network fallback |
| V10 | Build script attempts prohibited network | Isolation blocks and reports violation |
| V11 | Moving stable differs from pinned toolchain | Both identities recorded; no equivalence assumed |
| V12 | Minimum toolchain fails | Compatibility gap reported |
| V13 | WASM library compiles | Library build claim only |
| V14 | Cross linker absent | Blocked target cell |
| V15 | Host binary mislabeled as target | Artifact rejected |
| V16 | Expected executable replaced by rlib | Artifact rejected |
| V17 | Generator output stale | Regeneration discrepancy reported |
| V18 | Feature introduces forbidden unsafe | Safety gate fails |
| V19 | Runner exhausts memory | Resource failure, not architectural limit |
| V20 | Build cancelled by newer revision | Cancelled, not pass |
| V21 | Pipeline masks compiler exit | Evidence invalid; gate fails |
| V22 | Source changes after passing build | Revalidate affected final-revision cells |

## 15. Limitations and approval

This draft is based on scoped static inspection of AGENTS.md, Cargo.toml, rust-toolchain.toml and CI, Docker and release workflows at the recorded revision, plus a missing root .cargo/config.toml lookup. Nested manifests/configurations, every source file, runner history, branch protection and installed toolchains were not exhaustively inspected. No Cargo check, build, cross-build, executable test, security scan or reproducibility experiment was run. Proposed evidence fields, artifact checks and matrix procedures require approval; they do not authorize workflow remediation or change existing constitutional requirements. Reconcile the current repository before implementation. No claim of production readiness follows from this document.
