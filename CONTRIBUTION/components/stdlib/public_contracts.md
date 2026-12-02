# Standard library public contracts

Status: Proposed normative contribution standard

## 1. Purpose

Preserve stable, verifiable library behavior for callers across compatible releases and supported execution environments.

## 2. Contract contents

Every public type, trait, function and operation MUST specify its authoritative owner, signature, type constraints, input validity, preconditions, postconditions, effects, ownership and lifetime rules, error outcomes, capability requirements and relevant resource guarantees. Distinguish guaranteed behavior from implementation details. Examples MUST agree with the normative contract.

## 3. Observable semantics

Define equality, ordering, hashing and identity relationships where applicable. Specify arithmetic overflow, rounding and exceptional values rather than inheriting accidental host behavior. Define iteration order only when guaranteed. State whether results are deterministic and identify required seeds or environmental inputs. Serialization contracts MUST specify versions, canonical encoding when required, unknown-field handling and invalid-input rejection.

## 4. Failure and effects

Expected failures MUST be represented by the approved structured error contract. Document whether an operation is atomic, may produce partial results, or may have irreversible external effects. Cancellation MUST define observable state and cleanup obligations. Capability denial, unsupported targets, invalid input and resource exhaustion MUST remain distinguishable where callers need different recovery behavior. Never return artificial success.

## 5. Compatibility review

Review changes to signatures, trait bounds, type layouts where promised, defaults, error variants, ordering, numeric behavior, effects and serialized representations. A source-compatible change may still be behaviorally incompatible. Additive exports MUST be checked for naming collisions and trait-resolution effects. Breaking changes require the repository's approved versioning, migration and deprecation process. Do not silently remove or reinterpret a public guarantee.

## 6. Platform and domain contracts

Expose required capabilities explicitly. Do not promise identical physical performance or availability across targets. Where an operation has a portable semantic fallback, verify equivalence within its stated precision and effect model. Where no valid fallback exists, report unsupported behavior. Native or foreign ABI stability MUST be claimed only when separately specified and verified.

## 7. Security and resource guarantees

Public APIs MUST not grant implicit authority, expose secrets in diagnostics or permit unchecked resource expansion. Document caller-controlled inputs, trust boundaries, allocation and complexity guarantees where meaningful. Avoid arbitrary fixed limits; distinguish protocol or representation bounds from configurable budgets. Safe Rust is required for first-party implementation absent an approved audited exception.

## 8. Verification and acceptance

Maintain contract tests for successful, invalid and resource-limited calls; add regression tests for previously guaranteed behavior. Test documented feature and target combinations, serialization compatibility and capability denial where applicable. Record the actual API inventory, affected consumers, compatibility assessment, test commands and results. Unverified guarantees and unresolved compatibility decisions block final approval.

---

## 9. Repository authority and interpretation

Revision baseline: `86953f4af2459c3a3ebc598397e77fa47938c9af`. This supplement is proposed for review, not an authorization to change source code. The inspected authorities are `src/stdlib/contract.rs`, `src/stdlib/version.rs` and root `AGENTS.md` section 58. Apply the stricter standard-library Safe Rust boundary (`forbid(unsafe_code)`); the general exception language in section 7 does not itself authorize an exception within that boundary.

| Authority | Responsibility | Forbidden substitution |
|---|---|---|
| `stdlib::contract::ContractId` | API identity | Provider or device identity |
| `stdlib::version::Version` | SemVer representation and precedence | Compatibility verdict |
| `stdlib::contract::ApiContract` | Immutable declaration of guarantees | Runtime availability |
| `CompatibilityDimension` | Scope of guarantee | Global compatibility boolean |
| `CompatibilityPolicy` | Declared policy per dimension | Owner authorization |
| `CompatibilityGuarantee` | Assessment of declared impact | Automatic source analysis |
| `ChangeImpact` | Author's impact classification | Proof of actual behavior |
| `CompatibilityAssessment` | Policy assessment outcome | Migration execution |
| `Stability` | Strength of public promise | Production readiness |
| `Deprecation` | Lifecycle information | Automatic removal |
| `PortabilityGuarantee` | API portability promise | Hardware feasibility |
| `ErrorConvention` | Failure communication convention | Error implementation |
| `ContractError` | Contract validation failures | All operational errors |
| `stdlib::error` | Shared operational errors | Silent failure conversion |
| `stdlib::provider` | Provider operation contracts | Semantic type authority |
| `stdlib::context` | Operation envelope | Authorization |
| `frontend::semantic` | Language meaning | API version policy |
| `zuir` | Universal IR contracts | Standard-library contract metadata |
| `zur` | Runtime execution contracts | Source compatibility policy |
| `backend` | Target artifact realization | Universal binary portability |

