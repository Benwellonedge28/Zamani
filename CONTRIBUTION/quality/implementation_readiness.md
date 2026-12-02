# Zamani — Implementation Readiness

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/quality/implementation_readiness.md` |
| Parent | `CONTRIBUTION/quality/README.md` |
| Authority | Root `AGENTS.md` and applicable approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All current and future components, domains and contributors |

Normative terms inherit the constitution. This procedure evaluates readiness to begin a bounded implementation activity; it neither grants permission nor certifies the resulting implementation. POCO-REAF remains an architectural objective, not proof of support for unknown targets.

## 2. Purpose and ownership

Implementation readiness establishes that an identified implementation unit can be undertaken against approved contracts, available prerequisites and an appropriate verification environment. `design_readiness.md` evaluates the design itself; this document consumes that assessment and evaluates operational prerequisites. `file_completion.md` and `component_completion.md` evaluate resulting implementations. `production_readiness.md` evaluates operational suitability. Governance owns authorization, component owners own semantics, agents own execution sequencing, and verification and CI/CD own verification methods and orchestration. No competing canonical identity, IR, resource manager or approval schema is introduced.

Readiness MUST be scoped to a specific file, dependency group or implementation increment. A component-wide readiness claim MUST identify all required increments and their dependencies; readiness of a foundational file does not imply readiness of its consumers. A planned dependency need not already exist for its own authorized implementation, but consumers MUST NOT assume its behavior before the applicable contract and prerequisite implementation are established.

## 3. Repository reconciliation

AGENTS.md sections 15–16 require dependency ordering and approved file contracts; section 76 defines implementation-ready design. Authorization sections 20–22 distinguish implementation, testing and verification permission. The inspected root manifest declares edition 2021, Rust version 1.97, library `zamani_compiler`, binary `zamani`, feature-gated binaries `zamani-lsp` and `zamani-pkg`, empty default features and declared `lsp`, `buildsystem`, `full` and `omniversal` features. The toolchain file declares channel 1.97, default profile, rustfmt, clippy and rust-src, with no additional targets listed. These are observations at the inspected revision, not verified build results or permanent architectural requirements. The root manifest contains no explicit workspace table; inspect actual manifests before using workspace assumptions. Reconcile the effective toolchain, lockfile, feature predicates, target and CI contracts at the implementation baseline. A manifest comment about independent compilation is not compilation evidence.

## 4. Assessment identity and intake

Record repository, immutable baseline, target ref, exact paths, implementation increment, applicable instruction revisions, approved design revision, intended target/feature combinations, required capabilities, authorized operations, dependency evidence, environment identity and verification plan. Distinguish remote state from local worktree and archive state. Inspect applicable nested instructions and preserve unrelated changes. Identify existing files, planned creations, modifications and deletions; deletions require applicable permission. Record the assessment subject before evaluating prerequisites. If the baseline or subject cannot be identified, stop the affected implementation rather than infer it from conversation history.

## 5. Design and authorization admission

Consume a current design readiness assessment and trace each affected nontrivial source file to all 27 contract elements in AGENTS.md section 16. Confirm ownership, interfaces, imports, allowed and forbidden dependencies, behavior, invariants, errors, resource consumption, concurrency, cancellation, security, serialization, compatibility, integration, tests and acceptance criteria. An unresolved decision that affects the proposed increment blocks it; an unrelated unresolved decision may remain recorded with demonstrated isolation. Do not use a mock, placeholder or guessed signature to bypass missing authority. Verify actual implementation authorization separately from design approval, documentation permission, testing permission and submission permission. Routine work covered by valid scoped authorization does not require redundant consent unless the applicable mechanism requires it. Revalidate expiry, revocation, scope and material changes before execution. Never fabricate approval identifiers.

## 6. Dependency and foundational prerequisites

Construct the affected dependency graph from actual imports, module registration, public contracts, generated inputs, build dependencies, feature predicates, target capabilities and semantic relationships. Distinguish required, conditional, development-only and verification dependencies. For each prerequisite record its identity, expected interface revision, availability, compatibility evidence and disposition. Order independent foundations before consumers according to actual dependencies, not directory order. Detect cycles and resolve them through approved ownership or interface changes; do not invent duplicate canonical types to break cycles. A prerequisite with an approved contract but missing implementation is eligible for its own authorized increment, not evidence of consumer readiness. Mutually dependent files may form a justified integration unit only when their contracts and verification strategy are established. Parallel preparation requires demonstrated independence and coordinated integration. No arbitrary graph size, depth or worker ceiling is imposed.

## 7. Environment and dependency resolution

Identify the effective compiler, Cargo, toolchain components, target, linker, SDK, generators, lockfile, source registry, features, build profile, relevant environment configuration and resource policy. Verify availability using authorized, appropriately isolated checks. For Rust, commands such as `rustc --version --verbose`, `cargo --version` and `cargo metadata --locked --format-version 1` may provide relevant evidence; select the actual manifest and configuration. Metadata may resolve dependencies and access the network; use approved offline policy and isolation where required. `--locked` prevents lockfile changes but does not imply offline operation; `--frozen` combines locked and offline behavior, not sandboxing. Do not install tools, fetch private dependencies, change lockfiles or execute build scripts without applicable authorization. Record unavailable inputs as blockers, not reasons to silently substitute versions or weaken checks. Cross-compilation availability is not target execution availability. A simulator is not evidence of physical hardware readiness.

## 8. Integration and semantic prerequisites

Confirm actual module paths, visibility, feature gates, composition roots, ownership boundaries and consumer expectations. Identify canonical types and representations rather than recreating them locally. For compiler work, preserve source/AST/semantic/ZUIR/domain/target boundaries; quantum semantic IR remains canonical and noise characterization must not become a competing semantic representation. For Danga, runtime, HDL, distributed and future components, inspect their approved contracts rather than imposing compiler-specific structure. Identify units, numeric domains, error propagation, deterministic behavior where required, extension handling and version compatibility. Verify that external interfaces have documented capability negotiation and failure behavior. Missing integration contracts block affected implementation; do not add speculative adapters or register unimplemented modules merely to make a build pass.

## 9. Safety, security and resource prerequisites

Confirm Safe Rust requirements and effective crate/module restrictions. No unauthorized unsafe code, hidden telemetry, remote control or secret persistence. Any separately authorized external interoperability boundary must satisfy its own audited contract and cannot override a crate-level prohibition. Establish trust boundaries, input validation, credential handling, isolation, cancellation, cleanup, resource accounting and failure semantics before implementation. Resource limits derive from configuration, actual capabilities, authorization, security, algorithmic or representation constraints; document justified constants. No fixed architectural ceilings for programs, qubits, targets, workers or dependencies. Missing explicit limits do not remove underlying constraints. Identify how resource exhaustion produces structured failure or explicitly identified partial results. External hardware, paid services and network operations require applicable permission and available budgets.

## 10. Verification infrastructure readiness

Map each acceptance criterion to a verification method, expected observable outcome, required fixtures, configuration, oracle and environment. Identify unit, integration, regression, property, fuzz, mathematical, security, compatibility, resource and performance checks as applicable. Mathematical algorithms require independent reference cases or justified proof methods, not self-comparison alone. Verify availability of test harnesses, target runners and authorized data; distinguish planned tests from executed tests. Where tests themselves are part of the increment, establish their contracts and means of execution before coding. A missing required verification facility blocks readiness for the affected claim; separately authorized preparatory work may proceed without claiming completion. Never weaken assertions, disable mandatory checks or treat skipped checks as passed. Preserve raw outcomes and map to passed, failed, skipped, cancelled, not executed, inconclusive or not applicable with justification.

## 11. Decision procedure and transition

First identify subject and baseline; resolve instructions; validate design and authorization; analyze prerequisites; inspect environment and integration; establish safety and verification conditions; then record each criterion with evidence and unresolved items. A ready disposition requires all applicable mandatory prerequisites satisfied. A restricted disposition permits only explicitly identified independent preparatory increments whose own prerequisites are satisfied; it is not readiness for blocked work. A blocked disposition identifies missing or failed prerequisites and the responsible resolution path. An inconclusive disposition identifies insufficient evidence. These labels describe assessment outcomes, not a new global status type. No weighted score can compensate for a failed mandatory condition. Record the permitted next action and the evidence supporting it. Recheck material changes immediately before implementation. Proceed file by file under the agent workflow; do not treat assessment as authorization to submit or merge.

## 12. Invalidation, recovery and handoff

Invalidate affected readiness evidence when baseline, design, dependency interface, feature configuration, target capability, environment, authorization, security policy or verification assumptions materially change. Determine affected consumers through the dependency graph; preserve unaffected evidence only with justified equivalence. Stop affected work, preserve unrelated changes, identify partial effects and reconcile against the current baseline. Necessary foundational corrections require justification, review, compatibility assessment and applicable authorization; stability does not mean preserving defects. Do not automatically roll back or delete work. Persist assessment identity, evidence references, unresolved decisions, dependency ordering, permitted next actions and limitations using authorized storage. A resumed agent must verify artifacts and current authorization rather than rely on a summary alone. Report unavailable persistence or tools explicitly. No fixed retention or context capacity is imposed.

## 13. Acceptance criteria

1. Exact repository and baseline are recorded.
2. Assessment unit and paths are identified.
3. Applicable instructions are resolved.
4. Design readiness evidence is current.
5. All applicable constitutional file contract elements are traced.
6. Implementation authorization is verified independently.
7. Testing and submission permissions remain distinct.
8. Unresolved decisions are classified by affected scope.
9. Actual dependency graph is identified.
10. Foundational prerequisites are ordered before consumers.
11. Conditional dependencies are evaluated.
12. Cycles have approved resolution or block affected work.
13. Effective toolchain and manifest are identified.
14. Dependency resolution and offline policy are reconciled.
15. Target and feature availability are verified for the intended increment.
16. Integration paths and visibility are established.
17. Canonical semantic ownership is preserved.
18. Safe Rust and applicable safety boundaries are established.
19. Trust boundaries and credential handling are established.
20. Resource and cancellation contracts are identified.
21. No arbitrary architectural limits are introduced.
22. Acceptance criteria map to verification methods.
23. Required verification infrastructure is available or explicitly blocked.
24. Mandatory failures cannot be offset by scores.
25. Readiness disposition identifies permitted next actions.
26. Material changes invalidate affected evidence.
27. Recovery preserves unrelated work and authorization boundaries.
28. Reports distinguish readiness, implementation, verification and production claims.

## 14. Verification scenarios

| Scenario | Expected assessment |
|---|---|
| Approved design, no implementation permission | Block executable changes; report missing authorization. |
| Documentation-only assignment | Permit authorized documentation, not source implementation. |
| Missing foundational identity implementation | Assess foundation separately; block dependent consumer. |
| Existing foundation has incompatible signature | Block consumer; request approved reconciliation. |
| Conditional dependency disabled in intended configuration | Record predicate and justify exclusion. |
| Circular dependency without approved boundary | Block affected group; escalate design decision. |
| Independent files share no mutable contract | Permit coordinated preparation if authorized. |
| Toolchain declared but not installed | Record environment blocker; do not claim availability. |
| Locked resolution requires unavailable offline package | Block affected build; do not silently fetch. |
| Root manifest lacks explicit workspace | Inspect actual manifests; do not assume membership. |
| Feature exists but has no verification evidence | Do not infer feature readiness. |
| Cross-build available but physical device absent | Restrict claim to supported environment; hardware execution unverified. |
| Proposed duplicate quantum semantic IR | Reject conflicting ownership. |
| Unsafe implementation conflicts with crate forbid | Block; no local bypass. |
| Fixed qubit ceiling without justification | Reject resource design prerequisite. |
| External test requires unapproved paid service | Block that execution; seek authorization. |
| Mathematical oracle compares algorithm to itself | Require independent evidence strategy. |
| Test harness planned in same increment | Require test contract and executable verification path. |
| Required security check unavailable | Block affected readiness claim; disclose limitation. |
| Baseline advances with changed public interface | Invalidate affected readiness and reconcile. |
| Authorization revoked during implementation | Stop affected work; inspect partial effects; no automatic rollback. |
| Agent resumes with stale summary | Retrieve current artifacts, verify baseline and authorization before proceeding. |

## 15. Integration, limitations and maintenance

This document depends on the quality README, design readiness, agent file-by-file execution, repository inspection, task authorization, evidence requirements, dependency and CI/CD procedures. Subsequent file completion, component completion, production readiness and quality gates consume its assessment without treating it as proof of successful implementation. The inspected repository revision and manifest observations are historical evidence; refresh before actual execution. The proposed assessment dispositions and record fields require applicable approval and are not claims of implemented enforcement. This draft was prepared through scoped static repository inspection and archive contract review; no exhaustive repository audit, compilation, toolchain installation, target execution, security scan, independent review or executable conformance test was performed. Archive preparation is not repository submission. Maintain traceability when contracts change and reconcile dependent specifications through authorized review. Preserve POCO-REAF, canonical ownership and long-term maintainability rather than short-term convenience.
