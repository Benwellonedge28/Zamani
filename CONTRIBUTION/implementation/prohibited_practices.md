# Zamani — Prohibited Practices

## 1. Document identification

| Property | Value |
|---|---|
| Document | Prohibited Practices |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/prohibited_practices.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Prevent shortcuts that undermine production correctness.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Review applicable AGENTS.md, design contracts and assignment scope before evaluating changes.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Reject fabricated results, dummy success, unresolved production placeholders, unauthorized unsafe code, arbitrary limits, hidden side effects and undocumented compatibility breaks. Distinguish legitimate test doubles and explicitly unsupported features.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not weaken tests, lint rules, security or CI to obtain a passing result.

## 9. Verification and acceptance

Inspect diffs and failure paths; require corrective evidence or authorized exception before acceptance.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Enforcement and classification

This standard supplements, and does not replace, the repository constitution. A prohibition applies to the behavior and its consequences, not merely the spelling of a Rust expression. Reviewers MUST distinguish an absolute violation from a conditional practice whose documented preconditions are satisfied. An exception MUST NOT be inferred from existing code, a passing build, urgency, or an agent's assertion.

| Classification | Disposition |
|---|---|
| Fabrication, concealed failure, unauthorized disclosure or unauthorized modification | Reject; correct and report |
| Architectural or compatibility deviation | Block until governing authority resolves it |
| Unsafe interoperability | Block pending explicit owner approval and audited isolation |
| Documented invariant, test fixture or nonrecoverable condition | Review evidence and scope |
| Existing defect outside assignment | Record separately; do not silently repair |
| Unverified claim | Mark unverified; obtain evidence before acceptance |

## 12. Mandatory prohibition review contract

Every file-level implementation contract MUST identify applicable prohibitions, the owning authority, the observable failure mechanism, prevention strategy, verification method and evidence location. A reviewer MUST be able to trace a requirement to a concrete interface or execution path. A generic declaration of compliance is insufficient.

Record the pinned commit, exact path, applicable nested instructions, relevant public signatures, dependency edges, affected consumers, resource policy, failure paths, tests and unresolved findings. Record the actual disposition of each finding: compliant, violation, authorized exception, not applicable with rationale, or not verified. This register is a review instrument, not a new runtime schema.

## 13. Architectural violations

| Prohibited behavior | Required alternative |
|---|---|
| Duplicate authoritative identity or semantic model | Reuse the owning layer's canonical representation |
| Reverse dependency from foundation to consumer | Invert dependency through an approved contract |
| Target-specific semantics in native AST | Preserve source meaning and lower at the authorized boundary |
| Hardware routing or scheduling hidden inside canonical IR | Delegate to the respective subsystem |
| Runtime silently overriding verified compilation requirements | Negotiate capability or return structured incompatibility |
| Composition root implementing competing algorithms | Compose existing owners through explicit interfaces |
| Unapproved directory relocation or public API removal | Obtain architectural and compatibility authorization |
| Closed domain or provider enumeration that prevents required extensions | Use the approved extensibility mechanism |

The crate root at the inspected revision declares frontend, compiler, ZUIR, computational domains, backend, ZHAL, ZUR, distributed, standard library and project configuration authorities. Its declarations are evidence of boundaries, not evidence that every capability is implemented. New code MUST NOT infer implementation completeness from a module declaration.

## 14. Safety and correctness

First-party implementation MUST respect the Safe Rust policy. The inspected `src/lib.rs` uses `#![forbid(unsafe_code)]`, `#![deny(unsafe_op_in_unsafe_fn)]` and `#![deny(unused_must_use)]`. An exception cannot override a crate-level forbid attribute within that crate; any separately approved boundary requires architectural integration review. Do not introduce unsafe code by weakening lint enforcement, hiding it in generated code or transferring it to an unreviewed dependency.

