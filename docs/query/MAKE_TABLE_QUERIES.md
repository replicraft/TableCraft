# SELECT INTO staging and reviewed native publication

The [joined SQL checkpoint](../../tests/results/queries/joined-sql-binary-add-workflows-2026-11-24.json)
records actual native/Runtime/headless Desktop workflows, independent complete-file
oracles and feature checks; native Windows/Access parity remains unqualified.

`tablecraft-query::plan_make_table` stages a local make-table query as complete
stored scalar rows and query declarations. It does not create a native table,
open a destination database, issue a save capability or enable DDL in SQL View.
Native publication must use the actual reviewed creation owner and independently
recheck the source, destination namespace and physical declarations.

Microsoft's [Access SELECT INTO contract](https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/select-into-statement-microsoft-access-sql)
creates a new table from a retrieval over tables or a query. An existing target
name is an error. Fields inherit source data type and field size; other source
field/table properties do not transfer. Primary keys and indexes are not invented.
External destination IN syntax exists, but requires a separate host authorization
and publication contract and is refused by this staging profile.

## Ownership and execution

The planner consumes the original owned `Query`. It moves its SELECT, parameters,
source references, predicates and ordering into an ordinary retrieval without
cloning the AST. The returned `MakeTablePlan::retrieval()` retains that context for
an eventual physical-shape resolver. The plan owns one complete result; `into_rows`
moves its payloads after the publisher has resolved its own declarations.

Destination `Source::columns` and `Source::query` metadata are checked before user
record scans. Only UnknownName/absent query metadata permit staging; other source
errors propagate. A named-query collision does not execute the stored definition.
The host must still revalidate its complete native namespace before publication.

Retrieval uses the same staged schema discovery and captured scalar/Variant,
parameter, numeric/date, collation and execution-provider rules as existing query
execution. It shares the caller's cumulative budget through binding, discovery,
execution, scalar publication and declaration validation. Allocated vectors grow
fallibly; work and cancellation checks continue through output validation. There
is no additional make-table row or byte quota.

## Query declarations are not native fields

`MakeTableColumn` retains the output name, exact established `TypeDescriptor` and
query-output nullability. Empty results retain their known schema; all-NULL values
with a known source descriptor do not trigger row-based type inference. Selected
arithmetic profiles retain their own output descriptors.

`output_nullable` describes the retrieval, not a destination Required property.
No source default, primary key, generated-value setting, index or validation rule
is copied. Actual selected NULLs remain NULL; duplicate source IDs are not
regenerated or made unique. Expression-only states cannot silently become stored
NULL or another scalar.

TypeDescriptor Text lengths use the query model's Unicode-scalar units. They do
not establish native UTF-16 field width, Short Text versus Memo storage, Binary
field size or other unrepresented native declarations. The publisher must resolve
those facts from actual source metadata and the retained retrieval context rather
than treating query descriptors as ready-made native CREATE COLUMN instructions.

NULL-only and Dynamic outputs have no established scalar destination type and
are refused, including when returned rows happen to share one carrier. Whole
lists/recordsets have no ordinary scalar destination declaration. Duplicate output
names are refused under the query profile's ASCII-insensitive comparison; no
unverified native locale-name policy is inferred. Output declaration validation
follows complete retrieval/discovery, so these refusals can follow source reads.
Eager expression or source errors remain errors even when TOP/filtering would
otherwise omit a row. No partial make-table plan is returned.

## Restricted native preparation and atomic adapter save

The Access adapter now has a direct local scalar-projection preparation over one
immutable original image, including qualified direct-local joins and products. It resolves native UTF-16 Short Text widths
and Decimal precision/scale from the actual source fields, then runs the moved
retrieval against a reader constructed over that same image. It retains the
complete typed rows and an explicit unadorned manual declaration; no Required,
default, primary/index or generated property is inherited. Current preparation
admits explicit field projections and aliases from direct local relation
occurrences, with WHERE, DISTINCT, qualified DISTINCTROW and TOP/PERCENT, including ordered boundary
ties and percentage rounding, plus direct source-field ordering. The original
retrieval is evaluated completely before native construction; TOP or an eager
false predicate cannot hide an expression error.

