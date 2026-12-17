//! Structural parse of `ON_VIOLATION_ACTION = ...` (ADR 20261216-0053).
//!
//! Snowflake's clause takes `()` to clear, a single property block, or a list
//! of property blocks. This module owns the clause grammar and token
//! consumption so the transform never has to accept a first balanced block and
//! silently drop what follows it. What the properties *mean* (supported keys,
//! action types, target resolution) stays in the transform.
//!
//! Errors are reported as [`ParserError::UnexpectedTokens`] in the order
//! Snowflake reports them; the caller turns each token into one diagnostic
//! line.

#[cfg(not(feature = "std"))]
use alloc::{string::String, vec, vec::Vec};

use crate::{
    ast::Ident,
    tokenizer::{Span, Token, TokenWithSpan},
};

use super::ParserError;

const EOF: TokenWithSpan = TokenWithSpan {
    token: Token::EOF,
    span: Span::empty(),
};

/// The value after `ON_VIOLATION_ACTION =`.
#[derive(Debug)]
pub enum ViolationActionValue {
    /// A scalar value (`NULL`, a string, a number, ...): not a property block.
    Scalar,
    /// `()`: clear the stored actions.
    Clear,
    /// One or more property blocks.
    Blocks(Vec<ViolationActionBlock>),
}

/// One `(KEY = value, ...)` property block.
#[derive(Debug)]
pub struct ViolationActionBlock {
    /// The block's properties in source order.
    pub entries: Vec<ViolationActionEntry>,
}

/// One `KEY = value` property inside a block.
#[derive(Debug)]
pub struct ViolationActionEntry {
    /// The property name.
    pub key: Ident,
    /// The property value.
    pub value: ViolationActionEntryValue,
}

/// A property value. `Name` is only produced for `TARGET`; the other variants
/// carry the single literal token that was written.
#[derive(Debug)]
pub enum ViolationActionEntryValue {
    /// A dotted identifier, as `TARGET = db.schema.task` writes it.
    Name(Vec<Ident>),
    /// An unquoted word.
    Word(TokenWithSpan),
    /// A single-quoted string.
    String(TokenWithSpan),
    /// A numeric literal.
    Number(TokenWithSpan),
}

/// Parse a token slice starting at `ON_VIOLATION_ACTION` and running to the end
/// of the statement. A single trailing semicolon is accepted.
pub fn parse(tokens: &[TokenWithSpan]) -> Result<ViolationActionValue, ParserError> {
    let mut cursor = Cursor::new(tokens);
    let keyword = cursor.next();
    if !is_word(&keyword.token, "ON_VIOLATION_ACTION") {
        return Err(ParserError::UnexpectedTokens(vec![keyword]));
    }
    let eq = cursor.next();
    if eq.token != Token::Eq {
        return Err(ParserError::UnexpectedTokens(vec![eq]));
    }
    let value = match cursor.peek().token {
        Token::EOF => return Err(ParserError::UnexpectedTokens(vec![cursor.next()])),
        Token::LParen => parse_parenthesized(&mut cursor)?,
        _ => {
            // `= TYPE = '...'` is a syntax error at the second `=`, not a
            // scalar value: the parser expects a property block.
            if cursor.nth(1).token == Token::Eq {
                return Err(ParserError::UnexpectedTokens(vec![cursor.nth(1).clone()]));
            }
            return Ok(ViolationActionValue::Scalar);
        }
    };
    let trailing = cursor.next();
    if trailing.token == Token::SemiColon && cursor.peek().token == Token::EOF {
        return Ok(value);
    }
    if trailing.token != Token::EOF {
        return Err(ParserError::UnexpectedTokens(vec![trailing]));
    }
    Ok(value)
}

fn parse_parenthesized(cursor: &mut Cursor<'_>) -> Result<ViolationActionValue, ParserError> {
    cursor.next();
    if cursor.peek().token == Token::RParen {
        cursor.next();
        return Ok(ViolationActionValue::Clear);
    }
    if cursor.peek().token == Token::LParen {
        return Ok(ViolationActionValue::Blocks(parse_list(cursor)?));
    }
    Ok(ViolationActionValue::Blocks(vec![parse_block_body(cursor)
        .map_err(BlockError::into_tokens)?]))
}

impl BlockError {
    fn into_tokens(self) -> ParserError {
        let tokens = match self {
            Self::Empty(token) => vec![token],
            Self::Unexpected(tokens) => tokens,
        };
        ParserError::UnexpectedTokens(tokens)
    }
}

