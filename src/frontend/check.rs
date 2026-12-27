#![forbid(unsafe_code)]
//! Zamani frontend — checking a source file end to end.
//!
//! File: `src/frontend/check.rs`
//! Edition: Rust 2021
//! Safety: Safe Rust only.
//!
//! # Purpose
//!
//! [`check_source`] runs the frontend over one source text and returns
//! every problem it finds:
//!
//! ```text
//! source ──StandardParser──▶ SourceFile ──declarations──▶ duplicates
//!                                       └─name binding──▶ unresolved names,
//!                                                         unknown structs,
//!                                                         fields and variants,
//!                                                         assignments to
//!                                                         immutable bindings
//! ```
//!
//! Duplicate detection is delegated to the semantic layer's
//! [`validate_declarations`]; diagnostics carry the semantic registry's
//! stable codes such as `ZM-SEM-NAME-001`.
//!
//! # Strict and symbolic regions
//!
//! Function bodies, constants and HDL processes are *strict*: every name
//! they use must be bound by a parameter, a local binding, an item in an
//! enclosing module, an import, or the prelude.
//!
//! Domain regions such as `quantum { ... }` and `hybrid { ... }`, and
//! resource properties, are *symbolic*. The grammar lets them name qubits,
//! capabilities and resources that later stages bind against a target, so
//! an unknown name there is not an error at this stage. Items declared
//! inside a symbolic region, such as a local function, are still strict.
//!
//! A qualified path whose first segment is not a local module or type,
//! such as `quantum::prepare` or `std::io`, names an external namespace and
//! is left to later stages.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};

use crate::frontend::lexer::span::Span;
use crate::frontend::lexer::standard::tokenize;
use crate::frontend::lexer::token::Token;
use crate::frontend::parser::api::ParserService;
use crate::frontend::parser::config::ParserConfig;
use crate::frontend::parser::error::ParseError;
use crate::frontend::parser::grammar::expressions::{ExpressionSyntax, ExpressionSyntaxKind};
use crate::frontend::parser::grammar::patterns::{PatternSyntax, PatternSyntaxKind};
use crate::frontend::parser::source_parser::StandardParser;
use crate::frontend::parser::syntax::{
    Block, ElseBranch, Item, ItemKind, Name, SourceFile, Statement, StatementKind, VariantPayload,
};
use crate::frontend::semantic::diagnostics::codes::DiagnosticCode;
use crate::frontend::semantic::validation::declarations::{
    validate_declarations, DeclarationForm, DeclarationId, DeclarationKind, DeclarationPolicy,
    DeclarationRecord, NamespaceId, SourceLocation,
};

/// Names every program can use without declaring them.
pub const PRELUDE: &[&str] = &[
    "print", "println", "assert", "panic", "len", "sizeof", "Some", "None", "Ok", "Err",
];

/// How serious a diagnostic is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// The program is invalid.
    Error,
    /// The program is valid but probably not what was meant.
    Warning,
}

/// One problem found in a source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckDiagnostic {
    /// Severity.
    pub severity: Severity,
    /// Stable code: a semantic registry code such as `ZM-SEM-NAME-001`, or a
    /// parser code such as `parser.unexpected_token`.
    pub code: Cow<'static, str>,
    /// Human-readable explanation.
    pub message: String,
    /// Where the problem is, when known.
    pub span: Option<Span>,
    /// Other locations involved, such as an earlier declaration.
    pub related: Vec<Span>,
}

impl CheckDiagnostic {
    fn error(code: &DiagnosticCode, message: impl Into<String>, span: Span) -> Self {
        Self {
            severity: Severity::Error,
            code: Cow::Owned(code.as_str().to_owned()),
            message: message.into(),
            span: Some(span),
            related: Vec::new(),
        }
    }
}

/// The outcome of checking one source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckReport {
    /// The syntax tree, complete or partial; `None` when lexing failed.
    pub syntax: Option<SourceFile>,
    /// Problems in source order, syntax errors first.
    pub diagnostics: Vec<CheckDiagnostic>,
}

impl CheckReport {
    /// Whether any diagnostic is an error.
    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error)
    }

    /// Whether the source parsed and checked without errors.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.syntax.is_some() && !self.has_errors()
    }
}

/// Parses and checks `source` with the default parser configuration.
#[must_use]
pub fn check_source(source: &str) -> CheckReport {
    check_source_with(source, &ParserConfig::default())
}

