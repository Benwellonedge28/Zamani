# Zamani — Cancellation

## 1. Document identification

| Property | Value |
|---|---|
| Document | Cancellation |
| Repository | Benwellonedge28/Zamani |
| Path | `CONTRIBUTION/implementation/cancellation.md` |
| Classification | Normative contribution procedure |
| Authority | Repository-wide engineering constitution |
| Parent document | `CONTRIBUTION/implementation/README.md` |
| Applicability | Human and automated contributors |
| Status | Proposed normative specification |

---

## 2. Purpose

Provide explicit interruption semantics.

## 3. Normative terminology

MUST denotes a mandatory requirement; MUST NOT denotes prohibition; SHOULD requires justification for departure; MAY permits a choice within authorized scope.

## 4. Authority and scope

Contributors MUST resolve owner authorization, root and nested AGENTS.md, approved architectural decisions, component specifications, file contracts and compatibility requirements in their established hierarchy. Conflicts MUST be reported through governance procedures. This document does not authorize source changes.

---

## 5. Preparation

Contributors MUST perform the following before implementation:

Identify cancellation sources, safe interruption points and irreversible operations.

Record the pinned revision, affected paths and unresolved prerequisites.

## 6. Implementation requirements

The following requirements MUST be applied according to the approved component contract:

Propagate cancellation through child operations; check at meaningful work boundaries. Release reservations, distinguish cancelled from failed and define whether partial results or checkpoints remain valid.

## 7. Integration contract

Identify authoritative owners, consumers, dependencies and public exports. Preserve canonical identities, explicit failure semantics, Safe Rust and POCO-REAF. Any incompatible change MUST undergo architectural and compatibility review.

## 8. Prohibited practices

Do not claim rollback of irreversible external effects or silently return success after cancellation.

## 9. Verification and acceptance

Cancel before work, during work and near commit boundaries; verify cleanup and documented result semantics.

Acceptance MUST include requirement-to-evidence traceability, actual verification outcomes and explicit reporting of blocked checks. A proposed capability MUST NOT be reported as implemented.

## 10. Completion and maintenance

Record the contract revision, changed files, verification commands and results, limitations and approved deviations. Reassess this standard when its governing contracts change; do not silently weaken requirements.

---

## 11. Cancellation authority and scope

Cancellation is a request to stop an identified operation, not proof that it has stopped. The operation owner MUST define the authority permitted to request interruption, the scope of that request and the authority that establishes terminal completion. A child MUST NOT cancel its parent or unrelated work without explicit delegation. Cancellation MUST NOT grant access to results, credentials or resources otherwise denied.

The execution layer owns operational cancellation; semantic representations MUST NOT depend on runtime controllers merely to describe cancellation semantics. Pure bounded value operations need not introduce tokens where no meaningful interruption boundary exists; the caller MUST account for their cost. Long-running parsing, optimization, simulation, verification, compilation, package resolution and execution MUST document cooperative interruption points.

## 12. Mandatory file-level contract

Each applicable file contract MUST record the following fields before implementation. This register is a review instrument, not a new serialized format or canonical Rust type.

| Field | Required specification |
|---|---|
| Owner | Exact source path and canonical cancellation authority |
| Operation | Identity, scope, parent and child relationships |
| Request | Authorized callers, reason classification, delivery mechanism |
| Observation | Polling or notification mechanism, synchronization guarantees |
| Safe point | Work boundary, maximum uninterrupted work rationale |
| Commit | Linearization point, irreversible effects, cancellation race rule |
| Completion | Terminal state, acknowledgement authority, evidence |
| Cleanup | Resource owners, release order, failure and escalation |
| Partial output | Validity, provenance, publication and resume rules |
| Policy | Deadline, budget, escalation and applicable capabilities |
| Dependencies | Allowed imports, forbidden reverse dependencies, canonical exports |
| Verification | Test identifiers, expected outcomes and evidence |

A contract MUST distinguish not applicable from unspecified. An unspecified cancellation behavior blocks implementation readiness for an interruptible operation.

## 13. Lifecycle and outcome semantics

The following conceptual states describe obligations, not replacement runtime enums: admitted, running, cancellation requested, stopping, terminal. Terminal outcomes MUST distinguish completed, cancelled, failed and any explicitly supported indeterminate outcome. The owner MUST specify whether a request is accepted, already pending, too late, unauthorized or unsupported. Duplicate requests MUST be idempotent with respect to effects and MUST NOT reset a deadline or erase the original reason without authorization.

