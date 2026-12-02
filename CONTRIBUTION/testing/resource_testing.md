# Zamani Contribution Standard — Resource Testing

Path: `CONTRIBUTION/testing/resource_testing.md`

Status: Proposed normative contribution specification; subject to repository approval.

## 1. Purpose and jurisdiction

Resource testing MUST establish that resource consumption, admission, ownership, accounting and reclamation satisfy the applicable contracts under normal, constrained, exhausted and interrupted conditions. It MUST cover compiler work as well as generated programs and managed execution. POCO-REAF does not imply infinite physical capacity. A test campaign establishes behavior within its observed scope, not unlimited scalability or a mathematical proof.

## 2. Authority and inspected baseline

Root `AGENTS.md` sections 60–61 require meaningful resource exhaustion and cancellation tests and prohibit weakening assertions. The inspected revision is `86953f4af2459c3a3ebc598397e77fa47938c9af`. `src/classical/memory/allocation.rs` owns classical allocation requests, optional aggregate live-byte and live-allocation budgets, accounting and backend storage ownership. `src/zur/resources/lease.rs` owns lease lifecycle and delegates physical reservations to `ResourceLeaseAuthority`. Neither owns universal resource semantics. Follow the approved architecture, nested instructions, component contracts, and sibling testing and verification standards. Resolve contradictions before implementation; this document does not amend source interfaces.

## 3. Ownership and placement

Local accounting tests belong with the owning module; shared allocator/backend tests belong at their component boundary; remote lifecycle tests belong at the authority adapter boundary. Cross-domain and end-to-end tests belong at the corresponding crate or repository boundary. Inspect existing test organization before adding modules. Test helpers MUST NOT become competing production resource managers. Keep Safe Rust requirements applicable to harnesses and doubles.

## 4. Resource test contract

Each case MUST identify the subject revision, requirement, resource owner, unit, accounting scope, configuration, initial state, workload, fault schedule, expected result, expected state changes, cleanup obligations and oracle. Record both logical resource quantities and measured physical consumption where relevant; do not equate them. Distinguish requested, estimated, reserved, committed, live, released and uncertain quantities. Include peak accounting semantics, concurrency observation points and measurement limitations. A test plan is not execution evidence.

## 5. Independent implementation sequence

Test independent identifiers, quantities, checked arithmetic, errors and configuration before testing accounting transitions. Then test storage and authority adapters against their contracts, shared ownership and concurrency, cancellation and failure reconciliation, and finally complete workflows. Use existing canonical types; do not introduce temporary production interfaces merely to compile tests. A dependent test blocked by an unfinished interface MUST be recorded as blocked, not passed. Each file's completion record MUST identify its tests and remaining integration obligations.

## 6. Budget semantics and boundaries

For each supported budget metric, exercise absence, zero where permitted, exact boundary, one representable unit below and above, and combined constraints. Derive boundary values using checked arithmetic rather than overflowing the fixture generator. Absence of an allocator-level limit does not remove host, provider or higher-level policy constraints. Test invalid configuration separately from valid configuration that admits no work. Small fixture budgets are deliberate test parameters, not language limits. Never assume zero universally means unlimited. Verify that a denied request does not invoke the allocation effect; capability inspection may occur separately. Verify intersection of independent policies without silently replacing stricter constraints. Distinguish unsupported units and unrepresentable quantities from exhaustion.

## 7. Accounting and allocation invariants

The inspected allocator uses `u128` byte and allocation counters, optional `max_live_bytes` and `max_live_allocations`, and permits zero-byte requests. Test zero bytes against the allocation-count budget independently. Verify shared accounting across clones, independent domains across separately constructed allocators, exact returned size and space, and non-cloneable allocation ownership. Test reservation before backend allocation using a controlled observation point; test rollback after backend failure and mismatched storage. Assert live counters return to the appropriate baseline, not necessarily zero if unrelated allocations remain. Peak counters MUST follow the documented definition, including whether provisional reservations contribute; do not assume rollback resets historical peaks. Test checked arithmetic using controlled logical quantities without attempting enormous physical allocations. Test host representability separately. A poisoned accounting lock MUST NOT be treated as a valid empty account. Do not promise recovery from process-wide allocator abort or OS termination.

