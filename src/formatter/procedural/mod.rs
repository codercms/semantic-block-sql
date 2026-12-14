use std::collections::HashSet;

use crate::formatter::ast::strip_locations;
mod capabilities;
mod ir;
mod layout;

use serde_json::Value;

use super::result::{FormattedContent, FormattedLeaf, LeafOutcome};
use super::routine_header::{OuterTokenOwnership, normalize_outer_tokens, option_string};
use super::{FormatDiagnostic, FormatOptions};

pub(super) fn format_single_routine(
    source: &str,
    options: &FormatOptions,
) -> Result<FormattedContent, FormatDiagnostic> {
    let _ = validate_outer(source)?;
    let parsed = pg_query::parse_plpgsql(source)
        .map_err(|error| FormatDiagnostic::PostgreSqlParse(error.to_string()))?;
    let parser_model = ir::adapt_parser(&parsed)?;

    let (open_start, open_end, close_start, close_end) = dollar_body_span(source)?;
    let body = &source[open_end..close_start];
    let mut body_ir = ir::parse(body)?;
    ir::validate_parser_alignment(&body_ir, &parser_model)?;
    capabilities::bind(&mut body_ir, &parsed)?;
    let variables = collect_plpgsql_variables(&parsed, &body_ir);
    let formatted_body = layout::format(&body_ir, options, &variables)?;
    super::semantic_block::validate_hard_width_except(
        &formatted_body.output,
        options,
        &formatted_body.protected_output_ranges,
    )?;
    let mut output = String::with_capacity(source.len() + formatted_body.output.len());
    output.push_str(&source[..open_start]);
    output.push_str(&source[open_start..open_end]);
    output.push_str(&formatted_body.output);
    output.push_str(&source[close_start..close_end]);
    output.push_str(&source[close_end..]);
    let outer_tokens = validate_outer(&output)?;
    let output = normalize_outer_tokens(&output, options, outer_tokens)?;
    let output = super::routine_header::format_dollar_declaration(&output, options)?;
    // Header layout may shift the body, whose protected spans remain body-local.
    let (_, output_body_start, _, _) = dollar_body_span(&output)?;
    let opaque_output_ranges = formatted_body
        .protected_output_ranges
        .iter()
        .map(|range| range.shifted(output_body_start))
        .collect::<Vec<_>>();
    super::semantic_block::validate_hard_width_except(&output, options, &opaque_output_ranges)?;

    validate_outer(&output)?;
    let reparsed = pg_query::parse_plpgsql(&output)
        .map_err(|error| FormatDiagnostic::PostgreSqlParse(error.to_string()))?;
    let reparsed_model = ir::adapt_parser(&reparsed)?;
    validate_plpgsql_equivalent(&parsed, &reparsed)?;
    if parser_model != reparsed_model {
        return Err(FormatDiagnostic::SemanticMismatch);
    }

    let second_body = {
        let (_, second_open, second_close, _) = dollar_body_span(&output)?;
        let mut second_ir = ir::parse(&output[second_open..second_close])?;
        ir::validate_parser_alignment(&second_ir, &reparsed_model)?;
        capabilities::bind(&mut second_ir, &reparsed)?;
        let second_variables = collect_plpgsql_variables(&reparsed, &second_ir);
        layout::format(&second_ir, options, &second_variables)?
    };
    if second_body.output != formatted_body.output {
        return Err(FormatDiagnostic::NotIdempotent);
    }

    Ok(FormattedContent {
        warnings: Vec::new(),
        output,
        opaque_source_ranges: formatted_body
            .protected_source_ranges
            .into_iter()
            .map(|range| range.shifted(open_end))
            .collect(),
        opaque_output_ranges,
        diagnostics: formatted_body
            .diagnostics
            .into_iter()
            .map(|diagnostic| diagnostic.shifted(open_end))
            .collect(),
    })
}

