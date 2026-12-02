# Zamani Public API Documentation Specification

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/documentation/api_documentation.md |
| Authority | Root AGENTS.md, particularly sections 16, 18, 58–60 and 63 |
| Parent | CONTRIBUTION/documentation/README.md |
| Status | Proposed normative specification; not an approval or implementation claim |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |

## 2. Purpose and jurisdiction

Every externally consumable interface MUST explain the obligations of callers and implementers, observable outcomes, compatibility commitments and conditions under which those commitments apply. This includes Rust APIs, Zamani language interfaces, CLI commands, extension protocols, provider interfaces, serialized messages and foreign interfaces where applicable. Documentation MUST NOT establish a second semantic authority or grant execution permission. MUST, SHOULD and MAY retain the meanings established by the contribution handbook. A justified SHOULD exception is recorded; a MUST exception requires applicable authority. No document length or arbitrary numerical quota establishes completeness.

## 3. Repository reconciliation

The inspected baseline contains `src/stdlib/contract.rs` and `src/frontend/parser/api.rs`. The target handbook path is absent. Section 58 of AGENTS.md treats public APIs as architectural contracts and requires intentional, documented and authorized breaking changes. The following observations concern inspected source excerpts, not executed tests.

The standard-library contract module defines ContractId, Stability, CompatibilityDimension, CompatibilityPolicy and ChangeImpact. Its authority is standard-library compatibility, not language semantics, compiler compatibility, IR schemas or runtime compatibility. ContractId rejects empty strings, surrounding whitespace and control characters; it does not impose a fixed length or require a dot-separated ASCII namespace. Documentation MUST NOT silently strengthen that grammar. Stability distinguishes Experimental, Development, Preview, Stable, Deprecated and Legacy; it does not measure maturity or availability. Strict is the default CompatibilityPolicy. Versioned and Managed require migration for breaking changes; Unspecified supplies no guarantee. These declarations do not independently authorize breaking changes.

CompatibilityDimension has nine standard dimensions and Custom(String). Its public Custom variant can be constructed without the validating custom constructor; a custom value may have the same display text as a standard variant while retaining different enum identity. Documentation MUST distinguish constructor validation from a type-wide invariant. Resolving this discrepancy is a separate design decision, not a documentation-only code change.

ParserService exposes associated Program, Expression, Type and Item types. The free functions delegate to an injected service; they do not implement grammar recognition. parse_tokens accepts canonical lexer tokens without re-tokenizing them. parse_source requires complete consumption for complete-program parsing; recovered results are not equivalent to complete results. The inspected inline test module declares mock types and deferred implementation comments, not executable contract tests. This does not establish absence of tests elsewhere. The trait's intended behavior is a contract, not proof of every implementation's conformance.

## 4. Authority and public surface inventory

Before documenting an interface, inspect the applicable nested instructions, owning specification, declaration, implementation, re-export chain, feature predicates, callers and relevant tests. Record the exact revision and inspected scope. Distinguish public Rust visibility from an approved supported interface: a public symbol may be experimental, hidden from generated documentation or exposed only through a particular feature. None of these classifications removes existing compatibility obligations without review.

An inventory MUST identify the canonical declaration and supported import paths, interface kind, owner, contract version, availability predicates, stability policy, consumers and evidence. Re-exports MUST point to the canonical contract rather than repeat independently editable semantics. Internal helpers MUST NOT be promoted to supported interfaces merely to simplify examples. Where an inventory is incomplete, mark its scope and block claims of exhaustive coverage.

## 5. Independent-file-first documentation

Design identities, error contracts, primitive values, configuration, limits and foundational traits before dependent API descriptions. Inspect planned consumers before freezing a foundational contract. A dependency edge MUST identify the required symbol and guarantee, not merely a directory name. Distinguish compile-time dependencies, runtime service dependencies, data flow and lifecycle order. Resolve cycles through an approved ownership decision rather than inventing duplicate types or moving implementation into a facade.