Explicitly named, source-closed computed outputs can use an established fixed
query scalar declaration: Boolean, Byte, Int16/32/64, Single, Double, Currency,
legacy DateTime or GUID. The declaration remains established for empty and
wholly NULL result sets; selected rows never supply a native type or width.
Computed Text/Decimal, Dynamic and NULL-only declarations do not acquire guessed
native sizes. Complete evaluation precedes destination declaration lowering, so
an actual missing function provider or eager evaluation error still propagates.

Bare and table/alias-qualified wildcards expand against those actual native schemas
in written relation/field order. Each expanded query declaration is checked against its exact
native field name/type before borrowing its Text capacity or Decimal parameters.
Mixed wildcard/computed projections retain written output order. A generated
source ID becomes an ordinary manual destination value; no generation, key,
default or other field property is inherited.

Explicit declared-parameter preparation uses
`prepare_parameterized_native_make_table_with_native_comparison` and
`NativeMakeTableOptions`. Inputs are typed stored carriers, including explicit
NULL, rather than SQL expressions or defaults. Missing, unexpected or invalid
bindings refuse. The earlier strict preparation entry points retain their
parameter refusal. Finish and recovery retain only declarations and complete
cells, not a need to evaluate those input providers again.

INNER/LEFT/RIGHT joins, self joins, comma products and unaliased relation groups
use the existing query executor over that same immutable source. Per-occurrence
field lookup retains alias and ambiguity rules without deduplicating self-join
occurrences. GROUP BY, HAVING and aggregate projections use the same complete
query staging. COUNT(*) and COUNT(field) retain their distinct NULL semantics;
aggregate and group-field ordering run through the query owner. Direct grouped
Text and Decimal fields retain their actual native capacity and parameters.
Computed aggregates and declared input projections use established static query
declarations, including empty results and a global empty-source COUNT. No result
row supplies a destination type or width. All aggregate/HAVING work finishes
before publication, including work omitted by TOP.

The [combined checkpoint](../../tests/results/queries/fixed-scalar-and-grouped-workflows-2026-11-12.json)
records grouped declarations, complete raw images and consuming save/reopen
workflows, separately from native Access qualification.

Named/derived/external sources, aliased relation groups, Binary, Long Text and
extended date/time declarations remain refused rather than guessing their
physical shape. Duplicate output names remain errors. Clause preflight recognizes
actual output aliases, implicit field names and metadata-known wildcard outputs;
the query binder retains final namespace/ambiguity authority without substituting
projected expressions. The native-comparison
entry point constructs the database-default and exact field-policy resolver from
that same captured image, using a separate cumulative comparison budget. Unknown
policies never silently become binary comparison.

The same captured source supplies the stored ANSI query mode for LIKE. ANSI-89
and ANSI-92 remain distinct. Strict native-comparison preparation leaves absent
and unknown modes unset. The explicit options entry can select a host default
only for observed absence; Runtime SQL View supplies ANSI-89 there, while Unknown
remains unset. Runtime supplies the same statement clock, random state, error
catalog and Access expression-session context used by retrieval. Inspection and
stale-review checks do not evaluate them. Review materializes their results once;
save and cold recovery reconstruct original cells without consulting providers.

Publication requires the positively qualified retained ACE 16 source with actual
MSysDb metadata, unencoded pages, complete catalog/page ownership and the existing
constraint, dependency and required-program checks. Header recognition or a
successful query preparation alone grants no native save authority. The
[append-table contract](../access/writes/ADD_TABLE_PERSISTENCE.md) retains the
source and allocation boundaries.

The separate native populated append candidate consumes rows without cloning
text/binary payloads, packs them by actual record/page/slot geometry, allocates
owned/candidate DATA maps (including represented bitmap storage), and checks
complete readback plus the protected original byte complement. Independent
whole-image fixtures cover nullable numbers, Boolean value bits, Text/Decimal and
mixed GUID/date/IEEE fixed values across DATA pages and map windows. There is no
separate aggregate row-count quota. Per-record capacity, native page/count/file
geometry and explicit caller budgets still apply.

Preparation remains inert. With journaling enabled, its consuming `finish` invokes
the native populated planner on the same original image and materialized rows.
The offline adapter then requalifies that reviewed plan against its exclusively
held actual source, comparing complete BEFORE and AFTER images before setup.
One V3 journal saves the schema and all rows atomically, including an empty result.
Its distinct `TCPT0001` intent retains the original declarations, cells and source
binding; recovery reconstructs those bytes without rerunning SQL or defaults.
Unknown versions and builds without creation authority do not retry an old action.

