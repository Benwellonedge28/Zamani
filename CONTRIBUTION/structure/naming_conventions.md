# Zamani — Naming Conventions

## 1. Document identification

| Property | Value |
|---|---|
| Document | Naming Conventions |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/structure/naming_conventions.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/structure/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Establish consistent, meaningful and portable names.

## 3. Normative terminology

MUST and MUST NOT denote mandatory requirements and prohibitions. SHOULD requires documented justification for departure. MAY denotes permission within authorized scope. A baseline is an identified repository revision.

## 4. Authority and scope

Resolve applicable owner instructions, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility obligations in the established hierarchy. Follow governance conflict resolution. Preserve POCO-REAF, Safe Rust and explicit resource-aware policies. This document does not authorize repository modifications.

---

## 5. Rust identifiers

Follow applicable Rust conventions: snake_case for functions and modules, UpperCamelCase for types and traits, SCREAMING_SNAKE_CASE for constants. Preserve existing public names unless an approved migration permits changes.

---

## 6. Paths and terminology

Use descriptive repository-relative names consistent with adjacent files. Preserve canonical terminology such as ZUIR and Danga where established. Avoid ambiguous abbreviations and names differing only in case.

---

## 7. Identity versus label

Names used for display MUST NOT replace canonical typed identities. Serialized identifiers and external protocol names follow their approved schemas, not cosmetic Rust naming preferences.

---

## 8. Rename review

Search references, module declarations, imports, documentation, configuration and serialized formats. Record compatibility impact and migration. Verify case-only renames on relevant filesystems.

---

## 9. Integration and evidence

Record the pinned commit, affected paths, applicable instructions, owning contracts, proposed structural changes, consumer impact and verification results. Resolve missing or contradictory contracts before dependent implementation. Distinguish observed repository state from proposed organization.

## 10. Prohibited practices

- Inventing repository paths or claiming unread files were inspected.
- Bypassing ownership or visibility boundaries to make compilation succeed.
- Introducing arbitrary architectural limits or unauthorized source changes.
- Treating planned structures or unexecuted checks as completed implementation.

## 11. Acceptance criteria

The reviewer MUST verify each requirement above against the affected paths and governing contracts. Record pass, fail, blocked or not applicable with supporting evidence for each requirement. Unresolved mandatory failures block acceptance. Documentation review does not substitute for compilation or runtime verification where those checks are required.

## 12. Maintenance

Update this specification through the established governance process when approved structural contracts change. Preserve traceability, compatibility and the long-term POCO-REAF objective.

---

## 13. Naming authority and baseline resolution

Before selecting a name, identify the owning concept, its canonical definition, its namespace, its consumers and its compatibility obligations. Inspect the applicable AGENTS.md files, actual declarations, manifests and approved specifications. Search both physical paths and logical module paths; neither alone establishes ownership. Record the commit and the search scope. An incomplete search MUST NOT be described as proof of uniqueness.

The inspected baseline `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee` establishes the following distinct naming surfaces through `Cargo.toml` and `src/lib.rs`:

| Surface | Observed name | Consequence |
|---|---|---|
| Cargo package | `zamani` | Package selection is not library import selection. |
| Library target | `zamani_compiler` | Preserve the actual Rust crate name. |
| CLI targets | `zamani`, `zamani-lsp`, `zamani-pkg` | Executable names need not match source filenames. |
| Feature keys | `lsp`, `buildsystem`, `full`, `omniversal` | Existing spellings are compatibility surfaces; declarations do not prove functionality. |
| Public modules | `frontend`, `compiler`, `zuir`, `classical`, `quantum`, `hdl`, `ai`, `hybrid`, `distributed`, `backend`, `zhal`, `zur`, `stdlib`, `zamani_project_config` | Use the declared paths rather than inventing expanded aliases. |

This baseline is evidence, not a permanent inventory. Reinspect the relevant revision before implementing changes. Danga is an established project name; its intended crate boundary does not establish an existing Cargo package or executable.

## 14. Naming decision procedure

