#![forbid(unsafe_code)]
//! Zamani frontend lexer — the standard keyword and operator vocabulary.
//!
//! File: `src/frontend/lexer/standard.rs`
//! Edition: Rust 2021
//! Safety: Safe Rust only.
//!
//! # Purpose
//!
//! The scanner classifies words and operators through registries that it
//! receives at construction time. This module builds the registries for the
//! core language, so that every caller lexes Zamani source with one shared
//! vocabulary instead of assembling its own.
//!
//! # Reserved and contextual words
//!
//! Only the structural words that the parser treats as keywords everywhere
//! are reserved here. Domain vocabulary such as `quantum`, `apply`,
//! `measure`, `resource`, `requires` or `input` stays an ordinary
//! identifier: the parser recognises it by spelling where the grammar
//! gives it meaning, and a program may still use it as a name elsewhere.
//! This matches `grammar/core/contextual-keywords.g4`, which lets
//! `identifier` accept contextual words.
//!
//! # Operators
//!
//! Every operator spelling in `grammar/lexer/operators.g4` that has a
//! canonical [`TokenKind`] is registered. Spellings without a canonical
//! identity (`...`, `++`, `--`, `?.`, `??` and the compound bitwise
//! assignments) are left out until `token_kind.rs` gains them; see
//! `operator_registry.rs` for that integration note. Single-character
//! punctuation and `::` are recognised by the scanner itself.

use super::config::LexerConfig;
use super::keyword_registry::{
    KeywordClass, KeywordDefinition, KeywordRegistry, KeywordRegistryError,
};
use super::operator_registry::{OperatorDefinition, OperatorRegistry, OperatorRegistryError};
use super::scanner::{Scanner, ScannerError, ScannerErrorKind};
use super::token::Token;
use super::token_kind::TokenKind;
use super::TokenSource;

/// Reserved core keywords and their canonical token kinds.
///
/// Every spelling here is listed in `grammar/lexer/keywords.g4` (or in
/// `grammar/lexer/boolean-literals.g4` for `true` and `false`).
pub const STANDARD_KEYWORDS: &[(&str, TokenKind)] = &[
    ("fn", TokenKind::KeywordFn),
    ("let", TokenKind::KeywordLet),
    ("var", TokenKind::KeywordVar),
    ("mut", TokenKind::KeywordMut),
    ("const", TokenKind::KeywordConst),
    ("return", TokenKind::KeywordReturn),
    ("if", TokenKind::KeywordIf),
    ("else", TokenKind::KeywordElse),
    ("for", TokenKind::KeywordFor),
    ("in", TokenKind::KeywordIn),
    ("while", TokenKind::KeywordWhile),
    ("loop", TokenKind::KeywordLoop),
    ("break", TokenKind::KeywordBreak),
    ("continue", TokenKind::KeywordContinue),
    ("match", TokenKind::KeywordMatch),
    ("case", TokenKind::KeywordCase),
    ("when", TokenKind::KeywordWhen),
    ("yield", TokenKind::KeywordYield),
    ("module", TokenKind::KeywordModule),
    ("import", TokenKind::KeywordImport),
    ("export", TokenKind::KeywordExport),
    ("use", TokenKind::KeywordUse),
    ("from", TokenKind::KeywordFrom),
    ("as", TokenKind::KeywordAs),
    ("type", TokenKind::KeywordType),
    ("struct", TokenKind::KeywordStruct),
    ("enum", TokenKind::KeywordEnum),
    ("trait", TokenKind::KeywordTrait),
    ("impl", TokenKind::KeywordImpl),
    ("class", TokenKind::KeywordClass),
    ("interface", TokenKind::KeywordInterface),
    ("record", TokenKind::KeywordRecord),
    ("where", TokenKind::KeywordWhere),
    ("public", TokenKind::KeywordPublic),
    ("private", TokenKind::KeywordPrivate),
    ("protected", TokenKind::KeywordProtected),
    ("static", TokenKind::KeywordStatic),
    ("override", TokenKind::KeywordOverride),
    ("virtual", TokenKind::KeywordVirtual),
    ("abstract", TokenKind::KeywordAbstract),
    ("extends", TokenKind::KeywordExtends),
    ("implements", TokenKind::KeywordImplements),
    ("this", TokenKind::KeywordThis),
    ("self", TokenKind::KeywordSelf),
    ("super", TokenKind::KeywordSuper),
    ("new", TokenKind::KeywordNew),
    ("async", TokenKind::KeywordAsync),
    ("await", TokenKind::KeywordAwait),
    ("spawn", TokenKind::KeywordSpawn),
    ("unsafe", TokenKind::KeywordUnsafe),
    ("try", TokenKind::KeywordTry),
    ("catch", TokenKind::KeywordCatch),
    ("finally", TokenKind::KeywordFinally),
    ("throw", TokenKind::KeywordThrow),
    ("handle", TokenKind::KeywordHandle),
    ("effect", TokenKind::KeywordEffect),
    ("perform", TokenKind::KeywordPerform),
    ("with", TokenKind::KeywordWith),
    ("is", TokenKind::KeywordIs),
    ("and", TokenKind::KeywordAnd),
    ("or", TokenKind::KeywordOr),
    ("not", TokenKind::KeywordNot),
    ("true", TokenKind::KeywordTrue),
    ("false", TokenKind::KeywordFalse),
];

