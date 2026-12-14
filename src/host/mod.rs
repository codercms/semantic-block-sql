pub mod go;
mod go_string;
pub mod rust;

pub(super) fn looks_like_complete_sql_prefix(source: &str) -> bool {
    let trimmed = source.trim_start();
    let word = trimmed
        .bytes()
        .take_while(|byte| byte.is_ascii_alphabetic())
        .collect::<Vec<_>>();
    let Ok(word) = std::str::from_utf8(&word) else {
        return false;
    };
    matches!(
        word.to_ascii_uppercase().as_str(),
        "WITH"
            | "SELECT"
            | "INSERT"
            | "UPDATE"
            | "DELETE"
            | "MERGE"
            | "CREATE"
            | "ALTER"
            | "DROP"
            | "DO"
            | "CALL"
            | "GRANT"
            | "REVOKE"
            | "TRUNCATE"
            | "COMMENT"
            | "COPY"
            | "EXPLAIN"
            | "VACUUM"
            | "ANALYZE"
            | "REFRESH"
            | "LISTEN"
            | "NOTIFY"
    )
}

/// A located syntax error reported by a host-language parser.
#[derive(Debug, thiserror::Error)]
#[error("{stage} at {line}:{column} (bytes {start}-{end}): {detail}")]
pub struct HostSyntaxError {
    stage: &'static str,
    line: usize,
    column: usize,
    start: usize,
    end: usize,
    detail: String,
}

pub(super) fn syntax_error(
    source: &str,
    root: tree_sitter::Node<'_>,
    stage: &'static str,
) -> HostSyntaxError {
    let mut node = root;
    while !node.is_error() && !node.is_missing() {
        let mut cursor = node.walk();
        let Some(child) = node
            .children(&mut cursor)
            .find(tree_sitter::Node::has_error)
        else {
            break;
        };
        node = child;
    }
    let start = node.start_byte();
    let end = node.end_byte();
    let location = crate::text::SourceIndex::new(source).location(start);
    let detail = if node.is_missing() {
        format!("missing {}", node.kind())
    } else {
        let mut chars = source[start..end].chars();
        let snippet: String = chars.by_ref().take(60).collect();
        let ellipsis = if chars.next().is_some() { "…" } else { "" };
        format!("unexpected syntax near {snippet:?}{ellipsis}")
    };
    HostSyntaxError {
        stage,
        line: location.line,
        column: location.column,
        start,
        end,
        detail,
    }
}
