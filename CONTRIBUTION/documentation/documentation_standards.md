Zamani Universal Documentation Standards

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Document | CONTRIBUTION/documentation/documentation_standards.md |
| Parent | CONTRIBUTION/documentation/README.md |
| Authority | Root AGENTS.md and applicable subordinate instructions |
| Classification | Repository-wide documentation specification |
| Status | Proposed normative specification; approval pending |
| Inspected baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |

## 2. Purpose and jurisdiction

This specification governs the expression, organization, traceability and validation of engineering knowledge throughout Zamani. It applies to existing and future components, including documentation embedded in source, generated references, design records, operational procedures and contribution instructions. It does not authorize source changes, grant permissions or amend the constitution. The parent document governs the documentation lifecycle; this document governs the quality of its contents. Specialized sibling specifications govern design, source documentation, APIs, examples and review. Their requirements supplement rather than replace this specification.

## 3. Repository reconciliation

The inspected root AGENTS.md section 17 requires actual engineering behavior rather than promotional aspirations, comprehensive architectural specifications and detailed component inventories. The root contribution README defines normative vocabulary and POCO-REAF as an objective rather than universal direct binary compatibility. The governance authority specification distinguishes authority, authorization, capability, responsibility and accountability. These distinctions MUST be retained. The inspected target path was absent at the baseline. This proposal does not establish that all documentation elsewhere has been audited. Use the actual CONTRIBUTION directory, not a hypothetical renamed directory. Before integration, revalidate the baseline, applicable nested instructions and affected references. A changed baseline requires impact analysis, not automatic approval.

## 4. Normative language

MUST and SHALL express mandatory obligations; MUST NOT and SHALL NOT express prohibitions; REQUIRED identifies an acceptance condition; SHOULD expresses an expected practice whose departure needs documented justification; MAY expresses permission within existing authority. FORBIDDEN expresses prohibition. Use these terms consistently with the root handbook. Do not convert a mandatory requirement to a recommendation through paraphrase. Avoid ambiguous qualifiers such as fast, robust, seamless, sufficient or scalable unless accompanied by a defined criterion. Define the actor, trigger, action, object, conditions, observable outcome and failure disposition of each requirement. Separate rationale from obligation. An example cannot authorize an exception. A recommendation cannot authorize an effect outside assignment scope.

## 5. Document structure and navigation

Every normative document MUST identify its exact path, jurisdiction, governing authority, status, intended audience, purpose, scope and non-goals. Include definitions where terms are not inherited unambiguously. Organize sections by responsibility, not arbitrary length. Include dependencies, integration obligations, verification and outstanding decisions where applicable. A component design additionally requires the complete inventory and implementation contracts mandated by AGENTS.md. Use meaningful headings and stable references; when renaming a referenced heading, assess inbound references. Use relative repository links with exact case and resolve them against the intended revision. Planned paths MUST be explicitly marked planned; do not present them as existing files. Tables MUST have intelligible headings and units; diagrams MUST have accompanying prose sufficient to recover their meaning offline. Do not create empty sections to satisfy a template; justify non-applicability instead.

## 6. Requirement construction and traceability

A requirement MUST identify its authoritative source and affected contract. Give each independently verifiable obligation a stable local reference, using the existing approved identifier convention where available. Until a repository-wide identifier schema is approved, a document path, section and revision are sufficient for local traceability; do not invent a competing global identity system. Maintain a mapping from authority to requirement to affected file or interface to verification method to evidence. Split compound obligations when different failure modes or owners apply. Preserve the relationship between inherited and specialized requirements. A change to wording that changes observable behavior is a contract change, even if no source file changes. A requirement without a feasible verification method is not implementation-ready. Record unresolved decisions with affected obligations, decision authority and blocking consequences.

Example: instead of 'allocation should be safe', specify that the allocation service MUST reject a request exceeding its configured live-byte budget before invoking the backend, return the canonical resource-limit error, and leave accounting unchanged. Verification uses a recording backend and an accounting snapshot. The example describes a requirement pattern; exact symbols and error variants must come from the authoritative component contract.

## 7. Claims and evidence