No dependency from foundational contract/version values to runtime, provider implementations, compiler internals or domain implementations. The actual contract module imports `super::version::Version` and standard library facilities. Consumer adapters may depend on these foundational values; the values MUST NOT depend on their consumers.

## 10. Identity, version and publication invariants

`ContractId::new(value: impl Into<String>) -> Result<Self, ContractError>` rejects empty strings, surrounding whitespace and control characters. It does not impose a fixed length or require dot-separated ASCII names. Namespace conventions may be stricter at publication boundaries, but MUST NOT silently reinterpret the existing constructor. Preserve exact accepted identity bytes; do not trim, fold case or normalize Unicode without a separately approved migration. Identity is not a credential. `as_str` borrows and `into_string` consumes the value. Display is not a persistent encoding contract.

`Version` implements SemVer 2.0.0 with decimal-string numeric components. Compare numeric magnitudes without converting to fixed-width integers. Preserve build metadata in identity; use `precedence_cmp` for precedence. A change from `1.2.3+a` to `1.2.3+b` does not advance precedence. Cargo package version is obtained from `CARGO_PKG_VERSION`, not a duplicated literal. Language, grammar, compiler, API, IR, runtime and serialization revisions are separate authorities even when their text matches. Danga package versions must cross an explicit integration boundary; do not assume Rust type identity across crates.

Publication MUST bind contract identity, revision, applicable feature configuration, owner and evidence to an immutable review record. Same identity/revision with conflicting normative promises is a conflict requiring review, not last-writer-wins. This is a proposed publication invariant, not a claim that the current value module implements a registry. No registry, clock, network or filesystem side effect belongs in a pure constructor.

## 11. Compatibility assessment algorithm

The current `CompatibilityGuarantee::assess` evaluates a supplied `ChangeImpact`; it does not discover changes. Preserve its behavior until an authorized API migration:

| Declared impact | Strict | Versioned | Managed | Unspecified |
|---|---|---|---|---|
| None, Compatible, Additive | Compatible | Compatible | Compatible | Compatible |
| Breaking, Semantic, DataFormat, Portability, Security | Incompatible | MigrationRequired | MigrationRequired | Unspecified |

`CompatibilityPolicy::default()` is Strict. `permits_breaking_changes` is true for Versioned, Managed and Unspecified; `requires_migration` is true for Versioned and Managed. Neither predicate is approval to publish. An Unspecified result is not evidence of compatibility. Even a Compatible assessment for an author-declared additive change under Unspecified does not establish a guarantee. The reviewer MUST validate the classification against actual affected consumers.

Evaluate each applicable dimension separately. A source-compatible change can be semantic-breaking. An absent guarantee MUST NOT be silently replaced with the default policy. Preserve unknown dimension diagnostics and distinguish missing evidence from demonstrated incompatibility. A release gate may aggregate results only after retaining every dimension's evidence and policy; a strict violation blocks publication under the existing contract. MigrationRequired requires an approved migration and evidence; Unspecified requires an explicit decision on the missing promise. No averaging of assessments or numerical compatibility score.

## 12. Dimension identity and schema boundary

Built-in dimensions are Source, Binary, Behavioral, Semantic, Data, Serialization, Portability, Extension and Documentation. Custom dimensions are extensible strings. `custom` validates nonempty text, no surrounding whitespace and no controls. The public enum variant `Custom(String)` can bypass that constructor. Derived equality and ordering distinguish `Custom("source")` from `Source` even though `as_str()` returns `source` for both. This is a concrete representation ambiguity, not a verified exploit.

Before persistence or cross-process interchange, ratify whether custom names must exclude built-in names or use explicitly tagged encodings. Until then do not serialize dimension identity using display text alone. Validate direct enum construction at untrusted boundaries. Never silently merge distinct dimensions or change existing equality semantics. A migration MUST detect collisions, preserve original records, report affected consumers and require authorization for ambiguous mappings. BTreeMap ordering is deterministic for its current key ordering, not an approved wire schema. Define schema revision, tags, field ordering, duplicate policy, unknown required semantics, optional extension preservation and resource admission before publishing a codec. Do not persist Rust enum discriminants or memory layout.

## 13. Stability and deprecation lifecycle

Experimental, Development, Preview, Stable, Deprecated and Legacy are the actual stability variants. They describe compatibility promises, not an automatic maturity ladder. A stable API can have unavailable providers; a deprecated API may remain supported indefinitely. `is_stable`, `is_deprecated` and `is_experimental` test the corresponding exact variant. Do not reinterpret Legacy as Deprecated or assume that Preview has a particular duration.

