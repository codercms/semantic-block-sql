# Durable implementation checklist

## Nested CASE branch indentation

- [x] Rebase expanded nested CASE expressions under THEN and ELSE. Cover
  compact siblings, parentheses, comments, and repeat formatting with synthetic
  fixtures.

## Publication column lists and temporary CTAS

- [x] Share spacing for bound table-definition, partition-key, index-key, and
  publication column-list openers. Keep CTAS query calls on function spacing.
- [x] Bind publication column names to the AST and format each list using the
  shared list planner, preserving comments and authored groups.
- [x] Verify all three temporary CTAS `ON COMMIT` modes against the AST and
  keep the clause in the target header before `AS`.
- [x] Cover the reviewed forms and adjacent unsupported forms with synthetic
  fixtures. Verify strict formatting and clean rechecks on the reported files.

## Boolean/CASE idempotence correction (0.6.0)

- [x] Reproduce compact CASE and mixed Boolean list failures with synthetic
  regressions; keep reported production SQL outside the repository.
- [x] Preserve CASE child ownership, anticipate branch/list expansion and
  account for Boolean SET/RETURNING children in compact DML decisions.
- [x] Reproduce and fix over-hard comparison lines at a safe operator boundary.
- [x] Verify focused goldens, nested CASE, comments, authored boundaries,
  function arguments, VALUES, DML, equivalence, idempotence and clean check.
- [x] Verify the reported SQL through strict fmt/check and identical repeats
  using a temporary copy of the supplied text; its original path is unavailable.
- [x] Bump application/lockfile versions together to 0.6.0 before commit/push.
- [x] Complete formatting, Clippy, full tests, Rustdoc and diff hygiene gates.
- [x] Review semantics, architecture, comments/groups, diagnostics, atomicity,
  dependencies and dead code; run GitNexus scope review and commit the batch.
- [x] Review README, user guide and coverage: no CLI, onboarding, configuration,
  safety-policy or syntax-support status change requires updates.
- [x] Install the optimized local binary on PATH and verify version/hash and
  strict fmt/check/repeat against the supplied text. Release publication follows
  green PR CI using the existing platform-artifact workflow.

## JSON key/value layout batch

- [x] Resolve the authored-group/one-argument conflict in core section 10.1 and
  record the latest explicit project requirement in formatter-design.md.
- [x] Add invented red fixtures for builders, aggregate families, comments,
  widths, nested values, ordered aggregates, and ordinary-call controls.
- [x] Carry reviewed pair/aggregate capabilities through typed call ownership.
- [x] Reuse shared list/width planning and turn all new fixtures green.
- [x] Update coverage, architecture, README/guide as needed; run full gates.
- [x] Re-audit private copies, install the fresh binary, and update the PR.

Status: **0.3.1 nested relation indentation and temporal type casing fixes complete**

Update this file during every batch. A checked feature requires focused tests
and a self-review; syntax support also requires a fixture.

The [0.3.0 coverage report](coverage-improvements-0.3.0.md) records the current
verified outcome. Earlier batch notes retain historical red-test counts and
audit findings; those counts do not describe the final implementation.

## Authored SELECT clause layout regression batch

- [x] Reproduce the reported COUNT query collapse with a failing fixture before
  changing layout, including unchanged Go/Rust literal expectations.
- [x] Preserve authored typed clause breaks independently of query expansion;
  retain blank boundaries and nested wrapper indentation.
- [x] Cover partially multiline layouts, grouping, suffixes, comments, literal
  newlines, one-line inputs, equivalence, idempotence, and clean `check` output.
- [x] Record core-spec precedence over compact-query preferences in the design
  document and explain user-visible behavior in the user guide.
- [x] Run formatting, locked Clippy, all-target tests, Rustdoc, and diff hygiene.
- [x] Complete semantic, architecture, idempotence, comment/group, diagnostic,
  atomicity, dependency, and dead-code self-review.
- [x] Review README and SQL coverage: no onboarding/example changes or syntax
  status changes are required for this layout correction.
- [x] Run GitNexus change-scope review and commit the coherent batch.

## Authored-clause fix minor release batch

- [x] Bump the application and lockfile package entry from `0.1.22` to `0.2.0`.
- [x] Verify CLI version and complete formatting, locked Clippy/test/Rustdoc,
  and diff-hygiene gates.
- [x] Review dependency stability and staged scope with GitNexus; commit the
  separate version batch.

## DML/DDL authored layout follow-up batch

- [x] Add failing sibling regressions for partial DML layouts, blank clause
  boundaries, DEFAULT VALUES, conflict actions, ALTER actions, and DDL suffixes.
- [x] Share typed clause-boundary preservation between SELECT, DML, and DDL.
- [x] Separate authored clause retention from structural/width expansion; keep
  DEFAULT VALUES together and retain authored DO NOTHING boundaries.
- [x] Remove the obsolete VALUES-only accessor and unused bound VALUES field.
- [x] Update design/user documentation and review README/SQL coverage status;
  no onboarding/example or syntax-status change is needed.
- [x] Complete focused and full tests, formatting, locked Clippy/Rustdoc, and
  diff hygiene, including semantic and idempotence self-review.
- [x] Review staged scope with GitNexus and commit the coherent follow-up.

Follow-up evidence: all required gates pass on Rust 1.88. The shared Go/Rust
corpus exercises the new inline SQL regressions; the existing opt-in real-SQLx
test remains ignored in the default suite. GitNexus staged review reports
CRITICAL aggregate risk across 23 flows. Manual diff review confirms the
intended 11-file scope, including removal of unused INSERT metadata, with
discovery, rewriting, host extraction, and unrelated planner bodies unchanged.

## Global gates

- [x] Preserve the original handoff, style guide, and ZIP with checksums.
- [x] Install one canonical repository-scoped agent skill.
- [x] Record architecture and upstream baseline.
- [x] Add repository development instructions.
- [x] Initialize a Git repository.
- [x] Preserve the repository owner's existing MIT license.
- [x] Keep formatter source code out of Batch 0.
- [x] Commit Batch 0 before formatter implementation.
- [x] Keep formatter API reusable by CLI, stdin, Go extraction, and IDEs.
- [x] Maintain parse-before/after and idempotence invariants in the formatter
  facade; no-partial-write remains a Batch 4 filesystem gate.
- [x] Do not claim syntax support without a fixture.

## Batch 0 — Durable specification

- [x] Read `semantic-block-sql-work-handoff.md` completely.
- [x] Read `semantic-block-sql-style-guide-ru.md` completely.
- [x] Read every file in `postgresql-sql-format.zip`.
- [x] Save normalized Markdown copies in `docs/`.
- [x] Save the original ZIP in `docs/source/`.
- [x] Verify byte-identical SHA-256 checksums.
- [x] Extract the canonical skill to `.agent-skills/postgresql-sql-format/`.
- [x] Add Codex and Claude discovery symlinks.
- [x] Create `docs/formatter-design.md`.
- [x] Create `docs/upstream-baseline.md`.
- [x] Create `AGENTS.md`.
- [x] Create this durable checklist.
- [x] Verify current upstream manifests, commits, licenses, and MSRVs.
- [x] Record initial `libpgfmt` extension points and blockers.
- [x] Perform Batch 0 self-review.
- [x] Commit and tag the batch as `batch-0`.

Batch 0 evidence:

- No `Cargo.toml` or `src/` exists.
- Uploaded Markdown and ZIP SHA-256 values are in `docs/source/README.md`.
- Upstream commit identifiers are in `docs/upstream-baseline.md`.
- The commit carrying this checklist is the Batch 0 commit; tag `batch-0`
  identifies it without a self-referential commit hash in this file.

## Batch 1 — Upstream spike

### Environment and source

- [x] Obtain Rust 1.88+ and record `rustc --version --verbose`.
- [x] Obtain Cargo and record `cargo --version`.
- [x] Fetch exact `libpgfmt v1.3.0` source.
- [x] Verify source tag/commit and BSD-3-Clause notice.
- [x] Run complete upstream tests unchanged.
- [x] Record baseline test results and timing.

### Characterization

- [x] Add characterization cases for inline and standalone comments.
- [x] Add characterization cases for invalid SQL and tolerated `ERROR` nodes.
- [x] Add characterization cases for multiple statements and no trailing
  semicolon.
- [x] Add characterization cases for dollar quoting and PL/pgSQL.
- [x] Add characterization cases for compact and complex joins.
- [x] Add characterization cases for authored result-list line groups.
- [x] Add a characterization case for `MERGE`.
- [x] Verify whether original source spans/group hints remain usable.

### Minimal Semantic Block proof

- [x] Add `Style::SemanticBlock` in the spike.
- [x] Uppercase keywords and special values.
- [x] Lowercase ordinary function and type names safely.
- [x] Use four-space indentation.
- [x] Keep a simple `SELECT` compact.
- [x] Expand mixed `AND`/`OR` visibly.
- [x] Render expanded `JOIN ... ON` without an indentation storm.
- [x] Preserve comments in all spike fixtures.
- [x] Parse formatted output.
- [x] Require idempotence.

### Decision

- [x] Compare upstream patch, pinned fork, and vendoring.
- [x] Document exact required internal/public API changes.
- [x] Decide and record backend strategy.
- [x] Record dependency pin and update policy.
- [x] Run Batch 1 focused and full tests.
- [x] Perform Batch 1 self-review.
- [x] Update this checklist and design decisions.
- [x] Remove spike dead code.
- [x] Commit Batch 1.

Batch 1 evidence:

- `docs/batch-1-backend-spike.md` records exact upstream versions, commands,
  results, blockers, patch/fork analysis, and the backend decision.
- `tests/fixtures/batch1/` contains every layout shape claimed by this batch.
- `tests/batch1_semantic_block.rs` requires PostgreSQL parse-before/after,
  protected-token preservation, canonical AST equality, and idempotence.
- The commit carrying this checklist is the coherent Batch 1 commit.

## Batch 2 — Core layout

### Layout engine

- [x] Define `FormatOptions` and stable formatter facade.
- [x] Implement compact/expanded decisions.
- [x] Implement configurable four-space indentation.
- [x] Implement soft line width.
- [x] Implement hard line width and safe-break enforcement.
- [x] Allow indivisible over-hard tokens with diagnostics/metadata as designed.
- [x] Implement trailing commas.
- [x] Implement binary/cast/function spacing.
- [x] Implement `<>` to `!=` lexical normalization without touching literals or
  comments.

### Authored groups and comments

- [x] Capture original line boundaries as soft list-group hints.
- [x] Preserve blank lines as hard group boundaries.
- [x] Preserve comments as hard group boundaries.
- [x] Prevent merges across blank lines/comments.
- [x] Preserve cohesive over-soft groups.
- [x] Split over-hard groups only at safe argument boundaries.
- [x] Deterministically pack simple one-line input to soft width.
- [x] Place complex arguments on independent lines.
- [x] Preserve comment attachment to the same syntax node.

### Core constructs

- [x] Compact and expanded `SELECT`.
- [x] Boolean expressions with mixed `AND`/`OR`.
- [x] Compact and expanded joins.
- [x] Compact and expanded `CASE`.
- [x] CTEs.
- [x] Recursive CTE anchor/recursive branches.
- [x] Golden fixtures for every supported shape.
- [x] Idempotence property tests.
- [x] Parse-before/after tests.
- [x] Hard-limit property tests.
- [x] Batch 2 full tests and self-review.
- [x] Dead-code removal, docs, checklist, and commit.

Batch 2 evidence:

- `docs/batch-2-core-mvp.md` records the implemented scope, algorithm,
  warnings, limitations, and verification commands.
- `tests/fixtures/batch2/` covers authored groups, comments, width packing,
  compact/expanded `CASE`, function arguments, multiple CTEs, and a recursive
  CTE.
- `tests/batch2_core_layout.rs` requires PostgreSQL structural equivalence,
  protected-token preservation, idempotence, configurable indentation,
  compact/expanded JOIN width behavior, hard-width enforcement, and
  indivisible-token warnings.
- Batch 2 adds no dependency; layout continues to consume the scanner and parse
  tree supplied by the exactly pinned `pg_query`.
- The commit carrying this checklist is the coherent Batch 2 commit.

## Batch 3 — PostgreSQL statement coverage

- [x] `INSERT` with VALUES, source SELECT, DEFAULT VALUES, OVERRIDING, and RETURNING.
- [x] Simple and independently complex `VALUES` rows.
- [x] `ON CONFLICT` target predicate.
- [x] `ON CONFLICT DO UPDATE` action predicate.
- [x] `UPDATE ... FROM` with multiple, joined, derived, and function sources.
- [x] `DELETE ... USING` with multiple, joined, derived, and function sources.
- [x] `RETURNING` for fixture-backed `INSERT`.
- [x] Compact and expanded bounded `MERGE` branches.
- [x] `UNION`, `UNION ALL`, `INTERSECT`, and `EXCEPT`.
- [x] Lateral derived-table and function sources.
- [x] Grouping, `HAVING`, ordering, and pagination clauses.
- [x] Window expressions and named windows.
- [x] `FILTER` and ordered aggregate clauses.
- [x] PostgreSQL casts, arrays, and JSON expressions.
- [x] Basic `CREATE TABLE` columns and table constraints.
- [x] Simple one-line `CREATE INDEX`.
- [x] Simple one-line partial index.
- [x] Complex multiline `CREATE INDEX`.
- [x] Multi-action `ALTER TABLE` with syntactic action groups.
- [x] `CREATE VIEW` and `CREATE MATERIALIZED VIEW` bounded subsets.
- [x] MERGE with multiple, joined, derived, and function sources.
- [x] Bounded parser-backed PL/pgSQL blocks.
- [x] Dollar-quoted PL/pgSQL bodies with exact tag preservation.
- [x] Comments for every currently claimed Batch 3 statement family.
- [x] Golden, parse, idempotence, and safety fixtures for every checked item.
- [x] Batch 3 full tests and self-review.
- [x] Dead-code removal, docs, checklist, and commit.

PL/pgSQL tranche evidence:

- `src/formatter/procedural.rs` keeps procedural parsing separate from ordinary
  statement ownership and uses both PostgreSQL parsers as safety gates;
- `tests/batch8_plpgsql.rs` covers DO, function, procedure, declarations, SQL,
  IF/ELSE, multiple exception handlers, comments, custom dollar tags,
  idempotence, and fail-closed neighboring nodes;
- `tests/go_project_integration.rs` proves Go-host formatting, CRLF preservation,
  offline Go compilation, and whole-project atomicity for unsupported routines;
- compact single-line bodies and unreviewed procedural node families remain
  explicitly unsupported rather than partially rewritten.

