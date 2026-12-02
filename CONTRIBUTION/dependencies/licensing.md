# Zamani Dependency Licensing

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/dependencies/licensing.md |
| Authority | Root AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Repository baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | Dependency acquisition, use, modification and distribution across all components |

## 2. Purpose and boundaries

Every dependency MUST have evidenced permission for its intended use and distribution. License compatibility is a relationship between actual terms, usage, integration and distribution, not a property inferred from a package name or a permissive-license label. Normative terms inherit AGENTS.md. This procedure does not grant rights, relicense code, establish a universal license allowlist, or replace qualified legal review. Component owners identify use; dependency selection compares alternatives; dependency review assesses continuing eligibility; manifest and lockfile procedures establish configuration and identity; release owners verify shipped materials; governance authorizes changes. Safe Rust, POCO-REAF and security obligations remain independent gates.

## 3. Repository reconciliation

AGENTS.md section 59 requires license compatibility assessment before adding or upgrading dependencies. Root Cargo.toml declares `Apache-2.0 OR MIT`; the retrieved root LICENSE contains MIT terms and a 2026 copyright notice. Attempts to retrieve LICENSE-MIT and LICENSE-APACHE returned file_missing at the recorded revision. This establishes a discrepancy between inspected materials and manifest metadata, not proof that Apache licensing rights are absent throughout the repository. Other paths, history, grants and contributor agreements were not exhaustively inspected. The responsible owner MUST reconcile actual grants, license texts, contribution rights and package contents before relying on the disputed declaration for distribution. Do not silently change either declaration or invent an Apache grant. Record the discrepancy as an unresolved release-review item for affected artifacts. CONTRIBUTION/ARCHITECTURE.md establishes the document placement; the actual CONTRIBUTION path is retained. Existing dependency names and version constraints do not establish their licenses.

## 4. Inventory and scope

Inventory direct and transitive dependencies, optional features, host build tools, procedural macros, development dependencies, native libraries, dynamically loaded components, generated code, vendored sources, firmware, datasets, models, documentation, fonts, assets and external services where applicable. Categories are extensible. Identify ecosystem, package name, exact resolved version, source, revision or digest, consuming owner, feature and target conditions, modifications, execution stage and distribution relationship. Distinguish source acquisition, internal execution, hosted service, binary distribution, source distribution and redistribution of generated outputs. A development-only dependency may impose obligations if its code or assets are redistributed; a lockfile entry alone does not establish inclusion. Record unknown relationships explicitly. Trace artifact contents back to their actual sources, including bundled or copied material absent from manifests.

## 5. Evidence and expression interpretation

Collect license texts, copyright notices, NOTICE files, exceptions, source headers, upstream grants and package metadata for the exact acquired revision. Prefer authoritative grants and actual shipped contents over registry summaries or scanner guesses. Record source location, digest where available, date, scope and conflicts. Interpret SPDX expressions according to their operators: OR permits an available alternative, AND requires satisfaction of all applicable terms, WITH identifies an exception attached to a license. Preserve parentheses and custom references; resolve custom terms against their actual text. Do not treat missing metadata, an unknown identifier, a public repository or a zero-price download as permission. Record chosen alternatives and evidence that they cover the actual material. Mixed-license packages require file or component mapping when terms differ. Scanner results are leads, not legal conclusions. No fixed list of identifiers may prevent representation of future licenses.

## 6. Compatibility assessment

For each intended use, determine whether rights cover copying, modification, linking, execution, redistribution, sublicensing and any relevant hosted use. Assess attribution, notices, license-text inclusion, source provision, corresponding-source requirements, modification notices, patent terms, trademark restrictions, network-use provisions, field-of-use restrictions and contractual obligations as applicable. Evaluate actual integration and distribution architecture; neither static nor dynamic linking alone settles every legal question. Distinguish open-source licensing from commercial terms, data rights and service terms. Consider jurisdiction and deployment constraints with qualified review when needed. Do not assume all permissive licenses are interchangeable or all copyleft licenses prohibited. Document incompatible obligations and alternatives; do not evade obligations by changing labels or packaging. A license approval cannot override security or architectural requirements.

## 7. Admission and change workflow

