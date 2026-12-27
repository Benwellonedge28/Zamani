#![forbid(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

//! Public API contract tests for Zamani semantic analysis.
//!
//! File:
//!     src/frontend/semantic/tests/api.rs
//!
//! Rust edition:
//!     2021
//!
//! Minimum supported Rust version:
//!     1.97
//!
//! Safety:
//!     Unsafe Rust is prohibited.
//!
//! # Purpose
//!
//! Verify the public semantic-analysis API independently of the concrete
//! type checker, symbol resolver, domain validators, or compiler backend.
//!
//! These tests establish the contract that implementation modules must
//! satisfy before they can be integrated into the native frontend pipeline.
//!
//! # Ownership
//!
//! This file owns only API-level tests and their test doubles.
//!
//! It does not own:
//! - semantic-analysis implementation;
//! - the canonical AST;
//! - semantic configuration definitions;
//! - semantic diagnostic definitions;
//! - the semantic result model;
//! - name resolution or type inference;
//! - effect, capability, resource, or contract checking;
//! - domain-specific semantic rules;
//! - target selection or hardware feasibility;
//! - IR generation or runtime execution.
//!
//! # Integration contract
//!
//! The public API under test is expected to expose:
//!
//! - `api::SemanticService` and `api::analyze`;
//! - `api::SemanticResult<M, D>`;
//! - `api::SemanticStatus`;
//! - `config::SemanticConfig`.
//!
//! The API accepts the analyzer's canonical AST input through an associated
//! type, avoiding a second AST definition and avoiding an assumption that
//! every frontend entry point uses the same concrete AST wrapper.
//!
//! `SemanticConfig` is owned by `config.rs`.
//!
//! Structured semantic diagnostics are owned by the diagnostics subsystem.
//!
//! The semantic program/model is owned by the semantic model subsystem.
//!
//! # Architectural invariants
//!
//! - API tests must not depend on the legacy `crate::semantic` analyzer.
//! - API tests must not construct a competing AST.
//! - API tests must not require a specific processor, accelerator, device,
//!   quantum processor, topology, or execution provider.
//! - Semantic validity must remain separate from target feasibility.
//! - Incomplete or failed analysis must never be reported as valid.
//! - Identical input and configuration must produce equivalent outcomes
//!   for a deterministic analyzer implementation.
//! - Operational budgets must not become language-level hardware limits.
//!
//! # Completion criteria
//!
//! This file is complete when:
//!
//! 1. Every test passes against the canonical semantic API.
//! 2. All result-state transitions have unambiguous contracts.
//! 3. A semantic API implementation can be substituted without changing
//!    these tests merely because its internal architecture changes.
//! 4. The tests do not import implementation-private analyzer modules.
//! 5. The tests compile with the repository's supported Rust toolchain.
//!
//! NOTE:

use crate::frontend::ast::node::node_id::NodeId;
use crate::frontend::ast::node::program::Program;
use crate::frontend::ast::node::source::Span;
use crate::frontend::semantic::api::{
    analyze, SemanticDiagnostic, SemanticModelState, SemanticResult, SemanticService,
    SemanticStatus,
};

// =============================================================================
// Test doubles
// =============================================================================

/// Outcome the mock service is asked to produce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RequestedOutcome {
    /// A complete, valid model.
    Complete,
    /// A complete model with an error diagnostic: analysed, but invalid.
    Invalid,
    Incomplete,
    Aborted,
    Failed,
    /// Options the service rejects before analysis.
    RejectedOptions,
}

/// Test-only options. A real service takes its own semantic configuration.
#[derive(Debug, Clone, Copy)]
struct TestOptions {
    outcome: RequestedOutcome,
}

/// Test-only semantic model. A real service returns the canonical model.
#[derive(Debug, Clone, PartialEq, Eq)]
struct TestModel {
    semantic_identity: &'static str,
    complete: bool,
}

impl SemanticModelState for TestModel {
    fn establishes_completion(&self) -> bool {
        self.complete
    }