/// Alternative spellings of reserved keywords: `(alias, canonical, kind)`.
pub const STANDARD_KEYWORD_ALIASES: &[(&str, &str, TokenKind)] =
    &[("pub", "public", TokenKind::KeywordPublic)];

/// Operator spellings and their canonical token kinds.
pub const STANDARD_OPERATORS: &[(&str, TokenKind)] = &[
    ("..=", TokenKind::RangeInclusive),
    ("..", TokenKind::Range),
    ("->", TokenKind::ThinArrow),
    ("=>", TokenKind::FatArrow),
    ("==", TokenKind::Equals),
    ("!=", TokenKind::NotEquals),
    ("<=", TokenKind::LessThanOrEqual),
    (">=", TokenKind::GreaterThanOrEqual),
    ("&&", TokenKind::LogicalAnd),
    ("||", TokenKind::LogicalOr),
    ("<<", TokenKind::LeftShift),
    (">>", TokenKind::RightShift),
    ("+=", TokenKind::PlusAssign),
    ("-=", TokenKind::MinusAssign),
    ("*=", TokenKind::StarAssign),
    ("/=", TokenKind::SlashAssign),
    ("%=", TokenKind::ModuloAssign),
    ("+", TokenKind::Plus),
    ("-", TokenKind::Minus),
    ("*", TokenKind::Star),
    ("/", TokenKind::Slash),
    ("%", TokenKind::Modulo),
    ("=", TokenKind::Assign),
    ("&", TokenKind::BitAnd),
    ("|", TokenKind::BitOr),
    ("^", TokenKind::BitXor),
    ("~", TokenKind::BitNot),
    ("<", TokenKind::LessThan),
    (">", TokenKind::GreaterThan),
    ("!", TokenKind::LogicalNot),
];

/// Builds the registry of reserved core keywords.
///
/// # Errors
///
/// Returns a [`KeywordRegistryError`] if the built-in table is inconsistent,
/// which the unit tests rule out.
pub fn standard_keywords() -> Result<KeywordRegistry, KeywordRegistryError> {
    let mut registry = KeywordRegistry::new();

    for &(spelling, kind) in STANDARD_KEYWORDS {
        registry.register(KeywordDefinition::new(
            spelling,
            kind,
            KeywordClass::Reserved,
        )?)?;
    }

    for &(alias, canonical, kind) in STANDARD_KEYWORD_ALIASES {
        registry.register(KeywordDefinition::alias(
            alias,
            canonical,
            kind,
            KeywordClass::Reserved,
        )?)?;
    }

    registry.validate()?;
    Ok(registry)
}

