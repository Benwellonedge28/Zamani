# Reproducibility

Status: Proposed normative contribution standard

## 1. Purpose

Make package resolution and build outputs independently verifiable.

## 2. Governing authority

Root AGENTS.md, applicable nested instructions and approved Danga designs govern this document. Resolve conflicts before implementation. This document does not authorize new source paths or claim existing functionality.

## 3. Inputs

Record resolved dependency identities and digests, toolchain identity, target, configuration, relevant environment and build plan version. Declare external inputs rather than assuming the host environment is stable.

## 4. Execution

Normalize ordering and metadata where semantics permit. Control timestamps, randomness and locale through documented inputs. Network access and undeclared host dependencies must be excluded or recorded as reproducibility limitations.

## 5. Evidence

Distinguish repeatable resolution, equivalent behavior and byte-identical artifacts. Compare independent clean builds using the declared equivalence relation. Report differences and unsupported targets explicitly.

## 6. Safety and resources

First-party implementation MUST use Safe Rust unless an explicitly approved audited exception applies. Fallible operations MUST return structured errors. Operational budgets MUST derive from configuration, capabilities or policy; justified representation and protocol bounds MUST be documented. Cancellation MUST preserve consistent state.

## 7. Integration and implementation order

Before implementation, identify actual owning files, canonical types, imports, consumers, error contracts and compatibility obligations. Establish independent identities and interfaces before dependent services and adapters. Each nontrivial file requires an approved file-level contract and integration tests. Do not modify manifests, source or CI during documentation-only work.

## 8. Acceptance criteria

Independent builds with identical declared inputs meet the stated reproducibility class or produce a documented mismatch. Record the inspected commit, exact tests, results and unresolved limitations. Unsupported behavior MUST NOT be represented as success.

## 9. Authority and integration register

Repository evidence: commit `86953f4af2459c3a3ebc598397e77fa47938c9af`, root AGENTS sections 54–57, Danga master design sections 7, 8, 12 and detailed core identity target/toolchain specifications revision 0.2. The master tree is proposed, not an implemented module inventory. The following contracts refine sections 1–8 and require approval before implementation.

| Planned owner under crates/danga/src | Required responsibility | Forbidden ownership |
|---|---|---|
| reproducibility/model/recipe.rs | Versioned reconstruction recipe | Compiler semantics |
| reproducibility/model/input.rs | Declared material references and completeness | Package resolution |
| reproducibility/model/evidence.rs | Comparison evidence and limitations | Signature authority |
| reproducibility/environment/capture.rs | Authorized environment observations | Ambient secret collection |
| reproducibility/environment/normalize.rs | Explicit equivalence-preserving normalization | Silent input substitution |
| reproducibility/environment/restore.rs | Reconstruction through providers | Unrestricted host mutation |
| reproducibility/verification/rebuild.rs | Independent rebuild coordination | Duplicate build executor |
| reproducibility/verification/compare.rs | Comparison under declared relation | Invented equivalence proofs |
| reproducibility/verification/classify.rs | Evidence-based outcome classification | Automatic acceptance of missing evidence |
| core/identity/toolchain.rs | ToolchainId value | Binary verification |
| core/identity/target.rs | TargetId value | Capability negotiation |
| build/planning/fingerprint.rs | Build input fingerprint | Attempt identity |
| artifact/operations/verify.rs | Artifact verification | Scientific equivalence |
| provenance/model/statement.rs | Material and subject linkage | Trust decision |
| provenance/attestation/verify.rs | Attestation verification | Rebuild execution |
| preservation/archive/bundle.rs | Portable preservation bundle | Automatic trust grants |
| preservation/reconstruction/restore.rs | Restore preserved materials | Unapproved migrations |
| preservation/retention/policy.rs | Retention obligations | Cache eviction policy override |
| migration/engine/preview.rs | Explicit migration preview | Silent reinterpretation |
| security/trust/freshness.rs | Freshness assessment | Fabricated offline freshness |
| policy/engine/evaluate.rs | Authorization decision | Execution enforcement |
| resource/management/reserve.rs | Resource admission | Fixed universal quotas |
| transaction/journal/append.rs | Durable intent and recovery evidence | Semantic verification |

