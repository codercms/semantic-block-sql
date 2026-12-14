# User guide

This guide contains operational details intentionally kept out of the project README. The authoritative formatter behavior is defined by the [core `fmt` / `check` specification](semantic-block-sql-fmt-check-core-spec.md).

## Commands

COPY FROM STDIN payloads are preserved byte-for-byte and excluded from SQL
scanning, type-alias normalization and width diagnostics. Statements on either
side still receive normal formatting and precise diagnostics; strict failures
restore the complete document. Synthetic safety cases are recorded in
`tests/deploy_safety_regressions.rs`.

Short SQL authored with separate `SELECT`, `FROM`, and `WHERE` lines keeps those
clause breaks, including in Go and Rust literals. An already compliant query
therefore produces no formatting difference in `check` or `diff`. Short queries
authored on one line may remain compact; casing, spacing, nesting, and width
rules still apply.

The same clause-boundary rule applies to `UPDATE`, `DELETE`, and `INSERT`,
including partial multiline layouts and `ON CONFLICT` actions. `DEFAULT VALUES`
stays together. Authored blank boundaries in reviewed table, index, view,
materialized-view, and ALTER layouts are retained alongside mandatory nesting
and action-group separation.

Migration support includes `DROP FUNCTION` / `DROP PROCEDURE` with unnamed
input-type signatures and unchained top-level `ROLLBACK`. Long `IN` / `NOT IN`
value lists wrap at item boundaries. Query-backed PL/pgSQL `FOR` loops retain
canonical SQL layout and comments inside the header. See [SQL coverage](sql-coverage.md)
for the exact supported forms; unsupported neighbors keep the existing skip or
strict-error behavior and exit codes.

Reviewed migration DDL also includes table and constraint renames, column type
changes with `USING`, and `LOCK TABLE` with all eight modes and `NOWAIT`.
Static ALTER/CREATE/DROP/LOCK statements inside PL/pgSQL use the same SQL
capability checks and layout, including column compression changes. Unsupported
leaves keep their source text and diagnostics; strict mode retains the complete
document. Both `ANALYZE` and `ANALYSE` are accepted, including VACUUM options;
formatting preserves the selected spelling in uppercase.
IF/ELSIF and WHILE conditions also reuse SQL expression and subquery layout,
so long EXISTS queries wrap while retaining comments and authored groups.

Expanded `json_build_object`/`jsonb_build_object` calls prefer a key and its value
on the same line. The same rule applies to `json_object_agg`/`jsonb_object_agg`
and their strict/unique variants. Existing separate argument lines may regroup
within a pair; comments, blank lines and authored groups between pairs remain
boundaries. A long pair may split safely, while nested values expand below their
opening expression. Short inline calls remain compact. Exact names are recognized
unqualified or under `pg_catalog`; other schemas, explicit VARIADIC, named
arguments and odd-arity builders retain ordinary argument layout. No runtime
function resolution or argument repair is performed.

Format files in place:

```bash
semblock fmt .
semblock fmt migrations/001_init.sql
```

Check formatting without writing:

```bash
semblock check .
semblock check --list-different --summary
```

Print unified diffs without writing:

```bash
semblock diff .
```

`check` and `diff` return exit code `1` when formatting changes are required.

### Standard input

Read one source from stdin:

```bash
semblock fmt --stdin --filename query.sql
echo 'select 1;' | semblock fmt --stdin --language sql
```

When `--language auto` is used with stdin, `--filename` is required so semblock can infer the source language and produce useful diagnostics.

## Project discovery

Directory discovery includes `.sql` and `.go` files by default.

Normal discovery:

- respects `.gitignore`;
- respects nested `.semblockignore` files;
- applies language selection and Go/Rust enablement;
- processes an explicitly named file even when an ignore rule would otherwise match it.

Use `--jobs` to control discovery and formatting concurrency.

## Git workflows

### Staged files

```bash
semblock check --staged
semblock diff --staged
semblock fmt --staged
```

Staged `check` and `diff` inspect the stage-0 blobs stored in the Git index, not the corresponding worktree files.

Staged `fmt` first requires each selected index blob to match its worktree file byte-for-byte. Partially staged files are therefore rejected before formatting begins. A successful staged `fmt` changes only the worktree: it never modifies the index and never runs `git add`.

### Changed since a reference

```bash
semblock check --changed-since origin/main
```

`--changed-since` uses the merge base with `HEAD` and selects live paths changed relative to that base. It includes committed, staged, unstaged, and untracked files and excludes deleted files.

Paths selected through Git still follow normal discovery rules.

## Unsupported syntax and strict mode