Cancellation acknowledgement MUST follow cessation of the relevant execution and reconciliation of its owned resources, or explicitly identify outstanding external effects under a separate nonterminal or indeterminate contract. A terminal cancelled result MUST NOT imply rollback of irreversible effects. A terminal result MUST NOT be rewritten by a later cancellation request. Exactly one terminal publication is permitted for an operation identity; repeated observations MAY return the same result.

## 14. Propagation and structured ownership

The parent MUST define which children inherit cancellation and which independently authorized operations survive it. Propagation MUST respect isolation boundaries, operation identity and delegation. Shared work with multiple consumers MUST NOT be cancelled solely because one consumer detaches unless the owner policy permits it. Detached work MUST retain a responsible owner and resource budget. Dropping a handle MUST NOT be assumed to terminate a task unless its contract guarantees this.

A parent MUST reconcile children before declaring completion where their effects belong to its contract. Cyclic cancellation dependencies MUST be rejected or resolved by a documented acyclic ownership model. Notifications MUST NOT require holding a lock across arbitrary callbacks. No implicit global cancellation flag or remote kill switch is authorized by this document.

## 15. Safe points and responsiveness

Safe points MUST be selected from algorithmic and transactional boundaries, such as batches, graph traversal steps, iteration boundaries, bounded decoding chunks, queue waits and provider responses. A check MUST precede expensive admission and irreversible publication when feasible. Work between checks MUST have a justified bound or measurable responsiveness target derived from policy and actual execution capabilities, not a universal hardcoded interval.

Blocking operations MUST document whether interruption is supported by the underlying API. If not, the owner MUST expose the limitation and avoid falsely acknowledging termination. Waiting tasks SHOULD use cancellation-aware waits rather than busy polling. CPU-intensive tasks MUST account for check overhead and demonstrate responsiveness under representative load. Cancellation checks MUST NOT alter successful semantic results for an otherwise identical deterministic execution.

## 16. Synchronization and race resolution

Safe Rust is mandatory subject to the constitutional exception process. Shared cancellation state MUST have a documented synchronization contract, including visibility of the request and any associated reason. Atomic ordering MUST be justified against the actual data publication requirements; a flag alone does not safely publish unrelated mutable data. Wait registration and notification MUST avoid lost wakeups. A check followed by a commit is not an atomic decision unless protected by the owning transaction protocol.

The operation owner MUST define the winner of completion-versus-cancellation races at a documented linearization point. If cancellation wins before commit, no unauthorized publication is permitted. If commit wins, the outcome MUST describe the committed effect and the late request accurately. Tests MUST force both orderings using controlled synchronization rather than relying on arbitrary sleeps. Reentrant requests and repeated notification MUST NOT deadlock.

## 17. Transactional and external effects

Before interruption, identify reversible local changes, staged artifacts, committed durable changes and irreversible external effects. Staged outputs MUST remain unpublished until the owning verification and commit gates pass. Rollback MUST restore the documented invariant, not merely delete a temporary file. Cleanup MUST NOT erase a committed artifact belonging to another operation.

For remote jobs, hardware execution and distributed transactions, a local cancellation request is not evidence of remote termination. Record the provider operation identity and reconcile authoritative status using authorized capabilities. Network failure during cancellation MUST preserve uncertainty; do not manufacture a cancelled outcome. Compensation, when available, is a separate authorized effect with its own result. Quantum measurements and other irreversible physical operations MUST NOT be described as undone by cancellation.

## 18. Resource reconciliation and cleanup

Cancellation MUST stop new discretionary admission and release owned reservations, buffers, locks, queue entries, leases and temporary artifacts according to their ownership contracts. Resource accounting MUST remain valid until actual release. Shared resources MUST be released only by their authorized owner or reference-lifetime protocol. Cleanup work MUST have an explicit resource policy; cancellation MUST NOT bypass cleanup merely because the primary work budget is exhausted.

Use Safe Rust lifetime and RAII mechanisms where appropriate, but do not claim that Drop guarantees asynchronous cleanup, remote cancellation, durable rollback or execution after process termination. Cleanup failures MUST be recorded without concealing the primary outcome. If resources cannot be reconciled, expose the outstanding obligation and escalate under the approved recovery policy. Do not retry cleanup indefinitely without authorization and accounting.

## 19. Deadlines, budgets and failure classification

Deadline expiration, explicit cancellation, resource exhaustion, authorization denial, unsupported interruption and internal failure MUST remain distinguishable whenever the owning contract requires different recovery behavior. Use monotonic elapsed-time sources for local deadlines; distributed deadlines require documented clock assumptions. Propagate remaining budgets without silently extending them. A timeout of the caller's wait MUST NOT be equated with termination of the underlying operation.

