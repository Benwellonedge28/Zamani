# Threat modelling

Status: Proposed normative contribution standard

Authority: Root `AGENTS.md` and approved repository specifications.

## 1. Purpose and ownership

Owner: Component design owners.

Threat models describe security assumptions and risks, not authorization to implement unrelated controls.

## 2. Applicability and authority

Contributors MUST inspect applicable instructions, actual component interfaces and approved designs before applying this standard. Conflicts MUST be reported; this document does not authorize implementation or policy changes.

## 3. Model inputs

Record assets, actors, entry points, trust zones, data flows, privilege transitions, external dependencies and deployment assumptions. Include build-time and runtime threats and compromised providers.

## 4. Analysis

For each threat record preconditions, affected assets, impact, likelihood rationale, mitigation, residual risk and owner. Consider spoofing, tampering, disclosure, denial of service, privilege escalation and replay. Do not assign numerical risk scores without defined methodology.

## 5. Maintenance

Version the model with the relevant design and link controls to file contracts. Reassess changes to serialization, extension loading, execution, remote access and resource accounting.

## 6. Integration and resource contracts

Use canonical types and explicit trust boundaries. Specify failure behavior, cancellation, concurrency and resource accounting where applicable. Limits MUST derive from configuration, negotiated capabilities, security policy or justified representation constraints; absence of an explicit limit does not remove physical restrictions. First-party implementation MUST use Safe Rust unless an owner-approved exception applies.

## 7. Acceptance evidence

- Every trust-boundary crossing has a threat assessment.
- Each accepted residual risk has an authorized decision and review trigger.
- Record exact revision, applicable requirements, test results and unresolved risks. Do not claim verification without evidence.

## 8. Review and change control

Design independent contracts before dependent implementations. Reconcile changes with authoritative component specifications, compatibility requirements and the repository instruction hierarchy. Documentation-only assignments MUST NOT modify executable code, dependencies or workflows.

---

## 9. Repository baseline and authority reconciliation

This proposed expansion is grounded in commit `86953f4af2459c3a3ebc598397e77fa47938c9af`. It is a contribution contract, not a claim that every control is implemented. Sections 48–50 of root AGENTS.md govern security, sovereignty and autonomy. The following inspected interfaces constrain security design:

| Authority | Requirement for threat models |
|---|---|
| `src/distributed/security/authorization.rs` | Validate the active authenticated session for every authorization; obtain attributes from trusted context providers; never cache or reuse request-scoped permits. |
| `src/zur/security/policy.rs` | Denial, indeterminate decisions, outstanding obligations and missing mandatory audit confirmation prevent protected execution. |
| `src/stdlib/security/mod.rs` | Separate cryptography, hashing, signatures, managed keys, identity and policy; provider declarations are not evidence. |
| Root `AGENTS.md` | Explicit assumptions, least privilege, isolation, no unauthorized telemetry, no autonomous policy escalation. |

Distributed authorization does not make external effects transactional. Models MUST address uncertain outcomes independently of authentication. Portable and distributed identities MUST be mapped by approved adapters, not assumed interchangeable. Historical runtime paths require reconciliation against current ZUR paths before implementation. No new security engine is authorized by this document.

## 10. Required model dossier

For each component and deployment profile, maintain a versioned dossier adjacent to the approved design or at an explicitly registered location. The exact path and machine-readable schema require owner approval; this section specifies logical fields rather than a new Rust type.

| Record | Required content |
|---|---|
| Scope | Component, commit, configuration, features, target, excluded areas with justification |
| Asset | Stable local reference, owner, classification, confidentiality/integrity/availability needs, lifecycle |
| Actor | Identity class, legitimate rights, potential attacker capabilities, credentials and constraints |
| Boundary | Source and destination trust zones, crossing mechanism, enforcement authority, failure semantics |
| Flow | Data and control direction, schema, sensitivity, destination, authorization, persistence and deletion |
| Assumption | Statement, supporting evidence, dependent threats, invalidation trigger, owner |
| Threat | Stable scoped reference, affected assets, prerequisites, violated invariant, impact and uncertainty |
| Control | Owning file contract, trigger, required evidence, failure outcome, resource cost |
| Risk decision | Residual exposure, rationale, authorized approver, scope, review trigger |
| Verification | Requirement references, fixture, expected result, actual result, revision, environment |

