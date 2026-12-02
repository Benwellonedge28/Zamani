# Zamani Source Documentation Specification

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Document | CONTRIBUTION/documentation/source_documentation.md |
| Authority | Root AGENTS.md and applicable approved component contracts |
| Parent | [Documentation](README.md) |
| Status | Proposed normative specification; not an approval or implementation claim |
| Scope | Existing and future source languages, generated sources, crates and components |

## 2. Purpose and jurisdiction

Source documentation MUST communicate the contract that a maintainer needs to preserve, not merely paraphrase statements. It MUST explain why a boundary exists, which assumptions are necessary, and what evidence establishes its guarantees. MUST, SHOULD and MAY retain the meanings in the contribution handbook. This specification specializes documentation procedures; it does not amend the constitution, grant write permission or establish new semantic authority. Approved design contracts precede implementation. Source comments cannot silently amend them. A disagreement between code and contract MUST be investigated rather than resolved by making the comment agree with whichever behavior is convenient.

## 3. Inspected baseline

Repository inspection at commit `86953f4af2459c3a3ebc598397e77fa47938c9af` established that the target path is absent. Root AGENTS.md section 18 explicitly prohibits implementing Rust, changing dependencies, Cargo features, runtime behavior, CI, security policies or deleting implementation in documentation-only assignments. The excerpts of `src/zuir/verify/mod.rs` and `src/quantum/benchmarking/volume_estimator.rs` provide existing documentation conventions. The former declares purpose, authority, ownership, non-ownership, dependency direction, verification policy, scalability, compatibility and freeze criteria. Its documentation explicitly distinguishes dominance from complete SSA verification. The latter distinguishes a pure mathematical estimator from circuit generation, execution and hardware integration, and records future integration paths as future. Its two-sided Wilson interval documentation also illustrates a review hazard: configuring the nominal one-sided two-sigma confidence as a two-sided interval changes the quantile; the two conventions MUST NOT be described as equivalent. These are static observations, not compilation or mathematical test results. No existing source is amended by this document.

## 4. Documentation authority and placement

Module-level Rust `//!` documentation explains the module boundary. Item-level `///` documentation explains the attached item's contract. Ordinary comments explain local rationale and constraints that are not apparent from the implementation. External specifications own cross-file architecture and language semantics; reference them rather than copying independently editable definitions. A public re-export MUST preserve the original item's semantics and document only additional facade-specific admission or compatibility obligations. Private implementation details SHOULD be documented when their preservation is essential to correctness, not because every statement needs a comment. Generated documentation MUST identify the authoritative generator and source input; hand editing generated output requires an approved exception. Non-Rust source MUST use the corresponding language's supported documentation conventions without introducing executable behavior.

## 5. Independent-file-first workflow

Before drafting source documentation, inspect applicable instructions, the approved file contract, actual declarations, callers, tests and feature conditions. Identify canonical upstream identities, errors and traits; record consumers and future integration separately. Resolve incompatible contracts before implementation. A foundational file MUST describe the stable interface needed by downstream files without importing or requiring those unimplemented files. Later adapters consume that interface. Future names are illustrative until approved and verified. A facade MUST document actual exports and not claim that planned modules already exist. A necessary foundational correction requires compatibility assessment, review and an authorized change; independence does not prohibit correcting defects. The contributor MUST record the exact source revision and relevant unresolved dependencies.

## 6. Module documentation contract

Every significant module MUST identify its canonical path, purpose, owning component, authorities, owned and excluded responsibilities, allowed dependency direction, public entry points, applicable safety policy, lifecycle, resource model, compatibility and verification obligations. Document the actual Rust edition and minimum supported compiler from the governing manifest, not from an assumed toolchain. Distinguish architectural data flow from Rust import direction; label arrows. For a facade, explain declaration and re-export policy and whether initialization has side effects. For an adapter, identify translation losses and unsupported capabilities. For an algorithm module, state the mathematical model and assumptions. For an execution module, identify effect boundaries and ownership of external resources. Omit inapplicable headings only when the reason is clear; do not insert meaningless placeholder text. Freeze criteria are requirements to verify, never a statement that checks already passed.

## 7. Types, fields and identities