`Deprecation::new` requires a nonblank reason. Optional removal version MUST have strictly greater semantic precedence than `since`; build metadata alone is insufficient. Replacement is an optional ContractId, not proof that the replacement is installed, compatible or reachable. Migration guidance is optional in the value representation; the publication process MUST require actionable guidance when policy or consumer impact demands it. Validate replacement existence and compatibility in the consumer/release layer, not by introducing registry dependencies into Deprecation.

Proposed release workflow: inventory consumers; identify affected dimensions; publish deprecation reason and replacement where available; document migration and preservation options; verify old and new paths; obtain authorization; publish versioned change; retain rollback or reconstruction evidence. Removal is a separate decision. Do not use an arbitrary universal deprecation period or remove a capability merely to simplify implementation. Security-driven urgent changes still require documented impact, authorization and recovery guidance.

## 14. Public interface dossier

Every proposed export MUST include the exact Rust path, owning file, signature including generic bounds and lifetimes, visibility, feature predicates, input invariants, output invariants, error variants, effects, cancellation, allocation behavior, complexity, determinism, concurrency and compatibility dimensions. Mark genuinely inapplicable fields with a reason. Document trait object safety, Send/Sync requirements, associated types and default method semantics when applicable. Avoid leaking implementation types through public signatures unless their compatibility obligations are accepted.

For an immutable value, document construction, equality, hashing, ordering, clone cost, borrow/consume behavior and encoding separately. For a provider operation, document request and response contract identities, evidence freshness, authorization, resource reservation, partial completion and external effects. For an iterator, document ordering, laziness, exhaustion, error propagation and whether materialization is fallible. For an asynchronous API, document completion and cancellation boundaries; dropping a future does not prove remote termination.

A public re-export is itself a supported path when promised. Prefer explicit exports; avoid wildcard collisions. A compatibility facade must delegate to the canonical implementation and preserve documented behavior. Do not duplicate types to make import paths convenient. Changing a trait bound, adding a trait implementation, introducing a method with a colliding name or adding an enum variant can break consumers even when no function is removed. Review downstream compilation and behavior, not only textual signatures.

## 15. Portability, effects and error semantics

The actual portability variants are ArchitectureIndependent, SourcePortable, BehaviorPortable, CapabilityDependent, ImplementationSpecific and Unspecified. Do not infer a binary ABI guarantee from any of these. Declare supported environments, required capabilities and comparison model. A portable source API may require recompilation or a compatible runtime; it does not promise one native binary executes on all machines. Unknown mandatory capability must fail explicitly. Fallback requires semantic equivalence under the declared effect and precision model, explicit policy and preserved provenance.

The actual error conventions are Result, Option, Infallible, ResultWithOptionalValue and AsynchronousResult. Absence is not failure; `Ok(None)` must not conceal permission denial or unavailable resources. Infallible is a documented API property under its preconditions, not a promise that platform allocation can never abort. ContractError remains the validation error for contract construction. Preserve causal information when adapting operational errors; redact secrets without fabricating success. Distinguish cancellation requested, cancellation observed, completion, partial completion and uncertain external effects.

## 16. Resource, security and concurrency requirements

Admit untrusted variable-length metadata and version text before allocation or expensive validation. Use checked arithmetic, fallible reservation where supported and caller-supplied budgets. Representation limits, protocol limits and deployment budgets MUST be separately documented. No fixed maximum number of contracts, dimensions, providers, versions or metadata entries without a justified representation/protocol requirement. No claim of infinite resources. Pure bounded operations need no hidden cancellation loop; bulk traversal checks cancellation at documented boundaries. Do not introduce global mutable registries or hidden threads.

ApiContract is immutable after construction; publish a new value for a revision. Share immutable snapshots only under their actual Send/Sync contracts. Concurrent publication must use the owning storage authority's atomic revision check; stale writers cannot overwrite a newer approved contract. No lock held across arbitrary provider callbacks. Metadata is descriptive, not authority; never include credentials, tokens or private keys. Unknown extensions cannot grant permissions. Provider registration, declared capability, feasibility, authorization and actual resource reservation remain distinct. No implicit telemetry, network, mandatory cloud service or remote kill switch.

## 17. Independent-file-first integration and migration

The following order is a dependency-guided review sequence, not an instruction to create new source files. First verify `version.rs` representation and precedence tests; then review `contract.rs` identity, enums, guarantees, deprecation, immutable contract and builder invariants. Inspect actual builder methods and all consumers before changing signatures. Next reconcile `error.rs` adapters, provider/context consumers, root exports and compatibility facades. Only after these contracts are stable may persistence, release tooling and external protocol adapters be specified. Existing files MUST NOT be split merely to satisfy an illustrative directory tree.

