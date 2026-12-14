use std::collections::{HashMap, HashSet};

use pg_query::protobuf::Token;

use super::{FormatDiagnostic, FormatOptions, FormattedContent, SourceRange, tokens::tokenize};

pub(super) fn format_colon_bindings(
    source: &str,
    options: &FormatOptions,
    line_offset: usize,
) -> Option<Result<FormattedContent, FormatDiagnostic>> {
    let tokens = tokenize(source).ok()?;
    let reserved: HashSet<_> = tokens
        .iter()
        .filter(|token| token.kind == Token::Param)
        .filter_map(|token| token.text.strip_prefix('$')?.parse::<u32>().ok())
        .collect();
    let mut markers = HashMap::new();
    let mut adapted = String::new();
    let mut edits = Vec::new();
    let mut cursor = 0;
    let mut brackets = 0usize;
    let mut ordinal = 1u32;
    for (index, token) in tokens.iter().enumerate() {
        match token.kind {
            Token::Ascii91 => brackets += 1,
            Token::Ascii93 => brackets = brackets.saturating_sub(1),
            Token::Ascii58 if brackets == 0 => {
                let Some(previous) = super::tokens::previous_non_comment(&tokens, index) else {
                    continue;
                };
                if !matches!(
                    tokens[previous].kind,
                    Token::Select
                        | Token::Where
                        | Token::Having
                        | Token::On
                        | Token::Returning
                        | Token::Then
                        | Token::Else
                        | Token::And
                        | Token::Or
                        | Token::Not
                        | Token::Ascii40
                        | Token::Ascii44
                        | Token::Ascii61
                        | Token::Ascii43
                        | Token::Ascii45
                        | Token::Ascii42
                        | Token::Ascii47
                        | Token::Ascii60
                        | Token::Ascii62
                        | Token::LessEquals
                        | Token::GreaterEquals
                        | Token::NotEquals
                ) {
                    continue;
                }
                let Some(name) = tokens.get(index + 1).filter(|name| {
                    token.end == name.start
                        && name
                            .text
                            .as_bytes()
                            .first()
                            .is_some_and(|byte| byte.is_ascii_alphabetic() || *byte == b'_')
                        && name
                            .text
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                }) else {
                    continue;
                };
                while reserved.contains(&ordinal) {
                    ordinal = ordinal.checked_add(1)?;
                }
                let spelling = &source[token.start..name.end];
                let marker = format!("${ordinal:0width$}", width = spelling.len() - 1);
                ordinal = ordinal.checked_add(1)?;
                adapted.push_str(&source[cursor..token.start]);
                let start = adapted.len();
                adapted.push_str(&marker);
                edits.push((start, adapted.len(), token.start, name.end));
                markers.insert(marker, spelling);
                cursor = name.end;
            }
            _ => {}
        }
    }
    if markers.is_empty() {
        return None;
    }
    adapted.push_str(&source[cursor..]);
    let mut formatted = match super::format_native_document_once(&adapted, options, line_offset) {
        Err(FormatDiagnostic::PostgreSqlParse(_)) => return None,
        result => match result {
            Ok(formatted) => formatted,
            Err(error) => return Some(Err(error)),
        },
    };
    let mut restored = String::new();
    let mut seen = HashSet::new();
    let mut cursor = 0;
    let mut output_edits = Vec::new();
    for token in tokenize(&formatted.output).ok()? {
        if token.kind == Token::Param
            && let Some(&spelling) = markers.get(token.text)
        {
            if !seen.insert(token.text) {
                return Some(Err(FormatDiagnostic::SemanticMismatch));
            }
            restored.push_str(&formatted.output[cursor..token.start]);
            let start = restored.len();
            restored.push_str(spelling);
            output_edits.push((token.start, token.end, start, restored.len()));
            cursor = token.end;
        }
    }
    if seen.len() != markers.len() {
        return Some(Err(FormatDiagnostic::SemanticMismatch));
    }
    restored.push_str(&formatted.output[cursor..]);
    for diagnostic in &mut formatted.diagnostics {
        diagnostic.source_range = remap(diagnostic.source_range, &edits);
    }
    for range in &mut formatted.opaque_source_ranges {
        *range = remap(*range, &edits);
    }
    for range in &mut formatted.opaque_output_ranges {
        *range = remap(*range, &output_edits);
    }
    formatted.output = restored;
    Some(Ok(formatted))
}

fn remap(range: SourceRange, edits: &[(usize, usize, usize, usize)]) -> SourceRange {
    let offset = |position: usize, end_boundary| {
        let mut delta = 0;
        for &(start, end, original_start, original_end) in edits {
            if position <= start {
                break;
            }
            if position < end {
                return if end_boundary {
                    original_end
                } else {
                    original_start
                };
            }
            delta = original_end as isize - end as isize;
        }
        position.saturating_add_signed(delta)
    };
    SourceRange::new(offset(range.start, false), offset(range.end, true))
}
