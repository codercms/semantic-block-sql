use pg_query::protobuf::{OnCommitAction, RawStmt, Token};

use super::tokens::SqlToken;
use super::{FormatDiagnostic, SourceRange};

/// Exact top-level SELECT capabilities proven by PostgreSQL AST validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SelectSpec {
    pub has_with: bool,
    pub has_into: bool,
    pub set_operations: usize,
    pub named_windows: usize,
    pub has_order_by: bool,
    pub has_limit_offset: bool,
    pub has_limit_count: bool,
    pub locking_clauses: usize,
    pub from: RelationListSpec,
    pub target_aliases: Vec<Option<String>>,
    pub window_names: Vec<String>,
}

/// Parser-proven ownership for one lexical SELECT query.
///
/// `statement_index` scopes ownership to the top-level parser statement.
/// `anchor` is the byte location of the first target expression when the AST
/// exposes one. Empty target lists have no anchor; layout preserves their AST
/// cardinality and binds them only within that owning statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct QuerySpec {
    pub statement_index: usize,
    pub anchor: Option<usize>,
    pub select: SelectSpec,
}

/// An explicit call name located by the PostgreSQL AST. SQL-standard special
/// expression syntax retains its separate grammar-owned rendering path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum FunctionCallSpec {
    Named {
        location: usize,
        name: Vec<String>,
        arguments: FunctionArgumentSpec,
    },
    OperatorEscape {
        location: usize,
        keyword: Token,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FunctionArgumentSpec {
    Ordinary,
    KeyValuePairs { pairs: usize, order_items: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ArrayListSpec {
    pub location: usize,
    pub elements: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct InListSpec {
    pub location: usize,
    pub elements: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RowListSpec {
    pub location: usize,
    pub elements: usize,
}

/// Top-level VALUES capabilities proven by PostgreSQL AST validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ValuesSpec {
    pub rows: usize,
    pub order_items: usize,
    pub has_limit_count: bool,
    pub has_limit_offset: bool,
}

/// One parser-owned VALUES derived relation, scoped to its top-level statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ValuesRelationSpec {
    pub statement_index: usize,
    /// Byte location of an expression in the first row of this RangeSubselect.
    pub anchor: usize,
    pub values: ValuesSpec,
}

/// INSERT source shape accepted by the validator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum InsertSourceSpec {
    DefaultValues,
    Values { rows: usize },
    Query { set_operations: usize },
}

/// PostgreSQL OVERRIDING mode accepted by INSERT or MERGE INSERT.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum OverrideSpec {
    None,
    User,
    System,
}

/// ON CONFLICT action shape accepted by the validator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ConflictActionSpec {
    Nothing,
    Update { assignments: usize, has_where: bool },
}

/// ON CONFLICT ownership capabilities proven by AST validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ConflictSpec {
    pub has_target: bool,
    pub has_target_where: bool,
    pub action: ConflictActionSpec,
}

/// Exact top-level INSERT capabilities proven by PostgreSQL AST validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct InsertSpec {
    pub has_with: bool,
    pub target_columns: usize,
    pub overriding: OverrideSpec,
    pub source: InsertSourceSpec,
    pub conflict: Option<ConflictSpec>,
    pub returning_items: usize,
    pub target_alias: Option<String>,
    pub returning_aliases: Vec<Option<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct AliasSpec {
    pub name: String,
    pub columns: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum RelationIdentifierSpec {
    Name(String),
    Alias(AliasSpec),
    ColumnDefinitions(Vec<String>),
}

/// One top-level relation-source item accepted in FROM, USING, or MERGE USING.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RelationItemSpec {
    Relation,
    Subquery,
    Values,
    Function,
    RowsFrom,
    TableSample,
    Join,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum RelationJoinTypeSpec {
    Inner,
    Left,
    Right,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum RelationJoinConstraintSpec {
    On,
    Using { columns: usize },
    Natural,
    Cross,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct RelationJoinSpec {
    pub kind: RelationJoinTypeSpec,
    pub constraint: RelationJoinConstraintSpec,
}

/// Exact relation-list capabilities proven by PostgreSQL AST validation.
///
/// Top-level item kinds preserve authored order. Join specifications preserve
/// recursive source order plus the exact join type and constraint mode, so a
/// token binder cannot satisfy the contract with only aggregate counters.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct RelationListSpec {
    pub items: Vec<RelationItemSpec>,
    pub joins: Vec<RelationJoinSpec>,
    pub identifiers: Vec<RelationIdentifierSpec>,
}

/// Exact top-level UPDATE capabilities proven by PostgreSQL AST validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct UpdateSpec {
    pub has_with: bool,
    pub assignments: usize,
    pub from: RelationListSpec,
    pub has_where: bool,
    pub returning_items: usize,
    pub target_alias: Option<String>,
    pub returning_aliases: Vec<Option<String>>,
}

/// Exact top-level DELETE capabilities proven by PostgreSQL AST validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DeleteSpec {
    pub has_with: bool,
    pub using: RelationListSpec,
    pub has_where: bool,
    pub returning_items: usize,
    pub target_alias: Option<String>,
    pub returning_aliases: Vec<Option<String>>,
}

