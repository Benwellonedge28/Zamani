# Unsafe-code exceptions

Status: Proposed normative contribution standard

Authority: Root `AGENTS.md` and approved repository specifications.

## 1. Purpose and ownership

Owner: Repository owner and audited boundary maintainers.

Safe Rust is mandatory for first-party implementation unless the owner explicitly approves an exception.

## 2. Applicability and authority

Contributors MUST inspect applicable instructions, actual component interfaces and approved designs before applying this standard. Conflicts MUST be reported; this document does not authorize implementation or policy changes.

## 3. Authorization

Before introducing unsafe code, demonstrate necessity and evaluate safe alternatives. Record exact paths, operations, affected targets, justification and owner approval. Existing unsafe code is not precedent for new exceptions.

## 4. Boundary contract

Isolate the smallest feasible boundary. Specify validity, alignment, aliasing, lifetime, ownership, initialization, thread safety, unwinding and foreign ABI assumptions as applicable. Expose safe interfaces only when invariants are enforced.

## 5. Verification

Require independent review, targeted tests and appropriate dynamic or formal analysis. Record tool limitations and residual risk. Review on dependency, compiler, ABI or platform changes. Do not weaken crate-level safety enforcement without authorization.

## 6. Integration and resource contracts

Use canonical types and explicit trust boundaries. Specify failure behavior, cancellation, concurrency and resource accounting where applicable. Limits MUST derive from configuration, negotiated capabilities, security policy or justified representation constraints; absence of an explicit limit does not remove physical restrictions. First-party implementation MUST use Safe Rust unless an owner-approved exception applies.

## 7. Acceptance evidence

- Every unsafe operation maps to a documented invariant and approval.
- Safe callers cannot violate the boundary contract.
- Exception scope is checked against actual source changes.
- Record exact revision, applicable requirements, test results and unresolved risks. Do not claim verification without evidence.

## 8. Review and change control

Design independent contracts before dependent implementations. Reconcile changes with authoritative component specifications, compatibility requirements and the repository instruction hierarchy. Documentation-only assignments MUST NOT modify executable code, dependencies or workflows.

---

## 9. Normative safety boundary and inspected baseline

This expansion is proposed, not an approval of any exception. Baseline: `86953f4af2459c3a3ebc598397e77fa47938c9af`. The inspected library root `src/lib.rs` declares `forbid(unsafe_code)`, `deny(unsafe_op_in_unsafe_fn)` and `deny(unused_must_use)`. Nested `allow` cannot ordinarily override a forbidden lint. A governance approval is not a compiler configuration change. Preserve the existing prohibition; any alternative crate boundary or change to lint policy requires separate architectural approval. Do not create an exception crate merely to evade the prohibition.

| Authority | Required integration |
|---|---|
| Root AGENTS.md | Governs approval, safety and contribution scope; resolve conflicts before implementation. |
| src/lib.rs | Retains library composition and crate-wide lint policy. |
| Cargo.toml | Actual compilation units, features, dependency constraints and toolchain requirements. |
| src/zur/security/isolation.rs | Provider-neutral isolation requests and evidence; not a memory-safety proof. |
| Domain component | Owns semantic invariants and resource lifetime contracts. |
| Platform/provider adapter | Owns actual foreign ABI and device interaction evidence. |

The manifest declares multiple binaries and a library; the library lint does not establish the lint policy of every binary, build script, generated file, dependency or external executable. Inspect those separately. No dependency safety conclusion follows from its name or version constraint alone.

## 10. Necessity and alternatives assessment

The proposer MUST identify the precise operation that cannot be implemented within the approved Safe Rust boundary. Compare safe library APIs, checked representations, owned buffers, message passing, process isolation, provider services and algorithm changes. For performance claims, record equivalent workload, target, toolchain, measurements, uncertainty and resource cost. A hypothetical speedup, convenience, existing unsafe dependency or vendor example is not necessity evidence. If a safe alternative meets the approved requirements, reject the exception. If no safe realization exists, report unsupported or infeasible rather than fabricate success.