fn validate_outer(source: &str) -> Result<OuterTokenOwnership, FormatDiagnostic> {
    let parsed = pg_query::parse(source)
        .map_err(|error| FormatDiagnostic::PostgreSqlParse(error.to_string()))?;
    if parsed.protobuf.stmts.len() != 1 {
        return Err(unsupported(
            source,
            "multiple statements containing a routine",
        ));
    }
    let node = parsed.protobuf.stmts[0]
        .stmt
        .as_deref()
        .and_then(|node| node.node.as_ref())
        .ok_or_else(|| unsupported(source, "empty routine statement"))?;
    use pg_query::protobuf::node::Node;
    let (options, ownership) = match node {
        Node::DoStmt(statement) => (
            &statement.args,
            OuterTokenOwnership::from_options(&statement.args),
        ),
        Node::CreateFunctionStmt(statement) => {
            if statement.sql_body.is_some() {
                return Err(unsupported(source, "SQL-standard routine body"));
            }
            (
                &statement.options,
                OuterTokenOwnership::from_statement(source, statement)?,
            )
        }
        _ => return Err(unsupported(source, "non-routine statement")),
    };

    let mut language = None;
    let mut body_count = 0usize;
    for option in options {
        let Some(Node::DefElem(option)) = option.node.as_ref() else {
            return Err(unsupported(source, "unrecognized routine option"));
        };
        match option.defname.as_str() {
            "language" => {
                language = option_string(option);
            }
            "as" => body_count += 1,
            _ => {}
        }
    }
    if language.as_deref().unwrap_or("plpgsql") != "plpgsql" {
        return Err(unsupported(source, "non-plpgsql routine"));
    }
    if body_count != 1 {
        return Err(unsupported(source, "routine without exactly one body"));
    }
    Ok(ownership)
}

fn dollar_body_span(source: &str) -> Result<(usize, usize, usize, usize), FormatDiagnostic> {
    let bytes = source.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] != b'$' {
            index += 1;
            continue;
        }
        let mut end = index + 1;
        while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
            end += 1;
        }
        if end >= bytes.len() || bytes[end] != b'$' {
            index += 1;
            continue;
        }
        let delimiter = &source[index..=end];
        if let Some(relative) = source[end + 1..].find(delimiter) {
            let close_start = end + 1 + relative;
            return Ok((index, end + 1, close_start, close_start + delimiter.len()));
        }
        index = end + 1;
    }
    Err(unsupported(source, "non-dollar-quoted routine body"))
}

fn format_leaf(
    kind: ir::BodyNodeKind,
    text: &str,
    options: &FormatOptions,
    indent: usize,
    capability: Option<&capabilities::LeafCapability>,
    variables: &HashSet<String>,
) -> Result<FormattedLeaf, FormatDiagnostic> {
    let mut nested_options = options.clone();
    let indent_width = indent * 4;
    nested_options.soft_line_width = options.soft_line_width.saturating_sub(indent_width).max(1);
    nested_options.hard_line_width = options
        .hard_line_width
        .saturating_sub(indent_width)
        .max(nested_options.soft_line_width);
    nested_options.semicolon_policy = super::SemicolonPolicy::Preserve;
    if let Some(formatted) = capabilities::format(text, capability, &nested_options, variables)? {
        return Ok(formatted);
    }
    if kind == ir::BodyNodeKind::Sql {
        return Ok(super::format_sql_content(text, &nested_options)?.into());
    }
    Ok(FormattedLeaf {
        outcome: LeafOutcome::Formatted(format_body_statement(
            kind,
            text,
            &nested_options,
            variables,
        )?),
        diagnostics: Vec::new(),
    })
}

fn format_body_statement(
    kind: ir::BodyNodeKind,
    text: &str,
    options: &FormatOptions,
    variables: &HashSet<String>,
) -> Result<String, FormatDiagnostic> {
    if let Some(rendered) = format_condition_header(kind, text.trim(), options)? {
        return Ok(rendered);
    }
    if kind == ir::BodyNodeKind::Loop
        && let Some(rendered) = format_for_query_header(text.trim(), options, variables)?
    {
        return Ok(rendered);
    }
    let (raw_code, comment) = split_line_comment(text);
    let code = raw_code.trim();
    if code.is_empty() && !comment.is_empty() {
        return Ok(comment.to_owned());
    }
    let upper = code.to_ascii_uppercase();
    if let Some(rendered) = format_assert_expression(kind, code, options)? {
        return Ok(attach_line_comment(rendered, comment));
    }
    if let Some(rendered) = format_return_expression(kind, code, options)? {
        return Ok(attach_line_comment(rendered, comment));
    }
    if let Some(rendered) = format_assignment_expression(kind, code, options, variables)? {
        return Ok(attach_line_comment(rendered, comment));
    }
    if let Some(rendered) = format_dynamic_execute(kind, code, options)? {
        return Ok(attach_line_comment(rendered, comment));
    }
    if kind == ir::BodyNodeKind::ReturnQuery {
        return format_return_query(code, &upper, options, variables)
            .map(|rendered| attach_line_comment(rendered, comment));
    }
    if let Some(rendered) = format_cursor_query_declaration(code, &upper, options, variables)? {
        return Ok(attach_line_comment(rendered, comment));
    }
    if let Some(rendered) = format_open_query(code, &upper, options, variables)? {
        return Ok(attach_line_comment(rendered, comment));
    }
    let normalized = if kind == ir::BodyNodeKind::Declaration {
        normalize_procedural_code(
            &super::type_aliases::normalize_declaration(code, options)?,
            options,
            variables,
        )?
    } else if code.starts_with("<<") && code.ends_with(">>") {
        code.to_owned()
    } else {
        normalize_procedural_code(code, options, variables)?
    };
    Ok(attach_line_comment(
        uppercase_procedural_words(&normalized, variables),
        comment,
    ))
}