/// MERGE branch action shape accepted by the validator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MergeActionSpec {
    Delete,
    Nothing,
    Update {
        assignments: usize,
    },
    Insert {
        target_columns: usize,
        values: usize,
        overriding: OverrideSpec,
    },
}

/// Exact MERGE branch capabilities proven by PostgreSQL AST validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct MergeBranchSpec {
    pub has_condition: bool,
    pub action: MergeActionSpec,
}

/// Exact top-level MERGE capabilities proven by PostgreSQL AST validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct MergeSpec {
    pub has_with: bool,
    pub source: RelationListSpec,
    pub branches: Vec<MergeBranchSpec>,
    pub returning_items: usize,
    pub target_alias: Option<String>,
    pub returning_aliases: Vec<Option<String>>,
}

/// CREATE VIEW check-option mode accepted by the validator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ViewCheckSpec {
    None,
    Local,
    Cascaded,
}

/// Exact CREATE VIEW capabilities proven by PostgreSQL AST validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ViewSpec {
    pub replace: bool,
    pub aliases: usize,
    pub options: usize,
    pub check: ViewCheckSpec,
    pub query: SelectSpec,
    pub ctes: Vec<CteStatementSpec>,
}

/// Exact CREATE MATERIALIZED VIEW capabilities proven by PostgreSQL AST
/// validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct MaterializedViewSpec {
    pub if_not_exists: bool,
    pub on_commit: OnCommitAction,
    pub aliases: usize,
    pub options: usize,
    pub has_access_method: bool,
    pub has_tablespace: bool,
    pub skip_data: bool,
    pub query: SelectSpec,
    pub ctes: Vec<CteStatementSpec>,
}

/// CREATE TABLE element kind used to preserve the authored order while still
/// enforcing the column/constraint boundary in layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CreateTableElementSpec {
    Column {
        check_constraints: usize,
        identity: Option<IdentitySpec>,
    },
    Constraint {
        is_check: bool,
    },
}

impl CreateTableElementSpec {
    pub fn is_column(self) -> bool {
        matches!(self, Self::Column { .. })
    }

    pub fn check_constraints(self) -> usize {
        match self {
            Self::Column {
                check_constraints, ..
            } => check_constraints,
            Self::Constraint { is_check } => usize::from(is_check),
        }
    }

    pub fn identity(self) -> Option<IdentitySpec> {
        match self {
            Self::Column { identity, .. } => identity,
            Self::Constraint { .. } => None,
        }
    }
}

/// Source anchor and components of an AST-proven qualified name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct QualifiedNameSpec {
    pub location: usize,
    pub names: Vec<String>,
}

/// Exact CREATE TABLE capabilities proven by PostgreSQL AST validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CreateTableSpec {
    pub if_not_exists: bool,
    pub header_names: Vec<QualifiedNameSpec>,
    pub elements: Vec<CreateTableElementSpec>,
    pub inheritance_relations: usize,
    pub has_partition_spec: bool,
    pub has_partition_bound: bool,
    pub typed_table: bool,
    pub options: usize,
    pub has_on_commit: bool,
    pub tablespace: Option<String>,
    pub access_method: Option<String>,
}

