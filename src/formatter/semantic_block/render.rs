use pg_query::protobuf::{KeywordKind, Token};

use super::*;
use crate::formatter::tokens::{
    TokenRole, next_non_comment, normalize_comment_trailing_whitespace, previous_non_comment,
};

pub(in crate::formatter) fn render_token(
    tokens: &[SqlToken<'_>],
    index: usize,
    options: &FormatOptions,
) -> String {
    let token = &tokens[index];
    let previous = index.checked_sub(1).map(|previous| &tokens[previous]);
    let next = tokens.get(index + 1);

    if options.pgx_named_args
        && previous.is_some_and(|previous| is_adjacent_pgx_name(previous, token))
    {
        return token.text.to_owned();
    }

    if token.is_comment() {
        return normalize_comment_trailing_whitespace(token.text).into_owned();
    }

    if is_on_conflict_excluded(tokens, index)
        || is_overriding_value_keyword(tokens, index)
        || is_domain_value_keyword(tokens, index)
        || is_enum_value_keyword(tokens, index)
        || is_merge_match_side_keyword(tokens, index)
        || is_with_ordinality_keyword(tokens, index)
        || is_partition_strategy_keyword(tokens, index)
        || is_transaction_control_keyword(tokens, index)
        || is_with_data_keyword(tokens, index)
        || is_type_declaration_keyword(tokens, index)
    {
        return token.text.to_uppercase();
    }

    if token.role == TokenRole::Identifier {
        return token.text.to_owned();
    }
    if token.role == TokenRole::GrammarKeyword {
        return token.text.to_uppercase();
    }
    if token.role == TokenRole::FunctionName {
        return if token.text.starts_with('"') {
            token.text.to_owned()
        } else if is_uppercase_builtin(token.text) {
            token.text.to_uppercase()
        } else {
            token.text.to_lowercase()
        };
    }

    if token.kind == Token::NotEquals {
        return match options.not_equal_policy {
            NotEqualPolicy::Preserve => token.text.to_owned(),
            NotEqualPolicy::PreferBang => "!=".into(),
        };
    }
    if is_at_time_zone_keyword(tokens, index) || is_contextual_grammar_keyword(tokens, index) {
        return token.text.to_uppercase();
    }
    if token.kind == Token::Interval {
        return if next.is_some_and(|next| is_string_literal(next.kind)) {
            token.text.to_uppercase()
        } else {
            token.text.to_lowercase()
        };
    }
    if is_function_call_name(tokens, index) {
        return if is_uppercase_builtin(token.text) {
            token.text.to_uppercase()
        } else {
            token.text.to_lowercase()
        };
    }
    if token.kind == Token::Ident
        && !token.text.starts_with('"')
        && is_cast_type_identifier(tokens, index)
    {
        return token.text.to_lowercase();
    }
    if is_type_keyword(token.kind) || is_contextual_type_keyword(tokens, index) {
        return token.text.to_lowercase();
    }
    if (token.keyword_kind == KeywordKind::ReservedKeyword || is_keyword_like(token.kind))
        && previous.is_none_or(|previous| previous.kind != Token::Ascii46)
        && next.is_none_or(|next| next.kind != Token::Ascii46)
    {
        return token.text.to_uppercase();
    }
    token.text.to_owned()
}

pub(in crate::formatter) fn is_function_call_name(tokens: &[SqlToken<'_>], index: usize) -> bool {
    !tokens[index].text.starts_with('"') && is_function_call_syntax(tokens, index)
}

pub(in crate::formatter) fn is_function_call_syntax(tokens: &[SqlToken<'_>], index: usize) -> bool {
    next_non_comment(tokens, index).is_some_and(|next| tokens[next].kind == Token::Ascii40)
        && !(tokens[index].role == TokenRole::Identifier
            && previous_non_comment(tokens, index)
                .is_some_and(|previous| tokens[previous].kind == Token::Using))
        && (tokens[index].role == TokenRole::FunctionName
            || matches!(
                tokens[index].kind,
                Token::Ident
                    | Token::Coalesce
                    | Token::Extract
                    | Token::Format
                    | Token::Greatest
                    | Token::JsonArray
                    | Token::JsonArrayagg
                    | Token::JsonExists
                    | Token::JsonObject
                    | Token::JsonObjectagg
                    | Token::JsonQuery
                    | Token::JsonScalar
                    | Token::JsonSerialize
                    | Token::JsonTable
                    | Token::JsonValue
                    | Token::Least
                    | Token::MergeAction
                    | Token::Normalize
                    | Token::Nullif
                    | Token::Overlay
                    | Token::Position
                    | Token::Substring
                    | Token::Trim
                    | Token::Xmlattributes
                    | Token::Xmlconcat
                    | Token::Xmlelement
                    | Token::Xmlexists
                    | Token::Xmlforest
                    | Token::Xmlnamespaces
                    | Token::Xmlparse
                    | Token::Xmlpi
                    | Token::Xmlroot
                    | Token::Xmlserialize
                    | Token::Xmltable
            ))
}

pub(in crate::formatter) fn is_compact_grammar_parenthesis(
    tokens: &[SqlToken<'_>],
    index: usize,
) -> bool {
    tokens
        .get(index + 1)
        .is_some_and(|next| next.kind == Token::Ascii40)
        && matches!(tokens[index].kind, Token::Cast | Token::Treat)
}

pub(in crate::formatter) fn is_type_modifier_syntax(tokens: &[SqlToken<'_>], index: usize) -> bool {
    tokens
        .get(index + 1)
        .is_some_and(|next| next.kind == Token::Ascii40)
        && (tokens[index].kind == Token::Interval
            || is_type_keyword(tokens[index].kind)
            || is_contextual_type_keyword(tokens, index))
}

pub(in crate::formatter) fn is_uppercase_builtin(name: &str) -> bool {
    matches!(
        name.to_ascii_uppercase().as_str(),
        "COUNT"
            | "SUM"
            | "AVG"
            | "MIN"
            | "MAX"
            | "COALESCE"
            | "NULLIF"
            | "GREATEST"
            | "LEAST"
            | "NOW"
            | "EXTRACT"
    )
}

pub(in crate::formatter) fn is_on_conflict_excluded(tokens: &[SqlToken<'_>], index: usize) -> bool {
    if tokens[index].kind != Token::Ident
        || !tokens[index].text.eq_ignore_ascii_case("excluded")
        || tokens
            .get(index + 1)
            .is_none_or(|next| next.kind != Token::Ascii46)
    {
        return false;
    }

    let statement_start = tokens[..index]
        .iter()
        .rposition(|token| token.kind == Token::Ascii59)
        .map_or(0, |semicolon| semicolon + 1);
    let statement = &tokens[statement_start..index];
    let Some(conflict) = statement
        .iter()
        .rposition(|token| token.kind == Token::Conflict)
    else {
        return false;
    };
    let Some(action) = statement[conflict + 1..]
        .iter()
        .position(|token| token.kind == Token::Do)
        .map(|offset| conflict + 1 + offset)
    else {
        return false;
    };
    let Some(update) = statement[action + 1..]
        .iter()
        .position(|token| token.kind == Token::Update)
        .map(|offset| action + 1 + offset)
    else {
        return false;
    };
    let Some(set) = statement[update + 1..]
        .iter()
        .position(|token| token.kind == Token::Set)
        .map(|offset| update + 1 + offset)
    else {
        return false;
    };

    !statement[set + 1..]
        .iter()
        .any(|token| token.kind == Token::Returning)
}

fn is_overriding_value_keyword(tokens: &[SqlToken<'_>], index: usize) -> bool {
    match tokens[index].kind {
        Token::SystemP => tokens[..index]
            .iter()
            .rev()
            .take(2)
            .any(|token| token.kind == Token::Overriding),
        Token::ValueP => tokens.get(index.wrapping_sub(1)).is_some_and(|previous| {
            matches!(previous.kind, Token::SystemP | Token::User)
                && tokens[..index.saturating_sub(1)]
                    .iter()
                    .rev()
                    .take(2)
                    .any(|token| token.kind == Token::Overriding)
        }),
        _ => false,
    }
}

pub(in crate::formatter) fn is_domain_value_keyword(tokens: &[SqlToken<'_>], index: usize) -> bool {
    if tokens[index].kind != Token::ValueP {
        return false;
    }
    let start = tokens[..index]
        .iter()
        .rposition(|token| token.kind == Token::Ascii59)
        .map_or(0, |semicolon| semicolon + 1);
    let statement = &tokens[start..index];
    statement.iter().any(|token| token.kind == Token::DomainP)
        && statement
            .iter()
            .any(|token| matches!(token.kind, Token::Create | Token::Alter))
}

fn is_enum_value_keyword(tokens: &[SqlToken<'_>], index: usize) -> bool {
    if tokens[index].kind != Token::ValueP {
        return false;
    }
    let start = tokens[..index]
        .iter()
        .rposition(|token| token.kind == Token::Ascii59)
        .map_or(0, |semicolon| semicolon + 1);
    let statement = &tokens[start..index];
    statement.iter().any(|token| token.kind == Token::Alter)
        && statement.iter().any(|token| token.kind == Token::TypeP)
        && statement.iter().any(|token| token.kind == Token::AddP)
}

fn is_merge_match_side_keyword(tokens: &[SqlToken<'_>], index: usize) -> bool {
    if !matches!(tokens[index].kind, Token::Source | Token::Target)
        || tokens
            .get(index.wrapping_sub(1))
            .is_none_or(|previous| previous.kind != Token::By)
    {
        return false;
    }
    tokens[..index.saturating_sub(1)]
        .iter()
        .rev()
        .take(4)
        .any(|token| token.kind == Token::Matched)
}

fn is_with_ordinality_keyword(tokens: &[SqlToken<'_>], index: usize) -> bool {
    tokens[index].kind == Token::Ordinality
        && tokens
            .get(index.wrapping_sub(1))
            .is_some_and(|previous| previous.kind == Token::With)
}

fn is_partition_strategy_keyword(tokens: &[SqlToken<'_>], index: usize) -> bool {
    tokens[index].kind == Token::Ident
        && matches!(
            tokens[index].text.to_ascii_lowercase().as_str(),
            "range" | "list" | "hash"
        )
        && index >= 2
        && tokens[index - 1].kind == Token::By
        && tokens[index - 2].kind == Token::Partition
}

fn is_transaction_control_keyword(tokens: &[SqlToken<'_>], index: usize) -> bool {
    let statement_start = tokens[..index]
        .iter()
        .rposition(|token| token.kind == Token::Ascii59)
        .map_or(0, |semicolon| semicolon + 1);
    let Some(first) = tokens[statement_start..]
        .iter()
        .find(|token| !token.is_comment())
    else {
        return false;
    };

    match first.kind {
        Token::BeginP => matches!(
            tokens[index].kind,
            Token::BeginP
                | Token::Transaction
                | Token::Work
                | Token::Isolation
                | Token::Level
                | Token::Serializable
                | Token::Repeatable
                | Token::Read
                | Token::Committed
                | Token::Uncommitted
                | Token::Write
                | Token::Only
                | Token::Not
                | Token::Deferrable
        ),
        Token::Commit | Token::Rollback => matches!(
            tokens[index].kind,
            Token::Commit | Token::Rollback | Token::Transaction | Token::Work | Token::Chain
        ),
        _ => false,
    }
}

fn is_contextual_grammar_keyword(tokens: &[SqlToken<'_>], index: usize) -> bool {
    match tokens[index].kind {
        Token::LockP => true,
        Token::Access | Token::Exclusive | Token::Mode | Token::Nowait => tokens
            .iter()
            .find(|token| !token.is_comment())
            .is_some_and(|token| token.kind == Token::LockP),
        Token::Rename => tokens
            .iter()
            .find(|token| !token.is_comment())
            .is_some_and(|token| token.kind == Token::Alter),
        Token::Procedure => previous_non_comment(tokens, index)
            .is_some_and(|previous| tokens[previous].kind == Token::Drop),
        Token::Like | Token::Ilike => is_pattern_match_operator(tokens, index),
        Token::Similar => {
            next_non_comment(tokens, index).is_some_and(|next| tokens[next].kind == Token::To)
        }
        Token::To => previous_non_comment(tokens, index)
            .is_some_and(|previous| tokens[previous].kind == Token::Similar),
        Token::Unknown => previous_non_comment(tokens, index)
            .is_some_and(|previous| tokens[previous].kind == Token::Is),
        Token::Operator => {
            next_non_comment(tokens, index).is_some_and(|next| tokens[next].kind == Token::Ascii40)
        }
        Token::Language => is_create_language_clause(tokens, index),
        _ => false,
    }
}

fn is_with_data_keyword(tokens: &[SqlToken<'_>], index: usize) -> bool {
    if tokens[index].kind != Token::DataP {
        return false;
    }
    let prev_is_with = previous_non_comment(tokens, index).is_some_and(|prev| {
        tokens[prev].kind == Token::With
            || (tokens[prev].kind == Token::No
                && previous_non_comment(tokens, prev)
                    .is_some_and(|p2| tokens[p2].kind == Token::With))
    });
    if prev_is_with {
        return true;
    }
    previous_non_comment(tokens, index).is_some_and(|prev| tokens[prev].kind == Token::Set)
        && next_non_comment(tokens, index).is_some_and(|next| tokens[next].kind == Token::TypeP)
}

fn is_type_declaration_keyword(tokens: &[SqlToken<'_>], index: usize) -> bool {
    if tokens[index].role == TokenRole::Identifier {
        return false;
    }
    if tokens[index].kind != Token::TypeP {
        return false;
    }
    previous_non_comment(tokens, index).is_some_and(|prev| {
        (tokens[index].role == TokenRole::Unowned
            && tokens[prev].role == TokenRole::Identifier
            && tokens
                .iter()
                .find(|token| !token.is_comment())
                .is_some_and(|token| token.kind == Token::Alter))
            || matches!(
                tokens[prev].kind,
                Token::Create | Token::Alter | Token::Drop | Token::Of | Token::DataP
            )
    })
}

fn is_pattern_match_operator(tokens: &[SqlToken<'_>], index: usize) -> bool {
    let Some(mut previous) = previous_non_comment(tokens, index) else {
        return false;
    };
    if tokens[previous].kind == Token::Not {
        let Some(operand) = previous_non_comment(tokens, previous) else {
            return false;
        };
        previous = operand;
    }
    let Some(next) = next_non_comment(tokens, index) else {
        return false;
    };
    tokens[previous].kind != Token::Ascii46
        && tokens[next].kind != Token::Ascii46
        && is_expression_tail(&tokens[previous])
        && is_expression_head(&tokens[next])
}

fn is_expression_tail(token: &SqlToken<'_>) -> bool {
    matches!(
        token.kind,
        Token::Ident
            | Token::Iconst
            | Token::Fconst
            | Token::Sconst
            | Token::Usconst
            | Token::Param
            | Token::Ascii41
            | Token::Ascii93
            | Token::TrueP
            | Token::FalseP
            | Token::NullP
            | Token::CurrentDate
            | Token::CurrentTime
            | Token::CurrentTimestamp
            | Token::Localtime
            | Token::Localtimestamp
    ) || !matches!(
        token.keyword_kind,
        KeywordKind::NoKeyword | KeywordKind::ReservedKeyword
    )
}

fn is_expression_head(token: &SqlToken<'_>) -> bool {
    matches!(
        token.kind,
        Token::Ident
            | Token::Iconst
            | Token::Fconst
            | Token::Sconst
            | Token::Usconst
            | Token::Param
            | Token::Ascii40
            | Token::Ascii91
            | Token::TrueP
            | Token::FalseP
            | Token::NullP
            | Token::CurrentDate
            | Token::CurrentTime
            | Token::CurrentTimestamp
            | Token::Localtime
            | Token::Localtimestamp
    ) || !matches!(
        token.keyword_kind,
        KeywordKind::NoKeyword | KeywordKind::ReservedKeyword
    )
}

fn is_create_language_clause(tokens: &[SqlToken<'_>], index: usize) -> bool {
    previous_non_comment(tokens, index)
        .is_some_and(|previous| tokens[previous].kind == Token::Create)
}

fn is_at_time_zone_keyword(tokens: &[SqlToken<'_>], index: usize) -> bool {
    match tokens[index].kind {
        Token::At => {
            next_non_comment(tokens, index).is_some_and(|next| tokens[next].kind == Token::Time)
        }
        Token::Time => {
            previous_non_comment(tokens, index)
                .is_some_and(|previous| tokens[previous].kind == Token::At)
                && next_non_comment(tokens, index)
                    .is_some_and(|next| tokens[next].kind == Token::Zone)
        }
        Token::Zone => previous_non_comment(tokens, index).is_some_and(|time| {
            tokens[time].kind == Token::Time
                && previous_non_comment(tokens, time).is_some_and(|at| tokens[at].kind == Token::At)
        }),
        _ => false,
    }
}

fn is_string_literal(kind: Token) -> bool {
    matches!(kind, Token::Sconst | Token::Usconst)
}

fn is_keyword_like(kind: Token) -> bool {
    matches!(
        kind,
        Token::AddP
            | Token::All
            | Token::Alter
            | Token::Always
            | Token::And
            | Token::As
            | Token::Attach
            | Token::Between
            | Token::By
            | Token::Cascade
            | Token::Cascaded
            | Token::Case
            | Token::Check
            | Token::Coalesce
            | Token::Column
            | Token::Concurrently
            | Token::Conflict
            | Token::Constraint
            | Token::Create
            | Token::Cross
            | Token::CurrentDate
            | Token::CurrentP
            | Token::CurrentRole
            | Token::CurrentSchema
            | Token::CurrentTime
            | Token::CurrentTimestamp
            | Token::CurrentUser
            | Token::DayP
            | Token::DeleteP
            | Token::Distinct
            | Token::Do
            | Token::Drop
            | Token::Else
            | Token::EndP
            | Token::Except
            | Token::Exists
            | Token::Exclude
            | Token::FalseP
            | Token::Fetch
            | Token::Filter
            | Token::FirstP
            | Token::Following
            | Token::Foreign
            | Token::From
            | Token::Full
            | Token::Generated
            | Token::GroupP
            | Token::Groups
            | Token::Having
            | Token::HourP
            | Token::IdentityP
            | Token::IfP
            | Token::Include
            | Token::Index
            | Token::Inherits
            | Token::InnerP
            | Token::Insert
            | Token::Intersect
            | Token::Is
            | Token::Join
            | Token::Key
            | Token::LastP
            | Token::Left
            | Token::Limit
            | Token::Local
            | Token::Localtime
            | Token::Localtimestamp
            | Token::Matched
            | Token::Materialized
            | Token::Merge
            | Token::MinuteP
            | Token::MonthP
            | Token::Natural
            | Token::No
            | Token::Not
            | Token::Nothing
            | Token::NullP
            | Token::Nullif
            | Token::NullsP
            | Token::Offset
            | Token::Option
            | Token::Others
            | Token::On
            | Token::Only
            | Token::Or
            | Token::Order
            | Token::OuterP
            | Token::Over
            | Token::Overriding
            | Token::Partition
            | Token::Preceding
            | Token::Primary
            | Token::Recursive
            | Token::Replace
            | Token::References
            | Token::Restrict
            | Token::Returning
            | Token::Right
            | Token::Row
            | Token::Rows
            | Token::SecondP
            | Token::Select
            | Token::SessionUser
            | Token::Set
            | Token::Table
            | Token::Tablesample
            | Token::Tablespace
            | Token::Then
            | Token::Ties
            | Token::TrueP
            | Token::Unbounded
            | Token::Union
            | Token::Unique
            | Token::Update
            | Token::User
            | Token::Validate
            | Token::Values
            | Token::View
            | Token::When
            | Token::Where
            | Token::Window
            | Token::Within
            | Token::With
            | Token::Admin
            | Token::After
            | Token::Before
            | Token::Breadth
            | Token::Cache
            | Token::Commit
            | Token::Comment
            | Token::Cycle
            | Token::Depth
            | Token::DomainP
            | Token::Each
            | Token::EnumP
            | Token::Execute
            | Token::Function
            | Token::Grant
            | Token::Increment
            | Token::Locked
            | Token::Maxvalue
            | Token::Minvalue
            | Token::Nowait
            | Token::Of
            | Token::Options
            | Token::Owned
            | Token::Policy
            | Token::Preserve
            | Token::Range
            | Token::Repeatable
            | Token::Restart
            | Token::Revoke
            | Token::Search
            | Token::Share
            | Token::Skip
            | Token::Sequence
            | Token::Start
            | Token::Temp
            | Token::Temporary
            | Token::Trigger
            | Token::Truncate
            | Token::Unlogged
            | Token::Also
            | Token::Analyze
            | Token::Assignment
            | Token::Authorization
            | Token::Call
            | Token::Collation
            | Token::Copy
            | Token::Explain
            | Token::Extension
            | Token::Force
            | Token::Format
            | Token::Freeze
            | Token::Instead
            | Token::Listen
            | Token::Notify
            | Token::Program
            | Token::Refresh
            | Token::Rename
            | Token::Rule
            | Token::Schema
            | Token::Statistics
            | Token::Stdin
            | Token::Stdout
            | Token::Valid
            | Token::Vacuum
            | Token::Verbose
            | Token::VersionP
            | Token::YearP
    )
}

fn is_contextual_type_keyword(tokens: &[SqlToken<'_>], index: usize) -> bool {
    let previous_index = previous_non_comment(tokens, index);
    let previous = previous_index.map(|index| &tokens[index]);
    let before_previous = previous_index
        .and_then(|index| previous_non_comment(tokens, index))
        .map(|index| &tokens[index]);
    let next_index = next_non_comment(tokens, index);
    let next = next_index.map(|index| &tokens[index]);

    match tokens[index].kind {
        Token::DoubleP => next.is_some_and(|next| next.kind == Token::Precision),
        Token::Precision => previous.is_some_and(|previous| previous.kind == Token::DoubleP),
        Token::National => {
            next.is_some_and(|next| matches!(next.kind, Token::CharP | Token::Character))
        }
        Token::Varying => previous.is_some_and(|previous| {
            matches!(previous.kind, Token::Bit | Token::CharP | Token::Character)
        }),
        Token::With | Token::Without => {
            next.is_some_and(|next| next.kind == Token::Time)
                && next_index
                    .and_then(|index| next_non_comment(tokens, index))
                    .is_some_and(|index| tokens[index].kind == Token::Zone)
        }
        Token::Zone => {
            previous.is_some_and(|previous| previous.kind == Token::Time)
                && before_previous.is_some_and(|before_previous| {
                    matches!(before_previous.kind, Token::With | Token::Without)
                })
        }
        _ => false,
    }
}

pub(in crate::formatter) fn is_type_keyword(kind: Token) -> bool {
    matches!(
        kind,
        Token::Bigint
            | Token::Bit
            | Token::BooleanP
            | Token::CharP
            | Token::Character
            | Token::DecimalP
            | Token::FloatP
            | Token::IntP
            | Token::Integer
            | Token::Json
            | Token::Numeric
            | Token::Real
            | Token::Smallint
            | Token::TextP
            | Token::Time
            | Token::Timestamp
            | Token::Varchar
    )
}

fn is_cast_type_identifier(tokens: &[SqlToken<'_>], index: usize) -> bool {
    let Some(previous) = index.checked_sub(1) else {
        return false;
    };

    match tokens[previous].kind {
        Token::Typecast => true,
        Token::As => as_belongs_to_cast(tokens, previous),
        Token::Ascii46 => previous
            .checked_sub(1)
            .is_some_and(|component| is_cast_type_name_component(tokens, component)),
        _ => false,
    }
}

fn is_cast_type_name_component(tokens: &[SqlToken<'_>], index: usize) -> bool {
    if tokens[index].kind != Token::Ident {
        return false;
    }

    let Some(previous) = index.checked_sub(1) else {
        return false;
    };
    match tokens[previous].kind {
        Token::Typecast => true,
        Token::As => as_belongs_to_cast(tokens, previous),
        Token::Ascii46 => previous
            .checked_sub(1)
            .is_some_and(|component| is_cast_type_name_component(tokens, component)),
        _ => false,
    }
}

fn as_belongs_to_cast(tokens: &[SqlToken<'_>], as_index: usize) -> bool {
    let mut parentheses = 0usize;

    for cursor in (0..as_index).rev() {
        match tokens[cursor].kind {
            Token::Ascii41 => parentheses += 1,
            Token::Ascii40 if parentheses > 0 => parentheses -= 1,
            Token::Ascii40 => {
                return cursor
                    .checked_sub(1)
                    .is_some_and(|previous| tokens[previous].kind == Token::Cast);
            }
            Token::Ascii59 if parentheses == 0 => return false,
            _ => {}
        }
    }

    false
}

fn is_array_slice_colon(tokens: &[SqlToken<'_>], index: usize) -> bool {
    if tokens
        .get(index)
        .is_none_or(|token| token.kind != Token::Ascii58)
    {
        return false;
    }

    let mut parentheses = 0usize;
    let mut brackets = 0usize;
    for token in tokens[..index].iter().rev() {
        match token.kind {
            Token::Ascii41 => parentheses += 1,
            Token::Ascii93 => brackets += 1,
            Token::Ascii40 if parentheses > 0 => parentheses -= 1,
            Token::Ascii91 if brackets > 0 => brackets -= 1,
            Token::Ascii40 => return false,
            Token::Ascii91 => return parentheses == 0,
            Token::Ascii59 if parentheses == 0 && brackets == 0 => return false,
            _ => {}
        }
    }

    false
}

fn is_insert_target_list_open(tokens: &[SqlToken<'_>], open: usize) -> bool {
    if tokens
        .get(open)
        .is_none_or(|token| token.kind != Token::Ascii40)
    {
        return false;
    }
    let statement_start = tokens[..open]
        .iter()
        .rposition(|token| token.kind == Token::Ascii59)
        .map_or(0, |semicolon| semicolon + 1);
    let first = tokens[statement_start..open]
        .iter()
        .find(|token| !token.is_comment())
        .map(|token| token.kind);
    if !matches!(first, Some(Token::Insert | Token::With)) {
        return false;
    }
    for token in tokens[statement_start..open].iter().rev() {
        match token.kind {
            Token::Ascii59 | Token::Values | Token::Select => return false,
            Token::Insert => return true,
            _ => {}
        }
    }
    false
}

pub(in crate::formatter) fn needs_space(
    tokens: &[SqlToken<'_>],
    previous: Option<usize>,
    current: usize,
    options: &FormatOptions,
) -> bool {
    let Some(previous_index) = previous else {
        return false;
    };
    let current_index = current;
    let previous = &tokens[previous_index];
    let current = &tokens[current_index];
    if options.pgx_named_args && is_adjacent_pgx_name(previous, current) {
        return false;
    }
    if previous.kind == Token::SqlComment
        || (previous.kind == Token::CComment && current.line_breaks_before > 0)
    {
        return false;
    }
    if matches!(
        current.kind,
        Token::Ascii44
            | Token::Ascii59
            | Token::Ascii41
            | Token::Ascii93
            | Token::Ascii91
            | Token::Ascii46
            | Token::Typecast
    ) || matches!(
        previous.kind,
        Token::Ascii40 | Token::Ascii91 | Token::Ascii46 | Token::Typecast
    ) {
        return false;
    }
    if (current.kind == Token::Ascii58 && is_array_slice_colon(tokens, current_index))
        || (previous.kind == Token::Ascii58 && is_array_slice_colon(tokens, previous_index))
    {
        return false;
    }
    if current.kind == Token::Ascii40 && is_insert_target_list_open(tokens, current_index) {
        return true;
    }
    if current.kind == Token::Ascii40 && is_ddl_list_open(tokens, current_index) {
        return true;
    }
    if current.kind == Token::Ascii40 && is_view_alias_list_open(tokens, current_index) {
        return true;
    }
    if current.kind == Token::Ascii40
        && (is_function_call_syntax(tokens, previous_index)
            || is_type_modifier_syntax(tokens, previous_index)
            || is_compact_grammar_parenthesis(tokens, previous_index))
    {
        return false;
    }
    if matches!(previous.kind, Token::Ascii43 | Token::Ascii45)
        && is_unary_sign(tokens, previous_index)
    {
        return false;
    }
    true
}

fn is_adjacent_pgx_name(operator: &SqlToken<'_>, name: &SqlToken<'_>) -> bool {
    operator.text == "@"
        && operator.end == name.start
        && name
            .text
            .as_bytes()
            .first()
            .is_some_and(|byte| byte.is_ascii_alphabetic() || *byte == b'_')
        && name
            .text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

fn is_view_alias_list_open(tokens: &[SqlToken<'_>], open: usize) -> bool {
    if tokens
        .get(open)
        .is_none_or(|token| token.kind != Token::Ascii40)
    {
        return false;
    }
    let statement_start = tokens[..open]
        .iter()
        .rposition(|token| token.kind == Token::Ascii59)
        .map_or(0, |semicolon| semicolon + 1);
    let mut depth = 0usize;
    let mut create = false;
    let mut view = false;
    for token in &tokens[statement_start..open] {
        match token.kind {
            Token::Ascii40 | Token::Ascii91 => depth += 1,
            Token::Ascii41 | Token::Ascii93 => depth = depth.saturating_sub(1),
            Token::Create if depth == 0 => create = true,
            Token::View if depth == 0 => view = true,
            Token::As if depth == 0 => return false,
            _ => {}
        }
    }
    depth == 0 && create && view
}

fn is_ddl_list_open(tokens: &[SqlToken<'_>], open: usize) -> bool {
    if tokens
        .get(open)
        .is_none_or(|token| token.kind != Token::Ascii40)
    {
        return false;
    }
    if tokens[open].role == TokenRole::GrammarKeyword {
        return true;
    }
    let statement_start = tokens[..open]
        .iter()
        .rposition(|token| token.kind == Token::Ascii59)
        .map_or(0, |semicolon| semicolon + 1);
    let mut depth = 0usize;
    let mut create = false;
    let mut table = false;
    let mut index = false;
    let mut on = false;
    for token in &tokens[statement_start..open] {
        match token.kind {
            Token::Ascii40 | Token::Ascii91 => depth += 1,
            Token::Ascii41 | Token::Ascii93 => depth = depth.saturating_sub(1),
            Token::Create if depth == 0 => create = true,
            Token::Table if depth == 0 => table = true,
            Token::Index if depth == 0 => index = true,
            Token::On if depth == 0 => on = true,
            _ => {}
        }
    }
    depth == 0 && create && (table || (index && on))
}

fn is_unary_sign(tokens: &[SqlToken<'_>], index: usize) -> bool {
    if !matches!(tokens[index].kind, Token::Ascii43 | Token::Ascii45) {
        return false;
    }
    let Some(previous) = index.checked_sub(1).map(|previous| tokens[previous].kind) else {
        return true;
    };
    matches!(
        previous,
        Token::Ascii40
            | Token::Ascii43
            | Token::Ascii44
            | Token::Ascii45
            | Token::Ascii47
            | Token::Ascii61
            | Token::And
            | Token::Else
            | Token::Op
            | Token::Or
            | Token::Select
            | Token::Then
            | Token::When
    )
}
