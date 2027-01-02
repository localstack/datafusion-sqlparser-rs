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

//! SQL Abstract Syntax Tree (AST) types
#[cfg(not(feature = "std"))]
use alloc::{
    boxed::Box,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use helpers::{
    attached_token::AttachedToken,
    stmt_data_loading::{FileStagingCommand, StageLoadSelectItemKind},
};

use core::cmp::Ordering;
use core::ops::{Deref, DerefMut};
use core::{
    fmt::{self, Display},
    hash,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg(feature = "visitor")]
use core::ops::ControlFlow;
#[cfg(feature = "visitor")]
use sqlparser_derive::{Visit, VisitMut};

use crate::{
    display_utils::SpaceOrNewline,
    tokenizer::{Span, Token, OPERATOR_CHARS},
};
use crate::{
    display_utils::{first_char, Indent, NewLine},
    keywords::Keyword,
};

pub use self::data_type::{
    ArrayElemTypeDef, BinaryLength, CharLengthUnits, CharacterLength, DataType, EnumMember,
    ExactNumberInfo, IntervalFields, MapBracketKind, StructBracketKind, TimezoneInfo, TypeModifier,
};
pub use self::dcl::{
    AlterDatabaseRoleOperation, AlterDefaultPrivileges, AlterDefaultPrivilegesOperation,
    AlterRoleOperation, CreateRole, DefaultPrivilegesObjectType, DefaultPrivilegesOption, Grant,
    GrantRole, ResetConfig, Revoke, RevokeRole, RoleGrantExpiry, RoleGrantOption,
    RoleGrantOptionValue, RoleGrantTiming, RoleKeyword, RoleOption, SecondaryRoles,
    Use,
};
pub use self::ddl::{
    AggregateArgs, AggregateModifyKind, AggregateSignature, AiFunctionSource, Alignment,
    AlterAuthenticationPolicyOperation, AlterBackupPolicyOperation, AlterBackupSetOperation,
    AlterCollation, AlterCollationOperation, AlterColumnOperation, AlterConnectorOwner,
    AlterDataMovementPolicyOperation, AlterDataMovementRuleOperation, AlterDatabase,
    AlterDatabaseOperation, AlterDatabaseOption, AlterDatabaseOptionName, AlterExtension,
    AlterExtensionMember, AlterExtensionOperation, AlterFunction, AlterFunctionAction,
    DataMovementPolicyRuleList,
    AlterFunctionOperation, AlterFunctionSignature, AlterGenericOption, AlterIndexOperation,
    AlterIngressPolicyOperation,
    AlterMaintenancePolicyOperation, AlterMaskingPolicyOperation, AlterNetworkRuleOperation,
    AlterOperator, AlterOperatorClass, AlterOperatorClassOperation, AlterOperatorFamily,
    AlterOperatorFamilyOperation, AlterOperatorOperation, AlterPasswordPolicyOperation,
    AlterPolicy, AlterPolicyOperation, AlterProcedure, AlterProcedureOperation,
    AlterRowAccessPolicyOperation, AlterSchema, AlterSchemaOperation, AlterSemanticViewOperation,
    AlterSessionPolicyOperation, AlterSnowflakeSecretOperation, AlterTable, AlterTableAlgorithm,
    AlterTableLock, AlterTableOperation, AlterTableType, AlterTagOperation, AlterTextSearch,
    AlterTokenizationPolicyOperation,
    IcebergTableProperty, IcebergTablePropertyListDiagnostic, IcebergTablePropertyListError,
    AlterTextSearchOperation, AlterTextSearchOption, AlterTrigger, AlterTriggerOperation,
    AlterType, AlterTypeAddValue, AlterTypeAddValuePosition, AlterTypeOperation, AlterTypeRename,
    AlterTypeRenameValue, AlterView, AlterViewOperation, BackupPolicyPhase, BackupSetTargetKind,
    ClusteredBy, ColumnDef, ColumnOption, ColumnOptionDef, ColumnOptions, ColumnPolicy,
    ColumnPolicyProperty, ConfigurationSet, ConstraintCharacteristics, ConstraintTarget,
    CreateAggregate, CreateAggregateArgs, CreateAggregateOption, CreateCollation,
    CreateCollationDefinition, CreateConnector, CreateDomain, CreateExtension,
    CreateForeignDataWrapper, CreateForeignTable, CreateFunction, CreateIndex, CreateOperator,
    CreateOperatorClass, CreateOperatorFamily, CreatePolicy, CreatePolicyCommand, CreatePolicyType,
    CreateRule, CreateRuleAction, CreateRuleDoKind, CreateRuleEvent, CreateSemanticView,
    CreateTable, CreateTableCopyKind, CreateTextSearch, CreateTrigger, CreateUserMapping,
    CreateView, Deduplicate, DeferrableInitial, DetachPartitionMode, DistStyle, DropBehavior,
    DropExtension, DropFunction, DropOperator, DropOperatorClass, DropOperatorFamily,
    DropOperatorSignature, DropPolicy, DropRule, DropTrigger, ExternalFunctionCompression,
    ExternalFunctionHeader, ExternalFunctionParams, ExternalTablePartitionColumn, ForValues,
    ForeignDataWrapperRoutineClause, FunctionReturnType, GeneratedAs, GeneratedExpressionMode,
    IdentityParameters, IdentityProperty, IdentityPropertyFormatKind, IdentityPropertyKind,
    IdentityPropertyOrder, IndexColumn, IndexOption, IndexType, KeyOrIndexDisplay,
    ModifyBackupAction, Msck, NullsDistinctOption, OperatorArgTypes, OperatorClassItem,
    OperatorFamilyDropItem, OperatorFamilyItem, OperatorOption, OperatorPurpose, Owner, Partition,
    PartitionBoundValue, ProcedureExecuteAs, ProcedureParam, ReferentialAction,
    RenameTableNameKind, ReplicaIdentity, SemanticViewClause, SemanticViewColumnAccess,
    SemanticViewCortexSearch, SemanticViewDistinctRange, SemanticViewExecuteAs, SemanticViewExpr,
    SemanticViewImmutableWhere, SemanticViewImport, SemanticViewImportAiAction,
    SemanticViewImportSelector, SemanticViewNonAdditiveDimension, SemanticViewRelationship,
    SemanticViewTable, SemanticViewTableSource, SemanticViewVariable, SqliteTableOption,
    SqliteTableOptions,
    TableArchive, TagsColumnOption, TextSearchObjectType, TriggerObjectKind, Truncate,
    UserDefinedTypeCompositeAttributeDef, UserDefinedTypeInternalLength,
    UserDefinedTypeRangeOption, UserDefinedTypeRepresentation, UserDefinedTypeSqlDefinitionOption,
    UserDefinedTypeStorage, UserMappingUser, ViewCheckOption, ViewColumnDef,
    VirtualTableModuleArgument, WithData, XmlOption,
};
pub use self::dml::{
    Delete, Insert, InsertOverriding, Merge, MergeAction, MergeClause, MergeClauseKind,
    MergeInsertExpr, MergeInsertKind, MergeUpdateExpr, MergeUpdateKind, MultiTableInsertIntoClause,
    MultiTableInsertType, MultiTableInsertValue, MultiTableInsertValues,
    MultiTableInsertWhenClause, OutputClause, Update,
};
pub use self::operator::{BinaryOperator, UnaryOperator};
pub use self::query::{
    AfterMatchSkip, ConnectByKind, Cte, CteAsMaterialized, Distinct, EmptyMatchesMode,
    ExceptSelectItem, ExcludeSelectItem, ExprWithAlias, ExprWithAliasAndOrderBy, Fetch, ForClause,
    ForJson, ForXml, FormatClause, GroupByExpr, GroupByWithModifier, IdentWithAlias,
    IlikeSelectItem, InputFormatClause, Interpolate, InterpolateExpr, Join, JoinConstraint,
    JoinOperator, JsonTableColumn, JsonTableColumnErrorHandling, JsonTableNamedColumn,
    JsonTableNestedColumn, LateralView, LimitClause, LockClause, LockType, MatchRecognizePattern,
    MatchRecognizeSymbol, Measure, NamedWindowDefinition, NamedWindowExpr, NonBlock, Offset,
    OffsetRows, OpenJsonTableColumn, OrderBy, OrderByExpr, OrderByKind, OrderByOptions,
    OrderBySort, PipeOperator, PivotValueSource, ProjectionSelect, Query, RenameSelectItem,
    RepetitionQuantifier, ReplaceSelectElement, ReplaceSelectItem, Resample,
    ResampleMetadataColumn, ResampleMetadataColumnKind, RowsPerMatch, RunningFinal, Select,
    SelectFlavor, SelectInto, SelectItem, SelectItemQualifiedWildcardKind, SelectModifiers,
    SemanticViewQueryClause, SemanticViewVariableAssignment, SemanticViewVariableOperator, SetExpr,
    SetOperator, SetQuantifier, Setting, SymbolDefinition, Table,
    TableAlias, TableAliasColumnDef, TableFactor, TableFunctionArgs, TableIndexDirective,
    TableIndexHintForClause, TableIndexHintType, TableIndexHints, TableIndexType, TableInheritance,
    TableSample, TableSampleBucket, TableSampleKind, TableSampleMethod, TableSampleModifier,
    TableSampleQuantity, TableSampleSeed, TableSampleSeedModifier, TableSampleUnit, TableVersion,
    TableWithJoins, Top, TopQuantity, UpdateTableFromKind, ValueTableMode, Values,
    WildcardAdditionalOptions, With, WithFill, XmlNamespaceDefinition, XmlPassingArgument,
    XmlPassingClause, XmlTableColumn, XmlTableColumnOption,
};

pub use self::trigger::{
    TriggerEvent, TriggerExecBody, TriggerExecBodyType, TriggerObject, TriggerPeriod,
    TriggerReferencing, TriggerReferencingType,
};

pub use self::value::{
    DateTimeField, DollarQuotedString, NormalizationForm, QuoteDelimitedString, TrimWhereField,
    Value, ValueWithSpan, escape_double_quote_string, escape_quoted_string,
};

use crate::ast::helpers::key_value_options::KeyValueOptions;
use crate::ast::helpers::stmt_data_loading::StageParamsObject;

#[cfg(feature = "visitor")]
pub use visitor::*;

pub use self::data_type::GeometricTypeKind;

mod data_type;
mod dcl;
mod ddl;
mod dml;
/// Helper modules for building and manipulating AST nodes.
pub mod helpers;
pub mod table_constraints;
pub use table_constraints::{
    CheckConstraint, ConstraintUsingIndex, ExcludeConstraint, ExcludeConstraintElement,
    ExcludeConstraintOperator, ForeignKeyConstraint, FullTextOrSpatialConstraint, IndexConstraint,
    NotNullConstraint, PrimaryKeyConstraint, TableConstraint, UniqueConstraint,
};
mod operator;
mod query;
mod spans;
pub use spans::Spanned;

pub mod comments;
mod trigger;
mod value;

#[cfg(feature = "visitor")]
mod visitor;

/// Helper used to format a slice using a separator string (e.g., `", "`).
pub struct DisplaySeparated<'a, T>
where
    T: fmt::Display,
{
    slice: &'a [T],
    sep: &'static str,
}

impl<T> fmt::Display for DisplaySeparated<'_, T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut delim = "";
        for t in self.slice {
            f.write_str(delim)?;
            delim = self.sep;
            t.fmt(f)?;
        }
        Ok(())
    }
}

pub(crate) fn display_separated<'a, T>(slice: &'a [T], sep: &'static str) -> DisplaySeparated<'a, T>
where
    T: fmt::Display,
{
    DisplaySeparated { slice, sep }
}

pub(crate) fn display_comma_separated<T>(slice: &[T]) -> DisplaySeparated<'_, T>
where
    T: fmt::Display,
{
    DisplaySeparated { slice, sep: ", " }
}

/// Writes the given statements to the formatter, each ending with
/// a semicolon and space separated.
fn format_statement_list(f: &mut fmt::Formatter, statements: &[Statement]) -> fmt::Result {
    write!(f, "{}", display_separated(statements, "; "))?;
    // We manually insert semicolon for the last statement,
    // since display_separated doesn't handle that case.
    write!(f, ";")
}

/// Writes ` BEGIN ATOMIC <statements> END`.
fn format_begin_atomic(f: &mut fmt::Formatter, statements: &[Statement]) -> fmt::Result {
    write!(f, " BEGIN ATOMIC")?;
    if !statements.is_empty() {
        write!(f, " ")?;
        format_statement_list(f, statements)?;
    }
    write!(f, " END")
}

/// A item `T` enclosed in a pair of parentheses
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct Parens<T> {
    /// the opening parenthesis token, i.e. `(`
    pub opening_token: AttachedToken,
    /// content enclosed in parentheses
    pub content: T,
    /// the closing parenthesis token, i.e. `)`
    pub closing_token: AttachedToken,
}

impl<T> Parens<T> {
    /// Constructor wrapping `content` into `Parens` with an empty span;
    /// useful for testing purposes.
    pub fn with_empty_span(content: T) -> Self {
        Self {
            opening_token: AttachedToken::empty(),
            content,
            closing_token: AttachedToken::empty(),
        }
    }
}

impl<T> Deref for Parens<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.content
    }
}

impl<T> DerefMut for Parens<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.content
    }
}

/// An identifier, decomposed into its value or character data and the quote style.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Ident {
    /// The value of the identifier without quotes.
    pub value: String,
    /// The starting quote if any. Valid quote characters are the single quote,
    /// double quote, backtick, and opening square bracket.
    pub quote_style: Option<char>,
    /// The span of the identifier in the original SQL string.
    pub span: Span,
}

impl PartialEq for Ident {
    fn eq(&self, other: &Self) -> bool {
        let Ident {
            value,
            quote_style,
            // exhaustiveness check; we ignore spans in comparisons
            span: _,
        } = self;

        value == &other.value && quote_style == &other.quote_style
    }
}

impl core::hash::Hash for Ident {
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        let Ident {
            value,
            quote_style,
            // exhaustiveness check; we ignore spans in hashes
            span: _,
        } = self;

        value.hash(state);
        quote_style.hash(state);
    }
}

impl Eq for Ident {}

impl PartialOrd for Ident {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Ident {
    fn cmp(&self, other: &Self) -> Ordering {
        let Ident {
            value,
            quote_style,
            // exhaustiveness check; we ignore spans in ordering
            span: _,
        } = self;

        let Ident {
            value: other_value,
            quote_style: other_quote_style,
            // exhaustiveness check; we ignore spans in ordering
            span: _,
        } = other;

        // First compare by value, then by quote_style
        value
            .cmp(other_value)
            .then_with(|| quote_style.cmp(other_quote_style))
    }
}

impl Ident {
    /// Create a new identifier with the given value and no quotes and an empty span.
    pub fn new<S>(value: S) -> Self
    where
        S: Into<String>,
    {
        Ident {
            value: value.into(),
            quote_style: None,
            span: Span::empty(),
        }
    }

    /// Create a new quoted identifier with the given quote and value. This function
    /// panics if the given quote is not a valid quote character.
    pub fn with_quote<S>(quote: char, value: S) -> Self
    where
        S: Into<String>,
    {
        assert!(quote == '\'' || quote == '"' || quote == '`' || quote == '[');
        Ident {
            value: value.into(),
            quote_style: Some(quote),
            span: Span::empty(),
        }
    }

    /// Create an `Ident` with the given `span` and `value` (unquoted).
    pub fn with_span<S>(span: Span, value: S) -> Self
    where
        S: Into<String>,
    {
        Ident {
            value: value.into(),
            quote_style: None,
            span,
        }
    }

    /// Create a quoted `Ident` with the given `quote` and `span`.
    pub fn with_quote_and_span<S>(quote: char, span: Span, value: S) -> Self
    where
        S: Into<String>,
    {
        assert!(quote == '\'' || quote == '"' || quote == '`' || quote == '[');
        Ident {
            value: value.into(),
            quote_style: Some(quote),
            span,
        }
    }
}

impl From<&str> for Ident {
    fn from(value: &str) -> Self {
        Ident {
            value: value.to_string(),
            quote_style: None,
            span: Span::empty(),
        }
    }
}

pub(crate) fn fmt_ident(
    f: &mut fmt::Formatter,
    value: &str,
    quote_style: Option<char>,
) -> fmt::Result {
    match quote_style {
        Some('[') => write!(f, "[{value}]"),
        Some(q) => {
            let escaped = value::escape_quoted_string(value, q);
            write!(f, "{q}{escaped}{q}")
        }
        None => f.write_str(value),
    }
}

impl fmt::Display for Ident {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt_ident(f, &self.value, self.quote_style)
    }
}

#[cfg(feature = "visitor")]
impl Visit for Ident {
    fn visit_dyn(&self, visitor: &mut dyn Visitor<Break = ()>) -> ControlFlow<()> {
        visitor.pre_visit_ident(self)?;
        visitor.post_visit_ident(self)
    }
}

#[cfg(feature = "visitor")]
impl VisitMut for Ident {
    fn visit_dyn(&mut self, visitor: &mut dyn VisitorMut<Break = ()>) -> ControlFlow<()> {
        visitor.pre_visit_ident(self)?;
        visitor.post_visit_ident(self)
    }
}

/// A name of a table, view, custom type, etc., possibly multi-part, i.e. db.schema.obj
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ObjectName(pub Vec<ObjectNamePart>);

#[cfg(feature = "visitor")]
impl Visit for ObjectName {
    fn visit_dyn(&self, visitor: &mut dyn Visitor<Break = ()>) -> ControlFlow<()> {
        visitor.pre_visit_object_name(self)?;
        Visit::visit_dyn(&self.0, visitor)?;
        visitor.post_visit_object_name(self)
    }
}

#[cfg(feature = "visitor")]
impl VisitMut for ObjectName {
    fn visit_dyn(&mut self, visitor: &mut dyn VisitorMut<Break = ()>) -> ControlFlow<()> {
        visitor.pre_visit_object_name(self)?;
        VisitMut::visit_dyn(&mut self.0, visitor)?;
        visitor.post_visit_object_name(self)
    }
}

impl From<Vec<Ident>> for ObjectName {
    fn from(idents: Vec<Ident>) -> Self {
        ObjectName(idents.into_iter().map(ObjectNamePart::Identifier).collect())
    }
}

impl From<Ident> for ObjectName {
    fn from(ident: Ident) -> Self {
        ObjectName(vec![ObjectNamePart::Identifier(ident)])
    }
}

impl fmt::Display for ObjectName {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", display_separated(&self.0, "."))
    }
}

/// A single part of an ObjectName
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum ObjectNamePart {
    /// A single identifier part, e.g. `schema` or `table`.
    Identifier(Ident),
    /// A function that returns an identifier (dialect-specific).
    Function(ObjectNamePartFunction),
}

impl ObjectNamePart {
    /// Return the identifier if this is an `Identifier` variant.
    pub fn as_ident(&self) -> Option<&Ident> {
        match self {
            ObjectNamePart::Identifier(ident) => Some(ident),
            ObjectNamePart::Function(_) => None,
        }
    }
}

impl fmt::Display for ObjectNamePart {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ObjectNamePart::Identifier(ident) => write!(f, "{ident}"),
            ObjectNamePart::Function(func) => write!(f, "{func}"),
        }
    }
}

/// An object name part that consists of a function that dynamically
/// constructs identifiers.
///
/// - [Snowflake](https://docs.snowflake.com/en/sql-reference/identifier-literal)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct ObjectNamePartFunction {
    /// The function name that produces the object name part.
    pub name: Ident,
    /// Function arguments used to compute the identifier.
    pub args: Vec<FunctionArg>,
}

impl fmt::Display for ObjectNamePartFunction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}(", self.name)?;
        write!(f, "{})", display_comma_separated(&self.args))
    }
}

/// Represents an Array Expression, either
/// `ARRAY[..]`, or `[..]`
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct Array {
    /// The list of expressions between brackets
    pub elem: Vec<Expr>,

    /// `true` for  `ARRAY[..]`, `false` for `[..]`
    pub named: bool,
}

impl fmt::Display for Array {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{}[{}]",
            if self.named { "ARRAY" } else { "" },
            display_comma_separated(&self.elem)
        )
    }
}

/// Represents an INTERVAL expression, roughly in the following format:
/// `INTERVAL '<value>' [ <leading_field> [ (<leading_precision>) ] ]
/// [ TO <last_field> [ (<fractional_seconds_precision>) ] ]`,
/// e.g. `INTERVAL '123:45.67' MINUTE(3) TO SECOND(2)`.
///
/// The parser does not validate the `<value>`, nor does it ensure
/// that the `<leading_field>` units >= the units in `<last_field>`,
/// so the user will have to reject intervals like `HOUR TO YEAR`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct Interval {
    /// The interval value expression (commonly a string literal).
    pub value: Box<Expr>,
    /// Optional leading time unit (e.g., `HOUR`, `MINUTE`).
    pub leading_field: Option<DateTimeField>,
    /// Optional leading precision for the leading field.
    pub leading_precision: Option<u64>,
    /// Optional trailing time unit for a range (e.g., `SECOND`).
    pub last_field: Option<DateTimeField>,
    /// The fractional seconds precision, when specified.
    ///
    /// See SQL `SECOND(n)` or `SECOND(m, n)` forms.
    pub fractional_seconds_precision: Option<u64>,
}

impl fmt::Display for Interval {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let value = self.value.as_ref();
        match (
            &self.leading_field,
            self.leading_precision,
            self.fractional_seconds_precision,
        ) {
            (
                Some(DateTimeField::Second),
                Some(leading_precision),
                Some(fractional_seconds_precision),
            ) => {
                // When the leading field is SECOND, the parser guarantees that
                // the last field is None.
                assert!(self.last_field.is_none());
                write!(
                    f,
                    "INTERVAL {value} SECOND ({leading_precision}, {fractional_seconds_precision})"
                )
            }
            _ => {
                write!(f, "INTERVAL {value}")?;
                if let Some(leading_field) = &self.leading_field {
                    write!(f, " {leading_field}")?;
                }
                if let Some(leading_precision) = self.leading_precision {
                    write!(f, " ({leading_precision})")?;
                }
                if let Some(last_field) = &self.last_field {
                    write!(f, " TO {last_field}")?;
                }
                if let Some(fractional_seconds_precision) = self.fractional_seconds_precision {
                    write!(f, " ({fractional_seconds_precision})")?;
                }
                Ok(())
            }
        }
    }
}

/// A field definition within a struct
///
/// [BigQuery]: https://cloud.google.com/bigquery/docs/reference/standard-sql/data-types#struct_type
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct StructField {
    /// Optional name of the struct field.
    pub field_name: Option<Ident>,
    /// The field data type.
    pub field_type: DataType,
    /// Struct field options (e.g., `OPTIONS(...)` on BigQuery).
    /// See [BigQuery](https://cloud.google.com/bigquery/docs/reference/standard-sql/data-definition-language#column_name_and_column_schema)
    pub options: Option<Vec<SqlOption>>,
}

impl fmt::Display for StructField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(name) = &self.field_name {
            write!(f, "{name} {}", self.field_type)?;
        } else {
            write!(f, "{}", self.field_type)?;
        }
        if let Some(options) = &self.options {
            write!(f, " OPTIONS({})", display_separated(options, ", "))
        } else {
            Ok(())
        }
    }
}

/// A field definition within a union
///
/// [DuckDB]: https://duckdb.org/docs/sql/data_types/union.html
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct UnionField {
    /// Name of the union field.
    pub field_name: Ident,
    /// Type of the union field.
    pub field_type: DataType,
}

impl fmt::Display for UnionField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.field_name, self.field_type)
    }
}

/// A dictionary field within a dictionary.
///
/// [DuckDB]: https://duckdb.org/docs/sql/data_types/struct#creating-structs
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct DictionaryField {
    /// Dictionary key identifier.
    pub key: Ident,
    /// Value expression for the dictionary entry.
    pub value: Box<Expr>,
}

impl fmt::Display for DictionaryField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.key, self.value)
    }
}

/// Represents a Map expression.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct Map {
    /// Entries of the map as key/value pairs.
    pub entries: Vec<MapEntry>,
}

impl Display for Map {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "MAP {{{}}}", display_comma_separated(&self.entries))
    }
}

/// A map field within a map.
///
/// [DuckDB]: https://duckdb.org/docs/sql/data_types/map.html#creating-maps
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct MapEntry {
    /// Key expression of the map entry.
    pub key: Box<Expr>,
    /// Value expression of the map entry.
    pub value: Box<Expr>,
}

impl fmt::Display for MapEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.key, self.value)
    }
}

/// Options for `CAST` / `TRY_CAST`
/// BigQuery: <https://cloud.google.com/bigquery/docs/reference/standard-sql/format-elements#formatting_syntax>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CastFormat {
    /// A simple cast format specified by a `Value`.
    Value(ValueWithSpan),
    /// A cast format with an explicit time zone: `(format, timezone)`.
    ValueAtTimeZone(ValueWithSpan, ValueWithSpan),
}

/// An element of a JSON path.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum JsonPathElem {
    /// Accesses an object field using dot notation, e.g. `obj:foo.bar.baz`.
    ///
    /// See <https://docs.snowflake.com/en/user-guide/querying-semistructured#dot-notation>.
    Dot {
        /// The object key text (without quotes).
        key: String,
        /// `true` when the key was quoted in the source.
        quoted: bool,
    },
    /// Accesses an object field or array element using bracket notation,
    /// e.g. `obj['foo']`.
    ///
    /// See <https://docs.snowflake.com/en/user-guide/querying-semistructured#bracket-notation>.
    Bracket {
        /// The expression used as the bracket key (string or numeric expression).
        key: Expr,
    },
    /// Access an object field using colon bracket notation
    /// e.g. `obj:['foo']`
    ///
    /// See <https://docs.databricks.com/en/sql/language-manual/functions/colonsign.html>
    ColonBracket {
        /// The expression used as the bracket key (string or numeric expression).
        key: Expr,
    },
}

/// A JSON path.
///
/// See <https://docs.snowflake.com/en/user-guide/querying-semistructured>.
/// See <https://docs.databricks.com/en/sql/language-manual/sql-ref-json-path-expression.html>.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct JsonPath {
    /// Sequence of path elements that form the JSON path.
    pub path: Vec<JsonPathElem>,
}

impl fmt::Display for JsonPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, elem) in self.path.iter().enumerate() {
            match elem {
                JsonPathElem::Dot { key, quoted } => {
                    if i == 0 {
                        write!(f, ":")?;
                    } else {
                        write!(f, ".")?;
                    }

                    if *quoted {
                        write!(f, "\"{}\"", escape_double_quote_string(key))?;
                    } else {
                        write!(f, "{key}")?;
                    }
                }
                JsonPathElem::Bracket { key } => {
                    write!(f, "[{key}]")?;
                }
                JsonPathElem::ColonBracket { key } => {
                    write!(f, ":[{key}]")?;
                }
            }
        }
        Ok(())
    }
}

/// The syntax used for in a cast expression.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CastKind {
    /// The standard SQL cast syntax, e.g. `CAST(<expr> as <datatype>)`
    Cast,
    /// A cast that returns `NULL` on failure, e.g. `TRY_CAST(<expr> as <datatype>)`.
    ///
    /// See <https://docs.snowflake.com/en/sql-reference/functions/try_cast>.
    /// See <https://learn.microsoft.com/en-us/sql/t-sql/functions/try-cast-transact-sql>.
    TryCast,
    /// A cast that returns `NULL` on failure, bigQuery-specific ,  e.g. `SAFE_CAST(<expr> as <datatype>)`.
    ///
    /// See <https://cloud.google.com/bigquery/docs/reference/standard-sql/functions-and-operators#safe_casting>.
    SafeCast,
    /// `<expr>::<datatype>`, shorthand for `CAST(<expr> AS <datatype>)`.
    DoubleColon,
    /// `<expr>?::<datatype>`, shorthand for `TRY_CAST(<expr> AS <datatype>)`.
    QuestionDoubleColon(AttachedToken),
}

/// The spelling of an [`Expr::IsNull`] test.
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum IsNullSyntax {
    /// `<expr> IS NULL`
    IsNull,
    /// `<expr> ISNULL`
    SingleKeyword,
}

impl fmt::Display for IsNullSyntax {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            IsNullSyntax::IsNull => f.write_str("IS NULL"),
            IsNullSyntax::SingleKeyword => f.write_str("ISNULL"),
        }
    }
}

/// The spelling of an [`Expr::IsNotNull`] test.
///
/// In SQLite `IS NOT` is a binary operator, so `a NOT NULL + 1` means
/// `(a NOT NULL) + 1` while `a IS NOT NULL + 1` means `a IS NOT (NULL + 1)`.
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum IsNotNullSyntax {
    /// `<expr> IS NOT NULL`
    IsNotNull,
    /// `<expr> NOT NULL`
    NotNull,
    /// `<expr> NOTNULL`
    SingleKeyword,
}

impl fmt::Display for IsNotNullSyntax {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            IsNotNullSyntax::IsNotNull => f.write_str("IS NOT NULL"),
            IsNotNullSyntax::NotNull => f.write_str("NOT NULL"),
            IsNotNullSyntax::SingleKeyword => f.write_str("NOTNULL"),
        }
    }
}

/// The operator of an [`Expr::Like`] pattern match.
///
/// Oracle's `LIKEC`, `LIKE2` and `LIKE4` take the same operands as `LIKE`
/// but count characters differently.
///
/// [Oracle](https://docs.oracle.com/en/database/oracle/oracle-database/19/sqlrf/Pattern-matching-Conditions.html)
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum LikeKind {
    /// `LIKE`, using characters as defined by the input character set
    Like,
    /// `LIKEC`, using Unicode complete characters
    LikeC,
    /// `LIKE2`, using UCS2 code points
    Like2,
    /// `LIKE4`, using UCS4 code points
    Like4,
}

impl fmt::Display for LikeKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LikeKind::Like => f.write_str("LIKE"),
            LikeKind::LikeC => f.write_str("LIKEC"),
            LikeKind::Like2 => f.write_str("LIKE2"),
            LikeKind::Like4 => f.write_str("LIKE4"),
        }
    }
}

/// `MATCH` type for constraint references
///
/// See: <https://www.postgresql.org/docs/current/sql-createtable.html#SQL-CREATETABLE-PARMS-REFERENCES>
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum ConstraintReferenceMatchKind {
    /// `MATCH FULL`
    Full,
    /// `MATCH PARTIAL`
    Partial,
    /// `MATCH SIMPLE`
    Simple,
}

impl fmt::Display for ConstraintReferenceMatchKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Full => write!(f, "MATCH FULL"),
            Self::Partial => write!(f, "MATCH PARTIAL"),
            Self::Simple => write!(f, "MATCH SIMPLE"),
        }
    }
}

/// `EXTRACT` syntax variants.
///
/// In Snowflake dialect, the `EXTRACT` expression can support either the `from` syntax
/// or the comma syntax.
///
/// See <https://docs.snowflake.com/en/sql-reference/functions/extract>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum ExtractSyntax {
    /// `EXTRACT( <date_or_time_part> FROM <date_or_time_expr> )`
    From,
    /// `EXTRACT( <date_or_time_part> , <date_or_timestamp_expr> )`
    Comma,
}

/// The syntax used in a CEIL or FLOOR expression.
///
/// The `CEIL/FLOOR(<datetime value expression> TO <time unit>)` is an Amazon Kinesis Data Analytics extension.
/// See <https://docs.aws.amazon.com/kinesisanalytics/latest/sqlref/sql-reference-ceil.html> for
/// details.
///
/// Other dialects either support `CEIL/FLOOR( <expr> [, <scale>])` format or just
/// `CEIL/FLOOR(<expr>)`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CeilFloorKind {
    /// `CEIL( <expr> TO <DateTimeField>)`
    DateTimeField(DateTimeField),
    /// `CEIL( <expr> [, <scale>])`
    Scale(ValueWithSpan),
}

/// A WHEN clause in a CASE expression containing both
/// the condition and its corresponding result
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct CaseWhen {
    /// The `WHEN` condition expression.
    pub condition: Expr,
    /// The expression returned when `condition` matches.
    pub result: Expr,
}

impl fmt::Display for CaseWhen {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("WHEN ")?;
        self.condition.fmt(f)?;
        f.write_str(" THEN")?;
        SpaceOrNewline.fmt(f)?;
        Indent(&self.result).fmt(f)?;
        Ok(())
    }
}

/// The right-hand side of an `IN` predicate, see [`Expr::In`].
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum InTarget {
    /// `(val1, val2, ...)`
    List(Vec<Expr>),
    /// `(SELECT ...)`
    Subquery(Box<Query>),
    /// `UNNEST(array_expression)`, see
    /// [BigQuery](https://cloud.google.com/bigquery/docs/reference/standard-sql/operators#in_operators)
    Unnest(Box<Expr>),
    /// A table name or table-valued function, read as `(SELECT * FROM name)`, see
    /// [SQLite](https://www.sqlite.org/lang_expr.html#in_op)
    Table {
        #[cfg_attr(feature = "visitor", visit(with = "visit_relation"))]
        /// Table or table-valued function name, visited as a relation.
        name: ObjectName,
        /// Table-valued function arguments, `None` for a plain table name.
        args: Option<Vec<FunctionArg>>,
    },
}

impl fmt::Display for InTarget {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            InTarget::List(list) => write!(f, "({})", display_comma_separated(list)),
            InTarget::Subquery(subquery) => write!(f, "({subquery})"),
            InTarget::Unnest(array_expr) => write!(f, "UNNEST({array_expr})"),
            InTarget::Table { name, args } => {
                write!(f, "{name}")?;
                if let Some(args) = args {
                    write!(f, "({})", display_comma_separated(args))?;
                }
                Ok(())
            }
        }
    }
}

/// An SQL expression of any type.
///
/// # Semantics / Type Checking
///
/// The parser does not distinguish between expressions of different types
/// (e.g. boolean vs string). The caller is responsible for detecting and
/// validating types as necessary (for example  `WHERE 1` vs `SELECT 1=1`)
/// See the [README.md] for more details.
///
/// [README.md]: https://github.com/apache/datafusion-sqlparser-rs/blob/main/README.md#syntax-vs-semantics
///
/// # Equality and Hashing Does not Include Source Locations
///
/// The `Expr` type implements `PartialEq` and `Eq` based on the semantic value
/// of the expression (not bitwise comparison). This means that `Expr` instances
/// that are semantically equivalent but have different spans (locations in the
/// source tree) will compare as equal.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(
    feature = "visitor",
    derive(Visit, VisitMut),
    visit(with = "visit_expr")
)]
pub enum Expr {
    /// Identifier e.g. table name or column name
    Identifier(Ident),
    /// The `DEFAULT` keyword in a `VALUES` row.
    Default(AttachedToken),
    /// Multi-part identifier, e.g. `table_alias.column` or `schema.table.col`
    CompoundIdentifier(Vec<Ident>),
    /// Multi-part expression access.
    ///
    /// This structure represents an access chain in structured / nested types
    /// such as maps, arrays, and lists:
    /// - Array
    ///     - A 1-dim array `a[1]` will be represented like:
    ///       `CompoundFieldAccess(Ident('a'), vec![Subscript(1)]`
    ///     - A 2-dim array `a[1][2]` will be represented like:
    ///       `CompoundFieldAccess(Ident('a'), vec![Subscript(1), Subscript(2)]`
    /// - Map or Struct (Bracket-style)
    ///     - A map `a['field1']` will be represented like:
    ///       `CompoundFieldAccess(Ident('a'), vec![Subscript('field')]`
    ///     - A 2-dim map `a['field1']['field2']` will be represented like:
    ///       `CompoundFieldAccess(Ident('a'), vec![Subscript('field1'), Subscript('field2')]`
    /// - Struct (Dot-style) (only effect when the chain contains both subscript and expr)
    ///     - A struct access `a[field1].field2` will be represented like:
    ///       `CompoundFieldAccess(Ident('a'), vec![Subscript('field1'), Ident('field2')]`
    /// - If a struct access likes `a.field1.field2`, it will be represented by CompoundIdentifier([a, field1, field2])
    CompoundFieldAccess {
        /// The base expression being accessed.
        root: Box<Expr>,
        /// Sequence of access operations (subscript or identifier accesses).
        access_chain: Vec<AccessExpr>,
    },
    /// Access data nested in a value containing semi-structured data, such as
    /// the `VARIANT` type on Snowflake. for example `src:customer[0].name`.
    ///
    /// See <https://docs.snowflake.com/en/user-guide/querying-semistructured>.
    /// See <https://docs.databricks.com/en/sql/language-manual/functions/colonsign.html>.
    JsonAccess {
        /// The value being queried.
        value: Box<Expr>,
        /// The path to the data to extract.
        path: JsonPath,
    },
    /// `IS FALSE` operator
    IsFalse(Box<Expr>),
    /// `IS NOT FALSE` operator
    IsNotFalse(Box<Expr>),
    /// `IS TRUE` operator
    IsTrue(Box<Expr>),
    /// `IS NOT TRUE` operator
    IsNotTrue(Box<Expr>),
    /// `IS NULL` operator
    IsNull {
        /// The tested expression.
        expr: Box<Expr>,
        /// How the test was written.
        syntax: IsNullSyntax,
    },
    /// `IS NOT NULL` operator
    IsNotNull {
        /// The tested expression.
        expr: Box<Expr>,
        /// How the test was written.
        syntax: IsNotNullSyntax,
    },
    /// `IS UNKNOWN` operator
    IsUnknown(Box<Expr>),
    /// `IS NOT UNKNOWN` operator
    IsNotUnknown(Box<Expr>),
    /// `IS DISTINCT FROM` operator
    IsDistinctFrom(Box<Expr>, Box<Expr>),
    /// `IS NOT DISTINCT FROM` operator
    IsNotDistinctFrom(Box<Expr>, Box<Expr>),
    /// `<expr> IS [NOT] JSON [VALUE|SCALAR|ARRAY|OBJECT] [WITH|WITHOUT UNIQUE [KEYS]]`
    IsJson {
        /// Expression being tested.
        expr: Box<Expr>,
        /// Optional JSON shape constraint.
        kind: Option<JsonPredicateType>,
        /// Optional duplicate-key handling constraint for JSON objects.
        unique_keys: Option<JsonKeyUniqueness>,
        /// `true` when `NOT` is present.
        negated: bool,
    },
    /// `<expr> IS [ NOT ] [ form ] NORMALIZED`
    IsNormalized {
        /// Expression being tested.
        expr: Box<Expr>,
        /// Optional normalization `form` (e.g., NFC, NFD).
        form: Option<NormalizationForm>,
        /// `true` when `NOT` is present.
        negated: bool,
    },
    /// `<expr> [ GLOBAL ] [ NOT ] IN <target>`
    In {
        /// Left-hand expression to test for membership.
        expr: Box<Expr>,
        /// What `expr` is tested against.
        target: InTarget,
        /// `true` when the `NOT` modifier is present.
        negated: bool,
        /// `true` when the ClickHouse `GLOBAL` modifier is present.
        global: bool,
    },
    /// `<expr> [ NOT ] BETWEEN <low> AND <high>`
    Between {
        /// Expression being compared.
        expr: Box<Expr>,
        /// `true` when the `NOT` modifier is present.
        negated: bool,
        /// Lower bound.
        low: Box<Expr>,
        /// Upper bound.
        high: Box<Expr>,
    },
    /// Binary operation e.g. `1 + 1` or `foo > bar`
    BinaryOp {
        /// Left operand.
        left: Box<Expr>,
        /// Operator between operands.
        op: BinaryOperator,
        /// Right operand.
        right: Box<Expr>,
    },
    /// `[NOT] LIKE <pattern> [ESCAPE <escape_character>]`
    Like {
        /// `true` when `NOT` is present.
        negated: bool,
        /// Snowflake supports the ANY keyword to match against a list of patterns
        /// <https://docs.snowflake.com/en/sql-reference/functions/like_any>
        any: bool,
        /// The operator: `LIKE`, or Oracle's `LIKEC`, `LIKE2` or `LIKE4`.
        kind: LikeKind,
        /// Expression to match.
        expr: Box<Expr>,
        /// Pattern expression.
        pattern: Box<Expr>,
        /// Optional escape character.
        escape_char: Option<Box<Expr>>,
    },
    /// `ILIKE` (case-insensitive `LIKE`)
    ILike {
        /// `true` when `NOT` is present.
        negated: bool,
        /// Snowflake supports the ANY keyword to match against a list of patterns
        /// <https://docs.snowflake.com/en/sql-reference/functions/like_any>
        any: bool,
        /// Expression to match.
        expr: Box<Expr>,
        /// Pattern expression.
        pattern: Box<Expr>,
        /// Optional escape character.
        escape_char: Option<Box<Expr>>,
    },
    /// Snowflake `<expr> [NOT] {LIKE|ILIKE} {ANY|ALL} (<p1>, ..., <pN>) [ESCAPE <char>]`
    /// matching a subject against a parenthesized list of patterns.
    /// <https://docs.snowflake.com/en/sql-reference/functions/like_any>
    LikeAnyAll {
        /// `true` when `NOT` is present.
        negated: bool,
        /// `true` for `ILIKE`, `false` for `LIKE`.
        ilike: bool,
        /// `true` for the `ALL` quantifier, `false` for `ANY`.
        all: bool,
        /// Subject expression to match.
        expr: Box<Expr>,
        /// List of pattern expressions.
        patterns: Vec<Expr>,
        /// Optional escape character applied to every pattern.
        escape_char: Option<Box<Expr>>,
    },
    /// `SIMILAR TO` regex
    SimilarTo {
        /// `true` when `NOT` is present.
        negated: bool,
        /// Expression to test.
        expr: Box<Expr>,
        /// Pattern expression.
        pattern: Box<Expr>,
        /// Optional escape character.
        escape_char: Option<Box<Expr>>,
    },
    /// MySQL: `RLIKE` regex or `REGEXP` regex
    RLike {
        /// `true` when `NOT` is present.
        negated: bool,
        /// Expression to test.
        expr: Box<Expr>,
        /// Pattern expression.
        pattern: Box<Expr>,
        /// true for REGEXP, false for RLIKE (no difference in semantics)
        regexp: bool,
    },
    /// `ANY` operation e.g. `foo > ANY(bar)`
    /// <https://docs.snowflake.com/en/sql-reference/operators-subquery#all-any>
    AnyOp {
        /// Left operand.
        left: Box<Expr>,
        /// Comparison operator.
        compare_op: BinaryOperator,
        /// Right-hand subquery expression.
        right: Box<Expr>,
        /// ANY and SOME are synonymous: <https://docs.cloudera.com/cdw-runtime/cloud/using-hiveql/topics/hive_comparison_predicates.html>
        is_some: bool,
    },
    /// `ALL` operation e.g. `foo > ALL(bar)`
    /// <https://docs.snowflake.com/en/sql-reference/operators-subquery#all-any>
    AllOp {
        /// Left operand.
        left: Box<Expr>,
        /// Comparison operator.
        compare_op: BinaryOperator,
        /// Right-hand subquery expression.
        right: Box<Expr>,
    },

    /// Unary operation e.g. `NOT foo`
    UnaryOp {
        /// The unary operator (e.g., `NOT`, `-`).
        op: UnaryOperator,
        /// Operand expression.
        expr: Box<Expr>,
    },
    /// CONVERT a value to a different data type or character encoding. e.g. `CONVERT(foo USING utf8mb4)`
    Convert {
        /// CONVERT (false) or TRY_CONVERT (true)
        /// <https://learn.microsoft.com/en-us/sql/t-sql/functions/try-convert-transact-sql?view=sql-server-ver16>
        is_try: bool,
        /// The expression to convert.
        expr: Box<Expr>,
        /// The target data type, if provided.
        data_type: Option<DataType>,
        /// Optional target character encoding (e.g., `utf8mb4`).
        charset: Option<ObjectName>,
        /// `true` when target precedes the value (MSSQL syntax).
        target_before_value: bool,
        /// How to translate the expression.
        ///
        /// [MSSQL]: https://learn.microsoft.com/en-us/sql/t-sql/functions/cast-and-convert-transact-sql?view=sql-server-ver16#style
        styles: Vec<Expr>,
    },
    /// `CAST` an expression to a different data type e.g. `CAST(foo AS VARCHAR(123))`
    Cast {
        /// The cast kind (e.g., `CAST`, `TRY_CAST`).
        kind: CastKind,
        /// Expression being cast.
        expr: Box<Expr>,
        /// Target data type.
        data_type: DataType,
        /// Optional CAST(string_expression AS type FORMAT format_string_expression) as used by [BigQuery]
        ///
        /// [BigQuery]: https://cloud.google.com/bigquery/docs/reference/standard-sql/format-elements#formatting_syntax
        format: Option<CastFormat>,
    },
    /// AT a timestamp to a different timezone e.g. `FROM_UNIXTIME(0) AT TIME ZONE 'UTC-06:00'`
    AtTimeZone {
        /// Timestamp expression to shift.
        timestamp: Box<Expr>,
        /// Time zone expression to apply.
        time_zone: Box<Expr>,
    },
    /// Extract a field from a timestamp e.g. `EXTRACT(MONTH FROM foo)`
    /// Or `EXTRACT(MONTH, foo)`
    ///
    /// Syntax:
    /// ```sql
    /// EXTRACT(DateTimeField FROM <expr>) | EXTRACT(DateTimeField, <expr>)
    /// ```
    Extract {
        /// Which datetime field is being extracted.
        field: DateTimeField,
        /// Syntax variant used (`From` or `Comma`).
        syntax: ExtractSyntax,
        /// Expression to extract from.
        expr: Box<Expr>,
    },
    /// ```sql
    /// CEIL(<expr> [TO DateTimeField])
    /// ```
    /// ```sql
    /// CEIL( <input_expr> [, <scale_expr> ] )
    /// ```
    Ceil {
        /// Expression to ceil.
        expr: Box<Expr>,
        /// The CEIL/FLOOR kind (datetime field or scale).
        field: CeilFloorKind,
    },
    /// ```sql
    /// FLOOR(<expr> [TO DateTimeField])
    /// ```
    /// ```sql
    /// FLOOR( <input_expr> [, <scale_expr> ] )
    ///
    Floor {
        /// Expression to floor.
        expr: Box<Expr>,
        /// The CEIL/FLOOR kind (datetime field or scale).
        field: CeilFloorKind,
    },
    /// ```sql
    /// POSITION(<expr> in <expr>)
    /// ```
    Position {
        /// Expression to search for.
        expr: Box<Expr>,
        /// Expression to search in.
        r#in: Box<Expr>,
    },
    /// ```sql
    /// SUBSTRING(<expr> [FROM <expr>] [FOR <expr>])
    /// ```
    /// or
    /// ```sql
    /// SUBSTRING(<expr>, <expr>, <expr>)
    /// ```
    Substring {
        /// Source expression.
        expr: Box<Expr>,
        /// Optional `FROM` expression.
        substring_from: Option<Box<Expr>>,
        /// Optional `FOR` expression.
        substring_for: Option<Box<Expr>>,

        /// false if the expression is represented using the `SUBSTRING(expr [FROM start] [FOR len])` syntax
        /// true if the expression is represented using the `SUBSTRING(expr, start, len)` syntax
        /// This flag is used for formatting.
        special: bool,

        /// true if the expression is represented using the `SUBSTR` shorthand
        /// This flag is used for formatting.
        shorthand: bool,
    },
    /// ```sql
    /// TRIM([BOTH | LEADING | TRAILING] [<expr> FROM] <expr>)
    /// TRIM(<expr>)
    /// TRIM(<expr>, [, characters]) -- PostgreSQL, DuckDB, Snowflake, BigQuery, Generic
    /// ```
    Trim {
        /// Which side to trim: `BOTH`, `LEADING`, or `TRAILING`.
        trim_where: Option<TrimWhereField>,
        /// Optional expression specifying what to trim from the value `expr`.
        trim_what: Option<Box<Expr>>,
        /// The expression to trim from.
        expr: Box<Expr>,
        /// Optional list of characters to trim (dialect-specific).
        trim_characters: Option<Vec<Expr>>,
    },
    /// ```sql
    /// OVERLAY(<expr> PLACING <expr> FROM <expr>[ FOR <expr> ]
    /// ```
    Overlay {
        /// The target expression being overlayed.
        expr: Box<Expr>,
        /// The expression to place into the target.
        overlay_what: Box<Expr>,
        /// The `FROM` position expression indicating where to start overlay.
        overlay_from: Box<Expr>,
        /// Optional `FOR` length expression limiting the overlay span.
        overlay_for: Option<Box<Expr>>,
    },
    /// `expr COLLATE collation`
    Collate {
        /// The expression being collated.
        expr: Box<Expr>,
        /// The collation name to apply to the expression.
        collation: ObjectName,
    },
    /// `expr FIXED DIMENSIONS (a, b)` level-of-detail clause inside a
    /// semantic view element definition; `mode` is `FIXED`, `INCLUDE` or
    /// `EXCLUDE`.
    SemanticViewLod {
        /// The expression computed at the declared grain.
        expr: Box<Expr>,
        /// The level-of-detail mode, e.g. `FIXED`.
        mode: Ident,
        /// The dimensions of the declared grain; empty is the scalar grain.
        dimensions: Vec<ObjectName>,
    },
    /// Nested expression e.g. `(foo > bar)` or `(1)`
    Nested(Box<Expr>),
    /// A literal value, such as string, number, date or NULL
    Value(ValueWithSpan),
    /// Prefixed expression, e.g. introducer strings, projection prefix
    /// <https://dev.mysql.com/doc/refman/8.0/en/charset-introducer.html>
    /// <https://docs.snowflake.com/en/sql-reference/constructs/connect-by>
    Prefixed {
        /// The prefix identifier (introducer or projection prefix).
        prefix: Ident,
        /// The value expression being prefixed.
        /// Hint: you can unwrap the string value using `value.into_string()`.
        value: Box<Expr>,
    },
    /// A constant of form `<data_type> 'value'`.
    /// This can represent ANSI SQL `DATE`, `TIME`, and `TIMESTAMP` literals (such as `DATE '2020-01-01'`),
    /// as well as constants of other types (a non-standard PostgreSQL extension).
    TypedString(TypedString),
    /// Scalar function call e.g. `LEFT(foo, 5)`
    Function(Function),
    /// An explicit `RUNNING` prefix on an operand in `MATCH_RECOGNIZE DEFINE`.
    MatchRecognizeRunning {
        /// The expression modified by `RUNNING`.
        operand: Box<Expr>,
        /// The operand's first token, retained for diagnostics after rewrites.
        operand_token: AttachedToken,
    },
    /// `CASE [<operand>] WHEN <condition> THEN <result> ... [ELSE <result>] END`
    ///
    /// Note we only recognize a complete single expression as `<condition>`,
    /// not `< 0` nor `1, 2, 3` as allowed in a `<simple when clause>` per
    /// <https://jakewheat.github.io/sql-overview/sql-2011-foundation-grammar.html#simple-when-clause>
    Case {
        /// The attached `CASE` token (keeps original spacing/comments).
        case_token: AttachedToken,
        /// The attached `END` token (keeps original spacing/comments).
        end_token: AttachedToken,
        /// Optional operand expression after `CASE` (for simple CASE).
        operand: Option<Box<Expr>>,
        /// The `WHEN ... THEN` conditions and results.
        conditions: Vec<CaseWhen>,
        /// Optional `ELSE` result expression.
        else_result: Option<Box<Expr>>,
    },
    /// An exists expression `[ NOT ] EXISTS(SELECT ...)`, used in expressions like
    /// `WHERE [ NOT ] EXISTS (SELECT ...)`.
    Exists {
        /// The subquery checked by `EXISTS`.
        subquery: Box<Query>,
        /// Whether the `EXISTS` is negated (`NOT EXISTS`).
        negated: bool,
    },
    /// A parenthesized subquery `(SELECT ...)`, used in expression like
    /// `SELECT (subquery) AS x` or `WHERE (subquery) = x`
    Subquery(Box<Query>),
    /// The `GROUPING SETS` expr.
    GroupingSets(Vec<Vec<Expr>>),
    /// The `CUBE` expr.
    Cube(Vec<Vec<Expr>>),
    /// The `ROLLUP` expr.
    Rollup(Vec<Vec<Expr>>),
    /// ROW / TUPLE a single value, such as `SELECT (1, 2)`
    Tuple(Vec<Expr>),
    /// `Struct` literal expression
    /// Syntax:
    /// ```sql
    /// STRUCT<[field_name] field_type, ...>( expr1 [, ... ])
    ///
    /// [BigQuery](https://cloud.google.com/bigquery/docs/reference/standard-sql/data-types#struct_type)
    /// [Databricks](https://docs.databricks.com/en/sql/language-manual/functions/struct.html)
    /// ```
    Struct {
        /// Struct values.
        values: Vec<Expr>,
        /// Struct field definitions.
        fields: Vec<StructField>,
    },
    /// A named expression: `1 AS A`. Used in `BigQuery` typeless structs [1]
    /// and in aliased function arguments, e.g. `XMLFOREST(a AS x)` in
    /// PostgreSQL [2].
    ///
    /// [1]: https://cloud.google.com/bigquery/docs/reference/standard-sql/data-types#struct_type
    /// [2]: https://www.postgresql.org/docs/current/functions-xml.html#FUNCTIONS-PRODUCING-XML-XMLFOREST
    Named {
        /// The expression being named.
        expr: Box<Expr>,
        /// The assigned identifier name for the expression.
        name: Ident,
    },
    /// `DuckDB` specific `Struct` literal expression [1]
    ///
    /// Syntax:
    /// ```sql
    /// syntax: {'field_name': expr1[, ... ]}
    /// ```
    /// [1]: https://duckdb.org/docs/sql/data_types/struct#creating-structs
    Dictionary(Vec<DictionaryField>),
    /// `DuckDB` specific `Map` literal expression [1]
    ///
    /// Syntax:
    /// ```sql
    /// syntax: Map {key1: value1[, ... ]}
    /// ```
    /// [1]: https://duckdb.org/docs/sql/data_types/map#creating-maps
    Map(Map),
    /// An array expression e.g. `ARRAY[1, 2]`
    Array(Array),
    /// An interval expression e.g. `INTERVAL '1' YEAR`
    Interval(Interval),
    /// `MySQL` specific text search function [(1)].
    ///
    /// Syntax:
    /// ```sql
    /// MATCH (<col>, <col>, ...) AGAINST (<expr> [<search modifier>])
    ///
    /// <col> = CompoundIdentifier
    /// <expr> = String literal
    /// ```
    /// [(1)]: https://dev.mysql.com/doc/refman/8.0/en/fulltext-search.html#function_match
    MatchAgainst {
        /// `(<col>, <col>, ...)`.
        columns: Vec<ObjectName>,
        /// `<expr>`.
        match_value: ValueWithSpan,
        /// `<search modifier>`
        opt_search_modifier: Option<SearchModifier>,
    },
    /// An unqualified `*` wildcard token (e.g. `*`).
    Wildcard(AttachedToken),
    /// Qualified wildcard, e.g. `alias.*` or `schema.table.*`.
    /// (Same caveats apply to `QualifiedWildcard` as to `Wildcard`.)
    QualifiedWildcard(ObjectName, AttachedToken),
    /// Some dialects support an older syntax for outer joins where columns are
    /// marked with the `(+)` operator in the WHERE clause, for example:
    ///
    /// ```sql
    /// SELECT t1.c1, t2.c2 FROM t1, t2 WHERE t1.c1 = t2.c2 (+)
    /// ```
    ///
    /// which is equivalent to
    ///
    /// ```sql
    /// SELECT t1.c1, t2.c2 FROM t1 LEFT OUTER JOIN t2 ON t1.c1 = t2.c2
    /// ```
    ///
    /// See <https://docs.snowflake.com/en/sql-reference/constructs/where#joins-in-the-where-clause>.
    OuterJoin(Box<Expr>),
    /// A reference to the prior level in a CONNECT BY clause.
    Prior(Box<Expr>),
    /// A lambda function.
    ///
    /// Syntax:
    /// ```plaintext
    /// param -> expr | (param1, ...) -> expr
    /// ```
    ///
    /// [ClickHouse](https://clickhouse.com/docs/en/sql-reference/functions#higher-order-functions---operator-and-lambdaparams-expr-function)
    /// [Databricks](https://docs.databricks.com/en/sql/language-manual/sql-ref-lambda-functions.html)
    /// [DuckDB](https://duckdb.org/docs/stable/sql/functions/lambda)
    Lambda(LambdaFunction),
    /// Checks membership of a value in a JSON array
    MemberOf(MemberOf),
}

impl Expr {
    /// Creates a new [`Expr::Value`]
    pub fn value(value: impl Into<ValueWithSpan>) -> Self {
        Expr::Value(value.into())
    }
}

/// The contents inside the `[` and `]` in a subscript expression.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum Subscript {
    /// Accesses the element of the array at the given index.
    Index {
        /// The index expression used to access the array element.
        index: Expr,
    },

    /// Accesses a slice of an array on PostgreSQL, e.g.
    ///
    /// ```plaintext
    /// => select (array[1,2,3,4,5,6])[2:5];
    /// -----------
    /// {2,3,4,5}
    /// ```
    ///
    /// The lower and/or upper bound can be omitted to slice from the start or
    /// end of the array respectively.
    ///
    /// See <https://www.postgresql.org/docs/current/arrays.html#ARRAYS-ACCESSING>.
    ///
    /// Also supports an optional "stride" as the last element (this is not
    /// supported by postgres), e.g.
    ///
    /// ```plaintext
    /// => select (array[1,2,3,4,5,6])[1:6:2];
    /// -----------
    /// {1,3,5}
    /// ```
    Slice {
        /// Optional lower bound for the slice (inclusive).
        lower_bound: Option<Expr>,
        /// Optional upper bound for the slice (inclusive).
        upper_bound: Option<Expr>,
        /// Optional stride for the slice (step size).
        stride: Option<Expr>,
    },
}

impl fmt::Display for Subscript {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Subscript::Index { index } => write!(f, "{index}"),
            Subscript::Slice {
                lower_bound,
                upper_bound,
                stride,
            } => {
                if let Some(lower) = lower_bound {
                    write!(f, "{lower}")?;
                }
                write!(f, ":")?;
                if let Some(upper) = upper_bound {
                    write!(f, "{upper}")?;
                }
                if let Some(stride) = stride {
                    write!(f, ":")?;
                    write!(f, "{stride}")?;
                }
                Ok(())
            }
        }
    }
}

/// An element of a [`Expr::CompoundFieldAccess`].
/// It can be an expression or a subscript.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AccessExpr {
    /// Accesses a field using dot notation, e.g. `foo.bar.baz`.
    Dot(Expr),
    /// Accesses a field or array element using bracket notation, e.g. `foo['bar']`.
    Subscript(Subscript),
}

const fn is_number_expr(expr: &Expr) -> bool {
    matches!(expr, Expr::Value(v) if matches!(v.value, Value::Number(_, _)))
}

impl fmt::Display for AccessExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AccessExpr::Dot(expr) if is_number_expr(expr) => write!(f, " . {expr}"),
            AccessExpr::Dot(expr) => write!(f, ".{expr}"),
            AccessExpr::Subscript(subscript) => write!(f, "[{subscript}]"),
        }
    }
}

/// A lambda function.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct LambdaFunction {
    /// The parameters to the lambda function.
    pub params: OneOrManyWithParens<LambdaFunctionParameter>,
    /// The body of the lambda function.
    pub body: Box<Expr>,
    /// The syntax style used to write the lambda function.
    pub syntax: LambdaSyntax,
}

impl fmt::Display for LambdaFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.syntax {
            LambdaSyntax::Arrow => write!(f, "{} -> {}", self.params, self.body),
            LambdaSyntax::LambdaKeyword => {
                // For lambda keyword syntax, display params without parentheses
                // e.g., `lambda x, y : expr` not `lambda (x, y) : expr`
                write!(f, "lambda ")?;
                match &self.params {
                    OneOrManyWithParens::One(p) => write!(f, "{p}")?,
                    OneOrManyWithParens::Many(ps) => write!(f, "{}", display_comma_separated(ps))?,
                };
                write!(f, " : {}", self.body)
            }
        }
    }
}

/// A parameter to a lambda function, optionally with a data type.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct LambdaFunctionParameter {
    /// The name of the parameter
    pub name: Ident,
    /// The optional data type of the parameter
    /// [Snowflake Syntax](https://docs.snowflake.com/en/sql-reference/functions/filter#arguments)
    pub data_type: Option<DataType>,
}

impl fmt::Display for LambdaFunctionParameter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.data_type {
            Some(dt) => write!(f, "{} {}", self.name, dt),
            None => write!(f, "{}", self.name),
        }
    }
}

/// The syntax style for a lambda function.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum LambdaSyntax {
    /// Arrow syntax: `param -> expr` or `(param1, param2) -> expr`
    ///
    /// <https://docs.databricks.com/aws/en/sql/language-manual/sql-ref-lambda-functions>
    ///
    /// Supported, but deprecated in DuckDB:
    /// <https://duckdb.org/docs/stable/sql/functions/lambda>
    Arrow,
    /// Lambda keyword syntax: `lambda param : expr` or `lambda param1, param2 : expr`
    ///
    /// Recommended in DuckDB:
    /// <https://duckdb.org/docs/stable/sql/functions/lambda>
    LambdaKeyword,
}

/// Encapsulates the common pattern in SQL where either one unparenthesized item
/// such as an identifier or expression is permitted, or multiple of the same
/// item in a parenthesized list. For accessing items regardless of the form,
/// `OneOrManyWithParens` implements `Deref<Target = [T]>` and `IntoIterator`,
/// so you can call slice methods on it and iterate over items
/// # Examples
/// Accessing as a slice:
/// ```
/// # use sqlparser::ast::OneOrManyWithParens;
/// let one = OneOrManyWithParens::One("a");
///
/// assert_eq!(one[0], "a");
/// assert_eq!(one.len(), 1);
/// ```
/// Iterating:
/// ```
/// # use sqlparser::ast::OneOrManyWithParens;
/// let one = OneOrManyWithParens::One("a");
/// let many = OneOrManyWithParens::Many(vec!["a", "b"]);
///
/// assert_eq!(one.into_iter().chain(many).collect::<Vec<_>>(), vec!["a", "a", "b"] );
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum OneOrManyWithParens<T> {
    /// A single `T`, unparenthesized.
    One(T),
    /// One or more `T`s, parenthesized.
    Many(Vec<T>),
}

impl<T> Deref for OneOrManyWithParens<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        match self {
            OneOrManyWithParens::One(one) => core::slice::from_ref(one),
            OneOrManyWithParens::Many(many) => many,
        }
    }
}

impl<T> AsRef<[T]> for OneOrManyWithParens<T> {
    fn as_ref(&self) -> &[T] {
        self
    }
}

impl<'a, T> IntoIterator for &'a OneOrManyWithParens<T> {
    type Item = &'a T;
    type IntoIter = core::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Owned iterator implementation of `OneOrManyWithParens`
#[derive(Debug, Clone)]
pub struct OneOrManyWithParensIntoIter<T> {
    inner: OneOrManyWithParensIntoIterInner<T>,
}

#[derive(Debug, Clone)]
enum OneOrManyWithParensIntoIterInner<T> {
    One(core::iter::Once<T>),
    Many(<Vec<T> as IntoIterator>::IntoIter),
}

impl<T> core::iter::FusedIterator for OneOrManyWithParensIntoIter<T>
where
    core::iter::Once<T>: core::iter::FusedIterator,
    <Vec<T> as IntoIterator>::IntoIter: core::iter::FusedIterator,
{
}

impl<T> core::iter::ExactSizeIterator for OneOrManyWithParensIntoIter<T>
where
    core::iter::Once<T>: core::iter::ExactSizeIterator,
    <Vec<T> as IntoIterator>::IntoIter: core::iter::ExactSizeIterator,
{
}

impl<T> core::iter::Iterator for OneOrManyWithParensIntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.inner {
            OneOrManyWithParensIntoIterInner::One(one) => one.next(),
            OneOrManyWithParensIntoIterInner::Many(many) => many.next(),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match &self.inner {
            OneOrManyWithParensIntoIterInner::One(one) => one.size_hint(),
            OneOrManyWithParensIntoIterInner::Many(many) => many.size_hint(),
        }
    }

    fn count(self) -> usize
    where
        Self: Sized,
    {
        match self.inner {
            OneOrManyWithParensIntoIterInner::One(one) => one.count(),
            OneOrManyWithParensIntoIterInner::Many(many) => many.count(),
        }
    }

    fn fold<B, F>(mut self, init: B, f: F) -> B
    where
        Self: Sized,
        F: FnMut(B, Self::Item) -> B,
    {
        match &mut self.inner {
            OneOrManyWithParensIntoIterInner::One(one) => one.fold(init, f),
            OneOrManyWithParensIntoIterInner::Many(many) => many.fold(init, f),
        }
    }
}

impl<T> core::iter::DoubleEndedIterator for OneOrManyWithParensIntoIter<T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        match &mut self.inner {
            OneOrManyWithParensIntoIterInner::One(one) => one.next_back(),
            OneOrManyWithParensIntoIterInner::Many(many) => many.next_back(),
        }
    }
}

impl<T> IntoIterator for OneOrManyWithParens<T> {
    type Item = T;

    type IntoIter = OneOrManyWithParensIntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        let inner = match self {
            OneOrManyWithParens::One(one) => {
                OneOrManyWithParensIntoIterInner::One(core::iter::once(one))
            }
            OneOrManyWithParens::Many(many) => {
                OneOrManyWithParensIntoIterInner::Many(many.into_iter())
            }
        };

        OneOrManyWithParensIntoIter { inner }
    }
}

impl<T> fmt::Display for OneOrManyWithParens<T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OneOrManyWithParens::One(value) => write!(f, "{value}"),
            OneOrManyWithParens::Many(values) => {
                write!(f, "({})", display_comma_separated(values))
            }
        }
    }
}

impl fmt::Display for CastFormat {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CastFormat::Value(v) => write!(f, "{v}"),
            CastFormat::ValueAtTimeZone(v, tz) => write!(f, "{v} AT TIME ZONE {tz}"),
        }
    }
}

impl fmt::Display for Expr {
    #[cfg_attr(feature = "recursive-protection", recursive::recursive)]
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Expr::Identifier(s) => write!(f, "{s}"),
            Expr::Default(_) => f.write_str("DEFAULT"),
            Expr::Wildcard(_) => f.write_str("*"),
            Expr::QualifiedWildcard(prefix, _) => write!(f, "{prefix}.*"),
            Expr::CompoundIdentifier(s) => write!(f, "{}", display_separated(s, ".")),
            Expr::CompoundFieldAccess { root, access_chain } => {
                write!(f, "{root}")?;
                let mut prev_is_number = is_number_expr(root);
                for field in access_chain {
                    match field {
                        AccessExpr::Dot(expr) if prev_is_number => write!(f, " . {expr}")?,
                        _ => write!(f, "{field}")?,
                    }
                    prev_is_number = matches!(field, AccessExpr::Dot(expr) if is_number_expr(expr));
                }
                Ok(())
            }
            Expr::IsTrue(ast) => write!(f, "{ast} IS TRUE"),
            Expr::IsNotTrue(ast) => write!(f, "{ast} IS NOT TRUE"),
            Expr::IsFalse(ast) => write!(f, "{ast} IS FALSE"),
            Expr::IsNotFalse(ast) => write!(f, "{ast} IS NOT FALSE"),
            Expr::IsNull { expr, syntax } => write!(f, "{expr} {syntax}"),
            Expr::IsNotNull { expr, syntax } => write!(f, "{expr} {syntax}"),
            Expr::IsUnknown(ast) => write!(f, "{ast} IS UNKNOWN"),
            Expr::IsNotUnknown(ast) => write!(f, "{ast} IS NOT UNKNOWN"),
            Expr::IsJson {
                expr,
                kind,
                unique_keys,
                negated,
            } => {
                write!(f, "{expr} IS ")?;
                if *negated {
                    write!(f, "NOT ")?;
                }
                write!(f, "JSON")?;
                if let Some(kind) = kind {
                    write!(f, " {kind}")?;
                }
                if let Some(unique_keys) = unique_keys {
                    write!(f, " {unique_keys}")?;
                }
                Ok(())
            }
            Expr::In {
                expr,
                target,
                negated,
                global,
            } => write!(
                f,
                "{} {}{}IN {}",
                expr,
                if *global { "GLOBAL " } else { "" },
                if *negated { "NOT " } else { "" },
                target
            ),
            Expr::Between {
                expr,
                negated,
                low,
                high,
            } => write!(
                f,
                "{} {}BETWEEN {} AND {}",
                expr,
                if *negated { "NOT " } else { "" },
                low,
                high
            ),
            Expr::BinaryOp { left, op, right } => write!(f, "{left} {op} {right}"),
            Expr::Like {
                negated,
                expr,
                pattern,
                escape_char,
                any,
                kind,
            } => match escape_char {
                Some(ch) => write!(
                    f,
                    "{} {}{kind} {}{} ESCAPE {}",
                    expr,
                    if *negated { "NOT " } else { "" },
                    if *any { "ANY " } else { "" },
                    pattern,
                    ch
                ),
                _ => write!(
                    f,
                    "{} {}{kind} {}{}",
                    expr,
                    if *negated { "NOT " } else { "" },
                    if *any { "ANY " } else { "" },
                    pattern
                ),
            },
            Expr::ILike {
                negated,
                expr,
                pattern,
                escape_char,
                any,
            } => match escape_char {
                Some(ch) => write!(
                    f,
                    "{} {}ILIKE {}{} ESCAPE {}",
                    expr,
                    if *negated { "NOT " } else { "" },
                    if *any { "ANY " } else { "" },
                    pattern,
                    ch
                ),
                _ => write!(
                    f,
                    "{} {}ILIKE {}{}",
                    expr,
                    if *negated { "NOT " } else { "" },
                    if *any { "ANY " } else { "" },
                    pattern
                ),
            },
            Expr::LikeAnyAll {
                negated,
                ilike,
                all,
                expr,
                patterns,
                escape_char,
            } => {
                write!(
                    f,
                    "{} {}{} {} ({})",
                    expr,
                    if *negated { "NOT " } else { "" },
                    if *ilike { "ILIKE" } else { "LIKE" },
                    if *all { "ALL" } else { "ANY" },
                    display_comma_separated(patterns),
                )?;
                if let Some(ch) = escape_char {
                    write!(f, " ESCAPE {ch}")?;
                }
                Ok(())
            }
            Expr::RLike {
                negated,
                expr,
                pattern,
                regexp,
            } => write!(
                f,
                "{} {}{} {}",
                expr,
                if *negated { "NOT " } else { "" },
                if *regexp { "REGEXP" } else { "RLIKE" },
                pattern
            ),
            Expr::IsNormalized {
                expr,
                form,
                negated,
            } => {
                let not_ = if *negated { "NOT " } else { "" };
                if let Some(form) = form {
                    write!(f, "{} IS {}{} NORMALIZED", expr, not_, form)
                } else {
                    write!(f, "{expr} IS {not_}NORMALIZED")
                }
            }
            Expr::SimilarTo {
                negated,
                expr,
                pattern,
                escape_char,
            } => match escape_char {
                Some(ch) => write!(
                    f,
                    "{} {}SIMILAR TO {} ESCAPE {}",
                    expr,
                    if *negated { "NOT " } else { "" },
                    pattern,
                    ch
                ),
                _ => write!(
                    f,
                    "{} {}SIMILAR TO {}",
                    expr,
                    if *negated { "NOT " } else { "" },
                    pattern
                ),
            },
            Expr::AnyOp {
                left,
                compare_op,
                right,
                is_some,
            } => {
                let add_parens = !matches!(right.as_ref(), Expr::Subquery(_));
                write!(
                    f,
                    "{left} {compare_op} {}{}{right}{}",
                    if *is_some { "SOME" } else { "ANY" },
                    if add_parens { "(" } else { "" },
                    if add_parens { ")" } else { "" },
                )
            }
            Expr::AllOp {
                left,
                compare_op,
                right,
            } => {
                let add_parens = !matches!(right.as_ref(), Expr::Subquery(_));
                write!(
                    f,
                    "{left} {compare_op} ALL{}{right}{}",
                    if add_parens { "(" } else { "" },
                    if add_parens { ")" } else { "" },
                )
            }
            Expr::UnaryOp { op, expr } => match op {
                UnaryOperator::PGPostfixFactorial => {
                    if matches!(
                        expr.as_ref(),
                        Expr::UnaryOp {
                            op: UnaryOperator::PGPostfixFactorial,
                            ..
                        }
                    ) {
                        write!(f, "{expr} {op}")
                    } else {
                        write!(f, "{expr}{op}")
                    }
                }
                UnaryOperator::Not
                | UnaryOperator::BitwiseNot
                | UnaryOperator::Hash
                | UnaryOperator::AtDashAt
                | UnaryOperator::DoubleAt
                | UnaryOperator::PGAbs
                | UnaryOperator::QuestionDash
                | UnaryOperator::QuestionPipe
                | UnaryOperator::PGSquareRoot
                | UnaryOperator::PGCubeRoot => write!(f, "{op} {expr}"),
                UnaryOperator::Minus | UnaryOperator::BangNot => {
                    // Written before the check, so an enclosing
                    // `starts_with_operator_char` stops at this operator.
                    write!(f, "{op}")?;
                    if starts_with_operator_char(expr) {
                        f.write_str(" ")?;
                    }
                    write!(f, "{expr}")
                }
                UnaryOperator::Plus | UnaryOperator::PGPrefixFactorial => write!(f, "{op}{expr}"),
            },
            Expr::Convert {
                is_try,
                expr,
                target_before_value,
                data_type,
                charset,
                styles,
            } => {
                write!(f, "{}CONVERT(", if *is_try { "TRY_" } else { "" })?;
                if let Some(data_type) = data_type {
                    if let Some(charset) = charset {
                        write!(f, "{expr}, {data_type} CHARACTER SET {charset}")
                    } else if *target_before_value {
                        write!(f, "{data_type}, {expr}")
                    } else {
                        write!(f, "{expr}, {data_type}")
                    }
                } else if let Some(charset) = charset {
                    write!(f, "{expr} USING {charset}")
                } else {
                    write!(f, "{expr}") // This should never happen
                }?;
                if !styles.is_empty() {
                    write!(f, ", {}", display_comma_separated(styles))?;
                }
                write!(f, ")")
            }
            Expr::Cast {
                kind,
                expr,
                data_type,
                format,
            } => match kind {
                CastKind::Cast => {
                    if matches!(data_type, DataType::Unspecified) {
                        write!(f, "CAST({expr} AS")?;
                    } else {
                        write!(f, "CAST({expr} AS {data_type}")?;
                    }
                    if let Some(format) = format {
                        write!(f, " FORMAT {format}")?;
                    }
                    write!(f, ")")
                }
                CastKind::TryCast => {
                    if let Some(format) = format {
                        write!(f, "TRY_CAST({expr} AS {data_type} FORMAT {format})")
                    } else {
                        write!(f, "TRY_CAST({expr} AS {data_type})")
                    }
                }
                CastKind::SafeCast => {
                    if let Some(format) = format {
                        write!(f, "SAFE_CAST({expr} AS {data_type} FORMAT {format})")
                    } else {
                        write!(f, "SAFE_CAST({expr} AS {data_type})")
                    }
                }
                CastKind::DoubleColon => {
                    write!(f, "{expr}::{data_type}")
                }
                CastKind::QuestionDoubleColon(_) => {
                    write!(f, "{expr}?::{data_type}")
                }
            },
            Expr::Extract {
                field,
                syntax,
                expr,
            } => match syntax {
                ExtractSyntax::From => write!(f, "EXTRACT({field} FROM {expr})"),
                ExtractSyntax::Comma => write!(f, "EXTRACT({field}, {expr})"),
            },
            Expr::Ceil { expr, field } => match field {
                CeilFloorKind::DateTimeField(DateTimeField::NoDateTime) => {
                    write!(f, "CEIL({expr})")
                }
                CeilFloorKind::DateTimeField(dt_field) => write!(f, "CEIL({expr} TO {dt_field})"),
                CeilFloorKind::Scale(s) => write!(f, "CEIL({expr}, {s})"),
            },
            Expr::Floor { expr, field } => match field {
                CeilFloorKind::DateTimeField(DateTimeField::NoDateTime) => {
                    write!(f, "FLOOR({expr})")
                }
                CeilFloorKind::DateTimeField(dt_field) => write!(f, "FLOOR({expr} TO {dt_field})"),
                CeilFloorKind::Scale(s) => write!(f, "FLOOR({expr}, {s})"),
            },
            Expr::Position { expr, r#in } => write!(f, "POSITION({expr} IN {in})"),
            Expr::Collate { expr, collation } => write!(f, "{expr} COLLATE {collation}"),
            Expr::SemanticViewLod {
                expr,
                mode,
                dimensions,
            } => write!(
                f,
                "{expr} {mode} DIMENSIONS ({})",
                display_comma_separated(dimensions)
            ),
            Expr::Nested(ast) => write!(f, "({ast})"),
            Expr::Value(v) => write!(f, "{v}"),
            Expr::Prefixed { prefix, value } => write!(f, "{prefix} {value}"),
            Expr::TypedString(ts) => ts.fmt(f),
            Expr::Function(fun) => fun.fmt(f),
            Expr::MatchRecognizeRunning { operand, .. } => write!(f, "RUNNING {operand}"),
            Expr::Case {
                case_token: _,
                end_token: _,
                operand,
                conditions,
                else_result,
            } => {
                f.write_str("CASE")?;
                if let Some(operand) = operand {
                    f.write_str(" ")?;
                    operand.fmt(f)?;
                }
                for when in conditions {
                    SpaceOrNewline.fmt(f)?;
                    Indent(when).fmt(f)?;
                }
                if let Some(else_result) = else_result {
                    SpaceOrNewline.fmt(f)?;
                    Indent("ELSE").fmt(f)?;
                    SpaceOrNewline.fmt(f)?;
                    Indent(Indent(else_result)).fmt(f)?;
                }
                SpaceOrNewline.fmt(f)?;
                f.write_str("END")
            }
            Expr::Exists { subquery, negated } => write!(
                f,
                "{}EXISTS ({})",
                if *negated { "NOT " } else { "" },
                subquery
            ),
            Expr::Subquery(s) => write!(f, "({s})"),
            Expr::GroupingSets(sets) => {
                write!(f, "GROUPING SETS (")?;
                let mut sep = "";
                for set in sets {
                    write!(f, "{sep}")?;
                    sep = ", ";
                    write!(f, "({})", display_comma_separated(set))?;
                }
                write!(f, ")")
            }
            Expr::Cube(sets) => {
                write!(f, "CUBE (")?;
                let mut sep = "";
                for set in sets {
                    write!(f, "{sep}")?;
                    sep = ", ";
                    if set.len() == 1 {
                        write!(f, "{}", set[0])?;
                    } else {
                        write!(f, "({})", display_comma_separated(set))?;
                    }
                }
                write!(f, ")")
            }
            Expr::Rollup(sets) => {
                write!(f, "ROLLUP (")?;
                let mut sep = "";
                for set in sets {
                    write!(f, "{sep}")?;
                    sep = ", ";
                    if set.len() == 1 {
                        write!(f, "{}", set[0])?;
                    } else {
                        write!(f, "({})", display_comma_separated(set))?;
                    }
                }
                write!(f, ")")
            }
            Expr::Substring {
                expr,
                substring_from,
                substring_for,
                special,
                shorthand,
            } => {
                f.write_str("SUBSTR")?;
                if !*shorthand {
                    f.write_str("ING")?;
                }
                write!(f, "({expr}")?;
                if let Some(from_part) = substring_from {
                    if *special {
                        write!(f, ", {from_part}")?;
                    } else {
                        write!(f, " FROM {from_part}")?;
                    }
                }
                if let Some(for_part) = substring_for {
                    if *special {
                        write!(f, ", {for_part}")?;
                    } else {
                        write!(f, " FOR {for_part}")?;
                    }
                }

                write!(f, ")")
            }
            Expr::Overlay {
                expr,
                overlay_what,
                overlay_from,
                overlay_for,
            } => {
                write!(
                    f,
                    "OVERLAY({expr} PLACING {overlay_what} FROM {overlay_from}"
                )?;
                if let Some(for_part) = overlay_for {
                    write!(f, " FOR {for_part}")?;
                }

                write!(f, ")")
            }
            Expr::IsDistinctFrom(a, b) => write!(f, "{a} IS DISTINCT FROM {b}"),
            Expr::IsNotDistinctFrom(a, b) => write!(f, "{a} IS NOT DISTINCT FROM {b}"),
            Expr::Trim {
                expr,
                trim_where,
                trim_what,
                trim_characters,
            } => {
                write!(f, "TRIM(")?;
                if let Some(ident) = trim_where {
                    write!(f, "{ident} ")?;
                }
                if let Some(trim_char) = trim_what {
                    write!(f, "{trim_char} FROM {expr}")?;
                } else {
                    write!(f, "{expr}")?;
                }
                if let Some(characters) = trim_characters {
                    write!(f, ", {}", display_comma_separated(characters))?;
                }

                write!(f, ")")
            }
            Expr::Tuple(exprs) => {
                write!(f, "({})", display_comma_separated(exprs))
            }
            Expr::Struct { values, fields } => {
                if !fields.is_empty() {
                    write!(
                        f,
                        "STRUCT<{}>({})",
                        display_comma_separated(fields),
                        display_comma_separated(values)
                    )
                } else {
                    write!(f, "STRUCT({})", display_comma_separated(values))
                }
            }
            Expr::Named { expr, name } => {
                write!(f, "{expr} AS {name}")
            }
            Expr::Dictionary(fields) => {
                write!(f, "{{{}}}", display_comma_separated(fields))
            }
            Expr::Map(map) => {
                write!(f, "{map}")
            }
            Expr::Array(set) => {
                write!(f, "{set}")
            }
            Expr::JsonAccess { value, path } => {
                write!(f, "{value}{path}")
            }
            Expr::AtTimeZone {
                timestamp,
                time_zone,
            } => {
                write!(f, "{timestamp} AT TIME ZONE {time_zone}")
            }
            Expr::Interval(interval) => {
                write!(f, "{interval}")
            }
            Expr::MatchAgainst {
                columns,
                match_value: match_expr,
                opt_search_modifier,
            } => {
                write!(f, "MATCH ({}) AGAINST ", display_comma_separated(columns),)?;

                if let Some(search_modifier) = opt_search_modifier {
                    write!(f, "({match_expr} {search_modifier})")?;
                } else {
                    write!(f, "({match_expr})")?;
                }

                Ok(())
            }
            Expr::OuterJoin(expr) => {
                write!(f, "{expr} (+)")
            }
            Expr::Prior(expr) => write!(f, "PRIOR {expr}"),
            Expr::Lambda(lambda) => write!(f, "{lambda}"),
            Expr::MemberOf(member_of) => write!(f, "{member_of}"),
        }
    }
}

/// The type of a window used in `OVER` clauses.
///
/// A window can be either an inline specification (`WindowSpec`) or a
/// reference to a previously defined named window.
///
/// - `WindowSpec(WindowSpec)`: An inline window specification, e.g.
///   `OVER (PARTITION BY ... ORDER BY ...)`.
/// - `NamedWindow(Ident)`: A reference to a named window declared elsewhere.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum WindowType {
    /// An inline window specification.
    WindowSpec(WindowSpec),
    /// A reference to a previously defined named window.
    NamedWindow(Ident),
}

impl Display for WindowType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WindowType::WindowSpec(spec) => {
                f.write_str("(")?;
                NewLine.fmt(f)?;
                Indent(spec).fmt(f)?;
                NewLine.fmt(f)?;
                f.write_str(")")
            }
            WindowType::NamedWindow(name) => name.fmt(f),
        }
    }
}

/// A window specification (i.e. `OVER ([window_name] PARTITION BY .. ORDER BY .. etc.)`)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct WindowSpec {
    /// Optional window name.
    ///
    /// You can find it at least in [MySQL][1], [BigQuery][2], [PostgreSQL][3]
    ///
    /// [1]: https://dev.mysql.com/doc/refman/8.0/en/window-functions-named-windows.html
    /// [2]: https://cloud.google.com/bigquery/docs/reference/standard-sql/window-function-calls
    /// [3]: https://www.postgresql.org/docs/current/sql-expressions.html#SYNTAX-WINDOW-FUNCTIONS
    pub window_name: Option<Ident>,
    /// `OVER (PARTITION BY ...)`
    pub partition_by: Vec<Expr>,
    /// In semantic-view metrics, partition by selected dimensions except these.
    pub partition_by_excluding: bool,
    /// `OVER (ORDER BY ...)`
    pub order_by: Vec<OrderByExpr>,
    /// `OVER (window frame)`
    pub window_frame: Option<WindowFrame>,
}

impl fmt::Display for WindowSpec {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut is_first = true;
        if let Some(window_name) = &self.window_name {
            if !is_first {
                SpaceOrNewline.fmt(f)?;
            }
            is_first = false;
            write!(f, "{window_name}")?;
        }
        if !self.partition_by.is_empty() {
            if !is_first {
                SpaceOrNewline.fmt(f)?;
            }
            is_first = false;
            write!(
                f,
                "PARTITION BY {}{}",
                if self.partition_by_excluding {
                    "EXCLUDING "
                } else {
                    ""
                },
                display_comma_separated(&self.partition_by)
            )?;
        }
        if !self.order_by.is_empty() {
            if !is_first {
                SpaceOrNewline.fmt(f)?;
            }
            is_first = false;
            write!(f, "ORDER BY {}", display_comma_separated(&self.order_by))?;
        }
        if let Some(window_frame) = &self.window_frame {
            if !is_first {
                SpaceOrNewline.fmt(f)?;
            }
            if let Some(end_bound) = &window_frame.end_bound {
                write!(
                    f,
                    "{} BETWEEN {} AND {}",
                    window_frame.units, window_frame.start_bound, end_bound
                )?;
            } else {
                write!(f, "{} {}", window_frame.units, window_frame.start_bound)?;
            }
            if let Some(exclusion) = &window_frame.exclusion {
                write!(f, " {exclusion}")?;
            }
        }
        Ok(())
    }
}

/// Specifies the data processed by a window function, e.g.
/// `RANGE UNBOUNDED PRECEDING` or `ROWS BETWEEN 5 PRECEDING AND CURRENT ROW`.
///
/// Note: The parser does not validate the specified bounds; the caller should
/// reject invalid bounds like `ROWS UNBOUNDED FOLLOWING` before execution.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct WindowFrame {
    /// Units for the frame (e.g. `ROWS`, `RANGE`, `GROUPS`).
    pub units: WindowFrameUnits,
    /// The start bound of the window frame.
    pub start_bound: WindowFrameBound,
    /// The right bound of the `BETWEEN .. AND` clause. The end bound of `None`
    /// indicates the shorthand form (e.g. `ROWS 1 PRECEDING`), which must
    /// behave the same as `end_bound = WindowFrameBound::CurrentRow`.
    pub end_bound: Option<WindowFrameBound>,
    /// The optional exclusion clause for the window frame.
    pub exclusion: Option<WindowFrameExclusion>,
}

impl Default for WindowFrame {
    /// Returns default value for window frame
    ///
    /// See [this page](https://www.sqlite.org/windowfunctions.html#frame_specifications) for more details.
    fn default() -> Self {
        Self {
            units: WindowFrameUnits::Range,
            start_bound: WindowFrameBound::Preceding(None),
            end_bound: None,
            exclusion: None,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Units used to describe the window frame scope.
pub enum WindowFrameUnits {
    /// `ROWS` unit.
    Rows,
    /// `RANGE` unit.
    Range,
    /// `GROUPS` unit.
    Groups,
}

impl fmt::Display for WindowFrameUnits {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            WindowFrameUnits::Rows => "ROWS",
            WindowFrameUnits::Range => "RANGE",
            WindowFrameUnits::Groups => "GROUPS",
        })
    }
}

/// Specifies Ignore / Respect NULL within window functions.
/// For example
/// `FIRST_VALUE(column2) IGNORE NULLS OVER (PARTITION BY column1)`
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// How NULL values are treated in certain window functions.
pub enum NullTreatment {
    /// Ignore NULL values (e.g. `IGNORE NULLS`).
    IgnoreNulls,
    /// Respect NULL values (e.g. `RESPECT NULLS`).
    RespectNulls,
}

impl fmt::Display for NullTreatment {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            NullTreatment::IgnoreNulls => "IGNORE NULLS",
            NullTreatment::RespectNulls => "RESPECT NULLS",
        })
    }
}

/// Specifies [WindowFrame]'s `start_bound` and `end_bound`
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum WindowFrameBound {
    /// `CURRENT ROW`
    CurrentRow,
    /// `<N> PRECEDING` or `UNBOUNDED PRECEDING`
    Preceding(Option<Box<Expr>>),
    /// `<N> FOLLOWING` or `UNBOUNDED FOLLOWING`.
    Following(Option<Box<Expr>>),
}

impl fmt::Display for WindowFrameBound {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            WindowFrameBound::CurrentRow => f.write_str("CURRENT ROW"),
            WindowFrameBound::Preceding(None) => f.write_str("UNBOUNDED PRECEDING"),
            WindowFrameBound::Following(None) => f.write_str("UNBOUNDED FOLLOWING"),
            WindowFrameBound::Preceding(Some(n)) => write!(f, "{n} PRECEDING"),
            WindowFrameBound::Following(Some(n)) => write!(f, "{n} FOLLOWING"),
        }
    }
}

/// Specifies rows to exclude from a window frame.
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum WindowFrameExclusion {
    /// `EXCLUDE CURRENT ROW`
    CurrentRow,
    /// `EXCLUDE GROUP`
    Group,
    /// `EXCLUDE TIES`
    Ties,
    /// `EXCLUDE NO OTHERS`
    NoOthers,
}

impl fmt::Display for WindowFrameExclusion {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "EXCLUDE {}",
            match self {
                WindowFrameExclusion::CurrentRow => "CURRENT ROW",
                WindowFrameExclusion::Group => "GROUP",
                WindowFrameExclusion::Ties => "TIES",
                WindowFrameExclusion::NoOthers => "NO OTHERS",
            }
        )
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Indicates partition operation type for partition management statements.
pub enum AddDropSync {
    /// Add partitions.
    ADD,
    /// Drop partitions.
    DROP,
    /// Sync partitions.
    SYNC,
}

impl fmt::Display for AddDropSync {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AddDropSync::SYNC => f.write_str("SYNC PARTITIONS"),
            AddDropSync::DROP => f.write_str("DROP PARTITIONS"),
            AddDropSync::ADD => f.write_str("ADD PARTITIONS"),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Object kinds supported by `SHOW CREATE` statements.
pub enum ShowCreateObject {
    /// An event object for `SHOW CREATE EVENT`.
    Event,
    /// A function object for `SHOW CREATE FUNCTION`.
    Function,
    /// A procedure object for `SHOW CREATE PROCEDURE`.
    Procedure,
    /// A table object for `SHOW CREATE TABLE`.
    Table,
    /// A trigger object for `SHOW CREATE TRIGGER`.
    Trigger,
    /// A view object for `SHOW CREATE VIEW`.
    View,
}

impl fmt::Display for ShowCreateObject {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ShowCreateObject::Event => f.write_str("EVENT"),
            ShowCreateObject::Function => f.write_str("FUNCTION"),
            ShowCreateObject::Procedure => f.write_str("PROCEDURE"),
            ShowCreateObject::Table => f.write_str("TABLE"),
            ShowCreateObject::Trigger => f.write_str("TRIGGER"),
            ShowCreateObject::View => f.write_str("VIEW"),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Key-constraint catalog selected by a `SHOW ... KEYS` statement.
pub enum ShowKeysKind {
    /// `SHOW [TERSE] PRIMARY KEYS`
    Primary,
    /// `SHOW IMPORTED KEYS`
    Imported,
    /// `SHOW EXPORTED KEYS`
    Exported,
    /// `SHOW [TERSE] UNIQUE KEYS`
    Unique,
}

impl fmt::Display for ShowKeysKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ShowKeysKind::Primary => f.write_str("PRIMARY"),
            ShowKeysKind::Imported => f.write_str("IMPORTED"),
            ShowKeysKind::Exported => f.write_str("EXPORTED"),
            ShowKeysKind::Unique => f.write_str("UNIQUE"),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Objects that can be targeted by a `COMMENT` statement.
pub enum CommentObject {
    /// An alert.
    Alert,
    /// A collation.
    Collation,
    /// A table column.
    Column,
    /// A table constraint, `CONSTRAINT name ON table`.
    Constraint,
    /// A database.
    Database,
    /// A domain.
    Domain,
    /// A domain constraint, `CONSTRAINT name ON DOMAIN domain`.
    DomainConstraint,
    /// An extension.
    Extension,
    /// A foreign table.
    ForeignTable,
    /// A function.
    Function,
    /// An index.
    Index,
    /// A materialized view.
    MaterializedView,
    /// A procedure.
    Procedure,
    /// A role.
    Role,
    /// A schema.
    Schema,
    /// A sequence.
    Sequence,
    /// A table.
    Table,
    /// A type.
    Type,
    /// A user.
    User,
    /// A view.
    View,
}

impl fmt::Display for CommentObject {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CommentObject::Alert => f.write_str("ALERT"),
            CommentObject::Collation => f.write_str("COLLATION"),
            CommentObject::Column => f.write_str("COLUMN"),
            CommentObject::Constraint | CommentObject::DomainConstraint => {
                f.write_str("CONSTRAINT")
            }
            CommentObject::Database => f.write_str("DATABASE"),
            CommentObject::Domain => f.write_str("DOMAIN"),
            CommentObject::Extension => f.write_str("EXTENSION"),
            CommentObject::ForeignTable => f.write_str("FOREIGN TABLE"),
            CommentObject::Function => f.write_str("FUNCTION"),
            CommentObject::Index => f.write_str("INDEX"),
            CommentObject::MaterializedView => f.write_str("MATERIALIZED VIEW"),
            CommentObject::Procedure => f.write_str("PROCEDURE"),
            CommentObject::Role => f.write_str("ROLE"),
            CommentObject::Schema => f.write_str("SCHEMA"),
            CommentObject::Sequence => f.write_str("SEQUENCE"),
            CommentObject::Table => f.write_str("TABLE"),
            CommentObject::Type => f.write_str("TYPE"),
            CommentObject::User => f.write_str("USER"),
            CommentObject::View => f.write_str("VIEW"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Password specification variants used in user-related statements.
pub enum Password {
    /// A concrete password expression.
    Password(Expr),
    /// Represents a `NULL` password.
    NullPassword,
}

/// A `CASE` statement.
///
/// Examples:
/// ```sql
/// CASE
///     WHEN EXISTS(SELECT 1)
///         THEN SELECT 1 FROM T;
///     WHEN EXISTS(SELECT 2)
///         THEN SELECT 1 FROM U;
///     ELSE
///         SELECT 1 FROM V;
/// END CASE;
/// ```
///
/// [BigQuery](https://cloud.google.com/bigquery/docs/reference/standard-sql/procedural-language#case_search_expression)
/// [Snowflake](https://docs.snowflake.com/en/sql-reference/snowflake-scripting/case)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct CaseStatement {
    /// The `CASE` token that starts the statement.
    pub case_token: AttachedToken,
    /// Optional expression to match against in `CASE ... WHEN`.
    pub match_expr: Option<Expr>,
    /// The `WHEN ... THEN` blocks of the `CASE` statement.
    pub when_blocks: Vec<ConditionalStatementBlock>,
    /// Optional `ELSE` block for the `CASE` statement.
    pub else_block: Option<ConditionalStatementBlock>,
    /// The last token of the statement (`END` or `CASE`).
    pub end_case_token: AttachedToken,
}

impl fmt::Display for CaseStatement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let CaseStatement {
            case_token: _,
            match_expr,
            when_blocks,
            else_block,
            end_case_token: AttachedToken(end),
        } = self;

        write!(f, "CASE")?;

        if let Some(expr) = match_expr {
            write!(f, " {expr}")?;
        }

        if !when_blocks.is_empty() {
            write!(f, " {}", display_separated(when_blocks, " "))?;
        }

        if let Some(else_block) = else_block {
            write!(f, " {else_block}")?;
        }

        write!(f, " END")?;

        if let Token::Word(w) = &end.token {
            if w.keyword == Keyword::CASE {
                write!(f, " CASE")?;
            }
        }

        Ok(())
    }
}

/// An `IF` statement.
///
/// Example (BigQuery or Snowflake):
/// ```sql
/// IF TRUE THEN
///     SELECT 1;
///     SELECT 2;
/// ELSEIF TRUE THEN
///     SELECT 3;
/// ELSE
///     SELECT 4;
/// END IF
/// ```
/// [BigQuery](https://cloud.google.com/bigquery/docs/reference/standard-sql/procedural-language#if)
/// [Snowflake](https://docs.snowflake.com/en/sql-reference/snowflake-scripting/if)
///
/// Example (MSSQL):
/// ```sql
/// IF 1=1 SELECT 1 ELSE SELECT 2
/// ```
/// [MSSQL](https://learn.microsoft.com/en-us/sql/t-sql/language-elements/if-else-transact-sql?view=sql-server-ver16)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct IfStatement {
    /// The initial `IF` block containing the condition and statements.
    pub if_block: ConditionalStatementBlock,
    /// Additional `ELSEIF` blocks.
    pub elseif_blocks: Vec<ConditionalStatementBlock>,
    /// Optional `ELSE` block.
    pub else_block: Option<ConditionalStatementBlock>,
    /// Optional trailing `END` token for the `IF` statement.
    pub end_token: Option<AttachedToken>,
}

impl fmt::Display for IfStatement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let IfStatement {
            if_block,
            elseif_blocks,
            else_block,
            end_token,
        } = self;

        write!(f, "{if_block}")?;

        for elseif_block in elseif_blocks {
            write!(f, " {elseif_block}")?;
        }

        if let Some(else_block) = else_block {
            write!(f, " {else_block}")?;
        }

        if let Some(AttachedToken(end_token)) = end_token {
            write!(f, " END {end_token}")?;
        }

        Ok(())
    }
}

/// A `WHILE` statement.
///
/// Example (MSSQL):
/// ```sql
/// WHILE @@FETCH_STATUS = 0
/// BEGIN
///    FETCH NEXT FROM c1 INTO @var1, @var2;
/// END
/// ```
///
/// Example (Snowflake scripting):
/// ```sql
/// WHILE counter <= 10 DO
///   counter := counter + 1;
/// END WHILE;
/// ```
///
/// [MsSql](https://learn.microsoft.com/en-us/sql/t-sql/language-elements/while-transact-sql)
/// [Snowflake](https://docs.snowflake.com/en/sql-reference/snowflake-scripting/while)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct WhileStatement {
    /// Block executed while the condition holds.
    pub while_block: ConditionalStatementBlock,
    /// For the Snowflake-idiomatic forms `WHILE cond DO ... END WHILE` and
    /// `WHILE cond LOOP ... END LOOP`, records the opening keyword so the
    /// display impl can round-trip the source form. `None` means the legacy
    /// form (the body's own terminator is enough to round-trip).
    pub body_kind: Option<WhileBodyKind>,
}

/// Snowflake-idiomatic body opener for a [WhileStatement].
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum WhileBodyKind {
    /// `WHILE cond DO ... END WHILE`
    Do,
    /// `WHILE cond LOOP ... END LOOP`
    Loop,
}

impl fmt::Display for WhileStatement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let WhileStatement {
            while_block,
            body_kind,
        } = self;
        match body_kind {
            None => write!(f, "{while_block}")?,
            Some(kind) => {
                let (opener, closer) = match kind {
                    WhileBodyKind::Do => ("DO", "WHILE"),
                    WhileBodyKind::Loop => ("LOOP", "LOOP"),
                };
                write!(f, "WHILE")?;
                if let Some(cond) = &while_block.condition {
                    write!(f, " {cond}")?;
                }
                write!(f, " {opener}")?;
                if !while_block.conditional_statements.statements().is_empty() {
                    write!(f, " {}", while_block.conditional_statements)?;
                }
                write!(f, " END {closer}")?;
            }
        }
        Ok(())
    }
}

/// A `FOR <var> IN [REVERSE] <start> TO <end> DO ... END FOR` statement
/// (Snowflake scripting).
///
/// Example:
/// ```sql
/// FOR counter IN 1 TO 10 DO
///   counter := counter + 1;
/// END FOR;
/// ```
///
/// [Snowflake](https://docs.snowflake.com/en/sql-reference/snowflake-scripting/for)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct ForStatement {
    /// Loop counter (range form) or row variable (cursor form).
    pub var: Ident,
    /// What the loop iterates over.
    pub iteration: ForIterationSource,
    /// Loop body statements.
    pub body: ConditionalStatements,
    /// Whether the body opens with `LOOP` rather than `DO`.
    pub body_uses_loop: bool,
    /// Kept independently of the opener so mismatched delimiters survive round-tripping.
    pub end_uses_loop: bool,
    /// Closing keyword with its original source location.
    pub end_token: AttachedToken,
    /// Optional closing label, retaining identifier quoting and source location.
    pub label: Option<Ident>,
}

/// The thing a [`ForStatement`] iterates over.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum ForIterationSource {
    /// Numeric range: `[REVERSE] <start> TO <end>`.
    Range {
        /// `true` when the loop iterates from `end` down to `start`.
        reverse: bool,
        /// Inclusive lower bound (or upper bound when `reverse`).
        start: Expr,
        /// Inclusive upper bound (or lower bound when `reverse`).
        end: Expr,
    },
    /// Iterate over a cursor or query result set: `FOR row IN cursor DO`.
    ///
    /// [Snowflake](https://docs.snowflake.com/en/developer-guide/snowflake-scripting/cursors)
    Cursor(Expr),
}

impl fmt::Display for ForStatement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let ForStatement {
            var,
            iteration,
            body,
            body_uses_loop,
            end_uses_loop,
            end_token: _,
            label,
        } = self;
        write!(f, "FOR {var} IN ")?;
        match iteration {
            ForIterationSource::Range {
                reverse,
                start,
                end,
            } => {
                if *reverse {
                    write!(f, "REVERSE ")?;
                }
                write!(f, "{start} TO {end}")?;
            }
            ForIterationSource::Cursor(source) => {
                write!(f, "{source}")?;
            }
        }
        write!(f, " {}", if *body_uses_loop { "LOOP" } else { "DO" })?;
        if !body.statements().is_empty() {
            write!(f, " {body}")?;
        }
        write!(f, " END {}", if *end_uses_loop { "LOOP" } else { "FOR" })?;
        if let Some(label) = label {
            write!(f, " {label}")?;
        }
        Ok(())
    }
}

/// A `LOOP ... END LOOP` statement (Snowflake scripting).
///
/// Example:
/// ```sql
/// LOOP
///   IF (counter > 10) THEN BREAK; END IF;
///   counter := counter + 1;
/// END LOOP;
/// ```
///
/// [Snowflake](https://docs.snowflake.com/en/sql-reference/snowflake-scripting/loop)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct LoopStatement {
    /// Loop body statements.
    pub body: ConditionalStatements,
}

impl fmt::Display for LoopStatement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let LoopStatement { body } = self;
        write!(f, "LOOP")?;
        if !body.statements().is_empty() {
            write!(f, " {body}")?;
        }
        write!(f, " END LOOP")
    }
}

/// A `REPEAT ... UNTIL <cond> END REPEAT` statement (Snowflake scripting).
///
/// Example:
/// ```sql
/// REPEAT
///   counter := counter + 1;
/// UNTIL (counter > 10)
/// END REPEAT;
/// ```
///
/// [Snowflake](https://docs.snowflake.com/en/sql-reference/snowflake-scripting/repeat)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct RepeatStatement {
    /// Loop body statements.
    pub body: ConditionalStatements,
    /// Post-condition; loop exits when this expression evaluates to TRUE.
    pub until: Expr,
}

impl fmt::Display for RepeatStatement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let RepeatStatement { body, until } = self;
        write!(f, "REPEAT")?;
        if !body.statements().is_empty() {
            write!(f, " {body}")?;
        }
        write!(f, " UNTIL {until} END REPEAT")
    }
}

/// Distinct keyword for a [LoopControlStatement]. `BREAK` and `EXIT` are
/// preserved as separate variants so the AST round-trips the source form;
/// the Snowflake transformer treats them as synonyms.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum LoopControlKind {
    /// `BREAK` (Snowflake) — exit the innermost loop.
    Break,
    /// `EXIT` (Snowflake) — synonym for `BREAK`.
    Exit,
    /// `CONTINUE` (Snowflake) — jump to the next iteration of the loop.
    Continue,
    /// `ITERATE` (Snowflake) — synonym for `CONTINUE`.
    Iterate,
}

impl fmt::Display for LoopControlKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LoopControlKind::Break => write!(f, "BREAK"),
            LoopControlKind::Exit => write!(f, "EXIT"),
            LoopControlKind::Continue => write!(f, "CONTINUE"),
            LoopControlKind::Iterate => write!(f, "ITERATE"),
        }
    }
}

/// `BREAK` / `EXIT` / `CONTINUE` / `ITERATE` loop-control statement
/// (Snowflake scripting).
///
/// Snowflake allows an optional loop label on these statements (e.g.
/// `BREAK my_loop;`). The label is captured here for round-trip even
/// though no current test uses it; downstream transformers should reject
/// `Some(label)` rather than silently drop it.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct LoopControlStatement {
    /// Leading keyword with its original source location.
    pub keyword_token: AttachedToken,
    /// Which keyword was used (`BREAK` / `EXIT` / `CONTINUE` / `ITERATE`).
    pub kind: LoopControlKind,
    /// Optional loop label.
    pub label: Option<Ident>,
}

impl fmt::Display for LoopControlStatement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let LoopControlStatement { kind, label, .. } = self;
        write!(f, "{kind}")?;
        if let Some(label) = label {
            write!(f, " {label}")?;
        }
        Ok(())
    }
}

/// A block within a [Statement::Case] or [Statement::If] or [Statement::While]-like statement
///
/// Example 1:
/// ```sql
/// WHEN EXISTS(SELECT 1) THEN SELECT 1;
/// ```
///
/// Example 2:
/// ```sql
/// IF TRUE THEN SELECT 1; SELECT 2;
/// ```
///
/// Example 3:
/// ```sql
/// ELSE SELECT 1; SELECT 2;
/// ```
///
/// Example 4:
/// ```sql
/// WHILE @@FETCH_STATUS = 0
/// BEGIN
///    FETCH NEXT FROM c1 INTO @var1, @var2;
/// END
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct ConditionalStatementBlock {
    /// Token representing the start of the block (e.g., WHEN/IF/WHILE).
    pub start_token: AttachedToken,
    /// Optional condition expression for the block.
    pub condition: Option<Expr>,
    /// Optional token for the `THEN` keyword.
    pub then_token: Option<AttachedToken>,
    /// The statements contained in this conditional block.
    pub conditional_statements: ConditionalStatements,
}

impl ConditionalStatementBlock {
    /// Get the statements in this conditional block.
    pub fn statements(&self) -> &Vec<Statement> {
        self.conditional_statements.statements()
    }
}

impl fmt::Display for ConditionalStatementBlock {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let ConditionalStatementBlock {
            start_token: AttachedToken(start_token),
            condition,
            then_token,
            conditional_statements,
        } = self;

        write!(f, "{start_token}")?;

        if let Some(condition) = condition {
            write!(f, " {condition}")?;
        }

        if then_token.is_some() {
            write!(f, " THEN")?;
        }

        if !conditional_statements.statements().is_empty() {
            write!(f, " {conditional_statements}")?;
        }

        Ok(())
    }
}

/// A list of statements in a [ConditionalStatementBlock].
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Statements used inside conditional blocks (`IF`, `WHEN`, `WHILE`).
pub enum ConditionalStatements {
    /// Simple sequence of statements (no `BEGIN`/`END`).
    Sequence {
        /// The statements in the sequence.
        statements: Vec<Statement>,
    },
    /// Block enclosed by `BEGIN` and `END`.
    BeginEnd(BeginEndStatements),
}

impl ConditionalStatements {
    /// Get the statements in this conditional statements block.
    pub fn statements(&self) -> &Vec<Statement> {
        match self {
            ConditionalStatements::Sequence { statements } => statements,
            ConditionalStatements::BeginEnd(bes) => &bes.statements,
        }
    }
}

impl fmt::Display for ConditionalStatements {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConditionalStatements::Sequence { statements } => {
                if !statements.is_empty() {
                    format_statement_list(f, statements)?;
                }
                Ok(())
            }
            ConditionalStatements::BeginEnd(bes) => write!(f, "{bes}"),
        }
    }
}

/// Represents a list of statements enclosed within `BEGIN` and `END` keywords.
/// Example:
/// ```sql
/// BEGIN
///     SELECT 1;
///     SELECT 2;
/// END
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct BeginEndStatements {
    /// Token representing the `BEGIN` keyword (may include span info).
    pub begin_token: AttachedToken,
    /// Statements contained within the block.
    pub statements: Vec<Statement>,
    /// Token representing the `END` keyword (may include span info).
    pub end_token: AttachedToken,
}

impl fmt::Display for BeginEndStatements {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let BeginEndStatements {
            begin_token: AttachedToken(begin_token),
            statements,
            end_token: AttachedToken(end_token),
        } = self;

        if begin_token.token != Token::EOF {
            write!(f, "{begin_token} ")?;
        }
        if !statements.is_empty() {
            format_statement_list(f, statements)?;
        }
        if end_token.token != Token::EOF {
            write!(f, " {end_token}")?;
        }
        Ok(())
    }
}

/// A `RAISE` statement.
///
/// Examples:
/// ```sql
/// RAISE USING MESSAGE = 'error';
///
/// RAISE myerror;
/// ```
///
/// [BigQuery](https://cloud.google.com/bigquery/docs/reference/standard-sql/procedural-language#raise)
/// [Snowflake](https://docs.snowflake.com/en/sql-reference/snowflake-scripting/raise)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct RaiseStatement {
    /// Optional value provided to the RAISE statement.
    pub value: Option<RaiseStatementValue>,
}

impl fmt::Display for RaiseStatement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let RaiseStatement { value } = self;

        write!(f, "RAISE")?;
        if let Some(value) = value {
            write!(f, " {value}")?;
        }

        Ok(())
    }
}

/// Represents the error value of a [RaiseStatement].
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum RaiseStatementValue {
    /// `RAISE USING MESSAGE = 'error'`
    UsingMessage(Expr),
    /// `RAISE myerror`
    Expr(Expr),
}

impl fmt::Display for RaiseStatementValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RaiseStatementValue::Expr(expr) => write!(f, "{expr}"),
            RaiseStatementValue::UsingMessage(expr) => write!(f, "USING MESSAGE = {expr}"),
        }
    }
}

/// A MSSQL `THROW` statement.
///
/// ```sql
/// THROW [ error_number, message, state ]
/// ```
///
/// [MSSQL](https://learn.microsoft.com/en-us/sql/t-sql/language-elements/throw-transact-sql)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct ThrowStatement {
    /// Error number expression.
    pub error_number: Option<Box<Expr>>,
    /// Error message expression.
    pub message: Option<Box<Expr>>,
    /// State expression.
    pub state: Option<Box<Expr>>,
}

impl fmt::Display for ThrowStatement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ThrowStatement {
            error_number,
            message,
            state,
        } = self;

        write!(f, "THROW")?;
        if let (Some(error_number), Some(message), Some(state)) = (error_number, message, state) {
            write!(f, " {error_number}, {message}, {state}")?;
        }
        Ok(())
    }
}

/// Represents an expression assignment within a variable `DECLARE` statement.
///
/// Examples:
/// ```sql
/// DECLARE variable_name := 42
/// DECLARE variable_name DEFAULT 42
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum DeclareAssignment {
    /// Plain expression specified.
    Expr(Box<Expr>),

    /// Expression assigned via the `DEFAULT` keyword
    Default(Box<Expr>),

    /// Expression assigned via the `:=` syntax
    ///
    /// Example:
    /// ```sql
    /// DECLARE variable_name := 42;
    /// ```
    DuckAssignment(Box<Expr>),

    /// Expression via the `FOR` keyword
    ///
    /// Example:
    /// ```sql
    /// DECLARE c1 CURSOR FOR res
    /// ```
    For(Box<Expr>),

    /// Expression via the `=` syntax.
    ///
    /// Example:
    /// ```sql
    /// DECLARE @variable AS INT = 100
    /// ```
    MsSqlAssignment(Box<Expr>),
}

impl fmt::Display for DeclareAssignment {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DeclareAssignment::Expr(expr) => {
                write!(f, "{expr}")
            }
            DeclareAssignment::Default(expr) => {
                write!(f, "DEFAULT {expr}")
            }
            DeclareAssignment::DuckAssignment(expr) => {
                write!(f, ":= {expr}")
            }
            DeclareAssignment::MsSqlAssignment(expr) => {
                write!(f, "= {expr}")
            }
            DeclareAssignment::For(expr) => {
                write!(f, "FOR {expr}")
            }
        }
    }
}

/// Represents the type of a `DECLARE` statement.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum DeclareType {
    /// Cursor variable type. e.g. [Snowflake] [PostgreSQL] [MsSql]
    ///
    /// [Snowflake]: https://docs.snowflake.com/en/developer-guide/snowflake-scripting/cursors#declaring-a-cursor
    /// [PostgreSQL]: https://www.postgresql.org/docs/current/plpgsql-cursors.html
    /// [MsSql]: https://learn.microsoft.com/en-us/sql/t-sql/language-elements/declare-cursor-transact-sql
    Cursor,

    /// Result set variable type. [Snowflake]
    ///
    /// Syntax:
    /// ```text
    /// <resultset_name> RESULTSET [ { DEFAULT | := } ( <query> ) ] ;
    /// ```
    /// [Snowflake]: https://docs.snowflake.com/en/sql-reference/snowflake-scripting/declare#resultset-declaration-syntax
    ResultSet,

    /// Exception declaration syntax. [Snowflake]
    ///
    /// Syntax:
    /// ```text
    /// <exception_name> EXCEPTION [ ( <exception_number> , '<exception_message>' ) ] ;
    /// ```
    /// [Snowflake]: https://docs.snowflake.com/en/sql-reference/snowflake-scripting/declare#exception-declaration-syntax
    Exception,
}

impl fmt::Display for DeclareType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DeclareType::Cursor => {
                write!(f, "CURSOR")
            }
            DeclareType::ResultSet => {
                write!(f, "RESULTSET")
            }
            DeclareType::Exception => {
                write!(f, "EXCEPTION")
            }
        }
    }
}

/// Separator written between the declarations collected by one `DECLARE` keyword.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum DeclareSeparator {
    /// Each declaration ends with `;`, as in a Snowflake Scripting `DECLARE` section.
    ///
    /// [Snowflake](https://docs.snowflake.com/en/sql-reference/snowflake-scripting/declare)
    #[default]
    Semicolon,
    /// One comma-separated list, as in `DECLARE @a INT, @b INT`.
    ///
    /// [MsSql](https://learn.microsoft.com/en-us/sql/t-sql/language-elements/declare-local-variable-transact-sql)
    Comma,
}

/// A `DECLARE` statement.
/// [PostgreSQL] [Snowflake] [BigQuery]
///
/// Examples:
/// ```sql
/// DECLARE variable_name := 42
/// DECLARE liahona CURSOR FOR SELECT * FROM films;
/// ```
///
/// [PostgreSQL]: https://www.postgresql.org/docs/current/sql-declare.html
/// [Snowflake]: https://docs.snowflake.com/en/sql-reference/snowflake-scripting/declare
/// [BigQuery]: https://cloud.google.com/bigquery/docs/reference/standard-sql/procedural-language#declare
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct Declare {
    /// The name(s) being declared.
    /// Example: `DECLARE a, b, c DEFAULT 42;
    pub names: Vec<Ident>,
    /// Data-type assigned to the declared variable.
    /// Example: `DECLARE x INT64 DEFAULT 42;
    pub data_type: Option<DataType>,
    /// Expression being assigned to the declared variable.
    pub assignment: Option<DeclareAssignment>,
    /// Represents the type of the declared variable.
    pub declare_type: Option<DeclareType>,
    /// Causes the cursor to return data in binary rather than in text format.
    pub binary: Option<bool>,
    /// None = Not specified
    /// Some(true) = INSENSITIVE
    /// Some(false) = ASENSITIVE
    pub sensitive: Option<bool>,
    /// None = Not specified
    /// Some(true) = SCROLL
    /// Some(false) = NO SCROLL
    pub scroll: Option<bool>,
    /// None = Not specified
    /// Some(true) = WITH HOLD, specifies that the cursor can continue to be used after the transaction that created it successfully commits
    /// Some(false) = WITHOUT HOLD, specifies that the cursor cannot be used outside of the transaction that created it
    pub hold: Option<bool>,
    /// `FOR <query>` clause in a CURSOR declaration.
    pub for_query: Option<Box<Query>>,
}

impl fmt::Display for Declare {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let Declare {
            names,
            data_type,
            assignment,
            declare_type,
            binary,
            sensitive,
            scroll,
            hold,
            for_query,
        } = self;
        write!(f, "{}", display_comma_separated(names))?;

        if let Some(true) = binary {
            write!(f, " BINARY")?;
        }

        if let Some(sensitive) = sensitive {
            if *sensitive {
                write!(f, " INSENSITIVE")?;
            } else {
                write!(f, " ASENSITIVE")?;
            }
        }

        if let Some(scroll) = scroll {
            if *scroll {
                write!(f, " SCROLL")?;
            } else {
                write!(f, " NO SCROLL")?;
            }
        }

        if let Some(declare_type) = declare_type {
            write!(f, " {declare_type}")?;
        }

        if let Some(hold) = hold {
            if *hold {
                write!(f, " WITH HOLD")?;
            } else {
                write!(f, " WITHOUT HOLD")?;
            }
        }

        if let Some(query) = for_query {
            write!(f, " FOR {query}")?;
        }

        if let Some(data_type) = data_type {
            write!(f, " {data_type}")?;
        }

        if let Some(expr) = assignment {
            write!(f, " {expr}")?;
        }
        Ok(())
    }
}

/// Sql options of a `CREATE TABLE` statement.
#[derive(Debug, Default, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Options allowed within a `CREATE TABLE` statement.
pub enum CreateTableOptions {
    /// No options specified.
    #[default]
    None,
    /// Options specified using the `WITH` keyword, e.g. `WITH (k = v)`.
    With(Vec<SqlOption>),
    /// Options specified using the `OPTIONS(...)` clause.
    Options(Vec<SqlOption>),
    /// Plain space-separated options.
    Plain(Vec<SqlOption>),
    /// Table properties (e.g., TBLPROPERTIES / storage properties).
    TableProperties(Vec<SqlOption>),
}

impl fmt::Display for CreateTableOptions {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CreateTableOptions::With(with_options) => {
                write!(f, "WITH ({})", display_comma_separated(with_options))
            }
            CreateTableOptions::Options(options) => {
                write!(f, "OPTIONS({})", display_comma_separated(options))
            }
            CreateTableOptions::TableProperties(options) => {
                write!(f, "TBLPROPERTIES ({})", display_comma_separated(options))
            }
            CreateTableOptions::Plain(options) => {
                write!(f, "{}", display_separated(options, " "))
            }
            CreateTableOptions::None => Ok(()),
        }
    }
}

/// A `FROM` clause within a `DELETE` statement.
///
/// Syntax
/// ```sql
/// [FROM] table
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum FromTable {
    /// An explicit `FROM` keyword was specified.
    WithFromKeyword(Vec<TableWithJoins>),
    /// BigQuery: `FROM` keyword was omitted.
    /// <https://cloud.google.com/bigquery/docs/reference/standard-sql/dml-syntax#delete_statement>
    WithoutKeyword(Vec<TableWithJoins>),
}
impl Display for FromTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FromTable::WithFromKeyword(tables) => {
                write!(f, "FROM {}", display_comma_separated(tables))
            }
            FromTable::WithoutKeyword(tables) => {
                write!(f, "{}", display_comma_separated(tables))
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Variants for the `SET` family of statements.
pub enum Set {
    /// SQL Standard-style
    /// SET a = 1;
    /// `SET var = value` (standard SQL-style assignment).
    SingleAssignment {
        /// Optional scope modifier (`SESSION` / `LOCAL`).
        scope: Option<ContextModifier>,
        /// Whether this is a Hive-style `HIVEVAR:` assignment.
        hivevar: bool,
        /// Variable name to assign.
        variable: ObjectName,
        /// Values assigned to the variable.
        values: Vec<Expr>,
    },
    /// Snowflake-style
    /// SET (a, b, ..) = (1, 2, ..);
    /// `SET (a, b) = (1, 2)` (tuple assignment syntax).
    ParenthesizedAssignments {
        /// Variables being assigned in tuple form.
        variables: Vec<ObjectName>,
        /// Corresponding values for the variables.
        values: Vec<Expr>,
    },
    /// MySQL-style
    /// SET a = 1, b = 2, ..;
    /// `SET a = 1, b = 2` (MySQL-style comma-separated assignments).
    MultipleAssignments {
        /// List of `SET` assignments (MySQL-style comma-separated).
        assignments: Vec<SetAssignment>,
    },
    /// Session authorization for Postgres/Redshift
    ///
    /// ```sql
    /// SET SESSION AUTHORIZATION { user_name | DEFAULT }
    /// ```
    ///
    /// See <https://www.postgresql.org/docs/current/sql-set-session-authorization.html>
    /// See <https://docs.aws.amazon.com/redshift/latest/dg/r_SET_SESSION_AUTHORIZATION.html>
    SetSessionAuthorization(SetSessionAuthorizationParam),
    /// MS-SQL session
    ///
    /// See <https://learn.microsoft.com/en-us/sql/t-sql/statements/set-statements-transact-sql>
    SetSessionParam(SetSessionParamKind),
    /// ```sql
    /// SET [ SESSION | LOCAL ] ROLE role_name
    /// ```
    ///
    /// Sets session state. Examples: [ANSI][1], [Postgresql][2], [MySQL][3], and [Oracle][4]
    ///
    /// [1]: https://jakewheat.github.io/sql-overview/sql-2016-foundation-grammar.html#set-role-statement
    /// [2]: https://www.postgresql.org/docs/14/sql-set-role.html
    /// [3]: https://dev.mysql.com/doc/refman/8.0/en/set-role.html
    /// [4]: https://docs.oracle.com/cd/B19306_01/server.102/b14200/statements_10004.htm
    SetRole {
        /// Non-ANSI optional identifier to inform if the role is defined inside the current session (`SESSION`) or transaction (`LOCAL`).
        context_modifier: Option<ContextModifier>,
        /// Role name. If NONE is specified, then the current role name is removed.
        role_name: Option<Ident>,
    },
    /// ```sql
    /// SET TIME ZONE <value>
    /// ```
    ///
    /// Note: this is a PostgreSQL-specific statements
    /// `SET TIME ZONE <value>` is an alias for `SET timezone TO <value>` in PostgreSQL
    /// However, we allow it for all dialects.
    /// `SET TIME ZONE` statement. `local` indicates the `LOCAL` keyword.
    /// `SET TIME ZONE <value>` statement.
    SetTimeZone {
        /// Whether the `LOCAL` keyword was specified.
        local: bool,
        /// Time zone expression value.
        value: Expr,
    },
    /// ```sql
    /// SET NAMES 'charset_name' [COLLATE 'collation_name']
    /// ```
    SetNames {
        /// Character set name to set.
        charset_name: Ident,
        /// Optional collation name.
        collation_name: Option<String>,
    },
    /// ```sql
    /// SET NAMES DEFAULT
    /// ```
    ///
    /// Note: this is a MySQL-specific statement.
    SetNamesDefault {},
    /// ```sql
    /// SET TRANSACTION ...
    /// ```
    SetTransaction {
        /// Transaction modes (e.g., ISOLATION LEVEL, READ ONLY).
        modes: Vec<TransactionMode>,
        /// Optional snapshot value for transaction snapshot control.
        snapshot: Option<ValueWithSpan>,
        /// `true` when the `SESSION` keyword was used.
        session: bool,
    },
}

impl Display for Set {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::ParenthesizedAssignments { variables, values } => write!(
                f,
                "SET ({}) = ({})",
                display_comma_separated(variables),
                display_comma_separated(values)
            ),
            Self::MultipleAssignments { assignments } => {
                write!(f, "SET {}", display_comma_separated(assignments))
            }
            Self::SetRole {
                context_modifier,
                role_name,
            } => {
                let role_name = role_name.clone().unwrap_or_else(|| Ident::new("NONE"));
                write!(
                    f,
                    "SET {modifier}ROLE {role_name}",
                    modifier = context_modifier.map(|m| format!("{m}")).unwrap_or_default()
                )
            }
            Self::SetSessionAuthorization(kind) => write!(f, "SET SESSION AUTHORIZATION {kind}"),
            Self::SetSessionParam(kind) => write!(f, "SET {kind}"),
            Self::SetTransaction {
                modes,
                snapshot,
                session,
            } => {
                if *session {
                    write!(f, "SET SESSION CHARACTERISTICS AS TRANSACTION")?;
                } else {
                    write!(f, "SET TRANSACTION")?;
                }
                if !modes.is_empty() {
                    write!(f, " {}", display_comma_separated(modes))?;
                }
                if let Some(snapshot_id) = snapshot {
                    write!(f, " SNAPSHOT {snapshot_id}")?;
                }
                Ok(())
            }
            Self::SetTimeZone { local, value } => {
                f.write_str("SET ")?;
                if *local {
                    f.write_str("LOCAL ")?;
                }
                write!(f, "TIME ZONE {value}")
            }
            Self::SetNames {
                charset_name,
                collation_name,
            } => {
                write!(f, "SET NAMES {charset_name}")?;

                if let Some(collation) = collation_name {
                    f.write_str(" COLLATE ")?;
                    f.write_str(collation)?;
                };

                Ok(())
            }
            Self::SetNamesDefault {} => {
                f.write_str("SET NAMES DEFAULT")?;

                Ok(())
            }
            Set::SingleAssignment {
                scope,
                hivevar,
                variable,
                values,
            } => {
                write!(
                    f,
                    "SET {}{}{} = {}",
                    scope.map(|s| format!("{s}")).unwrap_or_default(),
                    if *hivevar { "HIVEVAR:" } else { "" },
                    variable,
                    display_comma_separated(values)
                )
            }
        }
    }
}

/// A representation of a `WHEN` arm with all the identifiers catched and the statements to execute
/// for the arm.
///
/// Snowflake: <https://docs.snowflake.com/en/sql-reference/snowflake-scripting/exception>
/// BigQuery: <https://cloud.google.com/bigquery/docs/reference/standard-sql/procedural-language#beginexceptionend>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct ExceptionWhen {
    /// Identifiers that trigger this branch (error conditions).
    pub idents: Vec<Ident>,
    /// Explicit handler mode; omission defaults to EXIT.
    pub mode: Option<ExceptionHandlerMode>,
    /// Statements to execute when the condition matches.
    pub statements: Vec<Statement>,
}

/// How execution proceeds after an exception handler finishes.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum ExceptionHandlerMode {
    /// Leave the block that owns the handler.
    Exit,
    /// Resume after the statement that raised the exception.
    Continue,
}

impl Display for ExceptionWhen {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "WHEN {idents}",
            idents = display_separated(&self.idents, " OR ")
        )?;
        match self.mode {
            Some(ExceptionHandlerMode::Exit) => write!(f, " EXIT")?,
            Some(ExceptionHandlerMode::Continue) => write!(f, " CONTINUE")?,
            None => {}
        }
        write!(f, " THEN")?;

        if !self.statements.is_empty() {
            write!(f, " ")?;
            format_statement_list(f, &self.statements)?;
        }

        Ok(())
    }
}

/// ANALYZE statement
///
/// Supported syntax varies by dialect:
/// - Hive: `ANALYZE TABLE t [PARTITION (...)] COMPUTE STATISTICS [NOSCAN] [FOR COLUMNS [col1, ...]] [CACHE METADATA]`
/// - PostgreSQL: `ANALYZE [VERBOSE] [t [(col1, ...)]]` See <https://www.postgresql.org/docs/current/sql-analyze.html>
/// - General: `ANALYZE [TABLE] t`
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct Analyze {
    #[cfg_attr(feature = "visitor", visit(with = "visit_relation"))]
    /// Name of the table to analyze. `None` for bare `ANALYZE`.
    pub table_name: Option<ObjectName>,
    /// Optional partition expressions to restrict the analysis.
    pub partitions: Option<Vec<Expr>>,
    /// `true` when analyzing specific columns (Hive `FOR COLUMNS` syntax).
    pub for_columns: bool,
    /// Columns to analyze.
    pub columns: Vec<Ident>,
    /// Whether to cache metadata before analyzing.
    pub cache_metadata: bool,
    /// Whether to skip scanning the table.
    pub noscan: bool,
    /// Whether to compute statistics during analysis.
    pub compute_statistics: bool,
    /// Whether the `TABLE` keyword was present.
    pub has_table_keyword: bool,
}

impl fmt::Display for Analyze {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "ANALYZE")?;
        if let Some(ref table_name) = self.table_name {
            if self.has_table_keyword {
                write!(f, " TABLE")?;
            }
            write!(f, " {table_name}")?;
        }
        if !self.for_columns && !self.columns.is_empty() {
            write!(f, " ({})", display_comma_separated(&self.columns))?;
        }
        if let Some(ref parts) = self.partitions {
            if !parts.is_empty() {
                write!(f, " PARTITION ({})", display_comma_separated(parts))?;
            }
        }
        if self.compute_statistics {
            write!(f, " COMPUTE STATISTICS")?;
        }
        if self.noscan {
            write!(f, " NOSCAN")?;
        }
        if self.cache_metadata {
            write!(f, " CACHE METADATA")?;
        }
        if self.for_columns {
            write!(f, " FOR COLUMNS")?;
            if !self.columns.is_empty() {
                write!(f, " {}", display_comma_separated(&self.columns))?;
            }
        }
        Ok(())
    }
}

/// The value of an `ALLOWED_API_AUTHENTICATION_INTEGRATIONS` /
/// `ALLOWED_AUTHENTICATION_SECRETS` clause of `CREATE EXTERNAL ACCESS
/// INTEGRATION`: an explicit list of names, or one of the bare keyword forms
/// (`NONE`, `ALL`). `ALL` is only accepted for `ALLOWED_AUTHENTICATION_SECRETS`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum ExternalAccessAllowedList {
    /// The bare `NONE` keyword.
    None,
    /// The bare `ALL` keyword.
    All,
    /// A parenthesised list of object names.
    List(Vec<ObjectName>),
}

impl fmt::Display for ExternalAccessAllowedList {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ExternalAccessAllowedList::None => write!(f, "none"),
            ExternalAccessAllowedList::All => write!(f, "all"),
            ExternalAccessAllowedList::List(names) => {
                write!(f, "({})", display_comma_separated(names))
            }
        }
    }
}

/// The value of an `ALLOWED_HTTP_RULES` clause of `CREATE EXTERNAL ACCESS
/// INTEGRATION`: the bare `NULL` keyword, or a parenthesised list whose
/// members may each be `NULL`. Both forms parse so the emulator can reproduce
/// Snowflake's diagnostics; no HTTP rule can be named successfully.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum ExternalAccessHttpRules {
    /// The bare `NULL` keyword.
    Null,
    /// A parenthesised list; a `None` member is a `NULL` list entry.
    List(Vec<Option<ObjectName>>),
}

impl fmt::Display for ExternalAccessHttpRules {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ExternalAccessHttpRules::Null => write!(f, "NULL"),
            ExternalAccessHttpRules::List(names) => {
                write!(f, "(")?;
                for (index, name) in names.iter().enumerate() {
                    if index > 0 {
                        write!(f, ", ")?;
                    }
                    match name {
                        Some(name) => write!(f, "{name}")?,
                        None => write!(f, "NULL")?,
                    }
                }
                write!(f, ")")
            }
        }
    }
}

/// A variable passed to `EXECUTE IMMEDIATE FROM ... USING`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct ExecuteImmediateVariable {
    /// Template variable name.
    pub name: Ident,
    /// Template variable value.
    pub value: Expr,
}

/// The `AS REPLICA OF` clause of `CREATE DATABASE`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct DatabaseReplica {
    /// The account-qualified source database name.
    pub source: ObjectName,
    /// The optional `DATA_RETENTION_TIME_IN_DAYS` value.
    pub retention: Option<Expr>,
}

/// A top-level statement (SELECT, INSERT, CREATE, etc.)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(
    feature = "visitor",
    derive(Visit, VisitMut),
    visit(with = "visit_statement")
)]
pub enum Statement {
    /// ```sql
    /// ANALYZE
    /// ```
    /// Analyze (Hive)
    Analyze(Analyze),
    /// `SET` statements (session, transaction, timezone, etc.).
    Set(Set),
    /// Snowflake `UNSET` of one or more session variables.
    ///
    /// ```sql
    /// UNSET v
    /// UNSET (v1, v2)
    /// ```
    Unset {
        /// Session variable names to remove.
        names: Vec<ObjectName>,
    },
    /// ```sql
    /// TRUNCATE
    /// ```
    /// Truncate (Hive)
    Truncate(Truncate),
    /// ```sql
    /// MSCK
    /// ```
    /// Msck (Hive)
    Msck(Msck),
    /// ```sql
    /// SELECT
    /// ```
    Query(Box<Query>),
    /// ```sql
    /// INSERT
    /// ```
    Insert(Insert),
    /// ```sql
    /// INSTALL
    /// ```
    Install {
        /// Only for DuckDB
        extension_name: Ident,
    },
    /// ```sql
    /// LOAD
    /// ```
    Load {
        /// Only for DuckDB
        extension_name: Ident,
    },
    // TODO: Support ROW FORMAT
    /// LOAD DATA from a directory or query source.
    Directory {
        /// Whether to overwrite existing files.
        overwrite: bool,
        /// Whether the directory is local to the server.
        local: bool,
        /// Path to the directory or files.
        path: String,
        /// Optional file format for the data.
        file_format: Option<FileFormat>,
        /// Source query providing data to load.
        source: Box<Query>,
    },
    /// A `CASE` statement.
    Case(CaseStatement),
    /// An `IF` statement.
    If(IfStatement),
    /// A `WHILE` statement.
    While(WhileStatement),
    /// A `FOR ... IN ... DO ... END FOR` statement (Snowflake scripting).
    For(ForStatement),
    /// A `LOOP ... END LOOP` statement (Snowflake scripting).
    Loop(LoopStatement),
    /// A `REPEAT ... UNTIL <cond> END REPEAT` statement (Snowflake scripting).
    Repeat(RepeatStatement),
    /// A `BREAK` / `EXIT` / `CONTINUE` / `ITERATE` loop-control statement
    /// (Snowflake scripting).
    LoopControl(LoopControlStatement),
    /// A `RAISE` statement.
    Raise(RaiseStatement),
    /// ```sql
    /// CALL <function>
    /// ```
    Call(Function),
    /// ```sql
    /// COPY [TO | FROM] ...
    /// ```
    Copy {
        /// The source of 'COPY TO', or the target of 'COPY FROM'
        source: CopySource,
        /// If true, is a 'COPY TO' statement. If false is a 'COPY FROM'
        to: bool,
        /// The target of 'COPY TO', or the source of 'COPY FROM'
        target: CopyTarget,
        /// WITH options (from PostgreSQL version 9.0)
        options: Vec<CopyOption>,
        /// WITH options (before PostgreSQL version 9.0)
        legacy_options: Vec<CopyLegacyOption>,
        /// The inline payload of `COPY ... FROM STDIN`, captured verbatim
        /// from the source text. `None` when the statement carries no
        /// inline data.
        payload: Option<CopyPayload>,
    },
    /// ```sql
    /// COPY INTO <table> | <location>
    /// ```
    /// See:
    /// <https://docs.snowflake.com/en/sql-reference/sql/copy-into-table>
    /// <https://docs.snowflake.com/en/sql-reference/sql/copy-into-location>
    ///
    /// Copy Into syntax available for Snowflake is different than the one implemented in
    /// Postgres. Although they share common prefix, it is reasonable to implement them
    /// in different enums. This can be refactored later once custom dialects
    /// are allowed to have custom Statements.
    CopyIntoSnowflake {
        /// Kind of COPY INTO operation (table or location).
        kind: CopyIntoSnowflakeKind,
        /// Target object for the COPY INTO operation.
        into: ObjectName,
        /// Optional list of target columns.
        into_columns: Option<Vec<Ident>>,
        /// Optional source object name (staged data).
        from_obj: Option<ObjectName>,
        /// Optional alias for the source object.
        from_obj_alias: Option<Ident>,
        /// Optional inline stage table-function args on the FROM stage
        /// (`@stage (FILE_FORMAT => …, PATTERN => …)`), as used in a
        /// `COPY INTO <table> FROM (SELECT … FROM @stage (…))` load.
        from_obj_args: Option<TableFunctionArgs>,
        /// Stage-specific parameters (e.g., credentials, path).
        stage_params: StageParamsObject,
        /// Optional list of transformations applied when loading.
        from_transformations: Option<Vec<StageLoadSelectItemKind>>,
        /// Optional source query instead of a staged object.
        from_query: Option<Box<Query>>,
        /// Optional list of specific file names to load. Each entry is a
        /// string literal or a wire bind placeholder (`Value::Placeholder`),
        /// kept distinct so a bound `?` can be told from a literal.
        files: Option<Vec<ValueWithSpan>>,
        /// Optional filename matching pattern: a string literal or a wire bind
        /// placeholder (`Value::Placeholder`).
        pattern: Option<ValueWithSpan>,
        /// File format options.
        file_format: KeyValueOptions,
        /// Additional copy options.
        copy_options: KeyValueOptions,
        /// Whether the parser flattened an explicit `COPY_OPTIONS` group.
        copy_options_wrapped: bool,
        /// Optional validation mode string.
        validation_mode: Option<String>,
        /// Optional partition expression for loading.
        partition: Option<Box<Expr>>,
    },
    /// ```sql
    /// OPEN cursor_name
    /// ```
    /// Opens a cursor.
    Open(OpenStatement),
    /// ```sql
    /// CLOSE
    /// ```
    /// Closes the portal underlying an open cursor.
    Close {
        /// Cursor name
        cursor: CloseCursor,
    },
    /// ```sql
    /// UPDATE
    /// ```
    Update(Update),
    /// ```sql
    /// DELETE
    /// ```
    Delete(Delete),
    /// ```sql
    /// CREATE VIEW
    /// ```
    CreateView(CreateView),
    /// ```sql
    /// CREATE TABLE
    /// ```
    CreateTable(CreateTable),
    /// ```sql
    /// CREATE VIRTUAL TABLE .. USING <module_name> (<module_args>)`
    /// ```
    /// Sqlite specific statement
    CreateVirtualTable {
        #[cfg_attr(feature = "visitor", visit(with = "visit_relation"))]
        /// Name of the virtual table module instance.
        name: ObjectName,
        /// `true` when `IF NOT EXISTS` was specified.
        if_not_exists: bool,
        /// Module name used by the virtual table.
        module_name: Ident,
        /// Arguments passed to the module.
        module_args: Vec<VirtualTableModuleArgument>,
    },
    /// ```sql
    /// `CREATE INDEX`
    /// ```
    CreateIndex(CreateIndex),
    /// ```sql
    /// CREATE ROLE
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-createrole.html)
    CreateRole(CreateRole),
    /// ```sql
    /// CREATE [OR REPLACE] DATABASE ROLE [IF NOT EXISTS] <name> [COMMENT = '...']
    /// ```
    /// Snowflake database role (scoped to a database, distinct from an
    /// account-level role).
    CreateDatabaseRole {
        /// Original CREATE token for scripting error locations.
        create_token: AttachedToken,
        /// `true` when `OR REPLACE` was specified.
        or_replace: bool,
        /// Alter an existing role or create it when absent.
        or_alter: bool,
        /// `true` when `IF NOT EXISTS` was specified.
        if_not_exists: bool,
        /// The (optionally database-qualified) role name.
        name: ObjectName,
        /// Optional `COMMENT = '...'` clause.
        comment: Option<String>,
        /// Optional `CLONE <source>` clause: the (optionally database-qualified)
        /// source database role this one is cloned from.
        clone: Option<ObjectName>,
    },
    /// Create an application-scoped role.
    CreateApplicationRole {
        /// Replace an existing role.
        or_replace: bool,
        /// Alter an existing role or create it when absent.
        or_alter: bool,
        /// Succeed when the role already exists.
        if_not_exists: bool,
        /// Optionally application-qualified role name.
        name: ObjectName,
        /// Optional comment.
        comment: Option<String>,
    },
    /// ```sql
    /// CREATE SECRET
    /// ```
    /// See [DuckDB](https://duckdb.org/docs/sql/statements/create_secret.html)
    CreateSecret {
        /// `true` when `OR REPLACE` was specified.
        or_replace: bool,
        /// Optional `TEMPORARY` flag.
        temporary: Option<bool>,
        /// `true` when `IF NOT EXISTS` was present.
        if_not_exists: bool,
        /// Optional secret name.
        name: Option<Ident>,
        /// Optional storage specifier identifier.
        storage_specifier: Option<Ident>,
        /// The secret type identifier.
        secret_type: Ident,
        /// Additional secret options.
        options: Vec<SecretOption>,
    },
    /// A `CREATE SERVER` statement.
    CreateServer(CreateServerStatement),
    /// ```sql
    /// CREATE FOREIGN TABLE
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-createforeigntable.html)
    CreateForeignTable(CreateForeignTable),
    /// ```sql
    /// CREATE FOREIGN DATA WRAPPER
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-createforeigndatawrapper.html)
    CreateForeignDataWrapper(CreateForeignDataWrapper),
    /// ```sql
    /// CREATE USER MAPPING
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-createusermapping.html)
    CreateUserMapping(CreateUserMapping),
    /// ```sql
    /// CREATE POLICY
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-createpolicy.html)
    CreatePolicy(CreatePolicy),
    /// ```sql
    /// CREATE RULE
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-createrule.html)
    CreateRule(CreateRule),
    /// ```sql
    /// CREATE CONNECTOR
    /// ```
    /// See [Hive](https://cwiki.apache.org/confluence/pages/viewpage.action?pageId=27362034#LanguageManualDDL-CreateDataConnectorCreateConnector)
    CreateConnector(CreateConnector),
    /// ```sql
    /// CREATE OPERATOR
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-createoperator.html)
    CreateOperator(CreateOperator),
    /// ```sql
    /// CREATE OPERATOR FAMILY
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-createopfamily.html)
    CreateOperatorFamily(CreateOperatorFamily),
    /// ```sql
    /// CREATE OPERATOR CLASS
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-createopclass.html)
    CreateOperatorClass(CreateOperatorClass),
    /// A `CREATE TEXT SEARCH` statement.
    ///
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/textsearch-intro.html)
    CreateTextSearch(CreateTextSearch),
    /// ```sql
    /// CREATE AGGREGATE
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-createaggregate.html)
    CreateAggregate(CreateAggregate),
    /// ```sql
    /// ALTER TABLE
    /// ```
    AlterTable(AlterTable),
    /// ```sql
    /// ALTER SCHEMA
    /// ```
    /// See [BigQuery](https://cloud.google.com/bigquery/docs/reference/standard-sql/data-definition-language#alter_schema_collate_statement)
    AlterSchema(AlterSchema),
    /// Snowflake `ALTER DATABASE … UPDATE LINKED_CATALOG SET ALLOWED_WRITE_OPERATIONS`.
    AlterCatalogLinkedWriteMode {
        /// Database to alter.
        name: ObjectName,
        /// Skip a missing database.
        if_exists: bool,
        /// New write mode.
        value: Expr,
    },
    /// ```sql
    /// ALTER INDEX
    /// ```
    AlterIndex {
        /// Name of the index to alter.
        name: ObjectName,
        /// The operation to perform on the index.
        operation: AlterIndexOperation,
    },
    /// ```sql
    /// ALTER [ MATERIALIZED ] VIEW
    /// ```
    AlterView(AlterView),
    /// ```sql
    /// ALTER VIEW <name> { MODIFY | ALTER } COLUMN <col>
    ///   { SET MASKING POLICY <p> [USING (<c>, ...)] [FORCE] | UNSET MASKING POLICY }
    /// ```
    /// Snowflake column-level masking-policy operation on a view.
    AlterViewColumn {
        /// View name.
        #[cfg_attr(feature = "visitor", visit(with = "visit_relation"))]
        name: ObjectName,
        /// Target column.
        column_name: Ident,
        /// The column operation to apply.
        op: AlterColumnOperation,
    },
    /// ```sql
    /// ALTER FUNCTION
    /// ALTER AGGREGATE
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-alterfunction.html)
    /// and [PostgreSQL](https://www.postgresql.org/docs/current/sql-alteraggregate.html)
    AlterFunction(AlterFunction),
    /// ```sql
    /// ALTER TYPE
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-altertype.html)
    /// ```
    AlterType(AlterType),
    /// ```sql
    /// ALTER COLLATION
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-altercollation.html)
    AlterCollation(AlterCollation),
    /// ```sql
    /// ALTER EXTENSION
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-alterextension.html)
    AlterExtension(AlterExtension),
    /// ```sql
    /// ALTER DATABASE
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-alterdatabase.html)
    AlterDatabase(AlterDatabase),
    /// ```sql
    /// ALTER OPERATOR
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-alteroperator.html)
    AlterOperator(AlterOperator),
    /// ```sql
    /// ALTER OPERATOR FAMILY
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-alteropfamily.html)
    AlterOperatorFamily(AlterOperatorFamily),
    /// ```sql
    /// ALTER OPERATOR CLASS
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-alteropclass.html)
    AlterOperatorClass(AlterOperatorClass),
    /// An `ALTER TEXT SEARCH` statement.
    ///
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/textsearch-configuration.html)
    AlterTextSearch(AlterTextSearch),
    /// ```sql
    /// ALTER ROLE
    /// ```
    AlterRole {
        /// Role name being altered.
        name: Ident,
        /// Operation to perform on the role.
        operation: AlterRoleOperation,
    },
    /// ```sql
    /// ALTER DATABASE ROLE [IF EXISTS] <name>
    ///     { RENAME TO <new_name> | SET COMMENT = '...' | UNSET COMMENT }
    /// ```
    /// Snowflake database role (scoped to a database, distinct from an
    /// account-level role).
    AlterDatabaseRole {
        /// `true` when `IF EXISTS` was specified.
        if_exists: bool,
        /// The (optionally database-qualified) role name being altered.
        name: ObjectName,
        /// Operation to perform on the database role.
        operation: AlterDatabaseRoleOperation,
    },
    /// Alter an application-scoped role.
    AlterApplicationRole {
        /// Succeed when the role is absent.
        if_exists: bool,
        /// Optionally application-qualified role name.
        name: ObjectName,
        /// Rename or comment operation.
        operation: AlterDatabaseRoleOperation,
    },
    /// ```sql
    /// ALTER POLICY <NAME> ON <TABLE NAME> [<OPERATION>]
    /// ```
    /// (Postgresql-specific)
    AlterPolicy(AlterPolicy),
    /// ```sql
    /// ALTER TRIGGER <NAME> ON <TABLE NAME> <OPERATION>
    /// ```
    /// (Postgresql-specific)
    AlterTrigger(AlterTrigger),
    /// ```sql
    /// ALTER CONNECTOR connector_name SET DCPROPERTIES(property_name=property_value, ...);
    /// or
    /// ALTER CONNECTOR connector_name SET URL new_url;
    /// or
    /// ALTER CONNECTOR connector_name SET OWNER [USER|ROLE] user_or_role;
    /// ```
    /// (Hive-specific)
    AlterConnector {
        /// Name of the connector to alter.
        name: Ident,
        /// Optional connector properties to set.
        properties: Option<Vec<SqlOption>>,
        /// Optional new URL for the connector.
        url: Option<String>,
        /// Optional new owner specification.
        owner: Option<ddl::AlterConnectorOwner>,
    },
    /// ```sql
    /// ALTER SESSION SET sessionParam
    /// ALTER SESSION UNSET <param_name> [ , <param_name> , ... ]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-session>
    AlterSession {
        /// true is to set for the session parameters, false is to unset
        set: bool,
        /// The session parameters to set or unset
        session_params: KeyValueOptions,
    },
    /// ```sql
    /// ATTACH DATABASE 'path/to/file' AS alias
    /// ```
    /// (SQLite-specific)
    AttachDatabase {
        /// The name to bind to the newly attached database
        schema_name: Ident,
        /// An expression that indicates the path to the database file
        database_file_name: Expr,
        /// true if the syntax is 'ATTACH DATABASE', false if it's just 'ATTACH'
        database: bool,
    },
    /// (DuckDB-specific)
    /// ```sql
    /// ATTACH 'sqlite_file.db' AS sqlite_db (READ_ONLY, TYPE SQLITE);
    /// ```
    /// See <https://duckdb.org/docs/sql/statements/attach.html>
    AttachDuckDBDatabase {
        /// `true` when `IF NOT EXISTS` was present.
        if_not_exists: bool,
        /// `true` if the syntax used `ATTACH DATABASE` rather than `ATTACH`.
        database: bool,
        /// The path identifier to the database file being attached.
        database_path: Ident,
        /// Optional alias assigned to the attached database.
        database_alias: Option<Ident>,
        /// Dialect-specific attach options (e.g., `READ_ONLY`).
        attach_options: Vec<AttachDuckDBDatabaseOption>,
    },
    /// (DuckDB-specific)
    /// ```sql
    /// DETACH db_alias;
    /// ```
    /// See <https://duckdb.org/docs/sql/statements/attach.html>
    DetachDuckDBDatabase {
        /// `true` when `IF EXISTS` was present.
        if_exists: bool,
        /// `true` if the syntax used `DETACH DATABASE` rather than `DETACH`.
        database: bool,
        /// Alias of the database to detach.
        database_alias: Ident,
    },
    /// ```sql
    /// DROP [TABLE, VIEW, ...]
    /// ```
    Drop {
        /// The type of the object to drop: TABLE, VIEW, etc.
        object_type: ObjectType,
        /// An optional `IF EXISTS` clause. (Non-standard.)
        if_exists: bool,
        /// One or more objects to drop. (ANSI SQL requires exactly one.)
        names: Vec<ObjectName>,
        /// Whether `CASCADE` was specified. This will be `false` when
        /// `RESTRICT` or no drop behavior at all was specified.
        cascade: bool,
        /// Whether `RESTRICT` was specified. This will be `false` when
        /// `CASCADE` or no drop behavior at all was specified.
        restrict: bool,
        /// Hive allows you specify whether the table's stored data will be
        /// deleted along with the dropped table
        purge: bool,
        /// Whether `DROP ICEBERG TABLE` explicitly disables purging.
        nopurge: bool,
        /// MySQL-specific "TEMPORARY" keyword
        temporary: bool,
        /// MySQL-specific drop index syntax, which requires table specification
        /// See <https://dev.mysql.com/doc/refman/8.4/en/drop-index.html>
        table: Option<ObjectName>,
    },
    /// ```sql
    /// UNDROP <TABLE | DYNAMIC TABLE | SCHEMA | DATABASE | VIEW> <name>
    /// ```
    /// Snowflake: restore the most recently dropped object of the given name
    /// within the Time Travel retention window.
    /// <https://docs.snowflake.com/en/sql-reference/sql/undrop-table>
    Undrop {
        /// The type of object to restore.
        object_type: ObjectType,
        /// The name of the object to restore.
        name: ObjectName,
    },
    /// ```sql
    /// DROP FUNCTION
    /// ```
    DropFunction(DropFunction),
    /// ```sql
    /// DROP DOMAIN
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-dropdomain.html)
    ///
    /// DROP DOMAIN [ IF EXISTS ] name [, ...] [ CASCADE | RESTRICT ]
    ///
    DropDomain(DropDomain),
    /// ```sql
    /// DROP PROCEDURE
    /// ```
    DropProcedure {
        /// `true` when `IF EXISTS` was present.
        if_exists: bool,
        /// One or more functions/procedures to drop.
        proc_desc: Vec<FunctionDesc>,
        /// Optional drop behavior (`CASCADE` or `RESTRICT`).
        drop_behavior: Option<DropBehavior>,
    },
    /// ```sql
    /// DROP SECRET
    /// ```
    DropSecret {
        /// `true` when `IF EXISTS` was present.
        if_exists: bool,
        /// Optional `TEMPORARY` marker.
        temporary: Option<bool>,
        /// Name of the secret to drop.
        name: Ident,
        /// Optional storage specifier identifier.
        storage_specifier: Option<Ident>,
    },
    ///```sql
    /// DROP POLICY
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-droppolicy.html)
    DropPolicy(DropPolicy),
    /// ```sql
    /// DROP RULE
    /// ```
    /// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-droprule.html)
    DropRule(DropRule),
    /// ```sql
    /// DROP CONNECTOR
    /// ```
    /// See [Hive](https://cwiki.apache.org/confluence/pages/viewpage.action?pageId=27362034#LanguageManualDDL-DropConnector)
    DropConnector {
        /// `true` when `IF EXISTS` was present.
        if_exists: bool,
        /// Name of the connector to drop.
        name: Ident,
    },
    /// ```sql
    /// DECLARE
    /// ```
    /// Declare Cursor Variables
    ///
    /// Note: this is a PostgreSQL-specific statement,
    /// but may also compatible with other SQL.
    Declare {
        /// Cursor declaration statements collected by `DECLARE`.
        stmts: Vec<Declare>,
        /// Separator between `stmts` in the rendered SQL.
        separator: DeclareSeparator,
    },
    /// ```sql
    /// CREATE EXTENSION [ IF NOT EXISTS ] extension_name
    ///     [ WITH ] [ SCHEMA schema_name ]
    ///              [ VERSION version ]
    ///              [ CASCADE ]
    /// ```
    ///
    /// Note: this is a PostgreSQL-specific statement,
    CreateExtension(CreateExtension),
    /// ```sql
    /// CREATE COLLATION
    /// ```
    /// Note: this is a PostgreSQL-specific statement.
    /// <https://www.postgresql.org/docs/current/sql-createcollation.html>
    CreateCollation(CreateCollation),
    /// ```sql
    /// DROP EXTENSION [ IF EXISTS ] name [, ...] [ CASCADE | RESTRICT ]
    /// ```
    /// Note: this is a PostgreSQL-specific statement.
    /// <https://www.postgresql.org/docs/current/sql-dropextension.html>
    DropExtension(DropExtension),
    /// ```sql
    /// DROP OPERATOR [ IF EXISTS ] name ( { left_type | NONE } , right_type ) [, ...] [ CASCADE | RESTRICT ]
    /// ```
    /// Note: this is a PostgreSQL-specific statement.
    /// <https://www.postgresql.org/docs/current/sql-dropoperator.html>
    DropOperator(DropOperator),
    /// ```sql
    /// DROP OPERATOR FAMILY [ IF EXISTS ] name USING index_method [ CASCADE | RESTRICT ]
    /// ```
    /// Note: this is a PostgreSQL-specific statement.
    /// <https://www.postgresql.org/docs/current/sql-dropopfamily.html>
    DropOperatorFamily(DropOperatorFamily),
    /// ```sql
    /// DROP OPERATOR CLASS [ IF EXISTS ] name USING index_method [ CASCADE | RESTRICT ]
    /// ```
    /// Note: this is a PostgreSQL-specific statement.
    /// <https://www.postgresql.org/docs/current/sql-dropopclass.html>
    DropOperatorClass(DropOperatorClass),
    /// ```sql
    /// FETCH
    /// ```
    /// Retrieve rows from a query using a cursor
    ///
    /// Note: this is a PostgreSQL-specific statement,
    /// but may also compatible with other SQL.
    Fetch {
        /// Cursor name
        name: Ident,
        /// The fetch direction (e.g., `FORWARD`, `BACKWARD`).
        direction: FetchDirection,
        /// The fetch position (e.g., `ALL`, `NEXT`, `ABSOLUTE`).
        position: FetchPosition,
        /// Optional target table to fetch rows into.
        into: Option<ObjectName>,
    },
    /// Snowflake scripting `FETCH <cursor> INTO <var> [, <var> ...]`.
    ///
    /// Unlike the ISO/PostgreSQL [`Statement::Fetch`], the scripting form has
    /// no direction and no `FROM`/`IN`; it binds the current cursor row into
    /// one or more local variables.
    FetchInto {
        /// Cursor name.
        cursor: Ident,
        /// One or more variable targets.
        into: Vec<ObjectName>,
    },
    /// Snowflake `CALL <proc>(<args>) INTO <var> [, <var> ...]`.
    ///
    /// Like [`Statement::Call`] but captures the procedure result into one or
    /// more local variables.
    CallInto {
        /// The procedure call.
        function: Function,
        /// One or more variable targets.
        into: Vec<ObjectName>,
    },
    /// Snowflake `ALTER PROCEDURE`.
    AlterProcedure(AlterProcedure),
    /// Snowflake anonymous procedure:
    /// `WITH <name> AS PROCEDURE (<args>) RETURNS <type> LANGUAGE <lang>
    /// [EXECUTE AS ...] AS <body> CALL <name>(<args>)`.
    WithProcedure {
        /// Procedure name introduced by the `WITH` clause.
        name: Ident,
        /// Optional procedure parameters.
        params: Option<Vec<ProcedureParam>>,
        /// Optional return type.
        returns: Option<DataType>,
        /// Optional language identifier.
        language: Option<Ident>,
        /// Optional `EXECUTE AS { CALLER | OWNER }` rights clause.
        execute_as: Option<ProcedureExecuteAs>,
        /// Procedure body statements.
        body: ConditionalStatements,
        /// The trailing `CALL <name>(<args>)` statement.
        call: Box<Statement>,
    },
    /// ```sql
    /// FLUSH [NO_WRITE_TO_BINLOG | LOCAL] flush_option [, flush_option] ... | tables_option
    /// ```
    ///
    /// Note: this is a Mysql-specific statement,
    /// but may also compatible with other SQL.
    Flush {
        /// The specific flush option or object to flush.
        object_type: FlushType,
        /// Optional flush location (dialect-specific).
        location: Option<FlushLocation>,
        /// Optional channel name used for flush operations.
        channel: Option<String>,
        /// Whether a read lock was requested.
        read_lock: bool,
        /// Whether this is an export flush operation.
        export: bool,
        /// Optional list of tables involved in the flush.
        tables: Vec<ObjectName>,
    },
    /// ```sql
    /// DISCARD [ ALL | PLANS | SEQUENCES | TEMPORARY | TEMP ]
    /// ```
    ///
    /// Note: this is a PostgreSQL-specific statement,
    /// but may also compatible with other SQL.
    Discard {
        /// The kind of object(s) to discard (ALL, PLANS, etc.).
        object_type: DiscardObject,
    },
    /// Snowflake `SHOW REGIONS`.
    ShowRegions {
        /// Optional `TERSE` modifier.
        terse: bool,
        /// Optional `LIKE` pattern.
        like: Option<String>,
        /// Whether the command contains `IN ACCOUNT`.
        in_account: bool,
        /// Optional `STARTS WITH` value.
        starts_with: Option<ValueWithSpan>,
        /// Optional `LIMIT` expression.
        limit: Option<Expr>,
    },
    /// `SHOW FUNCTIONS`
    ///
    /// Note: this is a Presto-specific statement.
    ShowFunctions {
        /// Options controlling the SHOW output (filter, `IN <scope>`, etc.).
        show_options: ShowStatementOptions,
    },
    /// `SHOW CLASSES` built-in class-definition metadata.
    ShowClasses {
        /// Filtering, database scope and pagination.
        show_options: ShowStatementOptions,
    },
    /// `SHOW TYPES` user-defined type metadata.
    ShowTypes {
        /// Name filters and listing scope.
        show_options: ShowStatementOptions,
    },
    /// Cortex Search DDL for the compatibility parser to validate and lower.
    CortexSearch {
        /// Token-rendered SQL, retaining literal values and identifier quoting.
        sql: String,
    },
    /// Artifact repository SQL preserved for compatibility lowering in scripting bodies.
    ArtifactRepositorySql {
        /// Token-rendered SQL with literals and identifier quoting preserved.
        sql: String,
    },
    /// MCP SQL retained for compatibility validation and lowering in scripting bodies.
    McpServer {
        /// Token-rendered SQL with literals and identifier quoting preserved.
        sql: String,
    },
    /// Preserves Postgres instance identity through nested compatibility lowering.
    PostgresInstance {
        /// Token-rendered SQL for the compatibility parser.
        sql: String,
    },
    /// Row-access compatibility SQL, retaining its intent inside static bodies.
    RowAccessPolicySql {
        /// Token-rendered SQL.
        sql: String,
    },
    /// Join-policy syntax preserved for lowering Snowflake Scripting bodies.
    JoinPolicySql {
        /// Token-rendered SQL.
        sql: String,
    },
    /// Privacy-policy syntax preserved for lowering Snowflake Scripting bodies.
    PrivacyPolicySql {
        /// Token-rendered SQL.
        sql: String,
    },
    /// Projection-policy compatibility SQL retained across scripting-body parsing.
    ProjectionPolicy {
        /// Token-rendered SQL retaining the policy object kind before lowering.
        sql: String,
    },
    /// Cortex Agent SQL retained for compatibility validation and body lowering.
    CortexAgent {
        /// Token-rendered SQL with literal values and identifier quoting preserved.
        sql: String,
    },
    /// External Agent SQL retained for compatibility validation and body lowering.
    ExternalAgent {
        /// Token-rendered SQL, retaining literal values and identifier quoting.
        sql: String,
    },
    /// A static Python procedure declaration in a Snowflake Scripting body.
    CreatePythonProcedure {
        /// SQL retained for the opaque procedure handler, including its body.
        sql: String,
    },
    /// Network policy DDL retained for compatibility validation and lowering.
    NetworkPolicy {
        /// Token-rendered SQL preserving quoted identifiers and literal values.
        sql: String,
    },
    #[doc = "Model registry DDL retained for compatibility validation and lowering."]
    ModelRegistry {
        #[doc = "Token-rendered SQL, preserving quoting and stage-path adjacency."]
        sql: String,
    },
    /// Listing SQL retained for compatibility validation and body lowering.
    Listing {
        /// Token-rendered SQL, retaining literal values and identifier quoting.
        sql: String,
    },
    /// Task SQL retained for compatibility validation and body lowering.
    TaskOperation {
        /// Token-rendered SQL, retaining identifier quoting.
        sql: String,
    },
    /// Experiment SQL retained for compatibility validation and body lowering.
    Experiment {
        /// Token-rendered SQL, retaining literal values and identifier quoting.
        sql: String,
    },
    /// ```sql
    /// SHOW <variable>
    /// ```
    ///
    /// Note: this is a PostgreSQL-specific statement.
    ShowVariable {
        /// Variable name as one or more identifiers.
        variable: Vec<Ident>,
    },
    /// A SHOW GRANTS reader with a row limit.
    ShowGrantsLimited {
        /// The unbounded SHOW GRANTS statement.
        show: Box<Statement>,
        /// Maximum number of rows.
        limit: Expr,
    },
    /// ```sql
    /// SHOW GRANTS ON FUNCTION|PROCEDURE <name> [ ( [<arg_type>, ...] ) ]
    /// ```
    ///
    /// Snowflake requires the argument-list parentheses to disambiguate an
    /// overloaded routine; `arg_types` is `None` when they are omitted and
    /// `Some(list)` — possibly empty — when present.
    ShowGrantsOnRoutine {
        /// `true` for `PROCEDURE`, `false` for `FUNCTION`.
        is_procedure: bool,
        /// The routine's (optionally qualified) name.
        name: ObjectName,
        /// The parenthesised argument types, or `None` when the parentheses
        /// were absent.
        arg_types: Option<Vec<DataType>>,
    },
    /// ```sql
    /// SHOW [GLOBAL | SESSION] STATUS [LIKE 'pattern' | WHERE expr]
    /// ```
    ///
    /// Note: this is a MySQL-specific statement.
    ShowStatus {
        /// Optional filter for which status entries to display.
        filter: Option<ShowStatementFilter>,
        /// `true` when `GLOBAL` scope was requested.
        global: bool,
        /// `true` when `SESSION` scope was requested.
        session: bool,
    },
    /// ```sql
    /// SHOW VARIABLES
    /// ```
    ///
    /// Note: this is a MySQL-specific statement.
    ShowVariables {
        /// Optional filter for which variables to display.
        filter: Option<ShowStatementFilter>,
        /// `true` when `GLOBAL` scope was requested.
        global: bool,
        /// `true` when `SESSION` scope was requested.
        session: bool,
    },
    /// ```sql
    /// SHOW CREATE TABLE
    /// ```
    ///
    /// Note: this is a MySQL-specific statement.
    ShowCreate {
        /// The kind of object being shown (TABLE, VIEW, etc.).
        obj_type: ShowCreateObject,
        /// The name of the object to show create statement for.
        obj_name: ObjectName,
    },
    /// ```sql
    /// SHOW COLUMNS
    /// ```
    ShowColumns {
        /// `true` when extended column information was requested.
        extended: bool,
        /// `true` when full column details were requested.
        full: bool,
        /// Additional options for `SHOW COLUMNS`.
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// SHOW CATALOGS
    /// ```
    ShowCatalogs {
        /// `true` when terse output format was requested.
        terse: bool,
        /// `true` when history information was requested.
        history: bool,
        /// Additional options for `SHOW CATALOGS`.
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// SHOW DATABASES
    /// ```
    ShowDatabases {
        /// `true` when terse output format was requested.
        terse: bool,
        /// `true` when history information was requested.
        history: bool,
        /// Additional options for `SHOW DATABASES`.
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// SHOW [FULL] PROCESSLIST
    /// ```
    ///
    /// Note: this is a MySQL-specific statement.
    ShowProcessList {
        /// `true` when full process information was requested.
        full: bool,
    },
    /// ```sql
    /// SHOW SCHEMAS
    /// ```
    ShowSchemas {
        /// `true` when terse (compact) output was requested.
        terse: bool,
        /// `true` when history information was requested.
        history: bool,
        /// Additional options for `SHOW SCHEMAS`.
        show_options: ShowStatementOptions,
    },
    // ```sql
    // SHOW {CHARACTER SET | CHARSET}
    // ```
    // [MySQL]:
    // <https://dev.mysql.com/doc/refman/8.4/en/show.html#:~:text=SHOW%20%7BCHARACTER%20SET%20%7C%20CHARSET%7D%20%5Blike_or_where%5D>
    /// Show the available character sets (alias `CHARSET`).
    ShowCharset(ShowCharset),
    /// ```sql
    /// SHOW OBJECTS LIKE 'line%' IN mydb.public
    /// ```
    /// Snowflake-specific statement
    /// <https://docs.snowflake.com/en/sql-reference/sql/show-objects>
    ShowObjects(ShowObjects),
    /// ```sql
    /// SHOW TABLES
    /// ```
    ShowTables {
        /// `true` when terse output format was requested (compact listing).
        terse: bool,
        /// `true` when history rows are requested.
        history: bool,
        /// `true` when extended information should be shown.
        extended: bool,
        /// `true` when a full listing was requested.
        full: bool,
        /// `true` when external tables should be included.
        external: bool,
        /// Additional options for `SHOW` statements.
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// SHOW VIEWS
    /// ```
    ShowViews {
        /// `true` when terse output format was requested.
        terse: bool,
        /// `true` when materialized views should be included.
        materialized: bool,
        /// Additional options for `SHOW` statements.
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// SHOW COLLATION
    /// ```
    ///
    /// Note: this is a MySQL-specific statement.
    ShowCollation {
        /// Optional filter for which collations to display.
        filter: Option<ShowStatementFilter>,
    },
    /// ```sql
    /// `USE ...`
    /// ```
    Use(Use),
    /// ```sql
    /// START  [ TRANSACTION | WORK ] | START TRANSACTION } ...
    /// ```
    /// If `begin` is false.
    ///
    /// ```sql
    /// `BEGIN  [ TRANSACTION | WORK ] | START TRANSACTION } ...`
    /// ```
    /// If `begin` is true
    StartTransaction {
        /// Transaction modes such as `ISOLATION LEVEL` or `READ WRITE`.
        modes: Vec<TransactionMode>,
        /// `true` when this was parsed as `BEGIN` instead of `START`.
        begin: bool,
        /// Optional specific keyword used: `TRANSACTION` or `WORK`.
        transaction: Option<BeginTransactionKind>,
        /// Optional transaction modifier (e.g., `AND NO CHAIN`).
        modifier: Option<TransactionModifier>,
        /// List of statements belonging to the `BEGIN` block.
        /// Example:
        /// ```sql
        /// BEGIN
        ///     SELECT 1;
        ///     SELECT 2;
        /// END;
        /// ```
        statements: Vec<Statement>,
        /// Exception handling with exception clauses.
        /// Example:
        /// ```sql
        /// EXCEPTION
        ///     WHEN EXCEPTION_1 THEN
        ///         SELECT 2;
        ///     WHEN EXCEPTION_2 OR EXCEPTION_3 THEN
        ///         SELECT 3;
        ///     WHEN OTHER THEN
        ///         SELECT 4;
        /// ```
        /// <https://cloud.google.com/bigquery/docs/reference/standard-sql/procedural-language#beginexceptionend>
        /// <https://docs.snowflake.com/en/sql-reference/snowflake-scripting/exception>
        exception: Option<Vec<ExceptionWhen>>,
        /// TRUE if the statement has an `END` keyword.
        has_end_keyword: bool,
        /// Optional transaction name (Snowflake: `BEGIN [TRANSACTION] NAME <id>`,
        /// `START TRANSACTION NAME <id>`).
        /// See <https://docs.snowflake.com/en/sql-reference/sql/begin>.
        name: Option<Ident>,
    },
    /// ```sql
    /// COMMENT ON ...
    /// ```
    ///
    /// Note: this is a PostgreSQL-specific statement.
    Comment {
        /// Type of object being commented (table, column, etc.).
        object_type: CommentObject,
        /// Name of the object the comment applies to.
        object_name: ObjectName,
        /// Table or domain owning the object, for `CONSTRAINT name ON [DOMAIN] parent`.
        parent_name: Option<ObjectName>,
        /// Optional comment text (None to remove comment).
        comment: Option<String>,
        /// An optional `IF EXISTS` clause. (Non-standard.)
        /// See <https://docs.snowflake.com/en/sql-reference/sql/comment>
        if_exists: bool,
    },
    /// ```sql
    /// COMMIT [ TRANSACTION | WORK ] [ AND [ NO ] CHAIN ]
    /// ```
    /// If `end` is false
    ///
    /// ```sql
    /// END [ TRY | CATCH ]
    /// ```
    /// If `end` is true
    Commit {
        /// `true` when `AND [ NO ] CHAIN` was present.
        chain: bool,
        /// `true` when this `COMMIT` was parsed as an `END` block terminator.
        end: bool,
        /// Optional transaction modifier for commit semantics.
        modifier: Option<TransactionModifier>,
    },
    /// ```sql
    /// ROLLBACK [ TRANSACTION | WORK ] [ AND [ NO ] CHAIN ] [ TO [ SAVEPOINT ] savepoint_name ]
    /// ```
    Rollback {
        /// `true` when `AND [ NO ] CHAIN` was present.
        chain: bool,
        /// Optional savepoint name to roll back to.
        savepoint: Option<Ident>,
    },
    /// ```sql
    /// CREATE SCHEMA
    /// ```
    CreateSchema {
        /// `<schema name> | AUTHORIZATION <schema authorization identifier>  | <schema name>  AUTHORIZATION <schema authorization identifier>`
        schema_name: SchemaName,
        /// `true` when `OR REPLACE` was present.
        or_replace: bool,
        /// `true` when `TRANSIENT` was present (Snowflake).
        ///
        /// ```sql
        /// CREATE TRANSIENT SCHEMA myschema
        /// ```
        ///
        /// [Snowflake](https://docs.snowflake.com/en/sql-reference/sql/create-schema)
        transient: bool,
        /// `true` when `WITH MANAGED ACCESS` was present (Snowflake).
        ///
        /// ```sql
        /// CREATE SCHEMA myschema WITH MANAGED ACCESS
        /// ```
        with_managed_access: bool,
        /// `true` when `IF NOT EXISTS` was present.
        if_not_exists: bool,
        /// Schema properties.
        ///
        /// ```sql
        /// CREATE SCHEMA myschema WITH (key1='value1');
        /// ```
        ///
        /// [Trino](https://trino.io/docs/current/sql/create-schema.html)
        with: Option<Vec<SqlOption>>,
        /// Schema options.
        ///
        /// ```sql
        /// CREATE SCHEMA myschema OPTIONS(key1='value1');
        /// ```
        ///
        /// [BigQuery](https://cloud.google.com/bigquery/docs/reference/standard-sql/data-definition-language#create_schema_statement)
        options: Option<Vec<SqlOption>>,
        /// Default collation specification for the schema.
        ///
        /// ```sql
        /// CREATE SCHEMA myschema DEFAULT COLLATE 'und:ci';
        /// ```
        ///
        /// [BigQuery](https://cloud.google.com/bigquery/docs/reference/standard-sql/data-definition-language#create_schema_statement)
        default_collate_spec: Option<Expr>,
        /// Clones a schema
        ///
        /// ```sql
        /// CREATE SCHEMA myschema CLONE otherschema
        /// ```
        ///
        /// [Snowflake](https://docs.snowflake.com/en/sql-reference/sql/create-clone#databases-schemas)
        clone: Option<ObjectName>,
        /// Whether cloning skips hybrid tables (`IGNORE HYBRID TABLES`).
        ignore_hybrid_tables: bool,
        #[doc = "Whether the clone includes permanent named internal stages."]
        include_internal_stages: bool,
        #[doc = "Historical anchor for a container clone."]
        clone_version: Option<TableVersion>,
        #[doc = "Whether the clone skips tables with insufficient data retention."]
        ignore_insufficient_retention: bool,
        /// Optional schema comment (Snowflake `COMMENT = '...'`).
        comment: Option<CommentDef>,
        /// Snowflake inline `[ WITH ] TAG ( <t> = '<v>' [, ...] )` clause;
        /// `None` when absent.
        with_tags: Option<Vec<Tag>>,
    },
    #[doc = "CREATE APPLICATION from a package or listing."]
    CreateApplication {
        #[doc = "Application database name."]
        name: ObjectName,
        #[doc = "Source package or listing global name."]
        source: ObjectName,
        #[doc = "Whether the source is a listing rather than an application package."]
        from_listing: bool,
        #[doc = "Source stage directory."]
        location: Option<String>,
        #[doc = "Registered version source."]
        version: Option<Ident>,
        #[doc = "Explicit registered patch."]
        patch: Option<u64>,
        #[doc = "Release channel source."]
        release_channel: Option<Ident>,
        #[doc = "Creation-time debug mode."]
        debug_mode: Option<Expr>,
        #[doc = "Application comment."]
        comment: Option<String>,
        #[doc = "Creation-time authorization declarations."]
        authorization: Vec<SqlOption>,
        #[doc = "Inline tag assignments."]
        with_tags: Vec<Tag>,
        #[doc = "Whether a listing should be installed in the background."]
        background_install: Option<Expr>,
        #[doc = "Feature policy attached at install time."]
        feature_policy: Option<ObjectName>,
    },
    #[doc = "DROP APPLICATION."]
    DropApplication {
        #[doc = "Application database name."]
        name: ObjectName,
        #[doc = "Whether an absent application is accepted."]
        if_exists: bool,
        #[doc = "Whether CASCADE was specified."]
        cascade: bool,
    },
    #[doc = "CREATE APPLICATION PACKAGE."]
    CreateApplicationPackage {
        #[doc = "View-style CREATE parameters, when specified."]
        view_params: Option<CreateViewParams>,
        #[doc = "Whether OR ALTER was specified."]
        or_alter: bool,
        #[doc = "Whether TRANSIENT was specified."]
        transient: bool,
        #[doc = "Whether TEMP or TEMPORARY was specified."]
        temporary: bool,
        #[doc = "Whether SCOPED preceded the temporary modifier."]
        scoped: bool,
        #[doc = "GLOBAL (true) or LOCAL (false), when specified."]
        global: Option<bool>,
        #[doc = "Whether VOLATILE was specified."]
        volatile: bool,
        #[doc = "MULTISET (true) or SET (false), when specified."]
        multiset: Option<bool>,
        #[doc = "Package database name."]
        name: ObjectName,
        #[doc = "Whether an existing package is accepted."]
        if_not_exists: bool,
        #[doc = "Creation properties."]
        options: Vec<SqlOption>,
        #[doc = "Inline tag assignments."]
        with_tags: Vec<Tag>,
    },
    #[doc = "DROP APPLICATION PACKAGE."]
    DropApplicationPackage {
        #[doc = "Package database name."]
        name: ObjectName,
        #[doc = "Whether an absent package is accepted."]
        if_exists: bool,
    },
    #[doc = "DESCRIBE APPLICATION PACKAGE."]
    DescribeApplicationPackage {
        #[doc = "Package database name."]
        name: ObjectName,
    },
    #[doc = "SHOW APPLICATION PACKAGES."]
    ShowApplicationPackages {
        #[doc = "Listing filters and pagination."]
        show_options: ShowStatementOptions,
    },
    #[doc = "ALTER APPLICATION PACKAGE release-channel target accounts."]
    AlterApplicationPackageAccounts {
        #[doc = "Package name."]
        name: ObjectName,
        #[doc = "Release channel name."]
        channel: Ident,
        #[doc = "Account list mutation."]
        operation: Ident,
        #[doc = "Target accounts."]
        accounts: Vec<ObjectName>,
    },
    #[doc = "ALTER APPLICATION PACKAGE version lifecycle."]
    AlterApplicationPackageVersion {
        #[doc = "Package name."]
        name: ObjectName,
        #[doc = "Version operation."]
        operation: Ident,
        #[doc = "Release channel, when supplied."]
        channel: Option<Ident>,
        #[doc = "Version name, when supplied."]
        version: Option<Ident>,
        #[doc = "Explicit patch number."]
        patch: Option<u64>,
        #[doc = "Manifest label override."]
        label: Option<String>,
        #[doc = "Whether the FOR VERSION clause was supplied."]
        for_version: bool,
        #[doc = "Stage source directory."]
        source: Option<String>,
    },
    #[doc = "ALTER APPLICATION PACKAGE named release directive lifecycle."]
    AlterApplicationPackageReleaseDirective {
        #[doc = "Package name."]
        name: ObjectName,
        #[doc = "Release channel."]
        channel: Option<Ident>,
        #[doc = "SET, MODIFY, or UNSET."]
        operation: Ident,
        #[doc = "Directive name."]
        directive: Ident,
        #[doc = "Upgrade scheduling properties."]
        scheduling: Vec<SqlOption>,
        #[doc = "Initial target accounts."]
        accounts: Option<Vec<ObjectName>>,
        #[doc = "ADD or REMOVE target accounts."]
        account_operation: Option<Ident>,
        #[doc = "Atomically move accounts from other directives."]
        force: bool,
        #[doc = "Target version."]
        version: Option<Ident>,
        #[doc = "Target patch."]
        patch: Option<u64>,
    },
    #[doc = "SHOW VERSIONS IN APPLICATION PACKAGE."]
    ShowApplicationPackageVersions {
        #[doc = "VERSIONS, RELEASE CHANNELS or RELEASE DIRECTIVES."]
        kind: Ident,
        #[doc = "Optional release directive channel filter."]
        channel: Option<Ident>,
        #[doc = "Listing scope and filters."]
        show_options: ShowStatementOptions,
    },
    #[doc = "SHOW SHARED CONTENT IN APPLICATION PACKAGE."]
    ShowApplicationPackageSharedContent {
        #[doc = "Application package name."]
        name: ObjectName,
        #[doc = "Version qualification."]
        version: Option<Ident>,
        #[doc = "Whether the version was originally quoted."]
        version_quoted: bool,
        #[doc = "Patch qualification."]
        patch: Option<Value>,
    },
    /// ```sql
    /// CREATE DATABASE
    /// ```
    /// See:
    /// <https://docs.snowflake.com/en/sql-reference/sql/create-database>
    CreateDatabase {
        /// Database name.
        db_name: ObjectName,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Optional location URI.
        location: Option<String>,
        /// Optional managed location.
        managed_location: Option<String>,
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `TRANSIENT` flag.
        transient: bool,
        /// Optional clone source.
        clone: Option<ObjectName>,
        #[doc = "Historical anchor for a container clone."]
        clone_version: Option<TableVersion>,
        #[doc = "Whether the clone skips tables with insufficient data retention."]
        ignore_insufficient_retention: bool,
        #[doc = "Whether the clone excludes hybrid tables."]
        ignore_hybrid_tables: bool,
        #[doc = "Whether the clone includes permanent named internal stages."]
        include_internal_stages: bool,
        /// Optional data retention time in days.
        data_retention_time_in_days: Option<u64>,
        /// Optional maximum data extension time in days.
        max_data_extension_time_in_days: Option<u64>,
        /// Optional external volume identifier.
        external_volume: Option<String>,
        /// Optional catalog name.
        catalog: Option<String>,
        #[doc = "Catalog-linked database configuration."]
        linked_catalog: Option<Vec<SqlOption>>,
        #[doc = "Case sensitivity of the linked catalog."]
        catalog_case_sensitivity: Option<String>,
        /// Whether to replace invalid characters.
        replace_invalid_characters: Option<bool>,
        /// Default DDL collation string.
        default_ddl_collation: Option<String>,
        /// Storage serialization policy.
        storage_serialization_policy: Option<StorageSerializationPolicy>,
        /// Optional comment.
        comment: Option<String>,
        /// Optional default character set (MySQL).
        default_charset: Option<String>,
        /// Optional default collation (MySQL).
        default_collation: Option<String>,
        /// Optional catalog sync identifier.
        catalog_sync: Option<String>,
        /// Catalog sync namespace mode.
        catalog_sync_namespace_mode: Option<CatalogSyncNamespaceMode>,
        /// Optional flatten delimiter for namespace sync.
        catalog_sync_namespace_flatten_delimiter: Option<String>,
        /// Optional tags for the database.
        with_tags: Option<Vec<Tag>>,
        /// Optional contact entries for the database.
        with_contacts: Option<Vec<ContactEntry>>,
        /// `FROM SHARE <share>` — creates a database from a share.
        from_share: Option<ObjectName>,
        /// Global name of an imported data exchange listing.
        from_listing: Option<String>,
        /// `AS REPLICA OF` source and its optional retention expression.
        replica_of: Option<DatabaseReplica>,
    },
    /// ```sql
    /// CREATE FUNCTION
    /// ```
    ///
    /// Supported variants:
    /// 1. [Hive](https://cwiki.apache.org/confluence/display/hive/languagemanual+ddl#LanguageManualDDL-Create/Drop/ReloadFunction)
    /// 2. [PostgreSQL](https://www.postgresql.org/docs/15/sql-createfunction.html)
    /// 3. [BigQuery](https://cloud.google.com/bigquery/docs/reference/standard-sql/data-definition-language#create_function_statement)
    /// 4. [MsSql](https://learn.microsoft.com/en-us/sql/t-sql/statements/create-function-transact-sql)
    CreateFunction(CreateFunction),
    /// CREATE TRIGGER statement. See struct [CreateTrigger] for details.
    CreateTrigger(CreateTrigger),
    /// DROP TRIGGER statement. See struct [DropTrigger] for details.
    DropTrigger(DropTrigger),
    /// ```sql
    /// CREATE PROCEDURE
    /// ```
    CreateProcedure {
        /// `OR ALTER` flag (SQL Server).
        or_alter: bool,
        /// `OR REPLACE` flag (Snowflake / PostgreSQL).
        or_replace: bool,
        /// `TEMP` / `TEMPORARY` flag (Snowflake).
        temporary: bool,
        /// `SECURE` flag (Snowflake).
        secure: bool,
        /// Procedure name.
        name: ObjectName,
        /// Parenthesized parameter list, `None` when absent.
        params: Option<Vec<ProcedureParam>>,
        /// `COPY GRANTS` replacement flag (Snowflake).
        copy_grants: bool,
        /// Optional return type (e.g. `RETURNS VARCHAR`).
        ///
        /// Present in Snowflake (`CREATE PROCEDURE … RETURNS <type> LANGUAGE SQL`).
        returns: Option<DataType>,
        /// Whether the scalar return type carries `NOT NULL`.
        return_not_null: bool,
        /// Optional language identifier.
        language: Option<Ident>,
        /// Procedure behavior for NULL inputs.
        called_on_null: Option<FunctionCalledOnNull>,
        /// Declared volatility.
        behavior: Option<FunctionBehavior>,
        /// Optional `EXECUTE AS { CALLER | OWNER }` rights clause (Snowflake).
        ///
        /// `None` means the clause was omitted, which Snowflake treats as
        /// owner's rights — i.e. absent is equivalent to `Some(Owner)`.
        execute_as: Option<ProcedureExecuteAs>,
        /// Logging overrides declared by Snowflake CREATE OR ALTER PROCEDURE.
        logging_parameters: Vec<SqlOption>,
        /// Procedure body.
        body: CreateProcedureBody,
    },
    /// ```sql
    /// CREATE MACRO
    /// ```
    ///
    /// Supported variants:
    /// 1. [DuckDB](https://duckdb.org/docs/sql/statements/create_macro)
    CreateMacro {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// Whether macro is temporary.
        temporary: bool,
        /// Macro name.
        name: ObjectName,
        /// Optional macro arguments.
        args: Option<Vec<MacroArg>>,
        /// Macro definition body.
        definition: MacroDefinition,
    },
    /// ```sql
    /// CREATE STAGE
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-stage>
    CreateStage {
        /// `OR REPLACE` flag for stage.
        or_replace: bool,
        /// `OR ALTER` flag for stage.
        or_alter: bool,
        /// Whether stage is temporary.
        temporary: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Stage name.
        name: ObjectName,
        /// Source stage for `CREATE STAGE ... CLONE ...`.
        clone: Option<ObjectName>,
        /// Stage parameters.
        stage_params: StageParamsObject,
        /// Directory table parameters.
        directory_table_params: KeyValueOptions,
        /// File format options.
        file_format: KeyValueOptions,
        /// Copy options for stage.
        copy_options: KeyValueOptions,
        /// Optional comment.
        comment: Option<String>,
        /// Trailing `WITH TAG (<t> = '<v>' [, ...])` clause; empty when absent.
        with_tags: Vec<Tag>,
    },
    /// ```sql
    /// ALTER STAGE [IF EXISTS] <name> { SET ... | RENAME TO <new_name> }
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-stage>
    AlterStage {
        /// Stage name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// The alter operation.
        operation: AlterStageOperation,
    },
    /// ```sql
    /// CREATE [ OR REPLACE ] [ { TEMP | TEMPORARY | VOLATILE } ] FILE FORMAT [ IF NOT EXISTS ] <name>
    ///   { [ TYPE = { CSV | JSON | AVRO | ORC | PARQUET | XML } [ formatTypeOptions ] ] | LIKE <source> }
    ///   [ COMMENT = '<string_literal>' ]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-file-format>
    CreateFileFormat {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `OR ALTER` flag.
        or_alter: bool,
        /// Whether file format is temporary.
        temporary: bool,
        /// Whether file format is volatile.
        volatile: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// File format name.
        name: ObjectName,
        /// Format type options (e.g. `TYPE`, `FIELD_DELIMITER`, `COMPRESSION`, ...).
        options: KeyValueOptions,
        /// Optional `LIKE <source>` — mutually exclusive with `options`.
        like_source: Option<ObjectName>,
        /// Optional comment.
        comment: Option<String>,
    },
    /// ```sql
    /// CREATE [ OR REPLACE ] WAREHOUSE [ IF NOT EXISTS ] <name>
    ///   [ [ WITH ] <property> = <value> [ ... ] ]
    /// ```
    /// Snowflake-specific statement to create a virtual warehouse.
    ///
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-warehouse>
    CreateWarehouse(CreateWarehouse),
    /// Snowflake application-service creation and its OR ALTER variant.
    CreateApplicationService {
        /// Whether OR ALTER was specified.
        or_alter: bool,
        /// Whether IF NOT EXISTS was specified.
        if_not_exists: bool,
        /// Service name.
        name: ObjectName,
        /// Artifact repository supplying the package.
        repository: ObjectName,
        /// Package name.
        package: Ident,
        /// Named version or alias.
        version: Option<Ident>,
        /// Service properties, including the uninterpreted specification string.
        options: KeyValueOptions,
    },
    /// ```sql
    /// CREATE [OR REPLACE] STREAM [IF NOT EXISTS] <name> ON { TABLE | VIEW } <source>
    ///   [ { AT | BEFORE } ( <key> => <expr> ) ]
    ///   [ COMMENT = '<literal>' ]
    /// ```
    CreateStream {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `OR ALTER` flag.
        or_alter: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Stream name.
        name: ObjectName,
        /// Whether this is `CREATE STREAM <name> CLONE <source>`.
        clone: bool,
        /// Whether the source is a table (`ON TABLE`) or a view (`ON VIEW`).
        source_kind: StreamSourceKind,
        /// The source object the stream tracks (the `<source>` after
        /// `ON TABLE`/`ON VIEW`).
        source_table: ObjectName,
        /// The optional `{ AT | BEFORE } ( <key> => <expr> )` time-travel clause
        /// seeding the new stream's offset from an existing point. Stored as the
        /// whole `AT(...)` / `BEFORE(...)` function-call expression, mirroring
        /// how [`crate::ast::TableVersion::Function`] keeps a table-version
        /// clause. Absent for a plain `ON {TABLE|VIEW} <source>`.
        at_before: Option<Expr>,
        /// The validated `APPEND_ONLY` property, following the `{ AT | BEFORE }`
        /// clause. `None` when omitted (which Snowflake treats as `FALSE`).
        append_only: Option<bool>,
        /// The validated `INSERT_ONLY` property. `None` when omitted.
        insert_only: Option<bool>,
        /// The validated `SHOW_INITIAL_ROWS` property. `None` when omitted.
        show_initial_rows: Option<bool>,
        /// The create-time comment, if non-NULL.
        comment: Option<String>,
        /// Whether eligible grants are copied from the replaced or cloned stream.
        copy_grants: bool,
    },
    /// ```sql
    /// ALTER WAREHOUSE [IF EXISTS] [<name>] <operation>
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-warehouse>
    AlterWarehouse {
        /// Optional warehouse name (omitted to target the session's current warehouse).
        name: Option<ObjectName>,
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// The alter operation.
        operation: AlterWarehouseOperation,
    },
    /// ```sql
    /// {DESCRIBE | DESC} WAREHOUSE <name>
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/desc-warehouse>
    DescribeWarehouse {
        /// Warehouse name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW WAREHOUSES [LIKE '<pattern>'] [STARTS WITH '<prefix>'] [LIMIT <n> [FROM '<name>']]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/show-warehouses>
    ShowWarehouses {
        /// Optional SHOW filters and limit clauses.
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// CREATE ACCOUNT <name>
    ///   ADMIN_NAME = <id> ADMIN_PASSWORD = '<pw>'
    ///   [FIRST_NAME = …] [LAST_NAME = …] EMAIL = '<email>'
    ///   [MUST_CHANGE_PASSWORD = <bool>]
    ///   EDITION = { STANDARD | ENTERPRISE | BUSINESS_CRITICAL }
    ///   [REGION = …] [REGION_GROUP = …] [COMMENT = '<text>']
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-account>
    CreateAccount {
        /// Account name.
        name: Ident,
        /// Raw `key = value` option pairs (`ADMIN_NAME`, `EDITION`, …) in source
        /// order; not validated against the Snowflake property catalogue.
        options: Vec<AccountOption>,
    },
    /// ```sql
    /// ALTER ACCOUNT [<name>] <operation>
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-account>
    AlterAccount {
        /// Optional account name (omitted to target the current account).
        name: Option<Ident>,
        /// The alter operation.
        operation: AlterAccountOperation,
    },
    /// ```sql
    /// DROP ACCOUNT [IF EXISTS] <name> [GRACE_PERIOD_IN_DAYS = <int>]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/drop-account>
    DropAccount {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Account name.
        name: Ident,
        /// Optional `GRACE_PERIOD_IN_DAYS = <int>` value. Real Snowflake checks
        /// account existence before this clause, so it may be absent.
        grace_period_in_days: Option<Expr>,
    },
    /// ```sql
    /// UNDROP ACCOUNT <name>
    /// ```
    /// Snowflake: restore a soft-dropped account within its grace period.
    /// <https://docs.snowflake.com/en/sql-reference/sql/undrop-account>
    UndropAccount {
        /// Account name.
        name: Ident,
    },
    /// ```sql
    /// SHOW ACCOUNTS [HISTORY] [LIKE '<pattern>']
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/show-accounts>
    ShowAccounts {
        /// `HISTORY` flag.
        history: bool,
        /// Optional `LIKE` pattern.
        like: Option<String>,
    },
    /// ```sql
    /// CREATE [OR REPLACE] TASK [IF NOT EXISTS] <name>
    ///   [WAREHOUSE = <ident>]
    ///   [SCHEDULE = '<string>']
    ///   [AFTER <task>[, <task>, ...]]
    ///   [WHEN <expr>]
    ///   [SUSPEND_TASK_AFTER_NUM_FAILURES = <num>]
    ///   [COMMENT = '<string>']
    ///   AS <statement>
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-task>
    /// `CREATE [OR REPLACE] TASK <name> CLONE <source>`.
    CreateTaskClone {
        /// Replace an existing destination task.
        or_replace: bool,
        /// Preserve an existing destination task.
        if_not_exists: bool,
        /// Destination task name.
        name: ObjectName,
        /// Source task name.
        source: ObjectName,
        /// Optional `AT` or `BEFORE` selector.
        clone_version: Option<TableVersion>,
    },
    /// `CREATE TASK ... AS <statement>`.
    CreateTask {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `OR ALTER` flag.
        or_alter: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Task name.
        name: ObjectName,
        /// Optional `WAREHOUSE = <ident>` clause.
        warehouse: Option<Ident>,
        /// Application reference in the `WAREHOUSE` clause.
        warehouse_reference: Option<ObjectNamePart>,
        /// Optional `SCHEDULE = '<string>'` clause (raw inner string).
        schedule: Option<String>,
        /// Optional task overlap policy.
        overlap_policy: Option<String>,
        /// Optional execution user.
        execute_as_user: Option<Ident>,
        /// Optional `CONFIG = '<json object>'` clause.
        config: Option<String>,
        /// Optional `AFTER <task>[, <task>, ...]` clause.
        after: Vec<ObjectName>,
        /// Optional `FINALIZE = <root task>` clause.
        finalize: Option<ObjectName>,
        /// Optional `WHEN <expr>` clause.
        when_condition: Option<Expr>,
        /// Optional `SUSPEND_TASK_AFTER_NUM_FAILURES = <num>` clause.
        suspend_task_after_num_failures: Option<String>,
        /// Optional task execution timeout in milliseconds.
        user_task_timeout_ms: Option<String>,
        /// Optional initial size for a serverless task's managed warehouse.
        user_task_managed_initial_warehouse_size: Option<String>,
        /// Optional minimum interval between triggered task executions.
        user_task_minimum_trigger_interval_in_seconds: Option<String>,
        /// Optional target completion interval for serverless tasks.
        target_completion_interval: Option<String>,
        /// Optional minimum serverless statement size.
        serverless_task_min_statement_size: Option<String>,
        /// Optional maximum serverless statement size.
        serverless_task_max_statement_size: Option<String>,
        /// Optional task failure notification integration.
        error_integration: Option<Ident>,
        /// Optional task success notification integration.
        success_integration: Option<Ident>,
        /// Optional task event logging level.
        log_level: Option<String>,
        /// Whether task runs may overlap.
        allow_overlapping_execution: Option<bool>,
        /// Optional number of automatic retry attempts.
        task_auto_retry_attempts: Option<String>,
        /// Optional `COMMENT = '<string>'` clause.
        comment: Option<String>,
        /// Session parameters applied while the task body executes.
        session_parameters: KeyValueOptions,
        /// Body executed by the task.
        sql_body: Box<Statement>,
    },
    /// ```sql
    /// CREATE [OR REPLACE | OR ALTER] ALERT [IF NOT EXISTS] <name>
    ///   FROM TEMPLATE <template_id> [WITH TAG (...)] [<attributes>]
    ///   [TEMPLATE_PARAMS = '<json_string>']
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-alert>
    CreateAlertFromTemplate {
        /// Replace an existing alert.
        or_replace: bool,
        /// Create or alter the alert.
        or_alter: bool,
        /// Preserve an existing alert.
        if_not_exists: bool,
        /// Target alert name.
        name: ObjectName,
        /// Managed template identifier.
        template: Ident,
        /// Optional tag assignments.
        tags: Vec<Tag>,
        /// Template attributes, including opaque TEMPLATE_PARAMS.
        options: KeyValueOptions,
    },
    /// ```sql
    /// CREATE [OR REPLACE] ALERT [IF NOT EXISTS] <name>
    ///   [WAREHOUSE = <warehouse>]
    ///   [SCHEDULE = '<schedule>']
    ///   [COMMENT = '<comment>']
    ///   [SUSPEND_ALERT_AFTER_NUM_FAILURES = <num>]
    ///   IF (EXISTS (<condition>))
    ///   THEN <action>
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-alert>
    CreateAlert {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `OR ALTER` flag.
        or_alter: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Alert name.
        name: ObjectName,
        /// Optional `WAREHOUSE = <ident>` clause (serverless when absent).
        warehouse: Option<Ident>,
        /// Optional `SCHEDULE = '<string>'` clause (raw inner string).
        schedule: Option<String>,
        /// Optional `COMMENT = '<string>'` clause.
        comment: Option<String>,
        /// Optional alert configuration JSON string.
        config: Option<String>,
        /// Optional `SUSPEND_ALERT_AFTER_NUM_FAILURES = <num>` clause.
        suspend_after_num_failures: Option<u64>,
        /// Optional `RUNBOOK` literal, including explicit `NULL`.
        runbook: Option<ValueWithSpan>,
        /// The condition statement inside `IF (EXISTS ( … ))`.
        condition: Box<Statement>,
        /// The action statement after `THEN`.
        action: Box<Statement>,
    },
    /// `CREATE [OR REPLACE] ALERT <name> CLONE <source>`.
    CreateAlertClone {
        /// Replace an existing destination alert.
        or_replace: bool,
        /// Preserve an existing destination alert.
        if_not_exists: bool,
        /// Destination alert name.
        name: ObjectName,
        /// Source alert name.
        source: ObjectName,
        /// Explicit warehouse override.
        warehouse: Option<ValueWithSpan>,
        /// Explicit schedule override, including NULL.
        schedule: Option<ValueWithSpan>,
        /// Explicit comment override, including NULL.
        comment: Option<ValueWithSpan>,
        /// Configuration override.
        config: Option<String>,
        /// Consecutive failure threshold override.
        suspend_after_num_failures: Option<u64>,
        /// Runbook override.
        runbook: Option<ValueWithSpan>,
    },
    /// ```sql
    /// ALTER ALERT [IF EXISTS] <name>
    ///   { RESUME | SUSPEND | SET ... | UNSET ...
    ///   | MODIFY CONDITION EXISTS (<query>) | MODIFY ACTION <statement> }
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-alert>
    AlterAlert {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Alert name.
        name: ObjectName,
        /// The alter operation.
        operation: AlterAlertOperation,
    },
    /// ```sql
    /// SHOW [TERSE] ALERTS [LIKE '<pattern>']
    ///   [IN { ACCOUNT | DATABASE [<db>] | SCHEMA [<schema>] }] [LIMIT <n>]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/show-alerts>
    ShowAlerts {
        /// `true` when terse output format was requested.
        terse: bool,
        /// Additional options for `SHOW` statements.
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// ALTER TASK [IF EXISTS] <name> { RESUME | SUSPEND }
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-task>
    AlterTask {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Task name.
        name: ObjectName,
        /// The alter action.
        action: AlterTaskAction,
    },
    /// ```sql
    /// EXECUTE TASK <name> [USING CONFIG = '<configuration>'] [AWAIT]
    /// EXECUTE TASK <name> {RETRY LAST | RETRY GRAPH RUN GROUP '<id>'}
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/execute-task>
    ExecuteTask {
        /// `true` when the target is a task graph (`EXECUTE TASK GRAPH <name>`).
        graph: bool,
        /// Task name.
        name: ObjectName,
        /// Retry the latest failed graph run.
        retry_last: bool,
        /// Retry a specific graph run group.
        retry_graph_run_group: Option<String>,
        /// Per-run JSON configuration override.
        config: Option<String>,
        /// Wait for the submitted graph to complete.
        await_completion: bool,
    },
    /// ```sql
    /// EXECUTE ALERT <name>
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/execute-alert>
    ExecuteAlert {
        /// Alert name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW [TERSE] TASKS [LIKE '<pattern>'] [IN { DATABASE <db> | SCHEMA <schema> }]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/show-tasks>
    ShowTasks {
        /// `true` when terse output format was requested.
        terse: bool,
        /// Whether only non-finalizer tasks without a predecessor are requested.
        root_only: bool,
        /// Additional options for `SHOW` statements.
        show_options: ShowStatementOptions,
    },
    /// `SHOW COMMITTED TASKS` with optional namespace or graph scope, filters and pagination.
    ShowCommittedTasks {
        /// `LIKE` pattern.
        like: Option<ValueWithSpan>,
        /// Explicit `IN` clause.
        show_in: Option<ShowStatementIn>,
        /// `STARTS WITH` prefix.
        starts_with: Option<ValueWithSpan>,
        /// `LIMIT` row count.
        limit: Option<Expr>,
        /// Cursor after `LIMIT ... FROM`.
        limit_from: Option<ValueWithSpan>,
    },
    /// ```sql
    /// SHOW TASK GRAPHS [LIKE '<pattern>'] [IN { ACCOUNT | DATABASE | SCHEMA }]
    /// ```
    ShowTaskGraphs {
        /// Optional filter and scope.
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// SHOW [TERSE] STREAMS [LIKE '<pattern>']
    ///     [IN { ACCOUNT | DATABASE <db> | SCHEMA <schema> }]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/show-streams>
    ShowStreams {
        /// `true` when terse output format was requested.
        terse: bool,
        /// Additional options for `SHOW` statements.
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// CREATE [OR REPLACE] PIPE [IF NOT EXISTS] <name>
    ///   [AUTO_INGEST = { TRUE | FALSE }]
    ///   [ERROR_INTEGRATION = <name>]
    ///   [AWS_SNS_TOPIC = '<string>']
    ///   [INTEGRATION = '<string>']
    ///   [COMMENT = '<string>']
    ///   AS <copy_statement>
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-pipe>
    CreatePipe {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `OR ALTER` flag.
        or_alter: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Pipe name.
        name: ObjectName,
        /// Optional `AUTO_INGEST = { TRUE | FALSE }` clause.
        auto_ingest: Option<bool>,
        /// Optional `ERROR_INTEGRATION = <name>` clause.
        error_integration: Option<Ident>,
        /// Optional `AWS_SNS_TOPIC = '<string>'` clause.
        aws_sns_topic: Option<String>,
        /// Optional `INTEGRATION = '<string>'` clause.
        integration: Option<String>,
        /// Optional `COMMENT = '<string>'` clause.
        comment: Option<String>,
        /// Optional `PIPE_EXECUTION_PAUSED = { TRUE | FALSE }` clause.
        execution_paused: Option<bool>,
        /// Optional `WITH TAG (...)` clause.
        with_tags: Vec<Tag>,
        /// The `COPY INTO` statement the pipe wraps (after `AS`).
        copy_statement: Box<Statement>,
    },
    /// ```sql
    /// ALTER PIPE [IF EXISTS] <name>
    ///   { SET ... | UNSET ... | REFRESH [PREFIX = '<s>'] [MODIFIED_AFTER = '<ts>'] }
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-pipe>
    AlterPipe {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Pipe name.
        name: ObjectName,
        /// The alter operation.
        operation: AlterPipeOperation,
    },
    /// ```sql
    /// SHOW [TERSE] PIPES [LIKE '<pattern>']
    ///     [IN { ACCOUNT | DATABASE <db> | SCHEMA <schema> }]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/show-pipes>
    ShowPipes {
        /// `true` when terse output format was requested.
        terse: bool,
        /// Additional options for `SHOW` statements.
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// ALTER STREAM [IF EXISTS] <name> { SET COMMENT = '<string>' | UNSET COMMENT }
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-stream>
    AlterStream {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Stream name.
        name: ObjectName,
        /// The alter action.
        operation: AlterStreamOperation,
    },
    /// ```sql
    /// ALTER SEQUENCE [IF EXISTS] <name>
    ///   { RENAME TO <new_name>
    ///   | [SET] INCREMENT [BY] [=] <n>
    ///   | SET COMMENT = '<string>'
    ///   | UNSET COMMENT }
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-sequence>
    AlterSequence {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Sequence name.
        name: ObjectName,
        /// The alter action.
        operation: AlterSequenceOperation,
    },
    /// ```sql
    /// CREATE [OR REPLACE] EXTERNAL VOLUME [IF NOT EXISTS] <name>
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-external-volume>
    CreateExternalVolume {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// External volume name.
        name: ObjectName,
        /// Storage locations.
        storage_locations: Vec<ExternalVolumeStorageLocation>,
        /// Optional `ALLOW_WRITES` setting.
        allow_writes: Option<bool>,
        /// Optional comment.
        comment: Option<String>,
    },
    /// ```sql
    /// ALTER EXTERNAL VOLUME [IF EXISTS] <name> ...
    /// ```
    AlterExternalVolume {
        /// External volume name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// The alter operation.
        operation: AlterExternalVolumeOperation,
    },
    /// ```sql
    /// DROP EXTERNAL VOLUME [IF EXISTS] <name>
    /// ```
    DropExternalVolume {
        /// External volume name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
    },
    /// ```sql
    /// DESC[RIBE] EXTERNAL VOLUME <name>
    /// ```
    DescribeExternalVolume {
        /// External volume name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW EXTERNAL VOLUMES [LIKE '<pattern>']
    /// ```
    ShowExternalVolumes {
        /// Optional filter (e.g. `LIKE`).
        filter: Option<ShowStatementFilter>,
    },
    /// ```sql
    /// ALTER FILE FORMAT [IF EXISTS] <name> ...
    /// ```
    AlterFileFormat {
        /// File format name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// The alter operation.
        operation: AlterFileFormatOperation,
    },
    /// ```sql
    /// DROP FILE FORMAT [IF EXISTS] <name>
    /// ```
    DropFileFormat {
        /// File format name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
    },
    /// ```sql
    /// DESC[RIBE] FILE FORMAT <name>
    /// ```
    DescribeFileFormat {
        /// File format name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW [TERSE] FILE FORMATS [ LIKE '<pattern>' ] [ IN ... ] ...
    /// ```
    ShowFileFormats {
        /// Whether to show terse output.
        terse: bool,
        /// Options controlling the SHOW output (`LIKE` / `IN` / `LIMIT` / ...).
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// SHOW [TERSE] STAGES [ LIKE '<pattern>' ] [ IN ... ] ...
    /// ```
    ShowStages {
        /// Whether to show terse output.
        terse: bool,
        /// Options controlling the SHOW output (`LIKE` / `IN` / `LIMIT` / ...).
        show_options: ShowStatementOptions,
    },
    /// `SHOW USER KEY PAIRS [ FOR USER <name> ]`.
    ShowUserKeyPairs {
        /// The selected user, or the current user when omitted.
        user: Option<Ident>,
    },
    /// `SHOW USER PROGRAMMATIC ACCESS TOKENS [ FOR USER <name> ]`.
    ShowUserPats {
        /// The selected user, or the current user when omitted.
        user: Option<Ident>,
    },
    /// SHOW USER WORKLOAD IDENTITY AUTHENTICATION METHODS.
    ShowUserWorkloadIdentityAuthenticationMethods {
        /// Selected user, or the current user when omitted.
        user: Option<Ident>,
    },
    /// ```sql
    /// SHOW [TERSE] USERS [ LIKE '<pattern>' ] [ STARTS WITH '<prefix>' ] [ LIMIT <n> [ FROM '<name>' ] ]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/show-users>
    ShowUsers {
        /// Whether to show terse output.
        terse: bool,
        /// Options controlling the SHOW output (`LIKE` / `STARTS WITH` / `LIMIT` / `FROM`).
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// CREATE [OR REPLACE] TAG [IF NOT EXISTS] <name>
    ///   [ ALLOWED_VALUES '<val>' [ , '<val>' ... ] ] [ COMMENT = '<comment>' ]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-tag>
    CreateTag {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `OR ALTER` flag.
        or_alter: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Tag name.
        name: ObjectName,
        /// Optional `ALLOWED_VALUES` list (stored for SHOW fidelity only).
        allowed_values: Vec<String>,
        /// Optional `MULTI_VALUE` property.
        multi_value: Option<bool>,
        /// Stored propagation mode.
        propagate: Option<String>,
        /// Stored conflict strategy or value.
        on_conflict: Option<String>,
        /// Optional comment.
        comment: Option<String>,
    },
    /// ```sql
    /// ALTER TAG [IF EXISTS] <name> RENAME TO <new_name>
    /// ALTER TAG [IF EXISTS] <name> SET MASKING POLICY <p> [, MASKING POLICY <p> ...] [FORCE]
    /// ALTER TAG [IF EXISTS] <name> UNSET MASKING POLICY <p> [, MASKING POLICY <p> ...]
    /// ```
    AlterTag {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Tag name.
        name: ObjectName,
        /// The operation to apply to the tag.
        operation: AlterTagOperation,
    },
    /// ```sql
    /// DROP TAG [IF EXISTS] <name>
    /// ```
    DropTag {
        /// Tag name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
    },
    /// ```sql
    /// ALTER <object_type> <name> SET TAG <tag> = '<value>' [, ...]
    /// ALTER <object_type> <name> UNSET TAG <tag> [, ...]
    /// ```
    /// Object-level tag assignment / removal.
    SetTags {
        /// The domain of the target object (e.g. `DATABASE`).
        object_type: ObjectType,
        /// The target object name.
        object_name: ObjectName,
        /// Whether `IF EXISTS` was specified, suppressing the missing-target error.
        if_exists: bool,
        /// Whether this is `UNSET TAG` (`true`) or `SET TAG` (`false`).
        unset: bool,
        /// Tags to set (`SET TAG`); empty for `UNSET TAG`.
        set_tags: Vec<Tag>,
        /// Tag names to unset (`UNSET TAG`); empty for `SET TAG`.
        unset_tags: Vec<ObjectName>,
    },
    /// ```sql
    /// SHOW CONTACTS [ LIKE '<pattern>' ] [ IN ... ]
    /// ```
    ShowContacts {
        /// Options controlling the SHOW output.
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// SHOW TAGS [ LIKE '<pattern>' ] [ IN ... ]
    /// ```
    ShowTags {
        /// Whether to show terse output.
        terse: bool,
        /// Options controlling the SHOW output (`LIKE` / `IN` / ...).
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// SHOW [TERSE] SEQUENCES [ LIKE '<pattern>' ] [ IN ... ] ...
    /// ```
    ShowSequences {
        /// Whether to show terse output.
        terse: bool,
        /// Options controlling the SHOW output (`LIKE` / `IN` / `LIMIT` / ...).
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// SHOW [TERSE] PRIMARY KEYS [ IN ... ]
    /// SHOW IMPORTED KEYS [ IN ... ]
    /// SHOW EXPORTED KEYS [ IN ... ]
    /// ```
    ShowKeys {
        /// Which key-constraint catalog to show.
        kind: ShowKeysKind,
        /// Whether to show terse output (only meaningful for `PRIMARY KEYS`).
        terse: bool,
        /// Options controlling the SHOW output (`LIKE` / `IN` / `LIMIT` / ...).
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// CREATE [OR REPLACE] ROW ACCESS POLICY [IF NOT EXISTS] <name>
    ///   AS (<args>) RETURNS BOOLEAN -> <body>
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-row-access-policy>
    CreateRowAccessPolicy {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `OR ALTER` flag.
        or_alter: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// Signature arguments (name + type).
        args: Vec<OperateFunctionArg>,
        /// The declared return type (`BOOLEAN`).
        return_type: DataType,
        /// The policy body expression after `->`.
        policy_expr: Expr,
        /// Optional policy comment.
        comment: Option<String>,
    },
    /// ```sql
    /// ALTER ROW ACCESS POLICY [IF EXISTS] <name> RENAME TO <new_name>
    /// ```
    AlterRowAccessPolicy {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// The policy operation.
        operation: AlterRowAccessPolicyOperation,
    },
    /// ```sql
    /// DROP ROW ACCESS POLICY [IF EXISTS] <name>
    /// ```
    DropRowAccessPolicy {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
    },
    /// ```sql
    /// DESC[RIBE] ROW ACCESS POLICY <name>
    /// ```
    DescribeRowAccessPolicy {
        /// Policy name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW ROW ACCESS POLICIES [ LIKE '<pattern>' ] [ IN <scope> ]
    /// ```
    ShowRowAccessPolicies {
        /// Options controlling the SHOW output (filter, `IN <scope>`, etc.).
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// CREATE [OR REPLACE] MASKING POLICY [IF NOT EXISTS] <name>
    ///   AS (<arg> <type>[, ...]) RETURNS <type> -> <body> [COMMENT = '<comment>']
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-masking-policy>
    CreateMaskingPolicy {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// Signature arguments (name + type), in declaration order.
        args: Vec<OperateFunctionArg>,
        /// The declared return type.
        return_type: DataType,
        /// The policy body expression after `->`.
        policy_expr: Expr,
        /// Optional `COMMENT = '<comment>'`.
        comment: Option<String>,
        /// Optional `EXEMPT_OTHER_POLICIES = TRUE | FALSE`.
        exempt_other_policies: Option<bool>,
    },
    /// ```sql
    /// ALTER MASKING POLICY [IF EXISTS] <name>
    ///   { SET BODY -> <expr> | RENAME TO <name> | SET COMMENT = '<comment>' | UNSET COMMENT }
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-masking-policy>
    AlterMaskingPolicy {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// The operation to apply.
        operation: AlterMaskingPolicyOperation,
    },
    /// ```sql
    /// ALTER TOKENIZATION POLICY [IF EXISTS] <name>
    ///   { SET COMMENT = '<comment>' | UNSET COMMENT }
    /// ```
    AlterTokenizationPolicy {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// The operation to apply.
        operation: AlterTokenizationPolicyOperation,
    },
    /// ```sql
    /// DROP MASKING POLICY [IF EXISTS] <name>
    /// ```
    DropMaskingPolicy {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
    },
    /// ```sql
    /// DESC[RIBE] MASKING POLICY <name>
    /// ```
    DescribeMaskingPolicy {
        /// Policy name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW MASKING POLICIES [ LIKE '<pattern>' ] [ IN <scope> ]
    /// ```
    ShowMaskingPolicies {
        /// Options controlling the SHOW output (filter, `IN <scope>`, etc.).
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// CREATE [OR REPLACE] PASSWORD POLICY [IF NOT EXISTS] <name>
    ///   [ <property> = <value> ... ] [ COMMENT = '<comment>' ]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-password-policy>
    CreatePasswordPolicy {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// Space-separated property bag (includes `COMMENT`).
        options: KeyValueOptions,
    },
    /// ```sql
    /// ALTER PASSWORD POLICY [IF EXISTS] <name>
    ///   { SET <prop> = <v> [, ...] | UNSET <prop> [, ...] | RENAME TO <name> }
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-password-policy>
    AlterPasswordPolicy {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// The operation to apply.
        operation: AlterPasswordPolicyOperation,
    },
    /// ```sql
    /// DROP PASSWORD POLICY [IF EXISTS] <name>
    /// ```
    DropPasswordPolicy {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
    },
    /// ```sql
    /// DESC[RIBE] PASSWORD POLICY <name>
    /// ```
    DescribePasswordPolicy {
        /// Policy name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW PASSWORD POLICIES [ LIKE '<pattern>' ]
    ///   [ IN <scope> | ON { ACCOUNT | USER <name> } ]
    /// ```
    ShowPasswordPolicies {
        /// Options controlling the SHOW output (filter, `IN <scope>`, etc.).
        show_options: ShowStatementOptions,
        /// `ON { ACCOUNT | USER <name> }` entity scope (mutually exclusive with
        /// `IN <scope>`); `None` for the plain catalog form.
        on_entity: Option<ShowPolicyEntity>,
    },
    /// ```sql
    /// CREATE [OR REPLACE] SEMANTIC VIEW [IF NOT EXISTS] <name>
    ///   TABLES ( ... ) [ RELATIONSHIPS ( ... ) ] [ FACTS ( ... ) ]
    ///   [ DIMENSIONS ( ... ) ] [ METRICS ( ... ) ] [ COMMENT = '<comment>' ]
    /// ```
    /// The payload is boxed to keep the `Statement` enum small (the clause
    /// lists are recursive/expression-bearing). See
    /// <https://docs.snowflake.com/en/sql-reference/sql/create-semantic-view>
    CreateSemanticView(Box<CreateSemanticView>),
    /// `ALTER STORAGE LIFECYCLE POLICY ... UNSET` of both scalar properties.
    AlterStorageLifecyclePolicyUnset {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// The policy name.
        name: ObjectName,
        /// Whether `ARCHIVE_FOR_DAYS` precedes `COMMENT`.
        archive_for_days_first: bool,
    },
    /// ```sql
    /// ALTER SEMANTIC VIEW [IF EXISTS] <name>
    ///   { RENAME TO <name> | SET COMMENT = '...' | UNSET COMMENT
    ///     | SET TAG <t> = '<v>' [, ...] | UNSET TAG <t> [, ...] }
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-semantic-view>
    AlterSemanticView {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// The semantic view name.
        name: ObjectName,
        /// The operation to apply.
        operation: AlterSemanticViewOperation,
    },
    /// Set archive properties and/or a comment on a Snowflake storage lifecycle policy.
    AlterStorageLifecyclePolicy {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// The policy name.
        name: ObjectName,
        /// The archive tier.
        archive_tier: Option<Ident>,
        /// The archive duration as a numeric literal.
        archive_for_days: String,
        /// The policy comment, if supplied.
        comment: Option<String>,
    },
    /// ```sql
    /// DROP SEMANTIC VIEW [IF EXISTS] <name>
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/drop-semantic-view>
    DropSemanticView {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// The semantic view name.
        name: ObjectName,
    },
    /// ```sql
    /// DESC[RIBE] SEMANTIC VIEW <name>
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/desc-semantic-view>
    DescribeSemanticView {
        /// The semantic view name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW [TERSE] SEMANTIC VIEWS [ LIKE '<pattern>' ] [ IN <scope> ]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/show-semantic-views>
    ShowSemanticViews {
        /// `TERSE` flag.
        terse: bool,
        /// Options controlling the SHOW output (filter, `IN <scope>`, etc.).
        show_options: ShowStatementOptions,
    },
    /// `SHOW MATERIALIZATIONS IN SEMANTIC VIEW <name>`.
    ShowSemanticViewMaterializations {
        /// Target semantic view.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW SEMANTIC { DIMENSIONS | FACTS | METRICS } [ LIKE '<pattern>' ]
    ///   [ IN { <semantic_view> | ACCOUNT | DATABASE [<db>] | SCHEMA [<db>.<sc>] } ]
    ///   [ FOR METRIC <metric> ] [ STARTS WITH '<s>' ] [ LIMIT <n> ]
    /// ```
    /// The element-level read surface of a semantic view. `FOR METRIC` is only
    /// valid for the `DIMENSIONS` form, which then requires `IN <semantic_view>`.
    /// See <https://docs.snowflake.com/en/sql-reference/sql/show-semantic-dimensions>
    ShowSemanticElements {
        /// Which element family to list.
        kind: ShowSemanticElementKind,
        /// `FOR METRIC <metric>` target (only the `DIMENSIONS` form).
        for_metric: Option<ObjectName>,
        /// Options controlling the SHOW output (filter, `IN <scope>`, etc.).
        show_options: ShowStatementOptions,
        /// LIMIT syntax information not preserved by the count expression.
        limit_syntax: Option<ShowSemanticLimitSyntax>,
    },
    /// ```sql
    /// CREATE [OR REPLACE] SESSION POLICY [IF NOT EXISTS] <name>
    ///   [ <property> = <value> ... ] [ COMMENT = '<comment>' ]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-session-policy>
    CreateSessionPolicy {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// Space-separated property bag (includes `COMMENT`).
        options: KeyValueOptions,
    },
    /// ```sql
    /// ALTER SESSION POLICY [IF EXISTS] <name>
    ///   { SET <prop> = <v> [ ...] | UNSET <prop> [, ...] | RENAME TO <name> }
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-session-policy>
    AlterSessionPolicy {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// The operation to apply.
        operation: AlterSessionPolicyOperation,
    },
    /// ```sql
    /// DROP SESSION POLICY [IF EXISTS] <name>
    /// ```
    DropSessionPolicy {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
    },
    /// ```sql
    /// DESC[RIBE] SESSION POLICY <name>
    /// ```
    DescribeSessionPolicy {
        /// Policy name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW SESSION POLICIES [ LIKE '<pattern>' ]
    ///   [ IN <scope> | ON { ACCOUNT | USER <name> } ]
    /// ```
    ShowSessionPolicies {
        /// Options controlling the SHOW output (filter, `IN <scope>`, etc.).
        show_options: ShowStatementOptions,
        /// `ON { ACCOUNT | USER <name> }` entity scope (mutually exclusive with
        /// `IN <scope>`); `None` for the plain catalog form.
        on_entity: Option<ShowPolicyEntity>,
    },
    /// SHOW MULTI PARTY APPROVAL POLICIES with discovery or attachment scope.
    ShowMultiPartyApprovalPolicies {
        /// Discovery filters and namespace scope.
        show_options: ShowStatementOptions,
        /// Read account attachments instead of discovering policies.
        on_account: bool,
    },
    /// ```sql
    /// CREATE [OR REPLACE] FEATURE POLICY [IF NOT EXISTS] <name> <options>
    CreateFeaturePolicy {
        /// Replace an existing policy.
        or_replace: bool,
        /// Succeed if the policy exists.
        if_not_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// Metadata properties.
        options: KeyValueOptions,
    },
    /// CREATE [OR REPLACE] INGRESS POLICY [IF NOT EXISTS] <name>
    CreateIngressPolicy {
        /// Replace an existing policy.
        or_replace: bool,
        /// Succeed if the policy exists.
        if_not_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// User comment.
        comment: Option<String>,
        /// YAML definition.
        definition: Option<String>,
    },
    /// ALTER FEATURE POLICY [IF EXISTS] <name> <operation>
    AlterFeaturePolicy {
        /// Succeed if the policy is absent.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// Property mutation or rename.
        operation: AlterMaintenancePolicyOperation,
    },
    /// DROP FEATURE POLICY <name>
    DropFeaturePolicy {
        /// Succeed if the policy is absent.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
    },
    /// DESC[RIBE] FEATURE POLICY <name>
    DescribeFeaturePolicy {
        /// Policy name.
        name: ObjectName,
    },
    /// SHOW FEATURE POLICIES [IN <scope>] [ON <entity>]
    ShowFeaturePolicies {
        /// Catalog filter and scope.
        show_options: ShowStatementOptions,
        /// Attachment target.
        on_entity: Option<ShowFeaturePolicyEntity>,
    },
    /// ALTER INGRESS POLICY [IF EXISTS] <name> <operation>
    AlterIngressPolicy {
        /// Succeed if the policy is absent.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// Property mutation.
        operation: AlterIngressPolicyOperation,
    },
    /// DROP INGRESS POLICY [IF EXISTS] <name>
    DropIngressPolicy {
        /// Succeed if the policy is absent.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
    },
    /// DESC[RIBE] INGRESS POLICY <name>
    DescribeIngressPolicy {
        /// Policy name.
        name: ObjectName,
    },
    /// SHOW INGRESS POLICIES
    ShowIngressPolicies {
        /// Catalog filter.
        show_options: ShowStatementOptions,
    },
    /// CREATE [OR REPLACE] DATA MOVEMENT RULE [IF NOT EXISTS] <name> <definition>
    /// ```
    CreateDataMovementRule {
        /// Replace an existing rule.
        or_replace: bool,
        /// Succeed if the rule exists.
        if_not_exists: bool,
        /// Rule name.
        name: ObjectName,
        /// Movement type.
        movement_type: String,
        /// Declared MAX_ROWS result type.
        return_type: DataType,
        /// Stored MAX_ROWS expression.
        body: Expr,
        /// Source extent of the unmodified body.
        body_span: Span,
        /// Optional comment.
        comment: Option<String>,
    },
    /// ALTER DATA MOVEMENT RULE [IF EXISTS] <name> <operation>
    AlterDataMovementRule {
        /// Succeed if the rule is absent.
        if_exists: bool,
        /// Rule name.
        name: ObjectName,
        /// Mutation to apply.
        operation: AlterDataMovementRuleOperation,
    },
    /// ALTER DATA MOVEMENT POLICY [IF EXISTS] <name> <operation>
    AlterDataMovementPolicy {
        /// Succeed if the policy is absent.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// Mutation to apply.
        operation: AlterDataMovementPolicyOperation,
    },
    /// DROP DATA MOVEMENT RULE [IF EXISTS] <name>
    DropDataMovementRule {
        /// Succeed if the rule is absent.
        if_exists: bool,
        /// Rule name.
        name: ObjectName,
    },
    /// DESC[RIBE] DATA MOVEMENT RULE <name>
    DescribeDataMovementRule {
        /// Rule name.
        name: ObjectName,
    },
    /// SHOW DATA MOVEMENT RULES [LIKE '<pattern>'] [IN <scope>]
    ShowDataMovementRules {
        /// Filter and scope.
        show_options: ShowStatementOptions,
    },
    /// CREATE DATA MOVEMENT POLICY
    CreateDataMovementPolicy {
        /// Replacement flag.
        or_replace: bool,
        /// Conditional creation flag.
        if_not_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// Enforced rule references.
        enforce_rules: Option<Vec<ObjectName>>,
        /// Alert rule references.
        alert_rules: Option<Vec<ObjectName>>,
        /// Policy comment.
        comment: Option<String>,
    },
    /// DROP DATA MOVEMENT POLICY
    DropDataMovementPolicy {
        /// Conditional removal flag.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
    },
    /// DESCRIBE DATA MOVEMENT POLICY
    DescribeDataMovementPolicy {
        /// Policy name.
        name: ObjectName,
    },
    /// SHOW DATA MOVEMENT POLICIES
    ShowDataMovementPolicies {
        /// Filter and scope.
        show_options: ShowStatementOptions,
    },
    /// CREATE [OR REPLACE] MAINTENANCE POLICY [IF NOT EXISTS] <name> <options>
    CreateMaintenancePolicy {
        /// Replace an existing policy.
        or_replace: bool,
        /// Succeed if the policy exists.
        if_not_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// Schedule and comment properties.
        options: KeyValueOptions,
    },
    /// CREATE PACKAGES POLICY.
    CreatePackagesPolicy {
        /// Replace an existing policy.
        or_replace: bool,
        /// Succeed if the policy exists.
        if_not_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// Function language.
        language: Ident,
        /// Package lists and comment.
        options: KeyValueOptions,
    },
    /// ALTER PACKAGES POLICY.
    AlterPackagesPolicy {
        /// Succeed if the policy is absent.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// Property mutation or rename.
        operation: AlterMaintenancePolicyOperation,
    },
    /// DROP PACKAGES POLICY.
    DropPackagesPolicy {
        /// Succeed if the policy is absent.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
    },
    /// DESCRIBE PACKAGES POLICY.
    DescribePackagesPolicy {
        /// Policy name.
        name: ObjectName,
    },
    /// SHOW PACKAGES POLICIES.
    ShowPackagesPolicies {
        /// Scope and filter.
        show_options: ShowStatementOptions,
    },
    /// ALTER MAINTENANCE POLICY [IF EXISTS] <name> <operation>
    AlterMaintenancePolicy {
        /// Succeed if the policy is absent.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// Property mutation or rename.
        operation: AlterMaintenancePolicyOperation,
    },
    /// DROP MAINTENANCE POLICY [IF EXISTS] <name>
    DropMaintenancePolicy {
        /// Succeed if the policy is absent.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
    },
    /// DESC[RIBE] MAINTENANCE POLICY <name>
    DescribeMaintenancePolicy {
        /// Policy name.
        name: ObjectName,
    },
    /// SHOW MAINTENANCE POLICIES [LIKE '<pattern>'] [IN <scope>]
    ShowMaintenancePolicies {
        /// Filter and scope.
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// CREATE [ OR REPLACE | OR ALTER ] BACKUP POLICY [IF NOT EXISTS] <name>
    ///   [ WITH RETENTION LOCK ] [ <property> = <value> ... ] [ COMMENT = '<c>' ]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-backup-policy>
    CreateBackupPolicy {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `OR ALTER` flag (full-definition-replace semantics).
        or_alter: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// `WITH RETENTION LOCK` flag.
        with_retention_lock: bool,
        /// Policy name.
        name: ObjectName,
        /// Optional inline tag assignments.
        tags: Vec<Tag>,
        /// Space-separated property bag (`SCHEDULE`, `EXPIRE_AFTER_DAYS`,
        /// `COMMENT`).
        options: KeyValueOptions,
    },
    /// ```sql
    /// ALTER BACKUP POLICY <name>
    ///   { SET <prop> = <v> [, ...] | UNSET <prop> [, ...] | RENAME TO <name> }
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-backup-policy>
    AlterBackupPolicy {
        /// Policy name.
        name: ObjectName,
        /// The operation to apply.
        operation: AlterBackupPolicyOperation,
    },
    /// ```sql
    /// DROP BACKUP POLICY [IF EXISTS] <name>
    /// ```
    DropBackupPolicy {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
    },
    /// ```sql
    /// DESC[RIBE] BACKUP POLICY <name>
    /// ```
    DescribeBackupPolicy {
        /// Policy name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW BACKUP POLICIES [ LIKE '<pattern>' ] [ IN <scope> ]
    /// ```
    ShowBackupPolicies {
        /// Options controlling the SHOW output (filter, `IN <scope>`, etc.).
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// CREATE [ OR REPLACE | OR ALTER ] BACKUP SET [ IF NOT EXISTS ] <name>
    ///   FOR { [ DYNAMIC ] TABLE <t> | SCHEMA <s> | DATABASE <d> }
    ///   [ WITH BACKUP POLICY <p> ] [ [ WITH ] TAG ( ... ) ] [ COMMENT = '<c>' ]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-backup-set>
    CreateBackupSet {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `OR ALTER` flag.
        or_alter: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Backup set name.
        name: ObjectName,
        /// The kind of object the set backs up.
        target_kind: BackupSetTargetKind,
        /// The object the set backs up.
        target: ObjectName,
        /// `WITH BACKUP POLICY <p>`
        backup_policy: Option<ObjectName>,
        /// `[ WITH ] TAG ( <tag> = '<value>' [ , ... ] )`
        with_tags: Option<Vec<Tag>>,
        /// `COMMENT = '<c>'`
        comment: Option<String>,
    },
    /// ```sql
    /// ALTER BACKUP SET <name>
    ///   { RENAME TO <name> | SET COMMENT = '<c>' | UNSET COMMENT
    ///   | SET TAG <tag> = '<v>' [ , ... ] | UNSET TAG <tag> [ , ... ] }
    /// ```
    AlterBackupSet {
        /// Backup set name.
        name: ObjectName,
        /// The operation to apply.
        operation: AlterBackupSetOperation,
    },
    /// ```sql
    /// DROP BACKUP SET [IF EXISTS] <name>
    /// ```
    DropBackupSet {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Backup set name.
        name: ObjectName,
    },
    /// ```sql
    /// DESC[RIBE] BACKUP SET <name>
    /// ```
    DescribeBackupSet {
        /// Backup set name.
        name: ObjectName,
        /// Whether the SNAPSHOT spelling was used.
        snapshot: bool,
    },
    /// ```sql
    /// SHOW BACKUP SETS [ LIKE '<pattern>' ] [ IN <scope> ]
    /// ```
    ShowBackupSets {
        /// Options controlling the SHOW output (filter, `IN <scope>`, etc.).
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// SHOW BACKUPS IN BACKUP SET <name> [ LIMIT <n> ]
    /// ```
    ShowBackups {
        /// Backup set name.
        backup_set: ObjectName,
        /// `LIMIT <n>`
        limit: Option<Expr>,
    },
    /// ```sql
    /// CREATE [ OR REPLACE ] { TABLE | SCHEMA | DATABASE } [ IF NOT EXISTS ] <name>
    ///   FROM BACKUP SET <backup_set> IDENTIFIER '<backup_id>'
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-table>
    CreateFromBackupSet {
        /// The kind of object restored (`TABLE`, `SCHEMA` or `DATABASE`).
        kind: BackupSetTargetKind,
        /// `OR REPLACE` flag (always rejected by Snowflake).
        or_replace: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Destination table name.
        name: ObjectName,
        /// Backup set the backup belongs to.
        backup_set: ObjectName,
        /// The backup id as written.
        backup_id: String,
    },
    /// ```sql
    /// CREATE [OR REPLACE] AUTHENTICATION POLICY [IF NOT EXISTS] <name>
    ///   [ <property> = <value> ... ] [ COMMENT = '<comment>' ]
    /// ```
    /// The property bag may nest (`CLIENT_POLICY = (GO_DRIVER =
    /// (MINIMUM_VERSION = '1.14.1'))`) and is space-separated.
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-authentication-policy>
    CreateAuthenticationPolicy {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `OR ALTER` flag.
        or_alter: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// Space-separated (possibly nested) property bag (includes `COMMENT`).
        options: KeyValueOptions,
    },
    /// ```sql
    /// ALTER AUTHENTICATION POLICY [IF EXISTS] <name>
    ///   { SET <prop> = <v> ... | UNSET <prop> [, ...] | RENAME TO <name> }
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-authentication-policy>
    AlterAuthenticationPolicy {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
        /// The operation to apply.
        operation: AlterAuthenticationPolicyOperation,
    },
    /// ```sql
    /// DROP AUTHENTICATION POLICY [IF EXISTS] <name>
    /// ```
    DropAuthenticationPolicy {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Policy name.
        name: ObjectName,
    },
    /// ```sql
    /// DESC[RIBE] AUTHENTICATION POLICY <name>
    /// ```
    DescribeAuthenticationPolicy {
        /// Policy name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW AUTHENTICATION POLICIES [ LIKE '<pattern>' ]
    ///   [ IN <scope> | ON { ACCOUNT | USER <name> } ]
    /// ```
    ShowAuthenticationPolicies {
        /// Options controlling the SHOW output (filter, `IN <scope>`, etc.).
        show_options: ShowStatementOptions,
        /// `ON { ACCOUNT | USER <name> }` entity scope (mutually exclusive with
        /// `IN <scope>`); `None` for the plain catalog form.
        on_entity: Option<ShowPolicyEntity>,
    },
    /// ```sql
    /// CREATE [OR REPLACE] NETWORK RULE [IF NOT EXISTS] <name>
    ///   [ TYPE = <t> ] [ MODE = <m> ] [ VALUE_LIST = ( '<v>' [, ...] ) ]
    ///   [ COMMENT = '<comment>' ]
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-network-rule>
    CreateNetworkRule {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `OR ALTER` flag.
        or_alter: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Rule name.
        name: ObjectName,
        /// Optional `TYPE = <t>` (e.g. `IPV4`, `HOST_PORT`).
        rule_type: Option<Ident>,
        /// Optional `MODE = <m>` (e.g. `INGRESS`, `EGRESS`).
        mode: Option<Ident>,
        /// Optional `VALUE_LIST = ( '<v>' [, ...] )`. `Some(vec![])` for an
        /// explicit empty list `()`; `None` when the clause is omitted. A
        /// `None` entry represents SQL `NULL`.
        value_list: Option<Vec<Option<String>>>,
        /// Optional `COMMENT = '<comment>'`.
        comment: Option<String>,
    },
    /// ```sql
    /// ALTER NETWORK RULE [IF EXISTS] <name>
    ///   { SET [ VALUE_LIST = ( ... ) ] [ COMMENT = '...' ] | UNSET COMMENT }
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-network-rule>
    AlterNetworkRule {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Rule name.
        name: ObjectName,
        /// The operation to apply.
        operation: AlterNetworkRuleOperation,
    },
    /// ```sql
    /// DROP NETWORK RULE [IF EXISTS] <name>
    /// ```
    DropNetworkRule {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Rule name.
        name: ObjectName,
    },
    /// ```sql
    /// DESC[RIBE] NETWORK RULE <name>
    /// ```
    DescribeNetworkRule {
        /// Rule name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW NETWORK RULES [ LIKE '<pattern>' ] [ IN <scope> ]
    ///   [ STARTS WITH '<s>' ] [ LIMIT <n> [ FROM '<s>' ] ]
    /// ```
    ShowNetworkRules {
        /// Options controlling the SHOW output (filter, `IN <scope>`, etc.).
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// CREATE [OR REPLACE] SECRET [IF NOT EXISTS] <name>
    ///   TYPE = <t> <type-specific options> [ COMMENT = '<comment>' ]
    /// ```
    /// The Snowflake schema-level secret object. Distinct from the DuckDB
    /// [`Statement::CreateSecret`], whose name is a bare `Ident` and whose
    /// options are a `Vec<SecretOption>`. All options are captured generically
    /// as key-value options.
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-secret>
    CreateSnowflakeSecret {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `OR ALTER` flag.
        or_alter: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Secret name.
        name: ObjectName,
        /// All secret options (`TYPE`, credentials, `COMMENT`, …).
        options: KeyValueOptions,
        /// Tag assignments.
        tags: Vec<Tag>,
    },
    /// ```sql
    /// CREATE [ OR REPLACE ] GIT REPOSITORY [ IF NOT EXISTS ] <name> <properties>
    /// ```
    CreateGitRepository {
        /// Replace an existing repository.
        or_replace: bool,
        /// Keep an existing repository.
        if_not_exists: bool,
        /// Repository name.
        name: ObjectName,
        /// Configuration properties.
        options: Vec<SqlOption>,
        #[doc = "Object tag assignments."]
        tags: Vec<Tag>,
    },
    #[doc = "ALTER GIT REPOSITORY."]
    AlterGitRepository {
        #[doc = "Succeed for a missing repository."]
        if_exists: bool,
        #[doc = "Repository name."]
        name: ObjectName,
        #[doc = "Mutation."]
        operation: AlterGitRepositoryOperation,
    },
    /// DROP GIT REPOSITORY.
    DropGitRepository {
        /// Succeed for a missing repository.
        if_exists: bool,
        /// Repository name.
        name: ObjectName,
    },
    /// ALTER GIT REPOSITORY FETCH.
    FetchGitRepository {
        /// Succeed for a missing repository.
        if_exists: bool,
        /// Repository name.
        name: ObjectName,
    },
    /// DESCRIBE GIT REPOSITORY.
    DescribeGitRepository {
        /// Repository name.
        name: ObjectName,
    },
    /// SHOW GIT REPOSITORIES.
    ShowGitRepositories {
        /// Filtering, scope and pagination.
        show_options: ShowStatementOptions,
    },
    /// CREATE [OR REPLACE] DATASET [IF NOT EXISTS].
    CreateDataset {
        /// Replace an existing dataset.
        or_replace: bool,
        /// Succeed without replacing an existing dataset.
        if_not_exists: bool,
        /// Dataset name.
        name: ObjectName,
    },
    /// Dataset version DDL preserved for compatibility parsing in static SQL bodies.
    DatasetVersion {
        /// Original token-rendered SQL, including the version source query.
        sql: String,
    },
    /// DROP DATASET [IF EXISTS].
    DropDataset {
        /// Succeed for a missing dataset.
        if_exists: bool,
        /// Dataset name.
        name: ObjectName,
    },
    /// DROP ARTIFACT [IF EXISTS] <name>.
    ///
    /// Distinct from `DROP ARTIFACT REPOSITORY`, which is preserved as
    /// [`Statement::ArtifactRepositorySql`].
    DropArtifact {
        /// Succeed for a missing artifact.
        if_exists: bool,
        /// Artifact name.
        name: Ident,
    },
    /// ```sql
    /// CREATE [ OR REPLACE ] TASK GRAPH [ IF NOT EXISTS ] <name>
    ///   [ SCHEDULE = '<schedule>' ]
    ///   [ ROOTS = ( <root> ) | FINALIZER = <task> | OVERLAP_POLICY = <policy>
    ///     | TASK_AUTO_RETRY_ATTEMPTS = <count>
    ///     | SUSPEND_TASK_AFTER_NUM_FAILURES = <count>
    ///     | CONFIG = '<configuration>'
    ///     | ERROR_INTEGRATION = <name>
    ///     | SUCCESS_INTEGRATION = <name>
    ///     | COMMENT = '<string>' ] [ WHEN <expr> ]
    /// ```
    CreateTaskGraph {
        /// Replace an existing graph with a new identity.
        or_replace: bool,
        /// Reconcile an existing graph in place, preserving its identity.
        or_alter: bool,
        /// Succeed without changing an existing graph.
        if_not_exists: bool,
        /// Task graph name.
        name: ObjectName,
        /// Inline `[WITH] TAG ( … )` assignments, in source order.
        with_tags: Vec<Tag>,
        /// Root task names attached to the graph.
        roots: Vec<ObjectName>,
        /// Optional graph finalizer task; `None` when omitted or explicitly `NULL`.
        finalizer: Option<ObjectName>,
        /// Staged overlap policy; `None` when omitted or explicitly `NULL`.
        overlap_policy: Option<TaskGraphPropertyValue>,
        /// Staged automatic retry attempts; `None` when omitted or `NULL`.
        task_auto_retry_attempts: Option<TaskGraphPropertyValue>,
        /// Staged consecutive-failure suspension count; `None` when omitted
        /// or `NULL`.
        suspend_task_after_num_failures: Option<TaskGraphPropertyValue>,
        /// Optional graph comment; `None` when omitted or `COMMENT = NULL`.
        comment: Option<String>,
        /// Staged `ERROR_INTEGRATION = <name>`; `None` when omitted or `NULL`.
        error_integration: Option<Ident>,
        /// Staged `SUCCESS_INTEGRATION = <name>`; `None` when omitted or `NULL`.
        success_integration: Option<Ident>,
        /// Optional graph schedule string; `None` when omitted or `SCHEDULE = NULL`.
        schedule: Option<String>,
        /// Optional graph configuration string; `None` when omitted or
        /// `CONFIG = NULL`. Its JSON content is validated later.
        config: Option<String>,
        /// Staged `TASK_DEFAULTS ( <key> = <value>, ... )` entries, in written
        /// order; empty when the clause is omitted. `TASK_DEFAULTS` is the last
        /// clause before `WHEN`.
        task_defaults: Vec<TaskGraphDefault>,
        /// Optional graph-level `WHEN` condition; `None` when omitted.
        when_condition: Option<Expr>,
    },
    /// ```sql
    /// ALTER TASK GRAPH [ IF EXISTS ] <name> { SET COMMENT = '<string>' | UNSET COMMENT }
    /// ```
    AlterTaskGraph {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Task graph name.
        name: ObjectName,
        /// Staged graph mutation.
        operation: AlterTaskGraphOperation,
    },
    /// ```sql
    /// CREATE [ OR REPLACE ] STREAMLIT [ IF NOT EXISTS ] <name>
    ///   [ FROM '<source>' ] [ <property> = <value> ... ]
    /// ```
    /// Covers both the `FROM` form and the legacy `ROOT_LOCATION` form; the
    /// properties are captured generically.
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-streamlit>
    CreateStreamlit {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Streamlit name.
        name: ObjectName,
        /// The `FROM '<source>'` location, when given.
        from: Option<String>,
        /// Properties in written order (duplicates preserved).
        options: Vec<SqlOption>,
        /// Inline tag assignments.
        tags: Vec<Tag>,
    },
    /// ```sql
    /// ALTER STREAMLIT [ IF EXISTS ] <name> RENAME TO <new_name>
    /// ```
    AlterStreamlit {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Streamlit name.
        name: ObjectName,
        /// The alter operation.
        operation: AlterStreamlitOperation,
    },
    /// ```sql
    /// DROP STREAMLIT [ IF EXISTS ] <name>
    /// ```
    DropStreamlit {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Streamlit name.
        name: ObjectName,
    },
    /// ```sql
    /// DESC[RIBE] STREAMLIT <name>
    /// ```
    DescribeStreamlit {
        /// Streamlit name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW VERSIONS IN STREAMLIT <name> [ LIMIT <n> ]
    /// ```
    ShowStreamlitVersions {
        /// Streamlit name.
        name: ObjectName,
        /// `LIMIT <n>`.
        limit: Option<Expr>,
    },
    /// ```sql
    /// EXECUTE STREAMLIT <name>( [ <arg> [ , ... ] ] )
    /// ```
    ExecuteStreamlit {
        /// Streamlit name.
        name: ObjectName,
        /// Call arguments (never evaluated).
        args: Vec<Expr>,
    },
    /// Execute a notebook, preserving its identity inside scripting bodies.
    ExecuteNotebook {
        /// The EXECUTE keyword.
        execute_token: AttachedToken,
        /// Notebook identifier.
        name: ObjectName,
        /// Positional arguments.
        args: Vec<Expr>,
    },
    /// Execute a code bundle or legacy notebook project.
    ExecuteCodeBundle {
        /// The EXECUTE keyword.
        execute_token: AttachedToken,
        /// Bundle identifier.
        name: ObjectName,
        /// Source for an anonymous run in place of a bundle identifier.
        source: Option<String>,
        /// Whether the legacy NOTEBOOK PROJECT spelling is used.
        legacy: bool,
        /// Execution parameters.
        options: Vec<SqlOption>,
        /// Inline specification override.
        specification: Option<Expr>,
        /// Optional local variable to receive the return value.
        into: Option<Ident>,
    },
    /// `SHOW AGENTS` with optional scope and filters.
    ShowAgents {
        /// Options controlling the SHOW output.
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// SHOW [ TERSE ] STREAMLITS [ LIKE '<pattern>' ] [ IN <scope> ]
    ///   [ LIMIT <n> [ FROM '<s>' ] ]
    /// ```
    ShowStreamlits {
        /// `TERSE` flag.
        terse: bool,
        /// Options controlling the SHOW output (filter, `IN <scope>`, etc.).
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// ALTER SECRET [IF EXISTS] <name> { SET <options> | UNSET COMMENT }
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/alter-secret>
    AlterSnowflakeSecret {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Secret name.
        name: ObjectName,
        /// The operation to apply.
        operation: AlterSnowflakeSecretOperation,
    },
    /// ```sql
    /// DROP SECRET [IF EXISTS] <name>
    /// ```
    DropSnowflakeSecret {
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// Secret name.
        name: ObjectName,
    },
    /// ```sql
    /// DESC[RIBE] SECRET <name>
    /// ```
    DescribeSnowflakeSecret {
        /// Secret name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW SECRETS [ LIKE '<pattern>' ] [ IN <scope> ]
    ///   [ STARTS WITH '<s>' ] [ LIMIT <n> [ FROM '<s>' ] ]
    /// ```
    ShowSnowflakeSecrets {
        /// Options controlling the SHOW output (filter, `IN <scope>`, etc.).
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// CREATE [OR REPLACE] INDEX [IF NOT EXISTS] <name>
    ///   ON <table> ( <col> [, ...] ) [ INCLUDE ( <col> [, ...] ) ]
    /// ```
    /// A Snowflake secondary index on a hybrid table. Deliberately narrower than
    /// the PG-flavoured [`Statement::CreateIndex`], which carries clauses
    /// (`USING`, `CONCURRENTLY`, `WITH`, predicate, …) that Snowflake has no use
    /// for.
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-index>
    CreateSnowflakeIndex {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Index name (table-scoped, unqualified).
        name: Ident,
        /// The table the index is defined on.
        table_name: ObjectName,
        /// The indexed key columns.
        columns: Vec<Ident>,
        /// The `INCLUDE (...)` payload columns (empty when absent).
        include: Vec<Ident>,
    },
    /// ```sql
    /// SHOW [TERSE] INDEXES [ LIKE '<pattern>' ] [ IN <scope> ]
    ///   [ STARTS WITH '<s>' ] [ LIMIT <n> [ FROM '<s>' ] ]
    /// ```
    ShowIndexes {
        /// Whether to show terse output.
        terse: bool,
        /// Options controlling the SHOW output (`LIKE` / `IN` / `LIMIT` / ...).
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// SHOW [ USER ] PROCEDURES [ LIKE '<pattern>' ] [ IN <scope> ]
    /// ```
    ShowProcedures {
        /// Whether only user-defined procedures are requested.
        user: bool,
        /// Options controlling the SHOW output (filter, `IN <scope>`, etc.).
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// SHOW CONNECTIONS [ LIKE '<pattern>' ]
    /// ```
    ShowConnections {
        /// Optional `LIKE` filter.
        filter: Option<ShowStatementFilter>,
    },
    /// ```sql
    /// SHOW SHARES [ LIKE '<pattern>' ] [ STARTS WITH '<prefix>' ] [ LIMIT <n> [ FROM '<name>' ] ]
    /// ```
    ShowShares {
        /// `SHOW` filters and pagination options.
        show_options: ShowStatementOptions,
    },
    /// ```sql
    /// CREATE [OR REPLACE] CATALOG INTEGRATION [IF NOT EXISTS] <name> ...
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-catalog-integration>
    CreateCatalogIntegration {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Catalog integration name.
        name: ObjectName,
        /// `CATALOG_SOURCE = { ICEBERG_REST | SNOWFLAKE | GLUE | POLARIS }`.
        catalog_source: CatalogSource,
        /// `TABLE_FORMAT = ICEBERG`.
        table_format: CatalogTableFormat,
        /// Optional `CATALOG_NAMESPACE = '…'`.
        catalog_namespace: Option<String>,
        #[doc = "AWS role assumed for the Glue catalog."]
        glue_aws_role_arn: Option<String>,
        #[doc = "AWS Glue catalog identifier."]
        glue_catalog_id: Option<String>,
        #[doc = "AWS region hosting the Glue catalog."]
        glue_region: Option<String>,
        /// Optional `REST_CONFIG = ( … )`.
        rest_config: Option<CatalogRestConfig>,
        /// Optional `REST_AUTHENTICATION = ( … )`.
        rest_authentication: Option<CatalogRestAuthentication>,
        /// First repeated REST option that overwrote an incomplete block.
        superseded_incomplete_rest_block: Option<CatalogRestBlock>,
        /// `ENABLED = { TRUE | FALSE }`.
        enabled: bool,
        /// Optional `REFRESH_INTERVAL_SECONDS = <int>`.
        refresh_interval_seconds: Option<u64>,
        /// Optional `COMMENT = '…'`.
        comment: Option<String>,
    },
    /// ```sql
    /// DROP CATALOG INTEGRATION [IF EXISTS] <name>
    /// ```
    DropCatalogIntegration {
        /// Catalog integration name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
    },
    /// ```sql
    /// SHOW CATALOG INTEGRATIONS [LIKE '<pattern>']
    /// ```
    ShowCatalogIntegrations {
        /// Optional filter (e.g. `LIKE`).
        filter: Option<ShowStatementFilter>,
    },
    /// ```sql
    /// CREATE [OR REPLACE] STORAGE INTEGRATION [IF NOT EXISTS] <name> ...
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-storage-integration>
    CreateStorageIntegration {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Storage integration name.
        name: ObjectName,
        /// Configuration parameters (`TYPE`, `ENABLED`, `STORAGE_PROVIDER`, …).
        params: KeyValueOptions,
        /// Optional list of named storage locations.
        storage_locations: Option<Vec<KeyValueOptions>>,
    },
    /// ```sql
    /// ALTER [STORAGE] INTEGRATION [IF EXISTS] <name> { SET ... | UNSET ... }
    /// ```
    AlterStorageIntegration {
        /// Whether the `STORAGE` keyword was omitted.
        generic: bool,
        /// Storage integration name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// The `SET` options.
        set_options: KeyValueOptions,
        /// The property names given in an `UNSET` clause.
        unset_options: Vec<Ident>,
    },
    /// ```sql
    /// DROP STORAGE INTEGRATION [IF EXISTS] <name>
    /// ```
    DropStorageIntegration {
        /// Storage integration name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
    },
    /// ```sql
    /// DESC[RIBE] STORAGE INTEGRATION <name>
    /// ```
    DescribeStorageIntegration {
        /// Storage integration name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW STORAGE INTEGRATIONS [LIKE '<pattern>']
    /// ```
    ShowStorageIntegrations {
        /// Optional filter (e.g. `LIKE`).
        filter: Option<ShowStatementFilter>,
    },
    /// ```sql
    /// CREATE [OR REPLACE] API INTEGRATION [IF NOT EXISTS] <name> ...
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-api-integration>
    CreateApiIntegration {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// API integration name.
        name: ObjectName,
        /// Configuration parameters (`API_PROVIDER`, `ENABLED`, …).
        params: KeyValueOptions,
    },
    /// ```sql
    /// ALTER CATALOG INTEGRATION [IF EXISTS] <name> SET ...
    /// ```
    AlterCatalogIntegration {
        /// Integration name.
        name: ObjectName,
        /// Whether a missing integration is ignored.
        if_exists: bool,
        /// Properties to update.
        set_options: KeyValueOptions,
    },
    /// ```sql
    /// ALTER API INTEGRATION [IF EXISTS] <name> { SET ... | UNSET ... }
    /// ```
    AlterApiIntegration {
        /// API integration name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// The `SET` options.
        set_options: KeyValueOptions,
        /// The property names given in an `UNSET` clause.
        unset_options: Vec<Ident>,
    },
    /// ```sql
    /// DROP API INTEGRATION [IF EXISTS] <name>
    /// ```
    DropApiIntegration {
        /// API integration name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
    },
    /// ```sql
    /// DESC[RIBE] API INTEGRATION <name>
    /// ```
    DescribeApiIntegration {
        /// API integration name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW API INTEGRATIONS [LIKE '<pattern>']
    /// ```
    ShowApiIntegrations {
        /// Optional filter (e.g. `LIKE`).
        filter: Option<ShowStatementFilter>,
    },
    /// ```sql
    /// CREATE [OR REPLACE] SECURITY INTEGRATION [IF NOT EXISTS] <name> ...
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-security-integration>
    CreateSecurityIntegration {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Security integration name.
        name: ObjectName,
        /// Configuration parameters (`TYPE`, `ENABLED`, provider keys, …).
        params: KeyValueOptions,
    },
    /// ```sql
    /// ALTER SECURITY INTEGRATION [IF EXISTS] <name> { SET ... | UNSET ... }
    /// ```
    AlterSecurityIntegration {
        /// Security integration name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// The `SET` options; empty for the `UNSET` form.
        set_options: KeyValueOptions,
        /// The property names of the `UNSET` form; empty for the `SET` form.
        unset_options: Vec<Ident>,
    },
    /// ```sql
    /// DROP SECURITY INTEGRATION [IF EXISTS] <name>
    /// ```
    DropSecurityIntegration {
        /// Security integration name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
    },
    /// ```sql
    /// DESC[RIBE] SECURITY INTEGRATION <name>
    /// ```
    DescribeSecurityIntegration {
        /// Security integration name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW SECURITY INTEGRATIONS [LIKE '<pattern>']
    /// ```
    ShowSecurityIntegrations {
        /// Optional filter (e.g. `LIKE`).
        filter: Option<ShowStatementFilter>,
    },
    /// ```sql
    /// CREATE [OR REPLACE] NOTIFICATION INTEGRATION [IF NOT EXISTS] <name> ...
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-notification-integration>
    CreateNotificationIntegration {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Notification integration name.
        name: ObjectName,
        /// Configuration parameters (`TYPE`, `ENABLED`, provider keys, …).
        params: KeyValueOptions,
        /// Optional `QUEUES = ((NAME=…, …), …)` list of a `MULTI_QUEUE`
        /// integration, each entry a named queue's key-value bag.
        queues: Option<Vec<KeyValueOptions>>,
    },
    /// ```sql
    /// ALTER NOTIFICATION INTEGRATION [IF EXISTS] <name> { SET ... | UNSET ... }
    /// ```
    AlterNotificationIntegration {
        /// Notification integration name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// The `SET` options; empty for the `UNSET` form.
        set_options: KeyValueOptions,
        /// Structured `QUEUES` list supplied to `SET`.
        queues: Option<Vec<KeyValueOptions>>,
        /// The property names of the `UNSET` form; empty for the `SET` form.
        unset_options: Vec<Ident>,
    },
    /// ```sql
    /// DROP NOTIFICATION INTEGRATION [IF EXISTS] <name>
    /// ```
    DropNotificationIntegration {
        /// Notification integration name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
    },
    /// ```sql
    /// DESC[RIBE] NOTIFICATION INTEGRATION <name>
    /// ```
    DescribeNotificationIntegration {
        /// Notification integration name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW NOTIFICATION INTEGRATIONS [LIKE '<pattern>']
    /// ```
    ShowNotificationIntegrations {
        /// Optional filter (e.g. `LIKE`).
        filter: Option<ShowStatementFilter>,
    },
    /// ```sql
    /// CREATE [OR REPLACE] EXTERNAL ACCESS INTEGRATION [IF NOT EXISTS] <name> ...
    /// ```
    /// See <https://docs.snowflake.com/en/sql-reference/sql/create-external-access-integration>
    CreateExternalAccessIntegration {
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// External access integration name.
        name: ObjectName,
        /// `ALLOWED_NETWORK_RULES = (<rule> [, ...])`, if given.
        allowed_network_rules: Option<Vec<ObjectName>>,
        /// `ALLOWED_HTTP_RULES = (<rule> [, ...]) | NULL`, if given.
        allowed_http_rules: Option<ExternalAccessHttpRules>,
        /// `ALLOWED_API_AUTHENTICATION_INTEGRATIONS = (<i> [, ...]) | NONE`.
        allowed_api_authentication_integrations: Option<ExternalAccessAllowedList>,
        /// `ALLOWED_AUTHENTICATION_SECRETS = (<s> [, ...]) | ALL | NONE`.
        allowed_authentication_secrets: Option<ExternalAccessAllowedList>,
        /// `ENABLED = { TRUE | FALSE }`, if given.
        enabled: Option<bool>,
        /// `COMMENT = '<string>'`, if given.
        comment: Option<String>,
    },
    /// ```sql
    /// ALTER EXTERNAL ACCESS INTEGRATION [IF EXISTS] <name> { SET ... | UNSET ... }
    /// ```
    AlterExternalAccessIntegration {
        /// External access integration name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
        /// `SET ALLOWED_NETWORK_RULES = (<rule> [, ...])`, if given.
        allowed_network_rules: Option<Vec<ObjectName>>,
        /// `SET ALLOWED_API_AUTHENTICATION_INTEGRATIONS = (<i> [, ...]) | NONE`.
        allowed_api_authentication_integrations: Option<ExternalAccessAllowedList>,
        /// `SET ALLOWED_AUTHENTICATION_SECRETS = (<s> [, ...]) | ALL | NONE`.
        allowed_authentication_secrets: Option<ExternalAccessAllowedList>,
        /// `SET ENABLED = { TRUE | FALSE }`, if given.
        enabled: Option<bool>,
        /// `SET COMMENT = '<string>' | NULL`, if given.
        comment: Option<Option<String>>,
        /// `SET` property names not recognised for this object (routed to the UDF
        /// so it reproduces real Snowflake's `invalid property` reject verbatim).
        set_invalid: Vec<Ident>,
        /// The property names given in an `UNSET` clause.
        unset_options: Vec<Ident>,
    },
    /// ```sql
    /// DROP EXTERNAL ACCESS INTEGRATION [IF EXISTS] <name>
    /// ```
    DropExternalAccessIntegration {
        /// External access integration name.
        name: ObjectName,
        /// `IF EXISTS` flag.
        if_exists: bool,
    },
    /// ```sql
    /// DESC[RIBE] EXTERNAL ACCESS INTEGRATION <name>
    /// ```
    DescribeExternalAccessIntegration {
        /// External access integration name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW EXTERNAL ACCESS INTEGRATIONS [LIKE '<pattern>']
    /// ```
    ShowExternalAccessIntegrations {
        /// Optional filter (e.g. `LIKE`).
        filter: Option<ShowStatementFilter>,
    },
    /// ```sql
    /// DESC[RIBE] INTEGRATION <name>
    /// ```
    /// Family-agnostic describe that resolves `<name>` across integration
    /// families (storage, catalog, API).
    DescribeIntegration {
        /// Integration name.
        name: ObjectName,
    },
    /// ```sql
    /// SHOW INTEGRATIONS [LIKE '<pattern>']
    /// ```
    /// Family-agnostic listing spanning every integration family.
    ShowIntegrations {
        /// Optional filter (e.g. `LIKE`).
        filter: Option<ShowStatementFilter>,
    },
    /// ```sql
    /// SHOW OPENFLOW RUNTIME INTEGRATIONS [LIKE '<pattern>']
    /// ```
    ShowOpenflowRuntimeIntegrations {
        /// Optional `LIKE` filter.
        filter: Option<ShowStatementFilter>,
    },
    /// `SHOW OPENFLOW DATA PLANE INTEGRATIONS [LIKE '<pattern>']`
    ShowOpenflowDataPlaneIntegrations {
        /// Optional `LIKE` filter.
        filter: Option<ShowStatementFilter>,
    },
    /// `SHOW CORTEX BASE MODELS`.
    ShowCortexBaseModels {
        /// Scope, filters and paging.
        show_options: ShowStatementOptions,
    },
    /// `SHOW OPENFLOW CONNECTOR DEFINITIONS`.
    ShowOpenflowConnectorDefinitions {
        /// Optional `LIKE` filter.
        like: Option<String>,
        /// Optional `STARTS WITH` prefix.
        starts_with: Option<ValueWithSpan>,
        /// Optional `LIMIT` expression.
        limit: Option<Expr>,
        /// Optional `FROM` cursor used with `LIMIT`.
        limit_from: Option<ValueWithSpan>,
    },
    /// ```sql
    /// ASSERT <condition> [AS <message>]
    /// ```
    Assert {
        /// Assertion condition expression.
        condition: Expr,
        /// Optional message expression.
        message: Option<Expr>,
    },
    /// ```sql
    /// GRANT privileges ON objects TO grantees
    /// ```
    Grant(Grant),
    /// ```sql
    /// GRANT roles TO grantees
    /// ```
    GrantRole(GrantRole),
    /// ```sql
    /// DENY privileges ON object TO grantees
    /// ```
    Deny(DenyStatement),
    /// ```sql
    /// REVOKE privileges ON objects FROM grantees
    /// ```
    Revoke(Revoke),
    /// ```sql
    /// REVOKE roles FROM grantees
    /// ```
    RevokeRole(RevokeRole),
    /// ```sql
    /// ALTER DEFAULT PRIVILEGES
    /// ```
    AlterDefaultPrivileges(AlterDefaultPrivileges),
    /// ```sql
    /// DEALLOCATE [ PREPARE ] { name | ALL }
    /// ```
    ///
    /// Note: this is a PostgreSQL-specific statement.
    Deallocate {
        /// Name to deallocate (or `ALL`).
        name: Ident,
        /// Whether `PREPARE` keyword was present.
        prepare: bool,
    },
    /// Simulate context values for an arbitrary statement.
    ExecuteUsingPolicyContext {
        /// Named simulation values, retained in source order.
        arguments: Vec<FunctionArg>,
        /// Statement evaluated under the simulated context.
        statement: Box<Statement>,
    },
    /// ```sql
    /// An `EXECUTE` statement
    /// ```
    ///
    /// Postgres: <https://www.postgresql.org/docs/current/sql-execute.html>
    /// MSSQL: <https://learn.microsoft.com/en-us/sql/relational-databases/stored-procedures/execute-a-stored-procedure>
    /// BigQuery: <https://cloud.google.com/bigquery/docs/reference/standard-sql/procedural-language#execute_immediate>
    /// Snowflake: <https://docs.snowflake.com/en/sql-reference/sql/execute-immediate>
    Execute {
        /// Optional function/procedure name.
        name: Option<ObjectName>,
        /// Parameter expressions passed to execute.
        parameters: Vec<Expr>,
        /// Whether parentheses were present around `parameters`.
        has_parentheses: bool,
        /// Is this an `EXECUTE IMMEDIATE`.
        immediate: bool,
        /// Identifiers to capture results into.
        into: Vec<Ident>,
        /// `USING` expressions with optional aliases.
        using: Vec<ExprWithAlias>,
        /// Whether the last parameter is the return value of the procedure
        /// MSSQL: <https://learn.microsoft.com/en-us/sql/t-sql/language-elements/execute-transact-sql?view=sql-server-ver17#output>
        output: bool,
        /// Whether to invoke the procedure with the default parameter values
        /// MSSQL: <https://learn.microsoft.com/en-us/sql/t-sql/language-elements/execute-transact-sql?view=sql-server-ver17#default>
        default: bool,
    },
    /// Snowflake `EXECUTE IMMEDIATE FROM <stage-file>`.
    ExecuteImmediateFrom {
        /// Stage reference or quoted relative path.
        location: String,
        /// Template variables supplied by `USING`.
        using: Vec<ExecuteImmediateVariable>,
        /// Whether to return the source without executing it.
        dry_run: Option<bool>,
    },
    /// ```sql
    /// PREPARE name [ ( data_type [, ...] ) ] AS statement
    /// ```
    ///
    /// Note: this is a PostgreSQL-specific statement.
    Prepare {
        /// Name of the prepared statement.
        name: Ident,
        /// Optional data types for parameters.
        data_types: Vec<DataType>,
        /// Statement being prepared.
        statement: Box<Statement>,
    },
    /// ```sql
    /// KILL [CONNECTION | QUERY | MUTATION]
    /// ```
    ///
    /// See <https://clickhouse.com/docs/en/sql-reference/statements/kill/>
    /// See <https://dev.mysql.com/doc/refman/8.0/en/kill.html>
    Kill {
        /// Optional kill modifier (CONNECTION, QUERY, MUTATION).
        modifier: Option<KillType>,
        // processlist_id
        /// The id of the process to kill.
        id: u64,
    },
    /// ```sql
    /// [EXPLAIN | DESC | DESCRIBE] TABLE
    /// ```
    /// Note: this is a MySQL-specific statement. See <https://dev.mysql.com/doc/refman/8.0/en/explain.html>
    ExplainTable {
        /// `EXPLAIN | DESC | DESCRIBE`
        describe_alias: DescribeAlias,
        /// Hive style `FORMATTED | EXTENDED`
        hive_format: Option<HiveDescribeFormat>,
        /// Snowflake and ClickHouse support `DESC|DESCRIBE TABLE <table_name>` syntax
        ///
        /// [Snowflake](https://docs.snowflake.com/en/sql-reference/sql/desc-table.html)
        /// [ClickHouse](https://clickhouse.com/docs/en/sql-reference/statements/describe-table)
        has_table_keyword: bool,
        /// Table name
        #[cfg_attr(feature = "visitor", visit(with = "visit_relation"))]
        table_name: ObjectName,
    },
    /// ```sql
    /// DESC | DESCRIBE <object_type> <object_name>
    /// ```
    /// Snowflake-style DESCRIBE for tables, views, databases, schemas.
    DescribeObject {
        /// `DESC` or `DESCRIBE`
        describe_alias: DescribeAlias,
        /// The object type keyword: TABLE, VIEW, DATABASE, SCHEMA
        object_type: DescribeObjectType,
        /// The object name (may be qualified: db.schema.table)
        #[cfg_attr(feature = "visitor", visit(with = "visit_relation"))]
        object_name: ObjectName,
        /// Optional `TYPE = { COLUMNS | STAGE }` modifier (Snowflake `DESC TABLE`).
        table_type: Option<DescribeTableType>,
    },
    /// ```sql
    /// DESC | DESCRIBE RESULT <query_id>
    /// ```
    /// Snowflake-style `DESCRIBE RESULT '<query_id>'`, returning the column
    /// metadata of a previously executed query's result set. The argument is a
    /// general expression covering a string literal (`'01b...'`) and a function
    /// call (`LAST_QUERY_ID()`).
    DescribeResult {
        /// `DESC` or `DESCRIBE`
        describe_alias: DescribeAlias,
        /// The query-id argument.
        query_id: Box<Expr>,
    },
    /// ```sql
    /// [EXPLAIN | DESC | DESCRIBE]  <statement>
    /// ```
    Explain {
        /// `EXPLAIN | DESC | DESCRIBE`
        describe_alias: DescribeAlias,
        /// Carry out the command and show actual run times and other statistics.
        analyze: bool,
        /// Display additional information regarding the plan.
        verbose: bool,
        /// `EXPLAIN QUERY PLAN`
        /// Display the query plan without running the query.
        ///
        /// [SQLite](https://sqlite.org/lang_explain.html)
        query_plan: bool,
        /// `EXPLAIN ESTIMATE`
        /// [Clickhouse](https://clickhouse.com/docs/en/sql-reference/statements/explain#explain-estimate)
        estimate: bool,
        /// A SQL query that specifies what to explain
        statement: Box<Statement>,
        /// Optional output format of explain
        format: Option<AnalyzeFormatKind>,
        /// Snowflake `EXPLAIN USING { TABULAR | JSON | TEXT }` format name,
        /// carried verbatim (unrecognised names are diagnosed downstream).
        using_format: Option<Ident>,
        /// Postgres style utility options, `(analyze, verbose true)`
        options: Option<Vec<UtilityOption>>,
    },
    /// ```sql
    /// SAVEPOINT
    /// ```
    /// Define a new savepoint within the current transaction
    Savepoint {
        /// Name of the savepoint being defined.
        name: Ident,
    },
    /// ```sql
    /// RELEASE [ SAVEPOINT ] savepoint_name
    /// ```
    ReleaseSavepoint {
        /// Name of the savepoint to release.
        name: Ident,
    },
    /// A `MERGE` statement.
    ///
    /// ```sql
    /// MERGE INTO <target_table> USING <source> ON <join_expr> { matchedClause | notMatchedClause } [ ... ]
    /// ```
    /// [Snowflake](https://docs.snowflake.com/en/sql-reference/sql/merge)
    /// [BigQuery](https://cloud.google.com/bigquery/docs/reference/standard-sql/dml-syntax#merge_statement)
    /// [MSSQL](https://learn.microsoft.com/en-us/sql/t-sql/statements/merge-transact-sql?view=sql-server-ver16)
    Merge(Merge),
    /// ```sql
    /// CACHE [ FLAG ] TABLE <table_name> [ OPTIONS('K1' = 'V1', 'K2' = V2) ] [ AS ] [ <query> ]
    /// ```
    ///
    /// See [Spark SQL docs] for more details.
    ///
    /// [Spark SQL docs]: https://docs.databricks.com/spark/latest/spark-sql/language-manual/sql-ref-syntax-aux-cache-cache-table.html
    Cache {
        /// Table flag
        table_flag: Option<ObjectName>,
        /// Table name
        #[cfg_attr(feature = "visitor", visit(with = "visit_relation"))]
        table_name: ObjectName,
        /// `true` if `AS` keyword was present before the query.
        has_as: bool,
        /// Table confs
        options: Vec<SqlOption>,
        /// Cache table as a Query
        query: Option<Box<Query>>,
    },
    /// ```sql
    /// UNCACHE TABLE [ IF EXISTS ]  <table_name>
    /// ```
    UNCache {
        /// Table name
        #[cfg_attr(feature = "visitor", visit(with = "visit_relation"))]
        table_name: ObjectName,
        /// `true` when `IF EXISTS` was present.
        if_exists: bool,
    },
    /// ```sql
    /// CREATE [ { TEMPORARY | TEMP } ] SEQUENCE [ IF NOT EXISTS ] <sequence_name>
    /// ```
    /// Define a new sequence:
    CreateSequence {
        /// Whether the sequence is temporary.
        temporary: bool,
        /// `OR REPLACE` flag.
        or_replace: bool,
        /// `OR ALTER` flag (Snowflake `CREATE OR ALTER SEQUENCE`).
        or_alter: bool,
        /// `IF NOT EXISTS` flag.
        if_not_exists: bool,
        /// Sequence name.
        name: ObjectName,
        /// Sequence options, in the order they were written.
        sequence_options: Vec<SequenceOptions>,
        /// Optional `CLONE <source>` target (Snowflake
        /// `CREATE SEQUENCE <name> CLONE <source>`).
        clone: Option<ObjectName>,
    },
    /// A `CREATE DOMAIN` statement.
    CreateDomain(CreateDomain),
    /// ```sql
    /// CREATE TYPE <name>
    /// ```
    CreateType {
        /// Type name to create.
        name: ObjectName,
        /// Optional type representation details.
        representation: Option<UserDefinedTypeRepresentation>,
    },
    /// `DESCRIBE TYPE <name>`.
    DescribeType {
        /// Type name.
        name: ObjectName,
    },
    /// ```sql
    /// PRAGMA <schema-name>.<pragma-name> = <pragma-value>
    /// ```
    Pragma {
        /// Pragma name (possibly qualified).
        name: ObjectName,
        /// Optional pragma value.
        value: Option<ValueWithSpan>,
        /// Whether the pragma used `=`.
        is_eq: bool,
    },
    /// ```sql
    /// LOCK [ TABLE ] [ ONLY ] name [ * ] [, ...] [ IN lockmode MODE ] [ NOWAIT ]
    /// ```
    ///
    /// See <https://www.postgresql.org/docs/current/sql-lock.html>
    Lock(Lock),
    /// ```sql
    /// LOCK TABLES <table_name> [READ [LOCAL] | [LOW_PRIORITY] WRITE]
    /// ```
    /// Note: this is a MySQL-specific statement. See <https://dev.mysql.com/doc/refman/8.0/en/lock-tables.html>
    LockTables {
        /// List of tables to lock with modes.
        tables: Vec<LockTable>,
    },
    /// ```sql
    /// UNLOCK TABLES
    /// ```
    /// Note: this is a MySQL-specific statement. See <https://dev.mysql.com/doc/refman/8.0/en/lock-tables.html>
    UnlockTables,
    /// Unloads the result of a query to file
    ///
    /// [Athena](https://docs.aws.amazon.com/athena/latest/ug/unload.html):
    /// ```sql
    /// UNLOAD(statement) TO <destination> [ WITH options ]
    /// ```
    ///
    /// [Redshift](https://docs.aws.amazon.com/redshift/latest/dg/r_UNLOAD.html):
    /// ```sql
    /// UNLOAD('statement') TO <destination> [ OPTIONS ]
    /// ```
    Unload {
        /// Optional query AST to unload.
        query: Option<Box<Query>>,
        /// Optional original query text.
        query_text: Option<String>,
        /// Destination identifier.
        to: Ident,
        /// Optional IAM role/auth information.
        auth: Option<IamRoleKind>,
        /// Additional `WITH` options.
        with: Vec<SqlOption>,
        /// Legacy copy-style options.
        options: Vec<CopyLegacyOption>,
    },
    /// ClickHouse:
    /// ```sql
    /// OPTIMIZE TABLE [db.]name [ON CLUSTER cluster] [PARTITION partition | PARTITION ID 'partition_id'] [FINAL] [DEDUPLICATE [BY expression]]
    /// ```
    /// See ClickHouse <https://clickhouse.com/docs/en/sql-reference/statements/optimize>
    ///
    /// Databricks:
    /// ```sql
    /// OPTIMIZE table_name [WHERE predicate] [ZORDER BY (col_name1 [, ...])]
    /// ```
    /// See Databricks <https://docs.databricks.com/en/sql/language-manual/delta-optimize.html>
    OptimizeTable {
        /// Table name to optimize.
        name: ObjectName,
        /// Whether the `TABLE` keyword was present (ClickHouse uses `OPTIMIZE TABLE`, Databricks uses `OPTIMIZE`).
        has_table_keyword: bool,
        /// Optional cluster identifier.
        /// [ClickHouse](https://clickhouse.com/docs/en/sql-reference/statements/optimize)
        on_cluster: Option<Ident>,
        /// Optional partition spec.
        /// [ClickHouse](https://clickhouse.com/docs/en/sql-reference/statements/optimize)
        partition: Option<Partition>,
        /// Whether `FINAL` was specified.
        /// [ClickHouse](https://clickhouse.com/docs/en/sql-reference/statements/optimize)
        include_final: bool,
        /// Optional deduplication settings.
        /// [ClickHouse](https://clickhouse.com/docs/en/sql-reference/statements/optimize)
        deduplicate: Option<Deduplicate>,
        /// Optional WHERE predicate.
        /// [Databricks](https://docs.databricks.com/en/sql/language-manual/delta-optimize.html)
        predicate: Option<Expr>,
        /// Optional ZORDER BY columns.
        /// [Databricks](https://docs.databricks.com/en/sql/language-manual/delta-optimize.html)
        zorder: Option<Vec<Expr>>,
    },
    /// ```sql
    /// LISTEN
    /// ```
    /// listen for a notification channel
    ///
    /// See Postgres <https://www.postgresql.org/docs/current/sql-listen.html>
    LISTEN {
        /// Notification channel identifier.
        channel: Ident,
    },
    /// ```sql
    /// UNLISTEN
    /// ```
    /// stop listening for a notification
    ///
    /// See Postgres <https://www.postgresql.org/docs/current/sql-unlisten.html>
    UNLISTEN {
        /// Notification channel identifier.
        channel: Ident,
    },
    /// ```sql
    /// DO { code | LANGUAGE lang_name } [ ... ]
    /// ```
    ///
    /// See Postgres <https://www.postgresql.org/docs/current/sql-do.html>
    Do(DoStatement),
    /// ```sql
    /// NOTIFY channel [ , payload ]
    /// ```
    /// send a notification event together with an optional "payload" string to channel
    ///
    /// See Postgres <https://www.postgresql.org/docs/current/sql-notify.html>
    NOTIFY {
        /// Notification channel identifier.
        channel: Ident,
        /// Optional payload string.
        payload: Option<String>,
    },
    /// ```sql
    /// LOAD DATA [LOCAL] INPATH 'filepath' [OVERWRITE] INTO TABLE tablename
    /// [PARTITION (partcol1=val1, partcol2=val2 ...)]
    /// [INPUTFORMAT 'inputformat' SERDE 'serde']
    /// ```
    /// Loading files into tables
    ///
    /// See Hive <https://cwiki.apache.org/confluence/pages/viewpage.action?pageId=27362036#LanguageManualDML-Loadingfilesintotables>
    LoadData {
        /// Whether `LOCAL` is present.
        local: bool,
        /// Input path for files to load.
        inpath: String,
        /// Whether `OVERWRITE` was specified.
        overwrite: bool,
        /// Target table name to load into.
        table_name: ObjectName,
        /// Optional partition specification.
        partitioned: Option<Vec<Expr>>,
        /// Optional table format information.
        table_format: Option<HiveLoadDataFormat>,
    },
    /// ```sql
    /// Rename TABLE tbl_name TO new_tbl_name[, tbl_name2 TO new_tbl_name2] ...
    /// ```
    /// Renames one or more tables
    ///
    /// See Mysql <https://dev.mysql.com/doc/refman/9.1/en/rename-table.html>
    RenameTable(Vec<RenameTable>),
    /// Snowflake `LIST`
    /// See: <https://docs.snowflake.com/en/sql-reference/sql/list>
    List(FileStagingCommand),
    /// Snowflake `PUT`
    /// ```sql
    /// PUT 'file://<path>' <internalStage> [ <option> = <value> ... ]
    /// ```
    /// Options include `PARALLEL`, `AUTO_COMPRESS`, `SOURCE_COMPRESSION`, `OVERWRITE`.
    /// See: <https://docs.snowflake.com/en/sql-reference/sql/put>
    Put {
        /// Local source URI as written in the statement, e.g. `file:///tmp/data.csv`.
        source: String,
        /// Target internal stage (e.g. `@mystage`, `@~`, `@%table`).
        stage: ObjectName,
        /// Trailing options (`PARALLEL=4`, `AUTO_COMPRESS=TRUE`, ...).
        options: KeyValueOptions,
    },
    /// Snowflake `REMOVE`
    /// See: <https://docs.snowflake.com/en/sql-reference/sql/remove>
    Remove(FileStagingCommand),
    /// RaiseError (MSSQL)
    /// RAISERROR ( { msg_id | msg_str | @local_variable }
    /// { , severity , state }
    /// [ , argument [ , ...n ] ] )
    /// [ WITH option [ , ...n ] ]
    /// See <https://learn.microsoft.com/en-us/sql/t-sql/language-elements/raiserror-transact-sql?view=sql-server-ver16>
    RaisError {
        /// Error message expression or identifier.
        message: Box<Expr>,
        /// Severity expression.
        severity: Box<Expr>,
        /// State expression.
        state: Box<Expr>,
        /// Substitution arguments for the message.
        arguments: Vec<Expr>,
        /// Additional `WITH` options for RAISERROR.
        options: Vec<RaisErrorOption>,
    },
    /// A MSSQL `THROW` statement.
    Throw(ThrowStatement),
    /// ```sql
    /// PRINT msg_str | @local_variable | string_expr
    /// ```
    ///
    /// See: <https://learn.microsoft.com/en-us/sql/t-sql/statements/print-transact-sql>
    Print(PrintStatement),
    /// MSSQL `WAITFOR` statement.
    ///
    /// See: <https://learn.microsoft.com/en-us/sql/t-sql/language-elements/waitfor-transact-sql>
    WaitFor(WaitForStatement),
    /// ```sql
    /// RETURN [ expression ]
    /// ```
    ///
    /// See [ReturnStatement]
    Return(ReturnStatement),
    /// Export data statement
    ///
    /// Example:
    /// ```sql
    /// EXPORT DATA OPTIONS(uri='gs://bucket/folder/*', format='PARQUET', overwrite=true) AS
    /// SELECT field1, field2 FROM mydataset.table1 ORDER BY field1 LIMIT 10
    /// ```
    /// [BigQuery](https://cloud.google.com/bigquery/docs/reference/standard-sql/export-statements)
    ExportData(ExportData),
    /// ```sql
    /// CREATE [OR REPLACE] USER <user> [IF NOT EXISTS]
    /// ```
    /// [Snowflake](https://docs.snowflake.com/en/sql-reference/sql/create-user)
    CreateUser(CreateUser),
    /// `CREATE ORGANIZATION USER [ IF NOT EXISTS ] <name> [ <properties> ]`
    CreateOrganizationUser(CreateUser),
    /// `CREATE ORGANIZATION USER GROUP`.
    CreateOrganizationUserGroup {
        /// Only create a group if absent.
        if_not_exists: bool,
        /// Group identifier.
        name: Ident,
        /// Whether the group can receive grants.
        is_grantable: Option<bool>,
    },
    /// `ALTER ORGANIZATION USER GROUP`.
    AlterOrganizationUserGroup {
        /// Missing-object modifier.
        if_exists: bool,
        /// Group identifier.
        name: Ident,
        /// Membership or property change.
        operation: AlterOrganizationUserGroupOperation,
    },
    /// `DROP ORGANIZATION USER GROUP`.
    DropOrganizationUserGroup {
        /// Suppress the missing-object error.
        if_exists: bool,
        /// Group identifier.
        name: Ident,
    },
    /// `ALTER ORGANIZATION USER [ IF EXISTS ] <name> { SET | UNSET } <properties>`
    AlterOrganizationUser(AlterUser),
    /// `DROP ORGANIZATION USER [ IF EXISTS ] <name>`
    DropOrganizationUser {
        /// Suppress the missing-object error.
        if_exists: bool,
        /// Organization user identifier.
        name: Ident,
    },
    /// ```sql
    /// ALTER USER \[ IF EXISTS \] \[ <name> \]
    /// ```
    /// [Snowflake](https://docs.snowflake.com/en/sql-reference/sql/alter-user)
    AlterUser(AlterUser),
    /// Re-sorts rows and reclaims space in either a specified table or all tables in the current database
    ///
    /// ```sql
    /// VACUUM tbl
    /// ```
    /// [Redshift](https://docs.aws.amazon.com/redshift/latest/dg/r_VACUUM_command.html)
    Vacuum(VacuumStatement),
    /// Restore the value of a run-time parameter to the default value.
    ///
    /// ```sql
    /// RESET configuration_parameter;
    /// RESET ALL;
    /// ```
    /// [PostgreSQL](https://www.postgresql.org/docs/current/sql-reset.html)
    Reset(ResetStatement),
    /// Replace the contents of a materialized view.
    ///
    /// ```sql
    /// REFRESH MATERIALIZED VIEW [ CONCURRENTLY ] name [ WITH [ NO ] DATA ]
    /// ```
    /// [PostgreSQL](https://www.postgresql.org/docs/current/sql-refreshmaterializedview.html)
    RefreshMaterializedView(RefreshMaterializedView),
    /// Bare assignment statement inside a Snowflake Scripting `BEGIN...END` block.
    ///
    /// ```sql
    /// result := 'hello';
    /// counter := counter + 1;
    /// ```
    /// [Snowflake](https://docs.snowflake.com/en/developer-guide/snowflake-scripting/variables)
    Assignment {
        /// Variable name being assigned.
        target: Ident,
        /// Expression being assigned.
        value: Expr,
    },
    /// `LET` declaration/assignment statement inside a Snowflake Scripting `BEGIN...END` block.
    ///
    /// ```sql
    /// LET x := 42;
    /// LET name VARCHAR := 'hello';
    /// ```
    /// [Snowflake](https://docs.snowflake.com/en/developer-guide/snowflake-scripting/variables)
    Let {
        /// Variable name being declared and assigned.
        name: Ident,
        /// Optional data type for the variable.
        data_type: Option<DataType>,
        /// Assignment expression.
        value: Expr,
    },
    /// Bare `NULL` no-op statement inside a Snowflake Scripting `BEGIN...END` block.
    ///
    /// ```sql
    /// NULL;
    /// ```
    /// Snowflake scripting (and PL/pgSQL) accept a bare `NULL;` as a no-op
    /// statement — idiomatic inside empty handler bodies and stubbed
    /// branches.
    /// [Snowflake](https://docs.snowflake.com/en/developer-guide/snowflake-scripting/snowflake-scripting)
    Null,
    /// A `PUT` / `GET` file-transfer statement appearing inside a Snowflake
    /// Scripting block (procedure / anonymous-block body).
    ///
    /// ```sql
    /// PUT file:///tmp/x.csv @my_stage AUTO_COMPRESS = FALSE;
    /// GET @my_stage file:///tmp/dir;
    /// ```
    ///
    /// Snowflake recognises these inside a body only so the block parses; it
    /// rejects executing them ("Unsupported statement type 'PUT_FILES'"). The
    /// operands are not modelled — an unquoted `file://` path triggers the `//`
    /// single-line-comment lexer rule, so the tail is not tokenizable — only
    /// the `get` discriminant is kept. `get = true` for `GET`.
    PutGetFiles {
        /// `true` for `GET`, `false` for `PUT`.
        get: bool,
    },
    /// A bare function-call statement inside a Snowflake Scripting body, e.g.
    ///
    /// ```sql
    /// SYSTEM$LOG_INFO('hello');
    /// my_udf(1, 2);
    /// ```
    ///
    /// Snowflake Scripting accepts an unquoted `identifier(args)` in statement
    /// position; it parses here and resolves the callee at execution. This is
    /// distinct from [`Statement::Call`] (spelled with the `CALL` keyword) so a
    /// consumer can tell a bare call apart from an explicit `CALL`.
    BareCall(Function),
}

impl From<Analyze> for Statement {
    fn from(analyze: Analyze) -> Self {
        Statement::Analyze(analyze)
    }
}

impl From<ddl::Truncate> for Statement {
    fn from(truncate: ddl::Truncate) -> Self {
        Statement::Truncate(truncate)
    }
}

impl From<Lock> for Statement {
    fn from(lock: Lock) -> Self {
        Statement::Lock(lock)
    }
}

impl From<ddl::Msck> for Statement {
    fn from(msck: ddl::Msck) -> Self {
        Statement::Msck(msck)
    }
}

/// ```sql
/// {COPY | REVOKE} CURRENT GRANTS
/// ```
///
/// - [Snowflake](https://docs.snowflake.com/en/sql-reference/sql/grant-ownership#optional-parameters)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CurrentGrantsKind {
    /// `COPY CURRENT GRANTS` (copy current grants to target).
    CopyCurrentGrants,
    /// `REVOKE CURRENT GRANTS` (revoke current grants from target).
    RevokeCurrentGrants,
}

impl fmt::Display for CurrentGrantsKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CurrentGrantsKind::CopyCurrentGrants => write!(f, "COPY CURRENT GRANTS"),
            CurrentGrantsKind::RevokeCurrentGrants => write!(f, "REVOKE CURRENT GRANTS"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// `RAISERROR` options
/// See <https://learn.microsoft.com/en-us/sql/t-sql/language-elements/raiserror-transact-sql?view=sql-server-ver16#options>
pub enum RaisErrorOption {
    /// Log the error.
    Log,
    /// Do not wait for completion.
    NoWait,
    /// Set the error state.
    SetError,
}

impl fmt::Display for RaisErrorOption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            RaisErrorOption::Log => write!(f, "LOG"),
            RaisErrorOption::NoWait => write!(f, "NOWAIT"),
            RaisErrorOption::SetError => write!(f, "SETERROR"),
        }
    }
}

fn display_notification_queues(
    f: &mut fmt::Formatter,
    queues: Option<&[KeyValueOptions]>,
) -> fmt::Result {
    if let Some(queues) = queues {
        write!(f, " QUEUES=(")?;
        for (index, queue) in queues.iter().enumerate() {
            if index > 0 {
                write!(f, ", ")?;
            }
            write!(f, "({queue})")?;
        }
        write!(f, ")")?;
    }
    Ok(())
}

impl fmt::Display for Statement {
    /// Formats a SQL statement with support for pretty printing.
    ///
    /// When using the alternate flag (`{:#}`), the statement will be formatted with proper
    /// indentation and line breaks. For example:
    ///
    /// ```
    /// # use sqlparser::dialect::GenericDialect;
    /// # use sqlparser::parser::Parser;
    /// let sql = "SELECT a, b FROM table_1";
    /// let ast = Parser::parse_sql(&GenericDialect, sql).unwrap();
    ///
    /// // Regular formatting
    /// assert_eq!(format!("{}", ast[0]), "SELECT a, b FROM table_1");
    ///
    /// // Pretty printing
    /// assert_eq!(format!("{:#}", ast[0]),
    /// r#"SELECT
    ///   a,
    ///   b
    /// FROM
    ///   table_1"#);
    /// ```
    #[expect(
        clippy::cognitive_complexity,
        reason = "splitting this match would need a struct for each `Statement` variant"
    )]
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Statement::Flush {
                object_type,
                location,
                channel,
                read_lock,
                export,
                tables,
            } => {
                write!(f, "FLUSH")?;
                if let Some(location) = location {
                    f.write_str(" ")?;
                    location.fmt(f)?;
                }
                write!(f, " {object_type}")?;

                if let Some(channel) = channel {
                    write!(f, " FOR CHANNEL {channel}")?;
                }

                write!(
                    f,
                    "{tables}{read}{export}",
                    tables = if !tables.is_empty() {
                        format!(" {}", display_comma_separated(tables))
                    } else {
                        String::new()
                    },
                    export = if *export { " FOR EXPORT" } else { "" },
                    read = if *read_lock { " WITH READ LOCK" } else { "" }
                )
            }
            Statement::Kill { modifier, id } => {
                write!(f, "KILL ")?;

                if let Some(m) = modifier {
                    write!(f, "{m} ")?;
                }

                write!(f, "{id}")
            }
            Statement::ExplainTable {
                describe_alias,
                hive_format,
                has_table_keyword,
                table_name,
            } => {
                write!(f, "{describe_alias} ")?;

                if let Some(format) = hive_format {
                    write!(f, "{format} ")?;
                }
                if *has_table_keyword {
                    write!(f, "TABLE ")?;
                }

                write!(f, "{table_name}")
            }
            Statement::DescribeObject {
                describe_alias,
                object_type,
                object_name,
                table_type,
            } => {
                write!(f, "{describe_alias} {object_type} {object_name}")?;
                if let Some(table_type) = table_type {
                    write!(f, " TYPE = {table_type}")?;
                }
                Ok(())
            }
            Statement::DescribeResult {
                describe_alias,
                query_id,
            } => {
                write!(f, "{describe_alias} RESULT {query_id}")
            }
            Statement::Explain {
                describe_alias,
                verbose,
                analyze,
                query_plan,
                estimate,
                statement,
                format,
                using_format,
                options,
            } => {
                write!(f, "{describe_alias} ")?;

                if *query_plan {
                    write!(f, "QUERY PLAN ")?;
                }
                if *analyze {
                    write!(f, "ANALYZE ")?;
                }
                if *estimate {
                    write!(f, "ESTIMATE ")?;
                }

                if *verbose {
                    write!(f, "VERBOSE ")?;
                }

                if let Some(format) = format {
                    write!(f, "{format} ")?;
                }

                if let Some(using_format) = using_format {
                    write!(f, "USING {using_format} ")?;
                }

                if let Some(options) = options {
                    write!(f, "({}) ", display_comma_separated(options))?;
                }

                write!(f, "{statement}")
            }
            Statement::Query(s) => s.fmt(f),
            Statement::Declare { stmts, separator } => {
                let sep = match separator {
                    DeclareSeparator::Comma => ", ",
                    DeclareSeparator::Semicolon => "; ",
                };
                write!(f, "DECLARE {}", display_separated(stmts, sep))
            }
            Statement::Fetch {
                name,
                direction,
                position,
                into,
            } => {
                write!(f, "FETCH {direction} {position} {name}")?;

                if let Some(into) = into {
                    write!(f, " INTO {into}")?;
                }

                Ok(())
            }
            Statement::FetchInto { cursor, into } => {
                write!(f, "FETCH {cursor} INTO {}", display_comma_separated(into))
            }
            Statement::CallInto { function, into } => {
                write!(f, "CALL {function} INTO {}", display_comma_separated(into))
            }
            Statement::AlterProcedure(alter_procedure) => write!(f, "{alter_procedure}"),
            Statement::WithProcedure {
                name,
                params,
                returns,
                language,
                execute_as,
                body,
                call,
            } => {
                write!(f, "WITH {name} AS PROCEDURE")?;
                if let Some(p) = params {
                    write!(f, " ({})", display_comma_separated(p))?;
                }
                if let Some(ret) = returns {
                    write!(f, " RETURNS {ret}")?;
                }
                if let Some(language) = language {
                    write!(f, " LANGUAGE {language}")?;
                }
                if let Some(execute_as) = execute_as {
                    write!(f, " EXECUTE AS {execute_as}")?;
                }
                write!(f, " AS {body} {call}")
            }
            Statement::Directory {
                overwrite,
                local,
                path,
                file_format,
                source,
            } => {
                write!(
                    f,
                    "INSERT{overwrite}{local} DIRECTORY '{path}'",
                    overwrite = if *overwrite { " OVERWRITE" } else { "" },
                    local = if *local { " LOCAL" } else { "" },
                    path = path
                )?;
                if let Some(ref ff) = file_format {
                    write!(f, " STORED AS {ff}")?
                }
                write!(f, " {source}")
            }
            Statement::Msck(msck) => msck.fmt(f),
            Statement::Truncate(truncate) => truncate.fmt(f),
            Statement::Case(stmt) => {
                write!(f, "{stmt}")
            }
            Statement::If(stmt) => {
                write!(f, "{stmt}")
            }
            Statement::While(stmt) => {
                write!(f, "{stmt}")
            }
            Statement::For(stmt) => {
                write!(f, "{stmt}")
            }
            Statement::Loop(stmt) => {
                write!(f, "{stmt}")
            }
            Statement::Repeat(stmt) => {
                write!(f, "{stmt}")
            }
            Statement::LoopControl(stmt) => {
                write!(f, "{stmt}")
            }
            Statement::Raise(stmt) => {
                write!(f, "{stmt}")
            }
            Statement::AttachDatabase {
                schema_name,
                database_file_name,
                database,
            } => {
                let keyword = if *database { "DATABASE " } else { "" };
                write!(f, "ATTACH {keyword}{database_file_name} AS {schema_name}")
            }
            Statement::AttachDuckDBDatabase {
                if_not_exists,
                database,
                database_path,
                database_alias,
                attach_options,
            } => {
                write!(
                    f,
                    "ATTACH{database}{if_not_exists} {database_path}",
                    database = if *database { " DATABASE" } else { "" },
                    if_not_exists = if *if_not_exists { " IF NOT EXISTS" } else { "" },
                )?;
                if let Some(alias) = database_alias {
                    write!(f, " AS {alias}")?;
                }
                if !attach_options.is_empty() {
                    write!(f, " ({})", display_comma_separated(attach_options))?;
                }
                Ok(())
            }
            Statement::DetachDuckDBDatabase {
                if_exists,
                database,
                database_alias,
            } => {
                write!(
                    f,
                    "DETACH{database}{if_exists} {database_alias}",
                    database = if *database { " DATABASE" } else { "" },
                    if_exists = if *if_exists { " IF EXISTS" } else { "" },
                )?;
                Ok(())
            }
            Statement::Analyze(analyze) => analyze.fmt(f),
            Statement::Insert(insert) => insert.fmt(f),
            Statement::Install {
                extension_name: name,
            } => write!(f, "INSTALL {name}"),

            Statement::Load {
                extension_name: name,
            } => write!(f, "LOAD {name}"),

            Statement::Call(function) => write!(f, "CALL {function}"),

            Statement::Copy {
                source,
                to,
                target,
                options,
                legacy_options,
                payload,
            } => {
                write!(f, "COPY")?;
                match source {
                    CopySource::Query(query) => write!(f, " ({query})")?,
                    CopySource::Table {
                        table_name,
                        columns,
                    } => {
                        write!(f, " {table_name}")?;
                        if !columns.is_empty() {
                            write!(f, " ({})", display_comma_separated(columns))?;
                        }
                    }
                }
                write!(f, " {} {}", if *to { "TO" } else { "FROM" }, target)?;
                if !options.is_empty() {
                    write!(f, " ({})", display_comma_separated(options))?;
                }
                if !legacy_options.is_empty() {
                    write!(f, " {}", display_separated(legacy_options, " "))?;
                }
                if let Some(payload) = payload {
                    // The payload starts on the line after the command and ends
                    // at the `\.` terminator line, which is only written when
                    // present in the source.
                    writeln!(f, ";")?;
                    write!(f, "{}", payload.data)?;
                    if payload.terminated {
                        write!(f, "\\.")?;
                    }
                }
                Ok(())
            }
            Statement::Update(update) => update.fmt(f),
            Statement::Delete(delete) => delete.fmt(f),
            Statement::Open(open) => open.fmt(f),
            Statement::Close { cursor } => {
                write!(f, "CLOSE {cursor}")?;

                Ok(())
            }
            Statement::CreateApplicationPackage { name, if_not_exists, options, with_tags, or_alter, transient, temporary, scoped, global, volatile, multiset, view_params } => {
                write!(f, "CREATE ")?;
                if *or_alter { write!(f, "OR ALTER ")?; }
                if let Some(multiset) = multiset { write!(f, "{} ", if *multiset { "MULTISET" } else { "SET" })?; }
                if let Some(global) = global { write!(f, "{} ", if *global { "GLOBAL" } else { "LOCAL" })?; }
                if *transient { write!(f, "TRANSIENT ")?; }
                if *scoped { write!(f, "SCOPED ")?; }
                if *temporary { write!(f, "TEMPORARY ")?; }
                if *volatile { write!(f, "VOLATILE ")?; }
                if let Some(params) = view_params { write!(f, "{params}")?; }
                write!(f, "APPLICATION PACKAGE {}{name}", if *if_not_exists { "IF NOT EXISTS " } else { "" })?;
                for option in options {
                    write!(f, " {option}")?;
                }
                if !with_tags.is_empty() {
                    write!(f, " WITH TAG ({})", display_comma_separated(with_tags))?;
                }
                Ok(())
            }
            Statement::CreateApplication { name, source, from_listing, location, version, patch, release_channel, debug_mode, comment, authorization, with_tags, background_install, feature_policy } => {
                write!(f, "CREATE APPLICATION {name} FROM {} {source}", if *from_listing { "LISTING" } else { "APPLICATION PACKAGE" })?;
                if let Some(location) = location { write!(f, " USING {}", Value::SingleQuotedString(location.clone()))?; }
                if let Some(version) = version { write!(f, " USING VERSION {version}")?; }
                if let Some(patch) = patch { write!(f, " PATCH {patch}")?; }
                if let Some(channel) = release_channel { write!(f, " USING RELEASE CHANNEL {channel}")?; }
                if let Some(debug_mode) = debug_mode { write!(f, " DEBUG_MODE = {debug_mode}")?; }
                if let Some(comment) = comment { write!(f, " COMMENT = {}", Value::SingleQuotedString(comment.clone()))?; }
                if *from_listing && !with_tags.is_empty() { write!(f, " WITH TAG ({})", display_comma_separated(with_tags))?; }
                if let Some(background_install) = background_install { write!(f, " BACKGROUND_INSTALL = {background_install}")?; }
                for option in authorization { write!(f, " {option}")?; }
                if !*from_listing && !with_tags.is_empty() { write!(f, " WITH TAG ({})", display_comma_separated(with_tags))?; }
                if let Some(feature_policy) = feature_policy { write!(f, " WITH FEATURE POLICY {feature_policy}")?; }
                Ok(())
            }
            Statement::DropApplication { name, if_exists, cascade } => {
                write!(f, "DROP APPLICATION {}{name}{}", if *if_exists { "IF EXISTS " } else { "" }, if *cascade { " CASCADE" } else { "" })
            }
            Statement::DropApplicationPackage { name, if_exists } => {
                write!(f, "DROP APPLICATION PACKAGE {}{name}", if *if_exists { "IF EXISTS " } else { "" })
            }
            Statement::DescribeApplicationPackage { name } => write!(f, "DESCRIBE APPLICATION PACKAGE {name}"),
            Statement::ShowApplicationPackages { show_options } => write!(f, "SHOW APPLICATION PACKAGES{show_options}"),
            Statement::AlterApplicationPackageAccounts { name, channel, operation, accounts } => {
                write!(f, "ALTER APPLICATION PACKAGE {name} MODIFY RELEASE CHANNEL {channel} {operation} ACCOUNTS = ({})", display_comma_separated(accounts))
            }
            Statement::AlterApplicationPackageVersion { name, operation, channel, version, patch, label, source, for_version } => {
                write!(f, "ALTER APPLICATION PACKAGE {name} ")?;
                if let Some(channel) = channel { write!(f, "MODIFY RELEASE CHANNEL {channel} ")?; }
                write!(f, "{operation}")?;
                if matches!(operation.value.as_str(), "BUILD" | "COMMIT" | "ABORT LIVE VERSION" | "ADD LIVE VERSION") {
                    return Ok(());
                }
                if operation.value == "ADD VERSION FROM" {
                    if let Some(source) = source { write!(f, " '{}'", value::escape_single_quote_string(source))?; }
                    return Ok(());
                }
                if operation.value == "SET DEFAULT RELEASE DIRECTIVE" {
                    if let Some(version) = version { write!(f, " VERSION = {version}")?; }
                    if let Some(patch) = patch { write!(f, " PATCH = {patch}")?; }
                    return Ok(());
                }
                if operation.value == "ADD PATCH" {
                    if let Some(patch) = patch { write!(f, " {patch}")?; }
                    if *for_version { write!(f, " FOR VERSION")?; }
                    if let Some(version) = version { write!(f, " {version}")?; }
                } else {
                    write!(f, " VERSION")?;
                    if let Some(version) = version { write!(f, " {version}")?; }
                }
                if let Some(source) = source { write!(f, " USING '{}'", value::escape_single_quote_string(source))?; }
                if let Some(label) = label { write!(f, " LABEL = '{}'", value::escape_single_quote_string(label))?; }
                Ok(())
            }
            Statement::AlterApplicationPackageReleaseDirective { name, channel, operation, directive, scheduling, accounts, account_operation, force, version, patch } => {
                write!(f, "ALTER APPLICATION PACKAGE {name} ")?;
                if let Some(channel) = channel { write!(f, "MODIFY RELEASE CHANNEL {channel} ")?; }
                if operation.value == "SET DEFAULT RELEASE DIRECTIVE" {
                    write!(f, "{operation}")?;
                } else {
                    write!(f, "{operation} RELEASE DIRECTIVE {directive}")?;
                }
                if let Some(operation) = account_operation { write!(f, " {operation}")?; }
                if let Some(accounts) = accounts { write!(f, " ACCOUNTS = ({})", display_comma_separated(accounts))?; }
                if let Some(version) = version { write!(f, " VERSION = {version}")?; }
                if let Some(patch) = patch { write!(f, " PATCH = {patch}")?; }
                for option in scheduling { write!(f, " {option}")?; }
                if *force { write!(f, " FORCE")?; }
                Ok(())
            }
            Statement::ShowApplicationPackageVersions { kind, channel, show_options } => {
                write!(f, "SHOW {kind}{show_options}")?;
                if let Some(channel) = channel { write!(f, " FOR RELEASE CHANNEL {channel}")?; }
                Ok(())
            }
            Statement::ShowApplicationPackageSharedContent { name, version, patch, .. } => {
                write!(f, "SHOW SHARED CONTENT IN APPLICATION PACKAGE {name}")?;
                if let Some(version) = version { write!(f, " FOR VERSION {version}")?; }
                if let Some(patch) = patch { write!(f, " PATCH {patch}")?; }
                Ok(())
            }
            Statement::CreateDatabase {
                db_name,
                if_not_exists,
                location,
                managed_location,
                or_replace,
                transient,
                clone,
                clone_version,
                ignore_insufficient_retention,
                ignore_hybrid_tables,
                include_internal_stages,
                data_retention_time_in_days,
                max_data_extension_time_in_days,
                external_volume,
                catalog,
                replace_invalid_characters,
                default_ddl_collation,
                storage_serialization_policy,
                comment,
                default_charset,
                default_collation,
                catalog_sync,
                catalog_sync_namespace_mode,
                catalog_sync_namespace_flatten_delimiter,
                with_tags,
                with_contacts,
                from_share,
                from_listing,
                replica_of,
                linked_catalog,
                catalog_case_sensitivity,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}{transient}DATABASE {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    transient = if *transient { "TRANSIENT " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                    name = db_name,
                )?;

                if let Some(l) = location {
                    write!(f, " LOCATION '{l}'")?;
                }
                if let Some(ml) = managed_location {
                    write!(f, " MANAGEDLOCATION '{ml}'")?;
                }
                if let Some(clone) = clone {
                    write!(f, " CLONE {clone}")?;
                }
                if let Some(version) = clone_version {
                    write!(f, " {version}")?;
                }
                if *ignore_insufficient_retention {
                    write!(f, " IGNORE TABLES WITH INSUFFICIENT DATA RETENTION")?;
                }
                if *ignore_hybrid_tables {
                    write!(f, " IGNORE HYBRID TABLES")?;
                }
                if *include_internal_stages {
                    write!(f, " INCLUDE INTERNAL STAGES")?;
                }
                if let Some(share) = from_share {
                    write!(f, " FROM SHARE {share}")?;
                }
                if let Some(options) = linked_catalog {
                    write!(f, " LINKED_CATALOG = ({})", display_comma_separated(options))?;
                }
                if let Some(sensitivity) = catalog_case_sensitivity {
                    write!(f, " CATALOG_CASE_SENSITIVITY = {sensitivity}")?;
                }
                if let Some(listing) = from_listing {
                    write!(
                        f,
                        " FROM LISTING '{}'",
                        value::escape_single_quote_string(listing)
                    )?;
                }
                if let Some(DatabaseReplica { source, retention }) = replica_of {
                    write!(f, " AS REPLICA OF {source}")?;
                    if let Some(retention) = retention {
                        write!(f, " DATA_RETENTION_TIME_IN_DAYS = {retention}")?;
                    }
                }

                if let Some(value) = data_retention_time_in_days {
                    write!(f, " DATA_RETENTION_TIME_IN_DAYS = {value}")?;
                }

                if let Some(value) = max_data_extension_time_in_days {
                    write!(f, " MAX_DATA_EXTENSION_TIME_IN_DAYS = {value}")?;
                }

                if let Some(vol) = external_volume {
                    write!(f, " EXTERNAL_VOLUME = '{vol}'")?;
                }

                if let Some(cat) = catalog {
                    write!(f, " CATALOG = '{cat}'")?;
                }

                if let Some(true) = replace_invalid_characters {
                    write!(f, " REPLACE_INVALID_CHARACTERS = TRUE")?;
                } else if let Some(false) = replace_invalid_characters {
                    write!(f, " REPLACE_INVALID_CHARACTERS = FALSE")?;
                }

                if let Some(collation) = default_ddl_collation {
                    write!(f, " DEFAULT_DDL_COLLATION = '{collation}'")?;
                }

                if let Some(policy) = storage_serialization_policy {
                    write!(f, " STORAGE_SERIALIZATION_POLICY = {policy}")?;
                }

                if let Some(comment) = comment {
                    write!(f, " COMMENT = '{comment}'")?;
                }

                if let Some(charset) = default_charset {
                    write!(f, " DEFAULT CHARACTER SET {charset}")?;
                }

                if let Some(collation) = default_collation {
                    write!(f, " DEFAULT COLLATE {collation}")?;
                }

                if let Some(sync) = catalog_sync {
                    write!(f, " CATALOG_SYNC = '{sync}'")?;
                }

                if let Some(mode) = catalog_sync_namespace_mode {
                    write!(f, " CATALOG_SYNC_NAMESPACE_MODE = {mode}")?;
                }

                if let Some(delim) = catalog_sync_namespace_flatten_delimiter {
                    write!(f, " CATALOG_SYNC_NAMESPACE_FLATTEN_DELIMITER = '{delim}'")?;
                }

                if let Some(tags) = with_tags {
                    write!(f, " WITH TAG ({})", display_comma_separated(tags))?;
                }

                if let Some(contacts) = with_contacts {
                    write!(f, " WITH CONTACT ({})", display_comma_separated(contacts))?;
                }
                Ok(())
            }
            Statement::CreateFunction(create_function) => create_function.fmt(f),
            Statement::CreateDomain(create_domain) => create_domain.fmt(f),
            Statement::CreateTrigger(create_trigger) => create_trigger.fmt(f),
            Statement::DropTrigger(drop_trigger) => drop_trigger.fmt(f),
            Statement::CreateProcedure {
                name,
                or_alter,
                or_replace,
                temporary,
                secure,
                params,
                copy_grants,
                returns,
                return_not_null,
                language,
                called_on_null,
                behavior,
                execute_as,
                logging_parameters,
                body,
            } => {
                let modifier = if *or_alter {
                    "OR ALTER "
                } else if *or_replace {
                    "OR REPLACE "
                } else {
                    ""
                };
                let temporary = if *temporary { "TEMPORARY " } else { "" };
                let secure = if *secure { "SECURE " } else { "" };
                write!(f, "CREATE {modifier}{temporary}{secure}PROCEDURE {name}")?;

                if let Some(p) = params {
                    write!(f, " ({})", display_comma_separated(p))?;
                }

                if *copy_grants {
                    write!(f, " COPY GRANTS")?;
                }

                if let Some(ret) = returns {
                    write!(f, " RETURNS {ret}")?;
                    if *return_not_null {
                        write!(f, " NOT NULL")?;
                    }
                }

                if let Some(language) = language {
                    write!(f, " LANGUAGE {language}")?;
                }

                if let Some(called_on_null) = called_on_null {
                    write!(f, " {called_on_null}")?;
                }

                if let Some(behavior) = behavior {
                    write!(f, " {behavior}")?;
                }

                for parameter in logging_parameters {
                    write!(f, " {parameter}")?;
                }
                if let Some(execute_as) = execute_as {
                    write!(f, " EXECUTE AS {execute_as}")?;
                }

                match body {
                    CreateProcedureBody::As(body) => write!(f, " AS {body}"),
                    CreateProcedureBody::AsString { body, link_symbol } => {
                        write!(f, " AS {body}")?;
                        if let Some(link_symbol) = link_symbol {
                            write!(f, ", {link_symbol}")?;
                        }
                        Ok(())
                    }
                    CreateProcedureBody::BeginAtomic(BeginEndStatements { statements, .. }) => {
                        format_begin_atomic(f, statements)
                    }
                }
            }
            Statement::CreateMacro {
                or_replace,
                temporary,
                name,
                args,
                definition,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}{temp}MACRO {name}",
                    temp = if *temporary { "TEMPORARY " } else { "" },
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                )?;
                write!(
                    f,
                    "({})",
                    display_comma_separated(args.as_deref().unwrap_or(&[]))
                )?;
                match definition {
                    MacroDefinition::Expr(expr) => write!(f, " AS {expr}")?,
                    MacroDefinition::Table(query) => write!(f, " AS TABLE {query}")?,
                }
                Ok(())
            }
            Statement::CreateView(create_view) => create_view.fmt(f),
            Statement::CreateTable(create_table) => create_table.fmt(f),
            Statement::LoadData {
                local,
                inpath,
                overwrite,
                table_name,
                partitioned,
                table_format,
            } => {
                write!(
                    f,
                    "LOAD DATA {local}INPATH '{inpath}' {overwrite}INTO TABLE {table_name}",
                    local = if *local { "LOCAL " } else { "" },
                    inpath = inpath,
                    overwrite = if *overwrite { "OVERWRITE " } else { "" },
                    table_name = table_name,
                )?;
                if let Some(ref parts) = &partitioned {
                    if !parts.is_empty() {
                        write!(f, " PARTITION ({})", display_comma_separated(parts))?;
                    }
                }
                if let Some(HiveLoadDataFormat {
                    serde,
                    input_format,
                }) = &table_format
                {
                    write!(f, " INPUTFORMAT {input_format} SERDE {serde}")?;
                }
                Ok(())
            }
            Statement::CreateVirtualTable {
                name,
                if_not_exists,
                module_name,
                module_args,
            } => {
                write!(
                    f,
                    "CREATE VIRTUAL TABLE {if_not_exists}{name} USING {module_name}",
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                    name = name,
                    module_name = module_name
                )?;
                if !module_args.is_empty() {
                    write!(f, " ({})", display_comma_separated(module_args))?;
                }
                Ok(())
            }
            Statement::CreateIndex(create_index) => create_index.fmt(f),
            Statement::CreateExtension(create_extension) => write!(f, "{create_extension}"),
            Statement::CreateCollation(create_collation) => write!(f, "{create_collation}"),
            Statement::DropExtension(drop_extension) => write!(f, "{drop_extension}"),
            Statement::DropOperator(drop_operator) => write!(f, "{drop_operator}"),
            Statement::DropOperatorFamily(drop_operator_family) => {
                write!(f, "{drop_operator_family}")
            }
            Statement::DropOperatorClass(drop_operator_class) => {
                write!(f, "{drop_operator_class}")
            }
            Statement::CreateRole(create_role) => write!(f, "{create_role}"),
            Statement::CreateDatabaseRole {
                or_replace,
                or_alter,
                if_not_exists,
                name,
                comment,
                clone,
                ..
            } => {
                write!(
                    f,
                    "CREATE {create_option}DATABASE ROLE {if_not_exists}{name}",
                    create_option = if *or_replace { "OR REPLACE " } else if *or_alter { "OR ALTER " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if let Some(clone) = clone {
                    write!(f, " CLONE {clone}")?;
                }
                if let Some(comment) = comment {
                    write!(
                        f,
                        " COMMENT = '{}'",
                        value::escape_single_quote_string(comment)
                    )?;
                }
                Ok(())
            }
            Statement::CreateApplicationRole {
                or_replace,
                or_alter,
                if_not_exists,
                name,
                comment,
            } => {
                write!(f, "CREATE {}APPLICATION ROLE {}{name}",
                    if *or_replace { "OR REPLACE " } else if *or_alter { "OR ALTER " } else { "" },
                    if *if_not_exists { "IF NOT EXISTS " } else { "" })?;
                if let Some(comment) = comment {
                    write!(f, " COMMENT = '{}'", value::escape_single_quote_string(comment))?;
                }
                Ok(())
            }
            Statement::CreateSecret {
                or_replace,
                temporary,
                if_not_exists,
                name,
                storage_specifier,
                secret_type,
                options,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                )?;
                if let Some(t) = temporary {
                    write!(f, "{}", if *t { "TEMPORARY " } else { "PERSISTENT " })?;
                }
                write!(
                    f,
                    "SECRET {if_not_exists}",
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if let Some(n) = name {
                    write!(f, "{n} ")?;
                };
                if let Some(s) = storage_specifier {
                    write!(f, "IN {s} ")?;
                }
                write!(f, "( TYPE {secret_type}",)?;
                if !options.is_empty() {
                    write!(f, ", {o}", o = display_comma_separated(options))?;
                }
                write!(f, " )")?;
                Ok(())
            }
            Statement::CreateServer(stmt) => {
                write!(f, "{stmt}")
            }
            Statement::CreateForeignTable(stmt) => write!(f, "{stmt}"),
            Statement::CreateForeignDataWrapper(stmt) => write!(f, "{stmt}"),
            Statement::CreateUserMapping(stmt) => write!(f, "{stmt}"),
            Statement::CreatePolicy(policy) => write!(f, "{policy}"),
            Statement::CreateRule(rule) => write!(f, "{rule}"),
            Statement::CreateConnector(create_connector) => create_connector.fmt(f),
            Statement::CreateOperator(create_operator) => create_operator.fmt(f),
            Statement::CreateOperatorFamily(create_operator_family) => {
                create_operator_family.fmt(f)
            }
            Statement::CreateOperatorClass(create_operator_class) => create_operator_class.fmt(f),
            Statement::CreateAggregate(create_aggregate) => create_aggregate.fmt(f),
            Statement::CreateTextSearch(create_text_search) => create_text_search.fmt(f),
            Statement::AlterTable(alter_table) => write!(f, "{alter_table}"),
            Statement::AlterIndex { name, operation } => {
                write!(f, "ALTER INDEX {name} {operation}")
            }
            Statement::AlterView(alter_view) => write!(f, "{alter_view}"),
            Statement::AlterViewColumn {
                name,
                column_name,
                op,
            } => {
                write!(f, "ALTER VIEW {name} ALTER COLUMN {column_name} {op}")
            }
            Statement::AlterFunction(alter_function) => write!(f, "{alter_function}"),
            Statement::AlterType(AlterType {
                if_exists,
                name,
                operation,
            }) => {
                write!(f, "ALTER TYPE ")?;
                if *if_exists {
                    write!(f, "IF EXISTS ")?;
                }
                write!(f, "{name} {operation}")
            }
            Statement::AlterCollation(alter_collation) => write!(f, "{alter_collation}"),
            Statement::AlterExtension(alter_extension) => write!(f, "{alter_extension}"),
            Statement::AlterDatabase(alter_database) => write!(f, "{alter_database}"),
            Statement::AlterOperator(alter_operator) => write!(f, "{alter_operator}"),
            Statement::AlterOperatorFamily(alter_operator_family) => {
                write!(f, "{alter_operator_family}")
            }
            Statement::AlterOperatorClass(alter_operator_class) => {
                write!(f, "{alter_operator_class}")
            }
            Statement::AlterTextSearch(alter_text_search) => write!(f, "{alter_text_search}"),
            Statement::AlterRole { name, operation } => {
                write!(f, "ALTER ROLE {name} {operation}")
            }
            Statement::AlterDatabaseRole {
                if_exists,
                name,
                operation,
            } => {
                write!(
                    f,
                    "ALTER DATABASE ROLE {if_exists}{name} {operation}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::AlterApplicationRole { if_exists, name, operation } => {
                write!(f, "ALTER APPLICATION ROLE {}{name} {operation}",
                    if *if_exists { "IF EXISTS " } else { "" })
            }
            Statement::AlterPolicy(alter_policy) => write!(f, "{alter_policy}"),
            Statement::AlterTrigger(alter_trigger) => write!(f, "{alter_trigger}"),
            Statement::AlterConnector {
                name,
                properties,
                url,
                owner,
            } => {
                write!(f, "ALTER CONNECTOR {name}")?;
                if let Some(properties) = properties {
                    write!(
                        f,
                        " SET DCPROPERTIES({})",
                        display_comma_separated(properties)
                    )?;
                }
                if let Some(url) = url {
                    write!(f, " SET URL '{url}'")?;
                }
                if let Some(owner) = owner {
                    write!(f, " SET OWNER {owner}")?;
                }
                Ok(())
            }
            Statement::AlterSession {
                set,
                session_params,
            } => {
                write!(
                    f,
                    "ALTER SESSION {set}",
                    set = if *set { "SET" } else { "UNSET" }
                )?;
                if !session_params.options.is_empty() {
                    if *set {
                        write!(f, " {session_params}")?;
                    } else {
                        let options = session_params
                            .options
                            .iter()
                            .map(|p| p.option_name.clone())
                            .collect::<Vec<_>>();
                        write!(f, " {}", display_separated(&options, ", "))?;
                    }
                }
                Ok(())
            }
            Statement::Drop {
                object_type,
                if_exists,
                names,
                cascade,
                restrict,
                purge,
                nopurge,
                temporary,
                table,
            } => {
                write!(
                    f,
                    "DROP {}{}{}{} {}{}{}{}{}",
                    if *temporary { "TEMPORARY " } else { "" },
                    if *nopurge { "ICEBERG " } else { "" },
                    object_type,
                    if *if_exists { " IF EXISTS" } else { "" },
                    display_comma_separated(names),
                    if *cascade { " CASCADE" } else { "" },
                    if *restrict { " RESTRICT" } else { "" },
                    if *purge { " PURGE" } else { "" },
                    if *nopurge { " NOPURGE" } else { "" },
                )?;
                if let Some(table_name) = table.as_ref() {
                    write!(f, " ON {table_name}")?;
                };
                Ok(())
            }
            Statement::Undrop { object_type, name } => {
                write!(f, "UNDROP {object_type} {name}")
            }
            Statement::DropFunction(drop_function) => write!(f, "{drop_function}"),
            Statement::DropDomain(DropDomain {
                if_exists,
                names,
                drop_behavior,
            }) => {
                write!(
                    f,
                    "DROP DOMAIN{} {}",
                    if *if_exists { " IF EXISTS" } else { "" },
                    display_comma_separated(names),
                )?;
                if let Some(op) = drop_behavior {
                    write!(f, " {op}")?;
                }
                Ok(())
            }
            Statement::DropProcedure {
                if_exists,
                proc_desc,
                drop_behavior,
            } => {
                write!(
                    f,
                    "DROP PROCEDURE{} {}",
                    if *if_exists { " IF EXISTS" } else { "" },
                    display_comma_separated(proc_desc),
                )?;
                if let Some(op) = drop_behavior {
                    write!(f, " {op}")?;
                }
                Ok(())
            }
            Statement::DropSecret {
                if_exists,
                temporary,
                name,
                storage_specifier,
            } => {
                write!(f, "DROP ")?;
                if let Some(t) = temporary {
                    write!(f, "{}", if *t { "TEMPORARY " } else { "PERSISTENT " })?;
                }
                write!(
                    f,
                    "SECRET {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )?;
                if let Some(s) = storage_specifier {
                    write!(f, " FROM {s}")?;
                }
                Ok(())
            }
            Statement::DropPolicy(policy) => write!(f, "{policy}"),
            Statement::DropRule(rule) => write!(f, "{rule}"),
            Statement::DropConnector { if_exists, name } => {
                write!(
                    f,
                    "DROP CONNECTOR {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" }
                )?;
                Ok(())
            }
            Statement::Discard { object_type } => {
                write!(f, "DISCARD {object_type}")?;
                Ok(())
            }
            Self::Set(set) => write!(f, "{set}"),
            Statement::Unset { names } => {
                if names.len() == 1 {
                    write!(f, "UNSET {}", names[0])
                } else {
                    write!(f, "UNSET ({})", display_comma_separated(names))
                }
            }
            Statement::CortexSearch { sql }
            | Statement::ArtifactRepositorySql { sql }
            | Statement::McpServer { sql }
            | Statement::NetworkPolicy { sql }
            | Statement::PostgresInstance { sql }
            | Statement::RowAccessPolicySql { sql }
            | Statement::JoinPolicySql { sql }
            | Statement::PrivacyPolicySql { sql }
            | Statement::CortexAgent { sql }
            | Statement::ModelRegistry { sql }
            | Statement::TaskOperation { sql }
            | Statement::Experiment { sql }
            | Statement::ProjectionPolicy { sql }
            | Statement::Listing { sql }
            | Statement::ExternalAgent { sql }
            | Statement::CreatePythonProcedure { sql } => f.write_str(sql),
            Statement::ShowVariable { variable } => {
                write!(f, "SHOW")?;
                if !variable.is_empty() {
                    write!(f, " {}", display_separated(variable, " "))?;
                }
                Ok(())
            }
            Statement::ShowGrantsLimited { show, limit } => {
                write!(f, "{show} LIMIT {limit}")
            }
            Statement::ShowGrantsOnRoutine {
                is_procedure,
                name,
                arg_types,
            } => {
                let kind = if *is_procedure { "PROCEDURE" } else { "FUNCTION" };
                write!(f, "SHOW GRANTS ON {kind} {name}")?;
                if let Some(arg_types) = arg_types {
                    write!(f, "({})", display_comma_separated(arg_types))?;
                }
                Ok(())
            }
            Statement::ShowStatus {
                filter,
                global,
                session,
            } => {
                write!(f, "SHOW")?;
                if *global {
                    write!(f, " GLOBAL")?;
                }
                if *session {
                    write!(f, " SESSION")?;
                }
                write!(f, " STATUS")?;
                if let Some(filter) = filter {
                    write!(f, " {}", filter)?;
                }
                Ok(())
            }
            Statement::ShowVariables {
                filter,
                global,
                session,
            } => {
                write!(f, "SHOW")?;
                if *global {
                    write!(f, " GLOBAL")?;
                }
                if *session {
                    write!(f, " SESSION")?;
                }
                write!(f, " VARIABLES")?;
                if let Some(filter) = filter {
                    write!(f, " {}", filter)?;
                }
                Ok(())
            }
            Statement::ShowCreate { obj_type, obj_name } => {
                write!(f, "SHOW CREATE {obj_type} {obj_name}",)?;
                Ok(())
            }
            Statement::ShowColumns {
                extended,
                full,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {extended}{full}COLUMNS{show_options}",
                    extended = if *extended { "EXTENDED " } else { "" },
                    full = if *full { "FULL " } else { "" },
                )?;
                Ok(())
            }
            Statement::ShowDatabases {
                terse,
                history,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}DATABASES{history}{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                    history = if *history { " HISTORY" } else { "" },
                )?;
                Ok(())
            }
            Statement::ShowCatalogs {
                terse,
                history,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}CATALOGS{history}{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                    history = if *history { " HISTORY" } else { "" },
                )?;
                Ok(())
            }
            Statement::ShowProcessList { full } => {
                write!(
                    f,
                    "SHOW {full}PROCESSLIST",
                    full = if *full { "FULL " } else { "" },
                )?;
                Ok(())
            }
            Statement::ShowSchemas {
                terse,
                history,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}SCHEMAS{history}{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                    history = if *history { " HISTORY" } else { "" },
                )?;
                Ok(())
            }
            Statement::ShowObjects(ShowObjects {
                terse,
                dynamic,
                hybrid,
                show_options,
            }) => {
                write!(
                    f,
                    "SHOW {terse}{kind}{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                    kind = if *dynamic {
                        "DYNAMIC TABLES"
                    } else if *hybrid {
                        "HYBRID TABLES"
                    } else {
                        "OBJECTS"
                    },
                )?;
                Ok(())
            }
            Statement::ShowTables {
                terse,
                history,
                extended,
                full,
                external,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}{extended}{full}{external}TABLES{history}{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                    extended = if *extended { "EXTENDED " } else { "" },
                    full = if *full { "FULL " } else { "" },
                    external = if *external { "EXTERNAL " } else { "" },
                    history = if *history { " HISTORY" } else { "" },
                )?;
                Ok(())
            }
            Statement::ShowViews {
                terse,
                materialized,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}{materialized}VIEWS{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                    materialized = if *materialized { "MATERIALIZED " } else { "" }
                )?;
                Ok(())
            }
            Statement::ShowRegions {
                terse,
                like,
                in_account,
                starts_with,
                limit,
            } => {
                f.write_str(if *terse { "SHOW TERSE REGIONS" } else { "SHOW REGIONS" })?;
                if let Some(like) = like {
                    write!(f, " LIKE '{}'", value::escape_single_quote_string(like))?;
                }
                if *in_account {
                    f.write_str(" IN ACCOUNT")?;
                }
                if let Some(starts_with) = starts_with {
                    write!(f, " STARTS WITH {starts_with}")?;
                }
                if let Some(limit) = limit {
                    write!(f, " LIMIT {limit}")?;
                }
                Ok(())
            }
            Statement::ShowFunctions { show_options } => {
                write!(f, "SHOW FUNCTIONS{show_options}")?;
                Ok(())
            }
            Statement::ShowClasses { show_options } => {
                write!(f, "SHOW CLASSES{show_options}")
            }
            Statement::ShowTypes { show_options } => {
                write!(f, "SHOW TYPES{show_options}")
            }
            Statement::Use(use_expr) => use_expr.fmt(f),
            Statement::ShowCollation { filter } => {
                write!(f, "SHOW COLLATION")?;
                if let Some(filter) = filter {
                    write!(f, " {filter}")?;
                }
                Ok(())
            }
            Statement::ShowCharset(show_stm) => show_stm.fmt(f),
            Statement::StartTransaction {
                modes,
                begin: syntax_begin,
                transaction,
                modifier,
                statements,
                exception,
                has_end_keyword,
                name,
            } => {
                if *syntax_begin {
                    if let Some(modifier) = *modifier {
                        write!(f, "BEGIN {modifier}")?;
                    } else {
                        write!(f, "BEGIN")?;
                    }
                } else {
                    write!(f, "START")?;
                }
                if let Some(transaction) = transaction {
                    write!(f, " {transaction}")?;
                }
                if !modes.is_empty() {
                    write!(f, " {}", display_comma_separated(modes))?;
                }
                if let Some(name) = name {
                    write!(f, " NAME {name}")?;
                }
                if !statements.is_empty() {
                    write!(f, " ")?;
                    format_statement_list(f, statements)?;
                }
                if let Some(exception_when) = exception {
                    write!(f, " EXCEPTION")?;
                    for when in exception_when {
                        write!(f, " {when}")?;
                    }
                }
                if *has_end_keyword {
                    write!(f, " END")?;
                }
                Ok(())
            }
            Statement::Commit {
                chain,
                end: end_syntax,
                modifier,
            } => {
                if *end_syntax {
                    write!(f, "END")?;
                    if let Some(modifier) = *modifier {
                        write!(f, " {modifier}")?;
                    }
                    if *chain {
                        write!(f, " AND CHAIN")?;
                    }
                } else {
                    write!(f, "COMMIT{}", if *chain { " AND CHAIN" } else { "" })?;
                }
                Ok(())
            }
            Statement::Rollback { chain, savepoint } => {
                write!(f, "ROLLBACK")?;

                if *chain {
                    write!(f, " AND CHAIN")?;
                }

                if let Some(savepoint) = savepoint {
                    write!(f, " TO SAVEPOINT {savepoint}")?;
                }

                Ok(())
            }
            Statement::CreateSchema {
                schema_name,
                or_replace,
                transient,
                with_managed_access,
                if_not_exists,
                with,
                options,
                default_collate_spec,
                clone,
                ignore_hybrid_tables,
                include_internal_stages,
                clone_version,
                ignore_insufficient_retention,
                comment,
                with_tags,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}{transient}SCHEMA {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    transient = if *transient { "TRANSIENT " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                    name = schema_name
                )?;

                if let Some(collate) = default_collate_spec {
                    write!(f, " DEFAULT COLLATE {collate}")?;
                }

                if *with_managed_access {
                    write!(f, " WITH MANAGED ACCESS")?;
                }

                if let Some(with) = with {
                    write!(f, " WITH ({})", display_comma_separated(with))?;
                }

                if let Some(options) = options {
                    write!(f, " OPTIONS({})", display_comma_separated(options))?;
                }

                if let Some(clone) = clone {
                    write!(f, " CLONE {clone}")?;
                }
                if let Some(version) = clone_version {
                    write!(f, " {version}")?;
                }
                if *ignore_insufficient_retention {
                    write!(f, " IGNORE TABLES WITH INSUFFICIENT DATA RETENTION")?;
                }

                if *ignore_hybrid_tables {
                    write!(f, " IGNORE HYBRID TABLES")?;
                }
                if *include_internal_stages {
                    write!(f, " INCLUDE INTERNAL STAGES")?;
                }

                if let Some(tags) = with_tags {
                    write!(f, " WITH TAG ({})", display_comma_separated(tags))?;
                }

                if let Some(comment) = comment {
                    match comment {
                        CommentDef::WithEq(c) => write!(f, " COMMENT = '{c}'")?,
                        CommentDef::WithoutEq(c) => write!(f, " COMMENT '{c}'")?,
                    }
                }
                Ok(())
            }
            Statement::Assert { condition, message } => {
                write!(f, "ASSERT {condition}")?;
                if let Some(m) = message {
                    write!(f, " AS {m}")?;
                }
                Ok(())
            }
            Statement::Grant(grant) => write!(f, "{grant}"),
            Statement::Deny(s) => write!(f, "{s}"),
            Statement::Revoke(revoke) => write!(f, "{revoke}"),
            Statement::GrantRole(grant) => write!(f, "{grant}"),
            Statement::RevokeRole(revoke) => write!(f, "{revoke}"),
            Statement::AlterDefaultPrivileges(stmt) => write!(f, "{stmt}"),
            Statement::Deallocate { name, prepare } => write!(
                f,
                "DEALLOCATE {prepare}{name}",
                prepare = if *prepare { "PREPARE " } else { "" },
                name = name,
            ),
            Statement::ExecuteUsingPolicyContext { arguments, statement } => {
                write!(f, "EXECUTE USING POLICY_CONTEXT(")?;
                write!(f, "{}", display_comma_separated(arguments))?;
                write!(f, ") AS {statement}")
            }
            Statement::Execute {
                name,
                parameters,
                has_parentheses,
                immediate,
                into,
                using,
                output,
                default,
            } => {
                let (open, close) = if *has_parentheses {
                    // Space before `(` only when there is no name directly preceding it.
                    (if name.is_some() { "(" } else { " (" }, ")")
                } else {
                    (if parameters.is_empty() { "" } else { " " }, "")
                };
                write!(f, "EXECUTE")?;
                if *immediate {
                    write!(f, " IMMEDIATE")?;
                }
                if let Some(name) = name {
                    write!(f, " {name}")?;
                }
                write!(f, "{open}{}{close}", display_comma_separated(parameters),)?;
                if !into.is_empty() {
                    write!(f, " INTO {}", display_comma_separated(into))?;
                }
                if !using.is_empty() {
                    write!(f, " USING {}", display_comma_separated(using))?;
                };
                if *output {
                    write!(f, " OUTPUT")?;
                }
                if *default {
                    write!(f, " DEFAULT")?;
                }
                Ok(())
            }
            Statement::ExecuteImmediateFrom {
                location,
                using,
                dry_run,
            } => {
                write!(f, "EXECUTE IMMEDIATE FROM {location}")?;
                if !using.is_empty() {
                    write!(f, " USING (")?;
                    for (index, variable) in using.iter().enumerate() {
                        if index != 0 {
                            write!(f, ", ")?;
                        }
                        write!(f, "{} => {}", variable.name, variable.value)?;
                    }
                    write!(f, ")")?;
                }
                if let Some(dry_run) = dry_run {
                    write!(f, " DRY_RUN = {}", if *dry_run { "TRUE" } else { "FALSE" })?;
                }
                Ok(())
            }
            Statement::Prepare {
                name,
                data_types,
                statement,
            } => {
                write!(f, "PREPARE {name} ")?;
                if !data_types.is_empty() {
                    write!(f, "({}) ", display_comma_separated(data_types))?;
                }
                write!(f, "AS {statement}")
            }
            Statement::Comment {
                object_type,
                object_name,
                parent_name,
                comment,
                if_exists,
            } => {
                write!(f, "COMMENT ")?;
                if *if_exists {
                    write!(f, "IF EXISTS ")?
                };
                write!(f, "ON {object_type} {object_name} ")?;
                if let Some(parent_name) = parent_name {
                    let domain = if *object_type == CommentObject::DomainConstraint {
                        "DOMAIN "
                    } else {
                        ""
                    };
                    write!(f, "ON {domain}{parent_name} ")?;
                }
                write!(f, "IS ")?;
                if let Some(c) = comment {
                    write!(f, "'{c}'")
                } else {
                    write!(f, "NULL")
                }
            }
            Statement::Savepoint { name } => {
                write!(f, "SAVEPOINT ")?;
                write!(f, "{name}")
            }
            Statement::ReleaseSavepoint { name } => {
                write!(f, "RELEASE SAVEPOINT {name}")
            }
            Statement::Merge(merge) => merge.fmt(f),
            Statement::Cache {
                table_name,
                table_flag,
                has_as,
                options,
                query,
            } => {
                if let Some(table_flag) = table_flag {
                    write!(f, "CACHE {table_flag} TABLE {table_name}")?;
                } else {
                    write!(f, "CACHE TABLE {table_name}")?;
                }

                if !options.is_empty() {
                    write!(f, " OPTIONS({})", display_comma_separated(options))?;
                }

                match (*has_as, query) {
                    (true, Some(query)) => write!(f, " AS {query}"),
                    (true, None) => f.write_str(" AS"),
                    (false, Some(query)) => write!(f, " {query}"),
                    (false, None) => Ok(()),
                }
            }
            Statement::UNCache {
                table_name,
                if_exists,
            } => {
                if *if_exists {
                    write!(f, "UNCACHE TABLE IF EXISTS {table_name}")
                } else {
                    write!(f, "UNCACHE TABLE {table_name}")
                }
            }
            Statement::CreateSequence {
                temporary,
                or_replace,
                or_alter,
                if_not_exists,
                name,
                sequence_options,
                clone,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}{or_alter}{temporary}SEQUENCE {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    or_alter = if *or_alter { "OR ALTER " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                    temporary = if *temporary { "TEMPORARY " } else { "" },
                    name = name,
                )?;
                for sequence_option in sequence_options {
                    write!(f, "{sequence_option}")?;
                }
                if let Some(src) = clone.as_ref() {
                    write!(f, " CLONE {src}")?;
                }
                Ok(())
            }
            Statement::CreateStage {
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
                ..
            } => {
                write!(
                    f,
                    "CREATE {or_replace}{or_alter}{temp}STAGE {if_not_exists}{name}{clone}{stage_params}",
                    temp = if *temporary { "TEMPORARY " } else { "" },
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    or_alter = if *or_alter { "OR ALTER " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                    clone = clone.as_ref().map_or(String::new(), |source| format!(" CLONE {source}")),
                )?;
                if !directory_table_params.options.is_empty() {
                    write!(f, " DIRECTORY=({directory_table_params})")?;
                }
                if !file_format.options.is_empty() {
                    write!(f, " FILE_FORMAT=({file_format})")?;
                }
                if !copy_options.options.is_empty() {
                    write!(f, " COPY_OPTIONS=({copy_options})")?;
                }
                if let Some(comment) = comment {
                    write!(f, " COMMENT='{}'", comment)?;
                }
                if !with_tags.is_empty() {
                    write!(f, " WITH TAG ({})", display_comma_separated(with_tags))?;
                }
                Ok(())
            }
            Statement::AlterStage {
                name,
                if_exists,
                operation,
            } => {
                write!(
                    f,
                    "ALTER STAGE {if_exists}{name} {operation}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::CreateFileFormat {
                or_replace,
                or_alter,
                temporary,
                volatile,
                if_not_exists,
                name,
                options,
                like_source,
                comment,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}{or_alter}{temp}{volatile}FILE FORMAT {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    or_alter = if *or_alter { "OR ALTER " } else { "" },
                    temp = if *temporary { "TEMPORARY " } else { "" },
                    volatile = if *volatile { "VOLATILE " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if let Some(source) = like_source {
                    write!(f, " LIKE {source}")?;
                }
                if !options.options.is_empty() {
                    write!(f, " {options}")?;
                }
                if let Some(comment) = comment {
                    write!(
                        f,
                        " COMMENT='{}'",
                        value::escape_single_quote_string(comment)
                    )?;
                }
                Ok(())
            }
            Statement::CreateWarehouse(s) => write!(f, "{s}"),
            Statement::CreateApplicationService {
                or_alter,
                if_not_exists,
                name,
                repository,
                package,
                version,
                options,
            } => {
                write!(f, "CREATE{} APPLICATION SERVICE{} {name}",
                    if *or_alter { " OR ALTER" } else { "" },
                    if *if_not_exists { " IF NOT EXISTS" } else { "" })?;
                write!(f, " FROM ARTIFACT REPOSITORY {repository} PACKAGE {package}")?;
                if let Some(version) = version {
                    write!(f, " VERSION {version}")?;
                }
                if !options.options.is_empty() {
                    write!(f, " {options}")?;
                }
                Ok(())
            }
            Statement::CreateStream {
                or_replace,
                or_alter,
                if_not_exists,
                name,
                clone,
                source_kind,
                source_table,
                at_before,
                append_only,
                insert_only,
                show_initial_rows,
                comment,
                copy_grants,
            } => {
                let source_prefix = if *clone {
                    "CLONE ".to_string()
                } else {
                    format!("ON {source_kind} ")
                };
                write!(
                    f,
                    "CREATE {modifier}STREAM {if_not_exists}{name} {source_prefix}{source_table}",
                    modifier = if *or_replace {
                        "OR REPLACE "
                    } else if *or_alter {
                        "OR ALTER "
                    } else {
                        ""
                    },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if let Some(at_before) = at_before {
                    write!(f, " {at_before}")?;
                }
                if let Some(append_only) = append_only {
                    write!(
                        f,
                        " {} = {}",
                        if matches!(source_kind, StreamSourceKind::ExternalTable) {
                            "INSERT_ONLY"
                        } else {
                            "APPEND_ONLY"
                        },
                        if *append_only { "TRUE" } else { "FALSE" }
                    )?;
                }
                if let Some(insert_only) = insert_only {
                    write!(
                        f,
                        " INSERT_ONLY = {}",
                        if *insert_only { "TRUE" } else { "FALSE" }
                    )?;
                }
                if let Some(show_initial_rows) = show_initial_rows {
                    write!(
                        f,
                        " SHOW_INITIAL_ROWS = {}",
                        if *show_initial_rows { "TRUE" } else { "FALSE" }
                    )?;
                }
                if let Some(comment) = comment {
                    write!(f, " COMMENT = '{}'", value::escape_single_quote_string(comment))?;
                }
                if *copy_grants {
                    write!(f, " COPY GRANTS")?;
                }
                Ok(())
            }
            Statement::AlterWarehouse {
                name,
                if_exists,
                operation,
            } => {
                write!(f, "ALTER WAREHOUSE")?;
                if *if_exists {
                    write!(f, " IF EXISTS")?;
                }
                if let Some(name) = name {
                    write!(f, " {name}")?;
                }
                write!(f, " {operation}")
            }
            Statement::DescribeWarehouse { name } => {
                write!(f, "DESCRIBE WAREHOUSE {name}")
            }
            Statement::ShowWarehouses { show_options } => {
                write!(f, "SHOW WAREHOUSES{show_options}")
            }
            Statement::CreateAccount { name, options } => {
                write!(f, "CREATE ACCOUNT {name}")?;
                for option in options {
                    write!(f, " {option}")?;
                }
                Ok(())
            }
            Statement::AlterAccount { name, operation } => {
                write!(f, "ALTER ACCOUNT")?;
                if let Some(name) = name {
                    write!(f, " {name}")?;
                }
                write!(f, " {operation}")
            }
            Statement::DropAccount {
                if_exists,
                name,
                grace_period_in_days,
            } => {
                write!(f, "DROP ACCOUNT ")?;
                if *if_exists {
                    write!(f, "IF EXISTS ")?;
                }
                write!(f, "{name}")?;
                if let Some(grace_period_in_days) = grace_period_in_days {
                    write!(f, " GRACE_PERIOD_IN_DAYS = {grace_period_in_days}")?;
                }
                Ok(())
            }
            Statement::UndropAccount { name } => {
                write!(f, "UNDROP ACCOUNT {name}")
            }
            Statement::ShowAccounts { history, like } => {
                write!(f, "SHOW ACCOUNTS")?;
                if *history {
                    write!(f, " HISTORY")?;
                }
                if let Some(like) = like {
                    write!(f, " LIKE '{}'", value::escape_single_quote_string(like))?;
                }
                Ok(())
            }
            Statement::CreateAlertClone {
                or_replace,
                if_not_exists,
                name,
                source,
                warehouse,
                schedule,
                comment,
                config,
                suspend_after_num_failures,
                runbook,
            } => {
                write!(
                    f,
                    "CREATE {}ALERT {}{name} CLONE {source}",
                    if *or_replace { "OR REPLACE " } else { "" },
                    if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if let Some(value) = warehouse {
                    write!(f, " WAREHOUSE = {value}")?;
                }
                if let Some(value) = schedule {
                    write!(f, " SCHEDULE = {value}")?;
                }
                if let Some(value) = comment {
                    write!(f, " COMMENT = {value}")?;
                }
                if let Some(config) = config {
                    write!(f, " CONFIG = '{}'", value::escape_single_quote_string(config))?;
                }
                if let Some(threshold) = suspend_after_num_failures {
                    write!(f, " SUSPEND_ALERT_AFTER_NUM_FAILURES = {threshold}")?;
                }
                if let Some(runbook) = runbook {
                    write!(f, " RUNBOOK = {runbook}")?;
                }
                Ok(())
            }
            Statement::CreateAlertFromTemplate {
                or_replace,
                or_alter,
                if_not_exists,
                name,
                template,
                tags,
                options,
            } => {
                write!(
                    f,
                    "CREATE {}{}ALERT {}{name} FROM TEMPLATE {template}",
                    if *or_replace { "OR REPLACE " } else { "" },
                    if *or_alter { "OR ALTER " } else { "" },
                    if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if !tags.is_empty() {
                    write!(f, " WITH TAG ({})", display_comma_separated(tags))?;
                }
                if !options.options.is_empty() {
                    write!(f, " {options}")?;
                }
                Ok(())
            }
            Statement::CreateAlert {
                or_replace,
                or_alter,
                if_not_exists,
                name,
                warehouse,
                schedule,
                comment,
                config,
                suspend_after_num_failures,
                runbook,
                condition,
                action,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}{or_alter}ALERT {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    or_alter = if *or_alter { "OR ALTER " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if let Some(wh) = warehouse {
                    write!(f, " WAREHOUSE = {wh}")?;
                }
                if let Some(s) = schedule {
                    write!(f, " SCHEDULE = '{s}'")?;
                }
                if let Some(n) = suspend_after_num_failures {
                    write!(f, " SUSPEND_ALERT_AFTER_NUM_FAILURES = {n}")?;
                }
                if let Some(c) = comment {
                    write!(f, " COMMENT = '{c}'")?;
                }
                if let Some(config) = config {
                    write!(f, " CONFIG = '{}'", value::escape_single_quote_string(config))?;
                }
                if let Some(value) = runbook {
                    write!(f, " RUNBOOK = {value}")?;
                }
                write!(f, " IF (EXISTS ({condition})) THEN {action}")
            }
            Statement::ShowAlerts {
                terse,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}ALERTS{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                )?;
                Ok(())
            }
            Statement::CreateTaskClone {
                or_replace,
                if_not_exists,
                name,
                source,
                clone_version,
            } => {
                write!(
                    f,
                    "CREATE {}TASK {}{name} CLONE {source}",
                    if *or_replace { "OR REPLACE " } else { "" },
                    if *if_not_exists { "IF NOT EXISTS " } else { "" }
                )?;
                if let Some(version) = clone_version {
                    write!(f, " {version}")?;
                }
                Ok(())
            }
            Statement::CreateTask {
                or_replace,
                or_alter,
                if_not_exists,
                name,
                warehouse,
                warehouse_reference,
                schedule,
                execute_as_user,
                config,
                after,
                finalize,
                when_condition,
                suspend_task_after_num_failures,
                user_task_timeout_ms,
                user_task_managed_initial_warehouse_size,
                user_task_minimum_trigger_interval_in_seconds,
                target_completion_interval,
                serverless_task_min_statement_size,
                serverless_task_max_statement_size,
                error_integration,
                success_integration,
                log_level,
                allow_overlapping_execution,
                overlap_policy,
                task_auto_retry_attempts,
                comment,
                session_parameters,
                sql_body,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}{or_alter}TASK {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    or_alter = if *or_alter { "OR ALTER " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if let Some(wh) = warehouse {
                    write!(f, " WAREHOUSE = {wh}")?;
                } else if let Some(reference) = warehouse_reference {
                    write!(f, " WAREHOUSE = {reference}")?;
                }
                if let Some(s) = schedule {
                    write!(f, " SCHEDULE = '{s}'")?;
                }
                if let Some(user) = execute_as_user {
                    write!(f, " EXECUTE AS USER {user}")?;
                }
                if let Some(c) = config {
                    write!(f, " CONFIG = '{c}'")?;
                }
                if !after.is_empty() {
                    write!(f, " AFTER ")?;
                    for (i, n) in after.iter().enumerate() {
                        if i > 0 {
                            write!(f, ", ")?;
                        }
                        write!(f, "{n}")?;
                    }
                }
                if let Some(task) = finalize {
                    write!(f, " FINALIZE = {task}")?;
                }
                if let Some(expr) = when_condition {
                    write!(f, " WHEN {expr}")?;
                }
                if let Some(n) = suspend_task_after_num_failures {
                    write!(f, " SUSPEND_TASK_AFTER_NUM_FAILURES = {n}")?;
                }
                if let Some(n) = user_task_timeout_ms {
                    write!(f, " USER_TASK_TIMEOUT_MS = {n}")?;
                }
                if let Some(size) = user_task_managed_initial_warehouse_size {
                    write!(f, " USER_TASK_MANAGED_INITIAL_WAREHOUSE_SIZE = '{size}'")?;
                }
                if let Some(n) = user_task_minimum_trigger_interval_in_seconds {
                    write!(f, " USER_TASK_MINIMUM_TRIGGER_INTERVAL_IN_SECONDS = {n}")?;
                }
                if let Some(value) = target_completion_interval {
                    write!(f, " TARGET_COMPLETION_INTERVAL = '{value}'")?;
                }
                if let Some(value) = serverless_task_min_statement_size {
                    write!(f, " SERVERLESS_TASK_MIN_STATEMENT_SIZE = '{value}'")?;
                }
                if let Some(value) = serverless_task_max_statement_size {
                    write!(f, " SERVERLESS_TASK_MAX_STATEMENT_SIZE = '{value}'")?;
                }
                if let Some(integration) = error_integration {
                    write!(f, " ERROR_INTEGRATION = {integration}")?;
                }
                if let Some(integration) = success_integration {
                    write!(f, " SUCCESS_INTEGRATION = {integration}")?;
                }
                if let Some(level) = log_level {
                    write!(f, " LOG_LEVEL = '{level}'")?;
                }
                if let Some(allow) = allow_overlapping_execution {
                    write!(f, " ALLOW_OVERLAPPING_EXECUTION = {allow}")?;
                }
                if let Some(policy) = overlap_policy {
                    write!(f, " OVERLAP_POLICY = {policy}")?;
                }
                if let Some(n) = task_auto_retry_attempts {
                    write!(f, " TASK_AUTO_RETRY_ATTEMPTS = {n}")?;
                }
                if let Some(c) = comment {
                    write!(f, " COMMENT = '{c}'")?;
                }
                if !session_parameters.options.is_empty() {
                    write!(f, " {session_parameters}")?;
                }
                write!(f, " AS {sql_body}")
            }
            Statement::AlterTask {
                if_exists,
                name,
                action,
            } => {
                write!(f, "ALTER TASK")?;
                if *if_exists {
                    write!(f, " IF EXISTS")?;
                }
                write!(f, " {name} {action}")
            }
            Statement::AlterAlert {
                if_exists,
                name,
                operation,
            } => {
                write!(f, "ALTER ALERT")?;
                if *if_exists {
                    write!(f, " IF EXISTS")?;
                }
                write!(f, " {name} {operation}")
            }
            Statement::ExecuteTask {
                graph,
                name,
                retry_last,
                retry_graph_run_group,
                config,
                await_completion,
            } => {
                write!(
                    f,
                    "EXECUTE TASK {}{name}",
                    if *graph { "GRAPH " } else { "" }
                )?;
                if *retry_last {
                    write!(f, " RETRY LAST")?;
                } else if let Some(group_id) = retry_graph_run_group {
                    write!(f, " RETRY GRAPH RUN GROUP '{}'", group_id.replace('\'', "''"))?;
                } else if let Some(config) = config {
                    write!(f, " USING CONFIG = '{}'", config.replace('\'', "''"))?;
                }
                if *await_completion {
                    write!(f, " AWAIT")?;
                }
                Ok(())
            }
            Statement::ExecuteAlert { name } => {
                write!(f, "EXECUTE ALERT {name}")
            }
            Statement::ShowTasks {
                terse,
                root_only,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}TASKS",
                    terse = if *terse { "TERSE " } else { "" },
                )?;
                show_options.fmt_with_root_only(f, *root_only)?;
                Ok(())
            }
            Statement::ShowCommittedTasks {
                like,
                show_in,
                starts_with,
                limit,
                limit_from,
            } => {
                write!(f, "SHOW COMMITTED TASKS")?;
                if let Some(like) = like {
                    write!(f, " LIKE {like}")?;
                }
                if let Some(show_in) = show_in {
                    write!(f, " {show_in}")?;
                }
                if let Some(starts_with) = starts_with {
                    write!(f, " STARTS WITH {starts_with}")?;
                }
                if let Some(limit) = limit {
                    write!(f, " LIMIT {limit}")?;
                    if let Some(limit_from) = limit_from {
                        write!(f, " FROM {limit_from}")?;
                    }
                }
                Ok(())
            }
            Statement::ShowTaskGraphs { show_options } => {
                write!(f, "SHOW TASK GRAPHS{show_options}")
            }
            Statement::ShowStreams {
                terse,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}STREAMS{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                )?;
                Ok(())
            }
            Statement::AlterStream {
                if_exists,
                name,
                operation,
            } => {
                write!(f, "ALTER STREAM")?;
                if *if_exists {
                    write!(f, " IF EXISTS")?;
                }
                write!(f, " {name} {operation}")
            }
            Statement::CreatePipe {
                or_replace,
                or_alter,
                if_not_exists,
                name,
                auto_ingest,
                error_integration,
                aws_sns_topic,
                integration,
                comment,
                execution_paused,
                with_tags,
                copy_statement,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}PIPE {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else if *or_alter { "OR ALTER " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if let Some(auto_ingest) = auto_ingest {
                    write!(
                        f,
                        " AUTO_INGEST = {}",
                        if *auto_ingest { "TRUE" } else { "FALSE" }
                    )?;
                }
                if let Some(error_integration) = error_integration {
                    write!(f, " ERROR_INTEGRATION = {error_integration}")?;
                }
                if let Some(aws_sns_topic) = aws_sns_topic {
                    write!(f, " AWS_SNS_TOPIC = '{aws_sns_topic}'")?;
                }
                if let Some(integration) = integration {
                    write!(f, " INTEGRATION = '{integration}'")?;
                }
                if let Some(comment) = comment {
                    write!(f, " COMMENT = '{}'", value::escape_single_quote_string(comment))?;
                }
                if let Some(execution_paused) = execution_paused {
                    write!(f, " PIPE_EXECUTION_PAUSED = {}", if *execution_paused { "TRUE" } else { "FALSE" })?;
                }
                if !with_tags.is_empty() {
                    write!(f, " WITH TAG ({})", display_comma_separated(with_tags))?;
                }
                write!(f, " AS {copy_statement}")
            }
            Statement::AlterPipe {
                if_exists,
                name,
                operation,
            } => {
                write!(f, "ALTER PIPE")?;
                if *if_exists {
                    write!(f, " IF EXISTS")?;
                }
                write!(f, " {name} {operation}")
            }
            Statement::ShowPipes {
                terse,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}PIPES{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                )?;
                Ok(())
            }
            Statement::AlterSequence {
                if_exists,
                name,
                operation,
            } => {
                write!(f, "ALTER SEQUENCE")?;
                if *if_exists {
                    write!(f, " IF EXISTS")?;
                }
                write!(f, " {name} {operation}")
            }
            Statement::CreateExternalVolume {
                or_replace,
                if_not_exists,
                name,
                storage_locations,
                allow_writes,
                comment,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}EXTERNAL VOLUME {if_not_exists}{name} STORAGE_LOCATIONS = (",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                for (i, loc) in storage_locations.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "({loc})")?;
                }
                write!(f, ")")?;
                if let Some(val) = allow_writes {
                    write!(f, " ALLOW_WRITES = {}", if *val { "TRUE" } else { "FALSE" })?;
                }
                if let Some(ref c) = comment {
                    write!(f, " COMMENT = '{}'", value::escape_single_quote_string(c))?;
                }
                Ok(())
            }
            Statement::AlterExternalVolume {
                name,
                if_exists,
                operation,
            } => {
                write!(
                    f,
                    "ALTER EXTERNAL VOLUME {if_exists}{name} {operation}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DropExternalVolume { name, if_exists } => {
                write!(
                    f,
                    "DROP EXTERNAL VOLUME {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeExternalVolume { name } => {
                write!(f, "DESCRIBE EXTERNAL VOLUME {name}")
            }
            Statement::ShowExternalVolumes { filter } => {
                write!(f, "SHOW EXTERNAL VOLUMES")?;
                if let Some(ref filter) = filter {
                    write!(f, " {filter}")?;
                }
                Ok(())
            }
            Statement::AlterFileFormat {
                name,
                if_exists,
                operation,
            } => {
                write!(
                    f,
                    "ALTER FILE FORMAT {if_exists}{name} {operation}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DropFileFormat { name, if_exists } => {
                write!(
                    f,
                    "DROP FILE FORMAT {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeFileFormat { name } => {
                write!(f, "DESCRIBE FILE FORMAT {name}")
            }
            Statement::ShowFileFormats {
                terse,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}FILE FORMATS{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                )
            }
            Statement::ShowStages {
                terse,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}STAGES{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                )
            }
            Statement::ShowUserKeyPairs { user } => {
                write!(f, "SHOW USER KEY PAIRS")?;
                if let Some(user) = user {
                    write!(f, " FOR USER {user}")?;
                }
                Ok(())
            }
            Statement::ShowUserPats { user } => {
                write!(f, "SHOW USER PROGRAMMATIC ACCESS TOKENS")?;
                if let Some(user) = user {
                    write!(f, " FOR USER {user}")?;
                }
                Ok(())
            }
            Statement::ShowUserWorkloadIdentityAuthenticationMethods { user } => {
                write!(f, "SHOW USER WORKLOAD IDENTITY AUTHENTICATION METHODS")?;
                if let Some(user) = user {
                    write!(f, " FOR USER {user}")?;
                }
                Ok(())
            }
            Statement::ShowUsers {
                terse,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}USERS{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                )
            }
            Statement::CreateTag {
                or_replace,
                or_alter,
                if_not_exists,
                name,
                allowed_values,
                multi_value,
                propagate,
                on_conflict,
                comment,
            } => {
                write!(
                    f,
                    "CREATE {modifier}TAG {if_not_exists}{name}",
                    modifier = if *or_replace { "OR REPLACE " } else if *or_alter { "OR ALTER " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if !allowed_values.is_empty() {
                    write!(f, " ALLOWED_VALUES ")?;
                    for (i, v) in allowed_values.iter().enumerate() {
                        if i > 0 {
                            write!(f, ", ")?;
                        }
                        write!(f, "'{}'", value::escape_single_quote_string(v))?;
                    }
                }
                if let Some(enabled) = multi_value {
                    write!(f, " MULTI_VALUE = {}", if *enabled { "TRUE" } else { "FALSE" })?;
                }
                if let Some(mode) = propagate {
                    write!(f, " PROPAGATE = '{}'", value::escape_single_quote_string(mode))?;
                }
                if let Some(strategy) = on_conflict {
                    write!(f, " ON_CONFLICT = '{}'", value::escape_single_quote_string(strategy))?;
                }
                if let Some(ref c) = comment {
                    write!(f, " COMMENT = '{}'", value::escape_single_quote_string(c))?;
                }
                Ok(())
            }
            Statement::AlterTag {
                if_exists,
                name,
                operation,
            } => {
                write!(
                    f,
                    "ALTER TAG {if_exists}{name} {operation}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DropTag { name, if_exists } => {
                write!(
                    f,
                    "DROP TAG {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::SetTags {
                object_type,
                object_name,
                if_exists,
                unset,
                set_tags,
                unset_tags,
            } => {
                write!(f, "ALTER {object_type} ")?;
                if *if_exists {
                    write!(f, "IF EXISTS ")?;
                }
                write!(f, "{object_name} ")?;
                if *unset {
                    write!(f, "UNSET TAG {}", display_comma_separated(unset_tags))
                } else {
                    write!(f, "SET TAG {}", display_comma_separated(set_tags))
                }
            }
            Statement::ShowContacts { show_options } => {
                write!(f, "SHOW CONTACTS{show_options}")
            }
            Statement::ShowTags {
                terse,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}TAGS{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                )
            }
            Statement::ShowSequences {
                terse,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}SEQUENCES{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                )
            }
            Statement::ShowKeys {
                kind,
                terse,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}{kind} KEYS{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                )
            }
            Statement::CreateRowAccessPolicy {
                or_replace,
                or_alter,
                if_not_exists,
                name,
                args,
                return_type,
                policy_expr,
                comment,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}ROW ACCESS POLICY {if_not_exists}{name} AS ({args}) RETURNS {return_type} -> {policy_expr}",
                    or_replace = if *or_replace { "OR REPLACE " } else if *or_alter { "OR ALTER " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                    args = display_comma_separated(args),
                )?;
                if let Some(comment) = comment {
                    write!(
                        f,
                        " COMMENT = '{}'",
                        value::escape_single_quote_string(comment)
                    )?;
                }
                Ok(())
            }
            Statement::AlterRowAccessPolicy {
                if_exists,
                name,
                operation,
            } => {
                write!(
                    f,
                    "ALTER ROW ACCESS POLICY {if_exists}{name} {operation}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DropRowAccessPolicy { if_exists, name } => {
                write!(
                    f,
                    "DROP ROW ACCESS POLICY {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeRowAccessPolicy { name } => {
                write!(f, "DESCRIBE ROW ACCESS POLICY {name}")
            }
            Statement::ShowRowAccessPolicies { show_options } => {
                write!(f, "SHOW ROW ACCESS POLICIES{show_options}")
            }
            Statement::CreateMaskingPolicy {
                or_replace,
                if_not_exists,
                name,
                args,
                return_type,
                policy_expr,
                comment,
                exempt_other_policies,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}MASKING POLICY {if_not_exists}{name} AS ({args}) RETURNS {return_type} -> {policy_expr}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                    args = display_comma_separated(args),
                )?;
                if let Some(comment) = comment {
                    write!(
                        f,
                        " COMMENT = '{}'",
                        value::escape_single_quote_string(comment)
                    )?;
                }
                if let Some(exempt_other_policies) = exempt_other_policies {
                    write!(
                        f,
                        " EXEMPT_OTHER_POLICIES = {}",
                        if *exempt_other_policies { "TRUE" } else { "FALSE" }
                    )?;
                }
                Ok(())
            }
            Statement::AlterMaskingPolicy {
                if_exists,
                name,
                operation,
            } => {
                write!(
                    f,
                    "ALTER MASKING POLICY {if_exists}{name} {operation}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::AlterTokenizationPolicy {
                if_exists,
                name,
                operation,
            } => {
                write!(
                    f,
                    "ALTER TOKENIZATION POLICY {if_exists}{name} {operation}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DropMaskingPolicy { if_exists, name } => {
                write!(
                    f,
                    "DROP MASKING POLICY {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeMaskingPolicy { name } => {
                write!(f, "DESCRIBE MASKING POLICY {name}")
            }
            Statement::ShowMaskingPolicies { show_options } => {
                write!(f, "SHOW MASKING POLICIES{show_options}")
            }
            Statement::CreatePasswordPolicy {
                or_replace,
                if_not_exists,
                name,
                options,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}PASSWORD POLICY {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if !options.options.is_empty() {
                    write!(f, " {options}")?;
                }
                Ok(())
            }
            Statement::AlterPasswordPolicy {
                if_exists,
                name,
                operation,
            } => {
                write!(
                    f,
                    "ALTER PASSWORD POLICY {if_exists}{name} {operation}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DropPasswordPolicy { if_exists, name } => {
                write!(
                    f,
                    "DROP PASSWORD POLICY {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribePasswordPolicy { name } => {
                write!(f, "DESCRIBE PASSWORD POLICY {name}")
            }
            Statement::ShowPasswordPolicies {
                show_options,
                on_entity,
            } => {
                write!(f, "SHOW PASSWORD POLICIES")?;
                if let Some(entity) = on_entity {
                    if let Some(
                        ShowStatementFilterPosition::Infix(filter)
                        | ShowStatementFilterPosition::Suffix(filter),
                    ) = &show_options.filter_position
                    {
                        write!(f, " {filter}")?;
                    }
                    write!(f, " ON {entity}")?;
                    if let Some(starts_with) = &show_options.starts_with {
                        write!(f, " STARTS WITH {starts_with}")?;
                    }
                    if let Some(limit) = &show_options.limit {
                        write!(f, " LIMIT {limit}")?;
                    }
                } else {
                    write!(f, "{show_options}")?;
                }
                Ok(())
            }
            Statement::CreateSemanticView(create) => write!(f, "{create}"),
            Statement::AlterStorageLifecyclePolicyUnset {
                if_exists,
                name,
                archive_for_days_first,
            } => {
                let properties = if *archive_for_days_first {
                    "ARCHIVE_FOR_DAYS, COMMENT"
                } else {
                    "COMMENT, ARCHIVE_FOR_DAYS"
                };
                write!(
                    f,
                    "ALTER STORAGE LIFECYCLE POLICY {if_exists}{name} UNSET {properties}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::AlterSemanticView {
                if_exists,
                name,
                operation,
            } => {
                write!(
                    f,
                    "ALTER SEMANTIC VIEW {if_exists}{name} {operation}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::AlterStorageLifecyclePolicy {
                if_exists,
                name,
                archive_tier,
                archive_for_days,
                comment,
            } => {
                let existence = if *if_exists { "IF EXISTS " } else { "" };
                write!(f, "ALTER STORAGE LIFECYCLE POLICY {existence}{name} SET ")?;
                if let Some(tier) = archive_tier {
                    write!(f, "ARCHIVE_TIER = {tier} ")?;
                }
                write!(f, "ARCHIVE_FOR_DAYS = {archive_for_days}")?;
                if let Some(comment) = comment {
                    write!(f, " COMMENT = '{}'", value::escape_single_quote_string(comment))?;
                }
                Ok(())
            }
            Statement::DropSemanticView { if_exists, name } => {
                write!(
                    f,
                    "DROP SEMANTIC VIEW {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeSemanticView { name } => {
                write!(f, "DESCRIBE SEMANTIC VIEW {name}")
            }
            Statement::ShowSemanticViews {
                terse,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}SEMANTIC VIEWS{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                )
            }
            Statement::ShowSemanticViewMaterializations { name } => {
                write!(f, "SHOW MATERIALIZATIONS IN SEMANTIC VIEW {name}")
            }
            Statement::ShowSemanticElements {
                kind,
                for_metric,
                show_options,
                limit_syntax,
            } => {
                write!(f, "SHOW SEMANTIC {kind}")?;
                if for_metric.is_none()
                    && matches!(limit_syntax, None | Some(ShowSemanticLimitSyntax::LeadingMinus(_)))
                {
                    return write!(f, "{show_options}");
                }
                if let Some(
                    ShowStatementFilterPosition::Infix(filter)
                    | ShowStatementFilterPosition::Suffix(filter),
                ) = &show_options.filter_position
                {
                    write!(f, " {filter}")?;
                }
                if let Some(show_in) = &show_options.show_in {
                    write!(f, " {show_in}")?;
                }
                if let Some(metric) = for_metric {
                    write!(f, " FOR METRIC {metric}")?;
                }
                if let Some(starts_with) = &show_options.starts_with {
                    write!(f, " STARTS WITH {starts_with}")?;
                }
                match limit_syntax {
                    Some(ShowSemanticLimitSyntax::All(_)) => write!(f, " LIMIT ALL")?,
                    Some(ShowSemanticLimitSyntax::Missing(_) | ShowSemanticLimitSyntax::Semicolon(_)) => write!(f, " LIMIT")?,
                    None | Some(ShowSemanticLimitSyntax::LeadingMinus(_)) => {
                        if let Some(limit) = &show_options.limit {
                            write!(f, " LIMIT {limit}")?;
                        }
                    }
                }
                if let Some(from) = &show_options.limit_from {
                    write!(f, " FROM {from}")?;
                }
                Ok(())
            }
            Statement::CreateSessionPolicy {
                or_replace,
                if_not_exists,
                name,
                options,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}SESSION POLICY {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if !options.options.is_empty() {
                    write!(f, " {options}")?;
                }
                Ok(())
            }
            Statement::CreateDataMovementRule { or_replace, if_not_exists, name, movement_type, return_type, body, comment, .. } => {
                write!(f, "CREATE{} DATA MOVEMENT RULE{} {name} TYPE = '{}' MAX_ROWS AS () RETURNS {return_type} -> {body}",
                    if *or_replace { " OR REPLACE" } else { "" },
                    if *if_not_exists { " IF NOT EXISTS" } else { "" },
                    value::escape_single_quote_string(movement_type))?;
                if let Some(comment) = comment {
                    write!(f, " COMMENT = '{}'", value::escape_single_quote_string(comment))?;
                }
                Ok(())
            }
            Statement::AlterDataMovementRule { if_exists, name, operation } => write!(f, "ALTER DATA MOVEMENT RULE{} {name} {operation}", if *if_exists { " IF EXISTS" } else { "" }),
            Statement::AlterDataMovementPolicy { if_exists, name, operation } => write!(f, "ALTER DATA MOVEMENT POLICY{} {name} {operation}", if *if_exists { " IF EXISTS" } else { "" }),
            Statement::DropDataMovementRule { if_exists, name } => write!(f, "DROP DATA MOVEMENT RULE{} {name}", if *if_exists { " IF EXISTS" } else { "" }),
            Statement::DescribeDataMovementRule { name } => write!(f, "DESCRIBE DATA MOVEMENT RULE {name}"),
            Statement::ShowDataMovementRules { show_options } => write!(f, "SHOW DATA MOVEMENT RULES{show_options}"),
            Statement::CreateDataMovementPolicy { or_replace, if_not_exists, name, enforce_rules, alert_rules, comment } => {
                write!(f, "CREATE{} DATA MOVEMENT POLICY{} {name}", if *or_replace { " OR REPLACE" } else { "" }, if *if_not_exists { " IF NOT EXISTS" } else { "" })?;
                for (label, rules) in [("ENFORCE_RULES", enforce_rules), ("ALERT_RULES", alert_rules)] {
                    if let Some(rules) = rules {
                        write!(f, " {label} = ({})", display_comma_separated(rules))?;
                    }
                }
                if let Some(comment) = comment { write!(f, " COMMENT = '{}'", value::escape_single_quote_string(comment))?; }
                Ok(())
            }
            Statement::DropDataMovementPolicy { if_exists, name } => write!(f, "DROP DATA MOVEMENT POLICY{} {name}", if *if_exists { " IF EXISTS" } else { "" }),
            Statement::DescribeDataMovementPolicy { name } => write!(f, "DESCRIBE DATA MOVEMENT POLICY {name}"),
            Statement::ShowDataMovementPolicies { show_options } => write!(f, "SHOW DATA MOVEMENT POLICIES{show_options}"),
            Statement::CreateFeaturePolicy { or_replace, if_not_exists, name, options } => {
                write!(f, "CREATE {}FEATURE POLICY {}{name}",
                    if *or_replace { "OR REPLACE " } else { "" },
                    if *if_not_exists { "IF NOT EXISTS " } else { "" })?;
                if !options.options.is_empty() {
                    write!(f, " {options}")?;
                }
                Ok(())
            }
            Statement::CreateIngressPolicy { or_replace, if_not_exists, name, comment, definition } => {
                write!(f, "CREATE {}INGRESS POLICY {}{name}",
                    if *or_replace { "OR REPLACE " } else { "" },
                    if *if_not_exists { "IF NOT EXISTS " } else { "" })?;
                if let Some(comment) = comment {
                    write!(f, " COMMENT = '{}'", value::escape_single_quote_string(comment))?;
                }
                if let Some(definition) = definition {
                    write!(f, " AS '{}'", value::escape_single_quote_string(definition))?;
                }
                Ok(())
            }
            Statement::AlterFeaturePolicy { if_exists, name, operation } => {
                write!(f, "ALTER FEATURE POLICY {}{name} {operation}", if *if_exists { "IF EXISTS " } else { "" })
            }
            Statement::DropFeaturePolicy { if_exists, name } => write!(f, "DROP FEATURE POLICY {}{name}", if *if_exists { "IF EXISTS " } else { "" }),
            Statement::DescribeFeaturePolicy { name } => write!(f, "DESCRIBE FEATURE POLICY {name}"),
            Statement::ShowFeaturePolicies { show_options, on_entity } => {
                write!(f, "SHOW FEATURE POLICIES{show_options}")?;
                if let Some(entity) = on_entity { write!(f, " ON {entity}")?; }
                Ok(())
            }
            Statement::AlterIngressPolicy {
                if_exists,
                name,
                operation,
            } => {
                write!(
                    f,
                    "ALTER INGRESS POLICY {}{name}",
                    if *if_exists { "IF EXISTS " } else { "" }
                )?;
                match operation {
                    AlterIngressPolicyOperation::Set { options, definition } => {
                        if let Some(options) = options {
                            f.write_str(" SET")?;
                            if !options.options.is_empty() {
                                write!(f, " {options}")?;
                            }
                        }
                        if let Some(definition) = definition {
                            write!(f, " AS '{}'", value::escape_escaped_string(definition))?;
                        }
                        Ok(())
                    }
                    AlterIngressPolicyOperation::Unset(properties) => {
                        write!(f, " UNSET {}", display_comma_separated(properties))
                    }
                }
            }
            Statement::DropIngressPolicy { if_exists, name } => write!(f, "DROP INGRESS POLICY {}{name}", if *if_exists { "IF EXISTS " } else { "" }),
            Statement::DescribeIngressPolicy { name } => write!(f, "DESCRIBE INGRESS POLICY {name}"),
            Statement::ShowIngressPolicies { show_options } => {
                write!(f, "SHOW INGRESS POLICIES{show_options}")
            }
            Statement::CreateMaintenancePolicy { or_replace, if_not_exists, name, options } => {
                write!(f, "CREATE {}MAINTENANCE POLICY {}{name}",
                    if *or_replace { "OR REPLACE " } else { "" },
                    if *if_not_exists { "IF NOT EXISTS " } else { "" })?;
                if !options.options.is_empty() {
                    write!(f, " {options}")?;
                }
                Ok(())
            }
            Statement::AlterMaintenancePolicy { if_exists, name, operation } => {
                write!(f, "ALTER MAINTENANCE POLICY {}{name} {operation}", if *if_exists { "IF EXISTS " } else { "" })
            }
            Statement::DropMaintenancePolicy { if_exists, name } => {
                write!(f, "DROP MAINTENANCE POLICY {}{name}", if *if_exists { "IF EXISTS " } else { "" })
            }
            Statement::DescribeMaintenancePolicy { name } => write!(f, "DESCRIBE MAINTENANCE POLICY {name}"),
            Statement::ShowMaintenancePolicies { show_options } => write!(f, "SHOW MAINTENANCE POLICIES{show_options}"),
            Statement::CreatePackagesPolicy { or_replace, if_not_exists, name, language, options } => {
                write!(f, "CREATE {}PACKAGES POLICY {}{name} LANGUAGE {language}",
                    if *or_replace { "OR REPLACE " } else { "" },
                    if *if_not_exists { "IF NOT EXISTS " } else { "" })?;
                if !options.options.is_empty() { write!(f, " {options}")?; }
                Ok(())
            },
            Statement::AlterPackagesPolicy { if_exists, name, operation } => write!(f, "ALTER PACKAGES POLICY {}{name} {operation}", if *if_exists { "IF EXISTS " } else { "" }),
            Statement::DropPackagesPolicy { if_exists, name } => write!(f, "DROP PACKAGES POLICY {}{name}", if *if_exists { "IF EXISTS " } else { "" }),
            Statement::DescribePackagesPolicy { name } => write!(f, "DESCRIBE PACKAGES POLICY {name}"),
            Statement::ShowPackagesPolicies { show_options } => write!(f, "SHOW PACKAGES POLICIES{show_options}"),
            Statement::CreateBackupPolicy {
                or_replace,
                or_alter,
                if_not_exists,
                with_retention_lock,
                name,
                tags,
                options,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}{or_alter}BACKUP POLICY {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    or_alter = if *or_alter { "OR ALTER " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if !tags.is_empty() {
                    write!(f, " WITH TAG ({})", display_comma_separated(tags))?;
                }
                if *with_retention_lock {
                    write!(f, " WITH RETENTION LOCK")?;
                }
                if !options.options.is_empty() {
                    write!(f, " {options}")?;
                }
                Ok(())
            }
            Statement::AlterSessionPolicy {
                if_exists,
                name,
                operation,
            } => {
                write!(
                    f,
                    "ALTER SESSION POLICY {if_exists}{name} {operation}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DropSessionPolicy { if_exists, name } => {
                write!(
                    f,
                    "DROP SESSION POLICY {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeSessionPolicy { name } => {
                write!(f, "DESCRIBE SESSION POLICY {name}")
            }
            Statement::ShowMultiPartyApprovalPolicies {
                show_options,
                on_account,
            } => {
                write!(f, "SHOW MULTI PARTY APPROVAL POLICIES{show_options}")?;
                if *on_account {
                    write!(f, " ON ACCOUNT")?;
                }
                Ok(())
            }
            Statement::ShowSessionPolicies {
                show_options,
                on_entity,
            } => {
                write!(f, "SHOW SESSION POLICIES{show_options}")?;
                if let Some(entity) = on_entity {
                    write!(f, " ON {entity}")?;
                }
                Ok(())
            }
            Statement::CreateAuthenticationPolicy {
                or_replace,
                or_alter,
                if_not_exists,
                name,
                options,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}AUTHENTICATION POLICY {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else if *or_alter { "OR ALTER " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if !options.options.is_empty() {
                    write!(f, " {options}")?;
                }
                Ok(())
            }
            Statement::AlterAuthenticationPolicy {
                if_exists,
                name,
                operation,
            } => {
                write!(
                    f,
                    "ALTER AUTHENTICATION POLICY {if_exists}{name} {operation}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DropAuthenticationPolicy { if_exists, name } => {
                write!(
                    f,
                    "DROP AUTHENTICATION POLICY {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeAuthenticationPolicy { name } => {
                write!(f, "DESCRIBE AUTHENTICATION POLICY {name}")
            }
            Statement::ShowAuthenticationPolicies {
                show_options,
                on_entity,
            } => {
                write!(f, "SHOW AUTHENTICATION POLICIES")?;
                if let Some(entity) = on_entity {
                    if let Some(
                        ShowStatementFilterPosition::Infix(filter)
                        | ShowStatementFilterPosition::Suffix(filter),
                    ) = &show_options.filter_position
                    {
                        write!(f, " {filter}")?;
                    }
                    write!(f, " ON {entity}")?;
                    if let Some(starts_with) = &show_options.starts_with {
                        write!(f, " STARTS WITH {starts_with}")?;
                    }
                    if let Some(limit) = &show_options.limit {
                        write!(f, " LIMIT {limit}")?;
                    }
                } else {
                    write!(f, "{show_options}")?;
                }
                Ok(())
            }
            Statement::AlterBackupPolicy { name, operation } => {
                write!(f, "ALTER BACKUP POLICY {name} {operation}")
            }
            Statement::DropBackupPolicy { if_exists, name } => {
                write!(
                    f,
                    "DROP BACKUP POLICY {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeBackupPolicy { name } => {
                write!(f, "DESCRIBE BACKUP POLICY {name}")
            }
            Statement::ShowBackupPolicies { show_options } => {
                write!(f, "SHOW BACKUP POLICIES{show_options}")
            }
            Statement::CreateBackupSet {
                or_replace,
                or_alter,
                if_not_exists,
                name,
                target_kind,
                target,
                backup_policy,
                with_tags,
                comment,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}{or_alter}BACKUP SET {if_not_exists}{name} FOR {target_kind} {target}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    or_alter = if *or_alter { "OR ALTER " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if let Some(policy) = backup_policy {
                    write!(f, " WITH BACKUP POLICY {policy}")?;
                }
                if let Some(tags) = with_tags {
                    write!(f, " WITH TAG ({})", display_comma_separated(tags))?;
                }
                if let Some(comment) = comment {
                    write!(f, " COMMENT = '{}'", value::escape_single_quote_string(comment))?;
                }
                Ok(())
            }
            Statement::AlterBackupSet { name, operation } => {
                write!(f, "ALTER BACKUP SET {name} {operation}")
            }
            Statement::DropBackupSet { if_exists, name } => {
                write!(
                    f,
                    "DROP BACKUP SET {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeBackupSet { name, snapshot } => {
                let spelling = if *snapshot { "SNAPSHOT" } else { "BACKUP" };
                write!(f, "DESCRIBE {spelling} SET {name}")
            }
            Statement::ShowBackupSets { show_options } => {
                write!(f, "SHOW BACKUP SETS{show_options}")
            }
            Statement::ShowBackups { backup_set, limit } => {
                write!(f, "SHOW BACKUPS IN BACKUP SET {backup_set}")?;
                if let Some(limit) = limit {
                    write!(f, " LIMIT {limit}")?;
                }
                Ok(())
            }
            Statement::CreateFromBackupSet {
                kind,
                or_replace,
                if_not_exists,
                name,
                backup_set,
                backup_id,
            } => write!(
                f,
                "CREATE {or_replace}{kind} {if_not_exists}{name} FROM BACKUP SET {backup_set} IDENTIFIER '{backup_id}'",
                or_replace = if *or_replace { "OR REPLACE " } else { "" },
                if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                backup_id = value::escape_single_quote_string(backup_id),
            ),
            Statement::CreateNetworkRule {
                or_replace,
                or_alter,
                if_not_exists,
                name,
                rule_type,
                mode,
                value_list,
                comment,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}{or_alter}NETWORK RULE {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    or_alter = if *or_alter { "OR ALTER " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if let Some(rule_type) = rule_type {
                    write!(f, " TYPE = {rule_type}")?;
                }
                if let Some(mode) = mode {
                    write!(f, " MODE = {mode}")?;
                }
                if let Some(values) = value_list {
                    write!(f, " VALUE_LIST = (")?;
                    for (i, v) in values.iter().enumerate() {
                        if i > 0 {
                            write!(f, ", ")?;
                        }
                        if let Some(entry) = v {
                            write!(f, "'{}'", value::escape_single_quote_string(entry))?;
                        } else {
                            write!(f, "NULL")?;
                        }
                    }
                    write!(f, ")")?;
                }
                if let Some(comment) = comment {
                    write!(
                        f,
                        " COMMENT = '{}'",
                        value::escape_single_quote_string(comment)
                    )?;
                }
                Ok(())
            }
            Statement::AlterNetworkRule {
                if_exists,
                name,
                operation,
            } => {
                write!(
                    f,
                    "ALTER NETWORK RULE {if_exists}{name} {operation}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DropNetworkRule { if_exists, name } => {
                write!(
                    f,
                    "DROP NETWORK RULE {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeNetworkRule { name } => {
                write!(f, "DESCRIBE NETWORK RULE {name}")
            }
            Statement::ShowNetworkRules { show_options } => {
                write!(f, "SHOW NETWORK RULES{show_options}")
            }
            Statement::CreateSnowflakeSecret {
                or_replace,
                or_alter,
                if_not_exists,
                name,
                options,
                tags,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}SECRET {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else if *or_alter { "OR ALTER " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if !options.options.is_empty() {
                    write!(f, " {options}")?;
                }
                if !tags.is_empty() {
                    write!(f, " WITH TAG ({})", display_comma_separated(tags))?;
                }
                Ok(())
            }
            Statement::CreateGitRepository { or_replace, if_not_exists, name, options, tags } => {
                write!(f, "CREATE {}GIT REPOSITORY {}{name}",
                    if *or_replace { "OR REPLACE " } else { "" },
                    if *if_not_exists { "IF NOT EXISTS " } else { "" })?;
                if !options.is_empty() {
                    write!(f, " {}", display_separated(options, " "))?;
                }
                if !tags.is_empty() {
                    write!(f, " TAG ({})", display_comma_separated(tags))?;
                }
                Ok(())
            }
            Statement::AlterGitRepository { if_exists, name, operation } => write!(f,
                "ALTER GIT REPOSITORY {}{name} {operation}", if *if_exists { "IF EXISTS " } else { "" }),
            Statement::DropGitRepository { if_exists, name } => write!(f,
                "DROP GIT REPOSITORY {}{name}", if *if_exists { "IF EXISTS " } else { "" }),
            Statement::FetchGitRepository { if_exists, name } => write!(f,
                "ALTER GIT REPOSITORY {}{name} FETCH", if *if_exists { "IF EXISTS " } else { "" }),
            Statement::DescribeGitRepository { name } => write!(f, "DESCRIBE GIT REPOSITORY {name}"),
            Statement::ShowGitRepositories { show_options } => write!(f, "SHOW GIT REPOSITORIES{show_options}"),
            Statement::CreateDataset { or_replace, if_not_exists, name } => write!(
                f, "CREATE {}DATASET {}{name}",
                if *or_replace { "OR REPLACE " } else { "" },
                if *if_not_exists { "IF NOT EXISTS " } else { "" },
            ),
            Statement::DatasetVersion { sql } => f.write_str(sql),
            Statement::DropDataset { if_exists, name } => write!(
                f, "DROP DATASET {}{name}", if *if_exists { "IF EXISTS " } else { "" },
            ),
            Statement::DropArtifact { if_exists, name } => write!(
                f, "DROP ARTIFACT {}{name}", if *if_exists { "IF EXISTS " } else { "" },
            ),
            Statement::CreateTaskGraph {
                or_replace,
                or_alter,
                if_not_exists,
                name,
                with_tags,
                roots,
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
            } => {
                write!(
                    f,
                    "CREATE {}{}TASK GRAPH {}{name}",
                    if *or_replace { "OR REPLACE " } else { "" },
                    if *or_alter { "OR ALTER " } else { "" },
                    if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if !with_tags.is_empty() {
                    write!(f, " WITH TAG ({})", display_comma_separated(with_tags))?;
                }
                if let Some(schedule) = schedule {
                    write!(
                        f,
                        " SCHEDULE = {}",
                        Value::SingleQuotedString(schedule.clone())
                    )?;
                }
                if !roots.is_empty() {
                    write!(f, " ROOTS = ({})", display_comma_separated(roots))?;
                }
                if let Some(finalizer) = finalizer {
                    write!(f, " FINALIZER = {finalizer}")?;
                }
                if let Some(policy) = overlap_policy {
                    write!(f, " OVERLAP_POLICY = {policy}")?;
                }
                if let Some(attempts) = task_auto_retry_attempts {
                    write!(f, " TASK_AUTO_RETRY_ATTEMPTS = {attempts}")?;
                }
                if let Some(failures) = suspend_task_after_num_failures {
                    write!(f, " SUSPEND_TASK_AFTER_NUM_FAILURES = {failures}")?;
                }
                if let Some(config) = config {
                    write!(
                        f,
                        " CONFIG = {}",
                        Value::SingleQuotedString(config.clone())
                    )?;
                }
                if let Some(comment) = comment {
                    write!(f, " COMMENT = {}", Value::SingleQuotedString(comment.clone()))?;
                }
                if let Some(integration) = error_integration {
                    write!(f, " ERROR_INTEGRATION = {integration}")?;
                }
                if let Some(integration) = success_integration {
                    write!(f, " SUCCESS_INTEGRATION = {integration}")?;
                }
                if !task_defaults.is_empty() {
                    write!(f, " TASK_DEFAULTS (")?;
                    display_comma_separated(task_defaults).fmt(f)?;
                    write!(f, ")")?;
                }
                if let Some(condition) = when_condition {
                    write!(f, " WHEN {condition}")?;
                }
                Ok(())
            }
            Statement::AlterTaskGraph {
                if_exists,
                name,
                operation,
            } => write!(
                f,
                "ALTER TASK GRAPH {}{name} {operation}",
                if *if_exists { "IF EXISTS " } else { "" },
            ),
            Statement::CreateStreamlit {
                or_replace,
                if_not_exists,
                name,
                from,
                options,
                tags,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}STREAMLIT {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if let Some(from) = from {
                    write!(f, " FROM '{}'", value::escape_single_quote_string(from))?;
                }
                if !options.is_empty() {
                    write!(f, " {}", display_separated(options, " "))?;
                }
                if !tags.is_empty() {
                    write!(f, " WITH TAG ({})", display_comma_separated(tags))?;
                }
                Ok(())
            }
            Statement::AlterStreamlit {
                if_exists,
                name,
                operation,
            } => write!(
                f,
                "ALTER STREAMLIT {if_exists}{name} {operation}",
                if_exists = if *if_exists { "IF EXISTS " } else { "" },
            ),
            Statement::DropStreamlit { if_exists, name } => {
                write!(
                    f,
                    "DROP STREAMLIT {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeStreamlit { name } => {
                write!(f, "DESCRIBE STREAMLIT {name}")
            }
            Statement::ShowStreamlitVersions { name, limit } => {
                write!(f, "SHOW VERSIONS IN STREAMLIT {name}")?;
                if let Some(limit) = limit {
                    write!(f, " LIMIT {limit}")?;
                }
                Ok(())
            }
            Statement::ExecuteStreamlit { name, args } => {
                write!(f, "EXECUTE STREAMLIT {name}({})", display_comma_separated(args))
            }
            Statement::ExecuteNotebook { name, args, .. } => {
                write!(f, "EXECUTE NOTEBOOK {name}({})", display_comma_separated(args))
            }
            Statement::ExecuteCodeBundle {
                name, source, legacy, options, specification, into, ..
            } => {
                write!(
                    f,
                    "EXECUTE {} ",
                    if *legacy { "NOTEBOOK PROJECT" } else { "CODE BUNDLE" }
                )?;
                if let Some(source) = source {
                    write!(f, "FROM {}", Value::SingleQuotedString(source.clone()))?;
                } else {
                    write!(f, "{name}")?;
                }
                for option in options {
                    write!(f, " {option}")?;
                }
                if let Some(specification) = specification {
                    write!(f, " WITH SPECIFICATION {specification}")?;
                }
                if let Some(into) = into {
                    write!(f, " INTO :{into}")?;
                }
                Ok(())
            }
            Statement::ShowAgents { show_options } => write!(f, "SHOW AGENTS{show_options}"),
            Statement::ShowStreamlits {
                terse,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}STREAMLITS{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                )
            }
            Statement::AlterSnowflakeSecret {
                if_exists,
                name,
                operation,
            } => {
                write!(
                    f,
                    "ALTER SECRET {if_exists}{name} {operation}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DropSnowflakeSecret { if_exists, name } => {
                write!(
                    f,
                    "DROP SECRET {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeSnowflakeSecret { name } => {
                write!(f, "DESCRIBE SECRET {name}")
            }
            Statement::ShowSnowflakeSecrets { show_options } => {
                write!(f, "SHOW SECRETS{show_options}")
            }
            Statement::CreateSnowflakeIndex {
                or_replace,
                if_not_exists,
                name,
                table_name,
                columns,
                include,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}INDEX {if_not_exists}{name} ON {table_name} ({columns})",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                    columns = display_comma_separated(columns),
                )?;
                if !include.is_empty() {
                    write!(f, " INCLUDE ({})", display_comma_separated(include))?;
                }
                Ok(())
            }
            Statement::ShowIndexes {
                terse,
                show_options,
            } => {
                write!(
                    f,
                    "SHOW {terse}INDEXES{show_options}",
                    terse = if *terse { "TERSE " } else { "" },
                )
            }
            Statement::ShowProcedures { user, show_options } => {
                write!(
                    f,
                    "SHOW {}PROCEDURES{show_options}",
                    if *user { "USER " } else { "" }
                )?;
                Ok(())
            }
            Statement::ShowConnections { filter } => {
                write!(f, "SHOW CONNECTIONS")?;
                if let Some(filter) = filter {
                    write!(f, " {filter}")?;
                }
                Ok(())
            }
            Statement::ShowShares { show_options } => {
                write!(f, "SHOW SHARES{show_options}")
            }
            Statement::CreateCatalogIntegration {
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
                enabled,
                refresh_interval_seconds,
                comment,
                ..
            } => {
                write!(
                    f,
                    "CREATE {or_replace}CATALOG INTEGRATION {if_not_exists}{name} \
                     CATALOG_SOURCE = {catalog_source} TABLE_FORMAT = {table_format}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if let Some(ref ns) = catalog_namespace {
                    write!(
                        f,
                        " CATALOG_NAMESPACE = '{}'",
                        value::escape_single_quote_string(ns)
                    )?;
                }
                for (keyword, value) in [
                    ("GLUE_AWS_ROLE_ARN", glue_aws_role_arn),
                    ("GLUE_CATALOG_ID", glue_catalog_id),
                    ("GLUE_REGION", glue_region),
                ] {
                    if let Some(value) = value {
                        write!(
                            f,
                            " {keyword} = '{}'",
                            value::escape_single_quote_string(value)
                        )?;
                    }
                }
                if let Some(ref cfg) = rest_config {
                    write!(f, " REST_CONFIG = ({cfg})")?;
                }
                if let Some(ref auth) = rest_authentication {
                    write!(f, " REST_AUTHENTICATION = ({auth})")?;
                }
                write!(f, " ENABLED = {}", if *enabled { "TRUE" } else { "FALSE" })?;
                if let Some(secs) = refresh_interval_seconds {
                    write!(f, " REFRESH_INTERVAL_SECONDS = {secs}")?;
                }
                if let Some(ref c) = comment {
                    write!(f, " COMMENT = '{}'", value::escape_single_quote_string(c))?;
                }
                Ok(())
            }
            Statement::DropCatalogIntegration { name, if_exists } => {
                write!(
                    f,
                    "DROP CATALOG INTEGRATION {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::ShowCatalogIntegrations { filter } => {
                write!(f, "SHOW CATALOG INTEGRATIONS")?;
                if let Some(ref filter) = filter {
                    write!(f, " {filter}")?;
                }
                Ok(())
            }
            Statement::CreateStorageIntegration {
                or_replace,
                if_not_exists,
                name,
                params,
                storage_locations,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}STORAGE INTEGRATION {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if !params.options.is_empty() {
                    write!(f, " {params}")?;
                }
                if let Some(locations) = storage_locations {
                    write!(f, " STORAGE_LOCATIONS=(")?;
                    for (index, location) in locations.iter().enumerate() {
                        if index > 0 {
                            write!(f, ", ")?;
                        }
                        write!(f, "({location})")?;
                    }
                    write!(f, ")")?;
                }
                Ok(())
            }
            Statement::AlterStorageIntegration {
                generic,
                name,
                if_exists,
                set_options,
                unset_options,
            } => {
                write!(
                    f,
                    "ALTER {storage}INTEGRATION {if_exists}{name}",
                    storage = if *generic { "" } else { "STORAGE " },
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )?;
                if unset_options.is_empty() {
                    write!(f, " SET")?;
                    if !set_options.options.is_empty() {
                        write!(f, " {set_options}")?;
                    }
                } else {
                    write!(f, " UNSET {}", display_comma_separated(unset_options))?;
                }
                Ok(())
            }
            Statement::DropStorageIntegration { name, if_exists } => {
                write!(
                    f,
                    "DROP STORAGE INTEGRATION {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeStorageIntegration { name } => {
                write!(f, "DESCRIBE STORAGE INTEGRATION {name}")
            }
            Statement::ShowStorageIntegrations { filter } => {
                write!(f, "SHOW STORAGE INTEGRATIONS")?;
                if let Some(ref filter) = filter {
                    write!(f, " {filter}")?;
                }
                Ok(())
            }
            Statement::CreateApiIntegration {
                or_replace,
                if_not_exists,
                name,
                params,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}API INTEGRATION {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if !params.options.is_empty() {
                    write!(f, " {params}")?;
                }
                Ok(())
            }
            Statement::AlterCatalogIntegration {
                name,
                if_exists,
                set_options,
            } => {
                write!(
                    f,
                    "ALTER CATALOG INTEGRATION {}{name} SET {set_options}",
                    if *if_exists { "IF EXISTS " } else { "" }
                )
            }
            Statement::AlterApiIntegration {
                name,
                if_exists,
                set_options,
                unset_options,
            } => {
                write!(
                    f,
                    "ALTER API INTEGRATION {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )?;
                if !unset_options.is_empty() {
                    write!(f, " UNSET {}", display_comma_separated(unset_options))?;
                } else {
                    write!(f, " SET")?;
                    if !set_options.options.is_empty() {
                        write!(f, " {set_options}")?;
                    }
                }
                Ok(())
            }
            Statement::DropApiIntegration { name, if_exists } => {
                write!(
                    f,
                    "DROP API INTEGRATION {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeApiIntegration { name } => {
                write!(f, "DESCRIBE API INTEGRATION {name}")
            }
            Statement::ShowApiIntegrations { filter } => {
                write!(f, "SHOW API INTEGRATIONS")?;
                if let Some(ref filter) = filter {
                    write!(f, " {filter}")?;
                }
                Ok(())
            }
            Statement::CreateSecurityIntegration {
                or_replace,
                if_not_exists,
                name,
                params,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}SECURITY INTEGRATION {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if !params.options.is_empty() {
                    write!(f, " {params}")?;
                }
                Ok(())
            }
            Statement::AlterSecurityIntegration {
                name,
                if_exists,
                set_options,
                unset_options,
            } => {
                write!(
                    f,
                    "ALTER SECURITY INTEGRATION {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )?;
                if unset_options.is_empty() {
                    write!(f, " SET")?;
                    if !set_options.options.is_empty() {
                        write!(f, " {set_options}")?;
                    }
                } else {
                    write!(f, " UNSET {}", display_comma_separated(unset_options))?;
                }
                Ok(())
            }
            Statement::DropSecurityIntegration { name, if_exists } => {
                write!(
                    f,
                    "DROP SECURITY INTEGRATION {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeSecurityIntegration { name } => {
                write!(f, "DESCRIBE SECURITY INTEGRATION {name}")
            }
            Statement::CreateNotificationIntegration {
                or_replace,
                if_not_exists,
                name,
                params,
                queues,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}NOTIFICATION INTEGRATION {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if !params.options.is_empty() {
                    write!(f, " {params}")?;
                }
                display_notification_queues(f, queues.as_deref())
            }
            Statement::AlterNotificationIntegration {
                name,
                if_exists,
                set_options,
                queues,
                unset_options,
            } => {
                write!(
                    f,
                    "ALTER NOTIFICATION INTEGRATION {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )?;
                if unset_options.is_empty() {
                    write!(f, " SET")?;
                    if !set_options.options.is_empty() {
                        write!(f, " {set_options}")?;
                    }
                    display_notification_queues(f, queues.as_deref())?;
                } else {
                    write!(f, " UNSET {}", display_comma_separated(unset_options))?;
                }
                Ok(())
            }
            Statement::DropNotificationIntegration { name, if_exists } => {
                write!(
                    f,
                    "DROP NOTIFICATION INTEGRATION {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeNotificationIntegration { name } => {
                write!(f, "DESCRIBE NOTIFICATION INTEGRATION {name}")
            }
            Statement::ShowNotificationIntegrations { filter } => {
                write!(f, "SHOW NOTIFICATION INTEGRATIONS")?;
                if let Some(ref filter) = filter {
                    write!(f, " {filter}")?;
                }
                Ok(())
            }
            Statement::ShowSecurityIntegrations { filter } => {
                write!(f, "SHOW SECURITY INTEGRATIONS")?;
                if let Some(ref filter) = filter {
                    write!(f, " {filter}")?;
                }
                Ok(())
            }
            Statement::CreateExternalAccessIntegration {
                or_replace,
                if_not_exists,
                name,
                allowed_network_rules,
                allowed_http_rules,
                allowed_api_authentication_integrations,
                allowed_authentication_secrets,
                enabled,
                comment,
            } => {
                write!(
                    f,
                    "CREATE {or_replace}EXTERNAL ACCESS INTEGRATION {if_not_exists}{name}",
                    or_replace = if *or_replace { "OR REPLACE " } else { "" },
                    if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
                )?;
                if let Some(rules) = allowed_network_rules {
                    write!(
                        f,
                        " ALLOWED_NETWORK_RULES = ({})",
                        display_comma_separated(rules)
                    )?;
                }
                if let Some(rules) = allowed_http_rules {
                    write!(f, " ALLOWED_HTTP_RULES = {rules}")?;
                }
                if let Some(list) = allowed_api_authentication_integrations {
                    write!(f, " ALLOWED_API_AUTHENTICATION_INTEGRATIONS = {list}")?;
                }
                if let Some(list) = allowed_authentication_secrets {
                    write!(f, " ALLOWED_AUTHENTICATION_SECRETS = {list}")?;
                }
                if let Some(enabled) = enabled {
                    write!(f, " ENABLED = {}", if *enabled { "TRUE" } else { "FALSE" })?;
                }
                if let Some(comment) = comment {
                    write!(f, " COMMENT = '{}'", value::escape_single_quote_string(comment))?;
                }
                Ok(())
            }
            Statement::AlterExternalAccessIntegration {
                name,
                if_exists,
                allowed_network_rules,
                allowed_api_authentication_integrations,
                allowed_authentication_secrets,
                enabled,
                comment,
                set_invalid,
                unset_options,
            } => {
                write!(
                    f,
                    "ALTER EXTERNAL ACCESS INTEGRATION {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )?;
                if !unset_options.is_empty() {
                    write!(f, " UNSET {}", display_comma_separated(unset_options))?;
                    return Ok(());
                }
                write!(f, " SET")?;
                if let Some(rules) = allowed_network_rules {
                    write!(
                        f,
                        " ALLOWED_NETWORK_RULES = ({})",
                        display_comma_separated(rules)
                    )?;
                }
                if let Some(list) = allowed_api_authentication_integrations {
                    write!(f, " ALLOWED_API_AUTHENTICATION_INTEGRATIONS = {list}")?;
                }
                if let Some(list) = allowed_authentication_secrets {
                    write!(f, " ALLOWED_AUTHENTICATION_SECRETS = {list}")?;
                }
                if let Some(enabled) = enabled {
                    write!(f, " ENABLED = {}", if *enabled { "TRUE" } else { "FALSE" })?;
                }
                if let Some(comment) = comment {
                    match comment {
                        Some(comment) => write!(
                            f,
                            " COMMENT = '{}'",
                            value::escape_single_quote_string(comment)
                        )?,
                        None => write!(f, " COMMENT = NULL")?,
                    }
                }
                for prop in set_invalid {
                    write!(f, " {prop} = <invalid>")?;
                }
                Ok(())
            }
            Statement::DropExternalAccessIntegration { name, if_exists } => {
                write!(
                    f,
                    "DROP EXTERNAL ACCESS INTEGRATION {if_exists}{name}",
                    if_exists = if *if_exists { "IF EXISTS " } else { "" },
                )
            }
            Statement::DescribeExternalAccessIntegration { name } => {
                write!(f, "DESCRIBE EXTERNAL ACCESS INTEGRATION {name}")
            }
            Statement::ShowExternalAccessIntegrations { filter } => {
                write!(f, "SHOW EXTERNAL ACCESS INTEGRATIONS")?;
                if let Some(ref filter) = filter {
                    write!(f, " {filter}")?;
                }
                Ok(())
            }
            Statement::DescribeIntegration { name } => {
                write!(f, "DESCRIBE INTEGRATION {name}")
            }
            Statement::ShowIntegrations { filter } => {
                write!(f, "SHOW INTEGRATIONS")?;
                if let Some(ref filter) = filter {
                    write!(f, " {filter}")?;
                }
                Ok(())
            }
            Statement::ShowOpenflowRuntimeIntegrations { filter }
            | Statement::ShowOpenflowDataPlaneIntegrations { filter } => {
                let family = if matches!(self, Statement::ShowOpenflowRuntimeIntegrations { .. }) {
                    "RUNTIME"
                } else {
                    "DATA PLANE"
                };
                write!(f, "SHOW OPENFLOW {family} INTEGRATIONS")?;
                if let Some(filter) = filter {
                    write!(f, " {filter}")?;
                }
                Ok(())
            }
            Statement::ShowCortexBaseModels { show_options } => {
                write!(f, "SHOW CORTEX BASE MODELS{show_options}")
            }
            Statement::ShowOpenflowConnectorDefinitions {
                like,
                starts_with,
                limit,
                limit_from,
            } => {
                f.write_str("SHOW OPENFLOW CONNECTOR DEFINITIONS")?;
                if let Some(like) = like {
                    write!(f, " LIKE '{}'", value::escape_single_quote_string(like))?;
                }
                if let Some(starts_with) = starts_with {
                    write!(f, " STARTS WITH {starts_with}")?;
                }
                if let Some(limit) = limit {
                    write!(f, " LIMIT {limit}")?;
                }
                if let Some(limit_from) = limit_from {
                    write!(f, " FROM {limit_from}")?;
                }
                Ok(())
            }
            Statement::CopyIntoSnowflake {
                kind,
                into,
                into_columns,
                from_obj,
                from_obj_alias,
                from_obj_args,
                stage_params,
                from_transformations,
                from_query,
                files,
                pattern,
                file_format,
                copy_options,
                copy_options_wrapped,
                validation_mode,
                partition,
            } => {
                let verb = match kind {
                    CopyIntoSnowflakeKind::Files => "COPY FILES INTO",
                    CopyIntoSnowflakeKind::Table | CopyIntoSnowflakeKind::Location => "COPY INTO",
                };
                write!(f, "{verb} {into}")?;
                if *kind == CopyIntoSnowflakeKind::Location {
                    write!(f, "{stage_params}")?;
                }
                if let Some(into_columns) = into_columns {
                    write!(f, " ({})", display_comma_separated(into_columns))?;
                }
                if let Some(from_transformations) = from_transformations {
                    // Data load with transformation
                    if let Some(from_stage) = from_obj {
                        write!(
                            f,
                            " FROM (SELECT {} FROM {}{}",
                            display_separated(from_transformations, ", "),
                            from_stage,
                            stage_params
                        )?;
                        if let Some(args) = from_obj_args {
                            write!(f, " ({})", display_comma_separated(&args.args))?;
                        }
                    }
                    if let Some(from_obj_alias) = from_obj_alias {
                        write!(f, " AS {from_obj_alias}")?;
                    }
                    write!(f, ")")?;
                } else if let Some(from_obj) = from_obj {
                    // Standard data load
                    write!(f, " FROM {from_obj}")?;
                    if *kind == CopyIntoSnowflakeKind::Table {
                        write!(f, "{stage_params}")?;
                    }
                    if let Some(args) = from_obj_args {
                        write!(f, " ({})", display_comma_separated(&args.args))?;
                    }
                    if let Some(from_obj_alias) = from_obj_alias {
                        write!(f, " AS {from_obj_alias}")?;
                    }
                } else if let Some(from_query) = from_query {
                    // Data unload from query
                    write!(f, " FROM ({from_query})")?;
                }

                if let Some(files) = files {
                    write!(f, " FILES = ({})", display_separated(files, ", "))?;
                }
                if let Some(pattern) = pattern {
                    write!(f, " PATTERN = {pattern}")?;
                }
                if let Some(partition) = partition {
                    write!(f, " PARTITION BY {partition}")?;
                }
                if !file_format.options.is_empty() {
                    write!(f, " FILE_FORMAT=({file_format})")?;
                }
                if !copy_options.options.is_empty() {
                    if *kind == CopyIntoSnowflakeKind::Table && *copy_options_wrapped {
                        write!(f, " COPY_OPTIONS=({copy_options})")?;
                    } else {
                        write!(f, " {copy_options}")?;
                    }
                }
                if let Some(validation_mode) = validation_mode {
                    write!(f, " VALIDATION_MODE = {validation_mode}")?;
                }
                Ok(())
            }
            Statement::CreateType {
                name,
                representation,
            } => {
                write!(f, "CREATE ")?;
                if matches!(representation, Some(UserDefinedTypeRepresentation::Alias { or_replace: true, .. })) {
                    write!(f, "OR REPLACE ")?;
                }
                write!(f, "TYPE ")?;
                if matches!(representation, Some(UserDefinedTypeRepresentation::Alias { if_not_exists: true, .. })) {
                    write!(f, "IF NOT EXISTS ")?;
                }
                write!(f, "{name}")?;
                if let Some(repr) = representation {
                    write!(f, " {repr}")?;
                }
                Ok(())
            }
            Statement::DescribeType { name } => write!(f, "DESCRIBE TYPE {name}"),
            Statement::Pragma { name, value, is_eq } => {
                write!(f, "PRAGMA {name}")?;
                if let Some(value) = value {
                    if *is_eq {
                        write!(f, " = {value}")?;
                    } else {
                        write!(f, "({value})")?;
                    }
                }
                Ok(())
            }
            Statement::Lock(lock) => lock.fmt(f),
            Statement::LockTables { tables } => {
                write!(f, "LOCK TABLES {}", display_comma_separated(tables))
            }
            Statement::UnlockTables => {
                write!(f, "UNLOCK TABLES")
            }
            Statement::Unload {
                query,
                query_text,
                to,
                auth,
                with,
                options,
            } => {
                write!(f, "UNLOAD(")?;
                if let Some(query) = query {
                    write!(f, "{query}")?;
                }
                if let Some(query_text) = query_text {
                    write!(f, "'{query_text}'")?;
                }
                write!(f, ") TO {to}")?;
                if let Some(auth) = auth {
                    write!(f, " IAM_ROLE {auth}")?;
                }
                if !with.is_empty() {
                    write!(f, " WITH ({})", display_comma_separated(with))?;
                }
                if !options.is_empty() {
                    write!(f, " {}", display_separated(options, " "))?;
                }
                Ok(())
            }
            Statement::OptimizeTable {
                name,
                has_table_keyword,
                on_cluster,
                partition,
                include_final,
                deduplicate,
                predicate,
                zorder,
            } => {
                write!(f, "OPTIMIZE")?;
                if *has_table_keyword {
                    write!(f, " TABLE")?;
                }
                write!(f, " {name}")?;
                if let Some(on_cluster) = on_cluster {
                    write!(f, " ON CLUSTER {on_cluster}")?;
                }
                if let Some(partition) = partition {
                    write!(f, " {partition}")?;
                }
                if *include_final {
                    write!(f, " FINAL")?;
                }
                if let Some(deduplicate) = deduplicate {
                    write!(f, " {deduplicate}")?;
                }
                if let Some(predicate) = predicate {
                    write!(f, " WHERE {predicate}")?;
                }
                if let Some(zorder) = zorder {
                    write!(f, " ZORDER BY ({})", display_comma_separated(zorder))?;
                }
                Ok(())
            }
            Statement::LISTEN { channel } => {
                write!(f, "LISTEN {channel}")?;
                Ok(())
            }
            Statement::UNLISTEN { channel } => {
                write!(f, "UNLISTEN {channel}")?;
                Ok(())
            }
            Statement::Do(s) => write!(f, "{s}"),
            Statement::NOTIFY { channel, payload } => {
                write!(f, "NOTIFY {channel}")?;
                if let Some(payload) = payload {
                    write!(f, ", '{payload}'")?;
                }
                Ok(())
            }
            Statement::RenameTable(rename_tables) => {
                write!(f, "RENAME TABLE {}", display_comma_separated(rename_tables))
            }
            Statement::RaisError {
                message,
                severity,
                state,
                arguments,
                options,
            } => {
                write!(f, "RAISERROR({message}, {severity}, {state}")?;
                if !arguments.is_empty() {
                    write!(f, ", {}", display_comma_separated(arguments))?;
                }
                write!(f, ")")?;
                if !options.is_empty() {
                    write!(f, " WITH {}", display_comma_separated(options))?;
                }
                Ok(())
            }
            Statement::Throw(s) => write!(f, "{s}"),
            Statement::Print(s) => write!(f, "{s}"),
            Statement::WaitFor(s) => write!(f, "{s}"),
            Statement::Return(r) => write!(f, "{r}"),
            Statement::List(command) => write!(f, "LIST {command}"),
            Statement::Put {
                source,
                stage,
                options,
            } => {
                write!(f, "PUT '{source}' {stage}")?;
                if !options.options.is_empty() {
                    write!(f, " {options}")?;
                }
                Ok(())
            }
            Statement::Remove(command) => write!(f, "REMOVE {command}"),
            Statement::ExportData(e) => write!(f, "{e}"),
            Statement::CreateUser(s) => write!(f, "{s}"),
            Statement::CreateOrganizationUser(user) => user.fmt_with_kind(f, "ORGANIZATION USER"),
            Statement::CreateOrganizationUserGroup { if_not_exists, name, is_grantable } => {
                write!(f, "CREATE ORGANIZATION USER GROUP ")?;
                if *if_not_exists {
                    write!(f, "IF NOT EXISTS ")?;
                }
                write!(f, "{name}")?;
                if let Some(value) = is_grantable {
                    write!(f, " IS_GRANTABLE = {}", if *value { "TRUE" } else { "FALSE" })?;
                }
                Ok(())
            }
            Statement::AlterOrganizationUserGroup { if_exists, name, operation } => {
                write!(f, "ALTER ORGANIZATION USER GROUP ")?;
                if *if_exists {
                    write!(f, "IF EXISTS ")?;
                }
                write!(f, "{name} {operation}")
            }
            Statement::DropOrganizationUserGroup { if_exists, name } => {
                write!(f, "DROP ORGANIZATION USER GROUP ")?;
                if *if_exists {
                    write!(f, "IF EXISTS ")?;
                }
                write!(f, "{name}")
            }
            Statement::AlterOrganizationUser(user) => user.fmt_with_kind(f, "ORGANIZATION USER"),
            Statement::DropOrganizationUser { if_exists, name } => {
                write!(f, "DROP ORGANIZATION USER ")?;
                if *if_exists {
                    write!(f, "IF EXISTS ")?;
                }
                write!(f, "{name}")
            }
            Statement::AlterSchema(s) => write!(f, "{s}"),
            Statement::AlterCatalogLinkedWriteMode { name, if_exists, value } => {
                write!(f, "ALTER DATABASE ")?;
                if *if_exists {
                    write!(f, "IF EXISTS ")?;
                }
                write!(f, "{name} UPDATE LINKED_CATALOG SET ALLOWED_WRITE_OPERATIONS = {value}")
            }
            Statement::Vacuum(s) => write!(f, "{s}"),
            Statement::AlterUser(s) => write!(f, "{s}"),
            Statement::Reset(s) => write!(f, "{s}"),
            Statement::RefreshMaterializedView(s) => write!(f, "{s}"),
            Statement::Assignment { target, value } => write!(f, "{target} := {value}"),
            Statement::Let {
                name,
                data_type,
                value,
            } => {
                write!(f, "LET {name}")?;
                if let Some(dt) = data_type {
                    write!(f, " {dt}")?;
                }
                write!(f, " := {value}")
            }
            Statement::Null => write!(f, "NULL"),
            Statement::PutGetFiles { get } => {
                write!(f, "{}", if *get { "GET" } else { "PUT" })
            }
            Statement::BareCall(function) => write!(f, "{function}"),
        }
    }
}

/// Can use to describe options in create sequence or table column type identity
/// ```sql
/// [ AS data_type ] [ INCREMENT [ BY ] increment ]
///     [ MINVALUE minvalue | NO MINVALUE ] [ MAXVALUE maxvalue | NO MAXVALUE ]
///     [ START [ WITH ] start ] [ CACHE cache ] [ [ NO ] CYCLE ]
///     [ OWNED BY { table_name.column_name | NONE } ]
/// ```
///
/// The options form an unordered list, so they are stored in the order written.
/// `AS` and `OWNED BY` are only accepted by `CREATE SEQUENCE`, not by an
/// identity column.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum SequenceOptions {
    /// `AS <data_type>` option.
    DataType(DataType),
    /// `INCREMENT [BY] <expr>` option; second value indicates presence of `BY` keyword.
    IncrementBy(Expr, bool),
    /// `MINVALUE <expr>` or `NO MINVALUE`.
    MinValue(Option<Expr>),
    /// `MAXVALUE <expr>` or `NO MAXVALUE`.
    MaxValue(Option<Expr>),
    /// `START [WITH] <expr>`; second value indicates presence of `WITH`.
    StartWith(Expr, bool),
    /// `CACHE <expr>` option.
    Cache(Expr),
    /// `CYCLE` or `NO CYCLE` option.
    Cycle(bool),
    /// `OWNED BY <object_name>`, or `OWNED BY NONE` when no target is given.
    OwnedBy(Option<ObjectName>),
    /// `ORDER` or `NOORDER` option (Snowflake); `true` = `ORDER`, `false` = `NOORDER`.
    Order(bool),
}

impl fmt::Display for SequenceOptions {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SequenceOptions::DataType(data_type) => {
                write!(f, " AS {data_type}")
            }
            SequenceOptions::IncrementBy(increment, by) => {
                write!(
                    f,
                    " INCREMENT{by} {increment}",
                    by = if *by { " BY" } else { "" },
                    increment = increment
                )
            }
            SequenceOptions::MinValue(Some(expr)) => {
                write!(f, " MINVALUE {expr}")
            }
            SequenceOptions::MinValue(None) => {
                write!(f, " NO MINVALUE")
            }
            SequenceOptions::MaxValue(Some(expr)) => {
                write!(f, " MAXVALUE {expr}")
            }
            SequenceOptions::MaxValue(None) => {
                write!(f, " NO MAXVALUE")
            }
            SequenceOptions::StartWith(start, with) => {
                write!(
                    f,
                    " START{with} {start}",
                    with = if *with { " WITH" } else { "" },
                    start = start
                )
            }
            SequenceOptions::Cache(cache) => {
                write!(f, " CACHE {}", *cache)
            }
            SequenceOptions::Cycle(no) => {
                write!(f, " {}CYCLE", if *no { "NO " } else { "" })
            }
            SequenceOptions::OwnedBy(Some(object_name)) => {
                write!(f, " OWNED BY {object_name}")
            }
            SequenceOptions::OwnedBy(None) => {
                write!(f, " OWNED BY NONE")
            }
            SequenceOptions::Order(order) => {
                write!(f, " {}", if *order { "ORDER" } else { "NOORDER" })
            }
        }
    }
}

/// Assignment for a `SET` statement (name [=|TO] value)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct SetAssignment {
    /// Optional context scope (e.g., SESSION or LOCAL).
    pub scope: Option<ContextModifier>,
    /// Assignment target name.
    pub name: ObjectName,
    /// Assigned expression value.
    pub value: Expr,
}

impl fmt::Display for SetAssignment {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{}{} = {}",
            self.scope.map(|s| format!("{s}")).unwrap_or_default(),
            self.name,
            self.value
        )
    }
}

/// Target of a `TRUNCATE TABLE` command
///
/// Note this is its own struct because `visit_relation` requires an `ObjectName` (not a `Vec<ObjectName>`)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TruncateTableTarget {
    /// name of the table being truncated
    #[cfg_attr(feature = "visitor", visit(with = "visit_relation"))]
    pub name: ObjectName,
    /// Postgres-specific option: explicitly exclude descendants (also default without ONLY)
    /// ```sql
    /// TRUNCATE TABLE ONLY name
    /// ```
    /// <https://www.postgresql.org/docs/current/sql-truncate.html>
    pub only: bool,
    /// Postgres-specific option: asterisk after table name to explicitly indicate descendants
    /// ```sql
    /// TRUNCATE TABLE name [ * ]
    /// ```
    /// <https://www.postgresql.org/docs/current/sql-truncate.html>
    pub has_asterisk: bool,
}

impl fmt::Display for TruncateTableTarget {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.only {
            write!(f, "ONLY ")?;
        };
        write!(f, "{}", self.name)?;
        if self.has_asterisk {
            write!(f, " *")?;
        };
        Ok(())
    }
}

/// A `LOCK` statement.
///
/// See <https://www.postgresql.org/docs/current/sql-lock.html>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Lock {
    /// List of tables to lock.
    pub tables: Vec<LockTableTarget>,
    /// Lock mode.
    pub lock_mode: Option<LockTableMode>,
    /// Whether `NOWAIT` was specified.
    pub nowait: bool,
}

impl fmt::Display for Lock {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "LOCK TABLE {}", display_comma_separated(&self.tables))?;
        if let Some(lock_mode) = &self.lock_mode {
            write!(f, " IN {lock_mode} MODE")?;
        }
        if self.nowait {
            write!(f, " NOWAIT")?;
        }
        Ok(())
    }
}

/// Target of a `LOCK TABLE` command
///
/// See <https://www.postgresql.org/docs/current/sql-lock.html>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct LockTableTarget {
    /// Name of the table being locked.
    #[cfg_attr(feature = "visitor", visit(with = "visit_relation"))]
    pub name: ObjectName,
    /// Whether `ONLY` was specified to exclude descendant tables.
    pub only: bool,
    /// Whether `*` was specified to explicitly include descendant tables.
    pub has_asterisk: bool,
}

impl fmt::Display for LockTableTarget {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.only {
            write!(f, "ONLY ")?;
        }
        write!(f, "{}", self.name)?;
        if self.has_asterisk {
            write!(f, " *")?;
        }
        Ok(())
    }
}

/// PostgreSQL lock modes for `LOCK TABLE`.
///
/// See <https://www.postgresql.org/docs/current/sql-lock.html>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum LockTableMode {
    /// `ACCESS SHARE`
    AccessShare,
    /// `ROW SHARE`
    RowShare,
    /// `ROW EXCLUSIVE`
    RowExclusive,
    /// `SHARE UPDATE EXCLUSIVE`
    ShareUpdateExclusive,
    /// `SHARE`
    Share,
    /// `SHARE ROW EXCLUSIVE`
    ShareRowExclusive,
    /// `EXCLUSIVE`
    Exclusive,
    /// `ACCESS EXCLUSIVE`
    AccessExclusive,
}

impl fmt::Display for LockTableMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::AccessShare => "ACCESS SHARE",
            Self::RowShare => "ROW SHARE",
            Self::RowExclusive => "ROW EXCLUSIVE",
            Self::ShareUpdateExclusive => "SHARE UPDATE EXCLUSIVE",
            Self::Share => "SHARE",
            Self::ShareRowExclusive => "SHARE ROW EXCLUSIVE",
            Self::Exclusive => "EXCLUSIVE",
            Self::AccessExclusive => "ACCESS EXCLUSIVE",
        };
        write!(f, "{text}")
    }
}

/// PostgreSQL identity option for TRUNCATE table
/// [ RESTART IDENTITY | CONTINUE IDENTITY ]
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum TruncateIdentityOption {
    /// Restart identity values (RESTART IDENTITY).
    Restart,
    /// Continue identity values (CONTINUE IDENTITY).
    Continue,
}

/// Cascade/restrict option for Postgres TRUNCATE table, MySQL GRANT/REVOKE, etc.
/// [ CASCADE | RESTRICT ]
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CascadeOption {
    /// Apply cascading action (e.g., CASCADE).
    Cascade,
    /// Restrict the action (e.g., RESTRICT).
    Restrict,
}

impl Display for CascadeOption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CascadeOption::Cascade => write!(f, "CASCADE"),
            CascadeOption::Restrict => write!(f, "RESTRICT"),
        }
    }
}

/// Transaction started with [ TRANSACTION | WORK | TRAN ]
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum BeginTransactionKind {
    /// Standard `TRANSACTION` keyword.
    Transaction,
    /// Alternate `WORK` keyword.
    Work,
    /// MSSQL shorthand `TRAN` keyword.
    /// See <https://learn.microsoft.com/en-us/sql/t-sql/language-elements/begin-transaction-transact-sql>
    Tran,
}

impl Display for BeginTransactionKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            BeginTransactionKind::Transaction => write!(f, "TRANSACTION"),
            BeginTransactionKind::Work => write!(f, "WORK"),
            BeginTransactionKind::Tran => write!(f, "TRAN"),
        }
    }
}

/// Can use to describe options in  create sequence or table column type identity
/// [ MINVALUE minvalue | NO MINVALUE ] [ MAXVALUE maxvalue | NO MAXVALUE ]
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum MinMaxValue {
    /// Clause is not specified.
    Empty,
    /// NO MINVALUE / NO MAXVALUE.
    None,
    /// `MINVALUE <expr>` / `MAXVALUE <expr>`.
    Some(Expr),
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
#[non_exhaustive]
/// Behavior to apply for `INSERT` when a conflict occurs.
pub enum OnInsert {
    /// ON DUPLICATE KEY UPDATE (MySQL when the key already exists, then execute an update instead)
    DuplicateKeyUpdate(Vec<Assignment>),
    /// ON CONFLICT is a PostgreSQL and Sqlite extension
    OnConflict(OnConflict),
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Optional aliases for `INSERT` targets: row alias and optional column aliases.
pub struct InsertAliases {
    /// Row alias (table-style alias) for the inserted values.
    pub row_alias: ObjectName,
    /// Optional list of column aliases for the inserted values.
    pub col_aliases: Option<Vec<Ident>>,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Optional alias for an `INSERT` table; i.e. the table to be inserted into
pub struct TableAliasWithoutColumns {
    /// `true` if the aliases was explicitly introduced with the "AS" keyword
    pub explicit: bool,
    /// the alias name itself
    pub alias: Ident,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// `ON CONFLICT` clause representation.
pub struct OnConflict {
    /// Optional conflict target specifying columns or constraint.
    pub conflict_target: Option<ConflictTarget>,
    /// Action to take when a conflict occurs.
    pub action: OnConflictAction,
}
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Target specification for an `ON CONFLICT` clause.
pub enum ConflictTarget {
    /// Target specified as a list of columns, optionally followed by
    /// `WHERE index_predicate`, which lets a partial unique index be inferred as the arbiter:
    /// `ON CONFLICT (a) WHERE b > 0 DO ...`. PostgreSQL and SQLite both accept the predicate.
    ///
    /// See <https://www.postgresql.org/docs/current/sql-insert.html>
    /// and <https://www.sqlite.org/lang_upsert.html>
    Columns {
        /// The columns of the conflict target.
        columns: Vec<Ident>,
        /// The `WHERE index_predicate` after the columns, if any.
        predicate: Option<Expr>,
    },
    /// Target specified as a named constraint.
    OnConstraint(ObjectName),
}
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Action to perform when an `ON CONFLICT` target is matched.
pub enum OnConflictAction {
    /// Do nothing on conflict.
    DoNothing,
    /// Perform an update on conflict.
    DoUpdate(DoUpdate),
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Details for `DO UPDATE` action of an `ON CONFLICT` clause.
pub struct DoUpdate {
    /// Column assignments to perform on update.
    pub assignments: Vec<Assignment>,
    /// Optional WHERE clause limiting the update.
    pub selection: Option<Expr>,
}

impl fmt::Display for OnInsert {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::DuplicateKeyUpdate(expr) => write!(
                f,
                " ON DUPLICATE KEY UPDATE {}",
                display_comma_separated(expr)
            ),
            Self::OnConflict(o) => write!(f, "{o}"),
        }
    }
}
impl fmt::Display for OnConflict {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, " ON CONFLICT")?;
        if let Some(target) = &self.conflict_target {
            write!(f, "{target}")?;
        }
        write!(f, " {}", self.action)
    }
}
impl fmt::Display for ConflictTarget {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConflictTarget::Columns { columns, predicate } => {
                write!(f, "({})", display_comma_separated(columns))?;
                if let Some(predicate) = predicate {
                    write!(f, " WHERE {predicate}")?;
                }
                Ok(())
            }
            ConflictTarget::OnConstraint(name) => write!(f, " ON CONSTRAINT {name}"),
        }
    }
}
impl fmt::Display for OnConflictAction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::DoNothing => write!(f, "DO NOTHING"),
            Self::DoUpdate(do_update) => {
                write!(f, "DO UPDATE")?;
                if !do_update.assignments.is_empty() {
                    write!(
                        f,
                        " SET {}",
                        display_comma_separated(&do_update.assignments)
                    )?;
                }
                if let Some(selection) = &do_update.selection {
                    write!(f, " WHERE {selection}")?;
                }
                Ok(())
            }
        }
    }
}

/// Privileges granted in a GRANT statement or revoked in a REVOKE statement.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum Privileges {
    /// All privileges applicable to the object type
    All {
        /// Optional keyword from the spec, ignored in practice
        with_privileges_keyword: bool,
        /// Optional list of columns, as in PostgreSQL `GRANT ALL (col) ON t`.
        columns: Option<Vec<Ident>>,
    },
    /// Specific privileges (e.g. `SELECT`, `INSERT`)
    Actions(Vec<Action>),
}

impl fmt::Display for Privileges {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Privileges::All {
                with_privileges_keyword,
                columns,
            } => {
                use crate::ast::ddl::display_option;
                write!(
                    f,
                    "ALL{}{}",
                    if *with_privileges_keyword {
                        " PRIVILEGES"
                    } else {
                        ""
                    },
                    display_option(" (", ")", &columns.as_deref().map(display_comma_separated))
                )
            }
            Privileges::Actions(actions) => {
                write!(f, "{}", display_comma_separated(actions))
            }
        }
    }
}

/// Specific direction for FETCH statement
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum FetchDirection {
    /// Fetch a specific count of rows.
    Count {
        /// The limit value for the count.
        limit: ValueWithSpan,
    },
    /// Fetch the next row.
    Next,
    /// Fetch the prior row.
    Prior,
    /// Fetch the first row.
    First,
    /// Fetch the last row.
    Last,
    /// Fetch an absolute row by index.
    Absolute {
        /// The absolute index value.
        limit: ValueWithSpan,
    },
    /// Fetch a row relative to the current position.
    Relative {
        /// The relative offset value.
        limit: ValueWithSpan,
    },
    /// Fetch all rows.
    All,
    // FORWARD
    // FORWARD count
    /// Fetch forward by an optional limit.
    Forward {
        /// Optional forward limit.
        limit: Option<ValueWithSpan>,
    },
    /// Fetch all forward rows.
    ForwardAll,
    // BACKWARD
    // BACKWARD count
    /// Fetch backward by an optional limit.
    Backward {
        /// Optional backward limit.
        limit: Option<ValueWithSpan>,
    },
    /// Fetch all backward rows.
    BackwardAll,
}

impl fmt::Display for FetchDirection {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FetchDirection::Count { limit } => f.write_str(&limit.to_string())?,
            FetchDirection::Next => f.write_str("NEXT")?,
            FetchDirection::Prior => f.write_str("PRIOR")?,
            FetchDirection::First => f.write_str("FIRST")?,
            FetchDirection::Last => f.write_str("LAST")?,
            FetchDirection::Absolute { limit } => {
                f.write_str("ABSOLUTE ")?;
                f.write_str(&limit.to_string())?;
            }
            FetchDirection::Relative { limit } => {
                f.write_str("RELATIVE ")?;
                f.write_str(&limit.to_string())?;
            }
            FetchDirection::All => f.write_str("ALL")?,
            FetchDirection::Forward { limit } => {
                f.write_str("FORWARD")?;

                if let Some(l) = limit {
                    f.write_str(" ")?;
                    f.write_str(&l.to_string())?;
                }
            }
            FetchDirection::ForwardAll => f.write_str("FORWARD ALL")?,
            FetchDirection::Backward { limit } => {
                f.write_str("BACKWARD")?;

                if let Some(l) = limit {
                    f.write_str(" ")?;
                    f.write_str(&l.to_string())?;
                }
            }
            FetchDirection::BackwardAll => f.write_str("BACKWARD ALL")?,
        };

        Ok(())
    }
}

/// The "position" for a FETCH statement.
///
/// [MsSql](https://learn.microsoft.com/en-us/sql/t-sql/language-elements/fetch-transact-sql)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum FetchPosition {
    /// Use `FROM <pos>` position specifier.
    From,
    /// Use `IN <pos>` position specifier.
    In,
}

impl fmt::Display for FetchPosition {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FetchPosition::From => f.write_str("FROM")?,
            FetchPosition::In => f.write_str("IN")?,
        };

        Ok(())
    }
}

/// A privilege on a database object (table, sequence, etc.).
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum Action {
    /// Add a search optimization.
    AddSearchOptimization,
    /// Apply an `APPLY` operation with a specific type.
    Apply {
        /// The type of apply operation.
        apply_type: ActionApplyType,
    },
    /// Apply a budget operation.
    ApplyBudget,
    /// Attach a listing.
    AttachListing,
    /// Attach a policy.
    AttachPolicy,
    /// Audit operation.
    Audit,
    /// Bind a service endpoint.
    BindServiceEndpoint,
    /// Connect permission.
    Connect,
    /// Create action, optionally specifying an object type.
    Create {
        /// Optional object type to create.
        obj_type: Option<ActionCreateObjectType>,
    },
    /// Actions related to database roles.
    DatabaseRole {
        /// The role name.
        role: ObjectName,
    },
    /// Membership in an application-scoped role.
    ApplicationRole {
        /// The role name.
        role: ObjectName,
    },
    /// Delete permission.
    Delete,
    /// Drop permission.
    Drop,
    /// Evolve schema permission.
    EvolveSchema,
    /// Exec action (execute) with optional object type.
    Exec {
        /// Optional execute object type.
        obj_type: Option<ActionExecuteObjectType>,
    },
    /// Execute action with optional object type.
    Execute {
        /// Optional execute object type.
        obj_type: Option<ActionExecuteObjectType>,
    },
    /// Failover operation.
    Failover,
    /// Use imported privileges.
    ImportedPrivileges,
    /// Import a share.
    ImportShare,
    /// Insert rows with optional column list.
    Insert {
        /// Optional list of target columns for insert.
        columns: Option<Vec<Ident>>,
    },
    /// Maintain permission.
    Maintain,
    /// Manage operation with a specific manage type.
    Manage {
        /// The specific manage sub-type.
        manage_type: ActionManageType,
    },
    /// Manage releases.
    ManageReleases,
    /// Manage versions.
    ManageVersions,
    /// Modify operation with an optional modify type.
    Modify {
        /// The optional modify sub-type.
        modify_type: Option<ActionModifyType>,
    },
    /// Monitor operation with an optional monitor type.
    Monitor {
        /// The optional monitor sub-type.
        monitor_type: Option<ActionMonitorType>,
    },
    /// Operate permission.
    Operate,
    /// Override share restrictions.
    OverrideShareRestrictions,
    /// Ownership permission.
    Ownership,
    /// Purchase a data exchange listing.
    PurchaseDataExchangeListing,

    /// Read access.
    Read,
    /// Write access.
    Write,
    /// Read session-level access.
    ReadSession,
    /// A Snowflake account privilege whose spelling is stored verbatim.
    SnowflakePrivilege(String),
    /// Use a named AI function.
    UseAiFunction {
        /// The function name.
        name: ObjectName,
    },
    /// References with optional column list.
    References {
        /// Optional list of referenced column identifiers.
        columns: Option<Vec<Ident>>,
    },
    /// Reference usage permission (Snowflake share grants).
    ReferenceUsage,
    /// Replication permission.
    Replicate,
    /// Resolve all references.
    ResolveAll,
    /// Role-related permission with target role name.
    Role {
        /// The target role name.
        role: ObjectName,
    },
    /// Select permission with optional column list.
    Select {
        /// Optional list of selected columns.
        columns: Option<Vec<Ident>>,
    },
    /// Temporary object permission.
    Temporary,
    /// Trigger-related permission.
    Trigger,
    /// Truncate permission.
    Truncate,
    /// Update permission with optional affected columns.
    Update {
        /// Optional list of columns affected by update.
        columns: Option<Vec<Ident>>,
    },
    /// Usage permission.
    Usage,
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Action::AddSearchOptimization => f.write_str("ADD SEARCH OPTIMIZATION")?,
            Action::Apply { apply_type } => write!(f, "APPLY {apply_type}")?,
            Action::ApplyBudget => f.write_str("APPLYBUDGET")?,
            Action::AttachListing => f.write_str("ATTACH LISTING")?,
            Action::AttachPolicy => f.write_str("ATTACH POLICY")?,
            Action::Audit => f.write_str("AUDIT")?,
            Action::BindServiceEndpoint => f.write_str("BIND SERVICE ENDPOINT")?,
            Action::Connect => f.write_str("CONNECT")?,
            Action::Create { obj_type } => {
                f.write_str("CREATE")?;
                if let Some(obj_type) = obj_type {
                    write!(f, " {obj_type}")?
                }
            }
            Action::DatabaseRole { role } => write!(f, "DATABASE ROLE {role}")?,
            Action::ApplicationRole { role } => write!(f, "APPLICATION ROLE {role}")?,
            Action::Delete => f.write_str("DELETE")?,
            Action::Drop => f.write_str("DROP")?,
            Action::EvolveSchema => f.write_str("EVOLVE SCHEMA")?,
            Action::Exec { obj_type } => {
                f.write_str("EXEC")?;
                if let Some(obj_type) = obj_type {
                    write!(f, " {obj_type}")?
                }
            }
            Action::Execute { obj_type } => {
                f.write_str("EXECUTE")?;
                if let Some(obj_type) = obj_type {
                    write!(f, " {obj_type}")?
                }
            }
            Action::Failover => f.write_str("FAILOVER")?,
            Action::ImportedPrivileges => f.write_str("IMPORTED PRIVILEGES")?,
            Action::ImportShare => f.write_str("IMPORT SHARE")?,
            Action::Insert { .. } => f.write_str("INSERT")?,
            Action::Maintain => f.write_str("MAINTAIN")?,
            Action::Manage { manage_type } => write!(f, "MANAGE {manage_type}")?,
            Action::ManageReleases => f.write_str("MANAGE RELEASES")?,
            Action::ManageVersions => f.write_str("MANAGE VERSIONS")?,
            Action::Modify { modify_type } => {
                write!(f, "MODIFY")?;
                if let Some(modify_type) = modify_type {
                    write!(f, " {modify_type}")?;
                }
            }
            Action::Monitor { monitor_type } => {
                write!(f, "MONITOR")?;
                if let Some(monitor_type) = monitor_type {
                    write!(f, " {monitor_type}")?
                }
            }
            Action::Operate => f.write_str("OPERATE")?,
            Action::OverrideShareRestrictions => f.write_str("OVERRIDE SHARE RESTRICTIONS")?,
            Action::Ownership => f.write_str("OWNERSHIP")?,
            Action::PurchaseDataExchangeListing => f.write_str("PURCHASE DATA EXCHANGE LISTING")?,
            Action::Read => f.write_str("READ")?,
            Action::Write => f.write_str("WRITE")?,
            Action::ReadSession => f.write_str("READ SESSION")?,
            Action::SnowflakePrivilege(privilege) => f.write_str(privilege)?,
            Action::UseAiFunction { name } => write!(f, "USE AI FUNCTION {name}")?,
            Action::References { .. } => f.write_str("REFERENCES")?,
            Action::ReferenceUsage => f.write_str("REFERENCE_USAGE")?,
            Action::Replicate => f.write_str("REPLICATE")?,
            Action::ResolveAll => f.write_str("RESOLVE ALL")?,
            Action::Role { role } => write!(f, "ROLE {role}")?,
            Action::Select { .. } => f.write_str("SELECT")?,
            Action::Temporary => f.write_str("TEMPORARY")?,
            Action::Trigger => f.write_str("TRIGGER")?,
            Action::Truncate => f.write_str("TRUNCATE")?,
            Action::Update { .. } => f.write_str("UPDATE")?,
            Action::Usage => f.write_str("USAGE")?,
        };
        match self {
            Action::Insert { columns }
            | Action::References { columns }
            | Action::Select { columns }
            | Action::Update { columns } => {
                if let Some(columns) = columns {
                    write!(f, " ({})", display_comma_separated(columns))?;
                }
            }
            _ => (),
        };
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// See <https://docs.snowflake.com/en/sql-reference/sql/grant-privilege>
/// under `globalPrivileges` in the `CREATE` privilege.
pub enum ActionCreateObjectType {
    /// An account-level object.
    Account,
    /// An agent object.
    Agent,
    /// An alert object.
    Alert,
    /// An application object.
    Application,
    /// An application package object.
    ApplicationPackage,
    /// A compute pool object.
    ComputePool,
    /// An MCP server object.
    McpServer,
    /// A data exchange listing.
    DataExchangeListing,
    /// A listing.
    Listing,
    /// An organization profile.
    OrganizationProfile,
    /// A preview application.
    PreviewApplication,
    /// A class object identified by a qualified name, e.g.
    /// `CREATE SNOWFLAKE.ML.ANOMALY_DETECTION`.
    Class(ObjectName),
    /// A database object.
    Database,
    /// A database role object.
    DatabaseRole,
    /// An external table object.
    ExternalTable,
    /// An external volume object.
    ExternalVolume,
    /// A failover group object.
    FailoverGroup,
    /// A function object.
    Function,
    /// A procedure object.
    Procedure,
    /// An integration object.
    Integration,
    /// A network policy object.
    NetworkPolicy,
    /// An organization listing.
    OrganiationListing,
    /// A replication group object.
    ReplicationGroup,
    /// A role object.
    Role,
    /// A schema object.
    Schema,
    /// A share object.
    Share,
    /// A table object.
    Table,
    /// A task object.
    Task,
    /// A view object.
    View,
    /// A user object.
    User,
    /// A warehouse object.
    Warehouse,
}

impl fmt::Display for ActionCreateObjectType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ActionCreateObjectType::Account => write!(f, "ACCOUNT"),
            ActionCreateObjectType::Agent => write!(f, "AGENT"),
            ActionCreateObjectType::Alert => write!(f, "ALERT"),
            ActionCreateObjectType::Application => write!(f, "APPLICATION"),
            ActionCreateObjectType::ApplicationPackage => write!(f, "APPLICATION PACKAGE"),
            ActionCreateObjectType::ComputePool => write!(f, "COMPUTE POOL"),
            ActionCreateObjectType::McpServer => write!(f, "MCP SERVER"),
            ActionCreateObjectType::DataExchangeListing => write!(f, "DATA EXCHANGE LISTING"),
            ActionCreateObjectType::Listing => write!(f, "LISTING"),
            ActionCreateObjectType::OrganizationProfile => write!(f, "ORGANIZATION PROFILE"),
            ActionCreateObjectType::PreviewApplication => write!(f, "PREVIEW APPLICATION"),
            ActionCreateObjectType::Class(name) => write!(f, "{name}"),
            ActionCreateObjectType::Database => write!(f, "DATABASE"),
            ActionCreateObjectType::DatabaseRole => write!(f, "DATABASE ROLE"),
            ActionCreateObjectType::ExternalTable => write!(f, "EXTERNAL TABLE"),
            ActionCreateObjectType::ExternalVolume => write!(f, "EXTERNAL VOLUME"),
            ActionCreateObjectType::FailoverGroup => write!(f, "FAILOVER GROUP"),
            ActionCreateObjectType::Function => write!(f, "FUNCTION"),
            ActionCreateObjectType::Procedure => write!(f, "PROCEDURE"),
            ActionCreateObjectType::Integration => write!(f, "INTEGRATION"),
            ActionCreateObjectType::NetworkPolicy => write!(f, "NETWORK POLICY"),
            ActionCreateObjectType::OrganiationListing => write!(f, "ORGANIZATION LISTING"),
            ActionCreateObjectType::ReplicationGroup => write!(f, "REPLICATION GROUP"),
            ActionCreateObjectType::Role => write!(f, "ROLE"),
            ActionCreateObjectType::Schema => write!(f, "SCHEMA"),
            ActionCreateObjectType::Share => write!(f, "SHARE"),
            ActionCreateObjectType::Table => write!(f, "TABLE"),
            ActionCreateObjectType::Task => write!(f, "TASK"),
            ActionCreateObjectType::View => write!(f, "VIEW"),
            ActionCreateObjectType::User => write!(f, "USER"),
            ActionCreateObjectType::Warehouse => write!(f, "WAREHOUSE"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// See <https://docs.snowflake.com/en/sql-reference/sql/grant-privilege>
/// under `globalPrivileges` in the `APPLY` privilege.
pub enum ActionApplyType {
    /// Apply an aggregation policy.
    AggregationPolicy,
    /// Apply an authentication policy.
    AuthenticationPolicy,
    /// Apply a join policy.
    JoinPolicy,
    /// Apply a contact.
    Contact,
    /// Apply a masking policy.
    MaskingPolicy,
    /// Apply a packages policy.
    PackagesPolicy,
    /// Apply a password policy.
    PasswordPolicy,
    /// Apply a projection policy.
    ProjectionPolicy,
    /// Apply a row access policy.
    RowAccessPolicy,
    /// Apply a session policy.
    SessionPolicy,
    /// Apply a storage lifecycle policy.
    StorageLifecyclePolicy,
    /// Apply a tag.
    Tag,
    /// Apply a tokenization policy.
    TokenizationPolicy,
}

impl fmt::Display for ActionApplyType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ActionApplyType::AggregationPolicy => write!(f, "AGGREGATION POLICY"),
            ActionApplyType::AuthenticationPolicy => write!(f, "AUTHENTICATION POLICY"),
            ActionApplyType::JoinPolicy => write!(f, "JOIN POLICY"),
            ActionApplyType::Contact => write!(f, "CONTACT"),
            ActionApplyType::MaskingPolicy => write!(f, "MASKING POLICY"),
            ActionApplyType::PackagesPolicy => write!(f, "PACKAGES POLICY"),
            ActionApplyType::PasswordPolicy => write!(f, "PASSWORD POLICY"),
            ActionApplyType::ProjectionPolicy => write!(f, "PROJECTION POLICY"),
            ActionApplyType::RowAccessPolicy => write!(f, "ROW ACCESS POLICY"),
            ActionApplyType::SessionPolicy => write!(f, "SESSION POLICY"),
            ActionApplyType::StorageLifecyclePolicy => write!(f, "STORAGE LIFECYCLE POLICY"),
            ActionApplyType::Tag => write!(f, "TAG"),
            ActionApplyType::TokenizationPolicy => write!(f, "TOKENIZATION POLICY"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// See <https://docs.snowflake.com/en/sql-reference/sql/grant-privilege>
/// under `globalPrivileges` in the `EXECUTE` privilege.
pub enum ActionExecuteObjectType {
    /// Alert object.
    Alert,
    /// Data metric function object.
    DataMetricFunction,
    /// Managed alert object.
    ManagedAlert,
    /// Managed task object.
    ManagedTask,
    /// Task object.
    Task,
}

impl fmt::Display for ActionExecuteObjectType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ActionExecuteObjectType::Alert => write!(f, "ALERT"),
            ActionExecuteObjectType::DataMetricFunction => write!(f, "DATA METRIC FUNCTION"),
            ActionExecuteObjectType::ManagedAlert => write!(f, "MANAGED ALERT"),
            ActionExecuteObjectType::ManagedTask => write!(f, "MANAGED TASK"),
            ActionExecuteObjectType::Task => write!(f, "TASK"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// See <https://docs.snowflake.com/en/sql-reference/sql/grant-privilege>
/// under `globalPrivileges` in the `MANAGE` privilege.
pub enum ActionManageType {
    /// Account support cases management.
    AccountSupportCases,
    /// Data quality management.
    DataQuality,
    /// Event sharing management.
    EventSharing,
    /// Grants management.
    Grants,
    /// Listing auto-fulfillment management.
    ListingAutoFulfillment,
    /// Organization support cases management.
    OrganizationSupportCases,
    /// Share target management.
    ShareTarget,
    /// User support cases management.
    UserSupportCases,
    /// Warehouses management.
    Warehouses,
}

impl fmt::Display for ActionManageType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ActionManageType::AccountSupportCases => write!(f, "ACCOUNT SUPPORT CASES"),
            ActionManageType::DataQuality => write!(f, "DATA QUALITY"),
            ActionManageType::EventSharing => write!(f, "EVENT SHARING"),
            ActionManageType::Grants => write!(f, "GRANTS"),
            ActionManageType::ListingAutoFulfillment => write!(f, "LISTING AUTO FULFILLMENT"),
            ActionManageType::OrganizationSupportCases => write!(f, "ORGANIZATION SUPPORT CASES"),
            ActionManageType::ShareTarget => write!(f, "SHARE TARGET"),
            ActionManageType::UserSupportCases => write!(f, "USER SUPPORT CASES"),
            ActionManageType::Warehouses => write!(f, "WAREHOUSES"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// See <https://docs.snowflake.com/en/sql-reference/sql/grant-privilege>
/// under `globalPrivileges` in the `MODIFY` privilege.
pub enum ActionModifyType {
    /// Modify log level.
    LogLevel,
    /// Modify trace level.
    TraceLevel,
    /// Modify session log level.
    SessionLogLevel,
    /// Modify session trace level.
    SessionTraceLevel,
}

impl fmt::Display for ActionModifyType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ActionModifyType::LogLevel => write!(f, "LOG LEVEL"),
            ActionModifyType::TraceLevel => write!(f, "TRACE LEVEL"),
            ActionModifyType::SessionLogLevel => write!(f, "SESSION LOG LEVEL"),
            ActionModifyType::SessionTraceLevel => write!(f, "SESSION TRACE LEVEL"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// See <https://docs.snowflake.com/en/sql-reference/sql/grant-privilege>
/// under `globalPrivileges` in the `MONITOR` privilege.
pub enum ActionMonitorType {
    /// Monitor execution.
    Execution,
    /// Monitor security.
    Security,
    /// Monitor usage.
    Usage,
}

impl fmt::Display for ActionMonitorType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ActionMonitorType::Execution => write!(f, "EXECUTION"),
            ActionMonitorType::Security => write!(f, "SECURITY"),
            ActionMonitorType::Usage => write!(f, "USAGE"),
        }
    }
}

/// The principal that receives the privileges
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct Grantee {
    /// The category/type of grantee (role, user, share, etc.).
    pub grantee_type: GranteesType,
    /// Optional name of the grantee (identifier or user@host).
    pub name: Option<GranteeName>,
}

impl fmt::Display for Grantee {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let keyword = match self.grantee_type {
            GranteesType::Role => "ROLE",
            GranteesType::Share => "SHARE",
            GranteesType::ApplicationPackageShare => "SHARE IN APPLICATION PACKAGE",
            GranteesType::User => "USER",
            GranteesType::Group => "GROUP",
            GranteesType::Public => "PUBLIC",
            GranteesType::DatabaseRole => "DATABASE ROLE",
            GranteesType::Application => "APPLICATION",
            GranteesType::ApplicationRole => "APPLICATION ROLE",
            GranteesType::None => "",
        };
        f.write_str(keyword)?;
        if let Some(name) = &self.name {
            if !keyword.is_empty() {
                f.write_str(" ")?;
            }
            name.fmt(f)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// The kind of principal receiving privileges.
pub enum GranteesType {
    /// A role principal.
    Role,
    /// A share principal.
    Share,
    /// The implicit share belonging to an application package.
    ApplicationPackageShare,
    /// A user principal.
    User,
    /// A group principal.
    Group,
    /// The public principal.
    Public,
    /// A database role principal.
    DatabaseRole,
    /// An application principal.
    Application,
    /// An application role principal.
    ApplicationRole,
    /// No specific principal (e.g. `NONE`).
    None,
}

/// Users/roles designated in a GRANT/REVOKE
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum GranteeName {
    /// A bare identifier
    ObjectName(ObjectName),
    /// A MySQL user/host pair such as 'root'@'%'
    UserHost {
        /// The user identifier portion.
        user: Ident,
        /// The host identifier portion.
        host: Ident,
    },
}

impl fmt::Display for GranteeName {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            GranteeName::ObjectName(name) => name.fmt(f),
            GranteeName::UserHost { user, host } => {
                write!(f, "{user}@{host}")
            }
        }
    }
}

/// Objects on which privileges are granted in a GRANT statement.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum GrantObjects {
    /// Grant privileges on `ALL SEQUENCES IN SCHEMA <schema_name> [, ...]`
    AllSequencesInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `ALL TABLES IN SCHEMA <schema_name> [, ...]`
    AllTablesInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `ALL VIEWS IN SCHEMA <schema_name> [, ...]`
    AllViewsInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `ALL MATERIALIZED VIEWS IN SCHEMA <schema_name> [, ...]`
    AllMaterializedViewsInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `ALL EXTERNAL TABLES IN SCHEMA <schema_name> [, ...]`
    AllExternalTablesInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `ALL FUNCTIONS IN SCHEMA <schema_name> [, ...]`
    AllFunctionsInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `ALL PROCEDURES IN SCHEMA <schema_name> [, ...]`
    AllProceduresInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `ALL ROUTINES IN SCHEMA <schema_name> [, ...]`
    AllRoutinesInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `FUTURE SCHEMAS IN DATABASE <database_name> [, ...]`
    FutureSchemasInDatabase {
        /// The target database names.
        databases: Vec<ObjectName>,
    },
    /// Grant privileges on `FUTURE TABLES IN SCHEMA <schema_name> [, ...]`
    FutureTablesInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `FUTURE VIEWS IN SCHEMA <schema_name> [, ...]`
    FutureViewsInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `FUTURE EXTERNAL TABLES IN SCHEMA <schema_name> [, ...]`
    FutureExternalTablesInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `FUTURE MATERIALIZED VIEWS IN SCHEMA <schema_name> [, ...]`
    FutureMaterializedViewsInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `FUTURE SEQUENCES IN SCHEMA <schema_name> [, ...]`
    FutureSequencesInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `ALL SCHEMAS IN DATABASE <database_name> [, ...]`
    AllSchemasInDatabase {
        /// The target database names.
        databases: Vec<ObjectName>,
    },
    /// Grant privileges on `ALL TABLES IN DATABASE <database_name> [, ...]`
    AllTablesInDatabase {
        /// The target database names.
        databases: Vec<ObjectName>,
    },
    /// Grant privileges on `ALL STAGES IN SCHEMA <schema_name> [, ...]`
    AllStagesInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `ALL FILE FORMATS IN SCHEMA <schema_name> [, ...]`
    AllFileFormatsInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `ALL SECRETS IN SCHEMA <schema_name> [, ...]`
    AllSecretsInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `FUTURE TABLES IN DATABASE <database_name> [, ...]`
    FutureTablesInDatabase {
        /// The target database names.
        databases: Vec<ObjectName>,
    },
    /// Grant privileges on `FUTURE STAGES IN SCHEMA <schema_name> [, ...]`
    FutureStagesInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `FUTURE FILE FORMATS IN SCHEMA <schema_name> [, ...]`
    FutureFileFormatsInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `FUTURE SECRETS IN SCHEMA <schema_name> [, ...]`
    FutureSecretsInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `FUTURE FUNCTIONS IN SCHEMA <schema_name> [, ...]`
    FutureFunctionsInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on `FUTURE PROCEDURES IN SCHEMA <schema_name> [, ...]`
    FutureProceduresInSchema {
        /// The target schema names.
        schemas: Vec<ObjectName>,
    },
    /// Grant privileges on specific databases
    Databases(Vec<ObjectName>),
    /// Grant privileges on application packages
    ApplicationPackages(Vec<ObjectName>),
    /// Grant privileges on specific schemas
    Schemas(Vec<ObjectName>),
    /// Grant privileges on specific sequences
    Sequences(Vec<ObjectName>),
    /// Grant privileges on specific tables
    Tables(Vec<ObjectName>),
    /// Grant privileges on specific dynamic tables.
    DynamicTables(Vec<ObjectName>),
    /// Grant privileges on a named DCM project.
    DcmProject(ObjectName),
    /// Grant privileges on a named Openflow connector.
    OpenflowConnector(ObjectName),
    /// Grant privileges on a named Openflow deployment.
    OpenflowDeployment(ObjectName),
    /// Grant privileges on a named Openflow runtime.
    OpenflowRuntime(ObjectName),
    /// Grant privileges on a named HTTP rule.
    HttpRule(ObjectName),
    /// Grant privileges on specific views
    Views(Vec<ObjectName>),
    /// Grant privileges on specific materialized views
    MaterializedViews(Vec<ObjectName>),
    /// Grant privileges on specific semantic views
    SemanticViews(Vec<ObjectName>),
    /// Grant privileges on specific warehouses
    Warehouses(Vec<ObjectName>),
    /// Grant privileges on specific integrations
    Integrations(Vec<ObjectName>),
    /// Grant privileges on resource monitors
    ResourceMonitors(Vec<ObjectName>),
    /// Grant privileges on users
    Users(Vec<ObjectName>),
    /// Grant privileges on specific stages
    Stages(Vec<ObjectName>),
    /// Grant privileges on specific file formats
    FileFormats(Vec<ObjectName>),
    /// Grant privileges on specific secrets
    Secrets(Vec<ObjectName>),
    /// Grant privileges on compute pools
    ComputePools(Vec<ObjectName>),
    /// Grant privileges on connections
    Connections(Vec<ObjectName>),
    /// Grant privileges on failover groups
    FailoverGroup(Vec<ObjectName>),
    /// Grant privileges on replication group
    ReplicationGroup(Vec<ObjectName>),
    /// Grant privileges on external volumes
    ExternalVolumes(Vec<ObjectName>),
    /// Grant privileges on procedures, each with an optional argument list.
    ///
    /// For example:
    /// `GRANT USAGE ON PROCEDURE foo(varchar) TO ROLE role1`
    Procedures(Vec<FunctionDesc>),
    /// Grant privileges on functions, each with an optional argument list.
    ///
    /// For example:
    /// `GRANT EXECUTE ON FUNCTION foo(p_id uuid), bar() TO role1`
    Functions(Vec<FunctionDesc>),
    /// Grant privileges on routines, which name functions and procedures alike.
    ///
    /// For example:
    /// `GRANT EXECUTE ON ROUTINE foo(p_id uuid), bar() TO role1`
    ///
    /// [PostgreSQL](https://www.postgresql.org/docs/current/sql-grant.html)
    Routines(Vec<FunctionDesc>),
    /// `GRANT … ON {ALL|FUTURE} <plural-kind> IN {SCHEMA|DATABASE} <name>[, …]`
    /// for the schema-extensible object kinds the per-variant enumeration can't
    /// scale to (STREAMLITS, DATASETS, IMAGE REPOSITORIES, MODEL MONITORS,
    /// AGENTS, MCP SERVERS, SEMANTIC VIEWS). The kind is carried as data rather
    /// than as one enum variant per (scope × kind × container) combination.
    AllOrFutureKind {
        /// `true` for `FUTURE`, `false` for `ALL`.
        is_future: bool,
        /// The plural object keyword as written (`STREAMLITS`, `IMAGE REPOSITORIES`).
        plural: String,
        /// The store's `granted_on`/`object_type` spelling real Snowflake reports
        /// (`STREAMLIT`, `IMAGE_REPOSITORY`, `CORTEX_AGENT`, …).
        object_type: String,
        /// `SCHEMA` or `DATABASE`.
        container_type: String,
        /// The container object names.
        containers: Vec<ObjectName>,
    },

    /// `GRANT … ON SNOWFLAKE INTELLIGENCE <name>[, …]` — an account-level
    /// object grant target. `granted_on` is `SNOWFLAKE_INTELLIGENCE`.
    SnowflakeIntelligence(Vec<ObjectName>),

    /// `GRANT … ON TAG <name>[, …]`. `granted_on` is `TAG`.
    Tags(Vec<ObjectName>),

    /// `GRANT … ON ALERT <name>[, …]`. `granted_on` is `ALERT`.
    Alerts(Vec<ObjectName>),

    /// `GRANT … ON STREAMLIT <name>[, …]`. `granted_on` is `STREAMLIT`.
    Streamlits(Vec<ObjectName>),

    /// `GRANT … ON ARTIFACT <name>` — a Snowflake Intelligence Artifact,
    /// addressed by its external UUID. Distinct from an Artifact Repository.
    Artifacts(Ident),
}

impl fmt::Display for GrantObjects {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            GrantObjects::Sequences(sequences) => {
                write!(f, "SEQUENCE {}", display_comma_separated(sequences))
            }
            GrantObjects::Databases(databases) => {
                write!(f, "DATABASE {}", display_comma_separated(databases))
            }
            GrantObjects::Schemas(schemas) => {
                write!(f, "SCHEMA {}", display_comma_separated(schemas))
            }
            GrantObjects::Tables(tables) => {
                write!(f, "{}", display_comma_separated(tables))
            }
            GrantObjects::DynamicTables(tables) => {
                write!(f, "DYNAMIC TABLE {}", display_comma_separated(tables))
            }
            GrantObjects::DcmProject(name) => write!(f, "DCM PROJECT {name}"),
            GrantObjects::OpenflowConnector(name) => write!(f, "OPENFLOW CONNECTOR {name}"),
            GrantObjects::OpenflowDeployment(name) => write!(f, "OPENFLOW DEPLOYMENT {name}"),
            GrantObjects::OpenflowRuntime(name) => write!(f, "OPENFLOW RUNTIME {name}"),
            GrantObjects::HttpRule(name) => write!(f, "HTTP RULE {name}"),
            GrantObjects::Views(views) => {
                write!(f, "VIEW {}", display_comma_separated(views))
            }
            GrantObjects::MaterializedViews(views) => {
                write!(f, "MATERIALIZED VIEW {}", display_comma_separated(views))
            }
            GrantObjects::SemanticViews(views) => {
                write!(f, "SEMANTIC VIEW {}", display_comma_separated(views))
            }
            GrantObjects::Warehouses(warehouses) => {
                write!(f, "WAREHOUSE {}", display_comma_separated(warehouses))
            }
            GrantObjects::Integrations(integrations) => {
                write!(f, "INTEGRATION {}", display_comma_separated(integrations))
            }
            GrantObjects::AllSequencesInSchema { schemas } => {
                write!(
                    f,
                    "ALL SEQUENCES IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::AllTablesInSchema { schemas } => {
                write!(
                    f,
                    "ALL TABLES IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::AllExternalTablesInSchema { schemas } => {
                write!(
                    f,
                    "ALL EXTERNAL TABLES IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::AllViewsInSchema { schemas } => {
                write!(
                    f,
                    "ALL VIEWS IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::AllMaterializedViewsInSchema { schemas } => {
                write!(
                    f,
                    "ALL MATERIALIZED VIEWS IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::AllFunctionsInSchema { schemas } => {
                write!(
                    f,
                    "ALL FUNCTIONS IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::AllProceduresInSchema { schemas } => {
                write!(
                    f,
                    "ALL PROCEDURES IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::AllRoutinesInSchema { schemas } => {
                write!(
                    f,
                    "ALL ROUTINES IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::FutureSchemasInDatabase { databases } => {
                write!(
                    f,
                    "FUTURE SCHEMAS IN DATABASE {}",
                    display_comma_separated(databases)
                )
            }
            GrantObjects::FutureTablesInSchema { schemas } => {
                write!(
                    f,
                    "FUTURE TABLES IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::FutureExternalTablesInSchema { schemas } => {
                write!(
                    f,
                    "FUTURE EXTERNAL TABLES IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::FutureViewsInSchema { schemas } => {
                write!(
                    f,
                    "FUTURE VIEWS IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::FutureMaterializedViewsInSchema { schemas } => {
                write!(
                    f,
                    "FUTURE MATERIALIZED VIEWS IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::FutureSequencesInSchema { schemas } => {
                write!(
                    f,
                    "FUTURE SEQUENCES IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::AllSchemasInDatabase { databases } => {
                write!(
                    f,
                    "ALL SCHEMAS IN DATABASE {}",
                    display_comma_separated(databases)
                )
            }
            GrantObjects::AllTablesInDatabase { databases } => {
                write!(
                    f,
                    "ALL TABLES IN DATABASE {}",
                    display_comma_separated(databases)
                )
            }
            GrantObjects::AllStagesInSchema { schemas } => {
                write!(
                    f,
                    "ALL STAGES IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::AllFileFormatsInSchema { schemas } => {
                write!(
                    f,
                    "ALL FILE FORMATS IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::AllSecretsInSchema { schemas } => {
                write!(
                    f,
                    "ALL SECRETS IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::FutureTablesInDatabase { databases } => {
                write!(
                    f,
                    "FUTURE TABLES IN DATABASE {}",
                    display_comma_separated(databases)
                )
            }
            GrantObjects::FutureStagesInSchema { schemas } => {
                write!(
                    f,
                    "FUTURE STAGES IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::FutureFileFormatsInSchema { schemas } => {
                write!(
                    f,
                    "FUTURE FILE FORMATS IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::FutureSecretsInSchema { schemas } => {
                write!(
                    f,
                    "FUTURE SECRETS IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::FutureFunctionsInSchema { schemas } => {
                write!(
                    f,
                    "FUTURE FUNCTIONS IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::FutureProceduresInSchema { schemas } => {
                write!(
                    f,
                    "FUTURE PROCEDURES IN SCHEMA {}",
                    display_comma_separated(schemas)
                )
            }
            GrantObjects::ResourceMonitors(objects) => {
                write!(f, "RESOURCE MONITOR {}", display_comma_separated(objects))
            }
            GrantObjects::Users(objects) => {
                write!(f, "USER {}", display_comma_separated(objects))
            }
            GrantObjects::Stages(objects) => {
                write!(f, "STAGE {}", display_comma_separated(objects))
            }
            GrantObjects::FileFormats(objects) => {
                write!(f, "FILE FORMAT {}", display_comma_separated(objects))
            }
            GrantObjects::Secrets(objects) => {
                write!(f, "SECRET {}", display_comma_separated(objects))
            }
            GrantObjects::Streamlits(objects) => {
                write!(f, "STREAMLIT {}", display_comma_separated(objects))
            }
            GrantObjects::ComputePools(objects) => {
                write!(f, "COMPUTE POOL {}", display_comma_separated(objects))
            }
            GrantObjects::ApplicationPackages(objects) => {
                write!(
                    f,
                    "APPLICATION PACKAGE {}",
                    display_comma_separated(objects)
                )
            }
            GrantObjects::Connections(objects) => {
                write!(f, "CONNECTION {}", display_comma_separated(objects))
            }
            GrantObjects::FailoverGroup(objects) => {
                write!(f, "FAILOVER GROUP {}", display_comma_separated(objects))
            }
            GrantObjects::ReplicationGroup(objects) => {
                write!(f, "REPLICATION GROUP {}", display_comma_separated(objects))
            }
            GrantObjects::ExternalVolumes(objects) => {
                write!(f, "EXTERNAL VOLUME {}", display_comma_separated(objects))
            }
            GrantObjects::Procedures(procedures) => {
                write!(f, "PROCEDURE {}", display_comma_separated(procedures))
            }
            GrantObjects::Functions(functions) => {
                write!(f, "FUNCTION {}", display_comma_separated(functions))
            }
            GrantObjects::Routines(routines) => {
                write!(f, "ROUTINE {}", display_comma_separated(routines))
            }
            GrantObjects::AllOrFutureKind {
                is_future,
                plural,
                object_type: _,
                container_type,
                containers,
            } => {
                write!(
                    f,
                    "{} {} IN {} {}",
                    if *is_future { "FUTURE" } else { "ALL" },
                    plural,
                    container_type,
                    display_comma_separated(containers)
                )
            }
            GrantObjects::SnowflakeIntelligence(objects) => {
                write!(
                    f,
                    "SNOWFLAKE INTELLIGENCE {}",
                    display_comma_separated(objects)
                )
            }
            GrantObjects::Tags(objects) => {
                write!(f, "TAG {}", display_comma_separated(objects))
            }
            GrantObjects::Alerts(objects) => {
                write!(f, "ALERT {}", display_comma_separated(objects))
            }
            GrantObjects::Artifacts(object) => {
                write!(f, "ARTIFACT {object}")
            }
        }
    }
}

/// A `DENY` statement
///
/// [MsSql](https://learn.microsoft.com/en-us/sql/t-sql/statements/deny-transact-sql)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct DenyStatement {
    /// The privileges to deny.
    pub privileges: Privileges,
    /// The objects the privileges apply to.
    pub objects: GrantObjects,
    /// The grantees (users/roles) to whom the denial applies.
    pub grantees: Vec<Grantee>,
    /// Optional identifier of the principal that performed the grant.
    pub granted_by: Option<Ident>,
    /// Optional cascade option controlling dependent objects.
    pub cascade: Option<CascadeOption>,
}

impl fmt::Display for DenyStatement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "DENY {}", self.privileges)?;
        write!(f, " ON {}", self.objects)?;
        if !self.grantees.is_empty() {
            write!(f, " TO {}", display_comma_separated(&self.grantees))?;
        }
        if let Some(cascade) = &self.cascade {
            write!(f, " {cascade}")?;
        }
        if let Some(granted_by) = &self.granted_by {
            write!(f, " AS {granted_by}")?;
        }
        Ok(())
    }
}

/// SQL assignment `foo = expr` as used in SQLUpdate
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct Assignment {
    /// The left-hand side of the assignment.
    pub target: AssignmentTarget,
    /// The expression assigned to the target.
    pub value: Expr,
}

impl fmt::Display for Assignment {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} = {}", self.target, self.value)
    }
}

/// Left-hand side of an assignment in an UPDATE statement,
/// e.g. `foo` in `foo = 5` (ColumnName assignment) or
/// `(a, b)` in `(a, b) = (1, 2)` (Tuple assignment).
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AssignmentTarget {
    /// A single column
    ColumnName(ObjectName),
    /// A tuple of columns
    Tuple(Vec<ObjectName>),
}

impl fmt::Display for AssignmentTarget {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AssignmentTarget::ColumnName(column) => write!(f, "{column}"),
            AssignmentTarget::Tuple(columns) => write!(f, "({})", display_comma_separated(columns)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Expression forms allowed as a function argument.
pub enum FunctionArgExpr {
    /// A normal expression argument.
    Expr(Expr),
    /// Qualified wildcard, e.g. `alias.*` or `schema.table.*`.
    QualifiedWildcard(ObjectName),
    /// An unqualified `*` wildcard.
    Wildcard,
    /// An unqualified `*` wildcard with additional options, e.g. `* EXCLUDE(col)`.
    ///
    /// Used in Snowflake to support expressions like `HASH(* EXCLUDE(col))`.
    WildcardWithOptions(WildcardAdditionalOptions),
}

impl From<Expr> for FunctionArgExpr {
    fn from(wildcard_expr: Expr) -> Self {
        match wildcard_expr {
            Expr::QualifiedWildcard(prefix, _) => Self::QualifiedWildcard(prefix),
            Expr::Wildcard(_) => Self::Wildcard,
            expr => Self::Expr(expr),
        }
    }
}

impl fmt::Display for FunctionArgExpr {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FunctionArgExpr::Expr(expr) => write!(f, "{expr}"),
            FunctionArgExpr::QualifiedWildcard(prefix) => write!(f, "{prefix}.*"),
            FunctionArgExpr::Wildcard => f.write_str("*"),
            FunctionArgExpr::WildcardWithOptions(opts) => write!(f, "*{opts}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Operator used to separate function arguments
pub enum FunctionArgOperator {
    /// function(arg1 = value1)
    Equals,
    /// function(arg1 => value1)
    RightArrow,
    /// function(arg1 := value1)
    Assignment,
    /// function(arg1 : value1)
    Colon,
    /// function(arg1 VALUE value1)
    Value,
    /// function(arg1 value1), with no operator between the name and the value,
    /// as in PostgreSQL `XMLPARSE(DOCUMENT value)`
    ///
    /// [PostgreSQL](https://www.postgresql.org/docs/current/datatype-xml.html#DATATYPE-XML-CREATING)
    Space,
}

impl fmt::Display for FunctionArgOperator {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FunctionArgOperator::Equals => f.write_str("="),
            FunctionArgOperator::RightArrow => f.write_str("=>"),
            FunctionArgOperator::Assignment => f.write_str(":="),
            FunctionArgOperator::Colon => f.write_str(":"),
            FunctionArgOperator::Value => f.write_str("VALUE"),
            FunctionArgOperator::Space => Ok(()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Forms of function arguments (named, expression-named, or positional).
pub enum FunctionArg {
    /// `name` is identifier
    ///
    /// Enabled when `Dialect::supports_named_fn_args_with_expr_name` returns 'false'
    Named {
        /// The identifier name of the argument.
        name: Ident,
        /// The argument expression or wildcard form.
        arg: FunctionArgExpr,
        /// The operator separating name and value.
        operator: FunctionArgOperator,
    },
    /// `name` is arbitrary expression
    ///
    /// Enabled when `Dialect::supports_named_fn_args_with_expr_name` returns 'true'
    ExprNamed {
        /// The expression used as the argument name.
        name: Expr,
        /// The argument expression or wildcard form.
        arg: FunctionArgExpr,
        /// The operator separating name and value.
        operator: FunctionArgOperator,
    },
    /// An unnamed argument (positional), given by expression or wildcard.
    Unnamed(FunctionArgExpr),
}

impl fmt::Display for FunctionArg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FunctionArg::Named {
                name,
                arg,
                operator,
            } => fmt_named_function_arg(f, name, operator, arg),
            FunctionArg::ExprNamed {
                name,
                arg,
                operator,
            } => fmt_named_function_arg(f, name, operator, arg),
            FunctionArg::Unnamed(unnamed_arg) => write!(f, "{unnamed_arg}"),
        }
    }
}

/// Whether `expr` renders with an operator character first. A prefix `-` or `!`
/// must not abut one, since `--` starts a line comment and compound tokens
/// like `!!` or `!~` alter the parsed AST or fail to parse.
fn starts_with_operator_char(expr: &Expr) -> bool {
    first_char(expr).is_some_and(|c| OPERATOR_CHARS.contains(c))
}

/// `FunctionArgOperator::Space` has no token of its own, so the name and the
/// value are separated by a single space instead.
fn fmt_named_function_arg(
    f: &mut fmt::Formatter,
    name: &impl fmt::Display,
    operator: &FunctionArgOperator,
    arg: &FunctionArgExpr,
) -> fmt::Result {
    match operator {
        FunctionArgOperator::Space => write!(f, "{name} {arg}"),
        _ => write!(f, "{name} {operator} {arg}"),
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Which cursor(s) to close.
pub enum CloseCursor {
    /// Close all cursors.
    All,
    /// Close a specific cursor by name.
    Specific {
        /// The name of the cursor to close.
        name: Ident,
    },
}

impl fmt::Display for CloseCursor {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CloseCursor::All => write!(f, "ALL"),
            CloseCursor::Specific { name } => write!(f, "{name}"),
        }
    }
}

/// A Drop Domain statement
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct DropDomain {
    /// Whether to drop the domain if it exists
    pub if_exists: bool,
    /// The names of the domains to drop
    pub names: Vec<ObjectName>,
    /// The behavior to apply when dropping the domain
    pub drop_behavior: Option<DropBehavior>,
}

/// A constant of form `<data_type> 'value'`.
/// This can represent ANSI SQL `DATE`, `TIME`, and `TIMESTAMP` literals (such as `DATE '2020-01-01'`),
/// as well as constants of other types (a non-standard PostgreSQL extension).
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct TypedString {
    /// The data type of the typed string (e.g. DATE, TIME, TIMESTAMP).
    pub data_type: DataType,
    /// The value of the constant.
    /// Hint: you can unwrap the string value using `value.into_string()`.
    pub value: ValueWithSpan,
    /// Flags whether this TypedString uses the [ODBC syntax].
    ///
    /// Example:
    /// ```sql
    /// -- An ODBC date literal:
    /// SELECT {d '2025-07-16'}
    /// -- This is equivalent to the standard ANSI SQL literal:
    /// SELECT DATE '2025-07-16'
    ///
    /// [ODBC syntax]: https://learn.microsoft.com/en-us/sql/odbc/reference/develop-app/date-time-and-timestamp-literals?view=sql-server-2017
    pub uses_odbc_syntax: bool,
}

impl fmt::Display for TypedString {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let data_type = &self.data_type;
        let value = &self.value;
        match self.uses_odbc_syntax {
            false => {
                write!(f, "{data_type}")?;
                write!(f, " {value}")
            }
            true => {
                let prefix = match data_type {
                    DataType::Date => "d",
                    DataType::Time(..) => "t",
                    DataType::Timestamp(..) => "ts",
                    _ => "?",
                };
                write!(f, "{{{prefix} {value}}}")
            }
        }
    }
}

/// A function call
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct Function {
    /// The function name (may be qualified).
    pub name: ObjectName,
    /// Flags whether this function call uses the [ODBC syntax].
    ///
    /// Example:
    /// ```sql
    /// SELECT {fn CONCAT('foo', 'bar')}
    /// ```
    ///
    /// [ODBC syntax]: https://learn.microsoft.com/en-us/sql/odbc/reference/develop-app/scalar-function-calls?view=sql-server-2017
    pub uses_odbc_syntax: bool,
    /// The parameters to the function, including any options specified within the
    /// delimiting parentheses.
    ///
    /// Example:
    /// ```plaintext
    /// HISTOGRAM(0.5, 0.6)(x, y)
    /// ```
    ///
    /// [ClickHouse](https://clickhouse.com/docs/en/sql-reference/aggregate-functions/parametric-functions)
    pub parameters: FunctionArguments,
    /// The arguments to the function, including any options specified within the
    /// delimiting parentheses.
    pub args: FunctionArguments,
    /// A clause used with certain aggregate functions to control the ordering
    /// within grouped sets before the function is applied.
    ///
    /// Syntax:
    /// ```plaintext
    /// <aggregate_function>(expression) WITHIN GROUP (ORDER BY key [ASC | DESC], ...)
    /// ```
    pub within_group: Vec<OrderByExpr>,
    /// The `KEEP (DENSE_RANK FIRST | LAST ORDER BY ...)` clause of an aggregate function.
    ///
    /// Example:
    /// ```plaintext
    /// MAX(salary) KEEP (DENSE_RANK LAST ORDER BY hire_date)
    /// ```
    ///
    /// [Oracle](https://docs.oracle.com/en/database/oracle/oracle-database/19/sqlrf/FIRST.html)
    pub keep: Option<Box<KeepClause>>,
    /// e.g. `x > 5` in `COUNT(x) FILTER (WHERE x > 5)`
    pub filter: Option<Box<Expr>>,
    /// Indicates how `NULL`s should be handled in the calculation.
    ///
    /// Example:
    /// ```plaintext
    /// FIRST_VALUE( <expr> ) [ { IGNORE | RESPECT } NULLS ] OVER ...
    /// ```
    ///
    /// [Snowflake](https://docs.snowflake.com/en/sql-reference/functions/first_value)
    pub null_treatment: Option<NullTreatment>,
    /// NTH_VALUE direction: `true` for `FROM FIRST`, `false` for `FROM LAST`.
    #[cfg_attr(feature = "serde", serde(default))]
    pub from_first: Option<bool>,
    /// The `OVER` clause, indicating a window function call.
    pub over: Option<WindowType>,
}

impl fmt::Display for Function {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let [ObjectNamePart::Identifier(name)] = self.name.0.as_slice() {
            if name.value.eq_ignore_ascii_case("SEARCH")
                && matches!(&self.parameters, FunctionArguments::List(parameters) if parameters.args.is_empty() && parameters.clauses.is_empty() && parameters.duplicate_treatment.is_none())
            {
                if let FunctionArguments::List(arguments) = &self.args {
                    if let [FunctionArg::Unnamed(wildcard), FunctionArg::Unnamed(FunctionArgExpr::WildcardWithOptions(options))] =
                        arguments.args.as_slice()
                    {
                        return write!(f, "({wildcard}{options})");
                    }
                }
            }
        }
        if self.uses_odbc_syntax {
            write!(f, "{{fn ")?;
        }

        #[cfg(feature = "std")]
        function_locations::write_name(self, f)?;
        #[cfg(not(feature = "std"))]
        write!(f, "{}", self.name)?;
        write!(f, "{}{}", self.parameters, self.args)?;

        if !self.within_group.is_empty() {
            write!(
                f,
                " WITHIN GROUP (ORDER BY {})",
                display_comma_separated(&self.within_group)
            )?;
        }

        if let Some(keep) = &self.keep {
            write!(f, " {keep}")?;
        }

        if let Some(filter_cond) = &self.filter {
            write!(f, " FILTER (WHERE {filter_cond})")?;
        }

        if let Some(from_first) = self.from_first {
            f.write_str(if from_first {
                " FROM FIRST"
            } else {
                " FROM LAST"
            })?;
        }

        if let Some(null_treatment) = &self.null_treatment {
            write!(f, " {null_treatment}")?;
        }

        if let Some(o) = &self.over {
            f.write_str(" OVER ")?;
            o.fmt(f)?;
        }

        if self.uses_odbc_syntax {
            write!(f, "}}")?;
        }

        Ok(())
    }
}

#[cfg(feature = "std")]
/// Out-of-band locations for function names written by the AST formatter.
pub mod function_locations {
    use super::{Function, Span};
    use core::fmt::{self, Write};
    use std::cell::Cell;

    std::thread_local! {
        static TRACE: Cell<bool> = const { Cell::new(false) };
        static PENDING: Cell<Option<Span>> = const { Cell::new(None) };
    }

    #[derive(Default)]
    struct Writer {
        sql: String,
        calls: Vec<(usize, Span)>,
    }

    impl Write for Writer {
        fn write_str(&mut self, text: &str) -> fmt::Result {
            if !text.is_empty() {
                if let Some(span) = PENDING.take() {
                    self.calls.push((self.sql.len(), span));
                }
                self.sql.push_str(text);
            }
            Ok(())
        }
    }

    /// Render SQL with the byte offset and source name span of each function call.
    pub fn render(sql: &impl fmt::Display) -> Result<(String, Vec<(usize, Span)>), fmt::Error> {
        struct Restore(bool);
        impl Drop for Restore {
            fn drop(&mut self) {
                TRACE.set(self.0);
                PENDING.set(None);
            }
        }
        let _restore = Restore(TRACE.replace(true));
        let mut writer = Writer::default();
        write!(writer, "{sql}")?;
        Ok((writer.sql, writer.calls))
    }

    pub(super) fn write_name(function: &Function, dest: &mut fmt::Formatter<'_>) -> fmt::Result {
        if TRACE.get() {
            PENDING.set(
                function.name.0.last().and_then(|part| part.as_ident()).map(|ident| ident.span),
            );
            let result = write!(dest, "{}", function.name);
            PENDING.set(None);
            result
        } else {
            write!(dest, "{}", function.name)
        }
    }
}

#[cfg(feature = "std")]
/// Out-of-band locations for relation names written by the AST formatter.
pub mod table_locations {
    use super::{ObjectName, Span};
    use core::fmt::{self, Write};
    use std::cell::Cell;

    std::thread_local! {
        static TRACE: Cell<bool> = const { Cell::new(false) };
        static PENDING: Cell<Option<Span>> = const { Cell::new(None) };
    }

    #[derive(Default)]
    struct Writer {
        sql: String,
        tables: Vec<(usize, Span)>,
    }

    impl Write for Writer {
        fn write_str(&mut self, text: &str) -> fmt::Result {
            if !text.is_empty() {
                if let Some(span) = PENDING.take() {
                    self.tables.push((self.sql.len(), span));
                }
                self.sql.push_str(text);
            }
            Ok(())
        }
    }

    /// Render SQL with the byte offset and source leaf-name span of each relation.
    pub fn render(sql: &impl fmt::Display) -> Result<(String, Vec<(usize, Span)>), fmt::Error> {
        struct Restore(bool);
        impl Drop for Restore {
            fn drop(&mut self) {
                TRACE.set(self.0);
                PENDING.set(None);
            }
        }
        let _restore = Restore(TRACE.replace(true));
        let mut writer = Writer::default();
        write!(writer, "{sql}")?;
        Ok((writer.sql, writer.tables))
    }

    pub(super) fn write_name(name: &ObjectName, dest: &mut fmt::Formatter<'_>) -> fmt::Result {
        if TRACE.get() {
            PENDING.set(
                name.0.last().and_then(|part| part.as_ident()).map(|ident| ident.span),
            );
            let result = write!(dest, "{name}");
            PENDING.set(None);
            result
        } else {
            write!(dest, "{name}")
        }
    }
}

/// The `KEEP` clause of an aggregate function, which restricts the aggregate to
/// the rows that rank first or last by the given ordering.
///
/// Syntax:
/// ```plaintext
/// KEEP (DENSE_RANK { FIRST | LAST } ORDER BY expr [, ...])
/// ```
///
/// [Oracle](https://docs.oracle.com/en/database/oracle/oracle-database/19/sqlrf/FIRST.html)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct KeepClause {
    /// Whether the rows ranked `FIRST` or `LAST` are kept.
    pub rank: KeepRank,
    /// The ordering used to rank the rows.
    pub order_by: Vec<OrderByExpr>,
}

impl fmt::Display for KeepClause {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "KEEP (DENSE_RANK {} ORDER BY {})",
            self.rank,
            display_comma_separated(&self.order_by)
        )
    }
}

/// Which rows a [KeepClause] keeps.
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum KeepRank {
    /// `DENSE_RANK FIRST`
    First,
    /// `DENSE_RANK LAST`
    Last,
}

impl fmt::Display for KeepRank {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            KeepRank::First => "FIRST",
            KeepRank::Last => "LAST",
        })
    }
}

/// The arguments passed to a function call.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum FunctionArguments {
    /// Used for special functions like `CURRENT_TIMESTAMP` that are invoked
    /// without parentheses.
    None,
    /// On some dialects, a subquery can be passed without surrounding
    /// parentheses if it's the sole argument to the function.
    Subquery(Box<Query>),
    /// A normal function argument list, including any clauses within it such as
    /// `DISTINCT` or `ORDER BY`.
    List(FunctionArgumentList),
}

impl fmt::Display for FunctionArguments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FunctionArguments::None => Ok(()),
            FunctionArguments::Subquery(query) => write!(f, "({query})"),
            FunctionArguments::List(args) => write!(f, "({args})"),
        }
    }
}

/// This represents everything inside the parentheses when calling a function.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct FunctionArgumentList {
    /// `[ ALL | DISTINCT ]`
    pub duplicate_treatment: Option<DuplicateTreatment>,
    /// The function arguments.
    pub args: Vec<FunctionArg>,
    /// Additional clauses specified within the argument list.
    pub clauses: Vec<FunctionArgumentClause>,
}

impl fmt::Display for FunctionArgumentList {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(duplicate_treatment) = self.duplicate_treatment {
            write!(f, "{duplicate_treatment} ")?;
        }
        write!(f, "{}", display_comma_separated(&self.args))?;
        if !self.clauses.is_empty() {
            if !self.args.is_empty() {
                write!(f, " ")?;
            }
            write!(f, "{}", display_separated(&self.clauses, " "))?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Clauses that can appear inside a function argument list.
pub enum FunctionArgumentClause {
    /// Indicates how `NULL`s should be handled in the calculation, e.g. in `FIRST_VALUE` on [BigQuery].
    ///
    /// Syntax:
    /// ```plaintext
    /// { IGNORE | RESPECT } NULLS ]
    /// ```
    ///
    /// [BigQuery]: https://cloud.google.com/bigquery/docs/reference/standard-sql/navigation_functions#first_value
    IgnoreOrRespectNulls(NullTreatment),
    /// The inline `WHERE` filter clause on an aggregate call, e.g.
    /// `COUNT(* WHERE cond)` / `SUM(x WHERE cond)` / `ARRAY_AGG(x WHERE cond ORDER BY ..)`.
    /// Popularized by [GoogleSQL]; equivalent to the standard `AGG(x) FILTER (WHERE cond)`.
    /// Accepted for all dialects since `WHERE` cannot otherwise begin a function argument.
    ///
    /// [GoogleSQL]: https://cloud.google.com/bigquery/docs/reference/standard-sql/aggregate_functions#grouping_and_filtering
    Where(Expr),
    /// Specifies the the ordering for some ordered set aggregates, e.g. `ARRAY_AGG` on [BigQuery].
    ///
    /// [BigQuery]: https://cloud.google.com/bigquery/docs/reference/standard-sql/aggregate_functions#array_agg
    OrderBy(Vec<OrderByExpr>),
    /// Specifies a limit for the `ARRAY_AGG` and `ARRAY_CONCAT_AGG` functions on BigQuery.
    Limit(Expr),
    /// Specifies the behavior on overflow of the `LISTAGG` function.
    ///
    /// See <https://trino.io/docs/current/functions/aggregate.html>.
    OnOverflow(ListAggOnOverflow),
    /// Specifies a minimum or maximum bound on the input to [`ANY_VALUE`] on BigQuery.
    ///
    /// Syntax:
    /// ```plaintext
    /// HAVING { MAX | MIN } expression
    /// ```
    ///
    /// [`ANY_VALUE`]: https://cloud.google.com/bigquery/docs/reference/standard-sql/aggregate_functions#any_value
    Having(HavingBound),
    /// The `SEPARATOR` clause to the [`GROUP_CONCAT`] function in MySQL.
    ///
    /// [`GROUP_CONCAT`]: https://dev.mysql.com/doc/refman/8.0/en/aggregate-functions.html#function_group-concat
    Separator(ValueWithSpan),
    /// The `ON NULL` clause for some JSON functions.
    ///
    /// [MSSQL `JSON_ARRAY`](https://learn.microsoft.com/en-us/sql/t-sql/functions/json-array-transact-sql?view=sql-server-ver16)
    /// [MSSQL `JSON_OBJECT`](https://learn.microsoft.com/en-us/sql/t-sql/functions/json-object-transact-sql?view=sql-server-ver16>)
    /// [PostgreSQL JSON functions](https://www.postgresql.org/docs/current/functions-json.html#FUNCTIONS-JSON-PROCESSING)
    JsonNullClause(JsonNullClause),
    /// The `RETURNING` clause for some JSON functions in PostgreSQL
    ///
    /// [`JSON_OBJECT`](https://www.postgresql.org/docs/current/functions-json.html#:~:text=json_object)
    JsonReturningClause(JsonReturningClause),
}

impl fmt::Display for FunctionArgumentClause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FunctionArgumentClause::IgnoreOrRespectNulls(null_treatment) => {
                write!(f, "{null_treatment}")
            }
            FunctionArgumentClause::Where(expr) => write!(f, "WHERE {expr}"),
            FunctionArgumentClause::OrderBy(order_by) => {
                write!(f, "ORDER BY {}", display_comma_separated(order_by))
            }
            FunctionArgumentClause::Limit(limit) => write!(f, "LIMIT {limit}"),
            FunctionArgumentClause::OnOverflow(on_overflow) => write!(f, "{on_overflow}"),
            FunctionArgumentClause::Having(bound) => write!(f, "{bound}"),
            FunctionArgumentClause::Separator(sep) => write!(f, "SEPARATOR {sep}"),
            FunctionArgumentClause::JsonNullClause(null_clause) => write!(f, "{null_clause}"),
            FunctionArgumentClause::JsonReturningClause(returning_clause) => {
                write!(f, "{returning_clause}")
            }
        }
    }
}

/// A method call
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct Method {
    /// The expression on which the method is invoked.
    pub expr: Box<Expr>,
    // always non-empty
    /// The sequence of chained method calls.
    pub method_chain: Vec<Function>,
}

impl fmt::Display for Method {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{}.{}",
            self.expr,
            display_separated(&self.method_chain, ".")
        )
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// How duplicate values are treated inside function argument lists.
pub enum DuplicateTreatment {
    /// Consider only unique values.
    Distinct,
    /// Retain all duplicate values (the default).
    All,
}

impl fmt::Display for DuplicateTreatment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DuplicateTreatment::Distinct => write!(f, "DISTINCT"),
            DuplicateTreatment::All => write!(f, "ALL"),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// How the `ANALYZE`/`EXPLAIN ANALYZE` format is specified.
pub enum AnalyzeFormatKind {
    /// Format provided as a keyword, e.g. `FORMAT JSON`.
    Keyword(AnalyzeFormat),
    /// Format provided as an assignment, e.g. `FORMAT=JSON`.
    Assignment(AnalyzeFormat),
}

impl fmt::Display for AnalyzeFormatKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            AnalyzeFormatKind::Keyword(format) => write!(f, "FORMAT {format}"),
            AnalyzeFormatKind::Assignment(format) => write!(f, "FORMAT={format}"),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Output formats supported for `ANALYZE`/`EXPLAIN ANALYZE`.
pub enum AnalyzeFormat {
    /// Plain text format.
    TEXT,
    /// Graphviz DOT format.
    GRAPHVIZ,
    /// JSON format.
    JSON,
    /// Traditional explain output.
    TRADITIONAL,
    /// Tree-style explain output.
    TREE,
}

/// Optional type constraint for `IS JSON`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum JsonPredicateType {
    /// `VALUE` form.
    Value,
    /// `SCALAR` form.
    Scalar,
    /// `ARRAY` form.
    Array,
    /// `OBJECT` form.
    Object,
}

impl fmt::Display for JsonPredicateType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JsonPredicateType::Value => write!(f, "VALUE"),
            JsonPredicateType::Scalar => write!(f, "SCALAR"),
            JsonPredicateType::Array => write!(f, "ARRAY"),
            JsonPredicateType::Object => write!(f, "OBJECT"),
        }
    }
}

/// Optional duplicate-key handling for `IS JSON`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum JsonKeyUniqueness {
    /// `WITH UNIQUE KEYS` form.
    WithUniqueKeys,
    /// `WITHOUT UNIQUE KEYS` form.
    WithoutUniqueKeys,
}

impl fmt::Display for JsonKeyUniqueness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JsonKeyUniqueness::WithUniqueKeys => write!(f, "WITH UNIQUE KEYS"),
            JsonKeyUniqueness::WithoutUniqueKeys => write!(f, "WITHOUT UNIQUE KEYS"),
        }
    }
}

impl fmt::Display for AnalyzeFormat {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            AnalyzeFormat::TEXT => "TEXT",
            AnalyzeFormat::GRAPHVIZ => "GRAPHVIZ",
            AnalyzeFormat::JSON => "JSON",
            AnalyzeFormat::TRADITIONAL => "TRADITIONAL",
            AnalyzeFormat::TREE => "TREE",
        })
    }
}

/// External table's available file format
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum FileFormat {
    /// Text file format.
    TEXTFILE,
    /// Sequence file format.
    SEQUENCEFILE,
    /// ORC file format.
    ORC,
    /// Parquet file format.
    PARQUET,
    /// Avro file format.
    AVRO,
    /// RCFile format.
    RCFILE,
    /// JSON file format.
    JSONFILE,
}

impl fmt::Display for FileFormat {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use self::FileFormat::*;
        f.write_str(match self {
            TEXTFILE => "TEXTFILE",
            SEQUENCEFILE => "SEQUENCEFILE",
            ORC => "ORC",
            PARQUET => "PARQUET",
            AVRO => "AVRO",
            RCFILE => "RCFILE",
            JSONFILE => "JSONFILE",
        })
    }
}

/// The `ON OVERFLOW` clause of a LISTAGG invocation
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum ListAggOnOverflow {
    /// `ON OVERFLOW ERROR`
    Error,

    /// `ON OVERFLOW TRUNCATE [ <filler> ] WITH[OUT] COUNT`
    Truncate {
        /// Optional filler expression used when truncating.
        filler: Option<Box<Expr>>,
        /// Whether to include a count when truncating.
        with_count: bool,
    },
}

impl fmt::Display for ListAggOnOverflow {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "ON OVERFLOW")?;
        match self {
            ListAggOnOverflow::Error => write!(f, " ERROR"),
            ListAggOnOverflow::Truncate { filler, with_count } => {
                write!(f, " TRUNCATE")?;
                if let Some(filler) = filler {
                    write!(f, " {filler}")?;
                }
                if *with_count {
                    write!(f, " WITH")?;
                } else {
                    write!(f, " WITHOUT")?;
                }
                write!(f, " COUNT")
            }
        }
    }
}

/// The `HAVING` clause in a call to `ANY_VALUE` on BigQuery.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct HavingBound(pub HavingBoundKind, pub Expr);

impl fmt::Display for HavingBound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HAVING {} {}", self.0, self.1)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Which bound is used in a HAVING clause for ANY_VALUE on BigQuery.
pub enum HavingBoundKind {
    /// The minimum bound.
    Min,
    /// The maximum bound.
    Max,
}

impl fmt::Display for HavingBoundKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HavingBoundKind::Min => write!(f, "MIN"),
            HavingBoundKind::Max => write!(f, "MAX"),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Types of database objects referenced by DDL statements.
pub enum ObjectType {
    /// A collation.
    Collation,
    /// A table.
    Table,
    /// A foreign table.
    ForeignTable,
    /// A view.
    View,
    /// A materialized view.
    MaterializedView,
    /// A dynamic table (Snowflake).
    /// <https://docs.snowflake.com/en/sql-reference/sql/drop-dynamic-table>
    DynamicTable,
    #[doc = "An Iceberg table (Snowflake)."]
    IcebergTable,
    /// An external table (Snowflake).
    /// <https://docs.snowflake.com/en/sql-reference/sql/drop-external-table>
    ExternalTable,
    #[doc = "An external volume (Snowflake)."]
    ExternalVolume,
    /// An index.
    Index,
    /// A schema.
    Schema,
    /// A database.
    Database,
    /// A role.
    Role,
    /// A user group.
    Group,
    /// A database role (Snowflake).
    DatabaseRole,
    /// An application role (Snowflake).
    ApplicationRole,
    /// A sequence.
    Sequence,
    /// A stage.
    Stage,
    #[doc = "A Snowflake secret."]
    Secret,
    /// A type definition.
    Type,
    /// A user.
    User,
    /// A stream.
    Stream,
    /// A warehouse.
    Warehouse,
    /// A task.
    Task,
    /// A pipe (Snowflake).
    /// <https://docs.snowflake.com/en/sql-reference/sql/drop-pipe>
    Pipe,
    /// An alert (Snowflake).
    /// <https://docs.snowflake.com/en/sql-reference/sql/drop-alert>
    Alert,
    /// A Streamlit app (Snowflake).
    /// <https://docs.snowflake.com/en/sql-reference/sql/undrop-streamlit>
    Streamlit,
    /// A tag (Snowflake).
    Tag,
    /// A row access policy (Snowflake).
    RowAccessPolicy,
    #[doc = "A join policy (Snowflake)."]
    JoinPolicy,
}

impl fmt::Display for ObjectType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            ObjectType::Collation => "COLLATION",
            ObjectType::Table => "TABLE",
            ObjectType::ForeignTable => "FOREIGN TABLE",
            ObjectType::View => "VIEW",
            ObjectType::MaterializedView => "MATERIALIZED VIEW",
            ObjectType::DynamicTable => "DYNAMIC TABLE",
            ObjectType::IcebergTable => "ICEBERG TABLE",
            ObjectType::ExternalTable => "EXTERNAL TABLE",
            ObjectType::ExternalVolume => "EXTERNAL VOLUME",
            ObjectType::Index => "INDEX",
            ObjectType::Schema => "SCHEMA",
            ObjectType::Database => "DATABASE",
            ObjectType::Role => "ROLE",
            ObjectType::Group => "GROUP",
            ObjectType::DatabaseRole => "DATABASE ROLE",
            ObjectType::ApplicationRole => "APPLICATION ROLE",
            ObjectType::Sequence => "SEQUENCE",
            ObjectType::Stage => "STAGE",
            ObjectType::Secret => "SECRET",
            ObjectType::Type => "TYPE",
            ObjectType::User => "USER",
            ObjectType::Stream => "STREAM",
            ObjectType::Warehouse => "WAREHOUSE",
            ObjectType::Task => "TASK",
            ObjectType::Pipe => "PIPE",
            ObjectType::Alert => "ALERT",
            ObjectType::Streamlit => "STREAMLIT",
            ObjectType::Tag => "TAG",
            ObjectType::RowAccessPolicy => "ROW ACCESS POLICY",
            ObjectType::JoinPolicy => "JOIN POLICY",
        })
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// The kind of object a Snowflake stream tracks, i.e. whether it was created
/// with `ON TABLE <name>` or `ON VIEW <name>`.
/// <https://docs.snowflake.com/en/sql-reference/sql/create-stream>
pub enum StreamSourceKind {
    /// `ON TABLE <name>`.
    Table,
    /// `ON VIEW <name>`.
    View,
    /// `ON DYNAMIC TABLE <name>`.
    DynamicTable,
    /// `ON EVENT TABLE <name>`.
    EventTable,
    /// `ON STAGE <name>`.
    Stage,
    /// `ON EXTERNAL TABLE <name>`.
    ExternalTable,
}

impl fmt::Display for StreamSourceKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            StreamSourceKind::Table => "TABLE",
            StreamSourceKind::View => "VIEW",
            StreamSourceKind::DynamicTable => "DYNAMIC TABLE",
            StreamSourceKind::EventTable => "EVENT TABLE",
            StreamSourceKind::Stage => "STAGE",
            StreamSourceKind::ExternalTable => "EXTERNAL TABLE",
        })
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Types supported by `KILL` statements.
pub enum KillType {
    /// Kill a connection.
    Connection,
    /// Kill a running query.
    Query,
    /// Kill a mutation (ClickHouse).
    Mutation,
}

impl fmt::Display for KillType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            // MySQL
            KillType::Connection => "CONNECTION",
            KillType::Query => "QUERY",
            // Clickhouse supports Mutation
            KillType::Mutation => "MUTATION",
        })
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Distribution style options for Hive tables.
pub enum HiveDistributionStyle {
    /// Partitioned distribution with the given columns.
    PARTITIONED {
        /// Columns used for partitioning.
        columns: Vec<ColumnDef>,
    },
    /// Skewed distribution definition.
    SKEWED {
        /// Columns participating in the skew definition.
        columns: Vec<ColumnDef>,
        /// Columns listed in the `ON` clause for skewing.
        on: Vec<ColumnDef>,
        /// Whether skewed data is stored as directories.
        stored_as_directories: bool,
    },
    /// No distribution style specified.
    NONE,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Row format specification for Hive tables (SERDE or DELIMITED).
pub enum HiveRowFormat {
    /// SerDe class specification with the implementing class name.
    SERDE {
        /// The SerDe implementation class name.
        class: String,
    },
    /// Delimited row format with one or more delimiter specifications.
    DELIMITED {
        /// The list of delimiters used for delimiting fields/lines.
        delimiters: Vec<HiveRowDelimiter>,
    },
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Format specification for `LOAD DATA` Hive operations.
pub struct HiveLoadDataFormat {
    /// SerDe expression used for the table.
    pub serde: Expr,
    /// Input format expression.
    pub input_format: Expr,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// A single row delimiter specification for Hive `ROW FORMAT`.
pub struct HiveRowDelimiter {
    /// The delimiter kind (fields/lines/etc.).
    pub delimiter: HiveDelimiter,
    /// The delimiter character identifier.
    pub char: Ident,
}

impl fmt::Display for HiveRowDelimiter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ", self.delimiter)?;
        write!(f, "{}", self.char)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Kind of delimiter used in Hive `ROW FORMAT` definitions.
pub enum HiveDelimiter {
    /// Fields terminated by a delimiter.
    FieldsTerminatedBy,
    /// Fields escaped by a character.
    FieldsEscapedBy,
    /// Collection items terminated by a delimiter.
    CollectionItemsTerminatedBy,
    /// Map keys terminated by a delimiter.
    MapKeysTerminatedBy,
    /// Lines terminated by a delimiter.
    LinesTerminatedBy,
    /// Null represented by a specific token.
    NullDefinedAs,
}

impl fmt::Display for HiveDelimiter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use HiveDelimiter::*;
        f.write_str(match self {
            FieldsTerminatedBy => "FIELDS TERMINATED BY",
            FieldsEscapedBy => "ESCAPED BY",
            CollectionItemsTerminatedBy => "COLLECTION ITEMS TERMINATED BY",
            MapKeysTerminatedBy => "MAP KEYS TERMINATED BY",
            LinesTerminatedBy => "LINES TERMINATED BY",
            NullDefinedAs => "NULL DEFINED AS",
        })
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Describe output format options for Hive `DESCRIBE`/`EXPLAIN`.
pub enum HiveDescribeFormat {
    /// Extended describe output.
    Extended,
    /// Formatted describe output.
    Formatted,
}

impl fmt::Display for HiveDescribeFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use HiveDescribeFormat::*;
        f.write_str(match self {
            Extended => "EXTENDED",
            Formatted => "FORMATTED",
        })
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Object type keyword used in Snowflake-style DESCRIBE statements.
pub enum DescribeObjectType {
    /// `TABLE`
    Table,
    /// `DYNAMIC TABLE` (Snowflake)
    /// <https://docs.snowflake.com/en/sql-reference/sql/desc-dynamic-table>
    DynamicTable,
    /// `EXTERNAL TABLE` (Snowflake)
    /// <https://docs.snowflake.com/en/sql-reference/sql/desc-external-table>
    ExternalTable,
    /// `VIEW`
    View,
    /// `MATERIALIZED VIEW` (Snowflake)
    /// <https://docs.snowflake.com/en/sql-reference/sql/desc-materialized-view>
    MaterializedView,
    /// `DATABASE`
    Database,
    /// `SCHEMA`
    Schema,
    /// `TASK`
    Task,
    /// `COMMITTED TASK` (Snowflake)
    CommittedTask,
    /// `STAGE`
    Stage,
    /// `STREAM`
    Stream,
    /// `SEQUENCE`
    Sequence,
    /// `PIPE`
    Pipe,
    /// `ALERT` (Snowflake)
    /// <https://docs.snowflake.com/en/sql-reference/sql/desc-alert>
    Alert,
    /// `USER` (Snowflake)
    /// <https://docs.snowflake.com/en/sql-reference/sql/desc-user>
    User,
    /// `TRANSACTION` (Snowflake) — `DESC TRANSACTION <id>`, where the object
    /// name carries the numeric transaction id rather than an identifier.
    /// <https://docs.snowflake.com/en/sql-reference/sql/desc-transaction>
    Transaction,
    /// `ARTIFACT` (Snowflake Intelligence artifact) — `DESC[RIBE] ARTIFACT
    /// <name>`, a single-part identifier.
    /// <https://docs.snowflake.com/en/sql-reference/sql/desc-artifact>
    Artifact,
}

impl fmt::Display for DescribeObjectType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            DescribeObjectType::Table => "TABLE",
            DescribeObjectType::DynamicTable => "DYNAMIC TABLE",
            DescribeObjectType::ExternalTable => "EXTERNAL TABLE",
            DescribeObjectType::View => "VIEW",
            DescribeObjectType::MaterializedView => "MATERIALIZED VIEW",
            DescribeObjectType::Database => "DATABASE",
            DescribeObjectType::Schema => "SCHEMA",
            DescribeObjectType::Task => "TASK",
            DescribeObjectType::CommittedTask => "COMMITTED TASK",
            DescribeObjectType::Stage => "STAGE",
            DescribeObjectType::Stream => "STREAM",
            DescribeObjectType::Sequence => "SEQUENCE",
            DescribeObjectType::Pipe => "PIPE",
            DescribeObjectType::Alert => "ALERT",
            DescribeObjectType::User => "USER",
            DescribeObjectType::Transaction => "TRANSACTION",
            DescribeObjectType::Artifact => "ARTIFACT",
        })
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// `TYPE = { COLUMNS | STAGE }` modifier of a Snowflake `DESC TABLE` statement.
/// <https://docs.snowflake.com/en/sql-reference/sql/desc-table>
pub enum DescribeTableType {
    /// `TYPE = COLUMNS` (the default): describe the table's columns.
    Columns,
    /// `TYPE = STAGE`: describe the table's implicit internal stage properties.
    Stage,
}

impl fmt::Display for DescribeTableType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            DescribeTableType::Columns => "COLUMNS",
            DescribeTableType::Stage => "STAGE",
        })
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Aliases accepted for describe-style commands.
pub enum DescribeAlias {
    /// `DESCRIBE` alias.
    Describe,
    /// `EXPLAIN` alias.
    Explain,
    /// `DESC` alias.
    Desc,
}

impl fmt::Display for DescribeAlias {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use DescribeAlias::*;
        f.write_str(match self {
            Describe => "DESCRIBE",
            Explain => "EXPLAIN",
            Desc => "DESC",
        })
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Hive input/output format specification used in `CREATE TABLE`.
pub enum HiveIOFormat {
    /// Generic IO format with separate input and output expressions.
    IOF {
        /// Expression for the input format.
        input_format: Expr,
        /// Expression for the output format.
        output_format: Expr,
    },
    /// File format wrapper referencing a `FileFormat` variant.
    FileFormat {
        /// The file format used for storage.
        format: FileFormat,
    },
    /// `USING <format>` syntax used by Spark SQL.
    ///
    /// Example: `CREATE TABLE t (i INT) USING PARQUET`
    ///
    /// See <https://spark.apache.org/docs/latest/sql-ref-syntax-ddl-create-table-datasource.html>
    Using {
        /// The data source or format name, e.g. `parquet`, `delta`, `csv`.
        format: Ident,
    },
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Hive table format and storage-related options.
pub struct HiveFormat {
    /// Optional row format specification.
    pub row_format: Option<HiveRowFormat>,
    /// Optional SerDe properties expressed as SQL options.
    pub serde_properties: Option<Vec<SqlOption>>,
    /// Optional input/output storage format details.
    pub storage: Option<HiveIOFormat>,
    /// Optional location (URI or path) for table data.
    pub location: Option<String>,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// A clustered index column specification.
pub struct ClusteredIndex {
    /// Column identifier for the clustered index entry.
    pub name: Ident,
    /// Optional sort direction: `Some(true)` for ASC, `Some(false)` for DESC, `None` for unspecified.
    pub asc: Option<bool>,
}

impl fmt::Display for ClusteredIndex {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.name)?;
        match self.asc {
            Some(true) => write!(f, " ASC"),
            Some(false) => write!(f, " DESC"),
            _ => Ok(()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Clustered options used for `CREATE TABLE` clustered/indexed storage.
pub enum TableOptionsClustered {
    /// Use a columnstore index.
    ColumnstoreIndex,
    /// Columnstore index with an explicit ordering of columns.
    ColumnstoreIndexOrder(Vec<Ident>),
    /// A named clustered index with one or more columns.
    Index(Vec<ClusteredIndex>),
}

impl fmt::Display for TableOptionsClustered {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TableOptionsClustered::ColumnstoreIndex => {
                write!(f, "CLUSTERED COLUMNSTORE INDEX")
            }
            TableOptionsClustered::ColumnstoreIndexOrder(values) => {
                write!(
                    f,
                    "CLUSTERED COLUMNSTORE INDEX ORDER ({})",
                    display_comma_separated(values)
                )
            }
            TableOptionsClustered::Index(values) => {
                write!(f, "CLUSTERED INDEX ({})", display_comma_separated(values))
            }
        }
    }
}

/// Specifies which partition the boundary values on table partitioning belongs to.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum PartitionRangeDirection {
    /// LEFT range direction.
    Left,
    /// RIGHT range direction.
    Right,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// SQL option syntax used in table and server definitions.
pub enum SqlOption {
    /// Clustered represents the clustered version of table storage for MSSQL.
    ///
    /// <https://learn.microsoft.com/en-us/sql/t-sql/statements/create-table-azure-sql-data-warehouse?view=aps-pdw-2016-au7#TableOptions>
    Clustered(TableOptionsClustered),
    /// Option name without a value, e.g. `HEAP` for MSSQL or a PostgreSQL storage
    /// parameter. The name may be namespaced, e.g. `toast.autovacuum_enabled`.
    ///
    /// <https://learn.microsoft.com/en-us/sql/t-sql/statements/create-table-azure-sql-data-warehouse?view=aps-pdw-2016-au7#TableOptions>
    Ident(ObjectName),
    /// Any option that consists of a key value pair where the value is an expression. e.g.
    ///
    ///   WITH(DISTRIBUTION = ROUND_ROBIN)
    ///   WITH (toast.autovacuum_enabled = false)
    KeyValue {
        /// The option key.
        key: ObjectName,
        /// The expression value for the option.
        value: Expr,
    },
    /// One or more table partitions and represents which partition the boundary values belong to,
    /// e.g.
    ///
    ///   PARTITION (id RANGE LEFT FOR VALUES (10, 20, 30, 40))
    ///
    /// <https://learn.microsoft.com/en-us/sql/t-sql/statements/create-table-azure-sql-data-warehouse?view=aps-pdw-2016-au7#TablePartitionOptions>
    Partition {
        /// The partition column name.
        column_name: Ident,
        /// Optional direction for the partition range (LEFT/RIGHT).
        range_direction: Option<PartitionRangeDirection>,
        /// Values that define the partition boundaries.
        for_values: Vec<Expr>,
    },
    /// Comment parameter (supports `=` and no `=` syntax)
    Comment(CommentDef),
    /// MySQL TableSpace option
    /// <https://dev.mysql.com/doc/refman/8.4/en/create-table.html>
    TableSpace(TablespaceOption),
    /// An option representing a key value pair, where the value is a parenthesized list and with an optional name
    /// e.g.
    ///
    ///   UNION  = (tbl_name\[,tbl_name\]...) <https://dev.mysql.com/doc/refman/8.4/en/create-table.html>
    ///   ENGINE = ReplicatedMergeTree('/table_name','{replica}', ver) <https://clickhouse.com/docs/engines/table-engines/mergetree-family/replication>
    ///   ENGINE = SummingMergeTree(\[columns\]) <https://clickhouse.com/docs/engines/table-engines/mergetree-family/summingmergetree>
    NamedParenthesizedList(NamedParenthesizedList),
}

impl fmt::Display for SqlOption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SqlOption::Clustered(c) => write!(f, "{c}"),
            SqlOption::Ident(ident) => {
                write!(f, "{ident}")
            }
            SqlOption::KeyValue { key: name, value } => {
                write!(f, "{name} = {value}")
            }
            SqlOption::Partition {
                column_name,
                range_direction,
                for_values,
            } => {
                let direction = match range_direction {
                    Some(PartitionRangeDirection::Left) => " LEFT",
                    Some(PartitionRangeDirection::Right) => " RIGHT",
                    None => "",
                };

                write!(
                    f,
                    "PARTITION ({} RANGE{} FOR VALUES ({}))",
                    column_name,
                    direction,
                    display_comma_separated(for_values)
                )
            }
            SqlOption::TableSpace(tablespace_option) => {
                write!(f, "TABLESPACE {}", tablespace_option.name)?;
                match tablespace_option.storage {
                    Some(StorageType::Disk) => write!(f, " STORAGE DISK"),
                    Some(StorageType::Memory) => write!(f, " STORAGE MEMORY"),
                    None => Ok(()),
                }
            }
            SqlOption::Comment(comment) => match comment {
                CommentDef::WithEq(comment) => {
                    write!(f, "COMMENT = '{comment}'")
                }
                CommentDef::WithoutEq(comment) => {
                    write!(f, "COMMENT '{comment}'")
                }
            },
            SqlOption::NamedParenthesizedList(value) => {
                write!(f, "{} = ", value.key)?;
                if let Some(key) = &value.name {
                    write!(f, "{key}")?;
                }
                if !value.values.is_empty() {
                    write!(f, "({})", display_comma_separated(&value.values))?
                }
                Ok(())
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Storage type options for a tablespace.
pub enum StorageType {
    /// Store on disk.
    Disk,
    /// Store in memory.
    Memory,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// MySql TableSpace option
/// <https://dev.mysql.com/doc/refman/8.4/en/create-table.html>
pub struct TablespaceOption {
    /// Name of the tablespace.
    pub name: String,
    /// Optional storage type for the tablespace.
    pub storage: Option<StorageType>,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// A key/value identifier pair used for secret or key-based options.
pub struct SecretOption {
    /// The option key identifier.
    pub key: Ident,
    /// The option value identifier.
    pub value: Ident,
}

impl fmt::Display for SecretOption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {}", self.key, self.value)
    }
}

/// A `CREATE SERVER` statement.
///
/// [PostgreSQL Documentation](https://www.postgresql.org/docs/current/sql-createserver.html)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct CreateServerStatement {
    /// The server name.
    pub name: ObjectName,
    /// Whether `IF NOT EXISTS` was specified.
    pub if_not_exists: bool,
    /// Optional server type identifier.
    pub server_type: Option<Ident>,
    /// Optional server version identifier.
    pub version: Option<Ident>,
    /// Foreign-data wrapper object name.
    pub foreign_data_wrapper: ObjectName,
    /// Optional list of server options.
    pub options: Option<Vec<CreateServerOption>>,
}

impl fmt::Display for CreateServerStatement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let CreateServerStatement {
            name,
            if_not_exists,
            server_type,
            version,
            foreign_data_wrapper,
            options,
        } = self;

        write!(
            f,
            "CREATE SERVER {if_not_exists}{name} ",
            if_not_exists = if *if_not_exists { "IF NOT EXISTS " } else { "" },
        )?;

        if let Some(st) = server_type {
            write!(f, "TYPE {st} ")?;
        }

        if let Some(v) = version {
            write!(f, "VERSION {v} ")?;
        }

        write!(f, "FOREIGN DATA WRAPPER {foreign_data_wrapper}")?;

        if let Some(o) = options {
            write!(f, " OPTIONS ({o})", o = display_comma_separated(o))?;
        }

        Ok(())
    }
}

/// A key/value entry in a Postgres `OPTIONS ( ... )` clause.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct CreateServerOption {
    /// Option key identifier.
    pub key: Ident,
    /// Option value identifier.
    pub value: Ident,
}

impl fmt::Display for CreateServerOption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {}", self.key, self.value)
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Options supported by DuckDB for `ATTACH DATABASE`.
pub enum AttachDuckDBDatabaseOption {
    /// READ_ONLY option, optional boolean value.
    ReadOnly(Option<bool>),
    /// TYPE option specifying a database type identifier.
    Type(Ident),
}

impl fmt::Display for AttachDuckDBDatabaseOption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AttachDuckDBDatabaseOption::ReadOnly(Some(true)) => write!(f, "READ_ONLY true"),
            AttachDuckDBDatabaseOption::ReadOnly(Some(false)) => write!(f, "READ_ONLY false"),
            AttachDuckDBDatabaseOption::ReadOnly(None) => write!(f, "READ_ONLY"),
            AttachDuckDBDatabaseOption::Type(t) => write!(f, "TYPE {t}"),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Mode for transactions: access mode, isolation level or deferrability.
pub enum TransactionMode {
    /// Access mode for a transaction (e.g. `READ ONLY` / `READ WRITE`).
    AccessMode(TransactionAccessMode),
    /// Isolation level for a transaction (e.g. `SERIALIZABLE`).
    IsolationLevel(TransactionIsolationLevel),
    /// PostgreSQL transaction deferrability for [`START TRANSACTION`](https://www.postgresql.org/docs/17/sql-start-transaction.html) and [`SET TRANSACTION`](https://www.postgresql.org/docs/17/sql-set-transaction.html), with `true` for `DEFERRABLE` and `false` for `NOT DEFERRABLE`.
    Deferrable(bool),
}

impl fmt::Display for TransactionMode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use TransactionMode::*;
        match self {
            AccessMode(access_mode) => write!(f, "{access_mode}"),
            IsolationLevel(iso_level) => write!(f, "ISOLATION LEVEL {iso_level}"),
            Deferrable(deferrable) => f.write_str(if *deferrable {
                "DEFERRABLE"
            } else {
                "NOT DEFERRABLE"
            }),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Transaction access mode (READ ONLY / READ WRITE).
pub enum TransactionAccessMode {
    /// READ ONLY access mode.
    ReadOnly,
    /// READ WRITE access mode.
    ReadWrite,
}

impl fmt::Display for TransactionAccessMode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use TransactionAccessMode::*;
        f.write_str(match self {
            ReadOnly => "READ ONLY",
            ReadWrite => "READ WRITE",
        })
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Transaction isolation levels.
pub enum TransactionIsolationLevel {
    /// READ UNCOMMITTED isolation level.
    ReadUncommitted,
    /// READ COMMITTED isolation level.
    ReadCommitted,
    /// REPEATABLE READ isolation level.
    RepeatableRead,
    /// SERIALIZABLE isolation level.
    Serializable,
    /// SNAPSHOT isolation level.
    Snapshot,
}

impl fmt::Display for TransactionIsolationLevel {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use TransactionIsolationLevel::*;
        f.write_str(match self {
            ReadUncommitted => "READ UNCOMMITTED",
            ReadCommitted => "READ COMMITTED",
            RepeatableRead => "REPEATABLE READ",
            Serializable => "SERIALIZABLE",
            Snapshot => "SNAPSHOT",
        })
    }
}

/// Modifier for the transaction in the `BEGIN` syntax
///
/// SQLite: <https://sqlite.org/lang_transaction.html>
/// MS-SQL: <https://learn.microsoft.com/en-us/sql/t-sql/language-elements/try-catch-transact-sql>
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum TransactionModifier {
    /// DEFERRED transaction modifier.
    Deferred,
    /// IMMEDIATE transaction modifier.
    Immediate,
    /// EXCLUSIVE transaction modifier.
    Exclusive,
    /// TRY block modifier (MS-SQL style TRY/CATCH).
    Try,
    /// CATCH block modifier (MS-SQL style TRY/CATCH).
    Catch,
}

impl fmt::Display for TransactionModifier {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use TransactionModifier::*;
        f.write_str(match self {
            Deferred => "DEFERRED",
            Immediate => "IMMEDIATE",
            Exclusive => "EXCLUSIVE",
            Try => "TRY",
            Catch => "CATCH",
        })
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Filter forms usable in SHOW statements.
pub enum ShowStatementFilter {
    /// Filter using LIKE pattern.
    Like(String),
    /// Filter using ILIKE pattern.
    ILike(String),
    /// Filter using a WHERE expression.
    Where(Expr),
    /// Filter provided without a keyword (raw string).
    NoKeyword(String),
}

impl fmt::Display for ShowStatementFilter {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use ShowStatementFilter::*;
        match self {
            Like(pattern) => write!(f, "LIKE '{}'", value::escape_single_quote_string(pattern)),
            ILike(pattern) => write!(f, "ILIKE {}", value::escape_single_quote_string(pattern)),
            Where(expr) => write!(f, "WHERE {expr}"),
            NoKeyword(pattern) => write!(f, "'{}'", value::escape_single_quote_string(pattern)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Clause types used with SHOW ... IN/FROM.
pub enum ShowStatementInClause {
    /// Use the `IN` clause.
    IN,
    /// Use the `FROM` clause.
    FROM,
}

impl fmt::Display for ShowStatementInClause {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use ShowStatementInClause::*;
        match self {
            FROM => write!(f, "FROM"),
            IN => write!(f, "IN"),
        }
    }
}

/// Sqlite specific syntax
///
/// See [Sqlite documentation](https://sqlite.org/lang_conflict.html)
/// for more details.
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum SqliteOnConflict {
    /// Use ROLLBACK on conflict.
    Rollback,
    /// Use ABORT on conflict.
    Abort,
    /// Use FAIL on conflict.
    Fail,
    /// Use IGNORE on conflict.
    Ignore,
    /// Use REPLACE on conflict.
    Replace,
}

impl fmt::Display for SqliteOnConflict {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use SqliteOnConflict::*;
        match self {
            Rollback => write!(f, "OR ROLLBACK"),
            Abort => write!(f, "OR ABORT"),
            Fail => write!(f, "OR FAIL"),
            Ignore => write!(f, "OR IGNORE"),
            Replace => write!(f, "OR REPLACE"),
        }
    }
}

/// Mysql specific syntax
///
/// See [Mysql documentation](https://dev.mysql.com/doc/refman/8.0/en/replace.html)
/// See [Mysql documentation](https://dev.mysql.com/doc/refman/8.0/en/insert.html)
/// for more details.
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum MysqlInsertPriority {
    /// LOW_PRIORITY modifier for INSERT/REPLACE.
    LowPriority,
    /// DELAYED modifier for INSERT/REPLACE.
    Delayed,
    /// HIGH_PRIORITY modifier for INSERT/REPLACE.
    HighPriority,
}

impl fmt::Display for crate::ast::MysqlInsertPriority {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use MysqlInsertPriority::*;
        match self {
            LowPriority => write!(f, "LOW_PRIORITY"),
            Delayed => write!(f, "DELAYED"),
            HighPriority => write!(f, "HIGH_PRIORITY"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Source for the `COPY` command: a table or a query.
pub enum CopySource {
    /// Copy from a table with optional column list.
    Table {
        /// The name of the table to copy from.
        table_name: ObjectName,
        /// A list of column names to copy. Empty list means that all columns
        /// are copied.
        columns: Vec<Ident>,
    },
    /// Copy from the results of a query.
    Query(Box<Query>),
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Target for the `COPY` command: STDIN, STDOUT, a file, or a program.
pub enum CopyTarget {
    /// Use standard input as the source.
    Stdin,
    /// Use standard output as the target.
    Stdout,
    /// Read from or write to a file.
    File {
        /// The path name of the input or output file.
        filename: String,
    },
    /// Use a program as the source or target (shell command).
    Program {
        /// A command to execute
        command: String,
    },
}

impl fmt::Display for CopyTarget {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use CopyTarget::*;
        match self {
            Stdin => write!(f, "STDIN"),
            Stdout => write!(f, "STDOUT"),
            File { filename } => write!(f, "'{}'", value::escape_single_quote_string(filename)),
            Program { command } => write!(
                f,
                "PROGRAM '{}'",
                value::escape_single_quote_string(command)
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// The inline payload of a `COPY ... FROM STDIN` statement, captured
/// verbatim from the source text.
pub struct CopyPayload {
    /// The payload as written, starting on the line after the command and
    /// running up to the `\.` terminator line. Field separators, escapes and
    /// the `\N` null marker are left for the caller to interpret.
    pub data: String,
    /// Whether the `\.` terminator line was present.
    pub terminated: bool,
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Action to take `ON COMMIT` for temporary tables.
pub enum OnCommit {
    /// Delete rows on commit.
    DeleteRows,
    /// Preserve rows on commit.
    PreserveRows,
    /// Drop the table on commit.
    Drop,
}

/// An option in `COPY` statement.
///
/// <https://www.postgresql.org/docs/14/sql-copy.html>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CopyOption {
    /// FORMAT format_name
    Format(Ident),
    /// FREEZE \[ boolean \]
    Freeze(bool),
    /// DELIMITER 'delimiter_character'
    Delimiter(char),
    /// NULL 'null_string'
    Null(String),
    /// HEADER \[ boolean \]
    Header(bool),
    /// QUOTE 'quote_character'
    Quote(char),
    /// ESCAPE 'escape_character'
    Escape(char),
    /// FORCE_QUOTE { ( column_name [, ...] ) | * }
    ForceQuote(Vec<Ident>),
    /// FORCE_NOT_NULL ( column_name [, ...] )
    ForceNotNull(Vec<Ident>),
    /// FORCE_NULL ( column_name [, ...] )
    ForceNull(Vec<Ident>),
    /// ENCODING 'encoding_name'
    Encoding(String),
}

impl fmt::Display for CopyOption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use CopyOption::*;
        match self {
            Format(name) => write!(f, "FORMAT {name}"),
            Freeze(true) => write!(f, "FREEZE"),
            Freeze(false) => write!(f, "FREEZE FALSE"),
            Delimiter(char) => write!(f, "DELIMITER '{char}'"),
            Null(string) => write!(f, "NULL '{}'", value::escape_single_quote_string(string)),
            Header(true) => write!(f, "HEADER"),
            Header(false) => write!(f, "HEADER FALSE"),
            Quote(char) => write!(f, "QUOTE '{char}'"),
            Escape(char) => write!(f, "ESCAPE '{char}'"),
            ForceQuote(columns) => write!(f, "FORCE_QUOTE ({})", display_comma_separated(columns)),
            ForceNotNull(columns) => {
                write!(f, "FORCE_NOT_NULL ({})", display_comma_separated(columns))
            }
            ForceNull(columns) => write!(f, "FORCE_NULL ({})", display_comma_separated(columns)),
            Encoding(name) => write!(f, "ENCODING '{}'", value::escape_single_quote_string(name)),
        }
    }
}

/// An option in `COPY` statement before PostgreSQL version 9.0.
///
/// [PostgreSQL](https://www.postgresql.org/docs/8.4/sql-copy.html)
/// [Redshift](https://docs.aws.amazon.com/redshift/latest/dg/r_COPY-alphabetical-parm-list.html)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CopyLegacyOption {
    /// ACCEPTANYDATE
    AcceptAnyDate,
    /// ACCEPTINVCHARS
    AcceptInvChars(Option<String>),
    /// ADDQUOTES
    AddQuotes,
    /// ALLOWOVERWRITE
    AllowOverwrite,
    /// BINARY
    Binary,
    /// BLANKSASNULL
    BlankAsNull,
    /// BZIP2
    Bzip2,
    /// CLEANPATH
    CleanPath,
    /// COMPUPDATE [ PRESET | { ON | TRUE } | { OFF | FALSE } ]
    CompUpdate {
        /// Whether the COMPUPDATE PRESET option was used.
        preset: bool,
        /// Optional enabled flag for COMPUPDATE.
        enabled: Option<bool>,
    },
    /// CSV ...
    Csv(Vec<CopyLegacyCsvOption>),
    /// DATEFORMAT \[ AS \] {'dateformat_string' | 'auto' }
    DateFormat(Option<String>),
    /// DELIMITER \[ AS \] 'delimiter_character'
    Delimiter(char),
    /// EMPTYASNULL
    EmptyAsNull,
    /// `ENCRYPTED \[ AUTO \]`
    Encrypted {
        /// Whether `AUTO` was specified for encryption.
        auto: bool,
    },
    /// ESCAPE
    Escape,
    /// EXTENSION 'extension-name'
    Extension(String),
    /// FIXEDWIDTH \[ AS \] 'fixedwidth-spec'
    FixedWidth(String),
    /// GZIP
    Gzip,
    /// HEADER
    Header,
    /// IAM_ROLE { DEFAULT | 'arn:aws:iam::123456789:role/role1' }
    IamRole(IamRoleKind),
    /// IGNOREHEADER \[ AS \] number_rows
    IgnoreHeader(u64),
    /// JSON \[ AS \] 'json_option'
    Json(Option<String>),
    /// MANIFEST \[ VERBOSE \]
    Manifest {
        /// Whether the MANIFEST is verbose.
        verbose: bool,
    },
    /// MAXFILESIZE \[ AS \] max-size \[ MB | GB \]
    MaxFileSize(FileSize),
    /// `NULL \[ AS \] 'null_string'`
    Null(String),
    /// `PARALLEL [ { ON | TRUE } | { OFF | FALSE } ]`
    Parallel(Option<bool>),
    /// PARQUET
    Parquet,
    /// PARTITION BY ( column_name [, ... ] ) \[ INCLUDE \]
    PartitionBy(UnloadPartitionBy),
    /// REGION \[ AS \] 'aws-region' }
    Region(String),
    /// REMOVEQUOTES
    RemoveQuotes,
    /// ROWGROUPSIZE \[ AS \] size \[ MB | GB \]
    RowGroupSize(FileSize),
    /// STATUPDATE [ { ON | TRUE } | { OFF | FALSE } ]
    StatUpdate(Option<bool>),
    /// TIMEFORMAT \[ AS \] {'timeformat_string' | 'auto' | 'epochsecs' | 'epochmillisecs' }
    TimeFormat(Option<String>),
    /// TRUNCATECOLUMNS
    TruncateColumns,
    /// ZSTD
    Zstd,
    /// Redshift `CREDENTIALS 'auth-args'`
    /// <https://docs.aws.amazon.com/redshift/latest/dg/copy-parameters-authorization.html>
    Credentials(String),
}

impl fmt::Display for CopyLegacyOption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use CopyLegacyOption::*;
        match self {
            AcceptAnyDate => write!(f, "ACCEPTANYDATE"),
            AcceptInvChars(ch) => {
                write!(f, "ACCEPTINVCHARS")?;
                if let Some(ch) = ch {
                    write!(f, " '{}'", value::escape_single_quote_string(ch))?;
                }
                Ok(())
            }
            AddQuotes => write!(f, "ADDQUOTES"),
            AllowOverwrite => write!(f, "ALLOWOVERWRITE"),
            Binary => write!(f, "BINARY"),
            BlankAsNull => write!(f, "BLANKSASNULL"),
            Bzip2 => write!(f, "BZIP2"),
            CleanPath => write!(f, "CLEANPATH"),
            CompUpdate { preset, enabled } => {
                write!(f, "COMPUPDATE")?;
                if *preset {
                    write!(f, " PRESET")?;
                } else if let Some(enabled) = enabled {
                    write!(
                        f,
                        "{}",
                        match enabled {
                            true => " TRUE",
                            false => " FALSE",
                        }
                    )?;
                }
                Ok(())
            }
            Csv(opts) => {
                write!(f, "CSV")?;
                if !opts.is_empty() {
                    write!(f, " {}", display_separated(opts, " "))?;
                }
                Ok(())
            }
            DateFormat(fmt) => {
                write!(f, "DATEFORMAT")?;
                if let Some(fmt) = fmt {
                    write!(f, " '{}'", value::escape_single_quote_string(fmt))?;
                }
                Ok(())
            }
            Delimiter(char) => write!(f, "DELIMITER '{char}'"),
            EmptyAsNull => write!(f, "EMPTYASNULL"),
            Encrypted { auto } => write!(f, "ENCRYPTED{}", if *auto { " AUTO" } else { "" }),
            Escape => write!(f, "ESCAPE"),
            Extension(ext) => write!(f, "EXTENSION '{}'", value::escape_single_quote_string(ext)),
            FixedWidth(spec) => write!(
                f,
                "FIXEDWIDTH '{}'",
                value::escape_single_quote_string(spec)
            ),
            Gzip => write!(f, "GZIP"),
            Header => write!(f, "HEADER"),
            IamRole(role) => write!(f, "IAM_ROLE {role}"),
            IgnoreHeader(num_rows) => write!(f, "IGNOREHEADER {num_rows}"),
            Json(opt) => {
                write!(f, "JSON")?;
                if let Some(opt) = opt {
                    write!(f, " AS '{}'", value::escape_single_quote_string(opt))?;
                }
                Ok(())
            }
            Manifest { verbose } => write!(f, "MANIFEST{}", if *verbose { " VERBOSE" } else { "" }),
            MaxFileSize(file_size) => write!(f, "MAXFILESIZE {file_size}"),
            Null(string) => write!(f, "NULL '{}'", value::escape_single_quote_string(string)),
            Parallel(enabled) => {
                write!(
                    f,
                    "PARALLEL{}",
                    match enabled {
                        Some(true) => " TRUE",
                        Some(false) => " FALSE",
                        _ => "",
                    }
                )
            }
            Parquet => write!(f, "PARQUET"),
            PartitionBy(p) => write!(f, "{p}"),
            Region(region) => write!(f, "REGION '{}'", value::escape_single_quote_string(region)),
            RemoveQuotes => write!(f, "REMOVEQUOTES"),
            RowGroupSize(file_size) => write!(f, "ROWGROUPSIZE {file_size}"),
            StatUpdate(enabled) => {
                write!(
                    f,
                    "STATUPDATE{}",
                    match enabled {
                        Some(true) => " TRUE",
                        Some(false) => " FALSE",
                        _ => "",
                    }
                )
            }
            TimeFormat(fmt) => {
                write!(f, "TIMEFORMAT")?;
                if let Some(fmt) = fmt {
                    write!(f, " '{}'", value::escape_single_quote_string(fmt))?;
                }
                Ok(())
            }
            TruncateColumns => write!(f, "TRUNCATECOLUMNS"),
            Zstd => write!(f, "ZSTD"),
            Credentials(s) => write!(f, "CREDENTIALS '{}'", value::escape_single_quote_string(s)),
        }
    }
}

/// ```sql
/// SIZE \[ MB | GB \]
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct FileSize {
    /// Numeric size value.
    pub size: ValueWithSpan,
    /// Optional unit for the size (MB or GB).
    pub unit: Option<FileSizeUnit>,
}

impl fmt::Display for FileSize {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.size)?;
        if let Some(unit) = &self.unit {
            write!(f, " {unit}")?;
        }
        Ok(())
    }
}

/// Units for `FileSize` (MB or GB).
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum FileSizeUnit {
    /// Megabytes.
    MB,
    /// Gigabytes.
    GB,
}

impl fmt::Display for FileSizeUnit {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FileSizeUnit::MB => write!(f, "MB"),
            FileSizeUnit::GB => write!(f, "GB"),
        }
    }
}

/// Specifies the partition keys for the unload operation
///
/// ```sql
/// PARTITION BY ( column_name [, ... ] ) [ INCLUDE ]
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct UnloadPartitionBy {
    /// Columns used to partition the unload output.
    pub columns: Vec<Ident>,
    /// Whether to include the partition in the output.
    pub include: bool,
}

impl fmt::Display for UnloadPartitionBy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "PARTITION BY ({}){}",
            display_comma_separated(&self.columns),
            if self.include { " INCLUDE" } else { "" }
        )
    }
}

/// An `IAM_ROLE` option in the AWS ecosystem
///
/// [Redshift COPY](https://docs.aws.amazon.com/redshift/latest/dg/copy-parameters-authorization.html#copy-iam-role)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum IamRoleKind {
    /// Default role
    Default,
    /// Specific role ARN, for example: `arn:aws:iam::123456789:role/role1`
    Arn(String),
}

impl fmt::Display for IamRoleKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            IamRoleKind::Default => write!(f, "DEFAULT"),
            IamRoleKind::Arn(arn) => write!(f, "'{arn}'"),
        }
    }
}

/// A `CSV` option in `COPY` statement before PostgreSQL version 9.0.
///
/// <https://www.postgresql.org/docs/8.4/sql-copy.html>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CopyLegacyCsvOption {
    /// HEADER
    Header,
    /// QUOTE \[ AS \] 'quote_character'
    Quote(char),
    /// ESCAPE \[ AS \] 'escape_character'
    Escape(char),
    /// FORCE QUOTE { column_name [, ...] | * }
    ForceQuote(Vec<Ident>),
    /// FORCE NOT NULL column_name [, ...]
    ForceNotNull(Vec<Ident>),
}

impl fmt::Display for CopyLegacyCsvOption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use CopyLegacyCsvOption::*;
        match self {
            Header => write!(f, "HEADER"),
            Quote(char) => write!(f, "QUOTE '{char}'"),
            Escape(char) => write!(f, "ESCAPE '{char}'"),
            ForceQuote(columns) => write!(f, "FORCE QUOTE {}", display_comma_separated(columns)),
            ForceNotNull(columns) => {
                write!(f, "FORCE NOT NULL {}", display_comma_separated(columns))
            }
        }
    }
}

/// Objects that can be discarded with `DISCARD`.
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum DiscardObject {
    /// Discard all session state.
    ALL,
    /// Discard cached plans.
    PLANS,
    /// Discard sequence values.
    SEQUENCES,
    /// Discard temporary objects.
    TEMP,
}

impl fmt::Display for DiscardObject {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DiscardObject::ALL => f.write_str("ALL"),
            DiscardObject::PLANS => f.write_str("PLANS"),
            DiscardObject::SEQUENCES => f.write_str("SEQUENCES"),
            DiscardObject::TEMP => f.write_str("TEMP"),
        }
    }
}

/// Types of flush operations supported by `FLUSH`.
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum FlushType {
    /// Flush binary logs.
    BinaryLogs,
    /// Flush engine logs.
    EngineLogs,
    /// Flush error logs.
    ErrorLogs,
    /// Flush general logs.
    GeneralLogs,
    /// Flush hosts information.
    Hosts,
    /// Flush logs.
    Logs,
    /// Flush privileges.
    Privileges,
    /// Flush optimizer costs.
    OptimizerCosts,
    /// Flush relay logs.
    RelayLogs,
    /// Flush slow logs.
    SlowLogs,
    /// Flush status.
    Status,
    /// Flush user resources.
    UserResources,
    /// Flush table data.
    Tables,
}

impl fmt::Display for FlushType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FlushType::BinaryLogs => f.write_str("BINARY LOGS"),
            FlushType::EngineLogs => f.write_str("ENGINE LOGS"),
            FlushType::ErrorLogs => f.write_str("ERROR LOGS"),
            FlushType::GeneralLogs => f.write_str("GENERAL LOGS"),
            FlushType::Hosts => f.write_str("HOSTS"),
            FlushType::Logs => f.write_str("LOGS"),
            FlushType::Privileges => f.write_str("PRIVILEGES"),
            FlushType::OptimizerCosts => f.write_str("OPTIMIZER_COSTS"),
            FlushType::RelayLogs => f.write_str("RELAY LOGS"),
            FlushType::SlowLogs => f.write_str("SLOW LOGS"),
            FlushType::Status => f.write_str("STATUS"),
            FlushType::UserResources => f.write_str("USER_RESOURCES"),
            FlushType::Tables => f.write_str("TABLES"),
        }
    }
}

/// Location modifier for flush commands.
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum FlushLocation {
    /// Do not write changes to the binary log.
    NoWriteToBinlog,
    /// Apply flush locally.
    Local,
}

impl fmt::Display for FlushLocation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FlushLocation::NoWriteToBinlog => f.write_str("NO_WRITE_TO_BINLOG"),
            FlushLocation::Local => f.write_str("LOCAL"),
        }
    }
}

/// Optional context modifier for statements that can be or `LOCAL`, `GLOBAL`, or `SESSION`.
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum ContextModifier {
    /// `LOCAL` identifier, usually related to transactional states.
    Local,
    /// `SESSION` identifier
    Session,
    /// `GLOBAL` identifier
    Global,
}

impl fmt::Display for ContextModifier {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Local => {
                write!(f, "LOCAL ")
            }
            Self::Session => {
                write!(f, "SESSION ")
            }
            Self::Global => {
                write!(f, "GLOBAL ")
            }
        }
    }
}

/// Function describe in DROP FUNCTION.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum DropFunctionOption {
    /// `RESTRICT` option for DROP FUNCTION.
    Restrict,
    /// `CASCADE` option for DROP FUNCTION.
    Cascade,
}

impl fmt::Display for DropFunctionOption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DropFunctionOption::Restrict => write!(f, "RESTRICT "),
            DropFunctionOption::Cascade => write!(f, "CASCADE  "),
        }
    }
}

/// Generic function description for DROP FUNCTION and CREATE TRIGGER.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct FunctionDesc {
    /// The function name.
    pub name: ObjectName,
    /// Optional list of function arguments.
    pub args: Option<Vec<OperateFunctionArg>>,
}

impl fmt::Display for FunctionDesc {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.name)?;
        if let Some(args) = &self.args {
            write!(f, "({})", display_comma_separated(args))?;
        }
        Ok(())
    }
}

/// Function argument in CREATE OR DROP FUNCTION.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct OperateFunctionArg {
    /// Optional argument mode (`IN`, `OUT`, `INOUT`).
    pub mode: Option<ArgMode>,
    /// Optional argument identifier/name.
    pub name: Option<Ident>,
    /// The data type of the argument.
    pub data_type: DataType,
    /// Optional default expression for the argument.
    pub default_expr: Option<Expr>,
}

impl OperateFunctionArg {
    /// Returns an unnamed argument.
    pub fn unnamed(data_type: DataType) -> Self {
        Self {
            mode: None,
            name: None,
            data_type,
            default_expr: None,
        }
    }

    /// Returns an argument with name.
    pub fn with_name(name: &str, data_type: DataType) -> Self {
        Self {
            mode: None,
            name: Some(name.into()),
            data_type,
            default_expr: None,
        }
    }
}

impl fmt::Display for OperateFunctionArg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(mode) = &self.mode {
            write!(f, "{mode} ")?;
        }
        if let Some(name) = &self.name {
            write!(f, "{name} ")?;
        }
        write!(f, "{}", self.data_type)?;
        if let Some(default_expr) = &self.default_expr {
            write!(f, " = {default_expr}")?;
        }
        Ok(())
    }
}

/// The mode of an argument in CREATE FUNCTION.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum ArgMode {
    /// `IN` mode.
    In,
    /// Snowflake `INPUT` spelling of `IN`.
    Input,
    /// `OUT` mode.
    Out,
    /// Snowflake `OUTPUT` spelling of `OUT`.
    Output,
    /// `INOUT` mode.
    InOut,
    /// `VARIADIC` mode.
    Variadic,
}

impl fmt::Display for ArgMode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ArgMode::In => write!(f, "IN"),
            ArgMode::Input => write!(f, "INPUT"),
            ArgMode::Out => write!(f, "OUT"),
            ArgMode::Output => write!(f, "OUTPUT"),
            ArgMode::InOut => write!(f, "INOUT"),
            ArgMode::Variadic => write!(f, "VARIADIC"),
        }
    }
}

/// These attributes inform the query optimizer about the behavior of the function.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum FunctionBehavior {
    /// Function is immutable.
    Immutable,
    /// Function is stable.
    Stable,
    /// Function is volatile.
    Volatile,
}

impl fmt::Display for FunctionBehavior {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FunctionBehavior::Immutable => write!(f, "IMMUTABLE"),
            FunctionBehavior::Stable => write!(f, "STABLE"),
            FunctionBehavior::Volatile => write!(f, "VOLATILE"),
        }
    }
}

/// Security attribute for functions: SECURITY DEFINER or SECURITY INVOKER.
///
/// [PostgreSQL](https://www.postgresql.org/docs/current/sql-createfunction.html)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum FunctionSecurity {
    /// Execute the function with the privileges of the user who defined it.
    Definer,
    /// Execute the function with the privileges of the user who invokes it.
    Invoker,
}

impl fmt::Display for FunctionSecurity {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FunctionSecurity::Definer => write!(f, "SECURITY DEFINER"),
            FunctionSecurity::Invoker => write!(f, "SECURITY INVOKER"),
        }
    }
}

/// Value for a SET configuration parameter in a CREATE FUNCTION statement.
///
/// [PostgreSQL](https://www.postgresql.org/docs/current/sql-createfunction.html)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum FunctionSetValue {
    /// SET param = DEFAULT / SET param TO DEFAULT
    Default,
    /// SET param = value1, value2, ...
    Values(Vec<Expr>),
    /// SET param FROM CURRENT
    FromCurrent,
}

/// A SET configuration_parameter clause in a CREATE FUNCTION statement.
///
/// [PostgreSQL](https://www.postgresql.org/docs/current/sql-createfunction.html)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct FunctionDefinitionSetParam {
    /// The name of the configuration parameter.
    pub name: ObjectName,
    /// The value to set for the parameter.
    pub value: FunctionSetValue,
}

impl fmt::Display for FunctionDefinitionSetParam {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "SET {} ", self.name)?;
        match &self.value {
            FunctionSetValue::Default => write!(f, "= DEFAULT"),
            FunctionSetValue::Values(values) => {
                write!(f, "= {}", display_comma_separated(values))
            }
            FunctionSetValue::FromCurrent => write!(f, "FROM CURRENT"),
        }
    }
}

/// These attributes describe the behavior of the function when called with a null argument.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum FunctionCalledOnNull {
    /// Function is called even when inputs are null.
    CalledOnNullInput,
    /// Function returns null when any input is null.
    ReturnsNullOnNullInput,
    /// Function is strict about null inputs.
    Strict,
}

impl fmt::Display for FunctionCalledOnNull {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FunctionCalledOnNull::CalledOnNullInput => write!(f, "CALLED ON NULL INPUT"),
            FunctionCalledOnNull::ReturnsNullOnNullInput => write!(f, "RETURNS NULL ON NULL INPUT"),
            FunctionCalledOnNull::Strict => write!(f, "STRICT"),
        }
    }
}

/// If it is safe for PostgreSQL to call the function from multiple threads at once
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum FunctionParallel {
    /// The function is not safe to run in parallel.
    Unsafe,
    /// The function is restricted for parallel execution.
    Restricted,
    /// The function is safe to run in parallel.
    Safe,
}

impl FunctionParallel {
    /// Returns the bare keyword for this parallel mode, without the `PARALLEL` prefix.
    pub fn as_str(&self) -> &'static str {
        match self {
            FunctionParallel::Unsafe => "UNSAFE",
            FunctionParallel::Restricted => "RESTRICTED",
            FunctionParallel::Safe => "SAFE",
        }
    }
}

impl fmt::Display for FunctionParallel {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "PARALLEL {}", self.as_str())
    }
}

/// [BigQuery] Determinism specifier used in a UDF definition.
///
/// [BigQuery]: https://cloud.google.com/bigquery/docs/reference/standard-sql/data-definition-language#syntax_11
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum FunctionDeterminismSpecifier {
    /// Function is deterministic.
    Deterministic,
    /// Function is not deterministic.
    NotDeterministic,
}

impl fmt::Display for FunctionDeterminismSpecifier {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FunctionDeterminismSpecifier::Deterministic => {
                write!(f, "DETERMINISTIC")
            }
            FunctionDeterminismSpecifier::NotDeterministic => {
                write!(f, "NOT DETERMINISTIC")
            }
        }
    }
}

/// Represent the expression body of a `CREATE FUNCTION` statement as well as
/// where within the statement, the body shows up.
///
/// [BigQuery]: https://cloud.google.com/bigquery/docs/reference/standard-sql/data-definition-language#syntax_11
/// [PostgreSQL]: https://www.postgresql.org/docs/15/sql-createfunction.html
/// [MsSql]: https://learn.microsoft.com/en-us/sql/t-sql/statements/create-function-transact-sql
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CreateFunctionBody {
    /// A function body expression using the 'AS' keyword and shows up
    /// before any `OPTIONS` clause.
    ///
    /// Example:
    /// ```sql
    /// CREATE FUNCTION myfunc(x FLOAT64, y FLOAT64) RETURNS FLOAT64
    /// AS (x * y)
    /// OPTIONS(description="desc");
    /// ```
    ///
    /// [BigQuery]: https://cloud.google.com/bigquery/docs/reference/standard-sql/data-definition-language#syntax_11
    /// [PostgreSQL]: https://www.postgresql.org/docs/current/sql-createfunction.html
    AsBeforeOptions {
        /// The primary expression.
        body: Expr,
        /// Link symbol if the primary expression contains the name of shared library file.
        ///
        /// Example:
        /// ```sql
        /// CREATE FUNCTION cas_in(input cstring) RETURNS cas
        /// AS 'MODULE_PATHNAME', 'cas_in_wrapper'
        /// ```
        /// [PostgreSQL]: https://www.postgresql.org/docs/current/sql-createfunction.html
        link_symbol: Option<Expr>,
    },
    /// A function body expression using the 'AS' keyword and shows up
    /// after any `OPTIONS` clause.
    ///
    /// Example:
    /// ```sql
    /// CREATE FUNCTION myfunc(x FLOAT64, y FLOAT64) RETURNS FLOAT64
    /// OPTIONS(description="desc")
    /// AS (x * y);
    /// ```
    ///
    /// [BigQuery]: https://cloud.google.com/bigquery/docs/reference/standard-sql/data-definition-language#syntax_11
    AsAfterOptions(Expr),
    /// Function body with statements before the `RETURN` keyword.
    ///
    /// Example:
    /// ```sql
    /// CREATE FUNCTION my_scalar_udf(a INT, b INT)
    /// RETURNS INT
    /// AS
    /// BEGIN
    ///     DECLARE c INT;
    ///     SET c = a + b;
    ///     RETURN c;
    /// END
    /// ```
    ///
    /// [MsSql]: https://learn.microsoft.com/en-us/sql/t-sql/statements/create-function-transact-sql
    AsBeginEnd(BeginEndStatements),
    /// Function body expression using the 'RETURN' keyword.
    ///
    /// Example:
    /// ```sql
    /// CREATE FUNCTION myfunc(a INTEGER, IN b INTEGER = 1) RETURNS INTEGER
    /// LANGUAGE SQL
    /// RETURN a + b;
    /// ```
    ///
    /// [PostgreSQL]: https://www.postgresql.org/docs/current/sql-createfunction.html
    Return(Expr),
    /// SQL-standard function body enclosed by `BEGIN ATOMIC` and `END`.
    ///
    /// [PostgreSQL]: https://www.postgresql.org/docs/current/sql-createfunction.html
    BeginAtomic(BeginEndStatements),

    /// Function body expression using the 'AS RETURN' keywords
    ///
    /// Example:
    /// ```sql
    /// CREATE FUNCTION myfunc(a INT, b INT)
    /// RETURNS TABLE
    /// AS RETURN (SELECT a + b AS sum);
    /// ```
    ///
    /// [MsSql]: https://learn.microsoft.com/en-us/sql/t-sql/statements/create-function-transact-sql
    AsReturnExpr(Expr),

    /// Function body expression using the 'AS RETURN' keywords, with an un-parenthesized SELECT query
    ///
    /// Example:
    /// ```sql
    /// CREATE FUNCTION myfunc(a INT, b INT)
    /// RETURNS TABLE
    /// AS RETURN SELECT a + b AS sum;
    /// ```
    ///
    /// [MsSql]: https://learn.microsoft.com/en-us/sql/t-sql/statements/create-function-transact-sql?view=sql-server-ver16#select_stmt
    AsReturnSelect(Select),
}

/// Body of a `CREATE PROCEDURE` statement.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CreateProcedureBody {
    /// Statements after `AS`.
    As(ConditionalStatements),
    /// A definition string after `AS`, e.g. `AS $$ body $$` or `AS 'obj_file', 'link_symbol'`.
    ///
    /// [PostgreSQL]: https://www.postgresql.org/docs/current/sql-createprocedure.html
    AsString {
        /// The definition.
        body: Expr,
        /// The symbol to link when the definition names a shared library file.
        link_symbol: Option<Expr>,
    },
    /// SQL-standard body enclosed by `BEGIN ATOMIC` and `END`.
    ///
    /// [PostgreSQL]: https://www.postgresql.org/docs/current/sql-createprocedure.html
    BeginAtomic(BeginEndStatements),
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// `USING` clause options for `CREATE FUNCTION` (e.g., JAR, FILE, ARCHIVE).
pub enum CreateFunctionUsing {
    /// Use a JAR file located at the given URI.
    Jar(String),
    /// Use a file located at the given URI.
    File(String),
    /// Use an archive located at the given URI.
    Archive(String),
}

impl fmt::Display for CreateFunctionUsing {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "USING ")?;
        match self {
            CreateFunctionUsing::Jar(uri) => write!(f, "JAR '{uri}'"),
            CreateFunctionUsing::File(uri) => write!(f, "FILE '{uri}'"),
            CreateFunctionUsing::Archive(uri) => write!(f, "ARCHIVE '{uri}'"),
        }
    }
}

/// `NAME = <EXPR>` arguments for DuckDB macros
///
/// See [Create Macro - DuckDB](https://duckdb.org/docs/sql/statements/create_macro)
/// for more details
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct MacroArg {
    /// The argument name.
    pub name: Ident,
    /// Optional default expression for the argument.
    pub default_expr: Option<Expr>,
}

impl MacroArg {
    /// Returns an argument with name.
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            default_expr: None,
        }
    }
}

impl fmt::Display for MacroArg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.name)?;
        if let Some(default_expr) = &self.default_expr {
            write!(f, " := {default_expr}")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Definition for a DuckDB macro: either an expression or a table-producing query.
pub enum MacroDefinition {
    /// The macro is defined as an expression.
    Expr(Expr),
    /// The macro is defined as a table (query).
    Table(Box<Query>),
}

impl fmt::Display for MacroDefinition {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MacroDefinition::Expr(expr) => write!(f, "{expr}")?,
            MacroDefinition::Table(query) => write!(f, "{query}")?,
        }
        Ok(())
    }
}

/// Schema possible naming variants ([1]).
///
/// [1]: https://jakewheat.github.io/sql-overview/sql-2016-foundation-grammar.html#schema-definition
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum SchemaName {
    /// Only schema name specified: `<schema name>`.
    Simple(ObjectName),
    /// Only authorization identifier specified: `AUTHORIZATION <schema authorization identifier>`.
    UnnamedAuthorization(Ident),
    /// Both schema name and authorization identifier specified: `<schema name>  AUTHORIZATION <schema authorization identifier>`.
    NamedAuthorization(ObjectName, Ident),
}

impl fmt::Display for SchemaName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SchemaName::Simple(name) => {
                write!(f, "{name}")
            }
            SchemaName::UnnamedAuthorization(authorization) => {
                write!(f, "AUTHORIZATION {authorization}")
            }
            SchemaName::NamedAuthorization(name, authorization) => {
                write!(f, "{name} AUTHORIZATION {authorization}")
            }
        }
    }
}

/// Fulltext search modifiers ([1]).
///
/// [1]: https://dev.mysql.com/doc/refman/8.0/en/fulltext-search.html#function_match
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum SearchModifier {
    /// `IN NATURAL LANGUAGE MODE`.
    InNaturalLanguageMode,
    /// `IN NATURAL LANGUAGE MODE WITH QUERY EXPANSION`.
    InNaturalLanguageModeWithQueryExpansion,
    ///`IN BOOLEAN MODE`.
    InBooleanMode,
    ///`WITH QUERY EXPANSION`.
    WithQueryExpansion,
}

impl fmt::Display for SearchModifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InNaturalLanguageMode => {
                write!(f, "IN NATURAL LANGUAGE MODE")?;
            }
            Self::InNaturalLanguageModeWithQueryExpansion => {
                write!(f, "IN NATURAL LANGUAGE MODE WITH QUERY EXPANSION")?;
            }
            Self::InBooleanMode => {
                write!(f, "IN BOOLEAN MODE")?;
            }
            Self::WithQueryExpansion => {
                write!(f, "WITH QUERY EXPANSION")?;
            }
        }

        Ok(())
    }
}

/// Represents a `LOCK TABLE` clause with optional alias and lock type.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct LockTable {
    /// The table identifier to lock.
    pub table: Ident,
    /// Optional alias for the table.
    pub alias: Option<Ident>,
    /// The type of lock to apply to the table.
    pub lock_type: LockTableType,
}

impl fmt::Display for LockTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            table: tbl_name,
            alias,
            lock_type,
        } = self;

        write!(f, "{tbl_name} ")?;
        if let Some(alias) = alias {
            write!(f, "AS {alias} ")?;
        }
        write!(f, "{lock_type}")?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// The type of lock used in `LOCK TABLE` statements.
pub enum LockTableType {
    /// Shared/read lock. If `local` is true, it's a local read lock.
    Read {
        /// Whether the read lock is local.
        local: bool,
    },
    /// Exclusive/write lock. If `low_priority` is true, the write is low priority.
    Write {
        /// Whether the write lock is low priority.
        low_priority: bool,
    },
}

impl fmt::Display for LockTableType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { local } => {
                write!(f, "READ")?;
                if *local {
                    write!(f, " LOCAL")?;
                }
            }
            Self::Write { low_priority } => {
                if *low_priority {
                    write!(f, "LOW_PRIORITY ")?;
                }
                write!(f, "WRITE")?;
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Hive-specific `SET LOCATION` helper used in some `LOAD DATA` statements.
pub struct HiveSetLocation {
    /// Whether the `SET` keyword was present.
    pub has_set: bool,
    /// The location identifier.
    pub location: Ident,
}

impl fmt::Display for HiveSetLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.has_set {
            write!(f, "SET ")?;
        }
        write!(f, "LOCATION {}", self.location)
    }
}

/// MySQL `ALTER TABLE` only  [FIRST | AFTER column_name]
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// MySQL `ALTER TABLE` column position specifier: `FIRST` or `AFTER <column>`.
pub enum MySQLColumnPosition {
    /// Place the column first in the table.
    First,
    /// Place the column after the specified identifier.
    After(Ident),
}

impl Display for MySQLColumnPosition {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MySQLColumnPosition::First => write!(f, "FIRST"),
            MySQLColumnPosition::After(ident) => write!(f, "AFTER {ident}"),
        }
    }
}

/// MySQL `CREATE VIEW` algorithm parameter: [ALGORITHM = {UNDEFINED | MERGE | TEMPTABLE}]
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// MySQL `CREATE VIEW` algorithm options.
pub enum CreateViewAlgorithm {
    /// `UNDEFINED` algorithm.
    Undefined,
    /// `MERGE` algorithm.
    Merge,
    /// `TEMPTABLE` algorithm.
    TempTable,
}

impl Display for CreateViewAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CreateViewAlgorithm::Undefined => write!(f, "UNDEFINED"),
            CreateViewAlgorithm::Merge => write!(f, "MERGE"),
            CreateViewAlgorithm::TempTable => write!(f, "TEMPTABLE"),
        }
    }
}
/// MySQL `CREATE VIEW` security parameter: [SQL SECURITY { DEFINER | INVOKER }]
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// MySQL `CREATE VIEW` SQL SECURITY options.
pub enum CreateViewSecurity {
    /// The view runs with the privileges of the definer.
    Definer,
    /// The view runs with the privileges of the invoker.
    Invoker,
}

impl Display for CreateViewSecurity {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CreateViewSecurity::Definer => write!(f, "DEFINER"),
            CreateViewSecurity::Invoker => write!(f, "INVOKER"),
        }
    }
}

/// [MySQL] `CREATE VIEW` additional parameters
///
/// [MySQL]: https://dev.mysql.com/doc/refman/9.1/en/create-view.html
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct CreateViewParams {
    /// Optional view algorithm (e.g., MERGE, TEMPTABLE).
    pub algorithm: Option<CreateViewAlgorithm>,
    /// Optional definer (the security principal that will own the view).
    pub definer: Option<GranteeName>,
    /// Optional SQL SECURITY setting for the view.
    pub security: Option<CreateViewSecurity>,
}

impl Display for CreateViewParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let CreateViewParams {
            algorithm,
            definer,
            security,
        } = self;
        if let Some(algorithm) = algorithm {
            write!(f, "ALGORITHM = {algorithm} ")?;
        }
        if let Some(definers) = definer {
            write!(f, "DEFINER = {definers} ")?;
        }
        if let Some(security) = security {
            write!(f, "SQL SECURITY {security} ")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Key/Value, where the value is a (optionally named) list of identifiers
///
/// ```sql
/// UNION = (tbl_name[,tbl_name]...)
/// ENGINE = ReplicatedMergeTree('/table_name','{replica}', ver)
/// ENGINE = SummingMergeTree([columns])
/// ```
pub struct NamedParenthesizedList {
    /// The option key (identifier) for this named list.
    pub key: Ident,
    /// Optional secondary name associated with the key.
    pub name: Option<Ident>,
    /// The list of identifier values for the key.
    pub values: Vec<Ident>,
}

/// Snowflake `WITH ROW ACCESS POLICY policy_name ON (identifier, ...)`
///
/// <https://docs.snowflake.com/en/sql-reference/sql/create-table>
/// <https://docs.snowflake.com/en/user-guide/security-row-intro>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct RowAccessPolicy {
    /// The fully-qualified policy object name.
    pub policy: ObjectName,
    /// Identifiers for the columns or objects the policy applies to.
    pub on: Vec<Ident>,
}

impl RowAccessPolicy {
    /// Create a new `RowAccessPolicy` for the given `policy` and `on` identifiers.
    pub fn new(policy: ObjectName, on: Vec<Ident>) -> Self {
        Self { policy, on }
    }
}

impl Display for RowAccessPolicy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "WITH ROW ACCESS POLICY {} ON ({})",
            self.policy,
            display_comma_separated(self.on.as_slice())
        )
    }
}

/// Snowflake `[ WITH ] STORAGE LIFECYCLE POLICY <policy_name> ON ( <col_name> [ , ... ] )`
///
/// <https://docs.snowflake.com/en/sql-reference/sql/create-table>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct StorageLifecyclePolicy {
    /// The fully-qualified policy object name.
    pub policy: ObjectName,
    /// Column names the policy applies to.
    pub on: Vec<Ident>,
}

impl Display for StorageLifecyclePolicy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "WITH STORAGE LIFECYCLE POLICY {} ON ({})",
            self.policy,
            display_comma_separated(self.on.as_slice())
        )
    }
}

/// Snowflake `WITH TAG ( tag_name = '<tag_value>', ...)`
///
/// <https://docs.snowflake.com/en/sql-reference/sql/create-table>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct Tag {
    /// The tag key (can be qualified).
    pub key: ObjectName,
    /// The tag value as a string.
    pub value: String,
}

impl Tag {
    /// Create a new `Tag` with the given key and value.
    pub fn new(key: ObjectName, value: String) -> Self {
        Self { key, value }
    }
}

impl Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}='{}'", self.key, self.value)
    }
}

/// Snowflake `WITH CONTACT ( purpose = contact [ , purpose = contact ...] )`
///
/// <https://docs.snowflake.com/en/sql-reference/sql/create-database>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct ContactEntry {
    /// The purpose label for the contact entry.
    pub purpose: String,
    /// The contact information associated with the purpose.
    pub contact: String,
}

impl Display for ContactEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} = {}", self.purpose, self.contact)
    }
}

/// Helper to indicate if a comment includes the `=` in the display form
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CommentDef {
    /// Includes `=` when printing the comment, as `COMMENT = 'comment'`
    /// Does not include `=` when printing the comment, as `COMMENT 'comment'`
    WithEq(String),
    /// Comment variant that omits the `=` when displayed.
    WithoutEq(String),
}

impl Display for CommentDef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommentDef::WithEq(comment) | CommentDef::WithoutEq(comment) => write!(f, "{comment}"),
        }
    }
}

/// Helper to indicate if a collection should be wrapped by a symbol in the display form
///
/// [`Display`] is implemented for every [`Vec<T>`] where `T: Display`.
/// The string output is a comma separated list for the vec items
///
/// # Examples
/// ```
/// # use sqlparser::ast::WrappedCollection;
/// let items = WrappedCollection::Parentheses(vec!["one", "two", "three"]);
/// assert_eq!("(one, two, three)", items.to_string());
///
/// let items = WrappedCollection::NoWrapping(vec!["one", "two", "three"]);
/// assert_eq!("one, two, three", items.to_string());
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum WrappedCollection<T> {
    /// Print the collection without wrapping symbols, as `item, item, item`
    NoWrapping(T),
    /// Wraps the collection in Parentheses, as `(item, item, item)`
    Parentheses(T),
}

impl<T> Display for WrappedCollection<Vec<T>>
where
    T: Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WrappedCollection::NoWrapping(inner) => {
                write!(f, "{}", display_comma_separated(inner.as_slice()))
            }
            WrappedCollection::Parentheses(inner) => {
                write!(f, "({})", display_comma_separated(inner.as_slice()))
            }
        }
    }
}

/// Represents a single PostgreSQL utility option.
///
/// A utility option is a key-value pair where the key is an identifier (IDENT) and the value
/// can be one of the following:
/// - A number with an optional sign (`+` or `-`). Example: `+10`, `-10.2`, `3`
/// - A non-keyword string. Example: `option1`, `'option2'`, `"option3"`
/// - keyword: `TRUE`, `FALSE`, `ON` (`off` is also accept).
/// - Empty. Example: `ANALYZE` (identifier only)
///
/// Utility options are used in various PostgreSQL DDL statements, including statements such as
/// `CLUSTER`, `EXPLAIN`, `VACUUM`, and `REINDEX`. These statements format options as `( option [, ...] )`.
///
/// [CLUSTER](https://www.postgresql.org/docs/current/sql-cluster.html)
/// [EXPLAIN](https://www.postgresql.org/docs/current/sql-explain.html)
/// [VACUUM](https://www.postgresql.org/docs/current/sql-vacuum.html)
/// [REINDEX](https://www.postgresql.org/docs/current/sql-reindex.html)
///
/// For example, the `EXPLAIN` AND `VACUUM` statements with options might look like this:
/// ```sql
/// EXPLAIN (ANALYZE, VERBOSE TRUE, FORMAT TEXT) SELECT * FROM my_table;
///
/// VACUUM (VERBOSE, ANALYZE ON, PARALLEL 10) my_table;
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct UtilityOption {
    /// The option name (identifier).
    pub name: Ident,
    /// Optional argument for the option (number, string, keyword, etc.).
    pub arg: Option<Expr>,
}

impl Display for UtilityOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(ref arg) = self.arg {
            write!(f, "{} {}", self.name, arg)
        } else {
            write!(f, "{}", self.name)
        }
    }
}

/// Represents the different options available for `SHOW`
/// statements to filter the results. Example from Snowflake:
/// <https://docs.snowflake.com/en/sql-reference/sql/show-tables>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct ShowStatementOptions {
    /// Optional scope to show in (for example: TABLE, SCHEMA).
    pub show_in: Option<ShowStatementIn>,
    /// Optional `STARTS WITH` filter value.
    pub starts_with: Option<ValueWithSpan>,
    /// Optional `LIMIT` expression.
    pub limit: Option<Expr>,
    /// Optional `FROM` value used with `LIMIT`.
    pub limit_from: Option<ValueWithSpan>,
    /// Optional filter position (infix or suffix) for `LIKE`/`FILTER`.
    pub filter_position: Option<ShowStatementFilterPosition>,
}

impl Display for ShowStatementOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_with_root_only(f, false)
    }
}

impl ShowStatementOptions {
    fn fmt_with_root_only(&self, f: &mut fmt::Formatter<'_>, root_only: bool) -> fmt::Result {
        let (like_in_infix, like_in_suffix) = match &self.filter_position {
            Some(ShowStatementFilterPosition::Infix(filter)) => {
                (format!(" {filter}"), "".to_string())
            }
            Some(ShowStatementFilterPosition::Suffix(filter)) => {
                ("".to_string(), format!(" {filter}"))
            }
            None => ("".to_string(), "".to_string()),
        };
        write!(
            f,
            "{like_in_infix}{show_in}{starts_with}{root_only}{limit}{from}{like_in_suffix}",
            root_only = if root_only { " ROOT ONLY" } else { "" },
            show_in = match &self.show_in {
                Some(i) => format!(" {i}"),
                None => String::new(),
            },
            starts_with = match &self.starts_with {
                Some(s) => format!(" STARTS WITH {s}"),
                None => String::new(),
            },
            limit = match &self.limit {
                Some(l) => format!(" LIMIT {l}"),
                None => String::new(),
            },
            from = match &self.limit_from {
                Some(f) => format!(" FROM {f}"),
                None => String::new(),
            }
        )?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// The element family listed by a `SHOW SEMANTIC { DIMENSIONS | FACTS | METRICS }`
/// statement.
pub enum ShowSemanticElementKind {
    /// `SHOW SEMANTIC DIMENSIONS`.
    Dimensions,
    /// `SHOW SEMANTIC FACTS`.
    Facts,
    /// `SHOW SEMANTIC METRICS`.
    Metrics,
}

/// LIMIT syntax information for SHOW SEMANTIC DIMENSIONS diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum ShowSemanticLimitSyntax {
    /// The span of the explicit ALL operand.
    All(Span),
    /// The span of the LIMIT keyword when there is no operand at EOF.
    Missing(Span),
    /// The span of the statement separator following LIMIT without an operand.
    Semicolon(Span),
    /// The span of the sign at the start of an explicit count expression.
    LeadingMinus(Span),
}

impl fmt::Display for ShowSemanticElementKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ShowSemanticElementKind::Dimensions => write!(f, "DIMENSIONS"),
            ShowSemanticElementKind::Facts => write!(f, "FACTS"),
            ShowSemanticElementKind::Metrics => write!(f, "METRICS"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Where a `SHOW` filter appears relative to the main clause.
pub enum ShowStatementFilterPosition {
    /// Put the filter in an infix position (e.g. `SHOW COLUMNS LIKE '%name%' IN TABLE tbl`).
    Infix(ShowStatementFilter), // For example: SHOW COLUMNS LIKE '%name%' IN TABLE tbl
    /// Put the filter in a suffix position (e.g. `SHOW COLUMNS IN tbl LIKE '%name%'`).
    Suffix(ShowStatementFilter), // For example: SHOW COLUMNS IN tbl LIKE '%name%'
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Parent object types usable with `SHOW ... IN <parent>` clauses.
pub enum ShowStatementInParentType {
    /// ACCOUNT parent type for SHOW statements.
    Account,
    /// APPLICATION parent type for SHOW statements.
    Application,
    /// APPLICATION PACKAGE parent type for SHOW statements.
    ApplicationPackage,
    /// LISTING parent type for SHOW statements.
    Listing,
    /// CLASS parent type for SHOW statements.
    Class,
    /// DATABASE parent type for SHOW statements.
    Database,
    /// GRAPH parent type for `SHOW COMMITTED TASKS`.
    Graph,
    /// SCHEMA parent type for SHOW statements.
    Schema,
    /// TABLE parent type for SHOW statements.
    Table,
    /// VIEW parent type for SHOW statements.
    View,
}

impl fmt::Display for ShowStatementInParentType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ShowStatementInParentType::Account => write!(f, "ACCOUNT"),
            ShowStatementInParentType::Application => write!(f, "APPLICATION"),
            ShowStatementInParentType::ApplicationPackage => write!(f, "APPLICATION PACKAGE"),
            ShowStatementInParentType::Listing => write!(f, "LISTING"),
            ShowStatementInParentType::Class => write!(f, "CLASS"),
            ShowStatementInParentType::Database => write!(f, "DATABASE"),
            ShowStatementInParentType::Graph => write!(f, "GRAPH"),
            ShowStatementInParentType::Schema => write!(f, "SCHEMA"),
            ShowStatementInParentType::Table => write!(f, "TABLE"),
            ShowStatementInParentType::View => write!(f, "VIEW"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Entity scope for the `SHOW <kind> POLICIES ... ON { ACCOUNT | USER <name> }`
/// form, which reads a policy's attachment to an entity rather than the policy
/// catalog.
pub enum ShowPolicyEntity {
    /// `ON ACCOUNT`.
    Account,
    /// `ON USER <name>`.
    User(ObjectName),
}

impl fmt::Display for ShowPolicyEntity {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ShowPolicyEntity::Account => write!(f, "ACCOUNT"),
            ShowPolicyEntity::User(name) => write!(f, "USER {name}"),
        }
    }
}

/// Attachment target for SHOW FEATURE POLICIES.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum ShowFeaturePolicyEntity {
    /// The current account.
    Account,
    /// A database.
    Database(ObjectName),
    /// A Native App.
    Application(ObjectName),
}

impl fmt::Display for ShowFeaturePolicyEntity {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Account => write!(formatter, "ACCOUNT"),
            Self::Database(name) => write!(formatter, "DATABASE {name}"),
            Self::Application(name) => write!(formatter, "APPLICATION {name}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Represents a `SHOW ... IN` clause with optional parent qualifier and name.
pub struct ShowStatementIn {
    /// The clause that specifies what to show (e.g. COLUMNS, TABLES).
    pub clause: ShowStatementInClause,
    /// Optional parent type qualifier (ACCOUNT/DATABASE/...).
    pub parent_type: Option<ShowStatementInParentType>,
    /// Optional parent object name for the SHOW clause.
    #[cfg_attr(feature = "visitor", visit(with = "visit_relation"))]
    pub parent_name: Option<ObjectName>,
}

impl fmt::Display for ShowStatementIn {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.clause)?;
        if let Some(parent_type) = &self.parent_type {
            write!(f, " {parent_type}")?;
        }
        if let Some(parent_name) = &self.parent_name {
            write!(f, " {parent_name}")?;
        }
        Ok(())
    }
}

/// A Show Charset statement
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct ShowCharset {
    /// The statement can be written as `SHOW CHARSET` or `SHOW CHARACTER SET`
    /// true means CHARSET was used and false means CHARACTER SET was used
    pub is_shorthand: bool,
    /// Optional `LIKE`/`WHERE`-style filter for the statement.
    pub filter: Option<ShowStatementFilter>,
}

impl fmt::Display for ShowCharset {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "SHOW")?;
        if self.is_shorthand {
            write!(f, " CHARSET")?;
        } else {
            write!(f, " CHARACTER SET")?;
        }
        if let Some(filter) = &self.filter {
            write!(f, " {filter}")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Options for a `SHOW OBJECTS` statement.
pub struct ShowObjects {
    /// Whether to show terse output.
    pub terse: bool,
    /// Whether this is `SHOW DYNAMIC TABLES` rather than `SHOW OBJECTS`
    /// (Snowflake). Both share the option grammar (`LIKE` / `IN` / …).
    pub dynamic: bool,
    /// Whether this is `SHOW HYBRID TABLES` rather than `SHOW OBJECTS`
    /// (Snowflake). Shares the option grammar (`LIKE` / `IN` / …).
    pub hybrid: bool,
    /// Additional options controlling the SHOW output.
    pub show_options: ShowStatementOptions,
}

/// A storage location within a Snowflake `EXTERNAL VOLUME`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct ExternalVolumeStorageLocation {
    /// The `NAME` of the storage location.
    pub name: String,
    /// The `STORAGE_PROVIDER` (e.g. `'S3'`).
    pub storage_provider: String,
    /// The `STORAGE_BASE_URL` (e.g. `'s3://bucket/path/'`).
    pub storage_base_url: String,
    /// Optional `STORAGE_AWS_ROLE_ARN`.
    pub storage_aws_role_arn: Option<String>,
    /// Optional `STORAGE_AWS_ACCESS_POINT_ARN`.
    pub storage_aws_access_point_arn: Option<String>,
    /// Optional `STORAGE_AWS_EXTERNAL_ID`.
    pub storage_aws_external_id: Option<String>,
    /// SNS topic used for Parquet Direct file notifications.
    pub aws_sns_topic: Option<String>,
    /// Optional `AZURE_TENANT_ID`.
    pub azure_tenant_id: Option<String>,
    /// S3-compatible `CREDENTIALS` access key identifier.
    pub aws_key_id: Option<String>,
    /// S3-compatible `CREDENTIALS` secret access key.
    pub aws_secret_key: Option<String>,
    /// S3-compatible `STORAGE_ENDPOINT` declaration.
    pub storage_endpoint: Option<String>,
    /// Optional `USE_PRIVATELINK_ENDPOINT` declaration.
    pub use_privatelink_endpoint: Option<bool>,
    /// Optional `ENCRYPTION` settings.
    pub encryption: Option<ExternalVolumeEncryption>,
}

impl fmt::Display for ExternalVolumeStorageLocation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "NAME = '{}' STORAGE_PROVIDER = '{}' STORAGE_BASE_URL = '{}'",
            value::escape_single_quote_string(&self.name),
            value::escape_single_quote_string(&self.storage_provider),
            value::escape_single_quote_string(&self.storage_base_url),
        )?;
        if let Some(ref arn) = self.storage_aws_role_arn {
            write!(
                f,
                " STORAGE_AWS_ROLE_ARN = '{}'",
                value::escape_single_quote_string(arn)
            )?;
        }
        if let Some(ref arn) = self.storage_aws_access_point_arn {
            write!(
                f,
                " STORAGE_AWS_ACCESS_POINT_ARN = '{}'",
                value::escape_single_quote_string(arn)
            )?;
        }
        if let Some(ref ext_id) = self.storage_aws_external_id {
            write!(
                f,
                " STORAGE_AWS_EXTERNAL_ID = '{}'",
                value::escape_single_quote_string(ext_id)
            )?;
        }
        if let Some(ref tenant) = self.azure_tenant_id {
            write!(
                f,
                " AZURE_TENANT_ID = '{}'",
                value::escape_single_quote_string(tenant)
            )?;
        }
        if let Some(ref topic) = self.aws_sns_topic {
            write!(
                f,
                " AWS_SNS_TOPIC = '{}'",
                value::escape_single_quote_string(topic)
            )?;
        }
        if let Some(ref enc) = self.encryption {
            write!(f, " ENCRYPTION = ({enc})")?;
        }
        if self.aws_key_id.is_some() || self.aws_secret_key.is_some() {
            write!(f, " CREDENTIALS = (")?;
            if let Some(key_id) = &self.aws_key_id {
                write!(
                    f,
                    "AWS_KEY_ID = '{}'",
                    value::escape_single_quote_string(key_id)
                )?;
            }
            if let Some(secret_key) = &self.aws_secret_key {
                if self.aws_key_id.is_some() {
                    write!(f, " ")?;
                }
                write!(
                    f,
                    "AWS_SECRET_KEY = '{}'",
                    value::escape_single_quote_string(secret_key)
                )?;
            }
            write!(f, ")")?;
        }
        if let Some(endpoint) = &self.storage_endpoint {
            write!(
                f,
                " STORAGE_ENDPOINT = '{}'",
                value::escape_single_quote_string(endpoint)
            )?;
        }
        if let Some(enabled) = self.use_privatelink_endpoint {
            write!(
                f,
                " USE_PRIVATELINK_ENDPOINT = {}",
                if enabled { "TRUE" } else { "FALSE" }
            )?;
        }
        Ok(())
    }
}

/// Encryption settings for an `EXTERNAL VOLUME` storage location.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct ExternalVolumeEncryption {
    /// Encryption type: `'AWS_SSE_S3'`, `'AWS_SSE_KMS'`, or `'NONE'`.
    pub kind: String,
    /// Optional `KMS_KEY_ID`.
    pub kms_key_id: Option<String>,
}

impl fmt::Display for ExternalVolumeEncryption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "TYPE = '{}'",
            value::escape_single_quote_string(&self.kind)
        )?;
        if let Some(ref key_id) = self.kms_key_id {
            write!(
                f,
                " KMS_KEY_ID = '{}'",
                value::escape_single_quote_string(key_id)
            )?;
        }
        Ok(())
    }
}

/// Operations for `ALTER EXTERNAL VOLUME`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterExternalVolumeOperation {
    /// `ADD STORAGE_LOCATION = ( ... )`
    AddStorageLocation(ExternalVolumeStorageLocation),
    /// `SET ALLOW_WRITES = TRUE|FALSE`
    SetAllowWrites(bool),
    /// `SET COMMENT = '<string_literal>'`
    SetComment(String),
    #[doc = "`SET ALLOW_WRITES = TRUE|FALSE COMMENT = '<string_literal>'`"]
    SetProperties {
        #[doc = "The final ALLOW_WRITES assignment."]
        allow_writes: bool,
        #[doc = "The final COMMENT assignment."]
        comment: String,
    },
    /// `REMOVE STORAGE_LOCATION '<name>'`
    RemoveStorageLocation(String),
    #[doc = "`UPDATE STORAGE_LOCATION = '<name>' CREDENTIALS = (...)`"]
    UpdateStorageLocationCredentials {
        #[doc = "The storage location to update."]
        name: String,
        #[doc = "The replacement access key identifier."]
        aws_key_id: String,
        #[doc = "The replacement secret access key."]
        aws_secret_key: String,
    },
}

impl fmt::Display for AlterExternalVolumeOperation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterExternalVolumeOperation::AddStorageLocation(loc) => {
                write!(f, "ADD STORAGE_LOCATION = ({loc})")
            }
            AlterExternalVolumeOperation::SetAllowWrites(val) => {
                write!(
                    f,
                    "SET ALLOW_WRITES = {}",
                    if *val { "TRUE" } else { "FALSE" }
                )
            }
            AlterExternalVolumeOperation::SetComment(comment) => {
                write!(f, "SET COMMENT = '{}'", value::escape_single_quote_string(comment))
            }
            AlterExternalVolumeOperation::SetProperties {
                allow_writes,
                comment,
            } => {
                write!(
                    f,
                    "SET ALLOW_WRITES = {} COMMENT = '{}'",
                    if *allow_writes { "TRUE" } else { "FALSE" },
                    value::escape_single_quote_string(comment)
                )
            }
            AlterExternalVolumeOperation::RemoveStorageLocation(name) => {
                write!(
                    f,
                    "REMOVE STORAGE_LOCATION '{}'",
                    value::escape_single_quote_string(name)
                )
            }
            AlterExternalVolumeOperation::UpdateStorageLocationCredentials {
                name,
                aws_key_id,
                aws_secret_key,
            } => write!(
                f,
                "UPDATE STORAGE_LOCATION = '{}' CREDENTIALS = (AWS_KEY_ID = '{}' AWS_SECRET_KEY = '{}')",
                value::escape_single_quote_string(name),
                value::escape_single_quote_string(aws_key_id),
                value::escape_single_quote_string(aws_secret_key)
            ),
        }
    }
}

#[doc = "Operations for ALTER GIT REPOSITORY."]
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterGitRepositoryOperation {
    #[doc = "RENAME TO a new name."]
    RenameTo(ObjectName),
    #[doc = "SET properties."]
    Set(Vec<SqlOption>),
    #[doc = "UNSET properties."]
    Unset(Vec<Ident>),
    #[doc = "SET TAG list."]
    SetTags(Vec<Tag>),
    #[doc = "UNSET TAG list."]
    UnsetTags(Vec<ObjectName>),
}

impl fmt::Display for AlterGitRepositoryOperation {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::RenameTo(name) => write!(formatter, "RENAME TO {name}"),
            Self::Set(options) => write!(formatter, "SET {}", display_separated(options, " ")),
            Self::Unset(names) => write!(formatter, "UNSET {}", display_comma_separated(names)),
            Self::SetTags(tags) => write!(formatter, "SET TAG {}", display_comma_separated(tags)),
            Self::UnsetTags(tags) => {
                write!(formatter, "UNSET TAG {}", display_comma_separated(tags))
            }
        }
    }
}

/// Operations for `ALTER STREAMLIT`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterStreamlitOperation {
    /// `RENAME TO <new_name>`
    RenameTo(ObjectName),
    /// `ADD LIVE VERSION FROM LAST`
    AddLiveVersionFromLast,
    /// `ADD VERSION [IF NOT EXISTS] [<alias>] FROM '<source>' [COMMENT = '<comment>']`
    AddVersion {
        /// Optional version alias.
        alias: Option<Ident>,
        /// Whether an existing alias should be preserved.
        if_not_exists: bool,
        /// Source location.
        source: String,
        /// Optional version comment.
        comment: Option<String>,
    },
    /// `COMMIT`
    Commit,
    /// `ABORT`
    Abort,
    /// `PUSH [ TO '<git_branch_uri>' ] [ <options> ]`
    Push {
        /// Target Git branch URI.
        to: Option<String>,
        /// Credentials, author identity, and commit comment.
        options: Vec<SqlOption>,
    },
    /// `PULL`
    Pull,
    /// `SET <property> = <value> [ ... ]`
    Set(Vec<SqlOption>),
    /// `UNSET <property> [ , ... ]`
    Unset(Vec<Ident>),
}

impl fmt::Display for AlterStreamlitOperation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterStreamlitOperation::RenameTo(name) => write!(f, "RENAME TO {name}"),
            AlterStreamlitOperation::AddLiveVersionFromLast => {
                write!(f, "ADD LIVE VERSION FROM LAST")
            }
            AlterStreamlitOperation::AddVersion { alias, if_not_exists, source, comment } => {
                write!(f, "ADD VERSION")?;
                if *if_not_exists {
                    write!(f, " IF NOT EXISTS")?;
                }
                if let Some(alias) = alias {
                    write!(f, " {alias}")?;
                }
                write!(f, " FROM '{}'", value::escape_single_quote_string(source))?;
                if let Some(comment) = comment {
                    write!(f, " COMMENT = '{}'", value::escape_single_quote_string(comment))?;
                }
                Ok(())
            }
            AlterStreamlitOperation::Commit => write!(f, "COMMIT"),
            AlterStreamlitOperation::Abort => write!(f, "ABORT"),
            AlterStreamlitOperation::Push { to, options } => {
                write!(f, "PUSH")?;
                if let Some(uri) = to {
                    write!(f, " TO '{}'", value::escape_single_quote_string(uri))?;
                }
                for option in options {
                    write!(f, " {option}")?;
                }
                Ok(())
            }
            AlterStreamlitOperation::Pull => write!(f, "PULL"),
            AlterStreamlitOperation::Set(options) => {
                write!(f, "SET {}", display_separated(options, " "))
            }
            AlterStreamlitOperation::Unset(names) => {
                write!(f, "UNSET {}", display_comma_separated(names))
            }
        }
    }
}

/// Operations for `ALTER FILE FORMAT`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterFileFormatOperation {
    /// `RENAME TO <new_name>`
    RenameTo(ObjectName),
    /// `SET <format_option> = <value> [...] [ COMMENT = '<string>' ]`
    Set {
        /// The format options being set.
        options: KeyValueOptions,
        /// Optional `COMMENT` value.
        comment: Option<String>,
    },
    /// `UNSET <format_option> [, ...] [ , COMMENT ]`
    Unset {
        /// The format option names being unset.
        options: Vec<Ident>,
        /// Whether `COMMENT` is being unset.
        unset_comment: bool,
    },
}

impl fmt::Display for AlterFileFormatOperation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterFileFormatOperation::RenameTo(name) => {
                write!(f, "RENAME TO {name}")
            }
            AlterFileFormatOperation::Set { options, comment } => {
                write!(f, "SET")?;
                if !options.options.is_empty() {
                    write!(f, " {options}")?;
                }
                if let Some(c) = comment {
                    write!(f, " COMMENT = '{}'", value::escape_single_quote_string(c))?;
                }
                Ok(())
            }
            AlterFileFormatOperation::Unset {
                options,
                unset_comment,
            } => {
                write!(f, "UNSET ")?;
                let mut names: Vec<String> = options.iter().map(ToString::to_string).collect();
                if *unset_comment {
                    names.push("COMMENT".to_string());
                }
                write!(f, "{}", names.join(", "))
            }
        }
    }
}

/// Operations for `ALTER STAGE`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterStageOperation {
    /// `UNSET STAGE_UNDROP_RETENTION_TIME_IN_DAYS`.
    UnsetRetention,
    /// `RENAME TO <new_name>`
    RenameTo(ObjectName),
    /// `SET <stage-params/options>` — the same property groups as `CREATE STAGE`.
    Set {
        /// Internal/external stage parameters (URL, STORAGE_INTEGRATION,
        /// CREDENTIALS, ENCRYPTION, ENDPOINT).
        stage_params: StageParamsObject,
        /// Directory table parameters (`DIRECTORY = (...)`).
        directory_table_params: KeyValueOptions,
        /// File format options (`FILE_FORMAT = (...)`).
        file_format: KeyValueOptions,
        /// Copy options (`COPY_OPTIONS = (...)`).
        copy_options: KeyValueOptions,
        /// Optional `COMMENT` value.
        comment: Option<String>,
    },
    /// `REFRESH [ SUBPATH = '<relative-path>' ]` — refresh the stage's
    /// directory table from the current file listing.
    Refresh {
        /// Optional `SUBPATH = '<string>'` clause scoping the refresh.
        subpath: Option<String>,
    },
}

impl fmt::Display for AlterStageOperation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterStageOperation::UnsetRetention => {
                f.write_str("UNSET STAGE_UNDROP_RETENTION_TIME_IN_DAYS")
            }
            AlterStageOperation::RenameTo(name) => {
                write!(f, "RENAME TO {name}")
            }
            AlterStageOperation::Refresh { subpath } => {
                f.write_str("REFRESH")?;
                if let Some(subpath) = subpath {
                    write!(f, " SUBPATH = '{subpath}'")?;
                }
                Ok(())
            }
            AlterStageOperation::Set {
                stage_params,
                directory_table_params,
                file_format,
                copy_options,
                comment,
            } => {
                write!(f, "SET{stage_params}")?;
                if !directory_table_params.options.is_empty() {
                    write!(f, " DIRECTORY=({directory_table_params})")?;
                }
                if !file_format.options.is_empty() {
                    write!(f, " FILE_FORMAT=({file_format})")?;
                }
                if !copy_options.options.is_empty() {
                    write!(f, " COPY_OPTIONS=({copy_options})")?;
                }
                if let Some(comment) = comment {
                    write!(f, " COMMENT='{comment}'")?;
                }
                Ok(())
            }
        }
    }
}

/// A `<key> = <value>` pair inside `ALTER WAREHOUSE … SET …`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct WarehouseParam {
    /// Property name (e.g. `WAREHOUSE_SIZE`).
    pub name: Ident,
    /// Property value expression (e.g. `MEDIUM`, `60`, `'small'`).
    pub value: Expr,
}

impl fmt::Display for WarehouseParam {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} = {}", self.name, self.value)
    }
}

/// Operations for `ALTER WAREHOUSE`.
///
/// See <https://docs.snowflake.com/en/sql-reference/sql/alter-warehouse>.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterWarehouseOperation {
    /// `SET <param> = <value> [, ...]`
    Set {
        /// Raw `key = value` pairs; not validated against the Snowflake property
        /// catalogue because the executor doesn't read them.
        params: Vec<WarehouseParam>,
    },
    /// `UNSET <param> [, ...]`
    Unset {
        /// Property names to unset.
        params: Vec<Ident>,
    },
    /// `UNSET DCM PROJECT`
    UnsetDcmProject,
    /// `SUSPEND`
    Suspend,
    /// `RESUME [IF SUSPENDED]`
    Resume {
        /// `IF SUSPENDED` flag.
        if_suspended: bool,
    },
    /// `RENAME TO <new_name>`
    RenameTo {
        /// New warehouse name.
        new_name: ObjectName,
    },
    /// `ABORT ALL QUERIES`
    AbortAllQueries,
    /// `ADD TABLES (<table_name> [, ...])`
    AddTables {
        /// Tables to associate with the warehouse.
        tables: Vec<ObjectName>,
    },
    /// `DROP TABLES (<table_name> [, ...])`
    DropTables {
        /// Tables to disassociate from the warehouse.
        tables: Vec<ObjectName>,
    },
    /// `ENABLE`
    Enable,
    /// `DISABLE`
    Disable,
}

impl fmt::Display for AlterWarehouseOperation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterWarehouseOperation::Set { params } => {
                write!(f, "SET ")?;
                for (i, p) in params.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{p}")?;
                }
                Ok(())
            }
            AlterWarehouseOperation::Unset { params } => {
                write!(f, "UNSET ")?;
                for (i, p) in params.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{p}")?;
                }
                Ok(())
            }
            AlterWarehouseOperation::UnsetDcmProject => write!(f, "UNSET DCM PROJECT"),
            AlterWarehouseOperation::Suspend => write!(f, "SUSPEND"),
            AlterWarehouseOperation::Resume { if_suspended } => {
                write!(f, "RESUME")?;
                if *if_suspended {
                    write!(f, " IF SUSPENDED")?;
                }
                Ok(())
            }
            AlterWarehouseOperation::RenameTo { new_name } => {
                write!(f, "RENAME TO {new_name}")
            }
            AlterWarehouseOperation::AbortAllQueries => write!(f, "ABORT ALL QUERIES"),
            AlterWarehouseOperation::AddTables { tables } => {
                write!(f, "ADD TABLES ({})", display_comma_separated(tables))
            }
            AlterWarehouseOperation::DropTables { tables } => {
                write!(f, "DROP TABLES ({})", display_comma_separated(tables))
            }
            AlterWarehouseOperation::Enable => write!(f, "ENABLE"),
            AlterWarehouseOperation::Disable => write!(f, "DISABLE"),
        }
    }
}

/// A `<key> = <value>` pair inside `CREATE ACCOUNT` or `ALTER ACCOUNT … SET …`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct AccountOption {
    /// Property name (e.g. `ADMIN_NAME`, `EDITION`).
    pub name: Ident,
    /// Property value expression (e.g. `'secret'`, `STANDARD`, `TRUE`).
    pub value: Expr,
}

impl fmt::Display for AccountOption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} = {}", self.name, self.value)
    }
}

/// Operations for `ALTER ACCOUNT`.
///
/// See <https://docs.snowflake.com/en/sql-reference/sql/alter-account>.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterAccountOperation {
    /// `ADD ORGANIZATION USER GROUP <group_name>`
    AddOrganizationUserGroup(Ident),
    /// `REMOVE ORGANIZATION USER GROUP <group_name>`
    RemoveOrganizationUserGroup(Ident),
    #[doc = "SET TAG <name> = '<value>' [, ...]"]
    SetTags {
        #[doc = "Tag assignments."]
        tags: Vec<Tag>,
    },
    #[doc = "UNSET TAG <name> [, ...]"]
    UnsetTags {
        #[doc = "Tags to remove."]
        tags: Vec<ObjectName>,
    },
    /// `SET <param> = <value> [, ...]`
    Set {
        /// Raw `key = value` pairs; not validated against the Snowflake property
        /// catalogue because the executor doesn't read them.
        params: Vec<AccountOption>,
    },
    /// `UNSET <param> [, ...]`
    Unset {
        /// Parameter names to remove from the account-level override bag.
        params: Vec<Ident>,
    },
    /// `RENAME TO <new_name>`
    RenameTo {
        /// New account name.
        new_name: Ident,
    },
    /// `SET { AUTHENTICATION | PASSWORD | SESSION } POLICY <policy_name>`
    SetPolicy {
        /// The kind of policy being attached to the account.
        policy_kind: UserPolicyKind,
        /// The identifier of the policy to attach.
        policy: Ident,
    },
    /// `SET PASSWORD POLICY <policy_name> FORCE`
    SetPasswordPolicyForce {
        /// The qualified name of the password policy to attach.
        policy: ObjectName,
    },
    #[doc = "SET SESSION POLICY <policy_name> [ FOR ALL { PERSON | SERVICE } USERS ] [ FORCE ]"]
    SetSessionPolicy {
        #[doc = "The qualified policy name."]
        policy: ObjectName,
        #[doc = "Whether to replace an existing attachment."]
        force: bool,
        #[doc = "The account user class, if specified."]
        user_class: Option<Ident>,
    },
    #[doc = "UNSET SESSION POLICY FOR ALL { PERSON | SERVICE } USERS"]
    UnsetSessionPolicy {
        #[doc = "The account user class."]
        user_class: Ident,
    },
    #[doc = "SET AUTHENTICATION POLICY <policy_name> [ FOR ALL { PERSON | SERVICE } USERS ] [ FORCE ]"]
    SetAuthenticationPolicy {
        #[doc = "The qualified policy name."]
        policy: ObjectName,
        #[doc = "Whether to replace an existing attachment."]
        force: bool,
        #[doc = "The account user class, if specified."]
        user_class: Option<Ident>,
    },
    #[doc = "UNSET AUTHENTICATION POLICY FOR ALL { PERSON | SERVICE } USERS"]
    UnsetAuthenticationPolicy {
        #[doc = "The account user class."]
        user_class: Ident,
    },
    #[doc = "SET DATA MOVEMENT POLICY <policy_name> [ FORCE ]"]
    SetDataMovementPolicy {
        #[doc = "The qualified policy name."]
        policy: ObjectName,
        #[doc = "Whether to replace an existing attachment."]
        force: bool,
    },
    #[doc = "UNSET DATA MOVEMENT POLICY"]
    UnsetDataMovementPolicy,
    #[doc = "SET PACKAGES POLICY <policy_name> [ FORCE ]"]
    SetPackagesPolicy {
        #[doc = "The qualified policy name."]
        policy: ObjectName,
        #[doc = "Whether to replace an existing attachment."]
        force: bool,
    },
    #[doc = "UNSET PACKAGES POLICY"]
    UnsetPackagesPolicy,
    #[doc = "SET MULTI PARTY APPROVAL POLICY <policy_name> [ FORCE ]"]
    SetMultiPartyApprovalPolicy {
        #[doc = "The qualified policy name."]
        policy: ObjectName,
        #[doc = "Whether to replace an existing attachment."]
        force: bool,
    },
    #[doc = "UNSET MULTI PARTY APPROVAL POLICY"]
    UnsetMultiPartyApprovalPolicy,
    /// `UNSET { AUTHENTICATION | PASSWORD | SESSION } POLICY`
    UnsetPolicy {
        /// The kind of policy being detached from the account.
        policy_kind: UserPolicyKind,
    },
}

impl fmt::Display for AlterAccountOperation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterAccountOperation::AddOrganizationUserGroup(name) => {
                write!(f, "ADD ORGANIZATION USER GROUP {name}")
            }
            AlterAccountOperation::RemoveOrganizationUserGroup(name) => {
                write!(f, "REMOVE ORGANIZATION USER GROUP {name}")
            }
            AlterAccountOperation::SetTags { tags } => {
                write!(f, "SET TAG {}", display_comma_separated(tags))
            }
            AlterAccountOperation::UnsetTags { tags } => {
                write!(f, "UNSET TAG {}", display_comma_separated(tags))
            }
            AlterAccountOperation::SetPolicy {
                policy_kind,
                policy,
            } => write!(f, "SET {policy_kind} POLICY {policy}"),
            AlterAccountOperation::SetPasswordPolicyForce { policy } => {
                write!(f, "SET PASSWORD POLICY {policy} FORCE")
            }
            AlterAccountOperation::SetSessionPolicy {
                policy,
                force,
                user_class,
            } => {
                write!(f, "SET SESSION POLICY {policy}")?;
                if let Some(user_class) = user_class {
                    write!(f, " FOR ALL {user_class} USERS")?;
                }
                if *force {
                    write!(f, " FORCE")?;
                }
                Ok(())
            }
            AlterAccountOperation::SetAuthenticationPolicy {
                policy,
                force,
                user_class,
            } => {
                write!(f, "SET AUTHENTICATION POLICY {policy}")?;
                if let Some(user_class) = user_class {
                    write!(f, " FOR ALL {user_class} USERS")?;
                }
                if *force {
                    write!(f, " FORCE")?;
                }
                Ok(())
            }
            AlterAccountOperation::SetDataMovementPolicy { policy, force } => {
                write!(f, "SET DATA MOVEMENT POLICY {policy}")?;
                if *force {
                    write!(f, " FORCE")?;
                }
                Ok(())
            }
            AlterAccountOperation::UnsetDataMovementPolicy => {
                write!(f, "UNSET DATA MOVEMENT POLICY")
            }
            AlterAccountOperation::UnsetSessionPolicy { user_class } => {
                write!(f, "UNSET SESSION POLICY FOR ALL {user_class} USERS")
            }
            AlterAccountOperation::UnsetAuthenticationPolicy { user_class } => {
                write!(f, "UNSET AUTHENTICATION POLICY FOR ALL {user_class} USERS")
            }
            AlterAccountOperation::SetPackagesPolicy { policy, force } => {
                write!(f, "SET PACKAGES POLICY {policy}")?;
                if *force {
                    write!(f, " FORCE")?;
                }
                Ok(())
            }
            AlterAccountOperation::UnsetPackagesPolicy => {
                write!(f, "UNSET PACKAGES POLICY")
            }
            AlterAccountOperation::SetMultiPartyApprovalPolicy { policy, force } => {
                write!(f, "SET MULTI PARTY APPROVAL POLICY {policy}")?;
                if *force {
                    write!(f, " FORCE")?;
                }
                Ok(())
            }
            AlterAccountOperation::UnsetMultiPartyApprovalPolicy => {
                write!(f, "UNSET MULTI PARTY APPROVAL POLICY")
            }
            AlterAccountOperation::UnsetPolicy { policy_kind } => {
                write!(f, "UNSET {policy_kind} POLICY")
            }
            AlterAccountOperation::Set { params } => {
                write!(f, "SET ")?;
                for (i, p) in params.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{p}")?;
                }
                Ok(())
            }
            AlterAccountOperation::Unset { params } => {
                write!(f, "UNSET ")?;
                display_comma_separated(params).fmt(f)
            }
            AlterAccountOperation::RenameTo { new_name } => {
                write!(f, "RENAME TO {new_name}")
            }
        }
    }
}

/// Operand of a `CREATE TASK GRAPH` property clause.
///
/// The value is kept unvalidated: `crates/transform` normalizes the overlap
/// policy and checks the numeric bounds, reproducing Snowflake's
/// `001422`/`001008` diagnostics for the wrong shape.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum TaskGraphPropertyValue {
    /// A bare identifier/keyword or a quoted string.
    Word {
        /// The word text as written, without quotes.
        value: String,
        /// How the operand was quoted, which keeps the diagnostic wording
        /// (`x`, `'x'` or `"x"`) and the enum case handling distinct.
        quote: TaskGraphQuote,
    },
    /// A numeric literal with any leading `-` folded into `text`.
    Number(String),
    /// `NULL`, which leaves the property at its default.
    Null,
}

/// Quoting style of a task-graph property operand.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum TaskGraphQuote {
    /// A bare identifier or keyword; the enum comparison is case-insensitive.
    Bare,
    /// A single-quoted string, compared exactly.
    Single,
    /// A double-quoted identifier, compared exactly.
    Double,
}

impl fmt::Display for TaskGraphPropertyValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskGraphPropertyValue::Word {
                value,
                quote: TaskGraphQuote::Single,
            } => write!(f, "{}", Value::SingleQuotedString(value.clone())),
            TaskGraphPropertyValue::Word {
                value,
                quote: TaskGraphQuote::Double,
            } => fmt_ident(f, value, Some('"')),
            TaskGraphPropertyValue::Word {
                value,
                quote: TaskGraphQuote::Bare,
            } => f.write_str(value),
            TaskGraphPropertyValue::Number(text) => f.write_str(text),
            TaskGraphPropertyValue::Null => f.write_str("NULL"),
        }
    }
}

/// Operation for [`Statement::AlterTaskGraph`].
///
/// See <https://docs.snowflake.com/en/sql-reference/sql/alter-task-graph>.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterTaskGraphOperation {
    /// `SET <property> = <value> [, ...]`
    Set(Vec<AlterTaskGraphProperty>),
    /// `UNSET <property> [, ...]`
    Unset(Vec<AlterTaskGraphPropertyName>),
    /// `SET TAG <tag> = <value> [, ...]`
    SetTags(Vec<AlterTaskGraphTagAssignment>),
    /// `UNSET TAG <tag> [, ...]`
    UnsetTags(Vec<ObjectName>),
    /// `SET CONTACT <purpose> = <contact> [, ...]`
    SetContact(Vec<AlterTaskGraphContactAssignment>),
    /// `UNSET CONTACT <purpose> [, ...]`
    UnsetContact(Vec<String>),
    /// `SET TASK_DEFAULTS (key = value, ...)`; merged into the staged defaults.
    SetTaskDefaults(Vec<TaskGraphDefault>),
    /// `UNSET TASK_DEFAULTS (key, ...)`; only the named entries are removed.
    UnsetTaskDefaults(Vec<TaskGraphDefaultKey>),
    /// `MODIFY WHEN <condition>`; replaces the graph's staged condition.
    ModifyWhen(Expr),
    /// `REMOVE WHEN`; clears the graph's staged condition.
    RemoveWhen,
    /// `COMMIT`; publishes the staged graph as a new immutable version.
    Commit,
    /// `REVERT`; restores the staged graph and member state to the last
    /// deployment without publishing a new version.
    Revert,
    /// `RESUME`; starts the graph's committed schedule/WHEN trigger.
    Resume,
    /// `SUSPEND`; stops new runs without touching in-flight work.
    Suspend,
}

impl fmt::Display for AlterTaskGraphOperation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterTaskGraphOperation::Set(properties) => write!(
                f,
                "SET {}",
                display_comma_separated(properties.as_slice())
            ),
            AlterTaskGraphOperation::Unset(properties) => write!(
                f,
                "UNSET {}",
                display_comma_separated(properties.as_slice())
            ),
            AlterTaskGraphOperation::SetTags(assignments) => write!(
                f,
                "SET TAG {}",
                display_comma_separated(assignments.as_slice())
            ),
            AlterTaskGraphOperation::UnsetTags(tags) => write!(
                f,
                "UNSET TAG {}",
                display_comma_separated(tags.as_slice())
            ),
            AlterTaskGraphOperation::SetContact(assignments) => write!(
                f,
                "SET CONTACT {}",
                display_comma_separated(assignments.as_slice())
            ),
            AlterTaskGraphOperation::UnsetContact(purposes) => write!(
                f,
                "UNSET CONTACT {}",
                display_comma_separated(purposes.as_slice())
            ),
            AlterTaskGraphOperation::SetTaskDefaults(defaults) => {
                write!(f, "SET TASK_DEFAULTS (")?;
                display_comma_separated(defaults).fmt(f)?;
                write!(f, ")")
            }
            AlterTaskGraphOperation::UnsetTaskDefaults(keys) => {
                write!(f, "UNSET TASK_DEFAULTS (")?;
                display_comma_separated(keys).fmt(f)?;
                write!(f, ")")
            }
            AlterTaskGraphOperation::ModifyWhen(condition) => {
                write!(f, "MODIFY WHEN {condition}")
            }
            AlterTaskGraphOperation::RemoveWhen => write!(f, "REMOVE WHEN"),
            AlterTaskGraphOperation::Commit => write!(f, "COMMIT"),
            AlterTaskGraphOperation::Revert => write!(f, "REVERT"),
            AlterTaskGraphOperation::Resume => write!(f, "RESUME"),
            AlterTaskGraphOperation::Suspend => write!(f, "SUSPEND"),
        }
    }
}

/// One `purpose = contact` entry of `ALTER TASK GRAPH … SET CONTACT`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct AlterTaskGraphContactAssignment {
    /// The purpose spelled as written, without quotes. Cloud echoes this
    /// spelling in an invalid-purpose rejection, so it is kept as a string
    /// that identifier canonicalization does not fold.
    pub purpose: String,
    /// The contact name, resolved against the session database and schema.
    pub contact: ObjectName,
}

impl fmt::Display for AlterTaskGraphContactAssignment {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} = {}", self.purpose, self.contact)
    }
}

/// One `key = value` entry of `ALTER TASK GRAPH … SET TASK_DEFAULTS`, or the
/// `EXECUTE AS USER <user>` form.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct TaskGraphDefault {
    /// The parameter name.
    pub key: TaskGraphDefaultKey,
    /// The parameter value.
    pub value: TaskGraphDefaultValue,
}

impl fmt::Display for TaskGraphDefault {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.key == TaskGraphDefaultKey::ExecuteAsUser {
            write!(f, "EXECUTE AS USER {}", self.value)
        } else {
            write!(f, "{} = {}", self.key, self.value)
        }
    }
}

/// A documented `TASK_DEFAULTS` key. The names match the staged
/// `task_defaults` object's keys (lowercase); matching is case-insensitive.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum TaskGraphDefaultKey {
    /// `WAREHOUSE`
    Warehouse,
    /// `USER_TASK_MANAGED_INITIAL_WAREHOUSE_SIZE`
    UserTaskManagedInitialWarehouseSize,
    /// `TARGET_COMPLETION_INTERVAL`
    TargetCompletionInterval,
    /// `SERVERLESS_TASK_MIN_STATEMENT_SIZE`
    ServerlessTaskMinStatementSize,
    /// `SERVERLESS_TASK_MAX_STATEMENT_SIZE`
    ServerlessTaskMaxStatementSize,
    /// `USER_TASK_TIMEOUT_MS`
    UserTaskTimeoutMs,
    /// `EXECUTE AS USER`
    ExecuteAsUser,
    /// `COMMENT`
    Comment,
    /// `LOG_LEVEL`
    LogLevel,
    /// `TRACE_LEVEL`
    TraceLevel,
}

impl TaskGraphDefaultKey {
    /// Match a documented parameter name (case-insensitively).
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name.to_ascii_uppercase().as_str() {
            "WAREHOUSE" => Self::Warehouse,
            "USER_TASK_MANAGED_INITIAL_WAREHOUSE_SIZE" => {
                Self::UserTaskManagedInitialWarehouseSize
            }
            "TARGET_COMPLETION_INTERVAL" => Self::TargetCompletionInterval,
            "SERVERLESS_TASK_MIN_STATEMENT_SIZE" => Self::ServerlessTaskMinStatementSize,
            "SERVERLESS_TASK_MAX_STATEMENT_SIZE" => Self::ServerlessTaskMaxStatementSize,
            "USER_TASK_TIMEOUT_MS" => Self::UserTaskTimeoutMs,
            "EXECUTE AS USER" => Self::ExecuteAsUser,
            "COMMENT" => Self::Comment,
            "LOG_LEVEL" => Self::LogLevel,
            "TRACE_LEVEL" => Self::TraceLevel,
            _ => return None,
        })
    }

    /// The staged `task_defaults` object key.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Warehouse => "warehouse",
            Self::UserTaskManagedInitialWarehouseSize => {
                "user_task_managed_initial_warehouse_size"
            }
            Self::TargetCompletionInterval => "target_completion_interval",
            Self::ServerlessTaskMinStatementSize => "serverless_task_min_statement_size",
            Self::ServerlessTaskMaxStatementSize => "serverless_task_max_statement_size",
            Self::UserTaskTimeoutMs => "user_task_timeout_ms",
            Self::ExecuteAsUser => "execute_as_user",
            Self::Comment => "comment",
            Self::LogLevel => "log_level",
            Self::TraceLevel => "trace_level",
        }
    }
}

impl fmt::Display for TaskGraphDefaultKey {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if *self == Self::ExecuteAsUser {
            return write!(f, "EXECUTE AS USER");
        }
        write!(f, "{}", self.name().to_ascii_uppercase())
    }
}

/// A `TASK_DEFAULTS` operand, kept in the source form Snowflake's per-key
/// typing and staging depend on: a single-quoted string keeps its unescaped
/// content, an identifier its quote style, and every other literal its raw
/// text (`true`, `null`, `1.50`, `-5`).
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum TaskGraphDefaultValue {
    /// A bare or quoted identifier.
    Ident(Ident),
    /// A single-quoted string literal, unescaped.
    String(String),
    /// A numeric literal, exactly as written.
    Number(String),
    /// `TRUE` / `FALSE`, exactly as written.
    Boolean(String),
    /// `NULL`, exactly as written.
    Null(String),
}

impl fmt::Display for TaskGraphDefaultValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Ident(ident) => ident.fmt(f),
            Self::String(value) => Value::SingleQuotedString(value.clone()).fmt(f),
            Self::Number(raw) | Self::Boolean(raw) | Self::Null(raw) => f.write_str(raw),
        }
    }
}

/// One `SET` entry of [`Statement::AlterTaskGraph`].
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct AlterTaskGraphProperty {
    /// The property name as written, including any quoting.
    pub name: AlterTaskGraphPropertyName,
    /// The assigned value.
    pub value: AlterTaskGraphPropertyValue,
}

impl fmt::Display for AlterTaskGraphProperty {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} = {}", self.name, self.value)
    }
}

/// One `tag = value` entry of `ALTER TASK GRAPH … SET TAG`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct AlterTaskGraphTagAssignment {
    /// The tag name, possibly qualified.
    pub tag: ObjectName,
    /// The assigned tag value.
    pub value: AlterTaskGraphPropertyValue,
}

impl fmt::Display for AlterTaskGraphTagAssignment {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} = {}", self.tag, self.value)
    }
}

/// A property name in an `ALTER TASK GRAPH` `SET`/`UNSET` list.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct AlterTaskGraphPropertyName {
    /// The name exactly as written, including any quoting.
    pub raw: String,
    /// The unquoted, case-preserving name used to match the property.
    pub value: String,
}

impl fmt::Display for AlterTaskGraphPropertyName {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.raw)
    }
}

/// The value assigned to an `ALTER TASK GRAPH` property.
///
/// The variant is kept so the rewriter can reproduce Snowflake's rejection of
/// a value whose type the property does not accept (`001008`), including the
/// exact spelling Snowflake echoes back.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterTaskGraphPropertyValue {
    /// `NULL`
    Null,
    /// A single- or dollar-quoted string literal, decoded.
    String(String),
    /// A numeric literal, with its source spelling preserved.
    Number(String),
    /// A negative numeric literal; the value excludes the leading `-`.
    NegativeNumber(String),
    /// `TRUE` or `FALSE`
    Boolean(bool),
    /// An unquoted or quoted identifier.
    Identifier {
        /// The unquoted identifier text.
        value: String,
        /// Whether the identifier was written with quotes.
        quoted: bool,
    },
    /// A possibly-qualified task name (`db.schema.task`).
    Name(ObjectName),
    /// A parenthesized list of values, as `ROOTS` and `FINALIZER` accept.
    List(Vec<AlterTaskGraphPropertyValue>),
}

impl fmt::Display for AlterTaskGraphPropertyValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterTaskGraphPropertyValue::Null => write!(f, "NULL"),
            AlterTaskGraphPropertyValue::String(value) => {
                write!(f, "{}", Value::SingleQuotedString(value.clone()))
            }
            AlterTaskGraphPropertyValue::Number(value) => f.write_str(value),
            AlterTaskGraphPropertyValue::NegativeNumber(value) => write!(f, "-{value}"),
            AlterTaskGraphPropertyValue::Boolean(value) => write!(f, "{value}"),
            AlterTaskGraphPropertyValue::Identifier { value, quoted } => {
                fmt_ident(f, value, quoted.then_some('"'))
            }
            AlterTaskGraphPropertyValue::Name(name) => write!(f, "{name}"),
            AlterTaskGraphPropertyValue::List(values) => {
                write!(f, "({})", display_comma_separated(values.as_slice()))
            }
        }
    }
}

/// Action for [`Statement::AlterTask`].
///
/// See <https://docs.snowflake.com/en/sql-reference/sql/alter-task>.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterTaskAction {
    /// `RESUME`
    Resume,
    /// `SUSPEND`
    Suspend,
    /// `ADD AFTER <task> [, <task> ...]`
    AddAfter(Vec<ObjectName>),
    /// `REMOVE AFTER <task> [, <task> ...]`
    RemoveAfter(Vec<ObjectName>),
    /// `SET FINALIZE = <task>`
    SetFinalize(ObjectName),
    /// `UNSET FINALIZE`
    UnsetFinalize,
    /// `MODIFY AS <statement>`
    ModifyAs(Box<Statement>),
    /// `MODIFY WHEN <boolean_expr>`
    ModifyWhen(Expr),
    /// `REMOVE WHEN`
    RemoveWhen,
    /// `SET WAREHOUSE = <warehouse>`
    SetWarehouse(ObjectName),
    /// `UNSET WAREHOUSE`
    UnsetWarehouse,
    /// `SET USER_TASK_MANAGED_INITIAL_WAREHOUSE_SIZE = '<size>'`
    SetManagedWarehouseSize(String),
    /// `UNSET USER_TASK_MANAGED_INITIAL_WAREHOUSE_SIZE`
    UnsetManagedWarehouseSize,
    /// `SET` one or more task execution properties.
    SetExecutionProperties {
        /// Per-run timeout in milliseconds.
        user_task_timeout_ms: Option<String>,
        /// Consecutive scheduled failures before suspension.
        suspend_task_after_num_failures: Option<String>,
        /// Automatic retry attempts.
        task_auto_retry_attempts: Option<String>,
    },
    /// `UNSET` one or more task execution properties.
    UnsetExecutionProperties(Vec<String>),
    /// `SET USER_TASK_MINIMUM_TRIGGER_INTERVAL_IN_SECONDS = <value>`
    SetMinimumTriggerInterval(String),
    /// `UNSET USER_TASK_MINIMUM_TRIGGER_INTERVAL_IN_SECONDS`
    UnsetMinimumTriggerInterval,
    /// `SET TARGET_COMPLETION_INTERVAL = '<interval>'`
    SetTargetCompletionInterval(String),
    /// `UNSET TARGET_COMPLETION_INTERVAL`
    UnsetTargetCompletionInterval,
    /// `SET SERVERLESS_TASK_MIN_STATEMENT_SIZE = '<size>'`
    SetServerlessMinStatementSize(String),
    /// `UNSET SERVERLESS_TASK_MIN_STATEMENT_SIZE`
    UnsetServerlessMinStatementSize,
    /// `SET SERVERLESS_TASK_MAX_STATEMENT_SIZE = '<size>'`
    SetServerlessMaxStatementSize(String),
    /// `UNSET SERVERLESS_TASK_MAX_STATEMENT_SIZE`
    UnsetServerlessMaxStatementSize,
    /// `SET OVERLAP_POLICY = <policy>`
    SetOverlapPolicy(String),
    /// `UNSET OVERLAP_POLICY`
    UnsetOverlapPolicy,
    /// `SET <session_parameter> = <value> [, ...]`
    SetSessionParameters(KeyValueOptions),
    /// `UNSET <session_parameter> [, ...]`
    UnsetSessionParameters(Vec<Ident>),
}

impl fmt::Display for AlterTaskAction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterTaskAction::Resume => write!(f, "RESUME"),
            AlterTaskAction::Suspend => write!(f, "SUSPEND"),
            AlterTaskAction::AddAfter(tasks) => {
                write!(f, "ADD AFTER {}", display_comma_separated(tasks))
            }
            AlterTaskAction::RemoveAfter(tasks) => {
                write!(f, "REMOVE AFTER {}", display_comma_separated(tasks))
            }
            AlterTaskAction::SetFinalize(task) => write!(f, "SET FINALIZE = {task}"),
            AlterTaskAction::UnsetFinalize => write!(f, "UNSET FINALIZE"),
            AlterTaskAction::ModifyAs(statement) => write!(f, "MODIFY AS {statement}"),
            AlterTaskAction::ModifyWhen(condition) => write!(f, "MODIFY WHEN {condition}"),
            AlterTaskAction::RemoveWhen => write!(f, "REMOVE WHEN"),
            AlterTaskAction::SetWarehouse(warehouse) => {
                write!(f, "SET WAREHOUSE = {warehouse}")
            }
            AlterTaskAction::UnsetWarehouse => write!(f, "UNSET WAREHOUSE"),
            AlterTaskAction::SetManagedWarehouseSize(size) => {
                write!(f, "SET USER_TASK_MANAGED_INITIAL_WAREHOUSE_SIZE = '{size}'")
            }
            AlterTaskAction::UnsetManagedWarehouseSize => {
                write!(f, "UNSET USER_TASK_MANAGED_INITIAL_WAREHOUSE_SIZE")
            }
            AlterTaskAction::SetExecutionProperties {
                user_task_timeout_ms,
                suspend_task_after_num_failures,
                task_auto_retry_attempts,
            } => {
                write!(f, "SET")?;
                for (name, value) in [
                    ("USER_TASK_TIMEOUT_MS", user_task_timeout_ms),
                    (
                        "SUSPEND_TASK_AFTER_NUM_FAILURES",
                        suspend_task_after_num_failures,
                    ),
                    ("TASK_AUTO_RETRY_ATTEMPTS", task_auto_retry_attempts),
                ] {
                    if let Some(value) = value {
                        write!(f, " {name} = {value}")?;
                    }
                }
                Ok(())
            }
            AlterTaskAction::UnsetExecutionProperties(properties) => {
                write!(f, "UNSET {}", properties.join(" "))
            }
            AlterTaskAction::SetMinimumTriggerInterval(value) => write!(
                f,
                "SET USER_TASK_MINIMUM_TRIGGER_INTERVAL_IN_SECONDS = {value}"
            ),
            AlterTaskAction::UnsetMinimumTriggerInterval => {
                write!(f, "UNSET USER_TASK_MINIMUM_TRIGGER_INTERVAL_IN_SECONDS")
            }
            AlterTaskAction::SetTargetCompletionInterval(value) => {
                write!(f, "SET TARGET_COMPLETION_INTERVAL = '{value}'")
            }
            AlterTaskAction::UnsetTargetCompletionInterval => {
                write!(f, "UNSET TARGET_COMPLETION_INTERVAL")
            }
            AlterTaskAction::SetServerlessMinStatementSize(value) => {
                write!(f, "SET SERVERLESS_TASK_MIN_STATEMENT_SIZE = '{value}'")
            }
            AlterTaskAction::UnsetServerlessMinStatementSize => {
                write!(f, "UNSET SERVERLESS_TASK_MIN_STATEMENT_SIZE")
            }
            AlterTaskAction::SetServerlessMaxStatementSize(value) => {
                write!(f, "SET SERVERLESS_TASK_MAX_STATEMENT_SIZE = '{value}'")
            }
            AlterTaskAction::UnsetServerlessMaxStatementSize => {
                write!(f, "UNSET SERVERLESS_TASK_MAX_STATEMENT_SIZE")
            }
            AlterTaskAction::SetOverlapPolicy(policy) => {
                write!(f, "SET OVERLAP_POLICY = {policy}")
            }
            AlterTaskAction::UnsetOverlapPolicy => write!(f, "UNSET OVERLAP_POLICY"),
            AlterTaskAction::SetSessionParameters(options) => write!(f, "SET {options}"),
            AlterTaskAction::UnsetSessionParameters(params) => {
                write!(f, "UNSET ")?;
                display_comma_separated(params).fmt(f)
            }
        }
    }
}

/// Operation for [`Statement::AlterAlert`].
///
/// See <https://docs.snowflake.com/en/sql-reference/sql/alter-alert>.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterAlertOperation {
    /// `FROM TEMPLATE <id> SET ...`
    FromTemplate {
        /// Managed template identifier.
        template: Ident,
        /// Template attributes, including opaque TEMPLATE_PARAMS.
        options: KeyValueOptions,
    },
    /// `RESUME`
    Resume,
    /// `SUSPEND`
    Suspend,
    /// `SET <option> = <value> [ ... ]`
    Set(KeyValueOptions),
    /// `UNSET <option> [, ...]`
    Unset(Vec<Ident>),
    /// `MODIFY CONDITION EXISTS (<query>)` — the inner query statement.
    ModifyCondition(Box<Statement>),
    /// `MODIFY ACTION <statement>`
    ModifyAction(Box<Statement>),
}

impl fmt::Display for AlterAlertOperation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterAlertOperation::FromTemplate { template, options } => {
                write!(f, "FROM TEMPLATE {template} SET {options}")
            }
            AlterAlertOperation::Resume => write!(f, "RESUME"),
            AlterAlertOperation::Suspend => write!(f, "SUSPEND"),
            AlterAlertOperation::Set(options) => write!(f, "SET {options}"),
            AlterAlertOperation::Unset(keys) => {
                write!(f, "UNSET {}", display_comma_separated(keys))
            }
            AlterAlertOperation::ModifyCondition(query) => {
                write!(f, "MODIFY CONDITION EXISTS ({query})")
            }
            AlterAlertOperation::ModifyAction(stmt) => write!(f, "MODIFY ACTION {stmt}"),
        }
    }
}

/// Action for [`Statement::AlterStream`].
///
/// See <https://docs.snowflake.com/en/sql-reference/sql/alter-stream>.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterStreamOperation {
    /// `SET COMMENT = '<string>'`
    SetComment(String),
    /// `UNSET COMMENT`
    UnsetComment,
}

impl fmt::Display for AlterStreamOperation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterStreamOperation::SetComment(value) => write!(f, "SET COMMENT = '{value}'"),
            AlterStreamOperation::UnsetComment => write!(f, "UNSET COMMENT"),
        }
    }
}

/// Action for [`Statement::AlterPipe`].
///
/// See <https://docs.snowflake.com/en/sql-reference/sql/alter-pipe>.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterPipeOperation {
    /// `SET TAG <name> = '<value>' [, ...]`
    SetTags(Vec<Tag>),
    /// `UNSET TAG <name> [, ...]`
    UnsetTags(Vec<ObjectName>),
    /// `SET <option> = <value> [ ... ]`
    Set {
        /// Parsed option values.
        options: KeyValueOptions,
        /// Whether each property identifier was quoted in the input.
        quoted_property_names: Vec<bool>,
    },
    /// `UNSET <option> [, ...]`
    Unset {
        /// Parsed property identifiers.
        keys: Vec<Ident>,
        /// Whether each property identifier was quoted in the input.
        quoted_property_names: Vec<bool>,
    },
    /// `REFRESH [PREFIX = '<s>'] [MODIFIED_AFTER = '<ts>']`
    Refresh {
        /// Optional `PREFIX = '<string>'` clause.
        prefix: Option<String>,
        /// Optional `MODIFIED_AFTER = '<string>'` clause.
        modified_after: Option<String>,
    },
}

impl fmt::Display for AlterPipeOperation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterPipeOperation::SetTags(tags) => {
                write!(f, "SET TAG {}", display_comma_separated(tags))
            }
            AlterPipeOperation::UnsetTags(tags) => {
                write!(f, "UNSET TAG {}", display_comma_separated(tags))
            }
            AlterPipeOperation::Set { options, .. } => write!(f, "SET {options}"),
            AlterPipeOperation::Unset { keys, .. } => {
                write!(f, "UNSET {}", display_comma_separated(keys))
            }
            AlterPipeOperation::Refresh {
                prefix,
                modified_after,
            } => {
                f.write_str("REFRESH")?;
                if let Some(prefix) = prefix {
                    write!(f, " PREFIX = '{prefix}'")?;
                }
                if let Some(modified_after) = modified_after {
                    write!(f, " MODIFIED_AFTER = '{modified_after}'")?;
                }
                Ok(())
            }
        }
    }
}

/// Action for [`Statement::AlterSequence`].
///
/// See <https://docs.snowflake.com/en/sql-reference/sql/alter-sequence>.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterSequenceOperation {
    /// `RENAME TO <new_name>`
    RenameTo(ObjectName),
    /// `[SET] INCREMENT [BY] [=] <n>`
    SetIncrement(Expr),
    /// `SET COMMENT = '<string>'`
    SetComment(String),
    /// `UNSET COMMENT`
    UnsetComment,
    /// `SET ORDER` or `SET NOORDER`; `true` = `ORDER`, `false` = `NOORDER`.
    SetOrder(bool),
    /// `SET { ORDER | NOORDER } COMMENT = '<string>'`.
    SetOrderAndComment {
        /// `true` for `ORDER`, `false` for `NOORDER`.
        ordered: bool,
        /// The sequence comment.
        comment: String,
    },
}

impl fmt::Display for AlterSequenceOperation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterSequenceOperation::RenameTo(name) => write!(f, "RENAME TO {name}"),
            AlterSequenceOperation::SetIncrement(value) => write!(f, "SET INCREMENT BY {value}"),
            AlterSequenceOperation::SetComment(value) => write!(f, "SET COMMENT = '{value}'"),
            AlterSequenceOperation::UnsetComment => write!(f, "UNSET COMMENT"),
            AlterSequenceOperation::SetOrder(order) => {
                write!(f, "SET {}", if *order { "ORDER" } else { "NOORDER" })
            }
            AlterSequenceOperation::SetOrderAndComment { ordered, comment } => write!(
                f,
                "SET {} COMMENT = '{}'",
                if *ordered { "ORDER" } else { "NOORDER" },
                value::escape_single_quote_string(comment)
            ),
        }
    }
}

/// The `CATALOG_SOURCE` of a `CATALOG INTEGRATION`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CatalogSource {
    /// `ICEBERG_REST`
    IcebergRest,
    /// `SNOWFLAKE`
    Snowflake,
    /// `GLUE`
    Glue,
    /// `POLARIS`
    Polaris,
    /// `OBJECT_STORE` — catalog-less Iceberg/Delta files read straight from an
    /// external volume's object storage.
    ObjectStore,
    /// `SNOWFLAKE_POSTGRES`
    SnowflakePostgres,
    /// Forward-compatible: any other identifier.
    Other(String),
}

impl fmt::Display for CatalogSource {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CatalogSource::IcebergRest => f.write_str("ICEBERG_REST"),
            CatalogSource::Snowflake => f.write_str("SNOWFLAKE"),
            CatalogSource::Glue => f.write_str("GLUE"),
            CatalogSource::Polaris => f.write_str("POLARIS"),
            CatalogSource::ObjectStore => f.write_str("OBJECT_STORE"),
            CatalogSource::SnowflakePostgres => f.write_str("SNOWFLAKE_POSTGRES"),
            CatalogSource::Other(s) => f.write_str(s),
        }
    }
}

/// The `TABLE_FORMAT` of a `CATALOG INTEGRATION`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CatalogTableFormat {
    /// `ICEBERG`
    Iceberg,
    /// `DELTA`
    Delta,
    /// `NONE`
    None,
    /// `HIVE`
    Hive,
    /// An unrecognized format retained for semantic validation.
    Other(String),
}

impl fmt::Display for CatalogTableFormat {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CatalogTableFormat::Iceberg => f.write_str("ICEBERG"),
            CatalogTableFormat::Delta => f.write_str("DELTA"),
            CatalogTableFormat::None => f.write_str("NONE"),
            CatalogTableFormat::Hive => f.write_str("HIVE"),
            CatalogTableFormat::Other(value) => f.write_str(value),
        }
    }
}

/// An Iceberg REST catalog integration option block.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CatalogRestBlock {
    /// `REST_CONFIG`.
    Config,
    /// `REST_AUTHENTICATION`.
    Authentication,
}

/// `REST_CONFIG = ( … )` options for a `CATALOG INTEGRATION`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct CatalogRestConfig {
    /// `CATALOG_URI = '…'`.
    pub catalog_uri: Option<String>,
    /// `POSTGRES_INSTANCE = '…'` for `SNOWFLAKE_POSTGRES`.
    pub postgres_instance: Option<String>,
    /// Optional `CATALOG_NAME = '…'`.
    pub catalog_name: Option<String>,
    /// Optional `CATALOG_API_TYPE = { AWS_GLUE | … }` — raw identifier.
    pub catalog_api_type: Option<String>,
    /// Optional `WAREHOUSE = '…'`.
    pub warehouse: Option<String>,
    /// Optional `ACCESS_DELEGATION_MODE = { VENDED_CREDENTIALS | … }` — raw identifier.
    pub access_delegation_mode: Option<String>,
}

impl fmt::Display for CatalogRestConfig {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let options = [
            ("CATALOG_URI", &self.catalog_uri, true),
            ("POSTGRES_INSTANCE", &self.postgres_instance, true),
            ("CATALOG_NAME", &self.catalog_name, true),
            ("CATALOG_API_TYPE", &self.catalog_api_type, false),
            ("WAREHOUSE", &self.warehouse, true),
            ("ACCESS_DELEGATION_MODE", &self.access_delegation_mode, false),
        ];
        let mut separator = "";
        for (name, value, quoted) in options {
            if let Some(value) = value {
                if quoted {
                    write!(f, "{separator}{name} = '{}'", value::escape_single_quote_string(value))?;
                } else {
                    write!(f, "{separator}{name} = {value}")?;
                }
                separator = " ";
            }
        }
        Ok(())
    }
}

/// `REST_AUTHENTICATION = ( … )` options for a `CATALOG INTEGRATION`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct CatalogRestAuthentication {
    /// `TYPE = { OAUTH | AWS_SIGV4 | BEARER | … }` — raw identifier.
    pub auth_type: Option<String>,
    /// Optional `BEARER_TOKEN = '…'`.
    pub bearer_token: Option<ValueWithSpan>,
    /// Optional `OAUTH_CLIENT_ID = '…'`.
    pub oauth_client_id: Option<String>,
    /// Optional `OAUTH_CLIENT_SECRET = '…'`.
    pub oauth_client_secret: Option<String>,
    /// Optional `OAUTH_GRANT_TYPE = …`.
    pub oauth_grant_type: Option<String>,
    /// Optional `OAUTH_AUDIENCE = '…'`.
    pub oauth_audience: Option<String>,
    /// Optional `OAUTH_ALLOWED_SCOPES = ('…' [, '…' …])`.
    pub oauth_allowed_scopes: Vec<String>,
    /// Optional `AWS_ACCESS_KEY_ID = '…'`.
    pub aws_access_key_id: Option<String>,
    /// Optional `AWS_SECRET_ACCESS_KEY = '…'`.
    pub aws_secret_access_key: Option<String>,
    /// Optional `AWS_REGION = '…'`.
    pub aws_region: Option<String>,
    /// Optional `AWS_SERVICE = '…'`.
    pub aws_service: Option<String>,
    /// Optional `SIGV4_IAM_ROLE = '…'` for public Glue.
    pub sigv4_iam_role: Option<String>,
    /// Optional `SIGV4_SIGNING_REGION = '…'` for public Glue.
    pub sigv4_signing_region: Option<String>,
    /// Optional `SIGV4_EXTERNAL_ID = '…'` for public Glue.
    pub sigv4_external_id: Option<String>,
    /// Secret literal locations across all submitted authentication blocks.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub secret_locations: Vec<AttachedToken>,
    /// Location of a TYPE value that would disclose a submitted credential.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub sensitive_type_location: Option<AttachedToken>,
}

/// Replacement for a credential-bearing REST authentication TYPE.
pub const CATALOG_AUTH_TYPE_MASK: &str = "☺☺☺☺☺";

impl fmt::Display for CatalogRestAuthentication {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(auth_type) = &self.auth_type {
            write!(f, "TYPE = {auth_type}")?;
        }
        if let Some(ref token) = self.bearer_token {
            write!(f, " BEARER_TOKEN = {token}")?;
        }
        if let Some(ref v) = self.oauth_client_id {
            write!(
                f,
                " OAUTH_CLIENT_ID = '{}'",
                value::escape_single_quote_string(v)
            )?;
        }
        if let Some(ref v) = self.oauth_client_secret {
            write!(
                f,
                " OAUTH_CLIENT_SECRET = '{}'",
                value::escape_single_quote_string(v)
            )?;
        }
        if let Some(ref grant_type) = self.oauth_grant_type {
            write!(f, " OAUTH_GRANT_TYPE = {grant_type}")?;
        }
        if let Some(ref audience) = self.oauth_audience {
            write!(
                f,
                " OAUTH_AUDIENCE = '{}'",
                value::escape_single_quote_string(audience)
            )?;
        }
        if !self.oauth_allowed_scopes.is_empty() {
            write!(f, " OAUTH_ALLOWED_SCOPES = (")?;
            for (i, s) in self.oauth_allowed_scopes.iter().enumerate() {
                if i > 0 {
                    write!(f, ", ")?;
                }
                write!(f, "'{}'", value::escape_single_quote_string(s))?;
            }
            write!(f, ")")?;
        }
        if let Some(ref v) = self.aws_access_key_id {
            write!(
                f,
                " AWS_ACCESS_KEY_ID = '{}'",
                value::escape_single_quote_string(v)
            )?;
        }
        if let Some(ref v) = self.aws_secret_access_key {
            write!(
                f,
                " AWS_SECRET_ACCESS_KEY = '{}'",
                value::escape_single_quote_string(v)
            )?;
        }
        if let Some(ref v) = self.aws_region {
            write!(
                f,
                " AWS_REGION = '{}'",
                value::escape_single_quote_string(v)
            )?;
        }
        if let Some(ref v) = self.aws_service {
            write!(
                f,
                " AWS_SERVICE = '{}'",
                value::escape_single_quote_string(v)
            )?;
        }
        for (key, value) in [
            ("SIGV4_IAM_ROLE", &self.sigv4_iam_role),
            ("SIGV4_SIGNING_REGION", &self.sigv4_signing_region),
            ("SIGV4_EXTERNAL_ID", &self.sigv4_external_id),
        ] {
            if let Some(value) = value {
                write!(f, " {key} = '{}'", value::escape_single_quote_string(value))?;
            }
        }
        Ok(())
    }
}

/// MSSQL's json null clause
///
/// ```plaintext
/// <json_null_clause> ::=
///       NULL ON NULL
///     | ABSENT ON NULL
/// ```
///
/// <https://learn.microsoft.com/en-us/sql/t-sql/functions/json-object-transact-sql?view=sql-server-ver16#json_null_clause>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum JsonNullClause {
    /// `NULL ON NULL` behavior for JSON functions.
    NullOnNull,
    /// `ABSENT ON NULL` behavior for JSON functions.
    AbsentOnNull,
}

impl Display for JsonNullClause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JsonNullClause::NullOnNull => write!(f, "NULL ON NULL"),
            JsonNullClause::AbsentOnNull => write!(f, "ABSENT ON NULL"),
        }
    }
}

/// PostgreSQL JSON function RETURNING clause
///
/// Example:
/// ```sql
/// JSON_OBJECT('a': 1 RETURNING jsonb)
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct JsonReturningClause {
    /// The data type to return from the JSON function (e.g. JSON/JSONB).
    pub data_type: DataType,
}

impl Display for JsonReturningClause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RETURNING {}", self.data_type)
    }
}

/// rename object definition
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct RenameTable {
    /// The current name of the object to rename.
    pub old_name: ObjectName,
    /// The new name for the object.
    pub new_name: ObjectName,
}

impl fmt::Display for RenameTable {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} TO {}", self.old_name, self.new_name)?;
        Ok(())
    }
}

/// Represents the referenced table in an `INSERT INTO` statement
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum TableObject {
    /// Table specified by name.
    /// Example:
    /// ```sql
    /// INSERT INTO my_table
    /// ```
    TableName(#[cfg_attr(feature = "visitor", visit(with = "visit_relation"))] ObjectName),

    /// Table specified as a function.
    /// Example:
    /// ```sql
    /// INSERT INTO TABLE FUNCTION remote('localhost', default.simple_table)
    /// ```
    /// [Clickhouse](https://clickhouse.com/docs/en/sql-reference/table-functions)
    TableFunction(Function),

    /// Table specified through a sub-query
    /// Example:
    /// ```sql
    /// INSERT INTO
    /// (SELECT employee_id, last_name, email, hire_date, job_id,  salary, commission_pct FROM employees)
    /// VALUES (207, 'Gregory', 'pgregory@example.com', sysdate, 'PU_CLERK', 1.2E3, NULL);
    /// ```
    /// [Oracle](https://docs.oracle.com/en/database/oracle/oracle-database/21/sqlrf/INSERT.html#GUID-903F8043-0254-4EE9-ACC1-CB8AC0AF3423__I2126242)
    TableQuery(Box<Query>),
}

impl fmt::Display for TableObject {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::TableName(table_name) => write!(f, "{table_name}"),
            Self::TableFunction(func) => write!(f, "FUNCTION {func}"),
            Self::TableQuery(table_query) => write!(f, "({table_query})"),
        }
    }
}

/// Represents a SET SESSION AUTHORIZATION statement
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct SetSessionAuthorizationParam {
    /// The scope for the `SET SESSION AUTHORIZATION` (e.g., GLOBAL/SESSION).
    pub scope: ContextModifier,
    /// The specific authorization parameter kind.
    pub kind: SetSessionAuthorizationParamKind,
}

impl fmt::Display for SetSessionAuthorizationParam {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.kind)
    }
}

/// Represents the parameter kind for SET SESSION AUTHORIZATION
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum SetSessionAuthorizationParamKind {
    /// Default authorization
    Default,

    /// User name
    User(Ident),
}

impl fmt::Display for SetSessionAuthorizationParamKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SetSessionAuthorizationParamKind::Default => write!(f, "DEFAULT"),
            SetSessionAuthorizationParamKind::User(name) => write!(f, "{}", name),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Kind of session parameter being set by `SET SESSION`.
pub enum SetSessionParamKind {
    /// Generic session parameter (name/value pair).
    Generic(SetSessionParamGeneric),
    /// Identity insert related parameter.
    IdentityInsert(SetSessionParamIdentityInsert),
    /// Offsets-related parameter.
    Offsets(SetSessionParamOffsets),
    /// Statistics-related parameter.
    Statistics(SetSessionParamStatistics),
}

impl fmt::Display for SetSessionParamKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SetSessionParamKind::Generic(x) => write!(f, "{x}"),
            SetSessionParamKind::IdentityInsert(x) => write!(f, "{x}"),
            SetSessionParamKind::Offsets(x) => write!(f, "{x}"),
            SetSessionParamKind::Statistics(x) => write!(f, "{x}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Generic `SET SESSION` parameter represented as name(s) and value.
pub struct SetSessionParamGeneric {
    /// Names of the session parameters being set.
    pub names: Vec<String>,
    /// The value to assign to the parameter(s).
    pub value: String,
}

impl fmt::Display for SetSessionParamGeneric {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {}", display_comma_separated(&self.names), self.value)
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// `IDENTITY_INSERT` session parameter for a specific object.
pub struct SetSessionParamIdentityInsert {
    /// Object name targeted by `IDENTITY_INSERT`.
    pub obj: ObjectName,
    /// Value (ON/OFF) for the identity insert setting.
    pub value: SessionParamValue,
}

impl fmt::Display for SetSessionParamIdentityInsert {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "IDENTITY_INSERT {} {}", self.obj, self.value)
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Offsets-related session parameter with keywords and a value.
pub struct SetSessionParamOffsets {
    /// Keywords specifying which offsets to modify.
    pub keywords: Vec<String>,
    /// Value (ON/OFF) for the offsets setting.
    pub value: SessionParamValue,
}

impl fmt::Display for SetSessionParamOffsets {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "OFFSETS {} {}",
            display_comma_separated(&self.keywords),
            self.value
        )
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Statistics-related session parameter specifying topic and value.
pub struct SetSessionParamStatistics {
    /// Statistics topic to set (IO/PROFILE/TIME/XML).
    pub topic: SessionParamStatsTopic,
    /// Value (ON/OFF) for the statistics topic.
    pub value: SessionParamValue,
}

impl fmt::Display for SetSessionParamStatistics {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "STATISTICS {} {}", self.topic, self.value)
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Topics available for session statistics configuration.
pub enum SessionParamStatsTopic {
    /// Input/output statistics.
    IO,
    /// Profile statistics.
    Profile,
    /// Time statistics.
    Time,
    /// XML-related statistics.
    Xml,
}

impl fmt::Display for SessionParamStatsTopic {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SessionParamStatsTopic::IO => write!(f, "IO"),
            SessionParamStatsTopic::Profile => write!(f, "PROFILE"),
            SessionParamStatsTopic::Time => write!(f, "TIME"),
            SessionParamStatsTopic::Xml => write!(f, "XML"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Value for a session boolean-like parameter (ON/OFF).
pub enum SessionParamValue {
    /// Session parameter enabled.
    On,
    /// Session parameter disabled.
    Off,
}

impl fmt::Display for SessionParamValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SessionParamValue::On => write!(f, "ON"),
            SessionParamValue::Off => write!(f, "OFF"),
        }
    }
}

/// Snowflake StorageSerializationPolicy for Iceberg Tables
/// ```sql
/// [ STORAGE_SERIALIZATION_POLICY = { COMPATIBLE | OPTIMIZED } ]
/// ```
///
/// <https://docs.snowflake.com/en/sql-reference/sql/create-iceberg-table>
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum StorageSerializationPolicy {
    /// Use compatible serialization mode.
    Compatible,
    /// Use optimized serialization mode.
    Optimized,
}

impl Display for StorageSerializationPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StorageSerializationPolicy::Compatible => write!(f, "COMPATIBLE"),
            StorageSerializationPolicy::Optimized => write!(f, "OPTIMIZED"),
        }
    }
}

/// Snowflake CatalogSyncNamespaceMode
/// ```sql
/// [ CATALOG_SYNC_NAMESPACE_MODE = { NEST | FLATTEN } ]
/// ```
///
/// <https://docs.snowflake.com/en/sql-reference/sql/create-database>
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CatalogSyncNamespaceMode {
    /// Nest namespaces when syncing catalog.
    Nest,
    /// Flatten namespaces when syncing catalog.
    Flatten,
}

impl Display for CatalogSyncNamespaceMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CatalogSyncNamespaceMode::Nest => write!(f, "NEST"),
            CatalogSyncNamespaceMode::Flatten => write!(f, "FLATTEN"),
        }
    }
}

/// Variants of the Snowflake `COPY INTO` statement
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CopyIntoSnowflakeKind {
    /// Loads data from files to a table
    /// See: <https://docs.snowflake.com/en/sql-reference/sql/copy-into-table>
    Table,
    /// Unloads data from a table or query to external files
    /// See: <https://docs.snowflake.com/en/sql-reference/sql/copy-into-location>
    Location,
    /// Copies files between stages without loading them.
    /// `COPY FILES INTO @dst FROM @src`.
    /// See: <https://docs.snowflake.com/en/sql-reference/sql/copy-files>
    Files,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// `PRINT` statement for producing debug/output messages.
pub struct PrintStatement {
    /// The expression producing the message to print.
    pub message: Box<Expr>,
}

impl fmt::Display for PrintStatement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "PRINT {}", self.message)
    }
}

/// The type of `WAITFOR` statement (MSSQL).
///
/// See: <https://learn.microsoft.com/en-us/sql/t-sql/language-elements/waitfor-transact-sql>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum WaitForType {
    /// `WAITFOR DELAY 'time_to_pass'`
    Delay,
    /// `WAITFOR TIME 'time_to_execute'`
    Time,
}

impl fmt::Display for WaitForType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            WaitForType::Delay => write!(f, "DELAY"),
            WaitForType::Time => write!(f, "TIME"),
        }
    }
}

/// MSSQL `WAITFOR` statement.
///
/// See: <https://learn.microsoft.com/en-us/sql/t-sql/language-elements/waitfor-transact-sql>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct WaitForStatement {
    /// `DELAY` or `TIME`.
    pub wait_type: WaitForType,
    /// The time expression.
    pub expr: Expr,
}

impl fmt::Display for WaitForStatement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "WAITFOR {} {}", self.wait_type, self.expr)
    }
}

/// PostgreSQL `DO` statement, executing an anonymous code block.
///
/// ```sql
/// DO { code | LANGUAGE lang_name } [ ... ]
/// ```
///
/// See <https://www.postgresql.org/docs/current/sql-do.html>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct DoStatement {
    /// The code blocks and `LANGUAGE` options, in source order.
    pub options: Vec<DoOption>,
}

impl fmt::Display for DoStatement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "DO {}", display_separated(&self.options, " "))
    }
}

/// An item of a [`DoStatement`].
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum DoOption {
    /// `LANGUAGE lang_name`
    Language(Ident),
    /// `LANGUAGE` followed by the name as a string literal.
    LanguageLiteral(ValueWithSpan),
    /// The anonymous code block, a string literal.
    Code(ValueWithSpan),
}

impl fmt::Display for DoOption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DoOption::Language(language) => write!(f, "LANGUAGE {language}"),
            DoOption::LanguageLiteral(language) => write!(f, "LANGUAGE {language}"),
            DoOption::Code(code) => write!(f, "{code}"),
        }
    }
}

/// Represents a `Return` statement.
///
/// [MsSql triggers](https://learn.microsoft.com/en-us/sql/t-sql/statements/create-trigger-transact-sql)
/// [MsSql functions](https://learn.microsoft.com/en-us/sql/t-sql/statements/create-function-transact-sql)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct ReturnStatement {
    /// Optional return value expression.
    pub value: Option<ReturnStatementValue>,
}

impl fmt::Display for ReturnStatement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.value {
            Some(ReturnStatementValue::Expr(expr)) => write!(f, "RETURN {expr}"),
            None => write!(f, "RETURN"),
        }
    }
}

/// Variants of a `RETURN` statement
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum ReturnStatementValue {
    /// Return an expression from a function or trigger.
    Expr(Expr),
}

/// Represents an `OPEN` statement.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct OpenStatement {
    /// Cursor name
    pub cursor_name: Ident,
    /// Positional bind arguments evaluated when the cursor is opened.
    pub using: Vec<Expr>,
}

impl fmt::Display for OpenStatement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "OPEN {}", self.cursor_name)?;
        if !self.using.is_empty() {
            write!(f, " USING ({})", display_comma_separated(&self.using))?;
        }
        Ok(())
    }
}

/// Specifies Include / Exclude NULL within UNPIVOT command.
/// For example
/// `UNPIVOT (column1 FOR new_column IN (col3, col4, col5, col6))`
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum NullInclusion {
    /// Include NULL values in the UNPIVOT output.
    IncludeNulls,
    /// Exclude NULL values from the UNPIVOT output.
    ExcludeNulls,
}

impl fmt::Display for NullInclusion {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            NullInclusion::IncludeNulls => write!(f, "INCLUDE NULLS"),
            NullInclusion::ExcludeNulls => write!(f, "EXCLUDE NULLS"),
        }
    }
}

/// Checks membership of a value in a JSON array
///
/// Syntax:
/// ```sql
/// <value> MEMBER OF(<array>)
/// ```
/// [MySQL](https://dev.mysql.com/doc/refman/8.4/en/json-search-functions.html#operator_member-of)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct MemberOf {
    /// The value to check for membership.
    pub value: Box<Expr>,
    /// The JSON array expression to check against.
    pub array: Box<Expr>,
}

impl fmt::Display for MemberOf {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} MEMBER OF({})", self.value, self.array)
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Represents an `EXPORT DATA` statement.
pub struct ExportData {
    /// Options for the export operation.
    pub options: Vec<SqlOption>,
    /// The query producing the data to export.
    pub query: Box<Query>,
    /// Optional named connection to use for export.
    pub connection: Option<ObjectName>,
}

impl fmt::Display for ExportData {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(connection) = &self.connection {
            write!(
                f,
                "EXPORT DATA WITH CONNECTION {connection} OPTIONS({}) AS {}",
                display_comma_separated(&self.options),
                self.query
            )
        } else {
            write!(
                f,
                "EXPORT DATA OPTIONS({}) AS {}",
                display_comma_separated(&self.options),
                self.query
            )
        }
    }
}
/// Membership and visibility changes for an organization user group.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterOrganizationUserGroupOperation {
    /// Add organization users.
    AddUsers(Vec<Ident>),
    /// Remove organization users.
    RemoveUsers(Vec<Ident>),
    /// Make the group visible in all accounts.
    SetVisibilityAll,
    /// Limit visibility to accounts.
    SetVisibilityAccounts(Vec<Ident>),
    /// Limit visibility to region groups.
    SetVisibilityRegionGroups(Vec<String>),
    /// Set grantability.
    SetIsGrantable(bool),
}

impl fmt::Display for AlterOrganizationUserGroupOperation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::AddUsers(users) => write!(
                f,
                "ADD ORGANIZATION USERS {}",
                display_comma_separated(users)
            ),
            Self::RemoveUsers(users) => write!(
                f,
                "REMOVE ORGANIZATION USERS {}",
                display_comma_separated(users)
            ),
            Self::SetVisibilityAll => write!(f, "SET VISIBILITY = ALL"),
            Self::SetVisibilityAccounts(accounts) => write!(
                f,
                "SET VISIBILITY = ACCOUNTS {}",
                display_comma_separated(accounts)
            ),
            Self::SetVisibilityRegionGroups(groups) => {
                write!(f, "SET VISIBILITY = REGION GROUPS ")?;
                for (index, group) in groups.iter().enumerate() {
                    if index > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "'{}'", value::escape_single_quote_string(group))?;
                }
                Ok(())
            }
            Self::SetIsGrantable(value) => write!(
                f,
                "SET IS_GRANTABLE = {}",
                if *value { "TRUE" } else { "FALSE" }
            ),
        }
    }
}

/// Creates a user
///
/// Syntax:
/// ```sql
/// CREATE [OR REPLACE] USER [IF NOT EXISTS] <name> [OPTIONS]
/// ```
///
/// [Snowflake](https://docs.snowflake.com/en/sql-reference/sql/create-user)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct CreateUser {
    /// Replace existing user if present.
    pub or_replace: bool,
    /// Only create the user if it does not already exist.
    pub if_not_exists: bool,
    /// The name of the user to create.
    pub name: Ident,
    /// Key/value options for user creation.
    pub options: KeyValueOptions,
    /// Whether tags are specified using `WITH TAG`.
    pub with_tags: bool,
    /// Tags for the user.
    pub tags: KeyValueOptions,
}

impl fmt::Display for CreateUser {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.fmt_with_kind(f, "USER")
    }
}

impl CreateUser {
    fn fmt_with_kind(&self, f: &mut fmt::Formatter, kind: &str) -> fmt::Result {
        write!(f, "CREATE")?;
        if self.or_replace {
            write!(f, " OR REPLACE")?;
        }
        write!(f, " {kind}")?;
        if self.if_not_exists {
            write!(f, " IF NOT EXISTS")?;
        }
        write!(f, " {}", self.name)?;
        if !self.options.options.is_empty() {
            write!(f, " {}", self.options)?;
        }
        if !self.tags.options.is_empty() {
            if self.with_tags {
                write!(f, " WITH")?;
            }
            write!(f, " TAG ({})", self.tags)?;
        }
        Ok(())
    }
}

/// ```sql
/// CREATE [ OR REPLACE ] WAREHOUSE [ IF NOT EXISTS ] <name>
///   [ [ WITH ] <property> = <value> [ ... ] ]
/// ```
/// Snowflake-specific statement to create a virtual warehouse.
///
/// See <https://docs.snowflake.com/en/sql-reference/sql/create-warehouse>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct CreateWarehouse {
    /// `OR REPLACE` flag.
    pub or_replace: bool,
    /// `OR ALTER` flag.
    pub or_alter: bool,
    /// Dedicated `INTERACTIVE WAREHOUSE` form.
    pub interactive: bool,
    /// `IF NOT EXISTS` flag.
    pub if_not_exists: bool,
    /// Warehouse name.
    pub name: ObjectName,
    /// Warehouse properties and parameters (e.g. `WAREHOUSE_SIZE = 'XSMALL'`).
    pub options: KeyValueOptions,
    /// Initial interactive table membership.
    pub tables: Vec<ObjectName>,
    /// Trailing `WITH TAG (<t> = '<v>' [, ...])` clause; empty when absent.
    pub with_tags: Vec<Tag>,
}

impl fmt::Display for CreateWarehouse {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "CREATE")?;
        if self.or_replace {
            write!(f, " OR REPLACE")?;
        } else if self.or_alter {
            write!(f, " OR ALTER")?;
        }
        if self.interactive {
            write!(f, " INTERACTIVE")?;
        }
        write!(f, " WAREHOUSE")?;
        if self.if_not_exists {
            write!(f, " IF NOT EXISTS")?;
        }
        write!(f, " {}", self.name)?;
        if !self.tables.is_empty() {
            write!(f, " TABLES ({})", display_comma_separated(&self.tables))?;
        }
        if !self.options.options.is_empty() {
            write!(f, " {}", self.options)?;
        }
        if !self.with_tags.is_empty() {
            write!(
                f,
                " WITH TAG ({})",
                display_comma_separated(&self.with_tags)
            )?;
        }
        Ok(())
    }
}

/// Modifies the properties of a user
///
/// [Snowflake Syntax:](https://docs.snowflake.com/en/sql-reference/sql/alter-user)
/// ```sql
/// ALTER USER [ IF EXISTS ] [ <name> ] [ OPTIONS ]
/// ```
///
/// [PostgreSQL Syntax:](https://www.postgresql.org/docs/current/sql-alteruser.html)
/// ```sql
/// ALTER USER <role_specification> [ WITH ] option [ ... ]
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct AlterUser {
    /// Whether to only alter the user if it exists.
    pub if_exists: bool,
    /// The name of the user to alter, or the current user when omitted.
    pub name: Option<Ident>,
    /// Qualifying components preceding the user name.
    pub name_qualifier: Vec<Ident>,
    /// Optional new name for the user (Snowflake-specific).
    /// See: <https://docs.snowflake.com/en/sql-reference/sql/alter-user#syntax>
    pub rename_to: Option<Ident>,
    /// Reset the user's password.
    pub reset_password: bool,
    /// Abort all running queries for the user.
    pub abort_all_queries: bool,
    /// Optionally add a delegated role authorization.
    pub add_role_delegation: Option<AlterUserAddRoleDelegation>,
    /// Add a named public key.
    pub add_key_pair: Option<AlterUserAddKeyPair>,
    /// Remove a named public key.
    pub remove_key_pair: Option<Ident>,
    /// Add a named programmatic access token.
    pub add_pat: Option<AlterUserAddKeyPair>,
    /// Remove a named programmatic access token.
    pub remove_pat: Option<Ident>,
    /// Modify a named programmatic access token.
    pub modify_pat: Option<AlterUserModifyKeyPair>,
    /// Rotate a named programmatic access token.
    pub rotate_pat: Option<AlterUserAddKeyPair>,
    /// Token-level conditional creation.
    pub pat_if_not_exists: bool,
    /// Token-level conditional removal.
    pub pat_if_exists: bool,
    /// Modify a named public key.
    pub modify_key_pair: Option<AlterUserModifyKeyPair>,
    /// Rotate a named public key.
    pub rotate_key_pair: Option<AlterUserAddKeyPair>,
    /// Add a named workload identity.
    pub add_workload_identity: Option<AlterUserAddWorkloadIdentity>,
    /// Modify a named workload identity using rename_to, set_props or unset_props.
    pub modify_workload_identity: Option<Ident>,
    /// Remove a named workload identity.
    pub remove_workload_identity: Option<Ident>,
    /// Optionally remove a delegated role authorization.
    pub remove_role_delegation: Option<AlterUserRemoveRoleDelegation>,
    /// Enroll the user in MFA.
    pub enroll_mfa: bool,
    /// Set the default MFA method for the user.
    pub set_default_mfa_method: Option<MfaMethodKind>,
    /// Remove the user's default MFA method.
    pub remove_mfa_method: Option<MfaMethodKind>,
    /// Modify an MFA method for the user.
    pub modify_mfa_method: Option<AlterUserModifyMfaMethod>,
    /// Add an MFA OTP method with optional count.
    pub add_mfa_method_otp: Option<AlterUserAddMfaMethodOtp>,
    /// Set a user policy.
    pub set_policy: Option<AlterUserSetPolicy>,
    /// Unset a user policy.
    pub unset_policy: Option<UserPolicyKind>,
    /// Key/value tag options to set on the user.
    pub set_tag: KeyValueOptions,
    /// Tags to unset on the user.
    pub unset_tag: Vec<String>,
    /// Key/value properties to set on the user.
    pub set_props: KeyValueOptions,
    /// Properties to unset on the user.
    pub unset_props: Vec<String>,
    /// The following options are PostgreSQL-specific: <https://www.postgresql.org/docs/current/sql-alteruser.html>
    pub password: Option<AlterUserPassword>,
}

/// ```sql
/// ALTER USER [ IF EXISTS ] [ <name> ] ADD DELEGATED AUTHORIZATION OF ROLE <role_name> TO SECURITY INTEGRATION <integration_name>
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct AlterUserAddRoleDelegation {
    /// Role name to delegate.
    pub role: ObjectName,
    /// Security integration receiving the delegation.
    pub integration: ObjectName,
}

/// ```sql
/// ALTER USER [ IF EXISTS ] [ <name> ] REMOVE DELEGATED { AUTHORIZATION OF ROLE <role_name> | AUTHORIZATIONS } FROM SECURITY INTEGRATION <integration_name>
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct AlterUserRemoveRoleDelegation {
    /// Optional role name to remove delegation for.
    pub role: Option<ObjectName>,
    /// Security integration from which to remove delegation.
    pub integration: ObjectName,
}

/// ```sql
/// ADD MFA METHOD OTP [ COUNT = number ]
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct AlterUserAddMfaMethodOtp {
    /// Optional OTP count parameter.
    pub count: Option<ValueWithSpan>,
}

/// ```sql
/// ALTER USER [ IF EXISTS ] [ <name> ] MODIFY MFA METHOD <mfa_method> SET COMMENT = '<string>'
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct AlterUserModifyMfaMethod {
    /// The MFA method being modified.
    pub method: MfaMethodKind,
    /// The new comment for the MFA method.
    pub comment: String,
}

/// Types of MFA methods
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum MfaMethodKind {
    /// PassKey (hardware or platform passkey) MFA method.
    PassKey,
    /// Time-based One-Time Password (TOTP) MFA method.
    Totp,
    /// Duo Security MFA method.
    Duo,
    /// An enrolled method name, distinct from a default method kind.
    Named(Ident),
}

impl fmt::Display for MfaMethodKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MfaMethodKind::PassKey => write!(f, "PASSKEY"),
            MfaMethodKind::Totp => write!(f, "TOTP"),
            MfaMethodKind::Duo => write!(f, "DUO"),
            MfaMethodKind::Named(name) => write!(f, "{name}"),
        }
    }
}

/// ```sql
/// ALTER USER [ IF EXISTS ] [ <name> ] SET { AUTHENTICATION | PASSWORD | SESSION } POLICY <policy_name> [ FORCE ]
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct AlterUserSetPolicy {
    /// The kind of user policy being set (authentication/password/session).
    pub policy_kind: UserPolicyKind,
    /// The identifier of the policy to apply.
    pub policy: Ident,
    /// Whether to replace an existing policy attachment.
    pub force: bool,
}

/// Types of user-based policies
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum UserPolicyKind {
    /// Authentication policy.
    Authentication,
    /// Password policy.
    Password,
    /// Session policy.
    Session,
}

impl fmt::Display for UserPolicyKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            UserPolicyKind::Authentication => write!(f, "AUTHENTICATION"),
            UserPolicyKind::Password => write!(f, "PASSWORD"),
            UserPolicyKind::Session => write!(f, "SESSION"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// A named key and its `PUBLIC_KEY`, `ROLE_RESTRICTION`, `DAYS_TO_EXPIRY`, and `COMMENT` options.
pub struct AlterUserAddKeyPair {
    /// The method name.
    pub name: Ident,
    /// The supplied options.
    pub options: KeyValueOptions,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Named public-key property or name mutation.
pub struct AlterUserModifyKeyPair {
    /// Existing method name.
    pub name: Ident,
    /// Replacement name.
    pub rename_to: Option<Ident>,
    /// Properties to set.
    pub options: KeyValueOptions,
    /// Properties to restore to defaults.
    pub unset: Vec<Ident>,
}

impl fmt::Display for AlterUser {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.fmt_with_kind(f, "USER")
    }
}

/// Named workload identity configuration.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct AlterUserAddWorkloadIdentity {
    /// Identity name.
    pub name: Ident,
    /// Provider configuration.
    pub options: KeyValueOptions,
}

impl AlterUser {
    fn fmt_with_kind(&self, f: &mut fmt::Formatter, kind: &str) -> fmt::Result {
        write!(f, "ALTER")?;
        write!(f, " {kind}")?;
        if self.if_exists {
            write!(f, " IF EXISTS")?;
        }
        if let Some(name) = &self.name {
            write!(f, " ")?;
            for qualifier in &self.name_qualifier {
                write!(f, "{qualifier}.")?;
            }
            write!(f, "{name}")?;
        }
        if let Some(name) = &self.modify_workload_identity {
            write!(f, " MODIFY WORKLOAD IDENTITY {name}")?;
        }
        if let Some(identity) = &self.add_workload_identity {
            write!(
                f,
                " ADD WORKLOAD IDENTITY {} {}",
                identity.name, identity.options
            )?;
        }
        if let Some(name) = &self.remove_workload_identity {
            write!(f, " REMOVE WORKLOAD IDENTITY {name}")?;
        }
        if let Some(new_name) = &self.rename_to {
            write!(f, " RENAME TO {new_name}")?;
        }
        if self.reset_password {
            write!(f, " RESET PASSWORD")?;
        }
        if self.abort_all_queries {
            write!(f, " ABORT ALL QUERIES")?;
        }
        if let Some(key_pair) = &self.add_key_pair {
            write!(f, " ADD KEY PAIR {}", key_pair.name)?;
            if !key_pair.options.options.is_empty() {
                write!(f, " {}", key_pair.options)?;
            }
        }
        if let Some(name) = &self.remove_key_pair {
            write!(f, " REMOVE KEY PAIR {name}")?;
        }
        if let Some(pat) = &self.add_pat {
            write!(f, " ADD PROGRAMMATIC ACCESS TOKEN")?;
            if self.pat_if_not_exists {
                write!(f, " IF NOT EXISTS")?;
            }
            write!(f, " {}", pat.name)?;
            if !pat.options.options.is_empty() {
                write!(f, " {}", pat.options)?;
            }
        }
        if let Some(name) = &self.remove_pat {
            write!(f, " REMOVE PROGRAMMATIC ACCESS TOKEN")?;
            if self.pat_if_exists {
                write!(f, " IF EXISTS")?;
            }
            write!(f, " {name}")?;
        }
        if let Some(key_pair) = &self.modify_key_pair {
            write!(f, " MODIFY KEY PAIR {}", key_pair.name)?;
            if let Some(name) = &key_pair.rename_to {
                write!(f, " RENAME TO {name}")?;
            } else if !key_pair.unset.is_empty() {
                write!(f, " UNSET {}", display_comma_separated(&key_pair.unset))?;
            } else {
                write!(f, " SET {}", key_pair.options)?;
            }
        }
        if let Some(pat) = &self.modify_pat {
            write!(f, " MODIFY PROGRAMMATIC ACCESS TOKEN")?;
            if self.pat_if_exists {
                write!(f, " IF EXISTS")?;
            }
            write!(f, " {}", pat.name)?;
            if let Some(name) = &pat.rename_to {
                write!(f, " RENAME TO {name}")?;
            } else if !pat.unset.is_empty() {
                write!(f, " UNSET {}", display_comma_separated(&pat.unset))?;
            } else {
                write!(f, " SET {}", pat.options)?;
            }
        }
        if let Some(pat) = &self.rotate_pat {
            write!(f, " ROTATE PROGRAMMATIC ACCESS TOKEN")?;
            if self.pat_if_exists {
                write!(f, " IF EXISTS")?;
            }
            write!(f, " {}", pat.name)?;
            if !pat.options.options.is_empty() {
                write!(f, " {}", pat.options)?;
            }
        }
        if let Some(key_pair) = &self.rotate_key_pair {
            write!(f, " ROTATE KEY PAIR {} {}", key_pair.name, key_pair.options)?;
        }
        if let Some(role_delegation) = &self.add_role_delegation {
            let role = &role_delegation.role;
            let integration = &role_delegation.integration;
            write!(
                f,
                " ADD DELEGATED AUTHORIZATION OF ROLE {role} TO SECURITY INTEGRATION {integration}"
            )?;
        }
        if let Some(role_delegation) = &self.remove_role_delegation {
            write!(f, " REMOVE DELEGATED")?;
            match &role_delegation.role {
                Some(role) => write!(f, " AUTHORIZATION OF ROLE {role}")?,
                None => write!(f, " AUTHORIZATIONS")?,
            }
            let integration = &role_delegation.integration;
            write!(f, " FROM SECURITY INTEGRATION {integration}")?;
        }
        if self.enroll_mfa {
            write!(f, " ENROLL MFA")?;
        }
        if let Some(method) = &self.set_default_mfa_method {
            write!(f, " SET DEFAULT_MFA_METHOD {method}")?
        }
        if let Some(method) = &self.remove_mfa_method {
            write!(f, " REMOVE MFA METHOD {method}")?;
        }
        if let Some(modify) = &self.modify_mfa_method {
            let method = &modify.method;
            let comment = &modify.comment;
            write!(
                f,
                " MODIFY MFA METHOD {method} SET COMMENT = '{}'",
                value::escape_single_quote_string(comment)
            )?;
        }
        if let Some(add_mfa_method_otp) = &self.add_mfa_method_otp {
            write!(f, " ADD MFA METHOD OTP")?;
            if let Some(count) = &add_mfa_method_otp.count {
                write!(f, " COUNT = {count}")?;
            }
        }
        if let Some(policy) = &self.set_policy {
            let policy_kind = &policy.policy_kind;
            let name = &policy.policy;
            write!(f, " SET {policy_kind} POLICY {name}")?;
            if policy.force {
                write!(f, " FORCE")?;
            }
        }
        if let Some(policy_kind) = &self.unset_policy {
            write!(f, " UNSET {policy_kind} POLICY")?;
        }
        if !self.set_tag.options.is_empty() {
            write!(f, " SET TAG {}", self.set_tag)?;
        }
        if !self.unset_tag.is_empty() {
            write!(f, " UNSET TAG {}", display_comma_separated(&self.unset_tag))?;
        }
        let has_props = !self.set_props.options.is_empty();
        if has_props {
            write!(f, " SET")?;
            write!(f, " {}", self.set_props)?;
        }
        if !self.unset_props.is_empty() {
            write!(f, " UNSET {}", display_comma_separated(&self.unset_props))?;
        }
        if let Some(password) = &self.password {
            write!(f, " {}", password)?;
        }
        Ok(())
    }
}

/// ```sql
/// ALTER USER <role_specification> [ WITH ] PASSWORD { 'password' | NULL }``
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct AlterUserPassword {
    /// Whether the password is encrypted.
    pub encrypted: bool,
    /// The password string, or `None` for `NULL`.
    pub password: Option<String>,
}

impl Display for AlterUserPassword {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.encrypted {
            write!(f, "ENCRYPTED ")?;
        }
        write!(f, "PASSWORD")?;
        match &self.password {
            None => write!(f, " NULL")?,
            Some(password) => write!(f, " '{}'", value::escape_single_quote_string(password))?,
        }
        Ok(())
    }
}

/// Specifies how to create a new table based on an existing table's schema.
/// '''sql
/// CREATE TABLE new LIKE old ...
/// '''
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum CreateTableLikeKind {
    /// '''sql
    /// CREATE TABLE new (LIKE old ...)
    /// '''
    /// [Redshift](https://docs.aws.amazon.com/redshift/latest/dg/r_CREATE_TABLE_NEW.html)
    Parenthesized(CreateTableLike),
    /// '''sql
    /// CREATE TABLE new LIKE old ...
    /// '''
    /// [Snowflake](https://docs.snowflake.com/en/sql-reference/sql/create-table#label-create-table-like)
    /// [BigQuery](https://cloud.google.com/bigquery/docs/reference/standard-sql/data-definition-language#create_table_like)
    Plain(CreateTableLike),
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Controls whether defaults are included when creating a table FROM/LILE another.
pub enum CreateTableLikeDefaults {
    /// Include default values from the source table.
    Including,
    /// Exclude default values from the source table.
    Excluding,
}

impl fmt::Display for CreateTableLikeDefaults {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CreateTableLikeDefaults::Including => write!(f, "INCLUDING DEFAULTS"),
            CreateTableLikeDefaults::Excluding => write!(f, "EXCLUDING DEFAULTS"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
/// Represents the `LIKE` clause of a `CREATE TABLE` statement.
pub struct CreateTableLike {
    /// The source table name to copy the schema from.
    pub name: ObjectName,
    /// Optional behavior controlling whether defaults are copied.
    pub defaults: Option<CreateTableLikeDefaults>,
}

impl fmt::Display for CreateTableLike {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "LIKE {}", self.name)?;
        if let Some(defaults) = &self.defaults {
            write!(f, " {defaults}")?;
        }
        Ok(())
    }
}

/// Specifies the refresh mode for the dynamic table.
///
/// [Snowflake](https://docs.snowflake.com/en/sql-reference/sql/create-dynamic-table)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum RefreshModeKind {
    /// Adaptive refresh mode (`ADAPTIVE`).
    Adaptive,
    /// Automatic refresh mode (`AUTO`).
    Auto,
    /// Full refresh mode (`FULL`).
    Full,
    /// Incremental refresh mode (`INCREMENTAL`).
    Incremental,
    /// Custom incremental refresh mode (`CUSTOM_INCREMENTAL`).
    CustomIncremental,
    /// An unsupported value retained for Snowflake-compatible validation.
    Invalid(String),
}

impl fmt::Display for RefreshModeKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            RefreshModeKind::Adaptive => write!(f, "ADAPTIVE"),
            RefreshModeKind::Auto => write!(f, "AUTO"),
            RefreshModeKind::Full => write!(f, "FULL"),
            RefreshModeKind::Incremental => write!(f, "INCREMENTAL"),
            RefreshModeKind::CustomIncremental => write!(f, "CUSTOM_INCREMENTAL"),
            RefreshModeKind::Invalid(value) => write!(f, "{value}"),
        }
    }
}

/// Seed anchor for a custom-incremental dynamic table.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum DynamicTableStartAt {
    /// A stream seed.
    Stream(Expr),
    /// A timestamp seed.
    Timestamp(Expr),
    /// A statement seed.
    Statement(Expr),
    /// A relative offset seed.
    Offset(Expr),
}

/// Parser data carried by custom-incremental dynamic table clauses.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct DynamicTableCustomRefresh {
    /// The `REFRESH USING` DML body.
    pub using: Option<Box<Query>>,
    /// The `START AT` seed anchor.
    pub start_at: Option<Box<DynamicTableStartAt>>,
}

impl fmt::Display for DynamicTableStartAt {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (kind, expr) = match self {
            Self::Stream(expr) => ("STREAM", expr),
            Self::Timestamp(expr) => ("TIMESTAMP", expr),
            Self::Statement(expr) => ("STATEMENT", expr),
            Self::Offset(expr) => ("OFFSET", expr),
        };
        write!(f, "START AT ({kind} => {expr})")
    }
}

/// Specifies the behavior of the initial refresh of the dynamic table.
///
/// [Snowflake](https://docs.snowflake.com/en/sql-reference/sql/create-dynamic-table)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum InitializeKind {
    /// Initialize on creation (`ON CREATE`).
    OnCreate,
    /// Initialize on schedule (`ON SCHEDULE`).
    OnSchedule,
    /// An unsupported value retained for Snowflake-compatible validation.
    Invalid(String),
}

impl fmt::Display for InitializeKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            InitializeKind::OnCreate => write!(f, "ON_CREATE"),
            InitializeKind::OnSchedule => write!(f, "ON_SCHEDULE"),
            InitializeKind::Invalid(value) => write!(f, "{value}"),
        }
    }
}

/// Re-sorts rows and reclaims space in either a specified table or all tables in the current database
///
/// '''sql
/// VACUUM [ FULL | SORT ONLY | DELETE ONLY | REINDEX | RECLUSTER ] [ \[ table_name \] [ TO threshold PERCENT ] \[ BOOST \] ]
/// '''
/// [Redshift](https://docs.aws.amazon.com/redshift/latest/dg/r_VACUUM_command.html)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct VacuumStatement {
    /// Whether `FULL` was specified.
    pub full: bool,
    /// Whether `SORT ONLY` was specified.
    pub sort_only: bool,
    /// Whether `DELETE ONLY` was specified.
    pub delete_only: bool,
    /// Whether `REINDEX` was specified.
    pub reindex: bool,
    /// Whether `RECLUSTER` was specified.
    pub recluster: bool,
    /// Optional table to run `VACUUM` on.
    pub table_name: Option<ObjectName>,
    /// Optional threshold value (percent) for `TO threshold PERCENT`.
    pub threshold: Option<ValueWithSpan>,
    /// Whether `BOOST` was specified.
    pub boost: bool,
}

impl fmt::Display for VacuumStatement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "VACUUM{}{}{}{}{}",
            if self.full { " FULL" } else { "" },
            if self.sort_only { " SORT ONLY" } else { "" },
            if self.delete_only { " DELETE ONLY" } else { "" },
            if self.reindex { " REINDEX" } else { "" },
            if self.recluster { " RECLUSTER" } else { "" },
        )?;
        if let Some(table_name) = &self.table_name {
            write!(f, " {table_name}")?;
        }
        if let Some(threshold) = &self.threshold {
            write!(f, " TO {threshold} PERCENT")?;
        }
        if self.boost {
            write!(f, " BOOST")?;
        }
        Ok(())
    }
}

/// Resets a session parameter to its default value.
/// ```sql
/// RESET { ALL | TIME ZONE | TRANSACTION ISOLATION LEVEL | SESSION AUTHORIZATION | <configuration_parameter> }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct ResetStatement {
    /// What to reset.
    pub reset: ResetConfig,
}

/// `REFRESH MATERIALIZED VIEW [ CONCURRENTLY ] name [ WITH [ NO ] DATA ]`
///
/// [PostgreSQL](https://www.postgresql.org/docs/current/sql-refreshmaterializedview.html)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct RefreshMaterializedView {
    /// Whether `CONCURRENTLY` was specified.
    pub concurrently: bool,
    /// Name of the materialized view.
    #[cfg_attr(feature = "visitor", visit(with = "visit_relation"))]
    pub name: ObjectName,
    /// `Some(true)` for `WITH DATA`, `Some(false)` for `WITH NO DATA`.
    pub with_data: Option<bool>,
}

impl fmt::Display for RefreshMaterializedView {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("REFRESH MATERIALIZED VIEW ")?;
        if self.concurrently {
            f.write_str("CONCURRENTLY ")?;
        }
        write!(f, "{}", self.name)?;
        match self.with_data {
            Some(true) => f.write_str(" WITH DATA"),
            Some(false) => f.write_str(" WITH NO DATA"),
            None => Ok(()),
        }
    }
}

/// Query optimizer hints are optionally supported comments after the
/// `SELECT`, `INSERT`, `UPDATE`, `REPLACE`, `MERGE`, and `DELETE` keywords in
/// the corresponding statements.
///
/// See [Select::optimizer_hints]
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct OptimizerHint {
    /// An optional prefix between the comment marker and `+`.
    ///
    /// Standard optimizer hints like `/*+ ... */` have an empty prefix,
    /// while system-specific hints like `/*abc+ ... */` have `prefix = "abc"`.
    /// The prefix is any sequence of ASCII alphanumeric characters
    /// immediately before the `+` marker.
    pub prefix: String,
    /// the raw text of the optimizer hint without its markers
    pub text: String,
    /// the style of the comment which `text` was extracted from,
    /// e.g. `/*+...*/` or `--+...`
    ///
    /// Not all dialects support all styles, though.
    pub style: OptimizerHintStyle,
}

/// The commentary style of an [optimizer hint](OptimizerHint)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum OptimizerHintStyle {
    /// A hint corresponding to a single line comment,
    /// e.g. `--+ LEADING(v.e v.d t)`
    SingleLine {
        /// the comment prefix, e.g. `--`
        prefix: String,
    },
    /// A hint corresponding to a multi line comment,
    /// e.g. `/*+ LEADING(v.e v.d t) */`
    MultiLine,
}

impl fmt::Display for OptimizerHint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.style {
            OptimizerHintStyle::SingleLine { prefix } => {
                f.write_str(prefix)?;
                f.write_str(&self.prefix)?;
                f.write_str("+")?;
                f.write_str(&self.text)?;
                f.write_str("\n")
            }
            OptimizerHintStyle::MultiLine => {
                f.write_str("/*")?;
                f.write_str(&self.prefix)?;
                f.write_str("+")?;
                f.write_str(&self.text)?;
                f.write_str("*/")
            }
        }
    }
}

impl fmt::Display for ResetStatement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.reset)
    }
}

impl From<Set> for Statement {
    fn from(s: Set) -> Self {
        Self::Set(s)
    }
}

impl From<Query> for Statement {
    fn from(q: Query) -> Self {
        Box::new(q).into()
    }
}

impl From<Box<Query>> for Statement {
    fn from(q: Box<Query>) -> Self {
        Self::Query(q)
    }
}

impl From<Insert> for Statement {
    fn from(i: Insert) -> Self {
        Self::Insert(i)
    }
}

impl From<Update> for Statement {
    fn from(u: Update) -> Self {
        Self::Update(u)
    }
}

impl From<CreateView> for Statement {
    fn from(cv: CreateView) -> Self {
        Self::CreateView(cv)
    }
}

impl From<CreateRole> for Statement {
    fn from(cr: CreateRole) -> Self {
        Self::CreateRole(cr)
    }
}

impl From<AlterTable> for Statement {
    fn from(at: AlterTable) -> Self {
        Self::AlterTable(at)
    }
}

impl From<DropFunction> for Statement {
    fn from(df: DropFunction) -> Self {
        Self::DropFunction(df)
    }
}

impl From<CreateExtension> for Statement {
    fn from(ce: CreateExtension) -> Self {
        Self::CreateExtension(ce)
    }
}

impl From<CreateCollation> for Statement {
    fn from(c: CreateCollation) -> Self {
        Self::CreateCollation(c)
    }
}

impl From<DropExtension> for Statement {
    fn from(de: DropExtension) -> Self {
        Self::DropExtension(de)
    }
}

impl From<CaseStatement> for Statement {
    fn from(c: CaseStatement) -> Self {
        Self::Case(c)
    }
}

impl From<IfStatement> for Statement {
    fn from(i: IfStatement) -> Self {
        Self::If(i)
    }
}

impl From<WhileStatement> for Statement {
    fn from(w: WhileStatement) -> Self {
        Self::While(w)
    }
}

impl From<ForStatement> for Statement {
    fn from(s: ForStatement) -> Self {
        Self::For(s)
    }
}

impl From<LoopStatement> for Statement {
    fn from(s: LoopStatement) -> Self {
        Self::Loop(s)
    }
}

impl From<RepeatStatement> for Statement {
    fn from(s: RepeatStatement) -> Self {
        Self::Repeat(s)
    }
}

impl From<LoopControlStatement> for Statement {
    fn from(s: LoopControlStatement) -> Self {
        Self::LoopControl(s)
    }
}

impl From<RaiseStatement> for Statement {
    fn from(r: RaiseStatement) -> Self {
        Self::Raise(r)
    }
}

impl From<ThrowStatement> for Statement {
    fn from(t: ThrowStatement) -> Self {
        Self::Throw(t)
    }
}

impl From<DoStatement> for Statement {
    fn from(d: DoStatement) -> Self {
        Self::Do(d)
    }
}

impl From<Function> for Statement {
    fn from(f: Function) -> Self {
        Self::Call(f)
    }
}

impl From<OpenStatement> for Statement {
    fn from(o: OpenStatement) -> Self {
        Self::Open(o)
    }
}

impl From<Delete> for Statement {
    fn from(d: Delete) -> Self {
        Self::Delete(d)
    }
}

impl From<CreateTable> for Statement {
    fn from(c: CreateTable) -> Self {
        Self::CreateTable(c)
    }
}

impl From<CreateIndex> for Statement {
    fn from(c: CreateIndex) -> Self {
        Self::CreateIndex(c)
    }
}

impl From<CreateServerStatement> for Statement {
    fn from(c: CreateServerStatement) -> Self {
        Self::CreateServer(c)
    }
}

impl From<CreateConnector> for Statement {
    fn from(c: CreateConnector) -> Self {
        Self::CreateConnector(c)
    }
}

impl From<CreateOperator> for Statement {
    fn from(c: CreateOperator) -> Self {
        Self::CreateOperator(c)
    }
}

impl From<CreateOperatorFamily> for Statement {
    fn from(c: CreateOperatorFamily) -> Self {
        Self::CreateOperatorFamily(c)
    }
}

impl From<CreateOperatorClass> for Statement {
    fn from(c: CreateOperatorClass) -> Self {
        Self::CreateOperatorClass(c)
    }
}

impl From<CreateTextSearch> for Statement {
    fn from(c: CreateTextSearch) -> Self {
        Self::CreateTextSearch(c)
    }
}

impl From<AlterSchema> for Statement {
    fn from(a: AlterSchema) -> Self {
        Self::AlterSchema(a)
    }
}

impl From<AlterFunction> for Statement {
    fn from(a: AlterFunction) -> Self {
        Self::AlterFunction(a)
    }
}

impl From<AlterType> for Statement {
    fn from(a: AlterType) -> Self {
        Self::AlterType(a)
    }
}

impl From<AlterCollation> for Statement {
    fn from(a: AlterCollation) -> Self {
        Self::AlterCollation(a)
    }
}

impl From<AlterExtension> for Statement {
    fn from(a: AlterExtension) -> Self {
        Self::AlterExtension(a)
    }
}

impl From<AlterDatabase> for Statement {
    fn from(a: AlterDatabase) -> Self {
        Self::AlterDatabase(a)
    }
}

impl From<AlterView> for Statement {
    fn from(a: AlterView) -> Self {
        Self::AlterView(a)
    }
}

impl From<AlterOperator> for Statement {
    fn from(a: AlterOperator) -> Self {
        Self::AlterOperator(a)
    }
}

impl From<AlterOperatorFamily> for Statement {
    fn from(a: AlterOperatorFamily) -> Self {
        Self::AlterOperatorFamily(a)
    }
}

impl From<AlterOperatorClass> for Statement {
    fn from(a: AlterOperatorClass) -> Self {
        Self::AlterOperatorClass(a)
    }
}

impl From<AlterTextSearch> for Statement {
    fn from(a: AlterTextSearch) -> Self {
        Self::AlterTextSearch(a)
    }
}

impl From<Merge> for Statement {
    fn from(m: Merge) -> Self {
        Self::Merge(m)
    }
}

impl From<AlterUser> for Statement {
    fn from(a: AlterUser) -> Self {
        Self::AlterUser(a)
    }
}

impl From<DropDomain> for Statement {
    fn from(d: DropDomain) -> Self {
        Self::DropDomain(d)
    }
}

impl From<ShowCharset> for Statement {
    fn from(s: ShowCharset) -> Self {
        Self::ShowCharset(s)
    }
}

impl From<ShowObjects> for Statement {
    fn from(s: ShowObjects) -> Self {
        Self::ShowObjects(s)
    }
}

impl From<Use> for Statement {
    fn from(u: Use) -> Self {
        Self::Use(u)
    }
}

impl From<CreateFunction> for Statement {
    fn from(c: CreateFunction) -> Self {
        Self::CreateFunction(c)
    }
}

impl From<CreateTrigger> for Statement {
    fn from(c: CreateTrigger) -> Self {
        Self::CreateTrigger(c)
    }
}

impl From<DropTrigger> for Statement {
    fn from(d: DropTrigger) -> Self {
        Self::DropTrigger(d)
    }
}

impl From<DropOperator> for Statement {
    fn from(d: DropOperator) -> Self {
        Self::DropOperator(d)
    }
}

impl From<DropOperatorFamily> for Statement {
    fn from(d: DropOperatorFamily) -> Self {
        Self::DropOperatorFamily(d)
    }
}

impl From<DropOperatorClass> for Statement {
    fn from(d: DropOperatorClass) -> Self {
        Self::DropOperatorClass(d)
    }
}

impl From<DenyStatement> for Statement {
    fn from(d: DenyStatement) -> Self {
        Self::Deny(d)
    }
}

impl From<CreateDomain> for Statement {
    fn from(c: CreateDomain) -> Self {
        Self::CreateDomain(c)
    }
}

impl From<RenameTable> for Statement {
    fn from(r: RenameTable) -> Self {
        vec![r].into()
    }
}

impl From<Vec<RenameTable>> for Statement {
    fn from(r: Vec<RenameTable>) -> Self {
        Self::RenameTable(r)
    }
}

impl From<PrintStatement> for Statement {
    fn from(p: PrintStatement) -> Self {
        Self::Print(p)
    }
}

impl From<ReturnStatement> for Statement {
    fn from(r: ReturnStatement) -> Self {
        Self::Return(r)
    }
}

impl From<ExportData> for Statement {
    fn from(e: ExportData) -> Self {
        Self::ExportData(e)
    }
}

impl From<CreateUser> for Statement {
    fn from(c: CreateUser) -> Self {
        Self::CreateUser(c)
    }
}

impl From<CreateWarehouse> for Statement {
    fn from(c: CreateWarehouse) -> Self {
        Self::CreateWarehouse(c)
    }
}

impl From<VacuumStatement> for Statement {
    fn from(v: VacuumStatement) -> Self {
        Self::Vacuum(v)
    }
}

impl From<ResetStatement> for Statement {
    fn from(r: ResetStatement) -> Self {
        Self::Reset(r)
    }
}

impl From<RefreshMaterializedView> for Statement {
    fn from(r: RefreshMaterializedView) -> Self {
        Self::RefreshMaterializedView(r)
    }
}

#[cfg(test)]
mod tests {
    use crate::tokenizer::Location;

    use super::*;

    #[test]
    fn test_window_frame_default() {
        let window_frame = WindowFrame::default();
        assert_eq!(WindowFrameBound::Preceding(None), window_frame.start_bound);
    }

    #[test]
    fn test_grouping_sets_display() {
        // a and b in different group
        let grouping_sets = Expr::GroupingSets(vec![
            vec![Expr::Identifier(Ident::new("a"))],
            vec![Expr::Identifier(Ident::new("b"))],
        ]);
        assert_eq!("GROUPING SETS ((a), (b))", format!("{grouping_sets}"));

        // a and b in the same group
        let grouping_sets = Expr::GroupingSets(vec![vec![
            Expr::Identifier(Ident::new("a")),
            Expr::Identifier(Ident::new("b")),
        ]]);
        assert_eq!("GROUPING SETS ((a, b))", format!("{grouping_sets}"));

        // (a, b) and (c, d) in different group
        let grouping_sets = Expr::GroupingSets(vec![
            vec![
                Expr::Identifier(Ident::new("a")),
                Expr::Identifier(Ident::new("b")),
            ],
            vec![
                Expr::Identifier(Ident::new("c")),
                Expr::Identifier(Ident::new("d")),
            ],
        ]);
        assert_eq!("GROUPING SETS ((a, b), (c, d))", format!("{grouping_sets}"));
    }

    #[test]
    fn test_rollup_display() {
        let rollup = Expr::Rollup(vec![vec![Expr::Identifier(Ident::new("a"))]]);
        assert_eq!("ROLLUP (a)", format!("{rollup}"));

        let rollup = Expr::Rollup(vec![vec![
            Expr::Identifier(Ident::new("a")),
            Expr::Identifier(Ident::new("b")),
        ]]);
        assert_eq!("ROLLUP ((a, b))", format!("{rollup}"));

        let rollup = Expr::Rollup(vec![
            vec![Expr::Identifier(Ident::new("a"))],
            vec![Expr::Identifier(Ident::new("b"))],
        ]);
        assert_eq!("ROLLUP (a, b)", format!("{rollup}"));

        let rollup = Expr::Rollup(vec![
            vec![Expr::Identifier(Ident::new("a"))],
            vec![
                Expr::Identifier(Ident::new("b")),
                Expr::Identifier(Ident::new("c")),
            ],
            vec![Expr::Identifier(Ident::new("d"))],
        ]);
        assert_eq!("ROLLUP (a, (b, c), d)", format!("{rollup}"));
    }

    #[test]
    fn test_cube_display() {
        let cube = Expr::Cube(vec![vec![Expr::Identifier(Ident::new("a"))]]);
        assert_eq!("CUBE (a)", format!("{cube}"));

        let cube = Expr::Cube(vec![vec![
            Expr::Identifier(Ident::new("a")),
            Expr::Identifier(Ident::new("b")),
        ]]);
        assert_eq!("CUBE ((a, b))", format!("{cube}"));

        let cube = Expr::Cube(vec![
            vec![Expr::Identifier(Ident::new("a"))],
            vec![Expr::Identifier(Ident::new("b"))],
        ]);
        assert_eq!("CUBE (a, b)", format!("{cube}"));

        let cube = Expr::Cube(vec![
            vec![Expr::Identifier(Ident::new("a"))],
            vec![
                Expr::Identifier(Ident::new("b")),
                Expr::Identifier(Ident::new("c")),
            ],
            vec![Expr::Identifier(Ident::new("d"))],
        ]);
        assert_eq!("CUBE (a, (b, c), d)", format!("{cube}"));
    }

    #[test]
    fn test_interval_display() {
        let interval = Expr::Interval(Interval {
            value: Box::new(Expr::Value(
                Value::SingleQuotedString(String::from("123:45.67")).with_empty_span(),
            )),
            leading_field: Some(DateTimeField::Minute),
            leading_precision: Some(10),
            last_field: Some(DateTimeField::Second),
            fractional_seconds_precision: Some(9),
        });
        assert_eq!(
            "INTERVAL '123:45.67' MINUTE (10) TO SECOND (9)",
            format!("{interval}"),
        );

        let interval = Expr::Interval(Interval {
            value: Box::new(Expr::Value(
                Value::SingleQuotedString(String::from("5")).with_empty_span(),
            )),
            leading_field: Some(DateTimeField::Second),
            leading_precision: Some(1),
            last_field: None,
            fractional_seconds_precision: Some(3),
        });
        assert_eq!("INTERVAL '5' SECOND (1, 3)", format!("{interval}"));
    }

    #[test]
    fn test_one_or_many_with_parens_deref() {
        use core::ops::Index;

        let one = OneOrManyWithParens::One("a");

        assert_eq!(one.deref(), &["a"]);
        assert_eq!(<OneOrManyWithParens<_> as Deref>::deref(&one), &["a"]);

        assert_eq!(one[0], "a");
        assert_eq!(one.index(0), &"a");
        assert_eq!(
            <<OneOrManyWithParens<_> as Deref>::Target as Index<usize>>::index(&one, 0),
            &"a"
        );

        assert_eq!(one.len(), 1);
        assert_eq!(<OneOrManyWithParens<_> as Deref>::Target::len(&one), 1);

        let many1 = OneOrManyWithParens::Many(vec!["b"]);

        assert_eq!(many1.deref(), &["b"]);
        assert_eq!(<OneOrManyWithParens<_> as Deref>::deref(&many1), &["b"]);

        assert_eq!(many1[0], "b");
        assert_eq!(many1.index(0), &"b");
        assert_eq!(
            <<OneOrManyWithParens<_> as Deref>::Target as Index<usize>>::index(&many1, 0),
            &"b"
        );

        assert_eq!(many1.len(), 1);
        assert_eq!(<OneOrManyWithParens<_> as Deref>::Target::len(&many1), 1);

        let many2 = OneOrManyWithParens::Many(vec!["c", "d"]);

        assert_eq!(many2.deref(), &["c", "d"]);
        assert_eq!(
            <OneOrManyWithParens<_> as Deref>::deref(&many2),
            &["c", "d"]
        );

        assert_eq!(many2[0], "c");
        assert_eq!(many2.index(0), &"c");
        assert_eq!(
            <<OneOrManyWithParens<_> as Deref>::Target as Index<usize>>::index(&many2, 0),
            &"c"
        );

        assert_eq!(many2[1], "d");
        assert_eq!(many2.index(1), &"d");
        assert_eq!(
            <<OneOrManyWithParens<_> as Deref>::Target as Index<usize>>::index(&many2, 1),
            &"d"
        );

        assert_eq!(many2.len(), 2);
        assert_eq!(<OneOrManyWithParens<_> as Deref>::Target::len(&many2), 2);
    }

    #[test]
    fn test_one_or_many_with_parens_as_ref() {
        let one = OneOrManyWithParens::One("a");

        assert_eq!(one.as_ref(), &["a"]);
        assert_eq!(<OneOrManyWithParens<_> as AsRef<_>>::as_ref(&one), &["a"]);

        let many1 = OneOrManyWithParens::Many(vec!["b"]);

        assert_eq!(many1.as_ref(), &["b"]);
        assert_eq!(<OneOrManyWithParens<_> as AsRef<_>>::as_ref(&many1), &["b"]);

        let many2 = OneOrManyWithParens::Many(vec!["c", "d"]);

        assert_eq!(many2.as_ref(), &["c", "d"]);
        assert_eq!(
            <OneOrManyWithParens<_> as AsRef<_>>::as_ref(&many2),
            &["c", "d"]
        );
    }

    #[test]
    fn test_one_or_many_with_parens_ref_into_iter() {
        let one = OneOrManyWithParens::One("a");

        assert_eq!(Vec::from_iter(&one), vec![&"a"]);

        let many1 = OneOrManyWithParens::Many(vec!["b"]);

        assert_eq!(Vec::from_iter(&many1), vec![&"b"]);

        let many2 = OneOrManyWithParens::Many(vec!["c", "d"]);

        assert_eq!(Vec::from_iter(&many2), vec![&"c", &"d"]);
    }

    #[test]
    fn test_one_or_many_with_parens_value_into_iter() {
        use core::iter::once;

        //tests that our iterator implemented methods behaves exactly as it's inner iterator, at every step up to n calls to next/next_back
        fn test_steps<I>(ours: OneOrManyWithParens<usize>, inner: I, n: usize)
        where
            I: IntoIterator<Item = usize, IntoIter: DoubleEndedIterator + Clone> + Clone,
        {
            fn checks<I>(ours: OneOrManyWithParensIntoIter<usize>, inner: I)
            where
                I: Iterator<Item = usize> + Clone + DoubleEndedIterator,
            {
                assert_eq!(ours.size_hint(), inner.size_hint());
                assert_eq!(ours.clone().count(), inner.clone().count());

                assert_eq!(
                    ours.clone().fold(1, |a, v| a + v),
                    inner.clone().fold(1, |a, v| a + v)
                );

                assert_eq!(Vec::from_iter(ours.clone()), Vec::from_iter(inner.clone()));
                assert_eq!(
                    Vec::from_iter(ours.clone().rev()),
                    Vec::from_iter(inner.clone().rev())
                );
            }

            let mut ours_next = ours.clone().into_iter();
            let mut inner_next = inner.clone().into_iter();

            for _ in 0..n {
                checks(ours_next.clone(), inner_next.clone());

                assert_eq!(ours_next.next(), inner_next.next());
            }

            let mut ours_next_back = ours.clone().into_iter();
            let mut inner_next_back = inner.clone().into_iter();

            for _ in 0..n {
                checks(ours_next_back.clone(), inner_next_back.clone());

                assert_eq!(ours_next_back.next_back(), inner_next_back.next_back());
            }

            let mut ours_mixed = ours.clone().into_iter();
            let mut inner_mixed = inner.clone().into_iter();

            for i in 0..n {
                checks(ours_mixed.clone(), inner_mixed.clone());

                if i % 2 == 0 {
                    assert_eq!(ours_mixed.next_back(), inner_mixed.next_back());
                } else {
                    assert_eq!(ours_mixed.next(), inner_mixed.next());
                }
            }

            let mut ours_mixed2 = ours.into_iter();
            let mut inner_mixed2 = inner.into_iter();

            for i in 0..n {
                checks(ours_mixed2.clone(), inner_mixed2.clone());

                if i % 2 == 0 {
                    assert_eq!(ours_mixed2.next(), inner_mixed2.next());
                } else {
                    assert_eq!(ours_mixed2.next_back(), inner_mixed2.next_back());
                }
            }
        }

        test_steps(OneOrManyWithParens::One(1), once(1), 3);
        test_steps(OneOrManyWithParens::Many(vec![2]), vec![2], 3);
        test_steps(OneOrManyWithParens::Many(vec![3, 4]), vec![3, 4], 4);
    }

    // Tests that the position in the code of an `Ident` does not affect its
    // ordering.
    #[test]
    fn test_ident_ord() {
        let mut a = Ident::with_span(Span::new(Location::new(1, 1), Location::new(1, 1)), "a");
        let mut b = Ident::with_span(Span::new(Location::new(2, 2), Location::new(2, 2)), "b");

        assert!(a < b);
        std::mem::swap(&mut a.span, &mut b.span);
        assert!(a < b);
    }
}