/// Exact CREATE INDEX capabilities proven by PostgreSQL AST validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct CreateIndexSpec {
    pub unique: bool,
    pub concurrent: bool,
    pub if_not_exists: bool,
    pub key_items: usize,
    pub include_items: usize,
    pub options: usize,
    pub has_tablespace: bool,
    pub has_where: bool,
}

/// Coarse ALTER TABLE action groups used only for stable blank-line grouping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AlterTableActionGroup {
    Add,
    Alter,
    Drop,
    Set,
    Other,
}

/// Exact ALTER TABLE capabilities proven by PostgreSQL AST validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct AlterTableActionSpec {
    pub group: AlterTableActionGroup,
    pub target_name: Option<String>,
    pub target_prefix: &'static [Token],
    pub grammar_keywords: &'static [Token],
    // SET STORAGE modes are scanner identifiers rather than keyword tokens.
    pub trailing_keyword: bool,
    pub relation_options: Option<usize>,
    pub check_constraints: usize,
    pub foreign_key: Option<ForeignKeySpec>,
    pub identity: Option<IdentitySpec>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ForeignKeySpec {
    pub keys: usize,
    pub referenced_keys: usize,
    pub update_action: ForeignKeyAction,
    pub delete_action: ForeignKeyAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ForeignKeyAction {
    NoAction,
    Restrict,
    Cascade,
    SetNull,
    SetDefault,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SequenceOptionKind {
    As,
    Increment,
    MinValue,
    MaxValue,
    Start,
    Cache,
    Cycle,
    OwnedBy,
    SequenceName,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SequenceSpec {
    pub options: [Option<(SequenceOptionKind, usize)>; 9],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct IdentitySpec {
    pub location: usize,
    pub sequence: SequenceSpec,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TriggerSpec {
    pub timing: TriggerTiming,
    pub old_table: bool,
    pub new_table: bool,
    pub columns: usize,
    pub has_when: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TriggerTiming {
    Before,
    After,
    InsteadOf,
}

/// Exact ALTER TABLE capabilities proven by PostgreSQL AST validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct AlterTableSpec {
    pub if_exists: bool,
    pub relation: QualifiedNameSpec,
    pub actions: Vec<AlterTableActionSpec>,
}

/// Parser-proven aggregate input signature; star is not an empty argument list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AggregateSignatureSpec {
    Star,
    Parameters { count: usize },
}

/// PostgreSQL table-lock modes, validated against the AST.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TableLockMode {
    AccessShare,
    RowShare,
    RowExclusive,
    ShareUpdateExclusive,
    Share,
    ShareRowExclusive,
    Exclusive,
    AccessExclusive,
}

impl TableLockMode {
    pub fn tokens(self) -> &'static [Token] {
        match self {
            Self::AccessShare => &[Token::Access, Token::Share],
            Self::RowShare => &[Token::Row, Token::Share],
            Self::RowExclusive => &[Token::Row, Token::Exclusive],
            Self::ShareUpdateExclusive => &[Token::Share, Token::Update, Token::Exclusive],
            Self::Share => &[Token::Share],
            Self::ShareRowExclusive => &[Token::Share, Token::Row, Token::Exclusive],
            Self::Exclusive => &[Token::Exclusive],
            Self::AccessExclusive => &[Token::Access, Token::Exclusive],
        }
    }
}

/// Reviewed top-level migration/utility statement family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PublicationTableAction {
    Add,
    Drop,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum UtilityStatementKind {
    Begin,
    Commit,
    Rollback,
    Lock {
        relations: usize,
        mode: TableLockMode,
        nowait: bool,
    },
    Drop,
    Truncate,
    Grant,
    Revoke,
    GrantRole,
    RevokeRole,
    Comment,
    CreateEnum,
    CreateCompositeType {
        fields: usize,
    },
    CreateAggregate {
        signature: AggregateSignatureSpec,
        options: usize,
    },
    Set,
    AttachIndexPartition,
    CreateDomain,
    CreateSequence(SequenceSpec),
    CreateTrigger(TriggerSpec),
    CreatePolicy,
    Copy,
    Call,
    Explain,
    Vacuum,
    Analyze,
    RefreshMaterializedView,
    Listen,
    Notify,
    CreateExtension,
    AlterType,
    AlterDomain,
    AlterPolicy,
    CreateRule,
    CreateStatistics,
    CreateCollation,
    CreateCast,
    CreateSchema,
    AlterSequence,
    AlterPublicationTables {
        action: PublicationTableAction,
        columns: Vec<Vec<String>>,
    },
    RenameObject,
}

impl UtilityStatementKind {
    pub fn expected_token(&self) -> Token {
        match self {
            Self::Begin => Token::BeginP,
            Self::Commit => Token::Commit,
            Self::Rollback => Token::Rollback,
            Self::Lock { .. } => Token::LockP,
            Self::Drop => Token::Drop,
            Self::Truncate => Token::Truncate,
            Self::Grant | Self::GrantRole => Token::Grant,
            Self::Revoke | Self::RevokeRole => Token::Revoke,
            Self::Comment => Token::Comment,
            Self::Set => Token::Set,
            Self::Copy => Token::Copy,
            Self::Call => Token::Call,
            Self::Explain => Token::Explain,
            Self::Vacuum => Token::Vacuum,
            Self::Analyze => Token::Analyze,
            Self::RefreshMaterializedView => Token::Refresh,
            Self::Listen => Token::Listen,
            Self::Notify => Token::Notify,
            Self::AttachIndexPartition
            | Self::AlterType
            | Self::AlterDomain
            | Self::AlterPolicy
            | Self::AlterSequence
            | Self::AlterPublicationTables { .. }
            | Self::RenameObject => Token::Alter,
            Self::CreateEnum
            | Self::CreateCompositeType { .. }
            | Self::CreateAggregate { .. }
            | Self::CreateDomain
            | Self::CreateSequence(_)
            | Self::CreateTrigger(_)
            | Self::CreatePolicy
            | Self::CreateExtension
            | Self::CreateRule
            | Self::CreateStatistics
            | Self::CreateCollation
            | Self::CreateCast
            | Self::CreateSchema => Token::Create,
        }
    }

    pub fn family_name(&self) -> &'static str {
        match self {
            Self::Begin => "BEGIN",
            Self::Commit => "COMMIT",
            Self::Rollback => "ROLLBACK",
            Self::Lock { .. } => "LOCK TABLE",
            Self::Drop => "DROP",
            Self::Truncate => "TRUNCATE",
            Self::Grant => "GRANT",
            Self::Revoke => "REVOKE",
            Self::GrantRole => "GRANT ROLE",
            Self::RevokeRole => "REVOKE ROLE",
            Self::Comment => "COMMENT ON",
            Self::CreateEnum => "CREATE TYPE AS ENUM",
            Self::CreateCompositeType { .. } => "CREATE TYPE AS",
            Self::CreateAggregate { .. } => "CREATE AGGREGATE",
            Self::Set => "SET",
            Self::AttachIndexPartition => "ALTER INDEX ATTACH PARTITION",
            Self::CreateDomain => "CREATE DOMAIN",
            Self::CreateSequence(_) => "CREATE SEQUENCE",
            Self::CreateTrigger(_) => "CREATE TRIGGER",
            Self::CreatePolicy => "CREATE POLICY",
            Self::Copy => "COPY",
            Self::Call => "CALL",
            Self::Explain => "EXPLAIN",
            Self::Vacuum => "VACUUM",
            Self::Analyze => "ANALYZE",
            Self::RefreshMaterializedView => "REFRESH MATERIALIZED VIEW",
            Self::Listen => "LISTEN",
            Self::Notify => "NOTIFY",
            Self::CreateExtension => "CREATE EXTENSION",
            Self::AlterType => "ALTER TYPE",
            Self::AlterDomain => "ALTER DOMAIN",
            Self::AlterPolicy => "ALTER POLICY",
            Self::CreateRule => "CREATE RULE",
            Self::CreateStatistics => "CREATE STATISTICS",
            Self::CreateCollation => "CREATE COLLATION",
            Self::CreateCast => "CREATE CAST",
            Self::CreateSchema => "CREATE SCHEMA",
            Self::AlterSequence => "ALTER SEQUENCE",
            Self::AlterPublicationTables { .. } => "ALTER PUBLICATION",
            Self::RenameObject => "ALTER ... RENAME",
        }
    }
}

/// Exact statement shape accepted by the PostgreSQL AST support gate.
///
/// This is deliberately a closed sum type. Adding a statement family requires
/// an explicit validation branch and an explicit layout dispatcher. Adding a
/// syntax variant to an existing family requires extending its capability
/// record, which makes the token binder verify the same shape that validation
/// accepted rather than rediscovering support implicitly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum StatementSpec {
    Select(SelectSpec),
    Values(ValuesSpec),
    Insert(InsertSpec),
    Update(UpdateSpec),
    Delete(DeleteSpec),
    Merge(MergeSpec),
    View(ViewSpec),
    MaterializedView(MaterializedViewSpec),
    CreateTableAs(MaterializedViewSpec),
    CreateTable(CreateTableSpec),
    CreateIndex(CreateIndexSpec),
    AlterTable(AlterTableSpec),
    Utility(UtilityStatementKind),
}