Expression tranche evidence:

- `tests/fixtures/batch7/casts-arrays.*.sql` and
  `tests/fixtures/batch7/json-operators.*.sql` require exact golden layout,
  structural equivalence, idempotence, clean `check`, literal/comment
  preservation, and bounded-width behavior;
- square brackets and slice colons are rendered as owned array punctuation while
  grammar colons nested inside array elements retain SQL/JSON spacing;
- cast type casing covers `::`, `CAST`, quoted and unquoted qualified names,
  type modifiers, array suffixes, and contextual multiword type components;
- every reviewed legacy PostgreSQL JSON operator is covered across SELECT,
  predicates, UPDATE assignments, INSERT VALUES, and RETURNING;
- simple fixture-backed `JSON_OBJECT` and `JSON_ARRAY` remain supported, while
  unreviewed SQL/JSON root families return unchanged source with
  `syntax.unsupported`;
- the detailed durable record is
  `docs/postgresql-expression-coverage-checklist.md`.

Values, windows, lateral, and DDL tranche evidence:

- top-level VALUES owns row boundaries and preserves authored grouping;
- QueryBlock owns wrapper parentheses for nested and lateral SELECT sources;
- WindowBlock owns OVER, WITHIN GROUP, and named WINDOW bodies;
- CREATE TABLE validates and binds columns versus table constraints;
- CREATE INDEX owns keys, INCLUDE, storage parameters, TABLESPACE, and WHERE;
- ALTER TABLE owns action ranges, AST-derived syntactic action groups, and
  relation-level `SET (...)` / `RESET (...)` option lists;
- `tests/batch5_values_windows.rs` and `tests/batch5_ddl.rs` require golden
  output, semantic equivalence, idempotence, clean check output, exact comment
  preservation, fail-safe neighboring variants, authored relation-option
  groups, hard-width option splitting, and WHERE-equivalent predicate wrapping
  for AST-counted CREATE/ALTER TABLE CHECK constraints;
- `tests/batch5_ddl.rs` and `tests/batch14_utilities.rs` require
  document-relative fatal line diagnostics across ordinary statement
  reconstruction and recursive `COPY ... FROM STDIN` payload boundaries.
- `tests/batch2_core_layout.rs` requires indivisible-width diagnostics to map
  the causing output token back to its source line/range and rejects a short
  indivisible token as an excuse for an otherwise breakable over-hard line.
- authored blank lines between complete top-level statements are preserved.



Relation sources and views tranche evidence:

- UPDATE, DELETE, and MERGE share `RelationListSpec` AST capabilities and
  `RelationSourceBlock` token ownership;
- ordinary relations, multiple comma items, bounded joins, SELECT-derived
  tables, and simple set-returning functions are covered;
- source JOIN types and ON/USING/NATURAL/CROSS modes are capability-checked;
- parenthesized join trees are owned at their actual delimiter depth;
- source JOIN predicates remain distinct from UPDATE/DELETE WHERE and MERGE ON;
- CREATE VIEW owns aliases, options, SELECT body, and check mode;
- CREATE MATERIALIZED VIEW owns aliases, access method, options, tablespace,
  SELECT body, and explicit or omitted population mode;
- unsupported ROWS FROM, TABLESAMPLE, alias column lists, derived WITH queries,
  and CREATE TABLE AS remain byte-identical;
- `tests/batch6_sources_views.rs` requires golden output, AST equivalence,
  idempotence, clean check output, comment preservation, and fail-safe neighbors;
- the complete gate passes 117 tests.


## Batch 4 — Project CLI

Batch 4 and the raw-string subset of Batch 5 were implemented together as one
runnable MVP slice after Batch 2. Batch 3 is now proceeding incrementally behind
fixture-backed AST support gates; CLI capabilities do not imply syntax support.

### Contract

- [x] `semblock fmt`.
- [x] `semblock check`.
- [x] `semblock diff`.
- [x] Stable documented exit codes.
- [x] `--config`.
- [x] `--stdin`.
- [x] `--filename`.
- [x] `--language auto|sql|go`.
- [x] `--jobs`.
- [x] `--verbose`.
- [x] `--quiet`.

### Configuration and discovery

- [x] Parse and validate `semblock.toml`.
- [x] Document config search and precedence.
- [x] Reject invalid widths and unsupported dialects.
- [x] Recursively discover `.sql`.
- [x] Respect `.gitignore` by default.
- [x] Support `.semblockignore`.
- [x] Document and test ignore precedence.
- [x] Deliberately configure hidden-file behavior.
- [x] Handle explicit ignored paths consistently.

### Safety and diagnostics

- [x] SQL file-level ignore.
- [x] SQL block off/on state machine.
- [x] Diagnostics for unmatched/nested/misplaced directives.
- [x] Original parse.
- [x] Formatted parse.
- [x] Idempotence gate.
- [x] Atomic replacement preserving permissions.
- [x] No partial file writes.
- [x] Unified diff output.
- [x] Preserve newline convention where practical.
- [x] Integration tests for files, directories, ignores, stdin, commands, exit
  codes, parse failure, and atomicity.
- [x] Batch 4 full tests and self-review.
- [x] Dead-code removal, docs, checklist, and commit.

Batch 4 evidence:

- `tests/cli_mvp.rs` covers the three commands, stdin, configuration,
  recursive discovery, both ignore sources, nested custom ignores, explicit
  ignored paths, stable exit classes, unified diff, CRLF, permissions, and
  pre-write planning.
- Discovery uses pinned `ignore 0.4.31`; `.semblockignore` is registered as a
  highest-precedence custom ignore filename. `.gitignore` is deliberately
  applied even when an explicit traversal root is not itself a Git repository.
- The CLI plans and validates every source before the first `fmt` write, then
  replaces each changed file through a same-directory temporary file.

## Batch 5 — Go extraction

### CST and candidates

- [x] Integrate and pin `tree-sitter-go`.
- [x] Parse complete Go files.
- [x] Locate raw string literal nodes with exact byte ranges.
- [x] Cover const declarations.
- [x] Cover var declarations.
- [x] Cover regular assignments.
- [x] Cover short assignments.
- [x] Reject ordinary non-SQL strings cheaply.
- [x] Accept explicit SQL markers before prefix classification.
- [x] Validate complete SQL through the PostgreSQL parser.
- [x] Reject incomplete fragments.
- [x] Keep interpreted strings disabled in the historical raw-string MVP; superseded by the completed Go string-expression tranche below.

### Directives

- [x] Go file-level `semblock:file-ignore`.
- [x] Declaration-level `semblock:ignore`.
- [x] Explicit `semblock:sql`.
- [x] JetBrains `language=SQL`.
- [x] Structural comment-to-declaration attachment.
- [x] Diagnostics for misplaced/ambiguous directives.

### Rewrite safety

- [x] Format each eligible literal independently.
- [x] Abort the whole Go file when a mandatory literal fails.
- [x] Replace spans from end to start.
- [x] Preserve backticks and correct host indentation.
- [x] Reparse the complete resulting Go source.
- [x] Atomically replace only after validation.
- [x] Test multiple literals and atomic rollback.
- [x] Test malformed SQL and malformed Go.
- [x] Test full Go reparse after rewrite.
- [x] Batch 5 full tests and self-review.
- [x] Dead-code removal, docs, checklist, and commit.

Batch 5 MVP evidence:

- `tree-sitter 0.26.11` and `tree-sitter-go 0.25.0` locate source-owned raw
  literal and comment byte ranges.
- Directive attachment is resolved against supported CST owners, never by
  scanning Go strings as plain source text.
- `tests/cli_mvp.rs` covers automatic and explicit SQL, all four supported
  owner shapes, non-SQL and incomplete strings, every directive, malformed Go,
  malformed embedded SQL, whole-file rollback, indentation, and host reparse.
- Interpreted strings remain explicitly disabled and produce a diagnostic when
  targeted by an explicit SQL marker.

## Core specification v1 reconciliation

### Durable inputs and precedence

- [x] Preserve the 2026-07-26 core specification and latest skill ZIP with
  SHA-256 provenance.
- [x] Install the latest skill content as monotonic repository version `2.0.0`.
- [x] Make the core specification authoritative for machine `fmt` / `check`.
- [x] Record conflicts with the pre-spec implementation in the formatter design.

### Required implementation work

- [x] Replace optional indentation/group-preservation switches with mandatory
  four-space and authored-boundary behavior.
- [x] Add semicolon and not-equal policies with specification defaults.
- [x] Implement the exact casing whitelist and contextual `INTERVAL`.
- [x] Introduce rule-level diagnostics and a shared `fmt` / `check` analysis.
- [x] Return unchanged source plus diagnostics for parse, scan, and formatter
  safety failures.
- [x] Detect unsupported syntax explicitly and return `syntax.unsupported`.
- [x] Preserve final-newline presence.
- [ ] Preserve every existing compliant alternative layout.
- [ ] Add acceptance fixtures for every mandatory rule and statement family.
- [ ] Complete the reconciliation self-review and checkpoint.

Lexical-policy checkpoint evidence:

- `tests/spec_v1_lexical_policies.rs` covers the exact built-in whitelist,
  grammar-backed lowercase function names, contextual `INTERVAL`, type-modifier
  spacing, all semicolon policies, default/opt-in not-equal behavior, and final
  newline preservation.
- `tests/cli_mvp.rs` proves strict `[format]` configuration and end-to-end policy
  application through the CLI.
- The checkpoint passes formatting, Clippy with warnings denied, all 47 tests,
  documentation, and `git diff --check` in the packaged offline environment.

Diagnostic-model checkpoint evidence:

- `tests/spec_v1_diagnostics.rs` covers rule IDs, severities, source ranges,
  fail-safe parse results, policy-specific diagnostics, clean formatted output,
  tokenless whitespace, and allowed hard-width warnings.
- `tests/source_diagnostics.rs` covers SQL directive range shifting, CRLF byte
  offset restoration, and conservative Go raw-literal attribution.
- `semblock check` renders shared core diagnostics instead of filename-only
  `Would reformat` output, while `fmt` and `diff` surface warnings without
  reporting errors they successfully fix.
- A planner regression found during this batch now preserves a one-line construct
  when an indivisible token would remain over-hard after expansion.
- The checkpoint passes formatting, Clippy with warnings denied, all 56 tests,
  documentation, and `git diff --check` in the packaged offline environment.

Mandatory-layout checkpoint evidence:

- `FormatOptions` and `[layout]` expose only the configurable soft and hard line
  widths; obsolete indentation and preservation keys are rejected.
- `tests/batch2_core_layout.rs` requires four-space nesting and mandatory authored
  list, blank-line, and comment boundaries.
- `tests/cli_mvp.rs` proves the strict configuration rejection end to end.

One-line list expansion checkpoint evidence:

- A one-line list remains compact while it is short and simple.
- Once expansion is required, every ungrouped item receives its own line instead
  of being greedily repacked to the soft width.
- Authored multiline groups retain their existing grouping and are split only at
  safe item boundaries when the hard width requires it.
- Updated SELECT and function-argument fixtures cover the policy.

INSERT / VALUES / RETURNING checkpoint evidence:

- PostgreSQL AST classification admits only `INSERT ... VALUES ... RETURNING`
  without `WITH`, `OVERRIDING`, `ON CONFLICT`, `DEFAULT VALUES`, or a source
  query.
- `tests/batch3_insert.rs` covers compact INSERT, absent target-column lists,
  authored multirow VALUES, independently expanded complex rows, width-driven
  one-item-per-line column and RETURNING lists, exact comment preservation,
  structural equivalence, idempotence, clean `check`, and unsupported variants.
- `tests/cli_mvp.rs` continues to prove whole-project write atomicity using an
  unsupported DELETE statement as statement coverage expands.
- The checkpoint passes formatting, Clippy with warnings denied, all 67 tests,
  documentation, and `git diff --check` in the packaged offline environment.

ON CONFLICT checkpoint evidence:

- PostgreSQL AST classification admits fixture-backed `DO NOTHING`, named or
  inferred conflict targets, target predicates, and `DO UPDATE` assignments.
- The planner distinguishes the conflict-target predicate from the later update
  action `WHERE`, keeps `DO UPDATE`, `SET`, and action predicates in separate
  ownership tiers, and preserves compact `DO NOTHING` when readable.
- `EXCLUDED` is normalized only inside the owned `DO UPDATE` action; an ordinary identifier or target-table alias named `excluded` remains lowercase elsewhere.
- Inline comma-adjacent comments remain attached to the preceding assignment;
  later layout passes cannot move an authored inline comment to a standalone
  line.
- `tests/batch3_on_conflict.rs` covers compact and expanded forms, named
  constraints, both predicate owners, exact comments, structural equivalence,
  idempotence, clean formatted `check`, and `layout.on_conflict` diagnostics.

UPDATE checkpoint evidence:

- PostgreSQL AST classification admits a target relation, simple named
  assignments, zero or one plain FROM relation, optional `WHERE`, and
  `RETURNING` expressions.
- Compact single-assignment updates remain inline. Authored, width-driven,
  FROM-backed, or boolean-complex updates expand `SET` to one assignment per
  line and keep subsequent clauses at statement scope.
- `WITH`, `ONLY`, multi-column and subscripted targets, multiple or joined FROM
  sources, and UPDATE subqueries remain unchanged with `syntax.unsupported`.
- `tests/batch3_update.rs` covers compact and expanded forms, exact inline
  comments, structural equivalence, idempotence, clean formatted `check`,
  fail-safe unsupported variants, and `layout.update_set` diagnostics.
- The checkpoint passes formatting, Clippy with warnings denied, all 77 tests,
  documentation, and `git diff --check` in the packaged offline environment.

DELETE checkpoint evidence:

- PostgreSQL AST classification admits a target relation, zero or one plain
  `USING` relation, optional `WHERE`, and `RETURNING` expressions.
- Compact DELETE statements remain inline. Authored, USING-backed,
  width-driven, or boolean-complex statements place `USING`, `WHERE`, and
  `RETURNING` at statement scope without adding a connector-only indentation
  tier.
- `WITH`, `ONLY`, multiple or joined USING sources, derived sources, and DELETE
  subqueries remain unchanged with `syntax.unsupported`.
- `tests/batch3_delete.rs` covers compact and expanded forms, exact inline
  comments, structural equivalence, idempotence, clean formatted `check`, and
  fail-safe unsupported variants.

Unsupported-syntax checkpoint evidence:

- PostgreSQL AST classification admits only fixture-backed statement and SELECT
  shapes before the token planner runs.
