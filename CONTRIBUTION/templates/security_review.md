# Zamani — Security Review Template

## 1. Identity and authority

Repository: `Benwellonedge28/Zamani`  
Path: `CONTRIBUTION/templates/security_review.md`  
Status: Proposed normative template; approval required.  
Inspected revision: `86953f4af2459c3a3ebc598397e77fa47938c9af`.

This template governs security review records, not runtime security policy, vulnerability disclosure authority or permission to execute tests. Apply root `AGENTS.md`, applicable nested instructions, approved architecture and the security, testing, dependency, CI/CD and quality specifications. Resolve conflicts through governance before implementation. The fields below are prompts for a future review, not claims about an existing implementation. Replace every prompt with evidence, a justified non-applicability determination or an explicit unresolved item. Never substitute a blank field for a security decision.

| Record field | Required entry |
|---|---|
| Review identity and revision | Stable identifier, record revision, date and previous review |
| Assignment and authority | Authorized scope, operations, restrictions and approval reference |
| Candidate | Repository, exact base and candidate revision or artifact digest |
| Component | Actual paths, owner, interfaces and affected consumers |
| Review participants | Author, reviewer, decision authority and independence limitations |
| Environment | Toolchain, features, targets, deployment and provider configuration |
| Governing contracts | Exact revisions and applicable obligations |
| Review status | Proposed, assessed or authorized disposition with evidence; do not invent approval |

## 2. Scope, baseline and assumptions

Record the change inventory, unchanged but affected interfaces, dependencies, generated inputs, configuration, deployment artifacts and excluded surfaces. Identify each exclusion's rationale, owner and impact on the claim. Distinguish enumerated files from inspected files and executed checks. Establish the security properties claimed, adversary capabilities, trust assumptions, operating conditions and failure consequences. Identify evidence invalidated by changed code, configuration, dependencies, credentials, hardware, provider behavior or threat intelligence. A source review is not a deployment assessment. No review may claim absolute security.

| Surface | Exact identity | Inspection performed | Assumption or exclusion | Consequence | Evidence |
|---|---|---|---|---|---|
| Record each surface | Path/revision/digest | Method and extent | Explicit statement | Affected claim | Reference |

## 3. Threat model and trust boundaries

Use the threat modelling specification. Inventory assets, actors, entry points, data flows, trust zones and privilege transitions. Include local files, source and IR, packages, generated artifacts, build scripts, plugins, hardware and external responses where applicable. Describe confidentiality, integrity, availability, authenticity, isolation and physical safety requirements separately. For each threat, document prerequisites, affected asset, plausible consequence, existing control, proposed control, verification and residual risk. Distinguish observed vulnerabilities from hypotheses. Do not treat a trusted identity as proof of trustworthy input. A diagram must agree with the actual interfaces and identify untrusted boundaries.

| Asset/flow | Owner | Trust boundary | Threat and prerequisites | Required property | Control | Evidence | Residual risk |
|---|---|---|---|---|---|---|---|
| Repeat per flow | Canonical owner | Source/destination | Scenario | Explicit invariant | Enforcement point | Reference | Finding reference |

## 4. Authorization, isolation and secure defaults

For each privileged operation, record principal, authenticated identity, requested capability, resource, action, scope, expiry or revocation semantics, policy owner and enforcement location. Authentication, hardware capability and authorization are distinct. Verify default denial where permission is required, least privilege, tenant isolation, delegation restrictions and enforcement at the actual effect boundary. Test revoked or expired permissions, mismatched resource identities, concurrent changes and replay where relevant. If authorization and effect cannot be atomic, document the race and approved mitigation; a preflight is not atomic enforcement. No implicit permission expansion, hidden remote control or unauthorized remote disable. Do not invent a new capability type when a canonical contract exists.

| Operation | Principal | Required capability | Policy source | Enforcement | Denial behavior | Race/revocation handling | Evidence |
|---|---|---|---|---|---|---|---|
| Repeat per operation | Identity | Scope | Version | Actual boundary | Structured error | Contract | Positive and negative tests |

## 5. Safe Rust and implementation boundaries

Record crate-level enforcement, applicable lint policy, actual unsafe-code exposure, FFI, assembly, generated code, dependencies and native libraries. First-party code uses Safe Rust under AGENTS section 8; the inspected root library has `#![forbid(unsafe_code)]`. An exception cannot override that crate attribute. Any genuinely necessary external interoperability exception requires explicit owner approval, separately audited minimal boundary, safety contract, invariants, threat analysis, ownership and lifetimes, failure handling, platform limitations, verification and independent review. Do not create a wrapper merely to conceal unsafe behavior. Review panic paths, integer conversions, arithmetic overflow, indexing, ownership, shared state, synchronization and error handling. Safe Rust does not establish logical correctness, confidentiality or resistance to resource exhaustion.

