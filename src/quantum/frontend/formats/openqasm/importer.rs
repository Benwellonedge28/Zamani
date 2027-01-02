//! Zamani Quantum Frontend — `OpenQASM` importer.
//!
//! Production import boundary for `OpenQASM` 3.x.
//!
//! # Pipeline
//!
//! ```text
//! untrusted bytes
//!      |
//!      v
//! ImportInput
//!      |
//!      v
//! UTF-8 validation
//!      |
//!      v
//! OpenQASM lexer/parser
//!      |
//!      v
//! OpenQASM AST
//!      |
//!      v
//! OpenQASM semantic validation
//!      |
//!      v
//! deterministic lowering
//!      |
//!      v
//! canonical QuantumCircuit
//!      |
//!      v
//! ImportOutput::try_new()
//!      |
//!      v
//! canonical IR validation
//! ```
//!
//! # Security boundary
//!
//! This module never:
//!
//! - executes `OpenQASM`;
//! - executes `extern` declarations;
//! - executes calibration code;
//! - accesses the filesystem;
//! - accesses the network;
//! - spawns processes;
//! - accesses quantum hardware;
//! - performs hardware mapping;
//! - performs routing;
//! - performs scheduling;
//! - performs optimization;
//! - silently discards unsupported semantics.
//!
//! `OpenQASM` `include` is accepted only when it refers to the explicitly
//! supported standard-library include. Arbitrary include resolution belongs
//! to a higher-level resolver and is deliberately outside this importer.
//!
//! # Lowering policy
//!
//! The current canonical Quantum IR directly supports a subset of `OpenQASM`.
//! This importer therefore lowers only constructs for which the canonical IR
//! has an unambiguous representation.
//!
//! Unsupported constructs are rejected explicitly rather than being silently
//! erased.
//!
//! # Source locations
//!
//! Source locations are owned by the generic frontend `SourceMap` and the
//! `OpenQASM` AST. This file never creates a second source-location model.
//!
//! # Rust compatibility
//!
//! Rust 1.97 / 1.97.1.
//! Rust 2021.
//! Stable Rust only.
//!
//! No additional dependencies.

use std::collections::{BTreeMap, HashMap};
use std::convert::TryFrom;

use crate::quantum::frontend::core::diagnostics::{
    DiagnosticBag, DiagnosticBuilder, DiagnosticCode, DiagnosticSeverity,
};
use crate::quantum::frontend::core::errors::{
    FrontendError, FrontendErrorCode, FrontendErrorKind, FrontendResult,
};
use crate::quantum::frontend::core::limits::{FrontendLimitKind, FrontendLimits};
use crate::quantum::frontend::format::{FormatId, FormatVersion};
use crate::quantum::frontend::importer::{FormatImporter, ImportInput, ImportOutput, ImportResult};

use crate::quantum::ir::{
    Gate, GateKind, Parameter, ParameterExpression, QuantumCircuit, QuantumIrLimits, QubitId,
};

use super::ast::{
    BinaryOperator, ClassicalDeclaration, ConstDeclaration, Designator, Expression, GateCall,
    GateOperand, IndexExpression, MeasureExpression, Program, QuantumDeclaration, QuantumType,
    ScalarType, Statement,
};
use super::lexer::{LexerConfig, LexerLimits};
use super::parser::{
    OpenQasmParser, ParseErrorKind, ParserConfig, ParserLimits, SAFE_MAX_RECURSION_DEPTH,
};
use super::stdgates::{lookup as lookup_standard_gate, STANDARD_LIBRARY_INCLUDE};
use super::validation::{
    builtin_constant, validate_program_with_config, ValidationConfig, ValidationError,
    ValidationErrorCode,
};

/// Production `OpenQASM` importer.
///
/// The importer contains no mutable execution state and can safely be shared
/// between threads.
#[derive(Clone, Debug)]
pub struct OpenQasmImporter {
    version: FormatVersion,
    validation: ValidationConfig,
}

impl Default for OpenQasmImporter {
    fn default() -> Self {
        Self::production()
    }
}

impl OpenQasmImporter {
    /// Creates the production `OpenQASM` 3.1 importer.
    #[must_use]
    pub const fn production() -> Self {
        Self {
            version: FormatVersion::new(3, 1, 0),
            validation: ValidationConfig::production(),
        }
    }

    /// Creates an importer with an explicit `OpenQASM` version and validation
    /// policy.
    #[must_use]
    pub const fn new(version: FormatVersion, validation: ValidationConfig) -> Self {
        Self {
            version,
            validation,
        }
    }

    /// Returns the configured `OpenQASM` version.
    #[must_use]
    pub const fn configured_version(&self) -> FormatVersion {
        self.version
    }

    /// Returns the validation policy.
    #[must_use]
    pub const fn validation_config(&self) -> ValidationConfig {
        self.validation
    }

    /// Parses and validates an already UTF-8-decoded `OpenQASM` source.
    ///
    /// This helper deliberately accepts an `ImportInput` rather than
    /// manufacturing a `SourceMap`. The generic import contract requires the
    /// source map to contain the exact source represented by `source_id`.
    ///
    /// # Errors
    ///
    /// Returns an error when the input violates this function's preconditions.
    pub fn import_utf8(&self, input: ImportInput) -> ImportResult {
        self.import(input)
    }

