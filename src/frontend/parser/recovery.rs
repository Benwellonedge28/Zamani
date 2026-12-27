//! Panic-mode syntax recovery for the Zamani frontend parser.
//!
//! File: src/frontend/parser/recovery.rs
//! Edition: Rust 2021
//! Minimum Rust version: 1.97
//! Safety: Safe Rust only.
//!
//! # Purpose
//!
//! When a grammar production meets malformed input it reports the error and
//! then calls [`RecoveryEngine::synchronize`] with the set of tokens that can
//! restart parsing at its level, such as `;` for a statement or `}` for a
//! block. The engine skips tokens until it reaches one of them, the end of
//! input, or the policy's skip budget, and reports what it did.
//!
//! # Nesting
//!
//! Recovery tracks the delimiters it skips over. A synchronization token
//! inside a group that recovery itself opened does not count: the `;` in
//! `{ a; b; }` does not end a statement-level recovery. A closing delimiter
//! that recovery did not open belongs to an enclosing production. Recovery
//! stops in front of it, without consuming it, so that the enclosing
//! production can close its own group.
//!
//! # Accounting
//!
//! Every skipped token goes through the session's token budget, and every
//! call is recorded as one recovery operation on the session. Recovery always
//! terminates: each step either consumes a token or stops, and the end of
//! input is never consumed.
//!
//! # Scalability
//!
//! The engine keeps no fixed limits of its own. A skip budget exists only
//! when the policy sets one, and the nesting stack grows with the input
//! rather than with any built-in maximum.

#![forbid(unsafe_code)]

use core::fmt;
use core::num::NonZeroUsize;

use crate::frontend::lexer::token_kind::TokenKind;

use super::error::ParseError;
use super::session::ParserSession;
use super::token_sets::TokenSet;

/// How a [`RecoveryEngine`] skips malformed input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct RecoveryPolicy {
    max_skipped_tokens: Option<NonZeroUsize>,
    consume_synchronization_token: bool,
    ignore_nesting: bool,
}

impl RecoveryPolicy {
    /// The default policy: no skip budget, the synchronization token is left
    /// for the caller, and delimiters are tracked.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            max_skipped_tokens: None,
            consume_synchronization_token: false,
            ignore_nesting: false,
        }
    }

    /// Set the most tokens one call may skip. `None` means no budget beyond
    /// the session's own limits.
    #[must_use]
    pub const fn with_max_skipped_tokens(mut self, limit: Option<NonZeroUsize>) -> Self {
        self.max_skipped_tokens = limit;
        self
    }

    /// Choose whether recovery consumes the synchronization token it stops
    /// at. By default the token is left at the cursor.
    #[must_use]
    pub const fn with_consume_synchronization_token(mut self, consume: bool) -> Self {
        self.consume_synchronization_token = consume;
        self
    }

    /// Choose whether recovery ignores delimiter nesting and stops at the
    /// first synchronization token at any depth. Off by default.
    #[must_use]
    pub const fn with_ignore_nesting(mut self, ignore: bool) -> Self {
        self.ignore_nesting = ignore;
        self
    }

    /// The most tokens one call may skip, if limited.
    #[must_use]
    pub const fn max_skipped_tokens(&self) -> Option<NonZeroUsize> {
        self.max_skipped_tokens
    }

    /// Whether recovery consumes the synchronization token.
    #[must_use]
    pub const fn consumes_synchronization_token(&self) -> bool {
        self.consume_synchronization_token
    }

    /// Whether recovery ignores delimiter nesting.
    #[must_use]
    pub const fn ignores_nesting(&self) -> bool {
        self.ignore_nesting
    }
}

/// Why a recovery call stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RecoveryStopReason {
    /// The cursor reached a token from the synchronization set.
    SynchronizationToken,
    /// The cursor reached the end of input.
    EndOfInput,
    /// The policy's skip budget ran out before a boundary was found.
    SkipBudgetExhausted,
    /// The cursor reached a closing delimiter that belongs to an enclosing
    /// production. It was left in place.
    EnclosingDelimiter,
}

