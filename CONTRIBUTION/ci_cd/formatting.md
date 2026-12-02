# Zamani Formatting Standards

## 1. Document identity

| Property | Value |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/ci_cd/formatting.md |
| Authority | AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | Current and future source, configuration, documentation and generated artifacts |

## 2. Purpose and ownership

Formatting MUST make source consistently readable without changing its required meaning. This document owns formatting discovery, execution, scope control, evidence and failure handling. CI/CD README owns shared gate semantics; linting owns semantic lint diagnostics; compilation and testing own executable verification; grammar and generator owners own generated source; compatibility owners define observable contracts. Formatting is not a substitute for any of those checks. MUST, SHOULD and MAY inherit AGENTS.md meanings. No formatting procedure authorizes a source change beyond the approved assignment.

## 3. Repository reconciliation

At the baseline, root `rustfmt.toml` specifies edition 2021, max_width 100, tab_spaces 4, newline_style Unix, use_small_heuristics Default, reorder_imports true, reorder_modules true and fn_params_layout Tall. `.rustfmt.toml` was not found at the root. `rust-toolchain.toml` specifies channel 1.97, default profile, rustfmt, clippy and rust-src components, and an empty targets list. Cargo.toml declares edition 2021 and rust-version 1.97, without an explicit workspace table. The CI fmt job runs on ubuntu-latest, installs stable with rustfmt and executes `cargo fmt --all -- --check`; the aggregate gate explicitly checks fmt and the test job depends on fmt. The moving stable selection and configured channel are a potential reproducibility discrepancy, not proof of an actual failed run. Record resolved versions before comparing outputs. Do not silently change either configuration. The width and indentation settings are style choices, not language or hardware capacity limits. The root configuration does not prove absence of nested overrides.

## 4. Discovery and precedence

Pin the candidate revision and inspect root and applicable nested AGENTS, manifests, formatter configurations, toolchain overrides, environment, workflow commands, generator instructions and file attributes. Resolve actual Cargo package/workspace membership and targets rather than assuming every directory under crates is a member. Identify the effective formatter configuration for each affected file using the selected tool's documented discovery rules; do not assume a root configuration overrides a nearer one. Record explicit overrides and their authority. If configurations conflict with binding requirements, stop the affected operation and request resolution. Discover non-Rust formatters only from approved repository contracts; do not introduce tools or dependencies merely for uniformity.

## 5. Scope and semantic preservation

Classify each changed file as handwritten source, generated source, fixture, grammar, serialized artifact, configuration, documentation or other owned format. Record approved write paths separately from read/check paths. A repository-wide read-only check may be required even when the write scope is narrow. Never apply repository-wide rewriting as an incidental consequence of a narrow task. Preserve comments, documentation examples, source mapping, copyright notices, literals, macro token meaning, ordering-sensitive constructs, conditional compilation, public interfaces and test assertions. Review import/module reordering for semantic and macro effects. Preserve encoding, line endings and executable bits according to applicable contracts. Do not normalize binary files, signed content, byte-sensitive fixtures or external vendored content without owner approval and required regeneration or signature handling.

## 6. Toolchain and execution procedure

1. Record source revision, dirty-tree state, authorized paths and effective configurations.
2. Record `rustc --version --verbose`, `cargo --version`, `rustfmt --version` and effective toolchain identity where available; record failures separately.
3. Run the actual CI command `cargo fmt --all -- --check` from the appropriate manifest context, with the applicable toolchain. Capture command, working directory, exit status and diagnostics. For another manifest use supported `--manifest-path` options after verifying tool support.
4. If changes are authorized, format only the approved scope. `cargo fmt --all` is a write operation and requires scope covering all files it can change. A direct rustfmt invocation must use the correct edition/configuration and account for module traversal; do not assume one input means one output.
5. Review the full resulting diff, including untracked files and file modes. Stop on unexpected changes; preserve unrelated user edits and revert only attributable unauthorized changes using an approved recovery method.
6. Re-run the applicable check against the resulting candidate. Run semantic verification appropriate to the diff and component contract. Record unresolved failures without weakening checks.

