I recommend replacing the single `CONTRIBUTING.md` file with a comprehensive `CONTRIBUTING/` directory. A directory should not use the `.md` extension.

The root `AGENTS.md` remains the binding engineering constitution, while `CONTRIBUTING/` provides detailed procedures for complying with it.

### Proposed directory structure

```text
Zamani/
├── AGENTS.md
├── CONTRIBUTING/
│   ├── README.md
│   │
│   ├── governance/
│   │   ├── README.md
│   │   ├── authority.md
│   │   ├── authorization.md
│   │   ├── architectural_decisions.md
│   │   ├── conflict_resolution.md
│   │   └── amendments.md
│   │
│   ├── getting_started/
│   │   ├── README.md
│   │   ├── prerequisites.md
│   │   ├── environment_setup.md
│   │   ├── repository_setup.md
│   │   ├── toolchain_setup.md
│   │   └── first_contribution.md
│   │
│   ├── architecture/
│   │   ├── README.md
│   │   ├── architectural_principles.md
│   │   ├── poco_reaf.md
│   │   ├── component_boundaries.md
│   │   ├── dependency_rules.md
│   │   ├── domain_neutrality.md
│   │   ├── extensibility.md
│   │   └── interoperability.md
│   │
│   ├── structure/
│   │   ├── README.md
│   │   ├── repository_structure.md
│   │   ├── crate_structure.md
│   │   ├── component_structure.md
│   │   ├── directory_structure.md
│   │   ├── subdirectory_structure.md
│   │   ├── file_structure.md
│   │   ├── naming_conventions.md
│   │   ├── module_declarations.md
│   │   ├── visibility.md
│   │   └── public_exports.md
│   │
│   ├── design/
│   │   ├── README.md
│   │   ├── master_design.md
│   │   ├── component_design.md
│   │   ├── subsystem_design.md
│   │   ├── file_level_contracts.md
│   │   ├── dependency_graphs.md
│   │   ├── implementation_order.md
│   │   ├── integration_contracts.md
│   │   ├── acceptance_criteria.md
│   │   └── design_review.md
│   │
│   ├── implementation/
│   │   ├── README.md
│   │   ├── safe_rust.md
│   │   ├── independent_files_first.md
│   │   ├── coding_standards.md
│   │   ├── type_system.md
│   │   ├── canonical_identities.md
│   │   ├── traits_and_interfaces.md
│   │   ├── error_handling.md
│   │   ├── configuration.md
│   │   ├── resource_management.md
│   │   ├── no_hardcoded_limits.md
│   │   ├── memory_management.md
│   │   ├── concurrency.md
│   │   ├── cancellation.md
│   │   ├── determinism.md
│   │   ├── serialization.md
│   │   ├── performance.md
│   │   ├── scalability.md
│   │   ├── generated_code.md
│   │   └── prohibited_practices.md
│   │
│   ├── components/
│   │   ├── README.md
│   │   ├── compiler/
│   │   │   ├── README.md
│   │   │   ├── grammar.md
│   │   │   ├── lexer.md
│   │   │   ├── parser.md
│   │   │   ├── ast.md
│   │   │   ├── semantic_analysis.md
│   │   │   ├── zuir.md
│   │   │   ├── optimization.md
│   │   │   ├── backend.md
│   │   │   └── artifact_generation.md
│   │   │
│   │   ├── quantum/
│   │   │   ├── README.md
│   │   │   ├── frontend.md
│   │   │   ├── ir.md
│   │   │   ├── algorithms.md
│   │   │   ├── error_correction.md
│   │   │   ├── zqn.md
│   │   │   ├── hardware.md
│   │   │   ├── optimization.md
│   │   │   ├── routing.md
│   │   │   ├── scheduling.md
│   │   │   ├── resilience.md
│   │   │   ├── simulation.md
│   │   │   ├── benchmarking.md
│   │   │   └── verification.md
│   │   │
│   │   ├── classical/
│   │   │   ├── README.md
│   │   │   ├── computation.md
│   │   │   ├── optimization.md
│   │   │   └── execution.md
│   │   │
│   │   ├── runtime/
│   │   │   ├── README.md
│   │   │   ├── execution.md
│   │   │   ├── memory.md
│   │   │   ├── isolation.md
│   │   │   └── portability.md
│   │   │
│   │   ├── danga/
│   │   │   ├── README.md
│   │   │   ├── architecture.md
│   │   │   ├── package_management.md
│   │   │   ├── dependency_resolution.md
│   │   │   ├── build_orchestration.md
│   │   │   ├── registry.md
│   │   │   ├── caching.md
│   │   │   ├── reproducibility.md
│   │   │   └── publishing.md
│   │   │
│   │   ├── stdlib/
│   │   │   ├── README.md
│   │   │   ├── module_design.md
│   │   │   └── public_contracts.md
│   │   │
│   │   └── tooling/
│   │       ├── README.md
│   │       ├── language_server.md
│   │       ├── debugger.md
│   │       ├── formatter.md
│   │       └── diagnostics.md
│   │
│   ├── security/
│   │   ├── README.md
│   │   ├── threat_modeling.md
│   │   ├── capability_security.md
│   │   ├── input_validation.md
│   │   ├── cryptography.md
│   │   ├── dependency_security.md
│   │   ├── supply_chain_security.md
│   │   ├── secrets_management.md
│   │   ├── privacy.md
│   │   ├── sovereignty.md
│   │   ├── unsafe_code_exceptions.md
│   │   └── vulnerability_reporting.md
│   │
│   ├── verification/
│   │   ├── README.md
│   │   ├── formal_verification.md
│   │   ├── invariants.md
│   │   ├── semantic_equivalence.md
│   │   ├── mathematical_correctness.md
│   │   ├── proof_requirements.md
│   │   └── verification_evidence.md
│   │
│   ├── testing/
│   │   ├── README.md
│   │   ├── unit_testing.md
│   │   ├── integration_testing.md
│   │   ├── end_to_end_testing.md
│   │   ├── regression_testing.md
│   │   ├── property_based_testing.md
│   │   ├── fuzz_testing.md
│   │   ├── security_testing.md
│   │   ├── resource_testing.md
│   │   ├── compatibility_testing.md
│   │   ├── concurrency_testing.md
│   │   ├── mathematical_testing.md
│   │   ├── test_fixtures.md
│   │   └── test_coverage.md
│   │
│   ├── benchmarking/
│   │   ├── README.md
│   │   ├── methodology.md
│   │   ├── reproducibility.md
│   │   ├── statistical_analysis.md
│   │   └── performance_regressions.md
│   │
│   ├── documentation/
│   │   ├── README.md
│   │   ├── documentation_standards.md
│   │   ├── design_documents.md
│   │   ├── documentation_only_tasks.md
│   │   ├── source_documentation.md
│   │   ├── api_documentation.md
│   │   ├── examples.md
│   │   └── documentation_review.md
│   │
│   ├── compatibility/
│   │   ├── README.md
│   │   ├── api_stability.md
│   │   ├── backward_compatibility.md
│   │   ├── forward_compatibility.md
│   │   ├── platform_compatibility.md
│   │   ├── format_versioning.md
│   │   ├── migration.md
│   │   └── deprecation.md
│   │
│   ├── dependencies/
│   │   ├── README.md
│   │   ├── dependency_selection.md
│   │   ├── dependency_review.md
│   │   ├── cargo_manifests.md
│   │   ├── feature_management.md
│   │   ├── lockfiles.md
│   │   └── licensing.md
│   │
│   ├── ci_cd/
│   │   ├── README.md
│   │   ├── formatting.md
│   │   ├── linting.md
│   │   ├── compilation.md
│   │   ├── testing.md
│   │   ├── security_checks.md
│   │   ├── feature_matrix.md
│   │   ├── docker.md
│   │   ├── release_pipeline.md
│   │   └── failure_resolution.md
│   │
│   ├── git/
│   │   ├── README.md
│   │   ├── branch_management.md
│   │   ├── commit_standards.md
│   │   ├── pull_requests.md
│   │   ├── batch_management.md
│   │   ├── code_review.md
│   │   ├── merge_requirements.md
│   │   └── repository_integrity.md
│   │
│   ├── agents/
│   │   ├── README.md
│   │   ├── instruction_resolution.md
│   │   ├── repository_inspection.md
│   │   ├── task_authorization.md
│   │   ├── execution_workflow.md
│   │   ├── context_management.md
│   │   ├── file_by_file_execution.md
│   │   ├── repository_manager.md
│   │   ├── evidence_requirements.md
│   │   ├── prohibited_actions.md
│   │   └── completion_reporting.md
│   │
│   ├── quality/
│   │   ├── README.md
│   │   ├── design_readiness.md
│   │   ├── implementation_readiness.md
│   │   ├── file_completion.md
│   │   ├── component_completion.md
│   │   ├── production_readiness.md
│   │   ├── technical_debt.md
│   │   └── quality_gates.md
│   │
│   ├── maintenance/
│   │   ├── README.md
│   │   ├── bug_reporting.md
│   │   ├── bug_resolution.md
│   │   ├── refactoring.md
│   │   ├── migration.md
│   │   ├── incident_response.md
│   │   └── long_term_maintenance.md
│   │
│   ├── templates/
│   │   ├── README.md
│   │   ├── component_design.md
│   │   ├── file_specification.md
│   │   ├── architectural_decision.md
│   │   ├── integration_contract.md
│   │   ├── security_review.md
│   │   ├── test_plan.md
│   │   ├── benchmark_report.md
│   │   ├── pull_request.md
│   │   ├── implementation_report.md
│   │   └── production_readiness_report.md
│   │
│   └── checklists/
│       ├── README.md
│       ├── before_starting.md
│       ├── before_designing.md
│       ├── before_implementation.md
│       ├── before_integration.md
│       ├── before_committing.md
│       ├── before_pull_request.md
│       ├── before_merging.md
│       └── before_release.md
│
├── CODE_OF_CONDUCT.md
├── README.md
├── Cargo.toml
├── src/
└── crates/
```

