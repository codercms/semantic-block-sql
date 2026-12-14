# PostgreSQL coverage

This document is the user-facing capability overview for `semblock`.

It describes **fixture-backed structural support**, not every grammar production accepted by PostgreSQL. The formatter is intentionally closed-world: parser-valid syntax is rewritten only after its relevant AST shape and presentation ownership have been reviewed.

For exact machine behavior, see the [core `fmt` / `check` specification](semantic-block-sql-fmt-check-core-spec.md). For implementation progress and engineering gates, see the [implementation checklist](implementation-checklist.md).

`tests/synthetic_layout_regressions.rs` and `tests/desired_sql_coverage.rs`
cover the original layout failures and requested syntax expansions. Their
original 36 cases now pass. All examples are synthetic; support states below
remain scoped to reviewed AST shapes and executable fixtures.
All 22 follow-up cases in `tests/remaining_migration_regressions.rs` also pass.
The [0.3.0 coverage report](coverage-improvements-0.3.0.md) maps the improvements
to their fixtures and records the completed migration audit.

## Coverage model

There are three useful states:

| State | Behavior |
| --- | --- |
| Supported | Semblock owns and formats the reviewed construct. |
| Unsupported | The construct is valid PostgreSQL but outside the reviewed capability set; it remains byte-identical and reports `syntax.unsupported`. |
| Safety-skipped | The statement belongs to a supported family, but ownership or a safety invariant cannot be proven; it remains byte-identical and reports `format.statement_skipped`. |

Unsupported and safety-skipped statements are non-fatal by default. `--strict-unsupported` or `format.unsupported_policy = "error"` makes them fatal.

## Queries and expressions

Reviewed structural support includes:

- `SELECT` and `SELECT INTO`;
- ordinary and recursive CTEs;
- data-modifying CTEs;
- `SEARCH` and `CYCLE`;
- `UNION`, `INTERSECT`, and `EXCEPT`, including reviewed nested and parenthesized trees;
- scalar and predicate subqueries;
- result lists and function arguments;
- AST-bound `IN` / `NOT IN` value lists, including width-driven expansion,
  authored groups, comments, row values, and nested predicate owners;
- `WHERE` and `HAVING`;
- `GROUP BY` and `ORDER BY`;
- `LIMIT`, `OFFSET`, and `FETCH`;
- PostgreSQL row-lock strengths;
- `CASE`;
- filtered and ordered aggregates;
- named and inline window definitions;
- standalone, CTE-body, and derived `VALUES`, including `ORDER BY`, `LIMIT`, `OFFSET`,
  and `FETCH` suffixes;
- reviewed subqueries inside DML expressions.

Authored multiline list and predicate groups, blank lines, and comment boundaries are preserved as structural presentation choices.

Deploy safety fixtures in `tests/deploy_safety_regressions.rs` cover aggregate
calls sharing their alias name, partial-index first-pass layout, distinctness
comparison wrapping, and arbitrary COPY payload text with multiple regions,
type policies, CRLF, warning coordinates and strict atomicity.
Array constructors own verified element lists, including nested constructors,
comments, CASE conditions, and CHECK constraints. Array subscripts remain
separate syntax. Parenthesized join trees retain typed ownership of ON
predicates so long Boolean groups can wrap without removing parentheses.

### Operators and PostgreSQL expressions

Fixture-backed coverage includes common PostgreSQL-specific operator families and contexts, including:

- JSON/JSONB navigation and containment;
- JSONPath `@?` and `@@`;
- `hstore`;
- arrays;
- ranges and multiranges;
- network operators;
- full-text search;
- regular expressions;
- `OPERATOR(schema.operator)`;
- `LIKE`, `ILIKE`, and `SIMILAR TO`;
- `COLLATE`;
- `AT TIME ZONE`;
- `IS UNKNOWN`;
- named function arguments.

Reviewed JSON object builders and object aggregates carry typed key/value
argument groups into the shared list planner. The two builders and both object
aggregate families (including strict/unique variants), aggregate ordering,
DISTINCT/FILTER/OVER, nested values, comments, widths and ordinary-call controls
are covered by [JSON pair fixtures](../tests/json_key_value_layout.rs). This is a
layout preference for existing supported calls, not runtime overload resolution;
other qualified schemas, explicit VARIADIC, named arguments and odd-arity
builders keep ordinary layout.