    #[allow(
        clippy::unused_self,
        reason = "kept as a method so callers use one consistent API"
    )]
    fn parse(
        &self,
        source: &str,
        source_id: crate::quantum::frontend::core::source::SourceId,
        limits: &FrontendLimits,
    ) -> FrontendResult<Program> {
        let parser_limits = parser_limits_from_frontend(limits)?;

        let parser_config = ParserConfig {
            source_id,
            limits: parser_limits,
        };

        let lexer_config = lexer_config_from_frontend(limits)?;

        OpenQasmParser::parse_with_lexer(source, parser_config, lexer_config).map_err(|error| {
            if error.kind().is_limit() {
                // Every exhausted limit shares the frontend's stable code; the
                // OpenQASM-specific code stays available as context.
                return FrontendError::with_code(
                    FrontendErrorKind::LimitExceeded,
                    FrontendErrorCode::LIMIT_EXCEEDED,
                    error.to_string(),
                )
                .context("format", "OpenQASM")
                .context("stage", "parser")
                .context("format_code", error.code());
            }

            let kind = if error.kind() == ParseErrorKind::UnsupportedVersion {
                FrontendErrorKind::Unsupported
            } else {
                FrontendErrorKind::Syntax
            };

            FrontendError::with_code(
                kind,
                FrontendErrorCode::new(error.code()),
                error.to_string(),
            )
            .context("format", "OpenQASM")
            .context("stage", "parser")
        })
    }

    fn check_version(&self, program: &Program) -> FrontendResult<()> {
        // Read the declared numbers, not the recognised version: a declared
        // but unknown version (2.0, 3.2) is unsupported, not missing.
        let version = program.version_declaration().ok_or_else(|| {
            FrontendError::with_code(
                FrontendErrorKind::Semantic,
                FrontendErrorCode::new("QASM-V002"),
                "OpenQASM version declaration is required",
            )
            .context("format", "OpenQASM")
        })?;

        let source_version =
            FormatVersion::major_minor(u32::from(version.major()), u32::from(version.minor()));

        if source_version.major() != 3 {
            return Err(FrontendError::with_code(
                FrontendErrorKind::Unsupported,
                FrontendErrorCode::new("QASM-V001"),
                format!(
                    "OpenQASM major version {} is not supported; \
                         this importer supports OpenQASM 3.x",
                    version.major()
                ),
            )
            .context("format", "OpenQASM")
            .context("requested_version", source_version.to_string())
            .context("supported_version", self.version.to_string()));
        }

        if source_version.is_newer_than(self.version) {
            return Err(FrontendError::with_code(
                FrontendErrorKind::Unsupported,
                FrontendErrorCode::new("QASM-V001"),
                format!(
                    "OpenQASM version {}.{} is newer than \
                         the configured importer version {}",
                    version.major(),
                    version.minor(),
                    self.version,
                ),
            )
            .context("format", "OpenQASM")
            .context("requested_version", source_version.to_string())
            .context("supported_version", self.version.to_string()));
        }

        Ok(())
    }

    fn validate(
        &self,
        program: &Program,
        limits: &FrontendLimits,
    ) -> FrontendResult<DiagnosticBag> {
        let result = validate_program_with_config(program, limits, self.validation);

        let max_diagnostics = usize_from_u64(limits.max_diagnostics(), "max_diagnostics")?;

        let mut diagnostics = DiagnosticBag::with_max_diagnostics(max_diagnostics);

        if result.is_valid() {
            return Ok(diagnostics);
        }

        /*
         * Validation errors are fatal. We still construct the complete
         * bounded diagnostic bag first so callers get deterministic,
         * structured information rather than only the first textual error.
         */
        for error in result.errors() {
            push_validation_diagnostic(&mut diagnostics, error)?;
        }

        let first = result.errors().first().ok_or_else(|| {
            FrontendError::internal(
                "OpenQASM validator reported an invalid result \
                     without a semantic error",
            )
        })?;

        let kind = validation_error_kind(first.code());

        let code = if kind == FrontendErrorKind::LimitExceeded {
            FrontendErrorCode::LIMIT_EXCEEDED
        } else {
            FrontendErrorCode::new(first.code().as_str())
        };

        Err(FrontendError::with_code(kind, code, first.message())
            .context("format", "OpenQASM")
            .context("stage", "semantic-validation")
            .context("diagnostic_count", result.errors().len().to_string()))
    }

    #[allow(
        clippy::unused_self,
        reason = "kept as a method so callers use one consistent API"
    )]
    fn lower(&self, program: &Program, limits: &FrontendLimits) -> FrontendResult<QuantumCircuit> {
        OpenQasmLowerer::new(program, limits)?.lower()
    }
}

impl FormatImporter for OpenQasmImporter {
    fn format(&self) -> FormatId {
        FormatId::new("openqasm").expect(
            "the built-in OpenQASM format identifier \
                 must satisfy FormatId invariants",
        )
    }

    fn version(&self) -> FormatVersion {
        self.version
    }

    fn import(&self, input: ImportInput) -> ImportResult {
        let limits = input.config().limits();

        /*
         * OpenQASM source is UTF-8. Decode before invoking the parser so the
         * parser never receives malformed text and cannot accidentally
         * interpret replacement characters as source.
         */
        let source = std::str::from_utf8(input.source()).map_err(|error| {
            FrontendError::with_code(
                FrontendErrorKind::Lexical,
                FrontendErrorCode::new("QASM-P020"),
                format!("OpenQASM source must be valid UTF-8: {error}"),
            )
            .context("format", "OpenQASM")
            .context("stage", "source-decoding")
        })?;

        let program = self.parse(source, input.source_id(), limits)?;

        self.check_version(&program)?;

        /*
         * Validation must complete before lowering. This prevents malformed
         * semantic constructs from reaching canonical IR construction.
         */
        let diagnostics = self.validate(&program, limits)?;

        let circuit = self.lower(&program, limits)?;

        /*
         * ImportOutput::try_new is the final generic frontend boundary. It
         * validates the canonical IR again and therefore protects the public
         * success invariant even if lowering later changes.
         */
        ImportOutput::try_new(circuit, self.format(), self.version(), diagnostics)
    }
}

// =============================================================================
// Lowering
// =============================================================================

struct OpenQasmLowerer<'a> {
    program: &'a Program,
    frontend_limits: &'a FrontendLimits,

    quantum_registers: BTreeMap<String, RegisterRange>,

    classical_registers: BTreeMap<String, RegisterRange>,

    constants: HashMap<String, f64>,

    next_qubit: usize,
    next_classical_bit: usize,

    operations: Vec<Gate>,
}

#[derive(Clone, Copy, Debug)]
struct RegisterRange {
    base: usize,
    len: usize,
}

impl RegisterRange {
    fn checked_end(self) -> FrontendResult<usize> {
        self.base
            .checked_add(self.len)
            .ok_or_else(|| FrontendError::internal("OpenQASM register offset overflowed"))
    }

    fn index(self, index: usize) -> FrontendResult<usize> {
        if index >= self.len {
            return Err(FrontendError::with_code(
                FrontendErrorKind::Lowering,
                FrontendErrorCode::new("QASM-L001"),
                format!(
                    "register index {} is outside \
                         register length {}",
                    index, self.len,
                ),
            )
            .context("stage", "lowering"));
        }

        self.base
            .checked_add(index)
            .ok_or_else(|| FrontendError::internal("OpenQASM register index overflowed"))
    }
}

