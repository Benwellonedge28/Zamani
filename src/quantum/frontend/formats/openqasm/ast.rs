//! `OpenQASM` 3.x abstract syntax tree.
//!
//! This module is the source-language representation of `OpenQASM`.
//!
//! Architectural boundary:
//!
//! ```text
//! OpenQASM source
//!       |
//!       v
//!     lexer
//!       |
//!       v
//!   OpenQASM AST              <- this module
//!       |
//!       v
//!   semantic validation
//!       |
//!       v
//!   frontend lowering
//!       |
//!       v
//!   canonical Quantum IR
//! ```
//!
//! # Responsibilities
//!
//! This module:
//!
//! - represents `OpenQASM` syntax;
//! - preserves source ordering;
//! - preserves source identifiers;
//! - preserves source spans;
//! - preserves symbolic expressions;
//! - preserves classical types;
//! - preserves quantum declarations;
//! - preserves gate definitions and modifiers;
//! - preserves subroutine definitions;
//! - preserves control flow;
//! - preserves timing constructs;
//! - preserves calibration constructs;
//! - preserves annotations and pragmas;
//! - preserves constructs that cannot currently be lowered to Quantum IR.
//!
//! This module does NOT:
//!
//! - resolve symbols;
//! - perform type checking;
//! - perform gate validation;
//! - perform include resolution;
//! - access the filesystem;
//! - access the network;
//! - execute code;
//! - execute calibration;
//! - construct `QuantumCircuit`;
//! - construct `GateKind`;
//! - perform optimization;
//! - perform routing;
//! - perform scheduling;
//! - perform hardware mapping.
//!
//! Those responsibilities belong to later frontend layers.
//!
//! # Source spans
//!
//! All syntactic nodes that can participate in diagnostics carry a
//! `SourceSpan` from the shared frontend source infrastructure.
//!
//! # Rust compatibility
//!
//! Rust 1.97.1.
//! Rust 2021.
//! Stable Rust only.
//!
//! # `OpenQASM` compatibility
//!
//! The AST is intentionally capable of representing `OpenQASM` 3.x syntax.
//! Version-specific semantic restrictions belong in `validation.rs`.
//!
//! Official specification:
//! <https://openqasm.com/versions/3.1/>
use std::fmt;

use crate::quantum::frontend::core::source::SourceSpan;

// ============================================================================
// Core infrastructure
// ============================================================================

/// Anything that occupies a region of the source text.
pub trait Spanned {
    /// Returns the source region covered by this node.
    fn span(&self) -> SourceSpan;
}

/// Location record carried by every expression node.
///
/// Expressions are an enum of many shapes; keeping their span in one small
/// record gives every variant the same way to report where it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AstNode {
    span: SourceSpan,
}

impl AstNode {
    /// Creates the location record for a node spanning `span`.
    #[must_use]
    pub const fn new(span: SourceSpan) -> Self {
        Self { span }
    }

    /// Returns the node's source span.
    #[must_use]
    pub const fn span(&self) -> SourceSpan {
        self.span
    }
}

/// Implements an inherent `span()` and [`Spanned`] for a struct with a
/// `span` field.
macro_rules! spanned_struct {
    ($($name:ident),* $(,)?) => {
        $(
            impl $name {
                /// Returns the source span of this node.
                #[must_use]
                pub const fn span(&self) -> SourceSpan {
                    self.span
                }
            }

            impl Spanned for $name {
                fn span(&self) -> SourceSpan {
                    self.span
                }
            }
        )*
    };
}

// ============================================================================
// Versions
// ============================================================================

/// `OpenQASM` language versions with a defined semantic policy.
///
/// Future versions are never silently mapped to the newest supported one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum OpenQasmVersion {
    V3_0,
    V3_1,
}

impl OpenQasmVersion {
    #[must_use]
    #[allow(
        clippy::unused_self,
        reason = "kept as a method so callers use one consistent API"
    )]
    pub const fn major(self) -> u32 {
        3
    }

    #[must_use]
    pub const fn minor(self) -> u32 {
        match self {
            Self::V3_0 => 0,
            Self::V3_1 => 1,
        }
    }

    #[must_use]
    pub const fn source_text(self) -> &'static str {
        match self {
            Self::V3_0 => "OPENQASM 3.0;",
            Self::V3_1 => "OPENQASM 3.1;",
        }
    }

    #[must_use]
    pub const fn from_major_minor(major: u32, minor: u32) -> Option<Self> {
        match (major, minor) {
            (3, 0) => Some(Self::V3_0),
            (3, 1) => Some(Self::V3_1),
            _ => None,
        }
    }
}

impl fmt::Display for OpenQasmVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major(), self.minor())
    }
}

/// `OPENQASM major.minor;`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionDeclaration {
    span: SourceSpan,
    major: u16,
    minor: u16,
}

impl VersionDeclaration {
    #[must_use]
    pub const fn new(span: SourceSpan, major: u16, minor: u16) -> Self {
        Self { span, major, minor }
    }

    #[must_use]
    pub const fn major(&self) -> u16 {
        self.major
    }

    #[must_use]
    pub const fn minor(&self) -> u16 {
        self.minor
    }

    /// Returns the version when it is one this frontend supports.
    #[must_use]
    pub const fn version(&self) -> Option<OpenQasmVersion> {
        OpenQasmVersion::from_major_minor(self.major as u32, self.minor as u32)
    }
}

// ============================================================================
// Program
// ============================================================================

/// The broad category of a syntax-tree node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AstNodeKind {
    /// A whole program.
    Program,
    /// One statement.
    Statement,
    /// One expression.
    Expression,
}

/// A parsed `OpenQASM` program.
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    span: SourceSpan,
    version: Option<VersionDeclaration>,
    statements: Vec<Statement>,
}

impl Program {
    /// Returns this node's category.
    #[must_use]
    #[allow(
        clippy::unused_self,
        reason = "kept as a method so callers use one consistent API"
    )]
    pub const fn node_kind(&self) -> AstNodeKind {
        AstNodeKind::Program
    }

    #[must_use]
    pub const fn new(
        span: SourceSpan,
        version: Option<VersionDeclaration>,
        statements: Vec<Statement>,
    ) -> Self {
        Self {
            span,
            version,
            statements,
        }
    }

    /// Returns the declared version when it is supported.
    ///
    /// A missing declaration and an unsupported version both give `None`;
    /// [`Program::version_declaration`] tells them apart.
    #[must_use]
    pub fn version(&self) -> Option<OpenQasmVersion> {
        self.version.as_ref().and_then(VersionDeclaration::version)
    }

    /// Returns the version declaration as written, if any.
    #[must_use]
    pub const fn version_declaration(&self) -> Option<&VersionDeclaration> {
        self.version.as_ref()
    }

    #[must_use]
    pub fn statements(&self) -> &[Statement] {
        &self.statements
    }
}