The formatter preserves same-spelled identifiers when a token is not parser-owned grammar.
Explicit function names and their argument lists are bound to AST locations,
including legal keyword-like names such as `replace`, `left`, and `right`,
qualified/quoted names, and comments before the argument list. Parser-generated
LIKE/SIMILAR escape helpers retain operator ownership instead of claiming a
source function call.

## Relation sources and joins

Reviewed relation-source support includes:

- single and multiple relations;
- `JOIN` / `INNER JOIN`;
- `LEFT`, `RIGHT`, and `FULL` joins, with and without `OUTER`;
- `CROSS JOIN`;
- `NATURAL` join variants;
- `ON` and `USING`;
- authored multiline `ON` and `USING` groups;
- derived queries, including reviewed VALUES relations and row/alias lists;
- parenthesized join trees;
- `LATERAL`;
- function relation sources;
- `ROWS FROM`;
- `TABLESAMPLE`;
- reviewed alias column and column-definition lists;
- derived queries containing `WITH`.

Alias spelling is preserved from parser ownership even when PostgreSQL scans
the unquoted alias as a keyword. Fixture-backed coverage includes the complete
PostgreSQL 17 keyword table, every keyword legal as an unquoted relation alias,
all keywords as explicit output aliases, all bare labels as implicit output
aliases, every supported DML alias owner, join forms, CTEs, named windows,
views, relation alias columns, and function column definitions.

The same typed relation ownership is used in nested queries, CTEs, views, `INSERT ... SELECT`, DML `RETURNING`, `ON CONFLICT`, MERGE expressions, windows, and other reviewed query containers.
Function aliases may share the call name and omit AS, including aliases followed
by recordset column-definition lists. AST-bound call names cannot claim alias
tokens.
Function column-definition lists include their relation/join header and owning
query indentation in the width budget, including LATERAL sources.

## Data modification

Reviewed support includes:

### INSERT

- `VALUES`;
- query sources;
- `DEFAULT VALUES`;
- `OVERRIDING`;
- `RETURNING`;
- `ON CONFLICT`, including reviewed target predicates and `DO UPDATE` assignments.

### UPDATE

- assignment lists;
- `FROM`;
- `WHERE`;
- `RETURNING`;
- reviewed subqueries in expressions.

### DELETE

- `USING`;
- `WHERE`;
- `RETURNING`;
- reviewed subqueries in expressions.

### MERGE

PostgreSQL 17 `MERGE` is supported for reviewed:

- source relations;
- `ON` predicates;
- matched and not-matched branches;
- update/insert/delete actions;
- reviewed branch expressions and subqueries.

## DDL

Fixture-backed support includes:

- `DROP`, including `FUNCTION` / `PROCEDURE` with unnamed input-type signatures,
  empty or omitted signatures, qualified/quoted names, multiple targets,
  `IF EXISTS`, and `CASCADE` / `RESTRICT`;
- `TRUNCATE`;
- object and role `GRANT` / `REVOKE`;
- `COMMENT ON`;
- enum and composite types, including authored multiline composite fields;
- ordinary aggregate definitions with star or parameter signatures and reviewed
  transition/final/combine/serialization/moving/sort/parallel options;
- `ALTER INDEX ... ATTACH PARTITION`;
- domains;
- sequences;
- triggers;
- row-security policies;
- `CREATE TABLE`;
- partitioned tables with range/list/hash partition keys;
- `PARTITION OF` with reviewed range/list/hash/default bounds;
- inheritance;
- typed tables;
- reviewed access method, storage, tablespace, and `ON COMMIT` options;
- feature-rich `CREATE INDEX`;
- multi-action `ALTER TABLE`;
- `ALTER TABLE ... RENAME TO` and `RENAME CONSTRAINT ... TO`;
- `ALTER COLUMN ... TYPE` / `SET DATA TYPE`, including `COLLATE` and `USING`;
- independent table/action `IF EXISTS` guards, including multiple DROP COLUMN /
  DROP CONSTRAINT actions, optional COLUMN, CASCADE/RESTRICT, ONLY and `*`;