### Separation of authority

| Location                   | Responsibility                                             |
| -------------------------- | ---------------------------------------------------------- |
| AGENTS.md                  | Mandatory universal engineering constitution               |
| CONTRIBUTING/              | Detailed engineering procedures and contribution standards |
| Nested AGENTS.md           | Component-specific mandatory instructions                  |
| Component design documents | Architectural and implementation specifications            |
| File-level specifications  | Exact implementation contracts                             |
| Tests                      | Executable verification                                    |
| CI/CD                      | Automated enforcement                                      |

### How everything works together

### Mandatory rules for `CONTRIBUTING/`

* Every document must be comprehensive and actionable.

* Every subdirectory must have a `README.md` explaining its responsibilities.

* Documents must not contradict or weaken `AGENTS.md`.

* Existing contribution requirements must be preserved during migration.

* Component-specific procedures must reference authoritative component specifications rather than duplicate them.

* Every new component must inherit the contribution requirements.

* Documents must be written individually before integration.

* Empty placeholder documents must not be accepted as completed work.

* No arbitrary hardcoded architectural limits.

* Every requirement must have an identifiable enforcement or verification mechanism.

### GitHub compatibility

I recommend retaining a small root `CONTRIBUTING.md` as a navigation entry point so GitHub can continue automatically presenting contribution guidelines to contributors.

Its content would be:

# Contributing to Zamani

All contributions to Zamani are governed by the repository-wide engineering constitution and comprehensive contribution standards.

## Mandatory reading

- [Engineering Constitution](AGENTS.md)
- [Contribution Standards](CONTRIBUTING/README.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)

The `CONTRIBUTING/` directory contains the authoritative engineering procedures, development workflows, implementation standards, documentation requirements, verification requirements and contribution templates.

All human developers, AI agents and automated contributors MUST comply with these requirements.

No contribution may weaken the engineering constitution, bypass verification or exceed its authorized scope.

Before beginning any work, read the applicable instructions and component specifications.

This structure is proposed, not yet implemented or fully reconciled against every existing Zamani component. No GitHub files have been changed.

The objective is to make `CONTRIBUTING/` Zamani's complete engineering handbook, while keeping `AGENTS.md` as its constitution.
