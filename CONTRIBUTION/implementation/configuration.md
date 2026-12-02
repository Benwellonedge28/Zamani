# Zamani — Configuration

## 1. Document identification

| Property | Value |
|---|---|
| Document | Configuration |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/configuration.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Make operational policy explicit and reproducible.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Identify configuration owners, sources, units, precedence and trust boundaries.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Validate configuration before use; distinguish absent values from explicit values. Record effective nonsecret settings and version persistent schemas. Reject unknown critical settings or preserve extensions according to contract.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not embed credentials or silently override authorized resource policy.

## 9. Verification and acceptance

Test precedence, invalid values, migration, missing fields and secret redaction.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Configuration authority and classification

Every configurable field MUST have exactly one authoritative contract. Consumers MUST import that contract or use an explicitly reviewed adapter, not independently reinterpret the same key. Classify each field before choosing its representation:

| Class | Owner | Required behavior |
|---|---|---|
| Language semantics | Language specification | Changes require semantic compatibility review |
| Build features | Owning manifest | Resolve before compilation; do not confuse with runtime capabilities |
| Invocation policy | Calling service | Validate before admitting work |
| Resource budget | Resource policy owner | Enforce cumulatively; report exhaustion |
| Target capability | Target discovery or descriptor owner | Verify against selected target; configuration cannot invent capability |
| Secret reference | Credential authority | Resolve only within authorized effect boundary |
| Presentation preference | Presentation owner | MUST NOT change computational meaning |

A field combining multiple classes MUST be split or have an approved contract explaining the interaction. Configuration MUST NOT become a mechanism for bypassing the engineering constitution, safety requirements, verification or authorization.

## 12. Mandatory field specification

Before implementation, the owning file contract MUST record the following for every field, including nested and extension fields:

| Contract element | Required detail |
|---|---|
| Identity | Canonical key, namespace, owner, schema revision |
| Representation | Rust type, wire type, units, valid domain, precision |
| Presence | Required, optional, inherited, explicitly disabled, or computed |
| Default | Value or derivation, rationale, authority, version dependence |
| Sources | Permitted input sources and precedence, including trust classification |
| Merge | Replace, append, keyed merge, or explicit conflict; deletion semantics |
| Validation | Local constraints, cross-field predicates, capability prerequisites |
| Effects | Whether changes affect semantics, artifacts, security, resources or presentation |
| Lifecycle | Immutable per invocation, reloadable, restart-required, or migration-required |
| Disclosure | Public, sensitive, secret reference; logging and fingerprint policy |
| Failure | Typed error classification and state publication behavior |
| Verification | Positive, negative, boundary, precedence and compatibility cases |

This register is a review artifact, not a mandated wire format. An unresolved entry blocks implementation of the affected field. Do not infer defaults from example manifests or incidental behavior.

## 13. Resolution and trust boundaries

Configuration processing MUST separate acquisition, parsing, normalization, merging, validation, authorization and publication. Acquisition of a file, remote profile or secret is an effect and requires the appropriate authority. Pure validation MUST NOT perform hidden network or filesystem access.

The owning specification MUST define a total precedence relation for sources it supports. A typical proposed order is schema defaults, installation profile, project profile, invocation overrides; this example does not establish a universal Zamani precedence order. Mandatory security and resource restrictions are constraints on the resulting configuration, not ordinary values that a higher-precedence untrusted source can override.

For each key, resolve only sources authorized to set that key. Reject conflicting equally authoritative values unless the field contract defines a deterministic merge. Reject duplicate keys where the format does not define an unambiguous interpretation. Preserve provenance of effective values, including defaults and authorized overrides. Never depend on filesystem enumeration, hash-map iteration or environment enumeration order.

Distinguish absent, explicitly null (where supported), empty, false, zero, inherited and disabled. A zero budget MUST NOT silently mean unlimited. An omitted budget MUST NOT silently bypass an enclosing mandatory policy. Unknown keys MUST follow the schema's explicit extension rules; unknown required semantics MUST fail closed.

## 14. Typed representation and validation

Use validated domain types, explicit units and checked conversions. Do not expose raw string maps as the authoritative runtime configuration. Raw input and effective configuration MUST be distinct states, even when represented by private structures in one file. Constructors or validated conversion functions MUST prevent invalid effective states from escaping.