impl<'a> OpenQasmLowerer<'a> {
    #[allow(
        clippy::unnecessary_wraps,
        reason = "keeps the same fallible signature as its sibling functions"
    )]
    fn new(program: &'a Program, frontend_limits: &'a FrontendLimits) -> FrontendResult<Self> {
        Ok(Self {
            program,
            frontend_limits,

            quantum_registers: BTreeMap::new(),
            classical_registers: BTreeMap::new(),

            constants: HashMap::new(),

            next_qubit: 0,
            next_classical_bit: 0,

            operations: Vec::new(),
        })
    }

    fn lower(mut self) -> FrontendResult<QuantumCircuit> {
        self.collect_declarations()?;
        self.lower_statements()?;

        let ir_limits = QuantumIrLimits::production();

        ir_limits
            .check_qubits(self.next_qubit)
            .map_err(|error| FrontendError::from(error).context("format", "OpenQASM"))?;

        ir_limits
            .check_classical_bits(self.next_classical_bit)
            .map_err(|error| FrontendError::from(error).context("format", "OpenQASM"))?;

        build_circuit(
            self.next_qubit,
            self.next_classical_bit,
            self.operations,
            &ir_limits,
        )
        .map_err(|error| {
            FrontendError::lowering(format!(
                "canonical Quantum IR rejected \
                 OpenQASM import: {error}"
            ))
            .context("format", "OpenQASM")
            .context("stage", "lowering")
        })
    }

    fn collect_declarations(&mut self) -> FrontendResult<()> {
        for statement in self.program.statements() {
            match statement {
                Statement::QuantumDeclaration(declaration) => {
                    self.collect_quantum_declaration(declaration)?;
                }

                Statement::ClassicalDeclaration(declaration) => {
                    self.collect_classical_declaration(declaration)?;
                }

                Statement::ConstDeclaration(declaration) => {
                    self.collect_constant(declaration)?;
                }

                Statement::Include(include) if include.path() != STANDARD_LIBRARY_INCLUDE => {
                    return Err(FrontendError::unsupported(format!(
                        "OpenQASM include `{}` \
                                     requires an explicit \
                                     include resolver",
                        include.path(),
                    ))
                    .context("format", "OpenQASM")
                    .context("stage", "lowering"));
                }

                /*
                 * Declarations handled in later phases or intentionally
                 * unsupported constructs are not lowered here.
                 */
                _ => {}
            }
        }

        Ok(())
    }

    fn collect_quantum_declaration(
        &mut self,
        declaration: &QuantumDeclaration,
    ) -> FrontendResult<()> {
        let length = match declaration.ty() {
            QuantumType::Qubit(size) | QuantumType::QReg(size) => match size {
                Some(expression) => self.eval_size_expression(expression)?,
                None => 1,
            },
        };

        self.check_register_size(length)?;

        let base = self.next_qubit;

        let end = base.checked_add(length).ok_or_else(|| {
            FrontendError::internal(
                "logical qubit register \
                         allocation overflowed",
            )
        })?;

        self.next_qubit = end;

        self.quantum_registers.insert(
            declaration.name().as_str().to_owned(),
            RegisterRange { base, len: length },
        );

        Ok(())
    }

    fn collect_classical_declaration(
        &mut self,
        declaration: &ClassicalDeclaration,
    ) -> FrontendResult<()> {
        match declaration.ty() {
            ScalarType::Bit(size) => {
                let length = match size {
                    Some(expression) => self.eval_size_expression(expression)?,
                    None => 1,
                };

                self.check_register_size(length)?;

                let base = self.next_classical_bit;

                let end = base.checked_add(length).ok_or_else(|| {
                    FrontendError::internal(
                        "classical register \
                                 allocation overflowed",
                    )
                })?;

                self.next_classical_bit = end;

                self.classical_registers.insert(
                    declaration.name().as_str().to_owned(),
                    RegisterRange { base, len: length },
                );
            }

            _ => {
                return Err(FrontendError::unsupported(format!(
                    "classical type `{:?}` has no canonical Quantum IR \
                     declaration representation",
                    declaration.ty(),
                ))
                .context("format", "OpenQASM")
                .context("stage", "lowering"));
            }
        }

        Ok(())
    }

    fn collect_constant(&mut self, declaration: &ConstDeclaration) -> FrontendResult<()> {
        let value = self.eval_numeric_expression(declaration.initializer())?;

        self.constants
            .insert(declaration.name().as_str().to_owned(), value);

        Ok(())
    }

    fn lower_statements(&mut self) -> FrontendResult<()> {
        for statement in self.program.statements() {
            match statement {
                // Declarations were registered in the first pass.
                Statement::Include(_)
                | Statement::ConstDeclaration(_)
                | Statement::QuantumDeclaration(_)
                | Statement::ClassicalDeclaration(_) => {}

                Statement::GateCall(call) => {
                    self.lower_gate_call(call)?;
                }

                Statement::MeasureAssignment(assignment) => {
                    self.lower_measurement_assignment(
                        assignment.source(),
                        assignment.destination(),
                    )?;
                }

                Statement::Reset(reset) => {
                    self.lower_reset(reset.operands())?;
                }

                Statement::Barrier(barrier) => {
                    self.lower_barrier(barrier.operands())?;
                }

                statement => {
                    return Err(FrontendError::unsupported(format!(
                        "OpenQASM statement `{}` \
                                 is not representable by \
                                 the current canonical \
                                 Quantum IR",
                        statement_name(statement),
                    ))
                    .context("format", "OpenQASM")
                    .context("stage", "lowering"));
                }
            }
        }

        Ok(())
    }

    fn lower_gate_call(&mut self, call: &GateCall) -> FrontendResult<()> {
        if !call.modifiers().is_empty() {
            return Err(FrontendError::unsupported(format!(
                "gate modifiers on `{}` are not \
                         currently representable by the \
                         canonical Quantum IR",
                call.name(),
            ))
            .context("format", "OpenQASM")
            .context("stage", "lowering"));
        }

        let standard_gate = lookup_standard_gate(call.name().as_str()).ok_or_else(|| {
            FrontendError::unsupported(format!(
                "OpenQASM gate `{}` is not available \
                         in the standard-gate catalogue",
                call.name(),
            ))
            .context("format", "OpenQASM")
            .context("stage", "lowering")
        })?;

        let kind = standard_gate.gate_kind().ok_or_else(|| {
            FrontendError::unsupported(format!(
                "OpenQASM gate `{}` has no direct \
                             canonical Quantum IR representation",
                call.name(),
            ))
            .context("format", "OpenQASM")
            .context("stage", "lowering")
        })?;

        let parameters = self.lower_parameters(call.parameters())?;

        let operands = self.lower_gate_operands(call.operands(), standard_gate.qubit_count())?;

        for expanded in operands {
            let gate =
                Gate::new(kind, expanded, parameters.clone(), None, None).map_err(|error| {
                    FrontendError::lowering(format!(
                        "failed to construct canonical \
                             gate for OpenQASM `{}`: {error}",
                        call.name(),
                    ))
                })?;

            self.push_gate(gate)?;
        }

        Ok(())
    }

    fn lower_parameters(&self, expressions: &[Expression]) -> FrontendResult<Vec<Parameter>> {
        let mut parameters = Vec::with_capacity(expressions.len());

        for expression in expressions {
            parameters.push(self.lower_parameter(expression)?);
        }

        Ok(parameters)
    }

    fn lower_parameter(&self, expression: &Expression) -> FrontendResult<Parameter> {
        if let Ok(value) = self.eval_numeric_expression(expression) {
            return Parameter::constant(value).map_err(|error| {
                FrontendError::lowering(format!(
                    "invalid OpenQASM numeric \
                             parameter: {error}"
                ))
            });
        }

        self.expression_to_parameter(expression)
    }

    /// Resolves a bare name used as a gate parameter: a declared constant,
    /// a language constant (`pi`, `tau`, `euler`), or a symbolic parameter.
    #[allow(
        clippy::option_if_let_else,
        reason = "the branches read more clearly as an if let"
    )]
    fn named_parameter(&self, name: &str) -> FrontendResult<Parameter> {
        let value = self
            .constants
            .get(name)
            .copied()
            .or_else(|| builtin_constant(name));

        match value {
            Some(value) => Parameter::constant(value),
            None => Parameter::symbol(name),
        }
        .map_err(|error| FrontendError::lowering(error.to_string()))
    }

    fn expression_to_parameter(&self, expression: &Expression) -> FrontendResult<Parameter> {
        match expression {
            Expression::BoolLiteral { .. } => Err(FrontendError::unsupported(
                "boolean expression cannot be used \
                     as a quantum gate parameter",
            )),

            Expression::IntegerLiteral { value, .. } => {
                let numeric = parse_integer_literal(value)?;

                Parameter::constant(numeric)
                    .map_err(|error| FrontendError::lowering(error.to_string()))
            }

            Expression::FloatLiteral { value, .. } => {
                let numeric = value.raw().parse::<f64>().map_err(|error| {
                    FrontendError::lowering(format!(
                        "invalid OpenQASM \
                                     floating-point parameter: \
                                     {error}"
                    ))
                })?;

                checked_finite(numeric)?;

                Parameter::constant(numeric)
                    .map_err(|error| FrontendError::lowering(error.to_string()))
            }

            Expression::Identifier(identifier) => self.named_parameter(identifier.as_str()),

            Expression::Designator(designator) if designator.index().is_none() => {
                self.named_parameter(designator.name().as_str())
            }

            Expression::Unary {
                operator, operand, ..
            } => {
                let value = self.expression_to_parameter(operand)?;

                match operator {
                    crate::quantum::frontend::formats::openqasm::ast::UnaryOperator::Plus => {
                        Ok(value)
                    }

                    crate::quantum::frontend::formats::openqasm::ast::UnaryOperator::Minus => {
                        Parameter::expression(ParameterExpression::Negate(Box::new(
                            value.into_expression(),
                        )))
                        .map_err(|error| FrontendError::lowering(error.to_string()))
                    }

                    _ => Err(FrontendError::unsupported(
                        "logical or bitwise unary \
                             operator cannot be used as a \
                             canonical quantum parameter",
                    )),
                }
            }

            Expression::Binary {
                left,
                operator,
                right,
                ..
            } => {
                let lhs = self.expression_to_parameter(left)?;

                let rhs = self.expression_to_parameter(right)?;

                let expression = match operator {
                    BinaryOperator::Add => ParameterExpression::Add(
                        Box::new(lhs.into_expression()),
                        Box::new(rhs.into_expression()),
                    ),

                    BinaryOperator::Subtract => ParameterExpression::Subtract(
                        Box::new(lhs.into_expression()),
                        Box::new(rhs.into_expression()),
                    ),

                    BinaryOperator::Multiply => ParameterExpression::Multiply(
                        Box::new(lhs.into_expression()),
                        Box::new(rhs.into_expression()),
                    ),

                    BinaryOperator::Divide => ParameterExpression::Divide(
                        Box::new(lhs.into_expression()),
                        Box::new(rhs.into_expression()),
                    ),

                    _ => {
                        return Err(FrontendError::unsupported(
                            "comparison, logical, bitwise, \
                                     or unsupported power expression \
                                     cannot be represented as a \
                                     canonical quantum parameter",
                        ));
                    }
                };

                Parameter::expression(expression)
                    .map_err(|error| FrontendError::lowering(error.to_string()))
            }

            Expression::Parenthesized { expression, .. } => {
                self.expression_to_parameter(expression)
            }

            Expression::FunctionCall { name, .. } => Err(FrontendError::unsupported(format!(
                "OpenQASM parameter function `{name}` \
                             is not currently representable by \
                             the canonical Quantum IR parameter \
                             expression",
            ))),

            _ => Err(FrontendError::unsupported(
                "OpenQASM expression cannot be represented \
                     as a canonical quantum parameter",
            )),
        }
    }

    fn lower_gate_operands(
        &self,
        operands: &[GateOperand],
        expected: usize,
    ) -> FrontendResult<Vec<Vec<QubitId>>> {
        if operands.len() != expected {
            return Err(FrontendError::with_code(
                FrontendErrorKind::Lowering,
                FrontendErrorCode::new("QASM-G001"),
                format!(
                    "gate requires {} operands, \
                         received {}",
                    expected,
                    operands.len(),
                ),
            )
            .context("stage", "lowering"));
        }

        let mut expanded = Vec::with_capacity(expected);

        for operand in operands {
            expanded.push(self.expand_quantum_operand(operand)?);
        }

        let broadcast_len = expanded.iter().map(Vec::len).max().unwrap_or(0);

        if broadcast_len == 0 {
            return Err(FrontendError::lowering(
                "OpenQASM gate operand expansion \
                     produced no qubits",
            ));
        }

        for values in &expanded {
            if values.len() != 1 && values.len() != broadcast_len {
                return Err(FrontendError::with_code(
                    FrontendErrorKind::Lowering,
                    FrontendErrorCode::new("QASM-Q004"),
                    "OpenQASM register operands have \
                         incompatible broadcast lengths",
                ));
            }
        }

        let mut result = Vec::with_capacity(broadcast_len);

        for index in 0..broadcast_len {
            let mut gate_operands = Vec::with_capacity(expected);

            for values in &expanded {
                gate_operands.push(if values.len() == 1 {
                    values[0]
                } else {
                    values[index]
                });
            }

            result.push(gate_operands);
        }

        Ok(result)
    }

    fn expand_quantum_operand(&self, operand: &GateOperand) -> FrontendResult<Vec<QubitId>> {
        match operand {
            GateOperand::Physical(physical) => Err(FrontendError::unsupported(format!(
                "physical qubit ${} cannot be lowered \
                             into hardware-independent logical Quantum IR",
                physical.index(),
            ))),

            GateOperand::Alias(alias) => Err(FrontendError::unsupported(format!(
                "OpenQASM alias `{alias}` is not currently \
                             representable by the canonical Quantum IR",
            ))),

            GateOperand::Designator(designator) => self.expand_quantum_designator(designator),
        }
    }

    fn expand_quantum_designator(&self, designator: &Designator) -> FrontendResult<Vec<QubitId>> {
        let register = self
            .quantum_registers
            .get(designator.name().as_str())
            .ok_or_else(|| {
                FrontendError::with_code(
                    FrontendErrorKind::Lowering,
                    FrontendErrorCode::new("QASM-Q001"),
                    format!("quantum register `{}` is not declared", designator.name()),
                )
            })?;

        match designator.index() {
            None => {
                let end = register.checked_end()?;

                let mut result = Vec::with_capacity(register.len);

                for index in register.base..end {
                    result.push(QubitId::new(index));
                }

                Ok(result)
            }

            Some(index) => Ok(self
                .register_positions(*register, index)?
                .into_iter()
                .map(QubitId::new)
                .collect()),
        }
    }

    fn lower_measurement_assignment(
        &mut self,
        source: &MeasureExpression,
        destination: &Designator,
    ) -> FrontendResult<()> {
        let source_qubits = self.expand_quantum_designator(source.operand())?;

        let destination_bits = self.expand_classical_designator(destination)?;

        if source_qubits.len() != destination_bits.len() {
            return Err(FrontendError::with_code(
                FrontendErrorKind::Lowering,
                FrontendErrorCode::new("QASM-M003"),
                "measurement source and destination \
                     registers must have equal length",
            ));
        }

        for (qubit, classical_bit) in source_qubits.into_iter().zip(destination_bits) {
            let gate = Gate::measure_to(qubit, classical_bit).map_err(|error| {
                FrontendError::lowering(format!(
                    "failed to construct canonical \
                             measurement: {error}"
                ))
            })?;

            self.push_gate(gate)?;
        }

        Ok(())
    }

    fn expand_classical_designator(&self, designator: &Designator) -> FrontendResult<Vec<usize>> {
        let register = self
            .classical_registers
            .get(designator.name().as_str())
            .ok_or_else(|| {
                FrontendError::with_code(
                    FrontendErrorKind::Lowering,
                    FrontendErrorCode::new("QASM-M003"),
                    format!("classical register `{}` is not declared", designator.name()),
                )
            })?;

        match designator.index() {
            None => {
                let end = register.checked_end()?;

                Ok((register.base..end).collect())
            }

            Some(index) => self.register_positions(*register, index),
        }
    }

    fn lower_reset(&mut self, operands: &[GateOperand]) -> FrontendResult<()> {
        for operand in operands {
            let qubits = self.expand_quantum_operand(operand)?;

            for qubit in qubits {
                let gate = Gate::new(GateKind::Reset, vec![qubit], Vec::new(), None, None)
                    .map_err(|error| {
                        FrontendError::lowering(format!(
                            "failed to construct canonical \
                                 reset: {error}"
                        ))
                    })?;

                self.push_gate(gate)?;
            }
        }

        Ok(())
    }

    fn lower_barrier(&mut self, operands: &[GateOperand]) -> FrontendResult<()> {
        let mut qubits = Vec::new();

        for operand in operands {
            qubits.extend(self.expand_quantum_operand(operand)?);
        }

        if qubits.is_empty() {
            return Err(FrontendError::lowering(
                "OpenQASM barrier contains no logical qubits",
            ));
        }

        let gate =
            Gate::new(GateKind::Barrier, qubits, Vec::new(), None, None).map_err(|error| {
                FrontendError::lowering(format!("failed to construct canonical barrier: {error}"))
            })?;

        self.push_gate(gate)
    }

    fn push_gate(&mut self, gate: Gate) -> FrontendResult<()> {
        let next = self
            .operations
            .len()
            .checked_add(1)
            .ok_or_else(|| FrontendError::internal("OpenQASM operation count overflowed"))?;

        // Both the gate-operation limit and the overall operation limit apply.
        for (kind, field, value) in [
            (
                FrontendLimitKind::GateOperations,
                "max_gate_operations",
                self.frontend_limits.max_gate_operations(),
            ),
            (
                FrontendLimitKind::Operations,
                "max_operations",
                self.frontend_limits.max_operations(),
            ),
        ] {
            let maximum = usize_from_u64(value, field)?;

            if next > maximum {
                return Err(FrontendError::limit(
                    kind,
                    u64::try_from(next).unwrap_or(u64::MAX),
                    u64::try_from(maximum).unwrap_or(u64::MAX),
                )
                .context("format", "OpenQASM"));
            }
        }

        self.operations.push(gate);

        Ok(())
    }

    fn check_register_size(&self, size: usize) -> FrontendResult<()> {
        let maximum = usize_from_u64(
            self.frontend_limits.max_register_size(),
            "max_register_size",
        )?;

        if size > maximum {
            return Err(FrontendError::limit(
                FrontendLimitKind::RegisterSize,
                u64::try_from(size).unwrap_or(u64::MAX),
                u64::try_from(maximum).unwrap_or(u64::MAX),
            )
            .context("format", "OpenQASM"));
        }

        Ok(())
    }

    #[allow(
        clippy::cast_sign_loss,
        reason = "the value is known to be non-negative at this point"
    )]
    #[allow(
        clippy::cast_precision_loss,
        reason = "counts, sizes and indices here stay far below 2^52, so converting them to f64 is exact"
    )]
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the value is bounded by the domain (qubit, shot, bin or index counts) before this cast"
    )]
    fn eval_size_expression(&self, expression: &Expression) -> FrontendResult<usize> {
        let value = self.eval_numeric_expression(expression)?;

        if !value.is_finite() || value < 0.0 || value.fract() != 0.0 {
            return Err(FrontendError::with_code(
                FrontendErrorKind::Lowering,
                FrontendErrorCode::new("QASM-T001"),
                "OpenQASM register size must be \
                     a finite non-negative integer",
            ));
        }

        if value > usize::MAX as f64 {
            return Err(FrontendError::with_code(
                FrontendErrorKind::Lowering,
                FrontendErrorCode::new("QASM-T001"),
                "OpenQASM register size exceeds \
                     the host index range",
            ));
        }

        Ok(value as usize)
    }

    /// Evaluates a compile-time integer index, which may be negative.
    #[allow(
        clippy::cast_precision_loss,
        reason = "counts, sizes and indices here stay far below 2^52, so converting them to f64 is exact"
    )]
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the value is bounded by the domain (qubit, shot, bin or index counts) before this cast"
    )]
    fn eval_signed_index(&self, expression: &Expression) -> FrontendResult<i64> {
        let value = self.eval_numeric_expression(expression)?;

        if !value.is_finite() || value.fract() != 0.0 || value.abs() > (1_u64 << 53) as f64 {
            return Err(FrontendError::with_code(
                FrontendErrorKind::Lowering,
                FrontendErrorCode::new("QASM-T004"),
                "OpenQASM index must be a compile-time integer",
            ));
        }

        Ok(value as i64)
    }

    /// Resolves an index, slice, range or index set against `register` and
    /// returns absolute positions in order.
    ///
    /// Negative indices count from the end (`q[-1]` is the last element),
    /// and range bounds are inclusive (`q[0:2]` is three elements), as in
    /// `OpenQASM` 3. Every position is checked against the register length, so
    /// the result is never longer than the register for ranges.
    #[allow(
        clippy::similar_names,
        reason = "names follow the notation of the published formula"
    )]
    fn register_positions(
        &self,
        register: RegisterRange,
        index: &IndexExpression,
    ) -> FrontendResult<Vec<usize>> {
        let length = i64::try_from(register.len)
            .map_err(|_| FrontendError::internal("OpenQASM register length overflowed"))?;

        let out_of_range = |value: i64| {
            FrontendError::with_code(
                FrontendErrorKind::Lowering,
                FrontendErrorCode::new("QASM-T004"),
                format!(
                    "index {value} is outside a register of length {}",
                    register.len
                ),
            )
        };

        let offset = |value: i64| -> FrontendResult<usize> {
            let normalized = if value < 0 { length + value } else { value };

            if (0..length).contains(&normalized) {
                usize::try_from(normalized).map_err(|_| out_of_range(value))
            } else {
                Err(out_of_range(value))
            }
        };

        let bound = |expression: Option<&Expression>, default: i64| -> FrontendResult<i64> {
            expression.map_or(Ok(default), |expression| {
                let value = self.eval_signed_index(expression)?;

                offset(value)
                    .and_then(|position| i64::try_from(position).map_err(|_| out_of_range(value)))
            })
        };

        let offsets = match index {
            IndexExpression::Index(expression) => {
                vec![offset(self.eval_signed_index(expression)?)?]
            }

            IndexExpression::Set(values) => values
                .iter()
                .map(|expression| offset(self.eval_signed_index(expression)?))
                .collect::<FrontendResult<Vec<_>>>()?,

            IndexExpression::Slice { start, stop } => {
                let start = bound(start.as_ref(), 0)?;
                let stop = bound(stop.as_ref(), length - 1)?;

                (start..=stop)
                    .map(|value| usize::try_from(value).map_err(|_| out_of_range(value)))
                    .collect::<FrontendResult<Vec<_>>>()?
            }

            IndexExpression::Range { start, step, stop } => {
                let step = match step {
                    Some(expression) => self.eval_signed_index(expression)?,
                    None => 1,
                };

                if step == 0 {
                    return Err(FrontendError::with_code(
                        FrontendErrorKind::Lowering,
                        FrontendErrorCode::new("QASM-T005"),
                        "OpenQASM range step must not be zero",
                    ));
                }

                let (default_start, default_stop) = if step > 0 {
                    (0, length - 1)
                } else {
                    (length - 1, 0)
                };

                let start = bound(start.as_ref(), default_start)?;
                let stop = bound(stop.as_ref(), default_stop)?;

                let mut values = Vec::new();
                let mut current = start;

                while (step > 0 && current <= stop) || (step < 0 && current >= stop) {
                    values.push(usize::try_from(current).map_err(|_| out_of_range(current))?);
                    current += step;
                }

                values
            }

            IndexExpression::Concatenation(_) => {
                return Err(FrontendError::unsupported(
                    "OpenQASM register concatenation is not representable \
                     at the canonical register boundary",
                ));
            }
        };

        offsets
            .into_iter()
            .map(|position| register.index(position))
            .collect()
    }

    /// Evaluates a bare name as a compile-time number.
    fn named_constant(&self, name: &str) -> FrontendResult<f64> {
        self.constants
            .get(name)
            .copied()
            .or_else(|| builtin_constant(name))
            .ok_or_else(|| {
                FrontendError::with_code(
                    FrontendErrorKind::Lowering,
                    FrontendErrorCode::new("QASM-E001"),
                    format!("OpenQASM identifier `{name}` is not a compile-time numeric constant"),
                )
            })
    }

    fn eval_numeric_expression(&self, expression: &Expression) -> FrontendResult<f64> {
        match expression {
            Expression::IntegerLiteral { value, .. } => parse_integer_literal(value),

            Expression::FloatLiteral { value, .. } => {
                let number = value.raw().parse::<f64>().map_err(|error| {
                    FrontendError::with_code(
                        FrontendErrorKind::Lowering,
                        FrontendErrorCode::new("QASM-E005"),
                        format!(
                            "invalid OpenQASM numeric \
                                     literal: {error}"
                        ),
                    )
                })?;

                checked_finite(number)
            }

            Expression::Identifier(identifier) => self.named_constant(identifier.as_str()),

            Expression::Designator(designator) if designator.index().is_none() => {
                self.named_constant(designator.name().as_str())
            }

            Expression::Unary {
                operator, operand, ..
            } => {
                let value = self.eval_numeric_expression(operand)?;

                match operator {
                    crate::quantum::frontend::formats::openqasm::ast::UnaryOperator::Plus => {
                        Ok(value)
                    }

                    crate::quantum::frontend::formats::openqasm::ast::UnaryOperator::Minus => {
                        checked_finite(-value)
                    }

                    _ => Err(FrontendError::unsupported(
                        "logical or bitwise unary operation \
                                 is not a numeric compile-time expression",
                    )),
                }
            }

            Expression::Binary {
                left,
                operator,
                right,
                ..
            } => {
                let lhs = self.eval_numeric_expression(left)?;

                let rhs = self.eval_numeric_expression(right)?;

                let value = match operator {
                    BinaryOperator::Add => lhs + rhs,

                    BinaryOperator::Subtract => lhs - rhs,

                    BinaryOperator::Multiply => lhs * rhs,

                    BinaryOperator::Divide => {
                        if rhs == 0.0 {
                            return Err(FrontendError::with_code(
                                FrontendErrorKind::Lowering,
                                FrontendErrorCode::new("QASM-E006"),
                                "division by zero in \
                                         OpenQASM constant expression",
                            ));
                        }

                        lhs / rhs
                    }

                    BinaryOperator::Power => lhs.powf(rhs),

                    _ => {
                        return Err(FrontendError::unsupported(
                            "comparison, logical, or bitwise \
                                     expression is not a numeric \
                                     compile-time expression",
                        ));
                    }
                };

                checked_finite(value)
            }

            Expression::Parenthesized { expression, .. } => {
                self.eval_numeric_expression(expression)
            }

            _ => Err(FrontendError::unsupported(
                "OpenQASM expression cannot be evaluated \
                         as a compile-time numeric value",
            )),
        }
    }
}