fn format_condition_header(
    kind: ir::BodyNodeKind,
    source: &str,
    options: &FormatOptions,
) -> Result<Option<String>, FormatDiagnostic> {
    use ir::BodyNodeKind;
    if !matches!(
        kind,
        BodyNodeKind::If | BodyNodeKind::Elsif | BodyNodeKind::Loop
    ) {
        return Ok(None);
    }
    let tokens = super::tokens::tokenize(source)?;
    let syntax = tokens
        .iter()
        .filter(|token| !token.is_comment())
        .collect::<Vec<_>>();
    let Some(first) = syntax.first() else {
        return Ok(None);
    };
    let (prefix, suffix) = match kind {
        BodyNodeKind::If => ("IF", "THEN"),
        BodyNodeKind::Elsif => ("ELSIF", "THEN"),
        BodyNodeKind::Loop if first.text.eq_ignore_ascii_case("WHILE") => ("WHILE", "LOOP"),
        _ => return Ok(None),
    };
    let end = syntax
        .last()
        .filter(|token| token.text.eq_ignore_ascii_case(suffix))
        .ok_or_else(|| FormatDiagnostic::Ownership("condition header has no terminator".into()))?;
    // A trailing line comment must not consume the synthetic SQL terminator.
    let expression = format!("{}\n", source[first.end..end.start].trim());
    super::validation::parse_supported_postgresql(&format!("SELECT {expression};"))?;
    let mut expression_options = options.clone();
    expression_options.soft_line_width = options
        .soft_line_width
        .saturating_sub(suffix.len() + 1)
        .max(1);
    expression_options.hard_line_width = options
        .hard_line_width
        .saturating_sub(suffix.len() + 1)
        .max(expression_options.soft_line_width);
    let rendered = format_sql_expression(prefix, &expression, &expression_options)?;
    let rendered = rendered.strip_suffix(';').ok_or_else(|| {
        FormatDiagnostic::Ownership("condition expression lost its terminator".into())
    })?;
    let separator = if rendered.trim_end().len() < rendered.len() {
        "\n"
    } else {
        " "
    };
    let rendered = rendered.trim_end();
    Ok(Some(format!("{rendered}{separator}{suffix}")))
}

fn normalize_procedural_code(
    source: &str,
    options: &FormatOptions,
    variables: &HashSet<String>,
) -> Result<String, FormatDiagnostic> {
    let mut tokens = super::tokens::tokenize(source)?;
    for token in &mut tokens {
        if variables.contains(&token.text.to_ascii_lowercase()) {
            token.role = super::tokens::TokenRole::Identifier;
        }
    }
    let mut output = String::with_capacity(source.len() + 8);
    let mut previous = None;
    for index in 0..tokens.len() {
        if procedural_needs_space(&tokens, previous, index, options) {
            output.push(' ');
        }
        output.push_str(&super::semantic_block::render_token(
            &tokens, index, options,
        ));
        previous = Some(index);
    }
    Ok(output)
}

