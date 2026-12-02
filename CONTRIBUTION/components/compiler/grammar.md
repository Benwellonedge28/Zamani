# Zamani — Grammar

## 1. Document identification

| Property | Value |
|---|---|
| Document | Grammar |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/components/compiler/grammar.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/components/compiler/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Govern authoritative syntax definitions and reproducible generation.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope.

## 4. Authority and scope

Resolve root and nested AGENTS.md, owner authorization, approved decisions and component contracts before work. Report conflicts and unresolved interfaces. This document does not authorize source changes.

---

## 5. Syntax ownership

Define lexical and syntactic productions, precedence, associativity, ambiguity resolution and recovery boundaries. Semantic legality belongs to semantic analysis.

---

## 6. Generation

Identify authoritative grammar and generator version from the pinned tree. Record invocation, options and generated outputs. Do not manually patch generated parser files.

---

## 7. Evolution

Classify syntax changes by compatibility; provide migration examples and distinguish reserved syntax from implemented semantics.

---

## 8. Verification

Test accepted and rejected productions, precedence, Unicode and malformed input; compare regenerated outputs and report unexplained differences.

## 9. Integration and evidence

Record the pinned revision, applicable file contracts, producer and consumer interfaces, dependency order and verification outcomes. Preserve Safe Rust, POCO-REAF and configurable or negotiated resource budgets. Report unavailable evidence.

## 10. Prohibited practices

Do not invent repository interfaces, conceal unsupported behavior, bypass verification or introduce arbitrary architectural ceilings. Do not treat planned functionality as implemented.

## 11. Acceptance and maintenance

Review each requirement against approved component designs and map it to inspection, tests or proof. Record unresolved decisions before implementation. Update through the governance amendment process when contracts change.

---

## 12. Authority register and repository baseline

This contribution procedure supplements, and does not amend, the language definition. The inspected baseline is commit `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`. The following register distinguishes authority from evidence of implementation.

| Authority | Responsibility | Contribution obligation |
|---|---|---|
| `grammar/DESIGN.md` | Grammar architecture and freeze governance | Preserve ownership and integration boundaries. |
| `grammar/specification/` | Human-readable normative syntax and meaning | Resolve language changes here before implementation. |
| `grammar/spec/` | Machine-oriented contracts and registries | Reconcile mechanically enforced contracts with normative prose. |
| `grammar/Zamani.g4` | Combined ANTLR composition root | Compose rather than duplicate leaf rules. |
| `grammar/antlr/ZamaniLexer.g4` | Public lexer composition | Preserve canonical lexical vocabulary. |
| `grammar/antlr/ZamaniParser.g4` | Public parser composition | Preserve canonical entry and dispatch contracts. |
| `grammar/grammar.md` | Conformance reference | Record actual feature status, not independent syntax. |
| `crate::frontend` | Native frontend integration | Verify correspondence to canonical grammar and semantics. |

The grammar design and conformance reference mention legacy Rust lexer/parser paths. The native frontend composition root previously inspected declares lexer and parser under `crate::frontend`. Contributors MUST inspect actual module declarations, callers, migration adapters and nested instructions before selecting an implementation path. Neither a historical path nor a documented intended path establishes that an implementation exists. Resolve discrepancies through an approved change; do not create a second frontend to satisfy a stale reference.

The retrieved grammar files were inspected in relevant excerpts, not compiled or exhaustively traversed. The following requirements are proposed contribution controls, not a certification of ANTLR generation or current language conformance.

## 13. Mandatory rule-level implementation contract

Before implementing or changing a production, record the following for each affected rule and token. A rule family may share a contract only where every individual rule has an explicit mapping.

| Field | Required content |
|---|---|
| Identity | Exact repository path, declared grammar name, rule name and owning specification section. |
| Status | Existing conformance status, intended status, feature or change identifier. |
| Syntax | Alternatives, delimiters, optionality, repetition, entry context and termination. |
| Dependencies | Imported grammar names, referenced rules, tokens, modes and permitted dependency direction. |
| Ambiguity | Competing alternatives, precedence, associativity and resolution rationale. |
| Lexical contract | Token identities, spelling, channel, contextual interpretation and source-span behavior. |
| AST mapping | Canonical node, fields, source identity, ordering and recovery representation. |
| Semantic mapping | Owning validator, types, effects, capabilities, resources and applicable diagnostics. |
| Downstream mapping | Applicable semantic model and canonical IR lowering contract; no physical realization in grammar. |
| Resources | Complexity assumptions, admission policy, nesting, token expansion and cancellation boundaries. |
| Compatibility | Accepted/rejected syntax changes, token stability, migration and tooling effects. |
| Verification | Positive, negative, ambiguity, recovery, differential and integration fixtures with expected results. |
| Acceptance | Evidence required, unresolved dependencies and approval authority. |

