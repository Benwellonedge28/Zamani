#![forbid(unsafe_code)]
//! Zamani frontend parser — the source syntax tree.
//!
//! File: `src/frontend/parser/syntax.rs`
//! Edition: Rust 2021
//! Safety: Safe Rust only.
//!
//! # Purpose
//!
//! The production parser in [`super::source_parser`] turns a whole Zamani
//! source unit into the tree defined here. The tree is loss-preserving at
//! the level later stages need: every node keeps its source [`Span`], names
//! keep their exact spelling, and expressions, patterns and types reuse the
//! shared grammar productions ([`ExpressionSyntax`], [`PatternSyntax`],
//! [`TypeExpr`] and [`GenericParameters`]) instead of defining competing
//! forms.
//!
//! # Scope
//!
//! This is concrete source syntax. Name resolution, typing, capability and
//! resource checks, and lowering to the canonical identity-based AST happen
//! downstream; nothing here decides whether a program is meaningful.
//!
//! Domain constructs that the grammar introduces with contextual words
//! (quantum `apply` and `measure`, hybrid `requires` and `prefer` clauses,
//! HDL ports and processes, and resource declarations) have their own node
//! kinds so downstream stages can find them without re-reading tokens.
//! Vocabulary that the grammar leaves open, such as a domain block's name
//! or a measurement option, is kept as data.

use crate::frontend::ast::node::types::type_expr::TypeExpr;
use crate::frontend::lexer::span::Span;

use super::grammar::expressions::ExpressionSyntax;
use super::grammar::generics::{GenericParameters, WhereClause};
use super::grammar::patterns::PatternSyntax;

/// A name and where it appears in the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    /// Exact source spelling.
    pub text: String,
    /// Source location of the name.
    pub span: Span,
}

impl Name {
    /// Creates a name.
    #[must_use]
    pub fn new(text: impl Into<String>, span: Span) -> Self {
        Self {
            text: text.into(),
            span,
        }
    }

    /// The name's spelling.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

/// A complete source unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// Top-level items in source order.
    pub items: Vec<Item>,
    /// Location of the whole unit, from the first token to EOF.
    pub span: Span,
}

impl SourceFile {
    /// Visits every item, including items nested in modules and blocks, in
    /// source order.
    pub fn walk_items<'a>(&'a self, visit: &mut impl FnMut(&'a Item)) {
        for item in &self.items {
            item.walk(visit);
        }
    }

    /// Counts every item in the unit, nested items included.
    #[must_use]
    pub fn item_count(&self) -> usize {
        let mut count = 0;
        self.walk_items(&mut |_| count += 1);
        count
    }
}

/// Declared visibility of an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Visibility {
    /// No visibility modifier.
    #[default]
    Inherited,
    /// `pub` or `public`.
    Public,
    /// `private`.
    Private,
    /// `protected`.
    Protected,
}

/// A top-level or nested item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// Declared visibility.
    pub visibility: Visibility,
    /// Item form.
    pub kind: ItemKind,
    /// Source location, including the visibility modifier.
    pub span: Span,
}

impl Item {
    /// The item's declared name, when it has one.
    #[must_use]
    pub const fn name(&self) -> Option<&Name> {
        match &self.kind {
            ItemKind::Module(module) => Some(&module.name),
            ItemKind::Struct(item) => Some(&item.name),
            ItemKind::Enum(item) => Some(&item.name),
            ItemKind::Const(item) => Some(&item.name),
            ItemKind::Function(function) => Some(&function.name),
            ItemKind::TypeAlias(alias) => Some(&alias.name),
            ItemKind::Resource(resource) => Some(&resource.name),
            ItemKind::Domain(domain) => Some(&domain.name),
            ItemKind::Port(port) => Some(&port.name),
            ItemKind::Process(process) => Some(&process.name),
            ItemKind::Use(_) => None,
        }
    }

