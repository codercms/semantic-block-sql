mod support;

use semblock::FormatOptions;
use support::assert_sql_with as assert_format;

#[test]
fn merge_branch_ownership_respects_case_and_action_comments() {
    let source = "merge into bins t using incoming s on t.code = s.code when matched and case when s.enabled then true else false end then -- preserve\n update set quantity = case when s.quantity > 0 then s.quantity else 0 end when not matched then do /* keep */ nothing;";
    let options = FormatOptions::default();
    let result = semblock::format_sql(source, &options).unwrap();
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert!(
        result.diagnostics.iter().all(|d| d.fix_available),
        "{:?}",
        result.diagnostics
    );
    assert_ne!(source, result.output);
    assert!(result.output.contains("-- preserve"));
    assert!(result.output.contains("/* keep */"));
    assert_format(source, &result.output, &options);
}

#[test]
fn standalone_and_merge_actions_share_expanded_lists() {
    let merge = "MERGE INTO bins t\nUSING incoming s ON t.code = s.code\n\n";
    let options = FormatOptions::default();
    let values = "(\n    code,\n    quantity\n) VALUES (\n    s.code,\n    s.quantity\n);";
    for prefix in [
        "INSERT INTO bins ",
        &format!("{merge}WHEN NOT MATCHED THEN INSERT "),
    ] {
        let source = values.replace(") VALUES", ")\nVALUES");
        assert_format(
            &format!("{prefix}{source}"),
            &format!("{prefix}{values}"),
            &options,
        );
    }
    let set = "SET\n    quantity = s.quantity,\n    updated_at = NOW();";
    for prefix in [
        "UPDATE bins\n",
        &format!("{merge}WHEN MATCHED THEN UPDATE "),
    ] {
        let source = set.replace("NOW()", "now()");
        assert_format(
            &format!("{prefix}{source}"),
            &format!("{prefix}{set}"),
            &options,
        );
    }
}

#[test]
fn attaches_values_after_multiline_merge_insert_columns() {
    let prefix = "MERGE INTO bins t\nUSING incoming s ON t.code = s.code\n\nWHEN NOT MATCHED THEN INSERT (\n    code,\n    quantity\n)";
    for (input_gap, expected_gap, value_indent) in [
        ("\n    ", " ", ""),
        (" -- keep\n    ", " -- keep\n    ", "    "),
        ("\n\n    ", "\n\n    ", "    "),
        (
            " OVERRIDING USER VALUE\n    ",
            " OVERRIDING USER VALUE\n    ",
            "    ",
        ),
    ] {
        let source = format!("{prefix}{input_gap}VALUES (\n    s.code,\n    s.quantity\n);");
        let expected = format!(
            "{prefix}{expected_gap}VALUES (\n{value_indent}    s.code,\n{value_indent}    s.quantity\n{value_indent});"
        );
        assert_format(&source, &expected, &FormatOptions::default());
    }
}

#[test]
fn formats_merge_branches_as_owned_statement_blocks() {
    let source = "merge into public.items item using staging.items source on source.id = item.id when matched and source.deleted_at is not null then delete when matched then update set title = source.title, updated_at = now() when not matched then insert (id, title) values (source.id, source.title) returning item.id;";
    let expected = "MERGE INTO public.items item
USING staging.items source ON source.id = item.id

WHEN MATCHED AND source.deleted_at IS NOT NULL THEN DELETE

WHEN MATCHED THEN UPDATE SET
    title = source.title,
    updated_at = NOW()

WHEN NOT MATCHED THEN INSERT (id, title)
    VALUES (source.id, source.title)
RETURNING item.id;";

    assert_format(source, expected, &FormatOptions::default());
}

#[test]
fn supports_merge_do_nothing_and_insert_overriding() {
    let source = "merge into items target using incoming source on source.id = target.id when not matched by source then do nothing when not matched by target then insert (id) overriding user value values (source.id);";
    let expected = "MERGE INTO items target
USING incoming source ON source.id = target.id

WHEN NOT MATCHED BY SOURCE THEN DO NOTHING

WHEN NOT MATCHED BY TARGET THEN INSERT (id) OVERRIDING USER VALUE
    VALUES (source.id);";

    assert_format(source, expected, &FormatOptions::default());
}

#[test]
fn shares_with_ownership_with_merge() {
    let source = "with incoming as (select id,title from staging.items) merge into public.items target using incoming source on source.id = target.id when matched then update set title = source.title when not matched then insert (id,title) values (source.id,source.title) returning target.id;";
    let expected = "WITH incoming AS (\n    SELECT id, title\n    FROM staging.items\n)\nMERGE INTO public.items target\nUSING incoming source ON source.id = target.id\n\nWHEN MATCHED THEN UPDATE SET\n    title = source.title\n\nWHEN NOT MATCHED THEN INSERT (id, title)\n    VALUES (source.id, source.title)\nRETURNING target.id;";

    assert_format(source, expected, &FormatOptions::default());
}

#[test]
fn preserves_merge_comments_and_authored_branch_groups() {
    let source = "MERGE INTO items target\nUSING incoming source ON source.id = target.id\n\n-- remove stale rows\nWHEN MATCHED AND source.deleted_at IS NOT NULL THEN DELETE\n\n-- update live rows\nWHEN MATCHED THEN UPDATE SET\n    title = source.title, -- visible title\n    updated_at = NOW();\n";

    assert_format(source, source, &FormatOptions::default());
}
