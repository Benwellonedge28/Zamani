# Zamani — Generated Code

## 1. Document identification

| Property | Value |
|---|---|
| Document | Generated Code |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/generated_code.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Maintain reproducible generated artifacts and clear ownership.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Identify authoritative grammar or schema, generator version, configuration and output paths.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Regenerate through approved commands; record input and tool versions, review generated diffs and verify licensing and safety policy. Keep handwritten adapters separate.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not manually edit reproducible generated files or bypass Safe Rust review through generation.

## 9. Verification and acceptance

Regenerate in a clean environment and compare outputs; compile and test consumers.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Architectural authority and classification

Generation is a transformation, not an exemption from engineering governance. The authoritative input owner MUST approve the semantics; the generator owner MUST maintain the transformation; the consumer owner MUST verify the resulting interface. The same person MAY hold multiple roles, but the responsibilities remain distinct.

| Class | Authority | Required evidence |
|---|---|---|
| Lexer/parser | Approved grammar and generation configuration | Grammar revision, tool identity, syntax conformance |
| Schema-derived types | Owning versioned schema | Field mapping, compatibility, validation |
| Foreign bindings | Approved foreign interface contract | ABI, ownership, lifetime and safety review |
| Compiler-generated artifacts | Verified input IR and backend contract | Target capabilities, semantic preservation, provenance |
| Generated tests | Approved test model and oracle | Independent expected outcomes and coverage rationale |
| AI-assisted source | Approved file contract | Human or authorized reviewer verification; ordinary source review |

AI-assisted code is not automatically reproducible generated code. Unless a deterministic generation contract exists, it MUST be maintained as ordinary reviewed source. A generator MUST NOT create a competing canonical identity, type system, IR or runtime authority.

## 12. Mandatory generation contract

Before generation, record the following in the owning specification or approved generation manifest. This table is a review instrument, not a mandated new persistent format.

| Field | Required content |
|---|---|
| Scope | Exact authoritative inputs, output paths, exclusions and owner |
| Toolchain | Generator identity, version, verified distribution or source digest, dependencies |
| Invocation | Working directory, arguments, environment allowlist and configuration |
| Semantics | Input preconditions, output invariants and transformation guarantees |
| Compatibility | Input schema, generator and output interface versions; supported targets |
| Resources | Admission policy, estimated expansion, temporary storage, cancellation boundaries |
| Effects | Permitted filesystem, process and network operations |
| Safety | Unsafe exposure, trust boundaries, generated dependency review |
| Reproducibility | Comparison rule, canonicalization and permitted environmental differences |
| Failure | Exit status interpretation, diagnostics, cleanup and publication rules |
| Verification | Exact applicable commands, fixtures, expected outcomes and evidence owner |

Missing authoritative inputs or incompatible tool versions MUST block publication. No contributor may infer authorization to replace a generator or change its output contract merely because regeneration fails.

## 13. Reproducible generation protocol

1. Resolve governing instructions and pin the repository revision.
2. Inspect authoritative inputs, existing generation commands and output consumers.
3. Verify the generator and dependency identities against approved provenance.
4. Validate inputs before invoking the generator; admit estimated work and storage.
5. Generate in an isolated staging location using the documented environment.
6. Check process status, diagnostics, output inventory and content invariants.
7. Repeat generation in an independent clean staging location and compare according to the approved reproducibility contract.
8. Review semantic changes, dependencies, safety, licensing and compatibility.
9. Compile and test affected consumers using applicable repository configuration.
10. Publish only the authorized output set after verification; retain evidence and report unresolved checks.

A successful process exit alone MUST NOT establish successful generation. Missing output, unexpected output, invalid syntax, stale input provenance or failed consumer verification MUST prevent acceptance. If a tool cannot produce byte-identical output, the owner MUST document the exact permitted differences and independently verify equivalence; arbitrary diff filtering is forbidden.

## 14. Input and toolchain integrity

Inputs include transitive grammar imports, templates, schemas, plugins, configuration, feature selections and target descriptors. Their identity MUST be included wherever they affect output. A generator version string alone is insufficient when different binaries can share that string. Use the approved integrity mechanism and retain its algorithm identity.

Generation MUST NOT silently download dependencies, execute unreviewed plugins or transmit private source. Offline generation SHOULD be supported where the approved toolchain permits it. Missing offline prerequisites MUST produce actionable failure rather than hidden network fallback. Toolchain upgrades require review of generated semantic changes, licensing, security and compatibility, even if authoritative input text is unchanged.

## 15. Output ownership and repository integration

Generated outputs MUST be distinguishable from handwritten adapters. Mark generated files with provenance and regeneration instructions where the format permits; otherwise maintain equivalent adjacent metadata. Do not add volatile timestamps or absolute machine paths merely for identification.

The owning module controls visibility, public exports and integration. Generated files MUST NOT independently expand public API scope. Handwritten validation and adaptation belong in approved separate files. Never assume a directory is a Cargo workspace member, a grammar has a registered generation command, or a generated module is reachable without inspecting actual manifests and declarations.

Whether outputs are committed or generated during builds is an explicit owner decision. Committed outputs require drift verification; build-time outputs require a reproducible toolchain and documented clean-build prerequisites. Neither strategy permits stale artifacts to masquerade as current outputs.

## 16. Safety, security and isolation

Safe Rust policy applies to generated Rust. A generator MUST NOT bypass crate-level unsafe prohibitions or introduce unsafe blocks, foreign calls or dependencies without the governing exception process. Review transitive generated dependencies and build scripts as executable code. Safe Rust alone does not establish semantic correctness or security.