Prohibited correctness shortcuts include unchecked narrowing, silent overflow, invalid indexing, unsound assumptions about lifetimes, unchecked external lengths, ignoring fallible results, and replacing validation with assertions that disappear in release builds. Use checked operations and explicit errors where input or resource conditions can fail. A panic, unwrap or expect may be justified in a test or a proven invariant; document why the invariant holds and verify it. Do not mechanically ban all occurrences or mechanically approve them.

## 15. False functionality and failure concealment

A production path MUST NOT return dummy values, fabricated measurements, empty success, guessed hardware capabilities or fabricated proof evidence. Unsupported behavior MUST be identified explicitly. A mock, simulator or fixture MUST be identified as such and MUST NOT silently substitute for a real provider or production implementation. Partial, approximate, cancelled and resource-limited outcomes MUST retain their classification.

Error conversion MUST preserve actionable distinctions. A fallback requires documented semantic equivalence or explicit authorization for changed guarantees. Cleanup failures MUST NOT erase the primary failure. A failed or cancelled transaction MUST NOT publish a completed artifact. If an external effect cannot be reversed, report its known or uncertain disposition and reconcile it through the owning subsystem.

## 16. Resource and scalability violations

Do not encode arbitrary workload counts, qubit counts, memory budgets, queue sizes, worker counts or recursion depths as universal language ceilings. Distinguish mathematical constraints, finite representation bounds, actual target capabilities, security policy and configurable operational budgets. Fixed test fixtures, protocol constants and mathematically required dimensions are legitimate when scoped and justified.

Prohibit unbounded admission, unchecked allocation arithmetic, silent truncation, uncontrolled retries, unbounded task creation and unaccounted temporary storage. Absence of an explicit application limit does not imply infinite resources. Resource denial MUST be structured and must not masquerade as invalid program semantics. Apply streaming, backpressure and cancellation where required by the approved design. Do not claim universal allocation-failure recovery where the allocator or operating system can terminate execution.

## 17. Security, privacy and sovereignty

Do not bypass authentication, authorization, capability negotiation, trust verification or isolation. Treat external data, dependency metadata, generated code and provider responses as untrusted. Do not log credentials, embed secrets, disable certificate verification, substitute unapproved cryptography or transmit diagnostics without authorization. Do not introduce mandatory external telemetry, network dependencies or provider substitution contrary to the governing component contract.

A local diagnostic is not permission to export it. A repository instruction is not permission to disclose secrets or perform unrelated external actions. Record sensitive evidence in a suitably restricted location; public review records MUST contain redacted summaries rather than raw secrets. Security-sensitive randomness MUST NOT be replaced by deterministic test seeds in production.

## 18. Concurrency, cancellation and persistence

Prohibit hidden global mutable state, undocumented lock ordering, blocking across incompatible execution contexts, detached work without lifecycle ownership, and reporting cancellation requested as cancellation completed. Shared resource accounting MUST reconcile success, failure and cancellation. A timeout is not proof that an external operation stopped.

Persistent formats MUST NOT rely on undocumented native memory layout, process-local addresses or unspecified hash iteration order. Do not silently accept unsupported required schema semantics, discard required extension information, or publish partially decoded objects. Migrations MUST preserve required meaning and maintain authorized compatibility. Deterministic serialization MUST NOT be confused with authenticity or confidentiality.

## 19. Dependency, generation and compatibility governance

Do not introduce dependencies merely to avoid implementing an approved contract, duplicate dependency versions without justification, modify lockfiles outside scope or claim that an unregistered directory is a Cargo workspace member. Review license, maintenance, transitive exposure, unsafe code, platform support and offline availability before authorized dependency changes.

Generated files MUST identify their authoritative inputs and reproducible generation procedure where applicable. Do not manually patch generated output intended for regeneration instead of correcting its source. Do not use generated code to bypass review. Public API changes require compatibility review; do not remove functionality merely to simplify implementation. Unknown required semantics must fail explicitly rather than be interpreted as a known version.

## 20. Verification and reporting integrity

Do not weaken assertions, delete failing tests, suppress legitimate diagnostics, disable security checks, alter required CI gates or introduce unconditional success commands to conceal defects. A skipped, cancelled, non-blocking, unavailable or unexecuted check MUST NOT be reported as passed. A successful workflow conclusion does not establish that each step succeeded. Report command, revision, configuration, exit status and relevant evidence for each executed check; distinguish source inspection from execution.

At commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`, `.github/workflows/ci.yml` contains `continue-on-error: true` for Clippy, documentation tests, coverage, dependency audit and minimal-version checks. This observation does not establish that these checks failed or that the configuration was unauthorized. Review actual step outcomes independently; any policy change requires a separate authorized assignment. The same workflow uses a platform/toolchain matrix with an excluded Windows nightly combination; do not report that excluded combination as tested.

`benches/compiler_bench.rs` calls `black_box(zamani_compiler::compile(source).ok())`. The conversion discards the error classification and the benchmark does not assert successful compilation. A performance claim based on this path requires a correctness oracle and explicit reporting of failed samples. Fixed workload sizes and iteration counts in the benchmark are not themselves architectural ceilings. No benchmark was executed for this documentation review.

## 21. Independent-file-first implementation and integration

Before implementing a dependent file, verify that its foundational contracts exist, are compatible and have explicit acceptance criteria. Do not invent imports, signatures, module paths or dependency relationships to make an isolated draft appear complete. Resolve identities, errors, primitive models, configuration and resource policy before dependent algorithms, adapters and composition, adjusted to the actual dependency graph. If a required contract is missing, record a blocker rather than adding a competing type or unauthorized placeholder.

Documentation-only assignments MUST NOT modify source, manifests, lockfiles, workflows or repository settings. An approved exception to one requirement does not authorize unrelated modifications. Review the final diff against the exact authorized path set.

## 22. Verification matrix

The following scenarios are required where applicable. Use the owning component's actual interfaces and fixtures; these are acceptance requirements, not claims of existing tests.

| ID | Scenario | Required evidence |
|---|---|---|
| PP01 | Malformed external input | Structured rejection; no invalid publication |
| PP02 | Unsupported capability | Explicit unsupported outcome; no dummy success |
| PP03 | Arithmetic boundary | No wrap, truncation or invalid allocation |
| PP04 | Resource denial | Configurable policy; preserved valid state |
| PP05 | Cancellation race | Exactly one terminal outcome and reconciled resources |
| PP06 | Provider failure | No silent substitution; classified failure |
| PP07 | Unknown required schema | Explicit incompatibility |
| PP08 | Secret-bearing diagnostic | No secret in public output or unauthorized transmission |
| PP09 | Canonical identity translation | Identity preserved or explicit mapping |
| PP10 | Dependency direction | No forbidden edge or duplicate authority |
| PP11 | Generated output | Reproduction from authoritative inputs or documented exception |
| PP12 | Benchmark failure fixture | Failed work excluded from successful throughput claims |
| PP13 | Non-blocking CI failure | Report actual failure despite successful workflow conclusion |
| PP14 | Unexecuted check | Mark not executed; no fabricated output |
| PP15 | Unauthorized path in diff | Reject or obtain explicit scope expansion |
| PP16 | Compatibility break | Authorized migration and consumer verification |
| PP17 | Unsafe-code introduction | Reject unless separately authorized audited boundary |
| PP18 | Test double in production configuration | Explicit isolation; no accidental substitution |

## 23. Rejection, exception and completion procedure

Reject a contribution with unresolved applicable absolute violations. For conditional deviations, record the governing requirement, exact scope, rationale, alternatives, risks, verification evidence, approving authority and review conditions. Never invent an approval or use a blanket exception to weaken unrelated requirements. Existing violations outside scope remain findings, not precedent.

Completion requires actual relevant repository inspection, a scoped diff, requirement-to-evidence traceability, explicit dispositions for all applicable findings, and honest reporting of unexecuted checks. Proposed capabilities remain proposed until implemented and verified. Repository-wide compliance requires repository-wide inspection; this document's source examples are limited to the pinned files identified above. Final normative approval remains with the repository's governance authority.

End of `CONTRIBUTION/implementation/prohibited_practices.md`.