/// Parses and checks `source` with `config`.
///
/// Semantic checks run on whatever parsed, so a file with one syntax error
/// still gets name and declaration checks for the rest.
#[must_use]
pub fn check_source_with(source: &str, config: &ParserConfig) -> CheckReport {
    let Ok(tokens) = tokenize(source) else {
        // Parsing the source again reports the lexical error with its span.
        let result = StandardParser.parse_source(source, config);
        return CheckReport {
            syntax: None,
            diagnostics: syntax_diagnostics(result.errors()),
        };
    };

    let result = StandardParser.parse_tokens(&tokens, config);
    let mut diagnostics = syntax_diagnostics(result.errors());

    let syntax = result.into_value();
    if let Some(file) = &syntax {
        diagnostics.extend(check_syntax(file, &tokens));
    }

    CheckReport {
        syntax,
        diagnostics,
    }
}

fn syntax_diagnostics(errors: &[ParseError]) -> Vec<CheckDiagnostic> {
    errors
        .iter()
        .map(|error| CheckDiagnostic {
            severity: Severity::Error,
            code: Cow::Borrowed(error.kind().stable_code()),
            message: error.to_string(),
            span: error.span(),
            related: Vec::new(),
        })
        .collect()
}

/// Runs the semantic checks on a parsed file.
///
/// `tokens` must be the token stream `file` was parsed from; expression
/// diagnostics take their spans from it.
#[must_use]
pub fn check_syntax(file: &SourceFile, tokens: &[Token<'_>]) -> Vec<CheckDiagnostic> {
    let mut diagnostics = check_declarations(file);

    let mut binder = Binder::new(tokens);
    binder.module_items(&file.items);
    diagnostics.append(&mut binder.diagnostics);

    diagnostics.sort_by_key(|diagnostic| {
        diagnostic.span.map_or((usize::MAX, usize::MAX), |span| {
            (span.start_byte(), span.end_byte())
        })
    });
    diagnostics
}

// =============================================================================
// Declarations
// =============================================================================

/// Collects every declaration and reports duplicates through the semantic
/// layer's declaration validator.
fn check_declarations(file: &SourceFile) -> Vec<CheckDiagnostic> {
    let mut collector = DeclarationCollector::default();
    collector.items(&file.items, "<unit>");

    let result = validate_declarations(collector.records, &DeclarationPolicy::default());

    // The validator reports every member of a conflicting group. Report
    // each later declaration once, pointing back at the earlier ones, so a
    // name declared twice gives one diagnostic.
    result
        .diagnostics
        .into_iter()
        .filter(|diagnostic| {
            diagnostic.related.is_empty()
                || diagnostic
                    .related
                    .iter()
                    .any(|location| location < &diagnostic.primary)
        })
        .map(|diagnostic| {
            let span = collector
                .spans
                .get(&(diagnostic.primary.start, diagnostic.primary.end))
                .copied();
            let related = diagnostic
                .related
                .iter()
                .filter(|location| *location < &diagnostic.primary)
                .filter_map(|location| collector.spans.get(&(location.start, location.end)))
                .copied()
                .collect();
            CheckDiagnostic {
                severity: Severity::Error,
                code: Cow::Owned(DiagnosticCode::NAME_DUPLICATE.as_str().to_owned()),
                message: format!("{} ({})", diagnostic.message, diagnostic.code),
                span,
                related,
            }
        })
        .collect()
}

#[derive(Default)]
struct DeclarationCollector {
    records: Vec<DeclarationRecord>,
    /// Lexer spans by byte range, to map validator locations back.
    spans: BTreeMap<(u64, u64), Span>,
}

impl DeclarationCollector {
    fn declare(
        &mut self,
        name: &Name,
        kind: &str,
        namespace: &str,
        scope: &str,
        form: DeclarationForm,
    ) {
        let start = u64::try_from(name.span.start_byte()).unwrap_or(u64::MAX);
        let end = u64::try_from(name.span.end_byte()).unwrap_or(u64::MAX);
        self.spans.insert((start, end), name.span);

        let id = DeclarationId::new(format!("{scope}#{start}"));
        self.records.push(DeclarationRecord::new(
            id,
            name.as_str(),
            DeclarationKind::new(kind),
            NamespaceId::new(namespace),
            scope,
            SourceLocation::new("source", start, end),
            form,
        ));
    }

    fn items(&mut self, items: &[Item], scope: &str) {
        for item in items {
            self.item(item, scope);
        }
    }

    fn item(&mut self, item: &Item, scope: &str) {
        let definition = DeclarationForm::Definition;

        match &item.kind {
            ItemKind::Module(module) => {
                let form = if module.items.is_some() {
                    definition
                } else {
                    DeclarationForm::Declaration
                };
                self.declare(&module.name, "module", "module", scope, form);
                if let Some(items) = &module.items {
                    self.items(items, &format!("{scope}::{}", module.name.as_str()));
                }
            }
            ItemKind::Struct(item) => {
                self.declare(&item.name, "struct", "type", scope, definition);
                let inner = format!("{scope}::{}", item.name.as_str());
                for field in &item.fields {
                    self.declare(&field.name, "field", "field", &inner, definition);
                }
            }
            ItemKind::Enum(item) => {
                self.declare(&item.name, "enum", "type", scope, definition);
                let inner = format!("{scope}::{}", item.name.as_str());
                for variant in &item.variants {
                    self.declare(&variant.name, "variant", "variant", &inner, definition);
                    if let VariantPayload::Struct(fields) = &variant.payload {
                        let fields_scope = format!("{inner}::{}", variant.name.as_str());
                        for field in fields {
                            self.declare(&field.name, "field", "field", &fields_scope, definition);
                        }
                    }
                }
            }
            ItemKind::TypeAlias(alias) => {
                self.declare(&alias.name, "type alias", "type", scope, definition);
            }
            ItemKind::Const(item) => {
                self.declare(&item.name, "constant", "value", scope, definition);
            }
            ItemKind::Function(function) => {
                self.declare(&function.name, "function", "value", scope, definition);
                let inner = format!("{scope}::{}()", function.name.as_str());
                for parameter in &function.parameters {
                    self.declare(
                        &parameter.name,
                        "parameter",
                        "parameter",
                        &inner,
                        definition,
                    );
                }
                self.block(&function.body, &inner);
            }
            ItemKind::Resource(resource) => {
                self.declare(&resource.name, "resource", "resource", scope, definition);
                let inner = format!("{scope}::{}", resource.name.as_str());
                for property in &resource.properties {
                    self.declare(&property.name, "property", "property", &inner, definition);
                }
            }
            ItemKind::Port(port) => {
                self.declare(&port.name, "port", "value", scope, definition);
            }
            ItemKind::Process(process) => {
                self.declare(&process.name, "process", "process", scope, definition);
                self.block(
                    &process.body,
                    &format!("{scope}::{}", process.name.as_str()),
                );
            }
            ItemKind::Domain(domain) => {
                let inner = format!(
                    "{scope}::{}@{}",
                    domain.name.as_str(),
                    item.span.start_byte()
                );
                self.block(&domain.body, &inner);
            }
            ItemKind::Use(item) => {
                if let Some(name) = item.alias.as_ref().or_else(|| item.path.last()) {
                    if !item.glob {
                        self.declare(name, "import", "import", scope, definition);
                    }
                }
            }
        }
    }

    /// Declarations inside a block: its items, at any statement depth.
    fn block(&mut self, block: &Block, scope: &str) {
        let inner = format!("{scope}{{{}}}", block.span.start_byte());
        for statement in &block.statements {
            self.statement(statement, &inner);
        }
    }

    fn statement(&mut self, statement: &Statement, scope: &str) {
        match &statement.kind {
            StatementKind::Item(item) => self.item(item, scope),
            StatementKind::If {
                then_block,
                else_branch,
                ..
            } => {
                self.block(then_block, scope);
                match else_branch.as_deref() {
                    Some(ElseBranch::Block(block)) => self.block(block, scope),
                    Some(ElseBranch::If(statement)) => self.statement(statement, scope),
                    None => {}
                }
            }
            StatementKind::While { body, .. }
            | StatementKind::Loop { body }
            | StatementKind::For { body, .. }
            | StatementKind::When { body, .. }
            | StatementKind::Block(body) => self.block(body, scope),
            _ => {}
        }
    }
}

// =============================================================================
// Name binding
// =============================================================================

/// What a name is bound to.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Binding {
    /// A function, constant, resource or other value item.
    Value,
    /// A struct with its field names.
    Struct(Vec<String>),
    /// An enum with its variant names.
    Enum(Vec<String>),
    /// A type alias.
    TypeAlias,
    /// A module and the names it declares.
    Module(HashMap<String, Self>),
    /// An imported name, whose target later stages resolve.
    Import,
    /// An HDL port or signal; assignable.
    Port,
    /// A parameter or local binding.
    Local {
        /// Whether assignment is allowed.
        mutable: bool,
        /// Whether the binding was declared without a value, which allows
        /// one later assignment.
        deferred: bool,
    },
}

