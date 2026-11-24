# ACE SQL conformance

TableCraft implements substantial Access SQL, but grammar acceptance, executable
semantics, native persistence and SQL View availability are separate capabilities.
This matrix tracks the remaining work toward full ACE 16 compatibility. It is not
a completion percentage or a replacement for feature-specific contracts.

The baseline is the source audit of 11 November 2026. Update a row only when its
implementation and acceptance evidence change. Passing fixture queries does not
establish coverage of other statements, expression states or invocation contexts.

## Invocation context

Access SQL View and ACE through DAO/OLE DB do not accept identical languages.
For example, Microsoft documents `DEFAULT` through OLE DB/ADO and explicitly says
it errors in Access SQL View. The syntax-only parser may represent an engine
construct without granting a GUI execution capability. Provider SQL, stored VBA
and application references likewise require their own supplied capabilities.

The database's ANSI wildcard mode, sort declaration and field comparison policies
must remain independent of UI language, display preferences and file-header
recognition. A database format identifier is not an Access application version.

## Current matrix

“Working profile” means an executable subset exists. “Parsed” means only an owned
syntax representation exists. Neither status establishes unrestricted native
compatibility. The owning documents describe the exact admitted shapes.

| Area | Current implementation | Remaining acceptance |
| --- | --- | --- |
| SELECT and expressions | Working projection, aliases, WHERE, ordering, literals and Access operators. | Complete expression-state, type/category, error and regional behavior under the [scalar contracts](../expressions/EXPRESSIONS.md). |
| Joins and subqueries | Working INNER/LEFT/RIGHT joins, comma products and correlated scalar/EXISTS/IN/quantified subqueries. | Finish documented composition and category restrictions; preserve eager errors and actual outer absence. See [retrieval](QUERY_EXECUTION.md). |
| Grouping and aggregates | GROUP BY/HAVING, standard/statistical aggregates and domain functions have working profiles. | Aggregate return categories, promotion, empty/NULL/Error behavior and downstream operations require complete coverage, not just matching displayed totals. See [reviewed cases](../../tests/reports/queries/READ_QUERY_P0_GAPS.md). |
| DISTINCT, DISTINCTROW and TOP | Working profiles include source identity and ordered boundary ties. | Complete admitted-shape and native edge semantics; source-order TOP results are not a guarantee of one native subset. |
| UNION | UNION/UNION ALL and retained type conversion work. | Complete mixed-family precedence and declared-category behavior, including empty arms. See [UNION types](UNION_TYPES.md). |
| Crosstabs | Qualified TRANSFORM/PIVOT and named dependency discovery work. | Inline TRANSFORM sources and broader native/heading/type combinations remain restricted. See [crosstabs](CROSSTABS.md). |
| Parameters | Declared typed scratch/saved parameters and GUI prompts work. Explicit local [unresolved-name discovery](VALUE_PARAMETERS.md) now supplies implicit VALUE prompts through issued metadata plans. | Native contextual type inference, complete prompt order and broader dependent query/application scopes remain incomplete. |
| LIKE and comparison | SQL View applies an explicit ANSI89 host default only to absent database settings; known ANSI89/92 remain authoritative and Unknown stays unset. Retrieval, discovery, make-table and action criteria share that policy and actual field comparers. Explicit worker numeric/date expression profiles remain independent of display settings. | Full sort-order/LCID families, field-policy precedence and native comparison equivalence remain incomplete. See [pattern matching](../expressions/text/PATTERN_MATCHING.md) and [native query policies](../access/queries/NATIVE_QUERIES.md). |
| Built-ins | The tracker records working implementations for the currently identified query functions. | Complete documented argument, carrier, formatting, calendar, locale and error gaps. `Partial` is not a missing function name; `Full` is not native qualification. See [the tracker](../expressions/ACCESS_BUILTINS.md). |
| Collections | Multivalue members and qualified attachment/history recordsets work. | Broader whole-recordset operations and source/profile combinations require explicit semantics. See [collection queries](collections/MULTIVALUE_QUERIES.md). |
| UPDATE and DELETE | Reviewed native/GUI [local and joined UPDATE](JOINED_ACTION_QUERIES.md) and local/explicit DISTINCTROW joined DELETE admit qualified correlated EXISTS/IN predicates. Joined UPDATE resolves every SET LHS through complete local metadata: unique bare fields are accepted, mixed qualified/bare assignments must select one logical occurrence, and parameters do not substitute for fields. Target selection scans no records and Access separately verifies the physical table. These services and explicit single-target DISTINCTROW joined DELETE retain original target identities and consuming preparation. Joined DELETE deduplicates original handles after all predicate work and uses the existing native save/reopen service. Retained one-column unindexed LONG updates now stage all original rows and save one atomic TCNI25 batch; zero/singleton routes remain separate. The [connected checkpoint](../../tests/results/queries/retained-batch-and-read-workflows-2026-11-12.json) records actual No/Yes/save/reopen, no-op counts and late-row error preservation. Indexed ordinary LONG updates now use TCNI26 for zero, one or multiple original requests after actual CREATE/save/reopen; unindexed TCNI24/17/25 selection stays distinct. The [indexed checkpoint](../../tests/results/queries/retained-indexed-long-workflows-2026-11-12.json) records independent complete-image and headless host acceptance. TCNI27 separately handles one ordinary Currency column with zero or at least two original requests; singleton TCNI19 remains unchanged. Its [checkpoint](../../tests/results/queries/retained-currency-batch-workflows-2026-11-12.json) records full raw images, 16,385 selected native rows, headless SQL Run and a separately invoked large-intent apply/reopen check. TCNI28 adds one descriptor-bearing unindexed Byte/Int16/Int64/Single/Double/legacy DateTime target with zero or multiple original requests; the actual native declaration supplies its kind even for all-NULL/empty selections, while singleton TCNI21 stays separate. | Other typed or multiple-column retained batches, multiple targets, broader nested predicate reads/SET subqueries, new constraints and required programs remain separately qualified. See [mutation functions](MUTATION_SCALAR_FUNCTIONS.md) and [reviewed updates](../access/writes/REVIEWED_UPDATES.md). |
| INSERT | Reviewed VALUES and SELECT append routes work. TCNA11 now consumes retained manual single-LONG indexes after actual CREATE and indexed UPDATE saves, with distinct omission/NULL/value originals and V3 recovery. The [indexed insertion checkpoint](../../tests/results/queries/manual-indexed-insert-workflows-2026-11-12.json) covers normal Run, real row-add omission, compressed companions, self/join/aggregate SELECT and late-error preservation. | Complete source/assignment/default/constraint semantics and native target coverage. See [INSERT SELECT](INSERT_SELECT.md). |
| Make-table | SELECT INTO has [complete typed query staging](MAKE_TABLE_QUERIES.md), including collision checks, empty-result declarations and original source context. Qualified direct-local native preparation retains WHERE, DISTINCT/DISTINCTROW and TOP/PERCENT with native comparison/LIKE policies and supplied expression context. Fixed computed outputs, native wildcard expansion, explicit declared inputs and direct-local joined/self-joined/product GROUP BY/HAVING/aggregate staging feed that same atomic native preparation. Group fields retain real native Text/Decimal declarations; computed aggregate categories come from static query types rather than result-row inference. Runtime review and normal SQL View Run save schema plus complete rows through one original-intent V3 journal and guarded reopen. | Named/derived/external sources and aliased relation groups, computed Text/Decimal physical declarations and broader native types remain unsupported by publication. The [release checkpoint](../../tests/results/queries/ace-sql-release-workflows-2026-11-12.json) covers actual parameter prompts and wildcard publication. New Text uses qualified destination ROOT General Legacy/2010 defaults; other defaults refuse Text construction. Full ACE SQL/source coverage remains incomplete. |
| SQL DDL | Issued [runtime schema reviews](../application/RUNTIME.md#reviewed-sql-schema-statements) route qualified CREATE TABLE, DROP TABLE, ALTER TABLE DROP COLUMN, qualified unadorned scalar ADD COLUMN, distinct explicit-byte Binary TCAC15 ADD and one-field ordinary nonunique numeric CREATE INDEX, separately qualified manual-LONG UNIQUE creation/drop and qualified ordinary LONG DROP INDEX through existing native planning/save services. The [UNIQUE/context checkpoint](../../tests/results/queries/unique-like-context-workflows-2026-11-12.json) records native original/recovery, actual host save/reopen and explicit expression-context qualification without broadening other constrained keys. The [scalar ADD original checkpoint](../../tests/results/queries/unadorned-scalar-add-originals-2026-11-11.json) retains native declaration parameters, full-source binding and recovery evidence; application acceptance is checked separately. | [GUI SQL Run](../ui/SQL_WORKSPACE.md#reviewed-schema-sql) now confirms these qualified operations and publishes only their actual guarded AFTER reopen; destructive targets must have closed tabs. The [numeric index checkpoint](../../tests/results/indexes/numeric-index-workflows-2026-11-12.json) covers native originals/recovery and normal headless GUI Run for the qualified numeric categories. General ALTER/type/property changes, broader typed UNIQUE and PRIMARY/foreign/compound index creation, saved-definition DDL and broader source/declaration coverage remain unfinished. See [parser scope](SQL_PARSER.md). |
| DDL grammar details | CHECK expressions, DEFAULT annotations and ALTER COLUMN nullability/default/inline constraints now parse into owned fields, alongside primary/unique/not-null/foreign-key declarations. Same-limit normalization covers deep CHECK/default expressions, including nested retrievals and precedence. | Provider expression validity, native constraint enforcement and GUI execution remain separate. Parser tests do not qualify any native mutation. |
| OWNERACCESS | The clause is parsed. | Retrieval binding refuses it. Implement the actual applicable security policy rather than ignoring the clause. |
| Saved definitions | Qualified native retrieval, restricted saved SELECT expression edits and distinct [constant/local-field query creation services](../access/queries/NATIVE_QUERY_CREATION.md) with distinct recovery and guarded reopen work. | GUI Save/Save As, genuine saved Design and exact scratch/Design close ownership connect to the bounded creation service. Protected local tables and independently initialized missing system storage have explicit native/host effects; the [GUI lifecycle record](../../tests/results/queries/querydef-gui-lifecycle-2026-11-13.json) keeps current UI/Desktop and reused earlier owner scopes separate. The [local SELECT checkpoint](../../tests/results/queries/querydef-local-select-workflows-2026-11-14.json) separately qualifies actual SQL/QBE save/reopen/Run and stored-copy workflows within the one-local-table field/wildcard profile. The [MCP creation consumer](../interfaces/MCP.md#querydef-creation-and-stored-copies) now uses the same Runtime route with separate permission/custody/reopen qualification. Qualified same-ID SELECT/UPDATE model replacement now passes the [23 November checkpoint](../../tests/results/queries/query-definition-save-workflows-2026-11-23.json). Qualified DELETE Save/Save As and explicit saved-action inspection now pass the [24 November checkpoint](../../tests/results/queries/delete-query-save-workflows-2026-11-24.json). Qualified four-body existing-definition Save now passes the [normal Save checkpoint](../../tests/results/queries/query-body-save-workflows-2026-11-24.json), including source-free constants and DELETE. Existing-definition Save and TCQR3 recovery preserve qualified known QueryDef bystanders through the [mixed-source checkpoint](../../tests/results/queries/query-body-preservation-save-recovery-2026-11-24.json). New Save/Save As also pass the [creation preservation checkpoint](../../tests/results/queries/query-creation-preservation-workflows-2026-11-24.json). Direct-local relational SELECT New Save/Save As now has its own TCQC6 [creation checkpoint](../../tests/results/queries/relational-query-creation-workflows-2026-11-24.json), including actual Design output-alias sorting and Desktop/MCP lifecycle checks. Qualified same-identity relational SELECT replacement now has its own TCQR4 [Save checkpoint](../../tests/results/queries/relational-query-save-workflows-2026-11-24.json), including actual saved Design and MCP body changes with full-image/recovery/permission checks. QueryDef rename/drop and broader serializers/source layouts remain unfinished. See [saved query editing](../application/SAVED_QUERY_EDITING.md). |
| External/application contexts | Explicit host-bound external sources and named definitions have working read profiles. | No stored path opens a provider implicitly. Forms/Reports/TempVars and user-defined calls need supplied host contracts; deferred VBA execution is not activated by parsing. |

This list intentionally excludes foreign SQL features such as window functions,
LIMIT or FULL JOIN as presumed ACE requirements. A rejected construct is a gap
only after its availability in the intended Access context has been established.
Deferred VBA-only tracker entries are not unfinished native query built-ins.

## Active implementation priorities

ACE SQL conformance is the current implementation focus. Work proceeds across
three independent tracks; a track stays incomplete until its consuming workflow
passes, even when an earlier layer has working functionality.

| Track | Next acceptance boundary |
| --- | --- |
| SQL DDL | Extend qualified statement/declaration/source coverage beyond current CREATE and DROP services while preserving reviewed persistence, invocation restrictions and actual constraint enforcement. |
| Make-table queries | Extend the now-working direct-local reviewed atomic publication profile to broader query/source/declaration contexts with exact native shape and destination-policy evidence. Do not infer inherited keys, indexes, defaults or generation from a SELECT projection. |
| Joined action queries | Extend the admitted joined UPDATE, single-target DISTINCTROW joined DELETE and correlated local UPDATE/DELETE contexts. Broader target/predicate shapes need their own identity and updateability proofs; joined read support alone does not make a source updateable. |

Expression, comparison, parameter, saved-definition and security gaps in the
matrix remain in scope after these statement-level boundaries. These priorities
do not expand SQLite, project scripting or deferred VBA execution.

## Static named sources in visual query design

The [query designer](../ui/QUERY_DESIGN.md) exposes Tables/Queries/Both through
the shared metadata service. Qualified parameterless named SELECT, UNION and
fixed-heading crosstab sources provide ordered static fields without scanning
user records. The query owner's `describe_named_query` uses the existing named
binding contract; it does not execute data-dependent schema discovery.
Unsupported shapes, required parameters and dynamic headings remain distinct
source-bound unavailable results. Operational failures preserve their error
category. Build/Import refresh those same logical source descriptors; explicit
Run remains separate.

Static source metadata and graph-local IDs do not qualify native action targets
or broader QueryDef serialization. In particular, named-source read/Design
support does not establish that native Save can persist a selected named source
body. Direct-local joined creation and replacement have their own TCQC6/TCQR4
qualification above; their native writer admission stays separate from metadata. Native
Windows behavior and uncaptured Queries/Both presentation remain unverified.

## Visual grouping workflow

The shared [query designer](../ui/QUERY_DESIGN.md) now retains qualified Totals
roles, WHERE/HAVING ownership and declared parameters through Build, lossless
Import, inspected prompts and explicit Design Run. The
[QBE checkpoint](../../tests/results/queries/qbe-totals-workflows-2026-11-12.json)
records local Runtime/Desktop/MCP execution and headless presentation separately
from native Access behavior. Unsafe cross-phase alternatives, some Totals-off
transitions, general visual SQL authoring and native saved definitions remain
incomplete. The later
[Field-authoring checkpoint](../../tests/results/queries/qbe-field-authoring-workflows-2026-11-13.json)
qualifies visible alias prefixes, retained unfinished input and consuming
execution/save-refresh guards through local tests and offscreen inspection.
QBE colon-prefix editing does not expand executable SELECT grammar.

The [native construction candidate](../access/queries/NATIVE_QUERY_CREATION.md)
now creates and checks Constant and Local SELECT catalog/fragments under their
explicit source profiles. Local retains one physical table, direct fields and
genuine dynamic wildcards; the [local checkpoint](../../tests/results/queries/querydef-local-select-workflows-2026-11-14.json)
records its actual native/host workflows. Authored
GUI Save/Save As connects that service to genuine saved
Design ownership and exact scratch/Design close. The source now admits protected
local tables and can initialize missing MSysQueries through independent native
allocation/proof, with nominal full-witness catalog publication. The
[GUI lifecycle record](../../tests/results/queries/querydef-gui-lifecycle-2026-11-13.json)
separates current presentation checks and reused earlier source-pinned owner scopes.
The earlier record retains its constant-query scope. The new Local route does not
widen existing-query replacement, accept broader clauses/bodies or qualify other
native profiles; see the
[current persistence contract](../application/SAVED_QUERY_EDITING.md).

The [clause-bearing construction checkpoint](../../tests/results/queries/querydef-select-construction-2026-11-15.json)
now covers native one-table SELECT image construction and complete SQL-model
readback for computed columns, clauses, modifiers and qualified parameters.
The candidate remains non-journalable. Separate native
[TCQC3 planning and recovery](../../tests/results/queries/querydef-select-original-recovery-2026-11-15.json)
now reconstruct that body under complete BEFORE/AFTER proofs; normal host Save
integration remains required. Existing GUI/MCP services still use their separate
Constant/Local recoverable profiles. Neither this constructor nor syntax
acceptance completes QueryDef persistence or older-profile compatibility.

## Evidence required for a completed row

1. Establish the Microsoft contract or recorded native behavior, including engine
   version, invocation API, ANSI mode and relevant database/field policies.
2. Test owned syntax and normalized round trips, including invalid framing and
   existing parser work/depth boundaries. Parsing must not scan user records.
3. Exercise binding and execution with independent expectations for values,
   result declarations, NULL/empty/error states, eager failures and composition.
4. For mutations, verify original selection, constraints/programs, exact byte
   preservation and fresh reconstruction during pending/committed/settled recovery.
5. Verify the shared runtime and actual GUI journey when that context exposes the
   feature. An unavailable command must remain disabled; a parsed statement is
   not permission to execute it.

Known implementation gaps can be addressed before a Windows comparison machine
is available. Native comparison evidence remains necessary for a full Access
conformance claim. Keep independent models, local implementation tests, headless
presentation and actual Microsoft Access execution distinguishable.

## Primary references

- [Microsoft Access SQL reference](https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/overview-of-the-access-sql-reference)
- [Access SQL versus ANSI SQL](https://support.microsoft.com/en-us/access/comparison-of-microsoft-access-sql-and-ansi-sql)
- [Modify a table's design using Access SQL](https://learn.microsoft.com/en-us/office/vba/access/concepts/structured-query-language/modify-a-table-s-design-using-access-sql)
- [SELECT INTO](https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/select-into-statement-microsoft-access-sql)
- [WITH OWNERACCESS OPTION](https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/with-owneraccess-option-declaration-microsoft-access-sql)
