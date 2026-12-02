# Zamani Documentation Examples Specification

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/documentation/examples.md |
| Authority | Root AGENTS.md |
| Parent | documentation/README.md |
| Status | Proposed normative specification; not an approval or execution report |
| Inspected baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |

## 2. Purpose and scope

Examples MUST teach a specific contract and identify the conditions under which it holds. This applies to Markdown snippets, Rust documentation tests, Zamani programs, CLI transcripts, configuration, IR fragments, mathematical derivations, protocol demonstrations and external integration tutorials. Examples MUST NOT become alternative implementations of canonical components. A minimal example is acceptable only when omitted context cannot change the demonstrated guarantee or hide a material risk. The handbook governs example preparation; the relevant component owns its semantics. MUST, MUST NOT, SHOULD and MAY retain the meanings established by the root contribution handbook.

## 3. Repository reconciliation

At the inspected commit, AGENTS.md section 18 prohibits executable implementation, dependency changes, feature changes and workflow changes in documentation-only assignments. Snippets may describe contracts but do not authorize committing executable alternatives. Cargo.toml declares package `zamani`, library `zamani_compiler`, edition 2021 and rust-version 1.97. The `zamani-lsp` and `zamani-pkg` binaries require `lsp` and `buildsystem` respectively; the default feature list is empty. The feature names `full` and `omniversal` do not establish comprehensive functionality. The docs.rs metadata requests all features and a docsrs configuration; that is not evidence of a successful documentation build.

The inspected `.github/workflows/ci.yml` runs `cargo test --doc` with continue-on-error enabled. Its ordinary test command does not explicitly select all features, and the final gate explicitly checks formatting and the test job result. A successful gate therefore cannot establish that every doctest passed or every feature combination was exercised. These are static observations, not reproduced failures. The parser API in `src/frontend/parser/api.rs` declares a service trait and delegating free functions. Its inline test module contains mock declarations and deferred implementation comments, not completed executable contract tests. Examples MUST NOT infer a production constructor or claim those comments are test evidence. The target handbook path was absent at the inspected commit.

## 4. Classification and authority

Each example MUST declare one primary purpose and its verification status independently. The following categories are descriptive, not a new runtime enumeration.

| Category | Required interpretation |
|---|---|
| Executable positive | Complete supported setup and observable successful outcome |
| Compile-only | Type checking or compilation, not runtime behavior |
| Negative | A specific expected rejection and reason |
| Illustrative | Explains an idea without promising execution |
| Proposed | Depends on an unimplemented or unapproved contract |
| Historical | Reproduces a named previous version, not current guidance |
| Mathematical | Derivation under explicit assumptions and numeric conventions |
| External integration | Depends on named provider capabilities and authorization |

A runnable example that has not been run MUST be labeled unverified. A historical successful run MUST identify its version and environment. A proposal MUST NOT be presented as a current public interface. An example cannot override a normative contract; disagreement requires reconciliation rather than selecting whichever is easier to demonstrate.

## 5. Independent-file-first workflow

Before writing an example, identify its canonical owner, approved file contract, actual public exports and prerequisite dependencies. Inspect the applicable nested instructions. Determine whether the example can be expressed using existing foundational interfaces without constructing unavailable downstream modules. If not, document the missing prerequisite and classify the example as proposed or blocked. Do not create a parallel token, AST, IR, error, identity or resource model merely to make a demonstration compile. Do not add a constructor solely to simplify a tutorial. A generic example can accept an injected service instead of fabricating its implementation. Downstream examples SHOULD consume stable foundational contracts; changes to those contracts require separate compatibility review.

## 6. Example record

Each independently meaningful example MUST identify the following, inline or through an unambiguous shared record. No machine-readable schema is mandated here.

