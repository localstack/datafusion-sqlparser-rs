#[cfg(not(feature = "std"))]
use alloc::{format, string::ToString, vec::Vec};

use crate::{
    ast::{Expr, ExprWithAlias, SemanticViewQueryClause, TableFactor},
    keywords::Keyword,
    tokenizer::Token,
};

use super::{Parser, ParserError};

impl Parser<'_> {
    /// Parse a [TableFactor::SemanticView]
    pub(super) fn parse_semantic_view_table_factor(&mut self) -> Result<TableFactor, ParserError> {
        self.expect_keyword(Keyword::SEMANTIC_VIEW)?;
        self.expect_token(&Token::LParen)?;

        let name = self.parse_object_name(true)?;

        // Parse DIMENSIONS, METRICS, FACTS and WHERE clauses in flexible order.
        // Written clause order is preserved (Snowflake's output column order
        // follows it), so the clauses are kept in a single ordered vector. Each
        // of DIMENSIONS / METRICS / FACTS may still appear at most once unless
        // the caller takes over validation.
        let mut clauses: Vec<SemanticViewQueryClause> = Vec::new();
        let mut where_clause = None;
        let seen = |clauses: &[SemanticViewQueryClause], want: &SemanticViewQueryClause| {
            clauses
                .iter()
                .any(|c| core::mem::discriminant(c) == core::mem::discriminant(want))
        };

        loop {
            if let Some(validate) = self.semantic_view_clause_validator {
                validate(self, !clauses.is_empty(), where_clause.is_some())?;
            }
            if self.peek_token_ref().token == Token::RParen {
                break;
            }
            if self.parse_keyword(Keyword::DIMENSIONS) {
                let items = self.parse_comma_separated(Parser::parse_semantic_view_element)?;
                let clause = SemanticViewQueryClause::Dimensions(items);
                if self.semantic_view_clause_validator.is_none() && seen(&clauses, &clause) {
                    return Err(ParserError::ParserError(
                        "DIMENSIONS clause can only be specified once".to_string(),
                    ));
                }
                clauses.push(clause);
            } else if self.parse_keyword(Keyword::METRICS) {
                let items = self.parse_comma_separated(Parser::parse_semantic_view_element)?;
                let clause = SemanticViewQueryClause::Metrics(items);
                if self.semantic_view_clause_validator.is_none() && seen(&clauses, &clause) {
                    return Err(ParserError::ParserError(
                        "METRICS clause can only be specified once".to_string(),
                    ));
                }
                clauses.push(clause);
            } else if self.parse_keyword(Keyword::FACTS) {
                let items = self.parse_comma_separated(Parser::parse_semantic_view_element)?;
                let clause = SemanticViewQueryClause::Facts(items);
                if self.semantic_view_clause_validator.is_none() && seen(&clauses, &clause) {
                    return Err(ParserError::ParserError(
                        "FACTS clause can only be specified once".to_string(),
                    ));
                }
                clauses.push(clause);
            } else if self.parse_keyword(Keyword::WHERE) {
                if where_clause.is_some() {
                    return Err(ParserError::ParserError(
                        "WHERE clause can only be specified once".to_string(),
                    ));
                }
                where_clause = Some(self.parse_expr()?);
            } else {
                let tok = self.peek_token_ref();
                parser_err!(
                    format!(
                        "Expected one of DIMENSIONS, METRICS, FACTS or WHERE, got {}",
                        tok.token
                    ),
                    tok.span.start
                )?;
            }
        }

        self.expect_token(&Token::RParen)?;

        let alias = self.maybe_parse_table_alias()?;

        Ok(TableFactor::SemanticView {
            name,
            clauses,
            where_clause,
            alias,
        })
    }

    fn parse_semantic_view_element(&mut self) -> Result<ExprWithAlias, ParserError> {
        let expr = self.parse_wildcard_expr()?;
        let has_as = self.parse_keyword(Keyword::AS);
        let has_bare_alias = if !has_as
            && matches!(expr, Expr::Identifier(_) | Expr::CompoundIdentifier(_))
        {
            let [alias, following] = self.peek_tokens_ref();
            matches!(&alias.token, Token::Word(word) if !Self::is_semantic_view_clause(word.keyword))
                && (matches!(&following.token, Token::Comma | Token::RParen)
                    || matches!(&following.token, Token::Word(word) if Self::is_semantic_view_clause(word.keyword)))
        } else {
            false
        };
        let alias = if has_as || has_bare_alias {
            Some(self.parse_identifier()?)
        } else {
            None
        };
        Ok(ExprWithAlias { expr, alias })
    }

    fn is_semantic_view_clause(keyword: Keyword) -> bool {
        matches!(
            keyword,
            Keyword::METRICS | Keyword::FACTS | Keyword::DIMENSIONS | Keyword::WHERE
        )
    }
}