1. Classify the entity as a source identifier, filesystem entry, package, public API, external identifier, protocol field, diagnostic code or display label.
2. Locate the authority for the entity's semantics. If an equivalent canonical concept exists, reuse it rather than create a synonym with a separate implementation.
3. Determine the naming scope and collision rules of that surface. Identify case sensitivity, normalization, reserved words and versioning requirements.
4. Choose the shortest unambiguous descriptive name consistent with the owning component. Qualify only where the surrounding namespace cannot disambiguate.
5. Inspect consumers, aliases, generated bindings and persistence contracts. Record any collision or ambiguity and resolve it before implementation.
6. Review portability, security, resource implications and compatibility. Obtain approval for changes to established contracts.
7. Record the accepted name in the owning specification and verify integration using the applicable build and conformance checks.

An unresolved ownership conflict blocks name approval. Adding a suffix such as `New`, `V2`, `Universal` or `Impl` MUST NOT be used to conceal a competing authority. A version suffix is appropriate only when a documented version boundary requires it.

## 15. Rust naming and semantic contracts

| Entity | Convention | Example (illustrative unless observed above) |
|---|---|---|
| Source file and module | snake_case | `resource_budget.rs` |
| Struct, enum, trait, type alias | PascalCase | `ResourceBudget` |
| Enum variant | PascalCase | `ResourceExhausted` |
| Function, method, field, local binding | snake_case | `remaining_budget` |
| Constant and static | SCREAMING_SNAKE_CASE | `SCHEMA_VERSION` |
| Generic type parameter | meaningful PascalCase or conventional short parameter | `Backend`, `T` |
| Lifetime | short meaningful lowercase | `'src` |
| Macro | snake_case | `declare_capability!` |
| Test | descriptive snake_case | `rejects_duplicate_identity` |

Follow Rust API conventions for conversion and borrowing (`as_`, `to_`, `into_`) according to actual ownership and cost. `try_` SHOULD identify fallible variants when a corresponding infallible operation exists; the return type and documentation remain authoritative. Predicates SHOULD express the tested condition (`is_empty`, `has_capability`). Constructors MUST NOT imply validation they do not perform. Names such as `verified`, `trusted`, `canonical`, `atomic`, `deterministic` and `safe` require corresponding documented invariants and evidence.

Do not rename established interfaces merely to satisfy a new stylistic preference. Compiler lint exceptions require narrow scope and justification, particularly for generated bindings and external compatibility. Raw identifiers are permitted where Rust keyword compatibility genuinely requires them; prefer an ordinary descriptive name for new internal APIs.

## 16. Domain vocabulary and canonical identity

A name MUST identify the layer whose semantics it represents. Source AST identity, semantic symbol identity, ZUIR value identity, quantum logical identity, physical hardware identity and runtime job identity are distinct concepts. Identical primitive representations do not make them interchangeable.

Use the owning module's canonical type. For example, the established quantum identity contract uses `crate::quantum::ir::qubit::QubitId`; the logical module path MUST be resolved through actual declarations rather than assumed to correspond to `qubit.rs` at a particular location. Do not define a second equivalent `QubitId` in routing, scheduling or resilience. A genuinely distinct identity requires explicit scope, equality, lifetime, allocation and conversion contracts.

Display names, user labels, provider labels and human-readable paths MUST NOT silently become canonical identity keys. A rename of a display label must not invalidate references unless the owning identity specification explicitly defines that behavior. Persistent identity changes require schema and migration review.

Domain-neutral interfaces MUST NOT encode an incidental vendor, device size or execution technology in their names or semantics. Vendor-specific names belong in the owning adapter boundary. Namespaces for future domains must follow the approved extension contract; this handbook does not introduce a closed registry of computational domains.

## 17. Abbreviations and terminology register

Use established spellings in their respective contexts: Zamani, Danga, POCO-REAF, ZUIR, ZHAL, ZUR and ZQN. Rust module identifiers follow their actual declarations, such as `zuir`, `zhal` and `zur`. Expand abbreviations in the owning documentation when their meaning is not universally established. Do not infer expansions from spelling alone; consult the authoritative specification.