// =============================================================================
// Limit conversion
// =============================================================================

fn parser_limits_from_frontend(limits: &FrontendLimits) -> FrontendResult<ParserLimits> {
    Ok(ParserLimits {
        max_tokens: usize_from_u64(limits.max_tokens(), "max_tokens")?,

        max_statements_per_scope: usize_from_u64(
            limits.max_statements_per_block(),
            "max_statements_per_block",
        )?,

        max_ast_nodes: usize_from_u64(limits.max_ast_nodes(), "max_ast_nodes")?,

        // The frontend limit is a ceiling; the recursive-descent parser keeps
        // its own stack-safety bound, so the stricter of the two applies.
        max_nesting_depth: usize_from_u64(limits.max_nesting_depth(), "max_nesting_depth")?
            .min(SAFE_MAX_RECURSION_DEPTH),

        max_expression_depth: usize_from_u64(
            limits.max_expression_depth(),
            "max_expression_depth",
        )?
        .min(SAFE_MAX_RECURSION_DEPTH),

        max_gate_parameters: usize_from_u64(limits.max_parameters(), "max_parameters")?,

        max_gate_operands: usize_from_u64(limits.max_operands(), "max_operands")?,

        max_arguments: usize_from_u64(limits.max_parameters(), "max_parameters")?,

        max_switch_cases: usize_from_u64(limits.max_operands(), "max_operands")?,

        max_decoded_string_bytes: usize_from_u64(limits.max_string_length(), "max_string_length")?,
    })
}