Do not invent AST variants, semantic services or lowering functions merely to complete this register. Mark missing contracts as unresolved and block implementation readiness where they are prerequisites. A syntax-only contribution may be accepted as a proposed feature without claiming executable support.

## 14. Composition and dependency governance

The combined root is a composition boundary. The public lexer imports the canonical lexical hierarchy; the public parser declares `tokenVocab = ZamaniLexer` and composes parser grammars. These declarations are observed in the inspected source. Their successful resolution by ANTLR remains unverified.

ANTLR imports identify grammar names, not filesystem paths. Contributors MUST record the mapping from grammar name to file and the actual tool search path. Verify that each imported grammar resolves uniquely, including on case-sensitive filesystems. Reject ambiguous duplicate names, unresolved imports, dependency cycles unsupported by the tool, incompatible grammar kinds, and accidental shadowing of canonical rules. A deliberate override requires a specification-level rationale and explicit tests for effective rule selection.

Inspect the transitive import graph, not just direct imports. The effective graph MUST preserve a single owner for each token and rule contract. The root and public dispatchers MUST NOT accumulate leaf implementations to bypass missing imports. Shared lexical or syntactic foundations MUST NOT depend on downstream physical targets or provider SDKs. A new domain may compose specialized rules through approved dispatch points without replacing universal foundations.

Distinguish ANTLR grammar import dependencies from Rust module dependencies and semantic dependencies. Their orders need not be identical. Record each graph independently and demonstrate the cross-graph mappings. Do not infer a successful Rust build from a successful ANTLR invocation or vice versa.

## 15. Lexical and syntactic correctness

Every emitted token MUST have an authoritative identity and documented spelling or recognition rule. Establish the actual precedence between keyword and identifier rules, longest-match behavior, operator prefixes, comment delimiters, literal forms and lexical error handling. Do not assume ANTLR and a native Rust scanner resolve equal-length matches identically without conformance evidence.

Define source encoding, invalid encoding behavior, newline handling, Unicode identifier policy, normalization (if specified), escape syntax and source-offset units in the owning specification. Preserve original spelling and source spans where required. Byte offsets, Unicode scalar positions and editor protocol coordinates MUST NOT be interchanged without checked conversion. Do not introduce normalization that changes identifier identity or silently repairs invalid source.

For expression rules, record the intended precedence and associativity for every operator family. Test mixed operators, repeated operators, unary/binary interactions, grouping and ambiguous prefixes. Compare AST structure rather than mere parse success. A parser accepting an expression with the wrong tree is a conformance failure.

For lists and blocks, define empty cases, trailing delimiters, nesting, termination and incomplete input. Entry rules MUST distinguish complete source consumption from prefix recognition; a successful prefix is not a valid complete program. If a tool supports fragment parsing, document its separate entry contract and consumed range.

The inspected public parser explicitly excludes embedded target-language actions and semantic predicates. Preserve this boundary. Grammar changes MUST NOT perform filesystem access, network access, hardware discovery, authorization, allocation of physical resources or execution. Any proposal to alter this invariant requires prior architectural review, not a local workaround.

## 16. AST, semantic and IR integration

The integration contract is source → tokens → syntactic representation → canonical AST → structural validation → semantic analysis → validated semantic model → canonical IR and verification. Actual lowering and pass order are governed by the approved compiler architecture; grammar comments are not authority for physical scheduling or execution order.

For each production, define how mandatory and optional children, alternatives, repeated elements, source spans and error nodes map to the existing AST. Preserve distinction between omitted syntax and explicitly supplied values. Never manufacture a default semantic value merely to simplify parser adaptation. Recovered nodes MUST remain identifiable and MUST NOT be treated as verified executable constructs.

