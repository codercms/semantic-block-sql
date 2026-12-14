mod support;

#[test]
fn publication_add_table_column_lists() {
    support::assert_sql(
        "alter publication feed add table demo.readings(id,\"Count\"), demo.units(id);",
        "ALTER PUBLICATION feed ADD TABLE demo.readings (id, \"Count\"), demo.units (id);",
    );
    support::assert_sql(
        "alter publication feed add table demo.readings(\n id, -- keep this note\n label\n);",
        "ALTER PUBLICATION feed ADD TABLE\n    demo.readings (\n        id, -- keep this note\n        label\n    );",
    );
}

#[test]
fn temporary_ctas_on_commit_modes() {
    for action in ["drop", "delete rows", "preserve rows"] {
        support::assert_sql(
            &format!("create temp table sampled on commit {action} as select id from samples;"),
            &format!(
                "CREATE TEMP TABLE sampled ON COMMIT {} AS\nSELECT id\nFROM samples;",
                action.to_uppercase()
            ),
        );
    }
    support::assert_sql(
        "create temporary table sampled on commit drop as with ready as (select id from samples) select id from ready;",
        "CREATE TEMPORARY TABLE sampled ON COMMIT DROP AS\nWITH ready AS (\n    SELECT id\n    FROM samples\n)\nSELECT id\nFROM ready;",
    );
}

#[test]
fn ctas_query_calls_keep_function_spacing() {
    support::assert_sql(
        "create table snapshot as select lower(label) from readings;",
        "CREATE TABLE snapshot AS\nSELECT lower(label)\nFROM readings;",
    );
}

#[test]
fn nearby_unreviewed_forms_are_preserved() {
    for source in [
        "alter publication feed add table demo.readings(id) where (id > 0);",
        "create table sampled on commit drop as select id from samples;",
    ] {
        let result = semblock::format_sql(source, &Default::default()).unwrap();
        assert_eq!(result.output, source);
        assert_eq!(result.diagnostics.len(), 1);
        assert_eq!(result.diagnostics[0].rule_id, "syntax.unsupported");
    }
}