A missing formatter, unavailable toolchain or invalid configuration is blocked verification, not success. Offline operation must use prepared approved tools; do not silently fetch. Check mode must not intentionally rewrite source. Do not promise that invoking Cargo or rustup cannot create caches or fetch tools; use isolation and network policy where required.

## 7. Generated and non-Rust artifacts

Generated parser output MUST remain reproducible from authoritative grammar and generation configuration. Determine whether formatting is part of the approved generation pipeline; if so, record formatter identity and configuration with generator inputs. Never hand-edit generated output to pass formatting where regeneration is required. Verify regeneration and compare required outputs. Preserve external grammar dialects, HDL syntax, quantum circuit semantics, YAML structure, TOML values, Markdown code examples, serialized schema and byte-sensitive data. Use syntax-aware approved formatters only; a Rust formatter is not a universal formatter. Where no approved formatter exists, use documented review and validation, report the coverage gap and seek an owner decision rather than inventing a mandatory tool.

## 8. CI gate and failure semantics

The formatting job MUST retain meaningful exit status. Wrappers, pipes, tolerated failures and unconditional success must not convert a failed required check into a pass. Distinguish formatting differences, parse errors, invalid configuration, tool failures, unavailable inputs, cancellation and scope violations. Use the shared CI outcomes: passed, failed, skipped, cancelled, not executed, inconclusive and not applicable. A skipped required job is not a pass. Record the exact candidate revision and effective configuration. Stale evidence cannot clear a changed candidate. Required failures block the affected gate under approved governance. Do not modify branch protections, workflow conditions, formatter settings or exclusions merely to make a check green.

## 9. Exceptions and migration

A formatting exception must identify exact scope, reason, owner, affected contract, alternative verification and review trigger. Existing supported skip mechanisms may be used only when authorized and necessary, for example a byte-sensitive fixture or generator-owned region. No blanket suppression of parse failures, safety violations or unrelated formatting differences is permitted. Toolchain/configuration upgrades require explicit authorization, impact analysis, representative comparison, compatibility checks and a controlled migration. Keep mechanical reformatting separate from semantic changes where practical; if inseparable, explain and review both. Preserve prior evidence and record rollback inputs. Do not invent a permanent fixed migration interval.

## 10. Safety, portability and resources

Safe Rust applies unchanged to formatted source, generated code and all feature configurations. Formatting must not remove forbid attributes or conceal unsafe code. Treat formatter binaries, plugins, configuration and input as untrusted until verified according to dependency and security policies. Use least privilege and avoid exposing secrets in diffs or logs. Support offline and cross-platform workflows according to actual capabilities; Unix newline policy does not imply Unix-only execution. Tool memory, time, concurrency and output budgets are invocation settings selected from workload and environment. They must not become arbitrary limits on program size, qubits, processors, devices, tensor dimensions or future domains. Resource exhaustion or cancellation is incomplete verification. POCO-REAF semantics and source provenance must survive formatting.

## 11. Evidence and integration contract

Each verification record MUST identify requirement, candidate revision, changed and checked scope, manifest context, toolchain and formatter versions, effective configuration identity, command, environment, exit status, result, diagnostic location, diff review and limitations. For generated content include generator inputs and output comparison. For exceptions include approval and alternative evidence. These are procedural evidence fields, not a new runtime schema. CI consumes the record for gates; Git governance consumes the scope and diff evidence; component owners consume semantic verification; dependency governance reviews formatter additions; failure resolution owns escalation. Documentation-only tasks report documentation checks actually performed, not fabricated rustfmt runs. Preserve evidence without secrets and according to approved retention policy.

## 12. Acceptance criteria