Public types MUST explain semantic meaning, valid states, construction and mutation rules, identity scope, equality and ordering semantics where relevant, and whether a value is an observation, request, proof, capability declaration or authority receipt. Field documentation MUST specify units, optionality, absence semantics, ownership and valid ranges. An optional limit is not automatically unlimited: identify inherited policy and physical constraints. A public field or enum variant may permit direct construction; do not claim constructor validation protects every value unless the type enforces that invariant. Document conversion loss, checked arithmetic, representation bounds and serialization compatibility. Do not invent a second identity type for an existing canonical identifier. A handle's equality MUST NOT be described as proof of resource availability or permission. For borrowed values, explain lifetime relationships and whether ownership remains with the caller. For secret-bearing types, describe redaction and permitted exposure without including actual secrets.

## 8. Functions and methods

A nontrivial function contract MUST identify inputs, outputs, preconditions, postconditions, failure modes, effects, ownership transfer, resource consumption, concurrency, cancellation and determinism where applicable. Document whether success is partial or complete, and what state remains on failure. For Rust APIs, use meaningful `# Errors`, `# Panics`, and examples where applicable. A fallible API MUST NOT promise recovery from all allocator or process failures. Panic documentation is not authorization to introduce avoidable panics. Describe actual error variants or stable identifiers and conditions, rather than promising only a generic error. If validation is delegated, identify the owner and point of enforcement. Document idempotency scope, retry safety, external effects and unknown outcomes. A getter returning a status is not necessarily a fresh observation of external state. A function that constructs a report MUST NOT be documented as performing verification unless it actually does so.

## 9. Traits, generics and extension contracts

Trait documentation MUST distinguish obligations of callers, implementers and adapters. State associated type semantics, bounds, object-safety expectations where relevant, lifetime constraints, default-method behavior, allowed side effects, required ordering and failure semantics. Identify whether implementations must be thread-safe or merely may be used locally. Do not infer thread safety of a provider from the existence of a shared handle. Explain extension discovery, version negotiation, unknown mandatory extensions and unsupported operations. Generic parameters MUST NOT be described as supporting arbitrary targets when required capabilities are absent. Adding a required trait method, tightening bounds or changing default behavior requires compatibility review. An implementation example MUST not imply that an unregistered extension is trusted or authorized. Document how independent implementations can be tested against the same contract.

## 10. Algorithms and mathematical claims

Document the problem, input domain, assumptions, output interpretation, algorithm choice, termination conditions, numerical representation, precision, error bounds and complexity where relevant. Distinguish worst-case, amortized and expected costs and name the variables. State whether a result is exact, bounded, approximate, statistical or heuristic. A successful heuristic is not an optimality proof. For statistical intervals, identify sidedness, confidence convention and sampling assumptions. For quantum volume, theoretical `2^m` is not experimental achievement; a lower confidence bound must satisfy the applicable protocol threshold. For verification, an individual stage is not full-program proof. Explain why a numerical tolerance is appropriate and distinguish mathematical constants from configurable policies. Do not claim cross-platform bitwise reproducibility without a defined arithmetic and execution model. Reference independently derived test oracles and state which properties remain unverified.

## 11. Resources, concurrency and lifecycle

Document allocation ownership, temporary and retained memory, complexity, externally supplied budgets, accounting units, overflow handling and behavior at exhaustion. No arbitrary fixed architectural limits may be introduced through documentation. Physical and representational limits are real and MUST be identified. Explain cancellation observation points, cleanup obligations, partial effects and whether remote termination is confirmed. For concurrent code, describe shared state, synchronization ownership, ordering guarantees, lock boundaries and callback reentrancy. Distinguish cancellation request from completion, local handle drop from remote release, and resource feasibility from acquisition. Document whether a retry uses the same operation identity or creates a new attempt. For asynchronous interfaces, identify who polls, schedules and owns the future, and whether dropping it cancels work. State the assumptions needed for progress; do not promise deadlock freedom merely because safe Rust is used.

## 12. Domain-specific obligations

| Domain | Required source documentation focus |
|---|---|
| Frontend | Source spans, token ownership, recovery, complete consumption and semantic handoff |
| ZUIR | Canonical identities, effects, verification stages, dialect requirements and semantic preservation |
| Classical | Numeric precision, overflow, memory ownership, complexity and deterministic reductions |
| Quantum | Logical versus physical identity, measurement semantics, noise assumptions, routing and scheduling boundaries |
| Hybrid | Classical feedback, synchronization, cross-domain resource ownership and failure propagation |
| AI | Model identity, preprocessing, stochastic behavior, numerical precision and provider capabilities |
| HDL | Clock and reset domains, timing assumptions, synthesis versus simulation and target constraints |
| Distributed | Partial failure, consistency model, ordering, retries, partition behavior and authority |
| ZHAL/ZUR | Capability versus availability, resource acquisition, isolation and execution lifecycle |
| Danga | Canonical package and artifact identities, resolution, cache validity, offline behavior and publication effects |
| Future domains | Extensible capability and semantic contracts without a closed list of supported substrates |