- Unsupported DML, DDL, `MERGE`, routines, unowned SELECT clauses, general set
  operations, advanced aggregate/window forms, and lateral sources return the
  original source with `syntax.unsupported`.
- `tests/spec_v1_unsupported.rs` proves unchanged fail-safe results and preserves
  the supported recursive CTE `UNION ALL` fixture.
- `tests/cli_mvp.rs` proves an unsupported project file prevents every planned
  write.
- The checkpoint passes formatting, Clippy with warnings denied, all 60 tests,
  documentation, and `git diff --check` in the packaged offline environment.

Layout-IR consolidation evidence:

- `structure::TokenStructure` computes token depths and matching parentheses
  once for the complete formatting pass.
- `layout_ir::LayoutDocument` binds the AST-owned source statements into one
  exhaustive `StatementLayout` sum type and shared `QueryBlock`, `WithBlock`,
  `QueryClauses`, and `PredicateBlock` records.
- SELECT-list, query-clause, CTE, boolean, INSERT, UPDATE, and DELETE planners no
  longer rediscover ownership independently across the whole token stream.
- The migration is behavior-preserving: the complete existing suite remains
  green and new unit tests cover structural indexing plus query/predicate
  binding.

Ownership-IR checkpoint evidence:

- `validation::parse_supported_postgresql` returns one `SupportedDocument`
  containing an exhaustive statement specification and PostgreSQL `RawStmt`
  byte span for each fixture-backed top-level statement.
- `ownership::bind_token_statements` maps those AST-owned spans to token-indexed
  statement values; the later hardening checkpoint replaced these with
  capability-bearing `StatementSpec` and half-open `StatementTokens`.
- INSERT, UPDATE, and DELETE planners dispatch only from owned statement spans;
  they no longer scan the complete document for DML keywords.
- Missing expected clause ownership is an internal `format.safety_failure`, not
  a silently skipped planner.
- `docs/formatter-architecture.md` records the implemented structs, functions,
  safety pipeline, extension protocol, and forward-compatibility policy.
- Existing supported output remains unchanged and the complete suite contains
  82 passing tests, including an ownership binding unit test.

Query, INSERT-variant, and MERGE tranche evidence:

- `layout_ir::LayoutDocument` remains the single token-ownership binder. New
  syntax extends the closed statement/query IR rather than adding document-wide
  keyword discovery.
- INSERT now owns VALUES, source SELECT, DEFAULT VALUES, both OVERRIDING forms,
  ON CONFLICT, RETURNING, and shared WITH definitions.
- Query ownership covers DISTINCT, GROUP BY, HAVING, ORDER BY,
  LIMIT/OFFSET/FETCH, and general UNION / INTERSECT / EXCEPT branch boundaries.
- UPDATE and DELETE reuse the same `WithBlock` implementation for SELECT-backed
  CTEs; data-modifying CTEs remain fail-safe unsupported.
- MERGE adds one exhaustive `StatementSpec::Merge` and
  `StatementLayout::Merge`, with `MergeBlock`, `MergeBranch`, and `MergeAction`
  ownership. Branch actions reuse the existing assignment, delimited-list,
  predicate, comment, casing, and writer machinery.
- The MERGE support boundary currently owns a plain target and source relation,
  a join predicate, MATCHED / NOT MATCHED BY SOURCE / NOT MATCHED BY TARGET
  branches, optional conditions, DELETE, UPDATE SET, INSERT VALUES with
  OVERRIDING, DO NOTHING, WITH, and RETURNING. Derived or joined sources remain
  unchanged with `syntax.unsupported`.
- `tests/batch4_query_and_insert.rs` and `tests/batch4_merge.rs` cover golden
  output, semantic equivalence, idempotence, clean check results, exact comments,
  and adjacent unsupported variants.
- The checkpoint passes formatting, Clippy with warnings denied, all 96 tests,
  documentation, and `git diff --check` in the packaged offline environment.


## Architecture hardening checkpoint

- [x] Replace family-only `StatementKind` with capability-bearing
  `StatementSpec` variants.
- [x] Require DML and MERGE binders to verify clause presence, modes,
  cardinalities, and branch actions against the AST-validated shape.
- [x] Replace mixed inclusive/exclusive statement token bounds with half-open
  `TokenRange` plus a separate terminal semicolon.
- [x] Remove pointer-address allowlists from nested SELECT/VALUES validation.
- [x] Split layout binding into document, statement, and query modules.
- [x] Split planning into orchestration, statement, list, and rendering modules.
- [x] Separate structural equivalence from support classification.
- [x] Add a deliberate validator/binder disagreement regression test.
- [x] Document architecture and the compiler-guided PostgreSQL extension path.
- [x] Complete full quality gate and self-review.
- [x] Commit and package durable checkpoint.

Architecture-hardening evidence:

- `StatementSpec` now carries the exact AST-proven shape for SELECT, INSERT,
  UPDATE, DELETE, and MERGE; every field is consumed by token binding.
- `StatementTokens` uses a half-open `TokenRange` and a separate optional
  terminal semicolon.
- Family binders compare clause presence, enum modes, list cardinalities,
  branch actions, and set-operation counts against the validated shape.
- Nested SELECT/VALUES support is structural and deterministic; parser object
  addresses are no longer used as node identity.
- Layout ownership, statement binding, query binding, statement planning, list
  planning, rendering, and semantic equivalence are split into focused modules.
- All planners share one immutable `PlanningContext`; the formatter contains no
  `clippy::too_many_arguments` suppressions.
- The deliberate validator/binder mismatch test fails closed with an ownership
  safety diagnostic.
- The complete gate passes formatting, Clippy with warnings denied, all 98
  tests, Rustdoc, and `git diff --check` in the packaged offline environment.

## Expanded PostgreSQL coverage tranche

- [x] Common migration utilities: DROP, TRUNCATE, GRANT/REVOKE, COMMENT ON,
  enum/composite types, domains, sequences, triggers, and policies.
- [x] SELECT INTO, all row-lock strengths/options, data-modifying CTEs,
  SEARCH/CYCLE, and reviewed DML subqueries.
- [x] ROWS FROM, TABLESAMPLE, alias column/definition lists, and derived WITH
  relation sources.
- [x] Partitioned/inherited/typed CREATE TABLE forms and reviewed storage,
  access-method, tablespace, on-commit, and partition-bound clauses.
- [x] PL/pgSQL loops, FOREACH, procedural CASE, dynamic EXECUTE, cursor control,
  and reviewed EXIT/CONTINUE forms.
- [x] Realistic Go raw-string integration and whole-project atomic-failure
  coverage.
- [x] Golden output, PostgreSQL equivalence, idempotence, comments/protected
  literals, diagnostics, and fail-closed neighbors for every added family.

Evidence:

- `tests/batch9_migrations.rs` and `tests/fixtures/batch9/` cover common migration
  statements and adjacent unsupported shapes;
- `tests/batch10_query_dml.rs` covers INTO, locks, CTE extensions, and subqueries;
  it also proves that leading statement comments remain attached while WITH
  ownership is bound from the first non-comment syntax token, and that nested
  UPDATE ownership plus predicate-subquery indentation remain canonical inside
  a data-modifying CTE, while short `SET` and `RETURNING` lists remain compact
  when surrounding statement layout expands;
- `tests/batch3_update.rs` proves long ungrouped UPDATE lists split at safe item
  boundaries while authored `SET` and `RETURNING` groups remain intact when
  each group fits the hard limit;
- `tests/batch11_relations_tables.rs` covers advanced relation sources and table
  or partition DDL;
- `tests/batch12_plpgsql_control.rs` and `tests/fixtures/batch12/` cover procedural
  control flow, dynamic execution, cursors, comments, and protected strings;
- `tests/go_project_integration.rs` compiles representative migration/query/
  procedural raw strings with `gofmt` and offline `go test ./...`, and proves an
  unsupported procedural node prevents every project write;
- the durable implementation record is
  `docs/expanded-postgresql-coverage-checklist.md`.
- the complete offline gate passes formatting, Clippy with warnings denied, all
  170 tests, Rustdoc, and `git diff --check`.

## Boolean-expression ownership regression batch

- [x] Save the approved implementation and test plan in
  `docs/boolean-expression-layout-fix-plan.md`.
- [x] Add the anonymized `bb_*` CTE regression with multiple `OR EXISTS`
  branches and standalone comments.
- [x] Derive typed expression ranges from existing predicate, query, DML,
  VALUES, CASE, and function-list ownership.
- [x] Reuse one Boolean planner across SELECT, WHERE, HAVING, JOIN ON,
  RETURNING, assignment, VALUES, CASE, and function-argument contexts.
- [x] Keep short child `AND` groups compact and align expanded group and
  subquery closing parentheses.
- [x] Preserve grammar attachment for assignment values and CASE branches.
- [x] Classify mixed-Boolean list items before planning so formatting remains
  idempotent on the first pass.
- [x] Preserve default `<>`, comments, protected tokens, source order, and
  fail-closed unsupported behavior.
- [x] Cover semantic equivalence, idempotence, and clean `check` results in
  `tests/batch10_query_dml.rs`.
- [x] Complete formatting, Clippy, full tests, Rustdoc, `git diff --check`, and
  GitNexus change-scope review before commit.

## Compact INSERT-list and predicate refinement batch

- [x] Add a commented, anonymized data-modifying CTE regression whose short
  INSERT target list must remain inline.
- [x] Measure INSERT target-list width from the local `InsertBlock::body_start`
  rather than leading comments in the CTE statement span.
- [x] Add short same-precedence `JOIN ON`, `WHERE`, and `HAVING` regressions.
- [x] Preserve authored predicate boundaries while avoiding expansion solely
  because one `AND` or `OR` is present.
- [x] Keep nested queries expanded when their containing mixed Boolean range is
  expanded, without forcing a short nested predicate onto multiple lines.
- [x] Preserve mixed-Boolean, `OR EXISTS`, comment, equivalence, idempotence,
  and clean-check coverage in the focused formatter suites.
- [x] Complete formatting, Clippy, full tests, Rustdoc, `git diff --check`, and
  GitNexus change-scope review before commit.

## Statement-granular safety and FROM ownership regression batch

- [x] Add failing fixtures for SELECT and UPDATE uses of
  `IS [NOT] DISTINCT FROM`, including UPDATE FROM and WHERE positions.
- [x] Add a failing multi-branch set-operation fixture with branch-owned FROM
  clauses, named windows, and a final ORDER BY.
- [x] Bind FROM from typed statement ownership and exclude the distinctness
  operator token sequence.
- [x] Treat set-operation root FROM ownership separately from lexical query
  branches.
- [x] Preserve only a failed parser-proven statement under the default policy,
  diagnose it with its starting line, and continue formatting siblings.
- [x] Preserve complete-document behavior for untrusted parse/split failures
  and strict policy.
- [x] Cover CLI statement-level writes and strict Go static-concatenation
  atomicity.
- [x] Verify the reported real SQL file formats without an ownership failure.
- [x] Complete formatting, Clippy, full tests, Rustdoc, `git diff --check`, and
  GitNexus change-scope review before commit.

## Batch 7 — Performance and release polish

- [ ] Establish correctness-preserving benchmarks.
- [ ] Benchmark large project traversal.
- [ ] Benchmark large SQL and many Go literals.
- [ ] Avoid parsing ignored files.
- [ ] Measure before introducing parallelism.
- [x] Add bounded `--jobs` parallel processing only if useful.
- [x] Prove deterministic output and diagnostics across job counts.
- [ ] Define supported platforms and MSRV.
- [x] Add CI matrix for Rust 1.88 and current stable on Ubuntu 24.04.
- [ ] Add release profiles and reproducible release procedure.
- [ ] Produce release binaries/checksums.
- [ ] Document installation.
- [ ] Document shell and CI integration.
- [ ] Document stdin/editor integration.
- [ ] Batch 7 full tests, benchmarks, and self-review.
- [x] Dead-code removal, docs, checklist, and commit.

PR #7 Git-aware CLI hardening evidence:

- staged `check` and `diff` plan from UTF-8 stage-0 index blobs rather than
  reading worktree files;
- staged `fmt` compares every selected index blob with the worktree before
  planning, rejects partial staging with exit class 4, formats only the
  worktree, and never changes the index;
- `--changed-since` covers committed, staged, unstaged, and untracked live
  paths relative to the merge base;
- ordinary and Git-selected discovery share one configured `ignore::WalkBuilder`
  and Git candidates remain subject to nested `.semblockignore`, Git ignore,
  hidden-path, language, and Go rules;
- the builder's incremental ignore matcher classifies staged index paths whose
  worktree leaf is absent, so staged check/diff still inspect their blobs while
  ignored absent paths remain excluded before staged-fmt preflight;
- invocation-scoped Rayon planning collects in deterministic input order and
  completes project-wide preflight before writes;
- `tests/cli_workflows.rs` covers index/worktree divergence, staged-fmt safety,
  changed-since selection, invalid references, nested ignores, and deterministic
  parallel error selection.

## Batch 7 — Thin IDE adapters

- [ ] Stabilize formatter/stdin protocol first.
- [ ] VS Code thin adapter or task wrapper.
- [ ] IDEA external tool/file watcher.
- [ ] No IDE-local formatter engine.
- [ ] Adapter integration fixtures.
- [ ] Batch 7 tests and self-review.
- [ ] Docs, checklist, and commit.

## Per-batch self-review template

- [ ] Semantic changes are restricted to the documented lexical allowance.
- [ ] Original and formatted supported inputs parse.
- [ ] Idempotence passes.
- [ ] Comments remain attached and unchanged.
- [ ] Authored logical groups remain stable where required.
- [ ] Hard width is respected at every available safe boundary.
- [ ] Errors are explicit and actionable.
- [ ] No file can be partially rewritten.
- [ ] Dependencies are necessary, licensed, pinned appropriately, and documented.
- [ ] Architecture boundaries remain one-way.
- [ ] Unsupported syntax is not advertised.
- [ ] Dead code and obsolete compatibility paths are removed.

## SQL-standard routine body batch

- [x] Reproduce `LANGUAGE SQL ... BEGIN ATOMIC` being reported as unsupported.
- [x] Prove a function parameter default is preserved and is not the rejection cause.
- [x] Add a dedicated one-statement SQL routine boundary that reuses the canonical SQL formatter.
- [x] Indent the SQL body one level and preserve body comments.
- [x] Keep multi-statement SQL routine bodies byte-identical and unsupported.
- [x] Fix parenthesized set-operation CTE body binding through the typed SELECT capability.
- [x] Verify both routines in the reported migration format without unsupported or skipped diagnostics.
- [x] Complete formatting, Clippy, full tests, Rustdoc, `git diff --check`, and GitNexus change-scope review before commit.