A PostgreSQL statement can be parser-valid while still being outside semblock's reviewed formatter capability set.

By default:

- `syntax.unsupported` means the statement is valid PostgreSQL but outside the reviewed syntax boundary;
- `format.statement_skipped` means the statement is nominally supported but formatter ownership or a safety gate could not be proven;
- either case preserves that statement byte-for-byte;
- supported sibling statements continue formatting.

When a skipped-statement failure has a trusted token location, its diagnostic
points to that exact cause while the complete statement is still preserved.
Failures without a reliable location use the complete statement range.

The same policy applies to PL/pgSQL routines: a body or header width failure
preserves the complete routine while independent SQL statements continue under
the default policy. Embedded SQL warnings remain visible, and strict mode
preserves the complete document on unsupported or skipped routine content.

Trailing Unicode whitespace on any physical comment line is ordinary fixable
`spacing.trailing_whitespace`; it is removed without changing comment
attachment or causing a statement skip.

Make either condition fatal with:

```bash
semblock check --strict-unsupported .
```

or in `semblock.toml`:

```toml
[format]
unsupported_policy = "error"
```

Malformed documents remain fatal because their statement boundaries are not trustworthy.

## Go source

Go support understands complete SQL values in string expressions, including:

- raw backtick and interpreted double-quoted literals;
- package and local declarations;
- assignments and returns;
- standalone, direct, and nested function-call arguments, including `defer` and `go` calls;
- struct/composite fields;
- map values;
- slice and array elements;
- table-driven tests;
- compile-time concatenations made entirely from string literals.

Detection is database-library-neutral. PostgreSQL parsing, rather than a method-name allowlist, decides whether a candidate is a complete SQL statement.

### Interpreted and raw strings

Interpreted strings are decoded according to Go lexical rules before SQL formatting.

After formatting:

- one-line interpreted strings remain interpreted;
- multiline results become readable raw strings when the runtime value can be preserved losslessly;
- otherwise semblock emits deterministic interpreted escapes.

Every replacement is decoded again and compared with the intended formatted runtime value, and the complete Go file must reparse.

Expressions containing identifiers, calls, indexing, or other runtime values remain untouched. Import paths, struct tags, build directives, runes, comments, and incomplete fragments are excluded structurally.

By default, semblock preserves a complete Go file byte-for-byte when comments before the package clause contain both `generated` and `DO NOT EDIT`, matched case-insensitively. The phrases may be in one comment or split across the leading comments, covering Go's standard marker and variants emitted by generators such as Swag and Hero. Set `ignore_generated_files = false` under `[go]` to process generated files. Auto-detected string values that are not valid UTF-8 are never SQL candidates; an explicit SQL marker reports them as invalid. Syntax errors in explicitly marked SQL expressions emit a `syntax.parse_failure` diagnostic and leave the malformed literal untouched while valid sibling queries continue formatting.

Process Go explicitly with:

```bash
semblock fmt --language go ./internal/...
```

## Rust source

Rust support is enabled by default for `.rs` discovery, Git selection, and
stdin with `--filename query.rs` or `--language rust`. `fmt`, `check`, and `diff`
use the same PostgreSQL formatter as standalone SQL and Go.

```bash
semblock diff --language rust ./src
semblock fmt --language rust ./src
semblock check --language rust ./src
```

The extractor uses a Rust CST and accepts complete SQL values in ordinary
`"..."` and raw `r"..."`, `r#"..."#` strings in `const`, `static`, local
bindings, assignments, returns, direct/nested call arguments, closures, and
struct, tuple, and array values. No `_SQL` name or database-library allowlist is
required for ordinary expressions. PostgreSQL parsing decides whether an
auto-detected candidate is a complete statement; invalid automatic candidates
are skipped, while explicitly marked invalid SQL emits a `syntax.parse_failure`
diagnostic and preserves the malformed literal untouched while valid sibling
queries continue formatting.

```rust
const VALIDATE_SQL: &str = r#"
SELECT id
FROM public.items
WHERE id = $1
"#;

fn load() {
    query("SELECT 1");
}
```

Rust escapes and line continuations are decoded before formatting. Existing raw
hash delimiters are retained whenever safe. Multiline formatted values prefer
raw strings; delimiter hashes are added as needed to avoid closing the literal
inside SQL. `multiline_string_style = "preserve"` keeps ordinary strings
ordinary. Control values can require escaped output. SQL indentation starts at
its own root, independently of Rust block indentation; authored outer newlines,
closing indentation, and physical CRLF convention are retained. A common host
indentation prefix is removed from every line of a multiline SQL body, as in
Go, while deeper SQL indentation remains intact. Every emitted
literal is decoded again and compared with the intended formatted runtime value.
The complete Rust source must reparse and pass a second, byte-identical pass.
Surrounding Rust code is preserved; semblock does not run rustfmt.