/// Classifies a validation failure for the generic frontend error model:
/// versions and constructs this frontend does not implement are
/// `Unsupported`, exhausted limits are `LimitExceeded`, and everything else
/// is a `Semantic` error in the program.
#[allow(
    clippy::missing_const_for_fn,
    reason = "kept non-const because its body may grow non-const calls"
)]
fn validation_error_kind(code: ValidationErrorCode) -> FrontendErrorKind {
    match code {
        ValidationErrorCode::UnsupportedVersion
        | ValidationErrorCode::UnsupportedGate
        | ValidationErrorCode::UnsupportedStatement => FrontendErrorKind::Unsupported,

        ValidationErrorCode::ExpressionDepthExceeded
        | ValidationErrorCode::ExpressionNodeLimitExceeded
        | ValidationErrorCode::SymbolLimitExceeded
        | ValidationErrorCode::ParameterLimitExceeded
        | ValidationErrorCode::OperandLimitExceeded
        | ValidationErrorCode::RegisterLimitExceeded
        | ValidationErrorCode::StatementLimitExceeded => FrontendErrorKind::LimitExceeded,

        _ => FrontendErrorKind::Semantic,
    }
}

/// Lexer limits taken from the frontend limits, each capped at the lexer's
/// own default so a generous frontend policy never loosens lexical safety.
fn lexer_config_from_frontend(limits: &FrontendLimits) -> FrontendResult<LexerConfig> {
    let defaults = LexerLimits::default();

    let cap = |value: u64, field: &'static str, default: usize| -> FrontendResult<usize> {
        Ok(usize_from_u64(value, field)?.min(default))
    };

    let lexer_limits = LexerLimits {
        max_source_bytes: cap(
            limits.max_source_bytes(),
            "max_source_bytes",
            defaults.max_source_bytes,
        )?,
        max_tokens: cap(limits.max_tokens(), "max_tokens", defaults.max_tokens)?,
        max_string_bytes: cap(
            limits.max_string_length(),
            "max_string_length",
            defaults.max_string_bytes,
        )?,
        max_bitstring_bytes: cap(
            limits.max_string_length(),
            "max_string_length",
            defaults.max_bitstring_bytes,
        )?,
        max_comment_bytes: cap(
            limits.max_comment_length(),
            "max_comment_length",
            defaults.max_comment_bytes,
        )?,
        max_identifier_scalars: cap(
            limits.max_identifier_length(),
            "max_identifier_length",
            defaults.max_identifier_scalars,
        )?,
        max_numeric_digits: cap(
            limits.max_numeric_literal_length(),
            "max_numeric_literal_length",
            defaults.max_numeric_digits,
        )?,
        max_directive_bytes: cap(
            limits.max_annotation_length(),
            "max_annotation_length",
            defaults.max_directive_bytes,
        )?,
        ..defaults
    };

    Ok(LexerConfig {
        limits: lexer_limits,
        ..LexerConfig::default()
    })
}

