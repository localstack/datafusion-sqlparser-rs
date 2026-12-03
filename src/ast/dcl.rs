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

//! AST types specific to GRANT/REVOKE/ROLE variants of [`Statement`](crate::ast::Statement)
//! (commonly referred to as Data Control Language, or DCL)

#[cfg(not(feature = "std"))]
use alloc::{string::String, vec::Vec};
use core::fmt;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg(feature = "visitor")]
use sqlparser_derive::{Visit, VisitMut};

use super::{display_comma_separated, Expr, Ident, Password, Spanned};
use super::value::escape_single_quote_string;
use crate::ast::{
    display_separated, CascadeOption, CurrentGrantsKind, GrantObjects, Grantee, GranteeName,
    ObjectName, Privileges, Tag,
};
use crate::tokenizer::Span;

/// The object keyword in a `CREATE ROLE` or `CREATE GROUP` statement.
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum RoleKeyword {
    /// `ROLE`, the general role object in both PostgreSQL and Redshift.
    Role,
    /// `GROUP`, an obsolete spelling of `ROLE` in PostgreSQL, and a user group
    /// distinct from a role in Redshift.
    Group,
}

impl fmt::Display for RoleKeyword {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            RoleKeyword::Role => "ROLE",
            RoleKeyword::Group => "GROUP",
        })
    }
}

/// An option in `ROLE` statement.
///
/// <https://www.postgresql.org/docs/current/sql-createrole.html>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum RoleOption {
    /// Enable or disable BYPASSRLS.
    BypassRLS(bool),
    /// Connection limit expression.
    ConnectionLimit(Expr),
    /// CREATEDB flag.
    CreateDB(bool),
    /// CREATEROLE flag.
    CreateRole(bool),
    /// INHERIT flag.
    Inherit(bool),
    /// LOGIN flag.
    Login(bool),
    /// Password value or NULL password.
    Password(Password),
    /// Replication privilege flag.
    Replication(bool),
    /// SUPERUSER flag.
    SuperUser(bool),
    /// `VALID UNTIL` expression.
    ValidUntil(Expr),
}

impl fmt::Display for RoleOption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            RoleOption::BypassRLS(value) => {
                write!(f, "{}", if *value { "BYPASSRLS" } else { "NOBYPASSRLS" })
            }
            RoleOption::ConnectionLimit(expr) => {
                write!(f, "CONNECTION LIMIT {expr}")
            }
            RoleOption::CreateDB(value) => {
                write!(f, "{}", if *value { "CREATEDB" } else { "NOCREATEDB" })
            }
            RoleOption::CreateRole(value) => {
                write!(f, "{}", if *value { "CREATEROLE" } else { "NOCREATEROLE" })
            }
            RoleOption::Inherit(value) => {
                write!(f, "{}", if *value { "INHERIT" } else { "NOINHERIT" })
            }
            RoleOption::Login(value) => {
                write!(f, "{}", if *value { "LOGIN" } else { "NOLOGIN" })
            }
            RoleOption::Password(password) => match password {
                Password::Password(expr) => write!(f, "PASSWORD {expr}"),
                Password::NullPassword => write!(f, "PASSWORD NULL"),
            },
            RoleOption::Replication(value) => {
                write!(
                    f,
                    "{}",
                    if *value {
                        "REPLICATION"
                    } else {
                        "NOREPLICATION"
                    }
                )
            }
            RoleOption::SuperUser(value) => {
                write!(f, "{}", if *value { "SUPERUSER" } else { "NOSUPERUSER" })
            }
            RoleOption::ValidUntil(expr) => {
                write!(f, "VALID UNTIL {expr}")
            }
        }
    }
}

/// SET config value option:
/// * SET `configuration_parameter` { TO | = } { `value` | DEFAULT }
/// * SET `configuration_parameter` FROM CURRENT
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum SetConfigValue {
    /// Use the default value.
    Default,
    /// Use the current value (`FROM CURRENT`).
    FromCurrent,
    /// Set to the provided expression value.
    Value(Expr),
}