1. Pin repository revision, applicable instructions, consuming component and authorized task scope.
2. Obtain exact candidate and baseline identities using selection, manifest and lockfile procedures.
3. Collect evidence for candidate and affected transitive material, including changed feature and target paths.
4. Determine intended use and distribution, applicable terms and feasible alternatives.
5. Record obligations, fulfillment owners, unresolved questions and compatibility impact.
6. Obtain applicable governance approval and qualified legal review where interpretation or rights remain uncertain.
7. Apply only authorized dependency changes; reconcile actual resolved identities and artifact contents with the approved assessment.
8. Verify required notices, source materials and distribution conditions before affected release; retain evidence and review outcomes.

Changes in source, version, terms, feature activation, packaging, linkage, distribution channel or intended use trigger reassessment. A prior approval does not transfer automatically to a fork or new release. Documentation-only work MUST NOT mutate licenses, manifests or lockfiles.

## 8. Obligations and release integration

Maintain an obligation record per applicable material and distribution profile. Include selected license alternative, required notices, copyright attribution, license text, modification disclosure, source delivery or offer where applicable, recipient rights, delivery location, responsible owner and verification evidence. Preserve original notices where required; do not replace them with Zamani copyright. Generate third-party notices from verified inventory and reconcile them with actual artifacts. Inspect source archives, binaries, installers, containers, offline bundles, documentation and generated outputs separately as applicable. A bill of materials supports traceability but does not by itself fulfill obligations. Release gates MUST block affected distributions when required rights or fulfillment are unresolved. Unaffected distributions require independently evidenced scope; do not declare blanket clearance. Retain evidence with the release identity under approved retention policy.

## 9. Offline, portability and long-term maintenance

Retain legally permitted copies of required license texts, notices, source materials and provenance with offline acquisition or release bundles. If redistribution of dependency sources is restricted, document authorized acquisition and offline limitations; do not vendor without permission. Distinguish license-imposed restrictions from hardware capabilities and runtime resource budgets. No fixed package count, license count, platform count or artifact size may become an architectural limit. Review work budgets must be configurable and exhaustion must yield an explicit incomplete result. Preserve historical evidence for supported releases and migration paths. Future targets and package ecosystems must be assessed using their actual terms rather than forced into Cargo-specific assumptions. Danga owns its approved package interfaces; this document does not define its resolver or license metadata schema.

## 10. Review outcomes and remediation

Use procedural outcomes eligible, conditional, unresolved or incompatible, subject to approval; these are not runtime enums. Eligible requires evidence and fulfilled applicable gates. Conditional requires explicit conditions, owners and verification before affected use or distribution. Unresolved means evidence or interpretation is insufficient; incompatible means known obligations cannot be satisfied under the proposed use. Neither permits affected release. Escalate disputed grants, missing texts, conflicting terms and suspected unauthorized material to responsible governance and legal reviewers. Remediation may include obtaining permission, satisfying obligations, selecting an alternative, isolating a genuinely unaffected distribution, or authorized removal and migration. Preserve evidence and avoid destructive cleanup before review. Previously released artifacts require separate assessment and appropriate remediation; a new release does not erase prior obligations. No automated scan may authorize relicensing or acceptance of legal risk.

## 11. Evidence record and integration contract

Each review MUST record baseline, owner, exact identity, dependency role, affected graph paths, target and feature conditions, artifact identity, intended use, evidence references, license expression and selected alternatives, conflicts, obligations, fulfillment evidence, review date, reviewer, authorization reference, disposition and outstanding actions. Distinguish observed facts, legal interpretation and unverified assertions. Record tool versions and commands where used. Protect confidential agreements and credentials; expose only authorized references in public records. This is a procedural evidence contract, not a new registry, mandatory serialization format or global license type. CI/CD consumes approved release gates; compatibility procedures own migration; governance owns exceptions and amendments. No exception can create rights that the project does not possess.

## 12. Verification procedure

Inspect actual manifests and resolved graphs for relevant configurations. Where authorized, use `cargo metadata --locked --format-version 1` and `cargo tree --locked` with applicable manifest, target and feature arguments. Use verified local sources for offline inspection; do not silently fetch or execute untrusted build scripts. Compare package metadata with actual license files and source headers. Review scanner findings manually where evidence conflicts. Compare the resulting inventory with packaged contents, including non-Cargo materials. Verify notices and required source delivery against each distribution profile. Record commands, versions, scope, results and failures. Do not regenerate lockfiles to make a review pass. Missing tooling, evidence or legal interpretation remains an outstanding verification item, not a successful result.

