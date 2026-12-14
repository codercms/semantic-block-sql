use crate::text::SourceIndex;
mod ast;
mod diagnostics;
mod external_routine;
mod layout_ir;
mod ownership;
mod procedural;
mod result;
mod routine_header;
mod semantic_block;
mod sql_standard_routine;
mod structure;
mod tokens;
mod type_aliases;
mod validation;

use std::collections::BTreeMap;

use result::FormattedContent;
use serde::Deserialize;
use thiserror::Error;

pub use type_aliases::TypeAliasFamily;
pub use validation::validate_equivalent;

pub(crate) const INDENT_WIDTH: usize = 4;

pub use crate::text::SourceRange;
pub(crate) use diagnostics::failure_diagnostic;

/// Diagnostic severity independent from CLI exit-code policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Error,
    Warning,
}

/// One syntax, style, configuration, or safety diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Diagnostic {
    pub rule_id: String,
    pub severity: Severity,
    pub message: String,
    pub source_range: SourceRange,
    pub fix_available: bool,
}

impl Diagnostic {
    pub fn shifted(mut self, offset: usize) -> Self {
        self.source_range = self.source_range.shifted(offset);
        self
    }

    pub fn with_source_range(mut self, source_range: SourceRange) -> Self {
        self.source_range = source_range;
        self
    }
}

/// Fail-safe formatting result. Document-fatal failures retain the original
/// source; default-policy statement failures retain that statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatResult {
    pub output: String,
    pub diagnostics: Vec<Diagnostic>,
    pub changed: bool,
}

/// Style-checking result for one complete SQL unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckResult {
    pub diagnostics: Vec<Diagnostic>,
    pub compliant: bool,
}

/// Formatter style selected by callers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Style {
    /// Semantic Block SQL.
    #[default]
    SemanticBlock,
}

/// Policy for the terminal semicolon of the formatted unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SemicolonPolicy {
    /// Preserve whether the source has a terminal semicolon.
    #[default]
    Preserve,
    /// Add a terminal semicolon when the parsed statement boundary is clear.
    Require,
    /// Remove only the terminal semicolon of the formatted unit.
    Omit,
}

/// Policy for PostgreSQL's two not-equal spellings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotEqualPolicy {
    /// Preserve both `<>` and `!=` exactly as authored.
    #[default]
    Preserve,
    /// Normalize `<>` to `!=`.
    PreferBang,
}

/// Syntax-diagnostic capability selected by callers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnsupportedPolicy {
    /// Preserve opaque statements, emit warnings, and continue formatting.
    #[default]
    Skip,
    /// Preserve the complete input and emit opaque statements as errors.
    Error,
}

/// Syntax-diagnostic capability selected by callers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyntaxDiagnostics {
    /// Surface diagnostics from the already-required PostgreSQL parser.
    #[default]
    ParserAvailable,
}

/// Stable options shared by CLI, stdin, embedded SQL, and future IDE adapters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatOptions {
    pub style: Style,
    pub soft_line_width: usize,
    pub hard_line_width: usize,
    /// Prefer a sole outer predicate group's opener beside its clause keyword.
    pub inline_predicate_group_opener: bool,
    pub semicolon_policy: SemicolonPolicy,
    pub not_equal_policy: NotEqualPolicy,
    pub syntax_diagnostics: SyntaxDiagnostics,
    pub unsupported_policy: UnsupportedPolicy,
    pub colon_named_args: bool,
    pub pgx_named_args: bool,
    pub psql_meta_commands: bool,
    pub type_aliases: BTreeMap<TypeAliasFamily, String>,
}

impl Default for FormatOptions {
    fn default() -> Self {
        Self {
            style: Style::SemanticBlock,
            soft_line_width: 120,
            hard_line_width: 160,
            inline_predicate_group_opener: true,
            semicolon_policy: SemicolonPolicy::Preserve,
            not_equal_policy: NotEqualPolicy::Preserve,
            syntax_diagnostics: SyntaxDiagnostics::ParserAvailable,
            unsupported_policy: UnsupportedPolicy::Skip,
            colon_named_args: false,
            pgx_named_args: false,
            psql_meta_commands: false,
            type_aliases: BTreeMap::new(),
        }
    }
}