// ============================================================================
// Identifiers and literals
// ============================================================================

/// A non-empty name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Identifier {
    span: SourceSpan,
    name: String,
}

impl Identifier {
    /// Creates an identifier, or `None` for an empty name.
    #[must_use]
    pub fn new(span: SourceSpan, name: String) -> Option<Self> {
        if name.is_empty() {
            None
        } else {
            Some(Self { span, name })
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for Identifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

/// Integer literal radix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntegerRadix {
    Binary,
    Octal,
    Decimal,
    Hexadecimal,
}

impl IntegerRadix {
    /// Returns the numeric base.
    #[must_use]
    pub const fn base(self) -> u32 {
        match self {
            Self::Binary => 2,
            Self::Octal => 8,
            Self::Decimal => 10,
            Self::Hexadecimal => 16,
        }
    }
}

/// An integer literal, kept as its digits so no precision is lost.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IntegerLiteral {
    digits: String,
    radix: IntegerRadix,
}

impl IntegerLiteral {
    /// Creates a literal from digits without a radix prefix or separators.
    #[must_use]
    pub const fn new(digits: String, radix: IntegerRadix) -> Self {
        Self { digits, radix }
    }

    #[must_use]
    pub fn digits(&self) -> &str {
        &self.digits
    }

    /// Returns the digits as normalized by the parser.
    #[must_use]
    pub fn raw(&self) -> &str {
        &self.digits
    }

    #[must_use]
    pub const fn radix(&self) -> IntegerRadix {
        self.radix
    }

    /// Returns the value when it fits in `u128`.
    #[must_use]
    pub fn value_u128(&self) -> Option<u128> {
        u128::from_str_radix(&self.digits, self.radix.base()).ok()
    }

    /// Returns the value when it fits in `u64`.
    #[must_use]
    pub fn value_u64(&self) -> Option<u64> {
        u64::from_str_radix(&self.digits, self.radix.base()).ok()
    }
}

/// A floating-point literal, kept as written.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FloatLiteral {
    text: String,
}

impl FloatLiteral {
    #[must_use]
    pub const fn new(text: String) -> Self {
        Self { text }
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Returns the literal as written, without digit separators.
    #[must_use]
    pub fn raw(&self) -> &str {
        &self.text
    }

    /// Returns the parsed value when it is finite.
    #[must_use]
    pub fn value(&self) -> Option<f64> {
        self.text
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
    }
}

/// Time unit of a duration literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DurationUnit {
    Femtoseconds,
    Picoseconds,
    Nanoseconds,
    Microseconds,
    Milliseconds,
    Seconds,
    Cycles,
}

impl DurationUnit {
    #[must_use]
    pub const fn suffix(self) -> &'static str {
        match self {
            Self::Femtoseconds => "fs",
            Self::Picoseconds => "ps",
            Self::Nanoseconds => "ns",
            Self::Microseconds => "us",
            Self::Milliseconds => "ms",
            Self::Seconds => "s",
            Self::Cycles => "dt",
        }
    }
}

/// A duration literal: a numeric expression and a unit.
#[derive(Debug, Clone, PartialEq)]
pub struct DurationLiteral {
    value: Box<Expression>,
    unit: DurationUnit,
}

impl DurationLiteral {
    #[must_use]
    pub fn new(value: Expression, unit: DurationUnit) -> Self {
        Self {
            value: Box::new(value),
            unit,
        }
    }

    #[must_use]
    pub fn value(&self) -> &Expression {
        &self.value
    }

    #[must_use]
    pub const fn unit(&self) -> DurationUnit {
        self.unit
    }
}

// ============================================================================
// Operators
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnaryOperator {
    Plus,
    Minus,
    LogicalNot,
    BitNot,
}

impl UnaryOperator {
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Plus => "+",
            Self::Minus => "-",
            Self::LogicalNot => "!",
            Self::BitNot => "~",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Power,
    ShiftLeft,
    ShiftRight,
    BitAnd,
    BitOr,
    BitXor,
    LogicalAnd,
    LogicalOr,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

impl BinaryOperator {
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Subtract => "-",
            Self::Multiply => "*",
            Self::Divide => "/",
            Self::Remainder => "%",
            Self::Power => "**",
            Self::ShiftLeft => "<<",
            Self::ShiftRight => ">>",
            Self::BitAnd => "&",
            Self::BitOr => "|",
            Self::BitXor => "^",
            Self::LogicalAnd => "&&",
            Self::LogicalOr => "||",
            Self::Equal => "==",
            Self::NotEqual => "!=",
            Self::Less => "<",
            Self::LessEqual => "<=",
            Self::Greater => ">",
            Self::GreaterEqual => ">=",
        }
    }

    /// Returns whether the operator produces a boolean.
    #[must_use]
    pub const fn is_comparison(self) -> bool {
        matches!(
            self,
            Self::Equal
                | Self::NotEqual
                | Self::Less
                | Self::LessEqual
                | Self::Greater
                | Self::GreaterEqual
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssignmentOperator {
    Assign,
    AddAssign,
    SubtractAssign,
    MultiplyAssign,
    DivideAssign,
    RemainderAssign,
    BitAndAssign,
    BitOrAssign,
    BitXorAssign,
    ShiftLeftAssign,
    ShiftRightAssign,
    PowerAssign,
}

impl AssignmentOperator {
    /// Returns the binary operator a compound assignment applies.
    #[must_use]
    pub const fn binary_operator(self) -> Option<BinaryOperator> {
        match self {
            Self::Assign => None,
            Self::AddAssign => Some(BinaryOperator::Add),
            Self::SubtractAssign => Some(BinaryOperator::Subtract),
            Self::MultiplyAssign => Some(BinaryOperator::Multiply),
            Self::DivideAssign => Some(BinaryOperator::Divide),
            Self::RemainderAssign => Some(BinaryOperator::Remainder),
            Self::BitAndAssign => Some(BinaryOperator::BitAnd),
            Self::BitOrAssign => Some(BinaryOperator::BitOr),
            Self::BitXorAssign => Some(BinaryOperator::BitXor),
            Self::ShiftLeftAssign => Some(BinaryOperator::ShiftLeft),
            Self::ShiftRightAssign => Some(BinaryOperator::ShiftRight),
            Self::PowerAssign => Some(BinaryOperator::Power),
        }
    }
}

// ============================================================================
// Types
// ============================================================================

/// A classical type.
///
/// Sized types carry their optional width or length designator as written,
/// for example the `8` in `int[8]` or the `n` in `bit[n]`; validation decides
/// whether it is a positive compile-time constant.
#[derive(Debug, Clone, PartialEq)]
pub enum ScalarType {
    Bool,
    Bit(Option<Expression>),
    Int(Option<Expression>),
    UInt(Option<Expression>),
    Float(Option<Expression>),
    Angle(Option<Expression>),
    Complex(Option<Expression>),
    Duration,
    Stretch,
    /// The return type of a subroutine that returns nothing.
    Void,
    /// `array[element, dimensions...]`.
    Array {
        element: Box<Self>,
        dimensions: Vec<Expression>,
    },
}

/// A quantum register type.
#[derive(Debug, Clone, PartialEq)]
pub enum QuantumType {
    /// `OpenQASM` 3 `qubit` or `qubit[n]`.
    Qubit(Option<Expression>),

    /// `OpenQASM` 2 style `qreg name[n]`.
    QReg(Option<Expression>),
}

/// The type in a declaration, parameter or return position.
#[derive(Debug, Clone, PartialEq)]
pub enum TypeSpecifier {
    Classical(ScalarType),

    Quantum(QuantumType),
}

/// Qualifiers such as `const`, `input`, `output` and `readonly`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TypeQualifier {
    Const,
    Input,
    Output,
    Readonly,
    Mutable,
}

/// The register kind of an `OpenQASM` 2 style declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OldStyleDeclarationKind {
    QReg,
    CReg,
}