- reviewed REPLICA IDENTITY, INHERIT / NO INHERIT, OF / NOT OF, and
  ALTER CONSTRAINT deferrability changes;
- inherited-column options inside `CREATE TABLE ... PARTITION OF`;
- `CREATE VIEW`, including CTE-led queries and wrapped set-operation branches;
- `CREATE TABLE AS SELECT` with a plain target, including temporary tables,
  CTEs (including recursive CTEs), and `WITH NO DATA`. Temporary targets
  support `ON COMMIT DROP`, `ON COMMIT DELETE ROWS`, and
  `ON COMMIT PRESERVE ROWS`. Explicit target column lists and storage options
  remain outside this subset.
- `CREATE MATERIALIZED VIEW`, including reviewed storage options, CTE-led
  queries, and wrapped set-operation branches with owned data clauses.

Sequence options retain their authored order and wrap at parser-owned locations.
The same option capabilities cover GENERATED ALWAYS/BY DEFAULT AS IDENTITY in
CREATE TABLE columns and ALTER TABLE ADD GENERATED clauses, including SEQUENCE
NAME and authored option/comment groups.
Trigger headers own timing, UPDATE OF columns, relation, condition, execution,
and OLD/NEW transition-table clauses, including keyword-like transition aliases.
ALTER TABLE foreign-key clauses wrap at verified key/reference/action boundaries.

`tests/alter_table_clause_ownership.rs` and `tests/table_statement_matrix.rs`
cover the table-definition/action families, defaults/generated/check expressions,
foreign/primary/unique/exclusion keys, identity/storage/security/partition actions,
keyword-like names, comment-separated clauses, authored groups, CRLF and widths.
The matrices require strict acceptance, AST equivalence, idempotence and clean
check output; targeted goldens assert exact casing/layout and identifier spelling.
Constructed ownership tests reject contradictory AST guards, locations and names.
Keyword-case variants cover the same forms without changing strings or quoted
names. Grammar roles cover storage modes, generated/compression clauses,
deferrability, trigger/security actions and exclusion access methods. Operator
`NOT LIKE` retains keyword casing in table expressions.
Synthetic controls cover NO ACTION, RESTRICT, CASCADE, SET NULL/DEFAULT,
deferrability, and omission of referenced-column lists. Transition ROW aliases
remain unsupported.

## Operational and migration statements

`ALTER PUBLICATION ... ADD TABLE` and `DROP TABLE` support table lists,
including schema-qualified and quoted names. `ADD TABLE` also supports per-table
column lists. Publication settings, schema-wide actions, and row filters remain
outside this subset. See `tests/utility_sql_coverage.rs` and
`tests/coverage_publication_ctas.rs`.

Routine drops and top-level rollback are exercised by
`tests/migration_routine_utilities.rs`; named/output drop arguments, DROP ROUTINE,
DROP AGGREGATE, chained rollback and savepoints remain unsupported.
`tests/migration_layout_regressions.rs` covers IN-list widths and FOR-query
headers with nested queries and internal comments, including CRLF and repeat
formatting. FOR-query SQL retains canonical query layout rather than flattening
multiline output into the loop header.

Reviewed support includes:

- session/local `SET` values, `TO DEFAULT`, and `FROM CURRENT`;
- `BEGIN` with reviewed transaction modes;
- unchained `COMMIT` and `ROLLBACK`, including `WORK` / `TRANSACTION` and
  explicit `AND NO CHAIN` spellings;
- `COPY`, including protected `FROM STDIN` payloads;
- `CALL`;
- `EXPLAIN`;
- `VACUUM`;
- `ANALYZE` and `ANALYSE`, including both spellings in `VACUUM` options;
- `LOCK [TABLE]`, all eight lock modes, `ONLY`, relation lists and `NOWAIT`;
- `REFRESH MATERIALIZED VIEW`;
- `LISTEN`;
- `NOTIFY`;
- reviewed extension, schema, statistics, collation, and cast creation;
- reviewed `ALTER TYPE`, domain, policy, and rename forms.

`tests/deploy_ddl_coverage.rs` exercises these lock, table-rename and type-change
forms with golden outputs, keyword-like/quoted identifiers, list groups,
comments, width expansion and repeat formatting. Column renames remain outside
the reviewed rename capability set.