This register specifies documentation duties, not evidence that every listed component is implemented. POCO-REAF requires explicit adaptation and capability negotiation; it does not imply universal direct execution of every artifact.

## 13. Security and sovereignty

Document trust boundaries, validation responsibility, authorization checks, sensitive data handling, isolation requirements, cryptographic assumptions and external transmission. Distinguish capability, authentication, authorization and enforcement. A receipt alone is not evidence of provider enforcement. Do not expose credentials, private paths, confidential payloads or exploitable undisclosed vulnerability details in public comments. Use synthetic examples. Explain offline behavior and any required external service; do not imply consent to telemetry. Safe Rust is mandatory under the constitution; a safety heading cannot authorize unsafe code. Where an approved exception exists, identify its authority and safety obligations without expanding its scope. Documentation MUST NOT weaken security policy to make an example easier to run.

## 14. Examples and generated documentation

Examples MUST identify whether they are executable, illustrative, compile-fail or feature-dependent. Executable Rust documentation examples must be tested under applicable features and toolchains before claiming success. `no_run` examples establish compilation only when tested; `ignore` examples establish neither execution nor compilation. A compile-fail example MUST fail for the intended reason, not an unrelated missing import. Use actual public paths and valid inputs. Examples involving network, hardware, publication or filesystem effects MUST identify prerequisites and avoid unauthorized effects. Generated docs MUST preserve links and provenance; generation success does not prove correctness of prose. Do not silently add build scripts, dependencies, doctest harnesses or executable source in documentation-only assignments. Source-comment edits require explicit path scope; standalone design-document authorization does not automatically authorize editing Rust files.

## 15. Compatibility and maintenance

Source documentation is part of the public behavioral contract where it promises externally observable behavior. Changes to documented guarantees require compatibility assessment even if signatures are unchanged. Distinguish correction of an inaccurate description from intentional contract change. Preserve stable identifiers and meaningful links. Document feature-specific exports and target restrictions using actual configuration conditions. Deprecated APIs MUST identify replacement and migration requirements when approved, not invent removal dates. When code changes, inspect affected module and item documentation, examples, external specifications and tests. When a design changes, identify source documentation requiring subsequent authorized updates. Do not erase historical rationale needed to understand compatibility. Review generated output against its authoritative inputs.

## 16. Integration contracts

| Consumer or owner | Required handoff | Acceptance condition |
|---|---|---|
| Design specification | Approved file contract and revision | Every source guarantee traces to the contract or an explicitly identified implementation detail |
| Module facade | Actual declarations and exports | Paths and visibility match inspected source; future entries are labelled |
| API compatibility | Public behavior and feature conditions | Changed promises receive compatibility review |
| Verification | Invariants, assumptions and evidence references | Unchecked properties are not called verified |
| Testing | Examples and observable acceptance conditions | Executed, skipped and unexecuted checks remain distinct |
| Security | Trust boundaries and sensitive-data classification | No unauthorized disclosure or implied permission |
| Documentation review | Baseline, scope and discrepancy register | Conflicts resolved or explicitly blocking |
| Repository governance | Authorized paths, diff and completion report | No out-of-scope implementation or publication |

These are logical handoffs, not newly introduced Rust traits or schemas. Existing owners retain their responsibilities.

## 17. Review procedure

Review the exact revision, approved scope and applicable instructions. Compare declarations with documentation, including public fields, constructors, error paths, cfg conditions and re-exports. Trace claims to tests or proofs and record unexecuted checks. Inspect mathematical assumptions and resource semantics independently of editorial quality. Check relative paths against the actual tree, and label proposed paths. Review source snippets for unintended effects. Verify the diff against authorized paths and compare preserved files byte-for-byte where the deliverable is an archive. Report discrepancies with affected contract, evidence and proposed resolution. Do not resolve an architectural conflict through an unauthorized source edit. Review approval, implementation completion and production readiness are separate dispositions.

## 18. Mandatory acceptance scenarios

Each scenario is a required review case where applicable, not a claim that a test has been executed. Record the inspected artifact, observed outcome and evidence for each applicable case.