The semantic authority establishes name resolution, types, effects, capabilities, contracts, policies and resource meaning. A syntactically valid program may be semantically invalid or infeasible on a selected target. Keep these outcomes distinct. Unsupported domain features MUST produce structured diagnostics at the appropriate owning boundary; they MUST NOT be accepted as no-ops or silently lowered to different meaning.

Quantum syntax MUST NOT allocate physical qubits, enumerate provider-specific gates as a universal closed vocabulary, or define routing, scheduling, QEC or ZQN implementations. The canonical quantum IR remains the downstream quantum representation. HDL syntax similarly MUST NOT select physical devices or synthesize hardware during parsing. AI and distributed constructs MUST NOT discover services or launch tasks during recognition. External formats require their own explicit import/translation boundary; do not merge external token vocabularies into the native language by convenience.

## 17. Reproducible generation and native conformance

First establish whether each output is generated, handwritten or transitional. Inspect actual build scripts, manifests, generation instructions and CI before declaring a generation command. No verified generator invocation was retrieved in this revision; no command or output path is asserted here.

A generation record MUST include the input commit and content identities, transitive grammar inputs, ANTLR tool version and digest, runtime version, target language, invocation arguments, import search paths, relevant environment, output manifest, and expected normalization of nondeterministic metadata. The record MUST distinguish the ANTLR tool runtime from the production Rust runtime. Generated Rust remains subject to the repository Safe Rust policy and dependency review.

Run generation in an isolated staging directory with explicitly authorized inputs and outputs. Verify paths cannot escape the output root, including through symlinks. Do not download tools or execute package scripts without authorization. Compare independent clean generations under the declared reproducibility conditions. Explain any permitted variation; do not normalize away semantic differences. Publish only complete validated outputs. On failure or cancellation, discard or quarantine incomplete output without overwriting the last valid generation.

Where the native frontend is handwritten, maintain shared conformance fixtures for canonical grammar and native recognition. Compare token sequences, consumed ranges, normalized AST shape and diagnostic categories where the contracts require agreement. Document intentional differences, such as recovery behavior, with approved mappings. A generated parser is not automatically the semantic oracle; the normative specification controls disagreements.

## 18. Resource awareness and security

Grammar repetition and recursion describe source structure, not a promise of unlimited computation. Do not introduce universal program-size, qubit-count, tensor-rank or device-count limits in grammar productions. Program literals and semantic constraints remain valid language concepts. Distinguish representational bounds, algorithmic constraints, invocation budgets and physical feasibility.

The owning lexer/parser MUST expose or consume explicit resource policy for applicable source bytes, tokens, nesting, diagnostics, expansion, memory, work and cancellation. Select defaults through the approved configuration authority. Check arithmetic before allocation or offset conversion. Report exhaustion separately from syntax invalidity; do not truncate input and report success. Account for recovery work and generated parser runtime behavior, including adversarial ambiguity and deep nesting. Do not promise recovery from allocator abort or external runtime failure without evidence.

Treat all source, grammar extensions and generator inputs as untrusted. Validate import paths, extension registration and generated artifact integrity. Source text MUST NOT authorize external effects. Diagnostics and traces MUST respect privacy and avoid exposing credentials or unrelated source. Cancellation must stop publication of incomplete artifacts; a cancellation request is not proof that a generator process has terminated.

## 19. Evolution, compatibility and freeze

Classify each change as documentation-only, conformance correction, compatible syntax addition, contextual change, breaking syntax change or experimental extension. Determine effects on previously valid programs, previously invalid programs, token identities, AST shape, diagnostics, formatters, language servers, macros and serialized representations. An added keyword may break an existing identifier; an added alternative may change precedence or parse selection. Treat these as compatibility questions even when generation succeeds.

Use the feature-status vocabulary defined in `grammar/grammar.md`: STABLE, IMPLEMENTED, PARTIAL, PROPOSED, EXPERIMENTAL, PLANNED, DEPRECATED, HISTORICAL and REJECTED. Do not promote a feature merely because its production exists. A stable feature requires the applicable specification, implementation, tests and compatibility-controlled acceptance. Record explicit migration behavior for deprecated syntax; do not silently reinterpret existing programs.

The inspected grammar design uses Rust 1.97.1 as its baseline while the grammar-authority specification states Rust 1.97 or later. Reconcile the applicable toolchain requirement with the actual manifest and approved governance before generation or compilation. This procedure does not change either baseline.