impl StatementSpec {
    pub fn expected_token(&self) -> Token {
        match self {
            Self::Select(_) => Token::Select,
            Self::Values(_) => Token::Values,
            Self::Insert(_) => Token::Insert,
            Self::Update(_) => Token::Update,
            Self::Delete(_) => Token::DeleteP,
            Self::Merge(_) => Token::Merge,
            Self::View(_)
            | Self::MaterializedView(_)
            | Self::CreateTableAs(_)
            | Self::CreateTable(_)
            | Self::CreateIndex(_) => Token::Create,
            Self::AlterTable(_) => Token::Alter,
            Self::Utility(kind) => kind.expected_token(),
        }
    }

    pub fn family_name(&self) -> &'static str {
        match self {
            Self::Select(_) => "SELECT",
            Self::Values(_) => "VALUES",
            Self::Insert(_) => "INSERT",
            Self::Update(_) => "UPDATE",
            Self::Delete(_) => "DELETE",
            Self::Merge(_) => "MERGE",
            Self::View(_) => "CREATE VIEW",
            Self::MaterializedView(_) => "CREATE MATERIALIZED VIEW",
            Self::CreateTableAs(_) => "CREATE TABLE AS",
            Self::CreateTable(_) => "CREATE TABLE",
            Self::CreateIndex(_) => "CREATE INDEX",
            Self::AlterTable(_) => "ALTER TABLE",
            Self::Utility(kind) => kind.family_name(),
        }
    }

    pub fn has_with(&self) -> bool {
        match self {
            Self::Select(spec) => spec.has_with,
            Self::Values(_) => false,
            Self::Insert(spec) => spec.has_with,
            Self::Update(spec) => spec.has_with,
            Self::Delete(spec) => spec.has_with,
            Self::Merge(spec) => spec.has_with,
            Self::View(_)
            | Self::MaterializedView(_)
            | Self::CreateTableAs(_)
            | Self::CreateTable(_)
            | Self::CreateIndex(_)
            | Self::AlterTable(_)
            | Self::Utility(_) => false,
        }
    }
}