/// `-> type` after a subroutine or extern signature.
#[derive(Debug, Clone, PartialEq)]
pub struct ReturnSignature {
    span: SourceSpan,
    ty: TypeSpecifier,
}

impl ReturnSignature {
    /// Creates a signature returning the classical type `ty`.
    #[must_use]
    pub const fn new(span: SourceSpan, ty: ScalarType) -> Self {
        Self {
            span,
            ty: TypeSpecifier::Classical(ty),
        }
    }

    #[must_use]
    pub const fn ty(&self) -> &TypeSpecifier {
        &self.ty
    }
}

// ============================================================================
// Control-flow pieces
// ============================================================================

/// The body of an `if`, `for` or `while`: one statement or a braced block.
#[derive(Debug, Clone, PartialEq)]
pub enum StatementOrScope {
    Statement(Box<Statement>),

    Scope(Scope),
}

impl StatementOrScope {
    #[must_use]
    pub fn span(&self) -> SourceSpan {
        match self {
            Self::Statement(value) => value.span(),
            Self::Scope(value) => value.span(),
        }
    }

    /// Returns the statements this body runs.
    #[must_use]
    pub fn statements(&self) -> &[Statement] {
        match self {
            Self::Statement(value) => std::slice::from_ref(value.as_ref()),
            Self::Scope(value) => value.statements(),
        }
    }
}

impl Spanned for StatementOrScope {
    fn span(&self) -> SourceSpan {
        Self::span(self)
    }
}

/// An argument of a `defcal`: a typed parameter or a constant value.
#[derive(Debug, Clone, PartialEq)]
pub enum DefcalArgument {
    Typed {
        span: SourceSpan,
        ty: TypeSpecifier,
        name: Identifier,
    },
    Value(Expression),
}

impl DefcalArgument {
    #[must_use]
    pub fn span(&self) -> SourceSpan {
        match self {
            Self::Typed { span, .. } => *span,
            Self::Value(value) => value.span(),
        }
    }
}

/// What a `for` loop iterates over.
#[derive(Debug, Clone, PartialEq)]
#[allow(
    clippy::large_enum_variant,
    reason = "syntax-tree nodes are built once per source construct; boxing the large variants would add an allocation per node"
)]
pub enum ForIterable {
    /// A register, array or other value.
    Expression(Expression),
    /// `start:step:stop` or `start:stop`.
    Range {
        start: Expression,
        step: Option<Expression>,
        stop: Expression,
    },
    /// `{a, b, c}`.
    Set(Vec<Expression>),
}

/// One arm of a `switch`.
#[derive(Debug, Clone, PartialEq)]
pub enum SwitchCase {
    Case {
        span: SourceSpan,
        expressions: Vec<Expression>,
        body: Vec<Statement>,
    },
    Default {
        span: SourceSpan,
        body: Vec<Statement>,
    },
}

impl SwitchCase {
    #[must_use]
    pub const fn span(&self) -> SourceSpan {
        match self {
            Self::Case { span, .. } | Self::Default { span, .. } => *span,
        }
    }

    #[must_use]
    pub fn body(&self) -> &[Statement] {
        match self {
            Self::Case { body, .. } | Self::Default { body, .. } => body,
        }
    }
}

/// The value of a `return`.
#[derive(Debug, Clone, PartialEq)]
pub enum ReturnValue {
    Expression(Expression),
    Measure(MeasureExpression),
    QuantumCall(QuantumCallExpression),
}

/// The right-hand side of an assignment.
#[derive(Debug, Clone, PartialEq)]
pub enum AssignmentValue {
    Expression(Expression),
    Measure(MeasureExpression),
    QuantumCall(QuantumCallExpression),
}

// ============================================================================
// Statements
// ============================================================================

/// An `OpenQASM` statement.
#[derive(Debug, Clone, PartialEq)]
#[allow(
    clippy::large_enum_variant,
    reason = "syntax-tree nodes are built once per source construct; boxing the large variants would add an allocation per node"
)]
pub enum Statement {
    Include(IncludeStatement),
    CalibrationGrammar(CalibrationGrammarStatement),
    QuantumDeclaration(QuantumDeclaration),
    ClassicalDeclaration(ClassicalDeclaration),
    ConstDeclaration(ConstDeclaration),
    IoDeclaration(IoDeclaration),
    OldStyleDeclaration(OldStyleDeclaration),
    AliasDeclaration(AliasDeclaration),
    GateDefinition(GateDefinition),
    DefDefinition(DefDefinition),
    ExternDeclaration(ExternDeclaration),
    Defcal(DefcalDefinition),
    Cal(CalStatement),
    GateCall(GateCall),
    MeasureAssignment(MeasureAssignmentStatement),
    Reset(ResetStatement),
    Barrier(BarrierStatement),
    Delay(DelayStatement),
    Nop(NopStatement),
    Box(BoxStatement),
    Assignment(AssignmentStatement),
    Expression(ExpressionStatement),
    If(IfStatement),
    For(ForStatement),
    While(WhileStatement),
    Switch(SwitchStatement),
    Return(ReturnStatement),
    Break(ControlStatement),
    Continue(ControlStatement),
    End(ControlStatement),
    Pragma(PragmaStatement),
    Annotated(AnnotatedStatement),
    Extension(ExtensionStatement),
}