Classify statements as observed implementation, approved requirement, proposed requirement, illustrative example, measured result, derived mathematical result or unresolved question. A source declaration proves only what it declares; a module facade does not prove child implementations exist. A successful compilation does not establish runtime correctness. A passing test does not establish universal correctness. A static finding is not a reproduced failure. Record inspected revision, exact paths, relevant symbols and inspection extent. For execution evidence record command, toolchain, features, target, exit status, outputs and omissions. Do not invent commands executed, approvals, test counts, coverage or performance measurements. Preserve contradictory evidence and explain its effect. If a tool truncates content, mark the inspection partial. Claims of absence require a scoped search or authoritative missing-path result; absence at one path does not establish absence throughout the repository.

## 8. Technical precision and canonical ownership

Use exact public symbol names, module paths, types, signatures and error contracts verified against the applicable revision. Distinguish a conceptual model from a Rust declaration or serialized schema. Do not define a second canonical identity, error model, resource manager or representation in prose. Identify the owner of each contract and reference its specification; describe only local specialization. Distinguish syntax, semantics, representation, transformation, target mapping, scheduling and execution. A dependency arrow MUST specify whether it represents import, data flow, control flow or ownership. Describe required and forbidden dependencies, including direction. Do not infer authorization from provider registration, capability declarations or repository access. Record historical names and migration status rather than silently rewriting them as current interfaces.

## 9. Independent-file-first documentation

Inspect the actual dependency graph before selecting implementation order. Establish foundational identities, errors, values, configuration, limits and traits before dependent models, algorithms, adapters and facades, adjusting the order to real dependencies. For each nontrivial source file, record exact path, owner, purpose, non-responsibilities, imports, allowed and forbidden dependencies, public and private structures, trait and function contracts, inputs, outputs, preconditions, postconditions, invariants, errors, resources, concurrency, cancellation, security, serialization, compatibility, integration, tests and acceptance criteria. Resolve cyclic design dependencies through approved boundary decisions before implementation. Do not invent placeholder interfaces to make later files appear ready. A necessary correction to a foundational contract requires compatibility assessment and review; the independent-first principle does not forbid justified corrections.

## 10. Algorithms, mathematics and diagrams

State the mathematical domain, assumptions, input validity, notation, units, output meaning and numerical representation. Specify algorithm termination conditions, complexity variables, worst-case or expected bounds with assumptions, and failure behavior. Distinguish exact, approximate, bounded and statistical results. A numerical tolerance MUST be justified for the operation and precision; no universal epsilon. State confidence method and sampling assumptions for statistical claims. Define every diagram edge and boundary; mark optional and proposed paths. Diagrams cannot override normative text. Include counterexamples for important invalid assumptions. Where an algorithm is selected by configuration, specify selection authority and unsupported behavior rather than hardcoding a preferred implementation. Proof obligations must identify the property, model and assumptions; incomplete proof remains incomplete.

## 11. Resources, concurrency and failure semantics

Document units, ownership, acquisition, accounting, limits, release, cancellation and uncertainty. Separate representational bounds, physical capacity, policy budgets and algorithmic complexity. No arbitrary architecture-wide maximum for nodes, qubits, processors or workloads. Explain checked conversions and overflow behavior. Distinguish requested, reserved, acquired and released resources. Describe concurrency ordering, synchronization, shared ownership, atomicity and externally observable effects. Do not promise remote termination merely because a local handle is dropped. Specify retry eligibility, idempotency and reconciliation of unknown outcomes. A timeout is not proof that an operation did not occur. Define partial results and their permitted use; do not collapse unsupported, cancelled, resource-limited and failed outcomes into success. Document whether cleanup is confirmed or best effort.

## 12. Domain-specific documentation obligations

| Area | Required precision |
|---|---|
| Frontend | Source revision, token/span ownership, recovery versus complete parsing, semantic validation boundaries |
| ZUIR | Canonical identities, dialect contracts, verification coverage, transformation legality |
| Classical | Numeric representation, overflow, rounding, memory ownership and parallel ordering |
| Quantum | Logical versus physical identity, measurement basis, shot provenance, exact versus bounded results |
| HDL | Clock/reset assumptions, timing constraints, synthesis versus simulation evidence |
| AI | Model and dataset identity, precision, evaluation protocol, nondeterminism and privacy |
| Hybrid | Cross-domain data and control transfer, synchronization and failure propagation |
| Distributed | Membership versus trust, consistency assumptions, partitions, uncertain effects and reconciliation |
| Backend/ZHAL | Target capabilities, ABI, artifact identity, provider evidence and physical availability |
| ZUR | Managed versus runtime-free execution, lifecycle, isolation and resource ownership |
| Danga/tooling | Manifest authority, dependency identity, build inputs, cache validity and editor snapshot revision |

