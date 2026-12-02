# Zamani — Verification Evidence

Path: `CONTRIBUTION/verification/verification_evidence.md`  
Status: Proposed normative contribution specification; pending architectural acceptance  
Authority: Root AGENTS.md, applicable nested instructions, approved semantic and component specifications  
Implementation: Stable Safe Rust, repository edition and MSRV  
Objective: Program Once, Compile Once, Run Everywhere, Anywhere, Forever (POCO-REAF)

## 1. Purpose and normative boundary

This document governs the lifecycle of evidence used to establish verification claims. MUST denotes a mandatory requirement upon approval; SHOULD requires a documented justification for deviation; MAY denotes an allowed choice. It complements the six other documents in this directory. It owns contribution requirements for evidence, not canonical IR, proof algorithms, mathematical definitions, authorization, artifact storage or resource accounting. Existing interfaces remain authoritative until an approved migration changes them. Evidence is not permission to execute, a release approval, or proof of properties outside its scope.

## 2. Inspected repository baseline

Baseline `86953f4af2459c3a3ebc598397e77fa47938c9af`. The target path was confirmed absent. Inspected excerpts of `src/zuir/verify/full.rs` and `src/quantum/error_correction/distance.rs` establish the following concrete integration constraints. Root AGENTS.md was retrieved; section 51 was inspected in preceding work at the same commit. No compilation or executable verification was performed.

| Authority | Evidence implication |
|---|---|
| ZUIR FullVerificationInput | Borrowed collections must describe one snapshot; the caller supplies the complete relevant context. |
| FullVerificationReport | Issues and completed stages are available; neither is an artifact digest or proof certificate. |
| VerificationIssue | Stage, severity, code and message are available; code is the machine interface. |
| VerificationStatus | Error takes precedence over deferred; absence of either returns Valid. |
| DistanceStatus | Exact, bounds, unverified, resource limited and cancelled remain distinct. |
| CodeDistance | Distance, witness, status, operations and searched-through weight are exposed. |

A default FullVerificationReport has empty issues and stages and can return Valid. Consumers MUST independently establish required stage coverage. A report does not establish complete SSA legality, arbitrary extension correctness or physical feasibility. The public CodeDistance::new constructor checks nonzero distance, nonidentity witness and matching weight, then sets VerifiedExact with zero operations. It receives no stabilizer group and performs no exclusion of smaller weights. Consequently its status alone cannot establish exact distance. Evidence admission MUST require the actual membership and minimality derivation for the relevant code. This is a static review finding, not a reproduced runtime defect. Remediation belongs to the owning component and requires separate authorization; this document does not change either API.

## 3. Evidence taxonomy and strength

| Kind | Establishes | Does not establish |
|---|---|---|
| Structural report | Implemented checks on a specified snapshot | Arbitrary semantic correctness |
| Formal derivation | A specified theorem under explicit assumptions | Validity of unstated assumptions |
| Checked certificate | Acceptance by the identified checker and calculus | Soundness of an unreviewed checker |
| Counterexample | Violation in a validated model and scope | Failure in unrelated models |
| Exhaustive enumeration | Coverage of a justified finite domain | Unbounded correctness |
| Bound witness | A justified upper or lower bound | Exact optimum without matching proof |
| Test execution | Observed outcomes for executed cases | Universal correctness |
| Statistical result | Inference under declared sampling assumptions | Deterministic equivalence |
| Attestation | Identified issuer asserts a statement | Truth solely from signature validity |
| Review decision | Authorized acceptance of stated evidence | Additional mathematical facts |

Evidence kind, claim strength, execution completion and admission decision MUST be independent fields or equivalent independently recoverable facts. An adapter MUST NOT collapse them into a boolean. Unknown mandatory evidence kinds fail admission; optional unknown extensions may be retained without interpretation.

## 4. Subject and obligation binding

Each evidence record MUST bind the canonical subject identity, revision or content digest, representation schema, property identity and version, quantification, applicability scope, semantic model, observation boundary, assumptions and required strength. A path, display name, timestamp, provider job identifier or compiler version alone is insufficient. Multi-artifact claims MUST identify every input and output and their roles. The canonical encoding used to derive digests MUST be identified; equality of digests is interpreted under the approved digest algorithm and trust policy. Source identity and binary identity are distinct. A proof over source does not automatically transfer to an executable; the transformation chain must establish the required relation. Mutable snapshots MUST be captured consistently or rejected. A successful report about a previous revision MUST NOT be attached to a changed artifact without a justified transfer proof.

## 5. Logical evidence envelope