Freeze requires approved ownership, dependency closure, integration mappings, conformance evidence and compatibility obligations. A frozen rule is not immune to correction; changes must follow governed amendment and migration procedures. Preserve old fixtures and versioned artifacts needed to reproduce earlier language behavior.

## 20. Independent-file-first execution sequence

The following sequence is a dependency-based planning guide, not authorization to create or relocate files. Inspect actual contracts and adjust order to the verified graph.

1. Resolve applicable governance, language authority, feature status and affected paths.
2. Establish independent lexical contracts, token identities, source representation and diagnostics before dependent productions.
3. Establish foundational syntactic rule contracts, including precedence and shared type/expression dependencies.
4. Define domain leaf rules and their AST/semantic mappings against approved foundational contracts.
5. Integrate leaf grammars through their owning composition boundaries, then public parser/lexer boundaries and root as required.
6. Reconcile native frontend adapters, structural validation and semantic integration under separate authorized implementation work.
7. Regenerate outputs where applicable, verify conformance and compatibility, and record evidence before acceptance.

Do not modify a completed foundational file simply to accommodate an undocumented downstream assumption. If a genuine contract defect is discovered, record the reason, impacted dependents, approval and regression evidence. Do not create placeholders to make composition appear complete. Where a dependency is absent, report the blocked rule rather than fabricate a working import.

## 21. Verification matrix

Each applicable scenario MUST have a reproducible fixture, expected outcome, observed outcome, toolchain identity and evidence reference. The matrix is a minimum review scope, not a fixed maximum test count. Inapplicability requires a reason.

| Scenario | Required acceptance evidence |
|---|---|
| Import closure | All transitive grammar names resolve uniquely with compatible kinds. |
| Token ownership | No unauthorized duplicate vocabulary or shadowing. |
| Generation | Clean generation succeeds with recorded toolchain and inputs. |
| Reproducibility | Independent outputs match under declared normalization. |
| Positive syntax | Each changed alternative accepts representative valid source. |
| Negative syntax | Malformed delimiters, missing operands and invalid alternatives fail appropriately. |
| Complete input | Trailing invalid input cannot masquerade as successful full parse. |
| Precedence | Mixed expressions yield the specified AST structure. |
| Associativity | Repeated operators produce the specified grouping. |
| Lexical overlap | Keyword/identifier and operator-prefix cases match canonical policy. |
| Unicode and spans | Encoding, offsets and diagnostics match declared contracts. |
| Recovery | Incomplete input yields bounded diagnostics and identifiable invalid state. |
| Native conformance | Native and ANTLR recognition agree where required. |
| Semantic rejection | Syntactically accepted invalid programs fail semantic validation. |
| Domain integration | Valid constructs map to canonical AST and downstream authority without physical coupling. |
| Resource exhaustion | Configured budget failure is explicit and does not publish valid partial output. |
| Cancellation | Interrupted generation or parsing cannot publish incomplete success. |
| Compatibility | Prior supported fixtures retain specified behavior or approved migration. |
| Security | Untrusted input cannot trigger unauthorized effects or escape generation paths. |
| Tooling | Affected formatter, editor and diagnostic contracts remain consistent. |

No test in this matrix is claimed to have run during this documentation revision. A skipped, unavailable, non-blocking failed or unexecuted check MUST be recorded as such. A grammar build alone does not satisfy semantic or backend verification.

## 22. Acceptance, rejection and maintenance record

A grammar contribution MUST be rejected or held for review when ownership is ambiguous, imports are unresolved, generated outputs are manually patched, syntax changes lack specification approval, AST mapping is missing, semantic validity is fabricated, resource ceilings are arbitrary, or compatibility evidence is absent for a claimed stable change.

The completion record MUST identify repository and commit, exact changed files, rule contracts, feature statuses, dependency graph, applicable instructions, generator provenance, fixture results, known discrepancies, remaining risks and review authority. Distinguish proposed documentation, design-ready, implemented, verified and approved states. Do not report freeze or production readiness solely from this checklist.

Maintain this procedure alongside the compiler, lexer, parser, AST, semantic-analysis, generated-code and compatibility contribution standards. Resolve contradictions in their owning authority. The present revision does not amend grammar sources, generator tooling, Rust code or CI. The legacy path references and toolchain baseline discrepancy remain open review items.

End of `CONTRIBUTION/components/compiler/grammar.md`.
