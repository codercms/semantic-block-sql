use pg_query::protobuf::{Token, node::Node};

use super::{FormatDiagnostic, FormatOptions, FormattedContent, SourceIndex, SourceRange};

/// Only split where PostgreSQL confirms that the preceding buffer is complete.
pub(super) fn format_script(
    source: &str,
    options: &FormatOptions,
) -> Option<Result<FormattedContent, FormatDiagnostic>> {
    let mut ranges = Vec::new();
    let mut conditionals = Vec::<(SourceRange, bool)>::new();
    let mut cursor = 0;
    let mut offset = 0;
    for line in source.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let trimmed = line.trim_start_matches([' ', '\t']);
        let Some(command) = trimmed.split_ascii_whitespace().next() else {
            continue;
        };
        if !matches!(
            command,
            "\\echo"
                | "\\warn"
                | "\\timing"
                | "\\set"
                | "\\unset"
                | "\\getenv"
                | "\\quit"
                | "\\if"
                | "\\elif"
                | "\\else"
                | "\\endif"
                | "\\gset"
        ) || trimmed[1..].contains(['\\', '`'])
        {
            continue;
        }
        let args = trimmed[command.len()..].trim();
        if complete_buffer(&source[cursor..start], command == "\\gset", args) {
            let command_start = start + line.len() - trimmed.len();
            let range = SourceRange::new(command_start, command_start + command.len());
            let problem = match command {
                "\\if" | "\\elif" if args.is_empty() => Some("missing condition"),
                "\\else" | "\\endif" if !args.is_empty() => Some("unexpected arguments"),
                "\\if" => {
                    conditionals.push((range, false));
                    None
                }
                "\\elif" | "\\else" => match conditionals.last_mut() {
                    None => Some("branch without matching \\if"),
                    Some((_, true)) => Some("branch after \\else"),
                    Some((_, seen_else)) => {
                        *seen_else = command == "\\else";
                        None
                    }
                },
                "\\endif" if conditionals.pop().is_none() => Some("\\endif without matching \\if"),
                _ => None,
            };
            if let Some(message) = problem {
                return Some(Err(FormatDiagnostic::PsqlConditional { message, range }));
            }
            ranges.push(start..offset);
            cursor = offset;
        }
    }
    if let Some(&(range, _)) = conditionals.last() {
        return Some(Err(FormatDiagnostic::PsqlConditional {
            message: "missing \\endif",
            range,
        }));
    }
    if ranges.is_empty() {
        return None;
    }
    Some(format_segments(source, options, ranges))
}

fn complete_buffer(source: &str, gset: bool, args: &str) -> bool {
    let Ok(parsed) = pg_query::parse(source) else {
        return false;
    };
    if parsed.protobuf.stmts.is_empty() {
        return !gset;
    }
    // COPY data is not a SQL query buffer, even if its rows happen to parse.
    if parsed.protobuf.stmts.iter().any(|raw| {
        matches!(
            raw.stmt.as_deref().and_then(|stmt| stmt.node.as_ref()),
            Some(Node::CopyStmt(copy))
                if copy.is_from && !copy.is_program && copy.filename.is_empty()
        )
    }) {
        return false;
    }
    if gset
        && (!args
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
            || !matches!(
                parsed.protobuf.stmts.last()
                    .and_then(|raw| raw.stmt.as_deref())
                    .and_then(|stmt| stmt.node.as_ref()),
                Some(Node::SelectStmt(select))
                    if select.into_clause.is_none() && select.values_lists.is_empty()
            ))
    {
        return false;
    }
    super::tokens::tokenize(source).is_ok_and(|tokens| {
        tokens
            .iter()
            .rfind(|token| !token.is_comment())
            .is_some_and(|token| (token.kind == Token::Ascii59) != gset)
    })
}

fn format_segments(
    source: &str,
    options: &FormatOptions,
    ranges: Vec<std::ops::Range<usize>>,
) -> Result<FormattedContent, FormatDiagnostic> {
    let mut result = FormattedContent {
        output: String::new(),
        warnings: Vec::new(),
        diagnostics: Vec::new(),
        opaque_source_ranges: Vec::new(),
        opaque_output_ranges: Vec::new(),
    };
    let source_index = SourceIndex::new(source);
    let mut cursor = 0;
    for range in ranges
        .into_iter()
        .chain(std::iter::once(source.len()..source.len()))
    {
        let sql = &source[cursor..range.start];
        let mut segment_options = options.clone();
        if !range.is_empty() {
            // Keep ordinary boundaries flushed and leave a gset buffer pending.
            segment_options.semicolon_policy = super::SemicolonPolicy::Preserve;
        }
        let output_offset = result.output.len();
        let output_lines = SourceIndex::new(&result.output).completed_line_count();
        let segment = super::format_document_content_at(
            sql,
            &segment_options,
            source_index.location(cursor).line - 1,
        )
        .map_err(|error| super::shift_statement_error_lines(error, output_lines))?;
        result.output.push_str(&segment.output);
        result
            .diagnostics
            .extend(segment.diagnostics.into_iter().map(|d| d.shifted(cursor)));
        result
            .warnings
            .extend(segment.warnings.into_iter().map(|warning| match warning {
                super::FormatWarning::IndivisibleTokenExceedsHardWidth { line, width } => {
                    super::FormatWarning::IndivisibleTokenExceedsHardWidth {
                        line: line + output_lines,
                        width,
                    }
                }
            }));
        result.opaque_source_ranges.extend(
            segment
                .opaque_source_ranges
                .into_iter()
                .map(|r| r.shifted(cursor)),
        );
        result.opaque_output_ranges.extend(
            segment
                .opaque_output_ranges
                .into_iter()
                .map(|r| r.shifted(output_offset)),
        );
        if !range.is_empty() {
            if !result.output.is_empty() && !result.output.ends_with('\n') {
                result.output.push('\n');
            }
            let start = result.output.len();
            result.output.push_str(&source[range.clone()]);
            result
                .opaque_source_ranges
                .push(SourceRange::new(range.start, range.end));
            result
                .opaque_output_ranges
                .push(SourceRange::new(start, result.output.len()));
        }
        cursor = range.end;
    }
    Ok(result)
}