fn format_assert_expression(
    kind: ir::BodyNodeKind,
    code: &str,
    options: &FormatOptions,
) -> Result<Option<String>, FormatDiagnostic> {
    if kind != ir::BodyNodeKind::Assert {
        return Ok(None);
    }
    let tokens = super::tokens::tokenize(code)?;
    let assert_token = tokens
        .first()
        .filter(|token| token.text.eq_ignore_ascii_case("ASSERT"))
        .ok_or_else(|| FormatDiagnostic::Ownership("ASSERT has no owner".into()))?;
    let body = code[assert_token.end..].trim().trim_end_matches(';').trim();
    if body.is_empty() {
        return Err(FormatDiagnostic::Ownership(
            "ASSERT has no expression".into(),
        ));
    }
    let body_tokens = super::tokens::tokenize(body)?;
    let structure = super::structure::TokenStructure::new(&body_tokens);
    let comma_index = body_tokens.iter().enumerate().find_map(|(index, token)| {
        (structure.depth(index) == 0 && token.kind == pg_query::protobuf::Token::Ascii44)
            .then_some(index)
    });

    if let Some(comma_pos) = comma_index {
        let comma_token = &body_tokens[comma_pos];
        let condition = body[..comma_token.start].trim();
        let message = body[comma_token.end..].trim();
        let formatted_cond = format_sql_expression("ASSERT", condition, options)?;
        let formatted_cond = formatted_cond.trim_end_matches(';').trim();
        let formatted_msg = format_sql_expression("", message, options)?;
        let formatted_msg = formatted_msg.trim_end_matches(';').trim();
        Ok(Some(format!("{formatted_cond}, {formatted_msg};")))
    } else {
        let formatted = format_sql_expression("ASSERT", body, options)?;
        let formatted = formatted.trim_end_matches(';').trim();
        Ok(Some(format!("{formatted};")))
    }
}

fn format_return_expression(
    kind: ir::BodyNodeKind,
    code: &str,
    options: &FormatOptions,
) -> Result<Option<String>, FormatDiagnostic> {
    if !matches!(
        kind,
        ir::BodyNodeKind::Return | ir::BodyNodeKind::ReturnNext
    ) {
        return Ok(None);
    }
    let prefix = if kind == ir::BodyNodeKind::ReturnNext {
        "RETURN NEXT"
    } else {
        "RETURN"
    };
    let expression = code[prefix.len()..].trim().trim_end_matches(';').trim();
    if expression.is_empty() {
        return Ok(None);
    }
    format_sql_expression(prefix, expression, options).map(Some)
}

fn format_assignment_expression(
    kind: ir::BodyNodeKind,
    code: &str,
    options: &FormatOptions,
    variables: &HashSet<String>,
) -> Result<Option<String>, FormatDiagnostic> {
    if kind != ir::BodyNodeKind::Assignment {
        return Ok(None);
    }
    let tokens = super::tokens::tokenize(code)?;
    let assignment = ir::assignment_operator(&tokens)
        .map(|index| &tokens[index])
        .ok_or_else(|| FormatDiagnostic::Ownership("assignment has no owned operator".into()))?;
    let prefix = uppercase_procedural_words(
        &normalize_procedural_code(code[..assignment.end].trim(), options, variables)?,
        variables,
    );
    let expression = code[assignment.end..].trim().trim_end_matches(';').trim();
    if expression.is_empty() {
        return Err(FormatDiagnostic::Ownership(
            "assignment has no expression".into(),
        ));
    }
    format_sql_expression(&prefix, expression, options).map(Some)
}

