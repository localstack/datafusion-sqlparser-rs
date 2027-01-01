// Licensed to the Apache Software Foundation (ASF) under one
// or more contributor license agreements.  See the NOTICE file
// distributed with this work for additional information
// regarding copyright ownership.  The ASF licenses this file
// to you under the Apache License, Version 2.0 (the
// "License"); you may not use this file except in compliance
// with the License.  You may obtain a copy of the License at
//
//   http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing,
// software distributed under the License is distributed on an
// "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
// KIND, either express or implied.  See the License for the
// specific language governing permissions and limitations
// under the License.

#[cfg(not(feature = "std"))]
use crate::alloc::string::ToString;
use crate::ast::helpers::attached_token::AttachedToken;
use crate::ast::helpers::key_value_options::{
    KeyValueOption, KeyValueOptionKind, KeyValueOptions, KeyValueOptionsDelimiter,
};
use crate::ast::helpers::stmt_create_database::CreateDatabaseBuilder;
use crate::ast::helpers::stmt_create_table::CreateTableBuilder;
use crate::ast::helpers::stmt_data_loading::{
    FileStagingCommand, StageLoadSelectItem, StageLoadSelectItemKind, StageParamsObject,
};
use crate::ast::{
    AlterAlertOperation, AlterAuthenticationPolicyOperation, AlterBackupPolicyOperation,
    AlterBackupSetOperation, AlterColumnOperation, AlterDataMovementPolicyOperation,
    AlterDatabaseRoleOperation, AlterExternalVolumeOperation, AlterFileFormatOperation,
    AlterIngressPolicyOperation, AlterMaintenancePolicyOperation,
    AlterMaskingPolicyOperation, AlterNetworkRuleOperation, AlterPasswordPolicyOperation,
    AlterProcedure, AlterProcedureOperation, AlterRoleOperation, AlterSemanticViewOperation,
    AlterSessionPolicyOperation, AlterSnowflakeSecretOperation, AlterStageOperation,
    AlterStreamlitOperation, AlterTable, AlterTableOperation, AlterTableType, AlterTagOperation,
    AlterTaskGraphContactAssignment, AlterTaskGraphOperation, AlterTaskGraphProperty,
    AlterTaskGraphPropertyName, AlterTaskGraphPropertyValue, AlterTaskGraphTagAssignment,
    AlterTokenizationPolicyOperation,
    TaskGraphDefault, TaskGraphDefaultKey, TaskGraphDefaultValue,
    BackupPolicyPhase, BackupSetTargetKind, CatalogRestAuthentication, CatalogRestBlock,
    CatalogRestConfig,
    CatalogSource, CatalogSyncNamespaceMode, CatalogTableFormat, ColumnOption, ColumnPolicy,
    ColumnPolicyProperty, ContactEntry, CopyIntoSnowflakeKind, CreateFunction, CreateFunctionBody,
    CreateSemanticView, CreateTable, CreateTableCopyKind, CreateTableLikeKind, DatabaseReplica,
    DataMovementPolicyRuleList, DollarQuotedString,
    DynamicTableStartAt, Expr, ExternalAccessAllowedList, ExternalAccessHttpRules, ExternalFunctionCompression, ExternalFunctionHeader,
    ExternalFunctionParams, ExternalTablePartitionColumn, ExternalVolumeEncryption,
    ExternalVolumeStorageLocation, FunctionArg, FunctionArgExpr, FunctionBehavior, FunctionCalledOnNull, FunctionReturnType,
    GeneratedAs, Ident, IdentityParameters, IdentityProperty, IdentityPropertyFormatKind,
    IdentityPropertyKind, IdentityPropertyOrder, InitializeKind, Insert, ModifyBackupAction,
    MultiTableInsertIntoClause, MultiTableInsertType, MultiTableInsertValue,
    MultiTableInsertValues, MultiTableInsertWhenClause, ObjectName, ObjectNamePart, ObjectNamePartFunction, ObjectType,
    OperateFunctionArg, ProcedureExecuteAs, Query, RefreshModeKind, RenameTableNameKind,
    RowAccessPolicy, SemanticViewClause, SemanticViewColumnAccess, SemanticViewCortexSearch,
    SemanticViewDistinctRange, SemanticViewExecuteAs, SemanticViewExpr,
    SemanticViewImmutableWhere, SemanticViewImport, SemanticViewImportAiAction,
    SemanticViewImportSelector, SemanticViewNonAdditiveDimension,
    SemanticViewRelationship, SemanticViewTable, SemanticViewTableSource, SemanticViewVariable,
    SetExpr, ShowKeysKind, ShowObjects,
    ShowPolicyEntity, ShowSemanticElementKind, ShowSemanticLimitSyntax,
    ShowStatementFilter, ShowStatementFilterPosition, ShowStatementOptions,
    SqlOption, Statement, StorageLifecyclePolicy, StorageSerializationPolicy, TableObject, Tag,
    TagsColumnOption, TaskGraphPropertyValue, TaskGraphQuote, Value, ValueWithSpan, WrappedCollection,
};
use crate::dialect::{Dialect, Precedence};
use crate::keywords::Keyword;
use crate::parser::{IsOptional, Parser, ParserError, TableCopyListGrammar};
use crate::tokenizer::TokenWithSpan;
use crate::tokenizer::{Span, Token, Word};
#[cfg(not(feature = "std"))]
use alloc::boxed::Box;
#[cfg(not(feature = "std"))]
use alloc::string::String;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;
#[cfg(not(feature = "std"))]
use alloc::{format, vec};
use core::cell::RefCell;
use core::ops::Range;

use super::keywords::RESERVED_FOR_IDENTIFIER;

const RESERVED_KEYWORDS_FOR_SELECT_ITEM_OPERATOR: [Keyword; 1] = [Keyword::CONNECT_BY_ROOT];

// See: <https://docs.snowflake.com/en/sql-reference/reserved-keywords>
const RESERVED_KEYWORDS_FOR_TABLE_FACTOR: &[Keyword] = &[
    Keyword::ALL,
    Keyword::ALTER,
    Keyword::AND,
    Keyword::ANY,
    Keyword::AS,
    Keyword::BETWEEN,
    Keyword::BY,
    Keyword::CHECK,
    Keyword::COLUMN,
    Keyword::CONNECT,
    Keyword::CREATE,
    Keyword::CROSS,
    Keyword::CURRENT,
    Keyword::DELETE,
    Keyword::DISTINCT,
    Keyword::DROP,
    Keyword::ELSE,
    Keyword::EXISTS,
    Keyword::FOLLOWING,
    Keyword::FOR,
    Keyword::FROM,
    Keyword::FULL,
    Keyword::GRANT,
    Keyword::GROUP,
    Keyword::HAVING,
    Keyword::ILIKE,
    Keyword::IN,
    Keyword::INCREMENT,
    Keyword::INNER,
    Keyword::INSERT,
    Keyword::INTERSECT,
    Keyword::INTO,
    Keyword::IS,
    Keyword::JOIN,
    Keyword::LEFT,
    Keyword::LIKE,
    Keyword::MINUS,
    Keyword::NATURAL,
    Keyword::NOT,
    Keyword::NULL,
    Keyword::OF,
    Keyword::ON,
    Keyword::OR,
    Keyword::ORDER,
    Keyword::QUALIFY,
    Keyword::REGEXP,
    Keyword::REVOKE,
    Keyword::RIGHT,
    Keyword::RLIKE,
    Keyword::ROW,
    Keyword::ROWS,
    Keyword::SAMPLE,
    Keyword::SELECT,
    Keyword::SET,
    Keyword::SOME,
    Keyword::START,
    Keyword::TABLE,
    Keyword::TABLESAMPLE,
    Keyword::THEN,
    Keyword::TO,
    Keyword::TRIGGER,
    Keyword::UNION,
    Keyword::UNIQUE,
    Keyword::UPDATE,
    Keyword::USING,
    Keyword::VALUES,
    Keyword::WHEN,
    Keyword::WHENEVER,
    Keyword::WHERE,
    Keyword::WINDOW,
    Keyword::WITH,
];

/// A [`Dialect`] for [Snowflake](https://www.snowflake.com/)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SnowflakeDialect;

impl SnowflakeDialect {
    /// Snowflake's reserved keywords, which a bare identifier cannot be.
    pub fn is_reserved_keyword(keyword: Keyword) -> bool {
        RESERVED_KEYWORDS_FOR_TABLE_FACTOR.contains(&keyword)
    }

    /// Consume a bare `NULL` value for a nullable `ALTER APPLICATION SET SPECIFICATION` property.
    pub fn parse_application_specification_property_null(parser: &mut Parser, key: &str) -> bool {
        matches!(
            key,
            "VALUE" | "OAUTH_ALLOWED_SCOPES" | "OAUTH_AUTHORIZATION_ENDPOINT"
        ) && parser.parse_keyword(Keyword::NULL)
    }

    /// Parse the optional `[WITH] TAG (...)` clause directly after a task graph name.
    pub fn parse_task_graph_tags(parser: &mut Parser) -> Result<Vec<Tag>, ParserError> {
        if !parser.parse_keywords(&[Keyword::WITH, Keyword::TAG])
            && !parser.parse_keyword(Keyword::TAG)
        {
            return Ok(Vec::new());
        }
        parser.expect_token(&Token::LParen)?;
        let tags = parser.parse_comma_separated(Parser::parse_tag)?;
        parser.expect_token(&Token::RParen)?;
        Ok(tags)
    }
}

impl SnowflakeDialect {
    /// The Snowflake statement grammar minus the `BEGIN … END` scripting block.
    ///
    /// Deliberately kept out of [`Dialect::parse_statement`]: a scripting block
    /// recurses `parse_statement` -> `parse_begin_exception_end` ->
    /// `parse_scripting_statement_list` -> `parse_statement`, so every byte of
    /// the `parse_statement` frame is paid once per nesting level. An
    /// unoptimized build reserves a slot for each `maybe_parse` interceptor's
    /// `Statement`-sized result for the whole frame, taken branch or not, and
    /// there are dozens of them below. Holding them in a frame that is *not*
    /// live across the recursion is what keeps `MAX_SCRIPTING_BLOCK_DEPTH`
    /// levels of nesting inside a PostgreSQL backend stack.
    #[inline(never)]
    fn parse_statement_tail(parser: &mut Parser) -> Option<Result<Statement, ParserError>> {
        if parser.in_scripting_block() && static_python_procedure(parser) {
            return Some(Ok(Statement::CreatePythonProcedure {
                sql: capture_statement_sql(parser),
            }));
        }
        if parser.parse_keywords(&[Keyword::DEFINE, Keyword::TASK]) {
            return Some(parser.parse_define_task());
        }
        if let Some(statement) = parse_show_regions(parser) {
            return Some(statement);
        }
        if let Some(statement) = parse_feature_statement(parser) {
            return Some(statement);
        }
        if let Some(statement) = parse_mcp_server(parser) {
            return Some(statement);
        }
        if let Some(statement) = parse_dbt_project(parser) {
            return Some(statement);
        }
        if let Some(statement) = parse_row_access_compat(parser) {
            return Some(statement);
        }
        if let Some(statement) = parse_projection_policy(parser) {
            return Some(statement);
        }
        if parser.in_scripting_block() && static_join_policy_statement(parser) {
            return Some(Ok(Statement::JoinPolicySql {
                sql: capture_statement_sql(parser),
            }));
        }
        // The search-optimization clause has no grammar here; a top-level
        // statement is rewritten before dialect dispatch, so carry a body
        // statement's text for the same rewrite when the body is lowered.
        if parser.in_scripting_block() && search_optimization_statement(parser) {
            return Some(Ok(Statement::ExternalAgent {
                sql: capture_statement_sql(parser),
            }));
        }
        if parser.in_scripting_block()
            && privacy_policy_statement(|index| &parser.peek_nth_token_ref(index).token).is_some()
        {
            return Some(parse_feature_sql(parser).map(|sql| Statement::PrivacyPolicySql { sql }));
        }
        if let Some(statement) = parse_cortex_agent(parser) {
            return Some(statement);
        }
        if let Some(statement) = parse_model_registry(parser) {
            return Some(statement);
        }
        // Snowflake scripting `FETCH <cursor> INTO <var> [, ...]` has no
        // direction and no FROM/IN, so it can't go through the ISO parser.
        // Intercept only that shape; anything else falls through untouched.
        if parser.peek_keyword(Keyword::FETCH) {
            if let Ok(Some(stmt)) = parser.maybe_parse(parse_fetch_into) {
                return Some(Ok(stmt));
            }
        }

        // ALTER TASK GRAPH [ IF EXISTS ] <name>
        //     { SET <property> = <value> [, ...] | UNSET <property> [, ...]
        //     | SET TASK_DEFAULTS ( ... ) | UNSET TASK_DEFAULTS ( ... )
        //     | MODIFY WHEN <condition> | REMOVE WHEN
        //     | COMMIT | REVERT | RESUME | SUSPEND }.
        // Only the complete graph form wins over a classic task whose name
        // starts with GRAPH; every other shape falls through to classic
        // ALTER TASK, which resolves the name GRAPH as a task. An incomplete
        // `MODIFY`/`REMOVE` clause falls through too, and the parser
        // diagnostics reproduce Cloud's positioned error once classic parsing
        // fails. A `WHEN` condition that parses but Cloud rejects (`XOR`,
        // `IS [NOT] TRUE|FALSE|UNKNOWN`) is kept in the graph AST and rejected
        // by the transform, which knows the statement is a graph.
        if let Ok(Some(statement)) = parser.maybe_parse(|parser| {
            parser.expect_keywords(&[Keyword::ALTER, Keyword::TASK, Keyword::GRAPH])?;
            let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
            let name = parser.parse_object_name(false)?;
            let operation = if parser.parse_keyword(Keyword::SET) {
                if parser.parse_keyword(Keyword::CONTACT) {
                    AlterTaskGraphOperation::SetContact(
                        parse_alter_task_graph_contact_assignments(parser)?,
                    )
                } else if parser.parse_keyword(Keyword::TASK_DEFAULTS) {
                    AlterTaskGraphOperation::SetTaskDefaults(parse_task_graph_defaults(parser)?)
                } else if parser.parse_keyword(Keyword::TAG) {
                    AlterTaskGraphOperation::SetTags(parse_alter_task_graph_tag_assignments(
                        parser,
                    )?)
                } else {
                    AlterTaskGraphOperation::Set(parse_alter_task_graph_properties(parser)?)
                }
            } else if parser.parse_keyword(Keyword::UNSET) {
                if parser.parse_keyword(Keyword::CONTACT) {
                    AlterTaskGraphOperation::UnsetContact(parse_alter_task_graph_contact_names(
                        parser,
                    )?)
                } else if parser.parse_keyword(Keyword::TASK_DEFAULTS) {
                    AlterTaskGraphOperation::UnsetTaskDefaults(parse_task_graph_default_keys(
                        parser,
                    )?)
                } else if parser.parse_keyword(Keyword::TAG) {
                    AlterTaskGraphOperation::UnsetTags(parse_alter_task_graph_tag_names(parser)?)
                } else {
                    AlterTaskGraphOperation::Unset(parse_alter_task_graph_property_names(parser)?)
                }
            } else if parser.parse_keyword(Keyword::MODIFY) {
                if !parser.parse_keyword(Keyword::WHEN) {
                    return parser.expected("WHEN after ALTER TASK GRAPH MODIFY", parser.peek_token());
                }
                AlterTaskGraphOperation::ModifyWhen(parser.parse_expr()?)
            } else if parser.parse_keyword(Keyword::REMOVE) {
                if !parser.parse_keyword(Keyword::WHEN) {
                    return parser.expected("WHEN after ALTER TASK GRAPH REMOVE", parser.peek_token());
                }
                AlterTaskGraphOperation::RemoveWhen
            } else if parser.parse_keyword(Keyword::COMMIT) {
                AlterTaskGraphOperation::Commit
            } else if parser.parse_keyword(Keyword::REVERT) {
                AlterTaskGraphOperation::Revert
            } else if parser.parse_keyword(Keyword::RESUME) {
                AlterTaskGraphOperation::Resume
            } else if parser.parse_keyword(Keyword::SUSPEND) {
                AlterTaskGraphOperation::Suspend
            } else {
                return parser.expected(
                    "SET, UNSET, MODIFY, REMOVE, COMMIT, REVERT, RESUME, or SUSPEND after ALTER TASK GRAPH",
                    parser.peek_token(),
                );
            };
            if !matches!(parser.peek_token_ref().token, Token::EOF | Token::SemiColon) {
                return parser.expected_ref("end of statement", parser.peek_token_ref());
            }
            Ok(Statement::AlterTaskGraph {
                if_exists,
                name,
                operation,
            })
        }) {
            return Some(Ok(statement));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::DYNAMIC, Keyword::TABLE]) {
            // ALTER DYNAMIC TABLE
            return Some(parse_alter_dynamic_table(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::MATERIALIZED, Keyword::VIEW]) {
            // ALTER MATERIALIZED VIEW
            return Some(parse_alter_materialized_view(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::EXTERNAL, Keyword::VOLUME]) {
            // ALTER EXTERNAL VOLUME
            return Some(parse_alter_external_volume(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::EXTERNAL, Keyword::TABLE]) {
            // ALTER EXTERNAL TABLE
            return Some(parse_alter_external_table(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::STORAGE, Keyword::INTEGRATION]) {
            // ALTER STORAGE INTEGRATION
            return Some(parse_alter_storage_integration(parser, false));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::INTEGRATION]) {
            return Some(parse_alter_bare_integration(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::CATALOG, Keyword::INTEGRATION]) {
            return Some((|| {
                let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                let name = parser.parse_object_name(false)?;
                parser.expect_keyword(Keyword::SET)?;
                let set_options = parser.parse_catalog_integration_options()?;
                Ok(Statement::AlterCatalogIntegration {
                    name,
                    if_exists,
                    set_options,
                })
            })());
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::API, Keyword::INTEGRATION]) {
            // ALTER API INTEGRATION
            return Some(parse_alter_api_integration(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::SECURITY, Keyword::INTEGRATION]) {
            // ALTER SECURITY INTEGRATION
            return Some(parse_alter_security_integration(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::NOTIFICATION, Keyword::INTEGRATION]) {
            // ALTER NOTIFICATION INTEGRATION
            return Some(parse_alter_notification_integration(parser));
        }

        if parser.parse_keywords(&[
            Keyword::ALTER,
            Keyword::EXTERNAL,
            Keyword::ACCESS,
            Keyword::INTEGRATION,
        ]) {
            // ALTER EXTERNAL ACCESS INTEGRATION
            return Some(parse_alter_external_access_integration(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::PROCEDURE]) {
            // ALTER PROCEDURE
            return Some(parse_alter_procedure(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::GIT, Keyword::REPOSITORY]) {
            return Some((|| {
                let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                let name = parser.parse_object_name(false)?;
                if parser.parse_keyword(Keyword::FETCH) {
                    return Ok(Statement::FetchGitRepository { if_exists, name });
                }
                if parser.parse_keywords(&[Keyword::RENAME, Keyword::TO]) {
                    return Ok(Statement::AlterGitRepository {
                        if_exists,
                        name,
                        operation: crate::ast::AlterGitRepositoryOperation::RenameTo(
                            parser.parse_object_name(false)?,
                        ),
                    });
                }
                let unset = parser.expect_one_of_keywords(&[Keyword::SET, Keyword::UNSET])?
                    == Keyword::UNSET;
                let operation = if parser.parse_keyword(Keyword::TAG) {
                    if unset {
                        crate::ast::AlterGitRepositoryOperation::UnsetTags(
                            parser
                                .parse_comma_separated(|parser| parser.parse_object_name(false))?,
                        )
                    } else {
                        crate::ast::AlterGitRepositoryOperation::SetTags(
                            parser.parse_comma_separated(Parser::parse_tag)?,
                        )
                    }
                } else if unset {
                    crate::ast::AlterGitRepositoryOperation::Unset(
                        parser.parse_comma_separated(Parser::parse_identifier)?,
                    )
                } else {
                    let options = parse_streamlit_options(parser)?;
                    if options.is_empty() {
                        return parser.expected("property", parser.peek_token());
                    }
                    crate::ast::AlterGitRepositoryOperation::Set(options)
                };
                Ok(Statement::AlterGitRepository {
                    if_exists,
                    name,
                    operation,
                })
            })());
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::STREAMLIT]) {
            return Some(parse_alter_streamlit(parser));
        }

        if parser.parse_keywords(&[Keyword::EXECUTE, Keyword::STREAMLIT]) {
            return Some(parse_execute_streamlit(parser));
        }
        if matches!(&parser.peek_token_ref().token, Token::Word(word) if word.keyword == Keyword::EXECUTE)
        {
            let first = parser.peek_nth_token(1);
            let second = parser.peek_nth_token(2);
            if let (Token::Word(first), Token::Word(second)) = (&first.token, &second.token) {
                let modern = first.value.eq_ignore_ascii_case("CODE")
                    && second.value.eq_ignore_ascii_case("BUNDLE");
                let legacy = first.value.eq_ignore_ascii_case("NOTEBOOK")
                    && second.value.eq_ignore_ascii_case("PROJECT");
                if first.quote_style.is_none() && second.quote_style.is_none() && (modern || legacy)
                {
                    let execute_token = AttachedToken(parser.next_token());
                    parser.next_token();
                    parser.next_token();
                    return Some(parse_execute_code_bundle(parser, legacy, execute_token));
                }
            }
            if matches!(&first.token, Token::Word(word) if word.quote_style.is_none() && word.value.eq_ignore_ascii_case("NOTEBOOK"))
            {
                let execute_token = AttachedToken(parser.next_token());
                parser.next_token();
                return Some((|| {
                    let name = parser.parse_object_name(false)?;
                    let args = if parser.consume_token(&Token::LParen) {
                        let args =
                            parser.parse_comma_separated0(Parser::parse_expr, Token::RParen)?;
                        parser.expect_token(&Token::RParen)?;
                        args
                    } else {
                        Vec::new()
                    };
                    Ok(Statement::ExecuteNotebook {
                        execute_token,
                        name,
                        args,
                    })
                })());
            }
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::FILE, Keyword::FORMAT]) {
            // ALTER FILE FORMAT
            return Some(parse_alter_file_format(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::TAG]) {
            // ALTER TAG
            return Some(parse_alter_tag(parser));
        }

        // ALTER DATABASE ROLE [IF EXISTS] <name> { RENAME TO <new> |
        // SET COMMENT = '…' | UNSET COMMENT } — must win before the ALTER
        // DATABASE tag form below, which unconditionally consumes ALTER DATABASE.
        if let Ok(Some(stmt)) = parser.maybe_parse(|p| {
            p.expect_keywords(&[Keyword::ALTER, Keyword::DATABASE, Keyword::ROLE])?;
            parse_alter_database_role(p)
        }) {
            return Some(Ok(stmt));
        }
        if let Ok(Some(stmt)) = parser.maybe_parse(|p| {
            p.expect_keywords(&[Keyword::ALTER, Keyword::APPLICATION, Keyword::ROLE])?;
            parse_alter_application_role(p)
        }) {
            return Some(Ok(stmt));
        }

        // ALTER DATABASE ROLE [IF EXISTS] <name> { SET TAG | UNSET TAG } —
        // intercept only the tag form; must win before the ALTER DATABASE tag
        // form below, which unconditionally consumes ALTER DATABASE.
        if let Ok(Some(stmt)) = parser.maybe_parse(|p| {
            p.expect_keywords(&[Keyword::ALTER, Keyword::DATABASE, Keyword::ROLE])?;
            parse_alter_object_set_tags(p, ObjectType::DatabaseRole)
        }) {
            return Some(Ok(stmt));
        }

        if let Ok(Some(stmt)) = parser.maybe_parse(|p| {
            p.expect_keywords(&[Keyword::ALTER, Keyword::JOIN, Keyword::POLICY])?;
            parse_alter_object_set_tags(p, ObjectType::JoinPolicy)
        }) {
            return Some(Ok(stmt));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::DATABASE]) {
            if let Ok(Some((name, if_exists))) = parser.maybe_parse(|p| {
                let if_exists = p.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                let name = p.parse_object_name(false)?;
                p.expect_keyword(Keyword::UPDATE)?;
                if !parse_bare_word(p, "LINKED_CATALOG") {
                    return p.expected_ref("LINKED_CATALOG", p.peek_token_ref());
                }
                p.expect_keyword(Keyword::SET)?;
                if !parse_bare_word(p, "ALLOWED_WRITE_OPERATIONS") {
                    return p.expected_ref("ALLOWED_WRITE_OPERATIONS", p.peek_token_ref());
                }
                Ok((name, if_exists))
            }) {
                return Some((|| {
                    parser.expect_token(&Token::Eq)?;
                    Ok(Statement::AlterCatalogLinkedWriteMode {
                        name,
                        if_exists,
                        value: parser.parse_expr()?,
                    })
                })());
            }
            // ALTER DATABASE <name> { SET TAG | UNSET TAG }
            return Some(parse_alter_object_set_tags(parser, ObjectType::Database));
        }

        // ALTER SCHEMA <name> { SET TAG | UNSET TAG } — intercept only the tag
        // form; every other ALTER SCHEMA form (RENAME TO, SET OPTIONS, SET
        // DEFAULT COLLATE, ADD/DROP REPLICA, OWNER TO) fails the closure and
        // falls through to the generic parse_alter_schema.
        if let Ok(Some(stmt)) = parser.maybe_parse(|p| {
            p.expect_keywords(&[Keyword::ALTER, Keyword::SCHEMA])?;
            parse_alter_object_set_tags(p, ObjectType::Schema)
        }) {
            return Some(Ok(stmt));
        }

        // ALTER WAREHOUSE [IF EXISTS] <name> { SET TAG | UNSET TAG } — intercept
        // only the tag form. Every other ALTER WAREHOUSE form (SET <property>,
        // UNSET, SUSPEND, RESUME, RENAME TO, ABORT ALL QUERIES) fails the closure
        // and falls through to Parser::parse_alter_warehouse, which also keeps
        // the bare (name-less) form a syntax error — the tag form requires a name.
        if let Ok(Some(stmt)) = parser.maybe_parse(|p| {
            p.expect_keywords(&[Keyword::ALTER, Keyword::WAREHOUSE])?;
            parse_alter_object_set_tags(p, ObjectType::Warehouse)
        }) {
            return Some(Ok(stmt));
        }

        // ALTER ROLE [IF EXISTS] <name> { SET TAG | UNSET TAG } — intercept only
        // the tag form (mirroring ALTER SCHEMA); every other ALTER ROLE form
        // (RENAME TO, SET/UNSET COMMENT) fails the closure and falls through to
        // the generic grammar.
        if let Ok(Some(stmt)) = parser.maybe_parse(|p| {
            p.expect_keywords(&[Keyword::ALTER, Keyword::ROLE])?;
            parse_alter_object_set_tags(p, ObjectType::Role)
        }) {
            return Some(Ok(stmt));
        }

        // ALTER USER [IF EXISTS] <name> { SET TAG | UNSET TAG } — intercept only
        // the tag form so it rides the shared object-tag machinery; every other
        // ALTER USER form fails the closure and falls through to the generic
        // parse_alter_user grammar.
        if let Ok(Some(stmt)) = parser.maybe_parse(|p| {
            p.expect_keywords(&[Keyword::ALTER, Keyword::USER])?;
            parse_alter_object_set_tags(p, ObjectType::User)
        }) {
            return Some(Ok(stmt));
        }

        // ALTER ROLE [IF EXISTS] <name> { RENAME TO <new> | SET COMMENT = '…' |
        // UNSET COMMENT } — the non-tag account-role forms. The tag form above is
        // tried first; anything that isn't one of these three fails the closure
        // and falls through to Parser::parse_alter_role (the 001003 dialect
        // guard), keeping unsupported forms an error.
        if let Ok(Some(stmt)) = parser.maybe_parse(|p| {
            p.expect_keywords(&[Keyword::ALTER, Keyword::ROLE])?;
            parse_alter_role(p)
        }) {
            return Some(Ok(stmt));
        }

        // ALTER STAGE [IF EXISTS] <name> { SET TAG | UNSET TAG } — intercept only
        // the tag form. Every other ALTER STAGE form (SET <property>, RENAME TO)
        // fails the closure (the `TAG` keyword is absent) and falls through to
        // parse_alter_stage, which keeps the bare (name-less) form a syntax error.
        if let Ok(Some(stmt)) = parser.maybe_parse(|p| {
            p.expect_keywords(&[Keyword::ALTER, Keyword::STAGE])?;
            parse_alter_object_set_tags(p, ObjectType::Stage)
        }) {
            return Some(Ok(stmt));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::STAGE]) {
            // ALTER STAGE
            return Some(parse_alter_stage(parser));
        }

        // ALTER ALERT [IF EXISTS] <name> { SET TAG | UNSET TAG } — intercept only
        // the tag form so it rides the shared object-tag machinery; every other
        // ALTER ALERT form fails the closure and falls through to
        // parse_alter_alert below.
        if let Ok(Some(stmt)) = parser.maybe_parse(|p| {
            p.expect_keywords(&[Keyword::ALTER, Keyword::ALERT])?;
            parse_alter_object_set_tags(p, ObjectType::Alert)
        }) {
            return Some(Ok(stmt));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::ALERT]) {
            // ALTER ALERT (RESUME / SUSPEND / SET / UNSET / MODIFY)
            return Some(parse_alter_alert(parser));
        }

        if parser.parse_keywords(&[
            Keyword::ALTER,
            Keyword::ROW,
            Keyword::ACCESS,
            Keyword::POLICY,
        ]) {
            // ALTER ROW ACCESS POLICY
            return Some(parse_alter_row_access_policy(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::MASKING, Keyword::POLICY]) {
            // ALTER MASKING POLICY
            return Some(parse_alter_masking_policy(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::TOKENIZATION, Keyword::POLICY]) {
            // ALTER TOKENIZATION POLICY
            return Some(parse_alter_tokenization_policy(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::PASSWORD, Keyword::POLICY]) {
            // ALTER PASSWORD POLICY
            return Some(parse_alter_password_policy(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::FEATURE, Keyword::POLICY]) {
            return Some((|| {
                let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                let name = parser.parse_object_name(false)?;
                let operation = if parser.parse_keyword(Keyword::SET)
                    || parser.peek_token_ref().token == Token::make_keyword("AS")
                {
                    AlterMaintenancePolicyOperation::Set(parse_feature_policy_options(parser)?)
                } else {
                    parse_metadata_policy_operation(parser)?
                };
                Ok(Statement::AlterFeaturePolicy {
                    if_exists,
                    name,
                    operation,
                })
            })());
        }
        if parser.parse_keywords(&[Keyword::ALTER, Keyword::MAINTENANCE, Keyword::POLICY]) {
            return Some(parse_alter_maintenance_policy(parser));
        }
        if parser.parse_keywords(&[Keyword::ALTER, Keyword::INGRESS, Keyword::POLICY]) {
            return Some((|| {
                let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                let name = parser.parse_object_name(false)?;
                let operation = if parser.parse_keyword(Keyword::UNSET) {
                    AlterIngressPolicyOperation::Unset(
                        parser.parse_comma_separated(Parser::parse_identifier)?,
                    )
                } else if parser.peek_keywords(&[Keyword::RENAME, Keyword::TO]) {
                    return parser.expected_ref("SET or UNSET", parser.peek_token_ref());
                } else {
                    let options = parser
                        .parse_keyword(Keyword::SET)
                        .then(|| parser.parse_key_value_options(false, &[Keyword::AS], false))
                        .transpose()?;
                    let definition = parser
                        .parse_keyword(Keyword::AS)
                        .then(|| parser.parse_literal_string())
                        .transpose()?;
                    if options.is_none() && definition.is_none() {
                        return parser.expected_ref("SET, UNSET, or AS", parser.peek_token_ref());
                    }
                    AlterIngressPolicyOperation::Set { options, definition }
                };
                Ok(Statement::AlterIngressPolicy {
                    if_exists,
                    name,
                    operation,
                })
            })());
        }
        if parser.parse_keywords(&[Keyword::ALTER, Keyword::PACKAGES, Keyword::POLICY]) {
            return Some((|| {
                let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                let name = parser.parse_object_name(false)?;
                let operation = parse_metadata_policy_operation(parser)?;
                Ok(Statement::AlterPackagesPolicy {
                    if_exists,
                    name,
                    operation,
                })
            })());
        }

        if parser.parse_keywords(&[
            Keyword::ALTER,
            Keyword::DATA,
            Keyword::MOVEMENT,
            Keyword::POLICY,
        ]) {
            return Some((|| {
                let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                let name = parser.parse_object_name(false)?;
                let operation = parse_alter_data_movement_policy_operation(parser)?;
                Ok(Statement::AlterDataMovementPolicy {
                    if_exists,
                    name,
                    operation,
                })
            })());
        }

        if parser.parse_keywords(&[
            Keyword::ALTER,
            Keyword::DATA,
            Keyword::MOVEMENT,
            Keyword::RULE,
        ]) {
            return Some((|| {
                use crate::ast::AlterDataMovementRuleOperation;
                let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                let name = parser.parse_object_name(false)?;
                let operation =
                    if parser.parse_keywords(&[Keyword::SET, Keyword::MAX_ROWS, Keyword::AS]) {
                        parser.expect_token(&Token::LParen)?;
                        parser.expect_token(&Token::RParen)?;
                        parser.expect_keyword(Keyword::RETURNS)?;
                        let return_type = parser.parse_data_type()?;
                        parser.expect_token(&Token::Arrow)?;
                        let start = parser.peek_token().span.start;
                        let body = parser.parse_expr()?;
                        let end = parser.token_at(parser.get_current_index()).span.end;
                        let body_span = crate::tokenizer::Span { start, end };
                        AlterDataMovementRuleOperation::SetMaxRows {
                            return_type,
                            body,
                            body_span,
                        }
                    } else {
                        AlterDataMovementRuleOperation::Metadata(parse_metadata_policy_operation(
                            parser,
                        )?)
                    };
                Ok(Statement::AlterDataMovementRule {
                    if_exists,
                    name,
                    operation,
                })
            })());
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::SEMANTIC, Keyword::VIEW]) {
            // ALTER SEMANTIC VIEW
            return Some(parse_alter_semantic_view(parser));
        }

        if let Ok(Some((if_exists, name, unset, archive_for_days_first))) = parser.maybe_parse(|parser| {
            parser.expect_keywords(&[Keyword::ALTER, Keyword::STORAGE, Keyword::LIFECYCLE, Keyword::POLICY])?;
            let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
            let name = parser.parse_object_name(false)?;
            let unset = parser.peek_token();
            parser.expect_keyword_is(Keyword::UNSET)?;
            let archive_for_days_first = if parser.parse_keyword(Keyword::ARCHIVE_FOR_DAYS) {
                true
            } else {
                parser.expect_keyword_is(Keyword::COMMENT)?;
                false
            };
            Ok((if_exists, name, unset, archive_for_days_first))
        }) {
            let second = if archive_for_days_first { Keyword::COMMENT } else { Keyword::ARCHIVE_FOR_DAYS };
            return Some(if parser.consume_token(&Token::Comma) && parser.parse_keyword(second) {
                Ok(Statement::AlterStorageLifecyclePolicyUnset { if_exists, name, archive_for_days_first })
            } else {
                parser.expected("a comma-separated storage lifecycle policy property pair", unset)
            });
        }

        if parser.parse_keywords(&[
            Keyword::ALTER,
            Keyword::STORAGE,
            Keyword::LIFECYCLE,
            Keyword::POLICY,
        ]) {
            return Some(parse_alter_storage_lifecycle_policy(parser));
        }

        // Must precede the bare `ALTER SESSION` arm below, which would otherwise
        // consume `ALTER SESSION` and mis-parse `POLICY` as a SET/UNSET target.
        if parser.parse_keywords(&[Keyword::ALTER, Keyword::SESSION, Keyword::POLICY]) {
            // ALTER SESSION POLICY
            return Some(parse_alter_session_policy(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::AUTHENTICATION, Keyword::POLICY]) {
            // ALTER AUTHENTICATION POLICY
            return Some(parse_alter_authentication_policy(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::BACKUP, Keyword::SET]) {
            // ALTER BACKUP SET
            return Some(parse_alter_backup_set(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::BACKUP, Keyword::POLICY]) {
            // ALTER BACKUP POLICY
            return Some(parse_alter_backup_policy(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::NETWORK, Keyword::RULE]) {
            // ALTER NETWORK RULE
            return Some(parse_alter_network_rule(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::SECRET]) {
            // ALTER SECRET
            return Some(parse_alter_secret(parser));
        }

        if parser.parse_keywords(&[Keyword::ALTER, Keyword::SESSION]) {
            // ALTER SESSION
            let set = match parser.parse_one_of_keywords(&[Keyword::SET, Keyword::UNSET]) {
                Some(Keyword::SET) => true,
                Some(Keyword::UNSET) => false,
                _ => return Some(parser.expected_ref("SET or UNSET", parser.peek_token_ref())),
            };
            return Some(parse_alter_session(parser, set));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::EXTERNAL, Keyword::VOLUME]) {
            // DROP EXTERNAL VOLUME
            return Some(parse_drop_external_volume(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::EXTERNAL, Keyword::TABLE]) {
            // DROP EXTERNAL TABLE
            return Some(parse_drop_external_table(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::CATALOG, Keyword::INTEGRATION]) {
            // DROP CATALOG INTEGRATION
            return Some(parse_drop_catalog_integration(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::STORAGE, Keyword::INTEGRATION]) {
            // DROP STORAGE INTEGRATION
            return Some(parse_drop_storage_integration(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::API, Keyword::INTEGRATION]) {
            // DROP API INTEGRATION
            return Some(parse_drop_api_integration(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::SECURITY, Keyword::INTEGRATION]) {
            // DROP SECURITY INTEGRATION
            return Some(parse_drop_security_integration(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::NOTIFICATION, Keyword::INTEGRATION]) {
            // DROP NOTIFICATION INTEGRATION
            return Some(parse_drop_notification_integration(parser));
        }

        if parser.parse_keywords(&[
            Keyword::DROP,
            Keyword::EXTERNAL,
            Keyword::ACCESS,
            Keyword::INTEGRATION,
        ]) {
            // DROP EXTERNAL ACCESS INTEGRATION
            return Some(parse_drop_external_access_integration(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::FILE, Keyword::FORMAT]) {
            // DROP FILE FORMAT
            return Some(parse_drop_file_format(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::TAG]) {
            // DROP TAG
            return Some(parse_drop_tag(parser));
        }

        if parser.parse_keywords(&[
            Keyword::DROP,
            Keyword::ROW,
            Keyword::ACCESS,
            Keyword::POLICY,
        ]) {
            // DROP ROW ACCESS POLICY
            return Some(parse_drop_row_access_policy(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::MASKING, Keyword::POLICY]) {
            // DROP MASKING POLICY
            return Some(parse_drop_masking_policy(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::PASSWORD, Keyword::POLICY]) {
            // DROP PASSWORD POLICY
            return Some(parse_drop_password_policy(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::SEMANTIC, Keyword::VIEW]) {
            // DROP SEMANTIC VIEW
            return Some(parse_drop_semantic_view(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::SESSION, Keyword::POLICY]) {
            // DROP SESSION POLICY
            return Some(parse_drop_session_policy(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::AUTHENTICATION, Keyword::POLICY]) {
            // DROP AUTHENTICATION POLICY
            return Some(parse_drop_authentication_policy(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::BACKUP, Keyword::SET]) {
            // DROP BACKUP SET
            return Some(parse_drop_backup_set(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::BACKUP, Keyword::POLICY]) {
            // DROP BACKUP POLICY
            return Some(parse_drop_backup_policy(parser));
        }

        if parser.parse_keywords(&[
            Keyword::DROP,
            Keyword::DATA,
            Keyword::MOVEMENT,
            Keyword::POLICY,
        ]) {
            return Some((|| {
                let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                let name = parser.parse_object_name(false)?;
                Ok(Statement::DropDataMovementPolicy { if_exists, name })
            })());
        }
        if parser.parse_keywords(&[
            Keyword::DROP,
            Keyword::DATA,
            Keyword::MOVEMENT,
            Keyword::RULE,
        ]) {
            return Some((|| {
                let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                let name = parser.parse_object_name(false)?;
                Ok(Statement::DropDataMovementRule { if_exists, name })
            })());
        }
        if parser.parse_keywords(&[Keyword::DROP, Keyword::PACKAGES, Keyword::POLICY]) {
            return Some((|| {
                let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                let name = parser.parse_object_name(false)?;
                Ok(Statement::DropPackagesPolicy { if_exists, name })
            })());
        }
        if parser.parse_keywords(&[Keyword::DROP, Keyword::FEATURE, Keyword::POLICY]) {
            return Some((|| {
                let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                let name = parser.parse_object_name(false)?;
                Ok(Statement::DropFeaturePolicy { if_exists, name })
            })());
        }
        if parser.parse_keywords(&[Keyword::DROP, Keyword::MAINTENANCE, Keyword::POLICY]) {
            return Some((|| {
                let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                let name = parser.parse_object_name(false)?;
                Ok(Statement::DropMaintenancePolicy { if_exists, name })
            })());
        }
        if parser.parse_keywords(&[Keyword::DROP, Keyword::INGRESS, Keyword::POLICY]) {
            return Some((|| {
                let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                let name = parser.parse_object_name(false)?;
                Ok(Statement::DropIngressPolicy { if_exists, name })
            })());
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::NETWORK, Keyword::RULE]) {
            // DROP NETWORK RULE
            return Some(parse_drop_network_rule(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::GIT, Keyword::REPOSITORY]) {
            return Some((|| {
                let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                let name = parser.parse_object_name(false)?;
                Ok(Statement::DropGitRepository { if_exists, name })
            })());
        }
        if parser.parse_keyword(Keyword::DROP) {
            if parse_tag_keyword(parser, "DATASET") {
                return Some((|| {
                    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
                    let name = parser.parse_object_name(false)?;
                    Ok(Statement::DropDataset { if_exists, name })
                })());
            }
            parser.prev_token();
        }
        if parser.parse_keywords(&[Keyword::DROP, Keyword::STREAMLIT]) {
            // DROP STREAMLIT
            return Some(parse_drop_streamlit(parser));
        }

        if parser.parse_keywords(&[Keyword::DROP, Keyword::SECRET]) {
            // DROP SECRET
            return Some(parse_drop_secret(parser));
        }

        if parser
            .parse_one_of_keywords(&[Keyword::DESC, Keyword::DESCRIBE])
            .is_some()
        {
            if parser.parse_keywords(&[Keyword::EXTERNAL, Keyword::VOLUME]) {
                // DESC[RIBE] EXTERNAL VOLUME
                return Some(parse_describe_external_volume(parser));
            }
            if parser.parse_keywords(&[Keyword::STORAGE, Keyword::INTEGRATION]) {
                // DESC[RIBE] STORAGE INTEGRATION
                return Some(parse_describe_storage_integration(parser));
            }
            if parser.parse_keywords(&[Keyword::API, Keyword::INTEGRATION]) {
                // DESC[RIBE] API INTEGRATION
                return Some(parse_describe_api_integration(parser));
            }
            if parser.parse_keywords(&[Keyword::SECURITY, Keyword::INTEGRATION]) {
                // DESC[RIBE] SECURITY INTEGRATION
                return Some(parse_describe_security_integration(parser));
            }
            if parser.parse_keywords(&[Keyword::NOTIFICATION, Keyword::INTEGRATION]) {
                // DESC[RIBE] NOTIFICATION INTEGRATION
                return Some(parse_describe_notification_integration(parser));
            }
            if parser.parse_keywords(&[Keyword::EXTERNAL, Keyword::ACCESS, Keyword::INTEGRATION]) {
                // DESC[RIBE] EXTERNAL ACCESS INTEGRATION
                return Some(parse_describe_external_access_integration(parser));
            }
            if parser.parse_keyword(Keyword::INTEGRATION) {
                // DESC[RIBE] INTEGRATION (family-agnostic)
                return Some(parse_describe_integration(parser));
            }
            if parser.parse_keywords(&[Keyword::FILE, Keyword::FORMAT]) {
                // DESC[RIBE] FILE FORMAT
                return Some(parse_describe_file_format(parser));
            }
            if parser.parse_keyword(Keyword::WAREHOUSE) {
                // DESC[RIBE] WAREHOUSE
                return Some(parse_describe_warehouse(parser));
            }
            if parser.parse_keywords(&[Keyword::ROW, Keyword::ACCESS, Keyword::POLICY]) {
                // DESC[RIBE] ROW ACCESS POLICY
                return Some(parse_describe_row_access_policy(parser));
            }
            if parser.parse_keywords(&[Keyword::MASKING, Keyword::POLICY]) {
                // DESC[RIBE] MASKING POLICY
                return Some(parse_describe_masking_policy(parser));
            }
            if parser.parse_keywords(&[Keyword::PASSWORD, Keyword::POLICY]) {
                // DESC[RIBE] PASSWORD POLICY
                return Some(parse_describe_password_policy(parser));
            }
            if parser.parse_keywords(&[Keyword::SEMANTIC, Keyword::VIEW]) {
                // DESC[RIBE] SEMANTIC VIEW
                return Some(parse_describe_semantic_view(parser));
            }
            if parser.parse_keywords(&[Keyword::SESSION, Keyword::POLICY]) {
                // DESC[RIBE] SESSION POLICY
                return Some(parse_describe_session_policy(parser));
            }
            if parser.parse_keywords(&[Keyword::AUTHENTICATION, Keyword::POLICY]) {
                // DESC[RIBE] AUTHENTICATION POLICY
                return Some(parse_describe_authentication_policy(parser));
            }
            if parser.parse_keywords(&[Keyword::BACKUP, Keyword::SET]) {
                // DESC[RIBE] BACKUP SET
                return Some(parse_describe_backup_set(parser, false));
            }
            if parser.parse_keywords(&[Keyword::SNAPSHOT, Keyword::SET]) {
                return Some(parse_describe_backup_set(parser, true));
            }
            if parser.parse_keywords(&[Keyword::BACKUP, Keyword::POLICY])
                || parser.parse_keywords(&[Keyword::SNAPSHOT, Keyword::POLICY])
            {
                // DESC[RIBE] BACKUP POLICY
                return Some(parse_describe_backup_policy(parser));
            }
            if parser.parse_keywords(&[Keyword::DATA, Keyword::MOVEMENT, Keyword::RULE]) {
                return Some(
                    parser
                        .parse_object_name(false)
                        .map(|name| Statement::DescribeDataMovementRule { name }),
                );
            }
            if parser.parse_keywords(&[Keyword::DATA, Keyword::MOVEMENT, Keyword::POLICY]) {
                return Some(
                    parser
                        .parse_object_name(false)
                        .map(|name| Statement::DescribeDataMovementPolicy { name }),
                );
            }
            if parser.parse_keywords(&[Keyword::PACKAGES, Keyword::POLICY]) {
                return Some(
                    parser
                        .parse_object_name(false)
                        .map(|name| Statement::DescribePackagesPolicy { name }),
                );
            }
            if parser.parse_keywords(&[Keyword::FEATURE, Keyword::POLICY]) {
                return Some(
                    parser
                        .parse_object_name(false)
                        .map(|name| Statement::DescribeFeaturePolicy { name }),
                );
            }
            if parser.parse_keywords(&[Keyword::MAINTENANCE, Keyword::POLICY]) {
                return Some(
                    parser
                        .parse_object_name(false)
                        .map(|name| Statement::DescribeMaintenancePolicy { name }),
                );
            }
            if parser.parse_keywords(&[Keyword::INGRESS, Keyword::POLICY]) {
                return Some(
                    parser
                        .parse_object_name(false)
                        .map(|name| Statement::DescribeIngressPolicy { name }),
                );
            }
            if parser.parse_keywords(&[Keyword::NETWORK, Keyword::RULE]) {
                // DESC[RIBE] NETWORK RULE
                return Some(parse_describe_network_rule(parser));
            }
            if parser.parse_keyword(Keyword::SECRET) {
                // DESC[RIBE] SECRET
                return Some(parse_describe_secret(parser));
            }
            if parser.parse_keywords(&[Keyword::GIT, Keyword::REPOSITORY]) {
                return Some(
                    parser
                        .parse_object_name(false)
                        .map(|name| Statement::DescribeGitRepository { name }),
                );
            }
            if parser.parse_keyword(Keyword::STREAMLIT) {
                // DESC[RIBE] STREAMLIT
                return Some(
                    parser
                        .parse_object_name(false)
                        .map(|name| Statement::DescribeStreamlit { name }),
                );
            }
            // not handled — put back DESC/DESCRIBE
            parser.prev_token();
        }

        if parser.peek_keyword(Keyword::CREATE) {
            let create_token = parser.next_token();
            // possibly CREATE STAGE
            //[ OR  REPLACE ] | [ OR ALTER ]
            let or_replace = parser.parse_keywords(&[Keyword::OR, Keyword::REPLACE]);
            if parser.peek_keywords(&[Keyword::INTERACTIVE, Keyword::MATERIALIZED, Keyword::VIEW])
                || parser.peek_keywords(&[
                    Keyword::SECURE,
                    Keyword::INTERACTIVE,
                    Keyword::MATERIALIZED,
                    Keyword::VIEW,
                ])
            {
                return Some(
                    parser
                        .parse_create_view(false, or_replace, false, None)
                        .map(Into::into),
                );
            }
            let or_alter = parser.parse_keywords(&[Keyword::OR, Keyword::ALTER]);

            // Only the complete graph form can take precedence over a classic
            // task whose name starts with GRAPH. Both `OR REPLACE` and
            // `OR ALTER` graph forms are tried here; a failed parse falls back
            // to the classic task grammar.
            match parser.maybe_parse(|parser| {
                if !parser.parse_keywords(&[Keyword::TASK, Keyword::GRAPH]) {
                    return parser.expected_ref("TASK GRAPH", parser.peek_token_ref());
                }
                // The `OR ALTER` variant has no `IF NOT EXISTS` or TAG/CONTACT
                // clauses. Leaving them unconsumed makes the parse fail and
                // fall back to the classic task grammar, which rejects them.
                let if_not_exists =
                    !or_alter && parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
                let name = parser.parse_object_name(false)?;
                let with_tags = if or_alter {
                    Vec::new()
                } else {
                    Self::parse_task_graph_tags(parser)?
                };
                    let mut roots = None;
                    let mut finalizer = None;
                    let mut finalizer_seen = false;
                    let mut overlap_policy = None;
                    let mut task_auto_retry_attempts = None;
                    let mut suspend_task_after_num_failures = None;
                    let mut comment = None;
                    let mut comment_seen = false;
                    let mut error_integration = None;
                    let mut error_integration_seen = false;
                    let mut success_integration = None;
                    let mut success_integration_seen = false;
                    let mut schedule = None;
                    let mut schedule_seen = false;
                    let mut config = None;
                    let mut config_seen = false;
                    let mut task_defaults = Vec::new();
                    let mut task_defaults_seen = false;
                    let mut when_condition = None;
                    // Clause keywords are recognized one at a time so ROOTS,
                    // COMMENT, SCHEDULE, CONFIG, WHEN and the staged policy
                    // clauses compose in one statement and later CREATE clauses
                    // slot in here instead of bypassing the AST. Each clause is
                    // accepted at most once: a duplicate is left unconsumed for
                    // the end-of-statement check instead of silently appending
                    // a second root or replacing a setting.
                    loop {
                        if parser.peek_keyword(Keyword::ROOTS) {
                            if roots.is_some() {
                                break;
                            }
                            parser.next_token();
                            parser.expect_token(&Token::Eq)?;
                            parser.expect_token(&Token::LParen)?;
                            roots = Some(parser.parse_comma_separated0(
                                |parser| parser.parse_object_name(false),
                                Token::RParen,
                            )?);
                            parser.expect_token(&Token::RParen)?;
                        } else if parser.peek_keyword(Keyword::FINALIZER) {
                            if finalizer_seen {
                                break;
                            }
                            finalizer_seen = true;
                            parser.next_token();
                            parser.expect_token(&Token::Eq)?;
                            // `FINALIZER = NULL` is the documented spelling of
                            // an omitted finalizer, like `ROOTS = ()`.
                            if !parser.parse_keyword(Keyword::NULL) {
                                finalizer = Some(parser.parse_object_name(false)?);
                            }
                        } else if parser.peek_keyword(Keyword::OVERLAP_POLICY) {
                            if overlap_policy.is_some() {
                                break;
                            }
                            parser.next_token();
                            parser.expect_token(&Token::Eq)?;
                            overlap_policy = Some(parse_task_graph_property_value(parser)?);
                        } else if parser.peek_keyword(Keyword::TASK_AUTO_RETRY_ATTEMPTS) {
                            if task_auto_retry_attempts.is_some() {
                                break;
                            }
                            parser.next_token();
                            parser.expect_token(&Token::Eq)?;
                            task_auto_retry_attempts =
                                Some(parse_task_graph_property_value(parser)?);
                        } else if parser
                            .peek_keyword(Keyword::SUSPEND_TASK_AFTER_NUM_FAILURES)
                        {
                            if suspend_task_after_num_failures.is_some() {
                                break;
                            }
                            parser.next_token();
                            parser.expect_token(&Token::Eq)?;
                            suspend_task_after_num_failures =
                                Some(parse_task_graph_property_value(parser)?);
                        } else if parser.peek_keyword(Keyword::COMMENT) {
                            if comment_seen {
                                break;
                            }
                            parser.next_token();
                            comment_seen = true;
                            parser.expect_token(&Token::Eq)?;
                            comment = parse_task_graph_comment(parser)?;
                        } else if parser.peek_keyword(Keyword::ERROR_INTEGRATION) {
                            if error_integration_seen {
                                break;
                            }
                            parser.next_token();
                            error_integration_seen = true;
                            parser.expect_token(&Token::Eq)?;
                            error_integration = parse_task_graph_integration(parser)?;
                        } else if parser.peek_keyword(Keyword::SUCCESS_INTEGRATION) {
                            if success_integration_seen {
                                break;
                            }
                            parser.next_token();
                            success_integration_seen = true;
                            parser.expect_token(&Token::Eq)?;
                            success_integration = parse_task_graph_integration(parser)?;
                        } else if parser.peek_keyword(Keyword::SCHEDULE) {
                            if schedule_seen {
                                break;
                            }
                            parser.next_token();
                            schedule_seen = true;
                            parser.expect_token(&Token::Eq)?;
                            schedule = parse_task_graph_schedule(parser)?;
                        } else if parser.peek_keyword(Keyword::CONFIG) {
                            if config_seen {
                                break;
                            }
                            parser.next_token();
                            config_seen = true;
                            parser.expect_token(&Token::Eq)?;
                            config = parse_task_graph_config(parser)?;
                        } else if parser.peek_keyword(Keyword::TASK_DEFAULTS) {
                            if task_defaults_seen {
                                break;
                            }
                            task_defaults_seen = true;
                            parser.next_token();
                            task_defaults = parse_task_graph_defaults(parser)?;
                            // `TASK_DEFAULTS` is the last clause before `WHEN`:
                            // a later clause is left for the end-of-statement
                            // check to reject.
                            if !parser.peek_keyword(Keyword::WHEN)
                                && !matches!(
                                    parser.peek_token_ref().token,
                                    Token::EOF | Token::SemiColon
                                )
                            {
                                break;
                            }
                        } else if parser.peek_keyword(Keyword::WHEN) {
                            // `WHEN` is the final clause; its expression runs to
                            // the end of the statement.
                            parser.next_token();
                            when_condition = Some(parser.parse_expr()?);
                            break;
                        } else {
                            break;
                        }
                    }
                    if !matches!(parser.peek_token_ref().token, Token::EOF | Token::SemiColon) {
                        return parser.expected_ref("end of statement", parser.peek_token_ref());
                    }
                    Ok(Statement::CreateTaskGraph {
                        or_replace,
                        or_alter,
                        if_not_exists,
                        name,
                        with_tags,
                        roots: roots.unwrap_or_default(),
                        finalizer,
                        overlap_policy,
                        task_auto_retry_attempts,
                        suspend_task_after_num_failures,
                        comment,
                        error_integration,
                        success_integration,
                        schedule,
                        config,
                        task_defaults,
                        when_condition,
                    })
                }) {
                    Ok(Some(statement)) => return Some(Ok(statement)),
                    Ok(None) => (),
                    Err(error) => return Some(Err(error)),
                }

            // CREATE [OR REPLACE] [SECURE] EXTERNAL FUNCTION
            if parser.parse_keywords(&[Keyword::SECURE, Keyword::EXTERNAL, Keyword::FUNCTION]) {
                return Some(parse_create_external_function(
                    or_replace, or_alter, true, parser,
                ));
            }
            if parser.parse_keywords(&[Keyword::EXTERNAL, Keyword::FUNCTION]) {
                return Some(parse_create_external_function(
                    or_replace, or_alter, false, parser,
                ));
            }

            // CREATE [OR REPLACE] EXTERNAL VOLUME
            if parser.parse_keywords(&[Keyword::EXTERNAL, Keyword::VOLUME]) {
                return Some(parse_create_external_volume(or_replace, parser));
            }

            // CREATE [OR REPLACE] EXTERNAL TABLE
            if parser.parse_keywords(&[Keyword::EXTERNAL, Keyword::TABLE]) {
                return Some(parse_create_external_table(or_replace, parser));
            }

            // CREATE [OR REPLACE] CATALOG INTEGRATION
            if parser.parse_keywords(&[Keyword::CATALOG, Keyword::INTEGRATION]) {
                return Some(parse_create_catalog_integration(or_replace, parser));
            }

            // CREATE [OR REPLACE] STORAGE INTEGRATION
            if parser.parse_keywords(&[Keyword::STORAGE, Keyword::INTEGRATION]) {
                return Some(parse_create_storage_integration(or_replace, parser));
            }

            // CREATE [OR REPLACE] API INTEGRATION
            if parser.parse_keywords(&[Keyword::API, Keyword::INTEGRATION]) {
                return Some(parse_create_api_integration(or_replace, parser));
            }

            // CREATE [OR REPLACE] SECURITY INTEGRATION
            if parser.parse_keywords(&[Keyword::SECURITY, Keyword::INTEGRATION]) {
                return Some(parse_create_security_integration(or_replace, parser));
            }

            // CREATE [OR REPLACE] NOTIFICATION INTEGRATION
            if parser.parse_keywords(&[Keyword::NOTIFICATION, Keyword::INTEGRATION]) {
                return Some(parse_create_notification_integration(or_replace, parser));
            }

            // CREATE [OR REPLACE] EXTERNAL ACCESS INTEGRATION
            if parser.parse_keywords(&[Keyword::EXTERNAL, Keyword::ACCESS, Keyword::INTEGRATION]) {
                return Some(parse_create_external_access_integration(or_replace, parser));
            }

            // CREATE [OR REPLACE] ROW ACCESS POLICY
            if parser.parse_keywords(&[Keyword::ROW, Keyword::ACCESS, Keyword::POLICY]) {
                return Some(parse_create_row_access_policy(or_replace, or_alter, parser));
            }

            // CREATE [OR REPLACE] MASKING POLICY
            if parser.parse_keywords(&[Keyword::MASKING, Keyword::POLICY]) {
                return Some(parse_create_masking_policy(or_replace, parser));
            }

            // CREATE [OR REPLACE] PASSWORD POLICY
            if parser.parse_keywords(&[Keyword::PASSWORD, Keyword::POLICY]) {
                return Some(parse_create_password_policy(or_replace, parser));
            }

            // CREATE [OR REPLACE | OR ALTER] SEMANTIC VIEW
            if parser.parse_keywords(&[Keyword::SEMANTIC, Keyword::VIEW]) {
                return Some(parse_create_semantic_view(or_replace, or_alter, parser));
            }

            // CREATE [OR REPLACE] SESSION POLICY
            if parser.parse_keywords(&[Keyword::SESSION, Keyword::POLICY]) {
                return Some(parse_create_session_policy(or_replace, parser));
            }

            // CREATE [OR REPLACE] AUTHENTICATION POLICY
            if parser.parse_keywords(&[Keyword::AUTHENTICATION, Keyword::POLICY]) {
                return Some(parse_create_authentication_policy(
                    or_replace, or_alter, parser,
                ));
            }

            // CREATE [OR REPLACE | OR ALTER] BACKUP SET
            if parser.parse_keywords(&[Keyword::BACKUP, Keyword::SET]) {
                return Some(parse_create_backup_set(or_replace, or_alter, parser));
            }

            // CREATE [OR REPLACE | OR ALTER] BACKUP POLICY
            if parser.parse_keywords(&[Keyword::BACKUP, Keyword::POLICY]) {
                return Some(parse_create_backup_policy(or_replace, or_alter, parser));
            }
            if !or_alter && parser.parse_keywords(&[Keyword::INGRESS, Keyword::POLICY]) {
                return Some((|| {
                    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
                    let name = parser.parse_object_name(false)?;
                    let mut comment = if parser.parse_keyword(Keyword::COMMENT) {
                        parser.expect_token(&Token::Eq)?;
                        Some(parser.parse_literal_string()?)
                    } else {
                        None
                    };
                    let definition = if parser.parse_keyword(Keyword::AS) {
                        Some(parser.parse_literal_string()?)
                    } else {
                        None
                    };
                    if comment.is_none() && definition.is_some() && parser.parse_keyword(Keyword::COMMENT) {
                        parser.expect_token(&Token::Eq)?;
                        comment = Some(parser.parse_literal_string()?);
                    }
                    Ok(Statement::CreateIngressPolicy { or_replace, if_not_exists, name, comment, definition })
                })());
            }
            if parser.parse_keywords(&[Keyword::FEATURE, Keyword::POLICY]) {
                return Some((|| {
                    let if_not_exists =
                        parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
                    let name = parser.parse_object_name(false)?;
                    let options = parse_feature_policy_options(parser)?;
                    Ok(Statement::CreateFeaturePolicy {
                        or_replace,
                        if_not_exists,
                        name,
                        options,
                    })
                })());
            }
            if parser.parse_keywords(&[Keyword::MAINTENANCE, Keyword::POLICY]) {
                return Some((|| {
                    let if_not_exists =
                        parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
                    let name = parser.parse_object_name(false)?;
                    let options = parser.parse_key_value_options(false, &[], false)?;
                    Ok(Statement::CreateMaintenancePolicy {
                        or_replace,
                        if_not_exists,
                        name,
                        options,
                    })
                })());
            }

            if parser.parse_keywords(&[Keyword::DATA, Keyword::MOVEMENT, Keyword::POLICY]) {
                return Some((|| {
                    let if_not_exists =
                        parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
                    let name = parser.parse_object_name(false)?;
                    let mut lists = [None, None];
                    for _ in 0..2 {
                        let next = parser.peek_token().token.to_string();
                        let Some(index) = ["ENFORCE_RULES", "ALERT_RULES"]
                            .iter()
                            .position(|label| next.eq_ignore_ascii_case(label))
                        else {
                            break;
                        };
                        if lists[index].is_none() {
                            parser.next_token();
                            parser.expect_token(&Token::Eq)?;
                            parser.expect_token(&Token::LParen)?;
                            lists[index] = Some(if parser.consume_token(&Token::RParen) {
                                Vec::new()
                            } else {
                                let rules = parser.parse_comma_separated(|parser| {
                                    parser.parse_object_name(false)
                                })?;
                                parser.expect_token(&Token::RParen)?;
                                rules
                            });
                        }
                    }
                    let [enforce_rules, alert_rules] = lists;
                    let comment = if parser.parse_keyword(Keyword::COMMENT) {
                        parser.expect_token(&Token::Eq)?;
                        Some(parser.parse_literal_string()?)
                    } else {
                        None
                    };
                    Ok(Statement::CreateDataMovementPolicy {
                        or_replace,
                        if_not_exists,
                        name,
                        enforce_rules,
                        alert_rules,
                        comment,
                    })
                })());
            }
            if parser.parse_keywords(&[Keyword::DATA, Keyword::MOVEMENT, Keyword::RULE]) {
                return Some((|| {
                    let if_not_exists =
                        parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
                    let name = parser.parse_object_name(false)?;
                    parser.expect_keyword(Keyword::TYPE)?;
                    parser.expect_token(&Token::Eq)?;
                    let movement_type = parser.parse_literal_string()?;
                    parser.expect_keywords(&[Keyword::MAX_ROWS, Keyword::AS])?;
                    parser.expect_token(&Token::LParen)?;
                    parser.expect_token(&Token::RParen)?;
                    parser.expect_keyword(Keyword::RETURNS)?;
                    let return_type = parser.parse_data_type()?;
                    parser.expect_token(&Token::Arrow)?;
                    let start = parser.peek_token().span.start;
                    let body = parser.parse_expr()?;
                    let end = parser.token_at(parser.get_current_index()).span.end;
                    let body_span = crate::tokenizer::Span { start, end };
                    let comment = if parser.parse_keyword(Keyword::COMMENT) {
                        parser.expect_token(&Token::Eq)?;
                        Some(parser.parse_literal_string()?)
                    } else {
                        None
                    };
                    Ok(Statement::CreateDataMovementRule {
                        or_replace,
                        if_not_exists,
                        name,
                        movement_type,
                        return_type,
                        body,
                        body_span,
                        comment,
                    })
                })());
            }
            if parser.parse_keywords(&[Keyword::PACKAGES, Keyword::POLICY]) {
                return Some((|| {
                    let if_not_exists =
                        parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
                    let name = parser.parse_object_name(false)?;
                    parser.expect_keyword(Keyword::LANGUAGE)?;
                    let language = parser.parse_identifier()?;
                    let options = parser.parse_key_value_options(false, &[], false)?;
                    Ok(Statement::CreatePackagesPolicy {
                        or_replace,
                        if_not_exists,
                        name,
                        language,
                        options,
                    })
                })());
            }
            // CREATE [OR REPLACE] NETWORK RULE
            if parser.parse_keywords(&[Keyword::NETWORK, Keyword::RULE]) {
                return Some(parse_create_network_rule(or_replace, or_alter, parser));
            }

            // CREATE [OR REPLACE] SECRET
            if parser.parse_keyword(Keyword::SECRET) {
                return Some(parse_create_secret(or_replace, or_alter, parser));
            }

            if parser.parse_keywords(&[Keyword::GIT, Keyword::REPOSITORY]) {
                return Some((|| {
                    let if_not_exists =
                        parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
                    let name = parser.parse_object_name(false)?;
                    let mut options = Vec::new();
                    let mut tags = Vec::new();
                    while matches!(parser.peek_token_ref().token, Token::Word(_)) {
                        if parser.parse_keywords(&[Keyword::WITH, Keyword::TAG])
                            || parser.parse_keyword(Keyword::TAG)
                        {
                            parser.expect_token(&Token::LParen)?;
                            tags = parser.parse_comma_separated(Parser::parse_tag)?;
                            parser.expect_token(&Token::RParen)?;
                            break;
                        }
                        let key = parser.parse_identifier()?;
                        parser.expect_token(&Token::Eq)?;
                        let value = parser.parse_expr()?;
                        options.push(SqlOption::KeyValue {
                            key: key.into(),
                            value,
                        });
                    }
                    Ok(Statement::CreateGitRepository {
                        or_replace,
                        if_not_exists,
                        name,
                        options,
                        tags,
                    })
                })());
            }
            // CREATE [OR REPLACE] STREAMLIT
            if parse_tag_keyword(parser, "DATASET") {
                return Some((|| {
                    let if_not_exists =
                        parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
                    let name = parser.parse_object_name(false)?;
                    Ok(Statement::CreateDataset {
                        or_replace,
                        if_not_exists,
                        name,
                    })
                })());
            }
            if parser.parse_keyword(Keyword::STREAMLIT) {
                return Some(parse_create_streamlit(or_replace, parser));
            }

            // CREATE OR REPLACE INDEX (secondary index on a hybrid table).
            // Only the `OR REPLACE` form is intercepted here: the generic
            // `parse_create` rejects `OR REPLACE` before its INDEX branch, and no
            // other dialect accepts `OR REPLACE INDEX`, so a narrow Snowflake node
            // is safe. Plain `CREATE INDEX` falls through to the generic
            // `CreateIndex` node, preserving cross-dialect parse parity.
            if or_replace && parser.parse_keyword(Keyword::INDEX) {
                return Some(parse_create_snowflake_index(or_replace, parser));
            }

            // LOCAL | GLOBAL
            let global = match parser.parse_one_of_keywords(&[Keyword::LOCAL, Keyword::GLOBAL]) {
                Some(Keyword::LOCAL) => Some(false),
                Some(Keyword::GLOBAL) => Some(true),
                _ => None,
            };

            let mut temporary = false;
            let mut volatile = false;
            let mut transient = false;
            let mut iceberg = false;

            // Snowflake allows a leading `TRANSIENT` before `DYNAMIC`
            // (`CREATE [OR REPLACE] [TRANSIENT] DYNAMIC [ICEBERG] TABLE`); the
            // standalone `TRANSIENT` modifier for plain tables is still handled
            // by the modifier group below.
            let dynamic = if parser.parse_keyword(Keyword::DYNAMIC) {
                true
            } else if parser.parse_keywords(&[Keyword::TRANSIENT, Keyword::DYNAMIC]) {
                transient = true;
                true
            } else {
                false
            };

            let procedure_scope_keyword =
                (parser.peek_keywords(&[Keyword::PROCEDURE, Keyword::SCOPED, Keyword::TEMP])
                    || parser.peek_keywords(&[
                        Keyword::PROCEDURE,
                        Keyword::SCOPED,
                        Keyword::TEMPORARY,
                    ]))
                    && parser.parse_keyword(Keyword::PROCEDURE);
            let scoped = parser.parse_keyword(Keyword::SCOPED);

            match parser.parse_one_of_keywords(&[
                Keyword::TEMP,
                Keyword::TEMPORARY,
                Keyword::VOLATILE,
                Keyword::TRANSIENT,
                Keyword::ICEBERG,
            ]) {
                Some(Keyword::TEMP | Keyword::TEMPORARY) => temporary = true,
                Some(Keyword::VOLATILE) => volatile = true,
                Some(Keyword::TRANSIENT) => transient = true,
                Some(Keyword::ICEBERG) => iceberg = true,
                _ => {}
            }

            // `CREATE [OR REPLACE] TRANSIENT ICEBERG TABLE` — the TRANSIENT
            // modifier may precede ICEBERG (mirrors TRANSIENT DYNAMIC above);
            // the modifier group only matches one keyword, so pick up ICEBERG
            // here after a leading TRANSIENT.
            if transient && !iceberg && parser.parse_keyword(Keyword::ICEBERG) {
                iceberg = true;
            }

            if scoped && !temporary {
                return Some(parser.expected("TEMPORARY after SCOPED", parser.peek_token()));
            }

            // CREATE [OR REPLACE] HYBRID TABLE — carried into the CreateTable
            // AST so the create path can persist hybrid-ness; it has no effect
            // on the emitted DDL.
            let hybrid = parser.parse_keyword(Keyword::HYBRID);
            let interactive = parser.parse_keyword(Keyword::INTERACTIVE);

            // CREATE [OR REPLACE] TAG
            if parser.parse_keyword(Keyword::TAG) {
                return Some(parse_create_tag(or_replace, or_alter, parser));
            }

            let plain_create = !(or_replace
                || or_alter
                || global.is_some()
                || temporary
                || volatile
                || transient
                || iceberg
                || dynamic
                || hybrid
                || interactive);
            if plain_create && parser.parse_keyword(Keyword::SCHEMA) {
                if let Some(restore) =
                    parse_create_from_backup_set(BackupSetTargetKind::Schema, false, parser)
                {
                    return Some(restore);
                }
                parser.prev_token();
            }

            let read_only = parser.peek_keywords(&[Keyword::READ, Keyword::ONLY, Keyword::TABLE]);
            if parser.parse_keyword(Keyword::STAGE) {
                // OK - this is CREATE STAGE statement
                return Some(parse_create_stage(or_replace, or_alter, temporary, parser));
            } else if parser.peek_keyword(Keyword::VIEW)
                || (parser.peek_keyword(Keyword::SECURE)
                    && matches!(parser.peek_nth_token(1).token, Token::Word(ref word) if word.keyword == Keyword::VIEW))
            {
                // Snowflake accepts LOCAL/GLOBAL TEMP and VOLATILE as temporary
                // VIEW spellings. The generic CREATE parser only recognises
                // TEMP/TEMPORARY, so dispatch here after collapsing the aliases.
                // LOCAL/GLOBAL without a temporary modifier is not a valid view
                // form and must continue to the generic error path.
                if global.is_some() && !temporary {
                    return Some(parser.expected("TEMP or TEMPORARY", parser.peek_token()));
                }
                return Some(
                    parser
                        .parse_create_view(or_alter, or_replace, temporary || volatile, None)
                        .map(Into::into),
                );
            } else if parser.parse_keyword(Keyword::TABLE)
                || parser.parse_keywords(&[Keyword::READ, Keyword::ONLY, Keyword::TABLE])
            {
                if !(read_only
                    || or_alter
                    || global.is_some()
                    || temporary
                    || volatile
                    || transient
                    || (iceberg && !dynamic)
                    || (dynamic && or_replace)
                    || hybrid
                    || interactive)
                {
                    let kind = if iceberg { BackupSetTargetKind::DynamicIcebergTable } else if dynamic { BackupSetTargetKind::DynamicTable } else { BackupSetTargetKind::Table };
                    if let Some(restore) = parse_create_from_backup_set(kind, or_replace, parser) {
                        return Some(restore);
                    }
                }
                return Some(
                    parse_create_table(
                        or_replace,
                        or_alter,
                        global,
                        temporary,
                        scoped,
                        procedure_scope_keyword,
                        volatile,
                        transient,
                        iceberg,
                        dynamic,
                        hybrid,
                        interactive,
                        read_only,
                        parser,
                    )
                    .map(Into::into),
                );
            } else if parser.parse_keyword(Keyword::DATABASE) {
                if parser.parse_keyword(Keyword::ROLE) {
                    return Some(parser.parse_create_database_role(
                        or_replace,
                        or_alter,
                        create_token,
                    ));
                }
                if plain_create {
                    if let Some(restore) =
                        parse_create_from_backup_set(BackupSetTargetKind::Database, false, parser)
                    {
                        return Some(restore);
                    }
                }
                return Some(parse_create_database(or_replace, transient, parser));
            } else if parser.parse_keywords(&[Keyword::FILE, Keyword::FORMAT]) {
                return Some(parse_create_file_format(
                    or_replace, or_alter, temporary, volatile, parser,
                ));
            } else if parser.parse_keywords(&[Keyword::APPLICATION, Keyword::ROLE]) {
                return Some(parser.parse_create_application_role(or_replace, or_alter));
            } else {
                // Not a Snowflake-specific CREATE form — rewind the consumed
                // tokens so the generic `parse_create` re-parses from `CREATE`.
                // The TEMP/VOLATILE/TRANSIENT/ICEBERG group is one token and
                // must be rewound too, else generic forms that follow it strand
                // the modifier (e.g. `CREATE TRANSIENT SCHEMA`). `LOCAL`/`GLOBAL`
                // are deliberately left stranded so invalid combinations such as
                // `CREATE LOCAL GLOBAL TABLE` still surface as errors.
                let application_package = parser.peek_keyword(Keyword::APPLICATION)
                    && matches!(&parser.peek_nth_token_ref(1).token,
                        Token::Word(word) if word.keyword == Keyword::PACKAGE && word.quote_style.is_none());
                let mut back = 1;
                if global.is_some() && application_package {
                    back += 1;
                }
                if or_replace {
                    back += 2
                }
                if or_alter {
                    back += 2
                }
                if temporary || volatile || transient || iceberg {
                    back += 1
                }
                if scoped {
                    back += 1
                }
                if hybrid {
                    back += 1
                }
                if interactive {
                    back += 1
                }
                for _i in 0..back {
                    parser.prev_token();
                }
            }
        }
        if parser.parse_keywords(&[Keyword::COPY, Keyword::FILES, Keyword::INTO]) {
            // COPY FILES INTO @dst FROM @src — stage-to-stage file copy.
            return Some(parse_copy_files_into(parser));
        }
        if parser.parse_keywords(&[Keyword::COPY, Keyword::INTO]) {
            // COPY INTO
            return Some(parse_copy_into(parser));
        }

        if let Some(kw) = parser.parse_one_of_keywords(&[
            Keyword::LIST,
            Keyword::LS,
            Keyword::REMOVE,
            Keyword::RM,
        ]) {
            return Some(parse_file_staging_command(kw, parser));
        }

        if parser.parse_keyword(Keyword::PUT) {
            return Some(parse_put(parser));
        }

        if parser.parse_keyword(Keyword::SHOW) {
            if parser.parse_keywords(&[Keyword::EXTERNAL, Keyword::VOLUMES]) {
                return Some(parse_show_external_volumes(parser));
            }
            if parser.parse_keywords(&[Keyword::CATALOG, Keyword::INTEGRATIONS]) {
                return Some(parse_show_catalog_integrations(parser));
            }
            if parser.parse_keywords(&[Keyword::STORAGE, Keyword::INTEGRATIONS]) {
                return Some(parse_show_storage_integrations(parser));
            }
            if parser.parse_keywords(&[Keyword::API, Keyword::INTEGRATIONS]) {
                return Some(parse_show_api_integrations(parser));
            }
            if parser.parse_keywords(&[Keyword::SECURITY, Keyword::INTEGRATIONS]) {
                return Some(parse_show_security_integrations(parser));
            }
            if parser.parse_keywords(&[Keyword::NOTIFICATION, Keyword::INTEGRATIONS]) {
                return Some(parse_show_notification_integrations(parser));
            }
            if parser.parse_keywords(&[Keyword::EXTERNAL, Keyword::ACCESS, Keyword::INTEGRATIONS]) {
                return Some(parse_show_external_access_integrations(parser));
            }
            if peek_unquoted_words(parser, &["OPENFLOW", "DATA", "PLANE", "INTEGRATIONS"]) {
                return Some(parse_show_openflow_data_plane_integrations(parser));
            }
            if peek_unquoted_words(parser, &["OPENFLOW", "RUNTIME", "INTEGRATIONS"]) {
                return Some(parse_show_openflow_runtime_integrations(parser));
            }
            if peek_unquoted_words(parser, &["OPENFLOW", "CONNECTOR", "DEFINITIONS"]) {
                return Some(parse_show_openflow_connector_definitions(parser));
            }
            if peek_unquoted_words(parser, &["CORTEX", "BASE", "MODELS"]) {
                return Some(parse_show_cortex_base_models(parser));
            }
            if parser.parse_keyword(Keyword::INTEGRATIONS) {
                // SHOW INTEGRATIONS (family-agnostic)
                return Some(parse_show_integrations(parser));
            }
            if parser.parse_keyword(Keyword::WAREHOUSES) {
                return Some(parse_show_warehouses(parser));
            }
            if parser.parse_keyword(Keyword::ACCOUNTS) {
                return Some(parse_show_accounts(parser));
            }
            if parser.parse_keywords(&[Keyword::VERSIONS, Keyword::IN, Keyword::STREAMLIT]) {
                return Some(parse_show_streamlit_versions(parser));
            }
            let terse = parser.parse_keyword(Keyword::TERSE);
            if parser.parse_keywords(&[Keyword::DYNAMIC, Keyword::TABLES]) {
                return Some(parse_show_objects(terse, true, false, parser));
            }
            if parser.parse_keywords(&[Keyword::HYBRID, Keyword::TABLES]) {
                return Some(parse_show_objects(terse, false, true, parser));
            }
            if parser.parse_keyword(Keyword::OBJECTS) {
                return Some(parse_show_objects(terse, false, false, parser));
            }
            if parser.parse_keywords(&[Keyword::FILE, Keyword::FORMATS]) {
                return Some(parse_show_file_formats(terse, parser));
            }
            if parser.parse_keyword(Keyword::STAGES) {
                return Some(parse_show_stages(terse, parser));
            }
            if parser.parse_keywords(&[Keyword::GIT, Keyword::REPOSITORIES]) {
                return Some(
                    parser
                        .parse_show_stmt_options()
                        .map(|show_options| Statement::ShowGitRepositories { show_options }),
                );
            }
            if parser.parse_keyword(Keyword::STREAMLITS) {
                return Some(parser.parse_show_stmt_options().map(|show_options| {
                    Statement::ShowStreamlits {
                        terse,
                        show_options,
                    }
                }));
            }
            if parser.parse_keyword(Keyword::TAGS) {
                return Some(parse_show_tags(terse, parser));
            }
            if parser.parse_keyword(Keyword::CONTACTS) {
                return Some(
                    parser
                        .parse_show_stmt_options()
                        .map(|show_options| Statement::ShowContacts { show_options }),
                );
            }
            if parser.parse_keyword(Keyword::SEQUENCES) {
                return Some(parse_show_sequences(terse, parser));
            }
            if parser.parse_keyword(Keyword::INDEXES) {
                return Some(parse_show_indexes(terse, parser));
            }
            if parser.parse_keyword(Keyword::PRIMARY) {
                return Some(parse_show_keys(ShowKeysKind::Primary, terse, parser));
            }
            if parser.parse_keyword(Keyword::IMPORTED) {
                return Some(parse_show_keys(ShowKeysKind::Imported, terse, parser));
            }
            if parser.parse_keyword(Keyword::EXPORTED) {
                return Some(parse_show_keys(ShowKeysKind::Exported, terse, parser));
            }
            if parser.parse_keyword(Keyword::UNIQUE) {
                return Some(parse_show_keys(ShowKeysKind::Unique, terse, parser));
            }
            if parser.parse_keywords(&[Keyword::ROW, Keyword::ACCESS, Keyword::POLICIES]) {
                return Some(parse_show_row_access_policies(parser));
            }
            if parser.parse_keywords(&[Keyword::MASKING, Keyword::POLICIES]) {
                return Some(parse_show_masking_policies(parser));
            }
            if parser.parse_keywords(&[Keyword::PASSWORD, Keyword::POLICIES]) {
                return Some(parse_show_password_policies(parser));
            }
            if !terse && consume_semantic_word(parser, "MATERIALIZATIONS") {
                return Some(parse_show_semantic_view_materializations(parser));
            }
            if parser.parse_keyword(Keyword::SEMANTIC) {
                if parser.parse_keyword(Keyword::VIEWS) {
                    return Some(parse_show_semantic_views(terse, parser));
                }
                if let Some(kw) = parser.parse_one_of_keywords(&[
                    Keyword::DIMENSIONS,
                    Keyword::FACTS,
                    Keyword::METRICS,
                ]) {
                    let kind = match kw {
                        Keyword::DIMENSIONS => ShowSemanticElementKind::Dimensions,
                        Keyword::FACTS => ShowSemanticElementKind::Facts,
                        _ => ShowSemanticElementKind::Metrics,
                    };
                    return Some(parse_show_semantic_elements(kind, parser));
                }
                // Not a semantic SHOW form we recognise; give back SEMANTIC.
                parser.prev_token();
            }
            if parser.parse_keywords(&[Keyword::SESSION, Keyword::POLICIES]) {
                return Some(parse_show_session_policies(parser));
            }
            if parser.parse_keywords(&[
                Keyword::MULTI,
                Keyword::PARTY,
                Keyword::APPROVAL,
                Keyword::POLICIES,
            ]) {
                return Some(parser.parse_show_stmt_options().map(|show_options| {
                    let on_account = parser.parse_keywords(&[Keyword::ON, Keyword::ACCOUNT]);
                    Statement::ShowMultiPartyApprovalPolicies {
                        show_options,
                        on_account,
                    }
                }));
            }
            if parser.parse_keywords(&[Keyword::AUTHENTICATION, Keyword::POLICIES]) {
                return Some(parse_show_authentication_policies(parser));
            }
            if parse_bare_word(parser, "BACKUPS") {
                return Some(parse_show_backups(parser));
            }
            if parser.parse_keywords(&[Keyword::BACKUP, Keyword::SETS]) {
                let show_options = parser.parse_show_stmt_options();
                return Some(
                    show_options.map(|show_options| Statement::ShowBackupSets { show_options }),
                );
            }
            if parser.parse_keywords(&[Keyword::BACKUP, Keyword::POLICIES]) {
                return Some(parse_show_backup_policies(parser));
            }
            if parser.parse_keywords(&[Keyword::PACKAGES, Keyword::POLICIES]) {
                return Some(
                    parser
                        .parse_show_stmt_options()
                        .map(|show_options| Statement::ShowPackagesPolicies { show_options }),
                );
            }
            if parser.parse_keywords(&[Keyword::FEATURE, Keyword::POLICIES]) {
                return Some((|| {
                    let show_options = parser.parse_show_stmt_options()?;
                    let on_entity = if parser.parse_keyword(Keyword::ON) {
                        Some(if parser.parse_keyword(Keyword::ACCOUNT) {
                            crate::ast::ShowFeaturePolicyEntity::Account
                        } else if parser.parse_keyword(Keyword::DATABASE) {
                            crate::ast::ShowFeaturePolicyEntity::Database(
                                parser.parse_object_name(false)?,
                            )
                        } else {
                            parser.expect_keyword(Keyword::APPLICATION)?;
                            crate::ast::ShowFeaturePolicyEntity::Application(
                                parser.parse_object_name(false)?,
                            )
                        })
                    } else {
                        None
                    };
                    Ok(Statement::ShowFeaturePolicies {
                        show_options,
                        on_entity,
                    })
                })());
            }
            if parser.parse_keywords(&[Keyword::MAINTENANCE, Keyword::POLICIES]) {
                return Some(
                    parser
                        .parse_show_stmt_options()
                        .map(|show_options| Statement::ShowMaintenancePolicies { show_options }),
                );
            }
            if parser.parse_keywords(&[Keyword::INGRESS, Keyword::POLICIES]) {
                return Some(Ok(Statement::ShowIngressPolicies {
                    show_options: ShowStatementOptions {
                        filter_position: None,
                        show_in: None,
                        starts_with: None,
                        limit: None,
                        limit_from: None,
                    },
                }));
            }
            if parser.parse_keywords(&[Keyword::DATA, Keyword::MOVEMENT, Keyword::RULES]) {
                return Some(
                    parser
                        .parse_show_stmt_options()
                        .map(|show_options| Statement::ShowDataMovementRules { show_options }),
                );
            }
            if parser.parse_keywords(&[Keyword::DATA, Keyword::MOVEMENT, Keyword::POLICIES]) {
                return Some(
                    parser
                        .parse_show_stmt_options()
                        .map(|show_options| Statement::ShowDataMovementPolicies { show_options }),
                );
            }
            if parser.parse_keywords(&[Keyword::NETWORK, Keyword::RULES]) {
                return Some(parse_show_network_rules(parser));
            }
            if parser.parse_keyword(Keyword::SECRETS) {
                return Some(parse_show_secrets(parser));
            }
            if parser.parse_keywords(&[Keyword::USER, Keyword::PROCEDURES]) {
                return Some(parse_show_procedures(parser, true));
            }
            if parser.parse_keyword(Keyword::PROCEDURES) {
                return Some(parse_show_procedures(parser, false));
            }
            if parser.parse_keyword(Keyword::CONNECTIONS) {
                return Some(parse_show_connections(parser));
            }
            if parser.parse_keyword(Keyword::SHARES) {
                return Some(parse_show_shares(parser));
            }
            if parser.parse_keyword(Keyword::USERS) {
                return Some(parse_show_users(terse, parser));
            }
            if parser.parse_keywords(&[Keyword::USER, Keyword::KEY, Keyword::PAIRS]) {
                return Some((|| {
                    let user = if parser.parse_keywords(&[Keyword::FOR, Keyword::USER]) {
                        Some(parser.parse_identifier()?)
                    } else {
                        None
                    };
                    Ok(Statement::ShowUserKeyPairs { user })
                })());
            }
            if parser.parse_keywords(&[
                Keyword::USER,
                Keyword::PROGRAMMATIC,
                Keyword::ACCESS,
                Keyword::TOKENS,
            ]) || parser.parse_keywords(&[Keyword::USER, Keyword::PATS])
            {
                return Some((|| {
                    let user = if parser.parse_keywords(&[Keyword::FOR, Keyword::USER]) {
                        Some(parser.parse_identifier()?)
                    } else {
                        None
                    };
                    Ok(Statement::ShowUserPats { user })
                })());
            }
            if parser.parse_keywords(&[
                Keyword::USER,
                Keyword::WORKLOAD,
                Keyword::IDENTITY,
                Keyword::AUTHENTICATION,
                Keyword::METHODS,
            ]) {
                return Some((|| {
                    let user = if parser.parse_keywords(&[Keyword::FOR, Keyword::USER]) {
                        Some(parser.parse_identifier()?)
                    } else {
                        None
                    };
                    Ok(Statement::ShowUserWorkloadIdentityAuthenticationMethods { user })
                })());
            }
            //Give back Keyword::TERSE
            if terse {
                parser.prev_token();
            }
            //Give back Keyword::SHOW
            parser.prev_token();
        }

        // Check for multi-table INSERT
        // `INSERT [OVERWRITE] ALL ... or INSERT [OVERWRITE] FIRST ...`
        if parser.parse_keyword(Keyword::INSERT) {
            let insert_token = parser.get_current_token().clone();
            let overwrite = parser.parse_keyword(Keyword::OVERWRITE);

            // Check for ALL or FIRST keyword
            if let Some(kw) = parser.parse_one_of_keywords(&[Keyword::ALL, Keyword::FIRST]) {
                let multi_table_insert_type = match kw {
                    Keyword::FIRST => MultiTableInsertType::First,
                    _ => MultiTableInsertType::All,
                };
                return Some(parse_multi_table_insert(
                    parser,
                    insert_token,
                    overwrite,
                    multi_table_insert_type,
                ));
            }

            // Not a multi-table insert, rewind
            if overwrite {
                parser.prev_token(); // rewind OVERWRITE
            }
            parser.prev_token(); // rewind INSERT
        }

        None
    }
}

impl Dialect for SnowflakeDialect {
    fn supports_timed_role_grants(&self) -> bool {
        true
    }

    fn supports_grant_plan_on_dcm_project(&self) -> bool {
        true
    }

    fn supports_named_openflow_grants(&self) -> bool {
        true
    }

    fn supports_qualified_dollar_variables(&self) -> bool {
        true
    }

    fn supports_insert_overwrite_deleting_where(&self) -> bool {
        true
    }

    fn supports_hash_comment(&self) -> bool {
        true
    }

    // see https://docs.snowflake.com/en/sql-reference/identifiers-syntax.html
    fn is_keyword(&self, keyword: Keyword) -> bool {
        !matches!(keyword, Keyword::KEEP | Keyword::OTHERS | Keyword::SIBLINGS)
    }

    fn is_identifier_start(&self, ch: char) -> bool {
        ch.is_ascii_lowercase() || ch.is_ascii_uppercase() || ch == '_'
    }

    /// See <https://docs.snowflake.com/en/sql-reference/identifiers-syntax>
    fn identifier_quote_style(&self, _identifier: &str) -> Option<char> {
        Some('"')
    }

    fn supports_projection_trailing_commas(&self) -> bool {
        true
    }

    fn supports_merge_all_by_name(&self) -> bool {
        true
    }

    fn supports_for_update_wait(&self) -> bool {
        true
    }

    fn supports_explain_using_format(&self) -> bool {
        true
    }

    fn supports_snowflake_interval_type(&self) -> bool {
        true
    }

    fn supports_timestamp_without_timezone_trailing_precision(&self) -> bool {
        true
    }

    fn supports_from_trailing_commas(&self) -> bool {
        true
    }

    /// See <https://docs.snowflake.com/en/sql-reference/constructs/order-by#syntax>
    fn supports_order_by_all(&self) -> bool {
        true
    }

    fn supports_create_table_optional_column_type(&self) -> bool {
        true
    }

    /// `ARRAY` is a semi-structured type of its own in Snowflake, never a suffix.
    fn supports_type_qualified_array(&self) -> bool {
        false
    }

    // PostgreSQL grammar upstream accepts for every dialect; Snowflake rejects it.
    fn supports_like_escape_expression(&self) -> bool {
        false
    }

    fn supports_merge_do_nothing(&self) -> bool {
        false
    }

    fn supports_merge_wildcard(&self) -> bool {
        false
    }

    fn supports_is_json_predicate(&self) -> bool {
        false
    }

    fn supports_aggregate_where_clause(&self) -> bool {
        false
    }

    fn supports_text_search_statements(&self) -> bool {
        false
    }

    fn supports_table_logging_options(&self) -> bool {
        false
    }

    fn supports_abort_statement(&self) -> bool {
        false
    }

    fn supports_check_no_inherit(&self) -> bool {
        false
    }

    fn supports_constraint_include_columns(&self) -> bool {
        false
    }

    fn supports_create_index_async(&self) -> bool {
        false
    }

    fn supports_create_table_multiset(&self) -> bool {
        false
    }

    fn supports_select_into_expression_targets(&self) -> bool {
        false
    }

    // Snowflake supports double-dot notation when the schema name is not specified
    // In this case the default PUBLIC schema is used
    //
    // see https://docs.snowflake.com/en/sql-reference/name-resolution#resolution-when-schema-omitted-double-dot-notation
    fn supports_object_name_double_dot_notation(&self) -> bool {
        true
    }

    fn is_identifier_part(&self, ch: char) -> bool {
        ch.is_ascii_lowercase()
            || ch.is_ascii_uppercase()
            || ch.is_ascii_digit()
            || ch == '$'
            || ch == '_'
    }

    // See https://cloud.google.com/bigquery/docs/reference/standard-sql/lexical#escape_sequences
    fn supports_string_literal_backslash_escape(&self) -> bool {
        true
    }

    // See https://docs.snowflake.com/en/sql-reference/data-types-text#escape-sequences-in-single-quoted-string-constants
    fn supports_snowflake_string_literal_escapes(&self) -> bool {
        true
    }

    fn supports_within_after_array_aggregation(&self) -> bool {
        true
    }

    /// See <https://docs.snowflake.com/en/sql-reference/constructs/where#joins-in-the-where-clause>
    fn supports_outer_join_operator(&self) -> bool {
        true
    }

    fn supports_connect_by(&self) -> bool {
        true
    }

    /// See <https://docs.snowflake.com/en/sql-reference/sql/execute-immediate>
    fn supports_execute_immediate(&self) -> bool {
        true
    }

    /// Snowflake scripting accepts `CALL p(...) INTO :var` to capture a
    /// procedure result into local variables.
    fn supports_call_into(&self) -> bool {
        true
    }

    fn supports_nested_begin_end_in_control_flow(&self) -> bool {
        true
    }

    /// See <https://docs.snowflake.com/en/developer-guide/snowflake-scripting/cursors>
    fn supports_for_loop_over_cursor(&self) -> bool {
        true
    }

    /// See <https://docs.snowflake.com/en/developer-guide/snowflake-scripting/cursors>
    fn supports_show_in_resultset_cursor(&self) -> bool {
        true
    }

    /// See <https://docs.snowflake.com/en/developer-guide/snowflake-scripting/resultsets>
    fn supports_call_in_resultset(&self) -> bool {
        true
    }

    fn supports_match_recognize(&self) -> bool {
        true
    }

    // Snowflake uses this syntax for "object constants" (the values of which
    // are not actually required to be constants).
    //
    // https://docs.snowflake.com/en/sql-reference/data-types-semistructured#label-object-constant
    fn supports_dictionary_syntax(&self) -> bool {
        true
    }

    // Snowflake doesn't document this but `FIRST_VALUE(arg, { IGNORE | RESPECT } NULLS)`
    // works (i.e. inside the argument list instead of after).
    fn supports_window_function_null_treatment_arg(&self) -> bool {
        true
    }

    /// See [doc](https://docs.snowflake.com/en/sql-reference/sql/set#syntax)
    fn supports_parenthesized_set_variables(&self) -> bool {
        true
    }

    /// See [doc](https://docs.snowflake.com/en/sql-reference/sql/comment)
    fn supports_comment_on(&self) -> bool {
        true
    }

    /// See [doc](https://docs.snowflake.com/en/sql-reference/functions/extract)
    fn supports_extract_comma_syntax(&self) -> bool {
        true
    }

    /// See [doc](https://docs.snowflake.com/en/sql-reference/functions/flatten)
    fn supports_subquery_as_function_arg(&self) -> bool {
        true
    }

    /// See [doc](https://docs.snowflake.com/en/sql-reference/sql/create-view#optional-parameters)
    fn supports_create_view_comment_syntax(&self) -> bool {
        true
    }

    /// See [doc](https://docs.snowflake.com/en/sql-reference/data-types-semistructured#array)
    fn supports_array_typedef_without_element_type(&self) -> bool {
        true
    }

    /// See [doc](https://docs.snowflake.com/en/sql-reference/data-types-structured#label-structured-types-array)
    fn supports_array_typedef_with_parentheses(&self) -> bool {
        true
    }

    fn supports_array_element_not_null(&self) -> bool {
        true
    }

    fn supports_map_typedef_with_parentheses(&self) -> bool {
        true
    }

    fn supports_map_value_not_null(&self) -> bool {
        true
    }

    /// See [doc](https://docs.snowflake.com/en/sql-reference/constructs/from)
    fn supports_parens_around_table_factor(&self) -> bool {
        true
    }

    /// See [doc](https://docs.snowflake.com/en/sql-reference/constructs/values)
    fn supports_values_as_table_factor(&self) -> bool {
        true
    }

    fn parse_statement(&self, parser: &mut Parser) -> Option<Result<Statement, ParserError>> {
        if parser.peek_keyword(Keyword::WITH) {
            if let Ok(Some(stmt)) = parser.maybe_parse(parse_with_procedure) {
                return Some(Ok(stmt));
            }
        }
        if parser.parse_keyword(Keyword::BEGIN) {
            // Snowflake supports both `BEGIN TRANSACTION` and `BEGIN ... END` blocks.
            // If the next keyword indicates a transaction statement, let the
            // standard parse_begin() handle it. `BEGIN <kw> := …`, however, is a
            // scripting block assigning to a variable that happens to be named
            // after a transaction keyword — an immediately following `:=` keeps
            // the block on the scripting path.
            let begins_transaction = parser
                .peek_one_of_keywords(&[Keyword::TRANSACTION, Keyword::WORK, Keyword::NAME])
                .is_some()
                && parser.peek_nth_token_ref(1).token != Token::Assignment;
            if begins_transaction
                || matches!(parser.peek_token_ref().token, Token::SemiColon | Token::EOF)
            {
                parser.prev_token();
                return None;
            }
            return Some(parser.parse_begin_exception_end());
        }

        Self::parse_statement_tail(parser)
    }

    fn parse_column_option(
        &self,
        parser: &mut Parser,
    ) -> Result<Option<Result<Option<ColumnOption>, ParserError>>, ParserError> {
        parser.maybe_parse(|parser| {
            let with = parser.parse_keyword(Keyword::WITH);

            if parser.parse_keyword(Keyword::IDENTITY) {
                Ok(parse_identity_property(parser)
                    .map(|p| Some(ColumnOption::Identity(IdentityPropertyKind::Identity(p)))))
            } else if parser.parse_keyword(Keyword::AUTOINCREMENT) {
                Ok(parse_identity_property(parser).map(|p| {
                    Some(ColumnOption::Identity(IdentityPropertyKind::Autoincrement(
                        p,
                    )))
                }))
            } else if parser.parse_keywords(&[Keyword::MASKING, Keyword::POLICY]) {
                Ok(parse_column_policy_property(parser, with)
                    .map(|p| Some(ColumnOption::Policy(ColumnPolicy::MaskingPolicy(p)))))
            } else if parser.parse_keywords(&[Keyword::PROJECTION, Keyword::POLICY]) {
                Ok(parse_column_policy_property(parser, with)
                    .map(|p| Some(ColumnOption::Policy(ColumnPolicy::ProjectionPolicy(p)))))
            } else if parser.parse_keywords(&[Keyword::TAG]) {
                Ok(parse_column_tags(parser, with).map(|p| Some(ColumnOption::Tags(p))))
            } else if !with && parser.parse_keyword(Keyword::AS) {
                // Snowflake external-table virtual column: `<col> <type> AS <expr>`,
                // with or without parentheses around the expression.
                let parenthesised = parser.consume_token(&Token::LParen);
                let expr = parser.parse_expr()?;
                if parenthesised {
                    parser.expect_token(&Token::RParen)?;
                }
                let generation_expr_mode = if parser.parse_keyword(Keyword::VIRTUAL) {
                    Some(crate::ast::GeneratedExpressionMode::Virtual)
                } else if parser.parse_keyword(Keyword::MATERIALIZED) {
                    Some(crate::ast::GeneratedExpressionMode::Materialized)
                } else {
                    None
                };
                Ok(Ok(Some(ColumnOption::Generated {
                    generated_as: GeneratedAs::Always,
                    sequence_options: None,
                    generation_expr: Some(expr),
                    generation_expr_mode,
                    generated_keyword: false,
                })))
            } else {
                Err(ParserError::ParserError("not found match".to_string()))
            }
        })
    }

    fn get_next_precedence(&self, parser: &Parser) -> Option<Result<u8, ParserError>> {
        let token = parser.peek_token_ref();
        // Snowflake supports the `:` cast operator unlike other dialects
        match &token.token {
            Token::Colon => Some(Ok(self.prec_value(Precedence::DoubleColon))),
            // `GLOB` is not an operator in Snowflake, so `SELECT a glob` aliases.
            Token::Word(w) if w.keyword == Keyword::GLOB => Some(Ok(self.prec_unknown())),
            _ => None,
        }
    }

    fn describe_requires_table_keyword(&self) -> bool {
        true
    }

    fn allow_extract_custom(&self) -> bool {
        true
    }

    fn allow_extract_single_quotes(&self) -> bool {
        true
    }

    /// Snowflake expects the `LIKE` option before the `IN` option,
    /// for example: <https://docs.snowflake.com/en/sql-reference/sql/show-views#syntax>
    fn supports_show_like_before_in(&self) -> bool {
        true
    }

    fn supports_left_associative_joins_without_parens(&self) -> bool {
        false
    }

    fn is_reserved_for_identifier(&self, kw: Keyword) -> bool {
        // Unreserve some keywords that Snowflake accepts as identifiers
        // See: https://docs.snowflake.com/en/sql-reference/reserved-keywords
        if matches!(kw, Keyword::INTERVAL | Keyword::TRIM) {
            false
        } else {
            matches!(kw, Keyword::FROM) || RESERVED_FOR_IDENTIFIER.contains(&kw)
        }
    }

    fn supports_partiql(&self) -> bool {
        true
    }

    fn is_column_alias(&self, kw: &Keyword, parser: &mut Parser) -> bool {
        match kw {
            // The following keywords can be considered an alias as long as
            // they are not followed by other tokens that may change their meaning
            // e.g. `SELECT * EXCEPT (col1) FROM tbl`
            Keyword::EXCEPT
            // e.g. `INSERT INTO t SELECT 1 RETURNING *`
            | Keyword::RETURNING if !matches!(parser.peek_token_ref().token, Token::Comma | Token::EOF) =>
            {
                false
            }

            // e.g. `SELECT 1 LIMIT 5` - not an alias
            // e.g. `SELECT 1 OFFSET 5 ROWS` - not an alias
            Keyword::LIMIT | Keyword::OFFSET if peek_for_limit_options(parser) => false,

            // `FETCH` can be considered an alias as long as it's not followed by `FIRST`` or `NEXT`
            // which would give it a different meanings, for example:
            // `SELECT 1 FETCH FIRST 10 ROWS` - not an alias
            // `SELECT 1 FETCH 10` - not an alias
            Keyword::FETCH if parser.peek_one_of_keywords(&[Keyword::FIRST, Keyword::NEXT]).is_some()
                    || peek_for_limit_options(parser) =>
            {
                false
            }

            // Reserved keywords by the Snowflake dialect, which seem to be less strictive
            // than what is listed in `keywords::RESERVED_FOR_COLUMN_ALIAS`. The following
            // keywords were tested with the this statement: `SELECT 1 <KW>`.
            Keyword::FROM
            | Keyword::GROUP
            | Keyword::HAVING
            | Keyword::INTERSECT
            | Keyword::INTO
            | Keyword::MINUS
            | Keyword::ORDER
            | Keyword::SELECT
            | Keyword::UNION
            | Keyword::WHERE
            | Keyword::WITH => false,

            // Any other word is considered an alias
            _ => true,
        }
    }

    fn is_table_alias(&self, kw: &Keyword, parser: &mut Parser) -> bool {
        match kw {
            // The following keywords can be considered an alias as long as
            // they are not followed by other tokens that may change their meaning
            Keyword::RETURNING
            | Keyword::INNER
            | Keyword::USING
            | Keyword::PIVOT
            | Keyword::UNPIVOT
            | Keyword::EXCEPT
            | Keyword::MATCH_RECOGNIZE
                if !matches!(parser.peek_token_ref().token, Token::SemiColon | Token::EOF) =>
            {
                false
            }

            // `LIMIT` can be considered an alias as long as it's not followed by a value. For example:
            // `SELECT * FROM tbl LIMIT WHERE 1=1` - alias
            // `SELECT * FROM tbl LIMIT 3` - not an alias
            Keyword::LIMIT | Keyword::OFFSET if peek_for_limit_options(parser) => false,

            // `FETCH` can be considered an alias as long as it's not followed by `FIRST`` or `NEXT`
            // which would give it a different meanings, for example:
            // `SELECT * FROM tbl FETCH FIRST 10 ROWS` - not an alias
            // `SELECT * FROM tbl FETCH 10` - not an alias
            Keyword::FETCH
                if parser
                    .peek_one_of_keywords(&[Keyword::FIRST, Keyword::NEXT])
                    .is_some()
                    || peek_for_limit_options(parser) =>
            {
                false
            }

            // All sorts of join-related keywords can be considered aliases unless additional
            // keywords change their meaning.
            Keyword::RIGHT | Keyword::LEFT | Keyword::SEMI | Keyword::ANTI
                if parser
                    .peek_one_of_keywords(&[Keyword::JOIN, Keyword::OUTER])
                    .is_some() =>
            {
                false
            }

            Keyword::GLOBAL if parser.peek_keyword(Keyword::FULL) => false,

            // Reserved keywords by the Snowflake dialect, which seem to be less strictive
            // than what is listed in `keywords::RESERVED_FOR_TABLE_ALIAS`. The following
            // keywords were tested with the this statement: `SELECT <KW>.* FROM tbl <KW>`.
            Keyword::WITH
            | Keyword::ORDER
            | Keyword::SELECT
            | Keyword::WHERE
            | Keyword::GROUP
            | Keyword::HAVING
            | Keyword::LATERAL
            | Keyword::UNION
            | Keyword::INTERSECT
            | Keyword::MINUS
            | Keyword::ON
            | Keyword::JOIN
            | Keyword::INNER
            | Keyword::CROSS
            | Keyword::FULL
            | Keyword::LEFT
            | Keyword::RIGHT
            | Keyword::NATURAL
            | Keyword::USING
            | Keyword::ASOF
            | Keyword::MATCH_CONDITION
            | Keyword::SET
            | Keyword::QUALIFY
            | Keyword::FOR
            | Keyword::START
            | Keyword::CONNECT
            | Keyword::SAMPLE
            | Keyword::TABLESAMPLE
            | Keyword::RESAMPLE
            | Keyword::FROM => false,

            // Any other word is considered an alias
            _ => true,
        }
    }

    fn is_table_factor(&self, kw: &Keyword, parser: &mut Parser) -> bool {
        match kw {
            Keyword::LIMIT if peek_for_limit_options(parser) => false,
            // Table function
            Keyword::TABLE if matches!(parser.peek_token_ref().token, Token::LParen) => true,
            Keyword::VALUES if matches!(parser.peek_token_ref().token, Token::LParen) => true,
            _ => !RESERVED_KEYWORDS_FOR_TABLE_FACTOR.contains(kw),
        }
    }

    /// See: <https://docs.snowflake.com/en/sql-reference/constructs/at-before>
    fn supports_table_versioning(&self) -> bool {
        true
    }

    /// See: <https://docs.snowflake.com/en/sql-reference/constructs/group-by>
    fn supports_group_by_expr(&self) -> bool {
        true
    }

    /// See: <https://docs.snowflake.com/en/sql-reference/constraints-properties>
    fn supports_informational_constraint_properties(&self) -> bool {
        true
    }

    /// See: <https://docs.snowflake.com/en/sql-reference/constructs/connect-by>
    fn get_reserved_keywords_for_select_item_operator(&self) -> &[Keyword] {
        &RESERVED_KEYWORDS_FOR_SELECT_ITEM_OPERATOR
    }

    fn supports_space_separated_column_options(&self) -> bool {
        true
    }

    fn supports_comma_separated_drop_column_list(&self) -> bool {
        true
    }

    fn supports_comma_separated_add_column_list(&self) -> bool {
        true
    }

    fn supports_alter_column_comment(&self) -> bool {
        true
    }

    fn supports_tag_value_assignments(&self) -> bool {
        true
    }

    fn is_identifier_generating_function_name(
        &self,
        ident: &Ident,
        name_parts: &[ObjectNamePart],
    ) -> bool {
        ident.quote_style.is_none()
            && ident.value.to_lowercase() == "identifier"
            && !name_parts
                .iter()
                .any(|p| matches!(p, ObjectNamePart::Function(_)))
    }

    fn is_relation_identifier_generating_function_name(&self, ident: &Ident) -> bool {
        ident.quote_style.is_none() && ident.value.eq_ignore_ascii_case("REFERENCE")
    }

    // For example: `SELECT IDENTIFIER('alias1').* FROM tbl AS alias1`
    fn supports_select_expr_star(&self) -> bool {
        true
    }

    fn supports_select_wildcard_exclude(&self) -> bool {
        true
    }

    fn supports_semantic_view_table_factor(&self) -> bool {
        true
    }

    fn supports_stages(&self) -> bool {
        true
    }

    fn supports_resample_table_factor(&self) -> bool {
        true
    }

    /// See <https://docs.snowflake.com/en/sql-reference/sql/select#parameters>
    fn supports_select_wildcard_replace(&self) -> bool {
        true
    }

    /// See <https://docs.snowflake.com/en/sql-reference/sql/select#parameters>
    fn supports_select_wildcard_ilike(&self) -> bool {
        true
    }

    fn supports_search_data_selectors(&self) -> bool {
        true
    }

    /// See <https://docs.snowflake.com/en/sql-reference/sql/select#parameters>
    fn supports_select_wildcard_rename(&self) -> bool {
        true
    }

    /// See <https://docs.snowflake.com/en/user-guide/querying-semistructured#label-higher-order-functions>
    fn supports_lambda_functions(&self) -> bool {
        true
    }

    fn supports_comma_separated_trim(&self) -> bool {
        true
    }

    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-table>
    fn supports_add_column_if_not_exists(&self) -> bool {
        true
    }
}

/// Parse the optional `COMMENT = '<string>'` value of `CREATE TASK GRAPH`.
/// `NULL` clears the comment; anything else is a syntax error, so the
/// non-string forms Snowflake rejects with `001008` are rejected before this
/// parser sees them (`crates/parser/src/task_graph.rs`).
fn parse_task_graph_comment(
    parser: &mut Parser,
) -> Result<Option<String>, ParserError> {
    if parser.parse_keyword(Keyword::NULL) {
        return Ok(None);
    }
    if matches!(
        parser.peek_token_ref().token,
        Token::SingleQuotedString(_) | Token::DollarQuotedString(_)
    ) {
        return Ok(Some(parser.parse_comment_value()?));
    }
    parser.expected("string literal", parser.peek_token())
}

/// Parse the `( key = value, ... )` list of `SET TASK_DEFAULTS`. Unknown keys
/// and per-key operand types are validated before this parser sees them
/// (`crates/parser/src/task_graph.rs`), so a key here is always documented.
fn parse_task_graph_defaults(parser: &mut Parser) -> Result<Vec<TaskGraphDefault>, ParserError> {
    parser.expect_token(&Token::LParen)?;
    let mut defaults = vec![parse_task_graph_default(parser)?];
    loop {
        match parser.peek_token_ref().token {
            Token::RParen => break,
            Token::Comma => {
                parser.next_token();
                defaults.push(parse_task_graph_default(parser)?);
            }
            // Snowflake accepts adjacent entries without a comma
            // (`COMMENT = 'a' LOG_LEVEL = 'b'`).
            Token::Word(_) => defaults.push(parse_task_graph_default(parser)?),
            _ => return parser.expected("task default parameter", parser.peek_token()),
        }
    }
    parser.expect_token(&Token::RParen)?;
    Ok(defaults)
}

fn parse_task_graph_default(parser: &mut Parser) -> Result<TaskGraphDefault, ParserError> {
    if parser.parse_keywords(&[Keyword::EXECUTE, Keyword::AS, Keyword::USER]) {
        return Ok(TaskGraphDefault {
            key: TaskGraphDefaultKey::ExecuteAsUser,
            value: TaskGraphDefaultValue::Ident(parser.parse_identifier()?),
        });
    }
    let key = parse_task_graph_default_key(parser)?;
    parser.expect_token(&Token::Eq)?;
    let value = parse_task_graph_default_value(parser)?;
    Ok(TaskGraphDefault { key, value })
}

/// Parse the `( key, ... )` list of `UNSET TASK_DEFAULTS`.
fn parse_task_graph_default_keys(
    parser: &mut Parser,
) -> Result<Vec<TaskGraphDefaultKey>, ParserError> {
    parser.expect_token(&Token::LParen)?;
    let keys = parser.parse_comma_separated(|parser| {
        if parser.parse_keywords(&[Keyword::EXECUTE, Keyword::AS, Keyword::USER]) {
            return Ok(TaskGraphDefaultKey::ExecuteAsUser);
        }
        parse_task_graph_default_key(parser)
    })?;
    parser.expect_token(&Token::RParen)?;
    Ok(keys)
}

fn parse_task_graph_default_key(parser: &mut Parser) -> Result<TaskGraphDefaultKey, ParserError> {
    let Token::Word(word) = &parser.peek_token_ref().token else {
        return parser.expected("task default parameter", parser.peek_token());
    };
    // A quoted name is a different parameter, never the documented key.
    let key = word
        .quote_style
        .is_none()
        .then(|| TaskGraphDefaultKey::from_name(&word.value))
        .flatten();
    let Some(key) = key else {
        return parser.expected("task default parameter", parser.peek_token());
    };
    parser.next_token();
    Ok(key)
}

fn parse_task_graph_default_value(
    parser: &mut Parser,
) -> Result<TaskGraphDefaultValue, ParserError> {
    match &parser.peek_token_ref().token {
        Token::Word(word)
            if matches!(word.keyword, Keyword::TRUE | Keyword::FALSE | Keyword::NULL) =>
        {
            let raw = word.value.clone();
            let is_null = word.keyword == Keyword::NULL;
            parser.next_token();
            Ok(if is_null {
                TaskGraphDefaultValue::Null(raw)
            } else {
                TaskGraphDefaultValue::Boolean(raw)
            })
        }
        Token::Minus => {
            parser.next_token();
            let Token::Number(value, _) = &parser.peek_token_ref().token else {
                return parser.expected("number", parser.peek_token());
            };
            let value = format!("-{value}");
            parser.next_token();
            Ok(TaskGraphDefaultValue::Number(value))
        }
        Token::Number(value, _) => {
            let value = value.clone();
            parser.next_token();
            Ok(TaskGraphDefaultValue::Number(value))
        }
        Token::SingleQuotedString(value)
        | Token::DollarQuotedString(DollarQuotedString { value, tag: None }) => {
            let value = value.clone();
            parser.next_token();
            Ok(TaskGraphDefaultValue::String(value))
        }
        Token::Word(_) => Ok(TaskGraphDefaultValue::Ident(parser.parse_identifier()?)),
        _ => parser.expected("task default value", parser.peek_token()),
    }
}

/// Parse the `SET <property> = <value> [, ...]` list of `ALTER TASK GRAPH`.
fn parse_alter_task_graph_properties(
    parser: &mut Parser,
) -> Result<Vec<AlterTaskGraphProperty>, ParserError> {
    let mut properties = Vec::new();
    loop {
        let name = parse_alter_task_graph_property_name(parser)?;
        parser.expect_token(&Token::Eq)?;
        let value = parse_alter_task_graph_property_value(parser)?;
        properties.push(AlterTaskGraphProperty { name, value });
        if !parser.consume_token(&Token::Comma) {
            return Ok(properties);
        }
    }
}

fn parse_alter_task_graph_tag_assignments(
    parser: &mut Parser,
) -> Result<Vec<AlterTaskGraphTagAssignment>, ParserError> {
    let mut assignments = Vec::new();
    loop {
        let tag = parser.parse_object_name(false)?;
        parser.expect_token(&Token::Eq)?;
        let value = parse_alter_task_graph_property_value(parser)?;
        assignments.push(AlterTaskGraphTagAssignment { tag, value });
        if !parser.consume_token(&Token::Comma) {
            return Ok(assignments);
        }
    }
}

fn parse_alter_task_graph_tag_names(parser: &mut Parser) -> Result<Vec<ObjectName>, ParserError> {
    let mut tags = Vec::new();
    loop {
        tags.push(parser.parse_object_name(false)?);
        if !parser.consume_token(&Token::Comma) {
            return Ok(tags);
        }
    }
}

/// Parse the `UNSET <property> [, ...]` list of `ALTER TASK GRAPH`.
fn parse_alter_task_graph_property_names(
    parser: &mut Parser,
) -> Result<Vec<AlterTaskGraphPropertyName>, ParserError> {
    let mut names = Vec::new();
    loop {
        names.push(parse_alter_task_graph_property_name(parser)?);
        if !parser.consume_token(&Token::Comma) {
            return Ok(names);
        }
    }
}

fn parse_alter_task_graph_property_name(
    parser: &mut Parser,
) -> Result<AlterTaskGraphPropertyName, ParserError> {
    let (raw, value) = match &parser.peek_token_ref().token {
        Token::Word(word) => (word.to_string(), word.value.clone()),
        _ => return parser.expected("property name", parser.peek_token()),
    };
    parser.next_token();
    Ok(AlterTaskGraphPropertyName { raw, value })
}

/// Parse the `SET CONTACT <purpose> = <contact> [, ...]` list of
/// `ALTER TASK GRAPH`. The purpose keeps its written spelling for Cloud's
/// invalid-purpose echo.
fn parse_alter_task_graph_contact_assignments(
    parser: &mut Parser,
) -> Result<Vec<AlterTaskGraphContactAssignment>, ParserError> {
    let mut assignments = Vec::new();
    loop {
        let purpose = parse_alter_task_graph_contact_purpose(parser)?;
        parser.expect_token(&Token::Eq)?;
        let contact = parse_alter_task_graph_contact_object_name(parser)?;
        assignments.push(AlterTaskGraphContactAssignment { purpose, contact });
        if !parser.consume_token(&Token::Comma) {
            return Ok(assignments);
        }
    }
}

/// Parse the contact operand of a `SET CONTACT` assignment. An unquoted
/// `NULL` is the SQL null literal, not a name: Cloud does not match the graph
/// form and falls back to classic `ALTER TASK`, so leave the statement to that
/// path (and its positioned diagnostic). A quoted `"NULL"` is a legal contact
/// name.
fn parse_alter_task_graph_contact_object_name(
    parser: &mut Parser,
) -> Result<ObjectName, ParserError> {
    let name = parser.parse_object_name(false)?;
    let has_unquoted_null = name.0.iter().any(|part| match part {
        ObjectNamePart::Identifier(ident) => {
            ident.quote_style.is_none() && ident.value.eq_ignore_ascii_case("NULL")
        }
        ObjectNamePart::Function(_) => false,
    });
    if has_unquoted_null {
        return parser.expected("contact name", parser.peek_token());
    }
    Ok(name)
}

/// Parse the contact list of `ALTER TASK GRAPH ... SET|UNSET CONTACT` from the
/// current parser position, for callers that only need to know whether the
/// list is well formed.
pub fn parse_alter_task_graph_contact_list(
    parser: &mut Parser,
    is_set: bool,
) -> Result<(), ParserError> {
    if is_set {
        parse_alter_task_graph_contact_assignments(parser).map(|_| ())
    } else {
        parse_alter_task_graph_contact_names(parser).map(|_| ())
    }
}

/// Parse the `UNSET CONTACT <purpose> [, ...]` list of `ALTER TASK GRAPH`.
fn parse_alter_task_graph_contact_names(
    parser: &mut Parser,
) -> Result<Vec<String>, ParserError> {
    let mut purposes = Vec::new();
    loop {
        purposes.push(parse_alter_task_graph_contact_purpose(parser)?);
        if !parser.consume_token(&Token::Comma) {
            return Ok(purposes);
        }
    }
}

fn parse_alter_task_graph_contact_purpose(
    parser: &mut Parser,
) -> Result<String, ParserError> {
    match &parser.peek_token_ref().token {
        Token::Word(word) => {
            let purpose = word.value.clone();
            parser.next_token();
            Ok(purpose)
        }
        _ => parser.expected("contact purpose", parser.peek_token()),
    }
}

/// A scalar `ALTER TASK GRAPH` property value: `NULL`, a boolean, a quoted
/// string, a number or a negated number. Returns `None` when the next token
/// is not a scalar, leaving a name, identifier or list to the caller.
fn parse_alter_task_graph_scalar_value(
    parser: &mut Parser,
) -> Result<Option<AlterTaskGraphPropertyValue>, ParserError> {
    match &parser.peek_token_ref().token {
        Token::Word(word) if word.quote_style.is_none() && word.keyword == Keyword::NULL => {
            parser.next_token();
            Ok(Some(AlterTaskGraphPropertyValue::Null))
        }
        Token::Word(word)
            if word.quote_style.is_none()
                && matches!(word.keyword, Keyword::TRUE | Keyword::FALSE) =>
        {
            let value = word.keyword == Keyword::TRUE;
            parser.next_token();
            Ok(Some(AlterTaskGraphPropertyValue::Boolean(value)))
        }
        Token::SingleQuotedString(_) | Token::DollarQuotedString(_) => Ok(Some(
            AlterTaskGraphPropertyValue::String(parser.parse_comment_value()?),
        )),
        Token::Number(value, _) => {
            let value = value.clone();
            parser.next_token();
            Ok(Some(AlterTaskGraphPropertyValue::Number(value)))
        }
        Token::Minus => {
            let Token::Number(value, _) = &parser.peek_nth_token_ref(1).token else {
                return parser
                    .expected("numeric literal", parser.peek_nth_token_ref(1).clone());
            };
            let value = value.clone();
            parser.next_token();
            parser.next_token();
            Ok(Some(AlterTaskGraphPropertyValue::NegativeNumber(value)))
        }
        _ => Ok(None),
    }
}

fn parse_alter_task_graph_property_value(
    parser: &mut Parser,
) -> Result<AlterTaskGraphPropertyValue, ParserError> {
    let token = parser.peek_token_ref().clone();
    if matches!(&token.token, Token::LParen) {
        parser.next_token();
        let mut values = Vec::new();
        if !parser.consume_token(&Token::RParen) {
            loop {
                values.push(parse_alter_task_graph_list_value(parser)?);
                if parser.consume_token(&Token::Comma) {
                    continue;
                }
                parser.expect_token(&Token::RParen)?;
                break;
            }
        }
        return Ok(AlterTaskGraphPropertyValue::List(values));
    }
    if let Some(value) = parse_alter_task_graph_scalar_value(parser)? {
        return Ok(value);
    }
    match &token.token {
        Token::Word(word) => {
            if matches!(parser.peek_nth_token_ref(1).token, Token::Period) {
                return Ok(AlterTaskGraphPropertyValue::Name(
                    parser.parse_object_name(false)?,
                ));
            }
            let value = word.value.clone();
            let quoted = word.quote_style.is_some();
            parser.next_token();
            Ok(AlterTaskGraphPropertyValue::Identifier { value, quoted })
        }
        _ => parser.expected("property value", token),
    }
}

/// One element of a parenthesized `ROOTS`/`FINALIZER` list. A bare or quoted
/// word is a possibly-qualified task name; the scalar shapes are kept so the
/// rewriter can reproduce Snowflake's value/type rejection.
fn parse_alter_task_graph_list_value(
    parser: &mut Parser,
) -> Result<AlterTaskGraphPropertyValue, ParserError> {
    if let Some(value) = parse_alter_task_graph_scalar_value(parser)? {
        return Ok(value);
    }
    Ok(AlterTaskGraphPropertyValue::Name(
        parser.parse_object_name(false)?,
    ))
}

/// Parse the optional `SCHEDULE = '<string>'` value of `CREATE TASK GRAPH`.
/// `NULL` leaves the graph unscheduled; the duration/CRON content is validated
/// later, so the non-string forms Snowflake rejects with `001008` are rejected
/// before this parser sees them (`crates/parser/src/task_graph.rs`).
fn parse_task_graph_schedule(
    parser: &mut Parser,
) -> Result<Option<String>, ParserError> {
    if parser.parse_keyword(Keyword::NULL) {
        return Ok(None);
    }
    if matches!(
        parser.peek_token_ref().token,
        Token::SingleQuotedString(_) | Token::DollarQuotedString(_)
    ) {
        return Ok(Some(parser.parse_comment_value()?));
    }
    parser.expected("string literal", parser.peek_token())
}

/// Parse the optional `CONFIG = '<json>'` value of `CREATE TASK GRAPH`.
/// `NULL` leaves the graph unconfigured. A bare identifier is also accepted
/// here because Snowflake reads it as the configuration text and then rejects
/// it as invalid JSON; the number and boolean forms it rejects with `001008`
/// are rejected before this parser sees them (`crates/parser/src/task_graph.rs`).
fn parse_task_graph_config(
    parser: &mut Parser,
) -> Result<Option<String>, ParserError> {
    if parser.parse_keyword(Keyword::NULL) {
        return Ok(None);
    }
    match &parser.peek_token_ref().token {
        Token::SingleQuotedString(_) | Token::DollarQuotedString(_) => {
            Ok(Some(parser.parse_comment_value()?))
        }
        Token::Word(word) => {
            let value = word.value.clone();
            parser.next_token();
            Ok(Some(value))
        }
        _ => parser.expected("string literal", parser.peek_token()),
    }
}

/// Parse the optional `ERROR_INTEGRATION = <name>` / `SUCCESS_INTEGRATION =
/// <name>` value of `CREATE TASK GRAPH`. `NULL` leaves the graph without the
/// integration. A number is read as an identifier here for the same reason the
/// classic task's `SUCCESS_INTEGRATION` does; the clause diagnostic rejects it
/// as an invalid parameter before this parser runs. A three-part name is folded
/// into one identifier so the transform hands the extension the reference text.
fn parse_task_graph_integration(
    parser: &mut Parser,
) -> Result<Option<Ident>, ParserError> {
    if parser.parse_keyword(Keyword::NULL) {
        return Ok(None);
    }
    if let Token::Number(value, _) = parser.peek_token().token.clone() {
        parser.next_token();
        return Ok(Some(Ident::new(value)));
    }
    let first = parser.parse_identifier()?;
    if parser.consume_token(&Token::Period) {
        let schema = parser.parse_identifier()?;
        parser.expect_token(&Token::Period)?;
        let name = parser.parse_identifier()?;
        // A three-part reference is opaque text Cloud echoes with the written
        // case. Quote it so identifier canonicalization leaves it untouched;
        // a bare or quoted single-part name needs no such guard.
        return Ok(Some(Ident::with_quote(
            '"',
            format!("{}.{}.{}", first.value, schema.value, name.value),
        )));
    }
    Ok(Some(first))
}

/// Parse one `CREATE TASK GRAPH` property operand. The grammar admits a single
/// value token — `NULL`, a numeric literal (with an optional leading `-`), a
/// single-quoted string, or a bare word — and leaves semantic validation to
/// the transform so Snowflake's `001422`/`001008` diagnostics keep their exact
/// wording. A following operator (`+`, `||`, …) is not consumed, so the
/// end-of-statement check reports it.
fn parse_task_graph_property_value(
    parser: &mut Parser,
) -> Result<TaskGraphPropertyValue, ParserError> {
    if parser.parse_keyword(Keyword::NULL) {
        return Ok(TaskGraphPropertyValue::Null);
    }
    if matches!(parser.peek_token_ref().token, Token::Minus) {
        parser.next_token();
        let number = parser.next_token();
        if let Token::Number(value, _) = number.token {
            return Ok(TaskGraphPropertyValue::Number(format!("-{value}")));
        }
        return parser.expected("numeric value", number);
    }
    let token = parser.next_token();
    match token.token {
        Token::Number(value, _) => Ok(TaskGraphPropertyValue::Number(value)),
        Token::SingleQuotedString(value) => Ok(TaskGraphPropertyValue::Word {
            value,
            quote: TaskGraphQuote::Single,
        }),
        Token::Word(word) => Ok(TaskGraphPropertyValue::Word {
            value: word.value,
            quote: if word.quote_style.is_some() {
                TaskGraphQuote::Double
            } else {
                TaskGraphQuote::Bare
            },
        }),
        _ => parser.expected("property value", token),
    }
}

// Peeks ahead to identify tokens that are expected after
// a LIMIT/FETCH keyword.
fn peek_for_limit_options(parser: &Parser) -> bool {
    match &parser.peek_token_ref().token {
        Token::Number(_, _) | Token::Placeholder(_) | Token::Colon => true,
        Token::SingleQuotedString(val) if val.is_empty() => true,
        Token::DollarQuotedString(DollarQuotedString { value, .. }) if value.is_empty() => true,
        Token::Word(w) if w.keyword == Keyword::NULL => true,
        _ => false,
    }
}

/// Parse a Snowflake `PUT <source> <stage> [ options ]` statement. The caller
/// is expected to have already consumed `PUT`.
///
/// See <https://docs.snowflake.com/en/sql-reference/sql/put>.
fn parse_put(parser: &mut Parser) -> Result<Statement, ParserError> {
    let source = parser.parse_literal_string()?;
    let stage = parse_snowflake_stage_name(parser)?;
    let options = parser.parse_key_value_options(false, &[], false)?;
    Ok(Statement::Put {
        source,
        stage,
        options,
    })
}

fn parse_file_staging_command(kw: Keyword, parser: &mut Parser) -> Result<Statement, ParserError> {
    let (stage, reference_path) = if matches!(kw, Keyword::LIST | Keyword::LS)
        && parser.peek_token().token == Token::AtSign
        && matches!(parser.peek_nth_token(1).token, Token::Word(ref word)
            if word.quote_style.is_none() && word.value.eq_ignore_ascii_case("REFERENCE"))
        && parser.peek_nth_token(2).token == Token::LParen
    {
        parser.next_token();
        let reference = parser.parse_relation_name(false)?;
        let path = if parser.peek_token_no_skip().token == Token::Div {
            parse_stage_name_identifier(parser)?.value
        } else {
            String::new()
        };
        (reference, Some(path))
    } else {
        (parse_snowflake_stage_name(parser)?, None)
    };
    let pattern = if parser.parse_keyword(Keyword::PATTERN) {
        parser.expect_token(&Token::Eq)?;
        // `PATTERN = NULL` is accepted and means "no filter", so it carries no
        // string here — distinct from a literal-string pattern.
        if parser.parse_keyword(Keyword::NULL) {
            None
        } else {
            Some(parser.parse_literal_string()?)
        }
    } else {
        None
    };

    let command = FileStagingCommand {
        stage,
        reference_path,
        pattern,
    };
    match kw {
        Keyword::LIST | Keyword::LS => Ok(Statement::List(command)),
        Keyword::REMOVE | Keyword::RM => Ok(Statement::Remove(command)),
        _ => Err(ParserError::ParserError(
            "unexpected stage command, expecting LIST, LS, REMOVE or RM".to_string(),
        )),
    }
}

/// Parse snowflake alter dynamic table.
/// <https://docs.snowflake.com/en/sql-reference/sql/alter-dynamic-table>
fn parse_alter_dynamic_table(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    // Use parse_object_name(true) to support IDENTIFIER() function
    let table_name = parser.parse_object_name(true)?;
    let mut additional_names = Vec::new();
    while parser.consume_token(&Token::Comma) {
        additional_names.push(parser.parse_object_name(true)?);
    }

    let operations = if parser.peek_keyword(Keyword::ALTER) || parser.peek_keyword(Keyword::MODIFY)
    {
        parse_alter_dynamic_table_columns(parser)?
    } else {
        let operation = if parser
            .peek_one_of_keywords(&[Keyword::ADD, Keyword::DROP])
            .is_some()
            && parser.peek_nth_token(1).token == Token::make_keyword("VALUE")
        {
            parser.parse_tag_value_assignment()?
        } else if parser.parse_keyword(Keyword::REFRESH) {
            AlterTableOperation::Refresh { subpath: None }
        } else if parser.parse_keyword(Keyword::SUSPEND) {
            AlterTableOperation::Suspend
        } else if parser.parse_keyword(Keyword::RESUME) {
            AlterTableOperation::Resume
        } else if parser.parse_keyword(Keyword::RENAME) {
            parser.expect_keyword_is(Keyword::TO)?;
            let new_name = parser.parse_object_name(false)?;
            AlterTableOperation::RenameTable {
                table_name: RenameTableNameKind::To(new_name),
            }
        } else if parser.parse_keyword(Keyword::SWAP) {
            parser.expect_keyword_is(Keyword::WITH)?;
            AlterTableOperation::SwapWith {
                table_name: parser.parse_object_name(false)?,
            }
        } else if parser.parse_keywords(&[Keyword::CLUSTER, Keyword::BY]) {
            parser.expect_token(&Token::LParen)?;
            let exprs = parser.parse_comma_separated(|p| p.parse_expr())?;
            parser.expect_token(&Token::RParen)?;
            AlterTableOperation::ClusterBy { exprs }
        } else if parser.parse_keywords(&[Keyword::DROP, Keyword::CLUSTERING, Keyword::KEY]) {
            AlterTableOperation::DropClusteringKey
        } else if parser.parse_keywords(&[
            Keyword::ADD,
            Keyword::STORAGE,
            Keyword::LIFECYCLE,
            Keyword::POLICY,
        ]) {
            if parser.peek_keyword(Keyword::ON) {
                return parser
                    .expected_ref("storage lifecycle policy name", parser.peek_token_ref());
            }
            let policy_name = parser.parse_object_name(false)?;
            let policy_name_quoted = policy_name
                .0
                .last()
                .and_then(ObjectNamePart::as_ident)
                .is_some_and(|ident| ident.quote_style.is_some());
            parser.expect_keyword_is(Keyword::ON)?;
            parser.expect_token(&Token::LParen)?;
            let mut columns = vec![parser.parse_identifier()?];
            while parser.peek_token_ref().token == Token::Comma {
                let comma = parser.next_token();
                if parser.peek_token_ref().token == Token::RParen {
                    return parser.expected("column name", comma);
                }
                columns.push(parser.parse_identifier()?);
            }
            parser.expect_token(&Token::RParen)?;
            AlterTableOperation::AddStorageLifecyclePolicy {
                policy_name,
                policy_name_quoted,
                columns,
            }
        } else if parser.parse_keywords(&[
            Keyword::DROP,
            Keyword::STORAGE,
            Keyword::LIFECYCLE,
            Keyword::POLICY,
        ]) {
            AlterTableOperation::DropStorageLifecyclePolicy
        } else if parser.parse_keyword(Keyword::SET) {
            AlterTableOperation::SetOptionsParens {
                options: parse_alter_dynamic_table_properties(parser, false)?
                    .into_iter()
                    .map(|(key, value)| SqlOption::KeyValue { key, value })
                    .collect(),
            }
        } else if parser.parse_keyword(Keyword::UNSET) {
            AlterTableOperation::ResetOptions {
                options: parse_alter_dynamic_table_properties(parser, true)?
                    .into_iter()
                    .map(|(key, _)| key)
                    .collect(),
            }
        } else {
            return parser.expected_ref(
                "REFRESH, SUSPEND, RESUME, RENAME, SWAP, SET, UNSET, CLUSTER BY, \
                 DROP CLUSTERING KEY, or a STORAGE LIFECYCLE POLICY action after ALTER DYNAMIC TABLE",
                parser.peek_token_ref(),
            );
        };
        vec![operation]
    };

    let copy_session = if matches!(operations.as_slice(), [AlterTableOperation::Refresh { .. }])
        && parser.parse_keyword(Keyword::COPY)
    {
        parser.expect_keyword_is(Keyword::SESSION)?;
        true
    } else {
        false
    };
    let end_token = if parser.peek_token_ref().token == Token::SemiColon {
        parser.peek_token_ref().clone()
    } else {
        parser.get_current_token().clone()
    };

    Ok(Statement::AlterTable(AlterTable {
        name: table_name,
        additional_names,
        if_exists,
        only: false,
        operations,
        location: None,
        on_cluster: None,
        table_type: Some(AlterTableType::Dynamic),
        copy_session,
        end_token: AttachedToken(end_token),
    }))
}

fn parse_alter_dynamic_table_columns(
    parser: &mut Parser,
) -> Result<Vec<AlterTableOperation>, ParserError> {
    let _ = parser.next_token(); // ALTER | MODIFY
    let parenthesized = parser.consume_token(&Token::LParen);
    let mut operations = Vec::new();
    loop {
        let _ = parser.parse_keyword(Keyword::COLUMN);
        let column_name = parser.parse_identifier()?;
        let op = if parser.parse_keyword(Keyword::COMMENT) {
            let token = parser.next_token();
            let comment = match token.token {
                Token::SingleQuotedString(value) => value,
                Token::DollarQuotedString(value) => value.value,
                _ => return parser.expected("string literal", token),
            };
            AlterColumnOperation::Comment { comment }
        } else if parser.parse_keywords(&[Keyword::UNSET, Keyword::COMMENT]) {
            AlterColumnOperation::UnsetComment
        } else if parser.parse_keywords(&[Keyword::SET, Keyword::PROJECTION, Keyword::POLICY]) {
            AlterColumnOperation::SetProjectionPolicy {
                policy_name: parser.parse_object_name(false)?,
                force: parser.parse_keyword(Keyword::FORCE),
            }
        } else if parser.parse_keywords(&[Keyword::UNSET, Keyword::PROJECTION, Keyword::POLICY]) {
            AlterColumnOperation::UnsetProjectionPolicy
        } else {
            return parser.expected_ref(
                "COMMENT, UNSET COMMENT, SET PROJECTION POLICY or UNSET PROJECTION POLICY after column name",
                parser.peek_token_ref(),
            );
        };
        operations.push(AlterTableOperation::AlterColumn { column_name, op });
        if !parser.consume_token(&Token::Comma) {
            break;
        }
    }
    if parenthesized {
        parser.expect_token(&Token::RParen)?;
    }
    Ok(operations)
}

/// Whether the tokens `parser` consumed since `start` contain a subquery.
///
/// A token scan rather than an AST walk, so it does not need the `visitor`
/// feature: every subquery form (`IN (...)`, `EXISTS (...)`, a scalar
/// `(...)`) opens with an unquoted `SELECT` or `VALUES`, and neither keyword
/// can appear unquoted anywhere else in an expression.
fn consumed_subquery(parser: &Parser, start: usize) -> bool {
    (start..parser.index()).any(|i| {
        matches!(
            &parser.token_at(i).token,
            Token::Word(w) if w.quote_style.is_none()
                && matches!(w.keyword, Keyword::SELECT | Keyword::VALUES)
        )
    })
}

/// Parse the property list of `ALTER DYNAMIC TABLE … SET/UNSET`. Properties are
/// space- or comma-separated. Each becomes an [`SqlOption::KeyValue`] whose
/// value is a string literal — including identifier values (`WAREHOUSE = wh`)
/// and keyword values (`TARGET_LAG = DOWNSTREAM`) — so the identifier
/// canonicalizer never rewrites the user's casing (SHOW echoes it verbatim).
/// `UNSET <prop>` is encoded as `<prop> = NULL`.
fn parse_alter_dynamic_table_properties(
    parser: &mut Parser,
    unset: bool,
) -> Result<Vec<(ObjectName, Expr)>, ParserError> {
    let mut options = vec![parse_alter_dynamic_table_property(parser, unset)?];
    loop {
        let _ = parser.consume_token(&Token::Comma);
        if matches!(parser.peek_token().token, Token::EOF | Token::SemiColon) {
            break;
        }
        options.push(parse_alter_dynamic_table_property(parser, unset)?);
    }
    Ok(options)
}

/// Parse one `ALTER DYNAMIC TABLE … SET/UNSET` property.
fn parse_alter_dynamic_table_property(
    parser: &mut Parser,
    unset: bool,
) -> Result<(ObjectName, Expr), ParserError> {
    let key_token = parser.next_token();
    let key = match &key_token.token {
        Token::Word(w) if w.quote_style.is_none() => w.value.to_uppercase(),
        _ => return parser.expected("a dynamic table property name", key_token),
    };

    if matches!(key.as_str(), "FROZEN" | "IMMUTABLE") {
        // Cloud snapshot query-result-4 in test_dynamic_table_frozen_round_trip.snapshot.json
        // shows that bare UNSET IMMUTABLE succeeds, unlike bare UNSET FROZEN.
        let bare_immutable_unset = unset
            && key == "IMMUTABLE"
            && matches!(parser.peek_token().token, Token::EOF | Token::SemiColon);
        if !bare_immutable_unset {
            parser.expect_keyword_is(Keyword::WHERE)?;
        }
        let value = if unset {
            Value::Null
        } else {
            parser.expect_token(&Token::LParen)?;
            let predicate_start = parser.index();
            let predicate = parser.parse_expr()?;
            parser.expect_token(&Token::RParen)?;
            if consumed_subquery(parser, predicate_start) {
                return Err(ParserError::ParserError(
                    "FROZEN WHERE clauses cannot contain subqueries".to_string(),
                ));
            }
            Value::SingleQuotedString(predicate.to_string())
        };
        return Ok((Ident::new("IMMUTABLE_WHERE").into(), Expr::Value(value.into())));
    }

    if unset {
        if key == "DCM"
            && matches!(
                &parser.peek_token().token,
                Token::Word(word) if word.quote_style.is_none() && word.value.eq_ignore_ascii_case("PROJECT")
            )
            && matches!(
                parser.peek_nth_token_ref(1).token,
                Token::EOF | Token::SemiColon
            )
        {
            let _ = parser.next_token();
            return Ok((Ident::new("DCM_PROJECT").into(), Expr::Value(Value::Null.into())));
        }
        if !matches!(
            key.as_str(),
            "COMMENT"
                | "DCM"
                | "INITIALIZATION_WAREHOUSE"
                | "SCHEDULER"
                | "DATA_RETENTION_TIME_IN_DAYS"
                | "MAX_DATA_EXTENSION_TIME_IN_DAYS"
                | "DEFAULT_DDL_COLLATION"
                | "LOG_LEVEL"
        ) {
            return parser.expected(
                "COMMENT, DCM PROJECT, INITIALIZATION_WAREHOUSE, SCHEDULER, FROZEN WHERE, or IMMUTABLE WHERE after UNSET",
                key_token,
            );
        }
        return Ok((Ident::new(key).into(), Expr::Value(Value::Null.into())));
    }

    if !matches!(
        key.as_str(),
        "TARGET_LAG"
            | "WAREHOUSE"
            | "INITIALIZATION_WAREHOUSE"
            | "COMMENT"
            | "SCHEDULER"
            | "DATA_RETENTION_TIME_IN_DAYS"
            | "MAX_DATA_EXTENSION_TIME_IN_DAYS"
            | "DEFAULT_DDL_COLLATION"
            | "LOG_LEVEL"
    ) {
        return parser.expected("a dynamic table property name", key_token);
    }
    parser.expect_token(&Token::Eq)?;
    let value_token = parser.next_token();
    let value = match &value_token.token {
        Token::Minus => {
            if !matches!(parser.peek_token().token, Token::Number(..)) {
                return parser.expected("a numeric property value", parser.peek_token());
            }
            parser.prev_token();
            Expr::Value(parser.parse_signed_option_value()?)
        }
        Token::SingleQuotedString(s) => Expr::Value(Value::SingleQuotedString(s.clone()).into()),
        Token::Number(..) => {
            parser.prev_token();
            Expr::Value(parser.parse_number_value()?)
        }
        Token::Word(w) if w.quote_style.is_none() && w.keyword == Keyword::TRUE => {
            Expr::Value(Value::Boolean(true).into())
        }
        Token::Word(w) if w.quote_style.is_none() && w.keyword == Keyword::FALSE => {
            Expr::Value(Value::Boolean(false).into())
        }
        Token::Word(w) if w.quote_style.is_none() && w.keyword == Keyword::NULL => {
            Expr::Value(Value::Null.into())
        }
        // WAREHOUSE / INITIALIZATION_WAREHOUSE keep the user's verbatim
        // spelling; other keyword values (bare DOWNSTREAM) are uppercased.
        Token::Word(w)
            if w.quote_style.is_none()
                && key != "WAREHOUSE"
                && key != "INITIALIZATION_WAREHOUSE" =>
        {
            Expr::Value(Value::SingleQuotedString(w.value.to_uppercase()).into())
        }
        Token::Word(w) if w.quote_style.is_none() => {
            Expr::Value(Value::SingleQuotedString(w.value.clone()).into())
        }
        _ => return parser.expected("a property value", value_token),
    };
    Ok((Ident::new(key).into(), value))
}

/// Parse Snowflake scripting `FETCH <cursor> INTO <var> [, <var> ...]`.
///
/// The caller has verified the next keyword is `FETCH` and runs this via
/// `maybe_parse`, so a non-scripting `FETCH` simply errors out and rewinds.
fn parse_fetch_into(parser: &mut Parser) -> Result<Statement, ParserError> {
    parser.expect_keyword(Keyword::FETCH)?;
    let cursor = parser.parse_identifier()?;
    parser.expect_keyword(Keyword::INTO)?;
    let into = parser.parse_scripting_into_targets()?;
    Ok(Statement::FetchInto { cursor, into })
}

/// Parse `ALTER PROCEDURE [IF EXISTS] <name> ( [<arg_type> [, ...]] )
/// { RENAME TO ... | SET COMMENT = ... | UNSET COMMENT | EXECUTE AS CALLER|OWNER }`.
///
/// The `ALTER PROCEDURE` keywords are already consumed by the caller.
fn parse_alter_procedure(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;

    parser.expect_token(&Token::LParen)?;
    let args = if parser.peek_token_ref().token == Token::RParen {
        vec![]
    } else {
        parser.parse_comma_separated(Parser::parse_data_type)?
    };
    parser.expect_token(&Token::RParen)?;

    let operation = if parser.parse_keywords(&[Keyword::RENAME, Keyword::TO]) {
        AlterProcedureOperation::RenameTo {
            new_name: parser.parse_object_name(false)?,
        }
    } else if parser.parse_keywords(&[Keyword::EXECUTE, Keyword::AS]) {
        let execute_as = if parser.parse_keyword(Keyword::CALLER) {
            ProcedureExecuteAs::Caller
        } else if parser.parse_keyword(Keyword::RESTRICTED) {
            parser.expect_keyword_is(Keyword::CALLER)?;
            ProcedureExecuteAs::RestrictedCaller
        } else {
            parser.expect_keyword_is(Keyword::OWNER)?;
            ProcedureExecuteAs::Owner
        };
        AlterProcedureOperation::ExecuteAs(execute_as)
    } else if parser.parse_keyword(Keyword::SET) {
        let mut parameters = Vec::new();
        loop {
            let key = parser.parse_identifier()?;
            parser.expect_token(&Token::Eq)?;
            parameters.push(SqlOption::KeyValue {
                key: key.into(),
                value: parser.parse_expr()?,
            });
            if !parser.consume_token(&Token::Comma)
                && !matches!(&parser.peek_token_ref().token, Token::Word(word)
                    if word.quote_style.is_none() && matches!(word.value.to_uppercase().as_str(), "LOG_LEVEL" | "TRACE_LEVEL" | "AUTO_EVENT_LOGGING" | "COMMENT"))
            {
                break;
            }
        }
        match parameters.as_slice() {
            [SqlOption::KeyValue { key, value }] if matches!(key.0.as_slice(), [crate::ast::ObjectNamePart::Identifier(ident)] if ident.value.eq_ignore_ascii_case("COMMENT")) => {
                AlterProcedureOperation::SetComment {
                    comment: value.clone(),
                }
            }
            _ => AlterProcedureOperation::SetParameters { parameters },
        }
    } else if parser.parse_keyword(Keyword::UNSET) {
        let parameters = parser.parse_comma_separated(Parser::parse_identifier)?;
        if matches!(parameters.as_slice(), [key] if key.value.eq_ignore_ascii_case("COMMENT")) {
            AlterProcedureOperation::UnsetComment
        } else {
            AlterProcedureOperation::UnsetParameters { parameters }
        }
    } else {
        return parser.expected_ref(
            "RENAME TO, SET COMMENT, UNSET COMMENT, or EXECUTE AS after ALTER PROCEDURE",
            parser.peek_token_ref(),
        );
    };

    Ok(Statement::AlterProcedure(AlterProcedure {
        if_exists,
        name,
        args,
        operation,
    }))
}

/// Parse Snowflake anonymous procedure:
/// `WITH <name> AS PROCEDURE (<args>) RETURNS <type> LANGUAGE <lang>
/// [EXECUTE AS ...] AS <body> CALL <name>(<args>)`.
///
/// The caller runs this via `maybe_parse`, so an ordinary CTE fails the
/// `AS PROCEDURE` probe and rewinds.
fn parse_with_procedure(parser: &mut Parser) -> Result<Statement, ParserError> {
    parser.expect_keyword(Keyword::WITH)?;
    let name = parser.parse_identifier()?;
    parser.expect_keyword_is(Keyword::AS)?;
    parser.expect_keyword_is(Keyword::PROCEDURE)?;

    let params = parser.parse_optional_procedure_parameters()?;

    let returns = if parser.parse_keyword(Keyword::RETURNS) {
        Some(parser.parse_data_type()?)
    } else {
        None
    };
    // Snowflake allows a `NOT NULL` return-type annotation; drop it.
    let _ = parser.parse_keywords(&[Keyword::NOT, Keyword::NULL]);

    let language = if parser.parse_keyword(Keyword::LANGUAGE) {
        Some(parser.parse_identifier()?)
    } else {
        None
    };

    let execute_as = if parser.parse_keyword(Keyword::EXECUTE) {
        parser.expect_keyword_is(Keyword::AS)?;
        if parser.parse_keyword(Keyword::CALLER) {
            Some(ProcedureExecuteAs::Caller)
        } else if parser.parse_keyword(Keyword::RESTRICTED) {
            parser.expect_keyword_is(Keyword::CALLER)?;
            Some(ProcedureExecuteAs::RestrictedCaller)
        } else {
            parser.expect_keyword_is(Keyword::OWNER)?;
            Some(ProcedureExecuteAs::Owner)
        }
    } else {
        None
    };

    parser.expect_keyword_is(Keyword::AS)?;
    let body = parser.parse_procedure_body()?;

    parser.expect_keyword(Keyword::CALL)?;
    let call = Box::new(parser.parse_call()?);

    Ok(Statement::WithProcedure {
        name,
        params,
        returns,
        language,
        execute_as,
        body,
        call,
    })
}

/// Parse snowflake alter materialized view.
/// <https://docs.snowflake.com/en/sql-reference/sql/alter-materialized-view>
///
/// The operation is tagged [`AlterTableType::MaterializedView`] so the emulator
/// can route it to the view machinery.
fn parse_alter_materialized_view(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(true)?;

    let operation = if parser.parse_keyword(Keyword::RENAME) {
        parser.expect_keyword_is(Keyword::TO)?;
        let new_name = parser.parse_object_name(false)?;
        AlterTableOperation::RenameTable {
            table_name: RenameTableNameKind::To(new_name),
        }
    } else if parser.parse_keywords(&[Keyword::CLUSTER, Keyword::BY]) {
        parser.expect_token(&Token::LParen)?;
        let exprs = parser.parse_comma_separated(|p| p.parse_expr())?;
        parser.expect_token(&Token::RParen)?;
        AlterTableOperation::ClusterBy { exprs }
    } else if parser.parse_keywords(&[Keyword::DROP, Keyword::CLUSTERING, Keyword::KEY]) {
        AlterTableOperation::DropClusteringKey
    } else if parser.parse_keyword(Keyword::SUSPEND) {
        if parser.parse_keyword(Keyword::RECLUSTER) {
            AlterTableOperation::SuspendRecluster
        } else {
            AlterTableOperation::Suspend
        }
    } else if parser.parse_keyword(Keyword::RESUME) {
        if parser.parse_keyword(Keyword::RECLUSTER) {
            AlterTableOperation::ResumeRecluster
        } else {
            AlterTableOperation::Resume
        }
    } else if parser.parse_keyword(Keyword::SET) {
        AlterTableOperation::SetOptionsParens {
            options: parse_alter_materialized_view_properties(parser, false)?,
        }
    } else if parser.parse_keyword(Keyword::UNSET) {
        AlterTableOperation::SetOptionsParens {
            options: parse_alter_materialized_view_properties(parser, true)?,
        }
    } else {
        return parser.expected_ref(
            "RENAME, CLUSTER BY, DROP CLUSTERING KEY, SUSPEND, RESUME, SET, \
             or UNSET after ALTER MATERIALIZED VIEW",
            parser.peek_token_ref(),
        );
    };

    let end_token = if parser.peek_token_ref().token == Token::SemiColon {
        parser.peek_token_ref().clone()
    } else {
        parser.get_current_token().clone()
    };

    Ok(Statement::AlterTable(AlterTable {
        name,
        additional_names: vec![],
        if_exists,
        only: false,
        operations: vec![operation],
        location: None,
        on_cluster: None,
        table_type: Some(AlterTableType::MaterializedView),
        copy_session: false,
        end_token: AttachedToken(end_token),
    }))
}

/// Parse the comma-separated property list of `ALTER MATERIALIZED VIEW …
/// SET/UNSET { SECURE | COMMENT | CONTACT | DATA_METRIC_SCHEDULE }`. The list is
/// only preserved for round-tripping; the emulator treats every property as a
/// no-op.
fn parse_alter_materialized_view_properties(
    parser: &mut Parser,
    unset: bool,
) -> Result<Vec<SqlOption>, ParserError> {
    let mut options = vec![parse_alter_materialized_view_property(parser, unset)?];
    while parser.consume_token(&Token::Comma) {
        options.push(parse_alter_materialized_view_property(parser, unset)?);
    }
    Ok(options)
}

/// Parse one `SET`/`UNSET` property. `SECURE` is a bare flag; `CONTACT` takes a
/// `purpose[= contact]` pair; everything else takes `= <value>` on SET.
fn parse_alter_materialized_view_property(
    parser: &mut Parser,
    unset: bool,
) -> Result<SqlOption, ParserError> {
    let key_token = parser.next_token();
    let key = match &key_token.token {
        Token::Word(w) => w.value.to_uppercase(),
        _ => return parser.expected("a materialized view property name", key_token),
    };

    if unset {
        if key == "CONTACT" {
            parser.parse_identifier()?;
        }
        return Ok(SqlOption::Ident(Ident::new(key).into()));
    }
    let value = if key == "SECURE" {
        Expr::Value(Value::Boolean(true).into())
    } else if key == "CONTACT" {
        let purpose = parser.parse_identifier()?;
        parser.expect_token(&Token::Eq)?;
        let contact = parser.parse_object_name(false)?;
        Expr::Value(Value::SingleQuotedString(format!("{}={contact}", purpose.value)).into())
    } else {
        parser.expect_token(&Token::Eq)?;
        parser.parse_expr()?
    };

    Ok(SqlOption::KeyValue {
        key: Ident::new(key).into(),
        value,
    })
}

/// Parse snowflake alter external table.
/// <https://docs.snowflake.com/en/sql-reference/sql/alter-external-table>
fn parse_alter_external_table(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let table_name = parser.parse_object_name(true)?;

    let operation = if parser.parse_keyword(Keyword::REFRESH) {
        // Optional subpath for refreshing specific partitions
        let subpath = match parser.peek_token().token {
            Token::SingleQuotedString(s) => {
                parser.next_token();
                Some(s)
            }
            _ => None,
        };
        AlterTableOperation::Refresh { subpath }
    } else if parser.parse_keywords(&[Keyword::ADD, Keyword::FILES]) {
        AlterTableOperation::AddFiles {
            files: parse_external_table_file_list(parser)?,
        }
    } else if parser.parse_keywords(&[Keyword::REMOVE, Keyword::FILES]) {
        AlterTableOperation::RemoveFiles {
            files: parse_external_table_file_list(parser)?,
        }
    } else if parser.parse_keywords(&[Keyword::RENAME, Keyword::TO]) {
        AlterTableOperation::RenameTable {
            table_name: RenameTableNameKind::To(parser.parse_object_name(false)?),
        }
    } else if parser.parse_keywords(&[Keyword::ADD, Keyword::PARTITION]) {
        parser.expect_token(&Token::LParen)?;
        let mut partitions = Vec::new();
        loop {
            let column = parser.parse_identifier()?;
            parser.expect_token(&Token::Eq)?;
            let value = if parser.parse_keyword(Keyword::NULL) {
                None
            } else {
                Some(parser.parse_literal_string()?)
            };
            partitions.push(ExternalTablePartitionColumn { column, value });
            if !parser.consume_token(&Token::Comma) {
                break;
            }
        }
        parser.expect_token(&Token::RParen)?;
        parser.expect_keyword_is(Keyword::LOCATION)?;
        let location = parser.parse_literal_string()?;
        AlterTableOperation::AddExternalPartition {
            partitions,
            location,
        }
    } else if parser.parse_keywords(&[Keyword::DROP, Keyword::PARTITION]) {
        parser.expect_keyword_is(Keyword::LOCATION)?;
        let location = parser.parse_literal_string()?;
        AlterTableOperation::DropExternalPartition { location }
    } else if parser.parse_keywords(&[Keyword::SET, Keyword::AUTO_REFRESH]) {
        let value = loop {
            let _ = parser.consume_token(&Token::Eq);
            let value_token = parser.peek_token().clone();
            let value = parser.parse_expr()?;
            if parser.consume_token(&Token::Comma) {
                parser.expect_keyword_is(Keyword::AUTO_REFRESH)?;
                continue;
            }
            if parser.parse_keyword(Keyword::AUTO_REFRESH) {
                continue;
            }
            match value {
                Expr::Value(ValueWithSpan {
                    value: Value::Boolean(value),
                    ..
                }) => break value,
                _ => return parser.expected("TRUE or FALSE", value_token),
            }
        };
        AlterTableOperation::SetAutoRefresh { value }
    } else {
        return parser.expected_ref(
            "REFRESH, ADD FILES, REMOVE FILES, RENAME TO, ADD/DROP PARTITION or SET AUTO_REFRESH after ALTER EXTERNAL TABLE",
            parser.peek_token_ref(),
        );
    };

    let end_token = if parser.peek_token_ref().token == Token::SemiColon {
        parser.peek_token_ref().clone()
    } else {
        parser.get_current_token().clone()
    };

    Ok(Statement::AlterTable(AlterTable {
        name: table_name,
        additional_names: vec![],
        if_exists,
        only: false,
        operations: vec![operation],
        location: None,
        on_cluster: None,
        table_type: Some(AlterTableType::External),
        copy_session: false,
        end_token: AttachedToken(end_token),
    }))
}

/// Parse `CREATE [OR REPLACE] [SECURE] EXTERNAL FUNCTION` after its keywords.
fn parse_create_external_function(
    or_replace: bool,
    or_alter: bool,
    secure: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    parser.expect_token(&Token::LParen)?;
    let args = if parser.consume_token(&Token::RParen) {
        Vec::new()
    } else {
        let args = parser.parse_comma_separated(Parser::parse_function_arg)?;
        parser.expect_token(&Token::RParen)?;
        args
    };

    parser.expect_keyword(Keyword::RETURNS)?;
    let return_type = Some(FunctionReturnType::DataType(parser.parse_data_type()?));
    let return_not_null = parser.parse_keywords(&[Keyword::NOT, Keyword::NULL]);
    if !return_not_null {
        let _ = parser.parse_keyword(Keyword::NULL);
    }

    let called_on_null =
        if parser.parse_keywords(&[Keyword::CALLED, Keyword::ON, Keyword::NULL, Keyword::INPUT]) {
            Some(FunctionCalledOnNull::CalledOnNullInput)
        } else if parser.parse_keywords(&[
            Keyword::RETURNS,
            Keyword::NULL,
            Keyword::ON,
            Keyword::NULL,
            Keyword::INPUT,
        ]) {
            Some(FunctionCalledOnNull::ReturnsNullOnNullInput)
        } else if parser.parse_keyword(Keyword::STRICT) {
            Some(FunctionCalledOnNull::Strict)
        } else {
            None
        };

    let behavior = if parser.parse_keyword(Keyword::VOLATILE) {
        Some(FunctionBehavior::Volatile)
    } else if parser.parse_keyword(Keyword::IMMUTABLE) {
        Some(FunctionBehavior::Immutable)
    } else {
        None
    };

    let options = if consume_external_function_property(parser, "COMMENT") {
        parser.expect_token(&Token::Eq)?;
        let comment = parse_single_quoted_string(parser)?;
        Some(vec![SqlOption::KeyValue {
            key: Ident::new("COMMENT").into(),
            value: Expr::Value(comment),
        }])
    } else {
        None
    };

    expect_external_function_property(parser, "API_INTEGRATION")?;
    parser.expect_token(&Token::Eq)?;
    let api_integration = parser.parse_relation_name(false)?;

    let headers = if consume_external_function_property(parser, "HEADERS") {
        parser.expect_token(&Token::Eq)?;
        parser.expect_token(&Token::LParen)?;
        let headers = parser.parse_comma_separated0(
            |parser| {
                let name = parse_single_quoted_string(parser)?;
                parser.expect_token(&Token::Eq)?;
                let value = parse_single_quoted_string(parser)?;
                Ok(ExternalFunctionHeader { name, value })
            },
            Token::RParen,
        )?;
        parser.expect_token(&Token::RParen)?;
        Some(headers)
    } else {
        None
    };

    let context_headers = if consume_external_function_property(parser, "CONTEXT_HEADERS") {
        parser.expect_token(&Token::Eq)?;
        parser.expect_token(&Token::LParen)?;
        let headers = parser.parse_comma_separated0(Parser::parse_identifier, Token::RParen)?;
        parser.expect_token(&Token::RParen)?;
        Some(headers)
    } else {
        None
    };

    let max_batch_rows = if consume_external_function_property(parser, "MAX_BATCH_ROWS") {
        parser.expect_token(&Token::Eq)?;
        Some(parser.parse_literal_uint()?)
    } else {
        None
    };

    let compression = if consume_external_function_property(parser, "COMPRESSION") {
        parser.expect_token(&Token::Eq)?;
        Some(parse_external_function_compression(parser)?)
    } else {
        None
    };

    let request_translator = if consume_external_function_property(parser, "REQUEST_TRANSLATOR") {
        parser.expect_token(&Token::Eq)?;
        Some(parser.parse_object_name(false)?)
    } else {
        None
    };
    let response_translator = if consume_external_function_property(parser, "RESPONSE_TRANSLATOR") {
        parser.expect_token(&Token::Eq)?;
        Some(parser.parse_object_name(false)?)
    } else {
        None
    };

    let compression =
        if compression.is_none() && consume_external_function_property(parser, "COMPRESSION") {
            parser.expect_token(&Token::Eq)?;
            Some(parse_external_function_compression(parser)?)
        } else {
            compression
        };

    parser.expect_keyword(Keyword::AS)?;
    let url = parse_single_quoted_string(parser)?;

    Ok(CreateFunction {
        ai_function: false,
        ai_function_source: None,
        data_metric: false,
        or_alter,
        or_replace,
        temporary: false,
        secure,
        if_not_exists: false,
        name,
        args: Some(args),
        return_type,
        function_body: Some(CreateFunctionBody::AsBeforeOptions {
            body: Expr::Value(url),
            link_symbol: None,
        }),
        behavior,
        called_on_null,
        parallel: None,
        security: None,
        leakproof: None,
        window: false,
        transform_types: vec![],
        cost: None,
        rows: None,
        support: None,
        set_params: vec![],
        using: None,
        language: None,
        determinism_specifier: None,
        options,
        remote_connection: None,
        external_params: Some(ExternalFunctionParams {
            return_not_null,
            api_integration,
            headers,
            context_headers,
            max_batch_rows,
            compression,
            request_translator,
            response_translator,
        }),
    }
    .into())
}

fn consume_external_function_property(parser: &mut Parser, property: &str) -> bool {
    if matches!(
        &parser.peek_token_ref().token,
        Token::Word(word) if word.quote_style.is_none() && word.value.eq_ignore_ascii_case(property)
    ) {
        parser.next_token();
        true
    } else {
        false
    }
}

fn expect_external_function_property(
    parser: &mut Parser,
    property: &str,
) -> Result<(), ParserError> {
    if consume_external_function_property(parser, property) {
        Ok(())
    } else {
        parser.expected_ref(property, parser.peek_token_ref())
    }
}

pub(crate) fn parse_alter_iceberg_table_properties(
    parser: &mut Parser,
) -> Result<Option<AlterTableOperation>, ParserError> {
    if !matches!(
        &parser.peek_nth_token_ref(1).token,
        Token::Word(word) if word.quote_style.is_none() && word.value.eq_ignore_ascii_case("TABLE_PROPERTIES")
    ) {
        return Ok(None);
    }
    let unset = if parser.parse_keyword(Keyword::SET) {
        false
    } else if parser.parse_keyword(Keyword::UNSET) {
        true
    } else {
        return Ok(None);
    };
    parser.next_token();
    if !unset {
        parser.expect_token(&Token::Eq)?;
    }
    parser.expect_token(&Token::LParen)?;
    use crate::ast::{IcebergTableProperty, IcebergTablePropertyListDiagnostic as Diagnostic,
        IcebergTablePropertyListError};

    let empty = parser.peek_token_ref().token == Token::RParen;
    let mut diagnostic = None;
    let entries = parser.parse_comma_separated(|parser| {
        let key = parse_iceberg_property_string(parser, &mut diagnostic, |parser, token| {
            if empty {
                return Diagnostic::Empty;
            }
            let next = parser.peek_nth_token_ref(1);
            if !unset && matches!(token, Token::Word(word) if word.keyword == Keyword::NULL)
                && next.token == Token::Eq
            {
                return Diagnostic::UnexpectedEquals(next.clone().into());
            }
            let example = if unset { "UNSET TABLE_PROPERTIES ('key')" } else { "'key' = 'value'" };
            Diagnostic::InvalidLiteral(format!(
                "property name must be a single-quoted string literal, e.g. {example} -- got {token}."
            ))
        })?;
        let value = if unset {
            None
        } else {
            parser.expect_token(&Token::Eq)?;
            Some(parse_iceberg_property_string(parser, &mut diagnostic, |_, token| {
                Diagnostic::InvalidLiteral(format!(
                    "value for {} must be a single-quoted string literal, e.g. 'key' = 'value' -- got {token}.", key.value
                ))
            })?)
        };
        Ok(IcebergTableProperty { key, value })
    });
    let at_end = |parser: &Parser<'_>| {
        matches!(parser.peek_token_ref().token, Token::EOF | Token::SemiColon)
    };
    let entries = match (entries, diagnostic) {
        (Err(legacy), Some(managed)) => {
            let mut depth = 1;
            while depth > 0 {
                match parser.next_token().token {
                    Token::LParen => depth += 1,
                    Token::RParen => depth -= 1,
                    Token::EOF | Token::SemiColon => return Err(legacy),
                    _ => (),
                }
            }
            if !at_end(parser) {
                return Err(legacy);
            }
            return Ok(Some(AlterTableOperation::IcebergTableProperties {
                unset,
                entries: Vec::new(),
                list_error: Some(IcebergTablePropertyListError { legacy: legacy.to_string(), managed }),
            }));
        }
        (entries, _) => entries?,
    };
    parser.expect_token(&Token::RParen)?;
    if !at_end(parser) {
        return parser.expected_ref("end of statement", parser.peek_token_ref());
    }
    Ok(Some(AlterTableOperation::IcebergTableProperties { unset, entries, list_error: None }))
}

fn parse_iceberg_property_string(
    parser: &mut Parser,
    diagnostic: &mut Option<crate::ast::IcebergTablePropertyListDiagnostic>,
    managed_error: impl FnOnce(&Parser, &Token) -> crate::ast::IcebergTablePropertyListDiagnostic,
) -> Result<ValueWithSpan, ParserError> {
    let token = parser.peek_token_ref();
    if !matches!(token.token, Token::SingleQuotedString(_)) {
        *diagnostic = Some(managed_error(parser, &token.token));
        return parser.expected_ref("single-quoted string", token);
    }
    parse_single_quoted_string(parser)
}

fn parse_single_quoted_string(parser: &mut Parser) -> Result<ValueWithSpan, ParserError> {
    let token = parser.next_token();
    match token.token {
        Token::SingleQuotedString(value) => Ok(ValueWithSpan {
            value: Value::SingleQuotedString(value),
            span: token.span,
        }),
        _ => parser.expected("single-quoted string", token),
    }
}

fn parse_external_function_compression(
    parser: &mut Parser,
) -> Result<ExternalFunctionCompression, ParserError> {
    let token = parser.next_token();
    let (value, quoted) = match &token.token {
        Token::Word(word) => (word.value.as_str(), word.quote_style.is_some()),
        Token::SingleQuotedString(value) => (value.as_str(), true),
        Token::DollarQuotedString(value) if value.tag.is_none() => (value.value.as_str(), true),
        _ => return parser.expected("compression value", token),
    };
    let compression = match value.to_ascii_uppercase().as_str() {
        "NONE" => ExternalFunctionCompression::None,
        "GZIP" => ExternalFunctionCompression::Gzip,
        "DEFLATE" => ExternalFunctionCompression::Deflate,
        "AUTO" => ExternalFunctionCompression::Auto,
        _ => return Ok(ExternalFunctionCompression::Literal(value.to_owned())),
    };
    Ok(
        if quoted || (compression == ExternalFunctionCompression::Auto && value != "AUTO") {
            ExternalFunctionCompression::Literal(value.to_owned())
        } else {
            compression
        },
    )
}

/// Parse a Snowflake `CREATE [OR REPLACE] EXTERNAL TABLE` statement. The
/// `EXTERNAL TABLE` keywords have already been consumed.
/// <https://docs.snowflake.com/en/sql-reference/sql/create-external-table>
fn parse_create_external_table(
    or_replace: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let table_name = parser.parse_object_name(false)?;
    let (columns, constraints) = parser.parse_columns()?;

    // The Hive `CREATE EXTERNAL TABLE … STORED AS … LOCATION '<path>'` form is
    // reachable under the Snowflake dialect too, and other dialects depend on
    // it. When the trailing clauses are Hive-shaped, hand off to the Hive
    // grammar rather than the Snowflake one.
    if is_hive_external_table_tail(parser) {
        return parse_hive_external_table_tail(
            parser,
            table_name,
            columns,
            constraints,
            or_replace,
            if_not_exists,
        );
    }

    let mut builder = CreateTableBuilder::new(table_name)
        .or_replace(or_replace)
        .if_not_exists(if_not_exists)
        .external(true)
        .hive_formats(None)
        .columns(columns)
        .constraints(constraints);

    // Snowflake does not fix the order of the trailing clauses, so parse them in
    // a loop until an unrecognised token (e.g. `;` or EOF) is reached.
    loop {
        if parser.parse_keywords(&[Keyword::PARTITION, Keyword::BY]) {
            let exprs = if parser.consume_token(&Token::LParen) {
                let exprs = parser.parse_comma_separated(|p| p.parse_expr())?;
                parser.expect_token(&Token::RParen)?;
                exprs
            } else {
                vec![parser.parse_expr()?]
            };
            let expr = if exprs.len() == 1 {
                exprs.into_iter().next().expect("len checked")
            } else {
                Expr::Tuple(exprs)
            };
            builder = builder.partition_by(Some(Box::new(expr)));
        } else if parser.parse_keywords(&[Keyword::WITH, Keyword::LOCATION])
            || parser.parse_keyword(Keyword::LOCATION)
        {
            let _ = parser.consume_token(&Token::Eq);
            builder = builder.location(Some(parse_external_table_location(parser)?));
        } else if parser.parse_keyword(Keyword::FILE_FORMAT) {
            parser.expect_token(&Token::Eq)?;
            // `FILE_FORMAT=(...)` is the inline / FORMAT_NAME option bag; Snowflake
            // also accepts a bare `FILE_FORMAT=<db.schema.name>` reference to a
            // named file format (the form GET_DDL renders), which is normalised to
            // a single `FORMAT_NAME` option so downstream reads treat both alike.
            let options = if parser.peek_token_ref().token == Token::LParen {
                parser.parse_key_value_options(true, &[], false)?
            } else {
                let name = parser.parse_object_name(false)?;
                KeyValueOptions {
                    options: vec![KeyValueOption {
                        option_name: "FORMAT_NAME".to_string(),
                        option_value: KeyValueOptionKind::Single(
                            Value::SingleQuotedString(name.to_string()).into(),
                        ),
                    }],
                    delimiter: KeyValueOptionsDelimiter::Space,
                }
            };
            builder = builder.stage_file_format(Some(options));
        } else if parser.parse_keyword(Keyword::PATTERN) {
            let _ = parser.consume_token(&Token::Eq);
            builder = builder.pattern(Some(parser.parse_literal_string()?));
        } else if parser.parse_keyword(Keyword::REFRESH_ON_CREATE) {
            let _ = parser.consume_token(&Token::Eq);
            builder = builder.refresh_on_create(Some(parser.parse_boolean_string()?));
        } else if parser.parse_keyword(Keyword::AUTO_REFRESH) {
            let _ = parser.consume_token(&Token::Eq);
            builder.auto_refresh = Some(parser.parse_boolean_string()?);
        } else if parser.parse_keyword(Keyword::PARTITION_TYPE) {
            let _ = parser.consume_token(&Token::Eq);
            builder = builder.partition_type(Some(parser.parse_identifier()?.value));
        } else if parser.parse_keyword(Keyword::TABLE_FORMAT) {
            let _ = parser.consume_token(&Token::Eq);
            builder = builder.table_format(Some(parser.parse_identifier()?.value));
        } else if parser.parse_keyword(Keyword::AWS_SNS_TOPIC) {
            let _ = parser.consume_token(&Token::Eq);
            builder = builder.aws_sns_topic(Some(parser.parse_literal_string()?));
        } else if parser.parse_keyword(Keyword::INTEGRATION) {
            parser.expect_token(&Token::Eq)?;
            builder.external_table_integration = Some(parser.parse_literal_string()?);
        } else if parser.parse_keywords(&[Keyword::COPY, Keyword::GRANTS]) {
            builder = builder.copy_grants(true);
        } else if parser.parse_keyword(Keyword::COMMENT) {
            parser.prev_token();
            if let Some(comment) = parser.parse_optional_inline_comment()? {
                builder = builder.comment_after_column_def(Some(comment));
            }
        } else if parser.parse_keywords(&[Keyword::WITH, Keyword::TAG])
            || parser.parse_keyword(Keyword::TAG)
        {
            parser.expect_token(&Token::LParen)?;
            let tags = parser.parse_comma_separated(Parser::parse_tag)?;
            parser.expect_token(&Token::RParen)?;
            builder = builder.with_tags(Some(tags));
        } else if parser.parse_keywords(&[Keyword::WITH, Keyword::ROW])
            || parser.parse_keyword(Keyword::ROW)
        {
            parser.expect_keywords(&[Keyword::ACCESS, Keyword::POLICY])?;
            let policy = parser.parse_object_name(false)?;
            parser.expect_keyword_is(Keyword::ON)?;
            let policy_columns = parser.parse_parenthesized(|parser| {
                parser.parse_comma_separated0(Parser::parse_identifier, Token::RParen)
            })?;
            builder =
                builder.with_row_access_policy(Some(RowAccessPolicy::new(policy, policy_columns)));
        } else {
            break;
        }
    }

    Ok(Statement::CreateTable(builder.build()))
}

/// Whether the clauses following the column list are Hive-shaped (`STORED AS`,
/// `ROW FORMAT`, `PARTITIONED BY`, `CLUSTERED BY`, `TBLPROPERTIES`, or a
/// `LOCATION '<string>'` rather than the Snowflake `LOCATION=@stage`).
fn is_hive_external_table_tail(parser: &Parser) -> bool {
    match &parser.peek_token_ref().token {
        Token::Word(w) => match w.keyword {
            Keyword::STORED
            | Keyword::ROW
            | Keyword::PARTITIONED
            | Keyword::CLUSTERED
            | Keyword::TBLPROPERTIES => true,
            Keyword::LOCATION => {
                matches!(
                    parser.peek_nth_token_ref(1).token,
                    Token::SingleQuotedString(_)
                )
            }
            _ => false,
        },
        _ => false,
    }
}

/// Build a Hive-form `CREATE EXTERNAL TABLE` from an already-parsed name and
/// column list, mirroring [`Parser::parse_create_external_table`].
fn parse_hive_external_table_tail(
    parser: &mut Parser,
    table_name: ObjectName,
    columns: Vec<crate::ast::ColumnDef>,
    constraints: Vec<crate::ast::TableConstraint>,
    or_replace: bool,
    if_not_exists: bool,
) -> Result<Statement, ParserError> {
    let hive_distribution = parser.parse_hive_distribution()?;
    let hive_formats = parser.parse_hive_formats()?;
    let file_format = hive_formats
        .as_ref()
        .and_then(|hf| hf.storage.as_ref())
        .and_then(|storage| match storage {
            crate::ast::HiveIOFormat::FileFormat { format } => Some(*format),
            crate::ast::HiveIOFormat::IOF { .. } | crate::ast::HiveIOFormat::Using { .. } => None,
        });
    let location = hive_formats.as_ref().and_then(|hf| hf.location.clone());
    let table_properties = parser.parse_options(Keyword::TBLPROPERTIES)?;
    let table_options = if table_properties.is_empty() {
        crate::ast::CreateTableOptions::None
    } else {
        crate::ast::CreateTableOptions::TableProperties(table_properties)
    };
    Ok(Statement::CreateTable(
        CreateTableBuilder::new(table_name)
            .columns(columns)
            .constraints(constraints)
            .hive_distribution(hive_distribution)
            .hive_formats(hive_formats)
            .table_options(table_options)
            .or_replace(or_replace)
            .if_not_exists(if_not_exists)
            .external(true)
            .file_format(file_format)
            .location(location)
            .build(),
    ))
}

/// Parse a Snowflake `DROP EXTERNAL TABLE` statement. The `DROP EXTERNAL TABLE`
/// keywords have already been consumed.
/// <https://docs.snowflake.com/en/sql-reference/sql/drop-external-table>
fn parse_drop_external_table(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let names = parser.parse_comma_separated(|p| p.parse_object_name(false))?;
    let cascade = parser.parse_keyword(Keyword::CASCADE);
    let restrict = !cascade && parser.parse_keyword(Keyword::RESTRICT);
    Ok(Statement::Drop {
        object_type: ObjectType::ExternalTable,
        if_exists,
        names,
        cascade,
        restrict,
        purge: false,
        nopurge: false,
        temporary: false,
        table: None,
    })
}

/// Parse the `@stage[/subpath]` reference used as an external-table `LOCATION`,
/// carrying the whole reference (including any `/` subpath) through as one
/// string.
fn parse_external_table_location(parser: &mut Parser) -> Result<String, ParserError> {
    parser.advance_token();
    parser.prev_token();
    let mut parts = Vec::new();
    loop {
        parts.push(parse_stage_name_identifier(parser)?.value);
        if !parser.consume_token(&Token::Period) {
            break;
        }
    }
    Ok(parts.join("."))
}

fn parse_row_access_compat(parser: &mut Parser) -> Option<Result<Statement, ParserError>> {
    let word_at = |offset, expected: &str| {
        matches!(&parser.peek_nth_token_ref(offset).token,
            Token::Word(word) if word.quote_style.is_none()
                && word.value.eq_ignore_ascii_case(expected))
    };
    let policy_at = |offset| {
        word_at(offset, "ROW")
            && word_at(offset + 1, "ACCESS")
            && (word_at(offset + 2, "POLICY") || word_at(offset + 2, "POLICIES"))
    };
    let grant = word_at(0, "GRANT") || word_at(0, "REVOKE") || word_at(0, "COMMENT");
    let create = word_at(0, "CREATE");
    let alter = word_at(0, "ALTER");
    if !grant && !create && !alter {
        return None;
    }
    if alter && policy_at(1) {
        let mut action = if word_at(4, "IF") { 6 } else { 4 };
        action += 1;
        while parser.peek_nth_token_ref(action).token == Token::Period {
            action += 2;
        }
        return ((word_at(action, "SET") || word_at(action, "UNSET"))
            && word_at(action + 1, "TAG"))
        .then(|| parse_feature_sql(parser).map(|sql| Statement::RowAccessPolicySql { sql }));
    }
    let mut object = 1;
    if word_at(object, "OR") {
        object += 2;
    }
    while [
        "TEMP",
        "TEMPORARY",
        "TRANSIENT",
        "SECURE",
        "MATERIALIZED",
        "DYNAMIC",
        "ICEBERG",
        "EXTERNAL",
        "HYBRID",
        "INTERACTIVE",
    ]
    .iter()
    .any(|modifier| word_at(object, modifier))
    {
        object += 1;
    }
    if !grant && !word_at(object, "TABLE") && !word_at(object, "VIEW") {
        return None;
    }
    if create && !word_at(object, "VIEW") {
        return None;
    }
    let removal_compat = word_at(object, "VIEW") || word_at(1, "DYNAMIC");
    let mut index = object + 1;
    if grant {
        index = 1;
    } else {
        if word_at(index, "IF") {
            index += if word_at(index + 1, "NOT") { 3 } else { 2 };
        }
        index += 1;
        while parser.peek_nth_token_ref(index).token == Token::Period {
            index += 2;
        }
    }
    let mut depth = 0;
    let recognized = loop {
        match parser.peek_nth_token_ref(index).token {
            Token::EOF | Token::SemiColon => break false,
            Token::LParen => depth += 1,
            Token::RParen => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            if grant && word_at(index, "ON") {
                let object = index
                    + if word_at(index + 1, "ALL") || word_at(index + 1, "FUTURE") {
                        2
                    } else {
                        1
                    };
                break policy_at(object);
            }
            if create && (word_at(index, "AS") || word_at(index, "CLONE")) {
                break false;
            }
            if (create && policy_at(index))
                || (alter
                    && (word_at(index, "ADD")
                        || word_at(index, "SET")
                        || (removal_compat && (word_at(index, "DROP") || word_at(index, "UNSET"))))
                    && (policy_at(index + 1)
                        || (word_at(index + 1, "ALL") && policy_at(index + 2))))
            {
                break true;
            }
        }
        index += 1;
    };
    recognized
        .then(|| parse_feature_sql(parser).map(|sql| Statement::RowAccessPolicySql { sql }))
}

/// Parse a parenthesised, comma-separated list of quoted staged file paths,
/// as used by `ALTER EXTERNAL TABLE … ADD/REMOVE FILES ( '<path>' [, …] )`.
fn parse_external_table_file_list(parser: &mut Parser) -> Result<Vec<String>, ParserError> {
    parser.expect_token(&Token::LParen)?;
    let mut files = Vec::new();
    loop {
        files.push(parser.parse_literal_string()?);
        if !parser.consume_token(&Token::Comma) {
            break;
        }
    }
    parser.expect_token(&Token::RParen)?;
    Ok(files)
}

/// Parse snowflake alter session.
/// <https://docs.snowflake.com/en/sql-reference/sql/alter-session>
fn parse_alter_session(parser: &mut Parser, set: bool) -> Result<Statement, ParserError> {
    let session_options = parse_session_options(parser, set)?;
    Ok(Statement::AlterSession {
        set,
        session_params: KeyValueOptions {
            options: session_options,
            delimiter: KeyValueOptionsDelimiter::Space,
        },
    })
}

/// Parse snowflake create table statement.
/// <https://docs.snowflake.com/en/sql-reference/sql/create-table>
/// <https://docs.snowflake.com/en/sql-reference/sql/create-iceberg-table>
#[expect(
    clippy::too_many_arguments,
    reason = "each flag is a `CREATE` modifier the caller parsed before `TABLE`"
)]
pub fn parse_create_table(
    or_replace: bool,
    or_alter: bool,
    global: Option<bool>,
    temporary: bool,
    scoped: bool,
    procedure_scope_keyword: bool,
    volatile: bool,
    transient: bool,
    iceberg: bool,
    dynamic: bool,
    hybrid: bool,
    interactive: bool,
    read_only: bool,
    parser: &mut Parser,
) -> Result<CreateTable, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let table_name = parser.parse_object_name(false)?;

    let mut builder = CreateTableBuilder::new(table_name)
        .or_replace(or_replace)
        .or_alter(or_alter)
        .if_not_exists(if_not_exists)
        .temporary(temporary)
        .procedure_scope(scoped, procedure_scope_keyword)
        .transient(transient)
        .volatile(volatile)
        .iceberg(iceberg)
        .global(global)
        .dynamic(dynamic)
        .hybrid(hybrid)
        .interactive(interactive)
        .hive_formats(None);
    builder.read_only = read_only;
    if !(or_replace || or_alter || temporary || scoped || volatile || iceberg || dynamic || hybrid || interactive || global.is_some())
        && parser.parse_keywords(&[Keyword::FROM, Keyword::ARCHIVE, Keyword::OF]) {
        builder.from_archive = Some(Box::new(parse_table_archive(parser)?));
        return Ok(builder.build());
    }
    let plain_dynamic = dynamic
        && !(or_replace
            || or_alter
            || global.is_some()
            || temporary
            || scoped
            || volatile
            || transient
            || iceberg
            || hybrid
            || interactive);
    let mut deferred_lag_error = None;
    let mut non_string_comment_token = None;
    let options = parse_create_table_clauses(
        parser,
        &mut builder,
        None,
        &mut non_string_comment_token,
        plain_dynamic.then_some(&mut deferred_lag_error),
    );
    if let Some(error) = deferred_lag_error {
        return Err(error);
    }
    if let (Some(token), Err(_) | Ok((true, _))) = (non_string_comment_token, &options) {
        return parser.expected("string literal", token);
    }
    options.map(|_| builder.build())
}

/// Token indices in a Snowflake CREATE TABLE header, relative to the supplied parser.
pub struct CreateTableCtasHeader {
    /// From after the target name to (but not including) the CTAS AS token.
    pub clauses: Range<usize>,
    /// Header clauses replaced by the normalized dynamic-table options, including PARTITION BY.
    pub refresh_clauses: Vec<Range<usize>>,
}

/// Parse from just after TABLE up to the grammar's CTAS AS, without parsing the query.
pub fn parse_create_table_ctas_header(
    parser: &mut Parser,
    dynamic: bool,
    interactive: bool,
    iceberg: bool,
) -> Option<CreateTableCtasHeader> {
    let _ = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let table_name = parser.parse_object_name(false).ok()?;
    let clauses_start = parser.index();
    let mut refresh_clauses = Vec::new();
    let mut builder = CreateTableBuilder::new(table_name);
    builder.dynamic = dynamic;
    builder.interactive = interactive;
    builder.iceberg = iceberg;
    let (_, query_as) = parse_create_table_clauses(
        parser,
        &mut builder,
        Some(&mut refresh_clauses),
        &mut None,
        None,
    )
    .ok()?;
    Some(CreateTableCtasHeader {
        clauses: clauses_start..query_as?,
        refresh_clauses,
    })
}

fn table_copy_kind(name: &str) -> Option<CreateTableCopyKind> {
    match name.to_ascii_uppercase().as_str() {
        "COMMENTS" => Some(CreateTableCopyKind::Comments),
        "TAGS" => Some(CreateTableCopyKind::Tags),
        "GRANTS" => Some(CreateTableCopyKind::Grants),
        _ => None,
    }
}

fn parse_table_copy_kinds(parser: &mut Parser) -> Result<Vec<CreateTableCopyKind>, ParserError> {
    let mut kinds = Vec::new();
    loop {
        let member = parser.next_token();
        match &member.token {
            Token::Word(word) if word.quote_style.is_none() => match table_copy_kind(&word.value) {
                Some(kind) => kinds.push(kind),
                None => return parser.expected("COMMENTS, TAGS or GRANTS", member),
            },
            _ => return parser.expected("COMMENTS, TAGS or GRANTS", member),
        }
        if !parser.consume_token(&Token::Comma) {
            break;
        }
    }
    parser.expect_token(&Token::RParen)?;
    Ok(kinds)
}

fn legacy_invalid_copy_value(parser: &mut Parser, template: bool) -> Option<Expr> {
    let members = parser.parse_comma_separated(Parser::parse_identifier).ok()?;
    parser.expect_token(&Token::RParen).ok()?;
    let is_member = |member: &Ident, name: &str| {
        member.quote_style.is_none() && member.value.eq_ignore_ascii_case(name)
    };
    if template
        && members.iter().any(|member| is_member(member, "COMMENTS"))
        && members.iter().any(|member| is_member(member, "NULL"))
        && members
            .iter()
            .all(|member| is_member(member, "COMMENTS") || is_member(member, "NULL"))
    {
        return Some(Expr::Value(Value::Null.into()));
    }
    if !members.iter().any(|member| is_member(member, "GRANTS")) {
        return None;
    }
    members
        .into_iter()
        .find(|member| member.quote_style.is_some() || table_copy_kind(&member.value).is_none())
        .map(|member| Expr::Value(Value::SingleQuotedString(member.value.to_ascii_uppercase()).into()))
}

fn parse_legacy_table_copy_value(
    parser: &mut Parser,
    template: bool,
) -> Result<Result<Vec<CreateTableCopyKind>, Expr>, ParserError> {
    if parser.peek_keyword(Keyword::NULL) {
        return Ok(Err(Expr::Value(parser.parse_value()?)));
    }
    parser.expect_token(&Token::LParen)?;
    if parser.consume_token(&Token::RParen) {
        return Ok(Err(Expr::Tuple(vec![])));
    }
    match parser.try_parse(parse_table_copy_kinds) {
        Ok(kinds) => Ok(Ok(kinds)),
        Err(error) => Ok(Err(legacy_invalid_copy_value(parser, template).ok_or(error)?)),
    }
}

fn parse_table_copy_atom(parser: &mut Parser) -> Result<Expr, ParserError> {
    match &parser.peek_token_ref().token {
        Token::Word(word) if !matches!(word.keyword, Keyword::NULL | Keyword::TRUE | Keyword::FALSE) => {
            Ok(Expr::Identifier(parser.parse_identifier()?))
        }
        Token::Word(_) | Token::Number(..) | Token::SingleQuotedString(_) => {
            Ok(Expr::Value(parser.parse_value()?))
        }
        _ => Err(ParserError::UnexpectedTokens(vec![parser.next_token()])),
    }
}

fn copy_list_end(parser: &mut Parser, close: &Token) -> Option<TokenWithSpan> {
    loop {
        let token = parser.next_token();
        match token.token {
            Token::EOF | Token::SemiColon => return None,
            _ if &token.token == close => return Some(token),
            _ => {}
        }
    }
}

fn parse_table_copy_value(parser: &mut Parser) -> Result<Expr, ParserError> {
    if parser.peek_token_ref().token == Token::LBracket {
        let open = parser.next_token();
        let close = copy_list_end(parser, &Token::RBracket);
        return Err(ParserError::UnexpectedTokens(
            core::iter::once(open).chain(close).collect(),
        ));
    }
    if !parser.consume_token(&Token::LParen) {
        return parse_table_copy_atom(parser);
    }
    let mut members = Vec::new();
    if parser.consume_token(&Token::RParen) {
        return Ok(Expr::Tuple(members));
    }
    if parser.peek_token_ref().token == Token::Comma {
        let comma = parser.next_token();
        let close = copy_list_end(parser, &Token::RParen);
        return Err(ParserError::UnexpectedTokens(
            core::iter::once(comma).chain(close).collect(),
        ));
    }
    loop {
        members.push(parse_table_copy_atom(parser)?);
        let separator = parser.next_token();
        match separator.token {
            Token::RParen => return Ok(Expr::Tuple(members)),
            Token::Comma => {}
            _ => {
                let close = if separator.token == Token::EOF {
                    None
                } else {
                    copy_list_end(parser, &Token::RParen)
                };
                return Err(ParserError::UnexpectedTokens(
                    [separator.clone(), separator].into_iter().chain(close).collect(),
                ));
            }
        }
    }
}

fn parse_table_archive(parser: &mut Parser) -> Result<crate::ast::TableArchive, ParserError> {
    let source = parser.parse_object_name(false)?;
    let alias = parser.parse_optional_alias(&[Keyword::WHERE])?;
    parser.expect_keyword_is(Keyword::WHERE)?;
    Ok(crate::ast::TableArchive {
        source,
        alias,
        predicate: Box::new(parser.parse_expr()?),
    })
}

fn skip_data_metric_bindings(parser: &mut Parser) -> Result<(), ParserError> {
    parser.expect_token(&Token::LParen)?;
    let mut depth = 1;
    while depth > 0 {
        let token = parser.next_token();
        match token.token {
            Token::LParen => depth += 1,
            Token::RParen => depth -= 1,
            Token::EOF | Token::SemiColon => return parser.expected(")", token),
            _ => {}
        }
    }
    Ok(())
}

fn parse_create_table_clauses(
    parser: &mut Parser,
    builder: &mut CreateTableBuilder,
    mut refresh_clauses: Option<&mut Vec<Range<usize>>>,
    non_string_comment_token: &mut Option<TokenWithSpan>,
    mut deferred_lag_error: Option<&mut Option<ParserError>>,
) -> Result<(bool, Option<usize>), ParserError> {
    let header_only = refresh_clauses.is_some();
    let copy_list_grammar = if builder.procedure_scoped || builder.read_only {
        TableCopyListGrammar::Legacy
    } else {
        parser.table_copy_list_grammar
    };
    let legacy_copy_list = copy_list_grammar != TableCopyListGrammar::Ordinary;

    // Snowflake does not enforce order of the parameters in the statement. The parser needs to
    // parse the statement in a loop.
    //
    // "CREATE TABLE x COPY GRANTS (c INT)" and "CREATE TABLE x (c INT) COPY GRANTS" are both
    // accepted by Snowflake

    let mut plain_options = vec![];
    let mut saw_copy_list = false;
    let mut saw_clone = false;
    let mut clone_source_error = None;
    let mut conflicting_source = None;
    let mut column_list = None;
    let mut duplicate_column_list = None;
    let mut bare_scheduler_enable = false;
    let mut null_max_data_extension = None;
    let mut retention_is_null = false;

    loop {
        let next_token = parser.next_token();
        let clause_start = parser.get_current_index();
        if matches!(&next_token.token, Token::Word(word) if matches!(word.keyword,
            Keyword::CLONE | Keyword::LIKE | Keyword::AS))
            && (saw_clone || builder.like.is_some() || builder.query.is_some())
        {
            conflicting_source.get_or_insert_with(|| next_token.clone());
        }
        match &next_token.token {
            Token::Word(word) => match word.keyword {
                Keyword::COPY if header_only && parser.parse_keyword(Keyword::TAGS) => {}
                Keyword::COPY if header_only && parser.consume_token(&Token::Eq) => {
                    parse_table_copy_value(parser)?;
                }
                Keyword::COPY if parser.peek_token_ref().token == Token::Eq => {
                    if builder.dynamic
                        || builder.iceberg
                        || builder.hybrid
                        || builder.interactive
                        || (legacy_copy_list && saw_copy_list)
                    {
                        return parser.expected("COPY GRANTS", next_token);
                    }
                    parser.expect_token(&Token::Eq)?;
                    let first_copy_list = !core::mem::replace(&mut saw_copy_list, true);
                    let value = if legacy_copy_list {
                        match parse_legacy_table_copy_value(
                            parser,
                            copy_list_grammar == TableCopyListGrammar::Template,
                        )? {
                            Ok(kinds) => {
                                builder.copy_metadata = kinds;
                                continue;
                            }
                            Err(value) => value,
                        }
                    } else {
                        let value = parse_table_copy_value(parser)?;
                        if first_copy_list {
                            if let Expr::Tuple(members) = &value {
                                if !members.is_empty() {
                                    if let Some(kinds) = members.iter().map(CreateTableCopyKind::from_member).collect() {
                                        builder.copy_metadata = kinds;
                                        continue;
                                    }
                                }
                            }
                        }
                        value
                    };
                    plain_options.push(SqlOption::KeyValue {
                        key: word.clone().into_ident(next_token.span).into(),
                        value,
                    });
                }
                Keyword::COPY => {
                    parser.expect_keyword_is(Keyword::GRANTS)?;
                    builder.copy_grants = true;
                }
                Keyword::COMMENT
                    if header_only
                        && parser.peek_token_ref().token == Token::Eq
                        && matches!(parser.peek_nth_token_ref(1).token, Token::Number(..)) =>
                {
                    parser.next_token();
                    parser.next_token();
                }
                Keyword::COMMENT
                    if !header_only
                        && builder.dynamic
                        && !builder.or_alter
                        && !saw_clone
                        && parser.peek_token_ref().token == Token::Eq
                        && !matches!(
                            parser.peek_nth_token_ref(1).token,
                            Token::SingleQuotedString(_) | Token::DollarQuotedString(_)
                        ) =>
                {
                    parser.expect_token(&Token::Eq)?;
                    let value_token = parser.peek_token();
                    if !matches!(&value_token.token, Token::Number(..))
                        && !parser.peek_keyword(Keyword::NULL)
                    {
                        return parser.expected("string literal", value_token);
                    }
                    non_string_comment_token.get_or_insert(value_token);
                    let value = Expr::Value(parser.parse_value()?);
                    plain_options.push(SqlOption::KeyValue {
                        key: Ident::new("COMMENT").into(),
                        value,
                    });
                }
                Keyword::COMMENT => {
                    // Rewind the COMMENT keyword
                    parser.prev_token();
                    if let Some(comment_def) = parser.parse_optional_inline_comment()? {
                        plain_options.push(SqlOption::Comment(comment_def))
                    }
                }
                Keyword::AS => {
                    if header_only {
                        return Ok((saw_clone, Some(clause_start)));
                    }
                    let query = parser.parse_query()?;
                    builder.query = Some(query);
                }
                Keyword::CLONE => {
                    saw_clone = true;
                    let clone = match parser.parse_object_name(false) {
                        Ok(name) => Some(name),
                        Err(error) => {
                            clone_source_error.get_or_insert(error);
                            None
                        }
                    };
                    builder.clone = clone;
                }
                Keyword::LIKE => {
                    let name = parser.parse_object_name(false)?;
                    builder.like = Some(CreateTableLikeKind::Plain(
                        crate::ast::CreateTableLike {
                            name,
                            defaults: None,
                        },
                    ));
                }
                Keyword::CLUSTER => {
                    parser.expect_keyword_is(Keyword::BY)?;
                    parser.expect_token(&Token::LParen)?;
                    let cluster_by = Some(WrappedCollection::Parentheses(
                        parser.parse_comma_separated(|p| p.parse_expr())?,
                    ));
                    parser.expect_token(&Token::RParen)?;

                    builder.cluster_by = cluster_by;
                }
                Keyword::ENABLE_SCHEMA_EVOLUTION => {
                    parser.expect_token(&Token::Eq)?;
                    builder.enable_schema_evolution = Some(parser.parse_boolean_string()?);
                }
                Keyword::NoKeyword
                    if builder.iceberg
                        && ["ENABLE_SCHEMA_INFERENCE", "MATCH_BY_COLUMN_NAME"]
                            .iter()
                            .any(|option| word.value.eq_ignore_ascii_case(option)) =>
                {
                    parser.expect_token(&Token::Eq)?;
                    plain_options.push(SqlOption::KeyValue {
                        key: Ident::new(word.value.clone()).into(),
                        value: parser.parse_expr()?,
                    });
                }
                Keyword::ERROR_LOGGING => {
                    parser.expect_token(&Token::Eq)?;
                    builder.error_logging = Some(parser.parse_boolean_string()?);
                }
                Keyword::ROW_TIMESTAMP => {
                    parser.expect_token(&Token::Eq)?;
                    builder.row_timestamp = Some(parser.parse_boolean_string()?);
                }
                Keyword::CHANGE_TRACKING => {
                    parser.expect_token(&Token::Eq)?;
                    builder.change_tracking = Some(parser.parse_boolean_string()?);
                }
                Keyword::STAGE_FILE_FORMAT => {
                    parser.expect_token(&Token::Eq)?;
                    let options = parser.parse_key_value_options(true, &[], false)?;
                    builder.stage_file_format = Some(options);
                }
                Keyword::DATA_RETENTION_TIME_IN_DAYS => {
                    parser.expect_token(&Token::Eq)?;
                    retention_is_null =
                        builder.dynamic && !builder.iceberg && parser.parse_keyword(Keyword::NULL);
                    let retention = if retention_is_null {
                        None
                    } else {
                        Some(parser.parse_literal_uint()?)
                    };
                    builder.data_retention_time_in_days = retention;
                }
                Keyword::MAX_DATA_EXTENSION_TIME_IN_DAYS => {
                    parser.expect_token(&Token::Eq)?;
                    let max_data_extension_time_in_days =
                        if builder.dynamic
                            && !builder.iceberg
                            && !builder.or_alter
                            && parser.peek_keyword(Keyword::NULL)
                        {
                            null_max_data_extension = Some(parser.next_token());
                            None
                        } else {
                            Some(parser.parse_literal_uint()?)
                        };
                    builder.max_data_extension_time_in_days = max_data_extension_time_in_days;
                }
                Keyword::DEFAULT_DDL_COLLATION => {
                    parser.expect_token(&Token::Eq)?;
                    let default_ddl_collation = parser.parse_literal_string()?;
                    builder.default_ddl_collation = Some(default_ddl_collation);
                }
                Keyword::ICEBERG_DEFAULT_DDL_COLLATION => {
                    parser.expect_token(&Token::Eq)?;
                    builder.iceberg_default_ddl_collation = Some(parser.parse_literal_string()?);
                }
                // WITH is optional, we just verify that next token is one of the expected ones and
                // fallback to the default match statement
                Keyword::WITH if header_only && parser.peek_keyword(Keyword::JOIN) => {}
                Keyword::WITH if header_only && parser.parse_keywords(&[
                    Keyword::DATA, Keyword::METRIC, Keyword::FUNCTION,
                ]) => {
                    skip_data_metric_bindings(parser)?;
                }
                Keyword::WITH => {
                    parser.expect_one_of_keywords(&[
                        Keyword::AGGREGATION,
                        Keyword::STORAGE,
                        Keyword::TAG,
                        Keyword::ROW,
                    ])?;
                    parser.prev_token();
                }
                Keyword::AGGREGATION => {
                    parser.expect_keyword_is(Keyword::POLICY)?;
                    let aggregation_policy = parser.parse_object_name(false)?;
                    builder.with_aggregation_policy = Some(aggregation_policy);
                    if parser.parse_keywords(&[Keyword::ENTITY, Keyword::KEY]) {
                        parser.expect_token(&Token::LParen)?;
                        let columns = parser.parse_comma_separated(|p| p.parse_identifier())?;
                        parser.expect_token(&Token::RParen)?;
                        builder.aggregation_policy_entity_key = columns;
                    }
                }
                Keyword::ENTITY if builder.with_aggregation_policy.is_some() => {
                    parser.expect_keyword_is(Keyword::KEY)?;
                    parser.expect_token(&Token::LParen)?;
                    let columns = parser.parse_comma_separated(|p| p.parse_identifier())?;
                    parser.expect_token(&Token::RParen)?;
                    builder.aggregation_policy_entity_key = columns;
                }
                Keyword::ROW => {
                    parser.expect_keywords(&[Keyword::ACCESS, Keyword::POLICY])?;
                    let policy = parser.parse_object_name(false)?;
                    parser.expect_keyword_is(Keyword::ON)?;
                    let columns =
                        parser.parse_parenthesized_column_list(IsOptional::Mandatory, true)?;

                    builder.with_row_access_policy = Some(RowAccessPolicy::new(policy, columns));
                }
                Keyword::JOIN if header_only => {
                    parser.expect_keyword_is(Keyword::POLICY)?;
                    if !(builder.interactive && parser.peek_keyword(Keyword::AS)) {
                        parser.parse_object_name(false)?;
                    }
                    if matches!(&parser.peek_token_ref().token, Token::Word(word)
                        if word.quote_style.is_none() && word.value.eq_ignore_ascii_case("ALLOWED"))
                    {
                        parser.next_token();
                        parser.expect_keywords(&[Keyword::JOIN, Keyword::KEYS])?;
                        parser.parse_parenthesized_column_list(IsOptional::Mandatory, true)?;
                    }
                }
                Keyword::STORAGE => {
                    parser.expect_keywords(&[Keyword::LIFECYCLE, Keyword::POLICY])?;
                    let policy = parser.parse_object_name(false)?;
                    parser.expect_keyword_is(Keyword::ON)?;
                    parser.expect_token(&Token::LParen)?;
                    let columns = parser.parse_comma_separated(|p| p.parse_identifier())?;
                    parser.expect_token(&Token::RParen)?;

                    builder.with_storage_lifecycle_policy = Some(StorageLifecyclePolicy {
                        policy,
                        on: columns,
                    });
                }
                Keyword::TAG => {
                    parser.expect_token(&Token::LParen)?;
                    let tags = parser.parse_comma_separated(Parser::parse_tag)?;
                    parser.expect_token(&Token::RParen)?;
                    builder.with_tags = Some(tags);
                }
                Keyword::ON if parser.parse_keyword(Keyword::COMMIT) => {
                    let on_commit = Some(parser.parse_create_table_on_commit()?);
                    builder.on_commit = on_commit;
                }
                Keyword::EXTERNAL_VOLUME => {
                    parser.expect_token(&Token::Eq)?;
                    builder.external_volume = Some(parser.parse_literal_string()?);
                }
                Keyword::CATALOG => {
                    parser.expect_token(&Token::Eq)?;
                    builder.catalog = Some(parser.parse_literal_string()?);
                }
                Keyword::CATALOG_TABLE_NAME => {
                    parser.expect_token(&Token::Eq)?;
                    builder.catalog_table_name = Some(parser.parse_literal_string()?);
                }
                Keyword::CATALOG_NAMESPACE => {
                    parser.expect_token(&Token::Eq)?;
                    builder.catalog_namespace = Some(parser.parse_literal_string()?);
                }
                Keyword::AUTO_REFRESH => {
                    parser.expect_token(&Token::Eq)?;
                    builder.auto_refresh = Some(parser.parse_boolean_string()?);
                }
                Keyword::REFRESH_ON_CREATE => {
                    parser.expect_token(&Token::Eq)?;
                    builder.refresh_on_create = Some(parser.parse_boolean_string()?);
                }
                Keyword::PATTERN if builder.iceberg => {
                    parser.expect_token(&Token::Eq)?;
                    if parser.parse_keyword(Keyword::NULL) {
                        plain_options.push(SqlOption::KeyValue {
                            key: Ident::new("PATTERN").into(),
                            value: Expr::Value(Value::Null.into()),
                        });
                    } else {
                        builder.pattern = Some(parser.parse_literal_string()?);
                    }
                }
                Keyword::BASE_LOCATION => {
                    parser.expect_token(&Token::Eq)?;
                    builder.base_location = Some(parser.parse_literal_string()?);
                }
                Keyword::PARTITION => {
                    parser.expect_keyword_is(Keyword::BY)?;
                    builder.partition_by = Some(Box::new(parser.parse_expr()?));
                }
                Keyword::METADATA_FILE_PATH => {
                    parser.expect_token(&Token::Eq)?;
                    builder.metadata_file_path = Some(parser.parse_literal_string()?);
                }
                Keyword::REPLACE_INVALID_CHARACTERS => {
                    parser.expect_token(&Token::Eq)?;
                    builder.replace_invalid_characters = Some(parser.parse_expr()?.to_string());
                }
                Keyword::CATALOG_SYNC => {
                    parser.expect_token(&Token::Eq)?;
                    builder.catalog_sync = Some(parser.parse_literal_string()?);
                }
                Keyword::STORAGE_SERIALIZATION_POLICY => {
                    parser.expect_token(&Token::Eq)?;

                    if header_only
                        && builder.iceberg
                        && !builder.dynamic
                        && matches!(
                            &parser.peek_token_ref().token,
                            Token::SingleQuotedString(value)
                                | Token::Word(Word { value, quote_style: Some('"'), .. })
                                if value.eq_ignore_ascii_case("COMPATIBLE")
                                    || value.eq_ignore_ascii_case("OPTIMIZED")
                        )
                    {
                        parser.next_token();
                    } else {
                        builder.storage_serialization_policy =
                            Some(parse_storage_serialization_policy(parser)?);
                    }
                }
                Keyword::IF if parser.parse_keywords(&[Keyword::NOT, Keyword::EXISTS]) => {
                    builder.if_not_exists = true;
                }
                Keyword::TARGET_LAG
                    if header_only
                        && parser.peek_token_ref().token == Token::Eq
                        && matches!(parser.peek_nth_token_ref(1).token, Token::Number(..)) =>
                {
                    parser.next_token();
                    parser.next_token();
                }
                Keyword::TARGET_LAG | Keyword::LAG => {
                    parser.expect_token(&Token::Eq)?;
                    // TARGET_LAG accepts a quoted duration ('1 minute') or the
                    // bare keyword DOWNSTREAM.
                    let target_lag = if parser.parse_keyword(Keyword::DOWNSTREAM) {
                        "DOWNSTREAM".to_string()
                    } else {
                        let defer = deferred_lag_error.as_deref_mut().filter(|_| {
                            !builder.if_not_exists
                                && word.keyword == Keyword::TARGET_LAG
                                && parser.peek_keyword(Keyword::NULL)
                        });
                        match (parser.parse_literal_string(), defer) {
                            (Err(error), Some(slot)) => {
                                slot.get_or_insert(error);
                                continue;
                            }
                            (literal, _) => literal?,
                        }
                    };
                    builder.target_lag = Some(target_lag);
                }
                Keyword::WAREHOUSE => {
                    parser.expect_token(&Token::Eq)?;
                    let warehouse = parser.parse_identifier()?;
                    builder.warehouse_quote_style = warehouse.quote_style;
                    builder.warehouse = Some(warehouse.value);
                }
                Keyword::INITIALIZATION_WAREHOUSE => {
                    parser.expect_token(&Token::Eq)?;
                    let warehouse = if builder.interactive
                        && header_only
                        && matches!(parser.peek_token_ref().token, Token::Number(..))
                    {
                        parser.next_token();
                        None
                    } else if builder.interactive && parser.parse_keyword(Keyword::NULL) {
                        None
                    } else {
                        Some(parser.parse_identifier()?)
                    };
                    builder.initialization_warehouse_quote_style =
                        warehouse.as_ref().and_then(|ident| ident.quote_style);
                    builder.initialization_warehouse = warehouse.map(|ident| ident.value);
                }
                Keyword::SCHEDULER => {
                    parser.expect_token(&Token::Eq)?;
                    // SCHEDULER accepts a quoted string ('DISABLE') or a bare
                    // keyword (the GET_DDL spelling, e.g. DISABLE).
                    let value_token = parser.next_token();
                    bare_scheduler_enable = matches!(&value_token.token, Token::Word(word)
                        if word.quote_style.is_none() && word.value.eq_ignore_ascii_case("ENABLE"));
                    let scheduler = match &value_token.token {
                        Token::SingleQuotedString(s) => s.clone(),
                        Token::Word(w) => w.value.clone(),
                        _ => return parser.expected("a scheduler value", value_token),
                    };
                    builder.scheduler = Some(scheduler);
                }
                Keyword::IMMUTABLE => {
                    parser.expect_keyword_is(Keyword::WHERE)?;
                    parser.expect_token(&Token::LParen)?;
                    let predicate = parser.parse_expr()?;
                    parser.expect_token(&Token::RParen)?;
                    builder.immutable_where = Some(predicate.to_string());
                }
                Keyword::NoKeyword if word.value.eq_ignore_ascii_case("FROZEN") => {
                    parser.expect_keyword_is(Keyword::WHERE)?;
                    parser.expect_token(&Token::LParen)?;
                    let predicate_start = parser.index();
                    let predicate = parser.parse_expr()?;
                    parser.expect_token(&Token::RParen)?;
                    if consumed_subquery(parser, predicate_start) {
                        return Err(ParserError::ParserError(
                            "FROZEN WHERE clauses cannot contain subqueries".to_string(),
                        ));
                    }
                    builder.immutable_where = Some(predicate.to_string());
                }
                Keyword::NoKeyword if word.value.eq_ignore_ascii_case("BACKFILL") => {
                    parser.expect_keyword_is(Keyword::FROM)?;
                    builder.backfill_from = Some(parser.parse_object_name(false)?);
                }
                Keyword::AT | Keyword::BEFORE => {
                    parser.prev_token();
                    let version = parser.maybe_parse_table_version()?;
                    builder.version = version.map(Box::new);
                }
                Keyword::REFRESH_MODE => {
                    parser.expect_token(&Token::Eq)?;
                    let value_token = parser.next_token();
                    let value = match &value_token.token {
                        Token::SingleQuotedString(value) => value.as_str(),
                        Token::Word(word) => word.value.as_str(),
                        _ => {
                            return parser
                                .expected("ADAPTIVE, AUTO, FULL or INCREMENTAL", value_token)
                        }
                    };
                    let refresh_mode = match value.to_ascii_uppercase().as_str() {
                        "ADAPTIVE" => Some(RefreshModeKind::Adaptive),
                        "AUTO" => Some(RefreshModeKind::Auto),
                        "FULL" => Some(RefreshModeKind::Full),
                        "INCREMENTAL" => Some(RefreshModeKind::Incremental),
                        "CUSTOM_INCREMENTAL" => Some(RefreshModeKind::CustomIncremental),
                        _ => Some(RefreshModeKind::Invalid(value.to_string())),
                    };
                    builder.refresh_mode = refresh_mode;
                }
                Keyword::REFRESH => {
                    builder.refresh_using = Some(parse_refresh_using(parser)?);
                }
                Keyword::START => {
                    builder.start_at = Some(parse_dynamic_table_start_at(parser)?);
                }
                Keyword::INITIALIZE => {
                    parser.expect_token(&Token::Eq)?;
                    let value_token = parser.next_token();
                    let value = match &value_token.token {
                        Token::SingleQuotedString(value) => value.as_str(),
                        Token::Word(word) => word.value.as_str(),
                        _ => return parser.expected("ON_CREATE or ON_SCHEDULE", value_token),
                    };
                    let initialize = match value.to_ascii_uppercase().as_str() {
                        "ON_CREATE" => Some(InitializeKind::OnCreate),
                        "ON_SCHEDULE" => Some(InitializeKind::OnSchedule),
                        _ => Some(InitializeKind::Invalid(value.to_string())),
                    };
                    builder.initialize = initialize;
                }
                Keyword::REQUIRE if parser.parse_keyword(Keyword::USER) => {
                    builder.require_user = true;
                }
                Keyword::EXECUTE if header_only && builder.dynamic => {
                    parser.expect_keywords(&[Keyword::AS, Keyword::USER])?;
                    parser.parse_object_name(false)?;
                    if parser.parse_keywords(&[Keyword::USE, Keyword::SECONDARY, Keyword::ROLES])
                        && !parser.parse_keyword(Keyword::ALL)
                        && !parser.parse_keyword(Keyword::NONE)
                    {
                        parser.parse_comma_separated(|parser| parser.parse_identifier())?;
                    }
                }
                Keyword::NoKeyword
                    if header_only
                        && builder.iceberg
                        && word.quote_style.is_none()
                        && [
                            "TARGET_FILE_SIZE",
                            "PATH_LAYOUT",
                            "ICEBERG_VERSION",
                            "ICEBERG_MERGE_ON_READ_BEHAVIOR",
                            "ENABLE_ICEBERG_MERGE_ON_READ",
                            "ALLOW_V3_EXPRESSION_DEFAULTS",
                            "ENABLE_DATA_COMPACTION",
                        ]
                        .iter()
                        .any(|option| word.value.eq_ignore_ascii_case(option)) =>
                {
                    parser.expect_token(&Token::Eq)?;
                    parser.parse_expr()?;
                }
                _ => {
                    return parser.expected("end of statement", next_token);
                }
            },
            Token::LParen => {
                if column_list.is_some() {
                    duplicate_column_list.get_or_insert(clause_start);
                } else {
                    column_list = Some(clause_start);
                }
                parser.prev_token();
                let (columns, constraints) = parser.parse_columns()?;
                builder.columns = columns;
                builder.constraints = constraints;
            }
            // Snowflake accepts Iceberg table options either space- or comma-separated.
            Token::Comma => {}
            Token::EOF => {
                break;
            }
            Token::SemiColon => {
                parser.prev_token();
                break;
            }
            _ => {
                return parser.expected("end of statement", next_token);
            }
        }
        if let Some(refresh_clauses) = refresh_clauses.as_deref_mut() {
            if matches!(&next_token.token, Token::Word(word) if matches!(word.keyword,
                Keyword::TARGET_LAG | Keyword::LAG | Keyword::WAREHOUSE
                | Keyword::INITIALIZATION_WAREHOUSE | Keyword::REFRESH_MODE
                | Keyword::INITIALIZE | Keyword::SCHEDULER | Keyword::PARTITION))
            {
                refresh_clauses.push(clause_start..parser.index());
            }
        }
    }
    if !builder.copy_metadata.is_empty() {
        if let Some(error) = clone_source_error {
            return Err(error);
        }
        if let Some(token) = conflicting_source {
            return parser.expected("a single table source clause", token);
        }
        if let Some(index) = duplicate_column_list {
            return parser.expected_at("a single column definition list", index);
        }
        if let Some(index) = column_list.filter(|_| saw_clone || builder.like.is_some()) {
            return parser.expected_at("no column definition list with LIKE or CLONE", index);
        }
    }
    if let Some(token) = null_max_data_extension
        .filter(|_| builder.query.is_none() || builder.clone.is_some() || builder.like.is_some())
    {
        return parser.expected("literal int", token);
    }

    if bare_scheduler_enable
        && !builder.if_not_exists
        && !saw_clone
        && builder.like.is_none()
        && builder.refresh_using.is_none()
        && builder
            .query
            .as_ref()
            .is_some_and(|query| query.body.as_select().is_some())
        && deferred_lag_error.is_some_and(|error| error.take().is_some())
    {
        builder.target_lag = Some("null".to_string());
    }

    let table_options = if !plain_options.is_empty() {
        crate::ast::CreateTableOptions::Plain(plain_options)
    } else {
        crate::ast::CreateTableOptions::None
    };

    builder.table_options = table_options;
    builder.data_retention_time_in_days_null = retention_is_null
        && !matches!(
            (
                &builder.query,
                &builder.refresh_using,
                &builder.clone,
                &builder.like,
                builder.or_alter,
            ),
            (Some(_), None, None, None, false)
        );

    // Keep the legacy missing-location error for an unconfigured managed table
    // without a query. CTAS can inherit the configured storage location.
    let external_catalog = builder
        .catalog
        .as_deref()
        .is_some_and(|c| !c.eq_ignore_ascii_case("SNOWFLAKE"));
    if builder.iceberg
        && !builder.dynamic
        && builder.query.is_none()
        && builder.clone.is_none()
        && builder.like.is_none()
        && builder.base_location.is_none()
        && builder.external_volume.is_none()
        && builder.catalog_table_name.is_none()
        && builder.metadata_file_path.is_none()
        && !external_catalog
    {
        return Err(ParserError::ParserError(
            "BASE_LOCATION is required for ICEBERG tables".to_string(),
        ));
    }

    Ok((saw_clone, None))
}

fn parse_refresh_using(parser: &mut Parser) -> Result<Box<Query>, ParserError> {
    parser.expect_keyword_is(Keyword::USING)?;
    parser.expect_token(&Token::LParen)?;
    let query = parser.parse_query()?;
    if !matches!(query.body.as_ref(), SetExpr::Insert(_) | SetExpr::Merge(_)) {
        return parser.expected("an INSERT or MERGE statement", parser.peek_token());
    }
    parser.expect_token(&Token::RParen)?;
    Ok(query)
}

fn parse_dynamic_table_start_at(
    parser: &mut Parser,
) -> Result<Box<DynamicTableStartAt>, ParserError> {
    parser.expect_keyword_is(Keyword::AT)?;
    parser.expect_token(&Token::LParen)?;
    let key_token = parser.next_token();
    let key = match &key_token.token {
        Token::Word(word) => word.value.to_ascii_uppercase(),
        _ => return parser.expected("STREAM, TIMESTAMP, STATEMENT or OFFSET", key_token),
    };
    parser.expect_token(&Token::RArrow)?;
    let expr = parser.parse_expr()?;
    parser.expect_token(&Token::RParen)?;
    let start_at = match key.as_str() {
        "STREAM" => DynamicTableStartAt::Stream(expr),
        "TIMESTAMP" => DynamicTableStartAt::Timestamp(expr),
        "STATEMENT" => DynamicTableStartAt::Statement(expr),
        "OFFSET" => DynamicTableStartAt::Offset(expr),
        _ => return parser.expected("STREAM, TIMESTAMP, STATEMENT or OFFSET", key_token),
    };
    Ok(Box::new(start_at))
}

/// Parse snowflake create database statement.
/// <https://docs.snowflake.com/en/sql-reference/sql/create-database>
pub fn parse_create_database(
    or_replace: bool,
    transient: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;

    let mut builder = CreateDatabaseBuilder::new(name)
        .or_replace(or_replace)
        .transient(transient)
        .if_not_exists(if_not_exists);

    if !or_replace
        && !if_not_exists
        && !transient
        && parser.parse_keywords(&[Keyword::AS, Keyword::REPLICA, Keyword::OF])
    {
        let source = parser.peek_token();
        if source.token == Token::EOF || parser.peek_keyword(Keyword::NULL) {
            return parser.expected("database replica source", source);
        }
        let source = parser.parse_object_name(false)?;
        let retention = if parser.parse_keyword(Keyword::DATA_RETENTION_TIME_IN_DAYS) {
            parser.expect_token(&Token::Eq)?;
            Some(parser.parse_expr()?)
        } else {
            None
        };
        builder.replica_of = Some(DatabaseReplica { source, retention });
        return Ok(builder.build());
    }

    loop {
        let next_token = parser.next_token();
        match &next_token.token {
            Token::Word(word) if word.value.eq_ignore_ascii_case("LINKED_CATALOG") => {
                parser.expect_token(&Token::Eq)?;
                parser.expect_token(&Token::LParen)?;
                let mut options = Vec::new();
                while !parser.consume_token(&Token::RParen) {
                    let name = parser.parse_identifier()?;
                    parser.expect_token(&Token::Eq)?;
                    let value = if name.value.eq_ignore_ascii_case("ALLOWED_NAMESPACES")
                        || name.value.eq_ignore_ascii_case("BLOCKED_NAMESPACES")
                    {
                        parser.expect_token(&Token::LParen)?;
                        let entries = if parser.peek_token().token == Token::RParen {
                            Vec::new()
                        } else {
                            parser.parse_comma_separated(Parser::parse_expr)?
                        };
                        parser.expect_token(&Token::RParen)?;
                        Expr::Tuple(entries)
                    } else {
                        parser.parse_expr()?
                    };
                    options.push(SqlOption::KeyValue {
                        key: name.into(),
                        value,
                    });
                    let _ = parser.consume_token(&Token::Comma);
                }
                builder.linked_catalog = Some(options);
            }
            Token::Word(word) if word.value.eq_ignore_ascii_case("CATALOG_CASE_SENSITIVITY") => {
                parser.expect_token(&Token::Eq)?;
                builder.catalog_case_sensitivity = Some(parser.parse_identifier()?.value);
            }
            Token::Word(word) => match word.keyword {
                Keyword::CLONE => {
                    builder = builder.clone_clause(Some(parser.parse_object_name(false)?));
                    if parser.peek_keyword(Keyword::AT) || parser.peek_keyword(Keyword::BEFORE) {
                        builder.clone_version = Some(parser.parse_container_clone_version()?);
                    }
                    builder.ignore_insufficient_retention = parser.parse_keywords(&[
                        Keyword::IGNORE,
                        Keyword::TABLES,
                        Keyword::WITH,
                        Keyword::INSUFFICIENT,
                        Keyword::DATA,
                        Keyword::RETENTION,
                    ]);
                    builder.ignore_hybrid_tables =
                        parser.parse_keywords(&[Keyword::IGNORE, Keyword::HYBRID, Keyword::TABLES]);
                    if builder.ignore_hybrid_tables && !builder.ignore_insufficient_retention {
                        builder.ignore_insufficient_retention = parser.parse_keywords(&[
                            Keyword::IGNORE,
                            Keyword::TABLES,
                            Keyword::WITH,
                            Keyword::INSUFFICIENT,
                            Keyword::DATA,
                            Keyword::RETENTION,
                        ]);
                    }
                }
                Keyword::INCLUDE if builder.clone.is_some() => {
                    parser.expect_keyword(Keyword::INTERNAL)?;
                    parser.expect_keyword(Keyword::STAGES)?;
                    builder.include_internal_stages = true;
                }
                Keyword::FROM => {
                    if parser.parse_keyword(Keyword::LISTING) {
                        let listing = if matches!(parser.peek_token().token, Token::Word(_)) {
                            let ident = parser.parse_identifier()?;
                            let mut characters = ident.value.chars();
                            let unquoted = characters.next().is_some_and(|character| {
                                character.is_ascii_alphabetic() || character == '_'
                            }) && characters.all(|character| {
                                character.is_ascii_alphanumeric() || matches!(character, '_' | '$')
                            });
                            if ident.quote_style.is_some()
                                && (!unquoted || ident.value != ident.value.to_uppercase())
                            {
                                ident.to_string()
                            } else {
                                ident.value.to_uppercase()
                            }
                        } else {
                            parser.parse_literal_string()?.to_uppercase()
                        };
                        builder.from_listing = Some(listing);
                    } else {
                        parser.expect_keyword(Keyword::SHARE)?;
                        builder = builder.from_share(Some(parser.parse_object_name(false)?));
                    }
                }
                Keyword::DATA_RETENTION_TIME_IN_DAYS => {
                    parser.expect_token(&Token::Eq)?;
                    builder =
                        builder.data_retention_time_in_days(Some(parser.parse_literal_uint()?));
                }
                Keyword::MAX_DATA_EXTENSION_TIME_IN_DAYS => {
                    parser.expect_token(&Token::Eq)?;
                    builder =
                        builder.max_data_extension_time_in_days(Some(parser.parse_literal_uint()?));
                }
                Keyword::EXTERNAL_VOLUME => {
                    parser.expect_token(&Token::Eq)?;
                    builder = builder.external_volume(Some(parser.parse_literal_string()?));
                }
                Keyword::CATALOG => {
                    parser.expect_token(&Token::Eq)?;
                    builder = builder.catalog(Some(parser.parse_literal_string()?));
                }
                Keyword::REPLACE_INVALID_CHARACTERS => {
                    parser.expect_token(&Token::Eq)?;
                    builder =
                        builder.replace_invalid_characters(Some(parser.parse_boolean_string()?));
                }
                Keyword::DEFAULT_DDL_COLLATION => {
                    parser.expect_token(&Token::Eq)?;
                    builder = builder.default_ddl_collation(Some(parser.parse_literal_string()?));
                }
                Keyword::STORAGE_SERIALIZATION_POLICY => {
                    parser.expect_token(&Token::Eq)?;
                    let policy = parse_storage_serialization_policy(parser)?;
                    builder = builder.storage_serialization_policy(Some(policy));
                }
                Keyword::COMMENT => {
                    parser.expect_token(&Token::Eq)?;
                    builder = builder.comment(Some(parser.parse_literal_string()?));
                }
                Keyword::CATALOG_SYNC => {
                    parser.expect_token(&Token::Eq)?;
                    builder = builder.catalog_sync(Some(parser.parse_literal_string()?));
                }
                Keyword::CATALOG_SYNC_NAMESPACE_FLATTEN_DELIMITER => {
                    parser.expect_token(&Token::Eq)?;
                    builder = builder.catalog_sync_namespace_flatten_delimiter(Some(
                        parser.parse_literal_string()?,
                    ));
                }
                Keyword::CATALOG_SYNC_NAMESPACE_MODE => {
                    parser.expect_token(&Token::Eq)?;
                    let mode =
                        match parser.parse_one_of_keywords(&[Keyword::NEST, Keyword::FLATTEN]) {
                            Some(Keyword::NEST) => CatalogSyncNamespaceMode::Nest,
                            Some(Keyword::FLATTEN) => CatalogSyncNamespaceMode::Flatten,
                            _ => {
                                return parser.expected("NEST or FLATTEN", next_token);
                            }
                        };
                    builder = builder.catalog_sync_namespace_mode(Some(mode));
                }
                Keyword::WITH | Keyword::TAG => {
                    if word.keyword == Keyword::TAG || parser.parse_keyword(Keyword::TAG) {
                        parser.expect_token(&Token::LParen)?;
                        let tags = parser.parse_comma_separated(Parser::parse_tag)?;
                        parser.expect_token(&Token::RParen)?;
                        builder = builder.with_tags(Some(tags));
                    } else if parser.parse_keyword(Keyword::CONTACT) {
                        parser.expect_token(&Token::LParen)?;
                        let contacts = parser.parse_comma_separated(|p| {
                            let purpose = p.parse_identifier()?.value;
                            p.expect_token(&Token::Eq)?;
                            let contact = p.parse_identifier()?.value;
                            Ok(ContactEntry { purpose, contact })
                        })?;
                        parser.expect_token(&Token::RParen)?;
                        builder = builder.with_contacts(Some(contacts));
                    } else {
                        return parser.expected("TAG or CONTACT", next_token);
                    }
                }
                _ => return parser.expected("end of statement", next_token),
            },
            Token::SemiColon => {
                parser.prev_token();
                break;
            }
            Token::EOF => break,
            _ => return parser.expected("end of statement", next_token),
        }
    }
    Ok(builder.build())
}

pub fn parse_storage_serialization_policy(
    parser: &mut Parser,
) -> Result<StorageSerializationPolicy, ParserError> {
    let next_token = parser.next_token();
    match &next_token.token {
        Token::Word(w) => match w.keyword {
            Keyword::COMPATIBLE => Ok(StorageSerializationPolicy::Compatible),
            Keyword::OPTIMIZED => Ok(StorageSerializationPolicy::Optimized),
            _ => parser.expected("storage_serialization_policy", next_token),
        },
        _ => parser.expected("storage_serialization_policy", next_token),
    }
}

pub fn parse_create_stage(
    or_replace: bool,
    or_alter: bool,
    temporary: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    //[ IF NOT EXISTS ]
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let clone = if parser.parse_keyword(Keyword::CLONE) {
        Some(parser.parse_object_name(false)?)
    } else {
        None
    };

    let StageProperties {
        stage_params,
        directory_table_params,
        file_format,
        copy_options,
        comment,
    } = parse_stage_properties(
        parser,
        !or_replace && !or_alter && !if_not_exists && !temporary,
        !or_alter && clone.is_none(),
    )?;

    // Trailing `[WITH] TAG (<t> = '<v>' [, ...])`. The property loop above
    // breaks on either keyword, so the clause is naturally trailing-only.
    let mut with_tags = Vec::new();
    let has_tag_clause = if parser.parse_keyword(Keyword::WITH) {
        parser.expect_keyword(Keyword::TAG)?;
        true
    } else {
        parser.parse_keyword(Keyword::TAG)
    };
    if has_tag_clause {
        parser.expect_token(&Token::LParen)?;
        with_tags = parser.parse_comma_separated(Parser::parse_tag)?;
        parser.expect_token(&Token::RParen)?;
    }

    Ok(Statement::CreateStage {
        or_replace,
        or_alter,
        temporary,
        if_not_exists,
        name,
        clone,
        stage_params,
        directory_table_params,
        file_format,
        copy_options,
        comment,
        with_tags,
    })
}

/// The shared property groups parsed by both `CREATE STAGE` and
/// `ALTER STAGE ... SET`.
struct StageProperties {
    stage_params: StageParamsObject,
    directory_table_params: KeyValueOptions,
    file_format: KeyValueOptions,
    copy_options: KeyValueOptions,
    comment: Option<String>,
}

/// Parse the stage property groups (`internalStageParams`/`externalStageParams`,
/// `DIRECTORY`, `FILE_FORMAT`, `COPY_OPTIONS`, `COMMENT`) shared by
/// `CREATE STAGE` and `ALTER STAGE ... SET`.
///
/// Snowflake accepts these groups in any order (e.g. `FILE_FORMAT = (...) URL =
/// '...'`), so the groups are matched in a loop until none remains rather than
/// in a fixed sequence. Each group may appear at most once.
fn parse_stage_properties(
    parser: &mut Parser,
    preserve_enclosure_quotes: bool,
    allow_relative_url_null: bool,
) -> Result<StageProperties, ParserError> {
    let empty_options = || KeyValueOptions {
        options: vec![],
        delimiter: KeyValueOptionsDelimiter::Space,
    };
    let (mut url, mut storage_integration, mut endpoint) = (None, None, None);
    let mut relative_url = None;
    let mut relative_url_is_null = false;
    let mut use_privatelink_endpoint = None;
    let mut aws_access_point_arn = None;
    let mut undrop_retention = None;
    let mut encryption = empty_options();
    let mut encryption_specified = false;
    let mut credentials = empty_options();
    let mut credentials_specified = false;
    let mut directory_table_params = Vec::new();
    let mut file_format = Vec::new();
    let mut copy_options = Vec::new();
    let mut comment = None;

    loop {
        // [ internalStageParams | externalStageParams ]
        if url.is_none() && parser.parse_keyword(Keyword::URL) {
            parser.expect_token(&Token::Eq)?;
            url = Some(match parser.next_token().token {
                Token::SingleQuotedString(word) => Ok(word),
                _ => parser.expected_ref("a URL statement", parser.peek_token_ref()),
            }?);
        } else if relative_url.is_none()
            && !relative_url_is_null
            && parser.parse_keyword(Keyword::RELATIVE_URL)
        {
            parser.expect_token(&Token::Eq)?;
            if allow_relative_url_null && parser.parse_keyword(Keyword::NULL) {
                relative_url_is_null = true;
            } else {
                relative_url = Some(match parser.next_token().token {
                    Token::SingleQuotedString(path) => Ok(path),
                    _ => parser.expected_ref("a relative URL", parser.peek_token_ref()),
                }?);
            }
        } else if storage_integration.is_none()
            && parser.parse_keyword(Keyword::STORAGE_INTEGRATION)
        {
            parser.expect_token(&Token::Eq)?;
            storage_integration = Some(parser.next_token().token.to_string());
        } else if endpoint.is_none() && parser.parse_keyword(Keyword::ENDPOINT) {
            parser.expect_token(&Token::Eq)?;
            endpoint = Some(match parser.next_token().token {
                Token::SingleQuotedString(word) => Ok(word),
                _ => parser.expected_ref("an endpoint statement", parser.peek_token_ref()),
            }?);
        } else if use_privatelink_endpoint.is_none()
            && parser.parse_keyword(Keyword::USE_PRIVATELINK_ENDPOINT)
        {
            parser.expect_token(&Token::Eq)?;
            use_privatelink_endpoint = Some(parse_bool_literal(parser)?);
        } else if aws_access_point_arn.is_none()
            && parser.parse_keyword(Keyword::AWS_ACCESS_POINT_ARN)
        {
            parser.expect_token(&Token::Eq)?;
            aws_access_point_arn = Some(parser.parse_literal_string()?);
        } else if undrop_retention.is_none()
            && parser.parse_keyword(Keyword::STAGE_UNDROP_RETENTION_TIME_IN_DAYS)
        {
            parser.expect_token(&Token::Eq)?;
            undrop_retention = Some(parser.parse_value()?.value);
        } else if credentials.options.is_empty() && parser.parse_keyword(Keyword::CREDENTIALS) {
            credentials_specified = true;
            parser.expect_token(&Token::Eq)?;
            credentials.options = parser.parse_key_value_options(true, &[], false)?.options;
        } else if encryption.options.is_empty() && parser.parse_keyword(Keyword::ENCRYPTION) {
            encryption_specified = true;
            parser.expect_token(&Token::Eq)?;
            encryption.options = parser.parse_key_value_options(true, &[], false)?.options;
        } else if directory_table_params.is_empty() && parser.parse_keyword(Keyword::DIRECTORY) {
            parser.expect_token(&Token::Eq)?;
            directory_table_params = parser.parse_key_value_options(true, &[], false)?.options;
        } else if file_format.is_empty() && parser.parse_keyword(Keyword::FILE_FORMAT) {
            parser.expect_token(&Token::Eq)?;
            if parser.peek_token().token == Token::LParen {
                file_format = if preserve_enclosure_quotes {
                    parser.parse_create_stage_file_format_options()?
                } else {
                    parser.parse_key_value_options(true, &[], false)?
                }
                .options;
            } else {
                // Shorthand `FILE_FORMAT = '<name>'` / `FILE_FORMAT = <ident>`
                // is sugar for `FILE_FORMAT = (FORMAT_NAME = <name>)` —
                // normalize it.
                let tok = parser.peek_token();
                let value = match tok.token {
                    Token::Word(w) => {
                        parser.next_token();
                        Value::Placeholder(w.value.clone()).with_span(tok.span)
                    }
                    _ => parser.parse_value()?,
                };
                file_format = vec![KeyValueOption {
                    option_name: "FORMAT_NAME".to_string(),
                    option_value: KeyValueOptionKind::Single(value),
                }];
            }
        } else if copy_options.is_empty() && parser.parse_keyword(Keyword::COPY_OPTIONS) {
            parser.expect_token(&Token::Eq)?;
            copy_options = parser.parse_key_value_options(true, &[], false)?.options;
        } else if comment.is_none() && parser.parse_keyword(Keyword::COMMENT) {
            parser.expect_token(&Token::Eq)?;
            comment = Some(parser.parse_comment_value()?);
        } else {
            break;
        }
    }

    Ok(StageProperties {
        stage_params: StageParamsObject {
            undrop_retention,
            url,
            relative_url,
            relative_url_is_null,
            encryption,
            encryption_specified,
            endpoint,
            use_privatelink_endpoint,
            aws_access_point_arn,
            storage_integration,
            credentials,
            credentials_specified,
            preceding_credentials: vec![],
        },
        directory_table_params: KeyValueOptions {
            options: directory_table_params,
            delimiter: KeyValueOptionsDelimiter::Space,
        },
        file_format: KeyValueOptions {
            options: file_format,
            delimiter: KeyValueOptionsDelimiter::Space,
        },
        copy_options: KeyValueOptions {
            options: copy_options,
            delimiter: KeyValueOptionsDelimiter::Space,
        },
        comment,
    })
}

/// Parse a Snowflake `CREATE FILE FORMAT` statement.
/// See <https://docs.snowflake.com/en/sql-reference/sql/create-file-format>
pub fn parse_create_file_format(
    or_replace: bool,
    or_alter: bool,
    temporary: bool,
    volatile: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(true)?;
    let like_source = if parser.parse_keyword(Keyword::LIKE) {
        Some(parser.parse_object_name(false)?)
    } else {
        None
    };
    // `LIKE` is mutually exclusive with `TYPE`/options per Snowflake's grammar.
    if like_source.is_some() && !matches!(parser.peek_token().token, Token::EOF | Token::SemiColon)
    {
        return parser.expected(
            "end of statement after CREATE FILE FORMAT ... LIKE",
            parser.peek_token(),
        );
    }

    // `COMMENT` may appear anywhere among the options (Snowflake accepts any
    // order, like CREATE TABLE / CREATE DATABASE), so it is parsed in the same
    // loop rather than only as a trailing clause. It is hoisted into its own
    // AST field; the remaining key-value options stay in `options`.
    let mut comment = None;
    let mut option_list: Vec<KeyValueOption> = Vec::new();
    let mut delimiter = KeyValueOptionsDelimiter::Space;
    if like_source.is_none() {
        loop {
            if parser.parse_keyword(Keyword::COMMENT) {
                parser.expect_token(&Token::Eq)?;
                comment.get_or_insert(parser.parse_comment_value()?);
                continue;
            }
            if matches!(parser.peek_token().token, Token::EOF | Token::SemiColon) {
                break;
            }
            // `TYPE` names one format; a parenthesized list is a syntax error.
            if let [Token::Word(w), Token::Eq, Token::LParen] = parser.peek_tokens() {
                if w.value.eq_ignore_ascii_case("TYPE") {
                    return parser.expected("a file format type", parser.peek_nth_token(2));
                }
            }
            let parsed = parser.parse_key_value_options(false, &[Keyword::COMMENT], false)?;
            if parsed.options.is_empty() {
                break;
            }
            if parsed.delimiter == KeyValueOptionsDelimiter::Comma {
                delimiter = KeyValueOptionsDelimiter::Comma;
            }
            option_list.extend(parsed.options);
        }
    }
    let options = KeyValueOptions {
        options: option_list,
        delimiter,
    };

    Ok(Statement::CreateFileFormat {
        or_replace,
        or_alter,
        temporary,
        volatile,
        if_not_exists,
        name,
        options,
        like_source,
        comment,
    })
}

/// Parse `ALTER STAGE [IF EXISTS] <name> { SET ... | RENAME TO <new_name> }`
fn parse_alter_stage(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;

    let operation = if parser.parse_keywords(&[Keyword::RENAME, Keyword::TO]) {
        AlterStageOperation::RenameTo(parser.parse_object_name(false)?)
    } else if parser.parse_keyword(Keyword::REFRESH) {
        let subpath = if parser.parse_keyword(Keyword::SUBPATH) {
            parser.expect_token(&Token::Eq)?;
            Some(parser.parse_literal_string()?)
        } else {
            None
        };
        AlterStageOperation::Refresh { subpath }
    } else if parser.parse_keyword(Keyword::UNSET) {
        parser.expect_keyword(Keyword::STAGE_UNDROP_RETENTION_TIME_IN_DAYS)?;
        AlterStageOperation::UnsetRetention
    } else if parser.parse_keyword(Keyword::SET) {
        let StageProperties {
            stage_params,
            directory_table_params,
            file_format,
            copy_options,
            comment,
        } = parse_stage_properties(parser, false, false)?;
        AlterStageOperation::Set {
            stage_params,
            directory_table_params,
            file_format,
            copy_options,
            comment,
        }
    } else {
        return parser.expected(
            "SET, RENAME TO, or REFRESH after ALTER STAGE <name>",
            parser.peek_token(),
        );
    };

    Ok(Statement::AlterStage {
        name,
        if_exists,
        operation,
    })
}

pub fn parse_stage_name_identifier(parser: &mut Parser) -> Result<Ident, ParserError> {
    let mut ident = String::new();
    let mut in_path = false;
    while let Some(next_token) = parser.next_token_no_skip() {
        match &next_token.token {
            Token::Whitespace(_) => break,
            Token::Period if in_path => ident.push('.'),
            Token::Period | Token::Comma | Token::SemiColon | Token::LParen | Token::RParen => {
                parser.prev_token();
                break;
            }
            Token::AtSign => ident.push('@'),
            Token::Tilde => ident.push('~'),
            Token::Mod => ident.push('%'),
            Token::Div => {
                in_path = true;
                ident.push('/');
            }
            Token::Plus => ident.push('+'),
            Token::Minus => ident.push('-'),
            Token::Eq => ident.push('='),
            Token::Colon => ident.push(':'),
            Token::Number(n, _) => ident.push_str(n),
            Token::Word(w) => ident.push_str(&w.to_string()),
            _ => return parser.expected_ref("stage name identifier", parser.peek_token_ref()),
        }
    }
    if ident.is_empty() || ident == "@" {
        return parser.expected_ref("stage name identifier", parser.peek_token_ref());
    }
    Ok(Ident::new(ident))
}

/// Parses a Snowflake stage name, which may start with `@` for internal stages.
/// Examples: `@mystage`, `@namespace.stage`, `schema.table`
pub fn parse_snowflake_stage_name(parser: &mut Parser) -> Result<ObjectName, ParserError> {
    if parser.peek_token().token == Token::SnowflakeStageUrlPrefix {
        let mut reference = parser.next_token().token.to_string();
        while !matches!(
            parser.peek_token_no_skip().token,
            Token::Whitespace(_)
                | Token::EOF
                | Token::SemiColon
                | Token::LParen
                | Token::RParen
                | Token::Comma
        ) {
            if let Some(token) = parser.next_token_no_skip() {
                reference.push_str(&token.token.to_string());
            }
        }
        return Ok(ObjectName::from(vec![Ident::new(reference)]));
    }
    match parser.next_token().token {
        Token::SingleQuotedString(reference) if reference.starts_with("snow://") => {
            Ok(ObjectName::from(vec![Ident::with_quote('\'', reference)]))
        }
        Token::AtSign => {
            parser.prev_token();
            let mut idents = vec![];
            loop {
                idents.push(parse_stage_name_identifier(parser)?);
                if !parser.consume_token(&Token::Period) {
                    break;
                }
            }
            Ok(ObjectName::from(idents))
        }
        // A wire placeholder (`?`, `$n`, `?name`) in stage-name position: the
        // bound value is a stage reference resolved server-side, so carry the
        // placeholder text through as a single identifier part.
        Token::Placeholder(s) => Ok(ObjectName::from(vec![Ident::new(s)])),
        _ => {
            parser.prev_token();
            Ok(parser.parse_object_name(false)?)
        }
    }
}

/// Parses a `COPY INTO` statement. Snowflake has two variants, `COPY INTO <table>`
/// and `COPY INTO <location>` which have different syntax.
pub fn parse_copy_into(parser: &mut Parser) -> Result<Statement, ParserError> {
    parser.with_copy_context(|parser| parse_copy_into_body(parser, None))
}

type CopyEncryptionVisitor<'a> = &'a dyn Fn(&ObjectName, &Word);

/// Visits the stage and each encryption option name reached while parsing COPY.
/// The input starts after `COPY INTO`; names are visited even if parsing their
/// assignment fails. The caller is responsible for reporting any parse errors.
pub fn visit_copy_encryption_options(parser: &mut Parser, visit: CopyEncryptionVisitor<'_>) {
    let _ = parser.with_copy_context(|parser| parse_copy_into_body(parser, Some(visit)));
}

fn parse_copy_into_body(
    parser: &mut Parser,
    visit: Option<CopyEncryptionVisitor<'_>>,
) -> Result<Statement, ParserError> {
    let kind = match &parser.peek_token_ref().token {
        // Indicates an internal stage
        Token::AtSign | Token::SnowflakeStageUrlPrefix => CopyIntoSnowflakeKind::Location,
        // A quoted external stage (`'s3://…'`, `'gcs://…'`, `'azure://…'`) or a
        // quoted internal stage (`'@stage/path/'`) is an unload location too.
        Token::SingleQuotedString(s) if s.starts_with('@') || s.contains("://") => {
            CopyIntoSnowflakeKind::Location
        }
        _ => CopyIntoSnowflakeKind::Table,
    };

    let mut files: Vec<ValueWithSpan> = vec![];
    let mut from_transformations: Option<Vec<StageLoadSelectItemKind>> = None;
    let mut from_stage_alias = None;
    let mut from_stage = None;
    let mut from_stage_args = None;
    let mut stage_params = StageParamsObject {
        undrop_retention: None,
        url: None,
        relative_url: None,
        relative_url_is_null: false,
        encryption: KeyValueOptions {
            options: vec![],
            delimiter: KeyValueOptionsDelimiter::Space,
        },
        encryption_specified: false,
        endpoint: None,
        use_privatelink_endpoint: None,
        aws_access_point_arn: None,
        storage_integration: None,
        credentials: KeyValueOptions {
            options: vec![],
            delimiter: KeyValueOptionsDelimiter::Space,
        },
        credentials_specified: false,
        preceding_credentials: vec![],
    };
    let mut from_query = None;
    let mut partition = None;
    let mut file_format = Vec::new();
    let mut pattern = None;
    let mut validation_mode = None;
    let mut copy_options = Vec::new();
    let mut copy_options_wrapped = false;

    let into: ObjectName = parse_snowflake_stage_name(parser)?;
    let direct_s3_unload = kind == CopyIntoSnowflakeKind::Location
        && matches!(into.0.as_slice(), [ObjectNamePart::Identifier(location)] if location.value.starts_with("s3://"));
    if kind == CopyIntoSnowflakeKind::Location {
        parse_stage_params(
            parser,
            &mut stage_params,
            Some(&mut copy_options),
            direct_s3_unload,
            visit.map(|visit| (&into, visit)),
        )?;
    }

    let into_columns = match &parser.peek_token().token {
        Token::LParen => Some(parser.parse_parenthesized_column_list(IsOptional::Optional, true)?),
        _ => None,
    };

    parser.expect_keyword_is(Keyword::FROM)?;
    match parser.next_token().token {
        Token::LParen if kind == CopyIntoSnowflakeKind::Table => {
            // Data load with transformations
            parser.expect_keyword_is(Keyword::SELECT)?;
            from_transformations = parse_select_items_for_data_load(parser)?;

            parser.expect_keyword_is(Keyword::FROM)?;
            from_stage = Some(parse_snowflake_stage_name(parser)?);
            // Inline stage table-function args (querying-stage syntax):
            // `@stage (FILE_FORMAT => …, PATTERN => …)`.
            if parser.consume_token(&Token::LParen) {
                from_stage_args = Some(parser.parse_table_function_args()?);
            }
            parse_stage_params(
                parser,
                &mut stage_params,
                None,
                false,
                from_stage.as_ref().zip(visit),
            )?;

            // Parse an optional alias
            from_stage_alias = parser
                .maybe_parse_table_alias()?
                .map(|table_alias| table_alias.name);
            parser.expect_token(&Token::RParen)?;
        }
        Token::LParen if kind == CopyIntoSnowflakeKind::Location => {
            // Data unload with a query
            from_query = Some(parser.parse_query()?);
            parser.expect_token(&Token::RParen)?;
            if matches!(into.0.first(), Some(ObjectNamePart::Identifier(ident)) if ident.value.starts_with("azure://"))
            {
                parse_stage_params(
                    parser,
                    &mut stage_params,
                    Some(&mut copy_options),
                    false,
                    visit.map(|visit| (&into, visit)),
                )?;
            }
        }
        _ => {
            parser.prev_token();
            from_stage = Some(
                if kind == CopyIntoSnowflakeKind::Location
                    && matches!(&parser.peek_token_ref().token, Token::Placeholder(marker) if marker == "?")
                {
                    let value = parser.parse_value()?;
                    ObjectName(vec![ObjectNamePart::Function(ObjectNamePartFunction {
                        name: Ident::new("IDENTIFIER"),
                        args: vec![FunctionArg::Unnamed(FunctionArgExpr::Expr(Expr::Value(
                            value,
                        )))],
                    })])
                } else {
                    parse_snowflake_stage_name(parser)?
                },
            );
            let unload_options =
                (kind == CopyIntoSnowflakeKind::Location).then_some(&mut copy_options);
            let stage = if kind == CopyIntoSnowflakeKind::Location {
                Some(&into)
            } else {
                from_stage.as_ref()
            };
            parse_stage_params(
                parser,
                &mut stage_params,
                unload_options,
                direct_s3_unload,
                stage.zip(visit),
            )?;

            // as
            from_stage_alias = if parser.parse_keyword(Keyword::AS) {
                Some(match parser.next_token().token {
                    Token::Word(w) => Ok(Ident::new(w.value)),
                    _ => parser.expected_ref("stage alias", parser.peek_token_ref()),
                }?)
            } else {
                None
            };
        }
    }

    loop {
        // FILE_FORMAT
        if parser.parse_keyword(Keyword::FILE_FORMAT) {
            parser.expect_token(&Token::Eq)?;
            if parser.peek_token().token == Token::LParen {
                let paren_span = parser.peek_token().span;
                file_format = parser.parse_key_value_options(true, &[], false)?.options;
                if file_format.is_empty() {
                    // Snowflake parses an empty `FILE_FORMAT = ()` as a reference
                    // to its internal empty-constant-list token and then resolves
                    // that as a format name, so the clause fails with
                    // "File format 'TOK_CONSTANT_LIST' does not exist". Mirror
                    // that by lowering `()` to `FORMAT_NAME = TOK_CONSTANT_LIST`.
                    file_format = vec![KeyValueOption {
                        option_name: "FORMAT_NAME".to_string(),
                        option_value: KeyValueOptionKind::Single(
                            Value::Placeholder("TOK_CONSTANT_LIST".to_string())
                                .with_span(paren_span),
                        ),
                    }];
                }
            } else {
                // Shorthand `FILE_FORMAT = '<name>'` / `FILE_FORMAT = <ident>`
                // is sugar for `FILE_FORMAT = (FORMAT_NAME = <name>)` —
                // normalize it (mirrors CREATE STAGE).
                let tok = parser.peek_token();
                let value = match tok.token {
                    Token::Word(w) => {
                        parser.next_token();
                        Value::Placeholder(w.value.clone()).with_span(tok.span)
                    }
                    _ => parser.parse_value()?,
                };
                file_format = vec![KeyValueOption {
                    option_name: "FORMAT_NAME".to_string(),
                    option_value: KeyValueOptionKind::Single(value),
                }];
            }
        } else if direct_s3_unload && parser.parse_keyword(Keyword::CREDENTIALS) {
            parse_stage_credentials(parser, &mut stage_params, true)?;
        // PARTITION BY
        } else if parser.parse_keywords(&[Keyword::PARTITION, Keyword::BY]) {
            partition = Some(Box::new(parser.parse_expr()?))
        // FILES
        } else if parser.parse_keyword(Keyword::FILES) {
            parser.expect_token(&Token::Eq)?;
            parser.expect_token(&Token::LParen)?;
            let mut continue_loop = true;
            while continue_loop {
                continue_loop = false;
                let next_token = parser.next_token();
                match next_token.token {
                    // A bind placeholder is accepted here so the statement
                    // parses; whether it is a legal FILES value is decided
                    // downstream (real Snowflake rejects a bound `?`).
                    Token::SingleQuotedString(_) | Token::Placeholder(_) => {
                        parser.prev_token();
                        files.push(parser.parse_value()?);
                    }
                    _ => parser.expected("file token", next_token)?,
                };
                if parser.next_token().token.eq(&Token::Comma) {
                    continue_loop = true;
                } else {
                    parser.prev_token(); // not a comma, need to go back
                }
            }
            parser.expect_token(&Token::RParen)?;
        // PATTERN
        } else if parser.parse_keyword(Keyword::PATTERN) {
            parser.expect_token(&Token::Eq)?;
            let next_token = parser.next_token();
            pattern = Some(match next_token.token {
                Token::SingleQuotedString(_)
                | Token::DollarQuotedString(DollarQuotedString { tag: None, .. })
                | Token::Placeholder(_) => {
                    parser.prev_token();
                    parser.parse_value()?
                }
                _ => parser.expected("pattern", next_token)?,
            });
        // VALIDATION MODE
        } else if parser.parse_keyword(Keyword::VALIDATION_MODE) {
            parser.expect_token(&Token::Eq)?;
            validation_mode = Some(parser.next_token().token.to_string());
        } else if direct_s3_unload && parser.parse_keyword(Keyword::ENCRYPTION) {
            parse_copy_encryption(parser, &mut stage_params, visit.map(|visit| (&into, visit)))?;
        } else if (kind != CopyIntoSnowflakeKind::Table || !parser.preserve_copy_load_option_groups)
            && parser.parse_keyword(Keyword::COPY_OPTIONS)
        {
            parser.expect_token(&Token::Eq)?;
            let options = parser.parse_key_value_options(true, &[], false)?.options;
            if kind == CopyIntoSnowflakeKind::Location {
                copy_options.retain(|option: &KeyValueOption| {
                    option.option_name.eq_ignore_ascii_case("STORAGE_INTEGRATION")
                });
                copy_options.extend(options);
            } else {
                copy_options = options;
            }
            copy_options_wrapped = true;
        } else {
            match parser.next_token().token {
                // Leave the statement terminator for the caller: inside a
                // `BEGIN … END` body the surrounding statement list expects to
                // consume the `;` itself.
                Token::SemiColon => {
                    parser.prev_token();
                    break;
                }
                Token::EOF => break,
                Token::Comma => continue,
                // In `COPY INTO <location>` the copy options do not have a shared key
                // like in `COPY INTO <table>`
                Token::Word(key) => {
                    let double_equals = kind == CopyIntoSnowflakeKind::Location
                        && matches!(
                            key.value.to_ascii_uppercase().as_str(),
                            "OVERWRITE" | "SINGLE" | "INCLUDE_QUERY_ID" | "HEADER"
                        )
                        && parser.consume_token(&Token::DoubleEq);
                    if double_equals && parser.peek_token_ref().token == Token::Eq {
                        return parser
                            .expected_ref("COPY unload boolean value", parser.peek_token_ref());
                    }
                    copy_options.push(parser.parse_key_value_option(&key, double_equals)?);
                }
                _ => {
                    return parser
                        .expected_ref("another copy option, ; or EOF'", parser.peek_token_ref())
                }
            }
        }
    }

    Ok(Statement::CopyIntoSnowflake {
        kind,
        into,
        into_columns,
        from_obj: from_stage,
        from_obj_alias: from_stage_alias,
        from_obj_args: from_stage_args,
        stage_params,
        from_transformations,
        from_query,
        files: if files.is_empty() { None } else { Some(files) },
        pattern,
        file_format: KeyValueOptions {
            options: file_format,
            delimiter: KeyValueOptionsDelimiter::Space,
        },
        copy_options: KeyValueOptions {
            options: copy_options,
            delimiter: KeyValueOptionsDelimiter::Space,
        },
        copy_options_wrapped,
        validation_mode,
        partition,
    })
}

/// Parses `COPY FILES INTO @dst[/path] FROM @src[/path]
/// [ FILES = ('f' [, …]) ] [ PATTERN = '<regex>' ]
/// [ DETAILED_OUTPUT = { TRUE | FALSE } ]` — the stage-to-stage file copy.
///
/// Both the target and the source must be `@`-prefixed stage locations; a bare
/// identifier target is a syntax error (matching Snowflake). `DETAILED_OUTPUT`
/// and any other option ride in `copy_options` as key/value pairs, keeping the
/// boolean-vs-string distinction (`TRUE` vs `'TRUE'`) so the transform layer can
/// reject a mistyped `DETAILED_OUTPUT` value.
pub fn parse_copy_files_into(parser: &mut Parser) -> Result<Statement, ParserError> {
    parser.with_copy_context(parse_copy_files_into_body)
}

fn parse_copy_files_into_body(parser: &mut Parser) -> Result<Statement, ParserError> {
    let into = parse_at_stage_name(parser)?;
    parser.expect_keyword_is(Keyword::FROM)?;
    let (from_stage, from_query) = if parser.consume_token(&Token::LParen) {
        let query = parser.parse_query()?;
        parser.expect_token(&Token::RParen)?;
        (None, Some(query))
    } else {
        (Some(parse_at_stage_name(parser)?), None)
    };

    let mut files: Option<Vec<ValueWithSpan>> = None;
    let mut pattern = None;
    let mut copy_options = Vec::new();

    loop {
        if parser.parse_keyword(Keyword::FILES) {
            let files = files.get_or_insert_with(Vec::new);
            parser.expect_token(&Token::Eq)?;
            parser.expect_token(&Token::LParen)?;
            while parser.peek_token_ref().token != Token::RParen {
                let next_token = parser.next_token();
                match next_token.token {
                    Token::SingleQuotedString(_) | Token::Placeholder(_) => {
                        parser.prev_token();
                        files.push(parser.parse_value()?);
                    }
                    _ => parser.expected("file token", next_token)?,
                };
                if !parser.consume_token(&Token::Comma) {
                    break;
                }
            }
            parser.expect_token(&Token::RParen)?;
        } else if parser.parse_keyword(Keyword::PATTERN) {
            parser.expect_token(&Token::Eq)?;
            let next_token = parser.next_token();
            pattern = Some(match next_token.token {
                Token::SingleQuotedString(_) | Token::Placeholder(_) => {
                    parser.prev_token();
                    parser.parse_value()?
                }
                _ => parser.expected("pattern", next_token)?,
            });
        } else {
            match parser.next_token().token {
                // Leave the statement terminator for the caller (a `BEGIN … END`
                // body consumes its own `;`).
                Token::SemiColon => {
                    parser.prev_token();
                    break;
                }
                Token::EOF => break,
                Token::Comma => continue,
                Token::Word(key) => copy_options.push(parser.parse_key_value_option(&key, false)?),
                _ => {
                    return parser
                        .expected_ref("a COPY FILES option, ; or EOF", parser.peek_token_ref())
                }
            }
        }
    }

    Ok(Statement::CopyIntoSnowflake {
        kind: CopyIntoSnowflakeKind::Files,
        into,
        into_columns: None,
        from_obj: from_stage,
        from_obj_alias: None,
        from_obj_args: None,
        stage_params: StageParamsObject {
            undrop_retention: None,
            url: None,
            relative_url: None,
            relative_url_is_null: false,
            encryption: KeyValueOptions {
                options: vec![],
                delimiter: KeyValueOptionsDelimiter::Space,
            },
            encryption_specified: false,
            endpoint: None,
            use_privatelink_endpoint: None,
            aws_access_point_arn: None,
            storage_integration: None,
            credentials: KeyValueOptions {
                options: vec![],
                delimiter: KeyValueOptionsDelimiter::Space,
            },
            credentials_specified: false,
            preceding_credentials: vec![],
        },
        from_transformations: None,
        from_query,
        files,
        pattern,
        file_format: KeyValueOptions {
            options: vec![],
            delimiter: KeyValueOptionsDelimiter::Space,
        },
        copy_options: KeyValueOptions {
            options: copy_options,
            delimiter: KeyValueOptionsDelimiter::Space,
        },
        copy_options_wrapped: false,
        validation_mode: None,
        partition: None,
    })
}

/// Parse a stage location that must begin with `@`. Unlike
/// [`parse_snowflake_stage_name`], a bare identifier (no leading `@`) is
/// rejected as a syntax error at the offending token — `COPY FILES` accepts only
/// stage references on both sides.
fn parse_at_stage_name(parser: &mut Parser) -> Result<ObjectName, ParserError> {
    match &parser.peek_token_ref().token {
        Token::AtSign | Token::Placeholder(_) | Token::SingleQuotedString(_) => {
            parse_snowflake_stage_name(parser)
        }
        _ => parser.expected_ref(
            "a stage location starting with '@'",
            parser.peek_token_ref(),
        ),
    }
}

fn parse_select_items_for_data_load(
    parser: &mut Parser,
) -> Result<Option<Vec<StageLoadSelectItemKind>>, ParserError> {
    let mut select_items: Vec<StageLoadSelectItemKind> = vec![];
    loop {
        match parser.maybe_parse(parse_select_item_for_data_load)? {
            // [<alias>.]$<file_col_num>[.<element>] [ , [<alias>.]$<file_col_num>[.<element>] ... ]
            Some(item) => select_items.push(StageLoadSelectItemKind::StageLoadSelectItem(item)),
            // Fallback, try to parse a standard SQL select item
            None => select_items.push(StageLoadSelectItemKind::SelectItem(
                parser.parse_select_item()?,
            )),
        }
        if matches!(parser.peek_token_ref().token, Token::Comma) {
            parser.advance_token();
        } else {
            break;
        }
    }
    Ok(Some(select_items))
}

fn parse_select_item_for_data_load(
    parser: &mut Parser,
) -> Result<StageLoadSelectItem, ParserError> {
    let mut alias: Option<Ident> = None;
    let mut file_col_num: i32 = 0;
    let mut element: Option<Ident> = None;
    let mut item_as: Option<Ident> = None;

    let next_token = parser.next_token();
    match next_token.token {
        Token::Placeholder(w) => {
            file_col_num = w.to_string().split_off(1).parse::<i32>().map_err(|e| {
                ParserError::ParserError(format!("Could not parse '{w}' as i32: {e}"))
            })?;
            Ok(())
        }
        Token::Word(w) => {
            alias = Some(Ident {
                value: w.value,
                quote_style: w.quote_style,
                span: next_token.span,
            });
            Ok(())
        }
        _ => parser.expected("alias or file_col_num", next_token),
    }?;

    if alias.is_some() {
        parser.expect_token(&Token::Period)?;
        // now we get col_num token
        let col_num_token = parser.next_token();
        match col_num_token.token {
            Token::Placeholder(w) => {
                file_col_num = w.to_string().split_off(1).parse::<i32>().map_err(|e| {
                    ParserError::ParserError(format!("Could not parse '{w}' as i32: {e}"))
                })?;
                Ok(())
            }
            _ => parser.expected("file_col_num", col_num_token),
        }?;
    }

    // try extracting optional element
    match parser.next_token().token {
        Token::Colon => {
            // parse element
            element = Some(Ident::new(match parser.next_token().token {
                Token::Word(w) => Ok(w.value),
                _ => parser.expected_ref("file_col_num", parser.peek_token_ref()),
            }?));
        }
        _ => {
            // element not present move back
            parser.prev_token();
        }
    }

    // More complex paths and casts must fall back to the standard expression
    // parser so it can preserve the complete JsonAccess / Cast expression.
    if matches!(
        parser.peek_token_ref().token,
        Token::Colon
            | Token::Period
            | Token::LBracket
            | Token::DoubleColon
            | Token::QuestionDoubleColon
    ) {
        let token = parser.next_token();
        return parser.expected("end of simple staged field", token);
    }

    // as
    if parser.parse_keyword(Keyword::AS) {
        item_as = Some(match parser.next_token().token {
            Token::Word(w) => Ok(Ident::new(w.value)),
            _ => parser.expected_ref("column item alias", parser.peek_token_ref()),
        }?);
    }

    // The data-load item grammar only covers [<alias>.]$<num>[:<element>] [AS <alias>].
    // If the item was not fully consumed here — e.g. a dotted sub-path (`$1:a.b`) or a
    // `::TYPE` cast follows — roll back by failing so the caller's general select-item
    // fallback parses the extended shape. Items are separated by `,` and terminated by
    // the trailing `FROM @stage`, so anything else means the item continues.
    if !matches!(parser.peek_token_ref().token, Token::Comma) && !parser.peek_keyword(Keyword::FROM)
    {
        return parser.expected_ref("end of data load select item", parser.peek_token_ref());
    }

    Ok(StageLoadSelectItem {
        alias,
        file_col_num,
        element,
        item_as,
    })
}

fn parse_stage_params(
    parser: &mut Parser,
    params: &mut StageParamsObject,
    unload_options: Option<&mut Vec<KeyValueOption>>,
    direct_s3_unload: bool,
    visit: Option<(&ObjectName, CopyEncryptionVisitor<'_>)>,
) -> Result<(), ParserError> {
    // URL
    if parser.parse_keyword(Keyword::URL) {
        parser.expect_token(&Token::Eq)?;
        params.url = Some(match parser.next_token().token {
            Token::SingleQuotedString(word) => Ok(word),
            _ => parser.expected_ref("a URL statement", parser.peek_token_ref()),
        }?)
    }

    // STORAGE INTEGRATION
    if let Token::Word(word) = parser.peek_token().token {
        if word.keyword == Keyword::STORAGE_INTEGRATION {
        parser.advance_token();
        if let Some(options) = unload_options {
            options.push(parser.parse_key_value_option(&word, false)?);
        } else {
            parser.expect_token(&Token::Eq)?;
            params.storage_integration = Some(parser.next_token().token.to_string());
        }
        }
    }

    // ENDPOINT
    if parser.parse_keyword(Keyword::ENDPOINT) {
        parser.expect_token(&Token::Eq)?;
        params.endpoint = Some(match parser.next_token().token {
            Token::SingleQuotedString(word) => Ok(word),
            _ => parser.expected_ref("an endpoint statement", parser.peek_token_ref()),
        }?)
    }

    // CREDENTIALS
    while parser.parse_keyword(Keyword::CREDENTIALS) {
        parse_stage_credentials(parser, params, direct_s3_unload)?;
        if !direct_s3_unload {
            break;
        }
    }

    // ENCRYPTION
    if parser.parse_keyword(Keyword::ENCRYPTION) {
        parse_copy_encryption(parser, params, visit)?;
    }

    Ok(())
}

fn parse_copy_encryption(
    parser: &mut Parser,
    params: &mut StageParamsObject,
    visit: Option<(&ObjectName, CopyEncryptionVisitor<'_>)>,
) -> Result<(), ParserError> {
    parser.expect_token(&Token::Eq)?;
    params.encryption_specified = true;
    params.encryption.options.extend(
        parser
            .parse_copy_encryption_options(|name| {
                if let Some((stage, visit)) = visit {
                    visit(stage, name);
                }
            })?
            .options,
    );
    Ok(())
}

fn parse_stage_credentials(
    parser: &mut Parser,
    params: &mut StageParamsObject,
    separate_bags: bool,
) -> Result<(), ParserError> {
    parser.expect_token(&Token::Eq)?;
    let credentials = parser.parse_key_value_options(true, &[], false)?;
    if separate_bags && params.credentials_specified {
        params
            .preceding_credentials
            .push(core::mem::replace(&mut params.credentials, credentials));
    } else {
        params.credentials.options.extend(credentials.options);
    }
    params.credentials_specified = true;
    Ok(())
}

/// Parses options separated by blank spaces, commas, or new lines like:
/// ABORT_DETACHED_QUERY = { TRUE | FALSE }
///      [ ACTIVE_PYTHON_PROFILER = { 'LINE' | 'MEMORY' } ]
///      [ BINARY_INPUT_FORMAT = '\<string\>' ]
fn parse_session_options(
    parser: &mut Parser,
    set: bool,
) -> Result<Vec<KeyValueOption>, ParserError> {
    let mut options: Vec<KeyValueOption> = Vec::new();
    let empty = String::new;
    loop {
        let peeked_token = parser.peek_token();
        match peeked_token.token {
            Token::SemiColon | Token::EOF => break,
            Token::Comma => {
                parser.advance_token();
                continue;
            }
            Token::Word(key) => {
                parser.advance_token();
                if set {
                    let option = parser.parse_key_value_option(&key, false)?;
                    options.push(option);
                } else {
                    options.push(KeyValueOption {
                        option_name: key.value,
                        option_value: KeyValueOptionKind::Single(
                            Value::Placeholder(empty()).with_span(Span {
                                start: peeked_token.span.end,
                                end: peeked_token.span.end,
                            }),
                        ),
                    });
                }
            }
            _ => {
                return parser.expected("another option or end of statement", peeked_token);
            }
        }
    }
    if options.is_empty() {
        Err(ParserError::ParserError(
            "expected at least one option".to_string(),
        ))
    } else {
        Ok(options)
    }
}

/// Parsing a property of identity or autoincrement column option
/// Syntax:
/// ```sql
/// [ (seed , increment) | START num INCREMENT num ] [ ORDER | NOORDER ]
/// ```
/// [Snowflake]: https://docs.snowflake.com/en/sql-reference/sql/create-table
fn parse_identity_property(parser: &mut Parser) -> Result<IdentityProperty, ParserError> {
    let parameters = if parser.consume_token(&Token::LParen) {
        let seed = parser.parse_number()?;
        parser.expect_token(&Token::Comma)?;
        let increment = parser.parse_number()?;
        parser.expect_token(&Token::RParen)?;

        Some(IdentityPropertyFormatKind::FunctionCall(
            IdentityParameters { seed, increment },
        ))
    } else if parser.parse_keyword(Keyword::START) {
        let seed = parser.parse_number()?;
        parser.expect_keyword_is(Keyword::INCREMENT)?;
        let increment = parser.parse_number()?;

        Some(IdentityPropertyFormatKind::StartAndIncrement(
            IdentityParameters { seed, increment },
        ))
    } else {
        None
    };
    let order = match parser.parse_one_of_keywords(&[Keyword::ORDER, Keyword::NOORDER]) {
        Some(Keyword::ORDER) => Some(IdentityPropertyOrder::Order),
        Some(Keyword::NOORDER) => Some(IdentityPropertyOrder::NoOrder),
        _ => None,
    };
    Ok(IdentityProperty { parameters, order })
}

/// Parsing a policy property of column option
/// Syntax:
/// ```sql
/// <policy_name> [ USING ( <col_name> , <cond_col1> , ... )
/// ```
/// [Snowflake]: https://docs.snowflake.com/en/sql-reference/sql/create-table
fn parse_column_policy_property(
    parser: &mut Parser,
    with: bool,
) -> Result<ColumnPolicyProperty, ParserError> {
    let policy_name = parser.parse_object_name(false)?;
    let using_columns = if parser.parse_keyword(Keyword::USING) {
        parser.expect_token(&Token::LParen)?;
        let columns = parser.parse_comma_separated(|p| p.parse_identifier())?;
        parser.expect_token(&Token::RParen)?;
        Some(columns)
    } else {
        None
    };

    Ok(ColumnPolicyProperty {
        with,
        policy_name,
        using_columns,
    })
}

/// Parsing tags list of column
/// Syntax:
/// ```sql
/// ( <tag_name> = '<tag_value>' [ , <tag_name> = '<tag_value>' , ... ] )
/// ```
/// [Snowflake]: https://docs.snowflake.com/en/sql-reference/sql/create-table
fn parse_column_tags(parser: &mut Parser, with: bool) -> Result<TagsColumnOption, ParserError> {
    parser.expect_token(&Token::LParen)?;
    let tags = parser.parse_comma_separated(Parser::parse_tag)?;
    parser.expect_token(&Token::RParen)?;

    Ok(TagsColumnOption { with, tags })
}

/// Parse snowflake show objects.
/// <https://docs.snowflake.com/en/sql-reference/sql/show-objects>
fn parse_show_objects(
    terse: bool,
    dynamic: bool,
    hybrid: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowObjects(ShowObjects {
        terse,
        dynamic,
        hybrid,
        show_options,
    }))
}

/// Parse multi-table INSERT statement.
///
/// Syntax:
/// ```sql
/// -- Unconditional multi-table insert
/// INSERT [ OVERWRITE ] ALL
///   intoClause [ ... ]
/// <subquery>
///
/// -- Conditional multi-table insert
/// INSERT [ OVERWRITE ] { FIRST | ALL }
///   { WHEN <condition> THEN intoClause [ ... ] }
///   [ ... ]
///   [ ELSE intoClause ]
/// <subquery>
/// ```
///
/// See: <https://docs.snowflake.com/en/sql-reference/sql/insert-multi-table>
fn parse_multi_table_insert(
    parser: &mut Parser,
    insert_token: TokenWithSpan,
    overwrite: bool,
    multi_table_insert_type: MultiTableInsertType,
) -> Result<Statement, ParserError> {
    // Check if this is conditional (has WHEN clauses) or unconditional (direct INTO clauses)
    let is_conditional = parser.peek_keyword(Keyword::WHEN);

    let (multi_table_into_clauses, multi_table_when_clauses, multi_table_else_clause) =
        if is_conditional {
            // Conditional multi-table insert: WHEN clauses
            let (when_clauses, else_clause) = parse_multi_table_insert_when_clauses(parser)?;
            (vec![], when_clauses, else_clause)
        } else {
            // Unconditional multi-table insert: direct INTO clauses
            let into_clauses = parse_multi_table_insert_into_clauses(parser)?;
            (into_clauses, vec![], None)
        };

    // Parse the source query
    let source = parser.parse_query()?;

    Ok(Statement::Insert(Insert {
        insert_token: insert_token.into(),
        optimizer_hints: vec![],
        or: None,
        ignore: false,
        into: false,
        table: TableObject::TableName(ObjectName(vec![])), // Not used for multi-table insert
        table_alias: None,
        columns: vec![],
        by_name: false,
        overwrite,
        overwrite_using: None,
        deleting_where: None,
        source: Some(source),
        assignments: vec![],
        partitioned: None,
        after_columns: vec![],
        overriding: None,
        has_table_keyword: false,
        on: None,
        returning: None,
        output: None,
        replace_into: false,
        priority: None,
        insert_alias: None,
        settings: None,
        format_clause: None,
        multi_table_insert_type: Some(multi_table_insert_type),
        multi_table_into_clauses,
        multi_table_when_clauses,
        multi_table_else_clause,
    }))
}

/// Parse one or more INTO clauses for multi-table INSERT.
fn parse_multi_table_insert_into_clauses(
    parser: &mut Parser,
) -> Result<Vec<MultiTableInsertIntoClause>, ParserError> {
    let mut into_clauses = vec![];
    while parser.parse_keyword(Keyword::INTO) {
        into_clauses.push(parse_multi_table_insert_into_clause(parser)?);
    }
    if into_clauses.is_empty() {
        return parser.expected_ref("INTO clause in multi-table INSERT", parser.peek_token_ref());
    }
    Ok(into_clauses)
}

/// Parse a single INTO clause for multi-table INSERT.
///
/// Syntax: `INTO <table> [ ( <columns> ) ] [ VALUES ( <values> ) ]`
fn parse_multi_table_insert_into_clause(
    parser: &mut Parser,
) -> Result<MultiTableInsertIntoClause, ParserError> {
    let table_name = parser.parse_object_name(false)?;

    // Parse optional column list: ( <column_name> [, ...] )
    let columns = parser
        .maybe_parse(|p| p.parse_parenthesized_column_list(IsOptional::Mandatory, false))?
        .unwrap_or_default();

    // Parse optional VALUES clause
    let values = if parser.parse_keyword(Keyword::VALUES) {
        parser.expect_token(&Token::LParen)?;
        let values = parser.parse_comma_separated(parse_multi_table_insert_value)?;
        parser.expect_token(&Token::RParen)?;
        Some(MultiTableInsertValues { values })
    } else {
        None
    };

    Ok(MultiTableInsertIntoClause {
        table_name,
        columns,
        values,
    })
}

/// Parse a single value in a multi-table INSERT VALUES clause.
fn parse_multi_table_insert_value(
    parser: &mut Parser,
) -> Result<MultiTableInsertValue, ParserError> {
    if parser.parse_keyword(Keyword::DEFAULT) {
        Ok(MultiTableInsertValue::Default)
    } else {
        Ok(MultiTableInsertValue::Expr(parser.parse_expr()?))
    }
}

/// Parse WHEN clauses for conditional multi-table INSERT.
fn parse_multi_table_insert_when_clauses(
    parser: &mut Parser,
) -> Result<
    (
        Vec<MultiTableInsertWhenClause>,
        Option<Vec<MultiTableInsertIntoClause>>,
    ),
    ParserError,
> {
    let mut when_clauses = vec![];
    let mut else_clause = None;

    // Parse WHEN clauses
    while parser.parse_keyword(Keyword::WHEN) {
        let condition = parser.parse_expr()?;
        parser.expect_keyword(Keyword::THEN)?;

        // Parse INTO clauses for this WHEN
        let into_clauses = parse_multi_table_insert_into_clauses(parser)?;

        when_clauses.push(MultiTableInsertWhenClause {
            condition,
            into_clauses,
        });
    }

    // Parse optional ELSE clause
    if parser.parse_keyword(Keyword::ELSE) {
        else_clause = Some(parse_multi_table_insert_into_clauses(parser)?);
    }

    if when_clauses.is_empty() {
        return parser.expected_ref(
            "at least one WHEN clause in conditional multi-table INSERT",
            parser.peek_token_ref(),
        );
    }

    Ok((when_clauses, else_clause))
}

/// Parse `CREATE [OR REPLACE] EXTERNAL VOLUME [IF NOT EXISTS] <name> ...`
fn parse_create_external_volume(
    or_replace: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;

    parser.expect_keyword(Keyword::STORAGE_LOCATIONS)?;
    parser.expect_token(&Token::Eq)?;
    parser.expect_token(&Token::LParen)?;

    let storage_locations = parser.parse_comma_separated0(
        |parser| {
            parser.expect_token(&Token::LParen)?;
            let location = parse_external_volume_storage_location(parser)?;
            parser.expect_token(&Token::RParen)?;
            Ok(location)
        },
        Token::RParen,
    )?;
    parser.expect_token(&Token::RParen)?;

    let mut allow_writes = None;
    let mut comment = None;

    if parser.parse_keyword(Keyword::ALLOW_WRITES) {
        parser.expect_token(&Token::Eq)?;
        allow_writes = Some(parser.parse_keyword(Keyword::TRUE));
        if !allow_writes.unwrap_or(false) {
            parser.expect_keyword(Keyword::FALSE)?;
        }
    }

    if parser.parse_keyword(Keyword::COMMENT) {
        parser.expect_token(&Token::Eq)?;
        comment = Some(parser.parse_comment_value()?);
    }

    Ok(Statement::CreateExternalVolume {
        or_replace,
        if_not_exists,
        name,
        storage_locations,
        allow_writes,
        comment,
    })
}

/// Parse a single storage location: `NAME = '...' STORAGE_PROVIDER = '...' ...`
///
/// `NAME` and `STORAGE_PROVIDER` must appear first (in that order). After
/// those two, `STORAGE_BASE_URL` (required) and the optional fields
/// (`STORAGE_AWS_ROLE_ARN`, `STORAGE_AWS_EXTERNAL_ID`, `ENCRYPTION`) may
/// appear in any order, separated by commas or whitespace. Real Snowflake
/// accepts the flexible ordering — mirror that here so fixtures like
/// `NAME = '…' STORAGE_PROVIDER = '…' STORAGE_AWS_ROLE_ARN = '…'
///  STORAGE_BASE_URL = '…'` parse correctly.
fn parse_external_volume_storage_location(
    parser: &mut Parser,
) -> Result<ExternalVolumeStorageLocation, ParserError> {
    parser.expect_keyword(Keyword::NAME)?;
    parser.expect_token(&Token::Eq)?;
    let name = parser.parse_literal_string()?;

    // separators may be commas or whitespace — consume optional comma
    let _ = parser.consume_token(&Token::Comma);

    parser.expect_keyword(Keyword::STORAGE_PROVIDER)?;
    parser.expect_token(&Token::Eq)?;
    let storage_provider = parser.parse_literal_string()?;

    let mut storage_base_url: Option<String> = None;
    let mut storage_aws_role_arn = None;
    let mut storage_aws_access_point_arn = None;
    let mut storage_aws_external_id = None;
    let mut aws_sns_topic = None;
    let mut azure_tenant_id = None;
    let mut aws_key_id = None;
    let mut aws_secret_key = None;
    let mut storage_endpoint = None;
    let mut use_privatelink_endpoint = None;
    let mut encryption = None;

    // Parse the remaining fields (STORAGE_BASE_URL + optionals) in any order
    // (comma-or-whitespace separated). Duplicates are rejected.
    loop {
        let _ = parser.consume_token(&Token::Comma);
        if parser.parse_keyword(Keyword::STORAGE_BASE_URL) {
            if storage_base_url.is_some() {
                return Err(ParserError::ParserError(
                    "duplicate STORAGE_BASE_URL in STORAGE_LOCATION".to_string(),
                ));
            }
            parser.expect_token(&Token::Eq)?;
            storage_base_url = Some(parser.parse_literal_string()?);
        } else if parser.parse_keyword(Keyword::STORAGE_AWS_ROLE_ARN) {
            if storage_aws_role_arn.is_some() {
                return Err(ParserError::ParserError(
                    "duplicate STORAGE_AWS_ROLE_ARN in STORAGE_LOCATION".to_string(),
                ));
            }
            parser.expect_token(&Token::Eq)?;
            storage_aws_role_arn = Some(parser.parse_literal_string()?);
        } else if parser.parse_keyword(Keyword::STORAGE_AWS_ACCESS_POINT_ARN) {
            parser.expect_token(&Token::Eq)?;
            storage_aws_access_point_arn = Some(parser.parse_literal_string()?);
        } else if parser.parse_keyword(Keyword::STORAGE_AWS_EXTERNAL_ID) {
            if storage_aws_external_id.is_some() {
                return Err(ParserError::ParserError(
                    "duplicate STORAGE_AWS_EXTERNAL_ID in STORAGE_LOCATION".to_string(),
                ));
            }
            parser.expect_token(&Token::Eq)?;
            storage_aws_external_id = Some(parser.parse_literal_string()?);
        } else if parser.parse_keyword(Keyword::AWS_SNS_TOPIC) {
            parser.expect_token(&Token::Eq)?;
            aws_sns_topic = Some(parser.parse_literal_string()?);
        } else if parser.parse_keyword(Keyword::AZURE_TENANT_ID) {
            parser.expect_token(&Token::Eq)?;
            azure_tenant_id = Some(parser.parse_literal_string()?);
        } else if parser.parse_keyword(Keyword::CREDENTIALS) {
            parser.expect_token(&Token::Eq)?;
            parser.expect_token(&Token::LParen)?;
            while !parser.consume_token(&Token::RParen) {
                let credential = if parser.parse_keyword(Keyword::AWS_KEY_ID) {
                    &mut aws_key_id
                } else if parser.parse_keyword(Keyword::AWS_SECRET_KEY) {
                    &mut aws_secret_key
                } else {
                    return parser.expected("AWS_KEY_ID or AWS_SECRET_KEY", parser.peek_token());
                };
                parser.expect_token(&Token::Eq)?;
                *credential = Some(parser.parse_literal_string()?);
                let _ = parser.consume_token(&Token::Comma);
            }
        } else if parser.parse_keyword(Keyword::STORAGE_ENDPOINT) {
            parser.expect_token(&Token::Eq)?;
            storage_endpoint = Some(parser.parse_literal_string()?);
        } else if parser.parse_keyword(Keyword::USE_PRIVATELINK_ENDPOINT) {
            parser.expect_token(&Token::Eq)?;
            use_privatelink_endpoint = Some(parse_bool_literal(parser)?);
        } else if parser.parse_keyword(Keyword::ENCRYPTION) {
            if encryption.is_some() {
                return Err(ParserError::ParserError(
                    "duplicate ENCRYPTION in STORAGE_LOCATION".to_string(),
                ));
            }
            parser.expect_token(&Token::Eq)?;
            parser.expect_token(&Token::LParen)?;
            encryption = Some(parse_external_volume_encryption(parser)?);
            parser.expect_token(&Token::RParen)?;
        } else {
            break;
        }
    }

    let storage_base_url = storage_base_url.ok_or_else(|| {
        ParserError::ParserError("STORAGE_BASE_URL is required in STORAGE_LOCATION".to_string())
    })?;

    Ok(ExternalVolumeStorageLocation {
        name,
        storage_provider,
        storage_base_url,
        storage_aws_role_arn,
        storage_aws_access_point_arn,
        storage_aws_external_id,
        aws_sns_topic,
        azure_tenant_id,
        aws_key_id,
        aws_secret_key,
        storage_endpoint,
        use_privatelink_endpoint,
        encryption,
    })
}

/// Parse encryption options: `TYPE = '...' [KMS_KEY_ID = '...']`
fn parse_external_volume_encryption(
    parser: &mut Parser,
) -> Result<ExternalVolumeEncryption, ParserError> {
    parser.expect_keyword(Keyword::TYPE)?;
    parser.expect_token(&Token::Eq)?;
    let kind = parser.parse_literal_string()?;

    let mut kms_key_id = None;
    if parser.parse_keyword(Keyword::KMS_KEY_ID) {
        parser.expect_token(&Token::Eq)?;
        kms_key_id = Some(parser.parse_literal_string()?);
    }

    Ok(ExternalVolumeEncryption { kind, kms_key_id })
}

/// Parse `ALTER EXTERNAL VOLUME [IF EXISTS] <name> ...`
fn parse_alter_external_volume(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;

    let operation = if parser.parse_keyword(Keyword::ADD) {
        parser.expect_keyword(Keyword::STORAGE_LOCATION)?;
        parser.expect_token(&Token::Eq)?;
        parser.expect_token(&Token::LParen)?;
        let loc = parse_external_volume_storage_location(parser)?;
        parser.expect_token(&Token::RParen)?;
        AlterExternalVolumeOperation::AddStorageLocation(loc)
    } else if parser.parse_keyword(Keyword::UPDATE) {
        parser.expect_keyword(Keyword::STORAGE_LOCATION)?;
        parser.expect_token(&Token::Eq)?;
        let name = parser.parse_literal_string()?;
        parser.expect_keyword(Keyword::CREDENTIALS)?;
        parser.expect_token(&Token::Eq)?;
        parser.expect_token(&Token::LParen)?;
        let secret_first = parser.parse_keyword(Keyword::AWS_SECRET_KEY);
        if !secret_first {
            parser.expect_keyword(Keyword::AWS_KEY_ID)?;
        }
        parser.expect_token(&Token::Eq)?;
        let first_credential = parser.parse_literal_string()?;
        parser.expect_keyword(if secret_first {
            Keyword::AWS_KEY_ID
        } else {
            Keyword::AWS_SECRET_KEY
        })?;
        parser.expect_token(&Token::Eq)?;
        let second_credential = parser.parse_literal_string()?;
        parser.expect_token(&Token::RParen)?;
        let (aws_key_id, aws_secret_key) = if secret_first {
            (second_credential, first_credential)
        } else {
            (first_credential, second_credential)
        };
        AlterExternalVolumeOperation::UpdateStorageLocationCredentials {
            name,
            aws_key_id,
            aws_secret_key,
        }
    } else if parser.parse_keyword(Keyword::SET) {
        let mut allow_writes = None;
        let mut comment = None;
        loop {
            if parser.parse_keyword(Keyword::COMMENT) {
                parser.expect_token(&Token::Eq)?;
                comment = Some(parser.parse_literal_string()?);
            } else {
                parser.expect_keyword(Keyword::ALLOW_WRITES)?;
                parser.expect_token(&Token::Eq)?;
                allow_writes = Some(parser.parse_expr()?);
            }
            if parser.consume_token(&Token::Comma) {
                continue;
            }
            if !parser.peek_keyword(Keyword::COMMENT) && !parser.peek_keyword(Keyword::ALLOW_WRITES)
            {
                break;
            }
        }
        let allow_writes = match allow_writes {
            Some(Expr::Value(ValueWithSpan {
                value: Value::Boolean(value),
                ..
            })) => Some(value),
            None => None,
            Some(_) => return parser.expected("TRUE or FALSE", parser.peek_token()),
        };
        match (allow_writes, comment) {
            (Some(allow_writes), Some(comment)) => AlterExternalVolumeOperation::SetProperties {
                allow_writes,
                comment,
            },
            (Some(value), None) => AlterExternalVolumeOperation::SetAllowWrites(value),
            (None, Some(value)) => AlterExternalVolumeOperation::SetComment(value),
            (None, None) => return parser.expected("COMMENT or ALLOW_WRITES", parser.peek_token()),
        }
    } else if parser.parse_keyword(Keyword::REMOVE) {
        parser.expect_keyword(Keyword::STORAGE_LOCATION)?;
        let loc_name = parser.parse_literal_string()?;
        AlterExternalVolumeOperation::RemoveStorageLocation(loc_name)
    } else {
        return parser.expected(
            "ADD, UPDATE, SET, or REMOVE after ALTER EXTERNAL VOLUME <name>",
            parser.peek_token(),
        );
    };

    Ok(Statement::AlterExternalVolume {
        name,
        if_exists,
        operation,
    })
}

/// Parse `DROP EXTERNAL VOLUME [IF EXISTS] <name>`
fn parse_drop_external_volume(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropExternalVolume { name, if_exists })
}

/// Parse `DESC[RIBE] EXTERNAL VOLUME <name>`
fn parse_describe_external_volume(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeExternalVolume { name })
}

/// Parse `SHOW EXTERNAL VOLUMES [LIKE '<pattern>']`
fn parse_show_external_volumes(parser: &mut Parser) -> Result<Statement, ParserError> {
    let filter = parser.parse_show_statement_filter()?;
    Ok(Statement::ShowExternalVolumes { filter })
}

/// Parse `ALTER FILE FORMAT [IF EXISTS] <name> ...`
fn parse_alter_file_format(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;

    let operation = if parser.parse_keywords(&[Keyword::RENAME, Keyword::TO]) {
        AlterFileFormatOperation::RenameTo(parser.parse_object_name(false)?)
    } else if parser.parse_keyword(Keyword::SET) {
        let options = parser.parse_key_value_options(false, &[Keyword::COMMENT], false)?;
        let comment = if parser.parse_keyword(Keyword::COMMENT) {
            parser.expect_token(&Token::Eq)?;
            Some(parser.parse_comment_value()?)
        } else {
            None
        };
        if options.options.is_empty() && comment.is_none() {
            return parser.expected(
                "at least one option after ALTER FILE FORMAT <name> SET",
                parser.peek_token(),
            );
        }
        AlterFileFormatOperation::Set { options, comment }
    } else if parser.parse_keyword(Keyword::UNSET) {
        let mut options = vec![];
        let mut unset_comment = false;
        loop {
            if parser.parse_keyword(Keyword::COMMENT) {
                unset_comment = true;
            } else {
                options.push(parser.parse_identifier()?);
            }
            if !parser.consume_token(&Token::Comma) {
                break;
            }
        }
        if options.is_empty() && !unset_comment {
            return parser.expected(
                "at least one option after ALTER FILE FORMAT <name> UNSET",
                parser.peek_token(),
            );
        }
        AlterFileFormatOperation::Unset {
            options,
            unset_comment,
        }
    } else {
        return parser.expected(
            "RENAME TO, SET, or UNSET after ALTER FILE FORMAT <name>",
            parser.peek_token(),
        );
    };

    Ok(Statement::AlterFileFormat {
        name,
        if_exists,
        operation,
    })
}

/// Parse `DROP FILE FORMAT [IF EXISTS] <name>`
fn parse_drop_file_format(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropFileFormat { name, if_exists })
}

/// Parse `DESC[RIBE] FILE FORMAT <name>`
fn parse_describe_file_format(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeFileFormat { name })
}

/// Parse `SHOW [TERSE] FILE FORMATS [ ... ]`
fn parse_show_file_formats(terse: bool, parser: &mut Parser) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowFileFormats {
        terse,
        show_options,
    })
}

/// Parse `SHOW [TERSE] STAGES [ ... ]`
fn parse_show_stages(terse: bool, parser: &mut Parser) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowStages {
        terse,
        show_options,
    })
}

/// Parse `SHOW [TERSE] USERS [ LIKE '<pattern>' ] [ STARTS WITH '<prefix>' ] [ LIMIT <n> [ FROM '<name>' ] ]`
fn parse_show_users(terse: bool, parser: &mut Parser) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowUsers {
        terse,
        show_options,
    })
}

/// Parse `CREATE [OR REPLACE] TAG [IF NOT EXISTS] <name>
///   [ ALLOWED_VALUES '<val>' [ , ... ] ] [ COMMENT = '<comment>' ]`
fn parse_create_tag(
    or_replace: bool,
    or_alter: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists =
        !or_alter && parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;

    let mut allowed_values = Vec::new();
    if parser.parse_keyword(Keyword::ALLOWED_VALUES) {
        loop {
            allowed_values.push(parser.parse_literal_string()?);
            if !parser.consume_token(&Token::Comma) {
                break;
            }
        }
    }

    let mut multi_value = None;
    let mut comment = None;
    let mut propagate = None;
    let mut on_conflict = None;
    loop {
        if !or_alter && multi_value.is_none() && parser.parse_keyword(Keyword::MULTI_VALUE) {
            parser.expect_token(&Token::Eq)?;
            multi_value = Some(parser.parse_boolean_string()?);
        } else if comment.is_none() && parser.parse_keyword(Keyword::COMMENT) {
            parser.expect_token(&Token::Eq)?;
            comment = Some(parser.parse_comment_value()?);
        } else if !or_alter && propagate.is_none() && parse_tag_keyword(parser, "PROPAGATE") {
            parser.expect_token(&Token::Eq)?;
            propagate = Some(parse_tag_config_value(parser)?);
        } else if !or_alter && on_conflict.is_none() && parse_tag_keyword(parser, "ON_CONFLICT") {
            parser.expect_token(&Token::Eq)?;
            on_conflict = Some(parse_tag_config_value(parser)?);
        } else {
            break;
        }
    }
    Ok(Statement::CreateTag {
        or_replace,
        or_alter,
        if_not_exists,
        name,
        allowed_values,
        multi_value,
        propagate,
        on_conflict,
        comment,
    })
}

fn parse_tag_keyword(parser: &mut Parser, name: &str) -> bool {
    if matches!(&parser.peek_token().token, Token::Word(word) if word.quote_style.is_none() && word.value.eq_ignore_ascii_case(name))
    {
        let _ = parser.next_token();
        true
    } else {
        false
    }
}

fn parse_tag_config_value(parser: &mut Parser) -> Result<String, ParserError> {
    if let Token::Word(word) = &parser.peek_token().token {
        if word.quote_style.is_none() {
            let value = word.value.to_uppercase();
            let _ = parser.next_token();
            return Ok(value);
        }
    }
    parser.parse_literal_string()
}

/// Parse a comma-separated list of `MASKING POLICY <name>` items, where the
/// `MASKING POLICY` keywords are repeated before each policy name.
fn parse_masking_policy_list(parser: &mut Parser) -> Result<Vec<ObjectName>, ParserError> {
    let mut policies = Vec::new();
    loop {
        parser.expect_keywords(&[Keyword::MASKING, Keyword::POLICY])?;
        policies.push(parser.parse_object_name(false)?);
        if !parser.consume_token(&Token::Comma) {
            break;
        }
    }
    Ok(policies)
}

/// Parse `ALTER TAG [IF EXISTS] <name> { RENAME TO <new_name>
///   | SET MASKING POLICY <p> [, MASKING POLICY <p> ...] [FORCE]
///   | UNSET MASKING POLICY <p> [, MASKING POLICY <p> ...] }`
fn parse_alter_tag(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let operation = if parser.parse_keyword(Keyword::SET) {
        if parser.parse_keyword(Keyword::ALLOWED_VALUES) {
            let values = parser.parse_comma_separated(|parser| parser.parse_literal_string())?;
            AlterTagOperation::SetAllowedValues { values }
        } else if parser.parse_keyword(Keyword::DATA) {
            parser.expect_keywords(&[Keyword::MOVEMENT, Keyword::POLICY])?;
            let policy = parser.parse_object_name(false)?;
            let force = parser.parse_keyword(Keyword::FORCE);
            AlterTagOperation::SetDataMovementPolicy { policy, force }
        } else if matches!(&parser.peek_token().token, Token::Word(word) if word.quote_style.is_none() && ["MULTI_VALUE", "COMMENT", "PROPAGATE", "ON_CONFLICT"].iter().any(|name| word.value.eq_ignore_ascii_case(name)))
        {
            let mut propagate = None;
            let mut on_conflict = None;
            let mut multi_value = None;
            let mut comment = None;
            loop {
                if propagate.is_none() && parse_tag_keyword(parser, "PROPAGATE") {
                    parser.expect_token(&Token::Eq)?;
                    propagate = Some(parse_tag_config_value(parser)?);
                } else if on_conflict.is_none() && parse_tag_keyword(parser, "ON_CONFLICT") {
                    parser.expect_token(&Token::Eq)?;
                    on_conflict = Some(parse_tag_config_value(parser)?);
                } else if multi_value.is_none() && parser.parse_keyword(Keyword::MULTI_VALUE) {
                    parser.expect_token(&Token::Eq)?;
                    multi_value = Some(parser.parse_boolean_string()?);
                } else if comment.is_none() && parser.parse_keyword(Keyword::COMMENT) {
                    parser.expect_token(&Token::Eq)?;
                    comment = Some(parser.parse_comment_value()?);
                } else {
                    break;
                }
                if parser.peek_token().token == Token::Comma
                    && matches!(&parser.peek_nth_token_ref(1).token, Token::Word(word) if word.quote_style.is_none() && ["MULTI_VALUE", "COMMENT", "PROPAGATE", "ON_CONFLICT"].iter().any(|name| word.value.eq_ignore_ascii_case(name)))
                {
                    let _ = parser.next_token();
                }
            }
            if propagate.is_none() && on_conflict.is_none() {
                if let Some(enabled) = multi_value {
                    AlterTagOperation::SetMultiValue { enabled, comment }
                } else {
                    return parser.expected("MULTI_VALUE", parser.peek_token());
                }
            } else {
                AlterTagOperation::SetPropagation {
                    propagate,
                    on_conflict,
                    multi_value,
                    comment,
                }
            }
        } else {
            let policies = parse_masking_policy_list(parser)?;
            let force = parser.parse_keyword(Keyword::FORCE);
            AlterTagOperation::SetMaskingPolicy { policies, force }
        }
    } else if parser.parse_keyword(Keyword::UNSET) {
        if matches!(&parser.peek_token().token, Token::Word(word) if word.quote_style.is_none() && ["PROPAGATE", "ON_CONFLICT"].iter().any(|name| word.value.eq_ignore_ascii_case(name)))
        {
            let mut propagate = false;
            let mut on_conflict = false;
            loop {
                if parse_tag_keyword(parser, "PROPAGATE") {
                    propagate = true;
                } else if parse_tag_keyword(parser, "ON_CONFLICT") {
                    on_conflict = true;
                } else {
                    return parser.expected("PROPAGATE or ON_CONFLICT", parser.peek_token());
                }
                if !parser.consume_token(&Token::Comma) {
                    break;
                }
            }
            return Ok(Statement::AlterTag {
                if_exists,
                name,
                operation: AlterTagOperation::UnsetPropagation {
                    propagate,
                    on_conflict,
                },
            });
        }
        if parser.parse_keyword(Keyword::ALLOWED_VALUES) {
            return Ok(Statement::AlterTag {
                if_exists,
                name,
                operation: AlterTagOperation::UnsetAllowedValues,
            });
        }
        if parser.parse_keyword(Keyword::MULTI_VALUE) {
            return Ok(Statement::AlterTag {
                if_exists,
                name,
                operation: AlterTagOperation::UnsetMultiValue,
            });
        }
        if parser.parse_keywords(&[Keyword::DATA, Keyword::MOVEMENT, Keyword::POLICY]) {
            return Ok(Statement::AlterTag {
                if_exists,
                name,
                operation: AlterTagOperation::UnsetDataMovementPolicy {
                    policy: parser.parse_object_name(false)?,
                },
            });
        }
        if matches!(
            &parser.peek_token().token,
            Token::Word(word) if word.quote_style.is_none() && word.value.eq_ignore_ascii_case("DCM")
        ) && matches!(
            &parser.peek_nth_token_ref(1).token,
            Token::Word(word) if word.quote_style.is_none() && word.value.eq_ignore_ascii_case("PROJECT")
        ) {
            let _ = parser.next_token();
            let _ = parser.next_token();
            AlterTagOperation::UnsetDcmProject
        } else {
            let policies = parse_masking_policy_list(parser)?;
            AlterTagOperation::UnsetMaskingPolicy { policies }
        }
    } else if parser.parse_keyword(Keyword::ADD) {
        parser.expect_keyword(Keyword::ALLOWED_VALUES)?;
        let values = parser.parse_comma_separated(|parser| parser.parse_literal_string())?;
        AlterTagOperation::AddAllowedValues { values }
    } else if parser.parse_keyword(Keyword::DROP) {
        parser.expect_keyword(Keyword::ALLOWED_VALUES)?;
        let values = parser.parse_comma_separated(|parser| parser.parse_literal_string())?;
        AlterTagOperation::DropAllowedValues { values }
    } else {
        parser.expect_keywords(&[Keyword::RENAME, Keyword::TO])?;
        let new_name = parser.parse_object_name(false)?;
        AlterTagOperation::RenameTo { new_name }
    };
    Ok(Statement::AlterTag {
        if_exists,
        name,
        operation,
    })
}

/// Parse `ALTER ALERT [IF EXISTS] <name> <operation>` (the non-tag forms;
/// `SET TAG` / `UNSET TAG` are intercepted earlier and routed to the shared
/// object-tag machinery). Operations: `RESUME`, `SUSPEND`, `SET <options>`,
/// `UNSET <keys>`, `MODIFY CONDITION EXISTS (<query>)`, `MODIFY ACTION <stmt>`.
fn parse_alter_alert(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let operation = if parser.parse_keywords(&[Keyword::FROM, Keyword::TEMPLATE]) {
        let template = parser.parse_identifier()?;
        parser.expect_keyword_is(Keyword::SET)?;
        AlterAlertOperation::FromTemplate {
            template,
            options: parser.parse_key_value_options(false, &[], false)?,
        }
    } else if parser.parse_keyword(Keyword::RESUME) {
        AlterAlertOperation::Resume
    } else if parser.parse_keyword(Keyword::SUSPEND) {
        AlterAlertOperation::Suspend
    } else if parser.parse_keyword(Keyword::SET) {
        AlterAlertOperation::Set(parser.parse_key_value_options(false, &[], false)?)
    } else if parser.parse_keyword(Keyword::UNSET) {
        AlterAlertOperation::Unset(parser.parse_comma_separated(Parser::parse_identifier)?)
    } else if parser.parse_keyword(Keyword::MODIFY) {
        if parser.parse_keyword(Keyword::CONDITION) {
            // `MODIFY CONDITION EXISTS (<query>)` — the `EXISTS ( … )` wrapper is
            // surface syntax; the inner query is what gets stored (recovered
            // verbatim from the raw SQL at rewrite time).
            parser.expect_keyword_is(Keyword::EXISTS)?;
            parser.expect_token(&Token::LParen)?;
            let query = Box::new(parser.parse_statement()?);
            parser.expect_token(&Token::RParen)?;
            AlterAlertOperation::ModifyCondition(query)
        } else if parser.parse_keyword(Keyword::ACTION) {
            AlterAlertOperation::ModifyAction(Box::new(parser.parse_statement()?))
        } else {
            return parser.expected("CONDITION or ACTION after MODIFY", parser.peek_token());
        }
    } else {
        return parser.expected(
            "RESUME, SUSPEND, SET, UNSET, or MODIFY after ALTER ALERT",
            parser.peek_token(),
        );
    };
    Ok(Statement::AlterAlert {
        if_exists,
        name,
        operation,
    })
}

/// Parse `DROP TAG [IF EXISTS] <name>`
fn parse_drop_tag(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropTag { name, if_exists })
}

/// Parse the tail of `ALTER <object_type> <name> { SET TAG <t> = '<v>' [, ...]
/// | UNSET TAG <t> [, ...] }` after the object-type keyword has been consumed.
fn parse_alter_object_set_tags(
    parser: &mut Parser,
    object_type: ObjectType,
) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let object_name = parser.parse_object_name(false)?;
    parse_alter_tag_actions(parser, object_type, if_exists, object_name)
}

fn parse_alter_tag_actions(
    parser: &mut Parser,
    object_type: ObjectType,
    if_exists: bool,
    object_name: ObjectName,
) -> Result<Statement, ParserError> {
    let unset = matches!(
        parser.expect_one_of_keywords(&[Keyword::SET, Keyword::UNSET])?,
        Keyword::UNSET
    );
    parser.expect_keyword(Keyword::TAG)?;

    let mut set_tags = Vec::new();
    let mut unset_tags = Vec::new();
    if unset {
        loop {
            unset_tags.push(parser.parse_object_name(false)?);
            if !parser.consume_token(&Token::Comma) {
                break;
            }
        }
    } else {
        loop {
            let key = parser.parse_object_name(false)?;
            parser.expect_token(&Token::Eq)?;
            let value = parser.parse_literal_string()?;
            set_tags.push(Tag::new(key, value));
            if !parser.consume_token(&Token::Comma) {
                break;
            }
        }
    }

    Ok(Statement::SetTags {
        object_type,
        object_name,
        if_exists,
        unset,
        set_tags,
        unset_tags,
    })
}

/// Parse the non-tag Snowflake `ALTER ROLE [IF EXISTS] <name>` account-role
/// forms: `RENAME TO <new_name>`, `SET COMMENT = '<text>'`, `UNSET COMMENT`.
/// `IF EXISTS` is accepted and consumed here; the leading `ALTER ROLE` keywords
/// are consumed by the caller. Any other trailing shape returns an error so the
/// enclosing `maybe_parse` backtracks and the form falls through to the generic
/// grammar.
fn parse_alter_role(parser: &mut Parser) -> Result<Statement, ParserError> {
    let _if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_identifier()?;

    let operation = if parser.parse_keyword(Keyword::RENAME) {
        parser.expect_keyword_is(Keyword::TO)?;
        let role_name = parser.parse_identifier()?;
        AlterRoleOperation::RenameRole { role_name }
    } else if parser.parse_keyword(Keyword::SET) {
        parser.expect_keyword_is(Keyword::COMMENT)?;
        parser.expect_token(&Token::Eq)?;
        if parser.parse_keyword(Keyword::NULL) {
            AlterRoleOperation::UnsetComment
        } else {
            let comment = parser.parse_literal_string()?;
            AlterRoleOperation::SetComment { comment }
        }
    } else if parser.parse_keyword(Keyword::UNSET) {
        parser.expect_keyword_is(Keyword::COMMENT)?;
        AlterRoleOperation::UnsetComment
    } else {
        return parser.expected("RENAME, SET COMMENT, or UNSET COMMENT", parser.peek_token());
    };

    Ok(Statement::AlterRole { name, operation })
}

/// Parse the Snowflake `ALTER DATABASE ROLE [IF EXISTS] <name>` forms:
/// `RENAME TO <new_name>`, `SET COMMENT = '<text>'`, `UNSET COMMENT`. Both the
/// altered name and a rename target may be database-qualified. The leading
/// `ALTER DATABASE ROLE` keywords are consumed by the caller. Any other trailing
/// shape returns an error so the enclosing `maybe_parse` backtracks.
fn parse_alter_database_role(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;

    let operation = if parser.parse_keyword(Keyword::RENAME) {
        parser.expect_keyword_is(Keyword::TO)?;
        let new_name = parser.parse_object_name(false)?;
        AlterDatabaseRoleOperation::RenameTo { new_name }
    } else if parser.parse_keyword(Keyword::SET) {
        parser.expect_keyword_is(Keyword::COMMENT)?;
        parser.expect_token(&Token::Eq)?;
        if parser.parse_keyword(Keyword::NULL) {
            AlterDatabaseRoleOperation::UnsetComment
        } else {
            let comment = parser.parse_literal_string()?;
            AlterDatabaseRoleOperation::SetComment { comment }
        }
    } else if parser.parse_keyword(Keyword::UNSET) {
        parser.expect_keyword_is(Keyword::COMMENT)?;
        AlterDatabaseRoleOperation::UnsetComment
    } else {
        return parser.expected("RENAME, SET COMMENT, or UNSET COMMENT", parser.peek_token());
    };

    Ok(Statement::AlterDatabaseRole {
        if_exists,
        name,
        operation,
    })
}

fn parse_alter_application_role(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let operation = if parser.parse_keyword(Keyword::RENAME) {
        parser.expect_keyword_is(Keyword::TO)?;
        AlterDatabaseRoleOperation::RenameTo {
            new_name: parser.parse_object_name(false)?,
        }
    } else if parser.parse_keyword(Keyword::SET) {
        parser.expect_keyword_is(Keyword::COMMENT)?;
        parser.expect_token(&Token::Eq)?;
        AlterDatabaseRoleOperation::SetComment {
            comment: parser.parse_literal_string()?,
        }
    } else if parser.parse_keyword(Keyword::UNSET) {
        parser.expect_keyword_is(Keyword::COMMENT)?;
        AlterDatabaseRoleOperation::UnsetComment
    } else {
        return parser.expected("RENAME, SET COMMENT, or UNSET COMMENT", parser.peek_token());
    };
    Ok(Statement::AlterApplicationRole {
        if_exists,
        name,
        operation,
    })
}

/// Parse `SHOW [TERSE] TAGS [ ... ]`
fn parse_show_tags(terse: bool, parser: &mut Parser) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowTags {
        terse,
        show_options,
    })
}

/// Parse `SHOW [TERSE] SEQUENCES [ ... ]`
fn parse_show_sequences(terse: bool, parser: &mut Parser) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowSequences {
        terse,
        show_options,
    })
}

/// Parse `SHOW [TERSE] { PRIMARY | IMPORTED | EXPORTED } KEYS [ ... ]`
fn parse_show_keys(
    kind: ShowKeysKind,
    terse: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    parser.expect_keyword(Keyword::KEYS)?;
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowKeys {
        kind,
        terse,
        show_options,
    })
}

/// Parse `DESC[RIBE] WAREHOUSE <name>`
fn parse_describe_warehouse(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeWarehouse { name })
}

/// Parse `CREATE [OR REPLACE] ROW ACCESS POLICY [IF NOT EXISTS] <name>
///   AS (<arg> <type>[, ...]) RETURNS <type> -> <body>`
fn parse_create_row_access_policy(
    or_replace: bool,
    or_alter: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    parser.expect_keyword_is(Keyword::AS)?;
    parser.expect_token(&Token::LParen)?;
    let args = if parser.peek_token().token == Token::RParen {
        vec![]
    } else {
        parser.parse_comma_separated(|p| {
            let arg_name = p.parse_identifier()?;
            let data_type = p.parse_data_type()?;
            Ok(OperateFunctionArg {
                mode: None,
                name: Some(arg_name),
                data_type,
                default_expr: None,
            })
        })?
    };
    parser.expect_token(&Token::RParen)?;
    parser.expect_keyword_is(Keyword::RETURNS)?;
    let return_type = parser.parse_data_type()?;
    parser.expect_token(&Token::Arrow)?;
    let policy_expr = parser.parse_expr()?;
    let comment = if parser.parse_keyword(Keyword::COMMENT) {
        parser.expect_token(&Token::Eq)?;
        Some(parse_row_access_policy_comment(parser)?)
    } else {
        None
    };
    Ok(Statement::CreateRowAccessPolicy {
        or_replace,
        or_alter,
        if_not_exists,
        name,
        args,
        return_type,
        policy_expr,
        comment,
    })
}

/// Parse `ALTER ROW ACCESS POLICY [IF EXISTS] <name> RENAME TO <new_name>`
fn parse_alter_row_access_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let operation = if parser.parse_keywords(&[Keyword::SET, Keyword::BODY]) {
        parser.expect_token(&Token::Arrow)?;
        crate::ast::AlterRowAccessPolicyOperation::SetBody {
            body: parser.parse_expr()?,
        }
    } else if parser.parse_keywords(&[Keyword::SET, Keyword::COMMENT]) {
        parser.expect_token(&Token::Eq)?;
        if parser.parse_keyword(Keyword::NULL) {
            crate::ast::AlterRowAccessPolicyOperation::UnsetComment
        } else {
            crate::ast::AlterRowAccessPolicyOperation::SetComment {
                comment: parse_row_access_policy_comment(parser)?,
            }
        }
    } else if parser.parse_keywords(&[Keyword::UNSET, Keyword::COMMENT]) {
        crate::ast::AlterRowAccessPolicyOperation::UnsetComment
    } else {
        parser.expect_keywords(&[Keyword::RENAME, Keyword::TO])?;
        crate::ast::AlterRowAccessPolicyOperation::RenameTo {
            new_name: parser.parse_object_name(false)?,
        }
    };
    Ok(Statement::AlterRowAccessPolicy {
        if_exists,
        name,
        operation,
    })
}

fn parse_row_access_policy_comment(parser: &mut Parser) -> Result<String, ParserError> {
    let unquoted = matches!(parser.peek_token_ref().token,
        Token::Word(ref word) if word.quote_style.is_none());
    let comment = parser.parse_literal_string()?;
    Ok(if unquoted {
        comment.to_uppercase()
    } else {
        comment
    })
}

/// Parse `DROP ROW ACCESS POLICY [IF EXISTS] <name>`
fn parse_drop_row_access_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropRowAccessPolicy { if_exists, name })
}

/// Parse `DESC[RIBE] ROW ACCESS POLICY <name>`
fn parse_describe_row_access_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeRowAccessPolicy { name })
}

/// Parse `SHOW ROW ACCESS POLICIES [LIKE '<pattern>'] [IN <scope>]`
fn parse_show_row_access_policies(parser: &mut Parser) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options_with_limit(|parser| {
        if parser.parse_keyword(Keyword::LIMIT) {
            parser.parse_prefix().map(Some)
        } else {
            Ok(None)
        }
    })?;
    Ok(Statement::ShowRowAccessPolicies { show_options })
}

/// Parse `CREATE [OR REPLACE] MASKING POLICY [IF NOT EXISTS] <name>
///   AS (<arg> <type>[, ...]) RETURNS <type> -> <body> [COMMENT = '<comment>']`
fn parse_create_masking_policy(
    or_replace: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    parser.expect_keyword_is(Keyword::AS)?;
    parser.expect_token(&Token::LParen)?;
    let args = parser.parse_comma_separated(|p| {
        let arg_name = p.parse_identifier()?;
        let data_type = p.parse_data_type()?;
        Ok(OperateFunctionArg {
            mode: None,
            name: Some(arg_name),
            data_type,
            default_expr: None,
        })
    })?;
    parser.expect_token(&Token::RParen)?;
    parser.expect_keyword_is(Keyword::RETURNS)?;
    let return_type = parser.parse_data_type()?;
    parser.expect_token(&Token::Arrow)?;
    let policy_expr = parser.parse_expr()?;
    let comment = if parser.parse_keyword(Keyword::COMMENT) {
        parser.expect_token(&Token::Eq)?;
        Some(parser.parse_comment_value()?)
    } else {
        None
    };
    let exempt_other_policies = if parser.parse_keyword(Keyword::EXEMPT_OTHER_POLICIES) {
        parser.expect_token(&Token::Eq)?;
        Some(parse_bool_literal(parser)?)
    } else {
        None
    };
    Ok(Statement::CreateMaskingPolicy {
        or_replace,
        if_not_exists,
        name,
        args,
        return_type,
        policy_expr,
        comment,
        exempt_other_policies,
    })
}

/// Parse `ALTER MASKING POLICY [IF EXISTS] <name>
///   { SET BODY -> <expr> | RENAME TO <name> | SET COMMENT = '<comment>' | UNSET COMMENT }`
fn parse_alter_masking_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let operation = if parser.parse_keywords(&[Keyword::SET, Keyword::TAG]) {
        AlterMaskingPolicyOperation::SetTags {
            tags: parser.parse_comma_separated(Parser::parse_tag)?,
        }
    } else if parser.parse_keywords(&[Keyword::UNSET, Keyword::TAG]) {
        AlterMaskingPolicyOperation::UnsetTags {
            tags: parser.parse_comma_separated(|parser| parser.parse_object_name(false))?,
        }
    } else if parser.parse_keywords(&[Keyword::SET, Keyword::BODY]) {
        parser.expect_token(&Token::Arrow)?;
        AlterMaskingPolicyOperation::SetBody {
            body: parser.parse_expr()?,
        }
    } else if parser.parse_keywords(&[Keyword::RENAME, Keyword::TO]) {
        AlterMaskingPolicyOperation::RenameTo {
            new_name: parser.parse_object_name(false)?,
        }
    } else if parser.parse_keywords(&[Keyword::SET, Keyword::COMMENT]) {
        parser.expect_token(&Token::Eq)?;
        if parser.parse_keyword(Keyword::NULL) {
            AlterMaskingPolicyOperation::UnsetComment
        } else {
            AlterMaskingPolicyOperation::SetComment {
                comment: parser.parse_comment_value()?,
            }
        }
    } else if parser.parse_keywords(&[Keyword::UNSET, Keyword::COMMENT]) {
        AlterMaskingPolicyOperation::UnsetComment
    } else {
        return parser.expected_ref(
            "SET BODY, RENAME TO, SET COMMENT, or UNSET COMMENT",
            parser.peek_token_ref(),
        );
    };
    Ok(Statement::AlterMaskingPolicy {
        if_exists,
        name,
        operation,
    })
}

/// Parse `ALTER TOKENIZATION POLICY [IF EXISTS] <name>
///   { SET BODY -> <expr> | SET COMMENT = '<comment>' | UNSET COMMENT }`
fn parse_alter_tokenization_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let operation = if parser.parse_keywords(&[Keyword::SET, Keyword::COMMENT]) {
        parser.expect_token(&Token::Eq)?;
        AlterTokenizationPolicyOperation::SetComment {
            comment: parse_tokenization_comment(parser)?,
        }
    } else if parser.parse_keywords(&[Keyword::SET, Keyword::BODY]) {
        parser.expect_token(&Token::Arrow)?;
        AlterTokenizationPolicyOperation::SetBody {
            body: parser.parse_expr()?,
        }
    } else if parser.parse_keywords(&[Keyword::UNSET, Keyword::COMMENT]) {
        AlterTokenizationPolicyOperation::UnsetComment
    } else {
        return parser.expected_ref(
            "SET BODY, SET COMMENT, or UNSET COMMENT",
            parser.peek_token_ref(),
        );
    };
    Ok(Statement::AlterTokenizationPolicy {
        if_exists,
        name,
        operation,
    })
}

/// Parse the `COMMENT` operand of `ALTER TOKENIZATION POLICY … SET COMMENT`.
/// A single- or dollar-quoted string is taken verbatim; `NULL` clears the
/// comment; a bare word is folded to upper case (Snowflake accepts an
/// unquoted identifier as the comment text).
fn parse_tokenization_comment(parser: &mut Parser) -> Result<Option<String>, ParserError> {
    let token = parser.next_token();
    match token.token {
        Token::SingleQuotedString(value) => Ok(Some(value)),
        Token::DollarQuotedString(value) if value.tag.is_none() => Ok(Some(value.value)),
        Token::Word(word) if word.quote_style.is_none() => {
            Ok(if word.value.eq_ignore_ascii_case("NULL") {
                None
            } else {
                Some(word.value.to_ascii_uppercase())
            })
        }
        _ => parser.expected("string literal", token),
    }
}

/// Parse `DROP MASKING POLICY [IF EXISTS] <name>`
fn parse_drop_masking_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropMaskingPolicy { if_exists, name })
}

/// Parse `DESC[RIBE] MASKING POLICY <name>`
fn parse_describe_masking_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeMaskingPolicy { name })
}

/// Parse `SHOW MASKING POLICIES [LIKE '<pattern>'] [IN <scope>]`
fn parse_show_masking_policies(parser: &mut Parser) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowMaskingPolicies { show_options })
}

/// Parse `CREATE [OR REPLACE] PASSWORD POLICY [IF NOT EXISTS] <name>
///   [ <property> = <value> ... ] [ COMMENT = '<comment>' ]`. Properties are a
/// space-separated `KEY = VALUE` bag (ADR 094 §1).
fn parse_create_password_policy(
    or_replace: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let options = parser.parse_key_value_options(false, &[], false)?;
    Ok(Statement::CreatePasswordPolicy {
        or_replace,
        if_not_exists,
        name,
        options,
    })
}

/// Parse `ALTER PASSWORD POLICY [IF EXISTS] <name>
///   { SET <prop> = <v> [, ...] | UNSET <prop> [, ...] | RENAME TO <name> }`.
/// `SET` / `UNSET` are comma-separated for this kind (ADR 094 §1).
fn parse_alter_password_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let operation = if parser.parse_keywords(&[Keyword::RENAME, Keyword::TO]) {
        AlterPasswordPolicyOperation::RenameTo {
            new_name: parser.parse_object_name(false)?,
        }
    } else if parser.parse_keyword(Keyword::SET) {
        AlterPasswordPolicyOperation::Set(parser.parse_key_value_options(false, &[], false)?)
    } else if parser.parse_keyword(Keyword::UNSET) {
        AlterPasswordPolicyOperation::Unset(parser.parse_comma_separated(Parser::parse_identifier)?)
    } else {
        return parser.expected_ref("SET, UNSET, or RENAME TO", parser.peek_token_ref());
    };
    Ok(Statement::AlterPasswordPolicy {
        if_exists,
        name,
        operation,
    })
}

/// Parse `DROP PASSWORD POLICY [IF EXISTS] <name>`
fn parse_drop_password_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropPasswordPolicy { if_exists, name })
}

/// Parse `DESC[RIBE] PASSWORD POLICY <name>`
fn parse_describe_password_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribePasswordPolicy { name })
}

/// Parse the optional `ON { ACCOUNT | USER <name> }` entity scope that follows
/// the SHOW options on the entity-scoped `SHOW <kind> POLICIES` form.
fn maybe_parse_show_policy_on_entity(
    parser: &mut Parser,
) -> Result<Option<ShowPolicyEntity>, ParserError> {
    if !parser.parse_keyword(Keyword::ON) {
        return Ok(None);
    }
    if parser.parse_keyword(Keyword::ACCOUNT) {
        Ok(Some(ShowPolicyEntity::Account))
    } else if parser.parse_keyword(Keyword::USER) {
        Ok(Some(ShowPolicyEntity::User(
            parser.parse_object_name(false)?,
        )))
    } else {
        parser.expected_ref("ACCOUNT or USER", parser.peek_token_ref())
    }
}

/// Parse `SHOW PASSWORD POLICIES [LIKE '<pattern>'] [IN <scope> | ON <entity>]`
fn parse_show_password_policies(parser: &mut Parser) -> Result<Statement, ParserError> {
    let mut show_options = parser.parse_show_stmt_options()?;
    let on_entity = maybe_parse_show_policy_on_entity(parser)?;
    if on_entity.is_some() {
        show_options.starts_with = parser
            .maybe_parse_show_stmt_starts_with()?
            .or(show_options.starts_with);
        show_options.limit = parser.maybe_parse_show_stmt_limit()?.or(show_options.limit);
    }
    Ok(Statement::ShowPasswordPolicies {
        show_options,
        on_entity,
    })
}

/// Reduce an object name to a single identifier, erroring on qualified names.
/// Used for semantic-view aliases and relationship table references, which are
/// always simple identifiers.
fn semantic_view_ident(name: ObjectName) -> Result<Ident, ParserError> {
    match name.0.as_slice() {
        [ObjectNamePart::Identifier(ident)] => Ok(ident.clone()),
        _ => Err(ParserError::ParserError(format!(
            "expected a single identifier, found {name}"
        ))),
    }
}

/// Consume the next token if it is a non-quoted word matching `text`
/// (case-insensitive). Used for semantic-view clause lead-ins that are not
/// reserved keywords (`CORTEX`, `MAX_STALENESS`, `AI_*`).
fn consume_semantic_word(parser: &mut Parser, text: &str) -> bool {
    if let Token::Word(w) = &parser.peek_token_ref().token {
        if w.quote_style.is_none() && w.value.eq_ignore_ascii_case(text) {
            parser.advance_token();
            return true;
        }
    }
    false
}

/// Capture the raw contents of a `( ... )` group verbatim, balancing nested
/// parentheses, and return them re-rendered from the tokens. Used to carry
/// opaque clause bodies (`AI_VERIFIED_QUERIES`) without modelling their grammar.
fn parse_semantic_view_opaque_paren(parser: &mut Parser) -> Result<String, ParserError> {
    parser.expect_token(&Token::LParen)?;
    let mut depth = 1usize;
    let mut parts: Vec<String> = Vec::new();
    loop {
        let token = parser.next_token();
        match token.token {
            Token::LParen => {
                depth += 1;
                parts.push("(".to_string());
            }
            Token::RParen => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
                parts.push(")".to_string());
            }
            Token::EOF => {
                return parser.expected_ref("closing ')'", parser.peek_token_ref());
            }
            other => parts.push(other.to_string()),
        }
    }
    Ok(parts.join(" "))
}

/// Parse a parenthesized, comma-separated list using `f` for each element.
fn parse_semantic_view_paren_list<T, F>(parser: &mut Parser, f: F) -> Result<Vec<T>, ParserError>
where
    F: FnMut(&mut Parser) -> Result<T, ParserError>,
{
    parser.expect_token(&Token::LParen)?;
    let items = parser.parse_comma_separated(f)?;
    parser.expect_token(&Token::RParen)?;
    Ok(items)
}

/// Parse one `importDef` in the `IMPORTS ( ... )` clause:
/// `<name> [METRICS (...)] [FACTS (...)] [DIMENSIONS (...)]
///  [AI_SQL_GENERATION {INCLUDE|IGNORE}] [AI_QUESTION_CATEGORIZATION ...]
///  [AI_VERIFIED_QUERIES ...]`.
fn parse_semantic_view_import(parser: &mut Parser) -> Result<SemanticViewImport, ParserError> {
    let name = parser.parse_object_name(false)?;
    let mut metrics = None;
    let mut facts = None;
    let mut dimensions = None;
    let mut ai_sql_generation = None;
    let mut ai_question_categorization = None;
    let mut ai_verified_queries = None;
    loop {
        if metrics.is_none() && parser.parse_keyword(Keyword::METRICS) {
            metrics = Some(parse_semantic_view_paren_list(
                parser,
                parse_semantic_view_import_selector,
            )?);
        } else if facts.is_none() && parser.parse_keyword(Keyword::FACTS) {
            facts = Some(parse_semantic_view_paren_list(
                parser,
                parse_semantic_view_import_selector,
            )?);
        } else if dimensions.is_none() && parser.parse_keyword(Keyword::DIMENSIONS) {
            dimensions = Some(parse_semantic_view_paren_list(
                parser,
                parse_semantic_view_import_selector,
            )?);
        } else if ai_sql_generation.is_none()
            && consume_semantic_word(parser, "AI_SQL_GENERATION")
        {
            ai_sql_generation = Some(parse_semantic_view_import_ai_action(parser)?);
        } else if ai_question_categorization.is_none()
            && consume_semantic_word(parser, "AI_QUESTION_CATEGORIZATION")
        {
            ai_question_categorization = Some(parse_semantic_view_import_ai_action(parser)?);
        } else if ai_verified_queries.is_none()
            && consume_semantic_word(parser, "AI_VERIFIED_QUERIES")
        {
            ai_verified_queries = Some(parse_semantic_view_import_ai_action(parser)?);
        } else {
            break;
        }
    }
    Ok(SemanticViewImport {
        name,
        metrics,
        facts,
        dimensions,
        ai_sql_generation,
        ai_question_categorization,
        ai_verified_queries,
    })
}

/// Parse one `calculation_selector`: `*`, `<table_alias>.*`, or
/// `[<table_alias>.]<name>`.
fn parse_semantic_view_import_selector(
    parser: &mut Parser,
) -> Result<SemanticViewImportSelector, ParserError> {
    if parser.consume_token(&Token::Mul) {
        return Ok(SemanticViewImportSelector::All);
    }
    let first = parser.parse_identifier()?;
    if parser.consume_token(&Token::Period) {
        if parser.consume_token(&Token::Mul) {
            return Ok(SemanticViewImportSelector::TableAll(first));
        }
        let name = parser.parse_identifier()?;
        return Ok(SemanticViewImportSelector::Name {
            table_alias: Some(first),
            name,
        });
    }
    Ok(SemanticViewImportSelector::Name {
        table_alias: None,
        name: first,
    })
}

/// Parse `{ INCLUDE | IGNORE }` following an `AI_*` import clause.
fn parse_semantic_view_import_ai_action(
    parser: &mut Parser,
) -> Result<SemanticViewImportAiAction, ParserError> {
    if consume_semantic_word(parser, "INCLUDE") {
        Ok(SemanticViewImportAiAction::Include)
    } else if consume_semantic_word(parser, "IGNORE") {
        Ok(SemanticViewImportAiAction::Ignore)
    } else {
        parser.expected_ref("INCLUDE or IGNORE", parser.peek_token_ref())
    }
}

/// Parse `[=] ( 'synonym' [ , ... ] )` following `WITH SYNONYMS`.
fn parse_semantic_view_synonyms(parser: &mut Parser) -> Result<Vec<String>, ParserError> {
    let _ = parser.consume_token(&Token::Eq);
    parse_semantic_view_paren_list(parser, |p| p.parse_literal_string())
}

/// Parse a single `<tag_name> = '<tag_value>'` entry.
fn parse_semantic_view_tag(parser: &mut Parser) -> Result<Tag, ParserError> {
    let key = parser.parse_object_name(false)?;
    parser.expect_token(&Token::Eq)?;
    let value = parser.parse_literal_string()?;
    Ok(Tag::new(key, value))
}

/// Parse `( <tag_name> = '<value>' [ , ... ] )` following `[WITH] TAG`.
fn parse_semantic_view_tag_list(parser: &mut Parser) -> Result<Vec<Tag>, ParserError> {
    parse_semantic_view_paren_list(parser, parse_semantic_view_tag)
}

/// Parse a logical table element in the `TABLES ( ... )` clause.
fn parse_semantic_view_table(parser: &mut Parser) -> Result<SemanticViewTable, ParserError> {
    let first = parser.parse_object_name(false)?;
    let (alias, source) = if parser.parse_keyword(Keyword::AS) {
        let alias = Some(semantic_view_ident(first)?);
        let source = if parser.peek_token().token == Token::LParen {
            let open = AttachedToken(parser.next_token());
            let query = parser.parse_query()?;
            let close = AttachedToken(parser.expect_token(&Token::RParen)?);
            SemanticViewTableSource::Inline { query, open, close }
        } else {
            SemanticViewTableSource::Physical(parser.parse_object_name(false)?)
        };
        (alias, source)
    } else {
        (None, SemanticViewTableSource::Physical(first))
    };

    let mut primary_key = Vec::new();
    let mut unique = Vec::new();
    let mut distinct_ranges = Vec::new();
    let mut synonyms = Vec::new();
    let mut tags = Vec::new();
    let mut comment = None;
    loop {
        if primary_key.is_empty() && parser.parse_keywords(&[Keyword::PRIMARY, Keyword::KEY]) {
            primary_key = parser.parse_parenthesized_column_list(IsOptional::Mandatory, false)?;
        } else if parser.parse_keyword(Keyword::UNIQUE) {
            unique.push(parser.parse_parenthesized_column_list(IsOptional::Mandatory, false)?);
        } else if parser.peek_keyword(Keyword::CONSTRAINT) || parser.peek_keyword(Keyword::DISTINCT)
        {
            let name = if parser.parse_keyword(Keyword::CONSTRAINT) {
                if parser.peek_keyword(Keyword::DISTINCT) {
                    return parser.expected("constraint name", parser.peek_token());
                }
                Some(parser.parse_identifier()?)
            } else {
                None
            };
            parser.expect_keywords(&[Keyword::DISTINCT, Keyword::RANGE, Keyword::BETWEEN])?;
            let start = parser.parse_identifier()?;
            parser.expect_keyword(Keyword::AND)?;
            let end = parser.parse_identifier()?;
            parser.expect_keyword(Keyword::EXCLUSIVE)?;
            distinct_ranges.push(SemanticViewDistinctRange { name, start, end });
        } else if synonyms.is_empty()
            && (parser.parse_keywords(&[Keyword::WITH, Keyword::SYNONYMS])
                || parser.parse_keyword(Keyword::SYNONYMS))
        {
            synonyms = parse_semantic_view_synonyms(parser)?;
        } else if tags.is_empty()
            && (parser.parse_keywords(&[Keyword::WITH, Keyword::TAG])
                || parser.parse_keyword(Keyword::TAG))
        {
            tags = parse_semantic_view_tag_list(parser)?;
        } else if comment.is_none() && parser.parse_keyword(Keyword::COMMENT) {
            parser.expect_token(&Token::Eq)?;
            comment = Some(parser.parse_literal_string()?);
        } else {
            break;
        }
    }

    Ok(SemanticViewTable {
        alias,
        source,
        primary_key,
        unique,
        distinct_ranges,
        synonyms,
        tags,
        comment,
    })
}

/// Parse one declaration in the `VARIABLES ( ... )` clause:
/// `<name> <data_type> [ DEFAULT <expr> ]`.
fn parse_semantic_view_variable(
    parser: &mut Parser,
) -> Result<SemanticViewVariable, ParserError> {
    let name = parser.parse_identifier()?;
    let data_type = parser.parse_data_type()?;
    let default_value = if parser.parse_keyword(Keyword::DEFAULT) {
        Some(parser.parse_expr()?)
    } else {
        None
    };
    Ok(SemanticViewVariable {
        name,
        data_type,
        default_value,
    })
}

/// Parse a relationship element in the `RELATIONSHIPS ( ... )` clause:
/// `[ <identifier> AS ] <table> ( <col> [ , ... ] ) REFERENCES <ref_table> [ ( <col> [ , ... ] ) ]`.
fn parse_semantic_view_relationship(
    parser: &mut Parser,
) -> Result<SemanticViewRelationship, ParserError> {
    let first = parser.parse_object_name(false)?;
    let (identifier, table) = if parser.parse_keyword(Keyword::AS) {
        (
            Some(semantic_view_ident(first)?),
            semantic_view_ident(parser.parse_object_name(false)?)?,
        )
    } else {
        (None, semantic_view_ident(first)?)
    };
    let columns = parser.parse_parenthesized_column_list(IsOptional::Mandatory, false)?;
    parser.expect_keyword(Keyword::REFERENCES)?;
    let ref_table = parser.parse_object_name(false)?;
    let (ref_columns, asof_columns, range) = if parser.consume_token(&Token::LParen) {
        if parser.parse_keyword(Keyword::BETWEEN) {
            let start = parser.parse_identifier()?;
            parser.expect_keyword(Keyword::AND)?;
            let end = parser.parse_identifier()?;
            parser.expect_keyword(Keyword::EXCLUSIVE)?;
            parser.expect_token(&Token::RParen)?;
            (Vec::new(), Vec::new(), vec![start, end])
        } else {
            let columns = parser.parse_comma_separated(|p| {
                Ok((p.parse_keyword(Keyword::ASOF), p.parse_identifier()?))
            })?;
            parser.expect_token(&Token::RParen)?;
            (
                columns.iter().map(|(_, column)| column.clone()).collect(),
                columns.iter().map(|(asof, _)| *asof).collect(),
                Vec::new(),
            )
        }
    } else {
        (Vec::new(), Vec::new(), Vec::new())
    };
    Ok(SemanticViewRelationship {
        identifier,
        table,
        columns,
        ref_table,
        ref_columns,
        range,
        asof_columns,
    })
}

/// Parse a fact, dimension, or metric semantic expression:
/// `[ PRIVATE | PUBLIC ] <name> [ AS <sql_expr> ] [ WITH SYNONYMS ( ... ) ]
///  [ [WITH] TAG ( ... ) ] [ COMMENT = '...' ]`.
fn parse_semantic_view_expr(
    parser: &mut Parser,
    metric: bool,
) -> Result<SemanticViewExpr, ParserError> {
    let access = if parser.parse_keyword(Keyword::PRIVATE) {
        Some(SemanticViewColumnAccess::Private)
    } else if parser.parse_keyword(Keyword::PUBLIC) {
        Some(SemanticViewColumnAccess::Public)
    } else {
        None
    };
    let name = parser.parse_object_name(false)?;
    let filter_label = if !metric && consume_semantic_word(parser, "LABELS") {
        parser.expect_token(&Token::Eq)?;
        parser.expect_token(&Token::LParen)?;
        parser.expect_keyword(Keyword::FILTER)?;
        parser.expect_token(&Token::RParen)?;
        true
    } else {
        false
    };
    let using_relationships = if metric && parser.parse_keyword(Keyword::USING) {
        parse_semantic_view_paren_list(parser, |p| p.parse_identifier())?
    } else {
        Vec::new()
    };
    let non_additive_by = if metric && consume_semantic_word(parser, "NON") {
        if !consume_semantic_word(parser, "ADDITIVE") {
            return parser.expected_ref("ADDITIVE", parser.peek_token_ref());
        }
        parser.expect_keyword(Keyword::BY)?;
        parse_semantic_view_paren_list(parser, |p| {
            let name = p.parse_object_name(false)?;
            let descending = if p.parse_keyword(Keyword::DESC) {
                true
            } else {
                let _ = p.parse_keyword(Keyword::ASC);
                false
            };
            let nulls_first = if p.parse_keyword(Keyword::NULLS) {
                if p.parse_keyword(Keyword::FIRST) {
                    true
                } else {
                    p.expect_keyword(Keyword::LAST)?;
                    false
                }
            } else {
                descending
            };
            Ok(SemanticViewNonAdditiveDimension {
                name,
                descending,
                nulls_first,
            })
        })?
    } else {
        Vec::new()
    };
    let expr = if parser.parse_keyword(Keyword::AS) {
        // Snowflake's grammar admits an LOD clause on a view-level (unqualified)
        // element of any kind, and on any metric; an entity-level fact or
        // dimension rejects it as a syntax error at `FIXED`.
        Some(parser.parse_semantic_view_element_expr(metric || name.0.len() == 1)?)
    } else {
        None
    };

    let mut synonyms = Vec::new();
    let mut tags = Vec::new();
    let mut comment = None;
    let mut cortex_search = None;
    loop {
        if synonyms.is_empty()
            && (parser.parse_keywords(&[Keyword::WITH, Keyword::SYNONYMS])
                || parser.parse_keyword(Keyword::SYNONYMS))
        {
            synonyms = parse_semantic_view_synonyms(parser)?;
        } else if tags.is_empty()
            && (parser.parse_keywords(&[Keyword::WITH, Keyword::TAG])
                || parser.parse_keyword(Keyword::TAG))
        {
            tags = parse_semantic_view_tag_list(parser)?;
        } else if comment.is_none() && parser.parse_keyword(Keyword::COMMENT) {
            parser.expect_token(&Token::Eq)?;
            comment = Some(parser.parse_literal_string()?);
        } else if cortex_search.is_none()
            && matches!(&parser.peek_token_ref().token, Token::Word(w) if w.keyword == Keyword::WITH)
            && matches!(&parser.peek_nth_token_ref(1).token, Token::Word(w) if w.quote_style.is_none() && w.value.eq_ignore_ascii_case("CORTEX"))
        {
            parser.expect_keyword(Keyword::WITH)?;
            let _ = consume_semantic_word(parser, "CORTEX");
            parser.expect_keyword(Keyword::SEARCH)?;
            parser.expect_keyword(Keyword::SERVICE)?;
            let service = parser.parse_object_name(false)?;
            let using = if parser.parse_keyword(Keyword::USING) {
                Some(parser.parse_identifier()?)
            } else {
                None
            };
            cortex_search = Some(SemanticViewCortexSearch { service, using });
        } else {
            break;
        }
    }

    Ok(SemanticViewExpr {
        access,
        name,
        filter_label,
        using_relationships,
        non_additive_by,
        expr,
        synonyms,
        tags,
        comment,
        cortex_search,
    })
}

/// Parse `CREATE [OR REPLACE | OR ALTER] SEMANTIC VIEW [IF NOT EXISTS] <name>
///   TABLES ( ... ) [ RELATIONSHIPS ( ... ) ] [ FACTS ( ... ) ]
///   [ DIMENSIONS ( ... ) ] [ METRICS ( ... ) ] [ COMMENT = '...' ]`.
/// The clauses are captured in declaration order (ADR 100 §1).
fn parse_create_semantic_view(
    or_replace: bool,
    or_alter: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;

    let mut clauses = Vec::new();
    let mut tags = Vec::new();
    let mut comment = None;
    let mut execute_as = None;
    let mut max_staleness = None;
    let mut ai_sql_generation = None;
    let mut ai_question_categorization = None;
    let mut ai_verified_queries = None;
    let mut copy_grants = false;
    loop {
        if consume_semantic_word(parser, "IMPORTS") {
            clauses.push(SemanticViewClause::Imports(
                parse_semantic_view_paren_list(parser, parse_semantic_view_import)?,
            ));
        } else if parser.parse_keyword(Keyword::TABLES) {
            clauses.push(SemanticViewClause::Tables(parse_semantic_view_paren_list(
                parser,
                parse_semantic_view_table,
            )?));
        } else if parser.parse_keyword(Keyword::RELATIONSHIPS) {
            clauses.push(SemanticViewClause::Relationships(
                parse_semantic_view_paren_list(parser, parse_semantic_view_relationship)?,
            ));
        } else if parser.parse_keyword(Keyword::VARIABLES) {
            clauses.push(SemanticViewClause::Variables(
                parse_semantic_view_paren_list(parser, parse_semantic_view_variable)?,
            ));
        } else if parser.parse_keyword(Keyword::FACTS) {
            clauses.push(SemanticViewClause::Facts(parse_semantic_view_paren_list(
                parser,
                |p| parse_semantic_view_expr(p, false),
            )?));
        } else if parser.parse_keyword(Keyword::DIMENSIONS) {
            clauses.push(SemanticViewClause::Dimensions(
                parse_semantic_view_paren_list(parser, |p| parse_semantic_view_expr(p, false))?,
            ));
        } else if parser.parse_keyword(Keyword::METRICS) {
            clauses.push(SemanticViewClause::Metrics(parse_semantic_view_paren_list(
                parser,
                |p| parse_semantic_view_expr(p, true),
            )?));
        } else if comment.is_none() && parser.parse_keyword(Keyword::COMMENT) {
            parser.expect_token(&Token::Eq)?;
            comment = Some(parser.parse_literal_string()?);
        } else if execute_as.is_none() && parser.parse_keyword(Keyword::EXECUTE) {
            parser.expect_keyword_is(Keyword::AS)?;
            execute_as = Some(if parser.parse_keyword(Keyword::CALLER) {
                SemanticViewExecuteAs::Caller
            } else if parser.parse_keyword(Keyword::OWNER) {
                SemanticViewExecuteAs::Owner
            } else {
                return parser.expected_ref("semantic view EXECUTE AS mode", parser.peek_token_ref());
            });
        } else if max_staleness.is_none() && consume_semantic_word(parser, "MAX_STALENESS") {
            parser.expect_token(&Token::Eq)?;
            // Real Snowflake accepts only a quoted interval string here; a bare
            // integer is a syntax error. Enforce the same so the emulator's
            // acceptance matches the captured snapshots.
            max_staleness = Some(parser.parse_literal_string()?);
        } else if ai_sql_generation.is_none() && consume_semantic_word(parser, "AI_SQL_GENERATION")
        {
            ai_sql_generation = Some(parser.parse_literal_string()?);
        } else if ai_question_categorization.is_none()
            && consume_semantic_word(parser, "AI_QUESTION_CATEGORIZATION")
        {
            ai_question_categorization = Some(parser.parse_literal_string()?);
        } else if ai_verified_queries.is_none()
            && consume_semantic_word(parser, "AI_VERIFIED_QUERIES")
        {
            ai_verified_queries = Some(parse_semantic_view_opaque_paren(parser)?);
        } else if tags.is_empty()
            && (parser.parse_keywords(&[Keyword::WITH, Keyword::TAG])
                || parser.parse_keyword(Keyword::TAG))
        {
            tags = parse_semantic_view_tag_list(parser)?;
        } else if !copy_grants && parser.parse_keywords(&[Keyword::COPY, Keyword::GRANTS]) {
            copy_grants = true;
        } else {
            break;
        }
    }

    Ok(Statement::CreateSemanticView(Box::new(
        CreateSemanticView {
            quoted_body_source: parser.quoted_body_source.clone(),
            or_replace,
            or_alter,
            if_not_exists,
            name,
            clauses,
            tags,
            comment,
            execute_as,
            max_staleness,
            ai_sql_generation,
            ai_question_categorization,
            ai_verified_queries,
            copy_grants,
        },
    )))
}

/// Parse `ALTER SEMANTIC VIEW [IF EXISTS] <name>
///   { RENAME TO <name> | SET COMMENT = '...' | UNSET COMMENT
///     | SET TAG <t> = '<v>' [, ...] | UNSET TAG <t> [, ...] }`.
fn parse_semantic_view_properties<T>(
    parser: &mut Parser,
    allow_whitespace_separator: bool,
    parse_value: impl Fn(&mut Parser) -> Result<T, ParserError>,
) -> Result<(Option<T>, Option<T>), ParserError> {
    let (comment_first, next_property) = if parser.parse_keyword(Keyword::COMMENT) {
        (true, "MAX_STALENESS")
    } else if consume_semantic_word(parser, "MAX_STALENESS") {
        (false, "COMMENT")
    } else {
        return parser.expected_ref("COMMENT, TAG, or MAX_STALENESS", parser.peek_token_ref());
    };
    let first = Some(parse_value(parser)?);
    let comma = parser.consume_token(&Token::Comma);
    let second = if (comma || allow_whitespace_separator)
        && consume_semantic_word(parser, next_property)
    {
        Some(parse_value(parser)?)
    } else if comma {
        return parser.expected_ref(next_property, parser.peek_token_ref());
    } else {
        None
    };
    Ok(if comment_first { (first, second) } else { (second, first) })
}

fn parse_alter_storage_lifecycle_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    parser.expect_keyword(Keyword::SET)?;
    let first_property = parser.peek_token();
    let (mut archive_tier, mut archive_for_days, mut comment) = (None, None, None);
    let mut comma = false;
    loop {
        let property = parser.peek_token();
        match parser.parse_one_of_keywords(&[
            Keyword::ARCHIVE_TIER,
            Keyword::ARCHIVE_FOR_DAYS,
            Keyword::COMMENT,
        ]) {
            Some(Keyword::ARCHIVE_TIER) if archive_tier.is_none() => {
                parser.expect_token(&Token::Eq)?;
                archive_tier = Some(parser.parse_identifier()?);
            }
            Some(Keyword::ARCHIVE_FOR_DAYS) if archive_for_days.is_none() => {
                parser.expect_token(&Token::Eq)?;
                archive_for_days = Some(parser.parse_number()?.to_string());
            }
            Some(Keyword::COMMENT) if comment.is_none() => {
                parser.expect_token(&Token::Eq)?;
                let value = parser.next_token();
                let Token::SingleQuotedString(text) = value.token else {
                    return parser.expected("a single-quoted string", value);
                };
                comment = Some(text);
            }
            None if archive_for_days.is_some()
                && comment.is_some()
                && matches!(&property.token, Token::Word(word) if matches!(word.keyword, Keyword::BODY | Keyword::TAG)) =>
            {
                return parser.expected("a standalone BODY or TAG clause", first_property);
            }
            None if !comma => break,
            _ => return parser.expected("a distinct archive property or COMMENT", property),
        }
        comma = parser.consume_token(&Token::Comma);
    }
    let Some(archive_for_days) = archive_for_days else {
        return parser.expected_ref("ARCHIVE_FOR_DAYS", parser.peek_token_ref());
    };
    if archive_tier.is_none() && comment.is_none() {
        return parser.expected_ref("ARCHIVE_TIER or COMMENT", parser.peek_token_ref());
    }
    Ok(Statement::AlterStorageLifecyclePolicy {
        if_exists,
        name,
        archive_tier,
        archive_for_days,
        comment,
    })
}

fn parse_alter_semantic_view(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let operation = if parser.parse_keywords(&[Keyword::RENAME, Keyword::TO]) {
        AlterSemanticViewOperation::RenameTo {
            new_name: parser.parse_object_name(false)?,
        }
    } else if parser.parse_keyword(Keyword::SET) {
        if parser.parse_keyword(Keyword::TAG) {
            AlterSemanticViewOperation::SetTags(
                parser.parse_comma_separated(parse_semantic_view_tag)?,
            )
        } else {
            let (comment, max_staleness) = parse_semantic_view_properties(parser, true, |parser| {
                parser.expect_token(&Token::Eq)?;
                parser.parse_literal_string()
            })?;
            AlterSemanticViewOperation::SetProperties {
                comment,
                max_staleness,
            }
        }
    } else if parser.parse_keyword(Keyword::UNSET) {
        if parser.parse_keyword(Keyword::TAG) {
            AlterSemanticViewOperation::UnsetTags(
                parser.parse_comma_separated(|p| p.parse_object_name(false))?,
            )
        } else {
            let (comment, max_staleness) = parse_semantic_view_properties(parser, false, |_| Ok(()))?;
            AlterSemanticViewOperation::UnsetProperties {
                comment: comment.is_some(),
                max_staleness: max_staleness.is_some(),
            }
        }
    } else if parser.parse_keyword(Keyword::ADD) {
        consume_materialization_keyword(parser)?;
        let name = parser.parse_identifier()?;
        parser.expect_keyword(Keyword::WAREHOUSE)?;
        parser.expect_token(&Token::Eq)?;
        let warehouse = parser.parse_identifier()?;
        let mut refresh_modes = Vec::new();
        let mut options = Vec::new();
        let mut immutable_where = None;
        while !parser.parse_keyword(Keyword::AS) {
            let clause_start = parser.peek_token();
            if parser.parse_keywords(&[Keyword::IMMUTABLE, Keyword::WHERE]) {
                if immutable_where.is_some() {
                    return parser.expected_ref("at most one IMMUTABLE WHERE clause", &clause_start);
                }
                parser.expect_token(&Token::LParen)?;
                if parser.peek_token_ref().token == Token::RParen {
                    return parser.expected_ref(
                        "an IMMUTABLE WHERE predicate",
                        parser.peek_token_ref(),
                    );
                }
                let first = AttachedToken(parser.peek_token());
                let expression = parser.parse_expr()?.to_string();
                let last = AttachedToken(parser.get_current_token().clone());
                parser.expect_token(&Token::RParen)?;
                immutable_where = Some(SemanticViewImmutableWhere {
                    expression,
                    first,
                    last,
                });
                continue;
            }
            if immutable_where.is_none() && parser.parse_keyword(Keyword::REFRESH_MODE) {
                refresh_modes.push(parse_semantic_view_materialization_refresh_mode(parser)?);
                continue;
            }
            match &parser.peek_token_ref().token {
                Token::EOF | Token::SemiColon => {
                    return parser.expected_ref("AS", parser.peek_token_ref());
                }
                Token::LParen => {
                    options.push(format!("({})", parse_semantic_view_opaque_paren(parser)?));
                }
                _ => options.push(parser.next_token().to_string()),
            }
        }
        parser.expect_keyword(Keyword::DIMENSIONS)?;
        let dimensions = parser.parse_comma_separated(|parser| parser.parse_object_name(false))?;
        parser.expect_keyword(Keyword::METRICS)?;
        let metrics = parser.parse_comma_separated(|parser| parser.parse_object_name(false))?;
        let (tail, filter) = if parser.parse_keyword(Keyword::WHERE) {
            let filter = parse_semantic_view_materialization_filter(parser).map_err(|err| {
                match err {
                    ParserError::ParserError(message) => {
                        ParserError::ParserError(format!("Materialization WHERE: {message}"))
                    }
                    err => err,
                }
            })?;
            (String::new(), Some(Box::new(filter)))
        } else {
            (parse_semantic_view_materialization_tail(parser), None)
        };
        AlterSemanticViewOperation::AddMaterialization {
            name,
            warehouse,
            refresh_modes,
            options: options.join(" "),
            immutable_where,
            dimensions,
            metrics,
            tail,
            filter,
        }
    } else if parser.parse_keyword(Keyword::DROP) {
        consume_materialization_keyword(parser)?;
        AlterSemanticViewOperation::DropMaterialization {
            name: parser.parse_identifier()?,
        }
    } else if parser.parse_keyword(Keyword::SUSPEND) {
        consume_materialization_keyword(parser)?;
        AlterSemanticViewOperation::SuspendMaterialization {
            name: parser.parse_identifier()?,
        }
    } else if parser.parse_keyword(Keyword::RESUME) {
        consume_materialization_keyword(parser)?;
        AlterSemanticViewOperation::ResumeMaterialization {
            name: parser.parse_identifier()?,
        }
    } else if parser.parse_keyword(Keyword::REFRESH) {
        consume_materialization_keyword(parser)?;
        AlterSemanticViewOperation::RefreshMaterialization {
            name: parser.parse_identifier()?,
        }
    } else {
        return parser.expected_ref(
            "RENAME TO, SET, UNSET, ADD, DROP, SUSPEND, RESUME, or REFRESH",
            parser.peek_token_ref(),
        );
    };
    Ok(Statement::AlterSemanticView {
        if_exists,
        name,
        operation,
    })
}

/// Consume the (non-reserved) `MATERIALIZATION` word, erroring if it is absent.
fn consume_materialization_keyword(parser: &mut Parser) -> Result<(), ParserError> {
    if consume_semantic_word(parser, "MATERIALIZATION") {
        Ok(())
    } else {
        parser.expected_ref("MATERIALIZATION", parser.peek_token_ref())
    }
}

/// The intent of an explicit join-policy clause, before compatibility lowering.
pub enum JoinPolicyStatement {
    /// A policy declaration or modification, or an explicit reference.
    Use,
    /// Policy metadata.
    Read,
    /// Policy removal or removal of a reference.
    Remove,
}

/// The action of a privacy-policy statement whose identity would be lost in compatibility parsing.
pub enum PrivacyPolicyStatement {
    /// Policy creation, modification, attachment, or grant.
    Use,
    /// Policy metadata.
    Read,
    /// Policy removal, detach, or revoke.
    Remove,
}

/// Classify privacy-policy syntax from the significant tokens of a single statement.
pub fn privacy_policy_statement<'a>(
    token_at: impl Fn(usize) -> &'a Token,
) -> Option<PrivacyPolicyStatement> {
    use PrivacyPolicyStatement::{Read, Remove, Use};

    let word = |index, expected: &str| {
        matches!(token_at(index), Token::Word(word)
            if word.quote_style.is_none() && word.value.eq_ignore_ascii_case(expected))
    };
    let policy = |index| word(index, "PRIVACY") && word(index + 1, "POLICY");
    let after_name = |mut index| {
        index += 1;
        while *token_at(index) == Token::Period {
            index += 2;
        }
        index
    };
    if word(0, "CREATE") {
        let kind = if word(1, "OR") && word(2, "REPLACE") { 3 } else { 1 };
        return policy(kind).then_some(Use);
    }
    if word(0, "ALTER") {
        if policy(1) {
            let name = if word(3, "IF") && word(4, "EXISTS") { 5 } else { 3 };
            return Some(if word(after_name(name), "UNSET") { Remove } else { Use });
        }
        if word(1, "TABLE") || word(1, "VIEW") {
            let action = after_name(2);
            if policy(action + 1) {
                if word(action, "ADD") {
                    return Some(Use);
                }
                if word(action, "DROP") {
                    return Some(Remove);
                }
            }
        }
    }
    if word(0, "SHOW") && word(1, "PRIVACY") && word(2, "POLICIES") {
        return Some(Read);
    }
    if policy(1) {
        if word(0, "DESC") || word(0, "DESCRIBE") {
            return Some(Read);
        }
        if word(0, "DROP") {
            return Some(Remove);
        }
    }
    let grant = word(0, "GRANT");
    if grant || word(0, "REVOKE") {
        let start = if !grant && word(1, "GRANT") && word(2, "OPTION") && word(3, "FOR") {
            4
        } else {
            1
        };
        let on = (start..)
            .take_while(|&index| !matches!(token_at(index), Token::EOF | Token::SemiColon))
            .find(|&index| word(index, "ON"))?;
        let schema_target = word(on + 1, "SCHEMA")
            || ((word(on + 1, "ALL") || word(on + 1, "FUTURE"))
                && word(on + 2, "SCHEMAS")
                && word(on + 3, "IN")
                && word(on + 4, "DATABASE"));
        let privacy_privilege = (start..on).any(|index| {
            (index == start || *token_at(index - 1) == Token::Comma)
                && policy(index + 1)
                && ((word(on + 1, "ACCOUNT") && word(index, "APPLY"))
                    || (schema_target && word(index, "CREATE")))
        });
        if policy(on + 1) || privacy_privilege {
            return Some(if grant { Use } else { Remove });
        }
    }
    None
}

/// Classify join-policy syntax from significant tokens of a single statement.
/// `token_at` returns `Token::EOF` beyond the end of the input.
pub fn join_policy_statement<'a>(token_at: impl Fn(usize) -> &'a Token) -> Option<JoinPolicyStatement> {
    use JoinPolicyStatement::{Read, Remove, Use};

    let word = |index, expected: &str| {
        matches!(token_at(index), Token::Word(word)
            if word.quote_style.is_none() && word.value.eq_ignore_ascii_case(expected))
    };
    let policy = |index| word(index, "JOIN") && word(index + 1, "POLICY");
    let name_end = |mut index| {
        let mut first_component = true;
        loop {
            let identifier_call = word(index, "IDENTIFIER") && *token_at(index + 1) == Token::LParen;
            index += 1;
            if identifier_call {
                index += 1;
                let mut depth = 1;
                while depth != 0 {
                    match token_at(index) {
                        Token::LParen => depth += 1,
                        Token::RParen => depth -= 1,
                        Token::EOF | Token::SemiColon => return index,
                        _ => {}
                    }
                    index += 1;
                }
            }
            if *token_at(index) != Token::Period {
                break;
            }
            if first_component && *token_at(index + 1) == Token::Period {
                index += 1;
            }
            if !matches!(token_at(index + 1), Token::Word(_)) {
                break;
            }
            index += 1;
            first_component = false;
        }
        index
    };
    let if_exists = |index| index + if word(index, "IF") && word(index + 1, "EXISTS") { 2 } else { 0 };
    let create = word(0, "CREATE");
    let alter = word(0, "ALTER");
    let grant = word(0, "GRANT");
    let revoke = word(0, "REVOKE");
    let mut kind = if create && word(1, "OR") && word(2, "REPLACE") { 3 } else { 1 };
    if policy(kind) {
        return if create {
            Some(Use)
        } else if alter {
            Some(if word(name_end(if_exists(3)), "UNSET") { Remove } else { Use })
        } else if word(0, "DROP") {
            Some(Remove)
        } else if word(0, "DESC") || word(0, "DESCRIBE") {
            Some(Read)
        } else {
            None
        };
    }
    if word(0, "SHOW") {
        let kind = if word(1, "TERSE") { 2 } else { 1 };
        return ((word(kind, "JOIN") && word(kind + 1, "POLICIES"))
            || (word(kind, "GRANTS") && word(kind + 1, "ON") && policy(kind + 2)))
            .then_some(Read);
    }
    if grant || revoke || word(0, "COMMENT") {
        let on = (1..)
            .take_while(|&index| !matches!(token_at(index), Token::EOF | Token::SemiColon))
            .find(|&index| word(index, "ON"))?;
        return policy(on + 1).then_some(if revoke { Remove } else { Use });
    }
    if !create && !alter {
        return None;
    }
    let or_alter = create && word(kind, "OR") && word(kind + 1, "ALTER");
    if create {
        if or_alter {
            kind += 2;
        }
        if word(kind, "PROCEDURE") && word(kind + 1, "SCOPED") {
            kind += 1;
        }
        while [
            "LOCAL",
            "GLOBAL",
            "SCOPED",
            "TEMP",
            "TEMPORARY",
            "TRANSIENT",
            "SECURE",
            "VOLATILE",
            "HYBRID",
            "INTERACTIVE",
            "FORCE",
            "RECURSIVE",
            "MATERIALIZED",
        ]
        .iter()
        .any(|modifier| word(kind, modifier))
        {
            kind += 1;
        }
    }
    if word(kind, "ICEBERG") && word(kind + 1, "TABLE") {
        kind += 1;
    }
    if !(word(kind, "TABLE") || !or_alter && word(kind, "VIEW")) {
        return None;
    }
    if alter {
        let action = name_end(if_exists(kind + 1));
        return if policy(action + 1) && word(action, "SET") {
            Some(Use)
        } else if policy(action + 1) && word(action, "UNSET") {
            Some(Remove)
        } else {
            None
        };
    }

    let name = kind + 1;
    let name = if word(name, "IF") && word(name + 1, "NOT") && word(name + 2, "EXISTS") {
        name + 3
    } else {
        name
    };
    let mut depth = 0;
    for index in name_end(name).. {
        match token_at(index) {
            Token::EOF | Token::SemiColon => break,
            Token::LParen => depth += 1,
            Token::RParen => depth -= 1,
            _ if depth == 0 => {
                if word(index, "AS") || word(index, "CLONE") {
                    break;
                }
                if policy(index) {
                    return Some(Use);
                }
            }
            _ => {}
        }
    }
    None
}

fn parse_mcp_server(parser: &mut Parser) -> Option<Result<Statement, ParserError>> {
    let word_at = |offset, expected: &str| {
        matches!(&parser.peek_nth_token_ref(offset).token,
            Token::Word(word) if word.quote_style.is_none()
                && word.value.eq_ignore_ascii_case(expected))
    };
    let object = if word_at(0, "GRANT") || word_at(0, "REVOKE") {
        let mut offset = 1;
        while !word_at(offset, "ON") {
            if matches!(parser.peek_nth_token_ref(offset).token, Token::EOF | Token::SemiColon) {
                return None;
            }
            offset += 1;
        }
        if word_at(offset + 1, "ALL") || word_at(offset + 1, "FUTURE") {
            return None;
        }
        offset + 1
    } else if word_at(0, "CREATE") && word_at(1, "OR") && word_at(2, "REPLACE") {
        3
    } else if ["CREATE", "DROP", "SHOW", "DESC", "DESCRIBE"].iter().any(|action| word_at(0, action)) {
        1
    } else {
        return None;
    };
    if !word_at(object, "MCP") || !(word_at(object + 1, "SERVER") || word_at(object + 1, "SERVERS")) {
        return None;
    }
    Some(parse_feature_sql(parser).map(|sql| Statement::McpServer { sql }))
}

fn parse_projection_policy(parser: &mut Parser) -> Option<Result<Statement, ParserError>> {
    let word_at = |offset, expected: &str| {
        matches!(&parser.peek_nth_token_ref(offset).token,
            Token::Word(word) if word.quote_style.is_none()
                && word.value.eq_ignore_ascii_case(expected))
    };
    let object = if word_at(0, "CREATE") && word_at(1, "OR") && word_at(2, "REPLACE") {
        3
    } else {
        1
    };
    let lifecycle = ["CREATE", "ALTER", "DROP", "SHOW", "DESC", "DESCRIBE"]
        .iter()
        .any(|verb| word_at(0, verb))
        && word_at(object, "PROJECTION")
        && (word_at(object + 1, "POLICY") || word_at(object + 1, "POLICIES"));
    let grant = (word_at(0, "GRANT") || word_at(0, "REVOKE")) && {
        let mut offset = 1;
        while !matches!(parser.peek_nth_token_ref(offset).token, Token::EOF | Token::SemiColon)
            && !word_at(offset, "ON")
        {
            offset += 1;
        }
        word_at(offset, "ON") && word_at(offset + 1, "PROJECTION") && word_at(offset + 2, "POLICY")
    };
    if !lifecycle && !grant {
        return None;
    }
    Some(parse_feature_sql(parser).map(|sql| Statement::ProjectionPolicy { sql }))
}

fn parse_model_registry(parser: &mut Parser) -> Option<Result<Statement, ParserError>> {
    let word_at = |offset, expected: &str| {
        matches!(&parser.peek_nth_token_ref(offset).token,
            Token::Word(word) if word.quote_style.is_none()
                && word.value.eq_ignore_ascii_case(expected))
    };
    let object = if word_at(0, "CREATE") && word_at(1, "OR") && word_at(2, "REPLACE") {
        3
    } else {
        1
    };
    let ddl = ["CREATE", "ALTER", "DROP"]
        .iter()
        .any(|action| word_at(0, action))
        && word_at(object, "MODEL");
    let grant = if word_at(0, "GRANT") || word_at(0, "REVOKE") {
        let end = (1..).find(|&offset| {
            matches!(
                parser.peek_nth_token_ref(offset).token,
                Token::EOF | Token::SemiColon
            )
        })?;
        (1..end)
            .find(|&offset| word_at(offset, "ON"))
            .is_some_and(|on| word_at(on + 1, "MODEL"))
    } else {
        false
    };
    if !ddl && !grant {
        return None;
    }
    let mut sql = String::new();
    let mut previous_end = None;
    while !matches!(parser.peek_token_ref().token, Token::EOF | Token::SemiColon) {
        let start = parser.peek_token_ref().span.start;
        if previous_end.is_some_and(|end| end != start) {
            sql.push(' ');
        }
        let value = if matches!(parser.peek_token_ref().token, Token::Word(_)) {
            Ok(None)
        } else {
            parser.maybe_parse(|candidate| candidate.parse_value())
        };
        let part = match value {
            Ok(Some(mut value)) => {
                if let Value::SingleQuotedString(source) = &mut value.value {
                    *source = source.replace('\\', "\\\\");
                }
                value.to_string()
            }
            Ok(None) => {
                let token = parser.next_token();
                match token.token {
                    Token::Word(word) => word.to_ident(token.span).to_string(),
                    token => token.to_string(),
                }
            }
            Err(error) => return Some(Err(error)),
        };
        sql.push_str(&part);
        previous_end = Some(parser.get_current_token().span.end);
    }
    Some(Ok(Statement::ModelRegistry { sql }))
}

fn parse_feature_statement(parser: &mut Parser) -> Option<Result<Statement, ParserError>> {
    let word_at = |offset, expected: &str| {
        matches!(&parser.peek_nth_token_ref(offset).token,
            Token::Word(word) if word.quote_style.is_none()
                && word.value.eq_ignore_ascii_case(expected))
    };
    let object = if word_at(0, "CREATE")
        && word_at(1, "OR")
        && (word_at(2, "REPLACE")
            || (word_at(2, "ALTER") && word_at(3, "NETWORK") && word_at(4, "POLICY")))
    {
        3
    } else {
        1
    };
    let artifact_repository = (["CREATE", "ALTER", "DROP", "DESC", "DESCRIBE"]
        .iter()
        .any(|verb| word_at(0, verb))
        && word_at(object, "ARTIFACT")
        && word_at(object + 1, "REPOSITORY"))
        || (word_at(0, "SHOW") && word_at(1, "ARTIFACT") && word_at(2, "REPOSITORIES"))
        || (word_at(0, "SHOW")
            && ["PACKAGES", "VERSIONS", "FILES"].iter().any(|kind| word_at(1, kind))
            && {
                let index = if word_at(2, "LIKE") { 4 } else { 2 };
                word_at(index, "IN") && word_at(index + 1, "ARTIFACT") && word_at(index + 2, "REPOSITORY")
            });
    let repository_grant = (word_at(0, "GRANT") || word_at(0, "REVOKE")) && {
        let on = (1..).take_while(|&offset| {
            !matches!(parser.peek_nth_token_ref(offset).token, Token::EOF | Token::SemiColon)
        }).find(|&offset| word_at(offset, "ON"));
        on.is_some_and(|on| word_at(on + 1, "ARTIFACT") && word_at(on + 2, "REPOSITORY"))
    };
    if artifact_repository || repository_grant {
        return Some(parse_feature_sql(parser).map(|sql| Statement::ArtifactRepositorySql { sql }));
    }
    let postgres = word_at(object, "POSTGRES")
        && (word_at(object + 1, "INSTANCE") || word_at(object + 1, "INSTANCES"));
    let grant = if word_at(0, "GRANT") || word_at(0, "REVOKE") {
        let mut offset = 1;
        while !matches!(
            parser.peek_nth_token_ref(offset).token,
            Token::EOF | Token::SemiColon
        ) {
            if word_at(offset, "ON") {
                break;
            }
            offset += 1;
        }
        (word_at(offset + 1, "POSTGRES") && word_at(offset + 2, "INSTANCE"))
            || (1..offset).any(|index| {
                word_at(index, "CREATE")
                    && word_at(index + 1, "POSTGRES")
                    && word_at(index + 2, "INSTANCE")
            })
    } else {
        false
    };
    let network_policy = if word_at(0, "COMMENT") {
        let on = if word_at(1, "IF") && word_at(2, "EXISTS") {
            3
        } else {
            1
        };
        word_at(on, "ON") && word_at(on + 1, "NETWORK") && word_at(on + 2, "POLICY")
    } else {
        word_at(object, "NETWORK")
            && (word_at(object + 1, "POLICY") || word_at(object + 1, "POLICIES"))
    };
    let cortex = word_at(object, "CORTEX")
        && word_at(object + 1, "SEARCH")
        && (word_at(object + 2, "SERVICE") || word_at(object + 2, "SERVICES"));
    let external_agent = word_at(object, "EXTERNAL")
        && (word_at(object + 1, "AGENT") || word_at(object + 1, "AGENTS"));
    let external_grant = external_agent_grant(parser);
    let task_grant = (word_at(0, "GRANT") || word_at(0, "REVOKE")) && {
        let mut offset = 1;
        while !matches!(
            parser.peek_nth_token_ref(offset).token,
            Token::EOF | Token::SemiColon
        ) && !word_at(offset, "ON")
        {
            offset += 1;
        }
        word_at(offset, "ON") && word_at(offset + 1, "TASK")
    };
    let task_alter = word_at(0, "ALTER") && word_at(1, "TASK") && {
        let mut offset = if word_at(2, "IF") { 4 } else { 2 };
        offset += 1;
        while parser.peek_nth_token_ref(offset).token == Token::Period {
            offset += 2;
        }
        (word_at(offset, "SET") || word_at(offset, "UNSET"))
            && (word_at(offset + 1, "TAG")
                || word_at(offset + 1, "CONTACT")
                || word_at(offset + 1, "EXECUTE"))
    };
    let task_comment = word_at(0, "COMMENT") && {
        let on = if word_at(1, "IF") { 3 } else { 1 };
        word_at(on, "ON") && word_at(on + 1, "TASK")
    };
    let dataset_version = word_at(0, "ALTER") && word_at(1, "DATASET");
    let artifact = word_at(0, "DROP") && word_at(1, "ARTIFACT");
    let listing = word_at(object, "LISTING")
        || word_at(object, "LISTINGS")
        || ((word_at(object, "EXTERNAL") || word_at(object, "ORGANIZATION"))
            && word_at(object + 1, "LISTING"))
        || listing_grant(parser)
        || (word_at(0, "ALTER")
            && word_at(1, "APPLICATION")
            && word_at(2, "SET")
            && word_at(3, "SPECIFICATION"));
    let experiment = word_at(object, "EXPERIMENT")
        || (word_at(0, "SHOW")
            && (word_at(1, "EXPERIMENTS") || word_at(1, "RUNS") || word_at(1, "RUN")))
        || experiment_grant(parser);
    if ![
        "CREATE", "ALTER", "DROP", "SHOW", "DESC", "DESCRIBE", "GRANT", "REVOKE", "COMMENT",
    ]
    .iter()
    .any(|action| word_at(0, action))
        || (!postgres
            && !grant
            && !external_agent
            && !external_grant
            && !cortex
            && !network_policy
            && !dataset_version
            && !artifact
            && !listing
            && !experiment
            && !task_grant
            && !task_alter
            && !task_comment
            && !aggregation_policy_ddl(parser, object))
    {
        return None;
    }
    if dataset_version {
        return Some(parse_dataset_version(parser));
    }
    if artifact {
        return Some(parse_drop_artifact(parser));
    }
    Some(parse_feature_sql(parser).map(|sql| {
        if postgres || grant {
            Statement::PostgresInstance { sql }
        } else if cortex {
            Statement::CortexSearch { sql }
        } else if network_policy {
            Statement::NetworkPolicy { sql }
        } else if listing {
            Statement::Listing { sql }
        } else if task_grant || task_alter || task_comment {
            Statement::TaskOperation { sql }
        } else if experiment {
            Statement::Experiment { sql }
        } else {
            Statement::ExternalAgent { sql }
        }
    }))
}

fn parse_drop_artifact(parser: &mut Parser) -> Result<Statement, ParserError> {
    parser.expect_keyword(Keyword::DROP)?;
    parser.expect_keyword(Keyword::ARTIFACT)?;
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let token = parser.next_token();
    let name = match token.token {
        Token::Word(word) => word.into_ident(token.span),
        other => {
            return Err(ParserError::UnexpectedTokens(vec![TokenWithSpan::at(
                other,
                token.span.start,
                token.span.end,
            )]))
        }
    };
    let next = parser.peek_token_ref();
    if !matches!(next.token, Token::EOF | Token::SemiColon) {
        return Err(ParserError::UnexpectedTokens(vec![next.clone()]));
    }
    Ok(Statement::DropArtifact { if_exists, name })
}

fn parse_dataset_version(parser: &mut Parser) -> Result<Statement, ParserError> {
    parser.expect_keyword(Keyword::ALTER)?;
    parser.next_token();
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    if !parser.peek_keywords(&[Keyword::ADD, Keyword::VERSION])
        && !parser.peek_keywords(&[Keyword::DROP, Keyword::VERSION])
    {
        return parser.expected_ref("ADD VERSION or DROP VERSION", parser.peek_token_ref());
    }
    let clause = parse_feature_sql(parser)?;
    Ok(Statement::DatasetVersion {
        sql: format!(
            "ALTER DATASET {}{name} {clause}",
            if if_exists { "IF EXISTS " } else { "" },
        ),
    })
}

fn parse_cortex_agent(parser: &mut Parser) -> Option<Result<Statement, ParserError>> {
    let word_at = |offset, expected: &str| {
        matches!(&parser.peek_nth_token_ref(offset).token,
            Token::Word(word) if word.quote_style.is_none()
                && word.value.eq_ignore_ascii_case(expected))
    };
    let mut object = if word_at(0, "CREATE") && word_at(1, "OR") && word_at(2, "REPLACE") {
        3
    } else if (word_at(0, "DESC") || word_at(0, "DESCRIBE"))
        && word_at(1, "AS")
        && word_at(2, "RESOURCE")
    {
        3
    } else {
        1
    };
    if word_at(0, "CREATE") {
        while word_at(object, "TEMP") || word_at(object, "TEMPORARY") || word_at(object, "SECURE") {
            object += 1;
        }
    }
    let ddl = ["CREATE", "ALTER", "DROP", "UNDROP", "DESC", "DESCRIBE"]
        .iter()
        .any(|action| word_at(0, action))
        && word_at(object, "AGENT");
    let mut grant = false;
    if word_at(0, "GRANT") || word_at(0, "REVOKE") {
        let mut index = 1;
        while !matches!(
            parser.peek_nth_token_ref(index).token,
            Token::EOF | Token::SemiColon
        ) {
            if word_at(index, "ON") {
                grant = grant
                    || word_at(index + 1, "AGENT")
                    || ((word_at(1, "INHERITED") || word_at(2, "INHERITED"))
                        && (word_at(index + 1, "ALL") || word_at(index + 1, "FUTURE"))
                        && word_at(index + 2, "AGENTS")
                        && word_at(index + 3, "IN"));
                break;
            }
            index += 1;
        }
    }
    if !ddl && !grant {
        return None;
    }
    Some(parse_feature_sql(parser).map(|sql| Statement::CortexAgent { sql }))
}

fn static_join_policy_statement(parser: &Parser) -> bool {
    let remaining = (parser.index()..)
        .map(|index| &parser.token_at(index).token)
        .take_while(|token| !matches!(token, Token::EOF))
        .filter(|token| !matches!(token, Token::Whitespace(_)));
    let lookahead = RefCell::new((Vec::new(), remaining));
    join_policy_statement(|index| {
        let (seen, remaining) = &mut *lookahead.borrow_mut();
        if index >= seen.len() {
            seen.extend(remaining.take(index + 1 - seen.len()));
        }
        seen.get(index).copied().unwrap_or(&Token::EOF)
    })
    .is_some()
}

/// `ALTER [ICEBERG | DYNAMIC] TABLE [IF EXISTS] <name> { ADD | DROP } SEARCH
/// OPTIMIZATION …`.
fn search_optimization_statement(parser: &Parser) -> bool {
    let word_at = |offset, expected: &str| {
        matches!(&parser.peek_nth_token_ref(offset).token,
            Token::Word(word) if word.quote_style.is_none()
                && word.value.eq_ignore_ascii_case(expected))
    };
    if !word_at(0, "ALTER") {
        return false;
    }
    let mut index = if word_at(1, "TABLE") {
        2
    } else if (word_at(1, "ICEBERG") || word_at(1, "DYNAMIC")) && word_at(2, "TABLE") {
        3
    } else {
        return false;
    };
    if word_at(index, "IF") && word_at(index + 1, "EXISTS") {
        index += 2;
    }
    index += 1;
    while parser.peek_nth_token_ref(index).token == Token::Period {
        index += 2;
    }
    (word_at(index, "ADD") || word_at(index, "DROP"))
        && word_at(index + 1, "SEARCH")
        && word_at(index + 2, "OPTIMIZATION")
}

fn capture_statement_sql(parser: &mut Parser) -> String {
    let end = (parser.index()..)
        .take_while(|&index| !matches!(parser.token_at(index).token, Token::EOF | Token::SemiColon))
        .filter(|&index| !matches!(parser.token_at(index).token, Token::Whitespace(_)))
        .last();
    let mut sql = String::new();
    while end.is_some_and(|index| parser.index() <= index) {
        let Some(token) = parser.next_token_no_skip() else {
            break;
        };
        let rendered = match &token.token {
            Token::Word(word) => word.to_ident(token.span).to_string(),
            Token::SingleQuotedString(value) => {
                Value::SingleQuotedString(value.replace('\\', "\\\\")).to_string()
            }
            token => token.to_string(),
        };
        sql.push_str(&rendered);
    }
    sql
}

fn parse_dbt_project(parser: &mut Parser) -> Option<Result<Statement, ParserError>> {
    let word_at = |offset, expected: &str| {
        matches!(&parser.peek_nth_token_ref(offset).token,
            Token::Word(word) if word.quote_style.is_none()
                && word.value.eq_ignore_ascii_case(expected))
    };
    let object = if word_at(0, "CREATE") && word_at(1, "OR") && word_at(2, "REPLACE") {
        3
    } else {
        1
    };
    let ddl = ["CREATE", "ALTER", "DROP", "DESC", "DESCRIBE", "EXECUTE"]
        .iter()
        .any(|verb| word_at(0, verb))
        && word_at(object, "DBT")
        && word_at(object + 1, "PROJECT");
    let grant = if word_at(0, "GRANT") || word_at(0, "REVOKE") {
        let mut offset = 1;
        loop {
            if matches!(
                parser.peek_nth_token_ref(offset).token,
                Token::EOF | Token::SemiColon
            ) {
                break false;
            }
            if word_at(offset, "ON") {
                break word_at(offset + 1, "DBT") && word_at(offset + 2, "PROJECT");
            }
            offset += 1;
        }
    } else {
        false
    };
    (ddl || grant)
        .then(|| parse_feature_sql(parser).map(|sql| Statement::RowAccessPolicySql { sql }))
}

fn static_python_procedure(parser: &Parser) -> bool {
    let word = |offset, expected: &str| {
        matches!(&parser.peek_nth_token_ref(offset).token,
            Token::Word(word) if word.quote_style.is_none() && word.value.eq_ignore_ascii_case(expected))
    };
    if !word(0, "CREATE") {
        return false;
    }
    let mut offset = 1;
    if word(offset, "OR") && (word(offset + 1, "REPLACE") || word(offset + 1, "ALTER")) {
        offset += 2;
    }
    while ["SECURE", "TEMP", "TEMPORARY"]
        .iter()
        .any(|modifier| word(offset, modifier))
    {
        offset += 1;
    }
    if !word(offset, "PROCEDURE") {
        return false;
    }
    let mut depth = 0usize;
    let mut signature_closed = false;
    let mut tokens = (parser.index()..)
        .map(|index| &parser.token_at(index).token)
        .filter(|token| !matches!(token, Token::Whitespace(_)))
        .skip(offset + 1);
    while let Some(token) = tokens.next() {
        match token {
            Token::EOF | Token::SemiColon => break,
            Token::LParen => depth += 1,
            Token::RParen if depth > 0 => {
                depth -= 1;
                signature_closed |= depth == 0;
            }
            Token::Word(clause)
                if signature_closed && depth == 0 && clause.quote_style.is_none() =>
            {
                match clause.keyword {
                    Keyword::AS => break,
                    Keyword::LANGUAGE => {
                        return matches!(tokens.next(),
                        Some(Token::Word(language)) if language.value.eq_ignore_ascii_case("PYTHON"))
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    false
}

fn parse_feature_sql(parser: &mut Parser) -> Result<String, ParserError> {
    let mut parts = Vec::new();
    while !matches!(parser.peek_token_ref().token, Token::EOF | Token::SemiColon) {
        match parser.maybe_parse(|candidate| candidate.parse_value()) {
            Ok(Some(mut value)) => {
                if let Value::SingleQuotedString(source) = &mut value.value {
                    *source = source.replace('\\', "\\\\");
                }
                parts.push(value.to_string());
            }
            Ok(None) => {
                let token = parser.next_token();
                parts.push(match token.token {
                    Token::Word(word) => word.to_ident(token.span).to_string(),
                    token => token.to_string(),
                });
            }
            Err(error) => return Err(error),
        }
    }
    Ok(parts.join(" "))
}

fn aggregation_policy_ddl(parser: &Parser, object: usize) -> bool {
    let word_at = |offset, expected: &str| {
        matches!(&parser.peek_nth_token_ref(offset).token,
            Token::Word(word) if word.quote_style.is_none()
                && word.value.eq_ignore_ascii_case(expected))
    };
    if word_at(0, "GRANT") || word_at(0, "REVOKE") {
        let mut offset = 1;
        while !matches!(parser.peek_nth_token_ref(offset).token, Token::EOF | Token::SemiColon) {
            if word_at(offset, "ON") {
                return word_at(offset + 1, "AGGREGATION") && word_at(offset + 2, "POLICY");
            }
            offset += 1;
        }
        return false;
    }
    if word_at(object, "AGGREGATION")
        && (word_at(object + 1, "POLICY") || word_at(object + 1, "POLICIES"))
    {
        return true;
    }
    let mut relation = object;
    while [
        "SECURE", "TEMP", "TEMPORARY", "RECURSIVE", "MATERIALIZED", "VOLATILE", "DYNAMIC",
        "ICEBERG",
    ]
    .iter()
    .any(|modifier| word_at(relation, modifier))
    {
        relation += 1;
    }
    if word_at(0, "ALTER") && (word_at(relation, "TABLE") || word_at(relation, "VIEW")) {
        let mut offset = relation + 1;
        if word_at(offset, "IF") && word_at(offset + 1, "EXISTS") {
            offset += 2;
        }
        for _ in 0..3 {
            if !matches!(parser.peek_nth_token_ref(offset).token, Token::Word(_)) {
                return false;
            }
            offset += 1;
            if !matches!(parser.peek_nth_token_ref(offset).token, Token::Period) {
                return (word_at(offset, "SET") || word_at(offset, "UNSET"))
                    && word_at(offset + 1, "AGGREGATION")
                    && word_at(offset + 2, "POLICY");
            }
            offset += 1;
        }
        return false;
    }
    if !(word_at(0, "CREATE") && word_at(relation, "VIEW")) {
        return false;
    }
    let mut offset = relation + 1;
    let mut depth = 0_i32;
    loop {
        match parser.peek_nth_token_ref(offset).token {
            Token::EOF | Token::SemiColon => return false,
            Token::LParen => depth += 1,
            Token::RParen => depth -= 1,
            _ if depth == 0 && word_at(offset, "AS") => return false,
            _ if depth == 0
                && word_at(offset, "AGGREGATION")
                && word_at(offset + 1, "POLICY") => return true,
            _ => {}
        }
        offset += 1;
    }
}

fn listing_grant(parser: &Parser) -> bool {
    let word_at = |offset, expected: &str| {
        matches!(&parser.peek_nth_token_ref(offset).token,
            Token::Word(word) if word.quote_style.is_none()
                && word.value.eq_ignore_ascii_case(expected))
    };
    if !word_at(0, "GRANT") && !word_at(0, "REVOKE") {
        return false;
    }
    let mut offset = 1;
    while !matches!(
        parser.peek_nth_token_ref(offset).token,
        Token::EOF | Token::SemiColon
    ) {
        if word_at(offset, "ON") {
            return (word_at(offset + 1, "DATA")
                && word_at(offset + 2, "EXCHANGE")
                && word_at(offset + 3, "LISTING"))
                || (word_at(1, "OWNERSHIP") && word_at(offset + 1, "LISTING"));
        }
        offset += 1;
    }
    false
}

fn experiment_grant(parser: &Parser) -> bool {
    let word_at = |offset, expected: &str| {
        matches!(&parser.peek_nth_token_ref(offset).token,
            Token::Word(word) if word.quote_style.is_none()
                && word.value.eq_ignore_ascii_case(expected))
    };
    if !word_at(0, "GRANT") && !word_at(0, "REVOKE") {
        return false;
    }
    let mut offset = 1;
    while !matches!(
        parser.peek_nth_token_ref(offset).token,
        Token::EOF | Token::SemiColon
    ) {
        if word_at(offset, "ON") {
            return word_at(offset + 1, "EXPERIMENT");
        }
        offset += 1;
    }
    false
}

fn external_agent_grant(parser: &Parser) -> bool {
    let word_at = |offset, expected: &str| {
        matches!(&parser.peek_nth_token_ref(offset).token,
            Token::Word(word) if word.quote_style.is_none()
                && word.value.eq_ignore_ascii_case(expected))
    };
    if !word_at(0, "GRANT") && !word_at(0, "REVOKE") {
        return false;
    }
    let mut offset = 1;
    while !matches!(
        parser.peek_nth_token_ref(offset).token,
        Token::EOF | Token::SemiColon
    ) {
        if word_at(offset, "ON") {
            return word_at(offset + 1, "EXTERNAL") && word_at(offset + 2, "AGENT");
        }
        if word_at(offset, "CREATE")
            && word_at(offset + 1, "EXTERNAL")
            && word_at(offset + 2, "AGENT")
        {
            return true;
        }
        offset += 1;
    }
    false
}

fn parse_semantic_view_materialization_refresh_mode(
    parser: &mut Parser,
) -> Result<AttachedToken, ParserError> {
    if !parser.consume_token(&Token::Eq) {
        return parser.expected_ref("semantic view REFRESH_MODE equals", parser.peek_token_ref());
    }
    let value = parser.next_token();
    match &value.token {
        Token::Word(word) if word.keyword != Keyword::AS => {}
        Token::Number(..) | Token::SingleQuotedString(_) | Token::DollarQuotedString(_) => {}
        _ => return parser.expected("semantic view REFRESH_MODE value", value),
    }
    expect_semantic_view_refresh_mode_end(parser)?;
    Ok(AttachedToken(value))
}

fn semantic_view_materialization_immutable_where(parser: &Parser) -> bool {
    matches!(&parser.peek_token_ref().token, Token::Word(word) if word.keyword == Keyword::IMMUTABLE)
        && matches!(&parser.peek_nth_token_ref(1).token, Token::Word(word) if word.keyword == Keyword::WHERE)
}

fn expect_semantic_view_refresh_mode_end(parser: &Parser) -> Result<(), ParserError> {
    let next = parser.peek_token_ref();
    if matches!(&next.token, Token::Word(word) if matches!(word.keyword, Keyword::AS | Keyword::REFRESH_MODE)
        || (word.keyword == Keyword::WAREHOUSE && parser.peek_nth_token_ref(1).token == Token::Eq))
        || semantic_view_materialization_immutable_where(parser)
    {
        return Ok(());
    }
    if matches!(&next.token, Token::Word(word) if word.quote_style.is_none() && word.keyword == Keyword::NoKeyword)
    {
        return parser.expected_ref("semantic view REFRESH_MODE end", parser.peek_nth_token_ref(1));
    }
    let expected = if parser.get_next_precedence()? > (SnowflakeDialect {}).prec_unknown() {
        "semantic view REFRESH_MODE end before operator"
    } else {
        "semantic view REFRESH_MODE end"
    };
    parser.expected_ref(expected, next)
}

/// Preserve unmodeled trailing clauses without interpreting them.
fn parse_semantic_view_materialization_tail(parser: &mut Parser) -> String {
    let mut parts: Vec<String> = Vec::new();
    loop {
        match &parser.peek_token_ref().token {
            Token::EOF | Token::SemiColon => break,
            _ => parts.push(parser.next_token().to_string()),
        }
    }
    parts.join(" ")
}

fn parse_semantic_view_materialization_filter(parser: &mut Parser) -> Result<Expr, ParserError> {
    parser.expect_token(&Token::LParen)?;
    let filter = parser.parse_expr()?;
    parser.expect_token(&Token::RParen)?;
    if !matches!(parser.peek_token_ref().token, Token::EOF | Token::SemiColon) {
        return parser.expected_ref("end of statement", parser.peek_token_ref());
    }
    Ok(filter)
}

/// Parse `DROP SEMANTIC VIEW [IF EXISTS] <name>`.
fn parse_drop_semantic_view(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropSemanticView { if_exists, name })
}

/// Parse `DESC[RIBE] SEMANTIC VIEW <name>`.
fn parse_describe_semantic_view(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeSemanticView { name })
}

/// Parse `SHOW [TERSE] SEMANTIC VIEWS [ LIKE '<pattern>' ] [ IN <scope> ]`.
fn parse_show_semantic_views(terse: bool, parser: &mut Parser) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowSemanticViews {
        terse,
        show_options,
    })
}

fn parse_show_semantic_view_materializations(parser: &mut Parser) -> Result<Statement, ParserError> {
    parser.expect_keywords(&[Keyword::IN, Keyword::SEMANTIC, Keyword::VIEW])?;
    let name = parser.parse_object_name(false)?;
    Ok(Statement::ShowSemanticViewMaterializations { name })
}

/// Parse the tail of `SHOW SEMANTIC { DIMENSIONS | FACTS | METRICS }`, whose
/// grammar interleaves an optional `FOR METRIC <metric>` between the `IN` scope
/// and the `STARTS WITH` / `LIMIT` filters — so the pieces are parsed
/// individually rather than through `parse_show_stmt_options`. Snowflake places
/// `LIKE` before `IN` for these forms.
fn parse_show_semantic_elements(
    kind: ShowSemanticElementKind,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let filter_position = parser
        .parse_show_statement_filter()?
        .map(ShowStatementFilterPosition::Infix);
    let show_in = parser.maybe_parse_show_stmt_in()?;
    let for_metric = if parser.parse_keywords(&[Keyword::FOR, Keyword::METRIC]) {
        Some(parser.parse_object_name(false)?)
    } else {
        None
    };
    let starts_with = parser.maybe_parse_show_stmt_starts_with()?;
    let (limit, limit_syntax) = if kind == ShowSemanticElementKind::Dimensions
        && parser.parse_keyword(Keyword::LIMIT)
    {
        if parser.parse_keyword(Keyword::ALL) {
            (
                None,
                Some(ShowSemanticLimitSyntax::All(parser.get_current_token().span)),
            )
        } else {
            let next = parser.peek_token_ref();
            match next.token {
                Token::EOF => (
                    None,
                    Some(ShowSemanticLimitSyntax::Missing(parser.get_current_token().span)),
                ),
                Token::SemiColon => (None, Some(ShowSemanticLimitSyntax::Semicolon(next.span))),
                Token::Minus => {
                    let span = next.span;
                    (Some(parser.parse_expr()?), Some(ShowSemanticLimitSyntax::LeadingMinus(span)))
                }
                _ => (Some(parser.parse_expr()?), None),
            }
        }
    } else if kind == ShowSemanticElementKind::Facts {
        if parser.parse_keyword(Keyword::LIMIT) {
            if parser.peek_token_ref().token == Token::EOF {
                return parser.expected_ref("SHOW SEMANTIC FACTS limit operand", parser.peek_token_ref());
            }
            (Some(parser.parse_expr()?), None)
        } else {
            (None, None)
        }
    } else {
        (parser.maybe_parse_show_stmt_limit()?, None)
    };
    let limit_from = parser.maybe_parse_show_stmt_from()?;
    Ok(Statement::ShowSemanticElements {
        kind,
        for_metric,
        limit_syntax,
        show_options: ShowStatementOptions {
            filter_position,
            show_in,
            starts_with,
            limit,
            limit_from,
        },
    })
}

/// Parse `CREATE [OR REPLACE] SESSION POLICY [IF NOT EXISTS] <name>
///   [ <property> = <value> ... ] [ COMMENT = '<comment>' ]`. Properties are a
/// space-separated `KEY = VALUE` bag (ADR 094 §1).
fn parse_create_session_policy(
    or_replace: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let options = parser.parse_key_value_options(false, &[], false)?;
    Ok(Statement::CreateSessionPolicy {
        or_replace,
        if_not_exists,
        name,
        options,
    })
}

/// Parse `CREATE [ OR REPLACE | OR ALTER ] BACKUP POLICY [IF NOT EXISTS] <name>
///   [ WITH RETENTION LOCK ] [ <property> = <value> ... ] [ COMMENT = '<c>' ]`.
/// Properties are a space-separated `KEY = VALUE` bag (ADR 094 §1).
fn parse_create_backup_policy(
    or_replace: bool,
    or_alter: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let tags = if parser.parse_keywords(&[Keyword::WITH, Keyword::TAG])
        || parser.parse_keyword(Keyword::TAG)
    {
        parser.expect_token(&Token::LParen)?;
        let tags = parser.parse_comma_separated(Parser::parse_tag)?;
        parser.expect_token(&Token::RParen)?;
        tags
    } else {
        Vec::new()
    };
    let with_retention_lock =
        parser.parse_keywords(&[Keyword::WITH, Keyword::RETENTION, Keyword::LOCK]);
    let options = parser.parse_key_value_options(false, &[], false)?;
    Ok(Statement::CreateBackupPolicy {
        or_replace,
        or_alter,
        if_not_exists,
        with_retention_lock,
        name,
        tags,
        options,
    })
}

/// Parse `CREATE [OR REPLACE] AUTHENTICATION POLICY [IF NOT EXISTS] <name>
///   [ <property> = <value> ... ] [ COMMENT = '<comment>' ]`. Properties are a
/// space-separated, possibly nested `KEY = VALUE` bag (ADR 094 §1); the vendored
/// `parse_key_value_options` already recurses into `( ... )` groups.
fn parse_create_authentication_policy(
    or_replace: bool,
    or_alter: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let options = parser.parse_key_value_options(false, &[], false)?;
    Ok(Statement::CreateAuthenticationPolicy {
        or_replace,
        or_alter,
        if_not_exists,
        name,
        options,
    })
}

fn parse_feature_policy_options(parser: &mut Parser) -> Result<KeyValueOptions, ParserError> {
    let mut options = parser.parse_key_value_options(false, &[Keyword::AS], false)?;
    if parser.parse_keyword(Keyword::AS) {
        options.options.push(KeyValueOption {
            option_name: "POLICY_DEFINITION".into(),
            option_value: KeyValueOptionKind::Single(
                Value::SingleQuotedString(parser.parse_literal_string()?).into(),
            ),
        });
    }
    Ok(options)
}

fn parse_alter_maintenance_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let operation = parse_metadata_policy_operation(parser)?;
    Ok(Statement::AlterMaintenancePolicy {
        if_exists,
        name,
        operation,
    })
}

/// Parse the operation of `ALTER DATA MOVEMENT POLICY [IF EXISTS] <name>`.
/// `SET`/`ADD`/`REMOVE` take one or both rule lists (and, for `SET`, metadata
/// properties); `UNSET` and `RENAME TO` are the shared metadata forms.
fn parse_alter_data_movement_policy_operation(
    parser: &mut Parser,
) -> Result<AlterDataMovementPolicyOperation, ParserError> {
    let action = match parser.peek_token().token {
        Token::Word(ref word)
            if [Keyword::SET, Keyword::ADD, Keyword::REMOVE].contains(&word.keyword) =>
        {
            Some(word.keyword)
        }
        _ => None,
    };
    let Some(action) = action else {
        return parse_metadata_policy_operation(parser)
            .map(AlterDataMovementPolicyOperation::Metadata);
    };
    parser.next_token();
    let action = action.to_string();
    let mut lists = Vec::new();
    let mut options = Vec::new();
    let mut delimiter = KeyValueOptionsDelimiter::Space;
    loop {
        if let Some(list) = data_movement_policy_rule_list_name(parser) {
            parser.next_token();
            parser.expect_token(&Token::Eq)?;
            parser.expect_token(&Token::LParen)?;
            let rules = if parser.consume_token(&Token::RParen) {
                Vec::new()
            } else {
                let rules =
                    parser.parse_comma_separated(|parser| parser.parse_object_name(false))?;
                parser.expect_token(&Token::RParen)?;
                rules
            };
            lists.push(DataMovementPolicyRuleList { list, rules });
        } else if action == "SET" && matches!(parser.peek_token().token, Token::Word(_)) {
            options.push(parser.parse_single_key_value_option()?);
        } else {
            break;
        }
        if parser.consume_token(&Token::Comma) {
            delimiter = KeyValueOptionsDelimiter::Comma;
            if !data_movement_policy_property_follows(parser, &action) {
                return Err(ParserError::UnexpectedTokens(vec![parser.peek_token()]));
            }
        }
    }
    let options = KeyValueOptions { options, delimiter };
    if lists.is_empty() {
        if options.options.is_empty() {
            return Err(ParserError::UnexpectedTokens(vec![parser.peek_token()]));
        }
        return Ok(AlterDataMovementPolicyOperation::Metadata(
            AlterMaintenancePolicyOperation::Set(options),
        ));
    }
    Ok(AlterDataMovementPolicyOperation::Rules {
        action,
        lists,
        options,
    })
}

/// Whether the token at the cursor can begin another `SET`/`ADD`/`REMOVE`
/// operand: a rule list, or (for `SET`) a metadata option name.
fn data_movement_policy_property_follows(parser: &Parser, action: &str) -> bool {
    data_movement_policy_rule_list_name(parser).is_some()
        || (action == "SET" && matches!(parser.peek_token().token, Token::Word(_)))
}

fn data_movement_policy_rule_list_name(parser: &Parser) -> Option<String> {
    match parser.peek_token().token {
        Token::Word(ref word)
            if word.quote_style.is_none()
                && ["ENFORCE_RULES", "ALERT_RULES"]
                    .iter()
                    .any(|name| word.value.eq_ignore_ascii_case(name))
                && matches!(parser.peek_nth_token(1).token, Token::Eq) =>
        {
            Some(word.value.to_ascii_uppercase())
        }
        _ => None,
    }
}

fn parse_metadata_policy_operation(
    parser: &mut Parser,
) -> Result<AlterMaintenancePolicyOperation, ParserError> {
    let operation = if parser.parse_keywords(&[Keyword::RENAME, Keyword::TO]) {
        AlterMaintenancePolicyOperation::RenameTo {
            new_name: parser.parse_object_name(false)?,
        }
    } else if parser.parse_keyword(Keyword::SET) {
        AlterMaintenancePolicyOperation::Set(parser.parse_key_value_options(false, &[], false)?)
    } else if parser.parse_keyword(Keyword::UNSET) {
        AlterMaintenancePolicyOperation::Unset(
            parser.parse_comma_separated(Parser::parse_identifier)?,
        )
    } else {
        return parser.expected_ref("SET, UNSET, or RENAME TO", parser.peek_token_ref());
    };
    Ok(operation)
}

/// Parse `ALTER SESSION POLICY [IF EXISTS] <name>
///   { SET <prop> = <v> [ ...] | UNSET <prop> [, ...] | RENAME TO <name> }`.
/// `SET` is space-separated for this kind, `UNSET` comma-separated (ADR 094 §1).
fn parse_alter_session_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let operation = if parser.parse_keywords(&[Keyword::RENAME, Keyword::TO]) {
        AlterSessionPolicyOperation::RenameTo {
            new_name: parser.parse_object_name(false)?,
        }
    } else if parser.parse_keyword(Keyword::SET) {
        if parser.parse_keyword(Keyword::TAG) {
            AlterSessionPolicyOperation::SetTags {
                tags: parser.parse_comma_separated(Parser::parse_tag)?,
            }
        } else {
            AlterSessionPolicyOperation::Set(parser.parse_key_value_options(false, &[], false)?)
        }
    } else if parser.parse_keyword(Keyword::UNSET) {
        if parser.parse_keyword(Keyword::TAG) {
            AlterSessionPolicyOperation::UnsetTags {
                tags: parser.parse_comma_separated(|parser| parser.parse_object_name(false))?,
            }
        } else {
            AlterSessionPolicyOperation::Unset(
                parser.parse_comma_separated(Parser::parse_identifier)?,
            )
        }
    } else {
        return parser.expected_ref("SET, UNSET, or RENAME TO", parser.peek_token_ref());
    };
    Ok(Statement::AlterSessionPolicy {
        if_exists,
        name,
        operation,
    })
}

/// Parse `ALTER AUTHENTICATION POLICY [IF EXISTS] <name>
///   { SET <prop> = <v> ... | UNSET <prop> [, ...] | RENAME TO <name> }`.
/// `SET` is space-separated for this kind, `UNSET` comma-separated (ADR 094 §1).
fn parse_alter_authentication_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let operation = if parser.parse_keywords(&[Keyword::RENAME, Keyword::TO]) {
        AlterAuthenticationPolicyOperation::RenameTo {
            new_name: parser.parse_object_name(false)?,
        }
    } else if parser.parse_keyword(Keyword::SET) {
        AlterAuthenticationPolicyOperation::Set(parser.parse_key_value_options(
            false,
            &[],
            false,
        )?)
    } else if parser.parse_keyword(Keyword::UNSET) {
        AlterAuthenticationPolicyOperation::Unset(
            parser.parse_comma_separated(Parser::parse_identifier)?,
        )
    } else {
        return parser.expected_ref("SET, UNSET, or RENAME TO", parser.peek_token_ref());
    };
    Ok(Statement::AlterAuthenticationPolicy {
        if_exists,
        name,
        operation,
    })
}

/// Parse `DROP SESSION POLICY [IF EXISTS] <name>`
fn parse_drop_session_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropSessionPolicy { if_exists, name })
}

/// Parse `DESC[RIBE] SESSION POLICY <name>`
fn parse_describe_session_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeSessionPolicy { name })
}

/// Parse `SHOW SESSION POLICIES [LIKE '<pattern>'] [IN <scope> | ON <entity>]`
fn parse_show_session_policies(parser: &mut Parser) -> Result<Statement, ParserError> {
    let mut show_options = parser.parse_show_stmt_options()?;
    let on_entity = maybe_parse_show_policy_on_entity(parser)?;
    if on_entity.is_some() {
        show_options.starts_with = parser
            .maybe_parse_show_stmt_starts_with()?
            .or(show_options.starts_with);
        show_options.limit = parser.maybe_parse_show_stmt_limit()?.or(show_options.limit);
    }
    Ok(Statement::ShowSessionPolicies {
        show_options,
        on_entity,
    })
}

/// Parse `DROP AUTHENTICATION POLICY [IF EXISTS] <name>`
fn parse_drop_authentication_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropAuthenticationPolicy { if_exists, name })
}

/// Parse `DESC[RIBE] AUTHENTICATION POLICY <name>`
fn parse_describe_authentication_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeAuthenticationPolicy { name })
}

/// Parse `SHOW AUTHENTICATION POLICIES [LIKE '<pattern>'] [IN <scope> | ON <entity>]`
fn parse_show_authentication_policies(parser: &mut Parser) -> Result<Statement, ParserError> {
    let mut show_options = parser.parse_show_stmt_options()?;
    let on_entity = maybe_parse_show_policy_on_entity(parser)?;
    if on_entity.is_some() {
        show_options.starts_with = parser.maybe_parse_show_stmt_starts_with()?;
        show_options.limit = parser.maybe_parse_show_stmt_limit()?;
    }
    Ok(Statement::ShowAuthenticationPolicies {
        show_options,
        on_entity,
    })
}

/// Parse `CREATE [ OR REPLACE | OR ALTER ] BACKUP SET [ IF NOT EXISTS ] <name>
///   FOR { [ DYNAMIC ] TABLE <t> | SCHEMA <s> | DATABASE <d> }` followed, in any
/// order, by `WITH BACKUP POLICY <p>`, `[ WITH ] TAG ( ... )` and `COMMENT = '<c>'`.
fn parse_create_backup_set(
    or_replace: bool,
    or_alter: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    parser.expect_keyword_is(Keyword::FOR)?;
    let target_kind =
        if parser.parse_keywords(&[Keyword::DYNAMIC, Keyword::ICEBERG, Keyword::TABLE]) {
            BackupSetTargetKind::DynamicIcebergTable
        } else if parser.parse_keywords(&[Keyword::ICEBERG, Keyword::TABLE]) {
            BackupSetTargetKind::IcebergTable
        } else if parser.parse_keywords(&[Keyword::DYNAMIC, Keyword::TABLE]) {
            BackupSetTargetKind::DynamicTable
        } else if parser.parse_keyword(Keyword::TABLE) {
            BackupSetTargetKind::Table
        } else if parser.parse_keyword(Keyword::SCHEMA) {
            BackupSetTargetKind::Schema
        } else if parser.parse_keyword(Keyword::DATABASE) {
            BackupSetTargetKind::Database
        } else {
            return parser.expected_ref(
                "TABLE, DYNAMIC TABLE, ICEBERG TABLE, DYNAMIC ICEBERG TABLE, SCHEMA or DATABASE",
                parser.peek_token_ref(),
            );
        };
    let target = parser.parse_object_name(false)?;
    let mut backup_policy = None;
    let mut with_tags = None;
    let mut comment = None;
    loop {
        if parser.parse_keywords(&[Keyword::WITH, Keyword::BACKUP, Keyword::POLICY]) {
            backup_policy = Some(parser.parse_object_name(false)?);
        } else if parser.parse_keywords(&[Keyword::WITH, Keyword::TAG])
            || parser.parse_keyword(Keyword::TAG)
        {
            parser.expect_token(&Token::LParen)?;
            with_tags = Some(parser.parse_comma_separated(Parser::parse_tag)?);
            parser.expect_token(&Token::RParen)?;
        } else if parser.parse_keyword(Keyword::COMMENT) {
            parser.expect_token(&Token::Eq)?;
            comment = Some(parser.parse_comment_value()?);
        } else {
            break;
        }
    }
    Ok(Statement::CreateBackupSet {
        or_replace,
        or_alter,
        if_not_exists,
        name,
        target_kind,
        target,
        backup_policy,
        with_tags,
        comment,
    })
}

/// Parse `ALTER BACKUP SET <name> { RENAME TO <name> | SET COMMENT = '<c>' |
///   UNSET COMMENT | SET TAG <tag> = '<v>' [, ...] | UNSET TAG <tag> [, ...] }`.
fn parse_alter_backup_set(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    let operation = if parser.parse_keywords(&[Keyword::RENAME, Keyword::TO]) {
        AlterBackupSetOperation::RenameTo {
            new_name: parser.parse_object_name(false)?,
        }
    } else if parser.parse_keywords(&[Keyword::SET, Keyword::COMMENT]) {
        parser.expect_token(&Token::Eq)?;
        AlterBackupSetOperation::SetComment(parser.parse_comment_value()?)
    } else if parser.parse_keywords(&[Keyword::UNSET, Keyword::COMMENT]) {
        AlterBackupSetOperation::UnsetComment
    } else if parser.parse_keywords(&[Keyword::APPLY, Keyword::BACKUP, Keyword::POLICY]) {
        let policy = parser.parse_object_name(false)?;
        let force = parser.parse_keyword(Keyword::FORCE);
        AlterBackupSetOperation::ApplyBackupPolicy { policy, force }
    } else if parser.parse_keywords(&[Keyword::SUSPEND, Keyword::BACKUP]) {
        AlterBackupSetOperation::SuspendBackupPolicy(parse_backup_policy_phase(parser)?)
    } else if parser.parse_keywords(&[Keyword::RESUME, Keyword::BACKUP]) {
        AlterBackupSetOperation::ResumeBackupPolicy(parse_backup_policy_phase(parser)?)
    } else if parser.parse_keywords(&[Keyword::SET, Keyword::TAG]) {
        AlterBackupSetOperation::SetTags(parser.parse_comma_separated(Parser::parse_tag)?)
    } else if parser.parse_keywords(&[Keyword::UNSET, Keyword::TAG]) {
        AlterBackupSetOperation::UnsetTags(
            parser.parse_comma_separated(|p| p.parse_object_name(false))?,
        )
    } else if parser.parse_keywords(&[Keyword::ADD, Keyword::BACKUP]) {
        AlterBackupSetOperation::AddBackup
    } else if parser.parse_keywords(&[Keyword::DELETE, Keyword::BACKUP]) {
        AlterBackupSetOperation::DeleteBackup {
            backup_id: parse_backup_identifier(parser)?,
        }
    } else if parser.parse_keywords(&[Keyword::MODIFY, Keyword::BACKUP]) {
        let backup_id = parse_backup_identifier(parser)?;
        let action = if parser.parse_keywords(&[Keyword::SET, Keyword::COMMENT]) {
            parser.expect_token(&Token::Eq)?;
            ModifyBackupAction::SetComment(parser.parse_comment_value()?)
        } else if parser.parse_keywords(&[Keyword::UNSET, Keyword::COMMENT]) {
            ModifyBackupAction::UnsetComment
        } else if parser.parse_keyword(Keyword::ADD) && parse_legal_hold(parser)? {
            ModifyBackupAction::AddLegalHold
        } else if parser.parse_keyword(Keyword::REMOVE) && parse_legal_hold(parser)? {
            ModifyBackupAction::RemoveLegalHold
        } else {
            return parser.expected_ref(
                "SET COMMENT, UNSET COMMENT, ADD LEGAL HOLD or REMOVE LEGAL HOLD",
                parser.peek_token_ref(),
            );
        };
        AlterBackupSetOperation::ModifyBackup { backup_id, action }
    } else {
        return parser.expected_ref(
            "RENAME TO, SET COMMENT, UNSET COMMENT, SET TAG, UNSET TAG, APPLY, SUSPEND, RESUME, ADD BACKUP, DELETE BACKUP or MODIFY BACKUP",
            parser.peek_token_ref(),
        );
    };
    Ok(Statement::AlterBackupSet { name, operation })
}

/// Parse `IDENTIFIER '<backup_id>'`; the id must be a string literal.
fn parse_backup_identifier(parser: &mut Parser) -> Result<String, ParserError> {
    if !parse_bare_word(parser, "IDENTIFIER") {
        return parser.expected_ref("IDENTIFIER", parser.peek_token_ref());
    }
    let next = parser.next_token();
    match next.token {
        Token::SingleQuotedString(id) => Ok(id),
        _ => parser.expected("a string literal backup id", next),
    }
}

/// Parse `LEGAL HOLD` after `MODIFY BACKUP IDENTIFIER '<id>' { ADD | REMOVE }`.
fn parse_legal_hold(parser: &mut Parser) -> Result<bool, ParserError> {
    if !parse_bare_word(parser, "LEGAL") {
        return parser.expected_ref("LEGAL HOLD", parser.peek_token_ref());
    }
    parser.expect_keyword_is(Keyword::HOLD)?;
    Ok(true)
}

/// Parse `SHOW BACKUPS IN BACKUP SET <name> [ LIMIT <n> ]` after `SHOW BACKUPS`.
fn parse_show_backups(parser: &mut Parser) -> Result<Statement, ParserError> {
    parser.expect_keywords(&[Keyword::IN, Keyword::BACKUP, Keyword::SET])?;
    let backup_set = parser.parse_object_name(false)?;
    let limit = if parser.parse_keyword(Keyword::LIMIT) {
        Some(parser.parse_expr()?)
    } else {
        None
    };
    Ok(Statement::ShowBackups { backup_set, limit })
}

/// Parse `[ IF NOT EXISTS ] <name> FROM BACKUP SET <set> IDENTIFIER '<id>'`
/// after `CREATE [ OR REPLACE ] { TABLE | SCHEMA | DATABASE }`. Returns `None`
/// (tokens rewound) when the statement is not a restore, so the ordinary
/// CREATE parser runs.
fn parse_create_from_backup_set(
    kind: BackupSetTargetKind,
    or_replace: bool,
    parser: &mut Parser,
) -> Option<Result<Statement, ParserError>> {
    let dynamic = matches!(kind, BackupSetTargetKind::DynamicTable | BackupSetTargetKind::DynamicIcebergTable);
    let head = parser
        .maybe_parse(|p| {
            let if_not_exists = !dynamic
                && p.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
            let name = p.parse_object_name(false)?;
            p.expect_keywords(&[Keyword::FROM, Keyword::BACKUP, Keyword::SET])?;
            Ok((if_not_exists, name))
        })
        .ok()??;
    let (if_not_exists, name) = head;
    if dynamic {
        if let Some(ident) = name.0.iter().filter_map(|part| part.as_ident()).find(|ident| ident.quote_style == Some('\'')) {
            return Some(parser.expected("identifier", TokenWithSpan { token: Token::SingleQuotedString(ident.value.clone()), span: ident.span }));
        }
    }
    let tail = parser
        .parse_object_name(false)
        .and_then(|backup_set| Ok((backup_set, parse_backup_identifier(parser)?)));
    Some(
        tail.map(|(backup_set, backup_id)| Statement::CreateFromBackupSet {
            kind,
            or_replace,
            if_not_exists,
            name,
            backup_set,
            backup_id,
        }),
    )
}

/// Parse `[ CREATION | EXPIRATION ] POLICY` after `{ SUSPEND | RESUME } BACKUP`.
fn parse_backup_policy_phase(
    parser: &mut Parser,
) -> Result<Option<BackupPolicyPhase>, ParserError> {
    let phase = if parser.parse_keyword(Keyword::CREATION) {
        Some(BackupPolicyPhase::Creation)
    } else if parser.parse_keyword(Keyword::EXPIRATION) {
        Some(BackupPolicyPhase::Expiration)
    } else {
        None
    };
    parser.expect_keyword_is(Keyword::POLICY)?;
    Ok(phase)
}

/// Parse `DROP BACKUP SET [IF EXISTS] <name>`
fn parse_drop_backup_set(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropBackupSet { if_exists, name })
}

/// Parse `DESC[RIBE] BACKUP SET <name>`
fn parse_describe_backup_set(
    parser: &mut Parser,
    snapshot: bool,
) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeBackupSet { name, snapshot })
}

/// Parse `ALTER BACKUP POLICY <name>
///   { SET <prop> = <v> [, ...] | UNSET <prop> [, ...] | RENAME TO <name> }`.
fn parse_alter_backup_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    let operation = if parser.parse_keywords(&[Keyword::RENAME, Keyword::TO]) {
        AlterBackupPolicyOperation::RenameTo {
            new_name: parser.parse_object_name(false)?,
        }
    } else if parser.parse_keywords(&[Keyword::SET, Keyword::TAG]) {
        AlterBackupPolicyOperation::SetTags(parser.parse_comma_separated(Parser::parse_tag)?)
    } else if parser.parse_keywords(&[Keyword::UNSET, Keyword::TAG]) {
        AlterBackupPolicyOperation::UnsetTags(
            parser.parse_comma_separated(|parser| parser.parse_object_name(false))?,
        )
    } else if parser.parse_keyword(Keyword::SET) {
        AlterBackupPolicyOperation::Set(parser.parse_key_value_options(false, &[], false)?)
    } else if parser.parse_keyword(Keyword::UNSET) {
        AlterBackupPolicyOperation::Unset(parser.parse_comma_separated(Parser::parse_identifier)?)
    } else {
        return parser.expected_ref("SET, UNSET, or RENAME TO", parser.peek_token_ref());
    };
    Ok(Statement::AlterBackupPolicy { name, operation })
}

/// Parse `DROP BACKUP POLICY [IF EXISTS] <name>`
fn parse_drop_backup_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropBackupPolicy { if_exists, name })
}

/// Parse `DESC[RIBE] BACKUP POLICY <name>`
fn parse_describe_backup_policy(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeBackupPolicy { name })
}

/// Parse `SHOW BACKUP POLICIES [LIKE '<pattern>'] [IN <scope>]`
fn parse_show_backup_policies(parser: &mut Parser) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowBackupPolicies { show_options })
}

/// Consume the identifier-shaped option name `VALUE_LIST` (not a keyword) when
/// it is next, returning whether it was present.
fn parse_value_list_keyword(parser: &mut Parser) -> bool {
    if let Token::Word(w) = &parser.peek_token_ref().token {
        if w.value.eq_ignore_ascii_case("VALUE_LIST") {
            parser.advance_token();
            return true;
        }
    }
    false
}

/// Parse `( '<v>' [, ...] )` — the value list of a network rule. An empty
/// `()` yields an empty vector.
fn parse_network_rule_value_list<'a, T>(
    parser: &mut Parser<'a>,
    parse_value: impl FnMut(&mut Parser<'a>) -> Result<T, ParserError>,
) -> Result<Vec<T>, ParserError> {
    parser.expect_token(&Token::LParen)?;
    if parser.consume_token(&Token::RParen) {
        return Ok(vec![]);
    }
    let values = parser.parse_comma_separated(parse_value)?;
    parser.expect_token(&Token::RParen)?;
    Ok(values)
}

/// Parse `CREATE [OR REPLACE] NETWORK RULE [IF NOT EXISTS] <name>
///   [ TYPE = <t> ] [ MODE = <m> ] [ VALUE_LIST = ( '<v>' [, ...] ) ]
///   [ COMMENT = '<comment>' ]`. The property clauses may appear in any order.
fn parse_create_network_rule(
    or_replace: bool,
    or_alter: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let allow_bare_null = !or_replace && !or_alter && !if_not_exists;
    let mut rule_type = None;
    let mut mode = None;
    let mut value_list = None;
    let mut first_null = None;
    let mut comment = None;
    let properties: Result<(), ParserError> = (|| loop {
        if rule_type.is_none() && parser.parse_keyword(Keyword::TYPE) {
            parser.expect_token(&Token::Eq)?;
            rule_type = Some(parser.parse_identifier()?);
        } else if mode.is_none() && parser.parse_keyword(Keyword::MODE) {
            parser.expect_token(&Token::Eq)?;
            mode = Some(parser.parse_identifier()?);
        } else if comment.is_none() && parser.parse_keyword(Keyword::COMMENT) {
            parser.expect_token(&Token::Eq)?;
            comment = Some(parser.parse_comment_value()?);
        } else if value_list.is_none() && parse_value_list_keyword(parser) {
            parser.expect_token(&Token::Eq)?;
            value_list = Some(parse_network_rule_value_list(parser, |parser| {
                let token = parser.peek_token();
                if allow_bare_null && parser.parse_keyword(Keyword::NULL) {
                    first_null.get_or_insert(token);
                    Ok(None)
                } else {
                    parser.parse_literal_string().map(Some)
                }
            })?);
        } else {
            break Ok(());
        }
    })();
    if let Some(token) = first_null {
        if !mode.as_ref().is_some_and(|mode| {
            mode.value.eq_ignore_ascii_case("SNOWFLAKE_MANAGED_STORAGE_VOLUME")
        }) {
            return parser.expected("literal string", token);
        }
    }
    properties?;
    Ok(Statement::CreateNetworkRule {
        or_replace,
        or_alter,
        if_not_exists,
        name,
        rule_type,
        mode,
        value_list,
        comment,
    })
}

/// Parse `ALTER NETWORK RULE [IF EXISTS] <name>
///   { SET [ VALUE_LIST = ( ... ) ] [ COMMENT = '...' ] | UNSET COMMENT }`
fn parse_alter_network_rule(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let operation = if parser.parse_keyword(Keyword::SET) {
        let mut value_list = None;
        let mut comment = None;
        loop {
            if value_list.is_none() && parse_value_list_keyword(parser) {
                parser.expect_token(&Token::Eq)?;
                value_list = Some(parse_network_rule_value_list(
                    parser,
                    Parser::parse_literal_string,
                )?);
            } else if comment.is_none() && parser.parse_keyword(Keyword::COMMENT) {
                parser.expect_token(&Token::Eq)?;
                comment = Some(parser.parse_comment_value()?);
            } else {
                break;
            }
        }
        if value_list.is_none() && comment.is_none() {
            return parser.expected_ref("VALUE_LIST or COMMENT", parser.peek_token_ref());
        }
        AlterNetworkRuleOperation::Set {
            value_list,
            comment,
        }
    } else if parser.parse_keyword(Keyword::UNSET) {
        if parse_value_list_keyword(parser) {
            AlterNetworkRuleOperation::UnsetValueList
        } else if parser.parse_keyword(Keyword::COMMENT) {
            AlterNetworkRuleOperation::UnsetComment
        } else {
            return parser.expected_ref("VALUE_LIST or COMMENT", parser.peek_token_ref());
        }
    } else {
        return parser.expected_ref(
            "SET VALUE_LIST/COMMENT or UNSET VALUE_LIST/COMMENT",
            parser.peek_token_ref(),
        );
    };
    Ok(Statement::AlterNetworkRule {
        if_exists,
        name,
        operation,
    })
}

/// Parse `DROP NETWORK RULE [IF EXISTS] <name>`
fn parse_drop_network_rule(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropNetworkRule { if_exists, name })
}

/// Parse `DESC[RIBE] NETWORK RULE <name>`
fn parse_describe_network_rule(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeNetworkRule { name })
}

/// Parse `SHOW NETWORK RULES [LIKE '<pattern>'] [IN <scope>] [STARTS WITH ...] [LIMIT ...]`
fn parse_show_network_rules(parser: &mut Parser) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowNetworkRules { show_options })
}

/// Parse `CREATE [OR REPLACE] SECRET [IF NOT EXISTS] <name> <options>`.
///
/// Options (`TYPE`, `USERNAME`, `SECRET_STRING`, `PASSWORD`,
/// `API_AUTHENTICATION`, `OAUTH_SCOPES`, `OAUTH_REFRESH_TOKEN`,
/// `ALGORITHM`, `COMMENT`, …) are captured generically as key-value options,
/// so the parser stays agnostic to the per-type property set.
fn parse_create_secret(
    or_replace: bool,
    or_alter: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let options = parser.parse_key_value_options(false, &[Keyword::WITH, Keyword::TAG], false)?;
    let tags = if !or_alter && parser.parse_keywords(&[Keyword::WITH, Keyword::TAG]) {
        parser.expect_token(&Token::LParen)?;
        let tags = parser.parse_comma_separated(Parser::parse_tag)?;
        parser.expect_token(&Token::RParen)?;
        tags
    } else {
        Vec::new()
    };
    Ok(Statement::CreateSnowflakeSecret {
        or_replace,
        or_alter,
        if_not_exists,
        name,
        options,
        tags,
    })
}

fn parse_execute_code_bundle(
    parser: &mut Parser,
    legacy: bool,
    execute_token: AttachedToken,
) -> Result<Statement, ParserError> {
    let (name, source) = if !legacy && parser.parse_keyword(Keyword::FROM) {
        (ObjectName(Vec::new()), Some(parser.parse_literal_string()?))
    } else {
        (parser.parse_object_name(false)?, None)
    };
    let mut options = Vec::new();
    let mut specification = None;
    while matches!(parser.peek_token_ref().token, Token::Word(_))
        && (legacy || !parser.peek_keyword(Keyword::INTO))
    {
        if !legacy && parser.parse_keyword(Keyword::WITH) {
            let keyword = parser.parse_identifier()?;
            if !keyword.value.eq_ignore_ascii_case("SPECIFICATION") {
                return parser.expected("SPECIFICATION", parser.peek_token());
            }
            specification = Some(parser.parse_expr()?);
            break;
        }
        let key = parser.parse_identifier()?;
        parser.expect_token(&Token::Eq)?;
        let value = if parser.consume_token(&Token::LParen) {
            let values = parser.parse_comma_separated0(Parser::parse_expr, Token::RParen)?;
            parser.expect_token(&Token::RParen)?;
            Expr::Tuple(values)
        } else {
            parser.parse_expr()?
        };
        options.push(SqlOption::KeyValue {
            key: key.into(),
            value,
        });
    }
    let into = if !legacy && parser.parse_keyword(Keyword::INTO) {
        parser.expect_token(&Token::Colon)?;
        Some(parser.parse_identifier()?)
    } else {
        None
    };
    Ok(Statement::ExecuteCodeBundle {
        execute_token,
        name,
        source,
        legacy,
        options,
        specification,
        into,
    })
}

/// Parse `CREATE [OR REPLACE] STREAMLIT [IF NOT EXISTS] <name> [FROM '<source>']
/// [<property> = <value> ...]`. A property value is an expression or a
/// parenthesised, possibly empty, list (`IMPORTS = ('@s/a.py')`,
/// `SECRETS = ('alias' = db.sc.secret)`, `EXTERNAL_ACCESS_INTEGRATIONS = ()`).
fn parse_create_streamlit(or_replace: bool, parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let from = if parser.parse_keyword(Keyword::FROM) {
        Some(parser.parse_literal_string()?)
    } else {
        None
    };
    let options = parse_streamlit_options_until(parser, |parser| {
        (parser.peek_keyword(Keyword::TAG) && parser.peek_nth_token_ref(1).token == Token::LParen)
            || (parser.peek_keyword(Keyword::WITH)
                && matches!(&parser.peek_nth_token_ref(1).token, Token::Word(word) if word.keyword == Keyword::TAG))
    })?;
    let tags = if parser.parse_keywords(&[Keyword::WITH, Keyword::TAG])
        || parser.parse_keyword(Keyword::TAG)
    {
        parser.expect_token(&Token::LParen)?;
        let tags = parser.parse_comma_separated(Parser::parse_tag)?;
        parser.expect_token(&Token::RParen)?;
        tags
    } else {
        Vec::new()
    };
    Ok(Statement::CreateStreamlit {
        or_replace,
        if_not_exists,
        name,
        from,
        options,
        tags,
    })
}

/// Parse a run of Streamlit `<property> = <value>` pairs. A value is an
/// expression or a parenthesised, possibly empty, list.
fn parse_streamlit_options(parser: &mut Parser) -> Result<Vec<SqlOption>, ParserError> {
    parse_streamlit_options_until(parser, |_| false)
}

fn parse_streamlit_options_until(
    parser: &mut Parser,
    end: impl Fn(&Parser) -> bool,
) -> Result<Vec<SqlOption>, ParserError> {
    let mut options = Vec::new();
    while matches!(parser.peek_token_ref().token, Token::Word(_)) && !end(parser) {
        let key = parser.parse_identifier()?;
        parser.expect_token(&Token::Eq)?;
        let value = if parser.consume_token(&Token::LParen) {
            let values = parser.parse_comma_separated0(Parser::parse_expr, Token::RParen)?;
            parser.expect_token(&Token::RParen)?;
            Expr::Tuple(values)
        } else {
            parser.parse_expr()?
        };
        options.push(SqlOption::KeyValue {
            key: key.into(),
            value,
        });
    }
    Ok(options)
}

/// Consume the next token when it is the unquoted word `word`.
fn parse_bare_word(parser: &mut Parser, word: &str) -> bool {
    let matched = matches!(&parser.peek_token_ref().token,
        Token::Word(w) if w.quote_style.is_none() && w.value.eq_ignore_ascii_case(word));
    if matched {
        parser.next_token();
    }
    matched
}

/// Parse `ALTER STREAMLIT [IF EXISTS] <name> RENAME TO <new_name> | SET … |
/// UNSET …` and the version / git verbs (`ADD LIVE VERSION FROM LAST`,
/// `COMMIT`, `ABORT`, `PUSH [TO '<uri>']`, `PULL`), which take no `IF EXISTS`.
fn parse_alter_streamlit(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    if (parser.peek_keyword(Keyword::SET) || parser.peek_keyword(Keyword::UNSET))
        && matches!(&parser.peek_nth_token_ref(1).token, Token::Word(word) if word.keyword == Keyword::TAG)
    {
        return parse_alter_tag_actions(parser, ObjectType::Streamlit, if_exists, name);
    }
    let operation = if parser.parse_keyword(Keyword::SET) {
        let options = parse_streamlit_options(parser)?;
        if options.is_empty() {
            return parser.expected("property", parser.peek_token());
        }
        AlterStreamlitOperation::Set(options)
    } else if parser.parse_keyword(Keyword::UNSET) {
        AlterStreamlitOperation::Unset(parser.parse_comma_separated(Parser::parse_identifier)?)
    } else if if_exists || parser.parse_keyword(Keyword::RENAME) {
        if if_exists {
            parser.expect_keyword_is(Keyword::RENAME)?;
        }
        parser.expect_keyword_is(Keyword::TO)?;
        AlterStreamlitOperation::RenameTo(parser.parse_object_name(false)?)
    } else if parser.parse_keyword(Keyword::ADD) {
        if parse_bare_word(parser, "LIVE") {
            parser.expect_keywords(&[Keyword::VERSION, Keyword::FROM, Keyword::LAST])?;
            AlterStreamlitOperation::AddLiveVersionFromLast
        } else {
            parser.expect_keyword_is(Keyword::VERSION)?;
            let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
            let alias = if !if_not_exists && parser.peek_keyword(Keyword::FROM) {
                None
            } else {
                Some(parser.parse_identifier()?)
            };
            parser.expect_keyword_is(Keyword::FROM)?;
            let source = match parser.peek_token().token {
                Token::AtSign => parse_snowflake_stage_name(parser)?.to_string(),
                _ => parser.parse_literal_string()?,
            };
            let comment = if parser.parse_keyword(Keyword::COMMENT) {
                parser.expect_token(&Token::Eq)?;
                Some(parser.parse_literal_string()?)
            } else {
                None
            };
            AlterStreamlitOperation::AddVersion { alias, if_not_exists, source, comment }
        }
    } else if parser.parse_keyword(Keyword::COMMIT) {
        AlterStreamlitOperation::Commit
    } else if parser.parse_keyword(Keyword::ABORT) {
        AlterStreamlitOperation::Abort
    } else if parse_bare_word(parser, "PUSH") {
        let to = if parser.parse_keyword(Keyword::TO) {
            Some(parser.parse_literal_string()?)
        } else {
            None
        };
        AlterStreamlitOperation::Push {
            to,
            options: parse_streamlit_options(parser)?,
        }
    } else if parse_bare_word(parser, "PULL") {
        AlterStreamlitOperation::Pull
    } else {
        return parser.expected(
            "RENAME, SET, UNSET, ADD, COMMIT, ABORT, PUSH or PULL",
            parser.peek_token(),
        );
    };
    Ok(Statement::AlterStreamlit {
        if_exists,
        name,
        operation,
    })
}

/// Parse `SHOW VERSIONS IN STREAMLIT <name> [LIMIT <n>]`.
fn parse_show_streamlit_versions(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    let limit = if parser.parse_keyword(Keyword::LIMIT) {
        Some(parser.parse_expr()?)
    } else {
        None
    };
    Ok(Statement::ShowStreamlitVersions { name, limit })
}

/// Parse `EXECUTE STREAMLIT <name>( [<arg>, ...] )`.
fn parse_execute_streamlit(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    parser.expect_token(&Token::LParen)?;
    let args = parser.parse_comma_separated0(Parser::parse_expr, Token::RParen)?;
    parser.expect_token(&Token::RParen)?;
    Ok(Statement::ExecuteStreamlit { name, args })
}

/// Parse `DROP STREAMLIT [IF EXISTS] <name>`.
fn parse_drop_streamlit(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropStreamlit { if_exists, name })
}

/// Parse `ALTER SECRET [IF EXISTS] <name> { SET <options> | UNSET COMMENT }`.
fn parse_alter_secret(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    if (parser.peek_keyword(Keyword::SET) || parser.peek_keyword(Keyword::UNSET))
        && matches!(
            parser.peek_nth_token(1).token,
            Token::Word(ref word) if word.keyword == Keyword::TAG
        )
    {
        let unset = parser.parse_keyword(Keyword::UNSET);
        if !unset {
            parser.expect_keyword(Keyword::SET)?;
        }
        parser.expect_keyword(Keyword::TAG)?;
        let (set_tags, unset_tags) = if unset {
            (
                Vec::new(),
                parser.parse_comma_separated(|parser| parser.parse_object_name(false))?,
            )
        } else {
            (parser.parse_comma_separated(Parser::parse_tag)?, Vec::new())
        };
        return Ok(Statement::SetTags {
            object_type: ObjectType::Secret,
            object_name: name,
            if_exists,
            unset,
            set_tags,
            unset_tags,
        });
    }
    let operation = if parser.parse_keyword(Keyword::SET) {
        let options = parser.parse_key_value_options(false, &[], false)?;
        if options.options.is_empty() {
            return parser.expected_ref("at least one option to SET", parser.peek_token_ref());
        }
        AlterSnowflakeSecretOperation::Set(options)
    } else if parser.parse_keyword(Keyword::UNSET) {
        AlterSnowflakeSecretOperation::Unset(
            parser.parse_comma_separated(Parser::parse_identifier)?,
        )
    } else {
        return parser.expected_ref(
            "SET <options> or UNSET <properties>",
            parser.peek_token_ref(),
        );
    };
    Ok(Statement::AlterSnowflakeSecret {
        if_exists,
        name,
        operation,
    })
}

/// Parse `DROP SECRET [IF EXISTS] <name>`.
fn parse_drop_secret(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropSnowflakeSecret { if_exists, name })
}

/// Parse `DESC[RIBE] SECRET <name>`.
fn parse_describe_secret(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeSnowflakeSecret { name })
}

/// Parse `SHOW SECRETS [LIKE '<pattern>'] [IN <scope>] [STARTS WITH ...] [LIMIT ...]`.
fn parse_show_secrets(parser: &mut Parser) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowSnowflakeSecrets { show_options })
}

/// Parse `CREATE [OR REPLACE] INDEX [IF NOT EXISTS] <name> ON <table>
/// ( <col> [, ...] ) [ INCLUDE ( <col> [, ...] ) ]`.
fn parse_create_snowflake_index(
    or_replace: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_identifier()?;
    parser.expect_keyword(Keyword::ON)?;
    let table_name = parser.parse_object_name(false)?;
    let columns = parser.parse_parenthesized_column_list(IsOptional::Mandatory, false)?;
    let include = if parser.parse_keyword(Keyword::INCLUDE) {
        parser.parse_parenthesized_column_list(IsOptional::Mandatory, false)?
    } else {
        vec![]
    };
    Ok(Statement::CreateSnowflakeIndex {
        or_replace,
        if_not_exists,
        name,
        table_name,
        columns,
        include,
    })
}

/// Parse `SHOW [TERSE] INDEXES [LIKE '<pattern>'] [IN <scope>]
/// [STARTS WITH ...] [LIMIT ...]`.
fn parse_show_indexes(terse: bool, parser: &mut Parser) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowIndexes {
        terse,
        show_options,
    })
}

/// Parse `SHOW PROCEDURES [LIKE '<pattern>'] [IN <scope>]`
fn parse_show_procedures(parser: &mut Parser, user: bool) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowProcedures { user, show_options })
}

fn parse_show_regions(parser: &mut Parser) -> Option<Result<Statement, ParserError>> {
    if !parser.peek_keyword(Keyword::SHOW) {
        return None;
    }
    let terse = matches!(&parser.peek_nth_token_ref(1).token,
        Token::Word(word) if word.keyword == Keyword::TERSE);
    let index = if terse { 2 } else { 1 };
    if !matches!(&parser.peek_nth_token_ref(index).token, Token::Word(word)
        if word.quote_style.is_none() && word.value.eq_ignore_ascii_case("REGIONS"))
    {
        return None;
    }
    for _ in 0..=index {
        parser.advance_token();
    }
    Some((|| {
        let like = parser
            .parse_keyword(Keyword::LIKE)
            .then(|| parser.parse_literal_string())
            .transpose()?;
        let in_account = parser.parse_keywords(&[Keyword::IN, Keyword::ACCOUNT]);
        let starts_with = parser.maybe_parse_show_stmt_starts_with()?;
        let limit = parser.maybe_parse_show_stmt_limit()?;
        if !matches!(
            parser.peek_token_ref().token,
            Token::EOF | Token::SemiColon | Token::RParen | Token::VerticalBarRightAngleBracket
        ) {
            return Err(ParserError::UnexpectedTokens(vec![parser.next_token()]));
        }
        Ok(Statement::ShowRegions {
            terse,
            like,
            in_account,
            starts_with,
            limit,
        })
    })())
}

/// Parse `SHOW WAREHOUSES [LIKE '<pattern>'] [STARTS WITH '<prefix>'] [LIMIT <n> [FROM '<name>']]`
fn parse_show_warehouses(parser: &mut Parser) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowWarehouses { show_options })
}

/// Parse `SHOW CONNECTIONS [LIKE '<pattern>']`
fn parse_show_connections(parser: &mut Parser) -> Result<Statement, ParserError> {
    let filter = parser.parse_show_statement_filter()?;
    Ok(Statement::ShowConnections { filter })
}

/// Parse `SHOW SHARES [LIKE '<pattern>'] [STARTS WITH '<prefix>'] [LIMIT <n> [FROM '<name>']]`
fn parse_show_shares(parser: &mut Parser) -> Result<Statement, ParserError> {
    let show_options = parser.parse_show_stmt_options()?;
    Ok(Statement::ShowShares { show_options })
}

/// Parse `SHOW ACCOUNTS [HISTORY] [LIKE '<pattern>']`
fn parse_show_accounts(parser: &mut Parser) -> Result<Statement, ParserError> {
    let history = parser.parse_keyword(Keyword::HISTORY);
    let like = if parser.parse_keyword(Keyword::LIKE) {
        Some(parser.parse_literal_string()?)
    } else {
        None
    };
    Ok(Statement::ShowAccounts { history, like })
}

/// Parse `CREATE [OR REPLACE] CATALOG INTEGRATION [IF NOT EXISTS] <name> ...`
fn parse_create_catalog_integration(
    or_replace: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let mut retry_legacy = false;
    let result = parser.try_parse(|parser| {
        parse_create_catalog_integration_options(or_replace, parser, Some(&mut retry_legacy))
    });
    if retry_legacy {
        parse_create_catalog_integration_options(or_replace, parser, None)
    } else {
        result
    }
}

fn parse_create_catalog_integration_options(
    or_replace: bool,
    parser: &mut Parser,
    retry_legacy: Option<&mut bool>,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;

    // Option order is flexible — accumulate each possibility in a loop.
    let mut catalog_source: Option<CatalogSource> = None;
    let mut table_format: Option<CatalogTableFormat> = None;
    let mut catalog_namespace: Option<String> = None;
    let mut glue_aws_role_arn = None;
    let mut glue_catalog_id = None;
    let mut glue_region = None;
    let mut rest_config: Option<CatalogRestConfig> = None;
    let mut earlier_postgres_instance = false;
    let mut rest_authentication: Option<CatalogRestAuthentication> = None;
    let mut secrets = Vec::new();
    let mut auth_type_location = None;
    let mut first_legacy_error = None;
    let mut first_legacy_auth_error = None;
    let mut first_public_glue_error = None;
    let mut first_glue_auth_option = None;
    let mut superseded_incomplete_rest_block = None;
    let mut duplicate_bearer_auth = false;
    let mut superseded_token_exchange_options = false;
    let mut enabled: Option<bool> = None;
    let mut refresh_interval_seconds: Option<u64> = None;
    let mut comment: Option<String> = None;

    const DUPLICATE_AUTH: &str = "Duplicate REST_AUTHENTICATION";
    let parsed_options = (|| loop {
        if parser.parse_keyword(Keyword::CATALOG_SOURCE) {
            parser.expect_token(&Token::Eq)?;
            catalog_source = Some(parse_catalog_source(parser)?);
        } else if parser.parse_keyword(Keyword::TABLE_FORMAT) {
            parser.expect_token(&Token::Eq)?;
            table_format = Some(parse_catalog_table_format(parser)?);
        } else if parser.parse_keyword(Keyword::CATALOG_NAMESPACE) {
            parser.expect_token(&Token::Eq)?;
            catalog_namespace = Some(parser.parse_literal_string()?);
        } else if parse_bare_word(parser, "GLUE_AWS_ROLE_ARN") {
            parser.expect_token(&Token::Eq)?;
            glue_aws_role_arn = Some(parser.parse_literal_string()?);
        } else if parse_bare_word(parser, "GLUE_CATALOG_ID") {
            parser.expect_token(&Token::Eq)?;
            glue_catalog_id = Some(parser.parse_literal_string()?);
        } else if parse_bare_word(parser, "GLUE_REGION") {
            parser.expect_token(&Token::Eq)?;
            glue_region = Some(parser.parse_literal_string()?);
        } else if parser.parse_keyword(Keyword::REST_CONFIG) {
            parser.expect_token(&Token::Eq)?;
            parser.expect_token(&Token::LParen)?;
            let config = parse_catalog_rest_config(parser)?;
            let missing_uri = config.catalog_uri.is_none();
            if missing_uri {
                let message = "CATALOG_URI is required in REST_CONFIG";
                first_legacy_error.get_or_insert(message);
                if !is_public_glue_rest_config(&config) {
                    first_public_glue_error.get_or_insert(message);
                }
            }
            if let Some(previous) = rest_config.replace(config) {
                if !missing_uri && previous.catalog_uri.is_none() {
                    superseded_incomplete_rest_block.get_or_insert(CatalogRestBlock::Config);
                }
                earlier_postgres_instance |= previous.postgres_instance.is_some();
            }
            parser.expect_token(&Token::RParen)?;
        } else if parser.parse_keyword(Keyword::REST_AUTHENTICATION) {
            parser.expect_token(&Token::Eq)?;
            parser.expect_token(&Token::LParen)?;
            let (auth, type_location) = parse_catalog_rest_authentication(
                parser,
                &mut secrets,
                retry_legacy.as_ref().map(|_| &mut first_glue_auth_option),
            )?;
            auth_type_location = type_location;
            let missing_type = auth.auth_type.is_none();
            if missing_type {
                let message = "TYPE is required in REST_AUTHENTICATION";
                first_legacy_error.get_or_insert(message);
                first_legacy_auth_error.get_or_insert(message);
                first_public_glue_error.get_or_insert(message);
            }
            let has_bearer = auth.bearer_token.is_some();
            if let Some(previous) = rest_authentication.replace(auth) {
                superseded_token_exchange_options |=
                    previous.oauth_grant_type.is_some() || previous.oauth_audience.is_some();
                if previous.auth_type.is_none() {
                    if !missing_type {
                        superseded_incomplete_rest_block.get_or_insert(CatalogRestBlock::Authentication);
                    }
                } else if !missing_type && (has_bearer || previous.bearer_token.is_some()) {
                    first_legacy_error.get_or_insert(DUPLICATE_AUTH);
                    first_legacy_auth_error.get_or_insert(DUPLICATE_AUTH);
                    duplicate_bearer_auth = true;
                }
                if let Some(ValueWithSpan { value: Value::SingleQuotedString(secret), span }) =
                    previous.bearer_token
                {
                    if !secret.is_empty() {
                        secrets.push((TokenWithSpan::new(Token::EOF, span).into(), secret));
                    }
                }
            }
            parser.expect_token(&Token::RParen)?;
        } else if parser.parse_keyword(Keyword::ENABLED) {
            parser.expect_token(&Token::Eq)?;
            enabled = Some(parse_bool_literal(parser)?);
        } else if parser.parse_keyword(Keyword::REFRESH_INTERVAL_SECONDS) {
            parser.expect_token(&Token::Eq)?;
            refresh_interval_seconds = Some(parser.parse_literal_uint()?);
        } else if parser.parse_keyword(Keyword::COMMENT) {
            parser.expect_token(&Token::Eq)?;
            comment = Some(parser.parse_comment_value()?);
        } else {
            break Ok(());
        }
    })();

    let is_snowflake_postgres = matches!(catalog_source, Some(CatalogSource::SnowflakePostgres));
    let is_nested_public_glue = matches!(catalog_source, Some(CatalogSource::Glue))
        && glue_aws_role_arn.is_none()
        && glue_catalog_id.is_none()
        && glue_region.is_none()
        && rest_config.as_ref().is_some_and(is_public_glue_rest_config)
        && rest_authentication.as_ref().is_some_and(|auth| {
            auth.sigv4_iam_role.is_some()
                && auth.auth_type.as_deref().is_some_and(|kind| kind.eq_ignore_ascii_case("SIGV4"))
        });
    if !is_nested_public_glue {
        if let (Some(retry), Some(option)) = (retry_legacy, first_glue_auth_option) {
            *retry = true;
            return parser.expected(")", option);
        }
    }
    let first_legacy_error = if is_snowflake_postgres {
        first_legacy_auth_error
    } else if is_nested_public_glue {
        first_public_glue_error
    } else {
        first_legacy_error
    };
    let (catalog_source, table_format, enabled) = parsed_options
        .and_then(|()| {
            let catalog_source = catalog_source.ok_or_else(|| {
                ParserError::ParserError("CATALOG_SOURCE is required in CREATE CATALOG INTEGRATION".into())
            })?;
            if !is_snowflake_postgres {
                if rest_config.as_ref().is_some_and(|config| {
                    config.catalog_uri.is_some() && config.postgres_instance.is_some()
                }) {
                    return Err(ParserError::ParserError("Unexpected POSTGRES_INSTANCE in REST_CONFIG".into()));
                }
                if earlier_postgres_instance {
                    return Err(ParserError::ParserError(
                        "Invalid earlier REST_CONFIG in CREATE CATALOG INTEGRATION".into(),
                    ));
                }
            }
            let table_format = table_format.ok_or_else(|| {
                ParserError::ParserError("TABLE_FORMAT is required in CREATE CATALOG INTEGRATION".into())
            })?;
            let enabled = enabled.ok_or_else(|| {
                ParserError::ParserError("ENABLED is required in CREATE CATALOG INTEGRATION".into())
            })?;
            Ok((catalog_source, table_format, enabled))
        })
        .map_err(|error| match first_legacy_error {
            Some(message) => ParserError::ParserError(message.into()),
            None => error,
        })?;

    if let Some(message) = first_legacy_error {
        if !matches!(catalog_source, CatalogSource::IcebergRest)
            || !matches!(parser.peek_token_ref().token, Token::SemiColon | Token::EOF)
        {
            return Err(ParserError::ParserError(message.into()));
        }
        if duplicate_bearer_auth && superseded_incomplete_rest_block.is_none() {
            return Err(ParserError::ParserError(DUPLICATE_AUTH.into()));
        }
    }
    if superseded_token_exchange_options {
        return Err(ParserError::ParserError(DUPLICATE_AUTH.into()));
    }
    if let Some(auth) = &mut rest_authentication {
        if matches!(catalog_source, CatalogSource::IcebergRest)
            && auth.auth_type.as_ref().is_some_and(|auth_type| {
                let upper = auth_type.to_ascii_uppercase();
                !matches!(upper.as_str(), "OAUTH" | "AWS_SIGV4" | "SIGV4" | "BEARER")
                    && secrets.iter().any(|(_, secret)| upper.contains(&secret.to_ascii_uppercase()))
            })
        {
            auth.sensitive_type_location = auth_type_location;
        }
        auth.secret_locations = secrets.into_iter().map(|(location, _)| location).collect();
    }

    Ok(Statement::CreateCatalogIntegration {
        or_replace,
        if_not_exists,
        name,
        catalog_source,
        table_format,
        catalog_namespace,
        glue_aws_role_arn,
        glue_catalog_id,
        glue_region,
        rest_config,
        rest_authentication,
        superseded_incomplete_rest_block,
        enabled,
        refresh_interval_seconds,
        comment,
    })
}

/// Parse a `CATALOG_SOURCE` identifier. Known values map to enum variants;
/// unknown identifiers are kept as-is to stay forward-compatible.
fn parse_catalog_source(parser: &mut Parser) -> Result<CatalogSource, ParserError> {
    let ident = parser.parse_identifier()?;
    let upper = ident.value.to_uppercase();
    Ok(match upper.as_str() {
        "ICEBERG_REST" => CatalogSource::IcebergRest,
        "SNOWFLAKE" => CatalogSource::Snowflake,
        "GLUE" => CatalogSource::Glue,
        "POLARIS" => CatalogSource::Polaris,
        "OBJECT_STORE" => CatalogSource::ObjectStore,
        "SNOWFLAKE_POSTGRES" => CatalogSource::SnowflakePostgres,
        _ => CatalogSource::Other(ident.value),
    })
}

/// Parse a `TABLE_FORMAT` value.
fn parse_catalog_table_format(parser: &mut Parser) -> Result<CatalogTableFormat, ParserError> {
    if !matches!(
        parser.peek_token().token,
        Token::Word(_) | Token::SingleQuotedString(_) | Token::DoubleQuotedString(_)
    ) {
        return Ok(CatalogTableFormat::Other(parser.parse_value()?.to_string()));
    }
    let ident = parser.parse_identifier()?;
    Ok(match ident.value.to_uppercase().as_str() {
        "ICEBERG" => CatalogTableFormat::Iceberg,
        "DELTA" => CatalogTableFormat::Delta,
        "NONE" => CatalogTableFormat::None,
        "HIVE" => CatalogTableFormat::Hive,
        _ => CatalogTableFormat::Other(if ident.quote_style.is_none() {
            ident.value.to_uppercase()
        } else {
            ident.to_string()
        }),
    })
}

/// Parse the body of `REST_CONFIG = ( … )`.
fn parse_catalog_rest_config(parser: &mut Parser) -> Result<CatalogRestConfig, ParserError> {
    let mut catalog_uri: Option<String> = None;
    let mut postgres_instance = None;
    let mut catalog_name: Option<String> = None;
    let mut catalog_api_type: Option<String> = None;
    let mut warehouse: Option<String> = None;
    let mut access_delegation_mode: Option<String> = None;

    loop {
        let _ = parser.consume_token(&Token::Comma);
        if parser.parse_keyword(Keyword::CATALOG_URI) {
            parser.expect_token(&Token::Eq)?;
            catalog_uri = Some(parser.parse_literal_string()?);
        } else if parse_bare_word(parser, "POSTGRES_INSTANCE") {
            parser.expect_token(&Token::Eq)?;
            postgres_instance = Some(parser.parse_literal_string()?);
        } else if parser.parse_keyword(Keyword::CATALOG_NAME) {
            parser.expect_token(&Token::Eq)?;
            catalog_name = Some(parser.parse_literal_string()?);
        } else if parser.parse_keyword(Keyword::CATALOG_API_TYPE) {
            parser.expect_token(&Token::Eq)?;
            catalog_api_type = Some(parser.parse_identifier()?.value);
        } else if parser.parse_keyword(Keyword::WAREHOUSE) {
            parser.expect_token(&Token::Eq)?;
            warehouse = Some(parser.parse_literal_string()?);
        } else if parser.parse_keyword(Keyword::ACCESS_DELEGATION_MODE) {
            parser.expect_token(&Token::Eq)?;
            access_delegation_mode = Some(parser.parse_identifier()?.value);
        } else {
            break;
        }
    }

    Ok(CatalogRestConfig {
        catalog_uri,
        postgres_instance,
        catalog_name,
        catalog_api_type,
        warehouse,
        access_delegation_mode,
    })
}

/// Parse one `OAUTH_ALLOWED_SCOPES` value. Snowflake accepts unquoted scopes
/// that embed a colon (e.g. `PRINCIPAL_ROLE:ALL`); the tokenizer splits those
/// across `:`, so reassemble the colon-joined segments into one scope string.
fn parse_oauth_scope(parser: &mut Parser) -> Result<String, ParserError> {
    let mut scope = parse_oauth_scope_segment(parser)?;
    while parser.consume_token(&Token::Colon) {
        scope.push(':');
        scope.push_str(&parse_oauth_scope_segment(parser)?);
    }
    Ok(scope)
}

/// A single segment of an OAuth scope: a bare word (keyword or not) or a
/// quoted string.
fn parse_oauth_scope_segment(parser: &mut Parser) -> Result<String, ParserError> {
    let token = parser.next_token();
    match token.token {
        Token::Word(w) => Ok(w.value),
        Token::SingleQuotedString(s) | Token::DoubleQuotedString(s) => Ok(s),
        _ => parser.expected("OAUTH scope", token),
    }
}

/// Parse the body of `REST_AUTHENTICATION = ( … )`.
fn parse_catalog_rest_authentication(
    parser: &mut Parser,
    secrets: &mut Vec<(AttachedToken, String)>,
    mut first_glue_auth_option: Option<&mut Option<TokenWithSpan>>,
) -> Result<(CatalogRestAuthentication, Option<AttachedToken>), ParserError> {
    let mut auth_type: Option<String> = None;
    let mut type_location = None;
    let mut bearer_token = None;
    let mut oauth_client_id: Option<String> = None;
    let mut oauth_client_secret: Option<String> = None;
    let mut oauth_grant_type = None;
    let mut oauth_audience = None;
    let mut oauth_allowed_scopes: Vec<String> = vec![];
    let mut aws_access_key_id: Option<String> = None;
    let mut aws_secret_access_key: Option<String> = None;
    let mut aws_region: Option<String> = None;
    let mut aws_service: Option<String> = None;
    let mut sigv4_iam_role = None;
    let mut sigv4_signing_region = None;
    let mut sigv4_external_id = None;

    loop {
        let _ = parser.consume_token(&Token::Comma);
        if parser.parse_keyword(Keyword::TYPE) {
            parser.expect_token(&Token::Eq)?;
            let ident = parser.parse_identifier()?;
            type_location = Some(TokenWithSpan::new(Token::EOF, ident.span).into());
            auth_type = Some(ident.value);
        } else if bearer_token.is_none() && parser.parse_keyword(Keyword::BEARER_TOKEN) {
            parser.expect_token(&Token::Eq)?;
            let token = parser.next_token();
            match token.token {
                Token::SingleQuotedString(value) => {
                    bearer_token = Some(Value::SingleQuotedString(value).with_span(token.span));
                }
                _ => return parser.expected("single-quoted bearer token", token),
            }
        } else if parser.parse_keyword(Keyword::OAUTH_CLIENT_ID) {
            parser.expect_token(&Token::Eq)?;
            oauth_client_id = Some(parser.parse_literal_string()?);
        } else if parser.parse_keyword(Keyword::OAUTH_CLIENT_SECRET) {
            parser.expect_token(&Token::Eq)?;
            oauth_client_secret = Some(parse_catalog_secret(parser, secrets)?);
        } else if parse_bare_word(parser, "OAUTH_GRANT_TYPE") {
            parser.expect_token(&Token::Eq)?;
            oauth_grant_type = Some(parser.parse_identifier()?.to_string());
        } else if parse_bare_word(parser, "OAUTH_AUDIENCE") {
            parser.expect_token(&Token::Eq)?;
            oauth_audience = Some(parser.parse_literal_string()?);
        } else if parser.parse_keyword(Keyword::OAUTH_ALLOWED_SCOPES) {
            parser.expect_token(&Token::Eq)?;
            parser.expect_token(&Token::LParen)?;
            loop {
                oauth_allowed_scopes.push(parse_oauth_scope(parser)?);
                if !parser.consume_token(&Token::Comma) {
                    break;
                }
            }
            parser.expect_token(&Token::RParen)?;
        } else if parser.parse_keyword(Keyword::AWS_ACCESS_KEY_ID) {
            parser.expect_token(&Token::Eq)?;
            aws_access_key_id = Some(parser.parse_literal_string()?);
        } else if parser.parse_keyword(Keyword::AWS_SECRET_ACCESS_KEY) {
            parser.expect_token(&Token::Eq)?;
            aws_secret_access_key = Some(parse_catalog_secret(parser, secrets)?);
        } else if parser.parse_keyword(Keyword::AWS_REGION) {
            parser.expect_token(&Token::Eq)?;
            aws_region = Some(parser.parse_literal_string()?);
        } else if parser.parse_keyword(Keyword::AWS_SERVICE) {
            parser.expect_token(&Token::Eq)?;
            aws_service = Some(parser.parse_literal_string()?);
        } else if let Some((option, first)) = glue_auth_option(parser.peek_token_ref())
            .zip(first_glue_auth_option.as_deref_mut())
        {
            first.get_or_insert_with(|| parser.peek_token_ref().clone());
            parser.next_token();
            parser.expect_token(&Token::Eq)?;
            match option {
                "SIGV4_IAM_ROLE" => sigv4_iam_role = Some(parser.parse_literal_string()?),
                "SIGV4_SIGNING_REGION" => sigv4_signing_region = Some(parser.parse_literal_string()?),
                _ => sigv4_external_id = Some(parse_catalog_secret(parser, secrets)?),
            }
        } else {
            break;
        }
    }

    Ok((CatalogRestAuthentication {
        auth_type,
        bearer_token,
        oauth_client_id,
        oauth_client_secret,
        oauth_grant_type,
        oauth_audience,
        oauth_allowed_scopes,
        aws_access_key_id,
        aws_secret_access_key,
        aws_region,
        aws_service,
        sigv4_iam_role,
        sigv4_signing_region,
        sigv4_external_id,
        secret_locations: Vec::new(),
        sensitive_type_location: None,
    }, type_location))
}

fn is_public_glue_rest_config(config: &CatalogRestConfig) -> bool {
    config.catalog_api_type.as_deref().is_some_and(|api| api.eq_ignore_ascii_case("AWS_GLUE"))
        && config.access_delegation_mode.as_deref().is_none_or(|mode| {
            mode.eq_ignore_ascii_case("EXTERNAL_VOLUME_CREDENTIALS")
        })
}

fn glue_auth_option(token: &TokenWithSpan) -> Option<&'static str> {
    let Token::Word(word) = &token.token else { return None };
    if word.quote_style.is_some() {
        return None;
    }
    ["SIGV4_IAM_ROLE", "SIGV4_SIGNING_REGION", "SIGV4_EXTERNAL_ID"]
        .into_iter()
        .find(|option| word.value.eq_ignore_ascii_case(option))
}

fn parse_catalog_secret(
    parser: &mut Parser,
    secrets: &mut Vec<(AttachedToken, String)>,
) -> Result<String, ParserError> {
    let span = parser.peek_token_ref().span;
    let value = parser.parse_literal_string()?;
    if !value.is_empty() {
        secrets.push((TokenWithSpan::new(Token::EOF, span).into(), value.clone()));
    }
    Ok(value)
}

/// Parse `TRUE` or `FALSE`.
fn parse_bool_literal(parser: &mut Parser) -> Result<bool, ParserError> {
    if parser.parse_keyword(Keyword::TRUE) {
        Ok(true)
    } else if parser.parse_keyword(Keyword::FALSE) {
        Ok(false)
    } else {
        parser.expected("TRUE or FALSE", parser.peek_token())
    }
}

/// Parse `DROP CATALOG INTEGRATION [IF EXISTS] <name>`
fn parse_drop_catalog_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropCatalogIntegration { name, if_exists })
}

/// Parse `SHOW CATALOG INTEGRATIONS [LIKE '<pattern>']`
fn parse_show_catalog_integrations(parser: &mut Parser) -> Result<Statement, ParserError> {
    let filter = parser.parse_show_statement_filter()?;
    Ok(Statement::ShowCatalogIntegrations { filter })
}

/// Parse `CREATE [OR REPLACE] STORAGE INTEGRATION [IF NOT EXISTS] <name> <params>`.
///
/// Params (`TYPE`, `ENABLED`, `STORAGE_PROVIDER`, `STORAGE_AWS_ROLE_ARN`,
/// `STORAGE_ALLOWED_LOCATIONS`, `STORAGE_BLOCKED_LOCATIONS`, `COMMENT`, plus
/// GCS/Azure provider variants) are captured generically as key-value options,
/// so the parser stays agnostic to the provider-specific property set.
fn parse_create_storage_integration(
    or_replace: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let mut params = parser.parse_key_value_options(false, &[Keyword::STORAGE_LOCATIONS], false)?;
    let storage_locations = if parser.parse_keyword(Keyword::STORAGE_LOCATIONS) {
        parser.expect_token(&Token::Eq)?;
        parser.expect_token(&Token::LParen)?;
        let locations = parser.parse_comma_separated(|parser| {
            parser.parse_key_value_options(true, &[], false)
        })?;
        parser.expect_token(&Token::RParen)?;
        let trailing = parser.parse_key_value_options(false, &[], false)?;
        if matches!(trailing.delimiter, KeyValueOptionsDelimiter::Comma) {
            params.delimiter = trailing.delimiter;
        }
        params.options.extend(trailing.options);
        Some(locations)
    } else {
        None
    };
    Ok(Statement::CreateStorageIntegration {
        or_replace,
        if_not_exists,
        name,
        params,
        storage_locations,
    })
}

/// Parse `ALTER [STORAGE] INTEGRATION [IF EXISTS] <name> { SET <params> | UNSET <props> }`.
///
/// `SET` options are captured generically as key-value options; `UNSET` takes a
/// comma-separated list of property names.
fn parse_alter_storage_integration(
    parser: &mut Parser,
    generic: bool,
) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    if parser.parse_keyword(Keyword::UNSET) {
        let unset_options = parser.parse_comma_separated(Parser::parse_identifier)?;
        return Ok(Statement::AlterStorageIntegration {
            generic,
            name,
            if_exists,
            set_options: KeyValueOptions {
                options: vec![],
                delimiter: KeyValueOptionsDelimiter::Space,
            },
            unset_options,
        });
    }
    parser.expect_keyword(Keyword::SET)?;
    let set_options = parser.parse_key_value_options(false, &[], false)?;
    Ok(Statement::AlterStorageIntegration {
        generic,
        name,
        if_exists,
        set_options,
        unset_options: vec![],
    })
}

/// Parse `DROP STORAGE INTEGRATION [IF EXISTS] <name>`.
fn parse_drop_storage_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropStorageIntegration { name, if_exists })
}

/// Parse `DESC[RIBE] STORAGE INTEGRATION <name>`.
fn parse_describe_storage_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeStorageIntegration { name })
}

/// Parse `SHOW STORAGE INTEGRATIONS [LIKE '<pattern>']`.
fn parse_show_storage_integrations(parser: &mut Parser) -> Result<Statement, ParserError> {
    let filter = parser.parse_show_statement_filter()?;
    Ok(Statement::ShowStorageIntegrations { filter })
}

/// Parse `CREATE [OR REPLACE] API INTEGRATION [IF NOT EXISTS] <name> <params>`.
///
/// Params (`API_PROVIDER`, `API_AWS_ROLE_ARN`, `API_ALLOWED_PREFIXES`,
/// `ENABLED`, plus azure/google/git provider variants) are captured
/// generically as key-value options, so the parser stays agnostic to the
/// provider-specific property set.
fn parse_create_api_integration(
    or_replace: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let params = parser.parse_key_value_options(false, &[], false)?;
    Ok(Statement::CreateApiIntegration {
        or_replace,
        if_not_exists,
        name,
        params,
    })
}

/// Parse `ALTER API INTEGRATION [IF EXISTS] <name> { SET <params> | UNSET <props> }`.
///
/// `SET` options are captured generically as key-value options; `UNSET` takes a
/// comma-separated list of property names.
fn parse_alter_api_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    if parser.parse_keyword(Keyword::UNSET) {
        let unset_options = parser.parse_comma_separated(|p| p.parse_identifier())?;
        return Ok(Statement::AlterApiIntegration {
            name,
            if_exists,
            set_options: KeyValueOptions {
                options: vec![],
                delimiter: KeyValueOptionsDelimiter::Space,
            },
            unset_options,
        });
    }
    parser.expect_keyword(Keyword::SET)?;
    let set_options = parser.parse_key_value_options(false, &[], false)?;
    Ok(Statement::AlterApiIntegration {
        name,
        if_exists,
        set_options,
        unset_options: vec![],
    })
}

/// Parse `DROP API INTEGRATION [IF EXISTS] <name>`.
fn parse_drop_api_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropApiIntegration { name, if_exists })
}

/// Parse `DESC[RIBE] API INTEGRATION <name>`.
fn parse_describe_api_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeApiIntegration { name })
}

/// Parse `SHOW API INTEGRATIONS [LIKE '<pattern>']`.
fn parse_show_api_integrations(parser: &mut Parser) -> Result<Statement, ParserError> {
    let filter = parser.parse_show_statement_filter()?;
    Ok(Statement::ShowApiIntegrations { filter })
}

/// Parse `CREATE [OR REPLACE] SECURITY INTEGRATION [IF NOT EXISTS] <name> <params>`.
///
/// Params (`TYPE`, `ENABLED`, and the per-type property set) are captured
/// generically as key-value options, so the parser stays agnostic to the
/// type-specific property set.
fn parse_create_security_integration(
    or_replace: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let params = parser.parse_key_value_options(false, &[], false)?;
    Ok(Statement::CreateSecurityIntegration {
        or_replace,
        if_not_exists,
        name,
        params,
    })
}

/// Parse `ALTER SECURITY INTEGRATION [IF EXISTS] <name> { SET <params> | UNSET <props> }`.
///
/// The `SET` options are captured generically as key-value options; `UNSET`
/// takes a comma-separated list of property names. The parser stays agnostic to
/// which properties a given integration type accepts.
fn parse_alter_security_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let empty_options = KeyValueOptions {
        options: vec![],
        delimiter: KeyValueOptionsDelimiter::Space,
    };
    let (set_options, unset_options) =
        match parser.parse_one_of_keywords(&[Keyword::SET, Keyword::UNSET]) {
            Some(Keyword::SET) => (parser.parse_key_value_options(false, &[], false)?, vec![]),
            Some(Keyword::UNSET) => (
                empty_options,
                parser.parse_comma_separated(Parser::parse_identifier)?,
            ),
            _ => {
                return parser.expected(
                    "SET or UNSET after ALTER SECURITY INTEGRATION <name>",
                    parser.peek_token(),
                )
            }
        };
    Ok(Statement::AlterSecurityIntegration {
        name,
        if_exists,
        set_options,
        unset_options,
    })
}

/// Parse `DROP SECURITY INTEGRATION [IF EXISTS] <name>`.
fn parse_drop_security_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropSecurityIntegration { name, if_exists })
}

/// Parse `DESC[RIBE] SECURITY INTEGRATION <name>`.
fn parse_describe_security_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeSecurityIntegration { name })
}

/// Parse `SHOW SECURITY INTEGRATIONS [LIKE '<pattern>']`.
fn parse_show_security_integrations(parser: &mut Parser) -> Result<Statement, ParserError> {
    let filter = parser.parse_show_statement_filter()?;
    Ok(Statement::ShowSecurityIntegrations { filter })
}

/// Parse `CREATE [OR REPLACE] NOTIFICATION INTEGRATION [IF NOT EXISTS] <name>
/// <params>`.
///
/// Params (`TYPE`, `ENABLED`, and the per-type property set) are captured
/// generically as key-value options, so the parser stays agnostic to the
/// type-specific property set.
fn parse_create_notification_integration(
    or_replace: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let (params, queues) = parse_notification_options(parser)?;
    Ok(Statement::CreateNotificationIntegration {
        or_replace,
        if_not_exists,
        name,
        params,
        queues,
    })
}

/// Parse `ALTER NOTIFICATION INTEGRATION [IF EXISTS] <name> { SET <params> |
/// UNSET <props> }`.
fn parse_alter_notification_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    let empty_options = KeyValueOptions {
        options: vec![],
        delimiter: KeyValueOptionsDelimiter::Space,
    };
    let (set_options, queues, unset_options) =
        match parser.parse_one_of_keywords(&[Keyword::SET, Keyword::UNSET]) {
            Some(Keyword::SET) => {
                let (options, queues) = parse_notification_options(parser)?;
                (options, queues, vec![])
            }
            Some(Keyword::UNSET) => (
                empty_options,
                None,
                parser.parse_comma_separated(Parser::parse_identifier)?,
            ),
            _ => {
                return parser.expected(
                    "SET or UNSET after ALTER NOTIFICATION INTEGRATION <name>",
                    parser.peek_token(),
                )
            }
        };
    Ok(Statement::AlterNotificationIntegration {
        name,
        if_exists,
        set_options,
        queues,
        unset_options,
    })
}

fn parse_notification_options(
    parser: &mut Parser,
) -> Result<(KeyValueOptions, Option<Vec<KeyValueOptions>>), ParserError> {
    let mut options = parser.parse_key_value_options(false, &[Keyword::QUEUES], false)?;
    let mut queues = None;
    while matches!(&parser.peek_token_ref().token, Token::Word(word) if word.keyword == Keyword::QUEUES)
    {
        if parser.peek_nth_token(1).token == Token::Eq
            && parser.peek_nth_token(2).token == Token::LParen
            && parser.peek_nth_token(3).token == Token::LParen
        {
            parser.expect_keyword(Keyword::QUEUES)?;
            parser.expect_token(&Token::Eq)?;
            queues = Some(parser.parse_notification_queue_list()?);
        } else {
            options.options.push(parser.parse_single_key_value_option()?);
        }
        let trailing = parser.parse_key_value_options(false, &[Keyword::QUEUES], false)?;
        if matches!(trailing.delimiter, KeyValueOptionsDelimiter::Comma) {
            options.delimiter = trailing.delimiter;
        }
        options.options.extend(trailing.options);
    }
    Ok((options, queues))
}

/// Parse `DROP NOTIFICATION INTEGRATION [IF EXISTS] <name>`.
fn parse_drop_notification_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropNotificationIntegration { name, if_exists })
}

/// Parse `DESC[RIBE] NOTIFICATION INTEGRATION <name>`.
fn parse_describe_notification_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeNotificationIntegration { name })
}

/// Parse `SHOW NOTIFICATION INTEGRATIONS [LIKE '<pattern>']`.
fn parse_show_notification_integrations(parser: &mut Parser) -> Result<Statement, ParserError> {
    let filter = parser.parse_show_statement_filter()?;
    Ok(Statement::ShowNotificationIntegrations { filter })
}

/// Parse `CREATE [OR REPLACE] EXTERNAL ACCESS INTEGRATION [IF NOT EXISTS]
/// <name> <params>`.
///
/// Unlike the sibling integration families, the properties here are
/// list-valued with bare-keyword alternatives (`NONE` / `ALL`), so they are
/// parsed explicitly rather than through the generic key-value option reader.
fn parse_create_external_access_integration(
    or_replace: bool,
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let if_not_exists = parser.parse_keywords(&[Keyword::IF, Keyword::NOT, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;

    let mut allowed_network_rules = None;
    let mut allowed_http_rules = None;
    let mut allowed_api_authentication_integrations = None;
    let mut allowed_authentication_secrets = None;
    let mut enabled = None;
    let mut comment = None;

    loop {
        let _ = parser.consume_token(&Token::Comma);
        let key = match parser.peek_token().token {
            Token::Word(w) => w.value.to_uppercase(),
            _ => break,
        };
        match key.as_str() {
            "ALLOWED_NETWORK_RULES" => {
                parser.next_token();
                parser.expect_token(&Token::Eq)?;
                allowed_network_rules = Some(parse_object_name_paren_list(parser)?);
            }
            "ALLOWED_HTTP_RULES" => {
                parser.next_token();
                parser.expect_token(&Token::Eq)?;
                allowed_http_rules = Some(parse_external_access_http_rules(parser)?);
            }
            "ALLOWED_API_AUTHENTICATION_INTEGRATIONS" => {
                parser.next_token();
                parser.expect_token(&Token::Eq)?;
                allowed_api_authentication_integrations =
                    Some(parse_external_access_allowed_list(parser, false)?);
            }
            "ALLOWED_AUTHENTICATION_SECRETS" => {
                parser.next_token();
                parser.expect_token(&Token::Eq)?;
                allowed_authentication_secrets =
                    Some(parse_external_access_allowed_list(parser, true)?);
            }
            "ENABLED" => {
                parser.next_token();
                parser.expect_token(&Token::Eq)?;
                enabled = Some(parse_bool_literal(parser)?);
            }
            "COMMENT" => {
                parser.next_token();
                parser.expect_token(&Token::Eq)?;
                comment = Some(parser.parse_literal_string()?);
            }
            _ => break,
        }
    }

    Ok(Statement::CreateExternalAccessIntegration {
        or_replace,
        if_not_exists,
        name,
        allowed_network_rules,
        allowed_http_rules,
        allowed_api_authentication_integrations,
        allowed_authentication_secrets,
        enabled,
        comment,
    })
}

/// Parse the `ALLOWED_HTTP_RULES` value: the bare `NULL` keyword or a
/// parenthesised, comma-separated list whose members may each be `NULL`.
fn parse_external_access_http_rules(
    parser: &mut Parser,
) -> Result<ExternalAccessHttpRules, ParserError> {
    if parser.parse_keywords(&[Keyword::NULL]) {
        return Ok(ExternalAccessHttpRules::Null);
    }
    parser.expect_token(&Token::LParen)?;
    let mut names = Vec::new();
    if !parser.consume_token(&Token::RParen) {
        loop {
            if parser.parse_keywords(&[Keyword::NULL]) {
                names.push(None);
            } else {
                names.push(Some(parser.parse_object_name(false)?));
            }
            if !parser.consume_token(&Token::Comma) {
                break;
            }
        }
        parser.expect_token(&Token::RParen)?;
    }
    Ok(ExternalAccessHttpRules::List(names))
}

/// Parse a parenthesised, comma-separated list of object names: `( a, b, c )`.
fn parse_object_name_paren_list(parser: &mut Parser) -> Result<Vec<ObjectName>, ParserError> {
    parser.expect_token(&Token::LParen)?;
    let mut names = Vec::new();
    if !parser.consume_token(&Token::RParen) {
        loop {
            names.push(parser.parse_object_name(false)?);
            if !parser.consume_token(&Token::Comma) {
                break;
            }
        }
        parser.expect_token(&Token::RParen)?;
    }
    Ok(names)
}

/// Parse the value of an `ALLOWED_API_AUTHENTICATION_INTEGRATIONS` /
/// `ALLOWED_AUTHENTICATION_SECRETS` clause: the bare `NONE` keyword, the bare
/// `ALL` keyword (only when `allow_all`), or a parenthesised name list.
fn parse_external_access_allowed_list(
    parser: &mut Parser,
    allow_all: bool,
) -> Result<ExternalAccessAllowedList, ParserError> {
    if parser.parse_keyword(Keyword::NONE) {
        return Ok(ExternalAccessAllowedList::None);
    }
    if allow_all && parser.parse_keyword(Keyword::ALL) {
        return Ok(ExternalAccessAllowedList::All);
    }
    Ok(ExternalAccessAllowedList::List(
        parse_object_name_paren_list(parser)?,
    ))
}

/// Parse `ALTER EXTERNAL ACCESS INTEGRATION [IF EXISTS] <name>
/// { SET <props> | UNSET <props> }`.
///
/// The settable list-valued properties carry the same bare-keyword (`NONE` /
/// `ALL`) alternatives as `CREATE`, so `SET` is parsed explicitly rather than
/// through the generic key-value reader. An unrecognised `SET` property is
/// captured by name (with its value discarded) so the UDF can reproduce real
/// Snowflake's `invalid property` reject. `UNSET` takes a comma-separated list
/// of property names.
fn parse_alter_bare_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    if let Some(statement) = parser.maybe_parse(|parser| {
        let statement = parse_alter_external_access_integration(parser)?;
        if matches!(&statement, Statement::AlterExternalAccessIntegration {
            allowed_network_rules, unset_options, ..
        } if allowed_network_rules.is_some()
            || unset_options.iter().any(|option| option.quote_style.is_none()
                && option.value.eq_ignore_ascii_case("ALLOWED_NETWORK_RULES")))
        {
            Ok(statement)
        } else {
            Err(ParserError::ParserError("Expected external access integration property".into()))
        }
    })? {
        return Ok(statement);
    }
    parse_alter_storage_integration(parser, true)
}

fn parse_alter_external_access_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;

    let mut allowed_network_rules = None;
    let mut allowed_api_authentication_integrations = None;
    let mut allowed_authentication_secrets = None;
    let mut enabled = None;
    let mut comment = None;
    let mut set_invalid = Vec::new();

    if parser.parse_keyword(Keyword::UNSET) {
        let unset_options = parser.parse_comma_separated(Parser::parse_identifier)?;
        return Ok(Statement::AlterExternalAccessIntegration {
            name,
            if_exists,
            allowed_network_rules,
            allowed_api_authentication_integrations,
            allowed_authentication_secrets,
            enabled,
            comment,
            set_invalid,
            unset_options,
        });
    }

    parser.expect_keyword(Keyword::SET)?;
    loop {
        let _ = parser.consume_token(&Token::Comma);
        let word = match parser.peek_token().token {
            Token::Word(w) => w,
            _ => break,
        };
        match word.value.to_uppercase().as_str() {
            "ALLOWED_NETWORK_RULES" => {
                parser.next_token();
                parser.expect_token(&Token::Eq)?;
                allowed_network_rules = Some(parse_object_name_paren_list(parser)?);
            }
            "ALLOWED_API_AUTHENTICATION_INTEGRATIONS" => {
                parser.next_token();
                parser.expect_token(&Token::Eq)?;
                allowed_api_authentication_integrations =
                    Some(parse_external_access_allowed_list(parser, false)?);
            }
            "ALLOWED_AUTHENTICATION_SECRETS" => {
                parser.next_token();
                parser.expect_token(&Token::Eq)?;
                allowed_authentication_secrets =
                    Some(parse_external_access_allowed_list(parser, true)?);
            }
            "ENABLED" => {
                parser.next_token();
                parser.expect_token(&Token::Eq)?;
                enabled = Some(parse_bool_literal(parser)?);
            }
            "COMMENT" => {
                parser.next_token();
                parser.expect_token(&Token::Eq)?;
                comment = Some(if parser.parse_keyword(Keyword::NULL) {
                    None
                } else {
                    let unquoted = matches!(
                        parser.peek_token().token,
                        Token::Word(word) if word.quote_style.is_none()
                    );
                    let value = if unquoted {
                        parser.parse_identifier()?.value
                    } else {
                        parser.parse_literal_string()?
                    };
                    Some(if unquoted {
                        value.to_uppercase()
                    } else {
                        value
                    })
                });
            }
            _ => {
                set_invalid.push(Ident::new(word.value.clone()));
                parser.next_token();
                let _ = parser.parse_key_value_option(&word, false)?;
            }
        }
    }

    Ok(Statement::AlterExternalAccessIntegration {
        name,
        if_exists,
        allowed_network_rules,
        allowed_api_authentication_integrations,
        allowed_authentication_secrets,
        enabled,
        comment,
        set_invalid,
        unset_options: vec![],
    })
}

/// Parse `DROP EXTERNAL ACCESS INTEGRATION [IF EXISTS] <name>`.
fn parse_drop_external_access_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    let if_exists = parser.parse_keywords(&[Keyword::IF, Keyword::EXISTS]);
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DropExternalAccessIntegration { name, if_exists })
}

/// Parse `DESC[RIBE] EXTERNAL ACCESS INTEGRATION <name>`.
fn parse_describe_external_access_integration(
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeExternalAccessIntegration { name })
}

/// Parse `SHOW EXTERNAL ACCESS INTEGRATIONS [LIKE '<pattern>']`.
fn parse_show_external_access_integrations(parser: &mut Parser) -> Result<Statement, ParserError> {
    let filter = parser.parse_show_statement_filter()?;
    Ok(Statement::ShowExternalAccessIntegrations { filter })
}

fn peek_unquoted_words(parser: &Parser, words: &[&str]) -> bool {
    words.iter().enumerate().all(|(offset, expected)| {
        matches!(&parser.peek_nth_token_ref(offset).token,
            Token::Word(word) if word.quote_style.is_none()
                && word.value.eq_ignore_ascii_case(expected))
    })
}

fn parse_show_openflow_runtime_integrations(parser: &mut Parser) -> Result<Statement, ParserError> {
    for _ in 0..3 {
        parser.advance_token();
    }
    let filter = parse_static_show_like(parser)?.map(ShowStatementFilter::Like);
    Ok(Statement::ShowOpenflowRuntimeIntegrations { filter })
}

fn parse_show_openflow_data_plane_integrations(
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    for _ in 0..4 {
        parser.advance_token();
    }
    let filter = parse_static_show_like(parser)?.map(ShowStatementFilter::Like);
    Ok(Statement::ShowOpenflowDataPlaneIntegrations { filter })
}

fn parse_show_cortex_base_models(parser: &mut Parser) -> Result<Statement, ParserError> {
    for _ in 0..3 {
        parser.advance_token();
    }
    let filter_position = parse_static_show_like(parser)?
        .map(ShowStatementFilter::Like)
        .map(ShowStatementFilterPosition::Infix);
    let show_in = if parser.peek_keyword(Keyword::IN) {
        parser.maybe_parse_show_stmt_in()?
    } else {
        None
    };
    let starts_with = parser
        .parse_keywords(&[Keyword::STARTS, Keyword::WITH])
        .then(|| parse_single_quoted_string(parser))
        .transpose()?;
    let limit = parser
        .parse_keyword(Keyword::LIMIT)
        .then(|| parser.parse_expr())
        .transpose()?;
    if parser.peek_keyword(Keyword::IN) {
        return Err(ParserError::UnexpectedTokens(vec![parser.next_token()]));
    }
    Ok(Statement::ShowCortexBaseModels {
        show_options: ShowStatementOptions {
            filter_position,
            show_in,
            starts_with,
            limit,
            limit_from: None,
        },
    })
}

fn parse_show_openflow_connector_definitions(
    parser: &mut Parser,
) -> Result<Statement, ParserError> {
    for _ in 0..3 {
        parser.advance_token();
    }
    let like = parse_static_show_like(parser)?;
    let starts_with = parser
        .parse_keywords(&[Keyword::STARTS, Keyword::WITH])
        .then(|| parse_single_quoted_string(parser))
        .transpose()?;
    let limit = parser
        .parse_keyword(Keyword::LIMIT)
        .then(|| parser.parse_expr())
        .transpose()?;
    let limit_from = (limit.is_some() && parser.parse_keyword(Keyword::FROM))
        .then(|| parse_single_quoted_string(parser))
        .transpose()?;
    Ok(Statement::ShowOpenflowConnectorDefinitions {
        like,
        starts_with,
        limit,
        limit_from,
    })
}

fn parse_static_show_like(parser: &mut Parser) -> Result<Option<String>, ParserError> {
    if !parser.parse_keyword(Keyword::LIKE) {
        return Ok(None);
    }
    let operand = parser.next_token();
    match operand.token {
        Token::SingleQuotedString(pattern) => Ok(Some(pattern)),
        Token::DollarQuotedString(pattern) => Ok(Some(pattern.value)),
        _ => Err(ParserError::UnexpectedTokens(vec![operand])),
    }
}

/// Parse `DESC[RIBE] INTEGRATION <name>` (family-agnostic).
fn parse_describe_integration(parser: &mut Parser) -> Result<Statement, ParserError> {
    let name = parser.parse_object_name(false)?;
    Ok(Statement::DescribeIntegration { name })
}

/// Parse `SHOW INTEGRATIONS [LIKE '<pattern>']` (family-agnostic).
fn parse_show_integrations(parser: &mut Parser) -> Result<Statement, ParserError> {
    let filter = parser.parse_show_statement_filter()?;
    Ok(Statement::ShowIntegrations { filter })
}