fn parse_list(cursor: &mut Cursor<'_>) -> Result<Vec<ViolationActionBlock>, ParserError> {
    let mut blocks = Vec::new();
    let mut errors = Vec::new();
    loop {
        let open = cursor.next();
        if open.token != Token::LParen {
            errors.push(open);
            if errors.last().is_some_and(|token| token.token != Token::RParen) {
                sync_to_close(cursor, &mut errors);
            }
            return Err(ParserError::UnexpectedTokens(errors));
        }
        match parse_block_body(cursor) {
            Ok(block) => blocks.push(block),
            Err(BlockError::Empty(close)) => {
                errors.push(close);
                // An empty element also makes the enclosing close unexpected.
                if cursor.peek().token == Token::RParen {
                    errors.push(cursor.next());
                }
                return Err(ParserError::UnexpectedTokens(errors));
            }
            Err(BlockError::Unexpected(tokens)) => {
                errors.extend(tokens);
                return Err(ParserError::UnexpectedTokens(errors));
            }
        }
        let separator = cursor.next();
        match separator.token {
            Token::Comma => {}
            Token::RParen => {
                return if errors.is_empty() {
                    Ok(blocks)
                } else {
                    Err(ParserError::UnexpectedTokens(errors))
                };
            }
            Token::EOF => {
                errors.push(separator);
                return Err(ParserError::UnexpectedTokens(errors));
            }
            _ => {
                errors.push(separator);
                // Snowflake resumes at the next comma inside the malformed
                // element, then expects another element there.
                loop {
                    match cursor.next().token {
                        Token::Comma => break,
                        Token::RParen => return Err(ParserError::UnexpectedTokens(errors)),
                        Token::EOF => {
                            errors.push(EOF);
                            return Err(ParserError::UnexpectedTokens(errors));
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

fn sync_to_close(cursor: &mut Cursor<'_>, errors: &mut Vec<TokenWithSpan>) {
    loop {
        match cursor.next().token {
            Token::RParen => return,
            Token::EOF => {
                errors.push(EOF);
                return;
            }
            _ => {}
        }
    }
}

enum BlockError {
    Empty(TokenWithSpan),
    Unexpected(Vec<TokenWithSpan>),
}

impl From<Vec<TokenWithSpan>> for BlockError {
    fn from(tokens: Vec<TokenWithSpan>) -> Self {
        Self::Unexpected(tokens)
    }
}

fn parse_block_body(cursor: &mut Cursor<'_>) -> Result<ViolationActionBlock, BlockError> {
    let mut entries = Vec::new();
    let mut after_comma = false;
    loop {
        let token = cursor.peek().clone();
        if token.token == Token::RParen {
            if entries.is_empty() {
                cursor.next();
                return Err(BlockError::Empty(token));
            }
            if after_comma {
                cursor.next();
                return Err(vec![token].into());
            }
            cursor.next();
            return Ok(ViolationActionBlock { entries });
        }
        let key_token = cursor.next();
        let Token::Word(word) = &key_token.token else {
            return Err(vec![key_token].into());
        };
        let key = Ident {
            value: word.value.clone(),
            quote_style: word.quote_style,
            span: key_token.span,
        };
        let target = word.quote_style.is_none() && word.value.eq_ignore_ascii_case("TARGET");
        let eq = cursor.next();
        if eq.token != Token::Eq {
            return Err(vec![eq].into());
        }
        let value_token = cursor.next();
        let value = if target {
            parse_target(cursor, value_token)?
        } else {
            match value_token.token {
                Token::Word(_) => ViolationActionEntryValue::Word(value_token),
                Token::SingleQuotedString(_) => ViolationActionEntryValue::String(value_token),
                Token::Number(_, _) => ViolationActionEntryValue::Number(value_token),
                _ => return Err(vec![value_token].into()),
            }
        };
        entries.push(ViolationActionEntry { key, value });
        after_comma = false;
        let separator = cursor.peek().clone();
        match separator.token {
            Token::Comma => {
                cursor.next();
                after_comma = true;
            }
            Token::RParen => {
                cursor.next();
                return Ok(ViolationActionBlock { entries });
            }
            // Snowflake allows adjacent properties separated by whitespace.
            Token::Word(_) => {}
            _ => return Err(vec![cursor.next()].into()),
        }
    }
}

fn parse_target(
    cursor: &mut Cursor<'_>,
    first: TokenWithSpan,
) -> Result<ViolationActionEntryValue, BlockError> {
    match first.token {
        Token::Word(_) => {
            let mut parts = vec![ident_from(&first)];
            while cursor.peek().token == Token::Period {
                let dot = cursor.next();
                let next = cursor.peek().clone();
                if !matches!(next.token, Token::Word(_)) {
                    let unexpected = cursor.next();
                    let mut errors = vec![unexpected.clone(), dot];
                    // A close paren ends the block right after the failed
                    // name; anything else is scanned for the block's close so
                    // the separator that should have followed is reported too.
                    if unexpected.token == Token::RParen {
                        return Err(errors.into());
                    }
                    loop {
                        let token = cursor.next();
                        match token.token {
                            Token::Comma => break,
                            Token::RParen => {
                                errors.push(token);
                                return Err(errors.into());
                            }
                            Token::EOF => {
                                errors.push(EOF);
                                return Err(errors.into());
                            }
                            _ => {}
                        }
                    }
                    return Err(errors.into());
                }
                parts.push(ident_from(&cursor.next()));
            }
            Ok(ViolationActionEntryValue::Name(parts))
        }
        Token::SingleQuotedString(_) => Ok(ViolationActionEntryValue::String(first)),
        Token::Number(_, _) => Ok(ViolationActionEntryValue::Number(first)),
        _ => Err(vec![first].into()),
    }
}

fn ident_from(token: &TokenWithSpan) -> Ident {
    let Token::Word(word) = &token.token else {
        return Ident {
            value: String::new(),
            quote_style: None,
            span: token.span,
        };
    };
    Ident {
        value: word.value.clone(),
        quote_style: word.quote_style,
        span: token.span,
    }
}

fn is_word(token: &Token, word: &str) -> bool {
    matches!(token, Token::Word(w) if w.quote_style.is_none() && w.value.eq_ignore_ascii_case(word))
}

struct Cursor<'a> {
    tokens: &'a [TokenWithSpan],
    index: usize,
}

impl<'a> Cursor<'a> {
    const fn new(tokens: &'a [TokenWithSpan]) -> Self {
        Self { tokens, index: 0 }
    }

    fn peek(&self) -> &'a TokenWithSpan {
        self.tokens.get(self.index).unwrap_or(&EOF)
    }

    fn nth(&self, n: usize) -> &'a TokenWithSpan {
        self.tokens.get(self.index + n).unwrap_or(&EOF)
    }

    fn next(&mut self) -> TokenWithSpan {
        let token = self.peek().clone();
        self.index += 1;
        token
    }
}
