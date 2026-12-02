# Zamani Contribution Standard — Fuzz Testing

Path: `CONTRIBUTION/testing/fuzz_testing.md`

Status: Proposed normative contribution standard; subject to repository approval.

## 1. Purpose and jurisdiction

Fuzz testing systematically explores input and execution spaces through generated or mutated cases. Its purpose is to expose violations of documented contracts, including malformed-input handling, semantic corruption, unexpected panics, nontermination, resource-accounting errors and unauthorized effects. It complements unit, integration, property-based, security and regression testing; it does not replace them or constitute a proof of absence of defects.

MUST, MUST NOT and SHOULD express requirements within this proposed standard, subordinate to approved repository authority. POCO-REAF requires preserving portable semantics rather than assuming that all targets implement identical physical operations. Fuzz targets MUST identify the exact supported domain and boundary they exercise.

## 2. Repository baseline and authority

Inspected commit: `86953f4af2459c3a3ebc598397e77fa47938c9af`. Root `AGENTS.md` sections 60–61 require meaningful verification and inspection of existing test organization. Sections 8–9, 19–21, 48–49, 54, 59 and 64 remain relevant safety, resource, security, determinism, dependency and CI authorities. Apply approved nested instructions before implementing any target.

`src/frontend/parser/api.rs` defines `ParserService`, canonical lexer tokens, explicit `ParserConfig`, `ParseResult`, complete consumption and structured budget failure. Its inline test module contains mock declarations and deferred comments, not executable tests. This observation is limited to that module; other test locations were not exhaustively inspected. A facade-only mock cannot demonstrate production parser resilience. The root `Cargo.toml` declares `rand` and development dependency `pretty_assertions`, but no dedicated fuzzing framework. No framework, dependency, CI change or new crate is authorized by this document.

Read `testing/README.md`, `unit_testing.md`, `integration_testing.md`, `regression_testing.md`, `property_based_testing.md`, and the approved security and verification standards together. Resolve conflicts through governance rather than silently modifying requirements.

## 3. Ownership and placement

The component owning an input contract owns its fuzz target's semantic oracle. A harness owns campaign coordination, not production validation, parser rules, resource allocation or execution policy. A cross-component harness consumes canonical public interfaces. Keep test-only dependencies outside production interfaces. Test-only code remains subject to Safe Rust; any instrumentation or dependency involving unsafe code requires applicable review, not a blanket exemption.

Inspect existing crate and test layouts before selecting a location. A possible layout is component tests for deterministic replay, a separately approved harness location for campaigns, and a controlled corpus store. These are logical roles, not instructions to create directories. Do not create a second parser, IR, identifier system, policy engine or allocator to make fuzzing convenient.

## 4. Target contract

Every target MUST have a stable identity and revision, owner, exact entry point, input encoding, preconditions, mutation model, permitted effects, oracle, supported feature and target combinations, resource policy, replay procedure and evidence disposition. Identify whether input is raw bytes, valid UTF-8, canonical tokens, structured objects, operation sequences or environment events. Record how malformed representations can reach the real boundary without violating Rust's type invariants. Do not manufacture invalid Rust references or use unsafe constructors to bypass safe APIs.

Specify the expected rejection classes and whether partial output is allowed. A rejection is a passing case only when its class and postconditions satisfy the contract. A panic is not a substitute for a typed error on hostile input. A successful result must satisfy the oracle, not merely be nonempty. A target that never reaches its intended boundary MUST be reported as ineffective, even if every invocation exits normally.

## 5. Independent implementation sequence

1. Inspect authority, canonical types, actual entry points and existing tests.
2. Define the target contract and independently justified oracle before campaign implementation.
3. Implement independent input decoding and fixture validation using approved types; verify their own error paths.
4. Implement deterministic single-case replay against the real entry point.
5. Verify positive, negative and budget-limited seed cases; demonstrate oracle sensitivity using a controlled known violation.
6. Integrate mutation, scheduling and corpus services through approved interfaces.
7. Run authorized campaigns, classify outcomes and preserve actionable evidence.
8. Convert confirmed defects into deterministic regression tests, then review coverage and remaining uncertainty.

Do not require unfinished downstream components to implement foundational targets. If an entry point is not implemented, mark the target blocked rather than replacing it with a successful dummy.

## 6. Input models and mutation

Raw-byte mutation exercises decoding, framing and validation. Structure-aware mutation explores valid and nearly valid syntax or graph shapes. Stateful mutation explores operation ordering, cancellation, retry, recovery and lifecycle transitions. Each model MUST identify the actual boundary reached. Preserve distinct campaigns for valid, invalid and mixed cases; excessive rejection at a generator gate can hide the implementation under test.