The assessment MUST distinguish first-party unsafe Rust, generated unsafe Rust, foreign code, compiler intrinsics, dependency internals and hardware effects. Safe wrappers do not eliminate underlying trusted code. An external process may contain faults but is not automatically safe, trusted or authorized. Assess its protocol, isolation, privileges, provenance and failure model independently.

## 11. Exception dossier and authorization

Before any implementation, prepare a versioned review dossier. The following is a logical field contract, not an approved persistent schema or new module:

| Record | Required content |
|---|---|
| Identity | Stable exception reference, repository, baseline revision and component owner |
| Scope | Exact compilation units, paths, symbols, operations, feature combinations and targets |
| Necessity | Requirement, safe alternatives, comparison evidence and reason for rejection |
| Safety | Preconditions, postconditions, invariants, enforcement points and assumptions |
| Dependencies | Resolved versions, source identities, native libraries, toolchain and ABI |
| Threat model | Untrusted callers, foreign failures, privilege boundary and residual risks |
| Verification | Test IDs, independent review, analysis tools, coverage and limitations |
| Authorization | Actual owner decision, approved scope, conditions and review triggers |
| Retirement | Safe replacement plan, migration and removal criteria |

Approval MUST be attributable to the actual authorized owner; a source comment, generated document, issue label or model assertion is not approval. Proposed, approved, rejected, superseded and withdrawn are distinct review dispositions. Approval applies only to its recorded scope. A changed invariant, target, ABI, feature, dependency or compiler assumption requires impact assessment and renewed approval where scope changes. Do not infer approval from elapsed time or absence of objections. The storage format and approval verification mechanism require ratification.

## 12. Safe interface contract

Every proposed safe entry point MUST enforce all safety preconditions for every possible safe caller, including malformed input, adversarial ordering, concurrent invocation, cancellation, panic and destruction. Preconditions that cannot be enforced MUST NOT be hidden behind an unconditional safe API. Reject or redesign the interface. Document the exact relationship between validated input and the unsafe operation, including intervening mutations and callbacks. Validation of a snapshot is not validation of a subsequently changed object.

Use canonical domain identities and resource handles. A raw address is not a stable resource identity or authority. Do not expose arbitrary pointer construction, unchecked lifetime extension or unrestricted foreign handles to general domain code. A capability declaration or authenticated session does not establish pointer validity. Keep memory safety, authorization, semantic correctness and hardware isolation as separate proof obligations.

Each unsafe operation requires a local safety justification referencing the enforced invariants, not merely a comment stating that the operation is safe. Minimize the trusted boundary and keep unrelated parsing, business logic, scheduling and policy evaluation outside it. Avoid broad unsafe blocks and blanket lint suppression. Review unsafe trait implementations as contracts affecting all safe consumers, not merely the implementation body.

## 13. Memory and representation obligations

| Invariant | Enforcement and evidence |
|---|---|
| Allocation | Establish allocation identity, size, alignment and valid access range before use; checked arithmetic before allocation or offset calculation. |
| Initialization | Never read uninitialized values; track initialized elements independently of capacity; validate foreign output lengths before exposing values. |
| Validity | Validate discriminants, booleans, references and other restricted representations before constructing typed values. |
| Aliasing | Prove permitted shared/exclusive access across the entire access interval, including callbacks and device writes. |
| Lifetime | Bind borrows to actual owner lifetime; no access after free, unmap, provider reset or transfer. |
| Ownership | Identify allocator/deallocator pair and unique release authority; handle partial construction and failure. |
| Provenance | Preserve pointer provenance under the supported Rust model; integer equality alone is insufficient. |
| Layout | Establish ABI, alignment, padding, endian and representation requirements; do not serialize raw memory as a portable schema. |
| Concurrency | Establish synchronization and Send/Sync obligations; no unsynchronized conflicting accesses. |
| Unwinding | Define panic and foreign exception behavior; do not unwind across an incompatible ABI. |