    /// Visits this item and every item nested in it, in source order.
    pub fn walk<'a>(&'a self, visit: &mut impl FnMut(&'a Self)) {
        visit(self);
        match &self.kind {
            ItemKind::Module(module) => {
                if let Some(items) = &module.items {
                    for item in items {
                        item.walk(visit);
                    }
                }
            }
            ItemKind::Function(function) => function.body.walk_items(visit),
            ItemKind::Domain(domain) => domain.body.walk_items(visit),
            ItemKind::Process(process) => process.body.walk_items(visit),
            _ => {}
        }
    }
}

/// Item forms.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItemKind {
    /// `module name;` or `module name { items }`.
    Module(ModuleItem),
    /// `use a::b;`, `use a::b as c;` or `import a::b;`.
    Use(UseItem),
    /// `struct Name<T> { field: Type; ... }`.
    Struct(StructItem),
    /// `enum Name { Variant, Variant(Type) }`.
    Enum(EnumItem),
    /// `const NAME: Type = value;`.
    Const(ConstItem),
    /// `fn name<T>(parameters) -> Type { body }`.
    Function(FunctionItem),
    /// `type Name<T> = Type;`.
    TypeAlias(TypeAliasItem),
    /// `resource name;`, `resource name: Type;` or `resource name { ... }`.
    Resource(ResourceItem),
    /// A named domain region such as `quantum { ... }` or `hybrid { ... }`.
    Domain(DomainItem),
    /// An HDL port or signal: `input clk;`, `output result: bit;`.
    Port(PortItem),
    /// An HDL process: `combinational name { ... }` or
    /// `sequential name @(posedge clk) { ... }`.
    Process(ProcessItem),
}

/// A module declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleItem {
    /// Module name.
    pub name: Name,
    /// Inline items, or `None` for `module name;`, which refers to a module
    /// defined elsewhere.
    pub items: Option<Vec<Item>>,
}

/// An import of a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UseItem {
    /// Path segments in source order.
    pub path: Vec<Name>,
    /// Local name given with `as`.
    pub alias: Option<Name>,
    /// Whether the path ends in `::*`.
    pub glob: bool,
}

/// A struct declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructItem {
    /// Struct name.
    pub name: Name,
    /// Generic parameters.
    pub generics: Option<GenericParameters>,
    /// Fields in source order.
    pub fields: Vec<FieldDeclaration>,
}

/// One declared struct field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldDeclaration {
    /// Declared visibility.
    pub visibility: Visibility,
    /// Field name.
    pub name: Name,
    /// Field type.
    pub ty: TypeExpr,
    /// Source location of the field.
    pub span: Span,
}

/// An enum declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumItem {
    /// Enum name.
    pub name: Name,
    /// Generic parameters.
    pub generics: Option<GenericParameters>,
    /// Variants in source order.
    pub variants: Vec<EnumVariant>,
}

/// One enum variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumVariant {
    /// Variant name.
    pub name: Name,
    /// Payload.
    pub payload: VariantPayload,
    /// Explicit discriminant: `Name = value`.
    pub discriminant: Option<ExpressionSyntax>,
    /// Source location of the variant.
    pub span: Span,
}

/// The data an enum variant carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariantPayload {
    /// No payload.
    Unit,
    /// `Name(Type, Type)`.
    Tuple(Vec<TypeExpr>),
    /// `Name { field: Type }`.
    Struct(Vec<FieldDeclaration>),
}

/// A constant declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstItem {
    /// Constant name.
    pub name: Name,
    /// Declared type.
    pub ty: Option<TypeExpr>,
    /// Value.
    pub value: ExpressionSyntax,
}

/// A function declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionItem {
    /// Function name.
    pub name: Name,
    /// Whether the function is declared `async`.
    pub is_async: bool,
    /// Generic parameters.
    pub generics: Option<GenericParameters>,
    /// Parameters in source order.
    pub parameters: Vec<Parameter>,
    /// Declared return type.
    pub return_type: Option<TypeExpr>,
    /// `where` predicates.
    pub where_clause: Option<WhereClause>,
    /// Body.
    pub body: Block,
}