impl fmt::Display for RecoveryStopReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SynchronizationToken => "reached a synchronization token",
            Self::EndOfInput => "reached the end of input",
            Self::SkipBudgetExhausted => "skip budget exhausted",
            Self::EnclosingDelimiter => "reached an enclosing closing delimiter",
        })
    }
}

/// What one recovery call did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RecoveryOutcome {
    skipped_tokens: usize,
    stop_reason: RecoveryStopReason,
    synchronization_token: Option<TokenKind>,
    synchronization_token_consumed: bool,
    start_index: usize,
    end_index: usize,
}

impl RecoveryOutcome {
    /// How many tokens were skipped, not counting a consumed
    /// synchronization token.
    #[must_use]
    pub const fn skipped_tokens(&self) -> usize {
        self.skipped_tokens
    }

    /// Why recovery stopped.
    #[must_use]
    pub const fn stop_reason(&self) -> RecoveryStopReason {
        self.stop_reason
    }

    /// The synchronization token recovery stopped at, if any.
    #[must_use]
    pub const fn synchronization_token(&self) -> Option<TokenKind> {
        self.synchronization_token
    }

    /// Whether the synchronization token was consumed.
    #[must_use]
    pub const fn synchronization_token_consumed(&self) -> bool {
        self.synchronization_token_consumed
    }

    /// The cursor's raw token index when recovery started.
    #[must_use]
    pub const fn start_index(&self) -> usize {
        self.start_index
    }

    /// The cursor's raw token index when recovery stopped.
    #[must_use]
    pub const fn end_index(&self) -> usize {
        self.end_index
    }

    /// Whether recovery moved the cursor at all.
    #[must_use]
    pub const fn made_progress(&self) -> bool {
        self.end_index > self.start_index
    }
}

/// Deterministic panic-mode recovery over a parser session.
///
/// The engine is cheap to create and keeps running totals across calls, so
/// one engine can serve a whole parse.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RecoveryEngine {
    policy: RecoveryPolicy,
    operations: usize,
    total_skipped_tokens: usize,
}

impl RecoveryEngine {
    /// Create an engine with the given policy.
    #[must_use]
    pub const fn new(policy: RecoveryPolicy) -> Self {
        Self {
            policy,
            operations: 0,
            total_skipped_tokens: 0,
        }
    }

    /// The policy this engine applies.
    #[must_use]
    pub const fn policy(&self) -> &RecoveryPolicy {
        &self.policy
    }

    /// How many recovery calls this engine has completed.
    #[must_use]
    pub const fn operations(&self) -> usize {
        self.operations
    }

    /// How many tokens this engine has skipped across all calls.
    #[must_use]
    pub const fn total_skipped_tokens(&self) -> usize {
        self.total_skipped_tokens
    }