fn format_dynamic_execute(
    kind: ir::BodyNodeKind,
    code: &str,
    options: &FormatOptions,
) -> Result<Option<String>, FormatDiagnostic> {
    if kind != ir::BodyNodeKind::DynamicExecute {
        return Ok(None);
    }
    let tokens = super::tokens::tokenize(code)?;
    let execute = tokens
        .first()
        .filter(|token| token.text.eq_ignore_ascii_case("EXECUTE"))
        .ok_or_else(|| FormatDiagnostic::Ownership("dynamic EXECUTE has no owner".into()))?;
    let statement_end = code
        .trim_end()
        .strip_suffix(';')
        .map_or(code.len(), str::len);
    let mut depth = 0usize;
    let mut clauses = Vec::new();
    for (index, token) in tokens.iter().enumerate().skip(1) {
        match token.kind {
            pg_query::protobuf::Token::Ascii41 | pg_query::protobuf::Token::Ascii93 => {
                depth = depth.saturating_sub(1);
            }
            pg_query::protobuf::Token::Into | pg_query::protobuf::Token::Using if depth == 0 => {
                clauses.push(index);
            }
            pg_query::protobuf::Token::Ascii40 | pg_query::protobuf::Token::Ascii91 => depth += 1,
            _ => {}
        }
    }

    let command_end = clauses
        .first()
        .map_or(statement_end, |index| tokens[*index].start);
    let command = code[execute.end..command_end].trim();
    if command.is_empty() {
        return Err(FormatDiagnostic::Ownership(
            "dynamic EXECUTE has no command expression".into(),
        ));
    }
    let mut rendered = format_sql_expression("EXECUTE", command, options)?
        .trim_end_matches(';')
        .to_owned();

    for (position, index) in clauses.iter().copied().enumerate() {
        let token = &tokens[index];
        let end = clauses
            .get(position + 1)
            .map_or(statement_end, |next| tokens[*next].start);
        let clause = if token.kind == pg_query::protobuf::Token::Using {
            let expressions = code[token.end..end].trim();
            if expressions.is_empty() {
                return Err(FormatDiagnostic::Ownership(
                    "dynamic EXECUTE USING has no expressions".into(),
                ));
            }
            format_sql_expression("USING", expressions, options)?
                .trim_end_matches(';')
                .to_owned()
        } else {
            let strict = tokens
                .get(index + 1)
                .filter(|next| next.start < end && next.text.eq_ignore_ascii_case("STRICT"));
            let prefix = if strict.is_some() {
                "INTO STRICT"
            } else {
                "INTO"
            };
            let targets_start = strict.map_or(token.end, |strict| strict.end);
            let targets = code[targets_start..end].trim();
            if targets.is_empty() {
                return Err(FormatDiagnostic::Ownership(
                    "dynamic EXECUTE INTO has no target".into(),
                ));
            }
            format_sql_expression(prefix, targets, options)?
                .trim_end_matches(';')
                .to_owned()
        };
        let combined_width = rendered
            .lines()
            .next_back()
            .map_or(0, |line| line.chars().count())
            + 1
            + clause.lines().next().map_or(0, |line| line.chars().count());
        if token.line_breaks_before > 0
            || rendered.contains('\n')
            || clause.contains('\n')
            || combined_width > options.hard_line_width
        {
            rendered.push_str(if token.line_breaks_before > 1 {
                "\n\n"
            } else {
                "\n"
            });
        } else {
            rendered.push(' ');
        }
        rendered.push_str(&clause);
    }
    rendered.push(';');
    Ok(Some(rendered))
}

fn format_sql_expression(
    prefix: &str,
    expression: &str,
    options: &FormatOptions,
) -> Result<String, FormatDiagnostic> {
    let formatted = super::format_sql(&format!("SELECT {expression};"), options)?.output;
    let body = formatted.strip_prefix("SELECT").ok_or_else(|| {
        FormatDiagnostic::Ownership("formatted procedural expression lost SELECT".into())
    })?;
    let sep = if prefix.is_empty() { "" } else { " " };
    if let Some(inline) = body.strip_prefix(' ') {
        return Ok(format!("{prefix}{sep}{inline}"));
    }
    let mut lines = body
        .strip_prefix('\n')
        .ok_or_else(|| {
            FormatDiagnostic::Ownership("formatted procedural expression has no body".into())
        })?
        .lines()
        .map(|line| line.strip_prefix("    ").unwrap_or(line));
    let first = lines.next().ok_or_else(|| {
        FormatDiagnostic::Ownership("formatted procedural expression is empty".into())
    })?;
    Ok(std::iter::once(format!("{prefix}{sep}{first}"))
        .chain(lines.map(str::to_owned))
        .collect::<Vec<_>>()
        .join("\n"))
}