Validation MUST cover syntax, representability, units, ranges justified by semantics, cross-field constraints, feature availability, target compatibility and authorization. Separate deterministic validation from environment-dependent checks; record the capability snapshot used for the latter. Reject arithmetic overflow, invalid floating-point values where prohibited, ambiguous units and lossy conversions unless the contract explicitly defines rounding.

Collect independent diagnostics when safe and useful, but bound diagnostic work through the caller's policy. Never publish partially validated configuration as effective. Error reporting MUST identify the field and safe provenance without echoing credentials or arbitrary untrusted payloads.

## 15. Resource policy and capability separation

A configuration budget is neither a semantic maximum nor proof of available capacity. A target descriptor is neither authorization nor a reservation. Admission MUST consider requested work, effective policy, actual capabilities and available resources independently.

The inspected `src/quantum/ir/core/limits.rs` documents `QuantumIrLimits` as a foundational policy, distinct from qubit identity and physical capacity. Its `unbounded()` contract means no finite ceiling imposed by that policy, not infinite resources. Consumers MUST preserve this distinction. Do not replace the canonical limits type with a local duplicate merely to expose a configuration field.

For each resource dimension define units, accounting owner, scope, reservation/release semantics, overflow behavior and failure classification. Combine nested restrictions without widening the enclosing authorization. For additive usage, check the cumulative amount before committing work; concurrent admission MUST prevent double reservation. A rejected or cancelled operation MUST release reservations according to the resource contract.

Finite defaults MAY be justified operational safeguards if documented, configurable within authority, and not presented as universal semantic ceilings. Representation bounds and actual hardware limits MUST be reported distinctly from policy exhaustion. No arbitrary fixed maximum qubit count, input size, worker count or retry count may be introduced as a language restriction.

## 16. Effective snapshots and reproducibility

Each invocation MUST consume a coherent effective configuration snapshot or an explicitly versioned sequence of updates. Record schema revision, relevant source provenance, semantic/build-affecting values, target capability revision and any nondeterministic inputs needed to explain the result. Do not record secret values in reproducibility metadata.

Artifact keys MUST include every configuration dimension that changes artifact semantics or compatibility. Presentation-only settings SHOULD NOT invalidate computational caches. The owner MUST define canonical encoding, field ordering, default expansion, unit normalization and digest algorithm/version before using a configuration fingerprint. Rust memory layout and process-local Hash output are not persistent fingerprints.

If an external input cannot be reproduced, mark the result accordingly; do not certify reproducibility merely because a manifest exists. Secrets that influence results require a reviewed non-disclosing provenance strategy, not an unsalted digest of a low-entropy secret.

## 17. Security, privacy and external inputs

Treat project manifests, environment variables, command-line values, remote profiles and imported configuration as untrusted until validated. A manifest MUST NOT authorize its own network access, credential disclosure, command execution, deployment or policy escalation. Separate requested effects from approved effects.

Secret references MUST be distinct from public values. Resolve credentials as late as practical through the owning authorized adapter. Redact Display, Debug, diagnostics, telemetry, crash reports and serialized snapshots. Do not copy secrets into artifact names, cache keys, child-process arguments or public environment exports. Any necessary propagation requires explicit scope and a reviewed channel.

Path fields MUST define base directory, normalization, traversal and symlink policy. Authorization checks must apply to the actual opened resource, not solely a textual prefix. Network endpoints MUST be validated against the applicable policy before use. Offline operation MUST remain available where the component contract supports it; missing remote data must produce an explicit outcome rather than silent substitution.

## 18. Reload, concurrency and publication

Default to immutable effective configuration per invocation. A reloadable service MUST specify which fields may change, validation and authorization of updates, synchronization, versioning and rollback behavior. Build a candidate snapshot independently, validate it completely, then publish atomically. Readers MUST observe one coherent version, not a mixture of old and new fields.

An invalid reload MUST leave the previous valid snapshot active and return a typed failure. In-flight operations retain their admitted policy unless an explicitly authorized revocation or cancellation contract applies. Resource policy tightening MUST define treatment of existing reservations; it MUST NOT silently rewrite usage history. No hidden global mutable configuration or implicit environment rereads in pure algorithms.

## 19. Schema evolution and interoperability

