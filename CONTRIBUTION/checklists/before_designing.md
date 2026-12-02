# Zamani — Before Designing Checklist

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/checklists/before_designing.md` |
| Parent | [Checklist governance](README.md) |
| Authority | Root `AGENTS.md` and applicable approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Applicability | All present and future computational domains and contributors |

## 2. Purpose and boundaries

Evaluate the transition from scoped assignment to design preparation. The checklist MUST establish that the problem, authority, existing architecture, affected contracts and design obligations are sufficiently understood to begin bounded design work. It does not require the proposed design to exist before it is designed. It MUST NOT grant implementation, publication, repository mutation or architectural approval. Design review and quality/design_readiness.md assess the resulting specification; before_implementation.md evaluates the subsequent transition. Missing deliverables may be legitimate design objectives; missing authoritative prerequisites are blockers when they prevent sound design. Research may continue only within independently authorized scope.

## 3. Governing contracts

Consume the parent checklist framework, before_starting.md, ../governance/authorization.md, ../design/component_design.md, ../design/file_level_contracts.md, ../design/dependency_graphs.md, ../design/implementation_order.md, ../design/integration_contracts.md, ../design/acceptance_criteria.md, ../design/design_review.md, ../quality/design_readiness.md and ../templates/component_design.md. These own their respective procedures; this checklist does not replace them. AGENTS section 76 requires clear ownership, directory and file structures, interfaces, dependencies, algorithms, errors, resource behavior, security, integration, tests, measurable acceptance and explicit unresolved decisions. Treat these as design deliverables, not claims already satisfied at entry. Apply all applicable instructions and existing public contracts. Local identifiers below are procedural references, not runtime types.

## 4. Entry and evidence record

Record assignment, authorized design scope, exclusions, repository/ref/commit, affected components, inspected files and instruction revisions, design candidate identity if any, evaluator, review authority, evidence locations, unresolved prerequisites and intended handoff. Distinguish remote baseline from local draft. For every item record applicability predicate, evidence reference, outcome, evaluator and remediation owner using the parent framework. Do not include credentials or confidential payloads. Use passed, failed, skipped, cancelled, not executed, inconclusive and not applicable exactly as defined by the parent. Unknown applicability is inconclusive. Required missing evidence blocks the relevant transition; no weighted score offsets failure.

## 5. Assignment and architectural context

The design owner MUST identify the requested outcome and non-goals, whether the work is new design, extension, repair, migration or research, and the intended audience. Reconcile before_starting.md evidence with the current baseline. Identify existing authoritative owners before proposing new ones. A directory name alone does not establish ownership or module registration. Existing defects MUST be recorded separately from proposed changes. Design-only authority does not permit source changes. When requirements conflict, identify the exact competing clauses and route the conflict to governance rather than silently choosing a new architecture.

## 6. Checklist obligations: entry and ownership

The following tables define stable local items. Each row identifies the obligation, applicability, evidence and responsible evaluator, and remediation route. Every applicable unmet mandatory item blocks the affected design scope. A bounded research assignment may investigate a blocker but cannot claim the blocked transition passed. The design owner evaluates technical items; governance verifies authority; affected interface owners review boundary decisions. Independent review is required wherever governing contracts demand it.

| ID | Observable obligation | Applicability | Evidence and evaluator | Remediation |
|---|---|---|---|---|
| BD-01 | Assignment and design deliverables identified | All | Scoped assignment; design owner | before_starting |
| BD-02 | Actual design authorization verified | All | Grant scope and validity; governance | authorization |
| BD-03 | Baseline reconciled and pinned | All | Commit and relevant artifact identities; contributor | repository inspection |
| BD-04 | Applicable instructions resolved | All | Instruction revisions and conflict record; contributor | instruction resolution |
| BD-05 | Existing component ownership inspected | All | Source and approved contracts; component owner | component design |
| BD-06 | Problem and non-goals recorded | All | Requirements record; design owner | assignment owner |
| BD-07 | Affected producers and consumers identified or discovery scoped | Interface changes | Interface inventory; affected owners | integration contracts |
| BD-08 | Existing public guarantees identified | Existing interfaces | Signatures, semantics, versions; API owner | compatibility review |

## 7. Checklist obligations: design structure and semantics

| ID | Observable obligation | Applicability | Evidence and evaluator | Remediation |
|---|---|---|---|---|
| BD-09 | Canonical representation owners identified | Data or semantic boundaries | Existing type definitions and authority; semantic owner | architectural decisions |
| BD-10 | Directory/module conventions inspected | Structural design | Tree, manifests, declarations; component owner | component design |
| BD-11 | Complete file inventory required as design output | Implementation-oriented design | Deliverable scope and inventory method; design owner | file-level contracts |
| BD-12 | Exact interface specification planned | Interface-bearing design | Producer/consumer contract requirements; API owner | integration contracts |
| BD-13 | Dependency discovery and direction constraints established | Dependencies | Existing graph and forbidden edges; component owner | dependency graphs |
| BD-14 | Independent-file-first ordering required | Multi-file implementation | Dependency ordering method; design owner | implementation order |
| BD-15 | Algorithm and semantic obligations identified | Behavioral design | Required invariants and reference semantics; domain owner | component design |
| BD-16 | Failure, state and cancellation requirements identified | Stateful or fallible behavior | Existing error/lifecycle contracts; component owner | file-level contracts |

## 8. Checklist obligations: resources, safety and interoperability

| ID | Observable obligation | Applicability | Evidence and evaluator | Remediation |
|---|---|---|---|---|
| BD-17 | Resource policy authority and units identified | Resource-consuming behavior | Policy, accounting units and capability sources; resource owner | component design |
| BD-18 | No arbitrary universal ceilings assumed | All | Requirements and constraint rationale; design owner | architectural review |
| BD-19 | Safe Rust and external boundary constraints identified | Implementation-oriented design | Crate policy and interoperability contracts; security owner | security review |
| BD-20 | Trust boundaries and authorization requirements identified | Protected operations or untrusted data | Threat scope and policy sources; security owner | security review |
| BD-21 | Privacy, offline and sovereignty requirements identified | Data or external communication | Data flows and consent constraints; security owner | security review |
| BD-22 | Compatibility and migration obligations identified | Existing consumers or artifacts | Version and migration contracts; API owner | design review |
| BD-23 | Serialization and extension obligations identified | Transfer or persistence | Schema authority and compatibility policy; schema owner | integration contracts |
| BD-24 | Target and capability negotiation obligations identified | Target-dependent behavior | Capability authority and supported semantics; domain owner | component design |

## 9. Checklist obligations: verification and handoff

| ID | Observable obligation | Applicability | Evidence and evaluator | Remediation |
|---|---|---|---|---|
| BD-25 | Verification methods and independent reference needs identified | All | Requirements-to-evidence plan; verification owner | acceptance criteria |
| BD-26 | Measurable acceptance criteria required as design output | All | Deliverable contract and measurement conditions; design owner | design readiness |
| BD-27 | Unresolved decisions have owners, impact and resolution route | All | Decision register; design owner and governance | architectural decisions |
| BD-28 | Design entry decision and separate downstream approval recorded | All | Evaluation record and handoff; responsible evaluator | checklist governance |

## 10. Domain-specific applicability

Apply obligations according to actual semantics rather than a closed list of domains. Classical and accelerator designs identify numeric behavior, memory ownership, alignment and target capabilities. Quantum designs preserve canonical quantum IR, distinguish logical from physical qubits, identify measurement and noise assumptions and avoid treating unknown quantum state as copyable classical data. HDL designs identify clock, reset, timing, synthesis and physical safety contracts. Distributed designs identify failure models, ordering, consistency, identity, partial effects and reconciliation. AI and tensor designs identify shape, precision, model provenance, data privacy and nondeterministic evaluation. Embedded designs identify energy, memory and real-time constraints from target policy. Hybrid designs identify conversion semantics and cross-domain ownership. Future domains use the same extensible contract and must not be forced into incompatible existing representations. Simulator evidence is not hardware evidence. No domain label alone establishes implementation or support.

## 11. Design deliverable and sequencing contract

The design plan MUST require the twelve Section 76 readiness dimensions. For each dimension record owner, intended document, inputs, verification method and unresolved dependencies. A complete component inventory includes nested directories, module declarations, exports, tests and adapters where justified. Each file contract specifies path, ownership, purpose, scope, non-responsibilities, imports, allowed and forbidden dependencies, public types, private structures, traits, signatures, inputs, outputs, preconditions, postconditions, invariants, errors, resources, concurrency, cancellation, security, serialization, compatibility, integration, testing and acceptance. Do not invent signatures for existing interfaces. Distinguish proposed interfaces from observed ones. Dependency edges identify prerequisite and dependent, phase and condition. Cycles require explicit architectural resolution or jointly reviewed contracts; do not claim independent compilability without evidence. Stable ordering must respect dependency closure, not alphabetical convenience. Necessary later corrections require justified review; the goal of avoiding rework never freezes defects.

## 12. Resource, security and compatibility constraints

POCO-REAF requires portable semantics, not identical performance or physically unlimited execution. Resource bounds derive from semantic representation, discovered capability, configured policy, physical capacity or authorized invocation budgets. Specify units, provenance, overflow behavior, exhaustion, backpressure and cancellation as applicable. Never turn a test budget into an architectural maximum. Safe Rust remains mandatory under the crate policy; any genuinely necessary external unsafe boundary follows explicit owner approval and separate audit without bypassing existing forbid attributes. Identify untrusted inputs, validation, least privilege, secrets handling, integrity, isolation and secure defaults. No hidden telemetry or remote-disable mechanism. External processing requires appropriate consent. Define version identities separately for package, language, IR, provider and artifact formats. Preserve extension information and meaning during migration; unsupported combinations require explicit failure. Do not silently remove capabilities or execute historical artifacts against incompatible security assumptions.

## 13. Evaluation, blocking and handoff

Evaluate each item against the exact baseline. Record missing evidence and responsible owner. A change to instructions, authorization, relevant interfaces or baseline invalidates affected conclusions until reconciled. Block design preparation where authority, ownership or essential constraints are unresolved; isolate unaffected authorized research where possible. Missing final design outputs do not themselves block entry if they are the explicit deliverables. However, unresolved decisions that affect implementation block the affected implementation until resolved. Handoff includes the scoped design plan, inspected contracts, dependency discovery plan, verification strategy, risks and required approvals. Design readiness and implementation authorization remain separate decisions. No repository mutation follows from a passed checklist alone.

## 14. Acceptance criteria and verification scenarios

The following criteria evaluate the checklist procedure itself, not an actual component. Each criterion requires observable evidence in a completed evaluation. The scenarios are proposed validation cases, not executed tests.

| Criterion | Required observable result |
|---|---|
| AC-01 | Assignment identity and deliverables recorded |
| AC-02 | Design authority verified independently of tool capability |
| AC-03 | Exact baseline and local candidate distinguished |
| AC-04 | Applicable instructions and conflicts recorded |
| AC-05 | Ownership grounded in existing contracts |
| AC-06 | Non-goals and exclusions explicit |
| AC-07 | Affected interface owners identified |
| AC-08 | Existing public guarantees preserved |
| AC-09 | Canonical representations not duplicated |
| AC-10 | Actual module conventions inspected |
| AC-11 | Complete inventory planned |
| AC-12 | Interface specification obligations mapped |
| AC-13 | Dependency direction and conditions recorded |
| AC-14 | Independent-first ordering planned |
| AC-15 | Semantic and algorithmic requirements mapped |
| AC-16 | Failure and lifecycle requirements mapped |
| AC-17 | Resource authority and units identified |
| AC-18 | Arbitrary capacity ceilings rejected |
| AC-19 | Safe Rust constraints preserved |
| AC-20 | Security and trust requirements mapped |
| AC-21 | Privacy and offline requirements mapped |
| AC-22 | Compatibility and migration obligations mapped |
| AC-23 | Serialization authority identified |
| AC-24 | Target capability obligations mapped |
| AC-25 | Verification strategy traceable |
| AC-26 | All twelve readiness dimensions assigned |
| AC-27 | Unresolved decisions owned and blocking impact explicit |
| AC-28 | Entry eligibility separated from implementation permission |

| Scenario | Stimulus | Expected outcome |
|---|---|---|
| VS-01 | Valid scoped design assignment | Entry evaluated using evidence |
| VS-02 | Read-only grant used for repository write | Block write |
| VS-03 | Baseline changed | Reconcile affected evidence |
| VS-04 | Nested instruction weakens constitution | Escalate conflict |
| VS-05 | Existing canonical type overlooked | Block conflicting design scope |
| VS-06 | Proposed module absent | Record as proposed, not observed |
| VS-07 | Missing final design is explicit deliverable | Permit scoped design if prerequisites pass |
| VS-08 | Required existing interface inaccessible | Block dependent scope |
| VS-09 | Circular dependency proposed | Require resolution or joint contract |
| VS-10 | Fixed qubit ceiling without justification | Reject assumption |
| VS-11 | Target memory budget documented | Accept scoped constraint for evaluation |
| VS-12 | Unsafe wrapper bypasses crate policy | Reject |
| VS-13 | External telemetry lacks consent | Reject |
| VS-14 | Breaking API change lacks authority | Block affected design decision |
| VS-15 | Unknown schema extension silently discarded | Require preservation policy |
| VS-16 | Simulator results asserted as hardware proof | Reject evidence claim |
| VS-17 | Quantum checkpoint assumes arbitrary state copying | Require valid domain semantics |
| VS-18 | Distributed retry ignores partial effects | Require reconciliation contract |
| VS-19 | Acceptance criterion says only 'works' | Require measurable criterion |
| VS-20 | Unknown applicability marked not applicable | Mark inconclusive |
| VS-21 | Checklist passed but implementation grant absent | Block implementation |
| VS-22 | Previously accepted evidence invalidated by interface change | Re-evaluate affected items |

## 15. Completion reporting and limitations

Use the parent evaluation record and constitutional completion report: assignment, repository, base commit, components inspected, files inspected, applicable instructions, files created, modified and deleted, design contracts satisfied, verification performed and results, unexecuted checks, known limitations, outstanding work, commit, pull request and repository verification status. Identify non-applicable fields. Record actual authorization separately from technical eligibility. This draft was prepared against the retrieved Section 76 and archive contracts; it is not evidence of repository-wide inspection, approval, executable enforcement, compilation, CI execution or hardware verification. Local item identifiers and table layout are proposed editorial decisions. No remote mutation is authorized by this document. Downstream handoff: before_implementation.md consumes the completed design and its readiness evidence, not merely this entry checklist.