Identifiers MUST remain stable across editorial changes; reuse a repository canonical identity where applicable. Never derive security identity from display text or process addresses. All references MUST resolve or explicitly identify an external authority and its version. A missing record is not a negative finding. Security-sensitive details MUST be restricted to authorized readers; public contribution documentation should contain sanitized summaries rather than secrets or live exploitation material.

## 11. Threat discovery procedure

The component owner MUST enumerate real entry points and effects from code, configuration, build definitions and approved design. Decompose the actual architecture before classifying threats. Use the OWASP Threat Modeling Project (https://owasp.github.io/www-project-threat-modeling/) as informative guidance: establish scope, identify failures and abuse, select responses, then validate the outcomes. No external service or proprietary modeling application is required.

For each boundary, consider spoofing, tampering, repudiation, disclosure, denial of service and privilege escalation. Add privacy harms, replay, downgrade, compromised dependencies, unsafe physical effects, accidental faults and correlated failures where applicable. These categories are discovery prompts, not an exhaustive enumeration or a closed computational-domain taxonomy.

Trace indirect paths: a source document may influence a compiler, cache entry, generated artifact and execution provider. A malicious plugin can cross several trust zones without traversing a network. Include administrators, compromised authorized accounts, malicious extensions, untrusted peers, suppliers, physical attackers where relevant and ordinary operator mistakes. State explicitly whether host compromise, malicious firmware or physical access is within scope. Excluding a threat requires justification and a documented consequence for claimed guarantees.

## 12. Domain coverage and control ownership

| Surface | Required analysis | Required control evidence |
|---|---|---|
| Grammar and lexer | Malformed encoding, adversarial nesting, token confusion | Strict decoding, canonical tokens, admission accounting, structured incomplete results |
| Parser and semantics | Recovery mistaken for validity, extension spoofing | Separate completion and validity, resolved extension snapshot, negative conformance tests |
| ZUIR and lowering | Invalid transformations, lost security effects | Verified input/output invariants, preserved mandatory constraints |
| Classical | Aliasing, concurrency races, arithmetic overflow | Ownership and checked arithmetic, race-sensitive tests, resource rollback |
| Quantum | Unauthorized measurement, manipulated calibration, noisy evidence mistaken for certainty | Authorized observation, provenance and freshness, explicit statistical uncertainty |
| HDL and accelerators | Unsafe device effects, untrusted bitstreams, incorrect simulation equivalence | Verified artifact and target compatibility, isolation and device authorization |
| AI | Untrusted model output, prompt injection, poisoned inputs, unauthorized tool calls | Separate proposal from authority, validate outputs, constrain tool scope and budget |
| Hybrid | Cross-domain confused deputy, mismatched resource lifetimes | Canonical identity mapping, explicit effect boundaries, release evidence |
| Distributed | Replay, stale sessions, compromised peers, partitioned audit | Fresh session validation, trusted attributes, scoped permits, reconciliation |
| Backend and ZHAL | Malicious tools, false capability evidence, unsafe fallback | Explicit tool invocation, verified provider evidence, no security downgrade |
| ZUR | Unauthorized dispatch, inadequate isolation, uncertain cancellation | Policy confirmation, actual isolation evidence, execution outcome reconciliation |
| Standard library | Key exposure, nonce misuse, provider substitution | Managed key handles, algorithm-specific invariants, policy-compatible providers |
| Danga | Dependency substitution, cache poisoning, unauthorized publication | Source-bound package identity, artifact verification, authorized transactions |
| Tooling | Malicious workspace, stale edits, diagnostic leaks | Revision-bound edits, explicit user intent, sanitized output |
| Future domains | New effects and cross-domain trust crossings | Extension-specific model, canonical integration and verification |

The table is a minimum analysis scope, not proof that the listed controls already exist. A contributor MUST identify concrete owning interfaces and inspect their implementations before claiming mitigation. Domain-specific numerical tolerances, physical limits and hardware capability constraints belong to their owning contracts, not to universal security rules.

## 13. Risk assessment and disposition

Record impact separately for confidentiality, integrity, availability, privacy, safety and sovereignty as applicable. Assess likelihood using prerequisites, exposure, attacker access, deployed controls and evidence quality. Unknown likelihood MUST remain unknown; it MUST NOT become zero. Numeric scoring is optional only under an approved, versioned methodology with defined scales and aggregation. Avoid multiplying ordinal categories as though they were measured probabilities.

Disposition MUST be one of elimination, mitigation, transfer with retained obligations, or authorized acceptance. Unknown or unresolved threats remain open. An asserted mitigation without verification is not a closed risk. A contractual transfer does not remove technical exposure. Acceptance MUST bind the exact deployment scope, assumptions and residual consequence; it cannot override AGENTS.md or authorize a prohibited operation. A contributor cannot accept risk on behalf of the repository owner merely by marking a record reviewed.

Release gates MUST block claims of readiness when mandatory controls are absent, required security evidence is indeterminate, or risk disposition lacks authorization. An approved exception MUST state its boundaries and review trigger. No arbitrary universal risk threshold is introduced here.

## 14. Enforcement and temporal threats

For each protected effect record the subject, action, resource, context, current policy, grant scope and relevant evidence. Model time-of-check/time-of-use races explicitly. Revalidate at the actual effect boundary or use an authority-backed lease or atomic enforcement mechanism that binds the checked object to the effect. Never assume a pathname, mutable provider descriptor or cached decision is still valid.

Authentication, trust, authorization, capability, feasibility, reservation, isolation and completion are distinct facts. Missing mandatory evidence fails closed. A successful policy response does not prove isolation. Required audit confirmation must precede the effect where mandated; record the actual outcome separately. A timeout or cancellation request does not establish remote termination. Unknown external outcomes require reconciliation before retry; cancellation must not automatically repeat an authorized side effect.

Model policy changes during execution, revoked credentials, expiry, clock uncertainty and provider replacement. Define how in-flight operations are fenced, stopped or reconciled using the actual provider contract. Do not claim immediate global revocation in partitioned systems. Offline profiles must disclose freshness limitations without silently allowing stale mandatory evidence.

## 15. Resource exhaustion and availability

For each admission point account for input bytes, decoded expansion, queued work, active operations, retained state, output, diagnostics, network transfer and relevant physical resources. Specify ownership of reservations and their release on every terminal path. Use checked arithmetic and fallible allocation where supported. Resource exhaustion must not become successful validation or an authorization bypass.

Operational policies derive from explicit configuration, negotiated capability or representation constraints. Defaults must have documented rationale and be overrideable within mandatory policy. Unlimited configuration is not a physical guarantee. Model nested work, shared pools, aggregate consumption and adversarial cancellation. Avoid recursive processing of untrusted depth unless a justified bound or safe iterative approach is established. Verify fairness and backpressure under concurrent tenants. Failure of logging or audit must preserve the distinction between optional observability and mandatory security evidence.

## 16. Privacy, sovereignty and long-term operation

Model collection, purpose, consent, processing location, retention, export, backup and deletion for sensitive assets. Metadata, diagnostic paths, timing and identifiers can disclose information even when content is encrypted. Avoid transmitting unnecessary data to external tools. Local operation must not acquire hidden telemetry or mandatory external dependencies. A local provider is not automatically trustworthy.

For POCO-REAF, document cryptographic agility, migration of persistent formats, trust-root rotation, offline verification and dependency availability. Preserve verification evidence when algorithms or providers change. No security model can promise perpetual cryptographic strength or infinite resource availability. Distinguish user-controlled revocation from forbidden hidden remote-disable mechanisms. Runtime-free AOT must state which platform or generated-code controls enforce its requirements without silently requiring ZUR.

## 17. Verification matrix

The following scenarios are mandatory when applicable. Each row requires a concrete fixture, owning control, expected result, actual evidence and revision. Synthetic fixtures must not contain production secrets. A nonapplicable scenario requires a reason.

| Scenario | Expected observable result |
|---|---|
| TM-01 malformed source encoding | Explicit rejection, no fabricated token stream |
| TM-02 recovered parse | No semantic validity inferred |
| TM-03 incomplete diagnostic collection | No complete validity certificate |
| TM-04 unknown mandatory extension | Explicit unsupported outcome |
| TM-05 altered security effect in lowering | Verification rejects transformation |
| TM-06 malformed serialized length | Reject before excessive allocation |
| TM-07 aggregate resource exhaustion | Structured budget failure, reservations reconciled |
| TM-08 concurrent admissions | No oversubscription beyond authoritative policy |
| TM-09 cancelled queued work | No unauthorized dispatch |
| TM-10 identity reference without authentication | Denied |
| TM-11 expired session | No new permit |
| TM-12 revoked session | No new permit |
| TM-13 forged caller attributes | Not accepted as trusted context |
| TM-14 indeterminate policy | Denied |
| TM-15 not-applicable policy | Denied |
| TM-16 unresolved obligation | Protected effect prevented |
| TM-17 failed mandatory audit | Protected effect prevented |
| TM-18 reused request permit | Rejected or new authorization required |
| TM-19 changed resource after check | Revalidation or atomic binding prevents wrong effect |
| TM-20 declared isolation without evidence | No protected execution |
| TM-21 tampered artifact | Integrity failure |
| TM-22 stale provider capability | No unsupported dispatch inferred |
| TM-23 transport interruption during effect | Outcome remains uncertain until reconciled |
| TM-24 duplicate delivery | No duplicate unauthorized effect |
| TM-25 cancelled remote request | No false termination confirmation |
| TM-26 compromised dependency fixture | Trust/integrity policy rejects it |
| TM-27 mismatched cache provenance | Cache entry rejected |
| TM-28 secret in diagnostic fixture | Secret absent from exposed output |
| TM-29 unauthorized external processing | No transmission |
| TM-30 offline stale trust evidence | Explicit freshness limitation; mandatory check fails closed |
| TM-31 untrusted AI tool instruction | No privilege escalation or unauthorized tool invocation |
| TM-32 unauthorized quantum observation | No measurement dispatched |
| TM-33 stale calibration | No unsupported fidelity claim |
| TM-34 incompatible hardware artifact | No device programming |
| TM-35 stale editor revision | No unauthorized source overwrite |
| TM-36 policy-changing extension | No unapproved policy mutation |
| TM-37 failed recovery verification | No successful recovery claim |
| TM-38 changed model assumption | Dependent risk records reopened |

Passing synthetic tests is evidence only for the tested environment. Physical isolation, provider behavior, statistical claims and distributed failure guarantees require corresponding integration evidence. Formal proofs state assumptions and verified properties; they do not replace validation of environmental assumptions.

## 18. Implementation sequencing and integration evidence

Threat-model design precedes new protected execution paths. Establish assets and identities first, then trust boundaries, policy contracts, resource contracts, validation, enforcement, adapters and verification in dependency order. Existing canonical types and authorities take precedence over new proposed types. Do not create placeholder security modules or generic duplicated engines. For each control, the file-level contract MUST identify inputs, outputs, ownership, authorized effects, cancellation, concurrency, errors, resource accounting and negative tests. First-party code remains Safe Rust subject only to approved exceptions under AGENTS.md.

Suggested review evidence structure (illustrative, not a frozen serialization schema):

```yaml
model: component-scoped-reference
revision: exact-source-commit
profile: approved-deployment-profile
threat: stable-local-reference
boundary: registered-boundary-reference
control: owning-file-contract-reference
verification:
  scenario: TM-14
  expected: protected-effect-denied
  observed: not-run
  evidence: null
residual_risk:
  disposition: unresolved
  authorization: null
  review_trigger: policy-contract-change
```

The example deliberately records missing evidence rather than fabricating approval or results. Do not include private keys, live credentials or sensitive source in review artifacts. Where evidence cannot be shared, provide an authorized restricted reference and explain the review limitation.

## 19. Maintenance and review gates

Reassess affected threats when source or dependency revisions, policy, trust roots, provider versions, deployed features, data flows, serialization, hardware, isolation, AI tool permissions, recovery schemes or resource accounting change. Incidents and newly discovered vulnerabilities reopen relevant risks. Maintain dependency links from assumptions to threats, controls and tests; uncertainty about impact requires broader review, not silent reuse of earlier approval.

The review sequence is scope validation, boundary coverage, threat enumeration, risk disposition, control-design verification, implementation evidence and authorized residual-risk decision. Document reviewer role and decision without inventing approval. Separate planned mitigation, implemented mitigation and verified mitigation. An unavailable reviewer or missing evidence is a blocker for the corresponding readiness claim.

## 20. Completion declaration

This proposed contribution standard is complete for review when all records and mandatory gates above can be traced to the owning architecture. It does not certify the repository or authorize implementation. The dossier location, schema, risk methodology, approval roles and cross-authority identity mapping require reconciliation with existing governance before adoption. Relevant source excerpts were inspected at the stated commit; a full repository security audit and executable verification remain outstanding.