| Boundary | Safety policy | Exposure | Invariant | Failure behavior | Authorization | Verification |
|---|---|---|---|---|---|---|
| Repeat per boundary | Actual attribute/contract | Direct/transitive | Explicit | Structured | Evidence or not applicable | Exact check |

## 6. Untrusted input, serialization and semantic integrity

Identify each parser, decoder, importer, configuration reader, protocol endpoint and provider response. Specify schema/version, encoding, numeric representation, endianness, canonical identities, unknown fields, extension preservation and resource restrictions. Validate structure and semantics before use; validate authorization separately. Check malformed, truncated, oversized, nested, duplicate, ambiguous and incompatible input; reject unsupported semantics rather than silently dropping them. Persistent formats must not depend on undocumented Rust layout. Archive and path handling must prevent traversal, unintended overwrite and link escape. Migration must preserve required meaning and must not blindly execute historical artifacts. Record whether integrity checks authenticate origin or merely detect corruption.

| Input | Schema and version | Validation owner | Invariants | Resource policy | Invalid-input outcome | Compatibility | Tests |
|---|---|---|---|---|---|---|---|
| Repeat per boundary | Exact contract | Owner | Structural/semantic | Source | Error and cleanup | Unknown fields/extensions | References |

## 7. Resource security, concurrency and cancellation

Record memory, CPU, storage, network, queue, recursion, expansion, execution and hardware resource budgets as applicable. Derive restrictions from actual capabilities, configuration, authorization, representation, protocol, security or algorithmic requirements; do not impose arbitrary architectural ceilings. Absence of an explicit limit does not remove physical or security constraints. Identify allocation and release owners, accounting units, checked arithmetic, admission, backpressure, fairness, cancellation and partial-result semantics. Assess amplification, starvation, deadlock, races, stale reservations, retry storms and cleanup after failure. For distributed effects, reconcile uncertain outcomes before retrying non-idempotent operations. Document whether cancellation stops computation, prevents publication or merely requests termination; do not promise rollback of irreversible effects.

| Resource | Budget source/unit | Admission | Accounting owner | Exhaustion behavior | Cancellation/cleanup | Evidence |
|---|---|---|---|---|---|---|
| Repeat per resource | Negotiated/configured | Before allocation | Canonical owner | Error/partial result | Actual guarantee | Boundary tests |

## 8. Cryptography, secrets and integrity

Use approved reviewed cryptographic implementations and the cryptography and secrets specifications. Record security objective, algorithm and protocol versions, key ownership, entropy assumptions, nonce uniqueness requirements, authenticated context, verification order, key lifecycle, rotation, revocation and migration. Justify cryptographic constants by the applicable standard or security analysis. Never invent primitives or silently downgrade authentication. Distinguish hashes, signatures, MACs and encryption by their guarantees. Review key storage, access, backup, recovery, logging, error messages and destruction limitations. Do not include actual secrets in the review, fixtures or public evidence. Use synthetic credentials for tests. Record algorithm agility and historical artifact verification without unsupported perpetual-security promises.

| Cryptographic use | Objective | Approved implementation/version | Key/nonce lifecycle | Failure behavior | Migration | Evidence |
|---|---|---|---|---|---|---|
| Repeat per use | Property | Reference | Owner and constraints | Reject/structured error | Compatibility plan | Known-answer/negative tests |

## 9. Privacy, sovereignty and external processing

Inventory data categories, purpose, collection, storage, recipients, access, retention, deletion and export. Record lawful or authorized processing basis as applicable without asserting legal compliance from technical checks alone. Prefer offline operation where technically possible. Identify every network path, including dependency resolution, telemetry, crash reporting and provider calls. Verify consent for external processing, user-controlled configuration, transparent data handling, local alternatives where supported and portable artifacts. Disclose inherent external communication requirements. Test offline behavior under actual network isolation; an offline flag alone is insufficient evidence. Minimize sensitive diagnostics and preserve necessary audit evidence through approved restricted storage. Do not disclose secrets or personal data in public review records.

| Data/flow | Purpose | Recipient | Authorization | Storage/retention | Offline behavior | User control | Evidence |
|---|---|---|---|---|---|---|---|
| Repeat per category | Necessity | Local/external | Reference | Policy | Actual behavior | Export/delete as applicable | Tests |

## 10. Dependencies, build and supply chain