Paths are planned master-design leaves. Check actual files, nested instructions and dependency contracts before registration. Do not create new modules merely to satisfy this table. The reproducibility layer consumes these authorities through approved interfaces, never imports concrete transport or storage implementations into its model layer.

## 10. Reproducibility claims and evidence scope

A claim MUST identify its subject, recipe revision, material snapshot, target, toolchain, comparison relation, conditions and evidence. The following conceptual classes are not a proposed closed Rust enum:

| Class | Required evidence | Insufficient evidence |
|---|---|---|
| Resolution repeatability | Same canonical resolved graph under same universe and policy | Matching package names |
| Byte identity | Independently produced verified bytes match | Equal file sizes or cache hit |
| Structural equivalence | Approved parser and schema-specific comparison | Ignoring arbitrary differences |
| Semantic equivalence | Owning compiler/domain verifier establishes declared relation | Successful compilation |
| Numerical equivalence | Declared precision, error model and tolerance | Unexplained rounding |
| Statistical equivalence | Predeclared experiment and acceptance procedure | Matching seed or single sample |
| Reconstruction feasibility | Required materials available and compatible execution plan | Archive exists |

A report may establish one class while failing another. Do not promote a weaker class to a stronger one. Distinguish verified match, verified mismatch, inconclusive, unsupported, unavailable material, policy denial, resource-limited and cancelled outcomes. These are conceptual outcomes pending result schema approval. No missing comparison may be reported as verified. Reproducibility does not establish correctness, safety or authenticity independently of those verification authorities.

## 11. Recipe and material closure

The recipe MUST bind source snapshots, exact resolved dependency graph and package artifact digests, manifest and lockfile schema revisions, toolchain descriptor and component digests, target descriptor and relevant capabilities, compiler adapter protocol, task graph and parameters, output-affecting flags, declared environment inputs, external generated inputs, normalization rules and comparison policy. Record the identity and schema of every required provider. A recipe references immutable materials; a mutable path, branch, tag, URL or version label alone is not sufficient.

Construct the material closure by traversing declared dependency edges from the requested subjects. Track visited canonical identities and distinguish absent references from conflicting records. Include generators and their inputs when generated output is reconstructed; otherwise preserve the generated bytes and disclose that generator reproducibility was not established. Capture build-script tools and declared inputs using the same rules as compilation. Preserve optional extension data where its schema permits; reject unknown required semantics. A partial closure MUST identify missing edges and cannot support a complete reconstruction claim.

Keep the recipe identity separate from RunId, wall-clock observation time, report identity and mutable storage location. Never put credentials into a recipe. Where secret-dependent output cannot be reconstructed without confidential input, record a protected reference under explicit policy and classify the public recipe as incomplete for independent reconstruction. Do not publish hashes of low-entropy secrets as substitutes.

## 12. Canonical encoding and identity

Reuse core Digest and CanonicalWriter contracts. Digest construction is not cryptographic verification. Use an approved provider to validate algorithm support, length and content. The writer header is a 16-byte unsigned big-endian domain length, domain bytes and nonzero 4-byte big-endian schema version; byte fields use 16-byte length prefixes and unsigned quantities use fixed 16-byte big-endian encoding. Schema owners define field order, tags, counts and ordering. Do not use Rust memory layout, std Hash, debug strings or platform paths as portable encodings.

ToolchainId wraps the descriptor digest under danga.toolchain-id v1; descriptor domain danga.toolchain-descriptor v1 binds component digests, compatibility and output-affecting settings. TargetId wraps the descriptor digest under danga.target-id v1; descriptor domain danga.target-descriptor v1 includes schema, domain, architecture, ABI and relevant capabilities. Resolve aliases before identity construction. Neither identity grants permission or establishes current compatibility. Verify actual tool binaries before execution. If an installation path influences emitted bytes, account for that path as an execution input or apply a verified path-remapping mechanism; do not silently ignore it because ToolchainId excludes installation paths.