For a planned interface, document the exact proposed signature and unresolved dependencies before implementation. For an existing interface, record the actual signature, including generic bounds, lifetimes, associated types, visibility and feature predicates. Never present a proposed signature as available today. Necessary corrections remain possible through compatibility review; independent-file-first does not mean permanently preserving a defect.

## 6. Mandatory API contract record

Each supported interface MUST supply the following information directly or by precise reference to an authoritative contract. A nonapplicable item requires a reason; unknown is not nonapplicable.

| Field | Required content |
|---|---|
| Identity | Canonical path, symbol, interface kind and owner |
| Status | Proposed, implemented or verified claim with evidence scope; separate stability classification |
| Signature | Exact declaration, generic constraints, lifetimes, feature conditions and calling convention where relevant |
| Purpose | Responsibility and explicit non-responsibilities |
| Inputs | Units, encoding, accepted ranges, validation and ownership |
| Preconditions | Caller obligations and enforcement boundary |
| Outputs | Meaning, ownership, completeness and validity conditions |
| Postconditions | State transitions and observable effects on success and failure |
| Invariants | Properties preserved across every permitted construction and mutation path |
| Errors | Stable identifiers, causes, retryability and partial results |
| Resources | Complexity, allocation, budget source and exhaustion behavior |
| Concurrency | Sharing, ordering, synchronization and reentrancy guarantees |
| Cancellation | Observation points, cleanup and uncertain external effects |
| Security | Trust boundary, authorization, sensitive data and isolation |
| Compatibility | Dimensions, policy, versions and migration |
| Integration | Canonical dependencies, consumers and handoff conditions |
| Verification | Positive and negative scenarios, evidence and remaining gaps |

The record complements, not replaces, the complete file implementation contract required by AGENTS.md section 16. Private implementation structures and forbidden dependencies remain required in the owning design even when inappropriate for public rustdoc.

## 7. Types, constructors and traits

Document the meaning of each public field, variant and associated type. Identify whether validation is enforced by private fields and constructors, by a boundary validator, or merely required of callers. Check public enum variants, deserialization, conversions, defaults and mutation methods for alternate construction paths. A validated constructor cannot justify a universal invariant if an alternate public path bypasses it.

Document equality, ordering, hashing, identity scope, canonical encoding and display semantics separately. Display text MUST NOT be described as a lossless identifier unless the contract establishes that property. Distinguish borrowed views, owned values, shared handles and external resource leases. A Clone implementation does not necessarily allocate an independent resource or extend a lease.

Trait documentation MUST separate implementer obligations from caller obligations, identify required and provided methods, associated type relationships, object-safety constraints where relevant, and permitted side effects. A default method MUST NOT be assumed to provide production behavior merely because it compiles. Document whether downstream implementations are supported, sealed or restricted. Adding a required method or strengthening a bound can break existing implementers even when existing call sites still compile.

## 8. Functions, results and errors

Document the normal outcome and every meaningful failure class. State whether input is consumed, copied, borrowed or retained. For mutating operations, identify which state may change before an error is returned. For transactions, identify the actual commit boundary, rollback guarantee and recovery obligations; never promise rollback of an irreversible external effect.

A Result success value may still describe partial completion, an unsupported operation or an unverified result if the owning contract permits it. Explain both transport-level and domain-level status. Stable error identifiers MUST be distinguished from human-readable messages. Specify retry safety, idempotency keys where supported, and conditions requiring reconciliation rather than retry. Document panic conditions honestly; malformed user input must not be normalized into an undocumented panic contract. Process termination from allocator failure must not be described as recoverable unless the implementation establishes that behavior.

## 9. Resource, concurrency and cancellation contracts

Describe time and space complexity with defined input variables and assumptions. Separate worst-case bounds, expected behavior and measurements. Distinguish mathematical constraints, representation limits, configured budgets, discovered physical capabilities and temporary availability. Do not impose a universal qubit count, tensor rank, identifier length, thread count or memory ceiling for documentation convenience. Unlimited policy does not imply infinite resources.