The following is a logical field contract, not an approved wire format or new Rust type. Existing canonical identifiers and serialization authorities MUST be reused. Fields may be represented by references to immutable records if those records remain resolvable and verifiable.

| Field group | Required content and validation |
|---|---|
| Identity | Schema identity/version, evidence identity, canonical encoding and digest algorithm; reject ambiguous encodings. |
| Subject | Canonical IDs, artifact digests, representation versions, dependency closure; resolve every mandatory reference. |
| Obligation | Requirement origin, property, quantification, scope, applicability, required strength; compare with current policy. |
| Model | Semantics version, theory, abstraction direction, environment and assumptions; identify unresolved assumptions. |
| Method | Verifier/checker identity and version, implementation digest, configuration, trusted base and capabilities. |
| Coverage | Required, invoked, completed, skipped and unsupported checks; justify nonapplicability. |
| Outcome | Claim disposition, bounds or witness, execution termination reason, diagnostic codes and limitations. |
| Materials | Certificate, trace, counterexample, test data or immutable references with integrity metadata. |
| Resources | Effective budgets, measured usage where available, accounting scope, cancellation and truncation. |
| Provenance | Producer, input lineage, toolchain, target snapshot and relevant environment; distinguish asserted from verified facts. |
| Review | Applicable acceptance policy, reviewer authority, decision, scope, conditions and supersession links. |
| Lifecycle | Retention classification, access policy, freshness constraints and invalidation dependencies. |

A producer MUST NOT fill unknown fields with zero, empty strings, synthetic hashes or invented measurements. Distinguish absent, unknown, unsupported and not applicable. Mandatory unknown values prevent the corresponding acceptance decision. Sensitive payloads MAY be separately encrypted and referenced; redaction MUST NOT be represented as complete independently checkable evidence when it removes necessary material.

## 6. Generation and collection

Before execution, resolve the obligation set, capture the subject snapshot, select a method satisfying required strength, validate configuration and reserve authorized resources. Record the effective configuration, not merely requested settings. During execution collect stage completion, coverage and termination facts from the owning verifier. Capture actual tool versions and relevant input digests; do not infer them from a manifest alone. After execution finalize material digests, validate completeness and publish only the disposition supported by the evidence. An interrupted producer MAY retain partial evidence, but MUST mark the interruption and covered subset. If collection fails after verification succeeds, the mathematical result and evidence availability remain distinct; a gate requiring durable evidence stays blocked. Diagnostic truncation MUST be observable. No global mutable collector or mandatory remote service is introduced by this specification.

## 7. Validation and admission procedure

Admission MUST perform the following ordered checks, with independent checks parallelized only when their dependencies are satisfied:

1. Decode inert data using bounded, checked operations; reject malformed or ambiguous records.
2. Resolve schema, algorithm and mandatory extension support.
3. Verify integrity and, where required, authenticity against the applicable trust policy.
4. Match subject, obligation, model, assumptions, configuration and dependency closure to the intended use.
5. Validate material references and independently check certificates or witnesses when required.
6. Compare required coverage against actual completed coverage; do not infer completion from absence of errors.
7. Evaluate proof strength, unresolved assumptions, freshness and applicable acceptance rules.
8. Record a scoped decision and its rationale without mutating original evidence.

A signature does not establish mathematical validity. A digest does not establish issuer authorization. A certificate checker success does not authorize execution. Failure at one layer MUST NOT be hidden by success at another. Contradictory valid-looking evidence requires investigation and a blocked decision for the affected claim, not selection of the favorable record.

## 8. Coverage and disposition

The required obligation set MUST be derived independently of the producer report. Completed checks MUST be matched by identity and version, not just count. Duplicate entries do not increase coverage. An empty set is acceptable only when the authority explicitly establishes that no obligations apply; this is nonapplicability, not proof of all properties. For the existing ZUIR full verifier, stage coverage must account for Structural, ControlFlow, Dominance, Types, Effects, Ownership, Resources and Dialects where the integrated contract requires them. Additional requirements such as SSA legality need separate evidence until integrated. Invalid and incomplete conditions may coexist; the known violation remains visible even when other checks were deferred. A known counterexample cannot be erased by a later timeout. A completed run can yield an unknown result. A cancelled run can retain independently validated subclaims without becoming a successful run.

## 9. Certificate, witness and counterexample materials