/// UTF-8 byte range owned by one top-level PostgreSQL statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SourceStatement {
    pub spec: StatementSpec,
    pub ctes: Vec<CteStatementSpec>,
    pub range: SourceRange,
}

/// AST-validated statement body owned by one common table expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CteStatementSpec {
    pub name: String,
    pub columns: Vec<String>,
    pub spec: StatementSpec,
    pub ctes: Vec<CteStatementSpec>,
}

/// AST-validated top-level ownership model shared by validation and layout.
#[derive(Debug, Default)]
pub(super) struct SupportedDocument {
    statements: Vec<SourceStatement>,
    queries: Vec<QuerySpec>,
    values_relations: Vec<ValuesRelationSpec>,
    function_calls: Vec<FunctionCallSpec>,
    arrays: Vec<ArrayListSpec>,
    in_lists: Vec<InListSpec>,
    row_lists: Vec<RowListSpec>,
    ast_identifiers: Vec<usize>,
    ast_keywords: Vec<usize>,
}

impl SupportedDocument {
    #[cfg(test)]
    pub fn new(statements: Vec<SourceStatement>) -> Self {
        Self {
            statements,
            queries: Vec::new(),
            values_relations: Vec::new(),
            function_calls: Vec::new(),
            arrays: Vec::new(),
            in_lists: Vec::new(),
            row_lists: Vec::new(),
            ast_identifiers: Vec::new(),
            ast_keywords: Vec::new(),
        }
    }