For UTF-8 APIs, test invalid encoding at the byte-to-text boundary and valid text at the text API. Do not use lossy decoding unless it is the documented contract. For canonical token APIs, preserve token ownership and source spans; test missing or duplicate EOF and trailing tokens through representable safe inputs. For graphs, vary connectivity, references, cycles, duplicate identities, missing definitions and ordering; distinguish representable invalid graphs from states prevented by construction. Mutation dictionaries are versioned hints, not the language grammar authority. Unknown extensions remain open-world where the contract permits them.

## 7. Oracles and failure classification

Use independently derived invariants, reference implementations with justified independence, exact small-case enumeration, approved metamorphic relations and typed rejection contracts. Differential disagreement is a finding, not automatic proof that either implementation is wrong. Record model assumptions and comparison policy. Do not compare raw floating-point outputs with an arbitrary global epsilon or compare quantum samples as if they were deterministic amplitudes.

Classify crashes, unexpected panic, incorrect acceptance, incorrect rejection, semantic mismatch, unexpected effect, resource violation, timeout, nondeterministic mismatch and harness failure separately. A process exit alone cannot identify root cause. A timeout may be caused by infrastructure, legitimate expensive work or a defect; preserve measurements and reproduce under controlled policy. An expected typed resource rejection is not a crash. A cancelled or incomplete campaign is not a successful completed campaign. Unknown outcomes remain unknown.

## 8. Corpus lifecycle

Seed corpora MUST include minimal valid examples, known boundary cases, representative structures and sanitized historical regressions. Record origin, license, classification, format revision, target compatibility and digest. Never import customer data, credentials or private source without explicit authorization. Treat corpus files as inert untrusted inputs, not scripts or executable setup instructions.

Deduplicate by content identity and, where useful, observed behavior; retain distinct semantic failures even if coverage overlaps. Corpus minimization MUST preserve required regression cases and their failure predicates. Do not silently overwrite an original reproducer with a minimized one. Store lineage and verify integrity before replay. Quarantine sensitive security reproducers under approved access controls; public summaries must not disclose private data. Corpus size and retention are configurable operational policy, not language ceilings.

## 9. Deterministic replay and reduction

Record the original input bytes or an authorized immutable reference, target and oracle revisions, toolchain, dependency closure, feature flags, platform, effective configuration, random algorithm and seed, mutation lineage when needed, and relevant event schedule. A seed alone is insufficient when generator versions, thread scheduling or external state change. Replay the exact case independently of the campaign engine.

Reduce failing inputs by preserving the same failure predicate, not merely any panic. For structured inputs preserve required preconditions; for stateful traces preserve causal dependencies and effect identities. Record unsuccessful reduction and resource exhaustion. Keep original and minimized digests and distinguish reproducible, intermittent and unreproduced findings. Never claim a globally minimal counterexample without evidence of that property.

## 10. Resources, cancellation and isolation

Campaign policy MUST explicitly account for generated and decoded bytes, allocation, graph expansion, recursion or worklist size, execution operations, time, parallel workers, corpus storage and external effects as applicable. Use checked arithmetic and enforce budgets before expensive work or allocation where possible. Distinguish per-case, per-worker and aggregate campaign budgets; concurrency must not multiply an aggregate allowance silently. Test budgets are invocation constraints, not permanent maxima on qubits, nodes, tensors or language constructs.

Use a supervised isolated process when the target can abort, hang or exhaust process resources. The supervisor must distinguish its own timeout or termination from cooperative target cancellation. Capture partial evidence before cleanup when safe. Stop scheduling new work on cancellation; reconcile outstanding external effects and release owned resources. A killed local worker does not prove remote termination. Do not fuzz production services, shared hardware or real accounts without explicit authorization and an approved isolated environment.

## 11. Frontend and compiler obligations

Lexer targets exercise Unicode, token boundaries, malformed literals, comments, spans and configured limits. Parser targets exercise complete consumption, EOF conventions, recovery progress, source/token entry-point agreement under equivalent configuration, and typed exhaustion. A recovered parse is not a complete valid program. AST targets exercise canonical identity, source ranges, traversal termination and serialization. Semantic targets exercise scope, type, effect, ownership and capability constraints, including missing context and extension handling.

ZUIR targets exercise reference integrity, control flow, dominance, types, effects, ownership, resources and dialects using one immutable snapshot. A clean report without required stage coverage cannot authorize execution. Optimization targets compare approved observable semantics under stated preconditions, not just structural similarity. Backend targets validate artifact metadata, target identity, relocation and ABI contracts before execution. Invalid or unverified inputs must not reach protected effects merely because a harness requests them.

## 12. Computational domain obligations