Certificates MUST identify the calculus, theorem, axioms, checker and encoding. A checker MUST verify the actual certificate rather than trust a producer flag. For finite enumeration, evidence MUST establish the domain, enumeration completeness, duplicate handling and exclusion predicate; a candidate count alone is insufficient. For minimum-distance evidence, validate the Pauli witness against the exact stabilizer group and establish exclusion of every smaller admissible weight or an equivalent sound minimality proof. A witness without minimality supports at most an upper bound if membership is established. For counterexamples, validate initial conditions, transitions and violation against the original model; a spurious abstract trace is not a concrete counterexample. Proof dependencies MUST be resolved without circular self-justification. The trusted base and any unverified translation steps MUST be disclosed. A certificate that cannot be checked under available resources remains unaccepted, not necessarily false.

## 10. Provenance and reproducibility

Record source and artifact digests, toolchain identity, dependency versions and digests, semantic and schema versions, configuration, target capability/calibration snapshots when relevant, random algorithm and seed where permitted, and execution environment factors affecting the claim. Reproduction instructions MUST identify the actual invocation and input closure without embedding credentials. Distinguish byte-identical reproduction, equivalent proof conclusions, and statistical replication. Wall-clock timestamps and execution IDs may vary without changing mathematical conclusions; canonical claim identity MUST NOT depend on incidental timing. A reproducibility claim MUST state which fields may differ and why. Replaying a report is not rerunning a verifier. An independently rerun verifier is not necessarily independent in its assumptions or implementation. Evidence MUST disclose shared dependencies and common-mode risks.

## 11. Storage, publication and retrieval

Use existing artifact and storage authorities through explicit interfaces. Store immutable evidence and separate append-only decision or supersession records where the approved storage policy supports them. Publication MUST ensure that a committed manifest cannot reference missing or unverified mandatory material. Stage materials, verify digests, then commit the manifest using the storage provider's actual atomicity or transaction contract. If atomic publication is unavailable, expose incomplete state and reconcile before admission. Concurrent writers MUST NOT silently replace different content under the same identity. Retrieval MUST revalidate integrity and authorization at the use boundary. A cache hit is not an acceptance decision. Local deletion or successful upload acknowledgement is not proof of remote deletion or durable storage. Retention, backup, export and deletion MUST follow the applicable policy and disclose unresolved provider outcomes. No fixed universal retention duration or mandatory central registry is imposed.

## 12. Invalidation and reuse

Evidence remains historical even when no longer admissible. Invalidate admission when subject bytes, semantic meaning, obligation version, relevant dependencies, checker trust, assumptions, target snapshot or policy changes in a way affecting the claim. Maintain dependency edges and propagate invalidation transitively; missing dependency information requires conservative re-verification. Reuse across revisions requires an explicit preservation argument identifying unaffected properties and dependencies. Reuse across targets requires the target-independent claim to remain valid and target-specific obligations to be discharged separately. A revoked signing key or unsound checker requires review of affected evidence; do not erase the historical record or automatically declare every mathematical theorem false. Time-based freshness applies only where justified by mutable facts or policy. An immutable theorem does not expire merely because a clock advances. An expired calibration cannot establish current device capability. Cache keys MUST include all claim-affecting inputs and checker/policy versions, with no secrets embedded in keys.

## 13. Resource management and cancellation

All evidence decoding, hashing, indexing, checking, storage and retrieval MUST be accounted under existing resource authorities. Enforce checked arithmetic before allocations and conversions; account for decompressed bytes, nested references, graph traversal, certificate steps, concurrent work and temporary storage. Avoid dense representations when sparse or streaming approaches suffice. Do not introduce arbitrary maximum proof length, artifact count, qubit count or domain count. Explicit invocation budgets, representational bounds and actual capacity remain valid constraints. Missing optional budgets do not grant infinite resources or override higher-level policy. Cancellation MUST propagate to cooperative workers; remote cancellation uncertainty remains explicit. Partial materials must not be promoted to complete records. Cleanup MUST preserve the primary failure and report material cleanup failures separately. Parallel verification MUST produce deterministic canonical ordering for equivalent inputs, without claiming identical resource usage or timing.

## 14. Security, privacy and sovereignty

Treat evidence, certificates, traces and external checker output as untrusted input. Decode without executing embedded commands. Verify archive containment, reject ambiguous paths and prevent resource amplification. External tools require explicit capability and authorization; no automatic network fetch, shell execution or credential access from evidence contents. Use Safe Rust and existing isolation boundaries. Apply least privilege to generation, review, publication and retrieval. Evidence may contain proprietary source, secret-dependent traces, personal data, model weights or device metadata. Minimize collection, classify materials, redact diagnostics and enforce approved access and locality policy. A hash of low-entropy sensitive data may disclose information; do not assume hashing anonymizes it. Offline verification MUST be supported where the method and available materials permit; missing offline trust information is an explicit limitation, not authorization to contact a remote service. No telemetry or cloud dependency is introduced by this document.