| Field | Required content |
|---|---|
| Identity | Stable local reference and owning document |
| Purpose | Specific behavior or requirement demonstrated |
| Classification | Category and verification status |
| Authority | Canonical specification and API path |
| Version | Applicable source revision, language edition and contract/schema version |
| Environment | Toolchain, target, features, dependencies and provider assumptions |
| Inputs | Complete relevant values, units, provenance and validation assumptions |
| Setup | Required services, fixtures, resources and permissions |
| Procedure | Ordered operations and execution boundary |
| Oracle | Expected result and comparison method |
| Failure | Expected diagnostics and cleanup where applicable |
| Effects | Files, processes, network, devices, state and cost implications |
| Evidence | Actual execution record or explicit unexecuted status |
| Maintenance | Owner and conditions requiring revalidation |

Shared prerequisites MUST remain available when examples are read offline. Unknown fields MUST be marked unresolved; not applicable requires a reason when the omission could affect interpretation. No arbitrary limit on example size or count is established. Complexity should follow the contract being taught.

## 7. Rust examples and doctests

Use the actual crate name and public import path, not a guessed path derived from the package name. A standalone consumer example MUST NOT depend on private fields, internal modules inaccessible to consumers or test-only exports unless explicitly classified as an internal example. Specify feature gates and minimum supported toolchain where relevant. Rust examples MUST comply with Safe Rust and applicable lint requirements. A fallible operation SHOULD demonstrate propagation or deliberate handling; an assertion in a test is not permission to panic on malformed production input.

Rustdoc fence attributes have distinct meanings: ordinary Rust examples may compile and run under rustdoc; `no_run` checks compilation without executing the body; `compile_fail` expects compilation failure but does not alone prove the intended diagnostic; `ignore` excludes normal execution and MUST have a documented reason and alternative verification plan where required. `text` or another appropriate non-Rust language fence SHOULD be used for pseudocode and proposed signatures. Hidden setup lines MUST NOT conceal a security-sensitive action, necessary dependency or incompatible assumption. A Markdown fence outside rustdoc is not automatically discovered by `cargo test --doc`. The reviewer MUST identify how it is actually exercised.

For the inspected parser API, the following is an illustrative call expression, not a standalone verified program:

```text
parse_tokens(&configured_service, canonical_tokens, &config)
```

The caller supplies a conforming ParserService and canonical frontend lexer tokens. The service is responsible for EOF validation and span preservation. A returned parse result is not evidence of semantic validity. Do not invent a concrete service constructor or assume the associated Program type is a particular AST structure without inspection.

## 8. Zamani language and CLI examples

Language examples MUST identify the grammar revision, edition, dialect and semantic assumptions. A syntactically accepted fragment may still fail semantic analysis or capability matching. Distinguish lexical, parsing, structural, semantic, ZUIR verification, domain lowering, target generation and execution outcomes. Do not teach unsupported syntax as implemented. A negative grammar example MUST identify the intended rejection stage; a missing file or invalid invocation is not proof of syntax rejection.

CLI examples MUST use the actual command interface and distinguish source input, output artifact, exit status, stdout and stderr. Show required working directory and feature selection. Do not invent flags or imply that building a binary proves that its commands work. Destructive or externally visible commands MUST be clearly marked, require separate authorization and use isolated fixtures where feasible. Example paths MUST be portable or explicitly platform-specific; never use a contributor's private filesystem location as a universal prerequisite.

## 9. Mathematical and statistical examples

Define symbols, units, domain, assumptions, precision, rounding and comparison tolerance. Exact arithmetic and floating-point approximations MUST be distinguished. A worked example SHOULD use an independently derived oracle rather than merely repeat the implementation under test. A statistical example MUST identify sampling model, sample size, estimator, interval convention, decision rule and uncertainty. Simulated or reconstructed observations MUST NOT be labeled measured hardware results.