## CLI diagnostic source locations

- [x] Reproduce the raw-byte-offset-only warning and error output.
- [x] Render one-based `line:column` before the half-open UTF-8 byte range.
- [x] Cover multibyte columns, unsupported warnings, strict errors, stdin, and
  CRLF input.
- [x] Complete formatting, Clippy, full tests, Rustdoc, `git diff --check`, and
  GitNexus change-scope review before commit.

## Effective-source diagnostic coordinates

- [x] Preserve `FormattedSource::diagnostics` as input-relative ranges.
- [x] Expose second-pass `output_diagnostics` relative to the final output.
- [x] Keep `check`, `diff`, preflight errors, and fatal or strict `fmt` on input
  coordinates.
- [x] Use final-file coordinates after each successful atomic `fmt` replacement.
- [x] Use formatted-stdout coordinates for successful `fmt --stdin`.
- [x] Avoid offset-delta tracking and additional parse or formatting passes.
- [x] Cover repeated `schema.sql` formatting, LF, CRLF, Unicode, exact byte
  slicing, unsupported and safety-skipped statements, and idempotence.
- [x] Complete formatting, Clippy, full tests, Rustdoc, `git diff --check`, and
  GitNexus change-scope review before commit.

Evidence:

- `tests/cli_diagnostic_locations.rs` requires first-run and second-run `fmt`
  warnings to have identical final-file line, column, byte range, rule, and
  message; it also pins input-relative `check` / `diff`, formatted stdin, and
  unchanged strict-policy behavior.
- `tests/source_diagnostics.rs` slices Unicode CRLF input and formatted output
  with their respective diagnostic ranges and proves the second-pass view is
  stable on an idempotent invocation.

## Top-level BEGIN and COMMIT utilities

- [x] Reproduce leading comments being included in unsupported `BEGIN` ranges
  and plain `COMMIT` being reported as an unsupported statement family.
- [x] Characterize PostgreSQL `TransactionStmt` nodes for plain, `WORK`, and
  option-bearing transaction statements.
- [x] Accept top-level `BEGIN` transaction modes and unchained `COMMIT` through
  the closed utility ownership path without a transaction nesting planner.
- [x] Keep transaction keyword casing statement-scoped so identifier spelling
  outside transaction utilities is unaffected.
- [x] Preserve `START TRANSACTION`, rollback, and `COMMIT AND CHAIN` as
  byte-identical unsupported neighbors.
- [x] Cover leading comments, supported siblings, semantic equivalence,
  idempotence, clean formatted `check`, and the reported real SQL file.

## CREATE TYPE enum comment layout

- [x] Reproduce the multiline enum regression with inline comments.
- [x] Register only the validated `CreateEnum` value parentheses with the
  shared parenthesized-list planner.
- [x] Require the authored opening line, four-space item indentation, aligned
  closing `);`, semantic equivalence, and idempotence.
- [x] Complete formatting, Clippy, full tests, Rustdoc, `git diff --check`, and
  GitNexus change-scope review before commit.

## Go integration hardening workstream

The post-PR-7 fixture-backed Go integration work is tracked durably in
[`go-integration-hardening-checklist.md`](go-integration-hardening-checklist.md).
That checklist also records the newer embedded-SQL indentation decision from
style guide 1.0.1, which supersedes the historical MVP envelope behavior.

## Go string-expression and real-corpus tranche

- [x] Complete Go interpreted-string decode/encode round trip.
- [x] Expression-aware raw/interpreted/static-concatenation extraction.
- [x] Inline/nested calls, returns, assignments, composite values, `defer`, and `go` calls.
- [x] Runtime-value verification, full-file reparse, `gofmt`, compilation, and idempotence.
- [x] Expanded offline multi-package golden project.
- [x] Pinned, licensed, opt-in external corpus manifest and JSON reporting runner.
- [x] Normal CI remains network-independent.

The earlier MVP checkbox that kept interpreted strings disabled records the historical first slice only and is superseded by this completed tranche and `docs/real-world-readiness-checklist.md`.


## Formatter ownership-tightening batch

- [x] Add red goldens for adjacent CTEs after a parenthesized set operation,
  derived `FROM (...)` set operations, wrapped branches, compact predicates,
  and leading Boolean comments.
- [x] Replace operator-plus-next-branch set-operation records with one bounded
  owner containing every operator, branch, and authored wrapper.
- [x] Delete the CTE planner's private set-operation token scan.
- [x] Route SELECT/RETURNING/grouping/order/function lists and owned Boolean
  expressions through the shared `LayoutGroup` decision contract.
- [x] Preserve authored comma-list groups and root predicate boundaries while
  keeping originally inline short predicates compact.
- [x] Exclude leading comments of a following clause from the previous
  predicate owner and attach comments before `AND` / `OR` to that branch.
- [x] Verify every focused fixture is semantically equivalent, clean under
  `check`, and byte-idempotent after formatting.
- [x] Complete formatting, Clippy, full tests, Rustdoc, and `git diff --check`.
- [ ] Require remote CI before merge.

## Parser-owned token roles and identifier preservation

The architecture plan and executable checklist are maintained in
[`identifier-token-role-architecture-plan.md`](identifier-token-role-architecture-plan.md).

- [x] Replace scanner-only alias casing with parser-owned identifier roles.
- [x] Preserve parser-owned aliases exactly across every supported alias
  position.
- [x] Add PostgreSQL 17 keyword-category brute-force regression matrices.
- [x] Add the post-format exact-identifier safety gate.
- [x] Complete the coherent batch commit; the local quality gate, self-review,
  and documentation are complete.

## Cross-cutting SQL coverage pass

- [x] Replace duplicated SQL success assertions with one shared test contract.
- [x] Document when to use named inline cases versus fixture pairs.
- [x] Cover every PostgreSQL join header and SELECT/UPDATE/DELETE/MERGE relation context.
- [x] Cover authored, inline, width-driven, comment, and blank-line layouts across list
  and predicate owners.
- [x] Cover recursive UNION/INTERSECT/EXCEPT trees, branch wrappers, query suffixes,
  comments, and every supported query container.
- [x] Cover JSONPath, hstore, array, range, network, full-text, regex, and contextual
  operator grammar.
- [x] Pair high-risk supported features with adjacent valid-but-unsupported boundaries.
- [x] Keep focused regressions instead of copied production queries.
- [ ] Require remote CI before merge.


## PR #35 review hardening

- [x] Reproduce authored multiline `JOIN ... USING (...)` groups in CTEs, views,
  materialized views, derived queries, INSERT sources, predicate subqueries, and
  set-operation branches before changing ownership.
- [x] Seed every lexical `QueryBlock` from a parser-validated `QuerySpec` and
  carry its typed relation-source ownership into layout.
- [x] Complete query-spec traversal for parser-owned protobuf fields omitted by
  the `pg_query` convenience walker, including DML `RETURNING`, `ON CONFLICT`,
  MERGE branch expressions, SELECT suffix/window fields, and rule actions.
- [x] Cover qualified final-branch identifiers named `order`, `limit`, `offset`,
  `fetch`, and `for`.
- [x] Gate set-operation suffix kinds from validated AST capabilities and use
  shared grammar-aware token ownership only to locate those proven clauses.
- [x] Scope SQL-standard and PL/pgSQL routine `LANGUAGE` casing to the actual
  parser-owned `DefElem.location`; keep same-spelled arguments and type names as
  identifiers.
- [x] Preserve AST-owned routine-kind casing and the realistic Go SQL corpus
  after removing broad routine keyword rendering.
- [x] Cover contextual `SELECT` outside queries so GRANT and row-security policy
  grammar cannot be mistaken for lexical query ownership.
- [x] Preserve parser cardinality for empty-target SELECTs that expose no source
  anchor, and scope their lexical matching to the owning top-level statement.
- [x] Scope SQL-standard and PL/pgSQL `RETURNS` casing to the parser-owned return
  type boundary while preserving same-spelled parameter and type identifiers.
- [x] Share one completed `pg_query` traversal between `QuerySpec` collection and
  nested unsupported-syntax validation, including SELECT suffix/window and DML
  fields omitted by the convenience walker.
- [x] Reject unsupported SQL/JSON expressions in those omitted fields without
  rewriting the owning statement.
- [x] Run every library, binary, and integration test target with the locked
  offline toolchain, plus formatting, Clippy, Rustdoc, and diff hygiene.
- [x] Require remote CI before merge.

## Nested query/window indentation hardening

- [x] Add a red regression matrix before changing layout behavior.
- [x] Cover expanded window expressions in CTE, derived-relation, scalar-subquery,
  and deeper nested query wrappers.
- [x] Derive wrapped-query visual indentation from the owned opening parenthesis.
- [x] Make wrapper-wide indentation a fallback that cannot overwrite child-owned
  SELECT-item or window indentation.
- [x] Run focused window and nested-query/DML tests.
- [x] Run formatting, Clippy, all tests, Rustdoc, and diff-hygiene gates.
- [x] Complete semantic-preservation, ownership, idempotence, comments/groups,
  diagnostics, dependency, and dead-code self-review.

## Comment trailing-whitespace safety hardening

- [x] Save and index a durable, decision-complete implementation plan.
- [x] Add the smallest synthetic failing regression for the reported behavior
  before changing formatter behavior; do not copy production SQL text.
- [x] Cover ASCII and Unicode trailing whitespace in line and block comments
  across LF, CRLF, bare CR, EOF, CTE, nested-query, inline, and standalone
  contexts.
- [x] Separate pending layout whitespace from emitted token bytes in the writer.
- [x] Share one comment trailing-whitespace normalization rule between rendering,
  protected-token equivalence, and diagnostics.
- [x] Emit exact fixable byte ranges for normalized comment whitespace.
- [x] Localize protected-token statement-skip diagnostics when a trusted token
  range exists; retain the whole-statement fallback otherwise.
- [x] Resolve the comment-preservation versus trailing-whitespace policy in the
  core specification, design, and architecture documents.
- [x] Run focused regressions and the complete formatting, Clippy, test, Rustdoc,
  and diff-hygiene gates.
- [x] Complete semantic-preservation, ownership, idempotence, comments/groups,
  diagnostics, dependency, and dead-code self-review.
- [x] Bump the package version from `0.1.14` to `0.1.15`.
- [x] Commit the coherent batch without unrelated workspace files.

## Generated Go file safety batch

- [x] Reproduce protobuf descriptor literals failing Go formatting because
  their decoded byte strings are not valid UTF-8.
- [x] Add `[go].ignore_generated_files`, enabled by default and emitted by
  generated configuration.
- [x] Preserve files with Go's canonical leading
  `// Code generated ... DO NOT EDIT.` marker byte-for-byte.
- [x] Survey common Go generators, including high-performance template
  compilers, and accept leading marker variations in capitalization,
  punctuation, prefixes, and split comments.
- [x] Cover Swag's prefixed marker and Hero's split marker with regressions.
- [x] Keep canonical-looking comments after the package clause from ignoring a
  file.
- [x] Treat invalid-UTF-8 auto-detected strings as non-candidates while keeping
  explicitly marked SQL failures diagnostic.
- [x] Cover opting generated files back in through strict TOML configuration.
- [x] Run focused regressions and the complete formatting, Clippy, test,
  Rustdoc, and diff-hygiene gates.
- [x] Complete semantic-preservation, host ownership, idempotence, diagnostics,
  dependency, and dead-code self-review.
- [x] Commit the coherent batch without unrelated workspace files.
- [x] Bump the package version from `0.1.15` to `0.1.16` in a separate commit.

## UTF-8 dollar-quote scanner safety batch

- [x] Reproduce the panic with a synthetic PL/pgSQL routine containing a
  Cyrillic string inside a dollar-quoted body.
- [x] Keep byte-offset scanning and compare dollar delimiters as bytes without
  constructing `&str` slices at arbitrary offsets.
- [x] Cover formatting, semantic equivalence, and idempotence through the
  shared SQL fixture contract.
- [x] Run focused regressions and the complete formatting, Clippy, test,
  Rustdoc, and diff-hygiene gates.
- [x] Complete semantic-preservation, ownership, idempotence, comments/groups,
  diagnostics, dependency, and dead-code self-review.
- [x] Run GitNexus change-scope review before committing.
- [x] Commit the coherent batch without unrelated workspace files.
- [x] Bump the package version from `0.1.16` to `0.1.17` in a separate commit.

## PL/pgSQL RETURN expression width batch

- [x] Classify the failure as a localized procedural-leaf architecture gap
  before changing code.
- [x] Add a synthetic nested-query `RETURN` regression without copying
  production SQL.
- [x] Reuse the canonical SQL formatter through a removable `SELECT` wrapper.
- [x] Preserve leaf-relative indentation inside the procedural body frame.
- [x] Preserve structural depth when expanded SELECT and function-argument
  lists contain nested queries.
- [x] Verify the reported production file through non-writing `semblock diff`.
- [x] Run focused regressions and the complete formatting, Clippy, test,
  Rustdoc, and diff-hygiene gates.
- [x] Complete semantic-preservation, ownership, idempotence, comments/groups,
  diagnostics, dependency, and dead-code self-review.
- [x] Run GitNexus change-scope review before committing.
- [x] Commit the coherent batch without unrelated workspace files.
- [x] Bump the package version from `0.1.17` to `0.1.18` in a separate commit.

## PL/pgSQL assignment expression layout batch

- [x] Classify authored assignment collapse as the sibling procedural-leaf
  architecture gap, not a width-check workaround.
- [x] Add a synthetic declared assignment regression that reproduces the
  over-hard collapse without copying production SQL.
- [x] Route the parser-owned assignment right-hand side through the shared
  canonical SQL expression adapter.
- [x] Preserve authored function-argument groups while allowing the canonical
  planner to add safe breaks.
- [x] Verify the reported production file through non-writing `semblock diff`.
- [x] Run focused regressions and the complete formatting, Clippy, test,
  Rustdoc, and diff-hygiene gates.
- [x] Complete semantic-preservation, ownership, idempotence, comments/groups,
  diagnostics, dependency, and dead-code self-review.
- [x] Run GitNexus change-scope review before committing.
- [x] Commit the coherent batch without unrelated workspace files.

## PL/pgSQL dynamic EXECUTE layout batch

- [x] Classify the over-hard `EXECUTE ... USING` line as a typed procedural-leaf
  architecture gap, not a hard-width workaround.
- [x] Add a synthetic dynamic-execution regression without copying production
  SQL; reproduce the former 200-column failure before changing layout.
- [x] Bind top-level `INTO` and `USING` clauses only inside the typed
  `DynamicExecute` leaf.