Adapters MUST preserve the canonical error classification and safe causal context. Unknown provider outcomes MUST NOT be mapped to success or confirmed cancellation. Retry or resume after cancellation requires explicit policy and a valid operation or checkpoint identity; cancellation MUST NOT automatically trigger a retry that defeats the request.

## 20. Partial results, checkpoints and determinism

A partial result MUST be explicitly labelled and include its completed scope, validity conditions, missing work, provenance and applicable uncertainty. It MUST NOT be published as an exact result or accepted artifact. Checkpoints MUST be created only at approved consistency boundaries, with versioned compatibility and integrity validation. Resume MUST validate the checkpoint, input identity, policy, capabilities and authorization before effects.

For deterministic algorithms, interruption tests SHOULD inject cancellation at logical work boundaries rather than wall-clock times. Replaying the same admitted inputs and interruption boundary MUST reproduce the documented deterministic subset where the component promises it. Physical measurements, external responses and scheduling nondeterminism MUST be identified rather than hidden. No checkpoint may serialize process pointers, raw synchronization state or credentials by default.

## 21. Repository integration evidence

Baseline inspected: `bbe7bb9a7ac242cd06aba67e85bd1b6b1184d2ee`.

| Source or specification | Integration obligation |
|---|---|
| `AGENTS.md` | File contracts include cancellation; runtime and tooling support it; QEC distance results distinguish cancelled and resource-limited outcomes. |
| `src/zur/concurrency/mod.rs` | The composition root distinguishes request from termination and identifies `zur/execution/cancellation.rs` as controller authority. Reuse that authority rather than inventing another controller. |
| `crates/danga/docs/specifications/core/error/result.md` | Proposed Danga contract preserves `core.cancelled` across translation and distinguishes it from IO. This is a proposal, not verified implementation. |
| `src/quantum/ir/core/errors.rs` | Retrieved source has no matching cancellation text in the inspection. Do not assume an IR cancellation variant exists; review the owning API before mapping cancellation. |

The referenced ZUR controller implementation was not inspected in this revision. Its exact signatures, state transitions and behavior MUST be verified before implementing consumers. No new canonical type, module, dependency or public export is authorized here.

## 22. Independent-file-first implementation sequence

Derive the actual dependency graph from the approved component design. Establish canonical identities and errors, then cancellation request and observation contracts, policy and resource interfaces, state transitions, execution integration, external adapters, composition exports and verification. Reuse existing foundations; do not create duplicate types to satisfy this illustrative sequence. A file MUST compile against its actual approved dependencies before dependent implementation is accepted. Any missing prerequisite MUST be reported rather than replaced with a placeholder.

## 23. Verification and acceptance matrix

| Case | Required observable outcome |
|---|---|
| C01 request before admission | No discretionary work or unauthorized effects |
| C02 request during bounded work | Stops at documented safe point; correct classification |
| C03 repeated request | Idempotent effects; stable terminal result |
| C04 cancellation wins commit race | No unauthorized publication |
| C05 commit wins race | Committed outcome preserved; late request identified |
| C06 child and shared work | Scope and ownership respected |
| C07 blocked or remote execution | No false acknowledgement; uncertainty retained |
| C08 cleanup failure | Primary outcome preserved; outstanding obligation visible |
| C09 deadline versus resource exhaustion | Distinct classifications and recovery policy |
| C10 checkpoint and resume | Integrity, compatibility and authorization verified |
| C11 concurrent wait registration | No lost notification or duplicate terminal publication |
| C12 unauthorized request | No state change or disclosure |
| C13 sensitive diagnostics | No credentials or unauthorized payloads exposed |
| C14 deterministic injection | Documented reproducible partial outcome |

Tests MUST assert state, effects, resource accounting and result classification, not merely return values. Use controlled interleavings, fault injection and representative resource pressure. Record actual commands, environment, revision and outcomes. A source-level assertion or design example is not executed evidence. Unavailable provider or hardware tests MUST remain explicitly blocked.

## 24. Rejection and maintenance

Reject an implementation that acknowledges cancellation before termination, loses cancellation classification, leaks resources, silently publishes partial results, invents rollback of irreversible effects, introduces unauthorized global cancellation, or relies on arbitrary fixed polling intervals without justification. Reject undocumented races and unsupported claims of bounded termination. Review changes to cancellation semantics as compatibility-sensitive changes. Maintain traceability to the owning component and constitutional requirements; this proposed standard remains subject to governance approval and cross-document review.