/// RESET config option:
/// * RESET `configuration_parameter`
/// * RESET ALL
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum ResetConfig {
    /// Reset all configuration parameters.
    ALL,
    /// Reset the named configuration parameter.
    ConfigName(ObjectName),
}

/// An `ALTER ROLE` (`Statement::AlterRole`) operation
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterRoleOperation {
    /// Generic
    RenameRole {
        /// Role name to rename.
        role_name: Ident,
    },
    /// MS SQL Server
    /// <https://learn.microsoft.com/en-us/sql/t-sql/statements/alter-role-transact-sql>
    AddMember {
        /// Member name to add to the role.
        member_name: Ident,
    },
    /// MS SQL Server
    ///
    /// <https://learn.microsoft.com/en-us/sql/t-sql/statements/alter-role-transact-sql>
    DropMember {
        /// Member name to remove from the role.
        member_name: Ident,
    },
    /// PostgreSQL
    /// <https://www.postgresql.org/docs/current/sql-alterrole.html>
    WithOptions {
        /// Role options to apply.
        options: Vec<RoleOption>,
    },
    /// PostgreSQL
    /// <https://www.postgresql.org/docs/current/sql-alterrole.html>
    ///
    /// `SET configuration_parameter { TO | = } { value | DEFAULT }`
    Set {
        /// Configuration name to set.
        config_name: ObjectName,
        /// Value to assign to the configuration.
        config_value: SetConfigValue,
        /// Optional database scope for the setting.
        in_database: Option<ObjectName>,
    },
    /// PostgreSQL
    /// <https://www.postgresql.org/docs/current/sql-alterrole.html>
    ///
    /// `RESET configuration_parameter` | `RESET ALL`
    Reset {
        /// Configuration to reset.
        config_name: ResetConfig,
        /// Optional database scope for the reset.
        in_database: Option<ObjectName>,
    },
    /// Snowflake: `SET COMMENT = '<text>'`
    SetComment {
        /// The comment text.
        comment: String,
    },
    /// Snowflake: `UNSET COMMENT`
    UnsetComment,
}

impl fmt::Display for AlterRoleOperation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterRoleOperation::RenameRole { role_name } => {
                write!(f, "RENAME TO {role_name}")
            }
            AlterRoleOperation::AddMember { member_name } => {
                write!(f, "ADD MEMBER {member_name}")
            }
            AlterRoleOperation::DropMember { member_name } => {
                write!(f, "DROP MEMBER {member_name}")
            }
            AlterRoleOperation::WithOptions { options } => {
                write!(f, "WITH {}", display_separated(options, " "))
            }
            AlterRoleOperation::Set {
                config_name,
                config_value,
                in_database,
            } => {
                if let Some(database_name) = in_database {
                    write!(f, "IN DATABASE {database_name} ")?;
                }

                match config_value {
                    SetConfigValue::Default => write!(f, "SET {config_name} TO DEFAULT"),
                    SetConfigValue::FromCurrent => write!(f, "SET {config_name} FROM CURRENT"),
                    SetConfigValue::Value(expr) => write!(f, "SET {config_name} TO {expr}"),
                }
            }
            AlterRoleOperation::Reset {
                config_name,
                in_database,
            } => {
                if let Some(database_name) = in_database {
                    write!(f, "IN DATABASE {database_name} ")?;
                }

                match config_name {
                    ResetConfig::ALL => write!(f, "RESET ALL"),
                    ResetConfig::ConfigName(name) => write!(f, "RESET {name}"),
                }
            }
            AlterRoleOperation::SetComment { comment } => {
                write!(f, "SET COMMENT = '{}'", comment.replace('\'', "''"))
            }
            AlterRoleOperation::UnsetComment => write!(f, "UNSET COMMENT"),
        }
    }
}