Document allocation ownership, reservation lifetime, accounting, release and exhaustion behavior. State whether operations block, yield, spawn work or merely construct a future. Send and Sync bounds are not evidence of fairness, atomicity or distributed consistency. Specify lock and callback boundaries, ordering, reentrancy, backpressure and observable race outcomes. Cancellation requests, acknowledgement, cleanup and remote termination are distinct events. Dropping a future or handle does not establish remote cancellation. Document which outcomes remain unknown and how callers reconcile them.

## 10. Versioning and compatibility

Keep package, language, grammar, compiler, IR, runtime, protocol, serialization and API contract versions distinct. Use the canonical version type within its owning domain. Do not infer compatibility solely from version numbering or a stability label. Assess source, binary, behavioral, semantic, data, serialization, portability, extension and normative documentation dimensions independently where applicable. Unknown dimensions require explicit handling; do not collapse custom dimensions by display text.

Rust layout and ABI are not stable merely because a type is public. Document binary compatibility only where an approved representation and calling convention exist. Changes to default features, trait bounds, enum exhaustiveness, error classifications, ordering, resource policy and documented behavior may be breaking even without signature changes. Deprecation is not immediate removal. State the replacement, reason, migration procedure, known losses and removal conditions when approved; do not invent a removal date. Preserve historical contracts and migration guidance under applicable retention policy.

## 11. Domain-specific obligations

| Area | Required API documentation boundary |
|---|---|
| Frontend | Source encoding, token/span identity, EOF, recovery, AST ownership and syntax versus semantics |
| ZUIR | Canonical representation, dialect requirements, verification scope and incomplete evidence |
| Classical | Numeric precision, overflow, rounding, layout and algorithm assumptions |
| Quantum | Logical identity, measurement semantics, noise assumptions and capability versus allocation |
| Hybrid | Classical/quantum handoff, feedback timing, result correlation and failure propagation |
| Distributed | Identity, consistency model, partition behavior, delivery guarantees and uncertain outcomes |
| AI | Model identity, input/output schema, stochastic behavior, provenance and privacy |
| HDL and accelerators | Elaboration versus execution, timing units, target constraints and representation |
| ZHAL and ZUR | Capability discovery, authorization, resource leases, execution lifecycle and isolation |
| Danga and tooling | Command/API version, workspace effects, offline behavior, artifact identity and transaction boundaries |
| Future domains | Namespaced extension contracts, unsupported mandatory semantics and negotiation without closed-world assumptions |

These categories establish documentation obligations, not implementation existence. POCO-REAF requires explicit preservation of computational intent and adaptation conditions; it does not guarantee direct execution of every artifact on every target.

## 12. Security, privacy and sovereignty

Identify the trust boundary for every effectful API. Authentication, authorization, capability discovery, feasibility and resource acquisition are distinct. A descriptor or receipt is not proof of enforcement. Document required authorization at the effect boundary, scope, expiry and revocation. Never embed credentials, private repository tokens, personal data or production endpoints requiring secrets in examples. Use synthetic fixtures and approved local substitutes. Describe redaction and retention obligations without exposing protected implementation details. External telemetry, provider communication and network access MUST NOT be implied by a local API description; identify their authorization and offline alternatives. Safe Rust is mandatory under the constitution but is not proof of semantic correctness, security or isolation.

## 13. Examples and generated API references

Examples MUST identify the actual import path, required feature configuration, version, inputs and expected outcomes. Distinguish executable examples, compile-only examples, negative compile tests, pseudocode and proposed interfaces. Do not use ignored examples to conceal broken contracts. An executable example MUST be verified under its declared configuration before claiming success. A documentation-only task may describe future code in Markdown but MUST NOT introduce executable source or modify Cargo or CI without separate authorization.