## 8. Lease lifecycle and external authorities

`ResourceLeaseAuthority::acquire` requires transactional acquisition from the caller's perspective: ordinary error means no reservation remains committed for the requested identity. A remote adapter unable to reconcile ambiguity MUST NOT claim this contract is satisfied. Test a confirmed grant against the requested lease identity, owner and requirement using authoritative observations. `LeaseGrant::confirmed` constructs a representation; it does not itself reserve hardware. Test shared handles without multiplying reservations. Test `Active`, `Renewing`, `Releasing`, `Expired`, `Released` and `Uncertain` as applicable; expiration is local knowledge, not proof of external release. A failed renewal may be ambiguous and must not leave a usable lease. Release must be idempotent. Verify external callbacks do not hold lease-state locks by controlled reentry or synchronization, with bounded watchdogs. Record unresolved external effects rather than inventing successful cleanup.

## 9. Fault injection and isolation

Use explicit injected allocation backends and lease authorities to exercise failures before reservation, after provisional accounting, during backend work, on response validation, during renewal and during cleanup. A double MUST implement the relevant contract or explicitly identify intentional contract violations. Verify the actual consumer's reaction; a scripted successful response is not evidence of physical capacity. Use isolated child processes for tests that may abort, exhaust stack or trigger OS resource enforcement. Apply authorized process limits and an external watchdog; never intentionally exhaust a shared host. Distinguish injected errors from observed OS failures. Avoid global mutable fault flags and cross-test contamination. Do not use unsafe code to fabricate invalid Rust values.

## 10. Cancellation and concurrency

Test cancellation before admission, after reservation, during work, before commit and during cleanup where the interface supports cancellation. The classical allocation API must not be described as having a cancellation parameter without evidence; exercise cancellation at its actual orchestration boundary. A cancelled local wait does not establish remote termination. Test competing requests for the final available budget, release versus allocation, renewal versus release and stale responses. Use barriers, controlled schedules or explicit event traces instead of sleeps as correctness oracles. Check aggregate admission invariants at defined linearization points; do not compare unrelated snapshots as if simultaneous. Verify cleanup does not double-release and that late replies cannot revive a released resource. Report incomplete schedule exploration honestly.

## 11. Scalability and measurement

Derive workloads from input characteristics and declared complexity, including sparse versus dense representations and adversarial shapes. Measure multiple justified sizes under recorded configurations. Track elapsed time, CPU work, allocation counts, peak live bytes, external quotas and queue occupancy where available. Distinguish allocator accounting from resident memory, reserved capacity and provider billing. Record instrumentation overhead and sampling uncertainty. A timeout is a test outcome, not proof of asymptotic complexity. Use independently approved performance thresholds and compare like environments. No universal workload size, retry count or time budget is prescribed. Test that configured limits change behavior predictably without changing language semantics.

## 12. Domain-specific obligations

| Domain | Required resource oracle |
|---|---|
| Lexer/parser/AST | Account source, tokens, nesting and recovery work; no silent truncation or complete status for incomplete consumption. |
| Semantic/ZUIR | Account graph traversal and analysis work; incomplete verification cannot authorize execution. |
| Classical | Check allocation, shape products, numeric workspace and ownership; reject overflow before effects. |
| Quantum IR/hardware | Separate logical qubits, physical reservations, shots and provider quotas; no host-byte substitution for quantum capacity. |
| QEC/ZQN | Account decoder, verification and sampling work separately; preserve bounds and resource-limited outcomes. |
| Routing/scheduling/resilience | Account search, reservations, retries and recovery budgets; no unverified fallback or hidden work. |
| HDL | Bound elaboration and simulation work independently of representable circuit size; no fabricated synthesis feasibility. |
| AI | Account model, tensor, batch and accelerator resources; distinguish estimates from actual residency. |
| Distributed/hybrid | Account per-node and aggregate quotas, communication and uncertain remote effects; no double counting across transfers. |
| ZUR/ZHAL/stdlib | Verify provider admission, ownership, lease identity and cleanup; no implicit host fallback. |
| Danga/tooling | Account dependency search, cache, archive expansion, build processes and temporary storage; no implicit network or uncontrolled subprocesses. |