    pub fn with_queries(
        statements: Vec<SourceStatement>,
        queries: Vec<QuerySpec>,
        values_relations: Vec<ValuesRelationSpec>,
        function_calls: Vec<FunctionCallSpec>,
        arrays: Vec<ArrayListSpec>,
        in_lists: Vec<InListSpec>,
        ast_identifiers: Vec<usize>,
    ) -> Self {
        Self {
            statements,
            queries,
            values_relations,
            function_calls,
            arrays,
            in_lists,
            row_lists: Vec::new(),
            ast_identifiers,
            ast_keywords: Vec::new(),
        }
    }

    pub fn statements(&self) -> &[SourceStatement] {
        &self.statements
    }

    pub fn values_relations(&self) -> &[ValuesRelationSpec] {
        &self.values_relations
    }

    pub fn queries(&self) -> &[QuerySpec] {
        &self.queries
    }

    pub fn function_calls(&self) -> &[FunctionCallSpec] {
        &self.function_calls
    }

    pub fn arrays(&self) -> &[ArrayListSpec] {
        &self.arrays
    }

    pub fn in_lists(&self) -> &[InListSpec] {
        &self.in_lists
    }

    pub fn row_lists(&self) -> &[RowListSpec] {
        &self.row_lists
    }

    pub fn with_row_lists(mut self, row_lists: Vec<RowListSpec>) -> Self {
        self.row_lists = row_lists;
        self
    }

    pub fn ast_identifiers(&self) -> &[usize] {
        &self.ast_identifiers
    }

    pub fn with_ast_keywords(mut self, keywords: Vec<usize>) -> Self {
        self.ast_keywords = keywords;
        self
    }

    pub fn ast_keywords(&self) -> &[usize] {
        &self.ast_keywords
    }
}

/// Half-open token range `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TokenRange {
    pub start: usize,
    pub end: usize,
}

impl TokenRange {
    pub fn new(start: usize, end: usize) -> Result<Self, FormatDiagnostic> {
        if start >= end {
            return Err(FormatDiagnostic::Ownership(format!(
                "invalid empty token range {start}..{end}"
            )));
        }
        Ok(Self { start, end })
    }
}

/// Token-indexed form of [`SourceStatement`].
///
/// `range` is always half-open and excludes a terminal semicolon. The optional
/// semicolon is stored separately, so callers cannot accidentally interpret one
/// field as inclusive in one statement and exclusive in another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct StatementTokens {
    pub spec: StatementSpec,
    pub ctes: Vec<CteStatementSpec>,
    pub range: TokenRange,
    pub semicolon: Option<usize>,
    pub base_depth: usize,
}

pub(super) fn source_statement(
    source: &str,
    raw: &RawStmt,
    spec: StatementSpec,
    ctes: Vec<CteStatementSpec>,
) -> SourceStatement {
    let start = usize::try_from(raw.stmt_location)
        .unwrap_or(0)
        .min(source.len());
    let length = usize::try_from(raw.stmt_len).unwrap_or(0);
    let mut end = if length == 0 {
        source.len()
    } else {
        start.saturating_add(length).min(source.len())
    };
    if source.as_bytes().get(end) == Some(&b';') {
        end += 1;
    }
    SourceStatement {
        spec,
        ctes,
        range: SourceRange::new(start, end),
    }
}