| ID | Required evidence |
|---|---|
| FMT-A01 | Exact candidate revision recorded. |
| FMT-A02 | Applicable AGENTS inspected. |
| FMT-A03 | Manifest membership verified. |
| FMT-A04 | Effective formatter configuration identified. |
| FMT-A05 | Toolchain identity recorded. |
| FMT-A06 | Formatter version recorded. |
| FMT-A07 | CI command reconciled. |
| FMT-A08 | Read and write scopes separated. |
| FMT-A09 | Unrelated edits preserved. |
| FMT-A10 | Check exit status retained. |
| FMT-A11 | Required failures block gate. |
| FMT-A12 | Skipped checks not reported passed. |
| FMT-A13 | No unauthorized configuration changes. |
| FMT-A14 | Semantic diff reviewed. |
| FMT-A15 | Safety attributes preserved. |
| FMT-A16 | Macro and ordering effects reviewed. |
| FMT-A17 | Generated files follow owner pipeline. |
| FMT-A18 | Byte-sensitive fixtures preserved. |
| FMT-A19 | Non-Rust tools approved. |
| FMT-A20 | Offline missing inputs reported. |
| FMT-A21 | Cross-platform newline policy respected. |
| FMT-A22 | Resource limits treated as operational. |
| FMT-A23 | Exceptions scoped and authorized. |
| FMT-A24 | Migration impact and rollback documented. |
| FMT-A25 | Post-change check performed or limitation recorded. |
| FMT-A26 | Semantic verification identified. |
| FMT-A27 | Evidence bound to candidate. |
| FMT-A28 | No unsupported readiness claims. |

## 13. Verification scenarios

| ID | Scenario | Expected outcome |
|---|---|---|
| FMT-V01 | Clean candidate | Check exits successfully and evidence is recorded. |
| FMT-V02 | Formatting difference | Required check fails with actionable diff. |
| FMT-V03 | Parse error | Failure classified separately from style. |
| FMT-V04 | Missing rustfmt | Blocked, not passed. |
| FMT-V05 | Stable differs from configured toolchain | Record identities and escalate discrepancy. |
| FMT-V06 | Nested configuration | Resolve effective configuration per scope. |
| FMT-V07 | Independent crate | Discover manifest rather than assume workspace membership. |
| FMT-V08 | Unrelated dirty file | Preserve existing edits. |
| FMT-V09 | Recursive module rewrite | Detect out-of-scope changes. |
| FMT-V10 | Generated parser drift | Regenerate through approved pipeline. |
| FMT-V11 | Macro-sensitive reorder | Require semantic review. |
| FMT-V12 | Signed fixture | Preserve bytes unless authorized. |
| FMT-V13 | CRLF checkout | Reconcile effective newline and file attributes. |
| FMT-V14 | Unsupported formatter | Record gap and owner decision. |
| FMT-V15 | Offline missing tool | No silent network fetch. |
| FMT-V16 | Cancelled job | Incomplete evidence. |
| FMT-V17 | Masked exit status | Reject false success. |
| FMT-V18 | Stale successful check | Require candidate-specific evidence. |
| FMT-V19 | Formatter upgrade | Review migration and rollback. |
| FMT-V20 | Resource exhaustion | Report incomplete without architectural cap. |
| FMT-V21 | Unsafe attribute removed | Reject change. |
| FMT-V22 | Documentation-only task | Report only actual checks. |

## 14. Completion and handoff

The contributor MUST report inspected files, effective configuration, commands actually executed, changed paths, results, unresolved discrepancies and required follow-up. A reviewer checks scope, semantic preservation and evidence before accepting formatting clearance. The next document, linting.md, owns lint diagnostics and exceptions; it must consume this formatting contract without conflating style and correctness. No source, workflow or configuration change is authorized by this specification alone.

## 15. Limitations and approval

This draft is based on static inspection of AGENTS.md, Cargo.toml, rustfmt.toml, rust-toolchain.toml and ci.yml at the stated revision, and the cumulative CI/CD governance draft. Root .rustfmt.toml was not found. Nested configurations, all source files, file attributes, runner history and branch protection were not exhaustively inspected. No rustfmt, Cargo compilation, regeneration or executable tests were performed. The proposed procedural evidence fields, exception process and migration gates require approval. No existing configuration or constitutional requirement is changed.