/// An `ALTER DATABASE ROLE` (`Statement::AlterDatabaseRole`) operation
/// (Snowflake). The new name of a rename may itself be database-qualified,
/// which is why this carries an `ObjectName` rather than reusing
/// `AlterRoleOperation`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterDatabaseRoleOperation {
    /// `RENAME TO <new_name>`
    RenameTo {
        /// The (optionally database-qualified) new role name.
        new_name: ObjectName,
    },
    /// `SET COMMENT = '<text>'`
    SetComment {
        /// The comment text.
        comment: String,
    },
    /// `UNSET COMMENT`
    UnsetComment,
}

impl fmt::Display for AlterDatabaseRoleOperation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterDatabaseRoleOperation::RenameTo { new_name } => {
                write!(f, "RENAME TO {new_name}")
            }
            AlterDatabaseRoleOperation::SetComment { comment } => {
                write!(f, "SET COMMENT = '{}'", comment.replace('\'', "''"))
            }
            AlterDatabaseRoleOperation::UnsetComment => write!(f, "UNSET COMMENT"),
        }
    }
}

/// A `USE` (`Statement::Use`) operation
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum Use {
    /// Switch to the given catalog (e.g. `USE CATALOG ...`).
    Catalog(ObjectName),
    /// Switch to the given schema (e.g. `USE SCHEMA ...`).
    Schema(ObjectName),
    /// Switch to the given database (e.g. `USE DATABASE ...`).
    Database(ObjectName),
    /// Switch to the given warehouse (e.g. `USE WAREHOUSE ...`).
    Warehouse(ObjectName),
    /// Switch to the given role (e.g. `USE ROLE ...`).
    Role(ObjectName),
    /// Use secondary roles specification (e.g. `USE SECONDARY ROLES ...`).
    SecondaryRoles(SecondaryRoles),
    /// Use the specified object (e.g. `USE foo.bar`).
    Object(ObjectName),
    /// Reset to default (e.g. `USE DEFAULT`).
    Default,
}

impl fmt::Display for Use {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("USE ")?;
        match self {
            Use::Catalog(name) => write!(f, "CATALOG {name}"),
            Use::Schema(name) => write!(f, "SCHEMA {name}"),
            Use::Database(name) => write!(f, "DATABASE {name}"),
            Use::Warehouse(name) => write!(f, "WAREHOUSE {name}"),
            Use::Role(name) => write!(f, "ROLE {name}"),
            Use::SecondaryRoles(secondary_roles) => {
                write!(f, "SECONDARY ROLES {secondary_roles}")
            }
            Use::Object(name) => write!(f, "{name}"),
            Use::Default => write!(f, "DEFAULT"),
        }
    }
}

/// Snowflake `SECONDARY ROLES` USE variant
/// See: <https://docs.snowflake.com/en/sql-reference/sql/use-secondary-roles>
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum SecondaryRoles {
    /// Use all secondary roles.
    All,
    /// Use no secondary roles.
    None,
    /// Explicit list of secondary roles.
    List(Vec<Ident>),
}

impl fmt::Display for SecondaryRoles {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SecondaryRoles::All => write!(f, "ALL"),
            SecondaryRoles::None => write!(f, "NONE"),
            SecondaryRoles::List(roles) => write!(f, "{}", display_comma_separated(roles)),
        }
    }
}