impl Statement {
    /// Returns this node's category.
    #[must_use]
    #[allow(
        clippy::unused_self,
        reason = "kept as a method so callers use one consistent API"
    )]
    pub const fn node_kind(&self) -> AstNodeKind {
        AstNodeKind::Statement
    }

    /// Returns the source span of this statement.
    #[must_use]
    #[allow(
        clippy::missing_const_for_fn,
        reason = "kept non-const because its body may grow non-const calls"
    )]
    pub fn span(&self) -> SourceSpan {
        match self {
            Self::Include(value) => value.span(),
            Self::CalibrationGrammar(value) => value.span(),
            Self::QuantumDeclaration(value) => value.span(),
            Self::ClassicalDeclaration(value) => value.span(),
            Self::ConstDeclaration(value) => value.span(),
            Self::IoDeclaration(value) => value.span(),
            Self::OldStyleDeclaration(value) => value.span(),
            Self::AliasDeclaration(value) => value.span(),
            Self::GateDefinition(value) => value.span(),
            Self::DefDefinition(value) => value.span(),
            Self::ExternDeclaration(value) => value.span(),
            Self::Defcal(value) => value.span(),
            Self::Cal(value) => value.span(),
            Self::GateCall(value) => value.span(),
            Self::MeasureAssignment(value) => value.span(),
            Self::Reset(value) => value.span(),
            Self::Barrier(value) => value.span(),
            Self::Delay(value) => value.span(),
            Self::Nop(value) => value.span(),
            Self::Box(value) => value.span(),
            Self::Assignment(value) => value.span(),
            Self::Expression(value) => value.span(),
            Self::If(value) => value.span(),
            Self::For(value) => value.span(),
            Self::While(value) => value.span(),
            Self::Switch(value) => value.span(),
            Self::Return(value) => value.span(),
            Self::Break(value) | Self::Continue(value) | Self::End(value) => value.span(),
            Self::Pragma(value) => value.span(),
            Self::Annotated(value) => value.span(),
            Self::Extension(value) => value.span(),
        }
    }
}

impl Spanned for Statement {
    fn span(&self) -> SourceSpan {
        Self::span(self)
    }
}

// ============================================================================
// Expressions
// ============================================================================

/// An `OpenQASM` expression.
///
/// Every variant that is not itself a node record carries an [`AstNode`]
/// with its source span.
#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    IntegerLiteral {
        node: AstNode,
        value: IntegerLiteral,
    },
    FloatLiteral {
        node: AstNode,
        value: FloatLiteral,
    },
    /// An imaginary literal such as `2.5im`, kept as written.
    ImaginaryLiteral {
        node: AstNode,
        value: String,
    },
    /// A bitstring literal such as `"0101"`, kept as written.
    BitstringLiteral {
        node: AstNode,
        value: String,
    },
    BoolLiteral {
        node: AstNode,
        value: bool,
    },
    DurationLiteral {
        node: AstNode,
        value: DurationLiteral,
    },
    Identifier(Identifier),
    /// A name with an optional index, such as `q` or `q[0]`.
    Designator(Designator),
    /// A physical qubit such as `$3`.
    HardwareQubit(PhysicalQubit),
    Unary {
        node: AstNode,
        operator: UnaryOperator,
        operand: Box<Self>,
    },
    Binary {
        node: AstNode,
        left: Box<Self>,
        operator: BinaryOperator,
        right: Box<Self>,
    },
    Parenthesized {
        node: AstNode,
        expression: Box<Self>,
    },
    FunctionCall {
        node: AstNode,
        name: Identifier,
        arguments: Vec<Self>,
    },
    Measure(MeasureExpression),
    /// A call that applies quantum operations and yields a value.
    QuantumCall(QuantumCallExpression),
    /// `type(expression)`.
    Cast {
        node: AstNode,
        target: Box<ScalarType>,
        operand: Box<Self>,
    },
    /// `{a, b, c}` used as an array value.
    ArrayLiteral {
        node: AstNode,
        values: Vec<Self>,
    },
    /// `{a, b, c}` used as a set of indices.
    SetLiteral {
        node: AstNode,
        values: Vec<Self>,
    },
    /// `a ++ b`.
    Concatenation {
        node: AstNode,
        values: Vec<Self>,
    },
    /// `start:step:stop`, where each part may be omitted.
    Range {
        node: AstNode,
        start: Option<Box<Self>>,
        step: Option<Box<Self>>,
        stop: Option<Box<Self>>,
    },
    /// `sizeof(designator)`.
    SizeOf {
        node: AstNode,
        operand: Designator,
    },
    /// `durationof({ ... })`.
    DurationOf {
        node: AstNode,
        body: Vec<Statement>,
    },
    /// A vendor or experimental expression form.
    Extension {
        node: AstNode,
        name: Identifier,
        arguments: Vec<Self>,
    },
}

impl Expression {
    /// Returns this node's category.
    #[must_use]
    #[allow(
        clippy::unused_self,
        reason = "kept as a method so callers use one consistent API"
    )]
    pub const fn node_kind(&self) -> AstNodeKind {
        AstNodeKind::Expression
    }

    /// Returns the source span of this expression.
    #[must_use]
    #[allow(
        clippy::missing_const_for_fn,
        reason = "kept non-const because its body may grow non-const calls"
    )]
    pub fn span(&self) -> SourceSpan {
        match self {
            Self::IntegerLiteral { node, .. }
            | Self::FloatLiteral { node, .. }
            | Self::ImaginaryLiteral { node, .. }
            | Self::BitstringLiteral { node, .. }
            | Self::BoolLiteral { node, .. }
            | Self::DurationLiteral { node, .. }
            | Self::Unary { node, .. }
            | Self::Binary { node, .. }
            | Self::Parenthesized { node, .. }
            | Self::FunctionCall { node, .. }
            | Self::Cast { node, .. }
            | Self::ArrayLiteral { node, .. }
            | Self::SetLiteral { node, .. }
            | Self::Concatenation { node, .. }
            | Self::Range { node, .. }
            | Self::SizeOf { node, .. }
            | Self::DurationOf { node, .. }
            | Self::Extension { node, .. } => node.span(),
            Self::Identifier(value) => value.span(),
            Self::Designator(value) => value.span(),
            Self::HardwareQubit(value) => value.span(),
            Self::Measure(value) => value.span(),
            Self::QuantumCall(value) => value.span(),
        }
    }
}

impl Spanned for Expression {
    fn span(&self) -> SourceSpan {
        Self::span(self)
    }
}

impl Spanned for Box<Expression> {
    fn span(&self) -> SourceSpan {
        self.as_ref().span()
    }
}

// ============================================================================
// Indexing and designators
// ============================================================================

/// The bracketed part of a designator such as `q[...]`.
#[derive(Debug, Clone, PartialEq)]
pub enum IndexExpression {
    /// `[i]`.
    Index(Expression),
    /// `[start:stop]`.
    Slice {
        start: Option<Expression>,
        stop: Option<Expression>,
    },
    /// `[start:step:stop]`.
    Range {
        start: Option<Expression>,
        step: Option<Expression>,
        stop: Option<Expression>,
    },
    /// `[{i, j, k}]`.
    Set(Vec<Expression>),
    /// Register concatenation `a ++ b`.
    Concatenation(Vec<Designator>),
}