For example, a threshold decision requiring lower confidence bound strictly greater than two thirds rejects equality even when the point estimate is larger. This is an illustrative logical case, not a measured benchmark. A two-sided confidence interval and a one-sided lower confidence bound MUST NOT be treated as interchangeable merely because their nominal confidence labels resemble one another. Resource-limited search cannot be presented as exact proof of a global optimum. A witness proves existence only under the specified validity conditions; exclusion of smaller candidates requires separate evidence.

## 10. Negative examples and oracles

Every negative example MUST identify the intended invalid condition, the layer responsible for rejection and the expected observable disposition. Prefer stable diagnostic identifiers when the contract defines them. A compile-fail example MUST be checked against unintended failures such as missing imports, incompatible toolchain or absent dependencies. A security rejection MUST demonstrate that the prohibited effect did not occur, not merely that an error string appeared. A cancellation example MUST distinguish request, observation, termination and cleanup. An exhausted resource budget MUST NOT be reported as a successful partial result unless the contract explicitly permits and identifies partial output.

Positive examples MUST assert meaningful output, state transition or invariant. A process exit code alone is insufficient where the claim concerns artifact validity, semantic equivalence or remote effects. Nondeterministic outputs require a predicate or statistical oracle rather than fabricated exact transcripts. Golden outputs MUST identify normalization rules; normalization MUST NOT erase meaningful errors, order or precision.

## 11. Domain-specific obligations

| Area | Example-specific obligations |
|---|---|
| Frontend and compiler | Identify canonical representation, stage and complete versus recovered status |
| Classical | Specify numeric model, overflow, ordering and resource assumptions |
| Quantum | Distinguish logical and physical qubits, shots, simulation, hardware and uncertainty |
| Hybrid | Identify classical/quantum boundaries, feedback and synchronization |
| Distributed | State topology, failure model, retries, duplicate effects and consistency |
| AI | Identify model/version, input provenance, nondeterminism and evaluation limitations |
| HDL | Distinguish elaboration, simulation, synthesis, timing and physical deployment |
| Accelerators and hardware | Declare capabilities, data movement, alignment and actual device availability |
| Runtime and ZUR | Distinguish admission, execution, cancellation, cleanup and external effects |
| Danga and tooling | Identify package/source identity, feature resolution, offline behavior and cache provenance |
| Future domains | Use extensible contracts and explicitly report unsupported mandatory requirements |

POCO-REAF is an architectural objective. Examples MUST NOT imply a single binary runs on every target without translation or adaptation. Target-specific prerequisites belong at the relevant boundary, not in universal language semantics. The domain inventory is open and does not assert implementation availability.

## 12. Resource, concurrency and security requirements

Use bounded fixtures selected for the demonstration, not arbitrary architecture ceilings. Explain the distinction between example values, configurable invocation budgets, representational bounds and physical capacity. Document time, memory, storage, network and device costs when material. Resource exhaustion and cancellation MUST preserve the relevant invariants. A concurrent example MUST state whether work is spawned or merely joined, which state is shared, and how completion is observed. Avoid sleep-based synchronization when a deterministic synchronization primitive is available.

Examples MUST NOT include real credentials, private keys, personal data or production endpoints. Use synthetic fixtures and explicitly configured test destinations. Authentication does not establish authorization. Do not disable certificate validation, isolation or policy checks to simplify an example. External network access, publishing, paid hardware execution and destructive commands require appropriate authorization. Offline examples SHOULD not require an external service unless that dependency is intrinsic to the demonstrated contract. Document cleanup and residual state; local cancellation is not proof of remote termination.

## 13. Reproducibility and evidence

An execution record MUST bind the example revision, source commit, command, toolchain, target, features, dependency resolution, input fixture identity, relevant environment, random seed or sampling policy, observed outcome and exit status. Record skipped or failed checks independently. A successful compile does not prove execution; a successful simulation does not prove hardware performance. A transcript copied from an earlier run MUST retain its historical provenance. Never generate plausible terminal output and label it observed.