For each applicable domain select both a small independently checkable reference case and a boundary/failure case. Unsupported domain features MUST remain explicitly unsupported; a planned interface is not a runnable target.

## 13. Security, privacy and sovereignty

Resource tests MUST be authorized for the environment and effects exercised. Use synthetic data, isolated namespaces and disposable resources. Do not use real credentials or customer workloads in fixtures. Test tenant quota separation, unauthorized allocation and release, and cleanup authorization. Ensure denial prevents protected effects. Check diagnostic labels and backend errors for secret leakage; a field-name filter alone is insufficient. No implicit remote provider discovery, telemetry or network calls. Physical provider campaigns require explicit approval and cost controls. Retain sensitive evidence only through approved restricted channels.

## 14. Execution and reproducibility

Record exact revision, dependency closure, toolchain, target, features, profile, command, fixture identity, seed, budget values, provider identity and relevant environment. Use deterministic injected clocks where supported; current `Instant`-based lease interfaces require testing actual documented timing semantics or an approved clock abstraction, not inventing one. Capture actual exit status and test discovery. Record resource counters before and after each case, external observations, fault injection points and cleanup results. Preserve original failures even when reruns pass. Offline campaigns MUST not download tools or dependencies implicitly. Report missing dependencies as blocked.

## 15. Evidence and disposition

Use the sibling verification evidence and testing overview contracts. A logical record contains case identity, requirement, subject digest, configuration, expected and observed outcomes, accounting observations, external confirmation, cleanup status, execution provenance and reviewer disposition. This is not a new wire format. Separate pass, fail, blocked, skipped, cancelled, resource-limited and infrastructure failure. Expected budget exhaustion may pass a negative test only if the specified error and postconditions are observed. Exhaustion of the harness itself is not a passing negative test. Missing remote confirmation remains uncertain. Never aggregate an empty campaign as successful coverage.

## 16. Integration contracts

| Producer → consumer | Required handoff and rejection condition |
|---|---|
| Configuration → admission | Resolved metric, scope and optional budget; reject invalid or incompatible configuration before effects. |
| Admission → allocator | Validated request and provisional accounting; deny over-budget work without allocation. |
| Backend → allocator | Owned storage or typed failure; reject mismatched size/space and reconcile accounting. |
| Allocator → handle owner | Single ownership of storage and shared accounting domain; verify release on ownership termination. |
| Lease manager → authority | Canonical lease identity, owner, requirement and TTL; ordinary acquisition failure requires no committed reservation. |
| Authority → lease manager | Confirmed grant or reconciled failure; uncertain renewal/release cannot authorize reuse. |
| Execution/session → resource owner | Accounting reference and lifecycle intent; reference alone is not physical ownership or release evidence. |
| Harness → CI/reviewer | Revision-bound observations, expected outcomes, cleanup and coverage; reject stale, missing or tolerated-failure evidence as a pass. |

## 17. Review and maintenance

Review resource tests against actual canonical APIs and all applicable budgets. Verify test sensitivity by controlled contract violations, such as a backend returning a mismatched size, rather than weakening production code. Review fixture costs, cleanup and concurrency isolation before execution. Preserve defect reproductions as regressions. Reassess evidence after changes to allocation algorithms, provider contracts, units, budget policy, target representation or concurrency semantics. A changed baseline requires independent justification and approval; do not automatically accept higher consumption. Record unavailable environments and unresolved obligations.

## 18. Mandatory acceptance scenarios

Each scenario is a required test design where applicable, not a claim that a test exists or has run. Non-applicability requires a reason tied to the approved contract.