/// Builds the canonical circuit from the lowered gates.
fn build_circuit(
    qubits: usize,
    classical_bits: usize,
    gates: Vec<Gate>,
    limits: &QuantumIrLimits,
) -> Result<QuantumCircuit, crate::quantum::ir::CircuitError> {
    let mut circuit = QuantumCircuit::try_new_with_limits(
        crate::quantum::ir::CircuitId::new(0),
        qubits,
        classical_bits,
        *limits,
    )?;

    for gate in gates {
        circuit.append_gate(gate)?;
    }

    Ok(circuit)
}

fn usize_from_u64(value: u64, field: &'static str) -> FrontendResult<usize> {
    usize::try_from(value).map_err(|_| {
        FrontendError::internal(format!(
            "frontend limit `{field}` cannot be represented \
                     by this target's usize",
        ))
    })
}

// =============================================================================
// Numeric conversion
// =============================================================================

fn checked_finite(value: f64) -> FrontendResult<f64> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(FrontendError::with_code(
            FrontendErrorKind::Lowering,
            FrontendErrorCode::new("QASM-E004"),
            "OpenQASM numeric expression evaluated \
                 to a non-finite value",
        ))
    }
}

#[allow(
    clippy::cast_precision_loss,
    reason = "counts, sizes and indices here stay far below 2^52, so converting them to f64 is exact"
)]
fn parse_integer_literal(
    literal: &crate::quantum::frontend::formats::openqasm::ast::IntegerLiteral,
) -> FrontendResult<f64> {
    let raw = literal.raw();

    let value = match literal.radix() {
        crate::quantum::frontend::formats::openqasm::ast::IntegerRadix::Decimal => {
            raw.parse::<u128>()
        }

        crate::quantum::frontend::formats::openqasm::ast::IntegerRadix::Binary => {
            u128::from_str_radix(raw.trim_start_matches("0b"), 2)
        }

        crate::quantum::frontend::formats::openqasm::ast::IntegerRadix::Octal => {
            u128::from_str_radix(raw.trim_start_matches("0o"), 8)
        }

        crate::quantum::frontend::formats::openqasm::ast::IntegerRadix::Hexadecimal => {
            u128::from_str_radix(raw.trim_start_matches("0x"), 16)
        }
    }
    .map_err(|error| {
        FrontendError::with_code(
            FrontendErrorKind::Lowering,
            FrontendErrorCode::new("QASM-E005"),
            format!("invalid OpenQASM integer literal `{raw}`: {error}"),
        )
    })?;

    /*
     * Do not allow a large integer to silently wrap when converted to f64.
     * The canonical parameter representation currently uses f64, so values
     * beyond the exactly representable integer range are rejected rather than
     * changing their mathematical meaning during lowering.
     */
    if value > (1_u128 << 53) {
        return Err(FrontendError::with_code(
            FrontendErrorKind::Lowering,
            FrontendErrorCode::new("QASM-E007"),
            "OpenQASM integer literal is too large \
                 to be represented exactly by the current \
                 canonical floating-point parameter representation",
        ));
    }

    checked_finite(value as f64)
}