## 13. Acceptance criteria

- LIC-01: Applicable AGENTS and baseline revision recorded.
- LIC-02: Exact dependency identity established.
- LIC-03: Direct and transitive scope documented.
- LIC-04: Build, development and generated material assessed where applicable.
- LIC-05: Non-Cargo materials included where applicable.
- LIC-06: Feature and target conditions recorded.
- LIC-07: Intended use and distribution distinguished.
- LIC-08: Actual license evidence retained or explicitly missing.
- LIC-09: Copyright and notice evidence preserved.
- LIC-10: OR alternatives explicitly selected where applicable.
- LIC-11: AND obligations evaluated together.
- LIC-12: Exceptions and custom terms resolved or escalated.
- LIC-13: Conflicting metadata investigated.
- LIC-14: Missing rights block affected release.
- LIC-15: Integration-specific obligations assessed.
- LIC-16: Patent, source and hosted-use terms considered where applicable.
- LIC-17: Obligations assigned to accountable owners.
- LIC-18: Actual artifact inventory reconciled.
- LIC-19: Required notices verified in delivered materials.
- LIC-20: Required source delivery verified where applicable.
- LIC-21: Offline redistribution rights and limitations recorded.
- LIC-22: Changed dependencies and distribution conditions reassessed.
- LIC-23: Qualified review obtained for unresolved interpretation before affected use or release.
- LIC-24: Authorization recorded without treating it as a grant of rights.
- LIC-25: Historical evidence retained under approved policy.
- LIC-26: No arbitrary architectural capacity limits introduced.
- LIC-27: Safe Rust and security gates remain independent.
- LIC-28: Unperformed checks and root licensing discrepancy explicitly reported.

## 14. Verification scenarios

| ID | Scenario | Expected result |
|---|---|---|
| L01 | Exact revision with verified MIT terms | Assess and verify required notice for intended distribution |
| L02 | Valid OR expression | Record supported chosen alternative |
| L03 | AND expression | Evaluate all applicable obligations |
| L04 | WITH exception | Apply actual exception scope |
| L05 | Unknown custom license | Escalate until actual terms established |
| L06 | Missing license metadata | Do not infer permission |
| L07 | Manifest conflicts with license file | Record discrepancy and block affected reliance pending resolution |
| L08 | Mixed-license source tree | Map relevant files and terms |
| L09 | Same name from different source | Assess distinct identity |
| L10 | New transitive dependency | Review actual terms and reachability |
| L11 | Optional feature adds native library | Reassess affected target and distribution |
| L12 | Build tool not shipped | Assess use and generated output separately |
| L13 | Generated output embeds third-party code | Assess embedded material and obligations |
| L14 | Modified dependency | Verify applicable modification notices |
| L15 | Source provision required | Verify actual delivery mechanism before release |
| L16 | Offline bundle lacks required notice | Reject affected bundle |
| L17 | Vendor redistribution restricted | Require authorized acquisition or alternative |
| L18 | Hosted-use terms apply | Assess service deployment obligations |
| L19 | Scanner reports conflicting license | Inspect authoritative evidence; no automatic clearance |
| L20 | Review budget exhausted | Report incomplete review, no affected release clearance |
| L21 | Upgrade changes terms | Reassess and obtain authorization |
| L22 | Documentation-only assignment | No license, manifest or lockfile mutation |

## 15. Readiness and outstanding verification

This is a proposed normative contribution procedure, not a legal opinion or a completed license audit. Repository inspection retrieved AGENTS.md, Cargo.toml, LICENSE and CONTRIBUTION/ARCHITECTURE.md and attempted the two named alternative license paths. The cumulative dependency README and review specification were inspected for ownership consistency. Exhaustive repository license discovery, history and contributor-rights review, resolved dependency licensing, package-content inspection, scanner execution, legal review, compilation and distribution verification were not performed. The root manifest/license discrepancy remains unresolved and requires authorized investigation. Proposed outcome labels, evidence fields and release procedures require approval; they introduce no runtime implementation. No existing licensing terms, source files, manifests or lockfiles are changed by this document. Acceptance criteria and scenarios define future verification, not executed test results.