/// A name with an optional index, such as `q` or `q[1:3]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Designator {
    span: SourceSpan,
    name: Identifier,
    index: Option<Box<IndexExpression>>,
}

impl Designator {
    #[must_use]
    pub fn new(span: SourceSpan, name: Identifier, index: Option<IndexExpression>) -> Self {
        Self {
            span,
            name,
            index: index.map(Box::new),
        }
    }

    #[must_use]
    pub const fn name(&self) -> &Identifier {
        &self.name
    }

    #[must_use]
    pub fn index(&self) -> Option<&IndexExpression> {
        self.index.as_deref()
    }
}

/// A physical qubit `$n`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PhysicalQubit {
    span: SourceSpan,
    index: u64,
}

impl PhysicalQubit {
    #[must_use]
    pub const fn new(span: SourceSpan, index: u64) -> Self {
        Self { span, index }
    }

    #[must_use]
    pub const fn index(&self) -> u64 {
        self.index
    }
}

/// An operand of a gate call, reset, barrier or delay.
#[derive(Debug, Clone, PartialEq)]
pub enum GateOperand {
    Designator(Designator),
    Physical(PhysicalQubit),
    /// A name bound by an `let` alias.
    Alias(Identifier),
}

impl GateOperand {
    #[must_use]
    #[allow(
        clippy::missing_const_for_fn,
        reason = "kept non-const because its body may grow non-const calls"
    )]
    pub fn span(&self) -> SourceSpan {
        match self {
            Self::Designator(value) => value.span(),
            Self::Physical(value) => value.span(),
            Self::Alias(value) => value.span(),
        }
    }
}

impl Spanned for GateOperand {
    fn span(&self) -> SourceSpan {
        Self::span(self)
    }
}

/// `inv @`, `pow(k) @`, `ctrl(n) @` or `negctrl(n) @`.
#[derive(Debug, Clone, PartialEq)]
pub enum GateModifier {
    Inv,
    Pow(Expression),
    Ctrl(Option<Expression>),
    NegCtrl(Option<Expression>),
}

/// `measure designator`.
#[derive(Debug, Clone, PartialEq)]
pub struct MeasureExpression {
    span: SourceSpan,
    operand: Designator,
}

impl MeasureExpression {
    #[must_use]
    pub const fn new(span: SourceSpan, operand: Designator) -> Self {
        Self { span, operand }
    }

    #[must_use]
    pub const fn operand(&self) -> &Designator {
        &self.operand
    }
}

// ============================================================================
// Gate calls
// ============================================================================

/// `modifiers name(parameters) operands;`
#[derive(Debug, Clone, PartialEq)]
pub struct GateCall {
    span: SourceSpan,
    modifiers: Vec<GateModifier>,
    name: Identifier,
    parameters: Vec<Expression>,
    operands: Vec<GateOperand>,
}

impl GateCall {
    #[must_use]
    pub const fn new(
        span: SourceSpan,
        modifiers: Vec<GateModifier>,
        name: Identifier,
        parameters: Vec<Expression>,
        operands: Vec<GateOperand>,
    ) -> Self {
        Self {
            span,
            modifiers,
            name,
            parameters,
            operands,
        }
    }

    #[must_use]
    pub fn modifiers(&self) -> &[GateModifier] {
        &self.modifiers
    }

    #[must_use]
    pub const fn name(&self) -> &Identifier {
        &self.name
    }

    #[must_use]
    pub fn parameters(&self) -> &[Expression] {
        &self.parameters
    }

    #[must_use]
    pub fn operands(&self) -> &[GateOperand] {
        &self.operands
    }
}

/// A quantum call used as an expression has the same shape as a gate call.
pub type QuantumCallExpression = GateCall;
/// `qubit[n] name;`
#[derive(Debug, Clone, PartialEq)]
pub struct QuantumDeclaration {
    span: SourceSpan,
    ty: QuantumType,
    name: Identifier,
}

impl QuantumDeclaration {
    #[must_use]
    pub const fn new(span: SourceSpan, ty: QuantumType, name: Identifier) -> Self {
        Self { span, ty, name }
    }

    #[must_use]
    pub const fn ty(&self) -> &QuantumType {
        &self.ty
    }

    #[must_use]
    pub const fn name(&self) -> &Identifier {
        &self.name
    }
}

/// A classical variable declaration with an optional initializer.
#[derive(Debug, Clone, PartialEq)]
pub struct ClassicalDeclaration {
    span: SourceSpan,
    qualifier: Option<TypeQualifier>,
    ty: ScalarType,
    name: Identifier,
    initializer: Option<Expression>,
}

impl ClassicalDeclaration {
    #[must_use]
    pub const fn new(
        span: SourceSpan,
        qualifier: Option<TypeQualifier>,
        ty: ScalarType,
        name: Identifier,
        initializer: Option<Expression>,
    ) -> Self {
        Self {
            span,
            qualifier,
            ty,
            name,
            initializer,
        }
    }

    #[must_use]
    pub const fn qualifier(&self) -> Option<TypeQualifier> {
        self.qualifier
    }

    #[must_use]
    pub const fn ty(&self) -> &ScalarType {
        &self.ty
    }

    #[must_use]
    pub const fn name(&self) -> &Identifier {
        &self.name
    }

    #[must_use]
    pub const fn initializer(&self) -> Option<&Expression> {
        self.initializer.as_ref()
    }
}

/// `const type name = value;`
#[derive(Debug, Clone, PartialEq)]
pub struct ConstDeclaration {
    span: SourceSpan,
    ty: ScalarType,
    name: Identifier,
    initializer: Expression,
}

impl ConstDeclaration {
    #[must_use]
    pub const fn new(
        span: SourceSpan,
        ty: ScalarType,
        name: Identifier,
        initializer: Expression,
    ) -> Self {
        Self {
            span,
            ty,
            name,
            initializer,
        }
    }

    #[must_use]
    pub const fn ty(&self) -> &ScalarType {
        &self.ty
    }

    #[must_use]
    pub const fn name(&self) -> &Identifier {
        &self.name
    }

    #[must_use]
    pub const fn initializer(&self) -> &Expression {
        &self.initializer
    }
}

/// `input type name;` or `output type name;`
#[derive(Debug, Clone, PartialEq)]
pub struct IoDeclaration {
    span: SourceSpan,
    qualifier: TypeQualifier,
    ty: ScalarType,
    name: Identifier,
    initializer: Option<Expression>,
}

impl IoDeclaration {
    #[must_use]
    pub const fn new(
        span: SourceSpan,
        qualifier: TypeQualifier,
        ty: ScalarType,
        name: Identifier,
        initializer: Option<Expression>,
    ) -> Self {
        Self {
            span,
            qualifier,
            ty,
            name,
            initializer,
        }
    }

    #[must_use]
    pub const fn qualifier(&self) -> TypeQualifier {
        self.qualifier
    }