pub(super) fn bind_token_statements(
    document: &SupportedDocument,
    tokens: &[SqlToken<'_>],
    depths: &[usize],
) -> Result<Vec<StatementTokens>, FormatDiagnostic> {
    let mut result = Vec::with_capacity(document.statements().len());

    for statement in document.statements() {
        let start = tokens
            .iter()
            .position(|token| {
                token.start >= statement.range.start && token.start < statement.range.end
            })
            .ok_or_else(|| {
                FormatDiagnostic::Ownership(format!(
                    "{} statement at bytes {}..{} has no source token",
                    statement.spec.family_name(),
                    statement.range.start,
                    statement.range.end
                ))
            })?;
        let source_end = tokens
            .iter()
            .position(|token| token.start >= statement.range.end)
            .unwrap_or(tokens.len());
        if source_end <= start {
            return Err(FormatDiagnostic::Ownership(format!(
                "{} statement at bytes {}..{} has an empty token span",
                statement.spec.family_name(),
                statement.range.start,
                statement.range.end
            )));
        }

        let semicolon = (tokens[source_end - 1].kind == Token::Ascii59).then_some(source_end - 1);
        let end = semicolon.unwrap_or(source_end);
        let range = TokenRange::new(start, end)?;
        let base_depth = depths[start];
        result.push(StatementTokens {
            spec: statement.spec.clone(),
            ctes: statement.ctes.clone(),
            range,
            semicolon,
            base_depth,
        });
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formatter::tokens::tokenize;

    #[test]
    fn binds_multiple_statements_with_half_open_ranges_and_separate_semicolons() {
        let source = "select 1;\nupdate public.items set value = 2;";
        let tokens = tokenize(source).expect("scan succeeds");
        let mut depth = 0usize;
        let depths = tokens
            .iter()
            .map(|token| {
                let current = depth;
                match token.kind {
                    Token::Ascii40 | Token::Ascii91 => depth += 1,
                    Token::Ascii41 | Token::Ascii93 => depth = depth.saturating_sub(1),
                    _ => {}
                }
                current
            })
            .collect::<Vec<_>>();
        let document = SupportedDocument::new(vec![
            SourceStatement {
                spec: StatementSpec::Select(SelectSpec {
                    has_with: false,
                    has_into: false,
                    set_operations: 0,
                    named_windows: 0,
                    has_order_by: false,
                    has_limit_offset: false,
                    has_limit_count: false,
                    locking_clauses: 0,
                    from: RelationListSpec::default(),
                    target_aliases: Vec::new(),
                    window_names: Vec::new(),
                }),
                ctes: Vec::new(),
                range: SourceRange::new(0, 9),
            },
            SourceStatement {
                spec: StatementSpec::Update(UpdateSpec {
                    has_with: false,
                    assignments: 1,
                    from: RelationListSpec::default(),
                    has_where: false,
                    returning_items: 0,
                    target_alias: None,
                    returning_aliases: Vec::new(),
                }),
                ctes: Vec::new(),
                range: SourceRange::new(10, source.len()),
            },
        ]);

        let bound = bind_token_statements(&document, &tokens, &depths).expect("bind succeeds");
        assert_eq!(bound.len(), 2);
        assert_eq!(tokens[bound[0].range.start].kind, Token::Select);
        assert_eq!(tokens[bound[0].range.end].kind, Token::Ascii59);
        assert_eq!(bound[0].semicolon, Some(bound[0].range.end));
        assert_eq!(tokens[bound[1].range.start].kind, Token::Update);
        assert_eq!(tokens[bound[1].range.end].kind, Token::Ascii59);
        assert_eq!(bound[1].semicolon, Some(bound[1].range.end));
    }

    #[test]
    fn no_semicolon_keeps_the_statement_range_half_open() {
        let source = "SELECT 1";
        let tokens = tokenize(source).expect("scan succeeds");
        let document = SupportedDocument::new(vec![SourceStatement {
            spec: StatementSpec::Select(SelectSpec {
                has_with: false,
                has_into: false,
                set_operations: 0,
                named_windows: 0,
                has_order_by: false,
                has_limit_offset: false,
                has_limit_count: false,
                locking_clauses: 0,
                from: RelationListSpec::default(),
                target_aliases: Vec::new(),
                window_names: Vec::new(),
            }),
            ctes: Vec::new(),
            range: SourceRange::new(0, source.len()),
        }]);
        let depths = vec![0; tokens.len()];

        let bound = bind_token_statements(&document, &tokens, &depths).expect("bind succeeds");
        assert_eq!(bound[0].range.end, tokens.len());
        assert_eq!(bound[0].semicolon, None);
    }
}