// =============================================================================
// Diagnostics
// =============================================================================

/// Maps a textual validation code such as `QASM-Q003` to a stable non-zero
/// number: the category letter's position times 1000, plus the code's digits.
fn numeric_diagnostic_code(code: &str) -> u32 {
    let suffix = code.rsplit('-').next().unwrap_or(code);
    let mut characters = suffix.chars();

    let category = characters
        .next()
        .filter(char::is_ascii_uppercase)
        .map_or(0, |letter| u32::from(letter) - u32::from('A') + 1);

    let number = characters.as_str().parse::<u32>().unwrap_or(0).min(999);

    (category * 1000 + number).max(1)
}

fn push_validation_diagnostic(
    diagnostics: &mut DiagnosticBag,
    error: &ValidationError,
) -> FrontendResult<()> {
    let code =
        DiagnosticCode::new(numeric_diagnostic_code(error.code().as_str())).ok_or_else(|| {
            FrontendError::internal(
                "OpenQASM validation produced \
                 an invalid diagnostic code",
            )
        })?;

    let diagnostic = DiagnosticBuilder::new(DiagnosticSeverity::Error, code, error.message())
        .primary(error.span(), "OpenQASM semantic error")
        .note(format!(
            "OpenQASM validation code {}",
            error.code().as_str()
        ))
        .build();

    if !diagnostics.push(diagnostic) {
        return Err(FrontendError::with_code(
            FrontendErrorKind::Diagnostic,
            FrontendErrorCode::new("QASM-D001"),
            "unable to retain OpenQASM diagnostic: the diagnostic limit was reached",
        ));
    }

    Ok(())
}