Zero-sized values, empty buffers, maximum representable lengths, partial initialization and alignment boundaries require explicit treatment. Do not assume a null pointer is valid for a zero-length Rust slice. Never use wrapping arithmetic to conceal invalid ranges. Resource accounting must include staging buffers, foreign allocations and retained handles where observable. Physical limits and checked representation bounds are legitimate; arbitrary language-wide limits are not.

## 14. Foreign interfaces and hardware

Foreign interface adapters MUST bind the exact ABI version, calling convention, layout, symbol identity, ownership, thread affinity, callback lifetime and error mapping. Validate lengths and discriminants before conversion. Specify whether foreign code retains buffers or calls back after return. If it may retain a pointer, keep its backing allocation valid until authoritative completion or acknowledged release. A timeout or cancellation request is not proof of release. Do not unload a library while its callbacks, function pointers or owned objects remain live.

For memory-mapped I/O, DMA, accelerators and hardware queues, document address mapping, access width, alignment, ordering, cache coherency, synchronization, device ownership and reset behavior. Volatile access is not atomic synchronization. Device-reported completion must be interpreted according to the verified provider contract. A simulator cannot establish real hardware memory-ordering guarantees. Hardware observations and foreign output remain untrusted at the adapter boundary.

Quantum and HDL resources are not automatically host-addressable memory. Preserve opaque provider handles and domain-specific ownership; do not reinterpret a qubit identifier or hardware signal as a pointer. Runtime-free AOT execution must preserve applicable safety checks without requiring a universal runtime dependency.

## 15. Dependencies and generated code

Inspect the resolved dependency graph for the exact target and feature set, including build dependencies, procedural macros, generated bindings, native libraries and toolchain plugins. Record source identity, maintenance status, license, advisories, unsafe exposure, audit scope and replacement options. A crate-level prohibition in Zamani does not propagate to independently compiled dependencies. A dependency scanner finding is evidence for review, not automatic proof of unsoundness; absence of findings is not proof of safety.

Generated code MUST satisfy the same approved boundary rules as handwritten code. Record generator identity, inputs, configuration, output digest and review method. Do not hide unsafe operations in macros, build output, feature gates, lint attributes or foreign-language wrappers. Reproduce generated outputs where required and inspect the effective compilation configuration. Changes to generators or native libraries invalidate affected evidence until reassessed.

## 16. Failure, cancellation and isolation

Define the state of each resource after success, validation failure, partial initialization, foreign failure, panic, cancellation and uncertain external completion. Release only resources whose ownership and completion are established. Where safe cleanup cannot be confirmed, retain or quarantine the resource under the owning subsystem's recovery policy; report the uncertainty and account for retained capacity. Never claim that local Drop confirms remote destruction.

The inspected ZUR isolation boundary requires affirmative evidence for mandatory controls and affirmative absence for prohibited controls. Unknown evidence cannot satisfy a mandatory requirement. Provider identity must match evidence, and an inactive session cannot be accepted as established. These requirements apply to an isolated foreign adapter when applicable, but isolation evidence does not prove Rust aliasing or lifetime invariants. Explicit close is fallible; lease drop is best effort. Authorization remains separate.

Use configured admission and cancellation contracts, checked counters and bounded queues where needed. Do not hold shared locks across foreign calls that can reenter the adapter unless the documented synchronization design proves safety. Avoid deadlock, use-after-free and double release during concurrent shutdown. External effects require their own idempotency and reconciliation rules.

## 17. Verification strategy

Verification MUST combine independent source review with executable evidence appropriate to the boundary. Record exact revision, target, feature set, toolchain, commands, results and exclusions. Use unit and integration tests, property tests, fuzzing, compile-fail tests, interpreter-based undefined-behavior checks, sanitizers, concurrency exploration and formal analysis where supported and justified. No single tool proves absence of undefined behavior. Miri cannot validate arbitrary foreign code or physical hardware; sanitizer coverage is limited to instrumented executions. Formal results are conditional on the model and assumptions. Unsupported analysis must be recorded, not marked passed.