Record resolved dependency graph, source identities, checksums, lockfile, features, targets, build scripts, proc macros, native libraries, toolchain, generated sources and distribution artifacts. Assess necessity, license, maintenance, security history, transitive dependencies, platform compatibility, performance, unsafe exposure, offline availability and replaceability. Record advisory database identity and date, scanner version, scope and exclusions. A clean scan is not proof of absence of vulnerabilities. Verify artifact provenance and authenticity where required; checksums alone do not establish origin. Protect signing and publishing credentials from untrusted candidate code. Review build isolation, reproducibility, immutable promotion and release authorization. Do not silently modify manifests or lockfiles to make a review pass.

| Input/dependency | Exact version/source | Risk and necessity | Review evidence | Mitigation | Owner | Disposition |
|---|---|---|---|---|---|---|
| Repeat per relevant item | Resolved identity | Applicable criteria | Advisory/license/provenance | Approved control | Responsible owner | Explicit outcome |

## 11. Domain-specific and cross-component review

Apply the same security properties across computational domains while respecting their actual semantics and canonical owners. Record applicable cases, not a claim that all domains are implemented. Classical: memory and execution isolation, numeric correctness and privilege boundaries. Quantum: logical versus physical identities, measurement disclosure, provider trust, calibration provenance and irreversible operations; do not assume arbitrary quantum state copying or rollback. HDL: clock/reset, synthesis constraints, physical interlocks and hardware-specific verification. AI/tensor: untrusted models and inputs, artifact loading, data leakage, numerical and resource constraints. Distributed: identity, replay, partition, stale state, reconciliation and cross-tenant isolation. Embedded/accelerator: firmware authenticity, device capabilities, resource restrictions and physical safety. Hybrid: cross-domain translation, authority propagation and semantic preservation. Future domains extend through approved contracts, not a closed security taxonomy. Simulation evidence must not be represented as physical hardware verification.

| Domain/interface | Canonical owner | Security invariant | Target assumptions | Failure consequence | Verification | Limitation |
|---|---|---|---|---|---|---|
| Repeat per applicable boundary | Actual owner | Property | Capabilities | Impact | Method | Unverified conditions |

## 12. Findings, remediation and residual risk

Assign stable finding identities. Record observed behavior, expected contract, affected candidate, reproducibility, severity rationale, exploitability assumptions, impact, evidence and owner. Use approved risk classification; do not invent universal numerical thresholds. Distinguish confirmed, suspected and disproven findings. Preserve restricted evidence and use approved vulnerability reporting channels; do not invent contact details. Separate containment, correction and verification authority. No unauthorized remediation, credential rotation, deployment or disclosure. Track dependencies and regression tests. Technical debt requires reason, scope, risk, affected components, removal strategy and verification; never hide a critical correctness or security defect as debt. Residual risk acceptance requires actual authority and cannot override mandatory constitutional requirements. Reopen findings when evidence becomes stale.

| Finding ID | Contract/observation | Impact and likelihood rationale | Evidence | Owner | Correction/containment | Verification | Residual risk/authority |
|---|---|---|---|---|---|---|---|
| Repeat per finding | Expected vs actual | Conditions | Restricted reference | Responsible party | Authorized plan | Regression | Explicit disposition |

## 13. Verification and evidence

Record exact candidate, environment, command or method, tool versions, configuration, inputs, expected behavior, observed behavior, exit status and evidence reference. Use canonical outcomes: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. Justify applicability and distinguish advisory checks from mandatory gates. Required missing, failed or inconclusive evidence blocks a positive claim. Preserve failed attempts and avoid cherry-picking retries. Inspect raw workflow outcomes: a successful summary job or tolerated failure is not proof that every security check passed. Never weaken assertions, disable security checks or execute untrusted code outside approved isolation. Independent review must be real, not an AI-generated assertion of independence.

| Check ID | Requirement | Candidate/environment | Method and expected result | Actual result | Outcome | Evidence | Reviewer |
|---|---|---|---|---|---|---|---|
| Repeat per check | Contract | Exact identities | Reproducible procedure | Observation | Canonical outcome | Reference | Actual participant |

### Verification scenarios

The following are reusable scenario prompts. Select applicable cases, derive concrete inputs and expected results from the reviewed contract, and record actual outcomes separately.