/// One function parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    /// Whether the binding is declared `mut`.
    pub mutable: bool,
    /// Parameter name; `self` for a receiver.
    pub name: Name,
    /// Declared type; `None` only for a bare `self` receiver.
    pub ty: Option<TypeExpr>,
    /// Source location of the parameter.
    pub span: Span,
}

/// A type alias.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeAliasItem {
    /// Alias name.
    pub name: Name,
    /// Generic parameters.
    pub generics: Option<GenericParameters>,
    /// Aliased type.
    pub ty: TypeExpr,
}

/// A resource declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceItem {
    /// Resource name.
    pub name: Name,
    /// Resource kind, written after `:`.
    pub ty: Option<TypeExpr>,
    /// Properties from a `{ name = value; ... }` body.
    pub properties: Vec<Property>,
}

/// A `name = value` entry in a resource body or measurement option list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Property {
    /// Property name.
    pub name: Name,
    /// Property value.
    pub value: ExpressionSyntax,
    /// Source location of the entry.
    pub span: Span,
}

/// A named domain region.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainItem {
    /// Domain name as written, such as `quantum`, `hybrid` or
    /// `mixed_compute`. The vocabulary is open; semantic analysis decides
    /// which domains exist.
    pub name: Name,
    /// Region body.
    pub body: Block,
}

/// Direction of an HDL port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortDirection {
    /// `input`.
    Input,
    /// `output`.
    Output,
    /// `inout`.
    InOut,
    /// `signal`: internal state with no external direction.
    Signal,
}

/// An HDL port or signal declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortItem {
    /// Direction.
    pub direction: PortDirection,
    /// Port name.
    pub name: Name,
    /// Declared type.
    pub ty: Option<TypeExpr>,
}

/// Kind of an HDL process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessKind {
    /// `combinational`: re-evaluated whenever an input changes.
    Combinational,
    /// `sequential`: evaluated on the events in its sensitivity list.
    Sequential,
}

/// An HDL process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessItem {
    /// Process kind.
    pub kind: ProcessKind,
    /// Process name.
    pub name: Name,
    /// Events from `@(...)`, in source order.
    pub sensitivity: Vec<SensitivityEvent>,
    /// Body.
    pub body: Block,
}

/// One entry of an HDL sensitivity list, such as `posedge clk`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensitivityEvent {
    /// Edge qualifier such as `posedge` or `negedge`, as written.
    pub edge: Option<Name>,
    /// Signal name.
    pub signal: Name,
}

/// A braced sequence of statements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// Statements in source order.
    pub statements: Vec<Statement>,
    /// Source location, braces included.
    pub span: Span,
}

impl Block {
    /// Visits every item declared in this block or its nested blocks.
    pub fn walk_items<'a>(&'a self, visit: &mut impl FnMut(&'a Item)) {
        for statement in &self.statements {
            statement.walk_items(visit);
        }
    }
}

/// A statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statement {
    /// Statement form.
    pub kind: StatementKind,
    /// Source location, terminator included.
    pub span: Span,
}

impl Statement {
    /// Visits every item declared in this statement or its nested blocks.
    pub fn walk_items<'a>(&'a self, visit: &mut impl FnMut(&'a Item)) {
        match &self.kind {
            StatementKind::Item(item) => item.walk(visit),
            StatementKind::If {
                then_block,
                else_branch,
                ..
            } => {
                then_block.walk_items(visit);
                match else_branch.as_deref() {
                    Some(ElseBranch::Block(block)) => block.walk_items(visit),
                    Some(ElseBranch::If(statement)) => statement.walk_items(visit),
                    None => {}
                }
            }
            StatementKind::While { body, .. }
            | StatementKind::Loop { body }
            | StatementKind::For { body, .. }
            | StatementKind::When { body, .. }
            | StatementKind::Block(body) => body.walk_items(visit),
            _ => {}
        }
    }
}