    fn establishes_validity(&self) -> bool {
        self.complete
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TestDiagnostic {
    error: bool,
}

impl SemanticDiagnostic for TestDiagnostic {
    fn is_error(&self) -> bool {
        self.error
    }
}

/// Mock service: it performs no analysis, it only proves that callers can
/// drive the public boundary and read every outcome without conflating them.
#[derive(Debug, Default, Clone, Copy)]
struct MockSemanticService;

impl SemanticService for MockSemanticService {
    type Options = TestOptions;
    type Model = TestModel;
    type Diagnostic = TestDiagnostic;
    type Error = String;

    fn validate_options(&self, options: &Self::Options) -> Result<(), Self::Error> {
        if options.outcome == RequestedOutcome::RejectedOptions {
            return Err("options rejected".to_owned());
        }
        Ok(())
    }

    fn analyze_program(
        &self,
        _program: &Program,
        options: &Self::Options,
    ) -> Result<SemanticResult<Self::Model, Self::Diagnostic>, Self::Error> {
        let model = |complete| TestModel {
            semantic_identity: "test-program",
            complete,
        };

        Ok(match options.outcome {
            RequestedOutcome::Complete => SemanticResult::complete(model(true), Vec::new()),
            RequestedOutcome::Invalid => {
                SemanticResult::complete(model(true), vec![TestDiagnostic { error: true }])
            }
            RequestedOutcome::Incomplete => {
                SemanticResult::incomplete(Some(model(false)), Vec::new())
            }
            RequestedOutcome::Aborted => SemanticResult::aborted(None, Vec::new()),
            RequestedOutcome::Failed | RequestedOutcome::RejectedOptions => {
                SemanticResult::failed(None, vec![TestDiagnostic { error: true }])
            }
        })
    }
}

// =============================================================================
// Helpers
// =============================================================================

fn program() -> Program {
    Program::without_metadata(NodeId::default(), Span::default())
}

fn run(outcome: RequestedOutcome) -> SemanticResult<TestModel, TestDiagnostic> {
    analyze(&MockSemanticService, &program(), &TestOptions { outcome })
        .expect("the mock service accepts these options")
}

// =============================================================================
// Result contracts
// =============================================================================

#[test]
fn complete_analysis_is_valid_and_carries_its_model() {
    let result = run(RequestedOutcome::Complete);

    assert_eq!(result.status(), SemanticStatus::Complete);
    assert!(result.is_complete());
    assert!(result.is_valid());
    assert!(!result.has_errors());
    assert_eq!(
        result.model().map(|model| model.semantic_identity),
        Some("test-program")
    );
}

#[test]
fn a_complete_run_with_an_error_diagnostic_is_not_valid() {
    let result = run(RequestedOutcome::Invalid);

    assert_eq!(result.status(), SemanticStatus::Complete);
    assert!(result.has_errors());
    assert!(!result.is_valid());
}

#[test]
fn every_status_is_reported_distinctly() {
    let statuses = [
        run(RequestedOutcome::Complete).status(),
        run(RequestedOutcome::Incomplete).status(),
        run(RequestedOutcome::Aborted).status(),
        run(RequestedOutcome::Failed).status(),
    ];

    assert_eq!(
        statuses,
        [
            SemanticStatus::Complete,
            SemanticStatus::Incomplete,
            SemanticStatus::Aborted,
            SemanticStatus::Failed,
        ]
    );
    assert!(statuses[1..].iter().all(|status| status.is_non_complete()));
}

#[test]
fn only_a_complete_valid_run_is_valid() {
    assert!(run(RequestedOutcome::Complete).is_valid());

    for outcome in [
        RequestedOutcome::Invalid,
        RequestedOutcome::Incomplete,
        RequestedOutcome::Aborted,
        RequestedOutcome::Failed,
    ] {
        assert!(!run(outcome).is_valid(), "{outcome:?} must not be valid");
    }
}

#[test]
fn an_incomplete_model_does_not_establish_validity() {
    let result = run(RequestedOutcome::Incomplete);

    assert!(result.has_model());
    assert!(!result.is_valid());
}

#[test]
fn truncated_diagnostics_prevent_validity() {
    let result: SemanticResult<TestModel, TestDiagnostic> =
        SemanticResult::from_parts_with_diagnostic_completeness(
            SemanticStatus::Complete,
            Some(TestModel {
                semantic_identity: "truncated",
                complete: true,
            }),
            Vec::new(),
            false,
        );

    assert!(!result.diagnostics_complete());
    assert!(!result.is_valid());
}

#[test]
fn rejected_options_surface_as_a_service_error() {
    let error = analyze(
        &MockSemanticService,
        &program(),
        &TestOptions {
            outcome: RequestedOutcome::RejectedOptions,
        },
    )
    .expect_err("rejected options stop analysis");

    assert!(error.to_string().contains("options rejected"));
}

// =============================================================================
// Determinism and isolation
// =============================================================================

#[test]
fn identical_requests_produce_equal_results() {
    assert_eq!(
        run(RequestedOutcome::Complete),
        run(RequestedOutcome::Complete)
    );
}

#[test]
fn the_service_is_reusable_after_a_failed_request() {
    assert_eq!(
        run(RequestedOutcome::Failed).status(),
        SemanticStatus::Failed
    );
    assert!(run(RequestedOutcome::Complete).is_valid());
}

#[test]
fn results_do_not_depend_on_call_order() {
    let before = run(RequestedOutcome::Complete);
    let _ = run(RequestedOutcome::Incomplete);
    let after = run(RequestedOutcome::Complete);

    assert_eq!(before, after);
}

// =============================================================================
// Portable semantic boundary
// =============================================================================

#[test]
fn analysis_takes_no_target_or_hardware_description() {
    // The service sees a canonical program and semantic options only.
    // Whether a target can realize the program is a downstream question.
    let result = run(RequestedOutcome::Complete);

    assert!(result.is_valid());
    assert!(result.diagnostics().is_empty());
}

#[test]
fn diagnostics_are_structured_records() {
    let result = run(RequestedOutcome::Invalid);

    assert_eq!(result.diagnostic_count(), 1);
    assert!(result.diagnostics()[0].is_error());
}