## SQL routines and PL/pgSQL

Reviewed SQL-standard routines support single and multiple SELECT/DML statements
in `BEGIN ATOMIC`, RETURN expressions inside atomic bodies, and inline SQL RETURN
bodies. `PARALLEL SAFE`, `RESTRICTED`, and `UNSAFE` options are reviewed.
Unsupported body statements or expressions preserve the complete routine.
Dollar-quoted LANGUAGE SQL functions and procedures reuse the canonical SQL
formatter for each embedded statement. Dollar tags, embedded literals, comments,
and authored groups are preserved. Common volatility, null-input, security,
leakproof, cost, rows, support, configuration, and parallel options are covered
by synthetic fixtures. Single-quoted and escape-string SQL bodies remain
unsupported; their contents are never decoded and rewritten speculatively.
Parser-backed PL/pgSQL support is described below.

External C declarations support one library literal or a library/symbol pair;
`internal` declarations support one symbol literal. Their signatures and
reviewed options share routine header layout. Body literals remain byte-identical
and are never treated as SQL. `tests/external_routine_coverage.rs` covers both
languages, comments, options, long literal lists, and an unreviewed language.

PL/pgSQL coverage includes:

- declarations, including parser-owned `%TYPE` and `%ROWTYPE` references;
- embedded SQL statements, including CTE-led SELECT/INSERT/UPDATE/DELETE and
  static `GRANT`, `ANALYZE`/`ANALYSE`, `TRUNCATE`, and reviewed
  `ALTER`/`CREATE`/`DROP`/`LOCK` forms through the canonical SQL formatter,
  including `ALTER COLUMN ... SET COMPRESSION`;
- procedural SELECT/RETURNING `INTO` targets and `STRICT`, preserved at their
  authored position separately from SQL table targets;
- `COMMIT` and `ROLLBACK`, including `AND CHAIN` and `AND NO CHAIN`;
- `IF` / `ELSIF` / `ELSE`;
- canonical SQL layout in IF/ELSIF and WHILE conditions, including nested EXISTS
  queries, comments, authored groups, long Boolean chains and CRLF, exercised by
  `tests/procedural_condition_layout.rs`;
- exception handlers;
- loops;
- `FOREACH`;
- procedural `CASE`;
- dynamic `EXECUTE`;
- cursor operations;
- `ASSERT`;
- `RETURN QUERY`;
- `RETURN NEXT`, reviewed `RAISE ... USING` options, and both `:=` and `=`
  assignment expressions;
- a parser-valid final `END` without a semicolon inside a dollar-quoted body;
- reviewed `EXIT` and `CONTINUE`;
- compact bodies.

Procedural SQL leaves reuse the canonical SQL formatter, preserving authored
groups and propagating unsupported/safety diagnostics. Routine width failures
obey statement-level default/strict policy. An indivisible protected literal
may exceed hard width with a warning; it does not excuse a breakable body line.
Synthetic fixtures in `tests/procedural_sql_coverage.rs` and the two regression
targets cover these reviewed shapes and still-unsupported parser neighbors.

Routine grammar such as `FUNCTION` / `PROCEDURE`, `RETURNS`, and `LANGUAGE` is bound to parser-owned locations so same-spelled identifiers and user-defined types remain identifiers.
Long function/procedure signatures and RETURNS TABLE column lists expand at
AST-verified item boundaries. SQL and PL/pgSQL declarations share the list
planner, preserving parameter defaults and authored comment/blank-line groups.

Optional built-in type-alias preferences apply within already-supported syntax
at parser-owned type locations and typed PL/pgSQL declarations. They do not
expand SQL syntax coverage: unsupported statements remain byte-identical, and
qualified, quoted, custom, and `float(p)` type names remain outside the rewrite.

## psql meta-commands

Set `[format] psql_meta_commands = true` to preserve reviewed standalone
psql commands while formatting SQL around them. The setting defaults to
`false`. A command must occupy its own physical line and follow an empty SQL
buffer or PostgreSQL statements terminated by a semicolon.