/// CREATE ROLE statement
/// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-createrole.html)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct CreateRole {
    /// Whether the statement was spelled `CREATE ROLE` or `CREATE GROUP`.
    pub keyword: RoleKeyword,
    /// Role names to create.
    pub names: Vec<ObjectName>,
    /// Whether `OR REPLACE` was specified.
    pub or_replace: bool,
    /// Whether `OR ALTER` was specified.
    pub or_alter: bool,
    /// Whether `IF NOT EXISTS` was specified.
    pub if_not_exists: bool,
    // Postgres
    /// Whether `LOGIN` was specified.
    pub login: Option<bool>,
    /// Whether `INHERIT` was specified.
    pub inherit: Option<bool>,
    /// Whether `BYPASSRLS` was specified.
    pub bypassrls: Option<bool>,
    /// Optional password for the role.
    pub password: Option<Password>,
    /// Whether `SUPERUSER` was specified.
    pub superuser: Option<bool>,
    /// Whether `CREATEDB` was specified.
    pub create_db: Option<bool>,
    /// Whether `CREATEROLE` was specified.
    pub create_role: Option<bool>,
    /// Whether `REPLICATION` privilege was specified.
    pub replication: Option<bool>,
    /// Optional connection limit expression.
    pub connection_limit: Option<Expr>,
    /// Optional account validity expression.
    pub valid_until: Option<Expr>,
    /// Members of `IN ROLE` clause.
    pub in_role: Vec<Ident>,
    /// Members of `IN GROUP` clause.
    pub in_group: Vec<Ident>,
    /// Roles listed in `ROLE` clause.
    pub role: Vec<Ident>,
    /// Users listed in `USER` clause.
    pub user: Vec<Ident>,
    /// Admin users listed in `ADMIN` clause.
    pub admin: Vec<Ident>,
    // MSSQL
    /// Optional authorization owner.
    pub authorization_owner: Option<ObjectName>,
    // Snowflake
    /// Trailing `WITH TAG (<t> = '<v>' [, ...])` clause; empty when absent.
    pub with_tags: Vec<Tag>,
    /// Snowflake `COMMENT = '<string>'` clause; `None` when absent or NULL.
    pub comment: Option<String>,
    /// Whether the comment was explicitly set to NULL.
    pub comment_is_null: bool,
}