Generated API documentation MUST preserve canonical links, feature availability, deprecation notices and contract references. Inspect actual Cargo configuration before prescribing commands. `cargo doc --no-deps` and `cargo test --doc` are candidate verification commands, not evidence of execution; select the authorized package and feature configuration first. Build scripts and doctests may execute code or access resources, so verify their effects and authorization. A generated page is not proof of semantic conformance. Missing or broken intra-doc links must be reported, not silently replaced with guessed paths.

## 14. Integration and evidence handoff

Each API boundary MUST identify producer, consumer, canonical input/output types, validation owner, error mapping, ownership transfer, version negotiation and resource/security obligations. Adapters preserve mandatory semantics or reject unsupported operations explicitly. They must not silently substitute a different error meaning, downgrade verification, or introduce a competing identity. Document feature-disabled behavior and distinguish unavailable provider from unsupported operation.

For ParserService, the lexer owns tokens and spans, the parser service owns syntax recognition contracts, and semantic analysis owns type and effect validation. A recovered AST may be useful to tooling but cannot be admitted as a complete valid program without the downstream gates. A facade delegates rather than claiming to perform the underlying algorithm. For standard-library compatibility metadata, a declared policy is input to compatibility review, not evidence that the change has been approved or that consumers remain compatible.

## 15. Lifecycle and review

Draft against a pinned repository revision; reconcile existing public contracts; classify claims; complete the inventory and interface records; review downstream dependencies; verify authorized examples and compatibility evidence; obtain approval; publish under the appropriate version; maintain historical references. Before integration, recheck the base revision and affected paths. If the base changes, identify impacted claims and reverify them. Editorial corrections that change a normative guarantee require compatibility review even when no source changes. Record unresolved decisions and block affected readiness claims. Do not automatically update source to match a mistaken document or weaken the document to hide a defect.

## 16. Integration contracts

| Contract | Producer → consumer | Admission and rejection |
|---|---|---|
| Authority | Governance → API author | Valid scoped authorization and applicable instructions; reject scope expansion |
| Design | Owning file specification → API reference | Exact signatures and invariants; block unresolved contract decisions |
| Source | Canonical declaration → generated reference | Revision and feature predicates match; flag drift |
| Compatibility | API owner → compatibility reviewer | Per-dimension impact and policy; reject unapproved breaking changes |
| Security | Policy owner → effectful API | Trust boundary and enforcement evidence; reject implied grants |
| Resources | Resource owner → API consumer | Budget, lease and cleanup semantics; reject silent exhaustion |
| Verification | Test/proof owner → documentation reviewer | Scoped evidence and actual outcomes; reject fabricated or missing evidence claims |
| Publication | Approved document → handbook/release consumer | Versioned reference, migration and integrity; block stale or conflicting publication |

These are documentation handoffs, not new Rust traits, services or wire schemas. Existing canonical owners remain authoritative.

## 17. Maintenance and conflict resolution

Maintain a traceable relationship between each public guarantee and its authoritative design, declaration and verification evidence. Record the affected revision, feature set, consumer and observed discrepancy. Classify whether the issue is a documentation defect, implementation defect, design gap or compatibility conflict. A documentation-only correction may clarify verified behavior but must not silently authorize a changed guarantee. Escalate unresolved authority conflicts through governance. Preserve both conflicting versions until reconciliation is approved. Keep examples synchronized with supported versions; historical examples must be clearly labeled. Avoid external links as the sole source of essential engineering requirements so offline contributors can understand the contract.

## 18. Mandatory acceptance scenarios

These are review scenarios, not executed test results. Each applicable scenario requires recorded evidence; a failed or unknown mandatory scenario blocks the corresponding claim.