Recipe/evidence schemas and domain identifiers remain unratified. Do not assign permanent numeric tags or silently extend the core register. Failed writes, interrupted encoding or budget denial invalidate staged output; flush is not durability. Golden vectors must be approved before publishing persistent formats.

## 13. Environment capture and restoration

Capture only authorized output-affecting inputs. Include applicable locale, timezone, encoding, filesystem semantics, executable lookup, environment variables, working directory mapping, compiler flags, CPU feature requirements, floating-point mode, randomness policy, clock policy, external service responses and provider versions. Classify each input as captured, normalized, intentionally excluded with justification, or unavailable. Do not snapshot the entire environment by default.

Normalization MUST be explicit, versioned and justified by the owning semantic authority. Sorting unordered maps is permitted under canonical schema rules; sorting ordered arguments or changing source line endings is not automatically semantics-preserving. Timestamp normalization is permitted only when the timestamp is not a required semantic or provenance input. Preserve actual observation times in separate evidence. Do not overwrite user files or change system-wide settings to reconstruct an environment.

Restore into an isolated workspace using authorized providers. Verify material bytes before use, negotiate required capabilities, compare environment observations to the recipe, and report unsupported conditions. No hidden package installation, network fetch, credential access or platform fallback. Offline restoration must fail with a precise missing-material report rather than accessing a registry. Dry-run discovery that requires external effects must receive separate authorization.

## 14. Independent rebuild procedure

1. Decode and validate the recipe against its supported schema; reject ambiguous or duplicate identities.
2. Verify material closure, digests, trust evidence and policy constraints; report unavailable or stale evidence distinctly.
3. Negotiate target, toolchain, isolation and comparison capabilities without assuming that a matching identity proves availability.
4. Produce an immutable rebuild plan with explicit inputs, effects, resource demands and acceptance relation.
5. Authorize effects, reserve resources and establish a clean isolated workspace. Disable reuse of the outputs being independently verified; disclose any permitted reuse of verified input materials.
6. Execute through the existing build service and compiler adapter. Record actual inputs, outputs, diagnostics, cancellation and deviations.
7. Verify staged artifact integrity and compare against the declared reference using the approved comparison provider.
8. Classify evidence without collapsing incomplete, unsupported or mismatched outcomes into success.
9. Publish report and eligible artifacts transactionally; release reservations and reconcile uncertain external effects.

A cache hit alone cannot establish independent rebuilding. If a compiler internally reuses results, the independence claim must describe that reuse and its verification boundary. A rebuild failure does not prove that the reference artifact was malicious or incorrect. Do not automatically replace a reference artifact with a mismatching output.

## 15. Domain-specific comparison

Classical deterministic artifacts may be compared bytewise when all output-affecting inputs and toolchain conditions are controlled. Semantic comparisons must delegate to the approved compiler or domain verifier. Numerical comparisons require a documented error model, absolute/relative or other appropriate tolerances, treatment of nonfinite values, precision and reduction ordering; never choose tolerance after seeing the mismatch merely to pass.

Quantum workloads require the experiment specification, circuit or canonical workload identity, backend and calibration evidence, shot allocation, measurement mapping, mitigation policy, sampling conditions and statistical method. A simulator seed can support replay within its declared implementation contract; it does not force physical quantum outcomes to repeat. Statistical comparison must predeclare hypotheses, acceptance region, uncertainty method, sample sufficiency and dependence assumptions. Failure to reject a difference is not proof of equivalence. Insufficient evidence remains inconclusive. Delegate scientific protocol semantics to the quantum benchmarking and verification authorities.

HDL and accelerator workloads require synthesis/toolchain constraints, timing assumptions and approved functional or formal equivalence evidence where applicable. Distributed workloads record partitioning, ordering guarantees, worker capabilities and external effects. Unknown future domains use negotiated comparison adapters; no closed domain list or automatic fallback to byte comparison for unsupported semantics.