/// Whether names in a region must resolve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Region {
    Strict,
    Symbolic,
}

struct Binder<'tokens, 'src> {
    tokens: &'tokens [Token<'src>],
    scopes: Vec<HashMap<String, Binding>>,
    diagnostics: Vec<CheckDiagnostic>,
}

impl<'tokens, 'src> Binder<'tokens, 'src> {
    const fn new(tokens: &'tokens [Token<'src>]) -> Self {
        Self {
            tokens,
            scopes: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    fn span_of(&self, expression: &ExpressionSyntax) -> Span {
        span_of_range(self.tokens, expression.tokens.start, expression.tokens.end)
    }

    /// Binds a module body: every item is visible throughout the module,
    /// whatever its position.
    fn module_items(&mut self, items: &[Item]) {
        self.scopes.push(module_scope(items));
        for item in items {
            self.item(item);
        }
        self.scopes.pop();
    }

    fn item(&mut self, item: &Item) {
        match &item.kind {
            ItemKind::Module(module) => {
                if let Some(items) = &module.items {
                    self.module_items(items);
                }
            }
            ItemKind::Const(item) => self.expression(&item.value, Region::Strict),
            ItemKind::Function(function) => {
                let mut parameters = HashMap::new();
                for parameter in &function.parameters {
                    parameters.insert(
                        parameter.name.text.clone(),
                        Binding::Local {
                            mutable: parameter.mutable,
                            deferred: false,
                        },
                    );
                }
                self.scopes.push(parameters);
                self.block(&function.body, Region::Strict);
                self.scopes.pop();
            }
            ItemKind::Process(process) => {
                for event in &process.sensitivity {
                    if !matches!(self.lookup(event.signal.as_str()), Some(Binding::Port)) {
                        self.diagnostics.push(CheckDiagnostic::error(
                            &DiagnosticCode::NAME_UNRESOLVED,
                            format!(
                                "`{}` in the sensitivity list is not a port or signal of this module",
                                event.signal.as_str()
                            ),
                            event.signal.span,
                        ));
                    }
                }
                self.block(&process.body, Region::Strict);
            }
            ItemKind::Domain(domain) => self.block(&domain.body, Region::Symbolic),
            ItemKind::Enum(item) => {
                for variant in &item.variants {
                    if let Some(value) = &variant.discriminant {
                        self.expression(value, Region::Strict);
                    }
                }
            }
            ItemKind::Use(_)
            | ItemKind::Struct(_)
            | ItemKind::TypeAlias(_)
            | ItemKind::Resource(_)
            | ItemKind::Port(_) => {}
        }
    }

    fn block(&mut self, block: &Block, region: Region) {
        // Items declared in a block are visible throughout it.
        let items = block
            .statements
            .iter()
            .filter_map(|statement| match &statement.kind {
                StatementKind::Item(item) => Some(item.as_ref()),
                _ => None,
            });
        self.scopes.push(module_scope(items));

        for statement in &block.statements {
            self.statement(statement, region);
        }

        self.scopes.pop();
    }

    fn statement(&mut self, statement: &Statement, region: Region) {
        match &statement.kind {
            StatementKind::Let {
                mutable,
                pattern,
                value,
                ..
            } => {
                if let Some(value) = value {
                    self.expression(value, region);
                }
                let binding = Binding::Local {
                    mutable: *mutable,
                    deferred: value.is_none(),
                };
                self.bind_pattern(pattern, &binding);
            }
            StatementKind::Expression { expression, .. } => self.expression(expression, region),
            StatementKind::Return(value) => {
                if let Some(value) = value {
                    self.expression(value, region);
                }
            }
            StatementKind::Break | StatementKind::Continue => {}
            StatementKind::If {
                condition,
                then_block,
                else_branch,
            } => {
                self.expression(condition, region);
                self.block(then_block, region);
                match else_branch.as_deref() {
                    Some(ElseBranch::Block(block)) => self.block(block, region),
                    Some(ElseBranch::If(statement)) => self.statement(statement, region),
                    None => {}
                }
            }
            StatementKind::While { condition, body } | StatementKind::When { condition, body } => {
                self.expression(condition, region);
                self.block(body, region);
            }
            StatementKind::Loop { body } | StatementKind::Block(body) => self.block(body, region),
            StatementKind::For {
                pattern,
                iterable,
                body,
            } => {
                self.expression(iterable, region);
                self.scopes.push(HashMap::new());
                self.bind_pattern(
                    pattern,
                    &Binding::Local {
                        mutable: false,
                        deferred: false,
                    },
                );
                self.block(body, region);
                self.scopes.pop();
            }
            StatementKind::Item(item) => self.item(item),
            StatementKind::Apply {
                operation,
                parameters,
                operands,
            } => {
                self.expression(operation, region);
                for argument in parameters.iter().flatten().chain(operands) {
                    self.expression(argument, region);
                }
            }
            StatementKind::Measure {
                targets,
                destination,
                options,
            } => {
                for target in targets.iter().chain(destination) {
                    self.expression(target, region);
                }
                for option in options {
                    self.expression(&option.value, region);
                }
            }
            StatementKind::Clause { value, .. } => self.expression(value, region),
        }
    }

    fn expression(&mut self, expression: &ExpressionSyntax, region: Region) {
        let mut stack = vec![expression];

        // An explicit stack keeps deeply nested expressions off the call stack.
        while let Some(expression) = stack.pop() {
            match &expression.kind {
                ExpressionSyntaxKind::Identifier { name } => {
                    self.use_name(name, expression, region);
                }
                ExpressionSyntaxKind::Path { segments } => {
                    self.use_path(segments, expression, region);
                }
                ExpressionSyntaxKind::Literal { .. } => {}
                ExpressionSyntaxKind::Unary { operand, .. } => stack.push(operand),
                ExpressionSyntaxKind::Binary { left, right, .. } => {
                    stack.push(right);
                    stack.push(left);
                }
                ExpressionSyntaxKind::Assignment { target, value, .. } => {
                    self.assign(target, region);
                    stack.push(value);
                    stack.push(target);
                }
                ExpressionSyntaxKind::Conditional {
                    condition,
                    then_value,
                    else_value,
                } => {
                    stack.push(else_value);
                    stack.push(then_value);
                    stack.push(condition);
                }
                ExpressionSyntaxKind::Group { expression } => stack.push(expression),
                ExpressionSyntaxKind::Tuple { elements }
                | ExpressionSyntaxKind::Array { elements } => {
                    stack.extend(elements.iter().rev());
                }
                ExpressionSyntaxKind::Call { callee, arguments } => {
                    stack.extend(arguments.iter().rev());
                    stack.push(callee);
                }
                ExpressionSyntaxKind::MemberAccess { object, .. } => stack.push(object),
                ExpressionSyntaxKind::Index { object, index } => {
                    stack.push(index);
                    stack.push(object);
                }
                ExpressionSyntaxKind::StructLiteral { path, fields } => {
                    self.struct_literal(path, fields, expression, region);
                    stack.extend(fields.iter().rev().map(|field| &field.value));
                }
                ExpressionSyntaxKind::Cast { value, .. } => stack.push(value),
            }
        }
    }

    fn use_name(&mut self, name: &str, expression: &ExpressionSyntax, region: Region) {
        if region == Region::Strict && self.lookup(name).is_none() && !PRELUDE.contains(&name) {
            self.report_unresolved(name, expression);
        }
    }

    fn use_path(&mut self, segments: &[String], expression: &ExpressionSyntax, region: Region) {
        let Some((first, rest)) = segments.split_first() else {
            return;
        };

        let Some(mut binding) = self.lookup(first).cloned() else {
            // An external namespace such as `std` or `quantum`.
            return;
        };

        for (index, segment) in rest.iter().enumerate() {
            let next = match &binding {
                Binding::Module(members) => members.get(segment).cloned(),
                Binding::Enum(variants) if variants.contains(segment) => Some(Binding::Value),
                Binding::Enum(_) => None,
                // Members of other items are resolved by later stages.
                _ => return,
            };

            let Some(next) = next else {
                if region == Region::Strict {
                    let owner = segments[..=index].join("::");
                    self.diagnostics.push(CheckDiagnostic::error(
                        &DiagnosticCode::NAME_UNRESOLVED,
                        format!("`{owner}` has no member named `{segment}`"),
                        self.span_of(expression),
                    ));
                }
                return;
            };
            binding = next;
        }
    }

    fn struct_literal(
        &mut self,
        path: &[String],
        fields: &[crate::frontend::parser::grammar::expressions::FieldInitializerSyntax],
        expression: &ExpressionSyntax,
        region: Region,
    ) {
        if region != Region::Strict {
            return;
        }

        let binding = match path {
            [name] => self.lookup(name).cloned(),
            [first, rest @ ..] => {
                let mut binding = self.lookup(first).cloned();
                for segment in rest {
                    binding = match binding {
                        Some(Binding::Module(members)) => members.get(segment).cloned(),
                        _ => None,
                    };
                }
                // An unknown first segment is an external namespace.
                if self.lookup(first).is_none() {
                    return;
                }
                binding
            }
            [] => return,
        };

        let name = path.join("::");
        match binding {
            Some(Binding::Struct(declared)) => {
                for field in fields {
                    if !declared.contains(&field.name) {
                        self.diagnostics.push(CheckDiagnostic::error(
                            &DiagnosticCode::NAME_UNRESOLVED,
                            format!("struct `{name}` has no field named `{}`", field.name),
                            self.span_of(&field.value),
                        ));
                    }
                }
            }
            Some(Binding::TypeAlias | Binding::Import) => {}
            Some(_) => self.diagnostics.push(CheckDiagnostic::error(
                &DiagnosticCode::TYPE_UNKNOWN,
                format!("`{name}` is not a struct"),
                self.span_of(expression),
            )),
            None => self.diagnostics.push(CheckDiagnostic::error(
                &DiagnosticCode::TYPE_UNKNOWN,
                format!("cannot find struct `{name}` in this scope"),
                self.span_of(expression),
            )),
        }
    }

    /// Checks that the target of an assignment may be assigned.
    fn assign(&mut self, target: &ExpressionSyntax, region: Region) {
        let ExpressionSyntaxKind::Identifier { name } = &target.kind else {
            return;
        };
        if region != Region::Strict {
            return;
        }

        let Some((scope_index, binding)) = self.lookup_with_scope(name) else {
            return;
        };

        match binding {
            Binding::Local {
                mutable: false,
                deferred: true,
            } => {
                // The one permitted assignment completes the binding.
                self.scopes[scope_index].insert(
                    name.clone(),
                    Binding::Local {
                        mutable: false,
                        deferred: false,
                    },
                );
            }
            Binding::Local { mutable: false, .. } => {
                self.diagnostics.push(CheckDiagnostic::error(
                    &DiagnosticCode::VALUE_USE_VIOLATION,
                    format!("cannot assign to `{name}`: it is not declared `mut`"),
                    self.span_of(target),
                ));
            }
            Binding::Local { mutable: true, .. } | Binding::Port | Binding::Import => {}
            _ => {
                self.diagnostics.push(CheckDiagnostic::error(
                    &DiagnosticCode::VALUE_USE_VIOLATION,
                    format!("cannot assign to `{name}`: it is not a variable"),
                    self.span_of(target),
                ));
            }
        }
    }

    fn bind_pattern(&mut self, pattern: &PatternSyntax, binding: &Binding) {
        let mut stack = vec![pattern];
        while let Some(pattern) = stack.pop() {
            match &pattern.kind {
                PatternSyntaxKind::Identifier { name }
                | PatternSyntaxKind::Rest {
                    binding: Some(name),
                } => self.bind(name, binding),
                PatternSyntaxKind::Binding { name, pattern } => {
                    self.bind(name, binding);
                    stack.push(pattern);
                }
                PatternSyntaxKind::Reference { pattern, .. }
                | PatternSyntaxKind::Group { pattern }
                | PatternSyntaxKind::Type { pattern, .. } => stack.push(pattern),
                PatternSyntaxKind::Tuple { elements }
                | PatternSyntaxKind::Sequence { elements } => stack.extend(elements),
                PatternSyntaxKind::Or { alternatives } => stack.extend(alternatives),
                PatternSyntaxKind::Struct { fields, .. } => {
                    stack.extend(fields.iter().map(|field| &field.pattern));
                }
                PatternSyntaxKind::Variant { payload, .. } => {
                    stack.extend(payload.iter().flatten());
                }
                _ => {}
            }
        }
    }

    fn bind(&mut self, name: &str, binding: &Binding) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_owned(), binding.clone());
        }
    }

    fn lookup(&self, name: &str) -> Option<&Binding> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }

    fn lookup_with_scope(&self, name: &str) -> Option<(usize, Binding)> {
        self.scopes
            .iter()
            .enumerate()
            .rev()
            .find_map(|(index, scope)| scope.get(name).map(|binding| (index, binding.clone())))
    }

    fn report_unresolved(&mut self, name: &str, expression: &ExpressionSyntax) {
        self.diagnostics.push(CheckDiagnostic::error(
            &DiagnosticCode::NAME_UNRESOLVED,
            format!("cannot find `{name}` in this scope"),
            self.span_of(expression),
        ));
    }
}