Where reproducibility depends on randomness, record the effective seed and algorithm version where available; an implicit seed is not a reproducibility guarantee. Where physical execution cannot be repeated identically, identify the statistical or physical comparison criterion. Redact secrets without removing the evidence needed to establish the claimed property. Evidence retention and access policy remain governed by the relevant security and verification specifications.

## 14. Verification commands and documentation-only boundary

The following are candidate commands, not executed results:

```sh
cargo test --doc
cargo test --doc --all-features
cargo doc --no-deps
```

Select commands according to the actual manifest and approved feature/target matrix. All-features testing does not replace testing individual supported combinations. Cargo documentation and test commands may write build artifacts and access dependency caches or the network; execution requires appropriate workspace scope and offline/locked policy where applicable. Do not change manifests, lockfiles, source, workflows or security policy to make a documentation example pass. Do not assume an example target exists until its declaration or discovery convention is verified. Report missing tooling or dependencies as blockers rather than replacing the real API with a stub. Section 18 of AGENTS.md governs documentation-only assignments; this specification does not authorize executable examples to be added to the repository.

## 15. Lifecycle and compatibility

Draft against a pinned baseline; classify and review the example; verify under its declared conditions when authorized; publish only through the applicable approval workflow; revalidate when dependencies, signatures, semantics, features, target support, diagnostics or security policies change. Deprecation examples MUST identify the supported replacement and migration conditions, or explicitly state that no replacement is established. Historical examples SHOULD remain distinguishable from current guidance. Changing an example must not silently weaken a normative guarantee. Generated references MUST retain source and generation provenance. Duplicate examples SHOULD reference a canonical fixture where doing so preserves standalone comprehension. An example owner MUST be identifiable by component responsibility, not an invented personal assignment.

## 16. Integration contracts

| Boundary | Producer obligation | Consumer obligation | Acceptance evidence |
|---|---|---|---|
| Design → example | Approved contract and prerequisites | Demonstrate only declared behavior | Requirement mapping |
| Source/API → example | Actual exports, types and feature gates | Use canonical paths and signatures | Source comparison and compile check |
| Grammar → language example | Edition, syntax and semantic boundary | Distinguish parse from semantic success | Stage-specific oracle |
| Example → testing | Fixture, expected result and setup | Exercise correct mode and assert behavior | Execution record |
| Example → security | Effects and data classification | Authorize and isolate effects | Policy and cleanup evidence |
| Example → benchmarking | Workload and measurement assumptions | Separate illustrative and observed values | Provenance and uncertainty |
| Example → compatibility | Version and supported environment | Revalidate affected dimensions | Compatibility assessment |
| Example → documentation review | Classification and traceability | Reject unsupported claims | Review disposition |

These are documentation handoff contracts, not new Rust traits or repository permissions. Existing component ownership remains authoritative.

## 17. Review procedure

Review the example against the actual baseline, not memory of an earlier API. Check every import, feature, prerequisite, input and expected output. Trace the claim to the owner. Verify the oracle independently of the demonstrated implementation where feasible. Inspect side effects before running commands. Confirm that negative examples fail for the intended reason. Record actual verification scope and unresolved prerequisites. A reviewer MUST distinguish editorial correctness, contract consistency, compile evidence and execution evidence. If a conflict requires an architectural decision, stop the affected example and escalate rather than altering foundational code. Unrelated examples may proceed only within the authorized scope.

## 18. Mandatory acceptance scenarios

The following are review scenarios, not executed test results. Apply relevant cases and justify non-applicability.