Persistent configuration MUST identify its schema and supported compatibility range. Define required versus optional fields, extension preservation, canonical serialization and migration. Adding a defaulted field is compatible only if old effective behavior is preserved where promised. Renaming, changing units, changing precedence or changing a default can be breaking even if parsing succeeds.

Migrations MUST validate the source version, preserve meaning, produce an explicit report and validate the destination before replacing the original. Unsupported versions MUST fail explicitly. Unknown optional extensions may be preserved only under a defined contract; preservation does not authorize execution of unknown semantics. Never silently downgrade a security setting to accommodate an older consumer.

External format adapters MUST translate into the canonical owning configuration, report unsupported or lossy mappings, and avoid introducing a competing configuration authority.

## 20. Repository-specific integration evidence

Inspection baseline: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`.

| Observed path | Integration requirement |
|---|---|
| `Cargo.toml` | Distinguish Cargo feature resolution and build profiles from Zamani invocation policy. Observed default feature list is empty; do not infer implementation from feature names. |
| `Zamani.toml` | Treat conceptual build, deployment and resource settings as input examples until parser, schema and consumers are verified. Do not promote example capacities to defaults. |
| `src/quantum/ir/core/limits.rs` | Reuse canonical policy contracts and preserve the separation of identity, count, policy and hardware capability. |

The inspected excerpts do not establish that all manifest keys are supported, that every limit is enforced by every consumer, or that all feature combinations compile. Those claims require additional source inspection and executable evidence. Reconcile the baseline with the current branch before integration.

## 21. Independent-file-first implementation sequence

Derive order from the actual dependency graph. A typical sequence is foundational units and error contracts, field identities and validated value types, policy contracts, raw schema, pure validation and merge logic, effective snapshot, acquisition adapters, integration façade, then consumer and compatibility tests. Adjust this sequence where actual dependencies require it; do not create placeholder interfaces to force an artificial order.

Foundational configuration values MUST NOT depend on CLI parsing, hardware discovery, deployment, registry transport or execution orchestration. Adapters own external acquisition; consumers receive validated snapshots. Register modules and exports in their owning composition roots only after the underlying contracts are established. Any change to a frozen contract requires impact review rather than silent redefinition.

## 22. Verification matrix

| Requirement | Required evidence |
|---|---|
| Presence semantics | Missing, zero, false, empty and disabled cases remain distinct |
| Precedence | Every supported source pair, equal-priority conflict, forbidden override |
| Validation | Invalid syntax, unknown required field, unit mismatch, overflow, cross-field conflict |
| Resource admission | Exact budget, one beyond budget, cumulative and concurrent reservation, cancellation release |
| Capability mismatch | Valid configuration requesting unsupported capability fails explicitly |
| Determinism | Equivalent authorized inputs yield equivalent effective snapshots and canonical bytes |
| Security | Malicious paths, secret redaction, unauthorized effects and policy escalation rejected |
| Reload | Invalid update preserves old snapshot; concurrent readers observe coherent versions |
| Compatibility | Supported old schema migration, unknown required semantics, changed defaults reviewed |
| Offline behavior | No implicit network acquisition; missing external dependency reported |

Use unit, integration, property and adversarial tests as applicable. Record exact commands, feature selections, target and outcomes. A skipped test is not a pass. Documentation-only work specifies these gates but does not claim they have executed.

## 23. Acceptance and rejection

Reject a contribution that introduces competing field ownership, ambiguous precedence, unchecked conversion, silent fallback, hardcoded architectural capacity, secret disclosure, hidden effects, unsupported capability claims, partially published configuration, or unversioned incompatible changes. Reject any configuration mechanism that permits bypassing mandatory safety or authorization.

Acceptance requires an approved field register, actual dependency and consumer inspection, complete validation and failure contracts, traceable verification evidence, compatibility review and explicit unresolved limitations. Record the effective contract revision and affected consumers. A configuration change is complete only when its behavior is documented and verified at the relevant boundaries, not merely when its parser accepts input.

## 24. Final declaration

Configuration exists to express authorized choices within Zamani's architectural contracts. It MUST preserve Safe Rust, canonical ownership, explicit resource management, privacy, sovereignty and POCO-REAF. No example, default, environment variable or manifest may silently redefine the language or expand authority. This proposed standard remains subject to repository governance approval.