## 15. Domain and POCO-REAF integration

| Boundary | Required evidence |
|---|---|
| Frontend | Source revision, grammar/semantic version, diagnostic completeness and accepted semantic model. |
| ZUIR | Consistent snapshot, required stage coverage, dialect schemas, explicit deferred obligations. |
| Classical | Numeric representation, rounding/overflow policy, input domain and justified error bounds. |
| Quantum | Canonical circuit or channel, qubit mapping, measurement semantics, model assumptions and appropriate equivalence relation. |
| QEC/ZQN | Code/noise model identity, witness/bound strength, calibration or model assumptions and search coverage. |
| Routing/scheduling | Canonical input, routed mapping, target snapshot, dependency/resource/timing and semantic checks. |
| HDL | Clock/reset assumptions, temporal properties, elaboration and synthesis relation, bounded versus unbounded scope. |
| AI/tensor | Model/data identity, shape and precision contracts, evaluation protocol, uncertainty and distribution assumptions. |
| Distributed/hybrid | Membership epoch, fault and consistency model, communication assumptions, cross-domain relation and partial outcomes. |
| Backend/runtime | Artifact digest, ABI and target requirements, transformation chain, admission and observed execution facts. |
| Danga | Build input closure, toolchain and target identities, artifact integrity, provenance and release gate decisions. |

These are extensible categories, not a closed domain enum. Portable semantic artifacts MUST carry or reference sufficient evidence for their declared guarantees; target-specific evidence may be generated at admission. Runtime-free AOT MUST NOT acquire a mandatory runtime dependency solely for evidence checking. POCO-REAF does not guarantee every target can satisfy every obligation. Unsupported targets must be rejected or handled through an explicitly approved semantic alternative.

## 16. Integration contracts and independent implementation order

The following are responsibility contracts, not new source paths or frozen Rust signatures. Inspect actual module trees and nested AGENTS before implementing. Reuse canonical types and errors; introduce no competing identity, serialization, authorization or resource manager.

| Unit | Inputs | Outputs and failure contract |
|---|---|---|
| Obligation resolver | Approved requirements, subject, policy | Required obligation set; unresolved applicability blocks admission. |
| Evidence identity adapter | Canonical subject and encoding | Verified binding; unsupported digest or schema is explicit. |
| Producer adapter | Actual verifier report and execution context | Scoped evidence; missing coverage remains incomplete. |
| Material checker | Certificate/witness and model | Checked claim or typed rejection/inconclusive result. |
| Admission evaluator | Required obligations and validated records | Scoped decision; no authorization side effect. |
| Persistence adapter | Validated envelope and materials | Durable receipt or explicit uncertain/incomplete outcome. |
| Invalidation adapter | Dependency changes and policy revisions | Affected admission records; conservative fallback on missing edges. |
| Reporting adapter | Evidence and decisions | Stable codes, deterministic ordering and redacted presentation. |

Implement independent field validation and identity adapters first, then producer/material adapters, admission evaluation, persistence and invalidation integration, and finally orchestration and reporting. Every file requires its own ownership, dependency direction, public contract, error semantics, resource behavior, tests and integration details before registration. Do not add nonexistent module declarations. Concrete interface names and storage schema require approval before implementation. Existing ZUIR and QEC APIs must be adapted without claiming their reports contain fields they do not expose.

## 17. Review, diagnostics and decision lifecycle

Use stable machine-readable categories and preserve underlying causes without leaking sensitive content. Distinguish malformed evidence, integrity failure, unsupported method, mismatched subject, missing coverage, unresolved assumption, invalid certificate, stale policy, resource exhaustion, cancellation and persistence uncertainty. Human-readable messages are not the programmatic interface. Reviewers MUST evaluate scope, strength, trust, coverage and current applicability. Review authority must be established through existing governance; a producer cannot grant itself approval by setting a field. Record accepted, rejected, incomplete or superseded decisions separately from mathematical outcomes. An exception may authorize a limited operational decision only where governance permits; it cannot change an unproven theorem into a proven one. Mandatory semantic requirements cannot be waived by ordinary optimization or release preference. Audit decisions must retain rationale and exact evidence references.

## 18. Mandatory acceptance scenarios

The following are required future tests or review scenarios, not executed results. Each fixture must identify the subject and policy, invoke the owning interface, assert the expected disposition and verify no unauthorized side effect.