A component SHOULD maintain a glossary when its vocabulary is specialized or ambiguous. Each entry identifies the term, meaning, owning contract, approved aliases and deprecated usages. This may be a section of the component design; no new central registry or directory is mandated. Resolve conflicting meanings through the governance process, not by silently redefining another component's vocabulary.

Avoid generic names such as `data`, `manager`, `engine`, `utils` or `common` when they obscure ownership. They are acceptable when qualified by a precise scope and responsibility. Repeated short names in independent namespaces are not automatically collisions; evaluate actual import and export surfaces.

## 18. Filesystem and repository names

New Rust source directories and files MUST follow the root naming rules. Preserve established special names such as `AGENTS.md`, `README.md`, `Cargo.toml` and `CONTRIBUTION/`. Do not apply source naming rules mechanically to grammar files, externally specified formats or established documentation paths.

Before adding or moving a path, check exact spelling, case-fold collisions, file-versus-directory conflicts, module resolution, tracked status and relevant ignore rules. Consider reserved device names, trailing spaces or dots, separator ambiguity and filesystem normalization on supported platforms. Use portable repository-relative paths in documentation. Never embed a developer's home directory or machine-specific absolute path as a portable contract.

Do not impose a universal maximum filename length or directory depth. Respect actual filesystem and toolchain constraints and document any target-specific incompatibility. Where user-supplied names map to local storage, use a validated mapping or opaque identifier rather than concatenating untrusted text into paths. Reject traversal and absolute-path injection at the appropriate boundary; lexical checks alone do not establish containment in the presence of symlinks.

## 19. Packages, executables, features and configuration

Cargo package names, library target names, binary names and Rust import names are separate contracts. Read the actual manifest before naming commands or dependencies. A directory under `crates/` does not prove package registration. New package names MUST be checked for collisions within the intended workspace and distribution namespace, with publication authorization handled separately.

Feature names SHOULD describe optional capabilities rather than implementation accidents. Preserve existing feature keys until an approved migration. A feature name must not imply implemented functionality without evidence. Configuration keys and environment variables require a documented owner, scope, type, precedence, default policy and compatibility behavior. Use an established prefix for new environment variables where the owning specification requires one; do not invent a repository-wide prefix by fiat.

CLI commands, flags and subcommands require documented semantics, aliases, error behavior and compatibility. An internal Rust rename MUST NOT silently change a CLI or configuration key. Deprecated aliases must resolve to the same behavior or explicitly report incompatibility; ambiguous simultaneous use requires a documented conflict rule.

## 20. External schemas, diagnostics and extension names

External protocol names, grammar tokens, serialized field names, operation identifiers, diagnostic codes and capability identifiers are governed by their owning specifications. Do not mechanically transform their spelling to match Rust conventions. Use explicit mapping at the boundary when representations differ. Preserve unknown optional fields where required; reject unsupported required semantics with a structured error.

A namespaced extension identifier must have a documented namespace authority, collision rule, version policy and registration lifecycle. Do not invent a separator, reverse-domain syntax or case-normalization algorithm without an approved contract. Registration must reject ambiguous duplicates rather than silently replace an existing implementation. A finite identifier representation is not permission to introduce an arbitrary architectural cap on extensions.

Diagnostic codes identify stable error classes, not localized prose. Human-readable messages may evolve independently when the code and semantic contract remain stable. Log and metric labels must not expose credentials or sensitive user data. Unbounded user-controlled names must not become unrestricted metric dimensions; apply resource-aware aggregation or rejection according to the observability policy.

## 21. Untrusted names, normalization and resource controls

Validate externally supplied names before they cross the relevant trust boundary. The owning schema determines allowed characters, encoding, normalization and comparison. Never silently lowercase, trim, normalize or transliterate a canonical identity unless the specification requires it. Distinct external identifiers must not collapse into one internal identity accidentally.

Check control characters, misleading separators, confusable identifiers and normalization collisions where relevant to the threat model. Escape names in diagnostics and structured output using the destination format's encoding rules. Do not use a name as executable shell syntax, an authorization decision or proof of provider identity. Authorization must bind to validated identities and capabilities.