Macro support is deliberately limited to direct SQL literals in these reviewed
positions:

| Macro | SQL argument |
| --- | --- |
| `sqlx::query!`, `sqlx::query_unchecked!` | First |
| `sqlx::query_scalar!`, `sqlx::query_scalar_unchecked!` | First |
| `sqlx::query_as!`, `sqlx::query_as_unchecked!` | Second, after a parsed Rust type |

SQLx offline metadata is keyed by the exact query text. After formatting macro
SQL, regenerate `.sqlx` metadata with `cargo sqlx prepare` against your schema
before an offline SQLx build. semblock formats Rust source; it does not generate
database descriptions. The [host parity tests](host-sql-parity-tests.md) include
real offline compilation with metadata for both query spellings.

Parameter arguments, `query_file!` paths, other macros, macro definitions,
`format!`, `concat!`, runtime concatenations, string method receivers, byte/C strings, attributes,
patterns, ABI strings, and incomplete SQL fragments remain untouched. Macros
are inspected as token trees and never expanded. A macro imported under another
name is outside this reviewed boundary. A Rust grammar error aborts formatting;
compiler type checking and macro expansion are outside semblock's responsibilities.

Rust accepts adjacent `// semblock:sql`, `// language=SQL`, and
`// semblock:ignore` comments before a reviewed literal or its containing
statement/declaration. Block-comment equivalents also work. A leading
`// semblock:file-ignore` preserves the entire source. Documentation comments
are not directives. Conflicting, malformed, misplaced, and unmatched markers
are errors, including markers targeting unreviewed expressions. Explicit SQL
markers bypass automatic detection but never SQL validation or disabled string
kinds. Host diagnostics identify the complete owning literal, separately in the
input and formatted output. Existing exit codes and whole-project preflight /
atomic replacement behavior apply to Rust too.

## Directives

### Go directives

Ignore a complete file:

```go
// semblock:file-ignore
package legacy
```

Ignore one candidate:

```go
// semblock:ignore
const legacyQuery = `select vendor_specific_magic(...);`
```

Force SQL interpretation:

```go
// semblock:sql
const query = `select id from public.items;`

// language=SQL
const jetbrainsQuery = `select id from public.items;`
```

### SQL directives

Ignore a complete file:

```sql
-- semblock:file-ignore
```

Disable formatting for a region:

```sql
-- semblock:off
SELECT vendor_specific_magic(...);
-- semblock:on
```

Ignored source remains byte-identical. Nested, unmatched, or misplaced directives are errors.

## Configuration

Semblock searches for `semblock.toml` from the current directory upward. Use `--config` to select an explicit file.

Generate the default configuration:

```bash
semblock init
```

Inspect configuration resolution:

```bash
semblock config path
semblock config show
```

Unknown fields and unsupported values are errors.

Default configuration shape:

```toml
dialect = "postgresql"

[format]
semicolon_policy = "preserve"
not_equal_policy = "preserve"
syntax_diagnostics = "parser_available"
unsupported_policy = "skip"

[format.type_aliases]

[layout]
soft_line_width = 120
hard_line_width = 160
inline_predicate_group_opener = true

[discovery]
respect_gitignore = true
ignore_file = ".semblockignore"

[go]
enabled = true
auto_detect = true
ignore_generated_files = true
raw_strings = true
interpreted_strings = true
multiline_string_style = "prefer_raw"

[rust]
enabled = true
auto_detect = true
raw_strings = true
interpreted_strings = true
multiline_string_style = "prefer_raw"
```

`[layout] inline_predicate_group_opener` defaults to `true`: an expanded
predicate enclosed by one complete outer group prefers `WHERE (` (also HAVING,
JOIN/MERGE ON, conflict predicates and partial-index WHERE). Contents indent
one level beneath the clause. Comments, blank gaps and soft-width overflow
prevent joining. Set it to `false` to retain the separate-opener behavior.

Indentation is always four spaces. Authored list groups, blank lines, and comment boundaries are mandatory structural boundaries and are not configurable.

Physical line widths exclude LF/CRLF terminators. Diagnostic lines and columns
come from the matching input or formatted text frame; columns count Unicode
characters while the accompanying ranges remain UTF-8 byte offsets.

### psql scripts