impl FormatOptions {
    pub(crate) fn validate(&self) -> Result<(), FormatDiagnostic> {
        if self.soft_line_width == 0 {
            return Err(FormatDiagnostic::InvalidOptions(
                "soft_line_width must be greater than zero".into(),
            ));
        }
        if self.hard_line_width < self.soft_line_width {
            return Err(FormatDiagnostic::InvalidOptions(
                "hard_line_width must be greater than or equal to soft_line_width".into(),
            ));
        }
        for (&family, spelling) in &self.type_aliases {
            if !family.accepts(spelling) {
                return Err(FormatDiagnostic::InvalidOptions(format!(
                    "format.type_aliases.{} has unsupported spelling `{spelling}`",
                    family.config_name()
                )));
            }
        }
        Ok(())
    }
}

/// Pure formatter result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormattedSql {
    pub output: String,
    pub changed: bool,
    pub warnings: Vec<FormatWarning>,
    pub diagnostics: Vec<Diagnostic>,
}

/// Non-fatal layout condition that callers may surface to users.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatWarning {
    /// A source token cannot be split, so its output line is necessarily wider
    /// than the configured hard limit.
    IndivisibleTokenExceedsHardWidth { line: usize, width: usize },
}

/// A formatter or safety-gate failure.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum FormatDiagnostic {
    #[error("invalid formatter options: {0}")]
    InvalidOptions(String),
    #[error("PostgreSQL parse failed: {0}")]
    PostgreSqlParse(String),
    #[error("PostgreSQL scan failed: {0}")]
    PostgreSqlScan(String),
    #[error("invalid psql conditional: {message}")]
    PsqlConditional {
        message: &'static str,
        range: SourceRange,
    },
    #[error("unsupported PostgreSQL syntax: {feature}")]
    UnsupportedSyntax {
        feature: String,
        start: usize,
        end: usize,
    },
    #[error("formatter ownership model failure: {0}")]
    Ownership(String),
    #[error("formatted SQL is not structurally equivalent to the input")]
    SemanticMismatch,
    #[error("protected token changed during formatting: {0}")]
    ProtectedTokenChanged(String),
    #[error("formatter is not idempotent")]
    NotIdempotent,
    #[error(
        "formatter left a breakable line {line} at width {width}, above hard limit {hard_limit}"
    )]
    HardLineExceeded {
        line: usize,
        width: usize,
        hard_limit: usize,
    },
}

struct StatementFormatError {
    diagnostic: FormatDiagnostic,
    source_range: Option<SourceRange>,
}

impl StatementFormatError {
    fn shifted(mut self, offset: usize) -> Self {
        self.source_range = self.source_range.map(|range| range.shifted(offset));
        if let FormatDiagnostic::UnsupportedSyntax { start, end, .. } = &mut self.diagnostic {
            *start += offset;
            *end += offset;
        }
        self
    }
}

impl From<FormatDiagnostic> for StatementFormatError {
    fn from(diagnostic: FormatDiagnostic) -> Self {
        Self {
            diagnostic,
            source_range: None,
        }
    }
}

impl From<validation::equivalence::EquivalenceError> for StatementFormatError {
    fn from(error: validation::equivalence::EquivalenceError) -> Self {
        Self {
            diagnostic: error.diagnostic,
            source_range: error.source_range,
        }
    }
}

/// Formats one or more complete PostgreSQL statements without touching files.
pub fn format_sql(source: &str, options: &FormatOptions) -> Result<FormattedSql, FormatDiagnostic> {
    let content = format_sql_content(source, options)?;
    Ok(FormattedSql {
        changed: content.output != source,
        output: content.output,
        warnings: content.warnings,
        diagnostics: content.diagnostics,
    })
}

fn format_sql_content(
    source: &str,
    options: &FormatOptions,
) -> Result<FormattedContent, FormatDiagnostic> {
    options.validate()?;
    let mut first = format_document_once(source, options)?;
    if options.unsupported_policy == UnsupportedPolicy::Error
        && first.diagnostics.iter().any(|diagnostic| {
            diagnostic.severity == Severity::Error
                && matches!(
                    diagnostic.rule_id.as_str(),
                    "syntax.unsupported" | "format.statement_skipped"
                )
        })
    {
        first.output = source.to_owned();
        first.opaque_output_ranges = first.opaque_source_ranges.clone();
        return Ok(first);
    }

    let second = format_document_once(&first.output, options)?;
    if first.output != second.output {
        return Err(FormatDiagnostic::NotIdempotent);
    }
    Ok(first)
}