- [x] Reuse canonical expression layout for command, target, and parameter
  expressions while preserving authored clause boundaries.
- [x] Pass indentation-adjusted width budgets from procedural layout to leaf
  formatters.
- [x] Verify the reported production migration through non-writing
  `semblock diff`.
- [x] Run focused regressions and the complete formatting, Clippy, test,
  Rustdoc, and diff-hygiene gates.
- [x] Complete semantic-preservation, ownership, idempotence, comments/groups,
  diagnostics, dependency, and dead-code self-review.
- [x] Run GitNexus change-scope review before committing.
- [x] Commit the coherent batch without unrelated workspace files.

## Configurable type-alias preferences batch

- [x] Save the durable implementation plan before formatter edits.
- [x] Add an empty-by-default strict `[format.type_aliases]` map.
- [x] Normalize only closed, parser-owned PostgreSQL alias families.
- [x] Preserve `varchar`/`text`, custom, quoted, qualified, and `float(p)` types.
- [x] Cover SQL, serial columns, routine headers, PL/pgSQL declarations, Go
  literals, diagnostics, invalid configuration, and the checked-in full example.
- [x] Update the README, user guide, core contract, design resolution,
  architecture, extension guide, and SQL coverage notes.
- [x] Run focused regressions and the complete formatting, Clippy, test,
  Rustdoc, and diff-hygiene gates.
- [x] Complete semantic-preservation, ownership, idempotence, comments/groups,
  diagnostics, dependency, and dead-code self-review.
- [x] Run GitNexus change-scope review before committing.
- [x] Commit the coherent batch without unrelated workspace files.

## FORMAT function-call layout regression batch

- [x] Reproduce the dynamic `EXECUTE format(...)` hard-line/idempotence failure
  with a synthetic PL/pgSQL regression.
- [x] Recognize PostgreSQL `FORMAT(...)` through the shared typed function-call
  predicate used by spacing and parenthesized-list planning.
- [x] Keep parenthesized-list classification delegated to that shared predicate
  to prevent built-in function coverage from diverging.
- [x] Verify the reported migration through non-writing `semblock diff`.
- [x] Run focused regressions and the complete formatting, Clippy, test,
  Rustdoc, and diff-hygiene gates.
- [x] Complete semantic-preservation, ownership, idempotence, comments/groups,
  diagnostics, dependency, and dead-code self-review.
- [x] Run GitNexus change-scope review before committing.
- [x] Commit the coherent batch without unrelated workspace files.

## PL/pgSQL conditional GRANT batch

- [x] Reproduce the parser/lexical-IR alignment failure with a synthetic
  conditional `GRANT` inside a `DO` block.
- [x] Classify static `GRANT` through the existing typed SQL body-node path and
  reuse the canonical SQL formatter.
- [x] Verify the reported migration through non-writing `semblock diff`.
- [x] Update the fixture-backed PostgreSQL coverage reference.
- [x] Run focused regressions and the complete formatting, Clippy, test,
  Rustdoc, and diff-hygiene gates.
- [x] Complete semantic-preservation, ownership, idempotence, comments/groups,
  diagnostics, dependency, and dead-code self-review.
- [x] Run GitNexus change-scope review before committing.
- [x] Commit the coherent batch without unrelated workspace files.


## Rust embedded SQL batch

- [x] Establish a failing Rust CLI regression before implementation.
- [x] Review dependency license, MSRV, activity, ABI, and architectural fit.
- [x] Add Rust CST extraction for ordinary/raw strings in reviewed expression positions.
- [x] Cover the publication `const` example with a golden fixture and SQL equivalence.
- [x] Add direct SQL literals in the six reviewed SQLx query macros, preserving parameters.
- [x] Exclude dynamic strings, fragments, patterns, attributes, ABI/byte/C strings, and other macros.
- [x] Decode Rust escapes with Syn and verify emitted runtime values, including compilation.
- [x] Preserve raw delimiters, CRLF, boundary newlines, SQL-root indentation, and closing host indentation.
- [x] Add strict Rust configuration, source diagnostics, stdin, discovery, and Git selection.
- [x] Cover directives, idempotence, strict unsupported policy, and whole-project no-write failures.
- [x] Keep existing source/discovery API signatures and SQL formatter ownership boundaries.
- [x] Synchronize README, user guide, design, architecture, coverage notes, and notices.
- [x] Run all formatting, Clippy, test, Rustdoc, and diff-hygiene gates.
- [x] Complete semantic, architecture, comment/group, diagnostic, atomicity, dependency, and dead-code self-review.
- [x] Run GitNexus change-scope review and commit the coherent batch.


Rust batch evidence: all 329 tests across 46 targets pass on the pinned Rust
1.88 Windows/MSVC toolchain, including 23 new Rust host/CLI tests and an actual
compiled runtime-value check. Formatting, locked Clippy with warnings denied,
locked Rustdoc, and diff hygiene pass. The existing LLVM library at
`D:/msys64/clang64/bin` supplies libclang for the PostgreSQL backend build.
GitNexus aggregate scope is CRITICAL because shared entry points, new host
symbols, tests, and documentation participate in many flows; manual staged-diff
and flow review confirms the intended 25-file scope, with no PostgreSQL
formatter-core source changes. Existing user workspace files are excluded.

## Go/Rust SQL coverage parity batch

- [x] Reuse existing SQL fixtures and regression literals through both adapters.
- [x] Reproduce and fix multiline Rust migration host-indentation divergence.
- [x] Add equivalent permanent Go/Rust SQL input and expected-output corpus checks.
- [x] Add a nine-file Rust Cargo fixture with CLI goldens, discovery/ignore,
  serial/parallel determinism, no-write check/diff and idempotence.
- [x] Compile and test the formatted Cargo fixture locked and offline.
- [x] Pin real SQLx in an isolated opt-in fixture, reusing existing Go queries.
- [x] Generate original/formatted SQLx metadata against isolated PostgreSQL 18
  and compile all six real macros before/after formatting offline.
- [x] Document SQL complexity, coverage scope, SQLx metadata and test commands.
- [x] Run full formatting, locked Clippy/test/Rustdoc and diff-hygiene gates.
- [x] Complete semantic, architecture, comments/groups, diagnostics, atomicity,
  dependency and dead-code self-review.
- [x] Run GitNexus change-scope review, commit the batch and update PR #47.

Parity batch evidence: 337 tests pass across 48 targets on Rust 1.88, with the
real SQLx compilation test explicitly run and passing separately (opt-in in the
normal suite). Both Cargo fixtures additionally pass locked offline checks on
Rust 1.98.1. The shared matrix covers 732 distinct valid SQL regression values,
all 29 SQL input fixtures, and exact input/golden parity for 32 complete SQL
expressions in the permanent projects. All formatter/Clippy/Rustdoc/diff gates
pass. GitNexus staged review reports 45 symbols, 32 flows and CRITICAL aggregate
risk across the intended 44 files; the sole production change is Rust host
indentation. No PostgreSQL formatter-core source or existing user files change.

## Rust-support release version batch

- [x] Bump the application and its lockfile package entry from 0.1.21 to 0.1.22.
- [x] Verify the CLI version and complete the required repository gates.
- [x] Build the optimized release locally and verify installation through the existing user PATH.
- [x] Review staged scope with GitNexus, commit and push to PR #47.

## Synthetic layout regression tests (intentionally red)

- [x] Add twelve active regression tests using only invented SQL, generic
  identifiers, and constants; include no production queries, paths, or domains.
- [x] Reproduce deeper derived-query indentation, SELECT item/clause alignment,
  authored blank/comment groups, and grouped lateral-source indentation.
- [x] Reproduce procedural WITH layout for SELECT, INSERT, UPDATE, and DELETE,
  including a collapse beyond the hard width.
- [x] Reproduce safely breakable FUNCTION and PROCEDURE header failures.
- [x] Require statement-level routine width handling under default and strict
  policy, independently of the WITH and header regressions.
- [x] Confirm all twelve tests fail against the unchanged formatter; no ignores
  or expected-panic annotations hide the failures.
- [ ] Fix the formatter and turn the regression target green in a later batch.

Run `cargo test --locked --test synthetic_layout_regressions` to reproduce.
This tests-only batch deliberately leaves the formatter, support classification,
application version, and installed executable unchanged. Existing SQL assertion
helpers enforce golden layout, semantic equivalence where applicable,
idempotence, and clean checks once the fixes land. Long headers assert width and
semantics without requiring an arbitrary canonical header layout.

## Second synthetic coverage pass (intentionally red)

- [x] Retry formatting fresh local copies after the first tests-only batch;
  production source files remain unchanged and outside the repository.
- [x] Audit statements independently so document-level fatal failures do not
  hide unsupported syntax or statement safety skips.
- [x] Add 24 desired-support tests after explicit user direction to cover both
  unsupported syntax and formatter bugs.
- [x] Cover settings, aggregate definitions, index attachment, SQL routine
  body forms/options, procedural RAISE options/ELSIF/RETURN NEXT, VALUES-backed
  views, CTE-backed views/materialized views, wrapped materialized-view set
  operation branches, and trigger transition tables.
- [x] Cover optional final procedural END semicolons, `=` assignment, static
  procedural ANALYSE/TRUNCATE, and composite type/foreign key/sequence/trigger
  width failures.
- [x] Prove every synthetic example parses as PostgreSQL and all 24 tests fail
  for unsupported, ownership, parse-adapter, or layout reasons on today's engine.
- [x] Keep generated identifiers within PostgreSQL's 63-byte limit, with only
  generic sample names and constants; copy no production query or domain.
- [x] Document the pending support requirement without changing current support
  claims; reconcile older rejection tests when each capability is implemented.
- [x] Implement the pending capabilities through reviewed typed ownership and
  turn both new test targets green in subsequent batches.

The local second audit found two document-fatal width errors, 85 unsupported
statements, and 28 safety-skipped statements. The latter comprise 21 width
failures, three optional-END-semicolon failures, two procedural ownership
alignment failures, one SQL RETURN adapter failure, and one materialized-view
query binding failure. Representative grammar shapes are covered by the new
tests; the production audit and queries remain in local temporary storage only.

## Application version batch

- [x] Bump the application and lockfile package version from 0.2.0 to 0.3.0.
- [x] Build and verify the optimized executable through the existing user PATH.

This version includes the synthetic regression coverage; the intentionally red
tests track pending formatter fixes and do not imply those fixes have shipped.

## Nested query ownership layout implementation

- [x] Use the opening parent's planned line indent consistently for query lists
  and clauses; preserve relative depth in wrapper fallback indentation.
- [x] Plan relation sources for every typed query, including nested grouped
  lateral sources; remove the relation wrapper's blanket child-indent override.
- [x] Turn all three nested-query regression tests green with semantic equality,
  authored comment/blank grouping, clean checks, and idempotence.
- [x] Run formatting, locked Clippy, Rustdoc, diff hygiene, and all test targets;
  all existing targets pass, with only the 33 remaining new red cases failing.
- [x] Review shared SELECT/DML/MERGE call paths, dead code, and dependency scope;
  no new dependencies, keyword scans, or production examples are introduced.

## Procedural SQL ownership and routine safety implementation

- [x] Route typed SQL leaves, including WITH, through the canonical formatter;
  preserve internal semicolons and propagate nested safety diagnostics.
- [x] Compare styles against the framed body and keep optional alias changes
  out of style token alignment; preserve blank lines without trailing spaces.
- [x] Review parser categories for ELSIF, RAISE options, and RETURN NEXT.
- [x] Share depth-bounded `:=`/`=` ownership with rendering and PL/pgSQL
  equivalence normalization; accept the parser-valid optional final END semicolon.
- [x] Route static ANALYZE/ANALYSE/TRUNCATE through the SQL owner and bind both
  PostgreSQL ANALYZE scanner spellings.
- [x] Validate routine width before document assembly and measure multiline
  protected token fragments without excusing short multiline comments.
- [x] Turn fourteen additional red cases green; seventeen of the original 36
  cases now pass, with nineteen pending routine header/SQL/DDL cases.
- [x] Add five synthetic controls for comments/blank groups, nested diagnostic
  ranges/default/strict policies, quoted targets, indivisible literals, and
  still-unsupported procedural parser nodes.
- [x] Verify the local schema copy can produce a diff without a document-fatal
  width error; keep its source and diagnostics outside the repository.
- [x] Pass formatting, locked Clippy, Rustdoc, and diff hygiene. All existing
  tests and the five new controls pass; only the nineteen remaining red cases fail.


## View CTE and wrapped-query ownership implementation

- [x] Retain parser-validated view CTE capabilities and enqueue their bounded
  SELECT owner into the existing statement/CTE work queue.
- [x] Bind AS to its actual query start and exclude CREATE headers and check/data
  suffixes from set-operation owners, including wrapped branches.
- [x] Turn three additional original red cases green; twenty of the original 36
  now pass, with sixteen routine/DDL/VALUES cases pending.
- [x] Cover nested CTEs, comments, options, aliases, and query suffixes with two
  additional synthetic controls; preserve unreviewed-expression boundaries.
- [x] Run the full suite, then reconcile and rerun the three historical negative
  fixture targets whose unsupported assumptions the new requirement supersedes.
  Those targets and all other existing targets pass; the two desired-coverage
  targets retain only the sixteen remaining expected red cases.
- [x] Pass formatting, locked Clippy, Rustdoc, and diff hygiene; review semantic
  preservation, exhaustive ownership, comments, idempotence, diagnostics, and
  dependency/dead-code scope. No dependencies or production SQL were added.
- [x] Repeat formatting on the private schema copy without document-fatal errors;
  keep all private source and diff artifacts in temporary storage.


## Migration utility ownership implementation

- [x] Review SET values/default/current forms, ordinary aggregate definitions,
  and ALTER INDEX partition attachment through explicit utility variants.
- [x] Bind aggregate signature/option and composite-field lists against AST
  cardinality and reuse the shared list planner; distinguish star signatures.
- [x] Turn four additional original red cases green; twenty-four of the original
  36 now pass, with twelve remaining routine/DDL/VALUES cases pending.
- [x] Add five fixture-backed controls for aggregate options and grouping,
  session/local settings, attachments, and adjacent unsupported forms.
- [x] Pass formatting, locked Clippy, Rustdoc, and diff hygiene. Full all-target
  testing passes every existing target and new control target; only the twelve
  intentionally pending cases in the two desired-coverage targets remain red.
- [x] Review semantics, parser/IR/layout boundaries, comments, idempotence,
  diagnostics, atomicity, dependencies, and dead code. No dependencies added.