    #[must_use]
    pub const fn ty(&self) -> &ScalarType {
        &self.ty
    }

    #[must_use]
    pub const fn name(&self) -> &Identifier {
        &self.name
    }

    #[must_use]
    pub const fn initializer(&self) -> Option<&Expression> {
        self.initializer.as_ref()
    }
}

/// `OpenQASM` 2 style `qreg name[n];` or `creg name[n];`
#[derive(Debug, Clone, PartialEq)]
pub struct OldStyleDeclaration {
    span: SourceSpan,
    kind: OldStyleDeclarationKind,
    name: Identifier,
    size: Option<Expression>,
}

impl OldStyleDeclaration {
    #[must_use]
    pub const fn new(
        span: SourceSpan,
        kind: OldStyleDeclarationKind,
        name: Identifier,
        size: Option<Expression>,
    ) -> Self {
        Self {
            span,
            kind,
            name,
            size,
        }
    }

    #[must_use]
    pub const fn kind(&self) -> OldStyleDeclarationKind {
        self.kind
    }

    #[must_use]
    pub const fn name(&self) -> &Identifier {
        &self.name
    }

    #[must_use]
    pub const fn size(&self) -> Option<&Expression> {
        self.size.as_ref()
    }
}

/// `let name = a ++ b;`
#[derive(Debug, Clone, PartialEq)]
pub struct AliasDeclaration {
    span: SourceSpan,
    name: Identifier,
    operands: Vec<Designator>,
}

impl AliasDeclaration {
    #[must_use]
    pub const fn new(span: SourceSpan, name: Identifier, operands: Vec<Designator>) -> Self {
        Self {
            span,
            name,
            operands,
        }
    }

    #[must_use]
    pub const fn name(&self) -> &Identifier {
        &self.name
    }

    #[must_use]
    pub fn operands(&self) -> &[Designator] {
        &self.operands
    }
}

/// A subroutine argument.
#[derive(Debug, Clone, PartialEq)]
pub struct ArgumentDefinition {
    span: SourceSpan,
    qualifier: Option<TypeQualifier>,
    ty: TypeSpecifier,
    name: Identifier,
}

impl ArgumentDefinition {
    #[must_use]
    pub const fn new(
        span: SourceSpan,
        qualifier: Option<TypeQualifier>,
        ty: TypeSpecifier,
        name: Identifier,
    ) -> Self {
        Self {
            span,
            qualifier,
            ty,
            name,
        }
    }

    #[must_use]
    pub const fn qualifier(&self) -> Option<TypeQualifier> {
        self.qualifier
    }

    #[must_use]
    pub const fn ty(&self) -> &TypeSpecifier {
        &self.ty
    }

    #[must_use]
    pub const fn name(&self) -> &Identifier {
        &self.name
    }
}

/// `gate name(params) qubits { body }`
#[derive(Debug, Clone, PartialEq)]
pub struct GateDefinition {
    span: SourceSpan,
    name: Identifier,
    parameters: Vec<Identifier>,
    qubits: Vec<Identifier>,
    body: Vec<Statement>,
}

impl GateDefinition {
    #[must_use]
    pub const fn new(
        span: SourceSpan,
        name: Identifier,
        parameters: Vec<Identifier>,
        qubits: Vec<Identifier>,
        body: Vec<Statement>,
    ) -> Self {
        Self {
            span,
            name,
            parameters,
            qubits,
            body,
        }
    }

    #[must_use]
    pub const fn name(&self) -> &Identifier {
        &self.name
    }

    #[must_use]
    pub fn parameters(&self) -> &[Identifier] {
        &self.parameters
    }

    #[must_use]
    pub fn qubits(&self) -> &[Identifier] {
        &self.qubits
    }

    #[must_use]
    pub fn body(&self) -> &[Statement] {
        &self.body
    }
}

/// A braced block of statements.
#[derive(Debug, Clone, PartialEq)]
pub struct Scope {
    span: SourceSpan,
    statements: Vec<Statement>,
}

impl Scope {
    #[must_use]
    pub const fn new(span: SourceSpan, statements: Vec<Statement>) -> Self {
        Self { span, statements }
    }

    #[must_use]
    pub fn statements(&self) -> &[Statement] {
        &self.statements
    }
}

/// `def name(arguments) -> type { body }`
#[derive(Debug, Clone, PartialEq)]
pub struct DefDefinition {
    span: SourceSpan,
    name: Identifier,
    arguments: Vec<ArgumentDefinition>,
    return_type: Option<ReturnSignature>,
    body: Scope,
}

impl DefDefinition {
    #[must_use]
    pub const fn new(
        span: SourceSpan,
        name: Identifier,
        arguments: Vec<ArgumentDefinition>,
        return_type: Option<ReturnSignature>,
        body: Scope,
    ) -> Self {
        Self {
            span,
            name,
            arguments,
            return_type,
            body,
        }
    }

    #[must_use]
    pub const fn name(&self) -> &Identifier {
        &self.name
    }

    #[must_use]
    pub fn arguments(&self) -> &[ArgumentDefinition] {
        &self.arguments
    }

    #[must_use]
    pub const fn return_type(&self) -> Option<&ReturnSignature> {
        self.return_type.as_ref()
    }

    #[must_use]
    pub const fn body(&self) -> &Scope {
        &self.body
    }
}

/// An argument type of an `extern` declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct ExternArgument {
    span: SourceSpan,
    ty: TypeSpecifier,
}

impl ExternArgument {
    #[must_use]
    pub const fn new(span: SourceSpan, ty: TypeSpecifier) -> Self {
        Self { span, ty }
    }

    #[must_use]
    pub const fn ty(&self) -> &TypeSpecifier {
        &self.ty
    }
}

/// `extern name(types) -> type;`
#[derive(Debug, Clone, PartialEq)]
pub struct ExternDeclaration {
    span: SourceSpan,
    name: Identifier,
    arguments: Vec<ExternArgument>,
    return_type: Option<ReturnSignature>,
}

impl ExternDeclaration {
    #[must_use]
    pub const fn new(
        span: SourceSpan,
        name: Identifier,
        arguments: Vec<ExternArgument>,
        return_type: Option<ReturnSignature>,
    ) -> Self {
        Self {
            span,
            name,
            arguments,
            return_type,
        }
    }

    #[must_use]
    pub const fn name(&self) -> &Identifier {
        &self.name
    }

    #[must_use]
    pub fn arguments(&self) -> &[ExternArgument] {
        &self.arguments
    }

    #[must_use]
    pub const fn return_type(&self) -> Option<&ReturnSignature> {
        self.return_type.as_ref()
    }
}

/// `defcal name(arguments) operands -> type { ... }`; the body is opaque calibration text.
#[derive(Debug, Clone, PartialEq)]
pub struct DefcalDefinition {
    span: SourceSpan,
    name: Identifier,
    arguments: Vec<DefcalArgument>,
    operands: Vec<GateOperand>,
    return_type: Option<ReturnSignature>,
    body: String,
}