Applied receipts report the table addition and inserted rows, with no matched-row
count. Recovery retains its actual outcome without inventing affected-row counts.
The [qualification record](../../tests/results/queries/ace-sql-parameters-and-atomic-make-table-2026-11-11.json)
covers same-file saves, zero rows, stale/cancelled admission and cold reconstruction.

## Runtime review and SQL View

Normal SQL View Run now classifies SELECT INTO as a schema action and sends the
runtime-issued inspection through `ReviewSchemaSql`. Private source identity and
document revision are checked before parsing or native reads. The consuming
`ReviewedTableCreation` owns the selected populated plan, not an empty-table
profile or synthetic Design draft. Review holds no file lease; save requalifies
that complete plan under the exclusive source owner without rerunning SQL.

The review shows the destination, declared field count and selected record count.
No preserves the source and previous results; Yes uses the same retained save
worker, terminal acknowledgment and guarded whole-image reopen as other schema
operations. The SQL tab/draft survives. The host publishes fresh catalog state
without rerunning the action or treating inserted counts as query result rows.
Zero selected records still create the declared empty table atomically.

`CreatedTableReopen::inserted_rows()` distinguishes populated creation, including
zero, from an empty CREATE request. An applied receipt must match that exact
inserted count and table-added schema, with no old-row matched count. Recovery
and confirmation keep their actual count-free receipts. Complete AFTER comparison
remains mandatory before fresh publication.

New Text declarations use the destination's masked ROOT database default, not a
projected field's custom sort policy. Native construction currently admits exact
General Legacy and General 2010 defaults; zero, unknown and other defaults,
including French Legacy, refuse new Text construction. Non-Text construction
does not acquire that restriction. Fresh canonical databases retain their authored
General 2010 default. Two native whole-image checks pass for empty and populated
construction, including a source field whose custom sort differs from the ROOT
default, and for unsupported-default refusal without blocking non-Text creation.
This follows [Jackcess's unspecified textual-column default selection](https://github.com/jahlborn/jackcess/blob/master/src/main/java/com/healthmarketscience/jackcess/impl/TableMutator.java#L98-L102);
it does not claim native Windows/Access qualification for other sort families.

The [four-frame presentation record](../../tests/results/queries/make-table-review-presentation-2026-11-11.json)
records English/German light/dark offscreen review frames and their reference gaps.
The connected workflow checks passed 10 adapter preparation cases, 391 runtime
cases with one ignored, six focused UI cases and 32 selected desktop cases,
plus strict lint across seven affected packages and minimal-feature checks.
After the ROOT-default correction, 21 adapter creation/recovery cases, 34 selected
runtime creation cases and a creation-only engine library check also pass. The
final selected native followup passes 384 cases with five ignored, including
both destination-default checks and old creation/TCPT regressions; the full
runtime rerun passes 391 with one ignored, and the strict followup passes.
These are local checks of the stated source/profile, not complete ACE SQL or
Windows/Access parity. The earlier checkpoint remains immutable historical evidence.

## Selection and context checkpoint — 11 November 2026

The [selection/context record](../../tests/results/queries/native-make-table-selection-context-2026-11-11.json)
retains 15 native preparation/publication tests within the 19-test combined
adapter check, the full 395-pass Runtime run and actual desktop SQL workflows.
It includes filtered TOP ties and empty selections, exact raw AFTER images,
ANSI-89/92 overrides and unknown-mode refusal, eager errors, stale inspection and
a supplied clock that is not reread at save/reopen. These overlapping scopes are
not additive conformance totals. Native Microsoft Access comparisons remain
separate from these local implementation results.

## Release workflow qualification

The [release checkpoint](../../tests/results/queries/ace-sql-release-workflows-2026-11-12.json)
records computed/wildcard declaration and complete-image checks, explicit typed
parameter preparation and the normal prompt → No/Yes → save → acknowledgment →
guarded-reopen workflow. Empty and wholly NULL results retain exact native Text
and Decimal companions. It retains the raw ordinal, diagnostic-order and private
API test repairs rather than presenting failed attempts as passes. The combined
checks are local implementation evidence, not native Microsoft Access parity.