| Input | Expected behavior |
| --- | --- |
| `\echo start`, `\warn done`, or `\timing on` on its own line | Keep the command line verbatim and format neighboring SQL. |
| `\set MODE 1` or `\unset MODE` | Keep the line verbatim without changing any variable. |
| `\getenv flag APP_FLAG` or `\quit` | Keep the line verbatim without reading the environment or terminating formatting. |
| `\if :MODE`, nested `\if`, `\elif`, `\else`, and `\endif` | Keep directive lines verbatim and format SQL in every branch without evaluating conditions. |
| A duplicate `\else`, `\elif` after `\else`, or unmatched `\if` or `\endif` | Preserve the entire file and report `syntax.psql_conditional` at the offending command. |
| `select 1;` followed by `\echo done` | Emit `SELECT 1;` and retain the semicolon even with the omit policy. |
| One pending `select 1 AS enabled` followed by standalone `\gset` or `\gset flags_` | Format the SELECT, preserve the command, and keep the semicolon absent even with the require policy. |
| `select 1` followed by `\echo pending`, or an empty buffer followed by `\gset` | Preserve the entire file and report a parse failure. |
| `\i`, `\ir`, inline or chained commands, and backtick substitution | Outside the reviewed subset. Unrecognized input remains unchanged. |
| Command-like lines inside strings, comments, and `COPY FROM STDIN` data | Keep them as SQL text or data. Semblock does not split at those lines. |

Semblock never executes commands or performs variable substitution. SQL before
a command must parse natively to establish the boundary. A command after a
`COPY FROM STDIN` payload is outside the supported subset. For `\gset`,
only one pending native `SELECT` and an optional plain ASCII
alphanumeric/underscore prefix are covered. See
`tests/psql_meta_commands.rs` for exact output and error cases.

## Known unsupported boundaries

The following valid PostgreSQL forms are deliberately preserved as unsupported today and have explicit boundary tests:

- subpartition declarations that combine `PARTITION OF` with another `PARTITION BY`;
- `CREATE TABLE ... LIKE ...`;
- `CREATE TABLE ... AS ...`;
- `CREATE PUBLICATION`;
- `CREATE SUBSCRIPTION`;
- `XMLTABLE`;
- `JSON_TABLE`;
- advanced SQL-standard JSON query/value/aggregate forms that are not in the reviewed expression subset;
- SQL-standard routine body statements outside the reviewed SELECT/DML/RETURN boundary;
- ordered-set aggregate definitions and multi-setting `SET TRANSACTION` forms;
- VALUES set-operation branches and direct INSERT VALUES query suffixes.

This list highlights known high-value boundaries; it is not a promise that every PostgreSQL feature not listed here is already supported.

When adding syntax, semblock should continue to prefer an explicit capability record and regression fixture over permissive generic handling.

## Where to verify exact behavior

The most precise executable documentation is the test suite:

- `tests/coverage_layout_matrix.rs`
- `tests/coverage_joins.rs`
- `tests/coverage_operators.rs`
- `tests/coverage_set_operations.rs`
- `tests/coverage_support_boundaries.rs`
- the statement-family integration tests and realistic Go corpus

For contributor guidance on extending the capability set, see the [PostgreSQL extension guide](formatter-extension-guide.md).


## Rust embedding