Name parsing, lookup, interning, registration and recursive namespace traversal must account for memory, time, input expansion and cancellation where applicable. Derive operational budgets from configuration, capabilities, policy and representation constraints. Reject exhaustion explicitly; never truncate identifiers into collisions or report incomplete lookup as definitive absence. Pure bounded value comparisons need not introduce artificial cancellation machinery.

## 22. Renaming and compatibility migration

Classify a proposed rename as private, crate-visible, public Rust API, filesystem, CLI, configuration, serialized schema or external protocol change. A single rename may affect multiple categories. Inspect imports, re-exports, path attributes, manifests, feature gates, macros, generated code, fixtures, documentation, CI scripts and downstream consumers within the authorized inspection scope.

Prepare an old-to-new mapping and identify the canonical implementation. Where compatibility is required, use explicit re-exports, aliases or adapters rather than duplicate definitions. For case-only filesystem changes, use a collision-free intermediate tracked path if necessary and verify the final Git tree. Do not perform unrelated restructuring in the same assignment.

Persistent or wire-format renames require a versioned migration contract, conflict handling for old and new fields, rollback or recovery policy, and round-trip fixtures. Public API removal requires the established deprecation and approval process. Preserve existing behavior until the authorized transition point. Do not assume a successful text replacement proves semantic equivalence.

## 23. Verification matrix

| Requirement | Evidence | Failure disposition |
|---|---|---|
| Canonical ownership | Definition and consumer paths at pinned revision | Block competing definitions |
| Rust conventions | Source review and applicable lint output | Correct or document approved exception |
| Portable paths | Tracked tree and supported-platform collision checks | Block ambiguous paths |
| Manifest names | Actual Cargo target and feature declarations | Correct unsupported command assumptions |
| Public compatibility | API comparison and consumer compilation | Require migration or preserve alias |
| Schema compatibility | Old/new fixtures and round-trip checks | Block incompatible persistence changes |
| External name validation | Malformed, ambiguous and adversarial input tests | Reject unsafe mappings |
| Resource policy | Exhaustion and cancellation evidence where applicable | Block silent truncation or incomplete success |
| Documentation consistency | Owning glossary, specification and references | Resolve conflicting vocabulary |

For executable changes, run the relevant formatting, lint, build and test commands derived from the actual manifest and CI configuration. For documentation-only work, review names and references without modifying source or build policy. Record unexecuted checks as not run, not passed. Negative cases SHOULD include case collisions, duplicate canonical identities, ambiguous aliases, invalid external encoding, reserved paths and resource denial where applicable.

## 24. Naming review record and acceptance gate

The following is an illustrative review record, not an approved serialization schema:

```yaml
baseline_commit: <verified commit>
entity_kind: <naming surface>
owner_contract: <verified path and section>
canonical_name: <proposed or existing name>
logical_path: <resolved module path or not applicable>
physical_path: <verified path or planned path>
previous_names: []
compatibility_consumers: []
collision_checks: []
normalization_policy: <owning specification>
resource_policy: <applicable contract or justification>
verification: []
open_decisions: []
review_status: <pending, accepted, rejected or blocked>
```

Acceptance requires an unambiguous owner, correct naming surface, no unresolved collision, preserved compatibility or approved migration, documented external mapping, and evidence for every applicable check. A planned path must be marked planned. Missing authority, unresolved semantic conflict or mandatory verification failure blocks acceptance. Review status does not itself grant implementation authorization.

## 25. Long-term maintenance and final declaration

Names are part of Zamani's engineering contracts, not merely cosmetic labels. Maintain their semantic meaning across generations of toolchains, targets and computational domains. Revisit naming decisions when ownership, external standards or compatibility requirements change. Preserve historical mappings where necessary for reproducibility and artifact recovery. Do not rename stable concepts solely to follow temporary trends.

Every contributor MUST preserve canonical ownership, explicit integration, Safe Rust, resource-aware scalability and POCO-REAF when introducing or changing names. No naming convention authorizes a new semantic restriction, duplicate implementation, unsupported capability claim or unauthorized repository modification.