fn format_document_once(
    source: &str,
    options: &FormatOptions,
) -> Result<FormattedContent, FormatDiagnostic> {
    format_document_content(source, options)
}

mod named_bindings;

fn format_regular_document_once(
    source: &str,
    options: &FormatOptions,
    source_line_offset: usize,
) -> Result<FormattedContent, FormatDiagnostic> {
    match format_native_document_once(source, options, source_line_offset) {
        Err(original @ FormatDiagnostic::PostgreSqlParse(_)) if options.colon_named_args => {
            named_bindings::format_colon_bindings(source, options, source_line_offset)
                .unwrap_or(Err(original))
        }
        result => result,
    }
}

fn format_native_document_once(
    source: &str,
    options: &FormatOptions,
    source_line_offset: usize,
) -> Result<FormattedContent, FormatDiagnostic> {
    let content = format_regular_document_content(source, options, source_line_offset)?;
    let base_output = content.output;
    let source_aliases = type_aliases::normalize(source, options, &content.opaque_source_ranges)?;
    let output_aliases =
        type_aliases::normalize(&base_output, options, &content.opaque_output_ranges)?;
    let (output, final_opaque_output_ranges) = if output_aliases.output == base_output {
        (base_output.clone(), content.opaque_output_ranges.clone())
    } else {
        let final_content =
            format_regular_document_content(&output_aliases.output, options, source_line_offset)?;
        (final_content.output, final_content.opaque_output_ranges)
    };
    let mut diagnostics = content.diagnostics;
    let warnings =
        semantic_block::validate_hard_width_except(&output, options, &final_opaque_output_ranges)?;
    let opaque_source_ranges = content.opaque_source_ranges;
    let mut style_diagnostics = diagnostics::style_diagnostics(source, &base_output, options)?;
    style_diagnostics.retain(|diagnostic| {
        !opaque_source_ranges.iter().any(|range| {
            diagnostic.source_range.start >= range.start && diagnostic.source_range.end <= range.end
        })
    });
    diagnostics.extend(style_diagnostics);
    diagnostics.extend(source_aliases.diagnostics);
    diagnostics.extend(diagnostics::warning_diagnostics(
        source,
        &base_output,
        &semantic_block::validate_hard_width_except(
            &base_output,
            options,
            &content.opaque_output_ranges,
        )?,
        options,
    )?);

    Ok(FormattedContent {
        output,
        warnings,
        diagnostics,
        opaque_source_ranges,
        opaque_output_ranges: final_opaque_output_ranges,
    })
}

fn format_document_content(
    source: &str,
    options: &FormatOptions,
) -> Result<FormattedContent, FormatDiagnostic> {
    if options.psql_meta_commands
        && let Some(result) = psql::format_script(source, options)
    {
        return result;
    }
    format_document_content_at(source, options, 0)
}

mod psql;