1. SR-V01: Unauthorized principal attempts a privileged action; no protected effect occurs.
2. SR-V02: Expired or revoked capability is presented; enforcement rejects it at the effect boundary.
3. SR-V03: Resource identity differs from the authorized scope; access is denied.
4. SR-V04: Concurrent authorization change occurs; approved race-handling contract is satisfied.
5. SR-V05: Malformed or truncated input reaches a decoder; structured rejection and cleanup occur.
6. SR-V06: Unsupported schema or extension is encountered; required meaning is preserved or input rejected.
7. SR-V07: Input expansion exceeds negotiated budget; bounded failure and accounting are verified.
8. SR-V08: Cancellation interrupts resource-intensive work; ownership and partial-result guarantees hold.
9. SR-V09: Concurrent operations contend for shared state; invariants and isolation hold.
10. SR-V10: Untrusted archive contains escaping paths or links; no unauthorized write occurs.
11. SR-V11: Candidate violates applicable unsafe-code policy; verification rejects it.
12. SR-V12: Tampered authenticated artifact is supplied; verification rejects it before use.
13. SR-V13: Invalid cryptographic input or nonce-policy violation occurs; approved failure behavior holds.
14. SR-V14: Synthetic secret enters diagnostic path; unauthorized disclosure does not occur.
15. SR-V15: Network is unavailable or denied; documented offline behavior is observed.
16. SR-V16: External processing lacks consent; no unauthorized transfer occurs.
17. SR-V17: Dependency source or digest differs from approved resolution; admission fails.
18. SR-V18: Mandatory security check fails or is skipped; positive gate claim is blocked.
19. SR-V19: Provider response violates capability or semantic contract; boundary rejects it.
20. SR-V20: Distributed operation loses acknowledgement; reconciliation precedes unsafe retry.
21. SR-V21: Historical artifact violates current security assumptions; execution is blocked or authorized migration required.
22. SR-V22: Candidate changes after review; affected evidence is invalidated and revalidation required.

## 14. Acceptance criteria

Each applicable criterion requires traceable evidence. Non-applicability must be justified; this list is not a substitute for component-specific requirements.

| ID | Acceptance condition |
|---|---|
| SR-A01 | Exact candidate and review scope identified. |
| SR-A02 | Governing instructions and authority references resolved. |
| SR-A03 | Affected interfaces and exclusions documented. |
| SR-A04 | Assets and trust boundaries mapped. |
| SR-A05 | Threat assumptions and security properties explicit. |
| SR-A06 | Every material threat mapped to control or finding. |
| SR-A07 | Least privilege and capability enforcement evidenced. |
| SR-A08 | Revocation, denial and relevant races evaluated. |
| SR-A09 | Isolation and secure defaults verified where applicable. |
| SR-A10 | Safe Rust enforcement and exposure assessed. |
| SR-A11 | Any exception has required authority and independent evidence. |
| SR-A12 | Untrusted inputs and semantic validation covered. |
| SR-A13 | Serialization and compatibility security assessed. |
| SR-A14 | Resource restrictions justified without arbitrary ceilings. |
| SR-A15 | Exhaustion, concurrency and cancellation behavior verified. |
| SR-A16 | Cryptographic contracts and key lifecycle assessed. |
| SR-A17 | Secrets protected in implementation and evidence. |
| SR-A18 | Privacy and data-flow inventory complete for scope. |
| SR-A19 | Offline behavior and external consent evaluated. |
| SR-A20 | No hidden remote control or unauthorized telemetry admitted. |
| SR-A21 | Resolved dependencies and supply-chain risks assessed. |
| SR-A22 | Artifact integrity and authenticity claims distinguished. |
| SR-A23 | Applicable domain-specific invariants verified. |
| SR-A24 | Findings have owners, evidence and remediation disposition. |
| SR-A25 | Residual risks and unresolved critical defects visible. |
| SR-A26 | Required verification outcomes and limitations recorded. |
| SR-A27 | Candidate-bound review and authorization evidence present. |
| SR-A28 | Final disposition does not exceed verified scope or override mandatory gates. |

## 15. Disposition, reporting and template maintenance

Complete the review with exact candidate identity, verified operating conditions, accepted and unresolved findings, required remediation, evidence gaps, residual risk authority, revalidation triggers and next authorized action. A review is not implementation permission, release permission or production certification. Use the constitutional completion report fields: assignment, repository, base commit, components inspected, files inspected, applicable instructions, files created, modified and deleted, design contracts satisfied, verification performed and results, unexecuted checks, known limitations, outstanding work, commit, pull request and repository verification status. Preserve prior review revisions and restricted evidence according to approved policy; no arbitrary universal retention period or record count. Revalidate after material changes. Maintain the template through authorized governance and compatibility review.

Template preparation evidence: fresh repository retrieval of AGENTS.md (sections 8, 48, 49, 59), opening src/lib.rs and template tree in CONTRIBUTION/ARCHITECTURE.md at the stated revision. Opening portions of security governance, threat modelling, capability security, input validation, cryptography, dependency and supply-chain security, secrets, privacy, sovereignty, unsafe exceptions, vulnerability reporting, security testing, CI security checks and template framework were inspected in the 215-document archive. This is scoped inspection, not an exhaustive audit. The tables and scenario identifiers are proposed human-readable record conventions, not a new runtime schema or approved policy. No live security review, scanner execution, compilation, hardware testing, independent review or executable template validation was performed. No remote repository mutation or PR is authorized by this document.