// =============================================================================
// Statement names
// =============================================================================

#[allow(
    clippy::missing_const_for_fn,
    reason = "kept non-const because its body may grow non-const calls"
)]
fn statement_name(statement: &Statement) -> &'static str {
    match statement {
        Statement::Include(_) => "include",

        Statement::CalibrationGrammar(_) => "defcalgrammar",

        Statement::Pragma(_) => "pragma",

        Statement::Annotated(_) => "annotation",

        Statement::ClassicalDeclaration(_) => "classical declaration",

        Statement::ConstDeclaration(_) => "const declaration",

        Statement::QuantumDeclaration(_) => "quantum declaration",

        Statement::OldStyleDeclaration(_) => "legacy declaration",

        Statement::AliasDeclaration(_) => "alias declaration",

        Statement::IoDeclaration(_) => "I/O declaration",

        Statement::GateDefinition(_) => "gate definition",

        Statement::DefDefinition(_) => "subroutine definition",

        Statement::ExternDeclaration(_) => "extern declaration",

        Statement::GateCall(_) => "gate call",

        Statement::Assignment(_) => "assignment",

        Statement::Expression(_) => "expression",

        Statement::MeasureAssignment(_) => "measurement assignment",

        Statement::Reset(_) => "reset",

        Statement::Barrier(_) => "barrier",

        Statement::Delay(_) => "delay",

        Statement::Box(_) => "box",

        Statement::If(_) => "if",

        Statement::For(_) => "for",

        Statement::While(_) => "while",

        Statement::Switch(_) => "switch",

        Statement::Break(_) => "break",

        Statement::Continue(_) => "continue",

        Statement::End(_) => "end",

        Statement::Return(_) => "return",

        Statement::Cal(_) => "cal",

        Statement::Defcal(_) => "defcal",

        Statement::Nop(_) => "nop",

        Statement::Extension(_) => "extension",
    }
}