    /// Skip tokens until the cursor reaches a token in `synchronization`, the
    /// end of input, an enclosing closing delimiter, or the skip budget.
    ///
    /// A token already at the cursor that is in the set is not skipped. The
    /// call is recorded as one recovery operation on the session, even when
    /// nothing was skipped.
    ///
    /// # Errors
    ///
    /// Returns a [`ParseError`] when the session's token or work budget runs
    /// out. Tokens skipped before that stay skipped.
    pub fn synchronize(
        &mut self,
        session: &mut ParserSession<'_, '_>,
        synchronization: &TokenSet,
    ) -> Result<RecoveryOutcome, ParseError> {
        let start_index = session.cursor().raw_index();
        let mut skipped: usize = 0;
        let mut open_groups: Vec<TokenKind> = Vec::new();

        let (stop_reason, synchronization_token) = loop {
            if session.is_eof() {
                break (RecoveryStopReason::EndOfInput, None);
            }

            let kind = session.cursor().peek().kind();
            let at_top_level = open_groups.is_empty() || self.policy.ignore_nesting;

            if at_top_level && synchronization.contains(kind) {
                break (RecoveryStopReason::SynchronizationToken, Some(kind));
            }

            if !self.policy.ignore_nesting {
                if let Some(opener) = opener_for_closer(kind) {
                    match open_groups.iter().rposition(|open| *open == opener) {
                        // A closer with no matching opener inside the
                        // skipped region belongs to an enclosing production.
                        None => break (RecoveryStopReason::EnclosingDelimiter, None),
                        // Closing a group also closes any group opened inside
                        // it that was never closed.
                        Some(position) => open_groups.truncate(position),
                    }
                }
            }

            if let Some(limit) = self.policy.max_skipped_tokens {
                if skipped >= limit.get() {
                    break (RecoveryStopReason::SkipBudgetExhausted, None);
                }
            }

            session.advance_token()?;
            skipped = skipped.saturating_add(1);

            if !self.policy.ignore_nesting && is_opener(kind) {
                open_groups.push(kind);
            }
        };

        let consumed =
            if synchronization_token.is_some() && self.policy.consume_synchronization_token {
                session.advance_token()?;
                true
            } else {
                false
            };

        session.record_recovery()?;

        self.operations = self.operations.saturating_add(1);
        self.total_skipped_tokens = self.total_skipped_tokens.saturating_add(skipped);

        Ok(RecoveryOutcome {
            skipped_tokens: skipped,
            stop_reason,
            synchronization_token,
            synchronization_token_consumed: consumed,
            start_index,
            end_index: session.cursor().raw_index(),
        })
    }
}

const fn is_opener(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::LeftParen | TokenKind::LeftBracket | TokenKind::LeftBrace
    )
}