impl fmt::Display for CreateRole {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "CREATE {or_replace}{keyword} {if_not_exists}{names}{superuser}{create_db}{create_role}{inherit}{login}{replication}{bypassrls}",
            keyword = self.keyword,
            or_replace = if self.or_replace { "OR REPLACE " } else if self.or_alter { "OR ALTER " } else { "" },
            if_not_exists = if self.if_not_exists { "IF NOT EXISTS " } else { "" },
            names = display_separated(&self.names, ", "),
            superuser = match self.superuser {
                Some(true) => " SUPERUSER",
                Some(false) => " NOSUPERUSER",
                None => ""
            },
            create_db = match self.create_db {
                Some(true) => " CREATEDB",
                Some(false) => " NOCREATEDB",
                None => ""
            },
            create_role = match self.create_role {
                Some(true) => " CREATEROLE",
                Some(false) => " NOCREATEROLE",
                None => ""
            },
            inherit = match self.inherit {
                Some(true) => " INHERIT",
                Some(false) => " NOINHERIT",
                None => ""
            },
            login = match self.login {
                Some(true) => " LOGIN",
                Some(false) => " NOLOGIN",
                None => ""
            },
            replication = match self.replication {
                Some(true) => " REPLICATION",
                Some(false) => " NOREPLICATION",
                None => ""
            },
            bypassrls = match self.bypassrls {
                Some(true) => " BYPASSRLS",
                Some(false) => " NOBYPASSRLS",
                None => ""
            }
        )?;
        if let Some(limit) = &self.connection_limit {
            write!(f, " CONNECTION LIMIT {limit}")?;
        }
        match &self.password {
            Some(Password::Password(pass)) => write!(f, " PASSWORD {pass}")?,
            Some(Password::NullPassword) => write!(f, " PASSWORD NULL")?,
            None => {}
        };
        if let Some(until) = &self.valid_until {
            write!(f, " VALID UNTIL {until}")?;
        }
        if !self.in_role.is_empty() {
            write!(f, " IN ROLE {}", display_comma_separated(&self.in_role))?;
        }
        if !self.in_group.is_empty() {
            write!(f, " IN GROUP {}", display_comma_separated(&self.in_group))?;
        }
        if !self.role.is_empty() {
            write!(f, " ROLE {}", display_comma_separated(&self.role))?;
        }
        if !self.user.is_empty() {
            write!(f, " USER {}", display_comma_separated(&self.user))?;
        }
        if !self.admin.is_empty() {
            write!(f, " ADMIN {}", display_comma_separated(&self.admin))?;
        }
        if let Some(owner) = &self.authorization_owner {
            write!(f, " AUTHORIZATION {owner}")?;
        }
        if self.comment_is_null {
            write!(f, " COMMENT = NULL")?;
        } else if let Some(comment) = &self.comment {
            write!(f, " COMMENT = '{}'", comment.replace('\'', "''"))?;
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

impl Spanned for CreateRole {
    fn span(&self) -> Span {
        Span::empty()
    }
}

/// GRANT privileges ON objects TO grantees
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct Grant {
    /// Whether this is a direct caller grant.
    pub caller: bool,
    /// Privileges being granted.
    pub privileges: Privileges,
    /// Optional objects the privileges apply to.
    pub objects: Option<GrantObjects>,
    /// The target was `ON ACCOUNT`, not a table named `ACCOUNT`.
    #[cfg_attr(feature = "serde", serde(default))]
    pub on_account: bool,
    /// List of grantees receiving the privileges.
    pub grantees: Vec<Grantee>,
    /// Optional expiry for a Snowflake account-role grant.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
    pub timing: Option<RoleGrantTiming>,
    /// Whether `WITH GRANT OPTION` is present.
    pub with_grant_option: bool,
    /// Optional `AS GRANTOR` identifier.
    pub as_grantor: Option<Ident>,
    /// Optional `GRANTED BY` identifier.
    ///
    /// [BigQuery](https://cloud.google.com/bigquery/docs/reference/standard-sql/dcl-statements)
    pub granted_by: Option<Ident>,
    /// Optional `CURRENT GRANTS` modifier.
    ///
    /// [Snowflake](https://docs.snowflake.com/en/sql-reference/sql/grant-privilege)
    pub current_grants: Option<CurrentGrantsKind>,
}

impl fmt::Display for Grant {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "GRANT ")?;
        if self.caller && matches!(self.privileges, Privileges::Actions(_)) {
            write!(f, "CALLER ")?;
        }
        if self.caller && matches!(self.privileges, Privileges::All { .. }) {
            write!(f, "ALL CALLER PRIVILEGES")?;
        } else {
            write!(f, "{}", self.privileges)?;
        }
        if let Some(ref objects) = self.objects {
            let table_prefix = grant_table_prefix(objects, self.on_account);
            write!(f, " ON {table_prefix}{objects}")?;
        }
        write!(f, " TO {}", display_comma_separated(&self.grantees))?;
        if let Some(timing) = &self.timing {
            match &timing.expiry {
                RoleGrantExpiry::Interval(interval) => {
                    write!(f, " FOR INTERVAL '{}'", escape_single_quote_string(interval))?;
                }
                RoleGrantExpiry::Until(timestamp) => {
                    write!(f, " UNTIL '{}'", escape_single_quote_string(timestamp))?;
                }
            }
            if timing.reset_expiration {
                write!(f, " RESET EXPIRATION")?;
            }
        }
        // Printed in the order the parser reads them, so the output re-parses.
        if self.with_grant_option {
            write!(f, " WITH GRANT OPTION")?;
        }
        if let Some(ref current_grants) = self.current_grants {
            write!(f, " {current_grants}")?;
        }
        if let Some(ref as_grantor) = self.as_grantor {
            write!(f, " AS {as_grantor}")?;
        }
        if let Some(ref granted_by) = self.granted_by {
            write!(f, " GRANTED BY {granted_by}")?;
        }
        Ok(())
    }
}

/// Timing clause of a Snowflake account-role grant.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct RoleGrantTiming {
    /// The duration or absolute expiry.
    pub expiry: RoleGrantExpiry,
    /// Whether to replace the expiry of an existing grant.
    pub reset_expiration: bool,
}

/// Expiry value in a Snowflake timed role grant.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum RoleGrantExpiry {
    /// Relative `FOR INTERVAL` value.
    Interval(String),
    /// Absolute `UNTIL` value.
    Until(String),
}

impl From<Grant> for crate::ast::Statement {
    fn from(v: Grant) -> Self {
        crate::ast::Statement::Grant(v)
    }
}