| ID | Scenario | Required outcome |
|---|---|---|
| SD-01 | Module claims ownership of another component's canonical identity | Reject duplicated authority |
| SD-02 | Planned module listed among existing exports | Require explicit planned status |
| SD-03 | Facade contains an undocumented initialization effect | Require effect contract and review |
| SD-04 | Dependency diagram reverses import direction | Label and correct the relationship |
| SD-05 | Compiler version copied from an unrelated component | Reconcile with governing manifest |
| SD-06 | Public field bypasses validated constructor | Document actual construction boundary |
| SD-07 | Optional budget described as infinite capacity | Identify inherited and physical constraints |
| SD-08 | Identity equality described as authorization | Reject claim |
| SD-09 | Numeric conversion can lose precision | Document loss and applicable failure |
| SD-10 | Error variant omitted from function contract | Identify triggering condition |
| SD-11 | Partial result labelled complete | Correct disposition |
| SD-12 | Panic path described as recoverable error | Distinguish actual behavior |
| SD-13 | Retry follows uncertain external outcome | Require reconciliation and idempotency scope |
| SD-14 | Trait default changes observable behavior | Require compatibility assessment |
| SD-15 | Generic interface lacks target capability | Document unsupported outcome |
| SD-16 | Unknown mandatory extension silently accepted | Reject unsupported guarantee |
| SD-17 | Shared handle claimed to prove provider thread safety | Require actual concurrency contract |
| SD-18 | Heuristic result described as exact optimum | Require proof or correct claim |
| SD-19 | Complexity stated without input variables | Define model and variables |
| SD-20 | Two-sided interval described as nominal one-sided interval | Correct quantile convention |
| SD-21 | Theoretical quantum volume reported as achieved | Require experimental evidence |
| SD-22 | Dominance described as complete SSA verification | Restrict claim to implemented checks |
| SD-23 | Allocation exhaustion silently omitted | Document resource failure boundary |
| SD-24 | Representation width treated as universal architectural cap | Distinguish representation from policy |
| SD-25 | Cancellation request described as remote termination | Require confirmation semantics |
| SD-26 | Dropped future assumed to cancel provider work | Document actual lifecycle |
| SD-27 | Callback may reenter locked state | Document synchronization and review risk |
| SD-28 | Resource feasibility described as reservation | Separate lifecycle states |
| SD-29 | Example includes a real credential | Remove exposure and follow security procedure |
| SD-30 | Provider registration described as trust | Require independent trust and authorization |
| SD-31 | Safe Rust described as proof of absolute security | Reject unsupported claim |
| SD-32 | `no_run` example claimed to have executed | Correct evidence status |
| SD-33 | Compile-fail example fails for missing import | Require intended diagnostic evidence |
| SD-34 | Feature-gated example presented as universally available | Document feature prerequisite |
| SD-35 | Generated comment manually changed without authority | Reconcile generator and scope |
| SD-36 | Public guarantee changed without signature change | Require behavioral compatibility review |
| SD-37 | Documentation-only task changes executable statements | Reject out-of-scope diff |
| SD-38 | Archive contains conflicting versions at same path | Stop and reconcile without silent overwrite |
| SD-39 | Completion criteria listed as passed without execution | Report unexecuted checks |
| SD-40 | New domain requires rewriting canonical documentation model | Use extensible domain-specific obligations |

## 19. Completion gates

A source documentation contribution is ready for review only when its authority, baseline, scope, contracts, examples, dependencies, evidence and limitations are explicit. Required scenarios must have review evidence or justified non-applicability. An unresolved contradiction blocks the affected guarantee. Source compilation, doctests, feature matrices and security checks MUST be reported accurately when applicable; an unexecuted check cannot pass. Documentation-only work does not establish implementation readiness, correctness or production readiness by itself. Preserve all unrelated files. Report created, modified and deleted paths, checks performed, unexecuted checks, limitations, commit and PR status according to AGENTS.md section 81.

## 20. Outstanding decisions and final declaration

Repository-wide automated rustdoc enforcement, machine-readable requirement identifiers, documentation lint configuration, generated documentation publication and evidence retention require separate architectural approval. No new dependencies, fixed operational limits, source files, CI changes or repository permissions are authorized by this specification. The inspected source excerpts do not constitute a whole-repository audit. Existing documentation discrepancies require authorized reconciliation. The permanent objective is source documentation that remains intelligible, verifiable and maintainable across contributors and computational generations: Program Once, Compile Once, Run Everywhere, Anywhere, Forever.

End of CONTRIBUTION/documentation/source_documentation.md.