- [x] Re-audit the private schema copy: 37 unsupported units, 27 safety skips,
  no fatal errors. All source and audit artifacts remain outside the repository.


## VALUES derived relations and diagnostic locations

- [x] Retain typed VALUES relation capabilities from RangeSubselect nodes;
  verify structural wrapper/row cardinality within each owning statement.
- [x] Reuse VALUES row and parenthesized-list planners, retain derived-table
  wrappers, and measure each row without including preceding rows.
- [x] Retain every wrapper around parser-owned relation JOINs rather than only
  the outer item wrapper, preserving readable VALUES/lateral nesting.
- [x] Locate rejected VALUES shapes from parser-proven expression locations;
  retain the whole-statement fallback when no bounded location is available.
- [x] Add seven synthetic controls spanning SELECT/view, UPDATE/DELETE/MERGE,
  INSERT SELECT, repeated/nested sources, comments/groups, wrapper/row layouts,
  and API/CLI line-column-byte locations with CRLF and UTF-8 prefixes.
- [x] Turn the original VALUES-source desired-support case green; twenty-five
  of the original 36 now pass, with eleven unrelated cases still pending.
- [x] Pass formatting, locked Clippy, Rustdoc, and diff hygiene. Full all-target
  testing passes all existing and new controls; only the eleven pending cases
  in the two desired-coverage targets fail.
- [x] Format/check a fresh private input copy without warnings; confirm the
  original path can produce a diff without warnings, without rewriting it.
- [x] Rebuild and install the current optimized 0.3.0 on the user PATH; verify
  matching hashes, private-copy clean check, and installed CLI diagnostic offsets.
- [x] Review semantic equivalence, ownership boundaries, idempotence, authored
  groups/comments, diagnostics, atomicity, dependencies, and dead code. No new
  dependencies or private SQL/domain fixtures were added.


## Dump-comment diagnostic anchors

- [x] Reproduce unsupported and skipped-statement warnings anchored to leading
  dump comment blocks rather than SQL syntax, including repeated file fmt runs.
- [x] Locate the first non-comment scanner token in fallback diagnostic ranges;
  keep rewrite/opaque spans and trusted cause ranges unchanged.
- [x] Adjust skipped-statement message lines to the same SQL token anchor.
- [x] Add a synthetic CLI regression spanning check/diff and repeated fmt,
  preceding layout changes, line/block comments, Unicode, and CRLF input/output.
- [x] Verify the private schema copy: no unsupported/skipped warnings remain
  anchored to comment blocks. Reported examples move from 1367 to 1371 and from
  1421 to 1425, matching their actual SQL statement starts.
- [x] Pass formatting, locked Clippy, Rustdoc, and diff hygiene. The full suite
  passes existing targets and diagnostic controls; the same eleven pending
  routine/DDL cases in the two desired-coverage targets remain red.
- [x] Review diagnostic provenance, input/output coordinates, comments,
  idempotence, semantic/rewrite boundaries, atomicity, and dependencies/dead code.
  No formatting/layout behavior or dependency changes were introduced.
- [x] Rebuild/install optimized 0.3.0 on PATH and verify matching hashes and the
  installed CLI's syntax-token location. Keep all private files outside the repo.


## Authored blank lines after comments

- [x] Reproduce loss of blank lines between dump comment headers and CREATE
  INDEX statements with a synthetic two-index fixture.
- [x] Retain the following token's authored newline count when ending comments
  in the shared emitter; keep existing comment attachment/indentation rules.
- [x] Cover line/block comments, multiple blank lines, and inline/query comments
  using semantic equivalence, idempotence, and clean-check assertions.
- [x] Format the private original Git schema snapshot and verify all 873 dump
  header gaps retain their original counts; keep its SQL outside the repository.
- [x] Pass formatting, locked Clippy, Rustdoc, and diff hygiene. Full all-target
  testing passes all existing and new controls; the same eleven pending cases
  in the two desired-coverage targets remain red.
- [x] Rebuild/install optimized 0.3.0 on PATH, verify matching hashes and an
  installed-CLI blank-line smoke test.
- [x] Review semantics, authored groups/comments, idempotence, diagnostics,
  atomicity, module boundaries, dependencies, and dead code. No dependencies,
  ownership-model expansions, or private domain fixtures were added.


## SQL-standard multi-statement and RETURN implementation

- [x] Model atomic statement lists and inline RETURN with closed AST body kinds;
  verify statement cardinality in the token-bound body span.
- [x] Route SELECT/DML through the canonical formatter and RETURN expressions
  through an equal-length SELECT adapter, restoring the keyword before gates.
- [x] Review all three PARALLEL modes and preserve authored inline/body groups,
  comments, and indentation-aware width budgets.
- [x] Shift nested unsupported ranges together with located safety errors;
  retain whole-routine default/strict atomicity.
- [x] Turn four original red cases green; twenty-nine of the original 36 now
  pass, with seven remaining dollar-body/header/DDL cases.
- [x] Cover body grouping, PARALLEL modes, all reviewed DML kinds, authored
  inline RETURN boundaries, and local nested-unsupported/strict diagnostics.
- [x] Reconcile former multi-statement rejection fixtures with still-unreviewed
  body statements. Pass formatting, locked Clippy, Rustdoc, and diff hygiene.
- [x] Run all targets: existing/control targets pass; only the seven pending
  cases in the two desired-coverage targets remain red.
- [x] Re-audit the private schema copy: 22 unsupported statements and 29 safety
  skips remain. Keep its source and diagnostic artifacts outside the repository.
- [x] Review semantics, ownership/layout boundaries, idempotence, comments,
  diagnostics, atomicity, dependencies, and dead code; no dependencies added.

## Dollar-quoted SQL routine implementation

- [x] Bind LANGUAGE SQL AS bodies to typed AST locations and decoded values;
  preserve tags and route each statement through the canonical formatter.
- [x] Validate embedded SQL separately from the unchanged outer literal;
  preserve multiline protected tokens and whole-routine failure atomicity.
- [x] Cover common routine options, both language/body clause orders, comments,
  body groups, unsupported inner expressions, and unreviewed quoting.
- [x] Reparse statement-local routine metadata; cover Unicode and preceding
  statements so inline RETURN locations cannot inherit document offsets.
- [x] Reconcile former SQL-body rejection tests with other routine languages.
- [x] Thirty of the original 36 desired cases now pass; six header/DDL cases
  remain. Focused controls, formatting, Clippy, Rustdoc, and diff hygiene pass.
- [x] Repeat the private statement audit without placing private SQL in fixtures.
- [x] Review semantics, ownership, comments/groups, idempotence, diagnostics,
  atomicity, dependencies, and dead code; no dependencies added.

## Shared routine header implementation

- [x] Bind signatures and RETURNS TABLE lists to AST parameter counts; bind
  option clause starts to AST locations and keep bodies outside header layout.
- [x] Reuse the list planner and shared emitter; preserve identifier/type case,
  defaults, comments, authored groups, and AS literal framing whitespace.
- [x] Turn both original long routine header cases green (32 of 36 original
  desired cases pass); cover SQL dollar/atomic/RETURN bodies and table results.
- [x] Repeat the private audit: seven unsupported diagnostics and 28 statement
  skips remain, including pending DDL and additional body-layout shapes.
- [x] Run focused tests and all-target gates; remaining original red cases are
  the four desired DDL cases. Review semantic preservation, module boundaries,
  idempotence, comments, diagnostics, atomicity, dependencies, and dead code.

## Reviewed migration DDL clause implementation

- [x] Carry typed sequence-option locations, trigger timing/column/transition
  capabilities, and foreign-key key counts/action kinds through ownership IR.
- [x] Bind and verify clause boundaries; preserve order, authored gaps/comments,
  and transition aliases before planning long DDL lines.
- [x] Turn all four original DDL cases green: all 36 original desired-support
  and regression cases now pass. Add nearby positive and unsupported controls.
- [x] Run focused tests, full all-target testing, formatting, locked Clippy,
  Rustdoc, and diff hygiene; review semantic preservation, module boundaries,
  idempotence, comments/groups, diagnostics, atomicity, dependencies/dead code.
- [x] Re-audit private schema copies; remaining issues include identity options,
  nested query/call layout, procedural INTO/transaction nodes, and a VALUES
  suffix. Keep all private source and output artifacts outside the repository.

## Remaining migration audit coverage

- [x] Add nine invented shape fixtures after the first complete coverage pass.
- [x] Reproduce seven failures: identity option layout, deeply nested keyword
  function calls, procedural parameter %TYPE, procedural INTO, transaction
  nodes, VALUES suffixes, and external-language routine declarations.
- [x] Keep array-subquery and recordset/CTE controls; further reductions are
  required for the private ownership and procedural idempotence failures.
- [x] Implement the remaining reviewed capabilities and make this target green.
- [x] Repeat private formatting/check/idempotence audits and resolve remaining
  safety skips before reporting the final coverage and updating the PR.

## AST-owned function calls and relation alias binding

- [x] Reproduce deep keyword-named call collapse and commented-call argument
  overflow; record explicit call names through the completed AST traversal.
- [x] Bind qualified/quoted names and parentheses; retain reviewed special SQL
  grammar and model parser-generated escape helpers as explicit operator owners.
- [x] Bind call-name roles before relations, excluding same-spelled call tokens
  from aliases and recognizing AS-less recordset column-definition aliases.
- [x] Cover keyword names, quote/qualification, comments, argument groups,
  authored/generated helper calls, and both private ownership reductions.
- [x] Keep all original 36 cases green; six remaining audit fixture failures
  still require identity, procedural, VALUES suffix, and external routines.
- [x] Run focused and full all-target tests plus formatter/Clippy/Rustdoc/diff
  gates. Review semantics, typed ownership, idempotence, comments, diagnostics,
  atomicity, dependencies, and dead code; no dependencies added.

## Identity sequence-option implementation

- [x] Bind identity introductions and sequence options to constraint/DefElem
  locations within CREATE TABLE column and ALTER TABLE action spans.
- [x] Reuse sequence validation/binding directly through owned ranges, including
  SEQUENCE NAME, both generation modes, optional options, and authored groups.
- [x] Make the identity audit fixture green; cover column/ALTER forms, negative
  increments, bounds, cycles, comments, and blank option groups.
- [x] Run focused/full all-target checks and formatting/Clippy/Rustdoc/diff
  gates; five remaining audit fixture cases are still red.
- [x] Re-audit private copies and review semantics, module boundaries,
  idempotence, comments/groups, diagnostics, atomicity, dependencies/dead code.

## Nested expression and relation group implementation

- [x] Add red fixtures for nested ON predicates, wide array elements in
  predicates/CASE, named CHECK prefixes, and LATERAL column-definition budgets.
- [x] Replace the SELECT-only outer-depth ON scan with shared typed join owners.
- [x] Bind array brackets/counts separately from subscripts; complete traversal
  of array and DDL expression children and retain nested unsupported boundaries.
- [x] Include function qualification and owned relation prefixes in list budgets;
  preserve expanded child groups and final CASE/predicate array indentation.
- [x] Cover nested arrays, comments, CHECK arrays, and existing layout/alias
  controls; keep five procedural/VALUES/external audit cases explicitly red.
- [x] Run focused/full gates and repeat private audits; review semantics,
  ownership, idempotence, comments, diagnostics, atomicity, dependencies/dead code.

## Procedural leaf capability implementation

- [x] Bind static SQL to parser queries and restore procedural INTO/STRICT at
  their authored token boundaries; preserve comments and repeated branch queries.
- [x] Preserve parser-recorded datatype references and review transaction command
  and chain metadata; keep unknown PL parser nodes unsupported.
- [x] Cover SELECT/RETURNING INTO, CTE leaves, type/rowtype references, arithmetic
  percent operators, and default/strict transaction policy.
- [x] Run full gates and review semantics, ownership, idempotence, comments,
  diagnostics, atomicity, dependencies, and dead code before committing.
- [x] Resolve the remaining SQL-child idempotence failure: exclude contained
  query connectors from an outer NOT EXISTS owner; add a synthetic reduction.

## VALUES suffix implementation

- [x] Bind row groups separately from suffix expression parentheses; verify
  row/order counts and limit/offset capabilities for each source.
- [x] Reuse list/clause planners and preserve row comments and authored groups.
- [x] Cover standalone/derived ORDER, LIMIT/OFFSET/FETCH, repeated sources,
  expression parentheses, and DML derived sources; retain explicit neighbors.
- [x] Add a private-audit reduction for VALUES CTE bodies; carry the explicit
  statement variant through ordinary, nested, materialized, and DML CTE owners.
- [x] Re-audit newly enabled VALUES CTEs; reproduce and fix the CASE result
  prefix width failure using a generic nested-query fixture.
- [x] Run full gates, repeat private audits, and review safety/module boundaries,
  idempotence, groups, diagnostics, atomicity, dependencies, and dead code.

## External routine declaration implementation

- [x] Add failing C/internal, body-argument, long-list, comment, and unknown-language
  controls; bind exact AS literal cardinality without interpreting their contents.
- [x] Reuse shared option validation and header layout, with protected AS argument
  groups; reparse layout before location-owned casing/whitespace normalization.
- [x] Make all 22 follow-up regression cases green without weakening safety gates.
- [x] Run full gates, re-audit private copies, and review semantics, architecture,
  idempotence, comments, diagnostics, atomicity, dependencies, and dead code.

## Multiline warning coordinate implementation

- [x] Reproduce routine-body warnings falling back to the entire file/line 1.
- [x] Bind intersecting tokens and parser-owned routine literals; map inner token
  identity/occurrence without depending on surrounding alias token cardinality.
- [x] Cover SQL/PL bodies, repeated formatting, Unicode, CRLF, type aliases,
  multiline comments, and ordinary dollar literal ownership.
- [x] Run full gates and private file fmt/check/idempotence audits; review source
  attribution, safety, module boundaries, comments, and dependency/dead-code status.

## Final migration coverage verification and documentation

- [x] Verify all 454 tests and required formatter/Clippy/Rustdoc/diff gates.
- [x] Verify supplied copies and original Git snapshot: zero unsupported/skipped
  statements, clean check exit status, and byte-identical repeated formatting.
- [x] Verify all 873 original dump-header gaps and accurate indivisible warnings.
- [x] Synchronize README, coverage, architecture, user guide, and design decisions;
  record the detailed fixture/bug/audit report without private SQL or domains.
- [x] Build and verify the optimized 0.3.0 Windows executable.

## Independent review combination regressions