/// REVOKE privileges ON objects FROM grantees
/// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-revoke.html)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct Revoke {
    /// Whether `GRANT OPTION FOR` is present, withdrawing the right to grant
    /// the privileges rather than the privileges themselves.
    pub grant_option_for: bool,
    /// Whether this is a direct caller revoke.
    pub caller: bool,
    /// Privileges to revoke.
    pub privileges: Privileges,
    /// Optional objects from which to revoke.
    pub objects: Option<GrantObjects>,
    /// Whether the target is `ON ACCOUNT` rather than a table named `ACCOUNT`.
    pub on_account: bool,
    /// Grantees affected by the revoke.
    pub grantees: Vec<Grantee>,
    /// Optional `GRANTED BY` identifier.
    ///
    /// [BigQuery](https://cloud.google.com/bigquery/docs/reference/standard-sql/dcl-statements)
    pub granted_by: Option<Ident>,
    /// Optional `CASCADE`/`RESTRICT` behavior.
    pub cascade: Option<CascadeOption>,
}

impl fmt::Display for Revoke {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "REVOKE ")?;
        if self.grant_option_for {
            write!(f, "GRANT OPTION FOR ")?;
        }
        if self.caller && matches!(self.privileges, Privileges::Actions(_)) {
            write!(f, "CALLER ")?;
        }
        if self.caller && matches!(self.privileges, Privileges::All { .. }) {
            write!(f, "ALL CALLER PRIVILEGES")?;
        } else {
            write!(f, "{}", self.privileges)?;
        }
        if let Some(ref objects) = self.objects {
            let table_prefix = grant_table_prefix(objects, self.on_account);
            write!(f, " ON {table_prefix}{objects}")?;
        }
        write!(f, " FROM {}", display_comma_separated(&self.grantees))?;
        if let Some(ref granted_by) = self.granted_by {
            write!(f, " GRANTED BY {granted_by}")?;
        }
        if let Some(ref cascade) = self.cascade {
            write!(f, " {cascade}")?;
        }
        Ok(())
    }
}

fn grant_table_prefix(objects: &GrantObjects, on_account: bool) -> &'static str {
    if !on_account
        && matches!(objects, GrantObjects::Tables(names) if matches!(names.as_slice(), [name]
            if matches!(name.0.as_slice(), [part] if part.as_ident().is_some_and(|ident|
                ident.quote_style.is_none() && ident.value.eq_ignore_ascii_case("ACCOUNT")))))
    {
        "TABLE "
    } else {
        ""
    }
}

impl From<Revoke> for crate::ast::Statement {
    fn from(v: Revoke) -> Self {
        crate::ast::Statement::Revoke(v)
    }
}

/// `REVOKE [option OPTION FOR] role [, ...] FROM grantee [, ...] [GRANTED BY grantor] [CASCADE | RESTRICT]`
///
/// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-revoke.html)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct RevokeRole {
    /// The option named in `OPTION FOR`, such as `ADMIN`, withdrawn while the membership stays.
    pub option_for: Option<Ident>,
    /// Roles whose membership is revoked.
    pub roles: Vec<Ident>,
    /// Roles losing the membership.
    pub grantees: Vec<Grantee>,
    /// Optional `GRANTED BY` identifier.
    pub granted_by: Option<Ident>,
    /// Optional `CASCADE`/`RESTRICT` behavior.
    pub cascade: Option<CascadeOption>,
}

impl fmt::Display for RevokeRole {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "REVOKE ")?;
        if let Some(option_for) = &self.option_for {
            write!(f, "{option_for} OPTION FOR ")?;
        }
        write!(
            f,
            "{} FROM {}",
            display_comma_separated(&self.roles),
            display_comma_separated(&self.grantees)
        )?;
        if let Some(granted_by) = &self.granted_by {
            write!(f, " GRANTED BY {granted_by}")?;
        }
        if let Some(cascade) = &self.cascade {
            write!(f, " {cascade}")?;
        }
        Ok(())
    }
}

impl From<RevokeRole> for crate::ast::Statement {
    fn from(v: RevokeRole) -> Self {
        crate::ast::Statement::RevokeRole(v)
    }
}

