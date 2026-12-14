use pg_query::protobuf::Token;

use super::*;
use crate::formatter::ownership::{
    AggregateSignatureSpec, AliasSpec, AlterTableSpec, ConflictActionSpec, CreateIndexSpec,
    CreateTableSpec, CteStatementSpec, DeleteSpec, InsertSourceSpec, InsertSpec,
    MaterializedViewSpec, MergeActionSpec, MergeSpec, OverrideSpec, QualifiedNameSpec,
    RelationIdentifierSpec, RelationItemSpec, RelationJoinConstraintSpec, RelationJoinSpec,
    RelationJoinTypeSpec, RelationListSpec, SelectSpec, StatementTokens, UpdateSpec, ValuesSpec,
    ViewCheckSpec, ViewSpec,
};
use crate::formatter::tokens::{
    is_join_start, is_query_clause_start, next_non_comment, outside_case_indices,
    previous_non_comment,
};

pub(super) fn bind_body_start(
    tokens: &[SqlToken<'_>],
    depths: &[usize],
    statement: &StatementTokens,
) -> Result<usize, FormatDiagnostic> {
    let expected = statement.spec.expected_token();
    let wrapped_set_operation = matches!(
        &statement.spec,
        StatementSpec::Select(spec) if spec.set_operations > 0
    );
    (statement.range.start..statement.range.end)
        .filter(|index| {
            (tokens[*index].kind == expected
                || (expected == Token::Analyze && tokens[*index].kind == Token::Analyse))
                && (depths[*index] == statement.base_depth || wrapped_set_operation)
        })
        .min_by_key(|index| depths[*index])
        .ok_or_else(|| {
            FormatDiagnostic::Ownership(format!(
                "{} statement has no top-level {:?} token",
                statement.spec.family_name(),
                expected
            ))
        })
}

pub(super) fn bind_select(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    statement: &StatementTokens,
    body_start: usize,
    spec: &SelectSpec,
) -> Result<SelectBlock, FormatDiagnostic> {
    let depths = structure.depths();
    let end = statement.range.end;
    let base = statement.base_depth;
    let shape_start = if spec.set_operations > 0 {
        statement.range.start
    } else {
        body_start
    };
    verify_select_shape(tokens, depths, shape_start, end, base, spec, "SELECT")?;
    let from_index = if spec.set_operations == 0 {
        find_from_clause(tokens, depths, body_start + 1, end, base)
    } else {
        // A set-operation root has no direct FROM clause. Its branch clauses
        // are owned by the recursively validated lexical QueryBlocks.
        None
    };
    require_presence(
        "SELECT",
        "FROM clause",
        from_index.is_some(),
        !spec.from.items.is_empty(),
    )?;
    let from = from_index
        .map(|from| {
            let source_end = (from + 1..end)
                .find(|index| {
                    depths[*index] == base
                        && matches!(
                            tokens[*index].kind,
                            Token::Where
                                | Token::GroupP
                                | Token::Having
                                | Token::Window
                                | Token::Order
                                | Token::Limit
                                | Token::Offset
                                | Token::Fetch
                                | Token::For
                        )
                })
                .unwrap_or(end);
            bind_relation_source(
                tokens,
                structure,
                from,
                source_end,
                base,
                &spec.from,
                "SELECT FROM",
            )
        })
        .transpose()?;
    Ok(SelectBlock {
        span: TokenSpan {
            start: statement.range.start,
            end,
            base_depth: base,
        },
        query_start: body_start,
        from,
    })
}

pub(super) fn verify_select_shape(
    tokens: &[SqlToken<'_>],
    depths: &[usize],
    body_start: usize,
    end: usize,
    base_depth: usize,
    spec: &SelectSpec,
    owner: &str,
) -> Result<(), FormatDiagnostic> {
    require_count(
        owner,
        "set-operation count",
        set_operation_count(tokens, depths, body_start, end, base_depth),
        spec.set_operations,
    )?;
    if spec.set_operations > 0 {
        // The root AST node owns the operation tree, not the SELECT clauses in
        // its recursively validated branches.
        return Ok(());
    }
    let window = (body_start + 1..end).find(|index| {
        depths[*index] == base_depth
            && tokens[*index].kind == Token::Window
            && is_query_clause_start(tokens, *index)
    });
    let named_windows = window
        .map(|window| {
            let list_end = (window + 1..end)
                .find(|index| {
                    depths[*index] == base_depth
                        && matches!(
                            tokens[*index].kind,
                            Token::Order | Token::Limit | Token::Offset | Token::Fetch | Token::For
                        )
                        && is_query_clause_start(tokens, *index)
                })
                .unwrap_or(end);
            item_count(tokens, depths, window + 1, list_end, base_depth)
        })
        .unwrap_or(0);
    require_count(
        owner,
        "WINDOW definition count",
        named_windows,
        spec.named_windows,
    )?;
    require_presence(
        owner,
        "INTO clause",
        (body_start + 1..end).any(|index| {
            depths[index] == base_depth
                && tokens[index].kind == Token::Into
                && is_query_clause_start(tokens, index)
        }),
        spec.has_into,
    )?;
    require_count(
        owner,
        "locking-clause count",
        (body_start + 1..end)
            .filter(|index| {
                depths[*index] == base_depth
                    && tokens[*index].kind == Token::For
                    && is_query_clause_start(tokens, *index)
            })
            .count(),
        spec.locking_clauses,
    )?;
    Ok(())
}

/// The AST proves a SELECT body; AS owns its first significant token, including
/// a WITH prefix or a parenthesized set-operation branch.
fn bind_view_query_start(
    tokens: &[SqlToken<'_>],
    as_index: usize,
    end: usize,
) -> Result<usize, FormatDiagnostic> {
    (as_index + 1..end)
        .find(|index| !tokens[*index].is_comment())
        .filter(|index| {
            matches!(
                tokens[*index].kind,
                Token::Select | Token::With | Token::Ascii40
            )
        })
        .ok_or_else(|| FormatDiagnostic::Ownership("view AS has no owned SELECT body".into()))
}

pub(super) fn bind_utility(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    statement: &StatementTokens,
    kind: UtilityStatementKind,
) -> Result<UtilityBlock, FormatDiagnostic> {
    let expected_lists = match kind {
        UtilityStatementKind::CreateCompositeType { fields } => vec![fields],
        UtilityStatementKind::CreateAggregate { signature, options } => vec![
            match signature {
                AggregateSignatureSpec::Star => 1,
                AggregateSignatureSpec::Parameters { count } => count,
            },
            options,
        ],
        _ => Vec::new(),
    };
    let mut lists = [None; 2];
    if !expected_lists.is_empty() {
        let owned = (statement.range.start..statement.range.end)
            .filter(|index| {
                structure.depth(*index) == statement.base_depth
                    && tokens[*index].kind == Token::Ascii40
            })
            .collect::<Vec<_>>();
        require_count(
            kind.family_name(),
            "owned list count",
            owned.len(),
            expected_lists.len(),
        )?;
        for ((slot, open), expected) in lists.iter_mut().zip(owned).zip(expected_lists) {
            let close = structure
                .matching_parenthesis(open)
                .ok_or_else(|| FormatDiagnostic::Ownership("utility list is unclosed".into()))?;
            require_count(
                kind.family_name(),
                "list item count",
                parenthesized_item_count(tokens, structure, open)?,
                expected,
            )?;
            *slot = Some((open, close));
        }
    }
    if matches!(
        kind,
        UtilityStatementKind::CreateAggregate {
            signature: AggregateSignatureSpec::Star,
            ..
        }
    ) {
        let (open, close) = lists[0].expect("aggregate signature is bound");
        let contents = tokens[open + 1..close]
            .iter()
            .filter(|token| !token.is_comment())
            .collect::<Vec<_>>();
        if contents.len() != 1 || contents[0].kind != Token::Ascii42 {
            return Err(FormatDiagnostic::Ownership(
                "aggregate star signature disagrees with the AST".into(),
            ));
        }
    }
    let mut publication_columns = Vec::new();
    let (clauses, identifier_tokens) = match kind {
        UtilityStatementKind::AlterPublicationTables {
            action,
            ref columns,
        } => {
            use crate::formatter::ownership::PublicationTableAction;
            let significant = (statement.range.start..statement.range.end)
                .filter(|&index| !tokens[index].is_comment())
                .collect::<Vec<_>>();
            let [_, publication, name, verb, table, ..] = significant.as_slice() else {
                return Err(FormatDiagnostic::Ownership(
                    "incomplete ALTER PUBLICATION header".into(),
                ));
            };
            let expected = match action {
                PublicationTableAction::Add => Token::AddP,
                PublicationTableAction::Drop => Token::Drop,
            };
            if tokens[*publication].kind != Token::Publication
                || tokens[*verb].kind != expected
                || tokens[*table].kind != Token::Table
            {
                return Err(FormatDiagnostic::Ownership(
                    "ALTER PUBLICATION header or table count disagrees with AST".into(),
                ));
            }
            let depth = statement.base_depth;
            let targets = split_item_ranges(
                tokens,
                structure.depths(),
                table + 1,
                statement.range.end,
                depth,
            )?;
            require_count(
                "ALTER PUBLICATION",
                "table count",
                targets.len(),
                columns.len(),
            )?;
            let mut identifiers = vec![*name];
            let mut grammar = vec![*publication, *table];
            for (target, columns) in targets.into_iter().zip(columns) {
                let open = find_kind(
                    tokens,
                    structure.depths(),
                    target.start,
                    target.end,
                    depth,
                    Token::Ascii40,
                );
                require_presence(
                    "ALTER PUBLICATION",
                    "table column list",
                    open.is_some(),
                    !columns.is_empty(),
                )?;
                identifiers.extend((target.start..open.unwrap_or(target.end)).filter(|&index| {
                    !tokens[index].is_comment()
                        && !matches!(tokens[index].kind, Token::Ascii46 | Token::Ascii42)
                }));
                if let Some(open) = open {
                    grammar.push(open);
                    let close = structure
                        .matching_parenthesis(open)
                        .filter(|&close| close < target.end)
                        .ok_or_else(|| {
                            FormatDiagnostic::Ownership("unclosed publication column list".into())
                        })?;
                    identifiers.extend(bind_parenthesized_names(
                        tokens,
                        structure,
                        open,
                        columns,
                        "ALTER PUBLICATION",
                    )?);
                    let items =
                        split_item_ranges(tokens, structure.depths(), open + 1, close, depth + 1)?;
                    publication_columns.push((TokenRange::new(target.start, close + 1)?, items));
                }
            }
            (grammar, identifiers)
        }
        UtilityStatementKind::CreateSequence(spec) => (
            super::migration_ddl::bind_sequence(
                tokens,
                structure,
                statement.range,
                statement.base_depth,
                spec,
            )?,
            Vec::new(),
        ),
        UtilityStatementKind::CreateTrigger(spec) => {
            super::migration_ddl::bind_trigger(tokens, structure, statement, spec)?
        }
        UtilityStatementKind::RenameObject => {
            let rename = find_kind(
                tokens,
                structure.depths(),
                statement.range.start,
                statement.range.end,
                statement.base_depth,
                Token::Rename,
            )
            .ok_or_else(|| FormatDiagnostic::Ownership("RENAME token is missing".into()))?;
            let to = find_kind(
                tokens,
                structure.depths(),
                rename + 1,
                statement.range.end,
                statement.base_depth,
                Token::To,
            )
            .ok_or_else(|| FormatDiagnostic::Ownership("RENAME has no TO token".into()))?;
            let mut identifiers = vec![
                next_non_comment(tokens, to)
                    .filter(|index| *index < statement.range.end)
                    .ok_or_else(|| FormatDiagnostic::Ownership("RENAME has no new name".into()))?,
            ];
            if let Some(constraint) = next_non_comment(tokens, rename)
                .filter(|index| tokens[*index].kind == Token::Constraint)
            {
                identifiers.push(
                    next_non_comment(tokens, constraint)
                        .filter(|index| *index < to)
                        .ok_or_else(|| {
                            FormatDiagnostic::Ownership("RENAME has no constraint name".into())
                        })?,
                );
            }
            (vec![rename], identifiers)
        }
        _ => (Vec::new(), Vec::new()),
    };
    let lock = match kind {
        UtilityStatementKind::Lock {
            relations,
            mode,
            nowait,
        } => Some(bind_lock(
            tokens, structure, statement, relations, mode, nowait,
        )?),
        _ => None,
    };
    Ok(UtilityBlock {
        span: TokenSpan {
            start: statement.range.start,
            end: statement.range.end,
            base_depth: statement.base_depth,
        },
        kind,
        lists,
        clauses,
        identifier_tokens,
        lock,
        publication_columns,
    })
}

fn bind_lock(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    statement: &StatementTokens,
    relations: usize,
    mode: crate::formatter::ownership::TableLockMode,
    nowait: bool,
) -> Result<LockBlock, FormatDiagnostic> {
    use crate::formatter::ownership::TableLockMode;
    let significant = (statement.range.start..statement.range.end)
        .filter(|index| !tokens[*index].is_comment())
        .collect::<Vec<_>>();
    let mut start = 1;
    if significant
        .get(start)
        .is_some_and(|index| tokens[*index].kind == Token::Table)
    {
        start += 1;
    }
    let targets_start = *significant
        .get(start)
        .ok_or_else(|| FormatDiagnostic::Ownership("LOCK has no relations".into()))?;
    let nowait_index = nowait.then(|| *significant.last().expect("LOCK has a header"));
    if nowait_index.is_some_and(|index| tokens[index].kind != Token::Nowait) {
        return Err(FormatDiagnostic::Ownership(
            "LOCK NOWAIT disagrees with AST".into(),
        ));
    }
    let mode_index = significant[start..]
        .iter()
        .copied()
        .find(|index| tokens[*index].kind == Token::InP);
    if let Some(index) = mode_index {
        let actual = significant
            .iter()
            .copied()
            .filter(|i| *i > index && *i < nowait_index.unwrap_or(statement.range.end))
            .map(|i| tokens[i].kind)
            .collect::<Vec<_>>();
        let mut expected = mode.tokens().to_vec();
        expected.push(Token::Mode);
        if actual != expected {
            return Err(FormatDiagnostic::Ownership(
                "LOCK mode disagrees with AST".into(),
            ));
        }
    } else if mode != TableLockMode::AccessExclusive {
        return Err(FormatDiagnostic::Ownership(
            "LOCK default mode disagrees with AST".into(),
        ));
    }
    let end = mode_index.or(nowait_index).unwrap_or(statement.range.end);
    let targets = TokenRange::new(targets_start, end)?;
    require_count(
        "LOCK TABLE",
        "relation count",
        split_item_ranges(
            tokens,
            structure.depths(),
            targets.start,
            targets.end,
            statement.base_depth,
        )?
        .len(),
        relations,
    )?;
    Ok(LockBlock {
        targets,
        mode: mode_index,
        nowait: nowait_index,
    })
}

pub(super) fn bind_view(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    statement: &StatementTokens,
    body_start: usize,
    spec: &ViewSpec,
) -> Result<ViewBlock, FormatDiagnostic> {
    let depths = structure.depths();
    let base_depth = statement.base_depth;
    let end = statement.range.end;
    let view = find_kind(tokens, depths, body_start + 1, end, base_depth, Token::View)
        .ok_or_else(|| FormatDiagnostic::Ownership("CREATE VIEW has no VIEW token".into()))?;
    require_presence(
        "CREATE VIEW",
        "OR REPLACE clause",
        has_sequence(
            tokens,
            depths,
            body_start + 1,
            view,
            base_depth,
            &[Token::Or, Token::Replace],
        ),
        spec.replace,
    )?;
    let as_index = find_kind(tokens, depths, view + 1, end, base_depth, Token::As)
        .ok_or_else(|| FormatDiagnostic::Ownership("CREATE VIEW has no AS clause".into()))?;
    let query_start = bind_view_query_start(tokens, as_index, end)?;
    let check_option = (query_start + 1..end).rev().find(|index| {
        depths[*index] == base_depth
            && tokens[*index].kind == Token::With
            && tokens.get(*index + 1).is_some_and(|next| {
                matches!(next.kind, Token::Local | Token::Cascaded | Token::Check)
            })
    });
    let query_end = check_option.unwrap_or(end);
    verify_select_shape(
        tokens,
        depths,
        query_start,
        query_end,
        base_depth,
        &spec.query,
        "CREATE VIEW query",
    )?;

    let options_keyword = find_kind(tokens, depths, view + 1, as_index, base_depth, Token::With);
    let aliases = (view + 1..options_keyword.unwrap_or(as_index))
        .find(|index| depths[*index] == base_depth && tokens[*index].kind == Token::Ascii40)
        .map(|open| {
            structure
                .matching_parenthesis(open)
                .map(|close| (open, close))
                .ok_or_else(|| {
                    FormatDiagnostic::Ownership("CREATE VIEW alias list is unclosed".into())
                })
        })
        .transpose()?;
    require_count(
        "CREATE VIEW",
        "column alias count",
        aliases
            .map(|(open, _)| parenthesized_item_count(tokens, structure, open))
            .transpose()?
            .unwrap_or(0),
        spec.aliases,
    )?;
    let options = options_keyword
        .map(|with| bind_owned_list(tokens, structure, with, as_index, base_depth))
        .transpose()?
        .map(|(_, open, close, items)| (open, close, items.len()));
    require_count(
        "CREATE VIEW",
        "option count",
        options.map_or(0, |(_, _, count)| count),
        spec.options,
    )?;
    let actual_check = match check_option {
        None => ViewCheckSpec::None,
        Some(with)
            if tokens
                .get(with + 1)
                .is_some_and(|token| token.kind == Token::Local) =>
        {
            ViewCheckSpec::Local
        }
        Some(with)
            if tokens
                .get(with + 1)
                .is_some_and(|token| token.kind == Token::Cascaded) =>
        {
            ViewCheckSpec::Cascaded
        }
        Some(_) => ViewCheckSpec::Cascaded,
    };
    if actual_check != spec.check {
        return Err(FormatDiagnostic::Ownership(format!(
            "CREATE VIEW check-option ownership disagrees with the validated AST shape: expected {:?}, found {:?}",
            spec.check, actual_check
        )));
    }
    Ok(ViewBlock {
        span: TokenSpan {
            start: statement.range.start,
            end,
            base_depth,
        },
        aliases,
        options: options.map(|(open, close, _)| (open, close)),
        as_index,
        query_start,
        check_option,
    })
}

pub(super) fn bind_materialized_view(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    statement: &StatementTokens,
    body_start: usize,
    spec: &MaterializedViewSpec,
) -> Result<MaterializedViewBlock, FormatDiagnostic> {
    let depths = structure.depths();
    let base_depth = statement.base_depth;
    let end = statement.range.end;
    let table_as = matches!(statement.spec, StatementSpec::CreateTableAs(_));
    let header_kind = if table_as {
        Token::Table
    } else {
        Token::Materialized
    };
    let header = find_kind(tokens, depths, body_start + 1, end, base_depth, header_kind)
        .ok_or_else(|| {
            FormatDiagnostic::Ownership("CREATE AS has no relation kind token".into())
        })?;
    let view = if table_as {
        header
    } else {
        find_kind(tokens, depths, header + 1, end, base_depth, Token::View).ok_or_else(|| {
            FormatDiagnostic::Ownership("CREATE MATERIALIZED VIEW has no VIEW token".into())
        })?
    };
    require_presence(
        "CREATE MATERIALIZED VIEW",
        "IF NOT EXISTS clause",
        has_sequence(
            tokens,
            depths,
            view + 1,
            end,
            base_depth,
            &[Token::IfP, Token::Not, Token::Exists],
        ),
        spec.if_not_exists,
    )?;
    let as_index =
        find_kind(tokens, depths, view + 1, end, base_depth, Token::As).ok_or_else(|| {
            FormatDiagnostic::Ownership("CREATE MATERIALIZED VIEW has no AS clause".into())
        })?;
    use pg_query::protobuf::OnCommitAction;
    let on_commit: &[Token] = match spec.on_commit {
        OnCommitAction::OncommitNoop => &[],
        OnCommitAction::OncommitDrop => &[Token::On, Token::Commit, Token::Drop],
        OnCommitAction::OncommitDeleteRows => {
            &[Token::On, Token::Commit, Token::DeleteP, Token::Rows]
        }
        OnCommitAction::OncommitPreserveRows => {
            &[Token::On, Token::Commit, Token::Preserve, Token::Rows]
        }
        OnCommitAction::Undefined => {
            return Err(FormatDiagnostic::Ownership(
                "unknown CREATE AS ON COMMIT mode".into(),
            ));
        }
    };
    if !on_commit.is_empty()
        && !has_sequence(tokens, depths, view + 1, as_index, base_depth, on_commit)
    {
        return Err(FormatDiagnostic::Ownership(
            "CREATE TABLE AS ON COMMIT clause disagrees with the validated AST shape".into(),
        ));
    }
    let query_start = bind_view_query_start(tokens, as_index, end)?;
    let data_clause = (query_start + 1..end).rev().find(|index| {
        depths[*index] == base_depth
            && tokens[*index].kind == Token::With
            && tokens
                .get(*index + 1)
                .is_some_and(|next| matches!(next.kind, Token::No | Token::DataP))
    });
    verify_select_shape(
        tokens,
        depths,
        query_start,
        data_clause.unwrap_or(end),
        base_depth,
        &spec.query,
        "materialized-view query",
    )?;

    let using = find_kind(tokens, depths, view + 1, as_index, base_depth, Token::Using);
    require_presence(
        "CREATE MATERIALIZED VIEW",
        "USING clause",
        using.is_some(),
        spec.has_access_method,
    )?;
    let tablespace = find_kind(
        tokens,
        depths,
        view + 1,
        as_index,
        base_depth,
        Token::Tablespace,
    );
    require_presence(
        "CREATE MATERIALIZED VIEW",
        "TABLESPACE clause",
        tablespace.is_some(),
        spec.has_tablespace,
    )?;
    let options_keyword = find_kind(tokens, depths, view + 1, as_index, base_depth, Token::With);
    let alias_end = [using, options_keyword, tablespace, Some(as_index)]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(as_index);
    let aliases = (view + 1..alias_end)
        .find(|index| depths[*index] == base_depth && tokens[*index].kind == Token::Ascii40)
        .map(|open| {
            structure
                .matching_parenthesis(open)
                .map(|close| (open, close))
                .ok_or_else(|| {
                    FormatDiagnostic::Ownership("materialized-view alias list is unclosed".into())
                })
        })
        .transpose()?;
    require_count(
        "CREATE MATERIALIZED VIEW",
        "column alias count",
        aliases
            .map(|(open, _)| parenthesized_item_count(tokens, structure, open))
            .transpose()?
            .unwrap_or(0),
        spec.aliases,
    )?;
    let options = options_keyword
        .map(|with| bind_owned_list(tokens, structure, with, as_index, base_depth))
        .transpose()?
        .map(|(_, open, close, items)| (open, close, items.len()));
    require_count(
        "CREATE MATERIALIZED VIEW",
        "option count",
        options.map_or(0, |(_, _, count)| count),
        spec.options,
    )?;
    let actual_skip = data_clause.is_some_and(|with| {
        tokens
            .get(with + 1)
            .is_some_and(|token| token.kind == Token::No)
    });
    if spec.skip_data && !actual_skip {
        return Err(FormatDiagnostic::Ownership(
            "CREATE MATERIALIZED VIEW NO DATA ownership disagrees with the validated AST shape"
                .into(),
        ));
    }
    if !spec.skip_data && actual_skip {
        return Err(FormatDiagnostic::Ownership(
            "CREATE MATERIALIZED VIEW DATA ownership disagrees with the validated AST shape".into(),
        ));
    }
    Ok(MaterializedViewBlock {
        span: TokenSpan {
            start: statement.range.start,
            end,
            base_depth,
        },
        aliases,
        using,
        options: options.map(|(open, close, _)| (open, close)),
        tablespace,
        as_index,
        query_start,
        data_clause,
    })
}

pub(super) fn bind_values(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    statement: &StatementTokens,
    body_start: usize,
    spec: &ValuesSpec,
) -> Result<ValuesBlock, FormatDiagnostic> {
    let values = super::values::bind(tokens, structure, body_start, statement.range.end, None)?;
    if super::values::capability(&values, tokens, structure) != *spec {
        return Err(FormatDiagnostic::Ownership(
            "VALUES row/suffix ownership differs from AST".into(),
        ));
    }
    Ok(values)
}

pub(super) fn bind_create_table(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    statement: &StatementTokens,
    body_start: usize,
    spec: &CreateTableSpec,
) -> Result<CreateTableBlock, FormatDiagnostic> {
    let depths = structure.depths();
    let base = statement.base_depth;
    let end = statement.range.end;
    let table = find_kind(tokens, depths, body_start + 1, end, base, Token::Table)
        .ok_or_else(|| FormatDiagnostic::Ownership("CREATE TABLE has no TABLE token".into()))?;
    let mut identifier_tokens = Vec::new();
    for name in &spec.header_names {
        let range = bind_qualified_name(tokens, statement.range, name)?;
        identifier_tokens.extend(
            (range.start..range.end).filter(|index| {
                !tokens[*index].is_comment() && tokens[*index].kind != Token::Ascii46
            }),
        );
    }
    for (kind, name) in [
        (Token::Using, &spec.access_method),
        (Token::Tablespace, &spec.tablespace),
    ] {
        if let Some(name) = name {
            let introducer = (table + 1..end)
                .find(|index| {
                    depths[*index] == base
                        && tokens[*index].kind == kind
                        && !identifier_tokens.contains(index)
                })
                .ok_or_else(|| {
                    FormatDiagnostic::Ownership("CREATE TABLE named clause is missing".into())
                })?;
            let index = next_non_comment(tokens, introducer)
                .filter(|index| *index < end)
                .ok_or_else(|| {
                    FormatDiagnostic::Ownership("CREATE TABLE clause has no name".into())
                })?;
            if !token_matches_identifier(&tokens[index], name) {
                return Err(FormatDiagnostic::Ownership(
                    "CREATE TABLE clause name disagrees with AST".into(),
                ));
            }
            identifier_tokens.push(index);
        }
    }
    let keyword =
        |index: usize, kind| tokens[index].kind == kind && !identifier_tokens.contains(&index);
    let find_keyword =
        |kind| (table + 1..end).find(|index| depths[*index] == base && keyword(*index, kind));
    require_presence(
        "CREATE TABLE",
        "IF NOT EXISTS clause",
        has_sequence(
            tokens,
            depths,
            table + 1,
            end,
            base,
            &[Token::IfP, Token::Not, Token::Exists],
        ),
        spec.if_not_exists,
    )?;
    require_presence(
        "CREATE TABLE",
        "OF type clause",
        (table + 1..end).any(|index| {
            depths[index] == base
                && keyword(index, Token::Of)
                && previous_non_comment(tokens, index)
                    .is_none_or(|previous| tokens[previous].kind != Token::Partition)
        }),
        spec.typed_table,
    )?;
    require_presence(
        "CREATE TABLE",
        "PARTITION BY clause",
        (table + 1..end).any(|index| {
            depths[index] == base
                && keyword(index, Token::Partition)
                && next_non_comment(tokens, index)
                    .is_some_and(|next| next < end && tokens[next].kind == Token::By)
        }),
        spec.has_partition_spec,
    )?;
    require_presence(
        "CREATE TABLE",
        "PARTITION OF clause",
        (table + 1..end).any(|index| {
            depths[index] == base
                && keyword(index, Token::Partition)
                && next_non_comment(tokens, index)
                    .is_some_and(|next| next < end && tokens[next].kind == Token::Of)
        }),
        spec.has_partition_bound,
    )?;
    require_presence(
        "CREATE TABLE",
        "INHERITS clause",
        find_keyword(Token::Inherits).is_some(),
        spec.inheritance_relations > 0 && !spec.has_partition_bound,
    )?;
    require_presence(
        "CREATE TABLE",
        "USING access method",
        find_keyword(Token::Using).is_some(),
        spec.access_method.is_some(),
    )?;
    require_presence(
        "CREATE TABLE",
        "ON COMMIT clause",
        (table + 1..end).any(|index| {
            depths[index] == base
                && keyword(index, Token::On)
                && next_non_comment(tokens, index)
                    .is_some_and(|next| next < end && tokens[next].kind == Token::Commit)
        }),
        spec.has_on_commit,
    )?;
    require_presence(
        "CREATE TABLE",
        "TABLESPACE clause",
        find_keyword(Token::Tablespace).is_some(),
        spec.tablespace.is_some(),
    )?;

    let (open, close, items) = if spec.elements.is_empty() {
        (None, None, Vec::new())
    } else {
        let open = (table + 1..end)
            .find(|index| depths[*index] == base && tokens[*index].kind == Token::Ascii40)
            .ok_or_else(|| {
                FormatDiagnostic::Ownership("CREATE TABLE has no element list".into())
            })?;
        let close = structure.matching_parenthesis(open).ok_or_else(|| {
            FormatDiagnostic::Ownership("CREATE TABLE element list is unclosed".into())
        })?;
        let ranges = split_item_ranges(tokens, depths, open + 1, close, base + 1)?;
        require_count(
            "CREATE TABLE",
            "element count",
            ranges.len(),
            spec.elements.len(),
        )?;
        let items = ranges
            .into_iter()
            .zip(spec.elements.iter().copied())
            .map(|(range, kind)| {
                let checks = bind_check_predicates(
                    tokens,
                    structure,
                    range,
                    base + 1,
                    base + 1,
                    kind.check_constraints(),
                )?;
                Ok(CreateTableItem {
                    range,
                    kind,
                    checks,
                    identity: kind
                        .identity()
                        .map(|spec| {
                            super::migration_ddl::bind_identity(
                                tokens,
                                structure,
                                range,
                                base + 1,
                                spec,
                            )
                        })
                        .transpose()?,
                })
            })
            .collect::<Result<Vec<_>, FormatDiagnostic>>()?;
        (Some(open), Some(close), items)
    };

    let search_start = close.map_or(table + 1, |close| close + 1);
    let mut clauses = Vec::new();
    let mut with_candidates = Vec::new();
    for index in search_start..end {
        if depths[index] != base || identifier_tokens.contains(&index) {
            continue;
        }
        let is_clause = match tokens[index].kind {
            Token::Partition => spec.has_partition_spec,
            Token::For => spec.has_partition_bound,
            Token::Inherits => true,
            Token::Using => true,
            Token::With
                if next_non_comment(tokens, index)
                    .is_some_and(|next| next < end && tokens[next].kind == Token::Ascii40) =>
            {
                with_candidates.push(index);
                false
            }
            Token::On => next_non_comment(tokens, index)
                .is_some_and(|next| next < end && tokens[next].kind == Token::Commit),
            Token::Tablespace => true,
            _ => false,
        };
        if is_clause {
            clauses.push(index);
        }
    }
    let storage_with = (spec.options > 0)
        .then(|| with_candidates.last().copied())
        .flatten();
    if let Some(storage_with) = storage_with {
        clauses.push(storage_with);
        clauses.sort_unstable();
    }
    require_presence(
        "CREATE TABLE",
        "storage parameters",
        storage_with.is_some(),
        spec.options > 0,
    )?;

    let partition_key_open = clauses
        .iter()
        .copied()
        .find(|&index| tokens[index].kind == Token::Partition)
        .and_then(|partition| next_non_comment(tokens, partition))
        .filter(|&by| tokens[by].kind == Token::By)
        .and_then(|by| next_non_comment(tokens, by))
        .and_then(|strategy| next_non_comment(tokens, strategy))
        .filter(|&open| open < end && tokens[open].kind == Token::Ascii40);
    require_presence(
        "CREATE TABLE",
        "partition key list",
        partition_key_open.is_some(),
        spec.has_partition_spec,
    )?;

    Ok(CreateTableBlock {
        span: TokenSpan {
            start: statement.range.start,
            end,
            base_depth: base,
        },
        open,
        close,
        items,
        clauses,
        identifier_tokens,
        grammar_tokens: (body_start..table)
            .filter(|index| tokens[*index].kind == Token::Global)
            .chain(partition_key_open)
            .collect(),
    })
}

pub(super) fn bind_create_index(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    statement: &StatementTokens,
    body_start: usize,
    spec: &CreateIndexSpec,
) -> Result<CreateIndexBlock, FormatDiagnostic> {
    let depths = structure.depths();
    let base = statement.base_depth;
    let index = find_kind(
        tokens,
        depths,
        body_start + 1,
        statement.range.end,
        base,
        Token::Index,
    )
    .ok_or_else(|| FormatDiagnostic::Ownership("CREATE INDEX has no INDEX token".into()))?;
    require_presence(
        "CREATE INDEX",
        "UNIQUE modifier",
        find_kind(tokens, depths, body_start + 1, index, base, Token::Unique).is_some(),
        spec.unique,
    )?;
    require_presence(
        "CREATE INDEX",
        "CONCURRENTLY modifier",
        find_kind(
            tokens,
            depths,
            body_start + 1,
            statement.range.end,
            base,
            Token::Concurrently,
        )
        .is_some(),
        spec.concurrent,
    )?;
    require_presence(
        "CREATE INDEX",
        "IF NOT EXISTS clause",
        has_sequence(
            tokens,
            depths,
            index + 1,
            statement.range.end,
            base,
            &[Token::IfP, Token::Not, Token::Exists],
        ),
        spec.if_not_exists,
    )?;
    let on = find_kind(
        tokens,
        depths,
        index + 1,
        statement.range.end,
        base,
        Token::On,
    )
    .ok_or_else(|| FormatDiagnostic::Ownership("CREATE INDEX has no ON clause".into()))?;
    let key_open = (on + 1..statement.range.end)
        .find(|candidate| depths[*candidate] == base && tokens[*candidate].kind == Token::Ascii40)
        .ok_or_else(|| FormatDiagnostic::Ownership("CREATE INDEX has no key list".into()))?;
    let key_close = structure
        .matching_parenthesis(key_open)
        .ok_or_else(|| FormatDiagnostic::Ownership("CREATE INDEX key list is unclosed".into()))?;
    let key_items = split_item_ranges(tokens, depths, key_open + 1, key_close, base + 1)?;
    require_count(
        "CREATE INDEX",
        "key item count",
        key_items.len(),
        spec.key_items,
    )?;

    let include_index = find_kind(
        tokens,
        depths,
        key_close + 1,
        statement.range.end,
        base,
        Token::Include,
    );
    let include = include_index
        .map(|include| bind_owned_list(tokens, structure, include, statement.range.end, base))
        .transpose()?;
    require_count(
        "CREATE INDEX",
        "INCLUDE item count",
        include.as_ref().map_or(0, |(_, _, _, items)| items.len()),
        spec.include_items,
    )?;

    let with_index = find_kind(
        tokens,
        depths,
        key_close + 1,
        statement.range.end,
        base,
        Token::With,
    );
    let with_options = with_index
        .map(|with| bind_owned_list(tokens, structure, with, statement.range.end, base))
        .transpose()?;
    require_count(
        "CREATE INDEX",
        "storage parameter count",
        with_options
            .as_ref()
            .map_or(0, |(_, _, _, items)| items.len()),
        spec.options,
    )?;

    let tablespace = find_kind(
        tokens,
        depths,
        key_close + 1,
        statement.range.end,
        base,
        Token::Tablespace,
    );
    let where_clause = find_kind(
        tokens,
        depths,
        key_close + 1,
        statement.range.end,
        base,
        Token::Where,
    );
    require_presence(
        "CREATE INDEX",
        "TABLESPACE clause",
        tablespace.is_some(),
        spec.has_tablespace,
    )?;
    require_presence(
        "CREATE INDEX",
        "WHERE clause",
        where_clause.is_some(),
        spec.has_where,
    )?;

    Ok(CreateIndexBlock {
        span: TokenSpan {
            start: statement.range.start,
            end: statement.range.end,
            base_depth: base,
        },
        key_open,
        key_close,
        key_items,
        include,
        with_options,
        tablespace,
        where_clause,
    })
}

fn bind_qualified_name(
    tokens: &[SqlToken<'_>],
    range: TokenRange,
    spec: &QualifiedNameSpec,
) -> Result<TokenRange, FormatDiagnostic> {
    let error =
        || FormatDiagnostic::Ownership("qualified name disagrees with its AST owner".into());
    let start = (range.start..range.end)
        .find(|index| tokens[*index].start == spec.location)
        .ok_or_else(error)?;
    if spec.names.is_empty() {
        return Err(error());
    }
    let mut end = start;
    for (part, name) in spec.names.iter().enumerate() {
        if part > 0 {
            let dot = next_non_comment(tokens, end)
                .filter(|index| *index < range.end && tokens[*index].kind == Token::Ascii46)
                .ok_or_else(error)?;
            end = next_non_comment(tokens, dot)
                .filter(|index| *index < range.end)
                .ok_or_else(error)?;
        }
        if !token_matches_identifier(&tokens[end], name) {
            return Err(error());
        }
    }
    TokenRange::new(start, end + 1)
}

pub(super) fn bind_alter_table(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    statement: &StatementTokens,
    body_start: usize,
    spec: &AlterTableSpec,
) -> Result<AlterTableBlock, FormatDiagnostic> {
    let depths = structure.depths();
    let base = statement.base_depth;
    let table = find_kind(
        tokens,
        depths,
        body_start + 1,
        statement.range.end,
        base,
        Token::Table,
    )
    .ok_or_else(|| FormatDiagnostic::Ownership("ALTER TABLE has no TABLE token".into()))?;
    let relation = bind_qualified_name(tokens, statement.range, &spec.relation)?;
    let relation_start = relation.start;
    let mut relation_end = relation.end - 1;
    require_presence(
        "ALTER TABLE",
        "IF EXISTS clause",
        has_sequence(
            tokens,
            depths,
            table + 1,
            relation_start,
            base,
            &[Token::IfP, Token::Exists],
        ),
        spec.if_exists,
    )?;
    if let Some(open) = structure
        .ancestor_parentheses(relation_start)
        .find(|open| depths[*open] == base)
    {
        relation_end = structure.matching_parenthesis(open).ok_or_else(|| {
            FormatDiagnostic::Ownership("ALTER TABLE ONLY relation is unclosed".into())
        })?;
    }
    let mut action_start = next_non_comment(tokens, relation_end)
        .filter(|index| *index < statement.range.end)
        .ok_or_else(|| FormatDiagnostic::Ownership("ALTER TABLE has no action".into()))?;
    if tokens[action_start].kind == Token::Ascii42 {
        action_start = next_non_comment(tokens, action_start)
            .filter(|index| *index < statement.range.end)
            .ok_or_else(|| {
                FormatDiagnostic::Ownership("ALTER TABLE has no action after *".into())
            })?;
    }
    let ranges = split_item_ranges(tokens, depths, action_start, statement.range.end, base)?;
    require_count(
        "ALTER TABLE",
        "action count",
        ranges.len(),
        spec.actions.len(),
    )?;
    let mut identifier_tokens = Vec::new();
    let mut grammar_tokens = Vec::new();
    let actions = ranges
        .into_iter()
        .zip(&spec.actions)
        .map(|(range, action)| {
            let first = (range.start..range.end)
                .find(|index| !tokens[*index].is_comment())
                .ok_or_else(|| FormatDiagnostic::Ownership("ALTER TABLE action is empty".into()))?;
            grammar_tokens.push(first);
            if action.trailing_keyword {
                let last = (first..range.end)
                    .rev()
                    .find(|index| {
                        !tokens[*index].is_comment() && tokens[*index].kind != Token::Ascii44
                    })
                    .expect("action has its introducer");
                if (tokens[last].kind == Token::Ident && !tokens[last].text.starts_with('"'))
                    || tokens[last].keyword_kind != pg_query::protobuf::KeywordKind::NoKeyword
                {
                    grammar_tokens.push(last);
                }
            }
            let mut prefix_end = first;
            for expected in action.target_prefix {
                prefix_end = next_non_comment(tokens, prefix_end)
                    .filter(|index| *index < range.end && tokens[*index].kind == *expected)
                    .ok_or_else(|| {
                        FormatDiagnostic::Ownership(
                            "ALTER TABLE target prefix differs from AST".into(),
                        )
                    })?;
                grammar_tokens.push(prefix_end);
            }
            grammar_tokens.extend(
                (prefix_end + 1..range.end)
                    .filter(|index| action.grammar_keywords.contains(&tokens[*index].kind)),
            );
            if let Some(name) = &action.target_name {
                identifier_tokens.push(bind_alter_target(tokens, range, prefix_end, name)?);
            }
            let relation_options = action
                .relation_options
                .map(|expected_items| {
                    let open = (range.start..range.end)
                        .find(|index| {
                            depths[*index] == base && tokens[*index].kind == Token::Ascii40
                        })
                        .ok_or_else(|| {
                            FormatDiagnostic::Ownership(
                                "ALTER TABLE relation options have no opening parenthesis".into(),
                            )
                        })?;
                    let close = structure.matching_parenthesis(open).ok_or_else(|| {
                        FormatDiagnostic::Ownership(
                            "ALTER TABLE relation options are unclosed".into(),
                        )
                    })?;
                    if close >= range.end {
                        return Err(FormatDiagnostic::Ownership(
                            "ALTER TABLE relation options escape their action range".into(),
                        ));
                    }
                    let items = split_item_ranges(tokens, depths, open + 1, close, base + 1)?;
                    require_count(
                        "ALTER TABLE",
                        "relation option count",
                        items.len(),
                        expected_items,
                    )?;
                    Ok(AlterTableOptionList { close, items })
                })
                .transpose()?;
            Ok(AlterTableAction {
                range,
                group: action.group,
                identity: action
                    .identity
                    .map(|spec| {
                        super::migration_ddl::bind_identity(tokens, structure, range, base, spec)
                    })
                    .transpose()?,
                relation_options,
                foreign_key_clauses: action
                    .foreign_key
                    .map(|spec| {
                        super::migration_ddl::bind_foreign_key(tokens, structure, range, base, spec)
                    })
                    .transpose()?
                    .unwrap_or_default(),
                checks: bind_check_predicates(
                    tokens,
                    structure,
                    range,
                    base,
                    base + 1,
                    action.check_constraints,
                )?,
            })
        })
        .collect::<Result<Vec<_>, FormatDiagnostic>>()?;
    Ok(AlterTableBlock {
        span: TokenSpan {
            start: statement.range.start,
            end: statement.range.end,
            base_depth: base,
        },
        actions,
        identifier_tokens,
        grammar_tokens,
    })
}

fn bind_alter_target(
    tokens: &[SqlToken<'_>],
    range: TokenRange,
    introducer: usize,
    name: &str,
) -> Result<usize, FormatDiagnostic> {
    let mut syntax = (introducer..range.end).filter(|index| !tokens[*index].is_comment());
    let error =
        || FormatDiagnostic::Ownership("ALTER TABLE action target disagrees with the AST".into());
    syntax.next().ok_or_else(error)?;
    let mut target = syntax.next().ok_or_else(error)?;
    if matches!(tokens[target].kind, Token::Column | Token::Constraint) {
        target = syntax.next().ok_or_else(error)?;
    }
    if tokens[target].kind == Token::IfP {
        let exists = syntax.next().ok_or_else(error)?;
        if tokens[exists].kind != Token::Exists {
            return Err(error());
        }
        target = syntax.next().ok_or_else(error)?;
    }
    if !token_matches_identifier(&tokens[target], name) {
        return Err(error());
    }
    Ok(target)
}

fn bind_check_predicates(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    range: TokenRange,
    depth: usize,
    indent: usize,
    expected: usize,
) -> Result<Vec<CheckPredicateBlock>, FormatDiagnostic> {
    let checks = (range.start..range.end)
        .filter(|index| structure.depth(*index) == depth && tokens[*index].kind == Token::Check)
        .map(|introducer| {
            let open = (introducer + 1..range.end)
                .find(|index| !tokens[*index].is_comment())
                .filter(|index| {
                    structure.depth(*index) == depth && tokens[*index].kind == Token::Ascii40
                })
                .ok_or_else(|| {
                    FormatDiagnostic::Ownership(
                        "AST-validated CHECK constraint has no opening parenthesis".into(),
                    )
                })?;
            let close = structure.matching_parenthesis(open).ok_or_else(|| {
                FormatDiagnostic::Ownership(
                    "AST-validated CHECK constraint has no closing parenthesis".into(),
                )
            })?;
            if close >= range.end {
                return Err(FormatDiagnostic::Ownership(
                    "CHECK constraint escapes its validated owner".into(),
                ));
            }
            Ok(CheckPredicateBlock {
                introducer,
                open,
                close,
                indent,
            })
        })
        .collect::<Result<Vec<_>, FormatDiagnostic>>()?;
    require_count("CHECK", "constraint count", checks.len(), expected)?;
    Ok(checks)
}

pub(super) fn bind_with_block(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    statement: &StatementTokens,
    body_start: usize,
    specs: &[CteStatementSpec],
) -> Result<WithBlock, FormatDiagnostic> {
    let base_depth = statement.base_depth;
    let mut definitions = Vec::new();
    for index in statement.range.start + 1..body_start {
        if structure.depth(index) != base_depth || tokens[index].kind != Token::As {
            continue;
        }
        let Some(open) = (index + 1..body_start).take(5).find(|candidate| {
            structure.depth(*candidate) == base_depth && tokens[*candidate].kind == Token::Ascii40
        }) else {
            continue;
        };
        let close = structure.matching_parenthesis(open).ok_or_else(|| {
            FormatDiagnostic::Ownership("WITH definition has no closing parenthesis".into())
        })?;
        if close >= body_start {
            return Err(FormatDiagnostic::Ownership(
                "WITH definition overlaps statement body".into(),
            ));
        }
        definitions.push((open, close));
    }
    if definitions.is_empty() {
        return Err(FormatDiagnostic::Ownership(
            "supported WITH clause has no CTE definitions".into(),
        ));
    }
    require_count(
        "WITH",
        "CTE definition count",
        definitions.len(),
        specs.len(),
    )?;
    let mut identifier_tokens = Vec::new();
    let mut header_start = statement.range.start + 1;
    for (spec, &(open, close)) in specs.iter().zip(&definitions) {
        let as_index = (header_start..open)
            .rev()
            .find(|index| structure.depth(*index) == base_depth && tokens[*index].kind == Token::As)
            .ok_or_else(|| {
                FormatDiagnostic::Ownership("WITH definition has no bound AS keyword".into())
            })?;
        identifier_tokens.push(bind_expected_name(
            tokens,
            header_start,
            as_index,
            &spec.name,
            "CTE name",
        )?);
        if !spec.columns.is_empty() {
            let columns_open = (header_start..as_index)
                .find(|index| tokens[*index].kind == Token::Ascii40)
                .ok_or_else(|| {
                    FormatDiagnostic::Ownership(
                        "CTE column aliases have no opening parenthesis".into(),
                    )
                })?;
            identifier_tokens.extend(bind_parenthesized_names(
                tokens,
                structure,
                columns_open,
                &spec.columns,
                "CTE column aliases",
            )?);
        }
        header_start = close + 1;
    }
    Ok(WithBlock {
        with_index: statement.range.start,
        definitions,
        body_start,
        base_depth,
        identifier_tokens,
    })
}

pub(super) fn bind_insert(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    statement: &StatementTokens,
    body_start: usize,
    spec: &InsertSpec,
) -> Result<InsertBlock, FormatDiagnostic> {
    let depths = structure.depths();
    let base_depth = statement.base_depth;
    let end = statement.range.end;
    let returning = find_kind(
        tokens,
        depths,
        body_start + 1,
        end,
        base_depth,
        Token::Returning,
    );
    let conflict_start = (body_start + 1..returning.unwrap_or(end)).find(|index| {
        depths[*index] == base_depth
            && tokens[*index].kind == Token::On
            && tokens
                .get(*index + 1)
                .is_some_and(|next| next.kind == Token::Conflict)
    });
    let source_end = conflict_start.or(returning).unwrap_or(end);
    let overriding = find_kind(
        tokens,
        depths,
        body_start + 1,
        source_end,
        base_depth,
        Token::Overriding,
    );
    let values = find_kind(
        tokens,
        depths,
        body_start + 1,
        source_end,
        base_depth,
        Token::Values,
    );
    let default = find_kind(
        tokens,
        depths,
        body_start + 1,
        source_end,
        base_depth,
        Token::Default,
    );
    let query_start = (body_start + 1..source_end)
        .find(|index| depths[*index] == base_depth && tokens[*index].kind == Token::Select);
    let source = match (default, values, query_start) {
        (Some(default), Some(values), _) if default + 1 == values => {
            InsertSource::DefaultValues { default }
        }
        (_, Some(keyword), _) => InsertSource::Values { keyword },
        (_, None, Some(start)) => InsertSource::Query { start },
        _ => {
            return Err(FormatDiagnostic::Ownership(
                "supported INSERT has no bound source".into(),
            ));
        }
    };
    let source_start = match source {
        InsertSource::Values { keyword } => keyword,
        InsertSource::DefaultValues { default, .. } => default,
        InsertSource::Query { start } => start,
    };
    let target_open = (body_start + 1..source_start).find(|index| {
        depths[*index] == base_depth
            && tokens[*index].kind == Token::Ascii40
            && structure
                .matching_parenthesis(*index)
                .is_some_and(|close| close < source_start)
    });
    let rows = values
        .map(|keyword| {
            (keyword + 1..source_end)
                .filter(|index| {
                    depths[*index] == base_depth
                        && tokens[*index].kind == Token::Ascii40
                        && structure
                            .matching_parenthesis(*index)
                            .is_some_and(|close| close < source_end)
                })
                .filter_map(|open| {
                    structure
                        .matching_parenthesis(open)
                        .map(|close| (open, close))
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let on_conflict = conflict_start
        .map(|conflict| bind_on_conflict(tokens, structure, conflict, returning.unwrap_or(end)))
        .transpose()?;

    let target_columns = target_open
        .map(|open| parenthesized_item_count(tokens, structure, open))
        .transpose()?
        .unwrap_or(0);
    require_count(
        "INSERT",
        "target-column count",
        target_columns,
        spec.target_columns,
    )?;
    let actual_override = bound_override(tokens, overriding)?;
    if actual_override != spec.overriding {
        return Err(FormatDiagnostic::Ownership(format!(
            "INSERT OVERRIDING ownership disagrees with the validated AST shape: expected {:?}, found {:?}",
            spec.overriding, actual_override
        )));
    }
    match (spec.source, source) {
        (InsertSourceSpec::DefaultValues, InsertSource::DefaultValues { .. }) => {}
        (
            InsertSourceSpec::Query {
                set_operations: expected,
            },
            InsertSource::Query { start },
        ) => {
            require_count(
                "INSERT source query",
                "set-operation count",
                set_operation_count(tokens, depths, start, source_end, base_depth),
                expected,
            )?;
        }
        (InsertSourceSpec::Values { rows: expected }, InsertSource::Values { .. }) => {
            require_count("INSERT", "VALUES row count", rows.len(), expected)?;
        }
        (expected, actual) => {
            return Err(FormatDiagnostic::Ownership(format!(
                "INSERT source ownership disagrees with the validated AST shape: expected {expected:?}, found {actual:?}"
            )));
        }
    }
    require_presence(
        "INSERT",
        "ON CONFLICT clause",
        on_conflict.is_some(),
        spec.conflict.is_some(),
    )?;
    if let (Some(expected), Some(actual)) = (spec.conflict, on_conflict) {
        require_presence(
            "ON CONFLICT",
            "target",
            actual.target_open.is_some() || actual.target_constraint,
            expected.has_target,
        )?;
        require_presence(
            "ON CONFLICT",
            "target WHERE",
            actual.target_where.is_some(),
            expected.has_target_where,
        )?;
        match expected.action {
            ConflictActionSpec::Nothing => {
                require_presence("ON CONFLICT", "DO UPDATE action", actual.update, false)?;
            }
            ConflictActionSpec::Update {
                assignments,
                has_where,
            } => {
                require_presence("ON CONFLICT", "DO UPDATE action", actual.update, true)?;
                let set = actual.set.ok_or_else(|| {
                    FormatDiagnostic::Ownership(
                        "validated ON CONFLICT DO UPDATE has no bound SET clause".into(),
                    )
                })?;
                let assignment_end = actual.action_where.unwrap_or(actual.end);
                require_count(
                    "ON CONFLICT",
                    "assignment count",
                    item_count(tokens, depths, set + 1, assignment_end, base_depth),
                    assignments,
                )?;
                require_presence(
                    "ON CONFLICT",
                    "action WHERE",
                    actual.action_where.is_some(),
                    has_where,
                )?;
            }
        }
    }
    let returning_items = returning
        .map(|index| item_count(tokens, depths, index + 1, end, base_depth))
        .unwrap_or(0);
    require_count(
        "INSERT",
        "RETURNING item count",
        returning_items,
        spec.returning_items,
    )?;
    let mut identifier_tokens = bind_optional_alias(
        tokens,
        body_start + 1,
        target_open.unwrap_or(source_start),
        spec.target_alias.as_deref(),
        "INSERT target alias",
    )?;
    identifier_tokens.extend(bind_result_aliases(
        tokens,
        depths,
        returning.map(|index| index + 1),
        end,
        base_depth,
        &spec.returning_aliases,
        "INSERT RETURNING",
    )?);
    if let Some(open) = target_open {
        if let Some(close) = structure.matching_parenthesis(open) {
            for (idx, token) in tokens.iter().enumerate().take(close).skip(open + 1) {
                if !token.is_comment() && token.kind != Token::Ascii44 {
                    identifier_tokens.push(idx);
                }
            }
        }
    }
    if let Some(ref conflict) = on_conflict {
        if let Some(open) = conflict.target_open {
            if let Some(close) = structure.matching_parenthesis(open) {
                for (idx, token) in tokens.iter().enumerate().take(close).skip(open + 1) {
                    if !token.is_comment() && token.kind != Token::Ascii44 {
                        identifier_tokens.push(idx);
                    }
                }
            }
        }
    }

    Ok(InsertBlock {
        span: TokenSpan {
            start: statement.range.start,
            end,
            base_depth,
        },
        body_start,
        target_open,
        overriding,
        source,
        rows,
        on_conflict,
        returning,
        identifier_tokens,
    })
}

fn bind_on_conflict(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    conflict: usize,
    boundary: usize,
) -> Result<OnConflictBlock, FormatDiagnostic> {
    let depths = structure.depths();
    let base_depth = depths[conflict];
    let action = find_kind(
        tokens,
        depths,
        conflict + 2,
        boundary,
        base_depth,
        Token::Do,
    )
    .ok_or_else(|| FormatDiagnostic::Ownership("ON CONFLICT has no DO action".into()))?;
    let target_open = (conflict + 2..action).find(|index| {
        depths[*index] == base_depth
            && tokens[*index].kind == Token::Ascii40
            && structure
                .matching_parenthesis(*index)
                .is_some_and(|close| close < action)
    });
    let target_constraint = find_kind(
        tokens,
        depths,
        conflict + 2,
        action,
        base_depth,
        Token::Constraint,
    )
    .is_some();
    let target_where = find_kind(
        tokens,
        depths,
        conflict + 2,
        action,
        base_depth,
        Token::Where,
    );
    let update = tokens
        .get(action + 1)
        .is_some_and(|token| token.kind == Token::Update);
    let set = if update {
        Some(
            find_kind(tokens, depths, action + 1, boundary, base_depth, Token::Set).ok_or_else(
                || FormatDiagnostic::Ownership("ON CONFLICT DO UPDATE has no SET clause".into()),
            )?,
        )
    } else {
        None
    };
    let action_where =
        set.and_then(|set| find_kind(tokens, depths, set + 1, boundary, base_depth, Token::Where));
    Ok(OnConflictBlock {
        start: conflict,
        target_open,
        target_constraint,
        target_where,
        action,
        update,
        set,
        action_where,
        end: boundary,
    })
}

pub(super) fn bind_update(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    statement: &StatementTokens,
    body_start: usize,
    spec: &UpdateSpec,
) -> Result<UpdateBlock, FormatDiagnostic> {
    let depths = structure.depths();
    let base_depth = statement.base_depth;
    let end = statement.range.end;
    let set = find_kind(tokens, depths, body_start + 1, end, base_depth, Token::Set)
        .ok_or_else(|| FormatDiagnostic::Ownership("supported UPDATE has no SET clause".into()))?;
    let where_clause = find_kind(tokens, depths, set + 1, end, base_depth, Token::Where);
    let returning = find_kind(tokens, depths, set + 1, end, base_depth, Token::Returning);
    let from_index = if spec.from.items.is_empty() {
        None
    } else {
        find_from_clause(
            tokens,
            depths,
            set + 1,
            where_clause.or(returning).unwrap_or(end),
            base_depth,
        )
    };
    let assignment_end = [from_index, where_clause, returning]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(end);

    require_count(
        "UPDATE",
        "assignment count",
        item_count(tokens, depths, set + 1, assignment_end, base_depth),
        spec.assignments,
    )?;
    let from = match from_index {
        Some(from) => Some(bind_relation_source(
            tokens,
            structure,
            from,
            where_clause.or(returning).unwrap_or(end),
            base_depth,
            &spec.from,
            "UPDATE FROM",
        )?),
        None if spec.from.items.is_empty() => None,
        None => {
            return Err(FormatDiagnostic::Ownership(
                "UPDATE FROM ownership disagrees with the validated AST shape".into(),
            ));
        }
    };
    require_presence(
        "UPDATE",
        "WHERE clause",
        where_clause.is_some(),
        spec.has_where,
    )?;
    require_count(
        "UPDATE",
        "RETURNING item count",
        returning
            .map(|index| item_count(tokens, depths, index + 1, end, base_depth))
            .unwrap_or(0),
        spec.returning_items,
    )?;
    let mut identifier_tokens = bind_optional_alias(
        tokens,
        body_start + 1,
        set,
        spec.target_alias.as_deref(),
        "UPDATE target alias",
    )?;
    identifier_tokens.extend(bind_result_aliases(
        tokens,
        depths,
        returning.map(|index| index + 1),
        end,
        base_depth,
        &spec.returning_aliases,
        "UPDATE RETURNING",
    )?);
    let items = split_item_ranges(tokens, depths, set + 1, assignment_end, base_depth)?;
    for item in items {
        if let Some(eq_idx) = (item.start..item.end).find(|idx| tokens[*idx].kind == Token::Ascii61)
        {
            for (idx, token) in tokens.iter().enumerate().take(eq_idx).skip(item.start) {
                if !token.is_comment() {
                    identifier_tokens.push(idx);
                }
            }
        }
    }

    Ok(UpdateBlock {
        span: TokenSpan {
            start: statement.range.start,
            end,
            base_depth,
        },
        body_start,
        set,
        from,
        where_clause,
        returning,
        identifier_tokens,
    })
}

pub(super) fn bind_delete(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    statement: &StatementTokens,
    body_start: usize,
    spec: &DeleteSpec,
) -> Result<DeleteBlock, FormatDiagnostic> {
    let depths = structure.depths();
    let base_depth = statement.base_depth;
    let end = statement.range.end;
    let using_index = find_kind(
        tokens,
        depths,
        body_start + 1,
        end,
        base_depth,
        Token::Using,
    );
    let where_clause = find_kind(
        tokens,
        depths,
        body_start + 1,
        end,
        base_depth,
        Token::Where,
    );
    let returning = find_kind(
        tokens,
        depths,
        body_start + 1,
        end,
        base_depth,
        Token::Returning,
    );

    let using = match using_index {
        Some(using) => Some(bind_relation_source(
            tokens,
            structure,
            using,
            where_clause.or(returning).unwrap_or(end),
            base_depth,
            &spec.using,
            "DELETE USING",
        )?),
        None if spec.using.items.is_empty() => None,
        None => {
            return Err(FormatDiagnostic::Ownership(
                "DELETE USING ownership disagrees with the validated AST shape".into(),
            ));
        }
    };
    require_presence(
        "DELETE",
        "WHERE clause",
        where_clause.is_some(),
        spec.has_where,
    )?;
    require_count(
        "DELETE",
        "RETURNING item count",
        returning
            .map(|index| item_count(tokens, depths, index + 1, end, base_depth))
            .unwrap_or(0),
        spec.returning_items,
    )?;
    let target_end = [using_index, where_clause, returning]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(end);
    let mut identifier_tokens = bind_optional_alias(
        tokens,
        body_start + 1,
        target_end,
        spec.target_alias.as_deref(),
        "DELETE target alias",
    )?;
    identifier_tokens.extend(bind_result_aliases(
        tokens,
        depths,
        returning.map(|index| index + 1),
        end,
        base_depth,
        &spec.returning_aliases,
        "DELETE RETURNING",
    )?);

    Ok(DeleteBlock {
        span: TokenSpan {
            start: statement.range.start,
            end,
            base_depth,
        },
        body_start,
        using,
        where_clause,
        returning,
        identifier_tokens,
    })
}

pub(super) fn bind_merge(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    statement: &StatementTokens,
    body_start: usize,
    spec: &MergeSpec,
) -> Result<MergeBlock, FormatDiagnostic> {
    let depths = structure.depths();
    let base_depth = statement.base_depth;
    let end = statement.range.end;
    let returning = find_kind(
        tokens,
        depths,
        body_start + 1,
        end,
        base_depth,
        Token::Returning,
    );
    let boundary = returning.unwrap_or(end);
    let using = find_kind(
        tokens,
        depths,
        body_start + 1,
        boundary,
        base_depth,
        Token::Using,
    )
    .ok_or_else(|| FormatDiagnostic::Ownership("supported MERGE has no USING clause".into()))?;
    let branch_starts = outside_case_indices(tokens, using + 1, boundary)
        .filter(|&index| depths[index] == base_depth && tokens[index].kind == Token::When)
        .collect::<Vec<_>>();
    let first_when = branch_starts
        .first()
        .copied()
        .ok_or_else(|| FormatDiagnostic::Ownership("supported MERGE has no WHEN branch".into()))?;
    let on = (using + 1..first_when)
        .rev()
        .find(|index| depths[*index] == base_depth && tokens[*index].kind == Token::On)
        .ok_or_else(|| FormatDiagnostic::Ownership("supported MERGE has no ON clause".into()))?;
    let source = bind_relation_source(
        tokens,
        structure,
        using,
        on,
        base_depth,
        &spec.source,
        "MERGE USING",
    )?;

    let mut branches = Vec::with_capacity(branch_starts.len());
    for (position, start) in branch_starts.iter().copied().enumerate() {
        let branch_end = branch_starts.get(position + 1).copied().unwrap_or(boundary);
        let then = outside_case_indices(tokens, start + 1, branch_end)
            .find(|&index| depths[index] == base_depth && tokens[index].kind == Token::Then)
            .ok_or_else(|| FormatDiagnostic::Ownership("MERGE branch has no THEN".into()))?;
        let condition = find_kind(tokens, depths, start + 1, then, base_depth, Token::And);
        let action_start = next_non_comment(tokens, then)
            .filter(|&index| index < branch_end)
            .ok_or_else(|| FormatDiagnostic::Ownership("MERGE branch has no action".into()))?;
        let action = match tokens.get(action_start).map(|token| token.kind) {
            Some(Token::DeleteP) => MergeAction::Delete,
            Some(Token::Update) => MergeAction::Update {
                set: find_kind(
                    tokens,
                    depths,
                    action_start + 1,
                    branch_end,
                    base_depth,
                    Token::Set,
                )
                .ok_or_else(|| {
                    FormatDiagnostic::Ownership("MERGE UPDATE action has no SET clause".into())
                })?,
            },
            Some(Token::Insert) => {
                let values = find_kind(
                    tokens,
                    depths,
                    action_start + 1,
                    branch_end,
                    base_depth,
                    Token::Values,
                )
                .ok_or_else(|| {
                    FormatDiagnostic::Ownership("MERGE INSERT action has no VALUES clause".into())
                })?;
                let target_open = (action_start + 1..values).find(|index| {
                    depths[*index] == base_depth
                        && tokens[*index].kind == Token::Ascii40
                        && structure
                            .matching_parenthesis(*index)
                            .is_some_and(|close| close < values)
                });
                let overriding = find_kind(
                    tokens,
                    depths,
                    action_start + 1,
                    values,
                    base_depth,
                    Token::Overriding,
                );
                let values_open = (values + 1..branch_end)
                    .find(|index| {
                        depths[*index] == base_depth && tokens[*index].kind == Token::Ascii40
                    })
                    .ok_or_else(|| {
                        FormatDiagnostic::Ownership(
                            "MERGE INSERT VALUES has no parenthesized row".into(),
                        )
                    })?;
                MergeAction::Insert {
                    target_open,
                    overriding,
                    values,
                    values_open,
                }
            }
            Some(Token::Do)
                if next_non_comment(tokens, action_start).is_some_and(|index| {
                    index < branch_end && tokens[index].kind == Token::Nothing
                }) =>
            {
                MergeAction::Nothing
            }
            _ => {
                return Err(FormatDiagnostic::Ownership(
                    "unsupported MERGE action token ownership".into(),
                ));
            }
        };
        branches.push(MergeBranch {
            start,
            condition,
            then,
            action,
            end: branch_end,
        });
    }

    require_count("MERGE", "branch count", branches.len(), spec.branches.len())?;
    for (position, (actual, expected)) in branches.iter().zip(&spec.branches).enumerate() {
        require_presence(
            &format!("MERGE branch {position}"),
            "condition",
            actual.condition.is_some(),
            expected.has_condition,
        )?;
        match (actual.action, expected.action) {
            (MergeAction::Delete, MergeActionSpec::Delete)
            | (MergeAction::Nothing, MergeActionSpec::Nothing) => {}
            (MergeAction::Update { set }, MergeActionSpec::Update { assignments }) => {
                require_count(
                    &format!("MERGE branch {position}"),
                    "UPDATE assignment count",
                    item_count(tokens, depths, set + 1, actual.end, base_depth),
                    assignments,
                )?;
            }
            (
                MergeAction::Insert {
                    target_open,
                    overriding,
                    values_open,
                    ..
                },
                MergeActionSpec::Insert {
                    target_columns,
                    values,
                    overriding: expected_override,
                },
            ) => {
                require_count(
                    &format!("MERGE branch {position}"),
                    "INSERT target-column count",
                    target_open
                        .map(|open| parenthesized_item_count(tokens, structure, open))
                        .transpose()?
                        .unwrap_or(0),
                    target_columns,
                )?;
                require_count(
                    &format!("MERGE branch {position}"),
                    "INSERT value count",
                    parenthesized_item_count(tokens, structure, values_open)?,
                    values,
                )?;
                let actual_override = bound_override(tokens, overriding)?;
                if actual_override != expected_override {
                    return Err(FormatDiagnostic::Ownership(format!(
                        "MERGE branch {position} OVERRIDING ownership disagrees with the validated AST shape: expected {expected_override:?}, found {actual_override:?}"
                    )));
                }
            }
            (actual, expected) => {
                return Err(FormatDiagnostic::Ownership(format!(
                    "MERGE branch {position} action ownership disagrees with the validated AST shape: expected {expected:?}, found {actual:?}"
                )));
            }
        }
    }
    require_count(
        "MERGE",
        "RETURNING item count",
        returning
            .map(|index| item_count(tokens, depths, index + 1, end, base_depth))
            .unwrap_or(0),
        spec.returning_items,
    )?;
    let mut identifier_tokens = bind_optional_alias(
        tokens,
        body_start + 1,
        using,
        spec.target_alias.as_deref(),
        "MERGE target alias",
    )?;
    identifier_tokens.extend(bind_result_aliases(
        tokens,
        depths,
        returning.map(|index| index + 1),
        end,
        base_depth,
        &spec.returning_aliases,
        "MERGE RETURNING",
    )?);

    Ok(MergeBlock {
        span: TokenSpan {
            start: statement.range.start,
            end,
            base_depth,
        },
        body_start,
        source,
        on,
        branches,
        returning,
        identifier_tokens,
    })
}

pub(super) fn bind_relation_source(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    introducer: usize,
    end: usize,
    base_depth: usize,
    spec: &RelationListSpec,
    owner: &str,
) -> Result<RelationSourceBlock, FormatDiagnostic> {
    let depths = structure.depths();
    let range = TokenRange::new(introducer + 1, end)?;
    let items = split_item_ranges(tokens, depths, range.start, range.end, base_depth)?;
    require_count(owner, "relation item count", items.len(), spec.items.len())?;

    // Relation JOINs are shallower than JOINs nested in a SELECT-derived
    // source. Select exactly the AST-proven number of shallowest introducers,
    // then restore source order for predicate ownership and layout.
    let mut join_candidates = (range.start..range.end)
        .filter(|index| is_join_start(tokens, *index))
        .collect::<Vec<_>>();
    join_candidates.sort_by_key(|index| (depths[*index], *index));
    if join_candidates.len() < spec.joins.len() {
        return Err(FormatDiagnostic::Ownership(format!(
            "{owner} join ownership disagrees with the validated AST shape: expected {}, found {}",
            spec.joins.len(),
            join_candidates.len()
        )));
    }
    let mut join_starts = join_candidates
        .into_iter()
        .take(spec.joins.len())
        .collect::<Vec<_>>();
    join_starts.sort_unstable();

    let mut item_kinds = Vec::with_capacity(items.len());
    for (item, expected) in items.iter().zip(&spec.items) {
        let contains_join = join_starts
            .iter()
            .any(|start| item.start <= *start && *start < item.end);
        let contains_select =
            (item.start..item.end).any(|index| tokens[index].kind == Token::Select);
        let contains_values =
            (item.start..item.end).any(|index| tokens[index].kind == Token::Values);
        let contains_rows_from = (item.start..item.end).any(|index| {
            tokens[index].kind == Token::Rows
                && tokens
                    .get(index + 1)
                    .is_some_and(|next| next.kind == Token::From)
        });
        let contains_table_sample =
            (item.start..item.end).any(|index| tokens[index].kind == Token::Tablesample);
        let contains_call = (item.start..item.end)
            .any(|index| tokens[index].kind == Token::Ascii40 && !contains_select);
        let agrees = match expected {
            RelationItemSpec::Join => contains_join,
            RelationItemSpec::Subquery => contains_select && !contains_join,
            RelationItemSpec::Values => contains_values && !contains_join,
            RelationItemSpec::RowsFrom => contains_rows_from && !contains_join,
            RelationItemSpec::TableSample => contains_table_sample && !contains_join,
            RelationItemSpec::Function => {
                contains_call && !contains_rows_from && !contains_table_sample && !contains_join
            }
            RelationItemSpec::Relation => {
                !contains_select && !contains_rows_from && !contains_table_sample && !contains_join
            }
        };
        if !agrees {
            return Err(FormatDiagnostic::Ownership(format!(
                "{owner} relation item ownership disagrees with the validated AST shape: expected {expected:?} for token range {item:?}"
            )));
        }
        item_kinds.push(*expected);
    }

    let mut actual_specs = Vec::with_capacity(join_starts.len());
    let mut joins = Vec::with_capacity(join_starts.len());
    for start in join_starts.iter().copied() {
        let join_depth = depths[start];
        let next_boundary = (start + 1..range.end)
            .find(|index| {
                depths[*index] < join_depth
                    || (tokens[*index].kind == Token::Ascii44 && depths[*index] == base_depth)
                    || (join_starts.binary_search(index).is_ok() && depths[*index] <= join_depth)
            })
            .unwrap_or(range.end);
        let join_keyword = (start..next_boundary)
            .find(|index| depths[*index] == join_depth && tokens[*index].kind == Token::Join)
            .ok_or_else(|| {
                FormatDiagnostic::Ownership(format!("{owner} JOIN introducer has no JOIN keyword"))
            })?;
        let header = &tokens[start..=join_keyword];
        let kind = if header.iter().any(|token| token.kind == Token::Left) {
            RelationJoinTypeSpec::Left
        } else if header.iter().any(|token| token.kind == Token::Right) {
            RelationJoinTypeSpec::Right
        } else if header.iter().any(|token| token.kind == Token::Full) {
            RelationJoinTypeSpec::Full
        } else {
            RelationJoinTypeSpec::Inner
        };
        let on = (join_keyword + 1..next_boundary)
            .find(|index| depths[*index] == join_depth && tokens[*index].kind == Token::On);
        let using = (join_keyword + 1..next_boundary)
            .find(|index| depths[*index] == join_depth && tokens[*index].kind == Token::Using);
        let natural = header.iter().any(|token| token.kind == Token::Natural);
        let cross = header.iter().any(|token| token.kind == Token::Cross);
        let (constraint, using_open) = match (natural, cross, on, using) {
            (true, false, None, None) => (RelationJoinConstraintSpec::Natural, None),
            (false, true, None, None) => (RelationJoinConstraintSpec::Cross, None),
            (false, false, Some(_), None) => (RelationJoinConstraintSpec::On, None),
            (false, false, None, Some(using)) => {
                let open = (using + 1..next_boundary)
                    .find(|index| {
                        depths[*index] == join_depth && tokens[*index].kind == Token::Ascii40
                    })
                    .ok_or_else(|| {
                        FormatDiagnostic::Ownership(format!(
                            "{owner} JOIN USING has no column list"
                        ))
                    })?;
                (
                    RelationJoinConstraintSpec::Using {
                        columns: parenthesized_item_count(tokens, structure, open)?,
                    },
                    Some(open),
                )
            }
            _ => {
                return Err(FormatDiagnostic::Ownership(format!(
                    "{owner} JOIN constraint ownership is ambiguous"
                )));
            }
        };
        actual_specs.push(RelationJoinSpec { kind, constraint });
        joins.push(RelationJoinBlock {
            start,
            depth: join_depth,
            predicate: on.map(|on| (on, next_boundary)),
            using_open,
        });
    }
    actual_specs.sort_unstable();
    if actual_specs != spec.joins {
        return Err(FormatDiagnostic::Ownership(format!(
            "{owner} JOIN ownership disagrees with the validated AST shape: expected {:?}, found {:?}",
            spec.joins, actual_specs
        )));
    }

    // Retain every structural wrapper around an AST-owned relation JOIN, not
    // just the outer item wrapper. Query and VALUES wrappers own no JOIN from
    // this relation list and are planned by their own typed blocks.
    let mut wrappers = structure
        .parenthesis_pairs()
        .iter()
        .filter(|(open, close)| {
            items
                .iter()
                .any(|item| item.start <= **open && **close < item.end)
        })
        .filter(|(open, close)| {
            joins
                .iter()
                .any(|join| **open < join.start && join.start < **close)
        })
        .map(|(open, close)| (*open, *close, depths[*open] + 1))
        .collect::<Vec<_>>();
    wrappers.sort_by_key(|(open, _, _)| *open);

    let identifiers =
        bind_relation_identifiers(tokens, structure, range, &spec.identifiers, owner)?;
    let mut identifier_tokens = identifiers.tokens;
    for join in &joins {
        if let Some(open) = join.using_open {
            if let Some(close) = structure.matching_parenthesis(open) {
                for (idx, token) in tokens.iter().enumerate().take(close).skip(open + 1) {
                    if !token.is_comment() && token.kind != Token::Ascii44 {
                        identifier_tokens.push(idx);
                    }
                }
            }
        }
    }

    Ok(RelationSourceBlock {
        introducer,
        range,
        items,
        item_kinds,
        joins,
        wrappers,
        base_depth,
        identifier_tokens,
        column_lists: identifiers.column_lists,
    })
}

struct RelationIdentifierBindings {
    tokens: Vec<usize>,
    column_lists: Vec<(usize, usize)>,
}

fn bind_relation_identifiers(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    range: TokenRange,
    expected: &[RelationIdentifierSpec],
    owner: &str,
) -> Result<RelationIdentifierBindings, FormatDiagnostic> {
    let mut result = Vec::new();
    let mut column_lists = Vec::new();
    let mut cursor = range.start;
    for (position, identifier) in expected.iter().enumerate() {
        match identifier {
            RelationIdentifierSpec::Name(name) => {
                let index = bind_expected_name(tokens, cursor, range.end, name, owner)?;
                result.push(index);
                cursor = index + 1;
            }
            RelationIdentifierSpec::Alias(alias) => {
                let index = (cursor..range.end)
                    .find(|index| {
                        token_matches_identifier(&tokens[*index], &alias.name)
                            && is_relation_alias_boundary(
                                tokens,
                                *index,
                                range.end,
                                alias,
                                matches!(
                                    expected.get(position + 1),
                                    Some(RelationIdentifierSpec::ColumnDefinitions(_))
                                ),
                            )
                    })
                    .ok_or_else(|| {
                        FormatDiagnostic::Ownership(format!(
                            "{owner} cannot bind relation alias {:?}",
                            alias.name
                        ))
                    })?;
                result.push(index);
                cursor = index + 1;
                if !alias.columns.is_empty() {
                    let open = next_non_comment(tokens, index)
                        .filter(|next| *next < range.end && tokens[*next].kind == Token::Ascii40)
                        .ok_or_else(|| {
                            FormatDiagnostic::Ownership(format!(
                                "{owner} alias {:?} has no column list",
                                alias.name
                            ))
                        })?;
                    result.extend(bind_parenthesized_names(
                        tokens,
                        structure,
                        open,
                        &alias.columns,
                        owner,
                    )?);
                    let close = structure.matching_parenthesis(open).ok_or_else(|| {
                        FormatDiagnostic::Ownership("alias column list is unclosed".into())
                    })?;
                    column_lists.push((open, close));
                    cursor = close + 1;
                }
            }
            RelationIdentifierSpec::ColumnDefinitions(columns) => {
                let open = (cursor..range.end)
                    .filter(|index| tokens[*index].kind == Token::Ascii40)
                    .find(|open| {
                        previous_non_comment(tokens, *open)
                            .is_some_and(|previous| tokens[previous].kind == Token::As)
                            || (cursor..*open).all(|index| tokens[index].is_comment())
                    })
                    .ok_or_else(|| {
                        FormatDiagnostic::Ownership(format!(
                            "{owner} cannot bind function column definitions"
                        ))
                    })?;
                result.extend(bind_parenthesized_names(
                    tokens, structure, open, columns, owner,
                )?);
                column_lists.push((
                    open,
                    structure.matching_parenthesis(open).ok_or_else(|| {
                        FormatDiagnostic::Ownership("column-definition list is unclosed".into())
                    })?,
                ));
                cursor = structure.matching_parenthesis(open).unwrap_or(open) + 1;
            }
        }
    }
    Ok(RelationIdentifierBindings {
        tokens: result,
        column_lists,
    })
}

fn is_relation_alias_boundary(
    tokens: &[SqlToken<'_>],
    index: usize,
    end: usize,
    alias: &AliasSpec,
    has_column_definitions: bool,
) -> bool {
    if tokens[index].role == crate::formatter::tokens::TokenRole::FunctionName {
        return false;
    }
    if previous_non_comment(tokens, index)
        .is_some_and(|previous| tokens[previous].kind == Token::Ascii46)
    {
        return false;
    }
    if previous_non_comment(tokens, index)
        .is_some_and(|previous| tokens[previous].kind == Token::As)
    {
        return true;
    }
    let Some(next) = next_non_comment(tokens, index).filter(|next| *next < end) else {
        return true;
    };
    (tokens[next].kind == Token::Ascii40 && (!alias.columns.is_empty() || has_column_definitions))
        || tokens[next].kind == Token::Ascii44
        || tokens[next].kind == Token::Ascii59
        || tokens[next].kind == Token::On
        || tokens[next].kind == Token::Using
        || tokens[next].kind == Token::Tablesample
        || is_join_start(tokens, next)
        || is_query_clause_start(tokens, next)
}

fn bind_optional_alias(
    tokens: &[SqlToken<'_>],
    start: usize,
    end: usize,
    expected: Option<&str>,
    owner: &str,
) -> Result<Vec<usize>, FormatDiagnostic> {
    expected
        .map(|name| {
            (start..end)
                .rev()
                .find(|index| token_matches_identifier(&tokens[*index], name))
                .map(|index| vec![index])
                .ok_or_else(|| {
                    FormatDiagnostic::Ownership(format!("{owner} cannot bind alias {name:?}"))
                })
        })
        .unwrap_or_else(|| Ok(Vec::new()))
}

pub(super) fn bind_result_aliases(
    tokens: &[SqlToken<'_>],
    depths: &[usize],
    start: Option<usize>,
    end: usize,
    base_depth: usize,
    expected: &[Option<String>],
    owner: &str,
) -> Result<Vec<usize>, FormatDiagnostic> {
    let Some(start) = start else {
        return if expected.is_empty() {
            Ok(Vec::new())
        } else {
            Err(FormatDiagnostic::Ownership(format!(
                "{owner} has aliases but no output list"
            )))
        };
    };
    let items = split_item_ranges(tokens, depths, start, end, base_depth)?;
    require_count(owner, "output item count", items.len(), expected.len())?;
    items
        .iter()
        .zip(expected)
        .filter_map(|(item, alias)| alias.as_ref().map(|alias| (item, alias)))
        .map(|(item, alias)| {
            (item.start..item.end)
                .rev()
                .find(|index| token_matches_identifier(&tokens[*index], alias))
                .ok_or_else(|| {
                    FormatDiagnostic::Ownership(format!(
                        "{owner} cannot bind output alias {alias:?}"
                    ))
                })
        })
        .collect()
}

pub(super) fn bind_named_windows(
    tokens: &[SqlToken<'_>],
    depths: &[usize],
    start: Option<usize>,
    end: usize,
    base_depth: usize,
    expected: &[String],
) -> Result<Vec<usize>, FormatDiagnostic> {
    let Some(window) = start else {
        return if expected.is_empty() {
            Ok(Vec::new())
        } else {
            Err(FormatDiagnostic::Ownership(
                "named windows have no WINDOW clause".into(),
            ))
        };
    };
    let items = split_item_ranges(tokens, depths, window + 1, end, base_depth)?;
    require_count("WINDOW", "definition count", items.len(), expected.len())?;
    items
        .iter()
        .zip(expected)
        .map(|(item, name)| bind_expected_name(tokens, item.start, item.end, name, "WINDOW name"))
        .collect()
}

fn bind_parenthesized_names(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    open: usize,
    expected: &[String],
    owner: &str,
) -> Result<Vec<usize>, FormatDiagnostic> {
    let close = structure.matching_parenthesis(open).ok_or_else(|| {
        FormatDiagnostic::Ownership(format!("{owner} has an unclosed identifier list"))
    })?;
    let items = split_item_ranges(
        tokens,
        structure.depths(),
        open + 1,
        close,
        structure.depth(open) + 1,
    )?;
    require_count(owner, "identifier count", items.len(), expected.len())?;
    items
        .iter()
        .zip(expected)
        .map(|(item, name)| bind_expected_name(tokens, item.start, item.end, name, owner))
        .collect()
}

fn bind_expected_name(
    tokens: &[SqlToken<'_>],
    start: usize,
    end: usize,
    expected: &str,
    owner: &str,
) -> Result<usize, FormatDiagnostic> {
    (start..end)
        .find(|index| token_matches_identifier(&tokens[*index], expected))
        .ok_or_else(|| {
            FormatDiagnostic::Ownership(format!("{owner} cannot bind identifier {expected:?}"))
        })
}

pub(super) use crate::formatter::tokens::token_matches_identifier;

fn set_operation_count(
    tokens: &[SqlToken<'_>],
    depths: &[usize],
    start: usize,
    end: usize,
    depth: usize,
) -> usize {
    let Some((start, end)) = trimmed_syntax_range(tokens, start, end) else {
        return 0;
    };

    if tokens[start].kind == Token::Ascii40
        && matching_parenthesis_at_depth(tokens, depths, start, end) == Some(end - 1)
    {
        return set_operation_count(tokens, depths, start + 1, end - 1, depth + 1);
    }

    let operators: Vec<_> = (start..end)
        .filter(|index| {
            depths[*index] == depth
                && matches!(
                    tokens[*index].kind,
                    Token::Union | Token::Intersect | Token::Except
                )
        })
        .collect();
    if operators.is_empty() {
        return 0;
    }

    let mut total = operators.len();
    let mut branch_start = start;
    for boundary in operators.iter().copied().chain(std::iter::once(end)) {
        let mut branch_end = boundary;
        while branch_end > branch_start && tokens[branch_end - 1].is_comment() {
            branch_end -= 1;
        }
        let mut syntax_start = branch_start;
        while syntax_start < branch_end && tokens[syntax_start].is_comment() {
            syntax_start += 1;
        }
        if syntax_start < branch_end
            && tokens[syntax_start].kind == Token::Ascii40
            && matching_parenthesis_at_depth(tokens, depths, syntax_start, branch_end)
                == Some(branch_end - 1)
        {
            total +=
                set_operation_count(tokens, depths, syntax_start + 1, branch_end - 1, depth + 1);
        }

        branch_start = boundary.saturating_add(1);
        while branch_start < end && tokens[branch_start].is_comment() {
            branch_start += 1;
        }
        if branch_start < end && matches!(tokens[branch_start].kind, Token::All | Token::Distinct) {
            branch_start += 1;
        }
    }
    total
}

fn trimmed_syntax_range(
    tokens: &[SqlToken<'_>],
    mut start: usize,
    mut end: usize,
) -> Option<(usize, usize)> {
    while start < end && tokens[start].is_comment() {
        start += 1;
    }
    while start < end && (tokens[end - 1].is_comment() || tokens[end - 1].kind == Token::Ascii59) {
        end -= 1;
    }
    (start < end).then_some((start, end))
}

fn matching_parenthesis_at_depth(
    tokens: &[SqlToken<'_>],
    depths: &[usize],
    open: usize,
    end: usize,
) -> Option<usize> {
    let depth = depths[open];
    (open + 1..end).find(|index| tokens[*index].kind == Token::Ascii41 && depths[*index] == depth)
}

fn require_presence(
    owner: &str,
    field: &str,
    actual: bool,
    expected: bool,
) -> Result<(), FormatDiagnostic> {
    if actual == expected {
        return Ok(());
    }
    Err(FormatDiagnostic::Ownership(format!(
        "{owner} {field} ownership disagrees with the validated AST shape: expected {expected}, found {actual}"
    )))
}

fn require_count(
    owner: &str,
    field: &str,
    actual: usize,
    expected: usize,
) -> Result<(), FormatDiagnostic> {
    if actual == expected {
        return Ok(());
    }
    Err(FormatDiagnostic::Ownership(format!(
        "{owner} {field} ownership disagrees with the validated AST shape: expected {expected}, found {actual}"
    )))
}

fn item_count(
    tokens: &[SqlToken<'_>],
    depths: &[usize],
    start: usize,
    end: usize,
    depth: usize,
) -> usize {
    if start >= end {
        return 0;
    }
    let has_item = (start..end).any(|index| {
        depths[index] >= depth && !matches!(tokens[index].kind, Token::SqlComment | Token::CComment)
    });
    if !has_item {
        return 0;
    }
    1 + (start..end)
        .filter(|index| depths[*index] == depth && tokens[*index].kind == Token::Ascii44)
        .count()
}

fn parenthesized_item_count(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    open: usize,
) -> Result<usize, FormatDiagnostic> {
    let close = structure.matching_parenthesis(open).ok_or_else(|| {
        FormatDiagnostic::Ownership(format!(
            "parenthesized list at token {open} has no closing parenthesis"
        ))
    })?;
    Ok(item_count(
        tokens,
        structure.depths(),
        open + 1,
        close,
        structure.depth(open) + 1,
    ))
}

fn bind_owned_list(
    tokens: &[SqlToken<'_>],
    structure: &TokenStructure,
    keyword: usize,
    end: usize,
    base_depth: usize,
) -> Result<(usize, usize, usize, Vec<TokenRange>), FormatDiagnostic> {
    let open = (keyword + 1..end)
        .find(|index| {
            structure.depth(*index) == base_depth && tokens[*index].kind == Token::Ascii40
        })
        .ok_or_else(|| {
            FormatDiagnostic::Ownership(format!(
                "{} clause has no parenthesized list",
                tokens[keyword].text
            ))
        })?;
    let close = structure.matching_parenthesis(open).ok_or_else(|| {
        FormatDiagnostic::Ownership(format!(
            "{} clause has an unclosed parenthesized list",
            tokens[keyword].text
        ))
    })?;
    let items = split_item_ranges(tokens, structure.depths(), open + 1, close, base_depth + 1)?;
    Ok((keyword, open, close, items))
}

fn split_item_ranges(
    tokens: &[SqlToken<'_>],
    depths: &[usize],
    start: usize,
    end: usize,
    depth: usize,
) -> Result<Vec<TokenRange>, FormatDiagnostic> {
    if start >= end {
        return Ok(Vec::new());
    }
    let mut ranges = Vec::new();
    let mut item_start = start;
    for comma in start..end {
        if depths[comma] != depth || tokens[comma].kind != Token::Ascii44 {
            continue;
        }
        let item_end = tokens
            .get(comma + 1)
            .filter(|next| next.is_comment() && next.line_breaks_before == 0)
            .map_or(comma, |_| (comma + 2).min(end));
        ranges.push(TokenRange::new(item_start, item_end)?);
        item_start = item_end.max(comma + 1);
    }
    if item_start < end {
        ranges.push(TokenRange::new(item_start, end)?);
    }
    Ok(ranges)
}

fn has_sequence(
    tokens: &[SqlToken<'_>],
    depths: &[usize],
    start: usize,
    end: usize,
    depth: usize,
    sequence: &[Token],
) -> bool {
    if sequence.is_empty() {
        return true;
    }
    let indexes = (start..end)
        .filter(|index| depths[*index] == depth && !tokens[*index].is_comment())
        .collect::<Vec<_>>();
    indexes.windows(sequence.len()).any(|window| {
        window
            .iter()
            .zip(sequence)
            .all(|(index, expected)| tokens[*index].kind == *expected)
    })
}

fn bound_override(
    tokens: &[SqlToken<'_>],
    overriding: Option<usize>,
) -> Result<OverrideSpec, FormatDiagnostic> {
    let Some(index) = overriding else {
        return Ok(OverrideSpec::None);
    };
    match tokens.get(index + 1).map(|token| token.kind) {
        Some(Token::User) => Ok(OverrideSpec::User),
        Some(Token::SystemP) => Ok(OverrideSpec::System),
        _ => Err(FormatDiagnostic::Ownership(
            "OVERRIDING clause has no USER or SYSTEM mode".into(),
        )),
    }
}

fn find_kind(
    tokens: &[SqlToken<'_>],
    depths: &[usize],
    start: usize,
    end: usize,
    base_depth: usize,
    kind: Token,
) -> Option<usize> {
    (start..end).find(|index| depths[*index] == base_depth && tokens[*index].kind == kind)
}