| Domain | Target and oracle requirements |
|---|---|
| Classical | Arithmetic boundaries, overflow policy, indexing, shapes and memory ownership; compare exact or justified numerical references. |
| Quantum IR | Qubit references, gate parameters, measurement and control dependencies; distinguish structural validity from physical feasibility. |
| QEC | Stabilizer commutation, syndrome dimensions, logical witnesses and distance status; exact claims require independent minimality evidence. |
| Noise and simulation | Channel validity under stated representation, normalization, finite values and reproducible sampling; statistical claims require appropriate uncertainty. |
| Routing and scheduling | Mapping injectivity, topology direction, dependency and resource conflicts; do not conflate where with when. |
| HDL | Width and timing expressions, connectivity and elaboration; distinguish unsupported hardware from malformed semantics. |
| AI | Shape, dtype, model metadata, nonfinite values and resource limits; never execute untrusted model code during decoding. |
| Hybrid | Classical feedback, cross-domain ownership and synchronization; check observable ordering and failure propagation. |
| Distributed | Duplicate, delayed and reordered events, partitions, stale authority and idempotency; use controlled event schedules. |
| ZHAL/ZUR | Capability declarations, execution identities, lease and cancellation transitions; no fabricated provider success. |
| Danga/tooling | Manifest, dependency graph, archive, path and protocol framing; no implicit installation, publication or network access. |

Domain owners MUST specify concrete preconditions and comparison rules before a campaign is admitted. This table does not assert that all listed implementations exist.

## 13. Security, privacy and sovereignty

Default campaigns run locally with synthetic inputs and denied external effects. Use least privilege, isolated temporary storage and explicitly authorized network access only when the test requires it. Validate path containment at actual access, including symlink and archive traversal behavior. Disable ambient credential discovery in the harness. Never include secrets in command lines, crash reports, corpus metadata or logs. Redact before export; local observability is not consent to external telemetry.

Treat discovered vulnerabilities through approved private reporting. Do not publish exploit reproductions automatically or send them to external services. Preserve enough restricted evidence for authorized correction. A security policy denial must not trigger fallback to a less restrictive provider. Test authorization at the effect boundary and revalidate on retries as required by the owning contract.

## 14. Campaign execution and CI

Select an approved engine based on target compatibility, reproducibility, isolation, dependency security and resource accounting. A deterministic replay suite SHOULD run in the applicable ordinary test gate; longer campaigns MAY use separately authorized schedules. Record actual commands, exit status, selected targets, features, toolchain, platform and case counts. Distinguish attempted, admitted, rejected, executed and oracle-checked cases. Report skipped or unavailable targets explicitly.

Coverage-guided exploration may prioritize inputs but coverage is not correctness. Instrumentation may alter timing and memory behavior; identify instrumented versus ordinary builds and reproduce relevant findings in the appropriate environment. Do not weaken CI, suppress crashes, use unconditional success commands or silently tolerate mandatory failures. No specific framework or CI schedule is mandated here.

## 15. Evidence and disposition

A campaign record binds the source revision, target revision, oracle revision, input/corpus digests, configuration, environment, authorization scope, budgets, execution interval, counts, findings and termination reason. A finding record additionally binds the original and reduced case, observed and expected behavior, reproduction commands, classification, affected revisions and remediation status. These are logical fields, not a new serialization schema.

Use distinct dispositions for completed without observed violation, confirmed violation, incomplete, cancelled, resource limited, infrastructure failure, unsupported and not run. No observed violation is scoped to executed cases. A required target with zero oracle-checked cases cannot pass. A confirmed violation remains open until correction and regression evidence are accepted. Preserve evidence provenance and invalidate claims when relevant target, oracle or contract changes.

## 16. Integration contracts

| Boundary | Producer obligation | Consumer obligation |
|---|---|---|
| Target registry → harness | Versioned target and supported configuration | Reject unresolved targets; do not silently substitute |
| Corpus → decoder | Immutable bytes and classification | Validate digest, format and budget before use |
| Decoder → canonical API | Representable inputs and declared preconditions | Validate real boundary; preserve typed outcomes |
| API → oracle | Actual result and relevant observations | Independently evaluate required postconditions |
| Resource policy → supervisor | Explicit aggregate and case allowances | Enforce and record termination cause |
| Supervisor → evidence | Actual process and effect observations | Preserve uncertainty and distinguish harness failure |
| Finding → regression suite | Reproducer, predicate and provenance | Verify defect sensitivity and corrected behavior |
| Evidence → CI/review | Complete scoped record and dispositions | Reject missing mandatory evidence; never infer proof |

No interface in this table authorizes a duplicate production abstraction. Concrete types and storage formats require approval from existing owners.

## 17. Review and maintenance

Review target reachability, oracle independence, input distribution, corpus provenance, resource enforcement, cleanup, reproducibility and security classification. Demonstrate that a deliberately violated invariant is detected using an isolated controlled test; do not modify production code merely to simulate success. Review persistent high rejection rates and unexplored required input classes. Revalidate corpus compatibility when grammar, schema, ABI or policy changes. Retire a target only with documented replacement or approved scope change; retain historical evidence according to policy. Never remove a failing reproducer to obtain a green gate.