fn procedural_needs_space(
    tokens: &[super::tokens::SqlToken<'_>],
    previous: Option<usize>,
    current: usize,
    options: &FormatOptions,
) -> bool {
    let Some(previous) = previous else {
        return false;
    };
    if tokens[current].text == ".." || tokens[previous].text == ".." {
        return false;
    }
    if tokens[previous].text.eq_ignore_ascii_case("ASSERT")
        && tokens[current].kind == pg_query::protobuf::Token::Ascii40
    {
        return true;
    }
    if matches!(
        tokens[previous].kind,
        pg_query::protobuf::Token::Ascii43 | pg_query::protobuf::Token::Ascii45
    ) && (previous == 0
        || matches!(
            tokens[previous - 1].text.to_ascii_uppercase().as_str(),
            "RETURN" | "NEXT" | "WHEN" | "THEN" | "ELSE" | "BY" | "IN" | ":="
        )
        || matches!(
            tokens[previous - 1].kind,
            pg_query::protobuf::Token::Ascii40
                | pg_query::protobuf::Token::Ascii44
                | pg_query::protobuf::Token::Ascii61
        ))
    {
        return false;
    }
    super::semantic_block::needs_space(tokens, Some(previous), current, options)
}

fn format_return_query(
    code: &str,
    upper: &str,
    options: &FormatOptions,
    variables: &HashSet<String>,
) -> Result<String, FormatDiagnostic> {
    let body = code.trim_end_matches(';').trim();
    if upper.starts_with("RETURN QUERY EXECUTE ") {
        return Ok(format!("{};", uppercase_procedural_words(body, variables)));
    }
    let prefix = "RETURN QUERY ";
    let query = body
        .get(prefix.len()..)
        .ok_or_else(|| unsupported(code, "malformed RETURN QUERY"))?;
    let formatted = format_query_fragment(query, options)?;
    Ok(format!("RETURN QUERY {formatted};"))
}

fn format_for_query_header(
    code: &str,
    options: &FormatOptions,
    variables: &HashSet<String>,
) -> Result<Option<String>, FormatDiagnostic> {
    use pg_query::protobuf::Token;
    let tokens = super::tokens::tokenize(code)?;
    let syntax = tokens
        .iter()
        .filter(|token| !token.is_comment())
        .collect::<Vec<_>>();
    if syntax.first().is_none_or(|token| token.kind != Token::For)
        || syntax
            .last()
            .is_none_or(|token| !token.text.eq_ignore_ascii_case("LOOP"))
    {
        return Ok(None);
    }
    let Some(marker) = syntax.windows(2).find(|pair| {
        pair[0].kind == Token::InP && matches!(pair[1].kind, Token::Select | Token::With)
    }) else {
        return Ok(None);
    };
    let prefix = normalize_procedural_code(&code[..marker[0].end], options, variables)?;
    let prefix = uppercase_procedural_words(&prefix, variables);
    let query_end = syntax.last().expect("loop terminator checked").start;
    let query_source = code[marker[0].end..query_end].trim();
    let mut query_options = options.clone();
    query_options.soft_line_width = options.soft_line_width.saturating_sub(4).max(1);
    query_options.hard_line_width = options
        .hard_line_width
        .saturating_sub(4)
        .max(query_options.soft_line_width);
    let query = super::format_sql(query_source, &query_options)?.output;
    if !query.contains('\n')
        && prefix.chars().count() + query.chars().count() + 6 <= options.soft_line_width
    {
        return Ok(Some(format!("{prefix} {query} LOOP")));
    }
    let query = super::sql_standard_routine::indent_sql_body(&query)?;
    Ok(Some(format!("{prefix}\n{query}LOOP")))
}

fn format_cursor_query_declaration(
    code: &str,
    upper: &str,
    options: &FormatOptions,
    variables: &HashSet<String>,
) -> Result<Option<String>, FormatDiagnostic> {
    if !upper.contains(" CURSOR ") {
        return Ok(None);
    }
    let Some(for_index) = upper.find(" FOR ") else {
        return Ok(None);
    };
    let query_start = for_index + " FOR ".len();
    if !upper[query_start..].starts_with("SELECT ") && !upper[query_start..].starts_with("WITH ") {
        return Ok(None);
    }
    let query_end = code.strip_suffix(';').map_or(code.len(), str::len);
    let prefix = uppercase_procedural_words(code[..query_start].trim_end(), variables);
    let query = format_query_fragment(&code[query_start..query_end], options)?;
    Ok(Some(format!("{prefix} {query};")))
}

fn format_open_query(
    code: &str,
    upper: &str,
    options: &FormatOptions,
    variables: &HashSet<String>,
) -> Result<Option<String>, FormatDiagnostic> {
    if !upper.starts_with("OPEN ") {
        return Ok(None);
    }
    let Some(for_index) = upper.find(" FOR ") else {
        return Ok(None);
    };
    let query_start = for_index + " FOR ".len();
    if !upper[query_start..].starts_with("SELECT ") && !upper[query_start..].starts_with("WITH ") {
        return Ok(None);
    }
    let query_end = code.strip_suffix(';').map_or(code.len(), str::len);
    let prefix = uppercase_procedural_words(code[..query_start].trim_end(), variables);
    let query = format_query_fragment(&code[query_start..query_end], options)?;
    Ok(Some(format!("{prefix} {query};")))
}

fn format_query_fragment(
    source: &str,
    options: &FormatOptions,
) -> Result<String, FormatDiagnostic> {
    let statement = format!("{};", source.trim().trim_end_matches(';'));
    let formatted = super::format_sql(&statement, options)?.output;
    Ok(formatted
        .trim_end_matches(';')
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(" "))
}

fn attach_line_comment(mut code: String, comment: &str) -> String {
    if !comment.is_empty() {
        code.push(' ');
        code.push_str(comment);
    }
    code
}

fn uppercase_procedural_words(text: &str, variables: &HashSet<String>) -> String {
    const WORDS: &[&str] = &[
        "array",
        "assert",
        "backward",
        "begin",
        "by",
        "case",
        "close",
        "delete",
        "continue",
        "cursor",
        "declare",
        "diagnostics",
        "else",
        "elsif",
        "end",
        "exception",
        "execute",
        "exit",
        "fetch",
        "first",
        "insert",
        "for",
        "foreach",
        "forward",
        "from",
        "get",
        "if",
        "in",
        "into",
        "last",
        "loop",
        "move",
        "next",
        "notice",
        "open",
        "others",
        "perform",
        "prior",
        "query",
        "raise",
        "relative",
        "select",
        "return",
        "reverse",
        "strict",
        "then",
        "update",
        "using",
        "warning",
        "when",
        "where",
        "while",
    ];
    let (code, comment) = split_line_comment(text);
    let mut result = String::with_capacity(text.len());
    let mut chars = code.char_indices().peekable();
    let mut quote = None;
    while let Some((start, ch)) = chars.next() {
        if matches!(ch, '\'' | '"') {
            if quote == Some(ch) {
                if chars.peek().is_some_and(|(_, next)| *next == ch) {
                    result.push(ch);
                    result.push(ch);
                    chars.next();
                    continue;
                }
                quote = None;
            } else if quote.is_none() {
                quote = Some(ch);
            }
            result.push(ch);
            continue;
        }
        if quote.is_none() && (ch.is_ascii_alphabetic() || ch == '_') {
            let mut end = start + ch.len_utf8();
            while let Some(&(index, next)) = chars.peek() {
                if next.is_ascii_alphanumeric() || next == '_' {
                    chars.next();
                    end = index + next.len_utf8();
                } else {
                    break;
                }
            }
            let word = &code[start..end];
            let lower = word.to_ascii_lowercase();
            if !variables.contains(&lower)
                && WORDS
                    .iter()
                    .any(|candidate| word.eq_ignore_ascii_case(candidate))
            {
                result.push_str(&word.to_ascii_uppercase());
            } else {
                result.push_str(word);
            }
        } else {
            result.push(ch);
        }
    }
    result.push_str(comment);
    result
}

fn collect_plpgsql_variables(parsed: &Value, body_ir: &ir::RoutineBody<'_>) -> HashSet<String> {
    let mut variables = HashSet::new();
    collect_refnames_from_json(parsed, &mut variables);
    for node in &body_ir.nodes {
        if node.kind == ir::BodyNodeKind::Declaration {
            if let Ok(tokens) = super::tokens::tokenize(node.text) {
                if let Some(first_ident) = tokens
                    .iter()
                    .find(|t| !t.is_comment() && t.kind == pg_query::protobuf::Token::Ident)
                {
                    variables.insert(first_ident.text.to_ascii_lowercase());
                }
            }
        }
    }
    variables
}

fn collect_refnames_from_json(value: &Value, variables: &mut HashSet<String>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(refname)) = map.get("refname") {
                if !refname.is_empty() {
                    variables.insert(refname.to_ascii_lowercase());
                }
            }
            for v in map.values() {
                collect_refnames_from_json(v, variables);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                collect_refnames_from_json(item, variables);
            }
        }
        _ => {}
    }
}

