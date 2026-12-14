mod support;

use semblock::{FormatOptions, format_sql_result};
use support::assert_sql;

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