/// The names a list of items declares, as one scope.
fn module_scope<'a>(items: impl IntoIterator<Item = &'a Item>) -> HashMap<String, Binding> {
    let mut scope = HashMap::new();

    for item in items {
        let entry = match &item.kind {
            ItemKind::Module(module) => Some((
                module.name.text.clone(),
                Binding::Module(
                    module
                        .items
                        .as_deref()
                        .map(module_scope)
                        .unwrap_or_default(),
                ),
            )),
            ItemKind::Struct(item) => Some((
                item.name.text.clone(),
                Binding::Struct(
                    item.fields
                        .iter()
                        .map(|field| field.name.text.clone())
                        .collect(),
                ),
            )),
            ItemKind::Enum(item) => Some((
                item.name.text.clone(),
                Binding::Enum(
                    item.variants
                        .iter()
                        .map(|variant| variant.name.text.clone())
                        .collect(),
                ),
            )),
            ItemKind::TypeAlias(alias) => Some((alias.name.text.clone(), Binding::TypeAlias)),
            ItemKind::Const(item) => Some((item.name.text.clone(), Binding::Value)),
            ItemKind::Function(function) => Some((function.name.text.clone(), Binding::Value)),
            ItemKind::Resource(resource) => Some((resource.name.text.clone(), Binding::Value)),
            ItemKind::Port(port) => Some((port.name.text.clone(), Binding::Port)),
            ItemKind::Use(item) if !item.glob => item
                .alias
                .as_ref()
                .or_else(|| item.path.last())
                .map(|name| (name.text.clone(), Binding::Import)),
            ItemKind::Use(_) | ItemKind::Process(_) | ItemKind::Domain(_) => None,
        };

        if let Some((name, binding)) = entry {
            scope.entry(name).or_insert(binding);
        }
    }

    scope
}