fn format_document_content_at(
    source: &str,
    options: &FormatOptions,
    source_line_offset: usize,
) -> Result<FormattedContent, FormatDiagnostic> {
    let Some(region) = find_copy_stdin_region(source)? else {
        return format_regular_document_once(source, options, source_line_offset);
    };
    let source_index = SourceIndex::new(source);

    let prefix =
        format_document_content_at(&source[..region.header_start], options, source_line_offset)?;
    let header_line_offset = SourceIndex::new(&prefix.output).completed_line_count();
    let header_source_line_offset =
        source_line_offset + source_index.location(region.header_start).line - 1;
    let header = format_regular_document_once(
        &source[region.header_start..region.header_end],
        options,
        header_source_line_offset,
    )
    .map_err(|error| shift_statement_error_lines(error, header_line_offset))?;
    let payload = &source[region.header_end..region.payload_end];
    let suffix_line_offset = header_line_offset
        + SourceIndex::new(&header.output).completed_line_count()
        + SourceIndex::new(payload).completed_line_count();
    let suffix_source_line_offset =
        source_line_offset + source_index.location(region.payload_end).line - 1;
    let suffix = format_document_content_at(
        &source[region.payload_end..],
        options,
        suffix_source_line_offset,
    )
    .map_err(|error| shift_statement_error_lines(error, suffix_line_offset))?;

    let warnings = prefix
        .warnings
        .into_iter()
        .map(|warning| (warning, 0))
        .chain(
            header
                .warnings
                .into_iter()
                .map(|warning| (warning, header_line_offset)),
        )
        .chain(
            suffix
                .warnings
                .into_iter()
                .map(|warning| (warning, suffix_line_offset)),
        )
        .map(|(warning, offset)| match warning {
            FormatWarning::IndivisibleTokenExceedsHardWidth { line, width } => {
                FormatWarning::IndivisibleTokenExceedsHardWidth {
                    line: line + offset,
                    width,
                }
            }
        })
        .collect();

    let header_output_offset = prefix.output.len();
    let suffix_output_offset = header_output_offset + header.output.len() + payload.len();
    let mut diagnostics = prefix.diagnostics;
    diagnostics.extend(
        header
            .diagnostics
            .into_iter()
            .map(|diagnostic| diagnostic.shifted(region.header_start)),
    );
    diagnostics.extend(
        suffix
            .diagnostics
            .into_iter()
            .map(|diagnostic| diagnostic.shifted(region.payload_end)),
    );
    let mut opaque_output_ranges = prefix.opaque_output_ranges;
    opaque_output_ranges.extend(
        header
            .opaque_output_ranges
            .into_iter()
            .map(|range| range.shifted(header_output_offset)),
    );
    let mut opaque_source_ranges = prefix.opaque_source_ranges;
    opaque_source_ranges.extend(
        header
            .opaque_source_ranges
            .into_iter()
            .map(|range| range.shifted(region.header_start)),
    );
    opaque_source_ranges.extend(
        suffix
            .opaque_source_ranges
            .into_iter()
            .map(|range| range.shifted(region.payload_end)),
    );
    opaque_output_ranges.extend(
        suffix
            .opaque_output_ranges
            .into_iter()
            .map(|range| range.shifted(suffix_output_offset)),
    );

    let mut output = String::with_capacity(source.len() + header.output.len());
    output.push_str(&prefix.output);
    output.push_str(&header.output);
    output.push_str(payload);
    output.push_str(&suffix.output);
    Ok(FormattedContent {
        warnings,
        output,
        diagnostics,
        opaque_source_ranges,
        opaque_output_ranges,
    })
}

