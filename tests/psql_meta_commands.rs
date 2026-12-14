use semblock::{FormatOptions, check_sql, format_sql_result};

#[test]
fn keeps_getenv_and_quit_opaque_inside_conditional_scripts() {
    let options = FormatOptions {
        psql_meta_commands: true,
        ..Default::default()
    };
    let source = "\\getenv flag APP_FLAG\n\\if :flag\nselect 1;\n\\else\n\\quit\n\\endif\n";
    let expected = source.replace("select 1;", "SELECT 1;");
    assert_eq!(format_sql_result(source, &options).output, expected);
    assert!(check_sql(&expected, &options).compliant);
}

#[test]
fn formats_each_branch_without_evaluating_variables() {
    let options = FormatOptions {
        psql_meta_commands: true,
        ..Default::default()
    };
    let source = "\\set MODE 1\n\\if :MODE\nselect 1;\n\\elif :OTHER\n\\if :INNER\nselect 2;\n\\endif\n\\else\nselect 3;\n\\endif\n\\unset MODE\n";
    let expected = source.replace("select ", "SELECT ");
    assert_eq!(format_sql_result(source, &options).output, expected);
    assert!(check_sql(&expected, &options).compliant);
}

#[test]
fn rejects_malformed_conditionals_at_the_offending_command() {
    let options = FormatOptions {
        psql_meta_commands: true,
        ..Default::default()
    };
    for (source, command) in [
        ("select 1;\n\\endif\nselect 2;", "\\endif"),
        ("\\if :MODE\nselect 1;", "\\if"),
        ("\\if :MODE\n\\else\nselect 1;\n\\else\n\\endif", "\\else"),
        ("\\if :MODE\n\\else\n\\elif :OTHER\n\\endif", "\\elif"),
    ] {
        let result = format_sql_result(source, &options);
        assert_eq!(result.output, source);
        let diagnostic = &result.diagnostics[0];
        assert_eq!(diagnostic.rule_id, "syntax.psql_conditional");
        assert_eq!(diagnostic.severity, semblock::Severity::Error);
        assert_eq!(
            &source[diagnostic.source_range.start..diagnostic.source_range.end],
            command
        );
        assert_eq!(
            diagnostic.source_range.start,
            source.rfind(command).unwrap()
        );
    }
}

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
        "select 1;\n\\gset\nselect 2;",
        "\\echo safe\nselect 1;\n\\i extra.sql",
        "\\echo safe\nselect 1;\n\\echo `date`",
    ] {
        let result = format_sql_result(source, &options);
        assert_eq!(result.output, source);
        assert_eq!(result.diagnostics[0].rule_id, "syntax.parse_failure");
    }
}

#[test]
fn gset_terminates_one_pending_select_without_inserting_a_semicolon() {
    let options = FormatOptions {
        psql_meta_commands: true,
        semicolon_policy: semblock::SemicolonPolicy::Require,
        ..Default::default()
    };
    for command in ["\\gset", "\\gset flags_"] {
        let source = format!(
            "select 0;\nselect exists(select 1 from readings) as enabled\n{command}\n\\if :enabled\nselect 2;\n\\endif\n"
        );
        let expected = format!(
            "SELECT 0;\nSELECT\n    EXISTS (SELECT 1 FROM readings) AS enabled\n{command}\n\\if :enabled\nSELECT 2;\n\\endif\n"
        );
        let result = format_sql_result(&source, &options);
        assert_eq!(result.output, expected, "{:?}", result.diagnostics);
        assert!(check_sql(&expected, &options).compliant);
    }
}

#[test]
fn gset_leaves_unreviewed_buffers_unchanged() {
    let options = FormatOptions {
        psql_meta_commands: true,
        ..Default::default()
    };
    for source in [
        "\\gset\n",
        "select 1;\n\\gset\n",
        "select 1 \\gset\n",
        "select from\n\\gset\n",
        "select 1\n\\gset :prefix\n",
        "delete from readings returning id\n\\gset\n",
    ] {
        let result = format_sql_result(source, &options);
        assert_eq!(result.output, source);
        assert_eq!(
            result.diagnostics[0].rule_id, "syntax.parse_failure",
            "{source}"
        );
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