## 18. Mandatory acceptance scenarios

Each scenario is a required test design where applicable, not a claim of execution. The owner MUST bind it to concrete inputs, an entry point and an oracle before implementation.

| ID | Stimulus | Required observation |
|---|---|---|
| FZ-01 | Empty raw input | Documented empty-input result or typed rejection |
| FZ-02 | Invalid UTF-8 at byte boundary | No silent lossy conversion unless specified |
| FZ-03 | Valid Unicode boundary text | Correct source spans and no panic |
| FZ-04 | Truncated frame | Typed incomplete or invalid result |
| FZ-05 | Declared length exceeds actual bytes | Reject before out-of-bounds access |
| FZ-06 | Length arithmetic overflow | Checked failure before allocation |
| FZ-07 | Duplicate mandatory field | Documented rejection or canonical rule |
| FZ-08 | Unknown mandatory extension | Explicit unsupported result |
| FZ-09 | Missing EOF token | Contract-defined rejection |
| FZ-10 | Trailing non-EOF tokens | No complete parse claim |
| FZ-11 | Malformed syntax recovery | Progress or typed exhaustion |
| FZ-12 | Deep nested input | Configured budget enforced without uncontrolled stack growth |
| FZ-13 | Cyclic graph | Termination and contract-specific cycle handling |
| FZ-14 | Missing graph reference | Stable structured finding |
| FZ-15 | Mixed IR snapshots | No valid admission based on inconsistent context |
| FZ-16 | Empty verification report | Required coverage independently checked |
| FZ-17 | Invalid numeric domain | Documented typed outcome |
| FZ-18 | Nonfinite numeric value | Domain-specific handling, no arbitrary normalization |
| FZ-19 | Invalid tensor shape | Checked dimensions and allocation |
| FZ-20 | Invalid quantum reference | No physical dispatch |
| FZ-21 | Invalid logical witness | No exact QEC claim |
| FZ-22 | Conflicting schedule resources | No verified schedule acceptance |
| FZ-23 | Mismatched execution identity | Reject inconsistent observation |
| FZ-24 | Duplicate distributed event | Contract-defined idempotency or rejection |
| FZ-25 | Stale authorization | No protected effect |
| FZ-26 | Archive traversal input | No access outside authorized root |
| FZ-27 | Oversized decoded payload | Aggregate budget enforced |
| FZ-28 | Concurrent workers exhaust budget | No silent allowance multiplication |
| FZ-29 | Cancellation during mutation | Stop new work; report partial campaign |
| FZ-30 | Worker hangs | Supervisor records timeout and cleanup |
| FZ-31 | Harness crashes | Infrastructure failure distinguished from target defect |
| FZ-32 | Known controlled invariant violation | Oracle detects violation |
| FZ-33 | All generated inputs rejected before target | Ineffective campaign, not success |
| FZ-34 | Replay original case | Same predicate or explicit intermittent disposition |
| FZ-35 | Reduction changes failure class | Reject reduction as equivalent reproducer |
| FZ-36 | Corpus digest mismatch | Reject before execution |
| FZ-37 | Sensitive fixture | Quarantine; no unauthorized export |
| FZ-38 | Unsupported feature combination | Explicit unsupported or blocked status |
| FZ-39 | Confirmed defect corrected | Regression fails affected revision and passes corrected revision, or justified evidence limitation |
| FZ-40 | Required campaign skipped | No successful mandatory gate claim |

## 19. Completion gates

A target is ready only when its contract, safe entry point, independent oracle, seed validation, replay, resource controls, isolation and evidence handling are implemented and verified. A campaign is complete only when its declared scope and termination conditions are satisfied and findings are dispositioned; a clean campaign does not imply production readiness. A defect correction requires regression evidence and relevant integration verification. Report actual commands and results, not planned commands as executed tests. Missing mandatory evidence blocks the corresponding readiness claim.

## 20. Outstanding decisions and final declaration

Approval is required for framework selection, harness placement, corpus storage and retention, replay wire format, mandatory feature/target matrix, isolation infrastructure and campaign scheduling. These decisions are not resolved by the inspected manifest. No arbitrary universal input size, iteration count, timeout or numeric tolerance is introduced. No source code, dependency, workflow or repository state is changed by this document. Repository inspection was scoped to relevant files; no executable fuzz campaign was performed.

Fuzz testing MUST preserve canonical ownership, Safe Rust, explicit resource policy, sovereignty and reproducible evidence. It MUST expose defects rather than conceal them, and its claims MUST remain bounded by actual observed execution.