fn format_regular_document_content(
    source: &str,
    options: &FormatOptions,
    source_line_offset: usize,
) -> Result<FormattedContent, FormatDiagnostic> {
    let parsed = pg_query::parse(source)
        .map_err(|error| FormatDiagnostic::PostgreSqlParse(error.to_string()))?;
    let split = pg_query::split_with_parser(source)
        .map_err(|error| FormatDiagnostic::PostgreSqlParse(error.to_string()))?;
    if parsed.protobuf.stmts.is_empty() {
        let formatted =
            format_supported_statement(source, options).map_err(|error| error.diagnostic)?;
        return Ok(FormattedContent {
            warnings: Vec::new(),
            output: formatted.output,
            diagnostics: Vec::new(),
            opaque_source_ranges: Vec::new(),
            opaque_output_ranges: Vec::new(),
        });
    }
    if split.len() != parsed.protobuf.stmts.len() {
        return Err(FormatDiagnostic::Ownership(
            "PostgreSQL parser and splitter disagree on statement count".into(),
        ));
    }
    let source_index = SourceIndex::new(source);
    let mut output = String::with_capacity(source.len());
    let mut cursor = 0usize;
    let mut diagnostics = Vec::new();
    let mut opaque_source_ranges = Vec::new();
    let mut opaque_output_ranges = Vec::new();

    for raw in &parsed.protobuf.stmts {
        let (start, end) = statement_span(source, raw);
        if start < cursor || end < start {
            return Err(FormatDiagnostic::Ownership(
                "PostgreSQL statement ranges overlap or are out of order".into(),
            ));
        }
        output.push_str(&normalize_document_gap(&source[cursor..start], false));
        let statement = &source[start..end];
        let statement_output_start = output.len();
        let routine = is_routine_statement(raw);
        match format_statement_once(statement, raw, options) {
            Ok(formatted) => {
                opaque_source_ranges.extend(
                    formatted
                        .opaque_source_ranges
                        .iter()
                        .map(|range| range.shifted(start)),
                );
                opaque_output_ranges.extend(
                    formatted
                        .opaque_output_ranges
                        .iter()
                        .map(|range| range.shifted(statement_output_start)),
                );
                output.push_str(&formatted.output);
                if routine {
                    diagnostics.extend(
                        formatted
                            .diagnostics
                            .into_iter()
                            .map(|diagnostic| diagnostic.shifted(start)),
                    );
                }
            }
            Err(error)
                if matches!(error.diagnostic, FormatDiagnostic::UnsupportedSyntax { .. }) =>
            {
                output.push_str(statement);
                opaque_source_ranges.push(SourceRange::new(start, end));
                opaque_output_ranges.push(SourceRange::new(statement_output_start, output.len()));
                diagnostics.push(
                    diagnostics::unsupported_diagnostic(
                        statement,
                        &error.diagnostic,
                        options.unsupported_policy,
                    )
                    .shifted(start),
                );
            }
            Err(error) => {
                output.push_str(statement);
                opaque_source_ranges.push(SourceRange::new(start, end));
                opaque_output_ranges.push(SourceRange::new(statement_output_start, output.len()));
                let statement_line = source_line_offset + source_index.location(start).line;
                diagnostics.push(
                    diagnostics::statement_skipped_diagnostic(
                        statement,
                        &error.diagnostic,
                        options.unsupported_policy,
                        statement_line,
                        error.source_range,
                    )
                    .shifted(start),
                );
            }
        }
        cursor = end;
    }
    output.push_str(&normalize_document_gap(&source[cursor..], true));
    Ok(FormattedContent {
        warnings: Vec::new(),
        output,
        diagnostics,
        opaque_source_ranges,
        opaque_output_ranges,
    })
}

fn shift_statement_error_lines(error: FormatDiagnostic, line_offset: usize) -> FormatDiagnostic {
    match error {
        FormatDiagnostic::HardLineExceeded {
            line,
            width,
            hard_limit,
        } => FormatDiagnostic::HardLineExceeded {
            line: line + line_offset,
            width,
            hard_limit,
        },
        other => other,
    }
}

#[derive(Debug, Clone, Copy)]
struct CopyStdinRegion {
    header_start: usize,
    header_end: usize,
    payload_end: usize,
}

fn find_copy_stdin_region(source: &str) -> Result<Option<CopyStdinRegion>, FormatDiagnostic> {
    use pg_query::protobuf::node::Node;

    let mut statement_start = 0usize;
    for semicolon in top_level_semicolons(source) {
        let candidate = &source[statement_start..=semicolon];
        let leading = candidate
            .char_indices()
            .find(|(_, character)| !character.is_whitespace())
            .map_or(candidate.len(), |(index, _)| index);
        let header_start = statement_start + leading;
        if header_start <= semicolon {
            let header = &source[header_start..=semicolon];
            if let Ok(parsed) = pg_query::parse(header)
                && parsed.protobuf.stmts.len() == 1
                && matches!(
                    parsed.protobuf.stmts[0]
                        .stmt
                        .as_deref()
                        .and_then(|node| node.node.as_ref()),
                    Some(Node::CopyStmt(copy))
                        if copy.is_from && !copy.is_program && copy.filename.is_empty()
                )
            {
                let header_end = semicolon + 1;
                if let Some(payload_end) = copy_stdin_payload_end(source, header_end) {
                    return Ok(Some(CopyStdinRegion {
                        header_start,
                        header_end,
                        payload_end,
                    }));
                }
            }
        }
        statement_start = semicolon + 1;
    }
    Ok(None)
}

fn copy_stdin_payload_end(source: &str, header_end: usize) -> Option<usize> {
    let mut cursor = header_end;
    while cursor < source.len() {
        let line_end = source[cursor..]
            .find('\n')
            .map_or(source.len(), |offset| cursor + offset + 1);
        let line = source[cursor..line_end].trim_end_matches(['\n', '\r']);
        if line == r"\." {
            return Some(line_end);
        }
        cursor = line_end;
    }
    None
}

