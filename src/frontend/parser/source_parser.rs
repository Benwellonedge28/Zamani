#![forbid(unsafe_code)]
//! Zamani frontend parser — the production source-unit parser.
//!
//! File: `src/frontend/parser/source_parser.rs`
//! Edition: Rust 2021
//! Safety: Safe Rust only.
//!
//! # Purpose
//!
//! This module turns Zamani source text into the [`SourceFile`] syntax tree
//! and implements [`ParserService`] with it, so callers have one entry point
//! from source to syntax:
//!
//! ```text
//! source ──standard lexer──▶ tokens ──SourceParser──▶ SourceFile
//! ```
//!
//! The parser is hand-written recursive descent. It owns the structure of
//! items, blocks and statements and delegates every shared sub-language to
//! the existing grammar productions: expressions to
//! [`grammar::expressions`](super::grammar::expressions), patterns to
//! [`grammar::patterns`](super::grammar::patterns), types to
//! [`grammar::types`](super::grammar::types) and generic parameter and
//! `where` lists to [`grammar::generics`](super::grammar::generics).
//!
//! # Error recovery
//!
//! A malformed item or statement is reported and skipped: the parser moves
//! to the next `;` at the same brace depth, or stops before the `}` that
//! closes the enclosing block, and carries on. One mistake therefore yields
//! one error instead of a cascade, and the result still holds every item
//! that parsed. A result with errors has status
//! [`ParseStatus::Failed`](super::result::ParseStatus::Failed) and carries
//! the partial tree.
//!
//! # Resource bounds
//!
//! Recursion through nested modules, blocks and statements is bounded by
//! the configured nesting limit, or by [`DEFAULT_MAX_NESTING`] when the
//! configuration leaves it unlimited, so hostile input cannot exhaust the
//! stack. The token, statement and diagnostic limits of
//! [`ParserConfig`] are enforced through a [`ParserBudget`].

use core::num::NonZeroUsize;

use crate::frontend::ast::node::types::type_expr::TypeExpr;
use crate::frontend::lexer::span::Span;
use crate::frontend::lexer::standard::tokenize;
use crate::frontend::lexer::token::Token;
use crate::frontend::lexer::token_kind::TokenKind;
use crate::frontend::lexer::ScannerError;

use super::api::ParserService;
use super::config::ParserConfig;
use super::error::{ParseError, ParseErrorClass, ParseErrorKind};
use super::grammar::expressions::{
    parse_condition_prefix, parse_expression_prefix, ExpressionParseError, ExpressionParserConfig,
    ExpressionSyntax, ExpressionSyntaxKind, SliceTypeCursor,
};
use super::grammar::generics::{
    parse_generic_parameters, parse_where_clause, GenericParameters, GenericParseBudget,
    WhereClause,
};
use super::grammar::patterns::{
    parse_pattern_prefix, PatternParseError, PatternParserConfig, PatternSyntax, PatternSyntaxKind,
};
use super::grammar::types::{parse_type, TypeParseOptions};
use super::limits::{ParserBudget, ParserLimitKind, ParserLimits};
use super::parser::{ParserError, TokenCursor};
use super::result::ParseResult;
use super::syntax::{
    Block, ClauseKind, ConstItem, DomainItem, ElseBranch, EnumItem, EnumVariant, FieldDeclaration,
    FunctionItem, Item, ItemKind, ModuleItem, Name, Parameter, PortDirection, PortItem,
    ProcessItem, ProcessKind, Property, ResourceItem, SensitivityEvent, SourceFile, Statement,
    StatementKind, StructItem, TypeAliasItem, UseItem, VariantPayload, Visibility,
};

/// Nesting bound used when the configuration sets none.
///
/// Each level of module, block or statement nesting costs a few stack
/// frames, about 4.5 KiB per level in an unoptimized build. This bound keeps
/// the deepest accepted program inside a 1 MiB stack, the smallest default
/// main-thread stack among supported targets, with room to spare. It also
/// bounds expression and type nesting. Real programs stay far below it.
pub const DEFAULT_MAX_NESTING: usize = 128;

type PResult<T> = Result<T, ParseError>;

/// The production parser service.
///
/// The service is stateless: every call lexes and parses independently, so
/// one value can be shared freely between threads and calls.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StandardParser;

impl StandardParser {
    /// Creates the service.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl ParserService for StandardParser {
    type Program = SourceFile;
    type Expression = ExpressionSyntax;
    type Type = TypeExpr;
    type Item = Item;

    fn parse_source(&self, source: &str, config: &ParserConfig) -> ParseResult<SourceFile> {
        with_tokens(source, config, |tokens| self.parse_tokens(tokens, config))
    }

    fn parse_tokens(&self, tokens: &[Token<'_>], config: &ParserConfig) -> ParseResult<SourceFile> {
        #[allow(
            clippy::redundant_closure_for_method_calls,
            reason = "the method path is not general over the parser's lifetimes"
        )]
        let parse = |parser: &mut SourceParser<'_, '_>| parser.parse_source_file();
        run_parser(tokens, config, parse)
    }

    fn parse_expression(
        &self,
        source: &str,
        config: &ParserConfig,
    ) -> ParseResult<ExpressionSyntax> {
        with_tokens(source, config, |tokens| {
            run_parser(tokens, config, |parser| {
                let expression = parser.expression()?;
                parser.require_eof()?;
                Ok(expression)
            })
        })
    }

    fn parse_type(&self, source: &str, config: &ParserConfig) -> ParseResult<TypeExpr> {
        with_tokens(source, config, |tokens| {
            run_parser(tokens, config, |parser| {
                let ty = parser.type_expr()?;
                parser.require_eof()?;
                Ok(ty)
            })
        })
    }

    fn parse_item(&self, source: &str, config: &ParserConfig) -> ParseResult<Item> {
        with_tokens(source, config, |tokens| {
            run_parser(tokens, config, |parser| {
                let item = parser.item(ItemContext::Module)?;
                parser.require_eof()?;
                Ok(item)
            })
        })
    }
}