impl DefcalDefinition {
    #[must_use]
    pub const fn new(
        span: SourceSpan,
        name: Identifier,
        arguments: Vec<DefcalArgument>,
        operands: Vec<GateOperand>,
        return_type: Option<ReturnSignature>,
        body: String,
    ) -> Self {
        Self {
            span,
            name,
            arguments,
            operands,
            return_type,
            body,
        }
    }

    #[must_use]
    pub const fn name(&self) -> &Identifier {
        &self.name
    }

    #[must_use]
    pub fn arguments(&self) -> &[DefcalArgument] {
        &self.arguments
    }

    #[must_use]
    pub fn operands(&self) -> &[GateOperand] {
        &self.operands
    }

    #[must_use]
    pub const fn return_type(&self) -> Option<&ReturnSignature> {
        self.return_type.as_ref()
    }

    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }
}

/// `cal { ... }`; the body is opaque calibration text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalStatement {
    span: SourceSpan,
    body: String,
}

impl CalStatement {
    #[must_use]
    pub const fn new(span: SourceSpan, body: String) -> Self {
        Self { span, body }
    }

    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }
}

/// `measure a -> b;`
#[derive(Debug, Clone, PartialEq)]
pub struct MeasureAssignmentStatement {
    span: SourceSpan,
    source: MeasureExpression,
    destination: Designator,
}

impl MeasureAssignmentStatement {
    #[must_use]
    pub const fn new(span: SourceSpan, source: MeasureExpression, destination: Designator) -> Self {
        Self {
            span,
            source,
            destination,
        }
    }

    #[must_use]
    pub const fn source(&self) -> &MeasureExpression {
        &self.source
    }

    #[must_use]
    pub const fn destination(&self) -> &Designator {
        &self.destination
    }
}

/// An expression evaluated for its effect.
#[derive(Debug, Clone, PartialEq)]
pub struct ExpressionStatement {
    span: SourceSpan,
    expression: Expression,
}

impl ExpressionStatement {
    #[must_use]
    pub const fn new(span: SourceSpan, expression: Expression) -> Self {
        Self { span, expression }
    }

    #[must_use]
    pub const fn expression(&self) -> &Expression {
        &self.expression
    }
}

/// `reset operands;`
#[derive(Debug, Clone, PartialEq)]
pub struct ResetStatement {
    span: SourceSpan,
    operands: Vec<GateOperand>,
}

impl ResetStatement {
    #[must_use]
    pub const fn new(span: SourceSpan, operands: Vec<GateOperand>) -> Self {
        Self { span, operands }
    }

    #[must_use]
    pub fn operands(&self) -> &[GateOperand] {
        &self.operands
    }
}

/// `barrier operands;`
#[derive(Debug, Clone, PartialEq)]
pub struct BarrierStatement {
    span: SourceSpan,
    operands: Vec<GateOperand>,
}

impl BarrierStatement {
    #[must_use]
    pub const fn new(span: SourceSpan, operands: Vec<GateOperand>) -> Self {
        Self { span, operands }
    }

    #[must_use]
    pub fn operands(&self) -> &[GateOperand] {
        &self.operands
    }
}

/// `nop operands;`
#[derive(Debug, Clone, PartialEq)]
pub struct NopStatement {
    span: SourceSpan,
    operands: Vec<GateOperand>,
}

impl NopStatement {
    #[must_use]
    pub const fn new(span: SourceSpan, operands: Vec<GateOperand>) -> Self {
        Self { span, operands }
    }

    #[must_use]
    pub fn operands(&self) -> &[GateOperand] {
        &self.operands
    }
}

/// `delay[duration] operands;`
#[derive(Debug, Clone, PartialEq)]
pub struct DelayStatement {
    span: SourceSpan,
    duration: Expression,
    operands: Vec<GateOperand>,
}

impl DelayStatement {
    #[must_use]
    pub const fn new(span: SourceSpan, duration: Expression, operands: Vec<GateOperand>) -> Self {
        Self {
            span,
            duration,
            operands,
        }
    }

    #[must_use]
    pub const fn duration(&self) -> &Expression {
        &self.duration
    }

    #[must_use]
    pub fn operands(&self) -> &[GateOperand] {
        &self.operands
    }
}

/// `box[duration] { body }`
#[derive(Debug, Clone, PartialEq)]
pub struct BoxStatement {
    span: SourceSpan,
    designator: Option<Expression>,
    body: Vec<Statement>,
}

impl BoxStatement {
    #[must_use]
    pub const fn new(
        span: SourceSpan,
        designator: Option<Expression>,
        body: Vec<Statement>,
    ) -> Self {
        Self {
            span,
            designator,
            body,
        }
    }

    #[must_use]
    pub const fn designator(&self) -> Option<&Expression> {
        self.designator.as_ref()
    }

    #[must_use]
    pub fn body(&self) -> &[Statement] {
        &self.body
    }
}

/// `if (condition) then else otherwise`
#[derive(Debug, Clone, PartialEq)]
pub struct IfStatement {
    span: SourceSpan,
    condition: Expression,
    then_body: StatementOrScope,
    else_body: Option<StatementOrScope>,
}

impl IfStatement {
    #[must_use]
    pub const fn new(
        span: SourceSpan,
        condition: Expression,
        then_body: StatementOrScope,
        else_body: Option<StatementOrScope>,
    ) -> Self {
        Self {
            span,
            condition,
            then_body,
            else_body,
        }
    }

    #[must_use]
    pub const fn condition(&self) -> &Expression {
        &self.condition
    }

    #[must_use]
    pub const fn then_body(&self) -> &StatementOrScope {
        &self.then_body
    }

    #[must_use]
    pub const fn else_body(&self) -> Option<&StatementOrScope> {
        self.else_body.as_ref()
    }
}

/// `for type name in iterable body`
#[derive(Debug, Clone, PartialEq)]
pub struct ForStatement {
    span: SourceSpan,
    variable_type: ScalarType,
    variable: Identifier,
    iterable: ForIterable,
    body: StatementOrScope,
}

impl ForStatement {
    #[must_use]
    pub const fn new(
        span: SourceSpan,
        variable_type: ScalarType,
        variable: Identifier,
        iterable: ForIterable,
        body: StatementOrScope,
    ) -> Self {
        Self {
            span,
            variable_type,
            variable,
            iterable,
            body,
        }
    }

    #[must_use]
    pub const fn variable_type(&self) -> &ScalarType {
        &self.variable_type
    }

    #[must_use]
    pub const fn variable(&self) -> &Identifier {
        &self.variable
    }

    #[must_use]
    pub const fn iterable(&self) -> &ForIterable {
        &self.iterable
    }

    #[must_use]
    pub const fn body(&self) -> &StatementOrScope {
        &self.body
    }
}