fn top_level_semicolons(source: &str) -> Vec<usize> {
    #[derive(Clone, Copy)]
    enum State<'a> {
        Normal,
        Single,
        Double,
        Dollar(&'a str),
        LineComment,
        BlockComment(usize),
    }

    let bytes = source.as_bytes();
    let mut semicolons = Vec::new();
    let mut state = State::Normal;
    let mut index = 0usize;
    while index < bytes.len() {
        match state {
            State::Normal => match bytes[index] {
                b'\'' => {
                    state = State::Single;
                    index += 1;
                }
                b'"' => {
                    state = State::Double;
                    index += 1;
                }
                b'-' if bytes.get(index + 1) == Some(&b'-') => {
                    state = State::LineComment;
                    index += 2;
                }
                b'/' if bytes.get(index + 1) == Some(&b'*') => {
                    state = State::BlockComment(1);
                    index += 2;
                }
                b'$' => {
                    if let Some((tag, end)) = dollar_tag_at(source, index) {
                        state = State::Dollar(tag);
                        index = end;
                    } else {
                        index += 1;
                    }
                }
                b';' => {
                    semicolons.push(index);
                    index += 1;
                }
                _ => index += 1,
            },
            State::Single => {
                if bytes[index] == b'\'' {
                    if bytes.get(index + 1) == Some(&b'\'') {
                        index += 2;
                    } else {
                        state = State::Normal;
                        index += 1;
                    }
                } else {
                    index += 1;
                }
            }
            State::Double => {
                if bytes[index] == b'"' {
                    if bytes.get(index + 1) == Some(&b'"') {
                        index += 2;
                    } else {
                        state = State::Normal;
                        index += 1;
                    }
                } else {
                    index += 1;
                }
            }
            State::Dollar(tag) => {
                if bytes[index..].starts_with(tag.as_bytes()) {
                    state = State::Normal;
                    index += tag.len();
                } else {
                    index += 1;
                }
            }
            State::LineComment => {
                if bytes[index] == b'\n' {
                    state = State::Normal;
                }
                index += 1;
            }
            State::BlockComment(depth) => {
                if bytes[index] == b'/' && bytes.get(index + 1) == Some(&b'*') {
                    state = State::BlockComment(depth + 1);
                    index += 2;
                } else if bytes[index] == b'*' && bytes.get(index + 1) == Some(&b'/') {
                    state = if depth == 1 {
                        State::Normal
                    } else {
                        State::BlockComment(depth - 1)
                    };
                    index += 2;
                } else {
                    index += 1;
                }
            }
        }
    }
    semicolons
}

fn dollar_tag_at(source: &str, start: usize) -> Option<(&str, usize)> {
    let bytes = source.as_bytes();
    let mut end = start + 1;
    while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
        end += 1;
    }
    if bytes.get(end) == Some(&b'$') {
        let tag = &source[start..=end];
        Some((tag, end + 1))
    } else {
        None
    }
}

fn is_routine_statement(raw: &pg_query::protobuf::RawStmt) -> bool {
    use pg_query::protobuf::node::Node;
    matches!(
        raw.stmt.as_deref().and_then(|node| node.node.as_ref()),
        Some(Node::DoStmt(_) | Node::CreateFunctionStmt(_))
    )
}

fn format_statement_once(
    source: &str,
    raw: &pg_query::protobuf::RawStmt,
    options: &FormatOptions,
) -> Result<FormattedContent, StatementFormatError> {
    if is_routine_statement(raw) {
        if let Some(pg_query::protobuf::node::Node::CreateFunctionStmt(statement)) =
            raw.stmt.as_deref().and_then(|node| node.node.as_ref())
            && statement.options.iter().any(|node| {
                matches!(node.node.as_ref(), Some(pg_query::protobuf::node::Node::DefElem(option))
                    if option.defname == "language" && routine_header::option_string(option).is_some_and(|value| matches!(value.as_str(), "c" | "internal")))
            }) {
            return external_routine::format_single_routine(source, options).map(Into::into);
        }
        if let Some(pg_query::protobuf::node::Node::CreateFunctionStmt(statement)) =
            raw.stmt.as_deref().and_then(|node| node.node.as_ref())
            && (statement.sql_body.is_some() || statement.options.iter().any(|node| {
                matches!(node.node.as_ref(), Some(pg_query::protobuf::node::Node::DefElem(option))
                    if option.defname == "language" && routine_header::option_string(option).as_deref() == Some("sql"))
            }))
        {
            return sql_standard_routine::format_single_routine(source, options).map(Into::into);
        }
        return procedural::format_single_routine(source, options).map_err(Into::into);
    }
    format_supported_statement(source, options).map(Into::into)
}