/// Lexes `source` and hands the tokens to `parse`, turning a configuration
/// or lexical failure into a failed result.
fn with_tokens<T>(
    source: &str,
    config: &ParserConfig,
    parse: impl FnOnce(&[Token<'_>]) -> ParseResult<T>,
) -> ParseResult<T> {
    if let Err(error) = config.validate() {
        return failed_with(configuration_error(&error));
    }

    match tokenize(source) {
        Ok(tokens) => parse(&tokens),
        Err(error) => failed_with(lexical_error(&error)),
    }
}

/// Runs `parse` over `tokens` and packages its outcome.
fn run_parser<T>(
    tokens: &[Token<'_>],
    config: &ParserConfig,
    parse: impl FnOnce(&mut SourceParser<'_, '_>) -> PResult<T>,
) -> ParseResult<T> {
    if let Err(error) = config.validate() {
        return failed_with(configuration_error(&error));
    }

    let mut parser = match SourceParser::new(tokens, config) {
        Ok(parser) => parser,
        Err(error) => return failed_with(error),
    };

    let outcome = parse(&mut parser);
    let mut errors = parser.into_errors();

    let mut result = match outcome {
        Ok(value) if errors.is_empty() => ParseResult::complete(value),
        Ok(value) => ParseResult::failed_with_partial(value),
        Err(error) => {
            errors.push(error);
            ParseResult::failed()
        }
    };

    for error in errors {
        result.push_error(error);
    }

    result
}

fn configuration_error(error: &dyn std::error::Error) -> ParseError {
    ParseError::new(
        ParseErrorKind::ConfigurationFailure {
            message: error.to_string(),
        },
        ParseErrorClass::Fatal,
    )
}

fn failed_with<T>(error: ParseError) -> ParseResult<T> {
    let mut result = ParseResult::failed();
    result.push_error(error);
    result
}

fn lexical_error(error: &ScannerError) -> ParseError {
    let span =
        Span::try_new(error.start(), error.end()).unwrap_or_else(|_| Span::at(error.start()));
    ParseError::new(
        ParseErrorKind::LexicalFailure {
            message: error.message().to_owned(),
        },
        ParseErrorClass::Fatal,
    )
    .with_span(span)
}

/// Where an item appears, which decides which item forms are recognised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ItemContext {
    /// At the top of a source unit or inside a module body.
    Module,
    /// Inside a block, among statements.
    Block,
}

/// Recursive-descent parser over one validated token stream.
pub struct SourceParser<'tokens, 'src> {
    cursor: TokenCursor<'tokens, 'src>,
    budget: ParserBudget,
    errors: Vec<ParseError>,
    depth: usize,
    max_nesting: usize,
    max_errors: Option<NonZeroUsize>,
    generic_budget: GenericParseBudget,
}

impl<'tokens, 'src> SourceParser<'tokens, 'src> {
    /// Creates a parser over `tokens`.
    ///
    /// The stream must end with exactly one EOF token and contain no
    /// invalid or error-channel tokens, as produced by the standard lexer.
    ///
    /// # Errors
    ///
    /// Returns a [`ParseError`] when the stream breaks that contract or
    /// already exceeds the configured token limit.
    pub fn new(tokens: &'tokens [Token<'src>], config: &ParserConfig) -> PResult<Self> {
        let cursor = TokenCursor::new(tokens).map_err(|error| {
            ParseError::new(
                ParseErrorKind::InvalidTokenStream {
                    message: error.message,
                },
                ParseErrorClass::Internal,
            )
            .with_span(error.span)
        })?;

        let mut limits = ParserLimits::unlimited();
        limits.tokens = config.limits.tokens_consumed;
        limits.nesting_depth = config.limits.nesting_depth;
        limits.diagnostics = config.limits.diagnostics;
        let budget = ParserBudget::new(limits);
        budget
            .check(ParserLimitKind::Tokens, tokens.len())
            .map_err(|violation| ParseError::resource_limit(violation, None))?;

        let max_nesting = config
            .limits
            .nesting_depth
            .bound()
            .map_or(DEFAULT_MAX_NESTING, NonZeroUsize::get);
        let token_budget = tokens.len().max(1);

        Ok(Self {
            cursor,
            budget,
            errors: Vec::new(),
            depth: 0,
            max_nesting,
            max_errors: config.limits.diagnostics.bound(),

            generic_budget: GenericParseBudget::new(token_budget, max_nesting, token_budget),
        })
    }

    /// Consumes the parser and returns the errors it recovered from.
    #[must_use]
    pub fn into_errors(self) -> Vec<ParseError> {
        self.errors
    }

    /// Parses the whole stream as a source unit.
    ///
    /// Malformed items are recorded and skipped; the returned tree holds
    /// every item that parsed. Call [`Self::into_errors`] afterwards for
    /// the recorded errors.
    ///
    /// # Errors
    ///
    /// Returns a [`ParseError`] only for failures that stop parsing
    /// altogether, such as an exhausted resource limit.
    pub fn parse_source_file(&mut self) -> PResult<SourceFile> {
        let start = self.cursor.position();
        let items = self.items_until(None, ItemContext::Module)?;
        let span = self.cover_through_current(start);
        Ok(SourceFile { items, span })
    }

    // ---------------------------------------------------------------------
    // Items
    // ---------------------------------------------------------------------

    /// Parses items until `closer` (or EOF at the top level), recovering
    /// from malformed items.
    fn items_until(
        &mut self,
        closer: Option<TokenKind>,
        context: ItemContext,
    ) -> PResult<Vec<Item>> {
        let mut items = Vec::new();

        loop {
            let kind = self.kind();
            if kind == TokenKind::Eof || Some(kind) == closer {
                break;
            }

            if kind == TokenKind::Semicolon {
                // A stray `;` between items, such as after `resource x { };`.
                self.bump()?;
                continue;
            }

            let before = self.cursor.position();
            match self.item(context) {
                Ok(item) => items.push(item),
                Err(error) => {
                    self.record(error)?;
                    self.recover(before, closer.is_none())?;
                }
            }
        }

        Ok(items)
    }

    /// Parses one item.
    fn item(&mut self, context: ItemContext) -> PResult<Item> {
        let start = self.cursor.position();
        let visibility = self.visibility()?;

        // One call site keeps this frame small on the recursive path through
        // nested modules: a call per match arm would give every arm its own
        // result slot in unoptimized builds.
        let parse: fn(&mut Self) -> PResult<ItemKind> = match self.kind() {
            TokenKind::KeywordModule => Self::module_item,
            TokenKind::KeywordUse | TokenKind::KeywordImport => Self::use_item,
            TokenKind::KeywordStruct => Self::struct_item,
            TokenKind::KeywordEnum => Self::enum_item,
            TokenKind::KeywordConst => Self::const_item,
            TokenKind::KeywordType => Self::type_alias_item,
            TokenKind::KeywordFn | TokenKind::KeywordAsync => Self::function_item,
            TokenKind::Identifier => match self.contextual_item_form(context) {
                Some(ContextualItem::Resource) => Self::resource_item,
                Some(ContextualItem::Port) => Self::port_item,
                Some(ContextualItem::Process) => Self::process_item,
                Some(ContextualItem::Domain) => Self::domain_item,
                None => return Err(self.unexpected(&["an item"])),
            },
            _ => return Err(self.unexpected(&["an item"])),
        };
        let kind = parse(self)?;

        Ok(Item {
            visibility,
            kind,
            span: self.cover(start),
        })
    }

    fn visibility(&mut self) -> PResult<Visibility> {
        let visibility = match self.kind() {
            TokenKind::KeywordPublic => Visibility::Public,
            TokenKind::KeywordPrivate => Visibility::Private,
            TokenKind::KeywordProtected => Visibility::Protected,
            _ => return Ok(Visibility::Inherited),
        };
        self.bump()?;
        Ok(visibility)
    }

    /// Whether the current token starts an item rather than a statement.
    fn at_item_start(&self, context: ItemContext) -> bool {
        match self.kind() {
            TokenKind::KeywordPublic
            | TokenKind::KeywordPrivate
            | TokenKind::KeywordProtected
            | TokenKind::KeywordModule
            | TokenKind::KeywordUse
            | TokenKind::KeywordImport
            | TokenKind::KeywordStruct
            | TokenKind::KeywordEnum
            | TokenKind::KeywordConst
            | TokenKind::KeywordType
            | TokenKind::KeywordFn => true,
            TokenKind::KeywordAsync => self.peek_kind(1) == TokenKind::KeywordFn,
            TokenKind::Identifier => self.contextual_item_form(context).is_some(),
            _ => false,
        }
    }

    /// Recognises the item forms introduced by contextual words.
    fn contextual_item_form(&self, context: ItemContext) -> Option<ContextualItem> {
        let word = self.lexeme();
        let next = self.peek_kind(1);

        match (word, next) {
            ("resource", TokenKind::Identifier) => Some(ContextualItem::Resource),
            ("input" | "output" | "inout" | "signal", TokenKind::Identifier) => {
                Some(ContextualItem::Port)
            }
            ("combinational" | "sequential", TokenKind::Identifier)
                if matches!(self.peek_kind(2), TokenKind::LeftBrace | TokenKind::At) =>
            {
                Some(ContextualItem::Process)
            }
            (_, TokenKind::LeftBrace)
                if context == ItemContext::Module || !self.brace_opens_struct_literal(1) =>
            {
                Some(ContextualItem::Domain)
            }
            _ => None,
        }
    }

    fn module_item(&mut self) -> PResult<ItemKind> {
        self.expect(TokenKind::KeywordModule, "`module`")?;
        let name = self.name()?;

        let items = if self.eat(TokenKind::Semicolon)? {
            None
        } else {
            self.expect(TokenKind::LeftBrace, "`{` or `;` after the module name")?;
            let items = self.nested(|parser| {
                parser.items_until(Some(TokenKind::RightBrace), ItemContext::Module)
            })?;
            self.expect(TokenKind::RightBrace, "`}` to close the module")?;
            Some(items)
        };

        Ok(ItemKind::Module(ModuleItem { name, items }))
    }

    fn use_item(&mut self) -> PResult<ItemKind> {
        self.bump()?;
        let mut path = vec![self.name()?];
        let mut glob = false;

        while self.eat(TokenKind::DoubleColon)? {
            if self.eat(TokenKind::Star)? {
                glob = true;
                break;
            }
            path.push(self.name()?);
        }

        let alias = if !glob && self.eat(TokenKind::KeywordAs)? {
            Some(self.name()?)
        } else {
            None
        };

        self.expect(TokenKind::Semicolon, "`;` after the import")?;
        Ok(ItemKind::Use(UseItem { path, alias, glob }))
    }

    fn struct_item(&mut self) -> PResult<ItemKind> {
        self.expect(TokenKind::KeywordStruct, "`struct`")?;
        let name = self.name()?;
        let generics = self.generic_parameters()?;

        let fields = if self.eat(TokenKind::Semicolon)? {
            Vec::new()
        } else {
            self.expect(TokenKind::LeftBrace, "`{` to open the struct body")?;
            let fields = self.field_declarations()?;
            self.expect(TokenKind::RightBrace, "`}` to close the struct body")?;
            fields
        };

        Ok(ItemKind::Struct(StructItem {
            name,
            generics,
            fields,
        }))
    }

    /// Parses `name: Type` fields separated by `;` or `,`, up to `}`.
    fn field_declarations(&mut self) -> PResult<Vec<FieldDeclaration>> {
        let mut fields = Vec::new();

        while self.kind() != TokenKind::RightBrace {
            let start = self.cursor.position();
            let visibility = self.visibility()?;
            let name = self.name()?;
            self.expect(TokenKind::Colon, "`:` before the field type")?;
            let ty = self.type_expr()?;
            fields.push(FieldDeclaration {
                visibility,
                name,
                ty,
                span: self.cover(start),
            });

            if !(self.eat(TokenKind::Semicolon)? || self.eat(TokenKind::Comma)?) {
                break;
            }
        }

        Ok(fields)
    }

    fn enum_item(&mut self) -> PResult<ItemKind> {
        self.expect(TokenKind::KeywordEnum, "`enum`")?;
        let name = self.name()?;
        let generics = self.generic_parameters()?;
        self.expect(TokenKind::LeftBrace, "`{` to open the enum body")?;

        let mut variants = Vec::new();
        while self.kind() != TokenKind::RightBrace {
            let start = self.cursor.position();
            let variant_name = self.name()?;

            let payload = match self.kind() {
                TokenKind::LeftParen => {
                    self.bump()?;
                    let mut types = Vec::new();
                    while self.kind() != TokenKind::RightParen {
                        types.push(self.type_expr()?);
                        if !self.eat(TokenKind::Comma)? {
                            break;
                        }
                    }
                    self.expect(TokenKind::RightParen, "`)` to close the variant payload")?;
                    VariantPayload::Tuple(types)
                }
                TokenKind::LeftBrace => {
                    self.bump()?;
                    let fields = self.field_declarations()?;
                    self.expect(TokenKind::RightBrace, "`}` to close the variant fields")?;
                    VariantPayload::Struct(fields)
                }
                _ => VariantPayload::Unit,
            };

            let discriminant = if self.eat(TokenKind::Assign)? {
                Some(self.expression()?)
            } else {
                None
            };

            variants.push(EnumVariant {
                name: variant_name,
                payload,
                discriminant,
                span: self.cover(start),
            });

            if !self.eat(TokenKind::Comma)? {
                break;
            }
        }

        self.expect(TokenKind::RightBrace, "`}` to close the enum body")?;
        Ok(ItemKind::Enum(EnumItem {
            name,
            generics,
            variants,
        }))
    }

    fn const_item(&mut self) -> PResult<ItemKind> {
        self.expect(TokenKind::KeywordConst, "`const`")?;
        let name = self.name()?;
        let ty = if self.eat(TokenKind::Colon)? {
            Some(self.type_expr()?)
        } else {
            None
        };
        self.expect(TokenKind::Assign, "`=` before the constant's value")?;
        let value = self.expression()?;
        self.expect(TokenKind::Semicolon, "`;` after the constant")?;
        Ok(ItemKind::Const(ConstItem { name, ty, value }))
    }

    fn type_alias_item(&mut self) -> PResult<ItemKind> {
        self.expect(TokenKind::KeywordType, "`type`")?;
        let name = self.name()?;
        let generics = self.generic_parameters()?;
        self.expect(TokenKind::Assign, "`=` before the aliased type")?;
        let ty = self.type_expr()?;
        self.expect(TokenKind::Semicolon, "`;` after the type alias")?;
        Ok(ItemKind::TypeAlias(TypeAliasItem { name, generics, ty }))
    }

    fn function_item(&mut self) -> PResult<ItemKind> {
        let is_async = self.eat(TokenKind::KeywordAsync)?;
        self.expect(TokenKind::KeywordFn, "`fn`")?;
        let name = self.name()?;
        let generics = self.generic_parameters()?;

        self.expect(TokenKind::LeftParen, "`(` to open the parameter list")?;
        let mut parameters = Vec::new();
        while self.kind() != TokenKind::RightParen {
            parameters.push(self.parameter()?);
            if !self.eat(TokenKind::Comma)? {
                break;
            }
        }
        self.expect(TokenKind::RightParen, "`)` to close the parameter list")?;

        let return_type = if self.eat(TokenKind::ThinArrow)? {
            Some(self.type_expr()?)
        } else {
            None
        };
        let where_clause = self.where_clause()?;
        let body = self.block()?;

        Ok(ItemKind::Function(FunctionItem {
            name,
            is_async,
            generics,
            parameters,
            return_type,
            where_clause,
            body,
        }))
    }

    fn parameter(&mut self) -> PResult<Parameter> {
        let start = self.cursor.position();
        let mutable = self.eat(TokenKind::KeywordMut)?;

        if self.kind() == TokenKind::KeywordSelf {
            let token = self.bump()?;
            let name = Name::new(token.lexeme(), *token.span());
            let ty = if self.eat(TokenKind::Colon)? {
                Some(self.type_expr()?)
            } else {
                None
            };
            return Ok(Parameter {
                mutable,
                name,
                ty,
                span: self.cover(start),
            });
        }

        let name = self.name()?;
        self.expect(TokenKind::Colon, "`:` before the parameter type")?;
        let ty = Some(self.type_expr()?);
        Ok(Parameter {
            mutable,
            name,
            ty,
            span: self.cover(start),
        })
    }

    fn resource_item(&mut self) -> PResult<ItemKind> {
        self.bump()?; // `resource`
        let name = self.name()?;
        let ty = if self.eat(TokenKind::Colon)? {
            Some(self.type_expr()?)
        } else {
            None
        };

        let properties = if self.eat(TokenKind::LeftBrace)? {
            let properties = self.properties(TokenKind::RightBrace)?;
            self.expect(TokenKind::RightBrace, "`}` to close the resource body")?;
            // A `;` after the body is accepted and consumed by the caller.
            properties
        } else {
            self.expect(TokenKind::Semicolon, "`;` or `{` after the resource")?;
            Vec::new()
        };

        Ok(ItemKind::Resource(ResourceItem {
            name,
            ty,
            properties,
        }))
    }

    /// Parses `name = value` entries separated by `;` or `,`, up to `closer`.
    fn properties(&mut self, closer: TokenKind) -> PResult<Vec<Property>> {
        let mut properties = Vec::new();

        while self.kind() != closer {
            let start = self.cursor.position();
            let name = self.name()?;
            self.expect(TokenKind::Assign, "`=` after the property name")?;
            let value = self.expression()?;
            properties.push(Property {
                name,
                value,
                span: self.cover(start),
            });

            if !(self.eat(TokenKind::Semicolon)? || self.eat(TokenKind::Comma)?) {
                break;
            }
        }

        Ok(properties)
    }

    fn port_item(&mut self) -> PResult<ItemKind> {
        let direction = match self.bump()?.lexeme() {
            "input" => PortDirection::Input,
            "output" => PortDirection::Output,
            "inout" => PortDirection::InOut,
            _ => PortDirection::Signal,
        };
        let name = self.name()?;
        let ty = if self.eat(TokenKind::Colon)? {
            Some(self.type_expr()?)
        } else {
            None
        };
        self.expect(TokenKind::Semicolon, "`;` after the port")?;
        Ok(ItemKind::Port(PortItem {
            direction,
            name,
            ty,
        }))
    }

    fn process_item(&mut self) -> PResult<ItemKind> {
        let kind = if self.bump()?.lexeme() == "combinational" {
            ProcessKind::Combinational
        } else {
            ProcessKind::Sequential
        };
        let name = self.name()?;

        let mut sensitivity = Vec::new();
        if self.eat(TokenKind::At)? {
            self.expect(TokenKind::LeftParen, "`(` to open the sensitivity list")?;
            while self.kind() != TokenKind::RightParen {
                let first = self.name()?;
                let event = if self.kind() == TokenKind::Identifier {
                    SensitivityEvent {
                        edge: Some(first),
                        signal: self.name()?,
                    }
                } else {
                    SensitivityEvent {
                        edge: None,
                        signal: first,
                    }
                };
                sensitivity.push(event);

                if !(self.eat(TokenKind::Comma)? || self.eat(TokenKind::KeywordOr)?) {
                    break;
                }
            }
            self.expect(TokenKind::RightParen, "`)` to close the sensitivity list")?;
        }

        let body = self.block()?;
        Ok(ItemKind::Process(ProcessItem {
            kind,
            name,
            sensitivity,
            body,
        }))
    }

    fn domain_item(&mut self) -> PResult<ItemKind> {
        let name = self.name()?;
        let body = self.block()?;
        Ok(ItemKind::Domain(DomainItem { name, body }))
    }

    // ---------------------------------------------------------------------
    // Blocks and statements
    // ---------------------------------------------------------------------

    /// Parses `{ statements }`.
    fn block(&mut self) -> PResult<Block> {
        let start = self.cursor.position();
        self.expect(TokenKind::LeftBrace, "`{` to open a block")?;
        let statements = self.nested(Self::statements_until_brace)?;
        self.expect(TokenKind::RightBrace, "`}` to close the block")?;
        Ok(Block {
            statements,
            span: self.cover(start),
        })
    }

    fn statements_until_brace(&mut self) -> PResult<Vec<Statement>> {
        let mut statements = Vec::new();

        loop {
            match self.kind() {
                TokenKind::RightBrace | TokenKind::Eof => break,
                TokenKind::Semicolon => {
                    self.bump()?;
                    continue;
                }
                _ => {}
            }

            self.charge_statement()?;
            let before = self.cursor.position();
            match self.statement() {
                Ok(statement) => statements.push(statement),
                Err(error) => self.record_and_recover(error, before)?,
            }
        }

        Ok(statements)
    }

    /// Counts one statement against the statement limit.
    fn charge_statement(&mut self) -> PResult<()> {
        self.budget
            .charge(ParserLimitKind::Statements, 1)
            .map_err(|violation| ParseError::resource_limit(violation, self.current_span()))
    }

    /// Records a statement error and skips past the malformed statement.
    ///
    /// Kept out of line so the statement loop, which recursion through
    /// nested blocks keeps on the stack, stays small.
    #[cold]
    fn record_and_recover(&mut self, error: ParseError, before: usize) -> PResult<()> {
        self.record(error)?;
        self.recover(before, false)
    }

    /// Parses one statement.
    fn statement(&mut self) -> PResult<Statement> {
        let start = self.cursor.position();

        // One call site keeps this frame small: statements recurse through
        // blocks, and a call per match arm would give every arm its own
        // result slot in unoptimized builds.
        let parse: fn(&mut Self) -> PResult<StatementKind> = match self.kind() {
            _ if self.at_item_start(ItemContext::Block) => Self::item_statement,
            TokenKind::KeywordLet | TokenKind::KeywordVar => Self::let_statement,
            TokenKind::KeywordReturn => Self::return_statement,
            TokenKind::KeywordBreak => Self::break_statement,
            TokenKind::KeywordContinue => Self::continue_statement,
            TokenKind::KeywordIf => Self::if_statement,
            TokenKind::KeywordWhile => Self::while_statement,
            TokenKind::KeywordLoop => Self::loop_statement,
            TokenKind::KeywordFor => Self::for_statement,
            TokenKind::KeywordWhen => Self::when_statement,
            TokenKind::LeftBrace => Self::block_statement,
            TokenKind::Identifier => Self::contextual_or_expression_statement,
            _ => Self::expression_statement,
        };
        let kind = parse(self)?;

        Ok(Statement {
            kind,
            span: self.cover(start),
        })
    }

    fn let_statement(&mut self) -> PResult<StatementKind> {
        let declared_mutable = self.bump()?.kind() == TokenKind::KeywordVar;
        let mutable = self.eat(TokenKind::KeywordMut)? || declared_mutable;

        let (pattern, ty) = self.pattern_with_type()?;
        let value = if self.eat(TokenKind::Assign)? {
            Some(self.expression()?)
        } else {
            None
        };
        self.terminator()?;

        Ok(StatementKind::Let {
            mutable,
            pattern,
            ty,
            value,
        })
    }

    fn return_statement(&mut self) -> PResult<StatementKind> {
        self.bump()?;
        let value = if matches!(self.kind(), TokenKind::Semicolon | TokenKind::RightBrace) {
            None
        } else {
            Some(self.expression()?)
        };
        self.terminator()?;
        Ok(StatementKind::Return(value))
    }

    fn break_statement(&mut self) -> PResult<StatementKind> {
        self.bump()?;
        self.terminator()?;
        Ok(StatementKind::Break)
    }

    fn continue_statement(&mut self) -> PResult<StatementKind> {
        self.bump()?;
        self.terminator()?;
        Ok(StatementKind::Continue)
    }

    fn while_statement(&mut self) -> PResult<StatementKind> {
        self.bump()?;
        let condition = self.condition()?;
        let body = self.block()?;
        Ok(StatementKind::While { condition, body })
    }

    fn loop_statement(&mut self) -> PResult<StatementKind> {
        self.bump()?;
        let body = self.block()?;
        Ok(StatementKind::Loop { body })
    }

    fn when_statement(&mut self) -> PResult<StatementKind> {
        self.bump()?;
        let condition = self.condition()?;
        let body = self.block()?;
        Ok(StatementKind::When { condition, body })
    }

    fn item_statement(&mut self) -> PResult<StatementKind> {
        let item = self.item(ItemContext::Block)?;
        Ok(StatementKind::Item(Box::new(item)))
    }

    fn block_statement(&mut self) -> PResult<StatementKind> {
        self.block().map(StatementKind::Block)
    }

    fn if_statement(&mut self) -> PResult<StatementKind> {
        self.expect(TokenKind::KeywordIf, "`if`")?;
        let condition = self.condition()?;
        let then_block = self.block()?;

        let else_branch = if self.eat(TokenKind::KeywordElse)? {
            if self.kind() == TokenKind::KeywordIf {
                let start = self.cursor.position();
                let kind = self.nested(Self::if_statement)?;
                Some(Box::new(ElseBranch::If(Box::new(Statement {
                    kind,
                    span: self.cover(start),
                }))))
            } else {
                Some(Box::new(ElseBranch::Block(self.block()?)))
            }
        } else {
            None
        };

        Ok(StatementKind::If {
            condition,
            then_block,
            else_branch,
        })
    }

    fn for_statement(&mut self) -> PResult<StatementKind> {
        self.expect(TokenKind::KeywordFor, "`for`")?;
        let pattern = self.pattern()?;
        self.expect(TokenKind::KeywordIn, "`in` after the loop pattern")?;
        let iterable = self.condition()?;
        let body = self.block()?;
        Ok(StatementKind::For {
            pattern,
            iterable,
            body,
        })
    }

    /// Statements introduced by contextual words, or else an expression.
    fn contextual_or_expression_statement(&mut self) -> PResult<StatementKind> {
        let next = self.peek_kind(1);
        let starts_operand = matches!(
            next,
            TokenKind::Identifier | TokenKind::KeywordSelf | TokenKind::KeywordThis
        );

        match self.lexeme() {
            "apply" if starts_operand => self.apply_statement(),
            "measure" if starts_operand => self.measure_statement(),
            word => match ClauseKind::from_keyword(word) {
                Some(kind)
                    if starts_operand || next.is_literal() || next == TokenKind::KeywordNot =>
                {
                    self.bump()?;
                    let value = self.expression()?;
                    self.terminator()?;
                    Ok(StatementKind::Clause { kind, value })
                }
                _ => self.expression_statement(),
            },
        }
    }

    fn apply_statement(&mut self) -> PResult<StatementKind> {
        let apply_index = self.cursor.position();
        self.bump()?; // `apply`
        let call = self.expression()?;
        self.terminator()?;

        let ExpressionSyntaxKind::Call { callee, arguments } = call.kind else {
            return Err(self.error_at(
                apply_index,
                &["an operation call such as `apply gate(q0);`"],
            ));
        };

        Ok(match callee.kind {
            ExpressionSyntaxKind::Call {
                callee: operation,
                arguments: parameters,
            } => StatementKind::Apply {
                operation: *operation,
                parameters: Some(parameters),
                operands: arguments,
            },
            _ => StatementKind::Apply {
                operation: *callee,
                parameters: None,
                operands: arguments,
            },
        })
    }

    fn measure_statement(&mut self) -> PResult<StatementKind> {
        self.bump()?; // `measure`
        let mut targets = vec![self.expression()?];
        while self.eat(TokenKind::Comma)? {
            targets.push(self.expression()?);
        }

        let destination = if self.eat(TokenKind::ThinArrow)? {
            Some(self.expression()?)
        } else {
            None
        };

        let options = if self.eat(TokenKind::KeywordWith)? {
            self.expect(TokenKind::LeftBrace, "`{` to open the measurement options")?;
            let options = self.properties(TokenKind::RightBrace)?;
            self.expect(
                TokenKind::RightBrace,
                "`}` to close the measurement options",
            )?;
            options
        } else {
            Vec::new()
        };

        self.terminator()?;
        Ok(StatementKind::Measure {
            targets,
            destination,
            options,
        })
    }

    fn expression_statement(&mut self) -> PResult<StatementKind> {
        let expression = self.expression()?;
        let terminated = self.eat(TokenKind::Semicolon)?;
        if !terminated && self.kind() != TokenKind::RightBrace {
            return Err(self.unexpected(&["`;`"]));
        }
        Ok(StatementKind::Expression {
            expression,
            terminated,
        })
    }

    /// Requires a `;`, allowing it to be left off before a closing `}`.
    fn terminator(&mut self) -> PResult<()> {
        if self.eat(TokenKind::Semicolon)? || self.kind() == TokenKind::RightBrace {
            Ok(())
        } else {
            Err(self.unexpected(&["`;`"]))
        }
    }

    // ---------------------------------------------------------------------
    // Shared productions
    // ---------------------------------------------------------------------

    /// Parses an expression with the shared expression grammar.
    fn expression(&mut self) -> PResult<ExpressionSyntax> {
        let (expression, next) = parse_expression_prefix(
            self.cursor.tokens(),
            self.cursor.position(),
            self.expression_budget(),
        )
        .map_err(|error| self.expression_error(&error))?;
        self.seek(next)?;
        Ok(expression)
    }

    /// Parses a condition, where `{` opens the body rather than a struct
    /// literal.
    fn condition(&mut self) -> PResult<ExpressionSyntax> {
        let (expression, next) = parse_condition_prefix(
            self.cursor.tokens(),
            self.cursor.position(),
            self.expression_budget(),
        )
        .map_err(|error| self.expression_error(&error))?;
        self.seek(next)?;
        Ok(expression)
    }

    /// Parses a pattern with the shared pattern grammar.
    fn pattern(&mut self) -> PResult<PatternSyntax> {
        let (pattern, next) = parse_pattern_prefix(
            self.cursor.tokens(),
            self.cursor.position(),
            PatternParserConfig {
                max_nesting: self.remaining_nesting(),
            },
        )
        .map_err(|error| self.pattern_error(&error))?;
        self.seek(next)?;
        Ok(pattern)
    }

    /// Parses a pattern and splits off a `: Type` annotation, which the
    /// pattern grammar keeps as raw tokens, into a parsed type.
    fn pattern_with_type(&mut self) -> PResult<(PatternSyntax, Option<TypeExpr>)> {
        let pattern = self.pattern()?;

        let PatternSyntaxKind::Type {
            pattern: inner,
            type_tokens,
            ..
        } = pattern.kind
        else {
            return Ok((pattern, None));
        };

        // The pattern grammar only scans the annotation's extent; the type
        // grammar decides where the type really ends.
        self.seek(type_tokens.start)?;
        let ty = self.type_expr()?;
        Ok((*inner, Some(ty)))
    }

    /// Parses a type with the shared type grammar.
    fn type_expr(&mut self) -> PResult<TypeExpr> {
        let mut cursor = SliceTypeCursor::new(self.cursor.tokens(), self.cursor.position());
        let options = TypeParseOptions {
            max_nesting_depth: Some(self.remaining_nesting()),
        };
        let ty = parse_type(&mut cursor, options).map_err(|error| {
            let span = error.span;
            ParseError::new(
                ParseErrorKind::UnexpectedToken {
                    found: None,
                    expected: vec!["a type".to_owned()],
                },
                ParseErrorClass::Recoverable,
            )
            .with_span(span)
            .with_context(error.to_string())
        })?;
        if cursor.pending_closer {
            return Err(self.error_at(cursor.position, &["a type without an unmatched `>`"]));
        }
        self.seek(cursor.position)?;
        Ok(ty)
    }

    fn generic_parameters(&mut self) -> PResult<Option<GenericParameters>> {
        if self.kind() != TokenKind::LessThan {
            return Ok(None);
        }
        parse_generic_parameters(&mut self.cursor, self.generic_budget)
            .map(Some)
            .map_err(|error| parser_error(&error))
    }

    fn where_clause(&mut self) -> PResult<Option<WhereClause>> {
        if self.kind() != TokenKind::KeywordWhere {
            return Ok(None);
        }
        parse_where_clause(&mut self.cursor, self.generic_budget)
            .map(Some)
            .map_err(|error| parser_error(&error))
    }

    /// Parses an identifier.
    fn name(&mut self) -> PResult<Name> {
        if self.kind() != TokenKind::Identifier {
            return Err(self.unexpected(&["a name"]));
        }
        let token = self.bump()?;
        Ok(Name::new(token.lexeme(), *token.span()))
    }

    // ---------------------------------------------------------------------
    // Nesting, recovery and errors
    // ---------------------------------------------------------------------

    /// Nesting levels left for a nested sub-language, so that statement and
    /// expression nesting share one bound and one stack budget.
    fn remaining_nesting(&self) -> usize {
        self.max_nesting.saturating_sub(self.depth).max(1)
    }

    fn expression_budget(&self) -> ExpressionParserConfig {
        ExpressionParserConfig {
            max_nesting: self.remaining_nesting(),
        }
    }

    /// Runs `parse` one nesting level deeper, enforcing the nesting bound.
    fn nested<T>(&mut self, parse: impl FnOnce(&mut Self) -> PResult<T>) -> PResult<T> {
        let depth = self.depth + 1;
        if depth > self.max_nesting {
            return Err(ParseError::new(
                ParseErrorKind::UnexpectedToken {
                    found: Some(self.lexeme().to_owned()),
                    expected: vec![format!(
                        "at most {} levels of nested blocks and modules",
                        self.max_nesting
                    )],
                },
                ParseErrorClass::Fatal,
            )
            .with_span(self.current_span().unwrap_or_default()));
        }

        self.depth = depth;
        let result = parse(self);
        self.depth -= 1;
        result
    }

    /// Records a recoverable error, or returns it when it must stop parsing.
    fn record(&mut self, error: ParseError) -> PResult<()> {
        if error.class() != ParseErrorClass::Recoverable {
            return Err(error);
        }
        if self
            .max_errors
            .is_some_and(|limit| self.errors.len() >= limit.get())
        {
            return Err(error);
        }
        self.errors.push(error);
        Ok(())
    }

    /// Skips the malformed construct that started at `start`.
    ///
    /// Scanning restarts at `start`, so braces the construct opened before
    /// the error are matched. Tokens are skipped up to and including the
    /// next `;` at brace depth zero, or the `}` that closes a block the
    /// construct opened. A `}` that closes the enclosing block is left for
    /// the caller. At least one token is consumed, so the caller's loop
    /// always progresses; `top_level` lets a stray `}` with nothing to close
    /// be skipped.
    fn recover(&mut self, start: usize, top_level: bool) -> PResult<()> {
        self.seek(start)?;
        let mut depth = 0usize;

        loop {
            match self.kind() {
                TokenKind::Eof => break,
                TokenKind::LeftBrace => {
                    depth += 1;
                    self.bump()?;
                }
                TokenKind::RightBrace => {
                    if depth == 0 {
                        if top_level && self.cursor.position() == start {
                            self.bump()?;
                        }
                        break;
                    }
                    depth -= 1;
                    self.bump()?;
                    if depth == 0 {
                        break;
                    }
                }
                TokenKind::Semicolon if depth == 0 => {
                    self.bump()?;
                    break;
                }
                _ => {
                    self.bump()?;
                }
            }
        }

        if self.cursor.position() == start
            && !matches!(self.kind(), TokenKind::Eof | TokenKind::RightBrace)
        {
            self.bump()?;
        }

        Ok(())
    }

    fn require_eof(&self) -> PResult<()> {
        if self.kind() == TokenKind::Eof {
            Ok(())
        } else {
            Err(ParseError::trailing_input(
                self.current_span().unwrap_or_default(),
                Some(self.lexeme().to_owned()),
            ))
        }
    }

    fn unexpected(&self, expected: &[&str]) -> ParseError {
        self.error_at(self.cursor.position(), expected)
    }

    fn error_at(&self, index: usize, expected: &[&str]) -> ParseError {
        let tokens = self.cursor.tokens();
        let Some(token) = tokens.get(index).or_else(|| tokens.last()) else {
            return ParseError::internal_invariant("empty token stream", None);
        };

        if token.kind() == TokenKind::Eof {
            ParseError::unexpected_eof(*token.span(), expected.iter().copied())
        } else {
            ParseError::unexpected_token(*token.span(), token.lexeme(), expected.iter().copied())
        }
    }

    fn syntax_error_at(&self, index: usize, expected: &[&str], detail: &str) -> ParseError {
        self.error_at(index, expected).with_context(detail)
    }

    fn expression_error(&self, error: &ExpressionParseError) -> ParseError {
        let class_fatal = matches!(
            error.kind,
            super::grammar::expressions::ExpressionParseErrorKind::NestingBudgetExceeded
        );
        let parse_error =
            self.syntax_error_at(error.token_index, &["an expression"], &error.message);
        if class_fatal {
            ParseError::new(parse_error.kind().clone(), ParseErrorClass::Fatal)
                .with_span(parse_error.span().unwrap_or_default())
                .with_context(error.message.clone())
        } else {
            parse_error
        }
    }

    fn pattern_error(&self, error: &PatternParseError) -> ParseError {
        self.syntax_error_at(error.token_index, &["a pattern"], &error.message)
    }

    // ---------------------------------------------------------------------
    // Token access
    // ---------------------------------------------------------------------

    fn kind(&self) -> TokenKind {
        self.cursor.current_kind().unwrap_or(TokenKind::Eof)
    }

    fn lexeme(&self) -> &'tokens str {
        self.cursor.current().map_or("", Token::lexeme)
    }

    fn peek_kind(&self, distance: usize) -> TokenKind {
        self.cursor
            .lookahead(distance)
            .map_or(TokenKind::Eof, Token::kind)
    }

    fn current_span(&self) -> Option<Span> {
        self.cursor.current().map(|token| *token.span())
    }

    fn bump(&mut self) -> PResult<&'tokens Token<'src>> {
        self.cursor.advance().map_err(|error| parser_error(&error))
    }

    fn eat(&mut self, kind: TokenKind) -> PResult<bool> {
        if self.kind() == kind {
            self.bump()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn expect(&mut self, kind: TokenKind, expected: &str) -> PResult<&'tokens Token<'src>> {
        if self.kind() == kind {
            self.bump()
        } else {
            Err(self.unexpected(&[expected]))
        }
    }

    fn seek(&mut self, position: usize) -> PResult<()> {
        self.cursor
            .restore(position)
            .map_err(|error| parser_error(&error))
    }

    /// Whether the `{` at `distance` opens a struct literal body.
    fn brace_opens_struct_literal(&self, distance: usize) -> bool {
        match self.peek_kind(distance + 1) {
            TokenKind::RightBrace => true,
            TokenKind::Identifier => matches!(
                self.peek_kind(distance + 2),
                TokenKind::Colon | TokenKind::Comma | TokenKind::RightBrace
            ),
            _ => false,
        }
    }

    /// The span from the token at `start` to the last consumed token.
    fn cover(&self, start: usize) -> Span {
        let tokens = self.cursor.tokens();
        let end_index = self.cursor.position().saturating_sub(1).max(start);
        span_between(tokens, start, end_index)
    }

    /// The span from the token at `start` to the current token, inclusive.
    fn cover_through_current(&self, start: usize) -> Span {
        span_between(self.cursor.tokens(), start, self.cursor.position())
    }
}

/// Item forms introduced by contextual words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ContextualItem {
    Resource,
    Port,
    Process,
    Domain,
}

fn span_between(tokens: &[Token<'_>], start: usize, end: usize) -> Span {
    let first = tokens.get(start).or_else(|| tokens.last());
    let last = tokens.get(end).or_else(|| tokens.last());

    match (first, last) {
        (Some(first), Some(last)) => {
            Span::try_new(first.span().start(), last.span().end()).unwrap_or_else(|_| *first.span())
        }
        _ => Span::default(),
    }
}

fn parser_error(error: &ParserError) -> ParseError {
    ParseError::new(
        ParseErrorKind::UnexpectedToken {
            found: None,
            expected: vec![error.message.clone()],
        },
        ParseErrorClass::Recoverable,
    )
    .with_span(error.span)
}