For each proposed change record old/new paths and signatures, dependency graph, affected features, semantic changes, dimension assessments, migration procedure, failure recovery, test vectors and approval authority. A migration adapter must not silently narrow accepted values or discard unknown optional metadata. Verify round trips where promised; if lossy conversion is unavoidable, require explicit authorization and retain the original. A failed migration preserves the previous valid state. Do not automatically migrate on import or first read. Root AGENTS and applicable nested instructions must be inspected before implementation.

## 18. Mandatory acceptance scenarios

These are required test/review scenarios, not executed results. Use deterministic fixtures and injected resource denial, not real exhaustion. Existing behavior and proposed publication gates must be tested separately.

| ID | Input or action | Required observation |
|---|---|---|
| PC01 | Empty ContractId | EmptyIdentifier |
| PC02 | Surrounding whitespace | InvalidIdentifier |
| PC03 | Embedded control character | InvalidIdentifier |
| PC04 | Accepted mixed-case identifier | Exact text preserved |
| PC05 | Distinct case identities | Not silently merged |
| PC06 | Very long admitted numeric version | No fixed-width overflow |
| PC07 | Numeric leading zero | Version parse rejection |
| PC08 | Different build metadata | Distinct identity, equal precedence |
| PC09 | Prerelease versus release | Release has greater precedence |
| PC10 | Same version text in two authorities | No automatic compatibility |
| PC11 | Strict plus Breaking | Incompatible |
| PC12 | Versioned plus Semantic | MigrationRequired |
| PC13 | Managed plus DataFormat | MigrationRequired |
| PC14 | Unspecified plus Security | Unspecified |
| PC15 | Additive under each policy | Current assess returns Compatible |
| PC16 | Unspecified additive assessment | No guarantee inferred |
| PC17 | Missing dimension | No implicit Strict substitution |
| PC18 | Custom empty name via constructor | InvalidIdentifier |
| PC19 | Custom source versus Source | Detect distinct keys and display collision |
| PC20 | Invalid direct Custom variant | Reject at publication boundary |
| PC21 | Blank deprecation reason | MissingDeprecationReason |
| PC22 | Removal equal in precedence | InvalidRemovalVersion |
| PC23 | Removal with only changed build metadata | InvalidRemovalVersion |
| PC24 | No removal version | Valid deprecation metadata |
| PC25 | Missing replacement in registry | Explicit consumer-level unresolved reference |
| PC26 | Stable API with unavailable provider | No readiness claim |
| PC27 | Capability-dependent API without capability | Explicit unsupported or denial |
| PC28 | Option API encountering permission failure | Not silently absent |
| PC29 | Cancellation after remote submission | No fabricated termination |
| PC30 | Re-exported canonical type | Same type identity |
| PC31 | Additive export causing ambiguity | Consumer compatibility review fails |
| PC32 | Changed default with same signature | Behavioral assessment required |
| PC33 | Unapproved ABI guarantee | Publication blocked |
| PC34 | Unknown required schema dimension | Fail closed |
| PC35 | Duplicate canonical key | Reject, no last-wins |
| PC36 | Budget denial before decoding | No published contract |
| PC37 | Concurrent stale publication | Preserve current approved revision |
| PC38 | Secret in diagnostic fixture | Redaction without success substitution |
| PC39 | Failed migration | Previous valid state retained |
| PC40 | Unverified compatibility assertion | Final approval blocked |

## 19. Evidence and review gate

Record baseline commit, inspected files and ranges, nested instruction coverage, public API inventory, consumer inventory, feature/target matrix, dimension assessments, test identifiers, commands and actual outcomes. Use cargo formatting, compilation, unit/integration tests, documentation tests and Clippy under the repository's verified toolchain and feature configuration. Do not claim a command ran unless it did. Include negative compile fixtures for visibility, trait bounds and incompatible consumer changes where applicable. Test old serialized fixtures only after an approved schema exists. Evidence must identify unsupported environments and unresolved dependencies rather than reporting a universal pass.

Open decisions: canonical custom dimension identity and validation; persistent schema and extension handling; exact builder validation and downstream usage (not fully inspected in this revision); release authorization and migration integration; reconciliation of historical runtime paths. These block final integration approval where applicable. The contribution document does not authorize source edits or invent a new public contract API.

## 20. Final normative declaration

Public contracts MUST remain explicit, independently reviewable, versioned where required, resource-parametric, portable within their declared conditions and compatible with canonical repository authorities. Compatibility claims require evidence, not version-number inference. No public capability may be removed merely to simplify implementation. POCO-REAF is a long-term engineering objective supported by preserved semantics, versioned contracts and reconstruction evidence, not a guarantee of perpetual physical availability. Completion requires the repository's authorized review and verified acceptance evidence.

End of `CONTRIBUTION/components/stdlib/public_contracts.md`.