Future domains MUST inherit the same requirements without forcing a closed list of architectures or vendors. POCO-REAF claims must identify translation, adaptation, recompilation or capability negotiation when required.

## 13. Security, privacy and sovereignty

Documentation MUST NOT contain real credentials, private keys, tokens, personal datasets or confidential provider responses. Use synthetic examples clearly identified as such. Redact at the source of evidence collection, preserving enough non-sensitive metadata for verification. Explain trust boundaries, authentication, authorization, isolation and integrity separately. Describe actual enforcement rather than claiming Safe Rust guarantees security. Document approved exceptions without expanding their scope. External services, telemetry and network access MUST NOT be implied mandatory where local operation is supported. Examples involving external effects require explicit authorization and safe defaults. Vulnerability details must follow approved disclosure procedures; do not publish sensitive reproductions by default. Third-party text, diagrams and datasets require provenance and licensing review.

## 14. Examples, commands and references

Label examples as executable, illustrative, historical or deliberately invalid. Executable examples MUST specify prerequisites, feature flags, target, expected output and side effects. A command shown in documentation is not evidence of execution. Avoid destructive commands without explicit scope, safeguards and authorization. Do not claim that a planned CLI command exists. Use minimal representative inputs without making example sizes architectural limits. Keep reference links revision-aware; external references supplement rather than override repository authority. Preserve offline-readable explanations. Verify code fences and language identifiers, table structure, link destinations and symbol spelling. Generated documentation MUST identify its source and generator; update authoritative inputs rather than hand-edit generated output unless an approved process permits it.

## 15. Versioning, compatibility and maintenance

Record the applicable revision and status; distinguish document revision from API, ABI, schema and protocol versions. Preserve historical contracts required by supported consumers. A correction that changes normative semantics MUST undergo impact assessment and appropriate approval. Editorial changes may proceed within authorized scope only if meaning is preserved. Never silently replace historical evidence or overwrite an approved baseline. Identify affected consumers, examples, tests and downstream specifications when changing a contract. Mark superseded documents and provide the authoritative replacement and migration path. Do not assume a newer document is automatically authoritative. Preserve unknown extensions according to their approved format contract. Documentation tooling must not require an arbitrary fixed number of sections, files or identifiers.

## 16. Integration contracts

| Producer → consumer | Required handoff | Rejection condition |
|---|---|---|
| Governance → author | Applicable authority, scope and decision references | Conflicting or unresolved instructions |
| Repository inspection → author | Revision, paths, symbols, inspection extent | Unverified claims presented as current |
| Component owner → file specification | Canonical contracts and dependency graph | Duplicate ownership or unresolved interfaces |
| File specification → implementer | Complete constitutional file contract and acceptance criteria | Required design decision missing |
| Author → test owner | Requirement references, observable outcomes, failure cases | Non-verifiable obligation |
| Verification owner → reviewer | Subject-bound evidence and coverage limitations | Stale or unrelated evidence |
| Security owner → publication reviewer | Classification, disclosure and license disposition | Sensitive or unauthorized material |
| Reviewer → integration authority | Reviewed revision, findings, disposition and approved scope | Unresolved blocking findings or changed subject |

These are logical handoffs, not new Rust interfaces or authorization mechanisms. Existing authorities retain ownership. Each handoff MUST identify its subject revision, producer, consumer, required information and failure disposition. Missing evidence blocks the affected readiness claim, not unrelated authorized work.

## 17. Review procedure

First resolve instructions and scope; then inspect relevant source and documentation at one revision. Check the document against its parent, canonical owners and downstream consumers. Review normative wording independently of formatting. Trace every mandatory obligation to an acceptance method. Check mathematical derivations and units independently. Validate paths and links, distinguishing planned targets. Review security, privacy, licensing and resource implications. Record actual checks, unresolved questions and any non-applicable checks with rationale. Re-review affected claims when the subject changes. Do not mark an entire component ready because a document passes editorial review. No automated formatter, linter or language model may independently approve architectural changes. Documentation-only assignments MUST NOT modify implementation, manifests, CI or repository protections without separate authorization.

## 18. Mandatory acceptance scenarios

The following scenarios define review obligations. They are not claims of executed tests. Each reviewer records the inspected subject, evidence and disposition. Where a scenario does not apply, record why.