| ID | Condition | Required disposition |
|---|---|---|
| EX-01 | Proposed API shown as existing | Reject claim; relabel proposal |
| EX-02 | Package name used as incorrect library import | Correct against manifest |
| EX-03 | Feature-gated binary invoked without feature | Document prerequisite |
| EX-04 | Feature name implies complete implementation | Reject unsupported inference |
| EX-05 | Private field used in consumer example | Use public API or classify internal |
| EX-06 | Duplicate canonical AST introduced | Reject duplicate representation |
| EX-07 | Parser service constructor unverified | Inject service or mark blocked |
| EX-08 | Recovered parse called semantic success | Correct stage and status |
| EX-09 | Trailing tokens silently ignored | Verify complete consumption contract |
| EX-10 | Unsupported grammar presented as runnable | Mark proposed or correct |
| EX-11 | Markdown snippet assumed doctested | Identify actual harness |
| EX-12 | no_run example claimed executed | Restrict claim to compile evidence |
| EX-13 | ignored example without justification | Require reason and verification plan |
| EX-14 | compile_fail fails from missing import | Reject intended diagnostic claim |
| EX-15 | CI gate green but doctest failed | Report doctest failure separately |
| EX-16 | all-features only used for matrix claim | Require relevant combinations |
| EX-17 | Output transcript fabricated | Reject and label illustrative |
| EX-18 | Historical transcript lacks version | Require provenance |
| EX-19 | Random result compared to invented exact value | Use appropriate oracle |
| EX-20 | Simulation labeled hardware measurement | Correct classification |
| EX-21 | Confidence conventions conflated | Specify interval and decision rule |
| EX-22 | Threshold equality accepted under strict rule | Reject incorrect oracle |
| EX-23 | Search witness labeled exact optimum | Require exclusion evidence |
| EX-24 | Example fixture size treated as architecture cap | Distinguish fixture from policy |
| EX-25 | Resource exhaustion reported as full success | Correct disposition |
| EX-26 | Cancellation request labeled remote termination | Require termination evidence |
| EX-27 | Concurrent example relies on arbitrary sleep | Use synchronization or justify |
| EX-28 | Real token included in snippet | Remove secret and follow incident policy |
| EX-29 | TLS verification disabled for convenience | Reject insecure pattern |
| EX-30 | Authentication treated as permission | Require authorization |
| EX-31 | Paid device job run without approval | Do not execute |
| EX-32 | Offline example silently contacts registry | Disclose and reconcile dependency |
| EX-33 | Destructive command targets production | Reject; isolate fixture |
| EX-34 | Error returned but forbidden effect occurred | Reject security claim |
| EX-35 | Build command modifies unauthorized lockfile | Stop and report scope violation |
| EX-36 | Example needs new source implementation | Record blocker; obtain separate scope |
| EX-37 | Target-specific artifact claimed universally runnable | State adaptation requirements |
| EX-38 | Deprecation example invents replacement | Require approved migration |
| EX-39 | Example changed to hide contract regression | Escalate compatibility conflict |
| EX-40 | Unexecuted checks omitted from report | Require explicit evidence status |

## 19. Completion gates

An example is documentation-ready when its authority, classification, prerequisites, inputs, procedure, oracle, effects and limitations are complete and internally consistent. It is compile-verified only with successful compilation evidence for the stated environment. It is execution-verified only with actual execution and a satisfied oracle. A component is not production-ready merely because examples pass. Required verification that is blocked, skipped or failed MUST remain visible. Documentation-only completion MUST preserve unrelated files and report any checks not executed. Approval, publication and repository mutation are separate operations.

## 20. Outstanding decisions and final declaration

Repository-wide example extraction tooling, persistent example identifiers, supported feature/target matrices, evidence retention and mandatory CI gating require separate approved decisions. The inspected workflow does not establish comprehensive doctest enforcement. This document does not change it. The repository's full example inventory and grammar corpus were not audited for this assignment. No example commands were executed. The specification MUST be reconciled with approved component contracts before integration.

Examples exist to make Zamani understandable, verifiable and maintainable across generations. They MUST preserve canonical ownership, Safe Rust, explicit resources, truthful evidence and POCO-REAF without creating alternative implementations or unauthorized effects.

End of CONTRIBUTION/documentation/examples.md.
