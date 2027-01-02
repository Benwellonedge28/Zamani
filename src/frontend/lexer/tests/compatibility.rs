#![forbid(unsafe_code)]

//! Compatibility regression tests for the Zamani lexer migration.
//!
//! File: src/frontend/lexer/tests/compatibility.rs
//! Edition: Rust 2021
//! Minimum Rust version: 1.97
//!
//! # Purpose
//!
//! Protect the compatibility boundary between:
//!
//! - the spellings the original Zamani lexer accepted;
//! - the canonical `crate::frontend::lexer::TokenKind` vocabulary that the
//!   standard lexer produces for them;
//! - the normative lexical contract in `grammar/specification/lexical.md`.
//!
//! # Integration contract
//!
//! This is a test module, not a second lexer or a production compatibility
//! adapter. It deliberately does not add conversion logic to production code.
//!
//! A production adapter, when introduced, should live in its own module and
//! map legacy token identities to canonical identities explicitly. These
//! tests can then exercise that adapter directly without changing the
//! compatibility cases or making the test suite responsible for conversion.
//!
//! # Scope
//!
//! These tests cover representative stable token identities, reserved words,
//! ordinary domain-specific identifiers, operators, literals, and the
//! separation between lexical identity and domain semantics.
//!
//! They do not claim that every legacy token already has a verified mapping.
//! An unmapped legacy token is reported as an explicit compatibility gap.
//!
//! # Scalability and safety
//!
//! No target-specific capacities or fixed hardware limits are introduced.
//! Tests use small examples to validate contracts, not to define language
//! limits. Production resource budgets belong to the lexer configuration.
//!
//! The tests use safe Rust only.

use crate::frontend::lexer::token::TokenChannel;
use crate::frontend::lexer::token_kind::TokenKind;
use crate::frontend::lexer::tokenize;

/// Lexes `source` with the standard lexer and returns the kind of its one
/// significant token.
///
/// The fragment must hold exactly one token on the default channel, followed
/// by end of input, so that a spelling which splits into several tokens is
/// reported instead of being judged by its first piece.
fn canonical_token(source: &str) -> TokenKind {
    let tokens = tokenize(source)
        .unwrap_or_else(|error| panic!("{source:?} must lex without error: {error}"));
    let significant: Vec<TokenKind> = tokens
        .iter()
        .filter(|token| token.channel() == TokenChannel::Default)
        .map(super::super::token::Token::kind)
        .filter(|kind| *kind != TokenKind::Eof)
        .collect();

    assert_eq!(
        significant.len(),
        1,
        "{source:?} must lex as exactly one token, got {significant:?}"
    );
    assert_eq!(
        tokens.last().map(super::super::token::Token::kind),
        Some(TokenKind::Eof),
        "{source:?} must end with an end-of-input token"
    );

    significant[0]
}

/// Asserts that a spelling the original lexer accepted keeps its intended
/// canonical identity.
fn assert_compatibility(source: &str, expected: TokenKind) {
    let actual = canonical_token(source);

    assert_eq!(
        actual, expected,
        "source {source:?} must lex as {expected:?}, got {actual:?}"
    );
}

#[test]
fn legacy_core_keywords_keep_their_canonical_identity() {
    let cases = [
        ("let", TokenKind::KeywordLet),
        ("var", TokenKind::KeywordVar),
        ("mut", TokenKind::KeywordMut),
        ("const", TokenKind::KeywordConst),
        ("fn", TokenKind::KeywordFn),
        ("return", TokenKind::KeywordReturn),
        ("if", TokenKind::KeywordIf),
        ("else", TokenKind::KeywordElse),
        ("while", TokenKind::KeywordWhile),
        ("match", TokenKind::KeywordMatch),
        ("true", TokenKind::KeywordTrue),
        ("false", TokenKind::KeywordFalse),
    ];

    for (source, expected) in cases {
        assert_compatibility(source, expected);
    }
}

#[test]
fn legacy_module_and_type_keywords_have_canonical_kinds() {
    let cases = [
        ("module", TokenKind::KeywordModule),
        ("import", TokenKind::KeywordImport),
        ("export", TokenKind::KeywordExport),
        ("use", TokenKind::KeywordUse),
        ("type", TokenKind::KeywordType),
        ("struct", TokenKind::KeywordStruct),
        ("enum", TokenKind::KeywordEnum),
        ("trait", TokenKind::KeywordTrait),
        ("impl", TokenKind::KeywordImpl),
        ("class", TokenKind::KeywordClass),
        ("interface", TokenKind::KeywordInterface),
        ("record", TokenKind::KeywordRecord),
        ("where", TokenKind::KeywordWhere),
    ];

    for (source, expected) in cases {
        assert_compatibility(source, expected);
    }
}

#[test]
fn quantum_vocabulary_does_not_require_operation_names_to_be_keywords() {
    // The standard lexer reserves only structural words. Quantum vocabulary
    // is contextual: the parser recognises it by spelling where the grammar
    // gives it meaning (see `standard.rs`), so it lexes as an identifier.
    assert_compatibility("quantum", TokenKind::Identifier);
    assert_compatibility("qubit", TokenKind::Identifier);
    assert_compatibility("circuit", TokenKind::Identifier);

    // Operation names and vendor extensions should normally remain names.
    // The lexer must not need a new keyword for every future operation.
    assert_compatibility("H", TokenKind::Identifier);
    assert_compatibility("custom_gate", TokenKind::Identifier);
    assert_compatibility("vendor_operation", TokenKind::Identifier);
}