## 16. Preservation, migration and sovereignty

Preservation is a distinct service from reproducibility and cache management. A preservation bundle should contain a versioned inventory, immutable material references or bytes, recipes, provenance, compatibility requirements, trust evidence and reconstruction instructions. Validate completeness and digests on export and import. An archive may contain confidential material only with explicit export authorization and appropriate protection. Do not include private keys, access tokens or unrelated user files.

Retention policy must protect required materials against cache eviction while respecting owner-authorized deletion and legal obligations. Record missing, inaccessible or intentionally omitted materials. Periodic integrity checks and migration are policy-driven, not mandatory telemetry. Cryptographic algorithm migration preserves original identity and evidence and creates explicit new bindings; never silently rewrite historical digests. Schema migration must preview changes, preserve required semantics, retain original evidence where authorized and verify the migrated bundle before publication.

POCO-REAF is a design objective, not a promise of perpetual hardware availability. Preserve enough information for future compatible execution, emulation or recompilation where feasible; report unavailable tools, licenses, hardware or semantic contracts. No mandatory central registry, AI, cloud or remote authorization for locally trusted artifacts. A locally preserved artifact is not exempt from applicable trust policy.

## 17. Resource, concurrency and failure contracts

Use caller-supplied budgets for material bytes, graph traversal, temporary storage, CPU, memory, comparison work, network and execution time. Checked arithmetic and fallible reservation apply before allocation; absent configured limits do not imply infinite capacity. Stream digest and byte comparisons; avoid loading entire archives or output sets into memory. For graph closure target O(V+E) traversal excluding sorting and provider operations, with visited storage admitted by policy. Canonical ordering may require external sorting or bounded batches. Do not claim constant memory for arbitrary semantic comparisons.

Cancellation propagates to child builds and providers. A cancellation request is not proof that remote execution stopped. Journal intent before external effects, preserve verified prior state, use fenced leases and reconcile remote receipts before retry. Concurrent rebuilds may share verified immutable materials but must isolate mutable workspaces and attempt records. Publication must not expose incomplete evidence as verified. Report cleanup failure and retained reservations separately.

| Condition | Required behavior |
|---|---|
| Malformed recipe | core.invalid_input where applicable; no execution |
| Unsupported required schema or algorithm | core.unsupported; no silent fallback |
| Digest mismatch | core.integrity; quarantine staged material |
| Missing material | Typed unavailable result with identity; no hidden fetch |
| Resource denial | core.resource_exhausted; preserve prior state |
| Representation overflow | core.overflow; no truncation |
| Cancellation | core.cancelled where applicable; reconcile effects |
| Sink failure | core.io; discard partial evidence |
| Comparison mismatch | Explicit mismatch evidence, not internal failure |
| Insufficient statistical evidence | Inconclusive, not verified |
| Stale trust evidence | Report freshness; apply policy |
| Uncertain external effect | Recovery-required; no blind retry |

Operation-specific error codes and result schemas require ratification. Do not invent public enum variants in implementation from this table.

## 18. Independent-file-first implementation sequence

First ratify existing core identities, Digest, canonicalization, error, units and capability contracts. Next approve recipe/input/evidence schemas and comparison-provider contracts, with no concrete environment or build dependency. Establish material closure and pure normalization validation before environment capture and restore adapters. Implement comparison primitives and classification independently of rebuild orchestration. Integrate verified toolchain/target selection, build planning, policy, resource and transaction ports only after their contracts exist. Implement rebuild coordination and preservation adapters last, followed by facade registration and end-to-end verification.

Every file contract must identify actual path, public interfaces, ownership, dependencies, invariants, resource behavior, cancellation, errors, schema compatibility, security boundaries, consumers and test evidence. Do not register absent source files or modify Cargo manifests in this documentation-only revision. Danga-owned targets forbid unsafe code; reviewed dependencies do not imply proof of safety. Adjust the sequence to the verified dependency graph rather than forcing a cyclic dependency.