| ID | Scenario | Expected review outcome |
|---|---|---|
| API-01 | Public function has no canonical path | Reject incomplete inventory |
| API-02 | Re-export duplicates conflicting semantics | Resolve at owning declaration |
| API-03 | Proposed method described as implemented | Correct claim classification |
| API-04 | Feature-gated symbol shown unconditionally | Record exact feature predicate |
| API-05 | Stable label used as maturity proof | Reject inference |
| API-06 | ContractId described as ASCII-only | Correct against actual validation |
| API-07 | Custom variant bypasses constructor | Record alternate construction path |
| API-08 | Custom display equals standard dimension | Preserve distinct identity |
| API-09 | Strict policy treated as migration approval | Require separate authorization |
| API-10 | Unspecified policy presented as stable guarantee | Reject claim |
| API-11 | Trait adds required method | Assess downstream implementer impact |
| API-12 | Generic bound strengthened | Assess source compatibility |
| API-13 | Public Rust type assumed stable ABI | Require explicit ABI contract |
| API-14 | Enum variant addition affects exhaustive match | Assess source impact |
| API-15 | Default value changes behavior | Assess behavioral impact |
| API-16 | Error message parsed as stable identifier | Require canonical error contract |
| API-17 | Success contains incomplete result | Document domain status separately |
| API-18 | Mutation fails after partial effect | Document postcondition and recovery |
| API-19 | Retry after uncertain remote outcome | Require reconciliation or proven idempotency |
| API-20 | Dropped future assumed remote termination | Reject unsupported guarantee |
| API-21 | Clone assumed independent lease | Document actual resource ownership |
| API-22 | Send/Sync assumed fairness | Reject unsupported concurrency claim |
| API-23 | Arbitrary qubit ceiling introduced | Require actual capability or budget basis |
| API-24 | Unlimited budget described as infinite memory | Correct representation |
| API-25 | Complexity claim lacks input variables | Require model and assumptions |
| API-26 | Parser tokens reinterpreted from legacy API | Require canonical adapter or rejection |
| API-27 | Recovered AST described as complete | Preserve completion distinction |
| API-28 | Parser trait declaration treated as test proof | Require implementation evidence |
| API-29 | Mock declarations described as executed tests | Reject fabricated evidence |
| API-30 | Example uses nonexistent constructor | Correct or label proposed |
| API-31 | Doctest not executed | Mark unverified |
| API-32 | Example contains credential | Remove and follow security procedure |
| API-33 | Capability descriptor treated as authorization | Reject implied grant |
| API-34 | Provider unavailable treated as unsupported forever | Preserve availability distinction |
| API-35 | Adapter drops mandatory extension semantics | Reject silent downgrade |
| API-36 | Deprecation treated as immediate removal | Require lifecycle and migration review |
| API-37 | Documentation changes normative guarantee | Require compatibility assessment |
| API-38 | Base revision changes during review | Reconcile affected evidence |
| API-39 | Documentation-only task modifies Cargo feature | Reject unauthorized change |
| API-40 | ZIP entry exists but differs from reviewed draft | Preserve both and reconcile before publication |

## 19. Completion gates

A document is ready for review only when the applicable API inventory, signatures, ownership, status, contract fields, integration boundaries and acceptance scenarios are complete and grounded. Approval requires authorized review and resolution of blocking conflicts. Implementation readiness requires approved design contracts; implementation conformance requires separate verification. Production readiness requires the applicable component and release gates, not merely documentation approval. Report exact files inspected, revision, checks performed, unexecuted checks, limitations, and any repository effects. No empty evidence set, generated reference or successful ZIP check establishes API correctness.

## 20. Outstanding decisions and final declaration

Repository-wide machine-readable API inventory schema, persistent requirement identifiers, automated rustdoc enforcement, feature-matrix publication and retention policy require separate approval. The custom compatibility-dimension construction and display ambiguity identified in section 3 requires owning-component review before any implementation change. Parser service conformance and complete test coverage were not verified by this documentation assignment. Relevant source excerpts were inspected, not the entire repository. No executable tests, source changes, commits or pull requests were performed.

This specification is subordinate to AGENTS.md and approved component contracts. It preserves Safe Rust, independent-file-first development, canonical ownership, explicit resource policies, honest verification and POCO-REAF. No public API guarantee may be invented to make documentation appear complete.

End of CONTRIBUTION/documentation/api_documentation.md.