fn split_line_comment(text: &str) -> (&str, &str) {
    let bytes = text.as_bytes();
    let mut index = 0usize;
    let mut quote = None;
    while index < bytes.len() {
        let byte = bytes[index];
        if matches!(byte, b'\'' | b'"') {
            if quote == Some(byte) {
                if bytes.get(index + 1) == Some(&byte) {
                    index += 2;
                    continue;
                }
                quote = None;
            } else if quote.is_none() {
                quote = Some(byte);
            }
            index += 1;
            continue;
        }
        if quote.is_none() && bytes[index..].starts_with(b"--") {
            return text.split_at(index);
        }
        index += 1;
    }
    (text, "")
}

fn validate_plpgsql_equivalent(before: &Value, after: &Value) -> Result<(), FormatDiagnostic> {
    let mut before = before.clone();
    let mut after = after.clone();
    normalize_plpgsql(&mut before)?;
    normalize_plpgsql(&mut after)?;
    if before == after {
        Ok(())
    } else {
        Err(FormatDiagnostic::SemanticMismatch)
    }
}

fn normalize_plpgsql(value: &mut Value) -> Result<(), FormatDiagnostic> {
    match value {
        Value::Object(fields) => {
            fields.remove("lineno");
            if let Some(Value::String(type_name)) = fields.get_mut("typname") {
                *type_name = canonical_type_name(type_name);
            }
            if let Some(Value::String(query)) = fields.get("query").cloned() {
                let mode = fields.get("parseMode").and_then(Value::as_i64).unwrap_or(0);
                let canonical = match mode {
                    0 => canonical_postgresql(&query)?,
                    2 => canonical_postgresql(&format!("SELECT {query}"))?,
                    3 => {
                        let tokens = super::tokens::tokenize(&query)?;
                        let operator = ir::assignment_operator(&tokens)
                            .map(|index| &tokens[index])
                            .ok_or_else(|| {
                                unsupported(&query, "unrecognized PL/pgSQL assignment expression")
                            })?;
                        let target = &query[..operator.start];
                        let expression = &query[operator.end..];
                        serde_json::json!({
                            "target": target.trim(),
                            "expression": canonical_postgresql(&format!("SELECT {}", expression.trim()))?,
                        })
                    }
                    _ => {
                        return Err(unsupported(
                            &query,
                            format!("unrecognized PL/pgSQL parse mode {mode}"),
                        ));
                    }
                };
                fields.insert("query".into(), canonical);
            }
            for child in fields.values_mut() {
                normalize_plpgsql(child)?;
            }
        }
        Value::Array(items) => {
            for item in items {
                normalize_plpgsql(item)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn canonical_type_name(type_name: &str) -> String {
    let trimmed = type_name.trim();
    let lower = trimmed.to_ascii_lowercase();
    for (aliases, canonical) in [
        (&["smallint", "int2"][..], "int2"),
        (&["integer", "int", "int4"][..], "int4"),
        (&["bigint", "int8"][..], "int8"),
        (&["boolean", "bool"][..], "bool"),
        (&["character", "char"][..], "character"),
        (&["character varying", "varchar"][..], "varchar"),
        (&["bit varying", "varbit"][..], "varbit"),
        (&["numeric", "decimal"][..], "numeric"),
        (&["real", "float4"][..], "float4"),
        (&["double precision", "float", "float8"][..], "float8"),
        (&["time with time zone", "timetz"][..], "timetz"),
        (
            &["timestamp", "timestamp without time zone"][..],
            "timestamp",
        ),
        (
            &["timestamp with time zone", "timestamptz"][..],
            "timestamptz",
        ),
    ] {
        for alias in aliases {
            if lower == *alias {
                return canonical.to_owned();
            }
            if let Some(suffix) = lower.strip_prefix(alias)
                && (suffix.starts_with('(') || suffix.starts_with('['))
            {
                return format!("{canonical}{}", &trimmed[alias.len()..]);
            }
        }
    }
    trimmed.to_owned()
}

fn canonical_postgresql(source: &str) -> Result<Value, FormatDiagnostic> {
    let parsed = pg_query::parse(source)
        .map_err(|error| FormatDiagnostic::PostgreSqlParse(error.to_string()))?;
    let mut canonical = serde_json::to_value(parsed.protobuf)
        .map_err(|error| FormatDiagnostic::PostgreSqlParse(error.to_string()))?;
    strip_locations(&mut canonical);
    Ok(canonical)
}

fn unsupported(source: &str, feature: impl Into<String>) -> FormatDiagnostic {
    FormatDiagnostic::UnsupportedSyntax {
        feature: feature.into(),
        start: 0,
        end: source.len(),
    }
}