/// Builds the registry of core operators.
///
/// # Errors
///
/// Returns an [`OperatorRegistryError`] if the built-in table is
/// inconsistent, which the unit tests rule out.
pub fn standard_operators() -> Result<OperatorRegistry, OperatorRegistryError> {
    let mut registry = OperatorRegistry::new();

    for &(spelling, kind) in STANDARD_OPERATORS {
        registry.register(OperatorDefinition::new(spelling, kind)?)?;
    }

    registry.validate()?;
    Ok(registry)
}

/// Builds a scanner over `source` with the standard vocabulary.
///
/// # Errors
///
/// Returns a [`ScannerError`] when the configuration is invalid or a
/// built-in registry fails validation.
pub fn standard_scanner(source: &str, config: LexerConfig) -> Result<Scanner<'_>, ScannerError> {
    let keywords = standard_keywords().map_err(|error| registry_failure(&error))?;
    let operators = standard_operators().map_err(|error| registry_failure(&error))?;
    Scanner::new(source, config, keywords, operators)
}

/// Lexes `source` with the standard vocabulary and default configuration.
///
/// The returned stream ends with exactly one EOF token. Comments and
/// whitespace are skipped, as [`LexerConfig::default`] specifies.
///
/// # Errors
///
/// Returns the first [`ScannerError`] that the scanner reports.
pub fn tokenize(source: &str) -> Result<Vec<Token<'_>>, ScannerError> {
    tokenize_with(source, LexerConfig::new())
}

/// Lexes `source` with the standard vocabulary and `config`.
///
/// # Errors
///
/// Returns the first [`ScannerError`] that the scanner reports.
pub fn tokenize_with(source: &str, config: LexerConfig) -> Result<Vec<Token<'_>>, ScannerError> {
    let mut scanner = standard_scanner(source, config)?;
    let mut tokens = Vec::new();

    while let Some(token) = scanner.next_token()? {
        let is_eof = token.kind() == TokenKind::Eof;
        tokens.push(token);

        if is_eof {
            break;
        }
    }

    Ok(tokens)
}

fn registry_failure(error: &dyn std::error::Error) -> ScannerError {
    ScannerError::new(
        ScannerErrorKind::InternalInvariant,
        super::cursor::CursorPosition::default(),
        super::cursor::CursorPosition::default(),
        format!("standard lexer vocabulary is invalid: {error}"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<TokenKind> {
        tokenize(source)
            .expect("source lexes")
            .iter()
            .map(Token::kind)
            .collect()
    }

    #[test]
    fn built_in_tables_form_valid_registries() {
        let keywords = standard_keywords().expect("keywords are valid");
        let operators = standard_operators().expect("operators are valid");

        assert_eq!(
            keywords.len(),
            STANDARD_KEYWORDS.len() + STANDARD_KEYWORD_ALIASES.len()
        );
        assert!(operators.get("..=").is_some());
    }

    #[test]
    fn reserved_words_become_keywords_and_domain_words_stay_identifiers() {
        assert_eq!(
            kinds("fn quantum apply pub"),
            vec![
                TokenKind::KeywordFn,
                TokenKind::Identifier,
                TokenKind::Identifier,
                TokenKind::KeywordPublic,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn path_separator_is_one_token() {
        assert_eq!(
            kinds("a::b: c"),
            vec![
                TokenKind::Identifier,
                TokenKind::DoubleColon,
                TokenKind::Identifier,
                TokenKind::Colon,
                TokenKind::Identifier,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn operators_use_maximal_munch() {
        assert_eq!(
            kinds("a <= b ..= c -> d"),
            vec![
                TokenKind::Identifier,
                TokenKind::LessThanOrEqual,
                TokenKind::Identifier,
                TokenKind::RangeInclusive,
                TokenKind::Identifier,
                TokenKind::ThinArrow,
                TokenKind::Identifier,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn comments_and_whitespace_are_skipped() {
        assert_eq!(
            kinds("// note\nlet /* inline */ x = 1;"),
            vec![
                TokenKind::KeywordLet,
                TokenKind::Identifier,
                TokenKind::Assign,
                TokenKind::IntegerLiteral,
                TokenKind::Semicolon,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn empty_source_is_a_lone_eof() {
        assert_eq!(kinds(""), vec![TokenKind::Eof]);
    }
}
