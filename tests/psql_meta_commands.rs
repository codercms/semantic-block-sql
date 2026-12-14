use semblock::{FormatOptions, check_sql, format_sql_result};

#[test]
fn opted_in_commands_preserve_their_bytes_and_format_surrounding_sql() {
    let options = FormatOptions {
        psql_meta_commands: true,
        ..Default::default()
    };
    let source = "\\echo start\nselect 1;\n  \\timing on  \nselect 2;\n\\warn done";
    let expected = "\\echo start\nSELECT 1;\n  \\timing on  \nSELECT 2;\n\\warn done";
    let formatted = format_sql_result(source, &options);
    assert_eq!(formatted.output, expected, "{:?}", formatted.diagnostics);
    assert!(check_sql(expected, &options).compliant);
    assert!(!format_sql_result(expected, &options).changed);
    assert_eq!(
        format_sql_result(source, &Default::default()).output,
        source
    );
}

#[test]
fn psql_does_not_split_pending_queries_or_unreviewed_commands() {
    let options = FormatOptions {
        psql_meta_commands: true,
        ..Default::default()
    };
    for source in [
        "select 1\n\\echo pending\n;",
        "select 1\n\\gset\nselect 2;",
        "\\echo safe\nselect 1;\n\\if true\nselect 2;\n\\endif",
        "\\echo safe\nselect 1;\n\\echo `date`",
    ] {
        let result = format_sql_result(source, &options);
        assert_eq!(result.output, source);
        assert_eq!(result.diagnostics[0].rule_id, "syntax.parse_failure");
    }
}

#[test]
fn psql_does_not_treat_literal_comment_or_copy_data_as_commands() {
    let options = FormatOptions {
        psql_meta_commands: true,
        ..Default::default()
    };
    for (source, expected) in [
        (
            "\\echo start\nselect $$a\n\\echo literal\nb$$;\n/*\n\\warn comment\n*/\n\\timing on",
            "\\echo start\nSELECT $$a\n\\echo literal\nb$$;\n/*\n\\warn comment\n*/\n\\timing on",
        ),
        (
            "\\echo start\ncopy logs from stdin;\n\\echo payload\n\\.\nselect 1;",
            "\\echo start\nCOPY logs FROM STDIN;\n\\echo payload\n\\.\nSELECT 1;",
        ),
    ] {
        let result = format_sql_result(source, &options);
        assert_eq!(result.output, expected, "{:?}", result.diagnostics);
        assert!(check_sql(expected, &options).compliant);
    }
}

#[test]
fn terminating_semicolon_stays_before_command() {
    let options = FormatOptions {
        psql_meta_commands: true,
        semicolon_policy: semblock::SemicolonPolicy::Omit,
        ..Default::default()
    };
    let source = "select 1;\n\\echo flushed\nselect 2;";
    let expected = "SELECT 1;\n\\echo flushed\nSELECT 2";
    assert_eq!(format_sql_result(source, &options).output, expected);
    assert!(check_sql(expected, &options).compliant);
}

#[test]
fn configured_source_formatter_preserves_crlf_command_lines() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("semblock.toml");
    let example = semblock::config::Config::default().to_toml();
    assert!(example.contains("psql_meta_commands = false #"));
    std::fs::write(
        &path,
        example.replace("psql_meta_commands = false", "psql_meta_commands = true"),
    )
    .unwrap();
    let config = semblock::config::Config::load(Some(&path)).unwrap();
    let source = "  \\echo start  \r\nselect 1;\r\n\\timing off\r\n";
    let result = semblock::source::format_source(
        source,
        semblock::source::Language::Sql,
        &config.format,
        &config.go,
    )
    .unwrap();
    assert_eq!(
        result.output,
        "  \\echo start  \r\nSELECT 1;\r\n\\timing off\r\n"
    );
}