- [x] Reproduce all seven reported issues with invented fixtures.
- [x] Add an atomic multiline-literal regression for the duplicated body renderer.
- [x] Rebind normalized routine header locations and unify body assembly.
- [x] Bind VALUES relations by AST provenance and accept optional transition AS.
- [x] Restore procedural INTO through mapped boundaries; preserve comments and child diagnostics.
- [x] Route routine header expansion through the shared layout policy.
- [x] Run full gates and repeat private-copy audits; update the PR and installed binary.

### SQL routine ownership and assembly review batch

- Header layout binds original parser locations before normalization; the complete
  laid-out declaration is reparsed before casing uses new option locations.
- Atomic and dollar bodies share width adjustment, statement/gap assembly,
  trailing-inline-comment ownership, and token-aware indentation.
- The atomic literal and header/comment regressions are green. Existing SQL and
  external routine targets pass; five other review regressions remain pending.
- Header/list/literal expansion uses LayoutGroup::decide. No parser, dependency,
  fallback, or safety exemption was added.

### VALUES/trigger/procedural ownership review batch

- [x] Bind derived VALUES from AST first-row anchors with unique ownership and
  capability verification; keep unreviewed neighboring syntax unsupported.
- [x] Bind optional transition AS without altering the authored spelling.
- [x] Remove stale INTO ordinal metadata; retain exact alias edit ranges and map
  the insertion boundary before canonical SQL token binding.
- [x] Keep the canonical target-list planner, line-comment terminators, authored
  comma groups and blank boundaries; include STRICT prefix width in budgets.
- [x] Return child diagnostic identity with leaf coordinates restored through
  the removed INTO span; test default/strict and Unicode/CRLF frames.
- [x] Pass all 469 tests across 58 targets and all five required engineering gates.
- [x] Verify fresh private copies: zero unsupported/skipped/errors, clean check,
  byte-identical repeat fmt, 873 preserved header gaps and eight correctly located
  permitted indivisible-width warnings.
- [x] Rebuild/install 0.3.0 on PATH with a matching hash and update PR #49.
- [x] Self-review semantic preservation, module/ownership boundaries, idempotence,
  comments/groups, diagnostic frames, atomicity, dependencies and dead code.
  No parser/fallback/dependency or safety exemption was added.

JSON pair batch verification: all 482 tests across 59 targets pass, including
13 new pair fixtures and SQL/Go/Rust parity. Formatting, locked Clippy, Rustdoc
and diff checks pass. Fresh private copies have no unsupported/skipped/errors,
pass check and repeated fmt byte identity, retain all 873 header gaps and eight
correctly located permitted width warnings. The optimized 0.3.0 is on PATH with
a matching release hash and a paired-layout CLI smoke test; PR #49 is updated.
Self-review covered semantic preservation, typed ownership/module boundaries,
idempotence, comments/authored groups, diagnostics, atomicity, dependencies and
dead code. No dependencies or safety exemptions were added.

## Second independent review regressions

- [x] Reproduce multiline unsupported procedural INTO diagnostic loss and JSON
  aggregate ORDER BY comment-continuation indentation with red fixtures.
- [x] Carry unsupported/skipped procedural leaves as protected source spans;
  retain internal bytes, authored line prefixes and attached comments, and
  exclude protected spans from style diagnostics.
- [x] Set contextual indentation across the complete aggregate ORDER BY owner
  before shared compact/expanded list planning.
- [x] Pass all 484 tests across 59 targets and all five engineering gates;
  private copies pass fmt/check and byte-identical repeat formatting with zero
  unsupported/skipped/errors.
- [x] Review semantics, typed source protection, ownership/module boundaries,
  idempotence, comment attachment/groups, diagnostic ranges, strict atomicity,
  dependencies and dead code. No dependency or safety exemption was added.
- [x] Update PR #49 and install the fresh optimized 0.3.0 binary on PATH,
  verifying PATH resolution and the matching release hash.

## Protected procedural leaf width validation

- [x] Add a red over-width unsupported-leaf fixture at 80/default 160 columns,
  covering strict policy, CRLF, preceding SQL and supported sibling controls.
- [x] Retain rendered protected output ranges, shift them through header layout
  and document assembly, and reuse existing width validation exclusions.
- [x] Run full gates and private-copy audits; self-review source protection,
  diagnostic provenance, supported width enforcement and strict atomicity.
- [x] Update PR #49 and install the fresh optimized 0.3.0 binary on PATH.

Width follow-up verification: 485 tests across 59 targets pass, with one existing
ignored test. All five required gates pass. Fresh private copies pass fmt/check
and byte-identical repeat formatting with zero unsupported/skipped/errors.
The PATH executable matches the optimized release hash. Self-review confirmed
leaf-only exclusions, source/output coordinate frames, supported width checks,
parse/equivalence/idempotence gates, strict atomicity, comments/groups, module
boundaries and unchanged dependencies. No dead code or fallback was introduced.

## Routine/result maintainability follow-up

- [x] Replace diagnostic-string-based protection with exhaustive typed leaf
  outcomes derived from canonical protected-source metadata.
- [x] Move shared declaration ownership, option/location helpers and outer
  normalization into routine_header; use one AST-backed ownership constructor.
- [x] Move the private formatting result into a shared result module; keep
  canonical metadata through existing safety gates and the public API unchanged.
- [x] Remove duplicate ownership construction, the redundant language-location
  helper and unused imports; pass focused routine and review regression targets.
- [x] Run full gates and private-copy audits; complete architecture self-review.
- [x] Prepare the coherent commit, rebuild/install 0.3.0 and rewrite PR #49 under
  features, fixes and chores around the complete final implementation.

Maintainability verification: all 485 tests across 59 targets and five engineering
gates pass. Fresh private copies pass fmt/check and byte-identical repeat fmt;
their outputs also match the previous validated build byte-for-byte, with zero
unsupported/skipped/errors. The PATH binary matches the optimized release hash.
Self-review checked typed outcomes, canonical metadata retention, declaration
source frames, source/output ranges, comments/groups, safety/idempotence and
strict atomicity. Public behavior, dependency surface and reviewed syntax remain
unchanged. Existing fixtures validate behavior preservation for this refactor.

## Nested relation indentation regression

- [x] Reproduce wrapped JOIN indentation escaping its expanded query owner with
  invented scalar/view/LATERAL fixtures, without private SQL or domains.
- [x] Add red neighboring cases for comment termination and comma-list wrappers;
  cover nested wrapper levels using exact output, equivalence and idempotence.
- [x] Derive relation indentation from the contextual query clause and retain
  relative typed JOIN/wrapper depths; indent direct wrapper tokens only.
- [x] Pass all 487 tests across 60 targets and all five engineering gates;
  audit current/original private copies with zero unsupported/skipped/errors,
  clean check and byte-identical repeated formatting.
- [x] Review typed relation ownership, contextual/relative indentation, comments,
  nested query/expression boundaries, semantics, idempotence, diagnostics, atomic
  rewriting, dependencies and dead code. No parser or dependency was added.
- [x] Prepare the coherent batch and follow-up PR; install the fresh build on
  PATH with a matching optimized release hash.

0.3.1 version batch: application and lockfile versions are bumped together;
the optimized PATH executable reports 0.3.1 and matches the build hash. All 487
tests and required engineering gates pass. PR #50 includes the version bump;
the published 0.3.0 release is unchanged.

## Temporal type suffix casing

- [x] Reproduce uppercase WITH inside a lowercase temporal type with a red
  declaration/cast fixture; cover precision, SQL/PL routines and comments.
- [x] Recognize the bounded time-zone suffix in the existing contextual
  type-word classifier; retain CTE WITH and AT TIME ZONE keyword casing.
- [x] Pass focused casing/lexical tests and preserve NOW() whitelist behavior.
- [x] Pass all 490 tests across 61 targets and five engineering gates; private
  copy fmt/check and byte-identical repeat audit have no unsupported/skipped/errors.
- [x] Review bounded contextual casing, quoted/protected names, grammar/type
  distinctions, comments, semantics, idempotence, diagnostics, atomicity,
  module boundaries and unchanged dependencies; update PR #50.
- [x] Rebuild/install optimized 0.3.1 on PATH and verify version, hash and
  installed CLI casing smoke test. Correct older goldens to core section 7.

## Nested JOIN predicate indentation

- [x] Add a failing synthetic regression for complete Boolean wrapper chains.
- [x] Bound JOIN predicates within their typed relation owner and expand the
  enclosing Boolean wrappers through the existing planner.
- [x] Cover scalar subqueries, NOT MATERIALIZED CTEs and INSERT sources.
- [x] Pass 491 tests across 62 targets and all engineering gates; private-copy
  fmt/check/repeat passes with no unsupported/skipped/errors. Install optimized
  0.3.1 on PATH and verify its hash and installed CLI behavior.
- [x] Review semantics, ownership, comments, groups, diagnostics, idempotence,
  atomicity, dependencies and dead code; commit and update PR #50.

## Scalar-query comparison wrapper follow-up

- [x] Extend the red JOIN/CTE/INSERT fixture to require visible comparison
  nesting around its expanded scalar query; add comment and compact-sibling checks.
- [x] Reuse the existing Boolean planner's expanded-query signal to expand the
  containing comparison wrapper, preserving syntax and comment attachment.
- [x] Pass 492 tests across 62 targets, formatting, Clippy, Rustdoc and diff
  hygiene; private-copy fmt/check/repeat passes without unsupported/skipped/errors.
- [x] Install optimized 0.3.1 on PATH with matching hash; review ownership,
  comments, compact siblings, semantics, idempotence, diagnostics, atomicity,
  dependencies and dead code; scope review, batch commit and PR update.

## Contextual nested WHERE indentation

- [x] Reproduce the extra predicate level with synthetic sibling EXISTS
  subqueries in a CTE and SQL-standard routine body.
- [x] Carry typed predicate introducers into Boolean ranges and derive their
  final indentation from the displayed clause owner.
- [x] Pass 493 tests across 62 targets and all engineering checks; private-copy
  fmt/check/repeat passes without unsupported/skipped/errors. Verify the reported
  WHERE/condition indentation is 28/32 spaces and install optimized 0.3.1 on PATH.
- [x] Review typed ownership, semantic/comment preservation, authored groups,
  nested query shifts, idempotence, diagnostics, atomicity, dependencies and dead
  code; scope review, batch commit and PR update.

## Configurable predicate-group opener preference

- [x] Add a red synthetic matrix across SELECT/DML/conflict/index predicate owners.
- [x] Join only the complete outer group's opener through the shared Boolean
  planner; preserve comment/blank boundaries and soft-width header limits.
- [x] Default-enable `inline_predicate_group_opener` in shared FormatOptions and
  strict layout config; cover disabling, round-trip and CLI stdin behavior.
- [x] Record the authored-break exception in the core/design and synchronize
  user guide, README config and fixture-backed coverage.
- [x] Pass 498 tests across 63 targets and all engineering checks; private-copy
  fmt/check/repeat passes in both modes without unsupported/skipped/errors.
- [x] Install optimized 0.4.0 on PATH with matching hash; reuse signed indentation
  rebasing for nested queries and remove the unused positive-only helper.
- [x] Review typed ownership, configured/disabled behavior, comments, authored
  groups, widths, semantics, idempotence, diagnostics, atomicity, dependencies
  and dead code; scope review, batch commit and PR update.

0.4.0 release-preparation batch: the application and lockfile versions are bumped
together for the configurable predicate-group layout feature. PR #50 is described
under Features, Fixes and Chores; published releases remain unchanged.

## Traversal architecture review and backend baseline

- [x] Trace independent AST walks, text source frames, token depth and layout
  indentation/width consumers; record the staged review and acceptance criteria.
- [x] Review pg_query 6.2.1 schema/NodeRef differences and pin the backend.
- [x] Observe the parser-version guard failing before review and a red fixture
  for new PostgreSQL 17.7 source metadata; share SQL/procedural location stripping.
- [x] Pass all 499 tests across 64 targets and full backend-upgrade gates on
  Rust 1.88; review source metadata, unsupported boundaries, protected tokens,
  semantics, idempotence, diagnostics, atomicity and unchanged dependency surface.
- [x] Commit the reviewed backend baseline before traversal implementation.
- [x] Complete canonical AST traversal, source-index and owner-geometry batches
  before implementing the separate JOIN-width behavior change.

## Canonical complete AST traversal

- [x] Observe red cases for aliases in ARRAY and unsupported aggregate FILTER
  children before replacing traversal.
- [x] Generate one complete child table from the pinned protobuf API; expose
  deterministic borrowed DFS with exact parents/depths and an explicit stack.
- [x] Route validation, query/function/array collection, type aliases and source
  anchors through it; remove incomplete convenience walks and datatype adapters.
- [x] Cover traversal order, expression/statement child families, parsed nesting
  and a 512-level synthetic tree; retain backend decoding limits.
- [x] Pass 505 tests across 65 targets and all engineering checks; verify exact
  schema regeneration and preserve required upstream attribution/license.
- [x] Review capability boundaries, alias uniqueness, VALUES provenance,
  comments/protected tokens, semantics, idempotence, diagnostics, atomicity,
  dependencies and dead code; commit before source-coordinate work.

## Shared immutable text coordinates

- [x] Observe the red LF/CRLF width-boundary case before migrating consumers.
- [x] Introduce SourceIndex for physical lines, Unicode columns, byte ranges and
  content widths; move SourceRange out of the facade while preserving exports.
- [x] Migrate CLI diagnostics, directive spans, warning ranges, protected token
  line ordinals, document/COPY offsets and width validation to the shared index.
- [x] Verify UTF-8 offsets, CRLF/blank/EOF ranges, distinct input/output frames,
  routine warning mapping, strict mode, protected leaves and repeated fmt/check.
- [x] Pass 509 tests across 65 targets and all engineering gates; review source
  frames, semantic/protected-token preservation, idempotence, diagnostics,
  atomicity, dependencies and dead helpers before committing this batch.


## Shared layout geometry and architecture review

- [x] Reproduce lost negative fallback offsets with an outward/inward rebase test.
- [x] Extract one layout plan/width module; use ordered planned-line lookups and
  one owner-prefix measurement for predicate openers and CASE results.
- [x] Keep signed fallback offsets through nested rebasing; verify direct versus
  composed movement, unchanged siblings and displayed-prefix widths.
- [x] Index parenthesis ancestors once and reuse them for query ownership and
  predicate nesting; verify siblings, closing tokens and array nesting.
- [x] Pass 513 tests across 65 targets (one ignored), all engineering gates and
  schema reproduction on Rust 1.88; audit both private copies in both modes with
  fmt/check and byte-identical repeats, preserving original hashes.