| ID | Scenario | Expected result |
|---|---|---|
| VE-01 | Default empty ZUIR report with required stages | Admission incomplete. |
| VE-02 | All required stages completed with no findings | Accept only covered obligations. |
| VE-03 | Duplicate stage replaces missing stage | Coverage rejected. |
| VE-04 | Error and deferred finding coexist | Violation retained; incomplete coverage visible. |
| VE-05 | Dominance-only evidence offered as SSA proof | Rejected as insufficient. |
| VE-06 | Mixed snapshot revisions | Binding rejected. |
| VE-07 | Same filename, changed bytes | Old evidence not admitted. |
| VE-08 | Changed obligation version | Re-evaluate or invalidate. |
| VE-09 | CodeDistance::new result without group proof | Exactness not admitted. |
| VE-10 | Valid logical witness without minimality | Upper bound only. |
| VE-11 | Exhaustive smaller-weight exclusion and valid witness | Exact claim eligible for acceptance. |
| VE-12 | Search interrupted before required coverage | Partial or resource-limited disposition. |
| VE-13 | Invalid certificate with valid signature | Mathematical admission rejected. |
| VE-14 | Valid certificate with untrusted issuer where issuer trust required | Trust gate blocked. |
| VE-15 | Unsupported mandatory schema extension | Admission blocked. |
| VE-16 | Unknown optional extension | Preserve without interpreting. |
| VE-17 | Duplicate canonical fields | Decode rejected. |
| VE-18 | Corrupted material digest | Integrity failure. |
| VE-19 | Missing referenced material | Incomplete evidence. |
| VE-20 | Abstract counterexample not concretizable | No concrete refutation claim. |
| VE-21 | Circular proof dependencies | Reject unjustified cycle. |
| VE-22 | Undischarged environment assumption | Conditional claim only. |
| VE-23 | Statistical agreement offered as exact equivalence | Strength mismatch. |
| VE-24 | Changed calibration snapshot | Target admission re-evaluated. |
| VE-25 | Unchanged theorem and incidental timestamp change | No automatic mathematical invalidation. |
| VE-26 | Checker trust revoked | Affected admissions reviewed and blocked as required. |
| VE-27 | Missing dependency closure | Conservative re-verification. |
| VE-28 | Cancelled run with checked subclaim | Subclaim retained; run not successful. |
| VE-29 | Diagnostic truncation | Explicit truncation; no inferred completeness. |
| VE-30 | Publication interrupted before manifest commit | No complete record exposed. |
| VE-31 | Concurrent conflicting writes | Conflict reported; no silent replacement. |
| VE-32 | Decompression exceeds budget | Explicit resource failure. |
| VE-33 | Evidence embeds executable command | Inert handling; no execution. |
| VE-34 | Offline checker lacks trust material | Explicit limitation; no automatic network access. |
| VE-35 | Unauthorized evidence retrieval | Denied without disclosure. |
| VE-36 | Redaction removes necessary witness | Independent check marked unavailable. |
| VE-37 | Parallel producer completion order differs | Canonical report ordering stable. |
| VE-38 | Target lacks mandatory capability | Admission rejected despite portable proof. |
| VE-39 | Remote cancellation outcome unknown | Uncertainty retained. |
| VE-40 | Review approval attached to different artifact | Decision binding rejected. |

## 19. Completion and maintenance gates

Before a component claims evidence readiness, its owner MUST enumerate mandatory obligations and approved evidence strength; document actual producer and checker interfaces; establish snapshot binding and complete coverage; test malformed, partial, cancelled, stale and adversarial cases; demonstrate deterministic reporting; verify resource accounting and privacy controls; document storage durability and invalidation; and provide actual build, lint and test evidence under repository policy. A documentation-only contribution does not satisfy executable gates. Any change to evidence schema or interpretation requires compatibility review, migration and preservation of historical meaning. Unknown old fields must not be silently reinterpreted. Review the two static findings in section 2 through authorized component work. Evidence acceptance and component production readiness remain separate decisions.

## 20. Outstanding decisions and final declaration

The concrete persistent schema, canonical evidence identity, digest and signature policy, proof checker trust roots, retention classes, storage transaction guarantees and approval roles require architectural acceptance. This document deliberately does not select a mandatory solver, cloud service, database or fixed resource ceiling. The proposed logical envelope is not a claim that corresponding Rust interfaces exist. Repository excerpts rather than the entire repository were inspected; nested instruction discovery and full implementation review remain necessary before source changes. No executable tests or proofs were performed in preparing this specification.

Zamani MUST preserve the distinction between evidence and assertion, between mathematical validity and operational authorization, and between historical verification and current admissibility. No artifact may be declared verified beyond the exact property, subject, assumptions and coverage established by its evidence.

End of `CONTRIBUTION/verification/verification_evidence.md`.