fn format_supported_statement(
    source: &str,
    options: &FormatOptions,
) -> Result<FormattedSql, StatementFormatError> {
    let document = validation::parse_supported_postgresql(source)?;
    let output = match options.style {
        Style::SemanticBlock => semantic_block::format(source, options, &document)?,
    };
    let output_document = validation::parse_supported_postgresql(&output)?;
    validation::equivalence::validate_equivalent_located(source, &output)?;
    let source_identifiers = semantic_block::identifier_spellings(source, &document)?;
    let output_identifiers = semantic_block::identifier_spellings(&output, &output_document)?;
    if source_identifiers != output_identifiers {
        return Err(FormatDiagnostic::ProtectedTokenChanged(
            "parser-owned identifier spelling changed".into(),
        )
        .into());
    }
    let second_pass = match options.style {
        Style::SemanticBlock => semantic_block::format(&output, options, &output_document)?,
    };
    if output != second_pass {
        return Err(FormatDiagnostic::NotIdempotent.into());
    }
    let warnings = semantic_block::validate_hard_width(&output, options)?;
    let mut result_diagnostics = diagnostics::style_diagnostics(source, &output, options)?;
    result_diagnostics.extend(diagnostics::warning_diagnostics(
        source, &output, &warnings, options,
    )?);
    Ok(FormattedSql {
        changed: output != source,
        output,
        warnings,
        diagnostics: result_diagnostics,
    })
}

fn normalize_document_gap(source: &str, final_gap: bool) -> String {
    let mut output = String::with_capacity(source.len());
    for segment in source.split_inclusive('\n') {
        if let Some(line) = segment.strip_suffix('\n') {
            let line = line.strip_suffix('\r').unwrap_or(line);
            output.push_str(line.trim_end_matches(tokens::is_removable_trailing_whitespace));
            output.push('\n');
        } else if final_gap {
            output.push_str(segment.trim_end_matches(tokens::is_removable_trailing_whitespace));
        } else {
            output.push_str(segment);
        }
    }
    output
}

fn statement_span(source: &str, raw: &pg_query::protobuf::RawStmt) -> (usize, usize) {
    let raw_start = usize::try_from(raw.stmt_location)
        .unwrap_or(0)
        .min(source.len());
    let leading_whitespace = source[raw_start..]
        .char_indices()
        .find(|(_, character)| !character.is_whitespace())
        .map_or(source.len() - raw_start, |(index, _)| index);
    let start = raw_start
        .saturating_add(leading_whitespace)
        .min(source.len());
    let length = usize::try_from(raw.stmt_len).unwrap_or(0);
    let mut end = if length == 0 {
        source.len()
    } else {
        raw_start.saturating_add(length).min(source.len())
    };
    if source.as_bytes().get(end) == Some(&b';') {
        end += 1;
    }
    (start, end)
}

/// Formats SQL without exposing an error-only partial-result path.
///
/// Document parse and split failures return the original source unchanged.
/// With the default policy, a later statement-level failure preserves that
/// complete statement while independent siblings may still be formatted.
pub fn format_sql_result(source: &str, options: &FormatOptions) -> FormatResult {
    match format_sql(source, options) {
        Ok(formatted) => FormatResult {
            output: formatted.output,
            diagnostics: formatted.diagnostics,
            changed: formatted.changed,
        },
        Err(error) => FormatResult {
            output: source.to_owned(),
            diagnostics: vec![diagnostics::failure_diagnostic(source, &error)],
            changed: false,
        },
    }
}

/// Checks mandatory formatting rules without modifying the source.
pub fn check_sql(source: &str, options: &FormatOptions) -> CheckResult {
    let formatted = format_sql_result(source, options);
    let has_error = formatted
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == Severity::Error);
    CheckResult {
        compliant: !formatted.changed && !has_error,
        diagnostics: formatted.diagnostics,
    }
}