/// `GRANT role [, ...] TO grantee [, ...] [WITH option [, ...]] [GRANTED BY grantor]`
///
/// See [PostgreSQL](https://www.postgresql.org/docs/current/sql-grant.html)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct GrantRole {
    /// Roles whose membership is granted.
    pub roles: Vec<Ident>,
    /// Roles receiving the membership.
    pub grantees: Vec<Grantee>,
    /// Options of the membership, from `WITH`.
    pub options: Vec<RoleGrantOption>,
    /// Optional `GRANTED BY` identifier.
    pub granted_by: Option<Ident>,
}

impl fmt::Display for GrantRole {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "GRANT {} TO {}",
            display_comma_separated(&self.roles),
            display_comma_separated(&self.grantees)
        )?;
        if !self.options.is_empty() {
            write!(f, " WITH {}", display_comma_separated(&self.options))?;
        }
        if let Some(granted_by) = &self.granted_by {
            write!(f, " GRANTED BY {granted_by}")?;
        }
        Ok(())
    }
}

impl From<GrantRole> for crate::ast::Statement {
    fn from(v: GrantRole) -> Self {
        crate::ast::Statement::GrantRole(v)
    }
}

/// An option of a role membership, such as `ADMIN OPTION` or `SET FALSE`.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct RoleGrantOption {
    /// The option name, such as `ADMIN`, `INHERIT` or `SET`.
    pub name: Ident,
    /// The value it is set to.
    pub value: RoleGrantOptionValue,
}

impl fmt::Display for RoleGrantOption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {}", self.name, self.value)
    }
}

/// The value of a [`RoleGrantOption`].
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum RoleGrantOptionValue {
    /// `OPTION`, equivalent to `TRUE`.
    Option,
    /// `TRUE`
    True,
    /// `FALSE`
    False,
}

impl fmt::Display for RoleGrantOptionValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            RoleGrantOptionValue::Option => "OPTION",
            RoleGrantOptionValue::True => "TRUE",
            RoleGrantOptionValue::False => "FALSE",
        })
    }
}

/// The options of [`AlterDefaultPrivileges`], kept in the order written.
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum DefaultPrivilegesOption {
    /// `FOR ROLE <role> [, ...]`.
    ForRole(Vec<Ident>),
    /// `IN SCHEMA <schema> [, ...]`.
    InSchema(Vec<ObjectName>),
}

impl fmt::Display for DefaultPrivilegesOption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DefaultPrivilegesOption::ForRole(roles) => {
                write!(f, "FOR ROLE {}", display_comma_separated(roles))
            }
            DefaultPrivilegesOption::InSchema(schemas) => {
                write!(f, "IN SCHEMA {}", display_comma_separated(schemas))
            }
        }
    }
}

/// `ALTER DEFAULT PRIVILEGES`, which applies to objects created later rather
/// than to existing ones.
///
/// [PostgreSQL](https://www.postgresql.org/docs/current/sql-alterdefaultprivileges.html)
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub struct AlterDefaultPrivileges {
    /// The `FOR ROLE` and `IN SCHEMA` options, in written order.
    pub options: Vec<DefaultPrivilegesOption>,
    /// The abbreviated `GRANT` or `REVOKE` that follows.
    pub operation: AlterDefaultPrivilegesOperation,
}

impl fmt::Display for AlterDefaultPrivileges {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("ALTER DEFAULT PRIVILEGES")?;
        for option in &self.options {
            write!(f, " {option}")?;
        }
        write!(f, " {}", self.operation)
    }
}

impl Spanned for AlterDefaultPrivileges {
    fn span(&self) -> Span {
        let options = self.options.iter().map(|option| match option {
            DefaultPrivilegesOption::ForRole(roles) => {
                Span::union_iter(roles.iter().map(|role| role.span))
            }
            DefaultPrivilegesOption::InSchema(schemas) => {
                Span::union_iter(schemas.iter().map(Spanned::span))
            }
        });
        let grantees = match &self.operation {
            AlterDefaultPrivilegesOperation::Grant { grantees, .. }
            | AlterDefaultPrivilegesOperation::Revoke { grantees, .. } => grantees,
        };
        Span::union_iter(
            options.chain(
                grantees
                    .iter()
                    .filter_map(|grantee| grantee.name.as_ref())
                    .map(|name| match name {
                        GranteeName::ObjectName(name) => name.span(),
                        GranteeName::UserHost { user, host } => user.span.union(&host.span),
                    }),
            ),
        )
    }
}

