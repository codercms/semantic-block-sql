mod support;

#[test]
fn pgx_opt_in_preserves_adjacent_names_without_joining_native_operators() {
    let options = FormatOptions {
        pgx_named_args: true,
        colon_named_args: true,
        ..Default::default()
    };
    let input = "select @Balance, @ balance, payload @> $1, :reading_id, '@Other' from readings;";
    let expected =
        "SELECT @Balance, @ balance, payload @> $1, :reading_id, '@Other' FROM readings;";
    let result = semblock::format_sql(input, &options).unwrap();
    assert_eq!(result.output, expected);
    assert!(semblock::check_sql(expected, &options).compliant);
    for source in ["select @Balance from;", "select @Balance + ;"] {
        let result = semblock::format_sql_result(source, &options);
        assert_eq!(result.output, source);
        assert_eq!(result.diagnostics[0].rule_id, "syntax.parse_failure");
    }
}

use semblock::{FormatOptions, format_sql_result};
use support::assert_sql;

#[test]
fn enabled_colon_bindings_round_trip_with_native_sql() {
    let options = FormatOptions {
        colon_named_args: true,
        ..Default::default()
    };
    let source = "select @balance, samples[:upper], samples[lower:upper], :reading_id::int, $1, :reading_id, ':other';";
    let expected = "SELECT @ balance, samples[:upper], samples[lower:upper], :reading_id::int, $1, :reading_id, ':other';";
    let result = semblock::format_sql(source, &options).unwrap();
    assert_eq!(result.output, expected);
    assert!(result.diagnostics.iter().all(|d| d.fix_available));
    assert!(semblock::check_sql(expected, &options).compliant);
    for source in ["select :reading_id FROM;", "select :reading_id + ;"] {
        let result = format_sql_result(source, &options);
        assert_eq!(result.output, source);
        assert_eq!(result.diagnostics[0].rule_id, "syntax.parse_failure");
        assert_eq!(result.diagnostics[0].severity, semblock::Severity::Error);
    }
}

#[test]
fn generated_config_explains_the_opt_in_and_go_uses_it() {
    let defaults = semblock::config::Config::default();
    let example = defaults.to_toml();
    assert!(example.contains("colon_named_args = false #"));
    assert!(example.contains("pgx_named_args = false #"));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("semblock.toml");
    std::fs::write(
        &path,
        example
            .replace("colon_named_args = false", "colon_named_args = true")
            .replace("pgx_named_args = false", "pgx_named_args = true"),
    )
    .unwrap();
    let config = semblock::config::Config::load(Some(&path)).unwrap();
    let source =
        "package sample\n// semblock:sql\nvar query = `select :reading_id::int, @ReadingID`\n";
    let result = semblock::host::go::format_go_source(source, &config.format, &config.go).unwrap();
    assert!(
        result
            .output
            .contains("`SELECT :reading_id::int, @ReadingID`"),
        "{}",
        result.output
    );
}

#[test]
fn fallback_preserves_native_json_colons_and_copy_payload() {
    let options = FormatOptions {
        colon_named_args: true,
        ..Default::default()
    };
    let source =
        "copy readings from stdin;\n:untouched\n\\.\nselect json_object('n':value), :reading_id;";
    let formatted = semblock::format_sql(source, &options).unwrap();
    assert!(formatted.output.contains("\n:untouched\n\\.\n"));
    assert!(formatted.output.contains(":reading_id"));
    assert!(formatted.output.contains("value"));
    assert!(semblock::check_sql(&formatted.output, &options).compliant);
}

#[test]
fn postgres_at_operators_are_valid_without_binding_support() {
    assert_sql(
        "select @balance, payload @> $1, payload <@ $2, payload @? '$.active' from readings;",
        "SELECT @ balance, payload @> $1, payload <@ $2, payload @? '$.active' FROM readings;",
    );
}

#[test]
fn postgres_slice_colons_are_valid_without_binding_support() {
    assert_sql(
        "select samples[:upper], samples[lower:upper], samples[lower:], samples[1:2]::int[];",
        "SELECT samples[:upper], samples[lower:upper], samples[lower:], samples[1:2]::int[];",
    );
}

#[test]
fn placeholder_spellings_inside_literals_and_comments_are_sql_text() {
    assert_sql(
        "select '@name', ':name', $$@name :name$$; -- @name :name",
        "SELECT '@name', ':name', $$@name :name$$; -- @name :name",
    );
}

#[test]
fn colon_binding_without_opt_in_reports_the_original_colon_and_preserves_the_file() {
    let source = "select 1;\nselect :reading_id::int;\nselect 2;";
    let result = format_sql_result(source, &FormatOptions::default());
    assert_eq!(result.output, source);
    assert!(!result.changed);
    let [diagnostic] = result.diagnostics.as_slice() else {
        panic!("{:?}", result.diagnostics);
    };
    assert_eq!(diagnostic.rule_id, "syntax.parse_failure");
    assert_eq!(diagnostic.severity, semblock::Severity::Error);
    assert_eq!(
        &source[diagnostic.source_range.start..diagnostic.source_range.end],
        ":"
    );
}

#[test]
fn a_colon_fallback_can_leave_native_at_expressions_and_slices_alone() {
    let source = "SELECT @balance, samples[:upper], samples[lower:upper], :reading_id::int, $1;";
    assert!(pg_query::parse(source).is_err());

    // Model the parser input after replacing only the non-native binding.
    let adapted = source.replace(":reading_id", "$2");
    assert!(pg_query::parse(&adapted).is_ok());

    // Replacing every placeholder-looking sequence can also produce valid SQL,
    // so a successful parse of the adapted input is not proof of preservation.
    let over_adapted = adapted
        .replace("@balance", "$3")
        .replace("[:upper]", "[$4]");
    assert!(pg_query::parse(&over_adapted).is_ok());
    assert!(semblock::validate_equivalent(&adapted, &over_adapted).is_err());
}

#[test]
fn replacing_a_binding_does_not_make_unrelated_malformed_sql_valid() {
    for (source, replacement) in [
        ("SELECT :reading_id FROM;", "SELECT $1 FROM;"),
        ("SELECT :reading_id + ;", "SELECT $1 + ;"),
        (
            "SELECT :reading_id, samples[lower:upper;",
            "SELECT $1, samples[lower:upper;",
        ),
    ] {
        assert!(pg_query::parse(source).is_err(), "{source}");
        assert!(pg_query::parse(replacement).is_err(), "{replacement}");
    }
}