Set `[format] psql_meta_commands = true` to keep supported standalone
backslash commands and format the SQL around them. See the
[psql coverage table](sql-coverage.md#psql-meta-commands) for the exact subset.
The default is off.

### Type-alias preferences

`[format.type_aliases]` is empty by default, so authored type spelling is
preserved. Set only families the project wants to normalize. `check` reports a
fixable `type.alias` diagnostic and `fmt` applies the preferred spelling.

```toml
[format.type_aliases]
integer = "int"
character_varying = "varchar"
timestamp_with_time_zone = "timestamptz"
```

| Family key | Accepted preferences |
| --- | --- |
| `smallint` | `smallint`, `int2` |
| `integer` | `integer`, `int`, `int4` |
| `bigint` | `bigint`, `int8` |
| `smallserial` | `smallserial`, `serial2` |
| `serial` | `serial`, `serial4` |
| `bigserial` | `bigserial`, `serial8` |
| `boolean` | `boolean`, `bool` |
| `character` | `character`, `char` |
| `character_varying` | `character varying`, `varchar` |
| `bit_varying` | `bit varying`, `varbit` |
| `numeric` | `numeric`, `decimal` |
| `real` | `real`, `float4` |
| `double_precision` | `double precision`, bare `float`, `float8` |
| `time_with_time_zone` | `time with time zone`, `timetz` |
| `timestamp_without_time_zone` | `timestamp`, `timestamp without time zone` |
| `timestamp_with_time_zone` | `timestamp with time zone`, `timestamptz` |

Unknown keys and values are configuration errors. Modifiers and arrays are
preserved, and `float(p)`, quoted, qualified, and custom type names are not
rewritten. The checked-in
[all-aliases example](../examples/semblock-all-type-aliases.toml) enables every
family.

`varchar` and `text` are separate PostgreSQL types, not aliases, so the
formatter never converts between them. Opting into unqualified shorthand names
also assumes the project does not shadow PostgreSQL built-in type names through
`search_path`.

## Diagnostics

Example:

```text
query.sql:1:1 (bytes 0-6): error[casing.keyword]: SQL keyword or grammar construct must be `SELECT` instead of `select`
```

CLI diagnostics use one-based `line:column` locations followed by a half-open UTF-8 byte range.
Changes inside a dollar-quoted routine body use `layout.routine_body`
without printing the complete body in the diagnostic.
Go and Rust syntax errors report the location of an unexpected fragment or missing token
when the parser provides one. Errors in rewritten host source identify that stage
and use coordinates in the rewritten source.
Indivisible-token width warnings inside reviewed SQL/PL routine bodies identify
the inner token, including on repeated `fmt` runs. Multiline comment warnings
identify the overlong source line; CRLF terminators are excluded from its range.

Unsupported syntax points to a parser-located construct when a bounded source
range can be proven, including rejected VALUES derived-table shapes. Otherwise
the diagnostic covers its enclosing statement, starting at its first SQL token
rather than attached leading comments. Skipped-statement messages use that same
SQL statement line.

Unsupported procedural SQL, including SELECT/RETURNING INTO children, retains
`syntax.unsupported` and its SQL-leaf range. Default mode preserves that leaf
while formatting the enclosing routine layout; strict mode keeps the complete
document unchanged.

Preserved SQL leaves retain internal whitespace and comment termination, including
multiline INTO queries. They are excluded from procedural indentation and style
rewrites so repeated formatting keeps the same leaf and diagnostic identity.
They are also excluded from hard-width validation: an authored over-width
unsupported leaf retains `syntax.unsupported`, while supported sibling statements
continue to wrap or report legitimate indivisible-token width warnings.

Coordinates refer to the source the user can act on:

- `check` and `diff` refer to the original input;
- successful `fmt` refers to the final formatted file;
- successful `fmt --stdin` refers to formatted stdout;
- fatal or strict-policy `fmt` failures refer to the unchanged input.

The Rust source API exposes both views: `FormattedSource::diagnostics` is input-relative and `FormattedSource::output_diagnostics` is relative to `FormattedSource::output`.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Success. |
| `1` | `check` or `diff` found formatting changes. |
| `2` | Invalid CLI arguments or configuration. |
| `3` | SQL, directive, or Go/Rust parse/validation failure, or unsupported syntax under explicit strict policy. |
| `4` | Discovery, filesystem, or atomic replacement failure. |

## Further reading

- [PostgreSQL coverage](sql-coverage.md)
- [Semantic Block SQL style guide](semantic-block-sql-style-guide-ru.md)
- [Core `fmt` / `check` specification](semantic-block-sql-fmt-check-core-spec.md)
- [Project documentation index](README.md)