The same SQL capability boundary applies in Rust ordinary/raw strings, including
`const` values and the reviewed SQLx macro positions documented in the
[user guide](user-guide.md#rust-source). Adding this host adapter introduces no
new PostgreSQL syntax support. The publication-query fixture proves nested
`NOT EXISTS`, joins, authored Boolean groups, and `$1` placeholders through the
Rust path; unsupported XML-table neighbors retain their source spelling and
diagnostics. See `tests/rust_host.rs` and `tests/fixtures/rust/` for evidence.

The [Go/Rust parity suite](host-sql-parity-tests.md) additionally exercises every
SQL input fixture and the existing valid SQL regression literals through both
adapters, comparing canonical output, unsupported/skipped diagnostics, semantic
equivalence where applicable, and idempotence. Permanent Go and Rust project
goldens have the same decoded SQL corpus, including migrations and PL/pgSQL.
This expands host integration evidence without adding PostgreSQL capabilities.

## Independent review combination coverage

[Review combination fixtures](../tests/review_combinations.rs) cover SQL header
comment-whitespace normalization across RETURN/atomic/dollar bodies, inline and
final body comments, atomic multiline literals, CTE plus derived VALUES owners,
optional transition-table AS, procedural INTO alias expansion/contraction and
modifiers, comment termination, target groups/widths/blank boundaries, and
unsupported-child identity/ranges under default and strict policies. A VALUES
subquery-element negative fixture retains that unreviewed boundary.

Multiline unsupported SQL leaves, with and without INTO, retain their diagnostic
identity and bytes through procedural rendering, including comments, tabs, blank
lines, CRLF and strict policy. JSON aggregate ORDER BY fixtures cover comment
continuations inside ORDER/BY and before sort expressions. These regressions
strengthen existing behavior without expanding the reviewed PostgreSQL grammar.

Over-width unsupported procedural leaves retain `syntax.unsupported` at both 80
and 160 columns, including strict policy and CRLF. Supported siblings still wrap
breakable predicates and report indivisible-width warnings. The protected output
ranges survive routine-header and preceding-statement shifts into document
validation; see the over-width fixture in `tests/review_combinations.rs`.

Nested relation indentation is covered by
[`tests/nested_relation_indentation.rs`](../tests/nested_relation_indentation.rs):
scalar queries, views with JSON aggregation, LATERAL nesting, comments, nested
JOIN wrappers and comma-separated wrapped sources. Wrapper contents indent one
level beneath their owner and closing parentheses align with it. These fixtures
strengthen layout coverage without expanding the PostgreSQL grammar boundary.

[`tests/temporal_type_casing.rs`](../tests/temporal_type_casing.rs) verifies lowercase
`timestamp`/`time` names and their complete `with/without time zone` suffixes in
table/ALTER declarations, casts, SQL signatures and PL/pgSQL declarations,
including precision modifiers and parser-accepted comments before the suffix.
CTE `WITH` and expression `AT TIME ZONE` remain uppercase; `NOW()` remains on the
built-in uppercase whitelist. This is a casing correction within existing syntax.

[`tests/nested_join_predicate_layout.rs`](../tests/nested_join_predicate_layout.rs)
covers expanded JOIN predicates with two and three enclosing Boolean wrappers,
scalar subqueries, CTE NOT MATERIALIZED and INSERT query sources. Predicate
ownership excludes enclosing relation delimiters; expanded wrappers and Boolean
connectors retain consistent indentation, equivalence and idempotence.

The same fixture covers comparison wrappers around expanded scalar queries,
including comments at query and comparison boundaries and compact neighboring
comparisons. Each expanded closing delimiter aligns with its own wrapper.

Nested EXISTS predicates in CTEs and SQL-standard routine bodies are also
covered: expanded WHERE contents sit exactly one level beneath their clause,
including when sibling subqueries have different Boolean layouts.

[`tests/predicate_opener_layout.rs`](../tests/predicate_opener_layout.rs) covers
the default-enabled, configurable clause/group opener preference across SELECT,
UPDATE, DELETE, INSERT SELECT, HAVING, JOIN/MERGE ON, both conflict WHERE owners
and partial indexes. API disabling, config round-trip/strict typing, CLI stdin,
comments, blank gaps, incomplete groups and soft-width header limits are covered.
This changes layout preference within existing supported grammar.

Canonical AST traversal is covered by `tests/ast_traversal_consistency.rs` and
the structural tests in `formatter/ast.rs`. Type-alias preferences now reach
array elements, aggregate filters, CASE operands, DDL defaults/CHECK expressions
and query suffixes through the same complete traversal. Unsupported SQL/JSON
inside aggregate FILTER/order or CASE operands is preserved and diagnosed like
the same expression in a SELECT target or DML RETURNING. These child contexts
no longer bypass existing unsupported-syntax checks; no new SQL/JSON grammar
is claimed.


JOIN predicate width regression coverage uses the complete rendered owner header
and displayed indentation. Synthetic fixtures exercise inclusive soft boundaries
across SELECT, NOT MATERIALIZED CTEs, INSERT, UPDATE FROM, DELETE USING and SQL
routines with the opener preference enabled/disabled. Root inline authored groups,
comment attachment, blank gaps, structural equivalence and repeated fmt/check
are covered; no PostgreSQL syntax capability changes are introduced.