/// `while (condition) body`
#[derive(Debug, Clone, PartialEq)]
pub struct WhileStatement {
    span: SourceSpan,
    condition: Expression,
    body: StatementOrScope,
}

impl WhileStatement {
    #[must_use]
    pub const fn new(span: SourceSpan, condition: Expression, body: StatementOrScope) -> Self {
        Self {
            span,
            condition,
            body,
        }
    }

    #[must_use]
    pub const fn condition(&self) -> &Expression {
        &self.condition
    }

    #[must_use]
    pub const fn body(&self) -> &StatementOrScope {
        &self.body
    }
}

/// `switch (expression) { cases }`
#[derive(Debug, Clone, PartialEq)]
pub struct SwitchStatement {
    span: SourceSpan,
    expression: Expression,
    cases: Vec<SwitchCase>,
}

impl SwitchStatement {
    #[must_use]
    pub const fn new(span: SourceSpan, expression: Expression, cases: Vec<SwitchCase>) -> Self {
        Self {
            span,
            expression,
            cases,
        }
    }

    #[must_use]
    pub const fn expression(&self) -> &Expression {
        &self.expression
    }

    #[must_use]
    pub fn cases(&self) -> &[SwitchCase] {
        &self.cases
    }
}

/// `return value;`
#[derive(Debug, Clone, PartialEq)]
pub struct ReturnStatement {
    span: SourceSpan,
    value: Option<ReturnValue>,
}

impl ReturnStatement {
    #[must_use]
    pub const fn new(span: SourceSpan, value: Option<ReturnValue>) -> Self {
        Self { span, value }
    }

    #[must_use]
    pub const fn value(&self) -> Option<&ReturnValue> {
        self.value.as_ref()
    }
}

/// `break;`, `continue;` or `end;`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlStatement {
    span: SourceSpan,
}

impl ControlStatement {
    #[must_use]
    pub const fn new(span: SourceSpan) -> Self {
        Self { span }
    }
}

/// `include "path";`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncludeStatement {
    span: SourceSpan,
    path: String,
}

impl IncludeStatement {
    #[must_use]
    pub const fn new(span: SourceSpan, path: String) -> Self {
        Self { span, path }
    }

    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }
}

/// `defcalgrammar "name";`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalibrationGrammarStatement {
    span: SourceSpan,
    grammar: String,
}

impl CalibrationGrammarStatement {
    #[must_use]
    pub const fn new(span: SourceSpan, grammar: String) -> Self {
        Self { span, grammar }
    }

    #[must_use]
    pub fn grammar(&self) -> &str {
        &self.grammar
    }
}

/// `pragma text;`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PragmaStatement {
    span: SourceSpan,
    payload: String,
}

impl PragmaStatement {
    #[must_use]
    pub const fn new(span: SourceSpan, payload: String) -> Self {
        Self { span, payload }
    }

    #[must_use]
    pub fn payload(&self) -> &str {
        &self.payload
    }
}

/// `@keyword payload`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Annotation {
    span: SourceSpan,
    keyword: Identifier,
    payload: Option<String>,
}

impl Annotation {
    #[must_use]
    pub const fn new(span: SourceSpan, keyword: Identifier, payload: Option<String>) -> Self {
        Self {
            span,
            keyword,
            payload,
        }
    }

    #[must_use]
    pub const fn keyword(&self) -> &Identifier {
        &self.keyword
    }

    #[must_use]
    pub fn payload(&self) -> Option<&str> {
        self.payload.as_deref()
    }
}

/// A statement preceded by annotations.
#[derive(Debug, Clone, PartialEq)]
pub struct AnnotatedStatement {
    span: SourceSpan,
    annotations: Vec<Annotation>,
    statement: Option<Box<Statement>>,
}

impl AnnotatedStatement {
    /// Creates annotations attached to `statement`, or trailing annotations
    /// at the end of a scope when `statement` is `None`.
    #[must_use]
    pub fn new(
        span: SourceSpan,
        annotations: Vec<Annotation>,
        statement: Option<Statement>,
    ) -> Self {
        Self {
            span,
            annotations,
            statement: statement.map(Box::new),
        }
    }

    #[must_use]
    pub fn annotations(&self) -> &[Annotation] {
        &self.annotations
    }

    /// The statement the annotations apply to, if any.
    #[must_use]
    pub fn statement(&self) -> Option<&Statement> {
        self.statement.as_deref()
    }
}

/// `target op= value;`
#[derive(Debug, Clone, PartialEq)]
pub struct AssignmentStatement {
    span: SourceSpan,
    target: Designator,
    operator: AssignmentOperator,
    value: AssignmentValue,
}

impl AssignmentStatement {
    #[must_use]
    pub const fn new(
        span: SourceSpan,
        target: Designator,
        operator: AssignmentOperator,
        value: AssignmentValue,
    ) -> Self {
        Self {
            span,
            target,
            operator,
            value,
        }
    }

    #[must_use]
    pub const fn target(&self) -> &Designator {
        &self.target
    }

    #[must_use]
    pub const fn operator(&self) -> AssignmentOperator {
        self.operator
    }

    #[must_use]
    pub const fn value(&self) -> &AssignmentValue {
        &self.value
    }
}

/// A vendor or experimental statement form.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtensionStatement {
    span: SourceSpan,
    name: Identifier,
    operands: Vec<GateOperand>,
}

impl ExtensionStatement {
    #[must_use]
    pub const fn new(span: SourceSpan, name: Identifier, operands: Vec<GateOperand>) -> Self {
        Self {
            span,
            name,
            operands,
        }
    }

    #[must_use]
    pub const fn name(&self) -> &Identifier {
        &self.name
    }

    #[must_use]
    pub fn operands(&self) -> &[GateOperand] {
        &self.operands
    }
}

spanned_struct!(
    VersionDeclaration,
    Program,
    Identifier,
    Designator,
    PhysicalQubit,
    MeasureExpression,
    GateCall,
    ReturnSignature,
    QuantumDeclaration,
    ClassicalDeclaration,
    ConstDeclaration,
    IoDeclaration,
    OldStyleDeclaration,
    AliasDeclaration,
    ArgumentDefinition,
    GateDefinition,
    Scope,
    DefDefinition,
    ExternArgument,
    ExternDeclaration,
    DefcalDefinition,
    CalStatement,
    MeasureAssignmentStatement,
    ExpressionStatement,
    ResetStatement,
    BarrierStatement,
    NopStatement,
    DelayStatement,
    BoxStatement,
    IfStatement,
    ForStatement,
    WhileStatement,
    SwitchStatement,
    ReturnStatement,
    ControlStatement,
    IncludeStatement,
    CalibrationGrammarStatement,
    PragmaStatement,
    Annotation,
    AnnotatedStatement,
    AssignmentStatement,
    ExtensionStatement,
);