| ID | Stimulus | Required observation |
|---|---|---|
| RT-01 | Empty space or class | Typed invalid request; accounting unchanged. |
| RT-02 | Zero-byte allocation | Allowed by current request API; count budget still enforced. |
| RT-03 | Exact byte budget | Admitted if other constraints and backend permit. |
| RT-04 | Above byte budget | Budget error; no allocation call. |
| RT-05 | Exact count budget | No additional live handle beyond budget. |
| RT-06 | Zero count budget | No allocation admitted. |
| RT-07 | Absent local budget | No invented local ceiling; backend constraints remain. |
| RT-08 | Combined budgets | Stricter applicable constraint enforced. |
| RT-09 | Accounting overflow | Explicit arithmetic error; no wrapped admission. |
| RT-10 | Host representation overflow | Platform-limit error, no huge allocation attempt. |
| RT-11 | Unsupported memory space | Explicit unsupported result, no host substitution. |
| RT-12 | Backend failure | Provisional live reservation rolled back. |
| RT-13 | Wrong returned byte length | Rejected; storage disposed and accounting reconciled. |
| RT-14 | Wrong returned space | Rejected; no invalid handle admitted. |
| RT-15 | Move allocation handle | Ownership transferred without duplicate accounting. |
| RT-16 | Drop allocation handle | Local storage released and live accounting restored. |
| RT-17 | Allocator clone | Same budget and accounting domain. |
| RT-18 | Independent allocator | No accidental shared counters. |
| RT-19 | Concurrent final-budget requests | Aggregate admitted quantity never exceeds budget. |
| RT-20 | Poisoned accounting | Fallible operations report error, not empty success. |
| RT-21 | Confirmed lease acquisition | Identity matches request and authority confirms reservation. |
| RT-22 | Ordinary acquisition error | No committed reservation for requested identity. |
| RT-23 | Ambiguous remote acquisition | Reconcile before ordinary error; unresolved contract violation blocks admission. |
| RT-24 | Mismatched grant identity | Reject grant and reconcile any external effect. |
| RT-25 | Shared lease clone | No new reservation. |
| RT-26 | Lease expiration | Not usable as active; no inferred physical release. |
| RT-27 | Confirmed renewal | Valid future expiration under authority contract. |
| RT-28 | Ambiguous renewal | Uncertain state; no reuse until reconciliation. |
| RT-29 | Repeated release | Idempotent effect and consistent shared state. |
| RT-30 | Failed release | No fabricated released state. |
| RT-31 | Drop remote lease handle | No claim of confirmed remote reclamation. |
| RT-32 | Concurrent lifecycle transitions | No stale reply revives released lease. |
| RT-33 | Authority callback reentry | No lease-state lock held across callback. |
| RT-34 | Cancellation before admission | No protected resource effect. |
| RT-35 | Cancellation during remote work | Distinguish local cancellation and remote confirmation. |
| RT-36 | Parser or verifier budget exhausted | Structured incomplete/failure result; no silent success. |
| RT-37 | QEC search budget exhausted | Preserve actual bound/status; no fabricated exact result. |
| RT-38 | Unauthorized tenant allocation | Denied without protected effect or cross-tenant accounting. |
| RT-39 | Harness watchdog expires | Explicit incomplete/infrastructure disposition; cleanup checked. |
| RT-40 | Repeat identical deterministic workload | Equivalent declared observations within justified measurement contract. |

## 19. Completion gates

A resource test suite is complete for its declared scope only when requirements map to executable cases, all applicable positive and negative paths are covered, expected results have independent justification, resource and cleanup observations are recorded, required configurations have run successfully, and unresolved effects are reconciled or explicitly block admission. Review actual CI outcomes rather than relying on a green aggregate indicator. No disabled assertions, hidden retries, fabricated metrics or unconditional success commands. A component cannot claim production readiness solely from passing resource tests.

## 20. Outstanding decisions and final declaration

Shared fault-injection harness, approved clock abstractions, cross-domain resource accounting schema, physical-provider test environments, mandatory CI matrix and retention policies require separate architectural approval. The inspected source excerpts establish contracts but not implementation correctness; no executable tests were run for this documentation task. No new dependency, production API, fixed resource ceiling or repository change is authorized by this specification. Maintain independent-file implementation, Safe Rust, canonical ownership, explicit failures, privacy, sovereignty and POCO-REAF. Update this standard through the approved contribution governance process when its authorities change.

End of `CONTRIBUTION/testing/resource_testing.md`.