impl From<AlterDefaultPrivileges> for crate::ast::Statement {
    fn from(v: AlterDefaultPrivileges) -> Self {
        crate::ast::Statement::AlterDefaultPrivileges(v)
    }
}

/// The abbreviated `GRANT` or `REVOKE` of an [`AlterDefaultPrivileges`], naming
/// an object type rather than named objects and so unable to reuse [`Grant`].
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum AlterDefaultPrivilegesOperation {
    /// `GRANT <privileges> ON <object_type> TO <grantees> [WITH GRANT OPTION]`
    Grant {
        /// The privileges being granted.
        privileges: Privileges,
        /// The kind of future object the privileges apply to.
        object_type: DefaultPrivilegesObjectType,
        /// The roles receiving the privileges.
        grantees: Vec<Grantee>,
        /// Whether `WITH GRANT OPTION` is present.
        with_grant_option: bool,
    },
    /// `REVOKE [GRANT OPTION FOR] <privileges> ON <object_type> FROM <grantees> [CASCADE | RESTRICT]`
    Revoke {
        /// Whether `GRANT OPTION FOR` is present.
        grant_option_for: bool,
        /// The privileges being revoked.
        privileges: Privileges,
        /// The kind of future object the privileges apply to.
        object_type: DefaultPrivilegesObjectType,
        /// The roles losing the privileges.
        grantees: Vec<Grantee>,
        /// Optional `CASCADE`/`RESTRICT` behaviour.
        cascade: Option<CascadeOption>,
    },
}

impl fmt::Display for AlterDefaultPrivilegesOperation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AlterDefaultPrivilegesOperation::Grant {
                privileges,
                object_type,
                grantees,
                with_grant_option,
            } => {
                write!(
                    f,
                    "GRANT {privileges} ON {object_type} TO {}",
                    display_comma_separated(grantees)
                )?;
                if *with_grant_option {
                    f.write_str(" WITH GRANT OPTION")?;
                }
            }
            AlterDefaultPrivilegesOperation::Revoke {
                grant_option_for,
                privileges,
                object_type,
                grantees,
                cascade,
            } => {
                f.write_str("REVOKE ")?;
                if *grant_option_for {
                    f.write_str("GRANT OPTION FOR ")?;
                }
                write!(
                    f,
                    "{privileges} ON {object_type} FROM {}",
                    display_comma_separated(grantees)
                )?;
                if let Some(cascade) = cascade {
                    write!(f, " {cascade}")?;
                }
            }
        }
        Ok(())
    }
}

/// The kind of future object an [`AlterDefaultPrivileges`] applies to.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "visitor", derive(Visit, VisitMut))]
pub enum DefaultPrivilegesObjectType {
    /// `TABLES`, which also covers views and foreign tables.
    Tables,
    /// `SEQUENCES`
    Sequences,
    /// `FUNCTIONS`
    Functions,
    /// `ROUTINES`, a synonym of `FUNCTIONS`.
    Routines,
    /// `TYPES`
    Types,
    /// `SCHEMAS`
    Schemas,
    /// `LARGE OBJECTS`
    LargeObjects,
}

impl fmt::Display for DefaultPrivilegesObjectType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            DefaultPrivilegesObjectType::Tables => "TABLES",
            DefaultPrivilegesObjectType::Sequences => "SEQUENCES",
            DefaultPrivilegesObjectType::Functions => "FUNCTIONS",
            DefaultPrivilegesObjectType::Routines => "ROUTINES",
            DefaultPrivilegesObjectType::Types => "TYPES",
            DefaultPrivilegesObjectType::Schemas => "SCHEMAS",
            DefaultPrivilegesObjectType::LargeObjects => "LARGE OBJECTS",
        })
    }
}