/// The source span covered by a token range.
fn span_of_range(tokens: &[Token<'_>], start: usize, end: usize) -> Span {
    let first = tokens.get(start);
    let last = end.checked_sub(1).and_then(|index| tokens.get(index));

    match (first, last) {
        (Some(first), Some(last)) => {
            Span::try_new(first.span().start(), last.span().end()).unwrap_or_else(|_| *first.span())
        }
        (Some(first), None) => *first.span(),
        _ => Span::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURES: &[&str] = &[
        "minimal.zm",
        "classical.zm",
        "quantum.zm",
        "hybrid.zm",
        "hdl.zm",
        "poco-reaf.zm",
        "root.zm",
    ];

    fn codes(source: &str) -> Vec<String> {
        check_source(source)
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code.to_string())
            .collect()
    }

    fn messages(source: &str) -> Vec<String> {
        check_source(source)
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.message.clone())
            .collect()
    }

    fn assert_clean(source: &str) {
        let report = check_source(source);
        assert!(report.is_ok(), "{:#?}", report.diagnostics);
    }

    const UNRESOLVED: &str = "ZM-SEM-NAME-001";
    const DUPLICATE: &str = "ZM-SEM-NAME-002";
    const IMMUTABLE: &str = "ZM-SEM-VALUE-001";
    const NOT_A_STRUCT: &str = "ZM-SEM-TYPE-003";

    #[test]
    fn every_fixture_checks_without_diagnostics() {
        let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/frontend/parser/tests/fixtures");
        for name in FIXTURES {
            let source =
                std::fs::read_to_string(directory.join(name)).expect("fixture is readable");
            let report = check_source(&source);
            assert!(report.is_ok(), "{name}: {:#?}", report.diagnostics);
        }
    }

    #[test]
    fn duplicate_functions_in_one_module_are_reported_with_both_locations() {
        let source = "module m { fn f() {} fn f() {} }";
        let report = check_source(source);
        let [diagnostic] = report.diagnostics.as_slice() else {
            panic!("expected one diagnostic: {:#?}", report.diagnostics);
        };
        assert_eq!(diagnostic.code, DUPLICATE);
        assert_eq!(diagnostic.related.len(), 1);
    }

    #[test]
    fn same_name_in_different_namespaces_or_modules_is_allowed() {
        assert_clean(
            "struct Point { x: i64; } fn Point() {} module a { fn f() {} } module b { fn f() {} }",
        );
    }

    #[test]
    fn duplicate_fields_variants_and_parameters_are_reported() {
        assert_eq!(codes("struct P { x: i64; x: i64; }"), [DUPLICATE]);
        assert_eq!(codes("enum E { A, A }"), [DUPLICATE]);
        assert_eq!(codes("fn f(a: i64, a: i64) {}"), [DUPLICATE]);
    }

    #[test]
    fn a_module_declaration_and_its_definition_may_coexist() {
        assert_clean("module m; module m { fn f() {} }");
    }

    #[test]
    fn unresolved_names_in_functions_are_reported() {
        assert_eq!(codes("fn f() -> i64 { return missing + 1; }"), [UNRESOLVED]);
        assert!(messages("fn f() { g(); }")[0].contains("`g`"));
    }

    #[test]
    fn parameters_locals_items_and_prelude_names_resolve() {
        assert_clean(
            "const LIMIT: i64 = 10;
             fn helper(x: i64) -> i64 { return x; }
             fn f(a: i64) -> i64 {
                 let b = a + LIMIT;
                 println(b);
                 return helper(b);
             }",
        );
    }

    #[test]
    fn items_are_visible_before_their_declaration() {
        assert_clean("fn f() { g(); } fn g() {}");
        assert_clean("fn outer() { inner(); fn inner() {} }");
    }

    #[test]
    fn let_bindings_are_visible_only_after_the_let() {
        assert_eq!(codes("fn f() { let a = b; let b = 1; }"), [UNRESOLVED]);
    }

    #[test]
    fn loop_bindings_do_not_escape_the_loop() {
        assert_eq!(
            codes("fn f(items: Vec<i64>) { for item in items { println(item); } println(item); }"),
            [UNRESOLVED]
        );
    }

    #[test]
    fn block_locals_do_not_escape_the_block() {
        assert_eq!(
            codes("fn f() { { let inner = 1; } println(inner); }"),
            [UNRESOLVED]
        );
    }

    #[test]
    fn symbolic_regions_may_name_unbound_operands() {
        assert_clean("quantum { apply standard::hadamard(q0); measure q0 -> result; }");
        assert_clean("hybrid { requires qubits >= needed; hint locality; }");
    }

    #[test]
    fn functions_inside_symbolic_regions_are_still_strict() {
        assert_eq!(codes("hybrid { fn local() { missing(); } }"), [UNRESOLVED]);
    }

    #[test]
    fn assigning_an_immutable_binding_is_reported() {
        assert_eq!(codes("fn f() { let a = 1; a = 2; }"), [IMMUTABLE]);
        assert_clean("fn f() { let mut a = 1; a = 2; a += 1; }");
        assert_eq!(codes("fn f(a: i64) { a = 2; }"), [IMMUTABLE]);
        assert_clean("fn f(mut a: i64) { a = 2; }");
    }

    #[test]
    fn a_binding_declared_without_a_value_may_be_assigned_once() {
        assert_clean("fn f(flag: bool) { let a: i64; a = 1; }");
        assert_eq!(codes("fn f() { let a: i64; a = 1; a = 2; }"), [IMMUTABLE]);
    }

    #[test]
    fn assigning_a_function_is_reported() {
        assert_eq!(codes("fn g() {} fn f() { g = 1; }"), [IMMUTABLE]);
    }

    #[test]
    fn struct_literals_must_name_a_struct_and_its_fields() {
        assert_clean("struct P { x: i64; y: i64; } fn f() { let p = P { x: 1, y: 2 }; }");
        assert_eq!(
            codes("struct P { x: i64; } fn f() { let p = P { x: 1, z: 2 }; }"),
            [UNRESOLVED]
        );
        assert_eq!(codes("fn f() { let p = Q { x: 1 }; }"), [NOT_A_STRUCT]);
        assert_eq!(
            codes("fn Q() {} fn f() { let p = Q { x: 1 }; }"),
            [NOT_A_STRUCT]
        );
    }

    #[test]
    fn enum_paths_must_name_a_variant() {
        assert_clean("enum D { North, South } fn f() { let d = D::North; }");
        assert_eq!(
            codes("enum D { North, South } fn f() { let d = D::Up; }"),
            [UNRESOLVED]
        );
    }

    #[test]
    fn module_paths_must_name_a_member_and_external_paths_are_left_alone() {
        assert_clean("module math { fn square(x: i64) -> i64 { return x * x; } } fn f() -> i64 { return math::square(2); }");
        assert_eq!(
            codes("module math { fn square(x: i64) -> i64 { return x; } } fn f() -> i64 { return math::sqaure(2); }"),
            [UNRESOLVED]
        );
        assert_clean("fn f() { std::io::flush(); }");
    }

    #[test]
    fn imports_bind_their_last_segment_or_alias() {
        assert_clean(
            "use std::io; use std::fmt as format; fn f() { io::flush(); format::write(); }",
        );
    }

    #[test]
    fn hdl_sensitivity_lists_must_name_ports() {
        let source = "module unit { input clk; signal state; sequential tick @(posedge clock) { state = clk; } }";
        let report = check_source(source);
        assert_eq!(
            report
                .diagnostics
                .iter()
                .map(|diagnostic| diagnostic.code.as_ref())
                .collect::<Vec<_>>(),
            [UNRESOLVED]
        );
        assert!(report.diagnostics[0].message.contains("`clock`"));
    }

    #[test]
    fn hdl_processes_may_assign_ports_and_signals() {
        assert_clean("module unit { input a; output b; combinational logic { b = a; } }");
    }

    #[test]
    fn semantic_checks_still_run_when_part_of_the_file_fails_to_parse() {
        let report = check_source("fn broken( {} fn f() { missing(); }");
        assert!(report.syntax.is_some());
        let codes: Vec<_> = report
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code.as_ref())
            .collect();
        assert!(codes.contains(&"parser.unexpected_token"), "{codes:?}");
        assert!(codes.contains(&UNRESOLVED), "{codes:?}");
    }

    #[test]
    fn lexical_failures_have_no_syntax_tree() {
        let report = check_source("let s = \"unterminated");
        assert!(report.syntax.is_none());
        assert!(report.has_errors());
        assert_eq!(report.diagnostics[0].code, "parser.lexical_failure");
    }

    #[test]
    fn diagnostics_point_at_the_offending_text() {
        let source = "fn f() { return missing; }";
        let report = check_source(source);
        let span = report.diagnostics[0].span.expect("located");
        assert_eq!(&source[span.start_byte()..span.end_byte()], "missing");
    }

    #[test]
    fn diagnostics_are_ordered_by_position() {
        let report = check_source("fn f() { b(); a(); }");
        let names: Vec<_> = report
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.message.clone())
            .collect();
        assert!(
            names[0].contains("`b`") && names[1].contains("`a`"),
            "{names:?}"
        );
    }

    #[test]
    fn deeply_nested_expressions_are_checked_without_recursion() {
        let depth = crate::frontend::parser::source_parser::DEFAULT_MAX_NESTING - 4;
        let source = format!(
            "fn f(x: i64) -> i64 {{ return {}x{}; }}",
            "(".repeat(depth),
            ")".repeat(depth)
        );
        assert_clean(&source);
    }
}