## 19. Mandatory verification scenarios

The following are acceptance requirements, not executed tests. Use deterministic fixtures, injected providers and explicit expected outcomes.

| ID | Scenario | Required observation |
|---|---|---|
| REP-01 | Permuted unordered material map | Same canonical bytes |
| REP-02 | Reordered compiler arguments | Distinct recipe if order matters |
| REP-03 | Duplicate material identity with different digest | Integrity failure |
| REP-04 | Missing transitive dependency | Incomplete closure |
| REP-05 | Shared dependency diamond | Visit each identity once |
| REP-06 | Cyclic material references | Terminate with approved cycle handling |
| REP-07 | Toolchain relocation | Same ToolchainId |
| REP-08 | Path embedded in emitted artifact | Input recorded or verified remapping |
| REP-09 | Changed compiler component | Different toolchain identity |
| REP-10 | Tampered compiler binary | Reject before execution |
| REP-11 | Target alias | Same canonical descriptor identity |
| REP-12 | Changed ABI | Distinct target identity |
| REP-13 | Unknown required capability | Unsupported; no fallback |
| REP-14 | Changed RunId only | Same reproducible build key |
| REP-15 | Secret environment variable | No plaintext in report or recipe |
| REP-16 | Undeclared host input | Detect or disclose limitation |
| REP-17 | Offline missing material | No network call |
| REP-18 | Stale offline trust record | No fabricated freshness |
| REP-19 | Clean independent byte-identical rebuild | Verified byte match |
| REP-20 | Cache-only result | No independent rebuild claim |
| REP-21 | Equal-size unequal artifacts | Mismatch |
| REP-22 | Semantic verifier unavailable | Unsupported semantic comparison |
| REP-23 | Tolerance changed after observation | Reject undeclared acceptance policy |
| REP-24 | Nonfinite numerical output | Apply declared numerical policy |
| REP-25 | Same quantum seed on physical backend | No deterministic claim |
| REP-26 | Insufficient quantum samples | Inconclusive |
| REP-27 | Correlated shots | Independence assumptions checked |
| REP-28 | Missing calibration evidence | Explicit comparison limitation |
| REP-29 | Unsupported future domain | Typed unsupported outcome |
| REP-30 | Corrupt archive material | Reject or quarantine |
| REP-31 | Archive export without permission | Deny export |
| REP-32 | Retained material selected for cache eviction | Respect preservation obligation |
| REP-33 | Unknown required recipe revision | Reject before effects |
| REP-34 | Canonical writer partial failure | No published fingerprint |
| REP-35 | Budget denial during closure | No false completeness |
| REP-36 | Cancellation during rebuild | No verified success; reconcile |
| REP-37 | Concurrent independent attempts | Isolated mutable state |
| REP-38 | Stale lease publication | Reject commit |
| REP-39 | Crash after external effect | Reconcile durable intent and receipt |
| REP-40 | Migration changes required semantics | Reject migrated bundle |
| REP-41 | Missing historical toolchain | Report reconstruction limitation |
| REP-42 | Valid signature but mismatching output | No verified equivalence |

## 20. Completion and review gate

Review the recipe schema, canonical field register, comparison policy, material closure algorithm, environment provider interfaces, preservation inventory and migration contracts against actual repository owners. Record inspected commit, approved decisions, test commands, exact outcomes, resource measurements, compatibility matrix, failure injection and unresolved limitations. Tests must exercise clean builds, malformed data, offline mode, cancellation, concurrent recovery and domain-specific comparisons. Debug/release and supported-platform evidence is required where applicable; no claim of universal platform support follows from a single successful build.

This revision is a proposed contribution standard, not implementation or approval. The inspected master design describes planned modules; their individual file specifications and actual source existence were not exhaustively verified. Recipe/evidence schemas, normalization rules, comparison adapters and statistical acceptance contracts require explicit ratification. No executable tests were performed. No repository writes are authorized by this document.