Treat grammar, templates, schema annotations, generator diagnostics and output paths as untrusted at their respective boundaries. Prevent path traversal, symlink escape, unintended overwrite, command injection and secret leakage. Use structured process arguments rather than concatenating untrusted shell commands. Restrict subprocess privileges and environment exposure according to approved policy. Never execute generated output merely to inspect it.

Foreign bindings MUST document ownership, alignment, representation, lifetime, error and concurrency semantics; generation does not prove ABI compatibility. An approved unsafe boundary, if any, MUST remain isolated and auditable.

## 17. Resources, cancellation and failure atomicity

Generation MUST use configurable or negotiated resource policies, not arbitrary language ceilings. Account for input expansion, recursive imports, intermediate buffers, subprocesses, output bytes, file counts and temporary disk usage where applicable. Checked arithmetic MUST precede allocation and size conversion. A finite host representation or filesystem limit is not a language limit.

Long-running generation MUST define cancellation observation and subprocess termination behavior. A cancellation request is not proof that children stopped. Reconcile resources and verify termination or report unresolved external effects. Do not publish partially generated output. Preserve the last verified output set on failure where the storage contract permits. Multi-file publication requires a documented transaction or recovery protocol; individual atomic renames do not guarantee whole-set atomicity. Cleanup failures MUST be reported without obscuring the primary failure.

## 18. Determinism and compatibility

Declare ordering, locale, timezone, encoding, line endings, random seeds, tool versions and platform dependencies when they affect generation. Do not persist host-native layout, unordered traversal results or process-local identities as canonical data. Cryptographic entropy MUST NOT be weakened for reproducibility.

A grammar change may alter accepted programs, parse trees, diagnostics and downstream semantics. Verify positive and negative syntax fixtures and AST lowering, not only generated file equality. Schema changes require compatibility review and explicit migration where applicable. Generated API changes require the same authorization as handwritten API changes. Unknown required semantics MUST fail closed; preserve optional extensions only when the owning schema permits it.

## 19. Repository-specific integration and evidence boundaries

Root AGENTS.md establishes reproducible parser generation, prohibits manual edits to regenerable outputs and requires generated files to identify authoritative sources where appropriate. The root Cargo.toml previously inspected declares antlr-rust as a dependency; this does not establish the generator executable, invocation, grammar inventory or current output mapping. Those MUST be inspected before any actual regeneration. The native frontend owns syntax representation; generated parser representations MUST NOT silently become canonical AST or semantic model types.

Danga build orchestration, where implemented, MAY coordinate generation using declared task dependencies, complete cache keys and verified outputs. Its design documents are proposals unless implementation evidence establishes the corresponding capability. Compiler and runtime consumers MUST retain their own verification boundaries. No new generation command, dependency, file path or CI workflow is authorized by this handbook revision.

## 20. Independent-file-first implementation order

Establish authoritative input contracts, version identities, errors, resource policy and generation configuration before orchestration. Implement pure validation and output inventory checks before process execution adapters. Establish staging and publication contracts before exposing public generation commands. Integrate consumers only after generated interface contracts are verified. Adjust ordering to the actual dependency graph; do not introduce placeholder modules to simulate completeness.

## 21. Mandatory verification matrix

| Case | Required observable outcome |
|---|---|
| G01 Clean regeneration | Approved inputs produce expected output inventory |
| G02 Independent repeat | Identical canonical outputs or approved equivalence evidence |
| G03 Changed transitive input | Correct invalidation; no stale cache hit |
| G04 Wrong tool identity | Generation rejected before publication |
| G05 Malformed input | Structured failure; previous verified outputs retained |
| G06 Unexpected output path | Rejected; no write outside authorized staging |
| G07 Resource denial | No uncontrolled expansion or partial publication |
| G08 Cancellation | Termination acknowledged only when established; resources reconciled |
| G09 Process failure | Non-success outcome; no accepted partial output |
| G10 Publication interruption | Documented recovery restores or identifies consistent state |
| G11 Unsafe generated source | Rejected unless explicitly authorized under governing policy |
| G12 Grammar conformance | Valid and invalid fixtures produce expected syntax outcomes |
| G13 Consumer integration | Applicable compile and behavioral tests pass |
| G14 Compatibility change | Authorized migration or explicit incompatibility report |
| G15 Offline execution | No implicit network fallback; missing prerequisites reported |
| G16 Secret fixture | No secret in generated output, logs or provenance |
| G17 Manual drift | Reproducibility check detects unauthorized output modifications |
| G18 Licensing | Generated and transitive material satisfies approved license policy |

Each applicable case MUST have a reproducible fixture, independent oracle, exact expected outcome and recorded evidence. Non-applicability requires a reason. Tests MUST NOT be weakened to accommodate generator defects. No case in this matrix is claimed executed by the handbook itself.

## 22. Acceptance and rejection

Reject generation when provenance is incomplete, authoritative inputs are missing, output ownership is unclear, safety review fails, unexplained differences remain, compatibility is unauthorized, consumer tests fail, resource policy is bypassed or verification results are fabricated. An unavailable toolchain is a blocker, not a passing result.

Acceptance requires an authorized scope, complete generation contract, reviewed output inventory, reproducibility evidence, applicable consumer verification, safety and license review, and documented recovery behavior. Report actual commands and results, skipped checks, changed paths and remaining risks. Preserve existing repository authority and distinguish proposed contracts from implemented capabilities.

## 23. Maintenance and final declaration

Reassess generation contracts when grammar, schema, toolchain, dependency, target, security or compatibility requirements change. Retain sufficient provenance to reproduce supported historical artifacts or document why reproduction is unavailable and how migration is performed. Never silently substitute a different generator or weaken verification to accommodate obsolete outputs.

Generated code remains Zamani code. Its origin does not diminish its obligations to correctness, safety, sovereignty, portability, maintainability or POCO-REAF.