/// Statement forms.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StatementKind {
    /// `let mut? pattern: Type = value;`.
    Let {
        /// Whether the binding is declared `mut`.
        mutable: bool,
        /// Bound pattern.
        pattern: PatternSyntax,
        /// Declared type.
        ty: Option<TypeExpr>,
        /// Initial value.
        value: Option<ExpressionSyntax>,
    },
    /// An expression followed by `;`, or the trailing expression of a block.
    Expression {
        /// The expression.
        expression: ExpressionSyntax,
        /// Whether a `;` ended the statement.
        terminated: bool,
    },
    /// `return value?;`.
    Return(Option<ExpressionSyntax>),
    /// `break;`.
    Break,
    /// `continue;`.
    Continue,
    /// `if condition { ... } else ...`.
    If {
        /// Condition.
        condition: ExpressionSyntax,
        /// Body when the condition holds.
        then_block: Block,
        /// `else` branch.
        else_branch: Option<Box<ElseBranch>>,
    },
    /// `while condition { ... }`.
    While {
        /// Loop condition.
        condition: ExpressionSyntax,
        /// Loop body.
        body: Block,
    },
    /// `loop { ... }`.
    Loop {
        /// Loop body.
        body: Block,
    },
    /// `for pattern in iterable { ... }`.
    For {
        /// Bound pattern.
        pattern: PatternSyntax,
        /// Iterated value.
        iterable: ExpressionSyntax,
        /// Loop body.
        body: Block,
    },
    /// `when value { ... }`: run the body once a hybrid value is available.
    When {
        /// Awaited value.
        condition: ExpressionSyntax,
        /// Body.
        body: Block,
    },
    /// A nested `{ ... }` block.
    Block(Block),
    /// A nested item such as a local function.
    Item(Box<Item>),
    /// Quantum `apply operation(parameters)?(operands);`.
    Apply {
        /// Operation name, possibly qualified.
        operation: ExpressionSyntax,
        /// Parameter arguments from the first of two argument lists.
        parameters: Option<Vec<ExpressionSyntax>>,
        /// Target operands.
        operands: Vec<ExpressionSyntax>,
    },
    /// Quantum `measure targets (-> destination)? (with { options })?;`.
    Measure {
        /// Measured targets.
        targets: Vec<ExpressionSyntax>,
        /// Classical destination.
        destination: Option<ExpressionSyntax>,
        /// Measurement options.
        options: Vec<Property>,
    },
    /// A placement clause such as `requires capability("x");`.
    Clause {
        /// Clause kind.
        kind: ClauseKind,
        /// Clause body.
        value: ExpressionSyntax,
    },
}

/// The `else` part of an `if` statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElseBranch {
    /// `else { ... }`.
    Block(Block),
    /// `else if ...`, holding the nested `if` statement.
    If(Box<Statement>),
}

/// Placement and planning clauses inside domain regions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClauseKind {
    /// `requires`: a hard requirement.
    Requires,
    /// `prefer`: a soft preference.
    Prefer,
    /// `constraint`: a condition the plan must satisfy.
    Constraint,
    /// `hint`: advisory information for the planner.
    Hint,
}

impl ClauseKind {
    /// The clause keyword as written in source.
    #[must_use]
    pub const fn keyword(self) -> &'static str {
        match self {
            Self::Requires => "requires",
            Self::Prefer => "prefer",
            Self::Constraint => "constraint",
            Self::Hint => "hint",
        }
    }

    /// The clause for a contextual keyword, if it is one.
    #[must_use]
    pub fn from_keyword(word: &str) -> Option<Self> {
        Some(match word {
            "requires" => Self::Requires,
            "prefer" => Self::Prefer,
            "constraint" => Self::Constraint,
            "hint" => Self::Hint,
            _ => return None,
        })
    }
}