Review all safe entry points and unsafe operations, including error and destructor paths. Negative tests must exercise safe caller misuse without deliberately invoking undefined behavior in production code. Hardware-specific claims require suitable target evidence or an explicitly limited readiness statement. Do not weaken tests, lints or CI gates to admit an exception.

## 18. Mandatory acceptance scenarios

| ID | Scenario | Required outcome |
|---|---|---|
| U01 | No owner approval | No exception implementation admitted |
| U02 | Approval for another path | Scope mismatch rejected |
| U03 | Nested allow under root forbid | No bypass; conflict reported |
| U04 | Safe alternative meets requirements | Exception rejected |
| U05 | Unmeasured performance justification | Necessity remains unproven |
| U06 | Missing ABI version | Foreign invocation blocked |
| U07 | Invalid alignment | Rejected before typed access |
| U08 | Overflowing offset | Structured failure before access |
| U09 | Foreign output exceeds capacity | No typed view constructed |
| U10 | Partial initialization | Only initialized owned elements released |
| U11 | Invalid discriminant | Rejected before typed conversion |
| U12 | Null empty-buffer pointer | No invalid Rust reference constructed |
| U13 | Concurrent mutable access | Prevented by enforced ownership or synchronization |
| U14 | Callback after cancellation | Backing resources remain valid until confirmed release |
| U15 | Foreign call times out | Outcome uncertain; no premature free |
| U16 | Double close | No double release |
| U17 | Reentrant callback | Documented safe synchronization or explicit rejection |
| U18 | Provider reset | Stale handles invalidated or quarantined |
| U19 | Foreign allocator mismatch | No incompatible deallocation |
| U20 | Panic during construction | Ownership and cleanup invariants preserved |
| U21 | Unsupported unwind boundary | No unwinding across incompatible ABI |
| U22 | Unknown mandatory isolation control | Execution blocked |
| U23 | Provider evidence identity mismatch | Establishment rejected |
| U24 | Unauthorized foreign operation | No protected effect |
| U25 | Generated unsafe operation outside scope | Admission rejected |
| U26 | Dependency feature changes | Affected safety evidence reassessed |
| U27 | Tool cannot model device behavior | Limitation recorded; no false pass |
| U28 | Resource budget exhausted | Structured failure without unsafe access |
| U29 | New target changes layout | Compatibility and safety revalidated |
| U30 | Approval withdrawn | No new use under withdrawn approval; controlled migration |
| U31 | Safe replacement available | Retirement review initiated |
| U32 | Documentation-only assignment | No executable code, manifest or workflow changes |

## 19. Implementation order and review gates

First establish necessity and owner authority. Then freeze independent representation, error, ownership and resource contracts. Next define the adapter interface and safety invariants, followed by the smallest authorized implementation boundary. Integrate provider and domain adapters only after independent boundary verification. Finally verify actual composition, feature combinations, target behavior, failure recovery and release evidence. This is an ordering contract, not a mandate to create new directories or duplicate existing types.

Review gates: scope and authority; alternatives; safety design; implementation diff; independent verification; integration and release; maintenance and retirement. A failed or incomplete mandatory gate blocks the affected readiness claim. Record residual risk and review triggers. Withdrawal does not authorize destructive remote actions against installed user artifacts. Any migration must respect user control and legitimate resource safety.

## 20. Final acceptance and unresolved decisions

The document is ready for owner review when each proposed exception can be traced from necessity to approval, invariant, enforcement, verification and retirement. No exception is granted by this document. The exception register location, persistent schema, independent reviewer qualification, CI enforcement mechanism and any separately approved crate boundary remain architectural decisions. Do not invent them in dependent implementation files.

This revision inspected relevant repository excerpts, not the entire resolved dependency graph or all source files. No build, dynamic analysis or unsafe-code inventory was executed. The contribution standard must not be presented as proof that Zamani or its dependencies are free of unsafe code or undefined behavior.

**Final declaration:** Safe Rust remains mandatory within the existing library prohibition. Any exceptional boundary must be necessary, explicitly authorized, independently verified, narrowly scoped and replaceable without weakening POCO-REAF, sovereignty or canonical architectural ownership.