const fn opener_for_closer(kind: TokenKind) -> Option<TokenKind> {
    match kind {
        TokenKind::RightParen => Some(TokenKind::LeftParen),
        TokenKind::RightBracket => Some(TokenKind::LeftBracket),
        TokenKind::RightBrace => Some(TokenKind::LeftBrace),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontend::lexer::cursor::CursorPosition;
    use crate::frontend::lexer::span::Span;
    use crate::frontend::lexer::token::Token;
    use crate::frontend::parser::session::SessionId;
    use crate::frontend::parser::token_cursor::TokenCursor;

    fn tokens(parts: &[(TokenKind, &'static str)]) -> Vec<Token<'static>> {
        let mut out = Vec::new();
        let mut offset = 0usize;
        for &(kind, lexeme) in parts {
            let end = offset + lexeme.len();
            let span = Span::new(
                CursorPosition::new(offset, 1, offset + 1),
                CursorPosition::new(end, 1, end + 1),
            );
            out.push(Token::borrowed(kind, lexeme, span));
            offset = end + 1;
        }
        let at = CursorPosition::new(offset, 1, offset + 1);
        out.push(Token::synthetic(TokenKind::Eof, Span::new(at, at)));
        out
    }

    fn session<'a>(tokens: &'a [Token<'static>]) -> ParserSession<'a, 'static> {
        let cursor = TokenCursor::new(tokens).expect("valid fixture");
        ParserSession::unlimited(SessionId::new(1), cursor).expect("valid session")
    }

    #[test]
    fn synchronization_tokens_inside_skipped_groups_do_not_count() {
        let stream = tokens(&[
            (TokenKind::Identifier, "bad"),
            (TokenKind::LeftBrace, "{"),
            (TokenKind::Identifier, "a"),
            (TokenKind::Semicolon, ";"),
            (TokenKind::RightBrace, "}"),
            (TokenKind::Semicolon, ";"),
        ]);
        let mut session = session(&stream);
        let set = TokenSet::from_static("statement", &[TokenKind::Semicolon]);

        let outcome = RecoveryEngine::default()
            .synchronize(&mut session, &set)
            .expect("recovery succeeds");

        assert_eq!(outcome.skipped_tokens(), 5);
        assert_eq!(
            outcome.stop_reason(),
            RecoveryStopReason::SynchronizationToken
        );
        assert_eq!(session.cursor().raw_index(), 5);
    }

    #[test]
    fn stops_in_front_of_an_enclosing_closer() {
        let stream = tokens(&[
            (TokenKind::Identifier, "bad"),
            (TokenKind::Plus, "+"),
            (TokenKind::RightBrace, "}"),
            (TokenKind::Semicolon, ";"),
        ]);
        let mut session = session(&stream);
        let set = TokenSet::from_static("statement", &[TokenKind::Semicolon]);

        let outcome = RecoveryEngine::default()
            .synchronize(&mut session, &set)
            .expect("recovery succeeds");

        assert_eq!(outcome.skipped_tokens(), 2);
        assert_eq!(
            outcome.stop_reason(),
            RecoveryStopReason::EnclosingDelimiter
        );
        assert_eq!(session.cursor().peek().kind(), TokenKind::RightBrace);
    }

    #[test]
    fn an_enclosing_closer_in_the_set_is_a_synchronization_token() {
        let stream = tokens(&[(TokenKind::Identifier, "bad"), (TokenKind::RightBrace, "}")]);
        let mut session = session(&stream);
        let set = TokenSet::from_static("block end", &[TokenKind::RightBrace]);

        let outcome = RecoveryEngine::default()
            .synchronize(&mut session, &set)
            .expect("recovery succeeds");

        assert_eq!(
            outcome.stop_reason(),
            RecoveryStopReason::SynchronizationToken
        );
        assert_eq!(outcome.synchronization_token(), Some(TokenKind::RightBrace));
    }

    #[test]
    fn a_closer_also_closes_unclosed_inner_groups() {
        let stream = tokens(&[
            (TokenKind::LeftBrace, "{"),
            (TokenKind::LeftParen, "("),
            (TokenKind::Semicolon, ";"),
            (TokenKind::RightBrace, "}"),
            (TokenKind::Semicolon, ";"),
        ]);
        let mut session = session(&stream);
        let set = TokenSet::from_static("statement", &[TokenKind::Semicolon]);

        let outcome = RecoveryEngine::default()
            .synchronize(&mut session, &set)
            .expect("recovery succeeds");

        assert_eq!(outcome.skipped_tokens(), 4);
        assert_eq!(session.cursor().raw_index(), 4);
    }

    #[test]
    fn ignoring_nesting_stops_at_the_first_token_at_any_depth() {
        let stream = tokens(&[
            (TokenKind::LeftBrace, "{"),
            (TokenKind::Semicolon, ";"),
            (TokenKind::RightBrace, "}"),
        ]);
        let mut session = session(&stream);
        let set = TokenSet::from_static("statement", &[TokenKind::Semicolon]);
        let policy = RecoveryPolicy::new().with_ignore_nesting(true);

        let outcome = RecoveryEngine::new(policy)
            .synchronize(&mut session, &set)
            .expect("recovery succeeds");

        assert_eq!(outcome.skipped_tokens(), 1);
        assert!(outcome.made_progress());
    }

    #[test]
    fn engine_totals_accumulate_and_session_records_each_call() {
        let stream = tokens(&[
            (TokenKind::Identifier, "a"),
            (TokenKind::Semicolon, ";"),
            (TokenKind::Identifier, "b"),
            (TokenKind::Semicolon, ";"),
        ]);
        let mut session = session(&stream);
        let set = TokenSet::from_static("statement", &[TokenKind::Semicolon]);
        let mut engine =
            RecoveryEngine::new(RecoveryPolicy::new().with_consume_synchronization_token(true));

        let first = engine.synchronize(&mut session, &set).expect("first");
        let second = engine.synchronize(&mut session, &set).expect("second");

        assert!(first.synchronization_token_consumed());
        assert_eq!(second.start_index(), 2);
        assert_eq!(engine.operations(), 2);
        assert_eq!(engine.total_skipped_tokens(), 2);
        assert_eq!(session.recovery_count(), 2);
        assert!(session.is_eof());
    }

    #[test]
    fn stop_reasons_display_plainly() {
        assert_eq!(
            RecoveryStopReason::SkipBudgetExhausted.to_string(),
            "skip budget exhausted"
        );
    }
}