- [x] Rebuild/install matching 0.4.0 PATH binary and synchronize PR documentation.
- [x] Review semantic/protected-token preservation, architecture boundaries,
  idempotence, authored groups, diagnostics, atomicity, dependency necessity and
  obsolete helpers; commit the completed foundation batch.
- [x] Implement the separate JOIN ON full-prefix expansion regression afterward.


## Complete JOIN ON width decision

- [x] Reproduce the compact 130-character JOIN line whose predicate alone fits
  soft width; expand only after actual owner geometry is available.
- [x] Reuse typed JOIN ownership, shared prefix measurement and group policy;
  preserve root authored connector groups and blank-line boundaries in wrappers.
- [x] Cover inclusive soft width across six query/DML/routine contexts with both
  opener settings; verify comments, groups, equivalence and repeated fmt/check.
- [x] Complete full gates, private-copy audit, commit, PR and PATH refresh.

## Unreserved keyword casing and syntax error diagnostic coordinates

- [x] Reproduce casing defect for unreserved keywords (`type`, `data`) in column, expression, and DML positions.
- [x] Scope `Token::DataP` and `Token::TypeP` contextually to DDL/grammar constructs (`WITH [NO] DATA`, `SET DATA TYPE`, `CREATE/ALTER/DROP TYPE`, `OF TYPE`) so bare column and table names preserve authored casing.
- [x] Extract syntax error token location (`parse_failure_source_range`) using safe Rust tokenizer matching and prefix disambiguation without `unsafe` FFI bindings.
- [x] Clean syntax parse failure message by removing redundant prefix and report precise line, column, and token byte range in `syntax.parse_failure` diagnostics.
- [x] Route SQL document formatting failure diagnostics through directives and CLI without crashing or bailing early, preserving broken files unchanged.
- [x] Add comprehensive tests in `tests/alias_casing.rs`, `tests/spec_v1_diagnostics.rs`, and `tests/cli_diagnostic_locations.rs`.
- [x] Pass all tool verification gates (`cargo fmt`, `cargo clippy`, `cargo test`, `cargo doc`, `git diff --check`).

## Unreserved keyword AST ownership, PL/pgSQL variable protection, and ASSERT formatting (0.4.2)

- [x] Reproduce casing defect for all PostgreSQL unreserved keywords (`cycle`, `depth`, `breadth`, `admin`, `share`, `policy`, `comment`, `options`, `start`, etc.) used as column names, DML targets, and in expressions without `AS`.
- [x] Bind AST identifiers from `ColumnRef`, `RangeVar`, `ResTarget`, and `ColumnDef` into layout IR as `TokenRole::Identifier`, preventing spurious keyword uppercase while retaining grammar keyword precedence (e.g. `EXCLUDED` in `ON CONFLICT`).
- [x] In PL/pgSQL, protect declared variables and parameters by collecting datums and `DECLARE` blocks into `variables`, tagging them as `TokenRole::Identifier` and skipping them in `uppercase_procedural_words`, avoiding false uppercase and false `SemanticMismatch`.
- [x] Ensure `ASSERT (condition) [, message];` preserves separating space before `(` and formats condition and message expressions with full SQL expression layout (including subqueries).
- [x] Clean stale dev profile build artifacts freeing >10GB disk space.
- [x] Bump version to 0.4.2 and pass all validation gates (`cargo fmt`, `cargo clippy`, `cargo test`, `cargo doc`, `git diff --check`).

## Host-language embedded SQL error isolation (0.5.0)

- [x] Reproduce Go and Rust whole-file extraction abort when explicit embedded SQL (`// semblock:sql`, `// language=SQL`, SQL macros) contains a syntax error.
- [x] Isolate syntax/scan/parse errors in `src/host/go.rs` and `src/host/rust.rs`, emitting compiler-style `syntax.parse_failure` diagnostics (`Severity::Error`) with exact host-language coordinates while keeping the malformed expression byte-for-byte untouched.
- [x] Protect files from partial disk modifications under whole-project preflight safety while emitting compiler-style diagnostics to stderr with exit code 3.
- [x] Add comprehensive tests in `tests/host_error_isolation.rs` and update existing host test expectations.
- [x] Bump package version to `0.5.0` in `Cargo.toml` and `Cargo.lock`.
- [x] Pass all verification gates (`cargo fmt`, `cargo clippy`, `cargo test`, `cargo doc`, `git diff --check`).

## Migration routine utilities and list/header regressions

- [x] Reproduce routine DROP and top-level ROLLBACK gaps with invented SQL.
- [x] Reproduce FOR-query comment indentation growth and over-width IN lists
  with separate synthetic regression cases; copy no private migration SQL.
- [x] Validate routine argument shapes and unchained rollback explicitly;
  preserve adjacent unreviewed forms and strict document atomicity.
- [x] Bind AST IN-list locations/counts and reuse list planning/parent rebasing.
- [x] Route FOR query headers through canonical SQL before comment extraction.
- [x] Verify all four private migration copies with strict fmt/check.
- [x] Pass full gates and review semantic preservation, idempotence, comments,
  authored groups, diagnostics, atomicity, dependencies and dead code.
- [x] Commit the completed formatter batch before the minor-version batch.
- [x] Bump to 0.7.0, install the optimized PATH binary, verify its hash/version,
  and open an English PR.

Formatter batch verification: all 541 tests pass (one existing opt-in SQLx
compilation test is ignored); rustfmt, locked Clippy, Rustdoc and diff checks
pass. Self-review covered semantic/protected-token preservation, typed ownership,
module boundaries, idempotence, comments/authored groups, diagnostics, atomicity,
dependency necessity and dead code. No dependency or safety exemption was added.

Release verification: optimized 0.7.0 is installed on PATH with a matching
SHA-256. Fresh copies of the four reported migrations pass strict fmt/check
and byte-identical repeated formatting; original migration hashes are unchanged.

English PR: [#55](https://github.com/codercms/semantic-block-sql/pull/55).

## Deploy corpus safety corrections

- [x] Add independent synthetic red cases for alias ownership, arbitrary COPY
  payloads, partial-index idempotence and distinctness-comparison width.
- [x] Cover same-spelled aliases in SELECT/CTE/DML/atomic routines; preserve the
  identifier safety gate and DML target ownership.
- [x] Run all normalization/diagnostics inside trusted SQL regions around COPY;
  test multiple payloads, comments/quotes, CRLF, aliases and warning coordinates.
- [x] Cover partial-index groups/comments/options and comparison expression owners.
- [x] Verify four formerly failing private migration copies now pass strict fmt.
- [x] Complete full engineering gates and self-review; commit before DDL expansion.
- [x] Add fixture-backed LOCK/RENAME/type-change and procedural DDL support.
- [x] Audit all 20 deploy migrations with strict fmt/check/repeat, preserving originals.

Safety batch: 550 tests pass (one existing opt-in ignored). All five gates pass.
Self-review confirms canonical AST/protected-token checks remain enabled, COPY
data stay outside scanning, source/output coordinates compose correctly, strict
failures retain the document, and no dependencies or dead helpers were added.

DDL batch: 560 tests pass (one existing opt-in ignored), including the separate
AST/token lock disagreement test. All five gates pass. Self-review covers
semantic preservation, typed ownership, comments/groups, idempotence, strict
atomicity, diagnostics and dependency/dead-code boundaries. Fresh strict corpus
audit now passes 18/20 files; both remaining files expose a separate over-width
EXISTS condition in procedural headers after DDL capability validation succeeds.
Original hashes remain unchanged. Finish that layout correction in the next batch.

## Procedural condition layout follow-up

- [x] Reproduce long EXISTS headers independently of private application SQL.
- [x] Reuse canonical expression layout for IF/ELSIF/WHILE and reserve suffix width.
- [x] Cover nested Boolean widths, comments before THEN, comments/literals inside
  queries, authored groups, CRLF and repeat formatting with synthetic cases.
- [x] Preserve unreviewed condition expressions with unsupported diagnostics.
- [x] Complete engineering gates and commit this coherent behavior batch.
- [x] Bump the minor version, install and audit the optimized PATH binary,
  update the English PR, and prune obsolete Rust debug artifacts.

Condition batch: all 566 tests pass (one existing opt-in ignored); rustfmt,
locked Clippy with warnings denied, Rustdoc and diff checks pass. Self-review
covers semantics/protected tokens, AST ownership and module boundaries,
idempotence, comment/group attachment, unsupported diagnostics, strict
atomicity and dead code. Both remaining private migration copies now pass
strict fmt/check; the final release audit will recheck the complete corpus.

Optimized 0.7.0 is installed at `C:\Users\coder\bin\semblock.exe`; its SHA-256
matches the rebuilt release artifact:
`605DBCB7CE27E974C65A73970858B9FA681D68204517F3A7E76DABC608EE5DC4`.
All 20 deploy files and all four initially reported watch-notification files
pass strict fmt/check and byte-identical repeated formatting with the same formatter implementation.
Original file hashes are unchanged. Application SQL remains outside the tests.

Release gates: 566 tests pass, one existing opt-in SQLx compilation test is
ignored. Rustfmt, locked Clippy, Rustdoc and diff checks pass for 0.7.0.
Debug cleanup removed 632 obsolete files and 361 older incremental directories,
freeing 14.57 GiB while retaining current Cargo artifacts, dependency caches,
and recent incremental state. All test targets remain buildable in 3.37 seconds;
the 15 focused DDL/condition tests pass after cleanup.
English PR #55 contains the completed migration fixes and 0.7.0 release.

Version correction: this single PR releases 0.7.0 from main 0.6.0. The extra
minor bump was removed; formatter source and synthetic tests are unchanged.

## CREATE/ALTER TABLE ownership audit

- [x] Reproduce action IF EXISTS leakage with independent synthetic SQL.
- [x] Audit reviewed CREATE/ALTER TABLE families and related expressions beyond
  the initially reported DROP COLUMN case.
- [x] Bind table/parent/type names through shared qualified-name ownership and
  remove ALTER's incomplete action-keyword scan.
- [x] Protect column/constraint targets and constraint key/name spelling;
  separate ALTER CONSTRAINT properties from ADD foreign-key clauses.
- [x] Cover partition-column options and comments between multiword clauses.
- [x] Add golden, matrix, width, CRLF, unsupported-neighbor and conflicting-AST
  tests; preserve parse/equivalence/protected-token/idempotence safety gates.
- [x] Compare lowercase/uppercase keyword variants, introduce AST-proven grammar
  roles, preserve role/trigger/index names and quoted storage modes, and cover
  exclusion lists/access methods plus NOT LIKE expression casing.
- [x] Complete full engineering gates and self-review, then commit the batch.

README/user-guide review: no CLI, configuration, discovery or safety-policy
change. Detailed syntax coverage and ownership corrections are documented above.

Verification: 585 tests pass; one existing opt-in SQLx compilation test remains
ignored. Rustfmt, locked Clippy with warnings denied, Rustdoc and diff checks pass.
Strict CLI stdin fmt/check/repeat also passes for the synthetic multi-DROP case.
Self-review covers semantic/protected-token preservation, typed ownership,
idempotence, comments/groups, strict atomicity, diagnostics, module boundaries,
dependencies and dead code. Temporary AST-probe sources/binaries were removed;
no dependency or parser/safety fallback was introduced. Version and installed
release remain unchanged pending separate release work.

## 0.7.1 patch release preparation

- [x] Bump the package and lockfile once, from 0.7.0 to 0.7.1.
- [x] Fetch the pinned SQLx fixture dependencies and run its opt-in integration
  test: actual macros compile offline before and after formatting; goldens,
  clean check and repeated formatting pass.
- [x] Repeat engineering gates for 0.7.1: 585 regular tests pass; the normally
  ignored SQLx test passes separately (586 tests exercised in total). Rustfmt,
  locked Clippy with warnings denied, Rustdoc and diff checks pass.
- [x] Build the optimized 0.7.1 executable and verify its reported version.
- [x] Structure the English PR description as feat / fix / chores.

No formatter implementation or dependency changes are included in this release
preparation batch. Merge and PATH installation follow the new commit's CI.

## 0.7.2 relation alias column wrapping

- [x] Bind reviewed relation alias column lists to the shared list planner.
- [x] Include the FROM or JOIN prefix when measuring the alias column list.
- [x] Cover width-driven wrapping with synthetic SQL and verify semantic
  equivalence, repeat formatting, and clean check with focused tests.
- [x] Use verified RowExpr boundaries to wrap long implicit tuples and ROW
  constructors in SELECT and predicates, including equality, distinctness and IN.
- [x] Measure alias columns after an expanded VALUES wrapper from its closing
  parenthesis, preserving the existing compact alias regression fixture.
- [x] Rebase expanded CASE results below their branch and verify THEN and ELSE with synthetic goldens.
- [x] Indent SQL-standard atomic bodies relative to BEGIN and align END,
  with a synthetic multi-statement regression fixture.
- [ ] Run the full required suite in CI.

- [x] Share the expanded column-list VALUES boundary across INSERT and MERGE,
  preserve comment and blank boundaries, and bump the pending release to 0.8.0.

- [x] Share VALUES boundary planning and verify paired INSERT/UPDATE and MERGE layouts.

## SQL input extensions

- [x] Report located Go input and rewrite parse errors with a synthetic regression.
- [x] Reuse host syntax diagnostics for Rust and verify the CLI error output.
- [x] Add opt-in colon bindings in reviewed expression positions, document
  their configuration, and cover native syntax, COPY, and Go controls.
- [x] Preserve pgx placeholder adjacency and spelling with a separate opt-in,
  while retaining PostgreSQL operator parsing.
- [x] Verify the bounded psql meta-command mode and document its coverage.
- [x] Cover standalone variable and conditional commands, including nested
  branches and located diagnostics for malformed blocks.
- [x] Preserve standalone gset as the terminator of one pending SELECT,
  including its optional plain prefix and a following conditional block.
- [x] Preserve standalone getenv and quit lines in opt-in psql scripts.
- [x] Report changed dollar-quoted routine bodies as concise layout diagnostics.
- [x] Bind MERGE branch boundaries outside nested CASE and preserve action comments.
- [x] Support plain ADD TABLE and DROP TABLE lists in ALTER PUBLICATION.
- [x] Let strict Go and Rust formatting apply fixable changes while preserving
  the whole file on unfixable errors.
- [x] Select the SQLx Go parity fixture explicitly and bump to 0.9.0.
- [ ] Run full CI for the 0.9.0 commit and prepare the minor release.

- [x] Reuse materialized-view query layout for plain CREATE TABLE AS SELECT, including recursive CTEs.

- [x] Break overlong SELECT arithmetic at owned additive boundaries; verify both corpus skips.