#[test]
fn classical_and_hdl_names_remain_ordinary_identifiers() {
    let names = [
        "value",
        "data_width",
        "register_bank",
        "pipeline_stage",
        "signal_out",
        "clock_domain",
        "tensor_rank",
        "network_endpoint",
        "device_capability",
    ];

    for name in names {
        assert_compatibility(name, TokenKind::Identifier);
    }
}

#[test]
fn representative_literals_keep_their_canonical_kinds() {
    assert_compatibility("42", TokenKind::IntegerLiteral);
    assert_compatibility("3.25", TokenKind::FloatLiteral);
    assert_compatibility("\"zamani\"", TokenKind::StringLiteral);
    assert_compatibility("'x'", TokenKind::CharacterLiteral);
}

#[test]
fn longest_match_operators_keep_their_canonical_kinds() {
    let cases = [
        ("==", TokenKind::Equals),
        ("!=", TokenKind::NotEquals),
        ("<=", TokenKind::LessThanOrEqual),
        (">=", TokenKind::GreaterThanOrEqual),
        ("&&", TokenKind::LogicalAnd),
        ("||", TokenKind::LogicalOr),
        ("<<", TokenKind::LeftShift),
        (">>", TokenKind::RightShift),
        ("->", TokenKind::ThinArrow),
        ("=>", TokenKind::FatArrow),
        ("..", TokenKind::Range),
        ("..=", TokenKind::RangeInclusive),
        ("::", TokenKind::DoubleColon),
        ("+=", TokenKind::PlusAssign),
        ("-=", TokenKind::MinusAssign),
        ("*=", TokenKind::StarAssign),
        ("/=", TokenKind::SlashAssign),
    ];

    for (source, expected) in cases {
        assert_compatibility(source, expected);
    }
}

#[test]
fn single_character_delimiters_preserve_identity() {
    let cases = [
        ("(", TokenKind::LeftParen),
        (")", TokenKind::RightParen),
        ("{", TokenKind::LeftBrace),
        ("}", TokenKind::RightBrace),
        ("[", TokenKind::LeftBracket),
        ("]", TokenKind::RightBracket),
        (",", TokenKind::Comma),
        (".", TokenKind::Dot),
        (";", TokenKind::Semicolon),
        (":", TokenKind::Colon),
        ("@", TokenKind::At),
        ("#", TokenKind::Hash),
        ("?", TokenKind::Question),
        ("~", TokenKind::BitNot),
    ];

    for (source, expected) in cases {
        assert_compatibility(source, expected);
    }
}

#[test]
fn legacy_keyword_classification_matches_canonical_categories() {
    // Structural words stay reserved keywords.
    for (source, expected) in [
        ("let", TokenKind::KeywordLet),
        ("record", TokenKind::KeywordRecord),
        ("effect", TokenKind::KeywordEffect),
    ] {
        assert_compatibility(source, expected);
        assert!(expected.is_keyword(), "{source:?} must be a keyword");
    }

    // Domain words that the original lexer reserved are contextual now, so
    // a program can still use them as names.
    for source in ["quantum", "qubit", "learn", "infer", "int"] {
        assert_compatibility(source, TokenKind::Identifier);
    }
}

#[test]
fn domain_names_are_not_misclassified_as_keywords() {
    let names = [
        "H",
        "X",
        "Y",
        "Z",
        "CNOT",
        "SWAP",
        "custom_gate",
        "vendor",
        "vendor_operation",
        "gpu0",
        "qpu0",
        "fpga0",
        "tensor_compute",
        "network_route",
    ];

    for name in names {
        assert_eq!(
            canonical_token(name),
            TokenKind::Identifier,
            "domain or hardware name {name:?} must remain an identifier"
        );
    }
}

#[test]
fn canonical_categories_are_domain_neutral() {
    // TokenKind classifies lexical form, not which compiler backend will
    // eventually process the program.
    assert_eq!(
        TokenKind::Identifier.category(),
        crate::frontend::lexer::token_kind::TokenCategory::Identifier
    );
    assert_eq!(
        TokenKind::IntegerLiteral.category(),
        crate::frontend::lexer::token_kind::TokenCategory::Literal
    );
    assert_eq!(
        TokenKind::QuantumLiteral.category(),
        crate::frontend::lexer::token_kind::TokenCategory::Literal
    );
    assert_eq!(
        TokenKind::LeftShift.category(),
        crate::frontend::lexer::token_kind::TokenCategory::Operator
    );
}

#[test]
fn empty_input_lexes_to_end_of_input_only() {
    let tokens = tokenize("").expect("empty source must lex");

    assert_eq!(
        tokens
            .iter()
            .map(super::super::token::Token::kind)
            .collect::<Vec<_>>(),
        vec![TokenKind::Eof]
    );
}

#[test]
fn legacy_alias_spellings_lex_to_their_canonical_kinds() {
    // The original lexer had two names for each of these spellings
    // (`Arrow`/`ThinArrow`, `Exclamation`/`Not`, `Question`/`QuestionMark`).
    // The canonical vocabulary has one kind for each.
    assert_compatibility("->", TokenKind::ThinArrow);
    assert_compatibility("!", TokenKind::LogicalNot);
    assert_compatibility("?", TokenKind::Question);
    assert_compatibility("&", TokenKind::BitAnd);
    assert_compatibility("|", TokenKind::BitOr);
}

#[test]
fn canonical_token_vocabulary_supports_extended_computing_domains() {
    // These assertions protect representative canonical identities.
    // They do not imply that every spelling is a reserved keyword.
    assert_eq!(
        TokenKind::QuantumLiteral.category(),
        TokenKind::IntegerLiteral.category()
    );
    assert!(!TokenKind::Identifier.is_keyword());
    assert!(TokenKind::KeywordQubit.is_keyword());
}