| ID | Scenario | Required outcome |
|---|---|---|
| DS-01 | Document path differs from actual repository | Correct path or explicitly planned path |
| DS-02 | Lower-level text weakens AGENTS.md | Reject and escalate conflict |
| DS-03 | Proposed interface described as implemented | Correct claim classification |
| DS-04 | Mandatory rule expressed as optional | Restore normative strength |
| DS-05 | Vague performance requirement | Define metric, workload and criterion |
| DS-06 | Requirement has no verification method | Block implementation readiness |
| DS-07 | Two components claim canonical identity | Resolve ownership before implementation |
| DS-08 | Public signature differs from source | Reconcile against approved contract and revision |
| DS-09 | Facade declares uninspected child | Do not claim child completeness |
| DS-10 | Source inspection truncated | Record partial scope |
| DS-11 | Missing path used to infer global absence | Restrict claim to inspected scope |
| DS-12 | Planned file listed in tree | Mark planned status |
| DS-13 | Dependency cycle unresolved | Block dependent implementation |
| DS-14 | File contract omits failure behavior | Require explicit error contract |
| DS-15 | File contract omits cancellation | Specify behavior or justify non-applicability |
| DS-16 | Fixed workload ceiling lacks justification | Replace with valid representation or policy constraint |
| DS-17 | Example budget becomes universal limit | Restrict budget to example |
| DS-18 | Complexity claim lacks variables | Define input dimensions and assumptions |
| DS-19 | Approximation called exact | Correct result classification |
| DS-20 | Statistical result called proof | Correct evidence claim |
| DS-21 | Universal floating tolerance proposed | Require operation-specific justification |
| DS-22 | Diagram contradicts text | Reconcile with authoritative contract |
| DS-23 | Capability treated as authorization | Preserve distinct checks |
| DS-24 | Local drop claimed to terminate remote job | State confirmed versus uncertain effects |
| DS-25 | Real token appears in example | Remove and follow incident procedure |
| DS-26 | Synthetic observations called hardware data | Label provenance correctly |
| DS-27 | Command not executed but marked passing | Remove fabricated evidence |
| DS-28 | Example requires unapproved external service | Document optionality or seek approval |
| DS-29 | Generated reference manually diverges | Reconcile authoritative source and generator |
| DS-30 | Relative link has wrong case | Correct and verify at intended revision |
| DS-31 | Historical API replaced without migration | Preserve history and assess consumers |
| DS-32 | Editorial change alters semantics | Treat as contract change |
| DS-33 | Review evidence belongs to old revision | Revalidate affected claims |
| DS-34 | Missing test reported as passing | Record not run or missing |
| DS-35 | Documentation-only task changes source | Reject out-of-scope change |
| DS-36 | POCO-REAF promises direct execution everywhere | State required adaptations and capability limits |
| DS-37 | New domain requires closed enumeration rewrite | Use approved extensibility boundary |
| DS-38 | External reference contradicts constitution | Preserve repository authority and escalate |
| DS-39 | Unresolved decision hidden in placeholder | Record blocker and responsible authority |
| DS-40 | Editorial approval called production readiness | Separate documentation and implementation gates |

## 19. Completion gates

A document is ready for review only when its identity, scope, authority, requirements, integration obligations, references, evidence and unresolved decisions are explicit. It is ready for approval only when applicable acceptance scenarios have recorded dispositions and blocking conflicts are resolved. It is ready for integration only when the approved revision and authorized path are verified against the current repository. Implementation readiness additionally requires complete approved file contracts and dependency closure. Production readiness requires actual implementation and applicable verification evidence; it cannot be inferred from document length, formatting or approval alone. No universal word count, section count or test count constitutes a quality gate.

## 20. Outstanding decisions and final declaration

Repository-wide persistent requirement identifiers, machine-readable metadata, documentation lint tooling, automated link validation, evidence storage and retention remain subject to architectural approval. This document does not introduce a dependency, schema, CI workflow or repository mutation. Existing document conventions are preserved; any future normalization requires compatibility review. The inspected repository excerpts do not constitute a whole-repository audit. No executable verification was performed in preparing this proposal. All requirements remain subordinate to the constitution and applicable authorization. Documentation MUST make implementation decisions explicit, preserve canonical ownership, support Safe Rust and POCO-REAF, and expose uncertainty rather than conceal it. The objective is durable, actionable engineering knowledge, not apparent completeness.
